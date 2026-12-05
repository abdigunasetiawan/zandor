//! Penanda ganti model di chat: membandingkan model & varian (penalaran) pesan pengguna dengan pesan pengguna
//! sebelumnya. Pindah engine (OpenCode ↔ agent ACP, atau antar agent) berarti riwayat dioper sebagai teks konteks
//! (lihat `acp::convert::history_text`), jadi ditandai terpisah dari ganti model biasa.
use super::types::{MessageInfo, Role};

#[derive(Clone, Debug, PartialEq)]
pub struct Side {
    pub provider_id: String,
    pub model_id: String,
    /// Varian efektif (pilihan pengguna atau bawaan model); None = tidak diketahui.
    pub variant: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Switch {
    pub from: Side,
    pub to: Side,
    pub model_changed: bool,
    pub variant_changed: bool,
    /// Engine berbeda: model baru tidak berbagi sesi dengan model lama; riwayat dioper sebagai teks.
    pub handoff: bool,
}

/// Engine yang menjalankan provider: id provider ACP untuk agent CLI, "opencode" untuk sisanya.
fn engine_of(provider_id: &str) -> &str {
    if super::acp::agents::is_acp_provider(provider_id) { provider_id } else { "opencode" }
}

fn side(info: &MessageInfo, default_variant: &dyn Fn(&str, &str) -> Option<String>) -> Option<Side> {
    let pid = info.provider_id.clone()?;
    let mid = info.model_id.clone()?;
    let variant = info.variant.clone().filter(|v| !v.is_empty()).or_else(|| default_variant(&pid, &mid));
    Some(Side { provider_id: pid, model_id: mid, variant })
}

/// Perubahan antara dua pesan pengguna berurutan. Varian hanya dibandingkan bila keduanya diketahui (pesan lama
/// sebelum varian dicatat tidak memunculkan penanda palsu).
pub fn between(prev: &MessageInfo, cur: &MessageInfo, default_variant: &dyn Fn(&str, &str) -> Option<String>) -> Option<Switch> {
    let from = side(prev, default_variant)?;
    let to = side(cur, default_variant)?;
    let model_changed = from.provider_id != to.provider_id || from.model_id != to.model_id;
    let variant_changed = matches!((&from.variant, &to.variant), (Some(a), Some(b)) if a != b);
    if !model_changed && !variant_changed {
        return None;
    }
    let handoff = engine_of(&from.provider_id) != engine_of(&to.provider_id);
    Some(Switch { from, to, model_changed, variant_changed, handoff })
}

/// Model yang menjawab sebelum dan sesudah sebuah pesan pengguna: pesan asisten terakhir di `before`, dan pesan
/// asisten pertama di `after` sebelum pesan pengguna berikutnya. Pesan asisten yang dipakai karena engine v2 hanya
/// mencatat model (dan varian) di sana.
pub fn around<'a>(before: impl DoubleEndedIterator<Item = &'a MessageInfo>, after: impl Iterator<Item = &'a MessageInfo>) -> Option<(&'a MessageInfo, &'a MessageInfo)> {
    let has = |i: &MessageInfo| i.role == Role::Assistant && i.model_id.is_some();
    let prev = before.rev().find(|i| has(i))?;
    let next = after.take_while(|i| i.role != Role::User).find(|i| has(i))?;
    Some((prev, next))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(pid: &str, mid: &str, variant: Option<&str>) -> MessageInfo {
        MessageInfo {
            id: "m".into(),
            session_id: "s".into(),
            role: Role::User,
            created: 0.,
            completed: None,
            parent_id: None,
            agent: None,
            provider_id: Some(pid.into()),
            variant: variant.map(String::from),
            model_id: Some(mid.into()),
            finish: None,
            error: None,
            tokens: None,
            cost: None,
        }
    }

    #[test]
    fn penanda_ganti_model_dan_penalaran() {
        let none = |_: &str, _: &str| None;
        // Sama persis: tanpa penanda.
        assert!(between(&info("opencode", "a", Some("high")), &info("opencode", "a", Some("high")), &none).is_none());
        // Hanya penalaran.
        let s = between(&info("opencode", "a", Some("high")), &info("opencode", "a", Some("max")), &none).unwrap();
        assert!(!s.model_changed && s.variant_changed && !s.handoff);
        // Varian lama tidak tercatat: bukan perubahan penalaran.
        assert!(between(&info("opencode", "a", None), &info("opencode", "a", Some("max")), &none).is_none());
        // Bawaan model mengisi varian yang kosong.
        let def = |_: &str, m: &str| (m == "a").then(|| "medium".to_string());
        assert!(between(&info("opencode", "a", None), &info("opencode", "a", Some("max")), &def).unwrap().variant_changed);
        assert!(between(&info("opencode", "a", None), &info("opencode", "a", Some("medium")), &def).is_none());
        // Ganti model di engine yang sama: bukan serah-terima.
        let s = between(&info("opencode", "a", None), &info("deepseek", "b", None), &none).unwrap();
        assert!(s.model_changed && !s.handoff);
        // OpenCode → Claude Code dan antar agent: serah-terima.
        assert!(between(&info("opencode", "a", None), &info("acp-claude", "sonnet", None), &none).unwrap().handoff);
        assert!(between(&info("acp-codex", "x", None), &info("acp-claude", "sonnet", None), &none).unwrap().handoff);
        assert!(!between(&info("acp-claude", "opus", None), &info("acp-claude", "sonnet", None), &none).unwrap().handoff);
    }

    #[test]
    fn model_sekitar_pesan_pengguna() {
        let mut a1 = info("opencode", "a", Some("low"));
        a1.role = Role::Assistant;
        let mut u = info("opencode", "a", None);
        u.model_id = None;
        let mut a2 = info("opencode", "a", Some("high"));
        a2.role = Role::Assistant;
        let (p, n) = around([&u, &a1].into_iter(), [&a2].into_iter()).unwrap();
        assert_eq!((p.variant.as_deref(), n.variant.as_deref()), (Some("low"), Some("high")));
        // Pesan pengguna berikutnya memutus pencarian: jawaban milik giliran lain tidak dipakai.
        assert!(around([&a1].into_iter(), [&u, &a2].into_iter()).is_none());
        // Pesan pertama sesi: tidak ada pembanding.
        assert!(around(std::iter::empty(), [&a2].into_iter()).is_none());
    }
}
