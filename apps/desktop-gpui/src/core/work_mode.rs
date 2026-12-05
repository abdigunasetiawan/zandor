//! Mode kerja agent di composer: Grill me (wawancara), Plan (rencana), Build (kerjakan).
//! Mode non-Build dikirim sebagai teks sintetis per giliran (tidak tampil sebagai pesan pengguna), sehingga berlaku
//! sama untuk engine OpenCode maupun agent ACP.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkMode {
    Grill,
    Plan,
    #[default]
    Build,
}

/// Mode bawaan sesi baru dari Pengaturan → Chat (`defaultWorkMode`).
pub fn default_from(cx: &gpui::App) -> WorkMode {
    super::settings::SettingsStore::try_global(cx).map_or(WorkMode::Build, |s| WorkMode::parse(&s.read(cx).str("defaultWorkMode")))
}

pub const ALL: [WorkMode; 3] = [WorkMode::Grill, WorkMode::Plan, WorkMode::Build];

impl WorkMode {
    pub fn id(self) -> &'static str {
        match self {
            WorkMode::Grill => "grill",
            WorkMode::Plan => "plan",
            WorkMode::Build => "build",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "grill" => WorkMode::Grill,
            "plan" => WorkMode::Plan,
            _ => WorkMode::Build,
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            WorkMode::Grill => "chat",
            WorkMode::Plan => "list_checks",
            WorkMode::Build => "hammer",
        }
    }
    /// Kunci i18n label tab.
    pub fn label_key(self) -> &'static str {
        match self {
            WorkMode::Grill => "workmode.grill",
            WorkMode::Plan => "workmode.plan",
            WorkMode::Build => "workmode.build",
        }
    }
    /// Urutan Shift+Tab: Grill → Plan → Build → Grill.
    pub fn next(self) -> Self {
        match self {
            WorkMode::Grill => WorkMode::Plan,
            WorkMode::Plan => WorkMode::Build,
            WorkMode::Build => WorkMode::Grill,
        }
    }
    /// Agent engine OpenCode: Grill me dan Plan memakai agent `plan` bawaan engine (edit berkas ditolak engine).
    pub fn engine_agent(self) -> &'static str {
        if self == WorkMode::Build { "build" } else { "plan" }
    }
    /// Kunci pengaturan skill pilihan pengguna untuk mode ini (`grillSkill`/`planSkill`).
    pub fn skill_setting(self) -> Option<&'static str> {
        match self {
            WorkMode::Grill => Some("grillSkill"),
            WorkMode::Plan => Some("planSkill"),
            WorkMode::Build => None,
        }
    }
    /// Instruksi giliran ini: bila pengguna memilih skill untuk mode ini dan skill itu ada, isi skill dipakai
    /// (dengan larangan mengubah berkas tetap berlaku); bila tidak, instruksi bawaan.
    pub fn instruction_for(self, cx: &gpui::App) -> Option<String> {
        let base = self.instruction()?;
        let name = self.skill_setting().and_then(|k| super::settings::SettingsStore::try_global(cx).map(|s| s.read(cx).str(k))).unwrap_or_default();
        if name.trim().is_empty() {
            return Some(base.to_string());
        }
        let paths = super::acp::zandor::Paths::new(super::services::app_data_dir());
        let body = super::acp::zandor::skills(&paths, "").into_iter().find(|s| s.name == name).and_then(|s| std::fs::read_to_string(&s.file).ok());
        Some(match body {
            Some(b) => with_skill(self, &name, &b),
            None => base.to_string(),
        })
    }
    /// Instruksi sintetis untuk giliran ini; `None` untuk Build (perilaku normal).
    pub fn instruction(self) -> Option<&'static str> {
        match self {
            WorkMode::Grill => Some(GRILL),
            WorkMode::Plan => Some(PLAN),
            WorkMode::Build => None,
        }
    }
}

const GRILL: &str = "[Mode Zandor: GRILL ME] Pengguna meminta Anda mewawancarainya sebelum ada pekerjaan. \
Jangan mengubah, membuat, atau menghapus berkas dan jangan menjalankan perintah yang mengubah apa pun; membaca berkas \
untuk memahami konteks boleh. Ajukan pertanyaan tajam satu per satu (pakai tool pertanyaan bila tersedia), sertakan \
rekomendasi Anda di tiap pertanyaan, dan gali asumsi, batasan, kasus tepi, serta kriteria selesai. Bila semua sudah \
jelas, tulis ringkasan keputusan dalam daftar singkat lalu berhenti; jangan mulai mengerjakan.";

const PLAN: &str = "[Mode Zandor: PLAN] Susun rencana kerja, jangan mengerjakannya. Jangan mengubah, membuat, atau \
menghapus berkas dan jangan menjalankan perintah yang mengubah apa pun; membaca dan mencari berkas boleh. Tulis rencana \
bernomor yang konkret (berkas yang disentuh, langkah, risiko, cara verifikasi). Bila ada keputusan yang belum jelas, \
tanyakan dulu. Akhiri dengan rencana lalu berhenti dan tunggu persetujuan pengguna.";

/// Instruksi mode berbasis skill pilihan pengguna.
pub fn with_skill(mode: WorkMode, name: &str, body: &str) -> String {
    let tag = if mode == WorkMode::Grill { "GRILL ME" } else { "PLAN" };
    format!(
        "[Mode Zandor: {tag}] Untuk giliran ini ikuti skill \"{name}\" di bawah. Aturan tetap: jangan mengubah, membuat, \
atau menghapus berkas dan jangan menjalankan perintah yang mengubah apa pun; membaca berkas boleh. Jangan mulai \
mengerjakan sebelum pengguna menyetujui.\n\n<skill name=\"{name}\">\n{}\n</skill>",
        body.trim()
    )
}

/// Mode dari penanda instruksi sintetis (`[Mode Zandor: …]`) di pesan pengguna terakhir; tanpa penanda = Build.
pub fn mode_from_user(msgs: &[&super::types::ChatMessage]) -> WorkMode {
    let Some(u) = msgs.iter().rev().find(|m| m.info.role == super::types::Role::User) else { return WorkMode::Build };
    for p in &u.parts {
        if let super::types::PartKind::Text { text, synthetic: true } = &p.kind {
            if text.starts_with("[Mode Zandor: GRILL ME]") {
                return WorkMode::Grill;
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
pub const RUN_PLAN_PROMPT: &str = "Rencana disetujui. Kerjakan rencana di atas sekarang.";
/// Pesan tombol "Lanjut ke Plan" setelah wawancara Grill me.
pub const TO_PLAN_PROMPT: &str = "Wawancara cukup. Susun rencana kerja berdasarkan jawaban di atas.";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn siklus_dan_parse() {
        assert_eq!(WorkMode::Build.next(), WorkMode::Grill);
        assert_eq!(WorkMode::Grill.next().next(), WorkMode::Build);
        for m in ALL {
            assert_eq!(WorkMode::parse(m.id()), m);
        }
        assert_eq!(WorkMode::parse("x"), WorkMode::Build);
        assert!(WorkMode::Build.instruction().is_none());
        assert!(WorkMode::Plan.instruction().is_some());
    }
    #[test]
    fn markdown_rencana() {
        assert_eq!(plan_markdown("Landing page", "1. Buat index.html"), "# Landing page\n\n1. Buat index.html\n");
        assert_eq!(plan_markdown("x", "# Rencana\n- a"), "# Rencana\n- a\n");
        assert_eq!(plan_markdown("", " a "), "a\n");
    }
}
