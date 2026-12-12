//! Mode Orkestrator (ADR-086): agent utama mendelegasikan tugas ke agent anak lintas engine
//! (OpenCode & ACP), dengan isolasi opsional berbasis git worktree (F3).
//!
//! Persistensi (tulis atomik di `<app_data>/orchestrator/`):
//! - `projects/<projectId>.json` — `OrchestratorConfig` per project (termasuk `path` project agar
//!   plugin OpenCode & server MCP ACP yang berjalan di proses terpisah bisa mencocokkan folder).
//! - `tasks.json` — registri `DelegatedTask` + daftar `plainSessions` (sesi biasa di project orkestrator).
#![allow(dead_code)]

use super::chat::message_text;
use super::chat_store::ChatStore;
use super::composer::PERMISSION_MODES;
use super::engine::{ModelOption, ModelRef};
use super::projects::{now_ms, path_key, ProjectStore};
use super::types::{ChatMessage, Role};
use gpui::{App, AppContext, Context, Entity, EventEmitter, Global, Task};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const MAX_BRIEF_CHARS: usize = 20_000;
pub const MAX_TITLE_CHARS: usize = 80;
pub const MAX_RESULT_CHARS: usize = 6_000;
pub const MAX_MESSAGE_CHARS: usize = 20_000;
pub const DEFAULT_MAX_PARALLEL: usize = 4;
pub const MAX_PARALLEL_CAP: usize = 16;

fn default_true() -> bool {
    true
}
fn default_max_parallel() -> usize {
    DEFAULT_MAX_PARALLEL
}

/// Mode kerja sebuah project (ADR-086).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectMode {
    #[default]
    Single,
    Orchestrator,
}

/// Mode isolasi direktori kerja untuk tugas agent anak.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Isolation {
    #[default]
    Shared,
    Worktree,
}

impl Isolation {
    pub fn parse_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "shared" => Some(Self::Shared),
            "worktree" => Some(Self::Worktree),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Shared => "shared",
            Self::Worktree => "worktree",
        }
    }
}

/// Status siklus hidup tugas delegasi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    #[default]
    Pending,
    Running,
    Waiting,
    Done,
    Failed,
    Cancelled,
}

impl TaskStatus {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Pending | Self::Running | Self::Waiting)
    }
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Cancelled)
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Satu peran di roster project orkestrator.
/// `provider_id`/`model_id` kosong berarti mewarisi model sesi induk.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRole {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub provider_id: String,
    #[serde(default)]
    pub model_id: String,
    #[serde(default)]
    pub variant: Option<String>,
    #[serde(default)]
    pub instructions: String,
    #[serde(default)]
    pub permission_mode: Option<String>,
    #[serde(default)]
    pub isolation: Isolation,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl AgentRole {
    /// Model peran bila keduanya terisi; `None` = mewarisi model induk.
    pub fn model_ref(&self) -> Option<ModelRef> {
        let (p, m) = (self.provider_id.trim(), self.model_id.trim());
        (!p.is_empty() && !m.is_empty()).then(|| ModelRef { provider_id: p.into(), model_id: m.into() })
    }
}

/// Konfigurasi orkestrator per project (`<app_data>/orchestrator/projects/<projectId>.json`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrchestratorConfig {
    #[serde(default)]
    pub mode: ProjectMode,
    #[serde(default = "default_max_parallel")]
    pub max_parallel: usize,
    #[serde(default = "default_true")]
    pub allow_any_model: bool,
    #[serde(default = "default_roster")]
    pub roster: Vec<AgentRole>,
    /// Path folder project (disimpan agar plugin OpenCode & server MCP ACP bisa mencocokkan folder).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl Default for OrchestratorConfig {
    fn default() -> Self {
        Self {
            mode: ProjectMode::Single,
            max_parallel: DEFAULT_MAX_PARALLEL,
            allow_any_model: true,
            roster: default_roster(),
            path: None,
        }
    }
}

/// Preset roster bawaan (Planner, Executor, Reviewer, Tester). Model kosong = warisi model induk.
pub fn default_roster() -> Vec<AgentRole> {
    vec![
        AgentRole {
            id: "planner".into(),
            name: "Planner".into(),
            description: "Merancang pendekatan, memecah masalah, dan menyusun rencana kerja tanpa mengubah berkas proyek.".into(),
            provider_id: String::new(),
            model_id: String::new(),
            variant: None,
            instructions: "Anda berperan sebagai Planner. Analisis kebutuhan dan konteks proyek, identifikasi risiko serta ketergantungan, lalu susun rencana langkah demi langkah yang konkret dan dapat diverifikasi. Jangan mengubah berkas kecuali diminta secara eksplisit.".into(),
            permission_mode: None,
            isolation: Isolation::Shared,
            enabled: true,
        },
        AgentRole {
            id: "executor".into(),
            name: "Executor".into(),
            description: "Mengerjakan dan mengeksekusi tugas utama—seperti menulis kode, dokumen, analisis, atau mengubah berkas—sesuai spesifikasi.".into(),
            provider_id: String::new(),
            model_id: String::new(),
            variant: None,
            instructions: "Anda berperan sebagai Executor. Kerjakan tugas secara bersih dan tuntas sesuai spesifikasi serta konvensi proyek. Lakukan pengecekan dasar yang relevan sebelum melapor selesai.".into(),
            permission_mode: Some("auto-edit".into()),
            isolation: Isolation::Shared,
            enabled: true,
        },
        AgentRole {
            id: "reviewer".into(),
            name: "Reviewer".into(),
            description: "Meninjau perubahan kode, mencari bug, risiko keamanan, dan ketidaksesuaian spesifikasi.".into(),
            provider_id: String::new(),
            model_id: String::new(),
            variant: None,
            instructions: "Anda berperan sebagai Reviewer. Tinjau kode secara kritis untuk menemukan bug, kasus tepi, masalah keamanan, atau penyimpangan dari spesifikasi. Berikan temuan spesifik beserta jalur berkas dan nomor baris tanpa mengubah kode kecuali diminta.".into(),
            permission_mode: None,
            isolation: Isolation::Shared,
            enabled: true,
        },
        AgentRole {
            id: "tester".into(),
            name: "Tester".into(),
            description: "Menulis dan menjalankan tes, memverifikasi kasus tepi, dan melaporkan hasil uji.".into(),
            provider_id: String::new(),
            model_id: String::new(),
            variant: None,
            instructions: "Anda berperan sebagai Tester. Tulis atau jalankan tes otomatis untuk memverifikasi perilaku normal dan kasus tepi. Laporkan perintah yang dijalankan beserta jumlah lulus/gagal secara jujur.".into(),
            permission_mode: Some("auto-safe".into()),
            isolation: Isolation::Shared,
            enabled: true,
        },
    ]
}

/// Informasi worktree git yang dibuat untuk tugas berisolasi `worktree` (F3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeInfo {
    pub path: String,
    pub branch: String,
    pub base: String,
}

/// Satu tugas yang didelegasikan ke agent anak (`<app_data>/orchestrator/tasks.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DelegatedTask {
    pub id: String,
    pub parent_session_id: String,
    pub child_session_id: String,
    pub project_id: String,
    pub role_id: String,
    #[serde(default)]
    pub role_name: String,
    pub title: String,
    pub brief: String,
    #[serde(default)]
    pub provider_id: String,
    #[serde(default)]
    pub model_id: String,
    #[serde(default)]
    pub variant: Option<String>,
    #[serde(default)]
    pub isolation: Isolation,
    #[serde(default)]
    pub worktree: Option<WorktreeInfo>,
    #[serde(default)]
    pub status: TaskStatus,
    #[serde(default)]
    pub result: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub created_at: f64,
    #[serde(default)]
    pub finished_at: Option<f64>,
    #[serde(default)]
    pub delivered: bool,
    #[serde(default)]
    pub merged: bool,
    /// Override mode izin sesi anak (dipulihkan ke `ChatStore` setelah aplikasi dimulai ulang).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
    /// Waktu prompt terakhir dikirim ke anak (brief / `agent_send`): selesai baru diakui bila ada balasan asisten
    /// sesudahnya, karena status `idle` bisa datang sebelum engine memulai giliran (mis. instance worktree baru).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompted_at: Option<f64>,
    /// Tugas milik peserta Arena (ADR-090): hasilnya tidak dikirim ke sesi induk (sesi Arena hanya wadah grid).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arena_id: Option<String>,
}

impl DelegatedTask {
    /// Nama peran untuk ditampilkan di kartu/blok hasil (fallback ke `role_id` bila kosong).
    pub fn display_role(&self) -> &str {
        if !self.role_name.trim().is_empty() {
            &self.role_name
        } else if !self.role_id.trim().is_empty() {
            &self.role_id
        } else {
            "Agent"
        }
    }

    pub fn model_ref(&self) -> Option<ModelRef> {
        let (p, m) = (self.provider_id.trim(), self.model_id.trim());
        (!p.is_empty() && !m.is_empty()).then(|| ModelRef { provider_id: p.into(), model_id: m.into() })
    }
}

/// Permintaan delegasi tugas baru (input untuk [`OrchestratorStore::delegate`]).
#[derive(Clone, Debug)]
pub struct DelegateRequest {
    pub parent_session_id: String,
    pub project_id: String,
    pub title: String,
    pub brief: String,
    pub role_id: Option<String>,
    /// Format `provider/model` (opsional; menimpa model peran bila `allowAnyModel` aktif atau cocok roster).
    pub model: Option<String>,
    pub variant: Option<String>,
    pub isolation: Option<Isolation>,
    /// Lampiran prompt pertama (gambar/berkas), dikirim bersama brief.
    pub files: Vec<crate::core::attachments::FileAttachment>,
    /// Jalur internal Arena (ADR-090), hanya disetel dari Rust (`ArenaStore`), tidak pernah dari alat agent:
    /// melewati syarat mode orkestrator/sesi utama/roster, isolasi selalu worktree, hasil tidak dikirim ke induk.
    pub arena: Option<ArenaDelegation>,
}

/// Data tambahan delegasi peserta Arena.
#[derive(Clone, Debug)]
pub struct ArenaDelegation {
    pub arena_id: String,
    /// Nama tampilan peserta (nama model) untuk judul sesi anak & kartu.
    pub display_name: String,
    /// Instruksi tambahan (aturan Arena) sebelum `## Tugas`.
    pub instructions: String,
    pub permission_mode: Option<String>,
}

/// Hasil langsung [`OrchestratorStore::delegate`] (asinkron; tidak menunggu anak selesai).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DelegateResult {
    pub task_id: String,
    pub child_session_id: String,
    pub status: TaskStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worktree: Option<WorktreeInfo>,
    /// Peringatan untuk agent utama (mis. worktree bercabang dari HEAD sementara project punya perubahan belum di-commit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// Hasil [`OrchestratorStore::send_to_child`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendToChildOutcome {
    pub task_id: String,
    pub child_session_id: String,
    pub queued: bool,
    pub status: TaskStatus,
}

/// Hasil [`OrchestratorStore::merge`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MergeOutcome {
    pub task_id: String,
    pub merged: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<String>,
    pub message: String,
}

/// Event perubahan state pada [`OrchestratorStore`].
#[derive(Clone, Copy, Debug)]
pub enum OrchestratorEvent {
    Changed,
}

// =============================================================================
// Validasi, brief, hasil, dan format pesan bangun induk (fungsi murni)
// =============================================================================

/// Parse spesifikasi model `provider/model`. Menolak string kosong atau mengandung spasi/karakter kontrol.
pub fn parse_model_spec(spec: &str) -> Option<ModelRef> {
    let s = spec.trim();
    if s.is_empty() || s.len() > 200 || s.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let (p, m) = s.split_once('/')?;
    if p.is_empty() || m.is_empty() {
        return None;
    }
    Some(ModelRef { provider_id: p.to_string(), model_id: m.to_string() })
}

/// Validasi judul dan brief untuk `agent_delegate`.
pub fn validate_delegate_input(title: &str, brief: &str) -> Result<(String, String), String> {
    let title = title.trim();
    let brief = brief.trim();
    if title.is_empty() {
        return Err("title wajib diisi.".into());
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(format!("title terlalu panjang (maks {MAX_TITLE_CHARS} karakter)."));
    }
    if brief.is_empty() {
        return Err("brief wajib diisi.".into());
    }
    if brief.chars().count() > MAX_BRIEF_CHARS {
        return Err(format!("brief terlalu panjang (maks {MAX_BRIEF_CHARS} karakter)."));
    }
    Ok((title.to_string(), brief.to_string()))
}

/// Validasi pesan lanjutan untuk `agent_send`.
pub fn validate_child_message(message: &str) -> Result<String, String> {
    let m = message.trim();
    if m.is_empty() {
        return Err("message wajib diisi.".into());
    }
    if m.chars().count() > MAX_MESSAGE_CHARS {
        return Err(format!("message terlalu panjang (maks {MAX_MESSAGE_CHARS} karakter)."));
    }
    Ok(m.to_string())
}

/// Cek apakah `model` ada di daftar model yang tersedia (`EngineApi::list_models()`, sudah mencakup OpenCode + ACP).
pub fn find_available_model<'a>(available: &'a [ModelOption], model: &ModelRef) -> Option<&'a ModelOption> {
    available.iter().find(|o| o.provider_id == model.provider_id && o.model_id == model.model_id)
}

/// Susun prompt/brief lengkap untuk agent anak sesuai urutan ADR-086:
/// instruksi peran + `## Tugas` (brief) + aturan tetap (tutup dengan `## Hasil`).
pub fn build_child_brief(role_instructions: &str, brief: &str, worktree: Option<&WorktreeInfo>) -> String {
    let mut parts: Vec<String> = Vec::new();
    let instr = role_instructions.trim();
    if !instr.is_empty() {
        parts.push(instr.to_string());
    }
    parts.push(format!("## Tugas\n{}", brief.trim()));
    if let Some(wt) = worktree {
        parts.push(format!(
            "## Lingkungan Worktree\nAnda bekerja di worktree git terisolasi (`{}`) pada branch `{}` (basis `{}`). Semua perubahan kode lakukan di direktori kerja ini.",
            wt.path, wt.branch, wt.base
        ));
    }
    parts.push(
        "## Aturan Kerja\n\
        - Kerjakan hanya lingkup tugas di atas secara tuntas; jangan melebar ke hal yang tidak diminta.\n\
        - Anda adalah agent anak: JANGAN mendelegasikan tugas ke agent lain.\n\
        - Simpan seluruh berkas hasil kerja di folder kerja sesi ini.\n\
        - Akhiri jawaban akhir Anda dengan bagian `## Hasil` yang memuat secara ringkas: (1) ringkasan pekerjaan, (2) daftar berkas yang dibuat/diubah, dan (3) hal yang belum selesai atau catatan penting (jika ada)."
            .to_string(),
    );
    parts.join("\n\n")
}

/// Potong hasil teks anak maksimal `max_chars` karakter dengan catatan bahwa versi lengkap ada di sesi anak.
pub fn truncate_result(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let note = "\n\n…(dipotong; lihat hasil lengkap di sesi agent anak)";
    let keep = max_chars.saturating_sub(note.chars().count());
    let cut: String = trimmed.chars().take(keep).collect();
    format!("{}{note}", cut.trim_end())
}

/// Ambil teks jawaban asisten terakhir dari riwayat pesan sesi (gabungan pesan asisten berurutan terakhir).
/// Ada balasan asisten yang dimulai sejak `since` (ms epoch; toleransi 2 dtk untuk selisih jam engine).
pub fn has_reply_since(messages: &[ChatMessage], since: f64) -> bool {
    messages.iter().any(|m| m.info.role == Role::Assistant && m.info.created >= since - 2000.0)
}

pub fn extract_last_assistant_text(messages: &[ChatMessage]) -> String {
    let mut chunks: Vec<String> = Vec::new();
    for m in messages.iter().rev() {
        if m.info.role == Role::Assistant {
            let t = message_text(m);
            if !t.trim().is_empty() {
                chunks.push(t.trim().to_string());
            }
        } else if !chunks.is_empty() {
            break;
        }
    }
    chunks.reverse();
    chunks.join("\n\n")
}

fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Format satu atau lebih tugas selesai/gagal menjadi pesan bangun induk:
/// `<agent-result task="dt-…" role="Coder" status="done">…</agent-result>`.
pub fn format_agent_results(tasks: &[&DelegatedTask]) -> String {
    let blocks: Vec<String> = tasks
        .iter()
        .map(|t| {
            let body = match t.status {
                TaskStatus::Failed => {
                    let err = t.error.as_deref().unwrap_or("Galat tidak diketahui.");
                    match t.result.as_deref().filter(|r| !r.trim().is_empty()) {
                        Some(r) => format!("Galat: {err}\n\nKeluaran terakhir:\n{r}"),
                        None => format!("Galat: {err}"),
                    }
                }
                _ => t
                    .result
                    .as_deref()
                    .filter(|r| !r.trim().is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| "(agent anak selesai tanpa keluaran teks)".to_string()),
            };
            let wt_attr = t
                .worktree
                .as_ref()
                .map(|w| format!(" branch=\"{}\"", escape_attr(&w.branch)))
                .unwrap_or_default();
            format!(
                "<agent-result task=\"{}\" role=\"{}\" title=\"{}\" status=\"{}\"{wt_attr}>\n{body}\n</agent-result>",
                escape_attr(&t.id),
                escape_attr(t.display_role()),
                escape_attr(&t.title),
                t.status.as_str(),
            )
        })
        .collect();
    blocks.join("\n\n")
}

/// Hasil deteksi peran sesi dari berkas `<app_data>/orchestrator/` (dipakai blok konteks ACP & tes).
#[derive(Clone, Debug, PartialEq)]
pub enum SessionRole {
    /// Bukan project orkestrator, atau sesi ditandai sebagai sesi biasa.
    Plain,
    /// Sesi utama pada project bermode Orkestrator.
    Main {
        project_id: String,
        config: OrchestratorConfig,
        active_tasks: Vec<DelegatedTask>,
    },
    /// Sesi anak hasil delegasi.
    Child { task: DelegatedTask },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TasksFile {
    #[serde(default = "tasks_file_version")]
    version: u32,
    #[serde(default)]
    tasks: Vec<DelegatedTask>,
    #[serde(default)]
    plain_sessions: Vec<String>,
}

fn tasks_file_version() -> u32 {
    1
}

fn read_tasks_file(path: &Path) -> (Vec<DelegatedTask>, HashSet<String>) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return (vec![], HashSet::new());
    };
    if let Ok(tf) = serde_json::from_str::<TasksFile>(&text) {
        return (tf.tasks, tf.plain_sessions.into_iter().collect());
    }
    if let Ok(arr) = serde_json::from_str::<Vec<DelegatedTask>>(&text) {
        return (arr, HashSet::new());
    }
    (vec![], HashSet::new())
}

fn write_json_atomic<T: Serialize>(path: &Path, val: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("gagal membuat folder {}: {e}", parent.display()))?;
    }
    let body = serde_json::to_string_pretty(val).map_err(|e| format!("gagal serialisasi JSON: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, body).map_err(|e| format!("gagal menulis {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("gagal memindah {} -> {}: {e}", tmp.display(), path.display()))
}

fn safe_file_stem(id: &str) -> String {
    let s: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
    if s.is_empty() { "unknown".into() } else { s }
}

/// Baca berkas `<orchestrator_dir>/projects/*.json` dan `tasks.json` untuk menentukan peran sesi
/// (berjalan di proses terpisah seperti server MCP ACP tanpa membutuhkan state GPUI).
pub fn detect_session_role(orchestrator_dir: &Path, dir: &str, session_id: &str) -> SessionRole {
    let (tasks, plain_sessions) = read_tasks_file(&orchestrator_dir.join("tasks.json"));
    if !session_id.is_empty() {
        if let Some(task) = tasks.iter().find(|t| t.child_session_id == session_id).cloned() {
            return SessionRole::Child { task };
        }
        if plain_sessions.contains(session_id) {
            return SessionRole::Plain;
        }
    }
    let want = path_key(dir);
    if want.is_empty() {
        return SessionRole::Plain;
    }
    let projects_dir = orchestrator_dir.join("projects");
    let Ok(entries) = std::fs::read_dir(&projects_dir) else {
        return SessionRole::Plain;
    };
    for ent in entries.flatten() {
        let p = ent.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        let Ok(cfg) = serde_json::from_str::<OrchestratorConfig>(&text) else { continue };
        if cfg.mode != ProjectMode::Orchestrator {
            continue;
        }
        let Some(cfg_path) = cfg.path.as_deref() else { continue };
        if path_key(cfg_path) == want {
            let project_id = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let active_tasks: Vec<DelegatedTask> = tasks
                .into_iter()
                .filter(|t| t.parent_session_id == session_id && t.status.is_active())
                .collect();
            return SessionRole::Main { project_id, config: cfg, active_tasks };
        }
    }
    SessionRole::Plain
}

/// Susun blok konteks orkestrator untuk sistem prompt (dipakai `core/acp/zandor.rs` dan tes).
pub fn context_block_for_session(orchestrator_dir: &Path, dir: &str, session_id: &str) -> Option<String> {
    match detect_session_role(orchestrator_dir, dir, session_id) {
        SessionRole::Plain => None,
        SessionRole::Child { task } => Some(format!(
            "<zandor-orchestrator-child>\n\
            Anda adalah agent anak untuk tugas \"{}\" (peran: {}, id: {}).\n\
            Kerjakan hanya lingkup tugas yang diberikan di folder kerja Anda. JANGAN memanggil alat delegasi (`agent_delegate`, `agent_roster`, `agent_merge`, dll.) dan jangan mendelegasikan pekerjaan ke agent lain.\n\
            </zandor-orchestrator-child>",
            task.title,
            task.display_role(),
            task.id
        )),
        SessionRole::Main { config, active_tasks, .. } => {
            let mut lines = vec![
                "<zandor-orchestrator>".to_string(),
                "Project ini berjalan dalam **Mode Orkestrator** dan sesi ini adalah **agent utama**.".to_string(),
                format!(
                    "Batas paralel: {} tugas aktif sekaligus. Model bebas di luar roster: {}.",
                    config.max_parallel,
                    if config.allow_any_model { "diizinkan" } else { "hanya model di roster" }
                ),
            ];
            let active_roles: Vec<&AgentRole> = config.roster.iter().filter(|r| r.enabled).collect();
            if !active_roles.is_empty() {
                lines.push("Roster peran aktif:".into());
                for r in active_roles {
                    let model_label = match r.model_ref() {
                        Some(m) => format!("{}/{}", m.provider_id, m.model_id),
                        None => "warisi model induk".into(),
                    };
                    lines.push(format!(
                        "- `{}` ({}): {} [model: {}, isolasi bawaan: {}]",
                        r.id,
                        r.name,
                        r.description,
                        model_label,
                        r.isolation.as_str()
                    ));
                }
            }
            lines.push(
                "Aturan delegasi:\n\
                - Delegasikan hanya bila tugas benar-benar layak dipecah atau dikerjakan paralel (delegasi menambah biaya token). Tugas kecil/langsung kerjakan sendiri.\n\
                - Tulis brief mandiri yang jelas: tujuan, batasan lingkup, berkas terkait, dan format keluaran (agent anak tidak melihat riwayat chat ini).\n\
                - Gunakan `isolation: \"worktree\"` untuk pekerjaan paralel yang mengedit kode agar anak tidak saling menimpa berkas; gabungkan hasilnya lewat `agent_merge` setelah anak selesai.\n\
                - `agent_delegate` bersifat asinkron dan langsung kembali dengan `taskId`. Setelah mendelegasikan, akhiri giliran Anda — JANGAN memanggil `agent_status` berulang-ulang untuk polling karena hasil anak akan dikirim otomatis sebagai `<agent-result>`."
                    .to_string(),
            );
            if !active_tasks.is_empty() {
                lines.push("Tugas anak yang sedang berjalan:".into());
                for t in active_tasks {
                    lines.push(format!("- `{}` [{}] {} — {}", t.id, t.status.as_str(), t.display_role(), t.title));
                }
            }
            lines.push("</zandor-orchestrator>".into());
            Some(lines.join("\n"))
        }
    }
}

// =============================================================================
// F3: Utilitas Git Worktree (tanpa pernah force-delete berkas user)
// =============================================================================

fn run_git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = cmd.output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            "git tidak ditemukan di PATH; pasang Git terlebih dahulu.".to_string()
        } else {
            format!("gagal menjalankan git: {e}")
        }
    })?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if out.status.success() {
        Ok(stdout)
    } else {
        let msg = stderr.trim();
        let msg = if msg.is_empty() { stdout.trim() } else { msg };
        Err(format!("git {} gagal: {msg}", args.first().copied().unwrap_or_default()))
    }
}

/// Apakah `dir` berada di dalam working tree repositori git.
pub fn is_git_repo(dir: &Path) -> bool {
    run_git(dir, &["rev-parse", "--is-inside-work-tree"]).is_ok_and(|s| s.trim() == "true")
}

/// Branch aktif saat ini, atau hash pendek HEAD bila detached.
pub fn current_branch_or_head(dir: &Path) -> Result<String, String> {
    if let Ok(b) = run_git(dir, &["symbolic-ref", "--short", "HEAD"]) {
        let b = b.trim();
        if !b.is_empty() {
            return Ok(b.to_string());
        }
    }
    run_git(dir, &["rev-parse", "--short", "HEAD"]).map(|s| s.trim().to_string())
}

/// Lokasi worktree sesuai ADR-086: `<project>/../.zandor-worktrees/<nama>-<taskId>`.
pub fn worktree_path_for(project_dir: &Path, task_id: &str) -> Result<PathBuf, String> {
    let parent = project_dir.parent().ok_or_else(|| "folder project tidak memiliki direktori induk untuk worktree.".to_string())?;
    let proj_name = project_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project");
    let slug: String = proj_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "project" } else { slug };
    Ok(parent.join(".zandor-worktrees").join(format!("{slug}-{}", safe_file_stem(task_id))))
}

/// Buat git worktree baru untuk tugas `task_id` dari HEAD project.
/// Menolak jujur bila `project_dir` bukan repositori git atau belum punya commit (HEAD).
pub fn create_worktree(project_dir: &Path, task_id: &str) -> Result<WorktreeInfo, String> {
    if !is_git_repo(project_dir) {
        return Err("Isolasi worktree hanya tersedia untuk project yang merupakan repositori Git.".into());
    }
    let base = current_branch_or_head(project_dir).map_err(|_| {
        "Repositori Git belum memiliki commit (HEAD kosong); buat commit awal dulu sebelum memakai isolasi worktree.".to_string()
    })?;
    let wt_path = worktree_path_for(project_dir, task_id)?;
    if let Some(root) = wt_path.parent() {
        std::fs::create_dir_all(root).map_err(|e| format!("gagal membuat folder .zandor-worktrees: {e}"))?;
    }
    let branch = format!("zandor/agent/{}", safe_file_stem(task_id));
    let wt_str = wt_path.to_string_lossy().into_owned();
    run_git(project_dir, &["worktree", "add", "-b", &branch, &wt_str, "HEAD"])?;
    Ok(WorktreeInfo { path: wt_str, branch, base })
}

/// Commit perubahan di worktree (`zandor(agent): <title>`) lalu gabungkan ke branch kerja project
/// dengan `git merge --no-ff`. Bila terjadi konflik, otomatis menjalankan `git merge --abort`
/// dan mengembalikan daftar berkas konflik secara jujur.
pub fn merge_worktree(project_dir: &Path, wt: &WorktreeInfo, task_id: &str, title: &str) -> Result<MergeOutcome, String> {
    let wt_path = Path::new(&wt.path);
    if !wt_path.exists() {
        return Err(format!("Folder worktree tidak ditemukan: {}", wt.path));
    }
    if !is_git_repo(project_dir) {
        return Err("Folder project bukan repositori Git.".into());
    }
    let commit_msg = format!("zandor(agent): {}", title.trim());
    let status = run_git(wt_path, &["status", "--porcelain"])?;
    if !status.trim().is_empty() {
        run_git(wt_path, &["add", "-A"])?;
        if let Err(first_err) = run_git(wt_path, &["commit", "-m", &commit_msg]) {
            // Fallback bila user.name/user.email belum disetel di konfigurasi git lingkungan.
            if first_err.contains("user.name") || first_err.contains("user.email") || first_err.contains("Author identity") {
                run_git(wt_path, &["-c", "user.name=Zandor", "-c", "user.email=zandor@local", "commit", "-m", &commit_msg])?;
            } else {
                return Err(first_err);
            }
        }
    }
    let ahead = run_git(project_dir, &["rev-list", "--count", &format!("HEAD..{}", wt.branch)])
        .map(|s| s.trim().parse::<u64>().unwrap_or(0))
        .unwrap_or(0);
    if ahead == 0 {
        return Ok(MergeOutcome {
            task_id: task_id.to_string(),
            merged: true,
            commit: None,
            conflicts: vec![],
            message: format!("Branch {} tidak memiliki perubahan baru untuk digabung.", wt.branch),
        });
    }
    let merge_msg = format!("zandor(agent): gabung {}", title.trim());
    let merge_res = run_git(project_dir, &["merge", "--no-ff", &wt.branch, "-m", &merge_msg]).or_else(|e| {
        if e.contains("user.name") || e.contains("user.email") || e.contains("Author identity") {
            run_git(project_dir, &["-c", "user.name=Zandor", "-c", "user.email=zandor@local", "merge", "--no-ff", &wt.branch, "-m", &merge_msg])
        } else {
            Err(e)
        }
    });
    match merge_res {
        Ok(_) => {
            let commit = run_git(project_dir, &["rev-parse", "--short", "HEAD"]).ok().map(|s| s.trim().to_string());
            Ok(MergeOutcome {
                task_id: task_id.to_string(),
                merged: true,
                commit,
                conflicts: vec![],
                message: format!("Berhasil menggabungkan branch {} ke branch kerja project.", wt.branch),
            })
        }
        Err(err) => {
            let conflicts: Vec<String> = run_git(project_dir, &["diff", "--name-only", "--diff-filter=U"])
                .unwrap_or_default()
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(String::from)
                .collect();
            if !conflicts.is_empty() {
                let _ = run_git(project_dir, &["merge", "--abort"]);
                return Ok(MergeOutcome {
                    task_id: task_id.to_string(),
                    merged: false,
                    commit: None,
                    message: format!("Merge dibatalkan karena konflik pada {} berkas: {}", conflicts.len(), conflicts.join(", ")),
                    conflicts,
                });
            }
            Err(err)
        }
    }
}

/// Hapus worktree git secara aman (TANPA `--force` — tidak pernah menghapus paksa berkas user yang belum di-commit).
pub fn remove_git_worktree(project_dir: &Path, wt: &WorktreeInfo) -> Result<(), String> {
    if Path::new(&wt.path).exists() {
        run_git(project_dir, &["worktree", "remove", &wt.path]).map_err(|e| {
            format!("Gagal menghapus worktree secara aman (mungkin masih ada perubahan belum di-commit): {e}")
        })?;
    } else {
        let _ = run_git(project_dir, &["worktree", "prune"]);
    }
    // Hapus branch hanya jika aman (`-d`, bukan `-D`, agar tidak membuang commit yang belum digabung).
    let _ = run_git(project_dir, &["branch", "-d", &wt.branch]);
    Ok(())
}

/// Jalankan git (dipakai modul Arena untuk statistik diff di worktree peserta).
pub(crate) fn git_in(dir: &Path, args: &[&str]) -> Result<String, String> {
    run_git(dir, args)
}

/// Buang worktree peserta Arena beserta branch-nya (ADR-090, "Buang semua" setelah konfirmasi pengguna).
/// Berbeda dengan [`remove_git_worktree`], ini memakai `--force` karena isinya hasil kerja agent yang memang dipilih
/// untuk dibuang. Pengaman: hanya worktree yang lokasinya persis buatan Zandor untuk `task_id` dan branch `zandor/agent/…`.
pub fn discard_git_worktree(project_dir: &Path, wt: &WorktreeInfo, task_id: &str) -> Result<(), String> {
    let expected = worktree_path_for(project_dir, task_id)?;
    if path_key(&expected.to_string_lossy()) != path_key(&wt.path) {
        return Err(format!("Menolak membuang folder di luar lokasi worktree Zandor: {}", wt.path));
    }
    if !wt.branch.starts_with("zandor/agent/") {
        return Err(format!("Menolak menghapus branch yang bukan milik agent Zandor: {}", wt.branch));
    }
    let dir = Path::new(&wt.path);
    let mut leftover = None;
    if dir.exists()
        && let Err(e) = run_git(project_dir, &["worktree", "remove", "--force", &wt.path])
    {
        // Folder bisa terkunci sebentar oleh proses yang baru selesai memakainya (perintah cek, pemantau berkas engine):
        // git sudah mengosongkan isinya tetapi gagal menghapus folder. Coba ulang beberapa kali.
        leftover = Some(e);
        for _ in 0..8 {
            std::thread::sleep(std::time::Duration::from_millis(750));
            if !dir.exists() || std::fs::remove_dir_all(dir).is_ok() {
                leftover = None;
                break;
            }
        }
    }
    let _ = run_git(project_dir, &["worktree", "prune"]);
    let _ = run_git(project_dir, &["branch", "-D", &wt.branch]);
    match leftover {
        Some(e) if dir.exists() => Err(format!("Branch dihapus, tetapi folder {} masih dipakai proses lain; hapus nanti. ({e})", wt.path)),
        _ => Ok(()),
    }
}

// =============================================================================
// OrchestratorStore (GPUI Global Entity)
// =============================================================================

struct OrchestratorHandle(Entity<OrchestratorStore>);
impl Global for OrchestratorHandle {}

impl EventEmitter<OrchestratorEvent> for OrchestratorStore {}

pub struct OrchestratorStore {
    root: PathBuf,
    configs: HashMap<String, OrchestratorConfig>,
    tasks: Vec<DelegatedTask>,
    plain_sessions: HashSet<String>,
    /// Anak yang sudah terlihat berjalan / baru dikirim prompt (mencegah salah deteksi idle sebelum giliran mulai).
    was_busy: HashSet<String>,
    /// Tugas `running`/`waiting`/`pending` yang dimuat dari disk saat start dan perlu dievaluasi ulang bila sudah idle.
    reconcile_pending: HashSet<String>,
    /// Jumlah panggilan `delegate` yang sedang in-flight per `parent_session_id` (penjaga `maxParallel` anti-race).
    inflight_by_parent: HashMap<String, usize>,
    /// Penjaga agar sesi tidak dipanggil `ChatStore::open` berulang saat sedang dimuat.
    opening: HashSet<String>,
    /// Sesi anak worktree yang sedang/sudah dicoba dimasukkan ke daftar sesi project (anti-ulang).
    adopting: HashSet<String>,
    /// Penjaga anti re-entrancy pada `sync_from_chat`.
    syncing: bool,
}

impl OrchestratorStore {
    /// Inisialisasi global `OrchestratorStore` dari `<app_data>/orchestrator`, muat konfigurasi & tugas tersimpan,
    /// lalu pasang observer pada `ChatStore` dan `ProjectStore` (harus dipanggil setelah keduanya diinisialisasi).
    pub fn init(root: PathBuf, cx: &mut App) -> Entity<Self> {
        let mut configs = HashMap::new();
        let projects_dir = root.join("projects");
        if let Ok(entries) = std::fs::read_dir(&projects_dir) {
            for ent in entries.flatten() {
                let p = ent.path();
                if p.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else { continue };
                if let Ok(text) = std::fs::read_to_string(&p)
                    && let Ok(cfg) = serde_json::from_str::<OrchestratorConfig>(&text)
                {
                    configs.insert(stem.to_string(), cfg);
                }
            }
        }
        let (tasks, plain_sessions) = read_tasks_file(&root.join("tasks.json"));
        let reconcile_pending: HashSet<String> = tasks
            .iter()
            .filter(|t| t.status.is_active())
            .map(|t| t.id.clone())
            .collect();
        let entity = cx.new(|_| Self {
            root,
            configs,
            tasks,
            plain_sessions,
            was_busy: HashSet::new(),
            reconcile_pending,
            inflight_by_parent: HashMap::new(),
            opening: HashSet::new(),
            adopting: HashSet::new(),
            syncing: false,
        });
        cx.set_global(OrchestratorHandle(entity.clone()));

        // Pulihkan override model & izin anak di ChatStore serta sinkronkan path project.
        let chat = ChatStore::global(cx);
        let projects = ProjectStore::global(cx);
        entity.update(cx, |o, cx| {
            o.restore_overrides_to_chat(cx);
            o.sync_project_paths_from_store(cx);
        });

        // Amati perubahan ChatStore (status sibuk→idle, galat, izin/pertanyaan, engine ready).
        let weak = entity.downgrade();
        cx.observe(&chat, move |_, cx| {
            if let Some(orch) = weak.upgrade() {
                orch.update(cx, |o, cx| o.on_chat_changed(cx));
            }
        })
        .detach();

        // Amati perubahan ProjectStore (path project baru/berubah, engine ready).
        let weak2 = entity.downgrade();
        cx.observe(&projects, move |_, cx| {
            if let Some(orch) = weak2.upgrade() {
                orch.update(cx, |o, cx| {
                    o.sync_project_paths_from_store(cx);
                    o.reconcile_after_restart(cx);
                    o.adopt_worktree_sessions(cx);
                });
            }
        })
        .detach();

        entity
    }

    /// Ambil entitas global `OrchestratorStore`.
    pub fn global(cx: &App) -> Entity<Self> {
        cx.global::<OrchestratorHandle>().0.clone()
    }

    /// Ambil entitas global `OrchestratorStore` bila sudah diinisialisasi.
    pub fn try_global(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<OrchestratorHandle>().map(|h| h.0.clone())
    }

    fn emit_changed(&self, cx: &mut Context<Self>) {
        cx.emit(OrchestratorEvent::Changed);
        cx.notify();
    }

    fn project_config_path(&self, project_id: &str) -> PathBuf {
        self.root.join("projects").join(format!("{}.json", safe_file_stem(project_id)))
    }

    fn save_config(&self, project_id: &str, cfg: &OrchestratorConfig) {
        if let Err(e) = write_json_atomic(&self.project_config_path(project_id), cfg) {
            eprintln!("[zandor] gagal menyimpan config orkestrator {project_id}: {e}");
        }
    }

    fn save_tasks(&self) {
        let mut plain: Vec<String> = self.plain_sessions.iter().cloned().collect();
        plain.sort();
        let data = TasksFile { version: 1, tasks: self.tasks.clone(), plain_sessions: plain };
        if let Err(e) = write_json_atomic(&self.root.join("tasks.json"), &data) {
            eprintln!("[zandor] gagal menyimpan tasks.json orkestrator: {e}");
        }
    }

    fn sync_project_paths_from_store(&mut self, cx: &mut Context<Self>) {
        let projs: Vec<(String, String)> = ProjectStore::global(cx)
            .read(cx)
            .projects
            .iter()
            .map(|p| (p.id.clone(), p.path.clone()))
            .collect();
        for (pid, path) in projs {
            if let Some(cfg) = self.configs.get_mut(&pid)
                && cfg.path.as_deref() != Some(path.as_str())
            {
                cfg.path = Some(path);
                let snap = cfg.clone();
                self.save_config(&pid, &snap);
            }
        }
    }

    /// Pulihkan override model & mode izin untuk semua sesi anak yang tersimpan ke `ChatStore`.
    fn restore_overrides_to_chat(&self, cx: &mut Context<Self>) {
        let items: Vec<(String, Option<(ModelRef, Option<String>)>, Option<String>)> = self
            .tasks
            .iter()
            .map(|t| {
                let m = t.model_ref().map(|mr| (mr, t.variant.clone()));
                (t.child_session_id.clone(), m, t.permission_mode.clone())
            })
            .collect();
        if items.is_empty() {
            return;
        }
        let chat = ChatStore::global(cx);
        chat.update(cx, |c, cx| {
            for (sid, model, perm) in items {
                if let Some(m) = model {
                    c.set_session_model(&sid, Some(m), cx);
                }
                if let Some(p) = perm {
                    c.set_session_permission(&sid, Some(p), cx);
                }
            }
        });
    }

    /// Buka sesi anak yang masih aktif saat startup (begitu engine siap) agar statusnya dievaluasi ulang.
    fn reconcile_after_restart(&mut self, cx: &mut Context<Self>) {
        let chat = ChatStore::global(cx);
        if chat.read(cx).api().is_none() {
            return;
        }
        let to_open: Vec<(String, String)> = self
            .tasks
            .iter()
            .filter(|t| t.status.is_active() || (t.status.is_terminal() && t.status != TaskStatus::Cancelled && !t.delivered))
            .flat_map(|t| {
                let mut v = Vec::new();
                let child_dir = t
                    .worktree
                    .as_ref()
                    .map(|w| w.path.clone())
                    .or_else(|| self.project_dir(&t.project_id, cx));
                if let Some(d) = child_dir {
                    v.push((d, t.child_session_id.clone()));
                }
                if let Some(pd) = self.project_dir(&t.project_id, cx) {
                    v.push((pd, t.parent_session_id.clone()));
                }
                v
            })
            .collect();
        let mut need: Vec<(String, String)> = Vec::new();
        {
            let cr = chat.read(cx);
            for (dir, sid) in to_open {
                if !cr.sessions.contains_key(&sid) && self.opening.insert(sid.clone()) {
                    need.push((dir, sid));
                }
            }
        }
        if !need.is_empty() {
            chat.update(cx, |c, cx| {
                for (dir, sid) in need {
                    c.open(&dir, &sid, cx);
                }
            });
        }
    }

    /// Daftar sesi project dimuat per folder, jadi sesi anak di folder worktree tidak ikut setelah restart/muat ulang.
    /// Ambil info sesinya langsung dan masukkan ke daftar project (setelah daftar siap, agar tidak tertimpa).
    fn adopt_worktree_sessions(&mut self, cx: &mut Context<Self>) {
        let pstore = ProjectStore::global(cx);
        let Some(api) = pstore.read(cx).api() else { return };
        let missing: Vec<(String, String, String)> = {
            let pr = pstore.read(cx);
            self.tasks
                .iter()
                .filter_map(|t| {
                    let w = t.worktree.as_ref()?;
                    let g = pr.sessions.get(&t.project_id)?;
                    let ready = g.status == super::projects::LoadStatus::Ready;
                    (ready && !g.items.iter().any(|s| s.id == t.child_session_id) && !self.adopting.contains(&t.child_session_id))
                        .then(|| (t.project_id.clone(), w.path.clone(), t.child_session_id.clone()))
                })
                .collect()
        };
        for (key, dir, sid) in missing {
            self.adopting.insert(sid.clone());
            let api = api.clone();
            let work = cx.background_spawn(async move { api.get_session(&dir, &sid) });
            cx.spawn(async move |this, cx| {
                let Ok(session) = work.await else { return };
                let sid = session.id.clone();
                this.update(cx, |o, cx| {
                    ProjectStore::global(cx).update(cx, |p, cx| p.adopt_session_silent(&key, session, cx));
                    // Boleh dicoba lagi bila daftar project dimuat ulang dan sesi ini hilang lagi.
                    o.adopting.remove(&sid);
                })
                .ok();
            })
            .detach();
        }
    }

    fn project_dir(&self, project_id: &str, cx: &App) -> Option<String> {
        ProjectStore::global(cx)
            .read(cx)
            .projects
            .iter()
            .find(|p| p.id == project_id)
            .map(|p| p.path.clone())
            .or_else(|| self.configs.get(project_id).and_then(|c| c.path.clone()))
    }

    // ---------- API Publik untuk UI & agent_control ----------

    /// Ambil konfigurasi orkestrator untuk `project_id` (bawaan: mode `single` + preset roster).
    pub fn config(&self, project_id: &str) -> OrchestratorConfig {
        self.configs.get(project_id).cloned().unwrap_or_default()
    }

    /// Simpan konfigurasi orkestrator untuk `project_id` secara atomik dan beri tahu pengamat UI.
    pub fn set_config(&mut self, project_id: &str, mut cfg: OrchestratorConfig, cx: &mut Context<Self>) {
        cfg.max_parallel = cfg.max_parallel.clamp(1, MAX_PARALLEL_CAP);
        for r in &mut cfg.roster {
            if let Some(pm) = &r.permission_mode
                && !PERMISSION_MODES.contains(&pm.as_str())
            {
                r.permission_mode = None;
            }
        }
        if cfg.path.is_none() {
            cfg.path = self.project_dir(project_id, cx);
        }
        self.save_config(project_id, &cfg);
        self.configs.insert(project_id.to_string(), cfg);
        self.emit_changed(cx);
    }

    /// Ubah mode project (`Single` atau `Orchestrator`) tanpa menimpa roster lainnya.
    pub fn set_mode(&mut self, project_id: &str, mode: ProjectMode, cx: &mut Context<Self>) {
        let mut cfg = self.config(project_id);
        cfg.mode = mode;
        self.set_config(project_id, cfg, cx);
    }

    /// Apakah `project_id` berada dalam mode Orkestrator.
    pub fn is_orchestrator(&self, project_id: &str) -> bool {
        self.configs.get(project_id).is_some_and(|c| c.mode == ProjectMode::Orchestrator)
    }

    /// Tandai atau hapus tanda sesi biasa (`plain = true` berarti sesi ini di project orkestrator tidak memakai peran orkestrator).
    pub fn set_plain_session(&mut self, sid: &str, plain: bool, cx: &mut Context<Self>) {
        let changed = if plain {
            self.plain_sessions.insert(sid.to_string())
        } else {
            self.plain_sessions.remove(sid)
        };
        if changed {
            self.save_tasks();
            self.emit_changed(cx);
        }
    }

    /// Apakah `sid` ditandai sebagai sesi biasa (non-orkestrator).
    pub fn is_plain_session(&self, sid: &str) -> bool {
        self.plain_sessions.contains(sid)
    }

    /// Apakah `sid` merupakan sesi utama (boleh mendelegasikan) di `project_id`.
    pub fn is_main_session(&self, project_id: &str, sid: &str) -> bool {
        self.is_orchestrator(project_id) && !self.is_child(sid) && !self.is_plain_session(sid)
    }

    /// Sesi anak dari tugas yang masih aktif (riwayatnya dibaca untuk hasil tugas; jangan dilepas dari memori).
    pub fn active_child_sessions(&self) -> HashSet<String> {
        self.tasks.iter().filter(|t| t.status.is_active()).map(|t| t.child_session_id.clone()).collect()
    }

    /// Semua tugas anak milik sesi induk `parent_sid` (urut dari paling lama dibuat).
    pub fn tasks_of_parent(&self, parent_sid: &str) -> Vec<DelegatedTask> {
        self.tasks.iter().filter(|t| t.parent_session_id == parent_sid).cloned().collect()
    }

    /// Semua tugas di dalam `project_id`.
    pub fn tasks_of_project(&self, project_id: &str) -> Vec<DelegatedTask> {
        self.tasks.iter().filter(|t| t.project_id == project_id).cloned().collect()
    }

    /// Cari satu tugas berdasarkan `task_id`.
    pub fn task_by_id(&self, task_id: &str) -> Option<DelegatedTask> {
        self.tasks.iter().find(|t| t.id == task_id).cloned()
    }

    /// Cari tugas yang sesi anaknya adalah `child_sid`.
    pub fn task_of_child(&self, child_sid: &str) -> Option<DelegatedTask> {
        self.tasks.iter().find(|t| t.child_session_id == child_sid).cloned()
    }

    /// Apakah `sid` adalah sesi anak hasil delegasi.
    pub fn is_child(&self, sid: &str) -> bool {
        self.tasks.iter().any(|t| t.child_session_id == sid)
    }

    /// ID sesi induk dari sesi anak `sid` (bila ada).
    pub fn parent_of(&self, sid: &str) -> Option<String> {
        self.tasks.iter().find(|t| t.child_session_id == sid).map(|t| t.parent_session_id.clone())
    }

    /// Semua tugas delegasi yang tersimpan (untuk inspeksi/backfill ledger pemakaian).
    pub fn all_tasks(&self) -> &[DelegatedTask] {
        &self.tasks
    }

    /// Jumlah tugas aktif (`pending | running | waiting`) milik sesi induk (termasuk delegasi in-flight).
    pub fn active_count_of_parent(&self, parent_sid: &str) -> usize {
        let active = self.tasks.iter().filter(|t| t.parent_session_id == parent_sid && t.status.is_active()).count();
        let inflight = self.inflight_by_parent.get(parent_sid).copied().unwrap_or(0);
        active + inflight
    }

    /// Delegasikan tugas baru ke agent anak (asinkron; langsung kembali setelah sesi anak dibuat dan brief dikirim).
    pub fn delegate(&mut self, req: DelegateRequest, cx: &mut Context<Self>) -> Task<Result<DelegateResult, String>> {
        // 1. Validasi kedalaman & peran sesi pemanggil
        if req.parent_session_id.trim().is_empty() {
            return Task::ready(Err("ID sesi pemanggil kosong.".into()));
        }
        if self.is_child(&req.parent_session_id) {
            return Task::ready(Err("Agent anak tidak boleh mendelegasikan tugas lagi (kedalaman maksimal 1).".into()));
        }
        let arena = req.arena.clone();
        let brief_files = req.files.clone();
        if arena.is_none() && self.is_plain_session(&req.parent_session_id) {
            return Task::ready(Err("Sesi ini adalah sesi biasa, bukan sesi utama orkestrator.".into()));
        }
        let cfg = self.config(&req.project_id);
        if arena.is_none() && cfg.mode != ProjectMode::Orchestrator {
            return Task::ready(Err("Project ini tidak berada dalam Mode Orkestrator.".into()));
        }
        if arena.is_some() && req.model.as_deref().map(str::trim).unwrap_or("").is_empty() {
            return Task::ready(Err("Peserta Arena wajib menyebut model (`provider/model`).".into()));
        }

        // 2. Validasi title & brief
        let (title, brief) = match validate_delegate_input(&req.title, &req.brief) {
            Ok(v) => v,
            Err(e) => return Task::ready(Err(e)),
        };

        // 3. Validasi batas paralel (termasuk yang sedang in-flight)
        if arena.is_none() && self.active_count_of_parent(&req.parent_session_id) >= cfg.max_parallel {
            return Task::ready(Err(format!(
                "Batas paralel tercapai ({} tugas aktif). Tunggu tugas lain selesai atau batalkan salah satunya.",
                cfg.max_parallel
            )));
        }

        // 4. Cari peran di roster (opsional bila `model` disebut langsung saat `allowAnyModel` aktif)
        let role: Option<AgentRole> = match req.role_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(rid) => {
                let found = cfg
                    .roster
                    .iter()
                    .find(|r| r.id.eq_ignore_ascii_case(rid) || r.name.eq_ignore_ascii_case(rid))
                    .cloned();
                match found {
                    Some(r) if r.enabled => Some(r),
                    Some(r) => return Task::ready(Err(format!("Peran \"{}\" sedang dinonaktifkan di roster project.", r.name))),
                    None => {
                        let names: Vec<String> = cfg.roster.iter().filter(|r| r.enabled).map(|r| r.id.clone()).collect();
                        return Task::ready(Err(format!(
                            "Peran \"{rid}\" tidak ditemukan di roster. Peran tersedia: {}.",
                            if names.is_empty() { "(kosong)".into() } else { names.join(", ") }
                        )));
                    }
                }
            }
            None => {
                if req.model.as_deref().map(str::trim).unwrap_or("").is_empty() {
                    return Task::ready(Err("Sebutkan `role` dari roster atau `model` (`provider/model`).".into()));
                }
                None
            }
        };

        // 5. Tentukan model, varian, izin, dan isolasi
        let explicit_model = match req.model.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(spec) => match parse_model_spec(spec) {
                Some(m) => {
                    if arena.is_none() && !cfg.allow_any_model {
                        let in_roster = cfg.roster.iter().any(|r| {
                            r.enabled
                                && r.model_ref()
                                    .is_some_and(|rm| rm.provider_id == m.provider_id && rm.model_id == m.model_id)
                        });
                        if !in_roster {
                            return Task::ready(Err(format!(
                                "Project ini tidak mengizinkan model di luar roster (`allowAnyModel = false`): {spec}."
                            )));
                        }
                    }
                    Some(m)
                }
                None => return Task::ready(Err(format!("Format model tidak valid (harus `provider/model`): {spec}"))),
            },
            None => None,
        };

        let chat_entity = ChatStore::global(cx);
        let (parent_model, parent_variant) = chat_entity.read(cx).resume_model(&req.parent_session_id);
        let chosen_model = explicit_model
            .or_else(|| role.as_ref().and_then(AgentRole::model_ref))
            .or(parent_model.clone());
        // Varian induk hanya berlaku untuk model yang sama (varian DeepSeek "low" tidak berarti apa-apa bagi Claude).
        let parent_variant = parent_variant.filter(|_| chosen_model.is_some() && chosen_model == parent_model);
        let chosen_variant = req
            .variant
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .or_else(|| role.as_ref().and_then(|r| r.variant.clone()))
            .or(parent_variant);
        let chosen_perm = role
            .as_ref()
            .and_then(|r| r.permission_mode.clone())
            .or_else(|| arena.as_ref().and_then(|a| a.permission_mode.clone()))
            .filter(|m| PERMISSION_MODES.contains(&m.as_str()));
        let isolation = if arena.is_some() {
            Isolation::Worktree
        } else {
            req.isolation.unwrap_or_else(|| role.as_ref().map(|r| r.isolation).unwrap_or(Isolation::Shared))
        };

        // 6. Cek project & engine
        let pstore = ProjectStore::global(cx);
        let (project_path, is_remote, api) = {
            let pr = pstore.read(cx);
            let Some(proj) = pr.projects.iter().find(|p| p.id == req.project_id) else {
                return Task::ready(Err("Project tidak ditemukan.".into()));
            };
            let Some(api) = pr.api() else {
                return Task::ready(Err("Engine belum siap.".into()));
            };
            let remote = proj.engine.is_some() || api.is_remote_dir(&proj.path);
            (proj.path.clone(), remote, api)
        };

        // Tolak project remote + model ACP (agent CLI berjalan lokal)
        if is_remote && chosen_model.as_ref().is_some_and(|m| super::acp::is_acp_provider(&m.provider_id)) {
            return Task::ready(Err(
                "Agent CLI (ACP) berjalan di mesin lokal dan tidak bisa digunakan pada project remote. Pilih model OpenCode untuk tugas ini."
                    .into(),
            ));
        }
        // Tolak worktree pada project remote (folder ada di mesin remote)
        if is_remote && isolation == Isolation::Worktree {
            return Task::ready(Err("Isolasi worktree git tidak didukung untuk project remote.".into()));
        }

        let role_id = match (&role, &arena) {
            (Some(r), _) => r.id.clone(),
            (None, Some(_)) => "arena".into(),
            (None, None) => "custom".into(),
        };
        let role_name = role
            .as_ref()
            .map(|r| r.name.clone())
            .or_else(|| arena.as_ref().map(|a| a.display_name.clone()).filter(|n| !n.trim().is_empty()))
            .unwrap_or_else(|| "Agent".into());
        let role_instructions = role
            .as_ref()
            .map(|r| r.instructions.clone())
            .or_else(|| arena.as_ref().map(|a| a.instructions.clone()))
            .unwrap_or_default();
        let arena_id = arena.as_ref().map(|a| a.arena_id.clone());
        let task_id = format!("dt-{}", &super::projects::new_id()[..8]);
        let session_title = format!("{role_name} · {title}");
        let parent_sid = req.parent_session_id.clone();
        let project_id = req.project_id.clone();

        // Kunci slot in-flight sebelum kerja async
        *self.inflight_by_parent.entry(parent_sid.clone()).or_insert(0) += 1;

        let bg_model = chosen_model.clone();
        let bg_task_id = task_id.clone();
        let bg_project_path = project_path.clone();
        let bg_parent_sid = parent_sid.clone();
        let bg_title = session_title.clone();

        let work = cx.background_spawn(async move {
            // Validasi ketersediaan model (OpenCode + ACP) bila model ditentukan
            if let Some(m) = &bg_model {
                let available = api.list_models().map_err(|e| format!("Gagal memuat daftar model tersedia: {}", e.0))?;
                if find_available_model(&available, m).is_none() {
                    return Err(format!(
                        "Model `{}/{}` tidak ditemukan di daftar model tersedia (OpenCode maupun agent ACP aktif).",
                        m.provider_id, m.model_id
                    ));
                }
            }
            // Buat worktree git bila diminta (F3)
            let worktree = if isolation == Isolation::Worktree {
                Some(create_worktree(Path::new(&bg_project_path), &bg_task_id)?)
            } else {
                None
            };
            // Worktree bercabang dari HEAD: perubahan yang belum di-commit di project tidak ikut terbawa.
            let warning = worktree.as_ref().and_then(|_| {
                let dirty = run_git(Path::new(&bg_project_path), &["status", "--porcelain", "--untracked-files=no"]).ok()?;
                (!dirty.trim().is_empty()).then(|| {
                    "Worktree dibuat dari commit terakhir (HEAD); perubahan yang belum di-commit di folder project TIDAK ikut ke worktree agent anak. Commit dulu bila agent anak membutuhkannya.".to_string()
                })
            });
            let child_dir = worktree.as_ref().map(|w| w.path.clone()).unwrap_or(bg_project_path.clone());
            // Buat sesi anak di engine dengan parentID = induk
            let session = match api.create_session_with_parent(&child_dir, Some(&bg_title), Some(&bg_parent_sid)) {
                Ok(s) => s,
                Err(e) => {
                    // Bersihkan worktree baru bila pembuatan sesi gagal (masih kosong, aman)
                    if let Some(wt) = &worktree {
                        let _ = remove_git_worktree(Path::new(&bg_project_path), wt);
                    }
                    return Err(format!("Gagal membuat sesi anak: {}", e.0));
                }
            };
            Ok::<_, String>((session, worktree, child_dir, warning))
        });

        cx.spawn(async move |this, cx| {
            let res = work.await;
            this.update(cx, |o, cx| {
                if let Some(n) = o.inflight_by_parent.get_mut(&parent_sid) {
                    *n = n.saturating_sub(1);
                    if *n == 0 {
                        o.inflight_by_parent.remove(&parent_sid);
                    }
                }
                let (session, worktree, child_dir, warning) = match res {
                    Ok(v) => v,
                    Err(e) => return Err(e),
                };

                let child_sid = session.id.clone();
                let (provider_id, model_id) = chosen_model
                    .as_ref()
                    .map(|m| (m.provider_id.clone(), m.model_id.clone()))
                    .unwrap_or_default();

                let task = DelegatedTask {
                    id: task_id.clone(),
                    parent_session_id: parent_sid.clone(),
                    child_session_id: child_sid.clone(),
                    project_id: project_id.clone(),
                    role_id,
                    role_name,
                    title: title.clone(),
                    brief: brief.clone(),
                    provider_id,
                    model_id,
                    variant: chosen_variant.clone(),
                    isolation,
                    worktree: worktree.clone(),
                    status: TaskStatus::Running,
                    result: None,
                    error: None,
                    created_at: now_ms(),
                    finished_at: None,
                    delivered: false,
                    merged: false,
                    permission_mode: chosen_perm.clone(),
                    prompted_at: Some(now_ms()),
                    arena_id: arena_id.clone(),
                };

                // Simpan tugas dulu sebelum mengirim prompt agar plugin/MCP anak langsung melihat peran `Child` di `tasks.json`!
                o.tasks.push(task);
                o.was_busy.insert(child_sid.clone());
                o.save_tasks();

                // Daftarkan sesi anak ke ProjectStore tanpa memindahkan tab/seleksi
                ProjectStore::global(cx).update(cx, |p, cx| p.adopt_session_silent(&project_id, session, cx));

                // Buka sesi anak di ChatStore, pasang override model/izin, lalu kirim brief tersusun
                let full_brief = build_child_brief(&role_instructions, &brief, worktree.as_ref());
                ChatStore::global(cx).update(cx, |c, cx| {
                    c.open_fresh(&child_dir, &child_sid);
                    if let Some(m) = chosen_model.clone() {
                        c.set_session_model(&child_sid, Some((m, chosen_variant.clone())), cx);
                    }
                    if let Some(pm) = chosen_perm.clone() {
                        c.set_session_permission(&child_sid, Some(pm), cx);
                    }
                    c.send_as(&child_sid, full_brief, chosen_model, chosen_variant, vec![], brief_files, cx);
                });

                o.emit_changed(cx);
                Ok(DelegateResult {
                    task_id,
                    child_session_id: child_sid,
                    status: TaskStatus::Running,
                    worktree,
                    warning,
                })
            })
            .unwrap_or_else(|e| Err(format!("OrchestratorStore tidak tersedia: {e}")))
        })
    }

    /// Kirim pesan lanjutan ke agent anak. Bila anak sedang sibuk, pesan diantrekan di `ChatStore`.
    pub fn send_to_child(&mut self, task_id: &str, message: String, files: Vec<crate::core::attachments::FileAttachment>, cx: &mut Context<Self>) -> Result<SendToChildOutcome, String> {
        let message = validate_child_message(&message)?;
        let idx = self
            .tasks
            .iter()
            .position(|t| t.id == task_id)
            .ok_or_else(|| format!("Tugas \"{task_id}\" tidak ditemukan."))?;
        if self.tasks[idx].status == TaskStatus::Cancelled {
            return Err(format!("Tugas \"{task_id}\" sudah dibatalkan; buat delegasi baru bila diperlukan."));
        }
        let child_sid = self.tasks[idx].child_session_id.clone();
        let child_dir = self.tasks[idx]
            .worktree
            .as_ref()
            .map(|w| w.path.clone())
            .or_else(|| self.project_dir(&self.tasks[idx].project_id, cx))
            .ok_or_else(|| "Direktori kerja agent anak tidak ditemukan.".to_string())?;
        let model = self.tasks[idx].model_ref();
        let variant = self.tasks[idx].variant.clone();
        let perm = self.tasks[idx].permission_mode.clone();

        let chat = ChatStore::global(cx);
        let busy = chat.read(cx).is_busy(&child_sid);
        if busy {
            chat.update(cx, |c, cx| c.enqueue(&child_sid, &message, files, cx))?;
            let status = self.tasks[idx].status;
            return Ok(SendToChildOutcome { task_id: task_id.into(), child_session_id: child_sid, queued: true, status });
        }

        // Anak sedang idle: hidupkan kembali siklus tugas agar hasilnya kembali dikirim ke induk saat selesai
        self.tasks[idx].status = TaskStatus::Running;
        self.tasks[idx].delivered = false;
        self.tasks[idx].finished_at = None;
        self.tasks[idx].prompted_at = Some(now_ms());
        self.tasks[idx].error = None;
        self.was_busy.insert(child_sid.clone());
        self.save_tasks();

        chat.update(cx, |c, cx| {
            c.open(&child_dir, &child_sid, cx);
            if let Some(m) = model.clone() {
                c.set_session_model(&child_sid, Some((m, variant.clone())), cx);
            }
            if let Some(p) = perm {
                c.set_session_permission(&child_sid, Some(p), cx);
            }
            c.send_as(&child_sid, message, model, variant, vec![], files, cx);
        });

        self.emit_changed(cx);
        Ok(SendToChildOutcome {
            task_id: task_id.into(),
            child_session_id: child_sid,
            queued: false,
            status: TaskStatus::Running,
        })
    }

    /// Batalkan tugas anak (`abort` sesi di engine/ACP, status menjadi `cancelled`).
    pub fn cancel(&mut self, task_id: &str, cx: &mut Context<Self>) -> Result<DelegatedTask, String> {
        let idx = self
            .tasks
            .iter()
            .position(|t| t.id == task_id)
            .ok_or_else(|| format!("Tugas \"{task_id}\" tidak ditemukan."))?;
        let child_sid = self.tasks[idx].child_session_id.clone();
        self.tasks[idx].status = TaskStatus::Cancelled;
        self.tasks[idx].finished_at = Some(now_ms());
        self.tasks[idx].delivered = true; // dibatalkan secara sengaja → tidak membangunkan induk
        self.was_busy.remove(&child_sid);
        self.reconcile_pending.remove(task_id);
        let updated = self.tasks[idx].clone();
        self.save_tasks();

        ChatStore::global(cx).update(cx, |c, cx| {
            c.abort(&child_sid, cx);
        });
        self.emit_changed(cx);
        Ok(updated)
    }

    /// Gabungkan perubahan branch worktree milik `task_id` ke branch kerja project (F3).
    pub fn merge(&mut self, task_id: &str, cx: &mut Context<Self>) -> Task<Result<MergeOutcome, String>> {
        let Some(task) = self.task_by_id(task_id) else {
            return Task::ready(Err(format!("Tugas \"{task_id}\" tidak ditemukan.")));
        };
        let Some(wt) = task.worktree.clone() else {
            return Task::ready(Err(format!("Tugas \"{task_id}\" berjalan dengan isolasi shared (tidak memiliki worktree untuk digabung).")));
        };
        if task.status.is_active() {
            return Task::ready(Err(format!(
                "Tugas \"{task_id}\" masih berstatus `{}`; tunggu selesai atau batalkan sebelum menggabungkan worktree.",
                task.status.as_str()
            )));
        }
        if task.merged {
            return Task::ready(Ok(MergeOutcome {
                task_id: task.id,
                merged: true,
                commit: None,
                conflicts: vec![],
                message: "Worktree tugas ini sudah pernah digabungkan sebelumnya.".into(),
            }));
        }
        let Some(project_dir) = self.project_dir(&task.project_id, cx) else {
            return Task::ready(Err("Folder project tidak ditemukan.".into()));
        };
        let tid = task.id.clone();
        let title = task.title.clone();
        let work = cx.background_spawn(async move { merge_worktree(Path::new(&project_dir), &wt, &tid, &title) });
        let tid2 = task.id.clone();
        cx.spawn(async move |this, cx| {
            let res = work.await?;
            if res.merged {
                let _ = this.update(cx, |o, cx| {
                    if let Some(t) = o.tasks.iter_mut().find(|x| x.id == tid2) {
                        t.merged = true;
                        o.save_tasks();
                        o.emit_changed(cx);
                    }
                });
            }
            Ok(res)
        })
    }

    /// Hapus worktree git milik `task_id` secara aman setelah merge/cancel (tidak pernah force-delete berkas user).
    pub fn remove_worktree(&mut self, task_id: &str, cx: &mut Context<Self>) -> Task<Result<(), String>> {
        let Some(task) = self.task_by_id(task_id) else {
            return Task::ready(Err(format!("Tugas \"{task_id}\" tidak ditemukan.")));
        };
        let Some(wt) = task.worktree.clone() else {
            return Task::ready(Err(format!("Tugas \"{task_id}\" tidak memiliki worktree.")));
        };
        if task.status.is_active() {
            return Task::ready(Err("Hentikan atau tunggu tugas selesai sebelum menghapus worktree.".into()));
        }
        let Some(project_dir) = self.project_dir(&task.project_id, cx) else {
            return Task::ready(Err("Folder project tidak ditemukan.".into()));
        };
        let tid = task.id.clone();
        let work = cx.background_spawn(async move { remove_git_worktree(Path::new(&project_dir), &wt) });
        cx.spawn(async move |this, cx| {
            work.await?;
            let _ = this.update(cx, |o, cx| {
                if let Some(t) = o.tasks.iter_mut().find(|x| x.id == tid) {
                    t.worktree = None;
                    o.save_tasks();
                    o.emit_changed(cx);
                }
            });
            Ok(())
        })
    }

    /// Buang paksa worktree peserta Arena (lihat [`discard_git_worktree`]); hanya untuk tugas Arena yang tidak aktif.
    pub fn discard_worktree(&mut self, task_id: &str, cx: &mut Context<Self>) -> Task<Result<(), String>> {
        let Some(task) = self.task_by_id(task_id) else {
            return Task::ready(Err(format!("Tugas \"{task_id}\" tidak ditemukan.")));
        };
        if task.arena_id.is_none() {
            return Task::ready(Err("Buang paksa hanya untuk peserta Arena.".into()));
        }
        let Some(wt) = task.worktree.clone() else {
            return Task::ready(Ok(()));
        };
        if task.status.is_active() {
            return Task::ready(Err("Hentikan atau tunggu peserta selesai sebelum membuang worktree.".into()));
        }
        let Some(project_dir) = self.project_dir(&task.project_id, cx) else {
            return Task::ready(Err("Folder project tidak ditemukan.".into()));
        };
        let tid = task.id.clone();
        // Lepas folder worktree dari memori engine dulu agar pemantau berkasnya tidak mengunci folder.
        let api = ProjectStore::global(cx).read(cx).api();
        let work = cx.background_spawn(async move {
            if let Some(api) = api {
                let _ = api.dispose_instance(&wt.path);
            }
            discard_git_worktree(Path::new(&project_dir), &wt, &tid)
        });
        let tid = task.id.clone();
        cx.spawn(async move |this, cx| {
            work.await?;
            let _ = this.update(cx, |o, cx| {
                if let Some(t) = o.tasks.iter_mut().find(|x| x.id == tid) {
                    t.worktree = None;
                    o.save_tasks();
                    o.emit_changed(cx);
                }
            });
            Ok(())
        })
    }

    // ---------- Observer ChatStore: deteksi selesai & bangun induk ----------

    fn on_chat_changed(&mut self, cx: &mut Context<Self>) {
        if self.syncing {
            return;
        }
        self.syncing = true;
        self.reconcile_after_restart(cx);
        let mut dirty = false;

        let chat = ChatStore::global(cx);
        {
            let cr = chat.read(cx);
            for t in &mut self.tasks {
                if !t.status.is_active() {
                    // Anak sibuk lagi setelah selesai (pesan antrean `agent_send`, atau pengguna mengetik di sesi anak):
                    // hidupkan lagi siklusnya agar hasil susulan ikut dikirim ke induk.
                    let again = t.status != TaskStatus::Cancelled
                        && cr.sessions.get(&t.child_session_id).is_some_and(|st| st.loaded && st.busy() && st.error.is_none());
                    if again {
                        t.status = TaskStatus::Running;
                        t.delivered = false;
                        t.finished_at = None;
                        t.error = None;
                        t.prompted_at = Some(now_ms());
                        self.was_busy.insert(t.child_session_id.clone());
                        dirty = true;
                    }
                    continue;
                }
                let Some(st) = cr.sessions.get(&t.child_session_id) else { continue };
                self.opening.remove(&t.child_session_id);
                let has_pending_ui = !st.permissions.is_empty() || !st.questions.is_empty();
                if has_pending_ui {
                    if t.status != TaskStatus::Waiting {
                        t.status = TaskStatus::Waiting;
                        dirty = true;
                    }
                    self.was_busy.insert(t.child_session_id.clone());
                    continue;
                }
                // Kirim prompt gagal (`ChatStore::bg` hanya mengisi `error`, status tetap Busy): jangan biarkan tugas
                // macet di `running` — laporkan sebagai gagal ke induk.
                if st.busy() && let Some(e) = st.error.clone() {
                    t.status = TaskStatus::Failed;
                    t.error = Some(e);
                    t.finished_at = Some(now_ms());
                    if t.arena_id.is_some() {
                        t.delivered = true;
                    }
                    self.was_busy.remove(&t.child_session_id);
                    self.reconcile_pending.remove(&t.id);
                    dirty = true;
                    continue;
                }
                if st.busy() {
                    self.was_busy.insert(t.child_session_id.clone());
                    if t.status != TaskStatus::Running {
                        t.status = TaskStatus::Running;
                        dirty = true;
                    }
                    continue;
                }
                // Sesi anak tidak sedang sibuk dan tidak menunggu izin/pertanyaan.
                if !st.loaded {
                    continue;
                }
                let saw_busy = self.was_busy.contains(&t.child_session_id);
                let from_restart = self.reconcile_pending.contains(&t.id);
                if !saw_busy && !from_restart {
                    continue;
                }
                // Evaluasi hasil / galat anak
                let last_text = truncate_result(&extract_last_assistant_text(&st.messages), MAX_RESULT_CHARS);
                let msg_err = st
                    .messages
                    .iter()
                    .rev()
                    .find(|m| m.info.role == Role::Assistant)
                    .and_then(|m| m.info.error.as_ref())
                    .map(|e| format!("{}: {}", e.name, e.message));
                let err = st.error.clone().or(msg_err);
                // `idle` tanpa balasan sejak prompt = engine belum memulai giliran (bukan selesai).
                if err.is_none() && !has_reply_since(&st.messages, t.prompted_at.unwrap_or(t.created_at)) {
                    continue;
                }
                if let Some(e) = err {
                    t.status = TaskStatus::Failed;
                    t.error = Some(e);
                    if !last_text.is_empty() {
                        t.result = Some(last_text);
                    }
                } else {
                    t.status = TaskStatus::Done;
                    t.result = Some(last_text);
                    t.error = None;
                }
                t.finished_at = Some(now_ms());
                // Hasil peserta Arena tidak dikirim ke induk (sesi Arena bukan agent).
                if t.arena_id.is_some() {
                    t.delivered = true;
                }
                self.was_busy.remove(&t.child_session_id);
                self.reconcile_pending.remove(&t.id);
                dirty = true;
            }
        }

        if dirty {
            self.save_tasks();
        }
        let delivered_any = self.deliver_pending_results(cx);
        self.syncing = false;
        if dirty || delivered_any {
            self.emit_changed(cx);
        }
    }

    /// Kirim `<agent-result>` yang belum terkirim ke masing-masing sesi induk yang sedang idle.
    /// Jika induk sibuk, hasil ditahan sampai induk idle lalu digabung dalam satu giliran.
    fn deliver_pending_results(&mut self, cx: &mut Context<Self>) -> bool {
        let chat = ChatStore::global(cx);
        if chat.read(cx).api().is_none() {
            return false;
        }
        // Kelompokkan indeks tugas yang siap dikirim per parent_session_id (urut stabil).
        let mut by_parent: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, t) in self.tasks.iter().enumerate() {
            if matches!(t.status, TaskStatus::Done | TaskStatus::Failed) && !t.delivered && t.arena_id.is_none() {
                by_parent.entry(t.parent_session_id.clone()).or_default().push(i);
            }
        }
        if by_parent.is_empty() {
            return false;
        }
        let mut delivered_any = false;
        let mut to_open: Vec<(String, String)> = Vec::new();
        let mut to_send: Vec<(String, String)> = Vec::new();

        for (parent_sid, indices) in by_parent {
            let (exists, busy, loaded, has_wait) = {
                let cr = chat.read(cx);
                match cr.sessions.get(&parent_sid) {
                    Some(st) => (true, st.busy(), st.loaded, !st.permissions.is_empty() || !st.questions.is_empty()),
                    None => (false, false, false, false),
                }
            };
            if !exists {
                if let Some(pid) = indices.first().map(|&i| self.tasks[i].project_id.clone())
                    && let Some(dir) = self.project_dir(&pid, cx)
                    && self.opening.insert(parent_sid.clone())
                {
                    to_open.push((dir, parent_sid));
                }
                continue;
            }
            self.opening.remove(&parent_sid);
            if !loaded || busy || has_wait {
                // Induk masih sibuk / menunggu izin / sedang dimuat → tahan sampai idle.
                continue;
            }
            // Tandai `delivered = true` SEBELUM mengirim ke ChatStore (anti pengiriman ganda).
            let refs: Vec<&DelegatedTask> = indices.iter().map(|&i| &self.tasks[i]).collect();
            let payload = format_agent_results(&refs);
            for i in indices {
                self.tasks[i].delivered = true;
            }
            to_send.push((parent_sid, payload));
            delivered_any = true;
        }

        if delivered_any {
            self.save_tasks();
        }
        if !to_open.is_empty() || !to_send.is_empty() {
            chat.update(cx, |c, cx| {
                for (dir, sid) in to_open {
                    c.open(&dir, &sid, cx);
                }
                for (parent_sid, payload) in to_send {
                    // Memakai model yang sedang dipakai induk (override → pesan terakhir → global), bukan pilihan
                    // composer global yang mungkin sudah diganti pengguna.
                    let (m, v) = c.resume_model(&parent_sid);
                    c.send_as(&parent_sid, payload, m, v, vec![], vec![], cx);
                }
            });
        }
        delivered_any
    }
}

// =============================================================================
// Unit test
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{MessageInfo, MessagePart, PartKind};

    fn tmp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("zandor-orch-{name}-{}-{}", std::process::id(), now_ms() as u64));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn serde_config_dan_tasks_sesuai_adr() {
        let raw_cfg = r#"{
            "mode": "orchestrator",
            "maxParallel": 4,
            "allowAnyModel": true,
            "roster": [{
                "id": "coder",
                "name": "Coder",
                "description": "Menulis kode",
                "providerId": "acp-claude",
                "modelId": "sonnet",
                "variant": null,
                "instructions": "Tulis kode bersih",
                "permissionMode": "auto-edit",
                "isolation": "shared",
                "enabled": true
            }]
        }"#;
        let cfg: OrchestratorConfig = serde_json::from_str(raw_cfg).unwrap();
        assert_eq!(cfg.mode, ProjectMode::Orchestrator);
        assert_eq!(cfg.max_parallel, 4);
        assert!(cfg.allow_any_model);
        assert_eq!(cfg.roster.len(), 1);
        assert_eq!(cfg.roster[0].provider_id, "acp-claude");
        assert_eq!(cfg.roster[0].permission_mode.as_deref(), Some("auto-edit"));
        assert_eq!(cfg.roster[0].isolation, Isolation::Shared);

        let v = serde_json::to_value(&cfg).unwrap();
        assert_eq!(v["maxParallel"], 4);
        assert_eq!(v["allowAnyModel"], true);
        assert_eq!(v["roster"][0]["providerId"], "acp-claude");

        let raw_task = r#"{
            "id": "dt-abc12345",
            "parentSessionId": "ses_p",
            "childSessionId": "ses_c",
            "projectId": "proj_1",
            "roleId": "coder",
            "title": "Tambah parser",
            "brief": "Buat parser",
            "providerId": "openai",
            "modelId": "gpt-5",
            "variant": "high",
            "isolation": "worktree",
            "worktree": { "path": "C:/wt", "branch": "zandor/agent/dt-abc12345", "base": "main" },
            "status": "running",
            "result": null,
            "error": null,
            "createdAt": 1234.0,
            "finishedAt": null,
            "delivered": false,
            "merged": false
        }"#;
        let task: DelegatedTask = serde_json::from_str(raw_task).unwrap();
        assert_eq!(task.id, "dt-abc12345");
        assert_eq!(task.status, TaskStatus::Running);
        assert_eq!(task.isolation, Isolation::Worktree);
        assert_eq!(task.worktree.as_ref().unwrap().branch, "zandor/agent/dt-abc12345");
        assert_eq!(default_roster().len(), 4);
    }

    #[test]
    fn validasi_argumen_dan_model_spec() {
        assert!(validate_delegate_input("", "isi").is_err());
        assert!(validate_delegate_input("judul", "   ").is_err());
        assert!(validate_delegate_input(&"a".repeat(MAX_TITLE_CHARS + 1), "isi").is_err());
        assert!(validate_delegate_input("judul", &"b".repeat(MAX_BRIEF_CHARS + 1)).is_err());
        assert_eq!(validate_delegate_input("  Judul  ", "  Isi brief  ").unwrap(), ("Judul".into(), "Isi brief".into()));

        assert_eq!(
            parse_model_spec("acp-claude/claude-sonnet"),
            Some(ModelRef { provider_id: "acp-claude".into(), model_id: "claude-sonnet".into() })
        );
        assert!(parse_model_spec("tanpa-slash").is_none());
        assert!(parse_model_spec("/model").is_none());
        assert!(parse_model_spec("prov/").is_none());
        assert!(parse_model_spec("prov/a b").is_none());
    }

    #[test]
    fn susun_brief_potong_hasil_dan_format_agent_result() {
        let wt = WorktreeInfo { path: "C:/wt".into(), branch: "zandor/agent/dt-1".into(), base: "main".into() };
        let b = build_child_brief("Instruksi peran khusus.", "Kerjakan modul X.", Some(&wt));
        let i_role = b.find("Instruksi peran khusus.").unwrap();
        let i_task = b.find("## Tugas").unwrap();
        let i_rules = b.find("## Aturan Kerja").unwrap();
        assert!(i_role < i_task && i_task < i_rules);
        assert!(b.contains("JANGAN mendelegasikan") && b.contains("## Hasil") && b.contains("zandor/agent/dt-1"));

        let long = "x".repeat(MAX_RESULT_CHARS + 500);
        let cut = truncate_result(&long, MAX_RESULT_CHARS);
        assert!(cut.chars().count() <= MAX_RESULT_CHARS);
        assert!(cut.contains("dipotong"));

        let t1 = DelegatedTask {
            id: "dt-1".into(),
            parent_session_id: "p".into(),
            child_session_id: "c1".into(),
            project_id: "pr".into(),
            role_id: "coder".into(),
            role_name: "Coder".into(),
            title: "Tulis fitur".into(),
            brief: "b".into(),
            provider_id: "openai".into(),
            model_id: "gpt-5".into(),
            variant: None,
            isolation: Isolation::Shared,
            worktree: None,
            status: TaskStatus::Done,
            result: Some("Selesai rapi.".into()),
            error: None,
            created_at: 1.,
            finished_at: Some(2.),
            delivered: false,
            merged: false,
            prompted_at: None,
            permission_mode: None,
            arena_id: None,
        };
        let t2 = DelegatedTask {
            id: "dt-2".into(),
            role_id: "tester".into(),
            role_name: "Tester".into(),
            title: "Jalankan uji".into(),
            status: TaskStatus::Failed,
            result: None,
            error: Some("tes gagal".into()),
            ..t1.clone()
        };
        let combined = format_agent_results(&[&t1, &t2]);
        assert!(combined.contains(r#"<agent-result task="dt-1" role="Coder" title="Tulis fitur" status="done">"#));
        assert!(combined.contains("Selesai rapi."));
        assert!(combined.contains(r#"<agent-result task="dt-2" role="Tester" title="Jalankan uji" status="failed">"#));
        assert!(combined.contains("Galat: tes gagal"));
    }

    #[test]
    fn balasan_sejak_prompt() {
        let mk = |role: Role, created: f64| ChatMessage {
            info: MessageInfo { id: "m".into(), session_id: "s".into(), role, created, completed: None, parent_id: None, agent: None, provider_id: None, variant: None, model_id: None, finish: None, error: None, tokens: None, cost: None },
            parts: vec![],
        };
        // Hanya pesan pengguna (brief) = engine belum memulai giliran: belum selesai.
        assert!(!has_reply_since(&[mk(Role::User, 10_000.)], 10_000.));
        // Balasan lama sebelum prompt baru (`agent_send`) tidak dihitung.
        assert!(!has_reply_since(&[mk(Role::Assistant, 1_000.), mk(Role::User, 50_000.)], 50_000.));
        // Balasan setelah prompt (toleransi selisih jam 2 dtk) dihitung.
        assert!(has_reply_since(&[mk(Role::Assistant, 49_000.)], 50_000.));
    }

    #[test]
    fn ekstrak_teks_asisten_terakhir() {
        let mk = |id: &str, role: Role, txt: &str| ChatMessage {
            info: MessageInfo {
                id: id.into(),
                session_id: "s".into(),
                role,
                created: 0.,
                completed: Some(1.),
                parent_id: None,
                agent: None,
                provider_id: None,
                variant: None,
                model_id: None,
                finish: None,
                error: None,
                tokens: None,
                cost: None,
            },
            parts: vec![MessagePart {
                id: format!("p{id}"),
                message_id: id.into(),
                session_id: "s".into(),
                kind: PartKind::Text { text: txt.into(), synthetic: false },
            }],
        };
        let msgs = vec![
            mk("1", Role::User, "halo"),
            mk("2", Role::Assistant, "lama"),
            mk("3", Role::User, "lanjut"),
            mk("4", Role::Assistant, "bagian 1"),
            mk("5", Role::Assistant, "bagian 2"),
        ];
        assert_eq!(extract_last_assistant_text(&msgs), "bagian 1\n\nbagian 2");
    }

    #[test]
    fn deteksi_peran_sesi_dan_blok_konteks_dari_disk() {
        let root = tmp_dir("ctx");
        let proj_path = r"C:\Work\DemoProj";
        let cfg = OrchestratorConfig {
            mode: ProjectMode::Orchestrator,
            path: Some(proj_path.into()),
            ..Default::default()
        };
        write_json_atomic(&root.join("projects").join("proj-1.json"), &cfg).unwrap();
        let task = DelegatedTask {
            id: "dt-99".into(),
            parent_session_id: "ses_main".into(),
            child_session_id: "ses_child".into(),
            project_id: "proj-1".into(),
            role_id: "coder".into(),
            role_name: "Coder".into(),
            title: "Perbaiki bug".into(),
            brief: "b".into(),
            provider_id: String::new(),
            model_id: String::new(),
            variant: None,
            isolation: Isolation::Shared,
            worktree: None,
            status: TaskStatus::Running,
            result: None,
            error: None,
            created_at: 1.,
            finished_at: None,
            delivered: false,
            merged: false,
            prompted_at: None,
            permission_mode: None,
            arena_id: None,
        };
        let tf = TasksFile { version: 1, tasks: vec![task], plain_sessions: vec!["ses_plain".into()] };
        write_json_atomic(&root.join("tasks.json"), &tf).unwrap();

        // Sesi utama cocok lintas huruf besar/kecil & pemisah path
        let main_block = context_block_for_session(&root, "c:/work/demoproj/", "ses_main").unwrap();
        assert!(main_block.contains("<zandor-orchestrator>"));
        assert!(main_block.contains("dt-99") && main_block.contains("Coder"));
        assert!(main_block.contains("JANGAN memanggil `agent_status`"));

        // Sesi anak mendapat peringatan kedalaman 1
        let child_block = context_block_for_session(&root, proj_path, "ses_child").unwrap();
        assert!(child_block.contains("<zandor-orchestrator-child>"));
        assert!(child_block.contains("jangan mendelegasikan"));

        // Sesi biasa dan folder lain → None
        assert!(context_block_for_session(&root, proj_path, "ses_plain").is_none());
        assert!(context_block_for_session(&root, r"C:\Work\Lain", "ses_main").is_none());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn worktree_buat_merge_konflik_dan_hapus_aman() {
        // Cek git tersedia; bila tidak ada, gagal jujur.
        let base = tmp_dir("wt");
        let non_git = base.join("bukan-git");
        std::fs::create_dir_all(&non_git).unwrap();
        assert!(create_worktree(&non_git, "dt-0").unwrap_err().contains("repositori Git"));

        // Buat repo git sementara
        let repo = base.join("demo-repo");
        std::fs::create_dir_all(&repo).unwrap();
        run_git(&repo, &["init"]).unwrap();
        run_git(&repo, &["config", "user.name", "Tester"]).unwrap();
        run_git(&repo, &["config", "user.email", "tester@local"]).unwrap();
        std::fs::write(repo.join("README.md"), "awal\n").unwrap();
        run_git(&repo, &["add", "-A"]).unwrap();
        run_git(&repo, &["commit", "-m", "init"]).unwrap();

        // 1. Worktree + merge bersih
        let wt1 = create_worktree(&repo, "dt-ok1").unwrap();
        assert!(Path::new(&wt1.path).exists());
        assert_eq!(wt1.branch, "zandor/agent/dt-ok1");
        std::fs::write(Path::new(&wt1.path).join("fitur.txt"), "halo dunia\n").unwrap();
        let m1 = merge_worktree(&repo, &wt1, "dt-ok1", "Tambah fitur").unwrap();
        assert!(m1.merged && m1.conflicts.is_empty(), "{m1:?}");
        assert_eq!(std::fs::read_to_string(repo.join("fitur.txt")).unwrap().trim(), "halo dunia");
        remove_git_worktree(&repo, &wt1).unwrap();
        assert!(!Path::new(&wt1.path).exists());

        // 2. Worktree dengan konflik → merge dibatalkan + daftar berkas konflik dilaporkan
        let wt2 = create_worktree(&repo, "dt-conf").unwrap();
        std::fs::write(Path::new(&wt2.path).join("README.md"), "versi anak\n").unwrap();
        // Ubah berkas yang sama di branch utama
        std::fs::write(repo.join("README.md"), "versi induk\n").unwrap();
        run_git(&repo, &["add", "README.md"]).unwrap();
        run_git(&repo, &["commit", "-m", "ubah induk"]).unwrap();
        let m2 = merge_worktree(&repo, &wt2, "dt-conf", "Ubah readme").unwrap();
        assert!(!m2.merged, "konflik harus menolak merge");
        assert_eq!(m2.conflicts, vec!["README.md".to_string()]);
        // Pastikan repo induk kembali bersih setelah merge --abort
        assert_eq!(std::fs::read_to_string(repo.join("README.md")).unwrap().trim(), "versi induk");

        // 3. Jangan force-delete berkas untracked di worktree
        std::fs::write(Path::new(&wt2.path).join("draft-user.txt"), "penting\n").unwrap();
        assert!(remove_git_worktree(&repo, &wt2).is_err(), "worktree kotor tidak boleh dihapus paksa");
        assert!(Path::new(&wt2.path).join("draft-user.txt").exists());

        // Bersihkan untuk teardown tes
        let _ = std::fs::remove_file(Path::new(&wt2.path).join("draft-user.txt"));
        let _ = remove_git_worktree(&repo, &wt2);
        let _ = std::fs::remove_dir_all(&base);
    }
}
