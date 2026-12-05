//! Labs → Composer: desain sementara baris tambahan di bawah composer (folder, branch, worktree, plugin, mode kerja
//! Grill me / Plan / Build). Hanya pratinjau tampilan; belum terhubung ke sesi, git, atau agent.
use crate::i18n::I18n;
use crate::theme::{rem, Theme, H2, LABEL, P};
use crate::ui::{button, icon, icon_button, tabs, ButtonVariant, ControlSize, IconSize, TabItem, TypeExt};
use gpui::{div, prelude::*, px, AnyElement, App, SharedString, Window};
use std::rc::Rc;

/// Mode kerja agent: (nilai, label, ikon).
pub const MODES: [(&str, &str, &str); 3] = [("grill", "Grill me", "chat"), ("plan", "Plan", "list_checks"), ("build", "Build", "hammer")];

type OnMode = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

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

/// Kartu composer tiruan (isi teks + bilah aksi). `inline_modes` menaruh pilihan mode di bilah aksi.
fn composer_card(t: &Theme, key: &str, inline_modes: Option<AnyElement>) -> gpui::Div {
    let c = &t.colors;
    div()
        .relative()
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
                .children(inline_modes)
                .child(div().flex_1())
                .child(button(SharedString::from(format!("{key}-model"))).size(ControlSize::Sm).variant(ButtonVariant::Ghost).label("Model").trailing_icon("chevron_down"))
                .child(icon_button(SharedString::from(format!("{key}-send")), "arrow_up", "Kirim").size(ControlSize::Sm).variant(ButtonVariant::Solid).round(true)),
        )
}

fn chip(t: &Theme, key: &str, ic: &'static str, label: &str, menu: bool) -> AnyElement {
    let _ = t;
    let mut b = button(SharedString::from(format!("{key}-{label}"))).size(ControlSize::Sm).variant(ButtonVariant::Ghost).leading_icon(ic).label(label.to_string());
    if menu {
        b = b.trailing_icon("chevron_down");
    }
    b.into_any_element()
}

fn context_chips(t: &Theme, key: &str) -> Vec<AnyElement> {
    vec![
        chip(t, key, "folder", "nama-project", true),
        chip(t, key, "git", "main", true),
        chip(t, key, "trajectory", "Worktree", false),
        chip(t, key, "wrench", "Plugins", false),
    ]
}

fn modes(key: &str, mode: &str, on: OnMode) -> AnyElement {
    tabs(
        SharedString::from(format!("{key}-modes")),
        MODES.iter().map(|(v, l, ic)| TabItem { value: (*v).into(), label: (*l).into(), icon: Some(*ic), disabled: false }).collect(),
        SharedString::from(mode.to_string()),
    )
    .compact(true)
    .on_change(move |v, w, cx| on(v, w, cx))
    .into_any_element()
}

/// Mode sebagai satu pil + menu (pratinjau: hanya pemicu).
fn mode_pill(t: &Theme, key: &str, mode: &str) -> AnyElement {
    let (_, label, ic) = MODES.iter().find(|(v, _, _)| *v == mode).copied().unwrap_or(MODES[2]);
    let _ = t;
    button(SharedString::from(format!("{key}-modepill"))).size(ControlSize::Sm).variant(ButtonVariant::Outline).leading_icon(ic).label(label).trailing_icon("chevron_down").into_any_element()
}

pub fn view(t: &Theme, i: &I18n, mode: &str, on_mode: OnMode) -> AnyElement {
    let c = &t.colors;
    let r_lg = t.rem(rem::RADIUS_LG);

    // 01 · Baki menempel (seperti gambar acuan): composer di atas, baki berlatar segment di bawah.
    let alt_1 = showcase(
        t,
        "01 · Baki menempel di bawah composer",
        "Baki selebar composer dengan latar lebih redup; kiri konteks kerja, kanan mode Grill me / Plan / Build.",
        div()
            .flex()
            .flex_col()
            .rounded(r_lg)
            .bg(c.segment)
            .child(composer_card(t, "c1", None))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .px(t.space(2))
                    .py(t.space(1))
                    .children(context_chips(t, "c1"))
                    .child(div().flex_1())
                    .child(modes("c1", mode, on_mode.clone())),
            ),
    );

    // 02 · Baris lepas tanpa latar.
    let alt_2 = showcase(
        t,
        "02 · Baris lepas tanpa latar",
        "Composer tetap satu kartu; di bawahnya baris tombol ghost transparan. Paling ringan, tidak menambah lapisan.",
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(composer_card(t, "c2", None))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .children(context_chips(t, "c2"))
                    .child(div().flex_1())
                    .child(modes("c2", mode, on_mode.clone())),
            ),
    );

    // 03 · Mode di dalam composer, baki hanya konteks.
    let alt_3 = showcase(
        t,
        "03 · Mode di dalam composer, baki untuk konteks",
        "Mode kerja dekat tombol kirim karena memengaruhi pesan; baki di bawah khusus folder, branch, worktree, dan plugin.",
        div()
            .flex()
            .flex_col()
            .rounded(r_lg)
            .bg(c.segment)
            .child(composer_card(t, "c3", Some(modes("c3", mode, on_mode.clone()))))
            .child(div().flex().items_center().gap(t.space(1)).px(t.space(2)).py(t.space(1)).children(context_chips(t, "c3"))),
    );

    // 04 · Ringkas: mode jadi satu pil bermenu.
    let alt_4 = showcase(
        t,
        "04 · Ringkas: mode sebagai satu pil",
        "Hemat tempat untuk panel sempit; mode dipilih dari menu. Kurang terlihat dibanding segmented.",
        div()
            .flex()
            .flex_col()
            .rounded(r_lg)
            .bg(c.segment)
            .child(composer_card(t, "c4", None))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .px(t.space(2))
                    .py(t.space(1))
                    .children(context_chips(t, "c4"))
                    .child(div().flex_1())
                    .child(mode_pill(t, "c4", mode)),
            ),
    );

    let (_, cur, cur_ic) = MODES.iter().find(|(v, _, _)| *v == mode).copied().unwrap_or(MODES[2]);
    div()
        .flex()
        .flex_col()
        .gap(t.space(4))
        .max_w(t.rem(52.))
        .child(div().typo(t, H2).child(i.t("labs.page.composer")))
        .child(div().small(t).text_color(c.fg_muted).child(i.t("labs.composer.desc")))
        .child(
            div()
                .flex()
                .items_center()
                .gap(t.space(2))
                .small(t)
                .text_color(c.fg_muted)
                .child(icon(cur_ic).size(IconSize::Sm).color(c.fg_muted))
                .child(format!("Mode terpilih: {cur} (klik segmented untuk mencoba)")),
        )
        .child(alt_1)
        .child(alt_2)
        .child(alt_3)
        .child(alt_4)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modes_unik() {
        let mut v: Vec<_> = MODES.iter().map(|m| m.0).collect();
        v.dedup();
        assert_eq!(v.len(), 3);
    }
}
