//! Mode kerja agent di composer: Plan (rencana) dan Build (kerjakan). Plan punya beberapa metode (bawaan Zandor,
//! Matt Pocock yang dibundel, atau skill pilihan pengguna). Grill me lama dilebur ke Plan.
//! Mode non-Build dikirim sebagai teks sintetis per giliran (tidak tampil sebagai pesan pengguna), sehingga berlaku
//! sama untuk engine OpenCode maupun agent ACP.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkMode {
    Plan,
    #[default]
    Build,
}

/// Mode bawaan sesi baru dari Pengaturan → Chat (`defaultWorkMode`).
pub fn default_from(cx: &gpui::App) -> WorkMode {
    super::settings::SettingsStore::try_global(cx).map_or(WorkMode::Build, |s| WorkMode::parse(&s.read(cx).str("defaultWorkMode")))
}

pub const ALL: [WorkMode; 2] = [WorkMode::Plan, WorkMode::Build];

/// Kunci pengaturan metode Plan yang aktif: `""` = Zandor, [`METHOD_POCOCK`], atau nama skill.
pub const METHOD_SETTING: &str = "planSkill";
/// Kunci pengaturan daftar skill tambahan yang muncul sebagai metode Plan.
pub const METHODS_SETTING: &str = "planMethods";
pub const METHOD_POCOCK: &str = "pocock";
/// Skill "grilling" karya Matt Pocock (MIT, lihat LICENSE di sebelahnya), dibundel tanpa perubahan.
const POCOCK_SKILL: &str = include_str!("../../assets/skills/mattpocock-grilling/SKILL.md");

/// Metode Plan yang bisa dipilih: (id, label). Dua bawaan lalu skill tambahan pengguna yang masih terpasang.
pub fn plan_methods(cx: &gpui::App, zandor_label: &str) -> Vec<(String, String)> {
    let mut out = vec![(String::new(), zandor_label.to_string()), (METHOD_POCOCK.to_string(), "Matt Pocock".to_string())];
    let extra = super::settings::SettingsStore::try_global(cx).map(|s| s.read(cx).get(METHODS_SETTING)).unwrap_or_default();
    let names: Vec<String> = extra.as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
    if !names.is_empty() {
        let paths = super::acp::zandor::Paths::new(super::services::app_data_dir());
        let installed = super::acp::zandor::skills(&paths, "");
        for n in names {
            if installed.iter().any(|s| s.name == n) && !out.iter().any(|(id, _)| *id == n) {
                out.push((n.clone(), n));
            }
        }
    }
    out
}

/// Metode Plan aktif (`planSkill`).
pub fn plan_method(cx: &gpui::App) -> String {
    super::settings::SettingsStore::try_global(cx).map(|s| s.read(cx).str(METHOD_SETTING)).unwrap_or_default()
}

impl WorkMode {
    pub fn id(self) -> &'static str {
        match self {
            WorkMode::Plan => "plan",
            WorkMode::Build => "build",
        }
    }
    /// `grill` (mode lama) dibaca sebagai Plan.
    pub fn parse(s: &str) -> Self {
        match s {
            "plan" | "grill" => WorkMode::Plan,
            _ => WorkMode::Build,
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            WorkMode::Plan => "list_checks",
            WorkMode::Build => "hammer",
        }
    }
    /// Kunci i18n label tab.
    pub fn label_key(self) -> &'static str {
        match self {
            WorkMode::Plan => "workmode.plan",
            WorkMode::Build => "workmode.build",
        }
    }
    /// Urutan Shift+Tab: Plan ↔ Build.
    pub fn next(self) -> Self {
        match self {
            WorkMode::Plan => WorkMode::Build,
            WorkMode::Build => WorkMode::Plan,
        }
    }
    /// Agent engine OpenCode: Plan memakai agent `plan` bawaan engine (edit berkas ditolak engine).
    pub fn engine_agent(self) -> &'static str {
        if self == WorkMode::Build { "build" } else { "plan" }
    }
    /// Instruksi giliran ini menurut metode Plan aktif. Skill pengguna yang sudah tidak ada jatuh ke bawaan Zandor.
    pub fn instruction_for(self, cx: &gpui::App) -> Option<String> {
        let base = self.instruction()?;
        Some(method_instruction(&plan_method(cx), base, |name| {
            let paths = super::acp::zandor::Paths::new(super::services::app_data_dir());
            super::acp::zandor::skills(&paths, "").into_iter().find(|s| s.name == name).and_then(|s| std::fs::read_to_string(&s.file).ok())
        }))
    }
    /// Instruksi sintetis untuk giliran ini; `None` untuk Build (perilaku normal).
    pub fn instruction(self) -> Option<&'static str> {
        match self {
            WorkMode::Plan => Some(PLAN),
            WorkMode::Build => None,
        }
    }
}

fn method_instruction(method: &str, base: &str, read_skill: impl Fn(&str) -> Option<String>) -> String {
    match method.trim() {
        "" => base.to_string(),
        METHOD_POCOCK => with_skill("grilling (Matt Pocock)", POCOCK_SKILL),
        name => read_skill(name).map(|b| with_skill(name, &b)).unwrap_or_else(|| base.to_string()),
    }
}

const PLAN: &str = "[Mode Zandor: PLAN] Susun rencana kerja, jangan mengerjakannya. Jangan mengubah, membuat, atau \
menghapus berkas dan jangan menjalankan perintah yang mengubah apa pun; membaca dan mencari berkas boleh. Bila ada \
keputusan yang belum jelas, tanyakan dulu lewat tool pertanyaan (question) bila tersedia, bukan sebagai teks di \
jawaban: kumpulkan pertanyaan satu ronde dalam satu panggilan, opsi pertama = rekomendasi Anda (beri label \
\"(Rekomendasi)\"), lalu tunggu jawabannya. Tanpa tool itu, tanyakan sebagai teks. Lalu tulis rencana bernomor yang konkret (berkas yang disentuh, langkah, risiko, cara verifikasi). \
Periksa skill yang tersedia, lalu tambahkan bagian \"Skill yang dipakai\" berisi skill relevan per langkah; bila ada \
beberapa skill yang mirip, tanyakan pilihan pengguna beserta rekomendasi Anda, dan bila tidak ada yang relevan tulis \
\"tidak ada\". Akhiri dengan \
rencana lalu berhenti dan tunggu persetujuan pengguna.";

/// Format pertanyaan di skill (mis. teks ❓/➡) dialihkan ke tool pertanyaan agar tampil sebagai kartu yang bisa diklik.
const QUESTION_TOOL: &str = "Catatan Zandor (mengalahkan format pertanyaan di skill): bila tool pertanyaan (question) \
tersedia, JANGAN menulis pertanyaan sebagai teks di jawaban. Ajukan semua pertanyaan satu ronde lewat satu panggilan \
tool itu: satu entri per pertanyaan (judul singkat + isi), pilihan jawaban sebagai opsi, dan opsi pertama = jawaban \
yang Anda rekomendasikan dengan label diakhiri \"(Rekomendasi)\". Tunggu jawaban sebelum ronde berikutnya.";

/// Instruksi metode Plan berbasis skill: isi skill diikuti, aturan Plan Zandor tetap berlaku.
pub fn with_skill(name: &str, body: &str) -> String {
    format!(
        "[Mode Zandor: PLAN] Untuk giliran ini ikuti skill \"{name}\" di bawah. Aturan tetap: jangan mengubah, membuat, \
atau menghapus berkas dan jangan menjalankan perintah yang mengubah apa pun; membaca berkas boleh. Setelah pemahaman \
bersama tercapai, tulis rencana kerja bernomor (berkas yang disentuh, langkah, risiko, cara verifikasi) plus bagian \
\"Skill yang dipakai\" (periksa skill yang tersedia, cantumkan skill relevan per langkah, tanyakan bila ada beberapa \
yang mirip) lalu berhenti. Jangan mulai mengerjakan sebelum pengguna menyetujui.\n\n<skill name=\"{name}\">\n{}\n</skill>\n\n{QUESTION_TOOL}",
        body.trim()
    )
}

/// Giliran Plan berisi rencana jadi (bukan masih wawancara/bertanya)? Instruksi Plan mewajibkan bagian
/// "Skill yang dipakai" di rencana akhir, jadi bagian itu dipakai sebagai penanda.
pub fn looks_like_plan(text: &str) -> bool {
    let low = text.to_lowercase();
    ["skill yang dipakai", "skill yang digunakan", "skills used", "skills to use"].iter().any(|k| low.contains(k))
}

/// Mode dari penanda instruksi sintetis (`[Mode Zandor: …]`) di pesan pengguna terakhir; tanpa penanda = Build.
pub fn mode_from_user(msgs: &[&super::types::ChatMessage]) -> WorkMode {
    let Some(u) = msgs.iter().rev().find(|m| m.info.role == super::types::Role::User) else { return WorkMode::Build };
    for p in &u.parts {
        if let super::types::PartKind::Text { text, synthetic: true } = &p.kind {
            if text.starts_with("[Mode Zandor: GRILL ME]") {
                return WorkMode::Plan;
            }
            if text.starts_with("[Mode Zandor: PLAN]") {
                return WorkMode::Plan;
            }
        }
    }
    WorkMode::Build
}

/// Teks giliran asisten terakhir (semua pesan asisten setelah pesan pengguna terakhir, karena engine bisa memecah satu
/// giliran jadi beberapa pesan).
pub fn last_turn_text(msgs: &[&super::types::ChatMessage]) -> String {
    let start = msgs.iter().rposition(|m| m.info.role == super::types::Role::User).map_or(0, |i| i + 1);
    msgs[start..].iter().map(|m| super::chat::message_text(m)).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n")
}

/// Nama berkas dokumen di folder sesi: rencana (Plan) dan ringkasan kebutuhan hasil wawancara (Grill me).
pub const PLAN_FILE: &str = "plan.md";
pub const PRD_FILE: &str = "prd.md";

/// Jalur dokumen sesi di folder data Zandor (`plans/<sesi>/<file>`). Tidak pernah di folder project, jadi tidak
/// bentrok dengan `plan.md`/`prd.md` milik project dan repo pengguna tetap bersih.
pub fn doc_path(sid: &str, file: &str) -> std::path::PathBuf {
    let sub: String = sid.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
    super::services::app_data_dir().join("plans").join(sub).join(file)
}

/// Simpan dokumen sesi (revisi menimpa berkas yang sama) lalu kembalikan jalurnya.
pub fn save_doc(sid: &str, file: &str, title: &str, body: &str) -> std::io::Result<std::path::PathBuf> {
    let path = doc_path(sid, file);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, plan_markdown(title, body))?;
    Ok(path)
}

pub fn plan_markdown(title: &str, body: &str) -> String {
    let title = title.trim();
    if body.trim_start().starts_with("# ") || title.is_empty() {
        format!("{}\n", body.trim())
    } else {
        format!("# {title}\n\n{}\n", body.trim())
    }
}

/// Pesan yang dikirim tombol "Jalankan" pada kartu rencana (mode beralih ke Build).
pub const RUN_PLAN_PROMPT: &str = "Rencana disetujui. Kerjakan rencana di atas sekarang, pakai skill yang tercantum di bagian \"Skill yang dipakai\".";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn siklus_dan_parse() {
        assert_eq!(WorkMode::Build.next(), WorkMode::Plan);
        assert_eq!(WorkMode::Plan.next(), WorkMode::Build);
        assert_eq!(WorkMode::parse("grill"), WorkMode::Plan);
        for m in ALL {
            assert_eq!(WorkMode::parse(m.id()), m);
        }
        assert_eq!(WorkMode::parse("x"), WorkMode::Build);
        assert!(WorkMode::Build.instruction().is_none());
        assert!(WorkMode::Plan.instruction().is_some_and(|p| p.contains("Skill yang dipakai")));
        assert!(with_skill("x", "isi").contains("Skill yang dipakai"));
    }
    #[test]
    fn metode_plan() {
        let none = |_: &str| None;
        assert_eq!(method_instruction("", PLAN, none), PLAN);
        let p = method_instruction(METHOD_POCOCK, PLAN, none);
        assert!(p.starts_with("[Mode Zandor: PLAN]") && p.contains("design tree"));
        assert_eq!(method_instruction("hilang", PLAN, none), PLAN);
        assert!(method_instruction("x", PLAN, |_| Some("isi".into())).contains("<skill name=\"x\">\nisi\n</skill>"));
    }
    #[test]
    fn deteksi_rencana_jadi() {
        assert!(looks_like_plan("1. Buat index.html\n\n## Skill yang dipakai\n- tidak ada"));
        assert!(!looks_like_plan("Pertanyaan 1 — Bidang?\n1. Developer (Rekomendasi)\n2. Desainer"));
    }
    #[test]
    fn markdown_rencana() {
        assert_eq!(plan_markdown("Landing page", "1. Buat index.html"), "# Landing page\n\n1. Buat index.html\n");
        assert_eq!(plan_markdown("x", "# Rencana\n- a"), "# Rencana\n- a\n");
        assert_eq!(plan_markdown("", " a "), "a\n");
    }
}
