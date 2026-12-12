//! Arena (ADR-090): satu prompt ke 2–6 model sekaligus, masing-masing di worktree git sendiri, lalu dibandingkan.
//!
//! Arena tidak punya mesin delegasi sendiri: setiap peserta = satu `DelegatedTask` Orkestrator (ADR-086) yang dibuat
//! lewat jalur internal [`ArenaDelegation`] (isolasi worktree wajib, hasil tidak dikirim ke induk). Modul ini hanya
//! memetakan tugas ke peserta, menyiarkan prompt, menghitung metrik, menjalankan perintah cek (tes/build) setelah
//! peserta selesai, menegakkan anggaran, dan menjalankan aksi akhir (gabungkan pemenang / simpan / buang).
//!
//! Persistensi: `<app_data>/arena/arenas.json` (tulis atomik `.tmp` lalu `rename`).

use super::attachments::FileAttachment;
use super::chat_store::ChatStore;
use super::engine::ModelRef;
use super::orchestrator::{ArenaDelegation, DelegateRequest, DelegatedTask, OrchestratorStore, TaskStatus};
use super::projects::{new_id, now_ms, ProjectStore};
use super::types::{ChatMessage, PartKind, Role};
use gpui::{App, AppContext, Context, Entity, EventEmitter, Global, Task};
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const MIN_PARTICIPANTS: usize = 2;
pub const MAX_PARTICIPANTS: usize = 6;
pub const MAX_TITLE_CHARS: usize = 60;
/// Batas waktu satu perintah cek (tes/build) per peserta.
pub const CHECK_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// Potongan keluaran cek yang disimpan (bagian akhir, tempat ringkasan tes biasanya berada).
pub const MAX_CHECK_OUTPUT: usize = 6_000;
/// Mode izin peserta: `auto-safe` sudah menyetujui baca/tulis/perintah aman di folder kerja (worktree) dan tetap
/// bertanya untuk folder di luar worktree, rahasia, dan perintah berisiko (hapus, push, instal global, dll.).
pub const PARTICIPANT_PERMISSION: &str = "auto-safe";

// =============================================================================
// Tipe data
// =============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ArenaStatus {
    /// Dibuat, prompt pertama belum dikirim.
    #[default]
    Draft,
    Running,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "action")]
pub enum ArenaOutcome {
    Merged { participant: String },
    Kept,
    Discarded,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffStat {
    pub files: u32,
    pub added: u32,
    pub removed: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub ok: bool,
    #[serde(default)]
    pub exit_code: Option<i32>,
    #[serde(default)]
    pub timed_out: bool,
    /// Satu baris ringkas (baris terakhir yang berarti dari keluaran, atau alasan gagal dijalankan).
    pub summary: String,
    /// Bagian akhir keluaran (stdout + stderr), maks [`MAX_CHECK_OUTPUT`] karakter.
    #[serde(default)]
    pub output: String,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub at: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Participant {
    pub id: String,
    pub provider_id: String,
    pub model_id: String,
    #[serde(default)]
    pub variant: Option<String>,
    /// Nama model untuk ditampilkan.
    #[serde(default)]
    pub name: String,
    /// Nama provider/agent (mis. "DeepSeek", "Claude Code").
    #[serde(default)]
    pub provider_name: String,
    #[serde(default)]
    pub task_id: Option<String>,
    #[serde(default)]
    pub child_session_id: Option<String>,
    /// Pernah menerima arahan khusus (bukan siaran ke semua): perbandingan tidak lagi setara.
    #[serde(default)]
    pub assisted: bool,
    /// Dihentikan karena anggaran Arena habis.
    #[serde(default)]
    pub budget_stopped: bool,
    /// Gagal didaftarkan (mis. model tidak tersedia, worktree gagal dibuat).
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub diff: Option<DiffStat>,
    #[serde(default)]
    pub check: Option<CheckResult>,
    /// Waktu pertama kali cek lolos (ms epoch).
    #[serde(default)]
    pub first_green_at: Option<f64>,
    /// `finished_at` tugas yang terakhir sudah dievaluasi (diff + cek) — anti evaluasi ganda.
    #[serde(default)]
    pub evaluated_at: Option<f64>,
}

impl Participant {
    pub fn model_spec(&self) -> String {
        format!("{}/{}", self.provider_id, self.model_id)
    }
    pub fn display_name(&self) -> String {
        let base = if self.name.trim().is_empty() { self.model_id.clone() } else { self.name.clone() };
        match self.variant.as_deref().filter(|v| !v.is_empty()) {
            Some(v) => format!("{base} · {v}"),
            None => base,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Arena {
    pub id: String,
    pub project_id: String,
    /// Sesi engine wadah (tidak pernah diberi prompt); induk sesi peserta.
    pub session_id: String,
    pub title: String,
    pub created_at: f64,
    /// Waktu prompt pertama disiarkan.
    #[serde(default)]
    pub started_at: Option<f64>,
    #[serde(default)]
    pub budget_usd: Option<f64>,
    #[serde(default)]
    pub budget_hit: bool,
    /// Perintah cek yang dijalankan di worktree setiap peserta selesai (kosong = tanpa cek).
    #[serde(default)]
    pub check_command: String,
    pub participants: Vec<Participant>,
    #[serde(default)]
    pub status: ArenaStatus,
    #[serde(default)]
    pub outcome: Option<ArenaOutcome>,
    /// Jumlah siaran ke semua peserta.
    #[serde(default)]
    pub broadcasts: u32,
    /// Prompt pertama (brief peserta yang didaftarkan belakangan).
    #[serde(default)]
    pub first_prompt: Option<String>,
    /// Riwayat semua prompt yang dikirim (siaran dan arahan khusus), urut waktu.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prompts: Vec<ArenaPrompt>,
    /// Worktree yang gagal dibersihkan saat Arena diselesaikan (kosong = bersih).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cleanup_errors: Vec<String>,
}

/// Satu prompt yang dikirim di Arena.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArenaPrompt {
    pub at: f64,
    pub text: String,
    /// `None` = semua peserta; selain itu id peserta (arahan khusus).
    #[serde(default)]
    pub to: Option<String>,
    /// Nama lampiran yang ikut dikirim.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    /// Skill yang dipakai pada prompt ini.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArenaFile {
    version: u32,
    arenas: Vec<Arena>,
}

/// Peserta baru (dari dialog "Arena baru").
#[derive(Clone, Debug, PartialEq)]
pub struct NewParticipant {
    pub model: ModelRef,
    pub variant: Option<String>,
    pub name: String,
    pub provider_name: String,
}

/// Metrik sesi peserta yang dihitung dari riwayat pesan di `ChatStore`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionMetrics {
    /// Jumlah pesan asisten (giliran).
    pub turns: usize,
    pub tokens: f64,
    /// Biaya (USD) bila engine melaporkannya untuk setidaknya satu pesan.
    pub cost: Option<f64>,
    /// Langkah terakhir (alat + ringkasan, atau baris awal jawaban).
    pub last_step: Option<String>,
    pub last_step_icon: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub enum ArenaEvent {
    Changed,
}

// =============================================================================
// Fungsi murni (teruji)
// =============================================================================

/// Validasi judul & jumlah peserta Arena baru.
pub fn validate_new(title: &str, participants: &[NewParticipant]) -> Result<String, String> {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        return Err("Judul Arena wajib diisi.".into());
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(format!("Judul Arena maksimal {MAX_TITLE_CHARS} karakter."));
    }
    if participants.len() < MIN_PARTICIPANTS {
        return Err(format!("Arena butuh minimal {MIN_PARTICIPANTS} peserta."));
    }
    if participants.len() > MAX_PARTICIPANTS {
        return Err(format!("Arena maksimal {MAX_PARTICIPANTS} peserta."));
    }
    if participants.iter().any(|p| p.model.provider_id.trim().is_empty() || p.model.model_id.trim().is_empty()) {
        return Err("Setiap peserta harus punya model.".into());
    }
    Ok(title)
}

/// Port server khusus peserta ke-`idx` sebuah Arena: peserta berjalan bersamaan di komputer yang sama, jadi port
/// tetap bawaan (mis. 3000/5173) akan bentrok. Blok 10 port per Arena (41000–48999) diturunkan dari id Arena.
pub fn participant_port(arena_id: &str, idx: usize) -> u16 {
    // FNV-1a: stabil antar-versi (tidak memakai hasher acak std).
    let mut h: u32 = 0x811c9dc5;
    for b in arena_id.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    41000 + ((h % 800) as u16) * 10 + (idx.min(9) as u16)
}

/// Aturan tambahan untuk brief peserta (di atas `## Tugas` buatan Orkestrator).
pub fn participant_instructions(port: u16) -> String {
    format!(
        "Anda adalah peserta Arena: beberapa model mengerjakan tugas yang sama secara terpisah dan BERSAMAAN di komputer \
         yang sama, masing-masing di worktree git sendiri, lalu hasilnya dibandingkan oleh pengguna.\n\
         - Kerjakan sendiri sampai tuntas tanpa menunggu konfirmasi, kecuali tugasnya benar-benar ambigu.\n\
         - Jalankan tes/build yang relevan di folder kerja ini sebelum menyelesaikan, dan perbaiki bila gagal.\n\
         - Jangan `git push`, jangan mengubah branch lain, dan jangan menyentuh folder di luar folder kerja ini.\n\
         - Bila perlu menjalankan server (dev server, preview), pakai port {port}: port ini khusus untuk Anda, peserta \
         lain memakai port berbeda. Jalankan sebagai background job (bukan perintah yang menggantung) dan cukup satu \
         server.\n\
         - Hemat memori karena peserta lain berjalan bersamaan: tutup browser headless/Playwright segera setelah selesai \
         dipakai dan hentikan proses yang tidak diperlukan lagi.\n\
         - Di bagian `## Hasil`, sertakan juga cara menjalankan dan menguji hasilnya."
    )
}

/// Riwayat prompt Arena untuk ditampilkan (Arena lama hanya menyimpan prompt pertama).
pub fn prompt_history(a: &Arena) -> Vec<ArenaPrompt> {
    if !a.prompts.is_empty() {
        return a.prompts.clone();
    }
    a.first_prompt
        .clone()
        .map(|text| vec![ArenaPrompt { at: a.started_at.unwrap_or(a.created_at), text, ..Default::default() }])
        .unwrap_or_default()
}

/// Riwayat Arena lama (sebelum riwayat disimpan), disusun ulang dari pesan pengguna di sesi peserta. `sessions` =
/// `(id peserta, pesan pengguna setelah brief: (waktu, teks))`. Teks yang diterima semua peserta = siaran; yang hanya
/// diterima sebagian = arahan khusus per peserta. Prompt pertama tetap dari `first_prompt`.
pub fn reconstruct_prompts(a: &Arena, sessions: &[(String, Vec<(f64, String)>)]) -> Vec<ArenaPrompt> {
    let mut out = prompt_history(a);
    if !a.prompts.is_empty() {
        return out;
    }
    let mut seen: Vec<String> = vec![];
    for (_, msgs) in sessions {
        for (_, text) in msgs {
            let text = text.trim().to_string();
            if text.is_empty() || seen.contains(&text) {
                continue;
            }
            let holders: Vec<(&String, f64)> =
                sessions.iter().filter_map(|(pid, m)| m.iter().find(|(_, t)| t.trim() == text).map(|(at, _)| (pid, *at))).collect();
            if holders.len() == sessions.len() && sessions.len() > 1 {
                let at = holders.iter().map(|(_, at)| *at).fold(f64::INFINITY, f64::min);
                out.push(ArenaPrompt { at, text: text.clone(), ..Default::default() });
            } else {
                for (pid, at) in holders {
                    out.push(ArenaPrompt { at, text: text.clone(), to: Some(pid.clone()), ..Default::default() });
                }
            }
            seen.push(text);
        }
    }
    out.sort_by(|x, y| x.at.total_cmp(&y.at));
    out
}

/// Skill yang bisa dipakai di Arena (skill Zandor: project lalu global), sama dengan daftar `/` di composer chat.
pub fn arena_skills(project_dir: &str) -> Vec<super::acp::zandor::SkillRef> {
    let paths = super::acp::zandor::Paths::new(super::services::app_data_dir());
    super::acp::zandor::skills(&paths, project_dir)
}

/// Prompt dengan skill disertakan utuh. Peserta Arena bisa berupa engine maupun agent ACP yang tidak mengenal skill
/// Zandor, jadi isi `SKILL.md` dikirim di dalam prompt (bukan perintah `/skill` yang hanya dipahami sebagian).
pub fn skill_prompt(name: &str, skill_md: &str, skill_dir: &str, text: &str) -> String {
    let body = skill_md.trim();
    let task = if text.trim().is_empty() { "Jalankan skill ini." } else { text.trim() };
    format!(
        "Gunakan skill \"{name}\" berikut untuk tugas ini. Ikuti instruksinya; berkas pendukung yang disebut skill \
         ada di folder {skill_dir} (baca saja, jangan diubah).\n\n<skill name=\"{name}\">\n{body}\n</skill>\n\n{task}"
    )
}

/// Pisahkan `/nama-skill sisa teks` bila `nama-skill` ada di `names`; selain itu `None`.
pub fn split_skill<'a>(text: &'a str, names: &[String]) -> Option<(String, &'a str)> {
    let t = text.trim_start();
    let rest = t.strip_prefix('/')?;
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let name = &rest[..end];
    names.iter().any(|n| n == name).then(|| (name.to_string(), rest[end..].trim_start()))
}

/// Ubah prompt pengguna menjadi teks kiriman: skill (`skill` atau awalan `/nama`) dimuat dari `SKILL.md`.
/// Mengembalikan `(teks kiriman, teks riwayat, nama skill)`.
fn resolve_skill(project_dir: &str, text: &str, skill: Option<String>) -> Result<(String, String, Option<String>), String> {
    let list = arena_skills(project_dir);
    let names: Vec<String> = list.iter().map(|s| s.name.clone()).collect();
    let (name, rest) = match (skill.filter(|s| !s.is_empty()), split_skill(text, &names)) {
        (Some(n), _) => (n, text.trim().to_string()),
        (None, Some((n, r))) => (n, r.to_string()),
        (None, None) => return Ok((text.to_string(), text.to_string(), None)),
    };
    let sk = list.iter().find(|s| s.name == name).ok_or_else(|| format!("Skill \"{name}\" tidak ditemukan."))?;
    let md = std::fs::read_to_string(&sk.file).map_err(|e| format!("Skill \"{name}\" tidak bisa dibaca: {e}"))?;
    let dir = sk.file.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
    Ok((skill_prompt(&name, &md, &dir, &rest), rest, Some(name)))
}

fn file_names(files: &[FileAttachment]) -> Vec<String> {
    files.iter().map(|f| f.filename.clone().unwrap_or_else(|| super::attachments::base_name_of(&f.url).to_string())).collect()
}

/// Tebak perintah cek dari isi folder project (bisa diubah pengguna).
pub fn detect_check_command(dir: &Path) -> String {
    let has = |f: &str| dir.join(f).exists();
    if has("Cargo.toml") {
        return "cargo test".into();
    }
    if has("package.json") {
        let has_test = std::fs::read_to_string(dir.join("package.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v.get("scripts").and_then(|s| s.get("test")).cloned())
            .is_some();
        if has_test {
            return if has("bun.lock") || has("bun.lockb") {
                "bun run test".into()
            } else if has("pnpm-lock.yaml") {
                "pnpm test".into()
            } else if has("yarn.lock") {
                "yarn test".into()
            } else {
                "npm test".into()
            };
        }
        return String::new();
    }
    if has("go.mod") {
        return "go test ./...".into();
    }
    if has("pyproject.toml") || has("pytest.ini") || has("setup.py") {
        return "pytest".into();
    }
    String::new()
}

/// Parse `git diff --numstat` (baris `tambah<TAB>hapus<TAB>berkas`, berkas biner `-`).
pub fn parse_numstat(text: &str) -> DiffStat {
    let mut d = DiffStat::default();
    for line in text.lines() {
        let mut it = line.split('\t');
        let (Some(a), Some(r), Some(f)) = (it.next(), it.next(), it.next()) else { continue };
        if f.trim().is_empty() {
            continue;
        }
        d.files += 1;
        d.added += a.trim().parse::<u32>().unwrap_or(0);
        d.removed += r.trim().parse::<u32>().unwrap_or(0);
    }
    d
}

/// Bagian akhir teks maksimal `max` karakter (pada batas karakter).
pub fn tail_chars(text: &str, max: usize) -> String {
    let n = text.chars().count();
    if n <= max {
        return text.to_string();
    }
    text.chars().skip(n - max).collect()
}

/// Baris terakhir yang berarti dari keluaran perintah (untuk ringkasan satu baris).
pub fn summary_line(output: &str) -> String {
    let line = output
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| !l.is_empty() && l.chars().any(|c| c.is_alphanumeric()))
        .unwrap_or("");
    let line: String = line.chars().take(160).collect();
    line
}

/// Metrik sesi dari riwayat pesan.
pub fn session_metrics(messages: &[ChatMessage]) -> SessionMetrics {
    let mut m = SessionMetrics { last_step_icon: "chat", ..Default::default() };
    let mut cost = 0.0;
    let mut cost_known = false;
    for msg in messages.iter().filter(|x| x.info.role == Role::Assistant) {
        m.turns += 1;
        if let Some(c) = msg.info.cost {
            cost += c;
            cost_known = true;
        }
        if let Some(t) = &msg.info.tokens {
            m.tokens += t.total.max(t.input + t.output + t.reasoning);
        }
    }
    m.cost = cost_known.then_some(cost);
    if let Some(last) = messages.iter().rev().find(|x| x.info.role == Role::Assistant) {
        for p in last.parts.iter().rev() {
            match &p.kind {
                PartKind::Tool { tool, state, .. } => {
                    let s = super::tool_view::tool_summary(tool, &state.input, state.title.as_deref());
                    m.last_step = Some(if s.trim().is_empty() { tool.clone() } else { format!("{tool} · {s}") });
                    m.last_step_icon = super::tool_view::kind_icon(super::tool_view::tool_kind(tool));
                    break;
                }
                PartKind::Text { text, synthetic: false } if !text.trim().is_empty() => {
                    let first = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
                    m.last_step = Some(first.trim_start_matches('#').trim().chars().take(200).collect());
                    m.last_step_icon = "chat";
                    break;
                }
                PartKind::Reasoning { text } if !text.trim().is_empty() => {
                    m.last_step = None;
                    m.last_step_icon = "brain";
                    break;
                }
                _ => {}
            }
        }
    }
    m
}

/// Satu baris peringkat Arena.
#[derive(Clone, Debug, PartialEq)]
pub struct RankRow {
    pub participant_id: String,
    pub name: String,
    pub provider: String,
    pub status: TaskStatus,
    /// `Some(true)` lolos, `Some(false)` gagal, `None` tanpa cek.
    pub check_ok: Option<bool>,
    /// Detik dari prompt pertama sampai cek pertama lolos.
    pub green_secs: Option<u64>,
    /// Detik kerja (dibuat → selesai terakhir).
    pub work_secs: u64,
    pub turns: usize,
    pub cost: Option<f64>,
    pub diff: Option<DiffStat>,
    pub assisted: bool,
}

/// Urutkan peringkat: cek lolos > tanpa cek > tanpa perubahan > cek gagal, lalu selesai lebih dulu, lebih cepat hijau/selesai, lebih murah.
pub fn rank(rows: &mut [RankRow]) {
    fn status_score(s: TaskStatus) -> u8 {
        match s {
            TaskStatus::Done => 0,
            TaskStatus::Running | TaskStatus::Waiting | TaskStatus::Pending => 1,
            TaskStatus::Failed => 2,
            TaskStatus::Cancelled => 3,
        }
    }
    // Peserta tanpa perubahan berkas tidak menghasilkan apa-apa: cek yang "lolos" hanya karena tes lama tetap hijau
    // tidak boleh mengungguli peserta yang benar-benar bekerja.
    fn check_score(r: &RankRow) -> u8 {
        if r.diff.as_ref().is_some_and(|d| d.files == 0) {
            return 2;
        }
        match r.check_ok {
            Some(true) => 0,
            None => 1,
            Some(false) => 3,
        }
    }
    rows.sort_by(|a, b| {
        check_score(a)
            .cmp(&check_score(b))
            .then(status_score(a.status).cmp(&status_score(b.status)))
            .then(a.assisted.cmp(&b.assisted))
            .then(a.green_secs.unwrap_or(u64::MAX).cmp(&b.green_secs.unwrap_or(u64::MAX)))
            .then(a.work_secs.cmp(&b.work_secs))
            .then(a.cost.unwrap_or(f64::MAX).partial_cmp(&b.cost.unwrap_or(f64::MAX)).unwrap_or(std::cmp::Ordering::Equal))
    });
}

/// Durasi ringkas `1h 2m` / `3m 4s` / `5s`.
pub fn fmt_secs(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    if h > 0 {
        format!("{h}h {m}m")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    }
}

/// Biaya USD ringkas (`$0.0123`, `$1.24`).
pub fn fmt_cost(c: f64) -> String {
    if c <= 0. {
        "$0".into()
    } else if c < 0.01 {
        format!("${c:.4}")
    } else {
        format!("${c:.2}")
    }
}

/// [`fmt_cost`] dengan pemisah desimal bahasa UI (koma di Indonesia), untuk tampilan.
pub fn fmt_cost_ui(c: f64) -> String {
    crate::i18n::localize_decimal(fmt_cost(c))
}

/// Ganti path absolut folder kerja peserta di teks langkah dengan path relatif (`C:/…/kasir-dt-1/a.js` → `a.js`), agar
/// sel tidak dipenuhi path panjang. Pencocokan tanpa peduli huruf besar/kecil dan jenis garis miring.
pub fn relative_to_worktree(text: &str, worktree: &str) -> String {
    let norm = |x: &str| x.replace('\\', "/");
    let wt = norm(worktree).trim_end_matches('/').to_string();
    if wt.is_empty() {
        return text.to_string();
    }
    let t = norm(text);
    let (tl, wl) = (t.to_lowercase(), wt.to_lowercase());
    let mut out = String::new();
    let mut i = 0;
    while let Some(off) = tl[i..].find(&wl) {
        let at = i + off;
        out.push_str(&t[i..at]);
        i = at + wt.len();
        if t[i..].starts_with('/') {
            i += 1;
        } else {
            // Folder kerja itu sendiri (tanpa berkas di belakangnya).
            out.push('.');
        }
    }
    out.push_str(&t[i..]);
    // Teks tanpa path folder kerja dikembalikan apa adanya (jangan ubah garis miring perintah lain).
    if out == t { text.to_string() } else { out }
}

/// Kesiapan Git folder project untuk Arena (worktree peserta dibuat dari commit terakhir).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitState {
    /// Repositori dengan minimal satu commit.
    Ready,
    /// Belum repositori Git.
    NoRepo,
    /// Repositori tanpa commit.
    NoCommit,
}

pub fn git_state(dir: &Path) -> GitState {
    if !super::orchestrator::is_git_repo(dir) {
        GitState::NoRepo
    } else if super::orchestrator::git_in(dir, &["rev-parse", "--verify", "HEAD"]).is_err() {
        GitState::NoCommit
    } else {
        GitState::Ready
    }
}

/// `.gitignore` yang dibuat bila project belum punya: dependensi, hasil build, log, dan berkas rahasia tidak ikut commit.
pub const DEFAULT_GITIGNORE: &str = "# Dibuat Zandor saat menyiapkan Arena\nnode_modules/\ntarget/\ndist/\nbuild/\n.next/\n.venv/\n__pycache__/\n*.log\n.DS_Store\n.env\n.env.*\n!.env.example\n";

/// Siapkan Git untuk Arena: `git init` bila perlu, `.gitignore` bawaan bila belum ada, lalu commit awal berisi berkas
/// project. Menolak bila ada berkas yang tampak rahasia ikut ter-stage (pengguna diminta memeriksa dulu).
/// Mengembalikan pesan ringkas apa yang dilakukan.
pub fn ensure_git(dir: &Path) -> Result<String, String> {
    use super::orchestrator::git_in;
    let state = git_state(dir);
    if state == GitState::Ready {
        return Ok(String::new());
    }
    let mut done = vec![];
    if state == GitState::NoRepo {
        git_in(dir, &["init"])?;
        done.push("repositori Git dibuat");
    }
    let gi = dir.join(".gitignore");
    if !gi.exists() {
        std::fs::write(&gi, DEFAULT_GITIGNORE).map_err(|e| format!("gagal menulis .gitignore: {e}"))?;
        done.push(".gitignore dibuat");
    }
    git_in(dir, &["add", "-A"])?;
    let staged = git_in(dir, &["diff", "--cached", "--name-only"]).unwrap_or_default();
    let secrets: Vec<&str> = staged.lines().map(str::trim).filter(|f| !f.is_empty() && super::composer::is_secret_path(f)).collect();
    if !secrets.is_empty() {
        let _ = git_in(dir, &["reset", "-q"]);
        return Err(format!(
            "Commit awal dibatalkan karena ada berkas yang tampak rahasia: {}. Tambahkan ke .gitignore lalu coba lagi.",
            secrets.iter().take(5).copied().collect::<Vec<_>>().join(", ")
        ));
    }
    let msg = "chore: commit awal (disiapkan Zandor untuk Arena)";
    let commit = |extra: &[&str]| {
        let mut args: Vec<&str> = extra.to_vec();
        args.extend(["commit", "-q", "--allow-empty", "-m", msg]);
        git_in(dir, &args)
    };
    if let Err(e) = commit(&[]) {
        // Identitas Git belum diatur di komputer ini: pakai identitas lokal sementara khusus commit ini.
        let l = e.to_lowercase();
        if l.contains("user.email") || l.contains("identity") || l.contains("user.name") {
            commit(&["-c", "user.name=Zandor", "-c", "user.email=zandor@localhost"])?;
            done.push("commit awal dibuat (identitas Git belum diatur, memakai \"Zandor\")");
        } else {
            return Err(format!("gagal membuat commit awal: {e}"));
        }
    } else {
        done.push("commit awal dibuat");
    }
    Ok(done.join(", "))
}

/// Ringkasan kegagalan pembersihan worktree.
pub fn cleanup_summary(n: usize) -> String {
    format!("Arena diselesaikan, tetapi {n} worktree belum terhapus.")
}

/// Tabel peringkat sebagai Markdown (untuk disalin).
pub fn ranking_markdown(title: &str, rows: &[RankRow]) -> String {
    let mut out = format!("## Arena: {title}\n\n| # | Model | Status | Cek | Hijau | Kerja | Giliran | Biaya | Diff |\n|---|---|---|---|---|---|---|---|---|\n");
    for (n, r) in rows.iter().enumerate() {
        let check = match r.check_ok {
            Some(true) => "lolos",
            Some(false) => "gagal",
            None => "—",
        };
        let diff = r.diff.as_ref().map(|d| format!("{} berkas +{} −{}", d.files, d.added, d.removed)).unwrap_or_else(|| "—".into());
        let name = if r.assisted { format!("{} (dibantu)", r.name) } else { r.name.clone() };
        out.push_str(&format!(
            "| {} | {} · {} | {} | {} | {} | {} | {} | {} | {} |\n",
            n + 1,
            name.replace('|', "/"),
            r.provider.replace('|', "/"),
            r.status.as_str(),
            check,
            r.green_secs.map(fmt_secs).unwrap_or_else(|| "—".into()),
            fmt_secs(r.work_secs),
            r.turns,
            r.cost.map(fmt_cost).unwrap_or_else(|| "—".into()),
            diff
        ));
    }
    out
}

/// Total biaya yang diketahui dan apakah sudah mencapai anggaran.
pub fn over_budget(costs: &[Option<f64>], budget: Option<f64>) -> bool {
    let Some(b) = budget.filter(|b| *b > 0.) else { return false };
    costs.iter().flatten().sum::<f64>() >= b
}

/// Parse input anggaran (`"1,5"`, `"$2"`, `""` = tanpa batas).
pub fn parse_budget(raw: &str) -> Result<Option<f64>, String> {
    let s = raw.trim().trim_start_matches('$').trim().replace(',', ".");
    if s.is_empty() {
        return Ok(None);
    }
    match s.parse::<f64>() {
        Ok(v) if v > 0. && v.is_finite() => Ok(Some(v)),
        _ => Err("Anggaran harus angka lebih dari 0 (dalam USD), atau kosongkan untuk tanpa batas.".into()),
    }
}

// =============================================================================
// Proses latar: diff & perintah cek
// =============================================================================

/// Statistik perubahan worktree terhadap basisnya: berkas terlacak (`git diff --numstat <base>`) + berkas baru
/// yang belum terlacak (dihitung barisnya, biner/besar dihitung 1 berkas saja). Tidak mengubah index worktree.
pub fn worktree_diff(wt_dir: &Path, base: &str) -> Result<DiffStat, String> {
    let git = super::orchestrator::git_in;
    let base_ref = if base.trim().is_empty() { "HEAD" } else { base.trim() };
    // `base` bisa nama branch project yang sudah maju; merge-base memberi titik cabang worktree.
    let fork = git(wt_dir, &["merge-base", "HEAD", base_ref]).map(|s| s.trim().to_string()).unwrap_or_else(|_| "HEAD".into());
    let mut d = parse_numstat(&git(wt_dir, &["diff", "--numstat", &fork])?);
    let untracked = git(wt_dir, &["ls-files", "--others", "--exclude-standard"])?;
    for f in untracked.lines().map(str::trim).filter(|f| !f.is_empty()) {
        d.files += 1;
        let p = wt_dir.join(f);
        if let Ok(meta) = std::fs::metadata(&p)
            && meta.len() <= 1_000_000
            && let Ok(text) = std::fs::read_to_string(&p)
        {
            d.added += text.lines().count() as u32;
        }
    }
    Ok(d)
}

/// Hentikan proses beserta turunannya (shell `cmd` + tes yang dijalankannya), agar pipa keluaran tertutup.
fn kill_tree(child: &mut std::process::Child) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x0800_0000)
            .status();
    }
    let _ = child.kill();
}

/// Jalankan perintah cek di `dir` lewat shell sistem dengan batas waktu; keluaran digabung dan dipotong.
pub fn run_check(dir: &Path, command: &str, timeout: Duration) -> CheckResult {
    let started = Instant::now();
    let at = now_ms();
    let mut cmd = if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/D", "/S", "/C", command]);
        c
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", command]);
        c
    };
    cmd.current_dir(dir).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).env("CI", "1").env("NO_COLOR", "1");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return CheckResult { ok: false, summary: format!("Perintah cek gagal dijalankan: {e}"), at, ..Default::default() };
        }
    };
    let reader = |mut r: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = r.read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).into_owned()
        })
    };
    let out_h = child.stdout.take().map(|s| reader(Box::new(s)));
    let err_h = child.stderr.take().map(|s| reader(Box::new(s)));
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) if started.elapsed() >= timeout => {
                timed_out = true;
                kill_tree(&mut child);
                break child.wait().ok();
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(200)),
            Err(_) => break None,
        }
    };
    let mut output = out_h.and_then(|h| h.join().ok()).unwrap_or_default();
    let err = err_h.and_then(|h| h.join().ok()).unwrap_or_default();
    if !err.trim().is_empty() {
        if !output.is_empty() && !output.ends_with('\n') {
            output.push('\n');
        }
        output.push_str(&err);
    }
    let output = tail_chars(&output, MAX_CHECK_OUTPUT);
    let exit_code = status.and_then(|s| s.code());
    let ok = !timed_out && status.is_some_and(|s| s.success());
    let summary = if timed_out {
        format!("Melewati batas waktu {} menit.", timeout.as_secs() / 60)
    } else {
        let line = summary_line(&output);
        if line.is_empty() { format!("Kode keluar {}", exit_code.map(|c| c.to_string()).unwrap_or_else(|| "?".into())) } else { line }
    };
    CheckResult { ok, exit_code, timed_out, summary, output, duration_ms: started.elapsed().as_millis() as u64, at }
}

// =============================================================================
// ArenaStore
// =============================================================================

struct ArenaHandle(Entity<ArenaStore>);
impl Global for ArenaHandle {}
impl EventEmitter<ArenaEvent> for ArenaStore {}

pub struct ArenaStore {
    root: PathBuf,
    arenas: Vec<Arena>,
    /// Antrean evaluasi (diff + cek) `(arena_id, participant_id)`; dijalankan satu per satu agar tes berat tidak
    /// berjalan bersamaan.
    queue: VecDeque<(String, String)>,
    /// Evaluasi yang sedang berjalan.
    evaluating: Option<(String, String)>,
    /// Arena yang sedang mendaftarkan peserta (siaran pertama).
    starting: HashSet<String>,
    /// Sesi peserta yang sudah diminta dibuka di `ChatStore`.
    opened: HashSet<String>,
}

fn write_json_atomic<T: Serialize>(path: &Path, val: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(val).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn read_file(path: &Path) -> Vec<Arena> {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<ArenaFile>(&t).ok()).map(|f| f.arenas).unwrap_or_default()
}

impl ArenaStore {
    /// Inisialisasi global dari `<app_data>/arena` (setelah `ChatStore` & `OrchestratorStore`).
    pub fn init(root: PathBuf, cx: &mut App) -> Entity<Self> {
        let arenas = read_file(&root.join("arenas.json"));
        let entity = cx.new(|_| Self { root, arenas, queue: VecDeque::new(), evaluating: None, starting: HashSet::new(), opened: HashSet::new() });
        cx.set_global(ArenaHandle(entity.clone()));
        if let Some(orch) = OrchestratorStore::try_global(cx) {
            let weak = entity.downgrade();
            cx.observe(&orch, move |_, cx| {
                if let Some(a) = weak.upgrade() {
                    a.update(cx, |a, cx| a.on_changed(cx));
                }
            })
            .detach();
        }
        let chat = ChatStore::global(cx);
        let weak = entity.downgrade();
        cx.observe(&chat, move |_, cx| {
            if let Some(a) = weak.upgrade() {
                a.update(cx, |a, cx| a.enforce_budgets(cx));
            }
        })
        .detach();
        entity
    }

    pub fn global(cx: &App) -> Entity<Self> {
        cx.global::<ArenaHandle>().0.clone()
    }

    pub fn try_global(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<ArenaHandle>().map(|h| h.0.clone())
    }

    fn save(&self) {
        let data = ArenaFile { version: 1, arenas: self.arenas.clone() };
        if let Err(e) = write_json_atomic(&self.root.join("arenas.json"), &data) {
            eprintln!("[zandor] gagal menyimpan arenas.json: {e}");
        }
    }

    fn changed(&self, cx: &mut Context<Self>) {
        self.save();
        cx.emit(ArenaEvent::Changed);
        cx.notify();
    }

    pub fn arenas(&self) -> &[Arena] {
        &self.arenas
    }

    pub fn arena(&self, id: &str) -> Option<&Arena> {
        self.arenas.iter().find(|a| a.id == id)
    }

    /// Arena yang sesi wadahnya `sid`.
    pub fn arena_of_session(&self, sid: &str) -> Option<&Arena> {
        self.arenas.iter().find(|a| a.session_id == sid)
    }

    pub fn is_arena_session(&self, sid: &str) -> bool {
        self.arenas.iter().any(|a| a.session_id == sid)
    }

    pub fn is_starting(&self, arena_id: &str) -> bool {
        self.starting.contains(arena_id)
    }

    /// Peserta yang sedang dievaluasi (diff/cek berjalan) atau mengantre.
    pub fn is_evaluating(&self, arena_id: &str, pid: &str) -> bool {
        let k = (arena_id.to_string(), pid.to_string());
        self.evaluating.as_ref() == Some(&k) || self.queue.contains(&k)
    }

    fn arena_mut(&mut self, id: &str) -> Option<&mut Arena> {
        self.arenas.iter_mut().find(|a| a.id == id)
    }

    fn project_dir(project_id: &str, cx: &App) -> Option<String> {
        ProjectStore::global(cx).read(cx).projects.iter().find(|p| p.id == project_id).map(|p| p.path.clone())
    }

    /// Tebakan perintah cek untuk project (latar belakang tidak perlu: hanya beberapa `exists`).
    pub fn suggested_check(project_id: &str, cx: &App) -> String {
        Self::project_dir(project_id, cx).map(|d| detect_check_command(Path::new(&d))).unwrap_or_default()
    }

    /// Buat Arena baru: validasi, cek repo git, buat sesi wadah (dipilih), simpan dengan status `Draft`.
    pub fn create(
        &mut self,
        project_id: String,
        title: String,
        participants: Vec<NewParticipant>,
        check_command: String,
        budget_usd: Option<f64>,
        cx: &mut Context<Self>,
    ) -> Task<Result<String, String>> {
        let title = match validate_new(&title, &participants) {
            Ok(t) => t,
            Err(e) => return Task::ready(Err(e)),
        };
        let (dir, remote) = {
            let ps = ProjectStore::global(cx);
            let pr = ps.read(cx);
            let Some(p) = pr.projects.iter().find(|p| p.id == project_id) else {
                return Task::ready(Err("Project tidak ditemukan.".into()));
            };
            (p.path.clone(), p.engine.is_some() || pr.is_remote_dir(&p.path))
        };
        if remote {
            return Task::ready(Err("Arena butuh worktree git lokal, jadi belum tersedia untuk project remote.".into()));
        }
        let check_dir = dir.clone();
        // Project tanpa Git / tanpa commit disiapkan otomatis (dialog sudah memberi tahu pengguna).
        let git_ok = cx.background_spawn(async move { ensure_git(Path::new(&check_dir)).map(|_| ()) });
        cx.spawn(async move |this, cx| {
            git_ok.await?;
            let session_title = format!("Arena · {title}");
            let task = this
                .update(cx, |_, cx| ProjectStore::global(cx).update(cx, |p, cx| p.create_session(&project_id, Some(session_title), true, cx)))
                .map_err(|e| e.to_string())?;
            let info = task.await?;
            this.update(cx, |a, cx| {
                // Di project orkestrator, sesi wadah bukan sesi utama (tidak boleh dianggap agent pendelegasi).
                if let Some(o) = OrchestratorStore::try_global(cx) {
                    o.update(cx, |o, cx| o.set_plain_session(&info.id, true, cx));
                }
                let id = format!("ar-{}", &new_id()[..8]);
                let arena = Arena {
                    id: id.clone(),
                    project_id: project_id.clone(),
                    session_id: info.id.clone(),
                    title: title.clone(),
                    created_at: now_ms(),
                    budget_usd,
                    check_command: check_command.trim().to_string(),
                    participants: participants
                        .into_iter()
                        .enumerate()
                        .map(|(n, p)| Participant {
                            id: format!("p{}", n + 1),
                            provider_id: p.model.provider_id,
                            model_id: p.model.model_id,
                            variant: p.variant,
                            name: p.name,
                            provider_name: p.provider_name,
                            ..Default::default()
                        })
                        .collect(),
                    ..Default::default()
                };
                a.arenas.push(arena);
                a.changed(cx);
                id
            })
            .map_err(|e| e.to_string())
        })
    }

    /// Siarkan prompt ke semua peserta. Siaran pertama mendaftarkan peserta satu per satu (worktree dibuat berurutan
    /// agar `git worktree add` tidak berebut kunci); siaran berikutnya dikirim ke peserta yang masih ikut.
    pub fn broadcast(&mut self, arena_id: &str, text: String, files: Vec<FileAttachment>, skill: Option<String>, cx: &mut Context<Self>) -> Task<Vec<String>> {
        let text = text.trim().to_string();
        if text.is_empty() && skill.as_deref().is_none_or(str::is_empty) {
            return Task::ready(vec!["Prompt kosong.".into()]);
        }
        let Some(arena) = self.arena(arena_id).cloned() else {
            return Task::ready(vec!["Arena tidak ditemukan.".into()]);
        };
        let pdir = Self::project_dir(&arena.project_id, cx).unwrap_or_default();
        let (text, shown, skill) = match resolve_skill(&pdir, &text, skill) {
            Ok(v) => v,
            Err(e) => return Task::ready(vec![e]),
        };
        if arena.status == ArenaStatus::Finished {
            return Task::ready(vec!["Arena sudah diselesaikan.".into()]);
        }
        if self.starting.contains(arena_id) {
            return Task::ready(vec!["Peserta masih didaftarkan; tunggu sebentar.".into()]);
        }
        let pending: Vec<Participant> = arena.participants.iter().filter(|p| p.task_id.is_none()).cloned().collect();
        let mut errors = vec![];
        // Siaran lanjutan ke peserta yang sudah terdaftar.
        if arena.status != ArenaStatus::Draft {
            let orch = OrchestratorStore::global(cx);
            for p in arena.participants.iter().filter(|p| p.task_id.is_some() && !p.budget_stopped) {
                let tid = p.task_id.clone().unwrap_or_default();
                let cancelled = orch.read(cx).task_by_id(&tid).is_some_and(|t| t.status == TaskStatus::Cancelled);
                if cancelled {
                    continue;
                }
                if let Err(e) = orch.update(cx, |o, cx| o.send_to_child(&tid, text.clone(), files.clone(), cx)) {
                    errors.push(format!("{}: {e}", p.display_name()));
                }
            }
            if let Some(a) = self.arena_mut(arena_id) {
                a.broadcasts += 1;
                a.prompts.push(ArenaPrompt { at: now_ms(), text: shown.clone(), to: None, files: file_names(&files), skill: skill.clone() });
            }
            self.changed(cx);
            if pending.is_empty() {
                return Task::ready(errors);
            }
        }
        // Daftarkan peserta yang belum punya tugas (siaran pertama, atau peserta yang dulu gagal didaftarkan).
        let first = arena.status == ArenaStatus::Draft;
        if let Some(a) = self.arena_mut(arena_id) {
            if first {
                a.status = ArenaStatus::Running;
                a.started_at = Some(now_ms());
                a.first_prompt = Some(text.clone());
                a.broadcasts += 1;
                a.prompts.push(ArenaPrompt { at: now_ms(), text: shown.clone(), to: None, files: file_names(&files), skill: skill.clone() });
            }
            for p in a.participants.iter_mut().filter(|p| p.task_id.is_none()) {
                p.error = None;
            }
        }
        self.starting.insert(arena_id.to_string());
        self.changed(cx);
        let aid = arena_id.to_string();
        let brief = if first { text } else { arena.first_prompt.clone().unwrap_or(text) };
        // Peserta yang didaftarkan belakangan tidak menerima lampiran siaran pertama (tidak disimpan).
        let brief_files = if first { files } else { vec![] };
        let ports: std::collections::HashMap<String, u16> = arena.participants.iter().enumerate().map(|(n, p)| (p.id.clone(), participant_port(&arena.id, n))).collect();
        // Engine bisa tertidur (mis. model composer agent ACP): bangunkan dan tunggu siap sebelum mendaftarkan peserta,
        // karena pendaftaran tugas butuh klien engine.
        let ready = super::services::ready_api(cx);
        cx.spawn(async move |this, cx| {
            let wake_err = match ready.await {
                Err(e) => Some(e),
                Ok(_) => {
                    // Klien engine di ProjectStore diperbarui sesaat setelah engine siap.
                    let mut err = Some("Engine belum siap.".to_string());
                    for _ in 0..50 {
                        if cx.update(|cx| ProjectStore::global(cx).read(cx).api().is_some()) {
                            err = None;
                            break;
                        }
                        cx.background_executor().timer(std::time::Duration::from_millis(200)).await;
                    }
                    err
                }
            };
            let pending = if wake_err.is_some() { vec![] } else { pending };
            if let Some(e) = wake_err {
                let ok = this.update(cx, |a, _| {
                    if let Some(ar) = a.arena_mut(&aid) {
                        for pp in ar.participants.iter_mut().filter(|x| x.task_id.is_none()) {
                            pp.error = Some(e.clone());
                            errors.push(format!("{}: {e}", pp.display_name()));
                        }
                    }
                });
                if ok.is_err() {
                    return errors;
                }
            }
            for p in pending {
                let req = DelegateRequest {
                    parent_session_id: arena.session_id.clone(),
                    project_id: arena.project_id.clone(),
                    title: arena.title.clone(),
                    brief: brief.clone(),
                    role_id: None,
                    model: Some(p.model_spec()),
                    variant: p.variant.clone(),
                    isolation: None,
                    files: brief_files.clone(),
                    arena: Some(ArenaDelegation {
                        arena_id: aid.clone(),
                        display_name: p.display_name(),
                        instructions: participant_instructions(ports.get(&p.id).copied().unwrap_or(41000)),
                        permission_mode: Some(PARTICIPANT_PERMISSION.into()),
                    }),
                };
                let task = this.update(cx, |_, cx| OrchestratorStore::global(cx).update(cx, |o, cx| o.delegate(req, cx)));
                let Ok(task) = task else { break };
                let res = task.await;
                let ok = this.update(cx, |a, cx| {
                    if let Some(ar) = a.arena_mut(&aid)
                        && let Some(pp) = ar.participants.iter_mut().find(|x| x.id == p.id)
                    {
                        match &res {
                            Ok(r) => {
                                pp.task_id = Some(r.task_id.clone());
                                pp.child_session_id = Some(r.child_session_id.clone());
                                pp.error = None;
                                a.opened.insert(r.child_session_id.clone());
                            }
                            Err(e) => {
                                pp.error = Some(e.clone());
                                errors.push(format!("{}: {e}", p.display_name()));
                            }
                        }
                    }
                    a.changed(cx);
                });
                if ok.is_err() {
                    break;
                }
            }
            this.update(cx, |a, cx| {
                a.starting.remove(&aid);
                // Siaran pertama gagal untuk semua peserta (mis. engine belum siap): kembali ke draft agar prompt
                // berikutnya tetap menjadi prompt pertama, bukan Arena "berjalan" tanpa satu pun peserta.
                if first
                    && let Some(ar) = a.arena_mut(&aid)
                    && ar.participants.iter().all(|p| p.task_id.is_none())
                {
                    ar.status = ArenaStatus::Draft;
                    ar.started_at = None;
                    ar.first_prompt = None;
                    ar.broadcasts = 0;
                    ar.prompts.clear();
                }
                a.changed(cx);
            })
            .ok();
            errors
        })
    }

    /// Arahan khusus ke satu peserta (peserta ditandai "dibantu").
    pub fn send_one(&mut self, arena_id: &str, pid: &str, text: String, files: Vec<FileAttachment>, skill: Option<String>, cx: &mut Context<Self>) -> Result<(), String> {
        let text = text.trim().to_string();
        if text.is_empty() && skill.as_deref().is_none_or(str::is_empty) {
            return Err("Prompt kosong.".into());
        }
        let pdir = self.arena(arena_id).and_then(|a| Self::project_dir(&a.project_id, cx)).unwrap_or_default();
        let (text, shown, skill) = resolve_skill(&pdir, &text, skill)?;
        let arena = self.arena(arena_id).ok_or("Arena tidak ditemukan.")?;
        if arena.status == ArenaStatus::Finished {
            return Err("Arena sudah diselesaikan.".into());
        }
        let p = arena.participants.iter().find(|p| p.id == pid).ok_or("Peserta tidak ditemukan.")?;
        let tid = p.task_id.clone().ok_or("Kirim prompt pertama ke semua peserta dulu.")?;
        let names = file_names(&files);
        OrchestratorStore::global(cx).update(cx, |o, cx| o.send_to_child(&tid, text, files, cx))?;
        if let Some(a) = self.arena_mut(arena_id) {
            a.prompts.push(ArenaPrompt { at: now_ms(), text: shown, to: Some(pid.to_string()), files: names, skill });
            if let Some(pp) = a.participants.iter_mut().find(|p| p.id == pid) {
                pp.assisted = true;
            }
        }
        self.changed(cx);
        Ok(())
    }

    /// Hentikan satu peserta (atau semua bila `pid = None`) yang masih aktif.
    pub fn stop(&mut self, arena_id: &str, pid: Option<&str>, cx: &mut Context<Self>) {
        let Some(arena) = self.arena(arena_id).cloned() else { return };
        let orch = OrchestratorStore::global(cx);
        for p in arena.participants.iter().filter(|p| pid.is_none_or(|x| x == p.id)) {
            let Some(tid) = p.task_id.clone() else { continue };
            let active = orch.read(cx).task_by_id(&tid).is_some_and(|t| t.status.is_active());
            if active {
                let _ = orch.update(cx, |o, cx| o.cancel(&tid, cx));
            }
        }
        // Server/watcher yang dijalankan peserta ikut dihentikan: membebaskan memori dan port.
        Self::stop_servers(&arena, pid, cx);
        cx.notify();
    }

    /// Folder worktree peserta (semua, atau satu bila `pid` diisi).
    pub fn worktrees(arena: &Arena, pid: Option<&str>, cx: &App) -> Vec<(String, String)> {
        let Some(orch) = OrchestratorStore::try_global(cx) else { return vec![] };
        let o = orch.read(cx);
        arena
            .participants
            .iter()
            .filter(|p| pid.is_none_or(|x| x == p.id))
            .filter_map(|p| p.task_id.as_ref().and_then(|t| o.task_by_id(t)).and_then(|t| t.worktree).map(|w| (p.id.clone(), w.path)))
            .collect()
    }

    /// Hentikan background job (dev server, watcher) yang berjalan di worktree peserta; kembalikan jumlahnya.
    pub fn stop_servers(arena: &Arena, pid: Option<&str>, cx: &App) -> usize {
        Self::worktrees(arena, pid, cx).iter().map(|(_, w)| crate::shell::jobs_panel::stop_under(w)).sum()
    }

    /// Jalankan ulang evaluasi (diff + cek) peserta.
    pub fn rerun_check(&mut self, arena_id: &str, pid: &str, cx: &mut Context<Self>) {
        let k = (arena_id.to_string(), pid.to_string());
        if self.evaluating.as_ref() != Some(&k) && !self.queue.contains(&k) {
            self.queue.push_back(k);
        }
        self.pump(cx);
        cx.notify();
    }

    /// Ubah perintah cek Arena.
    pub fn set_check_command(&mut self, arena_id: &str, command: String, cx: &mut Context<Self>) {
        if let Some(a) = self.arena_mut(arena_id) {
            a.check_command = command.trim().to_string();
        }
        self.changed(cx);
    }

    /// Pastikan riwayat sesi peserta termuat di `ChatStore` (untuk metrik & langkah terakhir).
    pub fn ensure_open(&mut self, arena_id: &str, cx: &mut Context<Self>) {
        let Some(arena) = self.arena(arena_id).cloned() else { return };
        let orch = OrchestratorStore::global(cx);
        let chat = ChatStore::global(cx);
        let mut need = vec![];
        for p in &arena.participants {
            let Some(sid) = p.child_session_id.clone() else { continue };
            // Riwayat yang dilepas dari memori (`ChatStore::evict_idle`) dibuka ulang agar metrik peserta muncul lagi.
            let evicted = chat.read(cx).is_evicted(&sid);
            if !evicted && (chat.read(cx).sessions.contains_key(&sid) || self.opened.contains(&sid)) {
                continue;
            }
            let dir = p
                .task_id
                .as_ref()
                .and_then(|t| orch.read(cx).task_by_id(t))
                .and_then(|t| t.worktree.map(|w| w.path))
                .or_else(|| Self::project_dir(&arena.project_id, cx));
            if let Some(d) = dir {
                self.opened.insert(sid.clone());
                need.push((d, sid));
            }
        }
        if !need.is_empty() {
            chat.update(cx, |c, cx| {
                for (d, s) in need {
                    c.open(&d, &s, cx);
                }
            });
        }
    }

    /// Metrik sesi peserta dari `ChatStore` (None bila sesi belum termuat).
    pub fn metrics(p: &Participant, cx: &App) -> Option<SessionMetrics> {
        let sid = p.child_session_id.as_ref()?;
        let chat = ChatStore::global(cx);
        let st = chat.read(cx).sessions.get(sid)?;
        Some(session_metrics(&st.messages))
    }

    /// Baris peringkat semua peserta Arena.
    pub fn ranking(&self, arena_id: &str, cx: &App) -> Vec<RankRow> {
        let Some(arena) = self.arena(arena_id) else { return vec![] };
        let orch = OrchestratorStore::try_global(cx);
        let mut rows: Vec<RankRow> = arena
            .participants
            .iter()
            .map(|p| {
                let task: Option<DelegatedTask> = p.task_id.as_ref().and_then(|t| orch.as_ref().and_then(|o| o.read(cx).task_by_id(t)));
                let m = Self::metrics(p, cx).unwrap_or_default();
                let status = task.as_ref().map(|t| t.status).unwrap_or(if p.error.is_some() { TaskStatus::Failed } else { TaskStatus::Pending });
                let work_secs = task
                    .as_ref()
                    .map(|t| ((t.finished_at.unwrap_or_else(now_ms) - t.created_at).max(0.) / 1000.) as u64)
                    .unwrap_or(0);
                // Dihitung dari mulainya tugas peserta itu sendiri (adil bila peserta didaftarkan pada siaran berbeda).
                let started = task.as_ref().map(|t| t.created_at).or(arena.started_at);
                let green_secs = match (p.first_green_at, started) {
                    (Some(g), Some(s)) => Some(((g - s).max(0.) / 1000.) as u64),
                    _ => None,
                };
                RankRow {
                    participant_id: p.id.clone(),
                    name: p.display_name(),
                    provider: p.provider_name.clone(),
                    status,
                    check_ok: p.check.as_ref().map(|c| c.ok),
                    green_secs,
                    work_secs,
                    turns: m.turns,
                    cost: m.cost,
                    diff: p.diff.clone(),
                    assisted: p.assisted,
                }
            })
            .collect();
        rank(&mut rows);
        rows
    }

    /// Total biaya peserta yang diketahui (USD) dan apakah ada peserta tanpa data biaya.
    pub fn total_cost(&self, arena_id: &str, cx: &App) -> (f64, bool) {
        let Some(arena) = self.arena(arena_id) else { return (0., false) };
        let mut total = 0.;
        let mut unknown = false;
        for p in arena.participants.iter().filter(|p| p.child_session_id.is_some()) {
            match Self::metrics(p, cx).and_then(|m| m.cost) {
                Some(c) => total += c,
                None => unknown = true,
            }
        }
        (total, unknown)
    }

    /// Apakah ada peserta yang masih aktif (berjalan/menunggu/didaftarkan).
    pub fn any_active(&self, arena_id: &str, cx: &App) -> bool {
        if self.starting.contains(arena_id) {
            return true;
        }
        let Some(arena) = self.arena(arena_id) else { return false };
        let Some(orch) = OrchestratorStore::try_global(cx) else { return false };
        let o = orch.read(cx);
        arena.participants.iter().any(|p| p.task_id.as_ref().and_then(|t| o.task_by_id(t)).is_some_and(|t| t.status.is_active()))
    }

    /// Selesaikan Arena: gabungkan pemenang (worktree peserta lain dibuang), simpan semua, atau buang semua.
    pub fn finish(&mut self, arena_id: &str, outcome: ArenaOutcome, cx: &mut Context<Self>) -> Task<Result<String, String>> {
        let Some(arena) = self.arena(arena_id).cloned() else {
            return Task::ready(Err("Arena tidak ditemukan.".into()));
        };
        if self.any_active(arena_id, cx) {
            return Task::ready(Err("Masih ada peserta yang bekerja. Hentikan semua dulu.".into()));
        }
        let task_of = |pid: &str| arena.participants.iter().find(|p| p.id == pid).and_then(|p| p.task_id.clone());
        let others: Vec<String> = match &outcome {
            ArenaOutcome::Merged { participant } => arena.participants.iter().filter(|p| &p.id != participant).filter_map(|p| p.task_id.clone()).collect(),
            ArenaOutcome::Discarded => arena.participants.iter().filter_map(|p| p.task_id.clone()).collect(),
            ArenaOutcome::Kept => vec![],
        };
        let winner = match &outcome {
            ArenaOutcome::Merged { participant } => match task_of(participant) {
                Some(t) => Some(t),
                None => return Task::ready(Err("Pemenang belum punya hasil untuk digabung.".into())),
            },
            _ => None,
        };
        let aid = arena_id.to_string();
        // Server yang masih berjalan mengunci berkas di worktree (penghapusan gagal) dan memakan memori.
        let stopped = Self::stop_servers(&arena, None, cx);
        cx.spawn(async move |this, cx| {
            if stopped > 0 {
                cx.background_executor().timer(Duration::from_millis(800)).await;
            }
            let mut notes: Vec<String> = vec![];
            let winner_rm = winner.clone();
            if let Some(tid) = winner {
                let merge = this.update(cx, |_, cx| OrchestratorStore::global(cx).update(cx, |o, cx| o.merge(&tid, cx))).map_err(|e| e.to_string())?;
                let r = merge.await?;
                if !r.merged {
                    let detail = if r.conflicts.is_empty() { r.message.clone() } else { format!("{}\n{}", r.message, r.conflicts.join("\n")) };
                    return Err(format!("Gabung gagal, Arena belum diselesaikan.\n{detail}"));
                }
                notes.push(r.message);
                // Worktree pemenang sudah tergabung: dihapus dengan aman (tanpa paksa) di `cleanup`.
            }
            let cleanup = Self::cleanup(&this, winner_rm, others, cx).await;
            this.update(cx, |a, cx| {
                if let Some(ar) = a.arena_mut(&aid) {
                    ar.status = ArenaStatus::Finished;
                    ar.outcome = Some(outcome.clone());
                    ar.cleanup_errors = cleanup.clone();
                }
                a.changed(cx);
            })
            .map_err(|e| e.to_string())?;
            if !cleanup.is_empty() {
                return Err(format!("{}\n{}", cleanup_summary(cleanup.len()), cleanup.join("\n")));
            }
            Ok(notes.join("\n"))
        })
    }

    /// Hapus worktree pemenang (aman, sudah tergabung) dan buang worktree lain; kembalikan pesan kegagalan.
    async fn cleanup(this: &gpui::WeakEntity<Self>, winner: Option<String>, others: Vec<String>, cx: &mut gpui::AsyncApp) -> Vec<String> {
        let mut errs = vec![];
        if let Some(tid) = winner
            && let Ok(rm) = this.update(cx, |_, cx| OrchestratorStore::global(cx).update(cx, |o, cx| o.remove_worktree(&tid, cx)))
            && let Err(e) = rm.await
        {
            errs.push(e);
        }
        for tid in others {
            let Ok(t) = this.update(cx, |_, cx| OrchestratorStore::global(cx).update(cx, |o, cx| o.discard_worktree(&tid, cx))) else { break };
            if let Err(e) = t.await {
                errs.push(e);
            }
        }
        errs
    }

    /// Ulangi pembersihan worktree yang tertinggal setelah Arena diselesaikan.
    pub fn retry_cleanup(&mut self, arena_id: &str, cx: &mut Context<Self>) -> Task<Result<(), String>> {
        let Some(arena) = self.arena(arena_id).cloned() else {
            return Task::ready(Err("Arena tidak ditemukan.".into()));
        };
        let orch = OrchestratorStore::global(cx);
        let with_wt = |p: &Participant| p.task_id.clone().filter(|t| orch.read(cx).task_by_id(t).is_some_and(|t| t.worktree.is_some()));
        let (winner, others): (Option<String>, Vec<String>) = match &arena.outcome {
            Some(ArenaOutcome::Merged { participant }) => (
                arena.participants.iter().find(|p| &p.id == participant).and_then(with_wt),
                arena.participants.iter().filter(|p| &p.id != participant).filter_map(with_wt).collect(),
            ),
            Some(ArenaOutcome::Discarded) => (None, arena.participants.iter().filter_map(with_wt).collect()),
            _ => (None, vec![]),
        };
        let aid = arena_id.to_string();
        let stopped = Self::stop_servers(&arena, None, cx);
        cx.spawn(async move |this, cx| {
            if stopped > 0 {
                cx.background_executor().timer(Duration::from_millis(800)).await;
            }
            let errs = Self::cleanup(&this, winner, others, cx).await;
            this.update(cx, |a, cx| {
                if let Some(ar) = a.arena_mut(&aid) {
                    ar.cleanup_errors = errs.clone();
                }
                a.changed(cx);
            })
            .map_err(|e| e.to_string())?;
            if errs.is_empty() { Ok(()) } else { Err(errs.join("\n")) }
        })
    }

    // ---------- Pengamat ----------

    fn on_changed(&mut self, cx: &mut Context<Self>) {
        let Some(orch) = OrchestratorStore::try_global(cx) else { return };
        let mut to_queue = vec![];
        let mut dirty = false;
        {
            let o = orch.read(cx);
            for a in self.arenas.iter_mut().filter(|a| a.status == ArenaStatus::Running) {
                for p in a.participants.iter_mut() {
                    let Some(t) = p.task_id.as_ref().and_then(|t| o.task_by_id(t)) else { continue };
                    if !matches!(t.status, TaskStatus::Done | TaskStatus::Failed) || t.worktree.is_none() {
                        continue;
                    }
                    if t.finished_at.is_some() && p.evaluated_at != t.finished_at {
                        p.evaluated_at = t.finished_at;
                        to_queue.push((a.id.clone(), p.id.clone()));
                        dirty = true;
                    }
                }
            }
        }
        for k in to_queue {
            if self.evaluating.as_ref() != Some(&k) && !self.queue.contains(&k) {
                self.queue.push_back(k);
            }
        }
        if dirty {
            self.save();
        }
        self.pump(cx);
        cx.notify();
    }

    /// Hentikan peserta aktif bila total biaya yang diketahui mencapai anggaran.
    fn enforce_budgets(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.arenas.iter().filter(|a| a.status == ArenaStatus::Running && a.budget_usd.is_some() && !a.budget_hit).map(|a| a.id.clone()).collect();
        for id in ids {
            let costs: Vec<Option<f64>> = self.arena(&id).map(|a| a.participants.iter().map(|p| Self::metrics(p, cx).and_then(|m| m.cost)).collect()).unwrap_or_default();
            let budget = self.arena(&id).and_then(|a| a.budget_usd);
            if !over_budget(&costs, budget) {
                continue;
            }
            let orch = OrchestratorStore::global(cx);
            let mut stop = vec![];
            if let Some(a) = self.arena_mut(&id) {
                a.budget_hit = true;
                for p in a.participants.iter_mut() {
                    if let Some(tid) = &p.task_id
                        && orch.read(cx).task_by_id(tid).is_some_and(|t| t.status.is_active())
                    {
                        p.budget_stopped = true;
                        stop.push(tid.clone());
                    }
                }
            }
            for tid in stop {
                let _ = orch.update(cx, |o, cx| o.cancel(&tid, cx));
            }
            self.changed(cx);
        }
    }

    /// Jalankan evaluasi berikutnya di antrean (satu per satu).
    fn pump(&mut self, cx: &mut Context<Self>) {
        if self.evaluating.is_some() {
            return;
        }
        let Some((aid, pid)) = self.queue.pop_front() else { return };
        let Some(arena) = self.arena(&aid).cloned() else { return self.pump(cx) };
        let Some(p) = arena.participants.iter().find(|p| p.id == pid).cloned() else { return self.pump(cx) };
        let task = p.task_id.as_ref().and_then(|t| OrchestratorStore::try_global(cx).and_then(|o| o.read(cx).task_by_id(t)));
        let Some(wt) = task.as_ref().and_then(|t| t.worktree.clone()) else { return self.pump(cx) };
        let done = task.as_ref().is_some_and(|t| t.status == TaskStatus::Done);
        let command = arena.check_command.clone();
        self.evaluating = Some((aid.clone(), pid.clone()));
        cx.notify();
        let work = cx.background_spawn(async move {
            let dir = PathBuf::from(&wt.path);
            let diff = worktree_diff(&dir, &wt.base).ok();
            let check = (!command.is_empty() && done).then(|| run_check(&dir, &command, CHECK_TIMEOUT));
            (diff, check)
        });
        cx.spawn(async move |this, cx| {
            let (diff, check) = work.await;
            this.update(cx, |a, cx| {
                if let Some(pp) = a.arena_mut(&aid).and_then(|ar| ar.participants.iter_mut().find(|x| x.id == pid)) {
                    if diff.is_some() {
                        pp.diff = diff;
                    }
                    if let Some(c) = check {
                        if c.ok && pp.first_green_at.is_none() {
                            pp.first_green_at = Some(now_ms());
                        }
                        pp.check = Some(c);
                    }
                }
                a.evaluating = None;
                a.changed(cx);
                a.pump(cx);
            })
            .ok();
        })
        .detach();
    }
}

// =============================================================================
// Unit test
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{MessageInfo, MessagePart, TokenUsage, ToolState, ToolStatus};

    fn np(p: &str, m: &str) -> NewParticipant {
        NewParticipant { model: ModelRef { provider_id: p.into(), model_id: m.into() }, variant: None, name: m.into(), provider_name: p.into() }
    }

    fn tmp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("zandor-arena-{name}-{}", new_id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn validasi_arena_baru() {
        assert!(validate_new("", &[np("a", "b"), np("c", "d")]).is_err());
        assert!(validate_new("x", &[np("a", "b")]).is_err());
        let seven: Vec<_> = (0..7).map(|n| np("a", &format!("m{n}"))).collect();
        assert!(validate_new("x", &seven).is_err());
        assert!(validate_new("x", &[np("a", "b"), np("", "d")]).is_err());
        assert!(validate_new(&"j".repeat(MAX_TITLE_CHARS + 1), &[np("a", "b"), np("c", "d")]).is_err());
        assert_eq!(validate_new("  Landing   page ", &[np("a", "b"), np("a", "b")]).unwrap(), "Landing page");
    }

    #[test]
    fn serde_arena_sesuai_kontrak() {
        let a = Arena {
            id: "ar-1".into(),
            project_id: "p".into(),
            session_id: "s".into(),
            title: "T".into(),
            created_at: 1.,
            budget_usd: Some(2.5),
            check_command: "cargo test".into(),
            participants: vec![Participant { id: "p1".into(), provider_id: "x".into(), model_id: "y".into(), assisted: true, ..Default::default() }],
            status: ArenaStatus::Running,
            outcome: Some(ArenaOutcome::Merged { participant: "p1".into() }),
            ..Default::default()
        };
        let v = serde_json::to_value(&a).unwrap();
        assert_eq!(v["budgetUsd"], 2.5);
        assert_eq!(v["checkCommand"], "cargo test");
        assert_eq!(v["status"], "running");
        assert_eq!(v["outcome"]["action"], "merged");
        assert_eq!(v["participants"][0]["assisted"], true);
        let back: Arena = serde_json::from_value(v).unwrap();
        assert_eq!(back, a);
        // Berkas lama/minimal tetap terbaca.
        let min: Arena = serde_json::from_str(r#"{"id":"a","projectId":"p","sessionId":"s","title":"t","createdAt":0,"participants":[]}"#).unwrap();
        assert_eq!(min.status, ArenaStatus::Draft);
    }

    #[test]
    fn numstat_dan_ringkasan() {
        let d = parse_numstat("10\t2\tsrc/a.rs\n-\t-\timg.png\n3\t0\tb.md\n\n");
        assert_eq!(d, DiffStat { files: 3, added: 13, removed: 2 });
        assert_eq!(summary_line("running 3 tests\n\ntest result: ok. 3 passed\n   \n---\n"), "test result: ok. 3 passed");
        assert_eq!(tail_chars("abcdef", 3), "def");
        assert_eq!(tail_chars("ab", 3), "ab");
    }

    #[test]
    fn anggaran() {
        assert!(!over_budget(&[Some(1.), None], None));
        assert!(!over_budget(&[Some(0.4), Some(0.5)], Some(1.)));
        assert!(over_budget(&[Some(0.6), Some(0.5), None], Some(1.)));
        assert_eq!(parse_budget("").unwrap(), None);
        assert_eq!(parse_budget("1,5").unwrap(), Some(1.5));
        assert_eq!(parse_budget("$2").unwrap(), Some(2.));
        assert!(parse_budget("0").is_err());
        assert!(parse_budget("abc").is_err());
    }

    fn row(id: &str, status: TaskStatus, check: Option<bool>, green: Option<u64>, work: u64, cost: Option<f64>) -> RankRow {
        RankRow { participant_id: id.into(), name: id.into(), provider: "p".into(), status, check_ok: check, green_secs: green, work_secs: work, turns: 1, cost, diff: None, assisted: false }
    }

    #[test]
    fn urutan_peringkat() {
        let mut v = vec![
            row("gagal-cek", TaskStatus::Done, Some(false), None, 10, Some(0.1)),
            row("lolos-lambat", TaskStatus::Done, Some(true), Some(300), 300, Some(0.1)),
            row("tanpa-cek", TaskStatus::Done, None, None, 50, None),
            row("lolos-cepat", TaskStatus::Done, Some(true), Some(100), 100, Some(0.5)),
            row("batal", TaskStatus::Cancelled, None, None, 5, None),
        ];
        rank(&mut v);
        let ids: Vec<&str> = v.iter().map(|r| r.participant_id.as_str()).collect();
        assert_eq!(ids, ["lolos-cepat", "lolos-lambat", "tanpa-cek", "batal", "gagal-cek"]);
        let mut b = vec![row("a", TaskStatus::Done, Some(true), Some(100), 100, None), row("b", TaskStatus::Done, Some(true), Some(100), 100, None)];
        b[0].assisted = true;
        rank(&mut b);
        assert_eq!(b[0].participant_id, "b");
        let md = ranking_markdown("Uji", &v);
        assert!(md.contains("## Arena: Uji") && md.contains("| 1 | lolos-cepat · p | done | lolos | 1m 40s |"));
    }

    #[test]
    fn tebak_perintah_cek() {
        let d = tmp_dir("detect");
        assert_eq!(detect_check_command(&d), "");
        std::fs::write(d.join("package.json"), r#"{"scripts":{"build":"x"}}"#).unwrap();
        assert_eq!(detect_check_command(&d), "");
        std::fs::write(d.join("package.json"), r#"{"scripts":{"test":"vitest"}}"#).unwrap();
        assert_eq!(detect_check_command(&d), "npm test");
        std::fs::write(d.join("bun.lock"), "").unwrap();
        assert_eq!(detect_check_command(&d), "bun run test");
        std::fs::write(d.join("Cargo.toml"), "").unwrap();
        assert_eq!(detect_check_command(&d), "cargo test");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn jalankan_cek_lolos_gagal_dan_timeout() {
        let d = tmp_dir("check");
        let ok = run_check(&d, "echo semua lolos", CHECK_TIMEOUT);
        assert!(ok.ok, "{ok:?}");
        assert_eq!(ok.summary, "semua lolos");
        let bad = run_check(&d, "exit 3", CHECK_TIMEOUT);
        assert!(!bad.ok);
        assert_eq!(bad.exit_code, Some(3));
        let slow = if cfg!(windows) { "for /L %i in (1,1,2000000000) do @rem" } else { "sleep 5" };
        let t0 = Instant::now();
        let to = run_check(&d, slow, Duration::from_millis(400));
        assert!(!to.ok && to.timed_out, "{to:?}");
        // Pohon proses ikut dihentikan: tidak menunggu perintah anak selesai sendiri.
        assert!(t0.elapsed() < Duration::from_secs(4), "{:?}", t0.elapsed());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn diff_worktree_termasuk_berkas_baru() {
        let d = tmp_dir("diff");
        let g = |args: &[&str]| crate::core::orchestrator::git_in(&d, args).unwrap();
        g(&["init", "-q"]);
        std::fs::write(d.join("a.txt"), "1\n2\n3\n").unwrap();
        g(&["add", "-A"]);
        g(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "awal"]);
        std::fs::write(d.join("a.txt"), "1\n2\nx\ny\n").unwrap();
        std::fs::write(d.join("baru.txt"), "a\nb\n").unwrap();
        let base = g(&["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
        let st = worktree_diff(&d, &base).unwrap();
        assert_eq!(st, DiffStat { files: 2, added: 4, removed: 1 });
        let _ = std::fs::remove_dir_all(&d);
    }

    fn msg(role: Role, cost: Option<f64>, parts: Vec<PartKind>) -> ChatMessage {
        ChatMessage {
            info: MessageInfo {
                id: new_id(),
                session_id: "s".into(),
                role,
                created: 0.,
                completed: None,
                parent_id: None,
                agent: None,
                provider_id: None,
                variant: None,
                model_id: None,
                finish: None,
                error: None,
                tokens: Some(TokenUsage { input: 10., output: 5., total: 15., ..Default::default() }),
                cost,
            },
            parts: parts.into_iter().map(|k| MessagePart { id: new_id(), message_id: "m".into(), session_id: "s".into(), kind: k }).collect(),
        }
    }

    #[test]
    fn metrik_sesi() {
        let tool = PartKind::Tool {
            tool: "bash".into(),
            call_id: "c".into(),
            state: ToolState { status: ToolStatus::Running, input: serde_json::from_str(r#"{"command":"cargo test"}"#).unwrap(), output: None, error: None, title: None, metadata: None, time: None },
        };
        let v = vec![
            msg(Role::User, None, vec![PartKind::Text { text: "halo".into(), synthetic: false }]),
            msg(Role::Assistant, Some(0.01), vec![PartKind::Text { text: "# Rencana\nlangkah".into(), synthetic: false }]),
            msg(Role::Assistant, None, vec![PartKind::Text { text: "awal".into(), synthetic: false }, tool]),
        ];
        let m = session_metrics(&v);
        assert_eq!(m.turns, 2);
        assert_eq!(m.cost, Some(0.01));
        assert_eq!(m.tokens, 30.);
        assert!(m.last_step.as_deref().unwrap().starts_with("bash"));
        let only = session_metrics(&v[..2]);
        assert_eq!(only.last_step.as_deref(), Some("Rencana"));
        assert_eq!(session_metrics(&v[..1]).cost, None);
    }

    #[test]
    fn tanpa_perubahan_turun_peringkat() {
        let row = |id: &str, check: Option<bool>, files: u32| RankRow {
            participant_id: id.into(),
            name: id.into(),
            provider: String::new(),
            status: TaskStatus::Done,
            check_ok: check,
            green_secs: Some(1),
            work_secs: 1,
            turns: 1,
            cost: None,
            diff: Some(DiffStat { files, added: files, removed: 0 }),
            assisted: false,
        };
        let mut rows = vec![row("kosong", Some(true), 0), row("gagal", Some(false), 1), row("kerja", Some(true), 2)];
        rank(&mut rows);
        let ids: Vec<&str> = rows.iter().map(|r| r.participant_id.as_str()).collect();
        assert_eq!(ids, ["kerja", "kosong", "gagal"]);
    }

    #[test]
    fn path_relatif_worktree() {
        let wt = r"C:\Users\A B\.zandor-worktrees\kasir-dt-1";
        assert_eq!(relative_to_worktree("read · C:/Users/A B/.zandor-worktrees/kasir-dt-1/diskon.js", wt), "read · diskon.js");
        assert_eq!(relative_to_worktree(r"bash · ls c:\users\a b\.zandor-worktrees\kasir-dt-1", wt), "bash · ls .");
        assert_eq!(relative_to_worktree(r"bash · dir C:\Windows", wt), r"bash · dir C:\Windows");
    }

    #[test]
    fn siapkan_git_otomatis() {
        let base = std::env::temp_dir().join(format!("zandor-arena-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("node_modules")).unwrap();
        std::fs::write(base.join("app.js"), "console.log(1)\n").unwrap();
        std::fs::write(base.join("node_modules").join("x.js"), "x").unwrap();
        assert_eq!(git_state(&base), GitState::NoRepo);
        let msg = ensure_git(&base).unwrap();
        assert!(msg.contains("commit awal"), "{msg}");
        assert_eq!(git_state(&base), GitState::Ready);
        let files = super::super::orchestrator::git_in(&base, &["ls-files"]).unwrap();
        assert!(files.contains("app.js") && files.contains(".gitignore") && !files.contains("node_modules"), "{files}");
        // sudah siap: tidak melakukan apa-apa
        assert_eq!(ensure_git(&base).unwrap(), "");
        let _ = std::fs::remove_dir_all(&base);

        // berkas rahasia di repo tanpa .gitignore yang mengabaikannya: ditolak, tidak ada commit
        let b2 = std::env::temp_dir().join(format!("zandor-arena-git2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&b2);
        std::fs::create_dir_all(&b2).unwrap();
        std::fs::write(b2.join(".gitignore"), "").unwrap();
        std::fs::write(b2.join("id_rsa"), "kunci").unwrap();
        assert!(ensure_git(&b2).is_err());
        assert_eq!(git_state(&b2), GitState::NoCommit);
        let _ = std::fs::remove_dir_all(&b2);
    }

    #[test]
    fn port_peserta_unik_dan_stabil() {
        let a = participant_port("arena-1", 0);
        assert_eq!(a, participant_port("arena-1", 0));
        assert_eq!(participant_port("arena-1", 1), a + 1);
        assert!((41000..49000).contains(&a));
        assert!((41000..49000).contains(&participant_port("zzzz", 5)));
        assert!(participant_instructions(a).contains(&a.to_string()));
    }

    #[test]
    fn riwayat_prompt_arena_lama() {
        let mut a = Arena { created_at: 5., first_prompt: Some("buat tombol".into()), ..Default::default() };
        let h = prompt_history(&a);
        assert_eq!(h.len(), 1);
        assert_eq!(h[0].text, "buat tombol");
        assert_eq!(h[0].to, None);
        a.prompts = vec![ArenaPrompt { at: 1., text: "x".into(), to: None, ..Default::default() }, ArenaPrompt { at: 2., text: "y".into(), to: Some("p1".into()), ..Default::default() }];
        assert_eq!(prompt_history(&a).len(), 2);
    }

    #[test]
    fn riwayat_prompt_disusun_dari_sesi() {
        let a = Arena { created_at: 1., started_at: Some(1.), first_prompt: Some("brief".into()), ..Default::default() };
        let sessions = vec![
            ("p1".to_string(), vec![(10., "lanjutkan".to_string()), (20., "khusus p1".to_string())]),
            ("p2".to_string(), vec![(11., "lanjutkan".to_string())]),
        ];
        let h = reconstruct_prompts(&a, &sessions);
        assert_eq!(h.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(), vec!["brief", "lanjutkan", "khusus p1"]);
        assert_eq!(h[1].to, None);
        assert_eq!(h[1].at, 10.);
        assert_eq!(h[2].to.as_deref(), Some("p1"));
    }

    #[test]
    fn skill_di_prompt_arena() {
        let names = vec!["zandor-docx".to_string(), "ui".to_string()];
        assert_eq!(split_skill("/zandor-docx buat laporan", &names), Some(("zandor-docx".into(), "buat laporan")));
        assert_eq!(split_skill("  /ui", &names), Some(("ui".into(), "")));
        assert_eq!(split_skill("/lain halo", &names), None);
        assert_eq!(split_skill("tanpa skill", &names), None);
        let p = skill_prompt("ui", "# UI\nPakai token.", "C:/s/ui", "rapikan tombol");
        assert!(p.contains("<skill name=\"ui\">") && p.contains("Pakai token.") && p.ends_with("rapikan tombol") && p.contains("C:/s/ui"));
        assert!(skill_prompt("ui", "x", "d", " ").ends_with("Jalankan skill ini."));
    }
}
