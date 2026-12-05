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
}
