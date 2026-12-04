//! Saluran build Zandor: **publik** (dijual) dan **insider** (testing pemilik).
//!
//! Model gratis opencode (Zen free tier) hanya boleh untuk pemakaian sendiri menurut Syarat Layanan opencode
//! (restriksi 14: tidak boleh disalurkan ke pihak ketiga tanpa izin tertulis). Build publik menyembunyikannya;
//! build insider (fitur Cargo `insider`, juga setiap build debug) tetap menampilkannya untuk testing.

/// `true` pada build insider: `cargo build --features insider` atau build debug harian.
pub const INSIDER: bool = cfg!(feature = "insider") || cfg!(debug_assertions);

/// Nama saluran untuk label UI dan manifes pembaruan.
pub const NAME: &str = if INSIDER { "insider" } else { "publik" };

/// Model gratis dari provider `opencode` (layanan Zen): tarif nol, tanpa tarif, atau ber-id `*-free`.
/// Model Zen berbayar (akun & saldo milik pengguna) tidak termasuk.
pub fn is_free_opencode(provider_id: &str, model_id: &str, price: Option<&super::pricing::ModelPrice>) -> bool {
    if provider_id != "opencode" {
        return false;
    }
    let id = model_id.to_ascii_lowercase();
    id.ends_with("-free") || id.contains("-free-") || id == "big-pickle" || price.is_none_or(|p| p.input == 0.0 && p.output == 0.0)
}

/// Boleh ditawarkan di saluran ini?
pub fn model_allowed(m: &super::engine::ModelOption) -> bool {
    INSIDER || !is_free_opencode(&m.provider_id, &m.model_id, m.price.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::pricing::ModelPrice;

    fn price(i: f64, o: f64) -> ModelPrice {
        ModelPrice { input: i, output: o, cache_read: None, cache_write: None }
    }

    #[test]
    fn model_gratis_opencode_dikenali() {
        assert!(is_free_opencode("opencode", "big-pickle", Some(&price(1.0, 1.0))));
        assert!(is_free_opencode("opencode", "deepseek-v4-flash-free", Some(&price(1.0, 1.0))));
        assert!(is_free_opencode("opencode", "x", Some(&price(0.0, 0.0))));
        assert!(is_free_opencode("opencode", "x", None));
        assert!(!is_free_opencode("opencode", "claude-sonnet-5", Some(&price(3.0, 15.0))));
        assert!(!is_free_opencode("openrouter", "qwen-free", None));
    }

    #[test]
    fn build_tes_adalah_insider() {
        // Tes berjalan di profil debug: insider, semua model tetap ditawarkan.
        assert!(INSIDER);
        assert_eq!(NAME, "insider");
    }
}
