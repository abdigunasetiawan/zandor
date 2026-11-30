//! Kebijakan konteks: batas konteks yang bisa diatur, ambang auto compact, dan pengecekan muat-tidaknya riwayat
//! sesi ke jendela konteks model baru. Murni (tanpa UI/engine) agar mudah diuji.

/// Batas konteks efektif: `max` (0 = ikut model) membatasi, tidak pernah melampaui batas asli model.
/// Model tanpa batas yang diketahui + `max` > 0 memakai `max`.
pub fn effective_limit(model_limit: Option<u64>, max: u64) -> Option<u64> {
    match (model_limit.filter(|l| *l > 0), max) {
        (l, 0) => l,
        (Some(l), m) => Some(l.min(m)),
        (None, m) => Some(m),
    }
}

/// Auto compact dipicu bila token konteks terakhir mencapai `threshold_pct`% dari batas.
pub fn should_auto_compact(used: Option<f64>, limit: Option<u64>, threshold_pct: f64) -> bool {
    match (used, limit.filter(|l| *l > 0)) {
        (Some(u), Some(l)) => u / l as f64 * 100. >= threshold_pct,
        _ => false,
    }
}

/// Hasil pengecekan saat model diganti di tengah sesi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchFit {
    /// Riwayat masih muat di model baru (di bawah ambang).
    Fits,
    /// Riwayat tidak muat / terlalu mepet di model baru: ringkas dulu (dengan model lama yang lebih besar).
    NeedsCompact,
    /// Batas model baru atau pemakaian sesi belum diketahui: tidak ada yang bisa dinilai.
    Unknown,
}

pub fn switch_fit(used: Option<f64>, new_limit: Option<u64>, threshold_pct: f64) -> SwitchFit {
    match (used, new_limit.filter(|l| *l > 0)) {
        (Some(_), Some(_)) if should_auto_compact(used, new_limit, threshold_pct) => SwitchFit::NeedsCompact,
        (Some(_), Some(_)) => SwitchFit::Fits,
        _ => SwitchFit::Unknown,
    }
}

/// Batas atas riwayat yang dioper ke model/engine lain (token). Riwayat lebih besar → diringkas dulu (bila auto compact
/// aktif) atau pesan tertua dilewati.
pub const HANDOFF_TOKEN_CAP: u64 = 40_000;
/// Anggaran paling kecil: pertukaran terakhir tetap terkirim walau jendela model sangat kecil.
pub const HANDOFF_TOKEN_FLOOR: u64 = 1_000;
/// Jendela yang dipakai bila batas model tujuan belum diketahui.
pub const UNKNOWN_WINDOW: u64 = 128_000;

/// Perkiraan token teks (≈ 4 byte UTF-8 per token, seperti t3code).
pub fn estimate_tokens(text: &str) -> u64 {
    (text.len() as u64).div_ceil(4)
}

/// Anggaran token riwayat yang dioper ke model tujuan (pola `handoffBudget` t3code): jendela model dikurangi konteks
/// yang sudah ada di sana (`native`), pesan saat ini (`current`), dan cadangan kerja (¼ jendela, min 16k, maks ½
/// jendela) untuk system prompt, alat, dan jawaban. Dibatasi `HANDOFF_TOKEN_CAP`/`HANDOFF_TOKEN_FLOOR`.
pub fn handoff_budget(window: Option<u64>, native: u64, current: u64) -> u64 {
    let w = window.filter(|w| *w > 0).unwrap_or(UNKNOWN_WINDOW);
    let reserve = (w / 4).max(16_000).min(w / 2);
    w.saturating_sub(native + current + reserve).clamp(HANDOFF_TOKEN_FLOOR, HANDOFF_TOKEN_CAP)
}

/// Batas jendela asli per model (`provider/model`), diisi dari daftar model (engine + agent ACP) agar jalur serah
/// terima di engine/host ACP tahu ukuran model tujuan tanpa akses ke UI.
static LIMITS: std::sync::RwLock<Option<std::collections::HashMap<String, u64>>> = std::sync::RwLock::new(None);

pub fn set_model_limits(limits: std::collections::HashMap<String, u64>) {
    if let Ok(mut l) = LIMITS.write() {
        *l = Some(limits);
    }
}

pub fn model_limit(provider_id: &str, model_id: &str) -> Option<u64> {
    LIMITS.read().ok()?.as_ref()?.get(&format!("{provider_id}/{model_id}")).copied().filter(|l| *l > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anggaran_serah_terima_mengikuti_jendela_model_tujuan() {
        // jendela besar: dibatasi cap
        assert_eq!(handoff_budget(Some(1_000_000), 0, 0), HANDOFF_TOKEN_CAP);
        // 32k: cadangan 16k → sisa 16k, dikurangi konteks yang sudah ada dan pesan saat ini
        assert_eq!(handoff_budget(Some(32_000), 4_000, 1_000), 11_000);
        // jendela kecil: cadangan setengah jendela, tidak pernah di bawah floor
        assert_eq!(handoff_budget(Some(8_000), 0, 0), 4_000);
        assert_eq!(handoff_budget(Some(8_000), 7_000, 0), HANDOFF_TOKEN_FLOOR);
        // tidak diketahui: anggap 128k
        assert_eq!(handoff_budget(None, 0, 0), 40_000);
        assert_eq!(estimate_tokens("abcde"), 2);
    }

    #[test]
    fn effective_limit_caps_but_never_raises() {
        assert_eq!(effective_limit(Some(1_000_000), 0), Some(1_000_000));
        assert_eq!(effective_limit(Some(1_000_000), 128_000), Some(128_000));
        assert_eq!(effective_limit(Some(64_000), 128_000), Some(64_000));
        assert_eq!(effective_limit(None, 0), None);
        assert_eq!(effective_limit(None, 128_000), Some(128_000));
        assert_eq!(effective_limit(Some(0), 0), None);
    }

    #[test]
    fn auto_compact_threshold() {
        assert!(should_auto_compact(Some(90_000.), Some(100_000), 90.));
        assert!(!should_auto_compact(Some(89_999.), Some(100_000), 90.));
        assert!(!should_auto_compact(None, Some(100_000), 90.));
        assert!(!should_auto_compact(Some(1.), None, 90.));
        assert!(!should_auto_compact(Some(1.), Some(0), 90.));
    }

    #[test]
    fn switch_to_smaller_model() {
        // 300K di sesi, pindah dari model 1M ke model 128K: harus diringkas dulu.
        assert_eq!(switch_fit(Some(300_000.), Some(128_000), 90.), SwitchFit::NeedsCompact);
        // 50K masih muat.
        assert_eq!(switch_fit(Some(50_000.), Some(128_000), 90.), SwitchFit::Fits);
        // Mepet ambang juga dianggap perlu.
        assert_eq!(switch_fit(Some(120_000.), Some(128_000), 90.), SwitchFit::NeedsCompact);
        assert_eq!(switch_fit(None, Some(128_000), 90.), SwitchFit::Unknown);
        assert_eq!(switch_fit(Some(10.), None, 90.), SwitchFit::Unknown);
    }
}
