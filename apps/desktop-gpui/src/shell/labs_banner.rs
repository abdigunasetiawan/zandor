//! Eksperimen desain Banner ("Proses terputus" + tombol "Lanjutkan") di Dev Tools > Labs.
//! 10 alternatif desain tanpa latar serba putih yang menyilaukan dan dengan tombol aksi yang berlatar jelas.
use crate::i18n::I18n;
use crate::theme::{mix, rem, Theme, H2, LABEL};
use crate::ui::{banner, button, icon, BannerTone, ButtonVariant, ControlSize, IconSize, TypeExt};
use gpui::{div, point, prelude::*, px, AnyElement, BoxShadow, FontWeight, Hsla, Pixels, SharedString};

fn soft_shadow(t: &Theme) -> Vec<BoxShadow> {
    let (a1, a2) = if t.dark { (0.22, 0.16) } else { (0.045, 0.035) };
    vec![
        BoxShadow { color: gpui::black().opacity(a1), offset: point(px(0.), px(1.)), blur_radius: px(3.), spread_radius: px(0.), inset: false },
        BoxShadow { color: gpui::black().opacity(a2), offset: point(px(0.), px(4.)), blur_radius: px(12.), spread_radius: px(0.), inset: false },
    ]
}

fn micro_shadow(t: &Theme) -> Vec<BoxShadow> {
    let (a1, a2) = if t.dark { (0.24, 0.14) } else { (0.055, 0.03) };
    vec![
        BoxShadow { color: gpui::black().opacity(a1), offset: point(px(0.), px(1.)), blur_radius: px(2.), spread_radius: px(0.), inset: false },
        BoxShadow { color: gpui::black().opacity(a2), offset: point(px(0.), px(2.)), blur_radius: px(6.), spread_radius: px(0.), inset: false },
    ]
}

/// Wadah pratinjau per alternatif: memberi latar kanvas chat (`bg`) agar kontras terlihat jujur.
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
        .child(
            div()
                .p(t.space(3))
                .rounded(t.rem(rem::RADIUS_MD))
                .bg(t.colors.bg)
                .child(preview),
        )
        .into_any_element()
}

/// Tombol aksi kustom dengan latar yang selalu terlihat jelas.
fn action_btn(
    t: &Theme,
    id: &'static str,
    label: impl Into<SharedString>,
    bg: Hsla,
    hover_bg: Hsla,
    fg: Hsla,
    radius: Pixels,
    border: Option<Hsla>,
    elevated: bool,
) -> AnyElement {
    let mut d = div()
        .id(SharedString::from(id))
        .flex()
        .flex_none()
        .items_center()
        .gap(t.space(1))
        .h(t.rem(rem::CONTROL_SM))
        .px(t.space(3))
        .rounded(radius)
        .bg(bg)
        .small(t)
        .text_color(fg)
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .child(icon("play").size(IconSize::Sm).color(fg))
        .child(label.into());
    if let Some(bc) = border {
        d = d.border_1().border_color(bc);
    }
    if elevated {
        d = d.shadow(micro_shadow(t));
    }
    d.into_any_element()
}

pub fn view(t: &Theme, i: &I18n) -> AnyElement {
    let c = &t.colors;
    let title = i.t("chat.interrupted.title");
    let desc = i.t("chat.interrupted.desc");
    let resume = i.t("chat.resume");

    let r_md = t.rem(rem::RADIUS_MD);
    let r_lg = t.rem(rem::RADIUS_LG);
    let r_full = t.rem(rem::RADIUS_FULL);
    let inner_r = t.inner_radius(rem::RADIUS_LG, rem::SPACE[2]);

    // Referensi saat ini (persis seperti di chat_parts::interrupted_notice).
    let current = showcase(
        t,
        "Saat ini (Referensi)",
        "Latar banner memakai colors.accent (putih penuh di mode gelap) dan tombol Solid juga memakai colors.accent sehingga latar tombol menyatu tak terlihat.",
        banner(BannerTone::Neutral, title.clone())
            .icon("octagon_x")
            .description(desc.clone())
            .action(
                button("lab-bn-cur")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Solid)
                    .leading_icon("play")
                    .label(resume.clone())
                    .radius(inner_r),
            ),
    );

    // 01 · Kartu Raised + Tombol Solid Aksen (Rekomendasi)
    let alt_1 = showcase(
        t,
        "01 · Kartu Raised + Tombol Solid Aksen",
        "Permukaan raised dengan shadow 2-lapis tanpa border; tombol Lanjutkan memakai solid accent sehingga fokus aksi langsung menonjol.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .py(t.space(3))
            .rounded(r_lg)
            .bg(c.raised)
            .shadow(soft_shadow(t))
            .child(icon("octagon_x").size(IconSize::Md).color(c.fg_muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().typo(t, LABEL).text_color(c.fg).child(title.clone()))
                    .child(div().small(t).text_color(c.fg_muted).child(desc.clone())),
            )
            .child(action_btn(t, "lab-bn-1", resume.clone(), c.accent, c.accent.opacity(0.88), c.on_accent, inner_r, None, true)),
    );

    // 02 · Kartu Surface + Lencana Ikon Bulat + Tombol Pil Solid
    let alt_2 = showcase(
        t,
        "02 · Kartu Surface + Lencana Ikon Bulat + Tombol Pil",
        "Latar surface lembut dengan border-soft tipis; ikon dibungkus lingkaran hover, tombol Lanjutkan berbentuk pil solid.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .py(t.space(3))
            .rounded(r_lg)
            .bg(c.surface)
            .border_1()
            .border_color(c.border_soft)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(t.space(6))
                    .rounded_full()
                    .bg(c.hover)
                    .child(icon("octagon_x").size(IconSize::Md).color(c.fg)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().typo(t, LABEL).text_color(c.fg).child(title.clone()))
                    .child(div().small(t).text_color(c.fg_muted).child(desc.clone())),
            )
            .child(action_btn(t, "lab-bn-2", resume.clone(), c.accent, c.accent.opacity(0.88), c.on_accent, r_full, None, true)),
    );

    // 03 · Kartu Composer + Bilah Aksen Kiri Inset + Tombol Tonal Terangkat
    let alt_3 = showcase(
        t,
        "03 · Kartu Composer + Bilah Kiri Inset + Tombol Tonal",
        "Selaras dengan kartu composer; aksen vertikal membulat di sisi kiri (inset) dan tombol tonal hover yang tenang tanpa menyilaukan.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(3))
            .py(t.space(3))
            .rounded(r_lg)
            .bg(c.composer)
            .shadow(soft_shadow(t))
            .child(div().flex_none().w(px(3.)).h(t.space(6)).rounded_full().bg(c.warning))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(2))
                            .child(icon("octagon_x").size(IconSize::Sm).color(c.warning))
                            .child(div().typo(t, LABEL).text_color(c.fg).child(title.clone())),
                    )
                    .child(div().small(t).text_color(c.fg_muted).child(desc.clone())),
            )
            .child(action_btn(t, "lab-bn-3", resume.clone(), c.hover, c.active, c.fg, inner_r, Some(c.border_soft), true)),
    );

    // 04 · Bilah Kompak Satu Baris
    let alt_4 = showcase(
        t,
        "04 · Bilah Kompak Satu Baris",
        "Ringkas agar tidak memakan ruang vertikal di percakapan: ikon, judul, deskripsi terpotong satu baris, dan tombol solid di kanan.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(3))
            .py(t.space(2))
            .rounded(r_lg)
            .bg(c.raised)
            .shadow(soft_shadow(t))
            .child(icon("octagon_x").size(IconSize::Sm).color(c.warning))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().flex_none().typo(t, LABEL).text_color(c.fg).child(title.clone()))
                    .child(div().flex_none().small(t).text_color(c.fg_subtle).child("·"))
                    .child(div().min_w_0().truncate().small(t).text_color(c.fg_muted).child(desc.clone())),
            )
            .child(action_btn(t, "lab-bn-4", resume.clone(), c.accent, c.accent.opacity(0.88), c.on_accent, r_md, None, true)),
    );

    // 05 · Kartu Berbingkai Halus (Canvas Match) + Ikon Peringatan + Tombol Raised
    let alt_5 = showcase(
        t,
        "05 · Kartu Berbingkai Halus + Tombol Raised",
        "Latar menyatu dengan kanvas chat + border halus; tombol memakai latar raised dengan micro-shadow agar terasa terangkat dan bisa diklik.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .py(t.space(3))
            .rounded(r_lg)
            .bg(c.bg)
            .border_1()
            .border_color(c.border)
            .child(icon("octagon_x").size(IconSize::Md).color(c.warning))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().typo(t, LABEL).text_color(c.fg).child(title.clone()))
                    .child(div().small(t).text_color(c.fg_muted).child(desc.clone())),
            )
            .child(action_btn(t, "lab-bn-5", resume.clone(), c.raised, c.hover, c.fg, r_md, Some(c.border_soft), true)),
    );

    // 06 · Tint Peringatan Sangat Tipis (Tanpa Border Berwarna)
    let alt_6 = showcase(
        t,
        "06 · Tint Peringatan Lembut (8%) + Tombol Raised",
        "Nuansa hangat sangat halus (8% warning di atas surface) tanpa border atau teks berwarna; ikon warning + tombol berlatar raised.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .py(t.space(3))
            .rounded(r_lg)
            .bg(mix(c.warning, 0.08, c.surface))
            .shadow(soft_shadow(t))
            .child(icon("octagon_x").size(IconSize::Md).color(c.warning))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().typo(t, LABEL).text_color(c.fg).child(title.clone()))
                    .child(div().small(t).text_color(c.fg_muted).child(desc.clone())),
            )
            .child(action_btn(t, "lab-bn-6", resume.clone(), c.raised, c.hover, c.fg, inner_r, Some(c.border_soft), true)),
    );

    // 07 · Kartu Dua Zona (Isi & Bilah Aksi Terpisah)
    let alt_7 = showcase(
        t,
        "07 · Kartu Dua Zona (Isi + Footer Aksi)",
        "Pemisahan jelas antara pesan status di atas dan bilah aksi di bawah; nyaman saat deskripsi panjang atau layar sempit.",
        div()
            .flex()
            .flex_col()
            .rounded(r_lg)
            .overflow_hidden()
            .bg(c.surface)
            .border_1()
            .border_color(c.border_soft)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(t.space(3))
                    .px(t.space(4))
                    .py(t.space(3))
                    .child(div().pt(px(2.)).child(icon("octagon_x").size(IconSize::Md).color(c.fg_muted)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(div().typo(t, LABEL).text_color(c.fg).child(title.clone()))
                            .child(div().small(t).text_color(c.fg_muted).child(desc.clone())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(t.space(2))
                    .px(t.space(4))
                    .py(t.space(2))
                    .bg(c.raised)
                    .child(div().small(t).text_color(c.fg_subtle).child("Konteks terakhir tersimpan"))
                    .child(action_btn(t, "lab-bn-7", resume.clone(), c.accent, c.accent.opacity(0.88), c.on_accent, r_md, None, true)),
            ),
    );

    // 08 · Pil Mengambang (Floating Pill)
    let alt_8 = showcase(
        t,
        "08 · Pil Mengambang (Floating Pill)",
        "Bentuk pil penuh seperti kontrol composer Zandor, berbayang lembut, dengan tombol pil solid di ujung kanan.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .pl(t.space(3))
            .pr(t.space(2))
            .py(t.space(2))
            .rounded(r_full)
            .bg(c.raised)
            .shadow(soft_shadow(t))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(t.space(6))
                    .rounded_full()
                    .bg(c.hover)
                    .child(icon("octagon_x").size(IconSize::Sm).color(c.fg)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().typo(t, LABEL).text_color(c.fg).child(title.clone()))
                    .child(div().truncate().small(t).text_color(c.fg_muted).child(desc.clone())),
            )
            .child(action_btn(t, "lab-bn-8", resume.clone(), c.accent, c.accent.opacity(0.88), c.on_accent, r_full, None, true)),
    );

    // 09 · Editorial dengan Chip Status + Tombol Solid
    let alt_9 = showcase(
        t,
        "09 · Editorial + Chip Status + Tombol Solid",
        "Menambahkan chip status monokrom kecil agar terbaca cepat saat menggulir transkrip panjang, tetap tenang tanpa warna mencolok.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .py(t.space(3))
            .rounded(r_lg)
            .bg(c.raised)
            .shadow(soft_shadow(t))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(2))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .px(t.space(2))
                                    .h(t.space(5))
                                    .rounded_full()
                                    .bg(c.hover)
                                    .small(t)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c.fg_muted)
                                    .child(icon("octagon_x").size(IconSize::Sm).color(c.fg_muted))
                                    .child("Terputus"),
                            )
                            .child(div().typo(t, LABEL).text_color(c.fg).child(title.clone())),
                    )
                    .child(div().small(t).text_color(c.fg_muted).child(desc.clone())),
            )
            .child(action_btn(t, "lab-bn-9", resume.clone(), c.accent, c.accent.opacity(0.88), c.on_accent, inner_r, None, true)),
    );

    // 10 · Kartu Kontras Lembut (Hover Surface) + Tombol Tonal Surface
    let alt_10 = showcase(
        t,
        "10 · Kartu Kontras Lembut + Tombol Tonal Surface",
        "Permukaan hover yang sedikit lebih terang dari raised (bukan putih), ikon di kotak surface, dan tombol surface berbayang kontras.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .py(t.space(3))
            .rounded(r_lg)
            .bg(c.hover)
            .shadow(soft_shadow(t))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(t.space(6))
                    .rounded(r_md)
                    .bg(c.surface)
                    .child(icon("octagon_x").size(IconSize::Md).color(c.fg)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().typo(t, LABEL).text_color(c.fg).child(title.clone()))
                    .child(div().small(t).text_color(c.fg_muted).child(desc.clone())),
            )
            .child(action_btn(t, "lab-bn-10", resume.clone(), c.surface, c.bg, c.fg, inner_r, None, true)),
    );

    div()
        .flex()
        .flex_col()
        .gap(t.space(4))
        .max_w(t.rem(52.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(t.space(1))
                .child(div().typo(t, H2).child(i.t("labs.page.banner")))
                .child(div().small(t).text_color(t.colors.fg_muted).child(i.t("labs.banner.desc"))),
        )
        .child(current)
        .child(alt_1)
        .child(alt_2)
        .child(alt_3)
        .child(alt_4)
        .child(alt_5)
        .child(alt_6)
        .child(alt_7)
        .child(alt_8)
        .child(alt_9)
        .child(alt_10)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Locale;
    use crate::theme::ThemeMode;

    #[test]
    fn banner_labs_view_builds_without_panic() {
        let i = I18n::new(Locale::Id);
        let _dark = view(&Theme::new(ThemeMode::Dark, true, 1.0), &i);
        let _light = view(&Theme::new(ThemeMode::Light, false, 1.0), &i);
    }
}
