//! Penanda ganti model di chat: membandingkan model & varian (penalaran) pesan pengguna dengan pesan pengguna
//! sebelumnya. Pindah engine (OpenCode ↔ agent ACP, atau antar agent) berarti riwayat dioper sebagai teks konteks
//! (lihat `acp::convert::history_text`), jadi ditandai terpisah dari ganti model biasa.
use super::types::{ChatMessage, MessageInfo, PartKind, Role};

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

/// Pesan pengguna penanda ringkasan: compaction OpenCode (`Some(auto)`), atau perintah `/compact` yang diteruskan ke
/// agent ACP (Claude Code meringkas konteksnya sendiri) → `Some(false)`.
pub fn compaction(m: &ChatMessage) -> Option<bool> {
    if m.info.role != Role::User {
        return None;
    }
    m.parts
        .iter()
        .find_map(|p| match p.kind {
            PartKind::Compaction { auto } => Some(auto),
            _ => None,
        })
        .or_else(|| {
            let typed: Vec<&str> = m.parts.iter().filter_map(|p| match &p.kind {
                PartKind::Text { text, synthetic: false } => Some(text.trim()),
                _ => None,
            }).collect();
            (typed.len() == 1 && (typed[0] == "/compact" || typed[0].starts_with("/compact "))).then_some(false)
        })
}

/// Jawaban tanpa teks sama sekali (mis. agent ACP setelah `/compact` bawaannya).
pub fn is_silent(m: &ChatMessage) -> bool {
    m.info.role == Role::Assistant
        && m.info.error.is_none()
        && !m.parts.iter().any(|p| matches!(&p.kind, PartKind::Text { text, .. } if !text.trim().is_empty()))
}

/// Jawaban berisi ringkasan percakapan: buatan adapter v2 (id berakhiran `_ringkasan`) atau compact Zandor untuk agent ACP
/// (teks diawali judul ringkasan).
pub fn is_summary(m: &ChatMessage) -> bool {
    m.info.role == Role::Assistant
        && (m.info.id.ends_with(super::v2::SUMMARY_SUFFIX)
            // Ringkasan OpenCode (auto/manual) ditulis agent khusus `compaction`, juga saat masih di-stream.
            || m.info.agent.as_deref() == Some("compaction")
            || m.parts.iter().any(|p| matches!(&p.kind, PartKind::Text { text, .. } if text.starts_with(super::acp::convert::SUMMARY_TITLE))))
}

/// Ukuran konteks panggilan terakhir sebuah jawaban: total yang dilaporkan engine (masukan + cache + keluaran), sama
/// dengan angka chip token di jawaban. Tidak dijumlah sendiri karena agent ACP sudah memasukkan cache ke `input`
/// sedangkan OpenCode tidak. None bila engine tidak melaporkan token.
pub fn context_tokens(info: &MessageInfo) -> Option<f64> {
    let u = info.tokens.as_ref()?;
    let n = u.total;
    (info.role == Role::Assistant && n > 0.).then_some(n)
}

/// Ukuran konteks sebelum → sesudah ringkasan. Sebelum = jawaban terakhir di `before`. Sesudah = jawaban pertama di
/// `after` yang melaporkan token; bila belum ada, keluaran `summary` (isi ringkasan saja, tanpa instruksi sistem) dipakai
/// sebagai perkiraan (`true`).
pub fn compaction_sizes<'a>(
    before: impl DoubleEndedIterator<Item = &'a MessageInfo>,
    summary: Option<&MessageInfo>,
    mut after: impl Iterator<Item = &'a MessageInfo>,
) -> Option<(f64, Option<(f64, bool)>)> {
    let from = before.rev().find_map(context_tokens)?;
    let to = after
        .find_map(context_tokens)
        .map(|n| (n, false))
        .or_else(|| summary.and_then(|s| s.tokens.as_ref()).map(|u| u.output).filter(|n| *n > 0.).map(|n| (n, true)));
    Some((from, to))
}

/// Huruf awal tiap kata dibesarkan untuk nama model/provider mentah ("deepseek-v4.1-flash-free" → "Deepseek V4.1 Flash
/// Free"); kata yang sudah berhuruf besar di tengah ("DeepSeek", "GPT") dibiarkan.
pub fn title_case(s: &str) -> String {
    s.split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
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
    fn penanda_ringkasan() {
        use crate::core::types::MessagePart;
        let msg = |role: Role, kinds: Vec<PartKind>| {
            let mut i = info("acp-claude", "sonnet", None);
            i.role = role;
            ChatMessage { info: i, parts: kinds.into_iter().map(|kind| MessagePart { id: "p".into(), message_id: "m".into(), session_id: "s".into(), kind }).collect() }
        };
        let text = |t: &str| PartKind::Text { text: t.into(), synthetic: false };
        assert_eq!(compaction(&msg(Role::User, vec![PartKind::Compaction { auto: true }])), Some(true));
        assert_eq!(compaction(&msg(Role::User, vec![text(" /compact ")])), Some(false));
        assert_eq!(compaction(&msg(Role::User, vec![text("tolong /compact nanti")])), None);
        assert!(is_silent(&msg(Role::Assistant, vec![])));
        assert!(!is_silent(&msg(Role::Assistant, vec![text("halo")])));
        let mut sum = msg(Role::Assistant, vec![text("x")]);
        sum.info.id = format!("msg_1{}", crate::core::v2::SUMMARY_SUFFIX);
        assert!(is_summary(&sum));
        assert!(is_summary(&msg(Role::Assistant, vec![text(&format!("{}

isi", crate::core::acp::convert::SUMMARY_TITLE))])));
    }

    #[test]
    fn ukuran_konteks_ringkasan() {
        use crate::core::types::TokenUsage;
        let ai = |input: f64, output: f64| {
            let mut i = info("opencode", "a", None);
            i.role = Role::Assistant;
            i.tokens = Some(TokenUsage { input, output, cache_read: 0., cache_write: 0., reasoning: 0., total: input + output, cache_reported: false, ..Default::default() });
            i
        };
        let (old, sum, next) = (ai(360_000., 8_000.), ai(368_000., 4_000.), ai(16_000., 600.));
        // Sudah ada jawaban sesudahnya: ukuran nyata.
        assert_eq!(compaction_sizes([&old].into_iter(), Some(&sum), [&next].into_iter()), Some((368_000., Some((16_600., false)))));
        // Belum ada: perkiraan dari isi ringkasan.
        assert_eq!(compaction_sizes([&old].into_iter(), Some(&sum), std::iter::empty()), Some((368_000., Some((4_000., true)))));
        // Tanpa ringkasan (agent ACP) dan tanpa jawaban sesudahnya: hanya ukuran sebelum.
        assert_eq!(compaction_sizes([&old].into_iter(), None, std::iter::empty()), Some((368_000., None)));
        // Tanpa laporan token sebelumnya: tidak ditampilkan.
        assert_eq!(compaction_sizes(std::iter::empty(), Some(&sum), [&next].into_iter()), None);
    }

    #[test]
    fn huruf_besar_awal_kata() {
        assert_eq!(title_case("deepseek-v4.1-flash-free"), "Deepseek V4.1 Flash Free");
        assert_eq!(title_case("opencode"), "Opencode");
        assert_eq!(title_case("DeepSeek V4.1 Flash Free"), "DeepSeek V4.1 Flash Free");
        assert_eq!(title_case("sonnet"), "Sonnet");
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
