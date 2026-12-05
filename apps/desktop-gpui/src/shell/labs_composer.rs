//! Labs → Composer: desain sementara baki tambahan di bawah composer (folder, branch, worktree, plugin, dan tab mode
//! Grill me / Plan / Build). Baki lebih sempit dari composer, di tengah, berlatar. Hanya pratinjau tampilan; belum
//! terhubung ke sesi, git, atau agent.
use crate::i18n::I18n;
use crate::theme::{rem, Theme, H2, LABEL, P};
use crate::ui::{button, icon_button, tabs, ButtonVariant, ControlSize, TabItem, TypeExt};
use gpui::{div, prelude::*, px, AnyElement, App, Hsla, SharedString, Window};
use std::rc::Rc;

/// Mode kerja agent: (nilai, label, ikon).
pub const MODES: [(&str, &str, &str); 3] = [("grill", "Grill me", "chat"), ("plan", "Plan", "list_checks"), ("build", "Build", "hammer")];

type OnMode = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

#[derive(Clone, Copy, PartialEq)]
enum Bg {
    Segment,
    Surface,
    Hover,
    Chrome,
    Raised,
    Composer,
}

#[derive(Clone, Copy, PartialEq)]
enum Tabs {
    /// Kanan baki, segmented ringkas.
    Right,
    /// Kiri baki, segmented ringkas.
    Left,
    /// Kanan, segmented ukuran normal.
    RightLarge,
    /// Baris tab sendiri di atas chip konteks.
    Row,
}

#[derive(Clone, Copy)]
struct Spec {
    title: &'static str,
    desc: &'static str,
    /// Jarak sisi kiri/kanan baki terhadap composer (rem).
    inset: f32,
    bg: Bg,
    /// Menempel ke composer (sudut atas siku) atau melayang dengan celah.
    attached: bool,
    tabs: Tabs,
    icon_only: bool,
    border: bool,
    /// Radius baki: `RADIUS_LG` (false) atau pil penuh (true).
    pill: bool,
}

const fn s(title: &'static str, desc: &'static str, inset: f32, bg: Bg, attached: bool, tabs: Tabs, icon_only: bool, border: bool, pill: bool) -> Spec {
    Spec { title, desc, inset, bg, attached, tabs, icon_only, border, pill }
}

const SPECS: [Spec; 20] = [
    s("01 · Baki segment menempel", "Paling dekat dengan gambar acuan: baki redup menempel di bawah, menjorok 1rem.", 1.0, Bg::Segment, true, Tabs::Right, false, false, false),
    s("02 · Baki segment, tab di kiri", "Mode dibaca lebih dulu, konteks di kanan.", 1.0, Bg::Segment, true, Tabs::Left, false, false, false),
    s("03 · Baki surface menempel", "Latar surface sedikit lebih terang dari segment.", 1.0, Bg::Surface, true, Tabs::Right, false, false, false),
    s("04 · Baki hover tipis", "Latar alpha fg; menyatu di tema terang maupun gelap.", 1.0, Bg::Hover, true, Tabs::Right, false, false, false),
    s("05 · Baki chrome", "Mengikuti warna Sidebar/rel alat.", 1.0, Bg::Chrome, true, Tabs::Right, false, true, false),
    s("06 · Menjorok lebar", "Baki lebih sempit (inset 2rem), terasa seperti laci.", 2.0, Bg::Segment, true, Tabs::Right, false, false, false),
    s("07 · Menjorok kecil", "Hampir selebar composer (inset 0,5rem).", 0.5, Bg::Segment, true, Tabs::Right, false, false, false),
    s("08 · Baki bergaris", "Hairline border soft agar batas baki jelas.", 1.0, Bg::Segment, true, Tabs::Right, false, true, false),
    s("09 · Baki melayang", "Terpisah dengan celah kecil, sudut membulat penuh.", 1.0, Bg::Segment, false, Tabs::Right, false, false, false),
    s("10 · Baki melayang pil", "Bentuk pil di tengah, ringan.", 1.5, Bg::Segment, false, Tabs::Right, false, false, true),
    s("11 · Pil hover + garis", "Pil tipis bergaris soft.", 1.5, Bg::Hover, false, Tabs::Right, false, true, true),
    s("12 · Ikon saja", "Chip konteks hanya ikon (nama di tooltip), tab tetap berlabel.", 2.0, Bg::Segment, true, Tabs::Right, true, false, false),
    s("13 · Ikon saja, pil", "Paling ringkas untuk panel sempit.", 2.5, Bg::Segment, false, Tabs::Right, true, false, true),
    s("14 · Tab besar", "Tab segmented ukuran normal, mode lebih menonjol.", 1.0, Bg::Segment, true, Tabs::RightLarge, false, false, false),
    s("15 · Tab di baris sendiri", "Baris tab di atas, chip konteks di bawahnya.", 1.0, Bg::Segment, true, Tabs::Row, false, false, false),
    s("16 · Tab baris sendiri, surface", "Varian 15 dengan latar surface bergaris.", 1.0, Bg::Surface, true, Tabs::Row, false, true, false),
    s("17 · Raised", "Latar raised, kontras paling tinggi terhadap kanvas.", 1.0, Bg::Raised, true, Tabs::Right, false, false, false),
    s("18 · Senada composer", "Latar sama dengan composer, dipisah garis soft.", 1.0, Bg::Composer, true, Tabs::Right, false, true, false),
    s("19 · Melayang, tab kiri", "Celah kecil, mode di kiri.", 1.0, Bg::Surface, false, Tabs::Left, false, true, false),
    s("20 · Laci sempit ikon + tab besar", "Inset 2rem, ikon saja, tab besar.", 2.0, Bg::Hover, true, Tabs::RightLarge, true, false, false),
];

/// Pilihan pemilik: variasi 05 (chrome, bergaris), padding tab dilonggarkan.
const CHOSEN: Spec = s("Terpilih · 05 Baki chrome", "Baki chrome bergaris, menjorok 1rem; tab mode diberi ruang dari tepi baki.", 1.0, Bg::Chrome, true, Tabs::Right, false, true, false);

fn bg_of(t: &Theme, b: Bg) -> Hsla {
    let c = &t.colors;
    match b {
        Bg::Segment => c.segment,
        Bg::Surface => c.surface,
        Bg::Hover => c.hover,
        Bg::Chrome => c.chrome,
        Bg::Raised => c.raised,
        Bg::Composer => c.composer,
    }
}

fn showcase(t: &Theme, title: &str, desc: &str, preview: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(t.space(3))
        .p(t.space(4))
        .rounded(t.rem(rem::RADIUS_LG))
        .bg(t.colors.surface)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().typo(t, LABEL).text_color(t.colors.fg).child(title.to_string()))
                .child(div().small(t).text_color(t.colors.fg_muted).child(desc.to_string())),
        )
        .child(div().p(t.space(5)).rounded(t.rem(rem::RADIUS_MD)).bg(t.colors.bg).child(preview))
        .into_any_element()
}

/// Kartu composer tiruan (isi teks + bilah aksi).
fn composer_card(t: &Theme, key: &str) -> gpui::Div {
    let c = &t.colors;
    div()
        .flex()
        .flex_col()
        .gap(t.space(3))
        .p(t.space(3))
        .rounded(t.rem(rem::RADIUS_LG))
        .bg(c.composer)
        .border_1()
        .border_color(c.border_soft)
        .child(div().typo(t, P).text_color(c.fg_muted).px(t.space(1)).child("Tanyakan atau minta apa saja…"))
        .child(
            div()
                .flex()
                .items_center()
                .gap(t.space(1))
                .child(icon_button(SharedString::from(format!("{key}-plus")), "plus", "Lampirkan").size(ControlSize::Sm))
                .child(div().flex_1())
                .child(button(SharedString::from(format!("{key}-model"))).size(ControlSize::Sm).variant(ButtonVariant::Ghost).label("Model").trailing_icon("chevron_down"))
                .child(icon_button(SharedString::from(format!("{key}-send")), "arrow_up", "Kirim").size(ControlSize::Sm).variant(ButtonVariant::Solid).round(true)),
        )
}

fn context_chips(key: &str, icon_only: bool) -> Vec<AnyElement> {
    [("folder", "nama-project", true), ("git", "main", true), ("trajectory", "Worktree", false), ("wrench", "Plugins", false)]
        .into_iter()
        .map(|(ic, label, menu)| {
            let id = SharedString::from(format!("{key}-{label}"));
            if icon_only {
                icon_button(id, ic, label).size(ControlSize::Sm).into_any_element()
            } else {
                let b = button(id).size(ControlSize::Sm).variant(ButtonVariant::Ghost).leading_icon(ic).label(label);
                if menu { b.trailing_icon("chevron_down") } else { b }.into_any_element()
            }
        })
        .collect()
}

fn mode_tabs(key: &str, mode: &str, compact: bool, on: OnMode) -> AnyElement {
    tabs(
        SharedString::from(format!("{key}-modes")),
        MODES.iter().map(|(v, l, ic)| TabItem { value: (*v).into(), label: (*l).into(), icon: Some(*ic), disabled: false }).collect(),
        SharedString::from(mode.to_string()),
    )
    .compact(compact)
    .on_change(move |v, w, cx| on(v, w, cx))
    .into_any_element()
}

fn variant(t: &Theme, n: usize, sp: &Spec, mode: &str, on: OnMode) -> AnyElement {
    let key = format!("cv{n}");
    let r = t.rem(if sp.pill { rem::RADIUS_FULL } else { rem::RADIUS_LG });
    let compact = sp.tabs != Tabs::RightLarge;
    let tabs_el = mode_tabs(&key, mode, compact, on);
    let chips = div().flex().items_center().gap(t.space(1)).children(context_chips(&key, sp.icon_only));
    let inner = match sp.tabs {
        Tabs::Right | Tabs::RightLarge => div().flex().items_center().gap(t.space(2)).child(chips).child(div().flex_1()).child(tabs_el),
        Tabs::Left => div().flex().items_center().gap(t.space(2)).child(tabs_el).child(div().flex_1()).child(chips),
        Tabs::Row => div().flex().flex_col().items_start().gap(t.space(1)).child(tabs_el).child(chips),
    };
    let mut tray = div()
        .mx(t.rem(sp.inset))
        .pl(t.space(2))
        .pr(t.space(3))
        .py(t.space(2))
        .bg(bg_of(t, sp.bg))
        .child(inner);
    tray = if sp.attached { tray.rounded_b(r) } else { tray.mt(t.space(2)).rounded(r) };
    if sp.border {
        tray = tray.border_1().border_color(t.colors.border_soft);
        if sp.attached {
            tray = tray.border_t_0();
        }
    }
    showcase(t, sp.title, sp.desc, div().flex().flex_col().child(composer_card(t, &key)).child(tray))
}

pub fn view(t: &Theme, i: &I18n, mode: &str, on_mode: OnMode) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(t.space(4))
        .max_w(t.rem(52.))
        .child(div().typo(t, H2).child(i.t("labs.page.composer")))
        .child(div().small(t).text_color(t.colors.fg_muted).child(i.t("labs.composer.desc")))
        .child(div().typo(t, LABEL).child("Terpilih"))
        .child(variant(t, 100, &CHOSEN, mode, on_mode.clone()))
        .child(div().typo(t, LABEL).child("Semua variasi"))
        .children(SPECS.iter().enumerate().map(|(n, sp)| variant(t, n, sp, mode, on_mode.clone())))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dua_puluh_variasi_bertitel_unik() {
        let mut v: Vec<_> = SPECS.iter().map(|s| s.title).collect();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), 20);
        assert_eq!(MODES.len(), 3);
    }
}
