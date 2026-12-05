//! Eksperimen ilustrasi kartu "Versi baru tersedia" di Dev Tools > Labs: 10 gambar prosedural bertema update / versi
//! baru (`ui::update_art`). Tiap alternatif tampil dalam dua bentuk sesungguhnya: kartu pojok kanan bawah (lebar) dan
//! kolom kiri modal "Apa yang baru" (hampir persegi).
use crate::i18n::I18n;
use crate::theme::{rem, Theme, H2, LABEL};
use crate::ui::update_art::{paint, UpdateArt};
use crate::ui::{backdrop, TypeExt};
use gpui::{canvas, div, prelude::*, AnyElement, Hsla};

/// Ilustrasi berbingkai membulat (sudut ditutup ulang dengan warna wadah karena GPUI memotong secara persegi).
pub(super) fn art(t: &Theme, a: UpdateArt, radius_rem: f32, cover: Hsla) -> AnyElement {
    let dark = t.dark;
    let r = f32::from(t.rem(radius_rem));
    canvas(|_, _, _| (), move |b, _, w, _| {
        paint(a, b, dark, w);
        backdrop::round_corners(b, r, cover, cover, w);
    })
    .size_full()
    .into_any_element()
}

pub fn view(t: &Theme, i: &I18n) -> AnyElement {
    let cards = UpdateArt::ALL.iter().enumerate().map(|(n, a)| {
        let id = a.id();
        let pad = rem::SPACE[3];
        let r = rem::inner_radius_rem(rem::RADIUS_LG, pad);
        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .p(t.rem(pad))
            .rounded(t.rem(rem::RADIUS_LG))
            .bg(t.colors.surface)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.rem(0.125))
                    .child(div().typo(t, LABEL).child(format!("{}. {}", n + 1, i.t(&format!("labs.updateArt.{id}")))))
                    .child(div().small(t).text_color(t.colors.fg_muted).child(i.t(&format!("labs.updateArt.{id}Desc")))),
            )
            .child(
                div()
                    .flex()
                    .gap(t.space(3))
                    .items_end()
                    // kartu pojok kanan bawah: selebar toast, tinggi gambar 5.5rem
                    .child(div().flex_1().min_w_0().h(t.rem(5.5)).child(art(t, *a, r, t.colors.surface)))
                    // kolom kiri modal
                    .child(div().flex_none().w(t.rem(9.)).h(t.rem(5.5)).child(art(t, *a, r, t.colors.surface))),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap(t.space(4))
        .child(div().typo(t, H2).child(i.t("labs.page.updateArt")))
        .child(div().small(t).text_color(t.colors.fg_muted).child(i.t("labs.updateArt.desc")))
        .child(div().grid().grid_cols(2).gap(t.space(3)).children(cards))
        .into_any_element()
}
