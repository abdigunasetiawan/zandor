//! Eksperimen desain komponen (IconButton, Badge, Banner) di Dev Tools > Labs.
//! Prinsip: tanpa border, permukaan solid, shadow multi-lapis yang mulus & ringan (bukan bayangan gelap besar),
//! serta tanpa pola AI slop 3-lapis (latar + border + teks berwarna bersamaan).
use crate::theme::{rem, Theme, H2, H3, LABEL};
use crate::ui::{
    badge, banner, icon, icon_button, BadgeTone, BannerTone, ButtonVariant, IconSize, TypeExt,
};
use gpui::{div, point, prelude::*, px, AnyElement, BoxShadow, FontWeight, Hsla, SharedString};

/// Bayangan halus untuk kartu/banner: dua lapis lembut, tidak gelap/besar.
fn soft_shadow(t: &Theme) -> Vec<BoxShadow> {
    let (a1, a2) = if t.dark { (0.22, 0.16) } else { (0.045, 0.035) };
    vec![
        BoxShadow { color: gpui::black().opacity(a1), offset: point(px(0.), px(1.)), blur_radius: px(3.), spread_radius: px(0.), inset: false },
        BoxShadow { color: gpui::black().opacity(a2), offset: point(px(0.), px(4.)), blur_radius: px(12.), spread_radius: px(0.), inset: false },
    ]
}

/// Bayangan mikro untuk tombol & badge kecil.
fn micro_shadow(t: &Theme) -> Vec<BoxShadow> {
    let (a1, a2) = if t.dark { (0.24, 0.14) } else { (0.055, 0.03) };
    vec![
        BoxShadow { color: gpui::black().opacity(a1), offset: point(px(0.), px(1.)), blur_radius: px(2.), spread_radius: px(0.), inset: false },
        BoxShadow { color: gpui::black().opacity(a2), offset: point(px(0.), px(2.)), blur_radius: px(6.), spread_radius: px(0.), inset: false },
    ]
}

fn card(t: &Theme, title: &str, desc: &str, body: impl IntoElement) -> AnyElement {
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
        .child(body)
        .into_any_element()
}

fn demo_row(t: &Theme) -> gpui::Div {
    div().flex().flex_wrap().items_center().gap(t.space(2))
}

fn solid_action(t: &Theme, label: &str, bg: Hsla, fg: Hsla, elevated: bool) -> AnyElement {
    let mut d = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(t.rem(rem::CONTROL_SM))
        .px(t.space(3))
        .rounded(t.rem(rem::RADIUS_MD))
        .bg(bg)
        .small(t)
        .text_color(fg)
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .child(label.to_string());
    if elevated {
        d = d.shadow(micro_shadow(t));
    }
    d.into_any_element()
}

// ---------- 1. IconButton ----------

fn ib_solid(
    t: &Theme,
    id: &str,
    name: &'static str,
    bg: Hsla,
    fg: Hsla,
    hover_bg: Hsla,
    radius: gpui::Pixels,
    shadow: bool,
) -> AnyElement {
    let mut d = div()
        .id(SharedString::from(id.to_string()))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(t.rem(rem::CONTROL_MD))
        .rounded(radius)
        .bg(bg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .child(icon(name).size(IconSize::Md).color(fg));
    if shadow {
        d = d.shadow(micro_shadow(t));
    }
    d.into_any_element()
}

fn section_icon_buttons(t: &Theme) -> AnyElement {
    let c = &t.colors;
    let r_md = t.rem(rem::RADIUS_MD);
    let r_lg = t.rem(rem::RADIUS_LG);
    let r_full = t.rem(rem::RADIUS_FULL);

    let current = card(
        t,
        "Saat ini (Referensi)",
        "Varian Danger saat ini memakai border merah + latar tint merah + ikon merah.",
        demo_row(t)
            .child(icon_button("lab-ib-cur-1", "plus", "Tambah"))
            .child(icon_button("lab-ib-cur-2", "settings", "Outline").variant(ButtonVariant::Outline))
            .child(icon_button("lab-ib-cur-3", "pin", "Aktif").pressed(true))
            .child(icon_button("lab-ib-cur-4", "trash", "Hapus").variant(ButtonVariant::Danger)),
    );

    let opt_a = card(
        t,
        "A · Solid Terangkat + Shadow Mikro (Rekomendasi)",
        "Tanpa border; latar solid raised dengan shadow sangat halus, aktif memakai solid accent, bahaya tetap solid raised dengan ikon danger.",
        demo_row(t)
            .child(ib_solid(t, "lab-iba-1", "plus", c.raised, c.fg, c.hover, r_md, true))
            .child(ib_solid(t, "lab-iba-2", "settings", c.raised, c.fg_muted, c.hover, r_md, true))
            .child(ib_solid(t, "lab-iba-3", "pin", c.accent, c.on_accent, c.accent, r_md, true))
            .child(ib_solid(t, "lab-iba-4", "trash", c.raised, c.danger, c.hover, r_md, true)),
    );

    let opt_b = card(
        t,
        "B · Solid Pill + Shadow Mikro",
        "Bulat penuh tanpa border, latar solid raised + shadow halus; tombol aktif solid accent.",
        demo_row(t)
            .child(ib_solid(t, "lab-ibb-1", "plus", c.raised, c.fg, c.hover, r_full, true))
            .child(ib_solid(t, "lab-ibb-2", "settings", c.raised, c.fg_muted, c.hover, r_full, true))
            .child(ib_solid(t, "lab-ibb-3", "pin", c.accent, c.on_accent, c.accent, r_full, true))
            .child(ib_solid(t, "lab-ibb-4", "trash", c.raised, c.danger, c.hover, r_full, true)),
    );

    let opt_c = card(
        t,
        "C · Solid Kontras Penuh (Accent & Danger Solid)",
        "Tanpa border; tombol aksi biasa solid raised, aktif solid accent, dan bahaya solid danger penuh dengan ikon putih murni.",
        demo_row(t)
            .child(ib_solid(t, "lab-ibc-1", "plus", c.raised, c.fg, c.hover, r_md, true))
            .child(ib_solid(t, "lab-ibc-2", "settings", c.raised, c.fg_muted, c.hover, r_md, true))
            .child(ib_solid(t, "lab-ibc-3", "pin", c.accent, c.on_accent, c.accent, r_md, true))
            .child(ib_solid(t, "lab-ibc-4", "trash", c.danger, gpui::white(), c.danger.opacity(0.88), r_md, true)),
    );

    let opt_d = card(
        t,
        "D · Squircle Solid + Shadow Halus (macOS / Raycast)",
        "Sudut lebih membulat (RADIUS_LG) tanpa border, permukaan solid raised + shadow mikro.",
        demo_row(t)
            .child(ib_solid(t, "lab-ibd-1", "plus", c.raised, c.fg, c.hover, r_lg, true))
            .child(ib_solid(t, "lab-ibd-2", "settings", c.raised, c.fg_muted, c.hover, r_lg, true))
            .child(ib_solid(t, "lab-ibd-3", "pin", c.active, c.fg, c.active, r_lg, false))
            .child(ib_solid(t, "lab-ibd-4", "trash", c.raised, c.danger, c.hover, r_lg, true)),
    );

    let opt_e = card(
        t,
        "E · Solid Datar Lembut (Tanpa Shadow Saat Diam)",
        "Tanpa border; latar solid bg/hover yang tenang dan bersih, tanpa garis tepi apa pun.",
        demo_row(t)
            .child(ib_solid(t, "lab-ibe-1", "plus", c.bg, c.fg, c.hover, r_md, false))
            .child(ib_solid(t, "lab-ibe-2", "settings", c.bg, c.fg_muted, c.hover, r_md, false))
            .child(ib_solid(t, "lab-ibe-3", "pin", c.accent, c.on_accent, c.accent, r_md, false))
            .child(ib_solid(t, "lab-ibe-4", "trash", c.bg, c.danger, c.hover, r_md, false)),
    );

    div()
        .flex()
        .flex_col()
        .gap(t.space(3))
        .child(div().typo(t, H3).child("1. IconButton"))
        .child(current)
        .child(opt_a)
        .child(opt_b)
        .child(opt_c)
        .child(opt_d)
        .child(opt_e)
        .into_any_element()
}

// ---------- 2. Badge ----------

fn solid_badge(t: &Theme, label: &str, dot: Option<Hsla>, bg: Hsla, fg: Hsla, radius: gpui::Pixels, shadow: bool) -> AnyElement {
    let mut d = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(t.space(1))
        .px(t.space(2))
        .h(t.space(5))
        .rounded(radius)
        .bg(bg)
        .small(t)
        .text_color(fg)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap();
    if shadow {
        d = d.shadow(micro_shadow(t));
    }
    if let Some(col) = dot {
        d = d.child(div().size(px(6.)).rounded_full().bg(col));
    }
    d.child(label.to_string()).into_any_element()
}

fn section_badges(t: &Theme) -> AnyElement {
    let c = &t.colors;
    let r_full = t.rem(rem::RADIUS_FULL);
    let r_sm = t.rem(rem::RADIUS_SM);

    let current = card(
        t,
        "Saat ini (Referensi)",
        "Badge status saat ini memakai latar tint + border berwarna + teks berwarna.",
        demo_row(t)
            .child(badge("Netral"))
            .child(badge("Aktif").tone(BadgeTone::Success))
            .child(badge("Peringatan").tone(BadgeTone::Warning))
            .child(badge("Galat").tone(BadgeTone::Danger)),
    );

    let opt_a = card(
        t,
        "A · Solid Terangkat + Titik Status (Rekomendasi)",
        "Tanpa border; kapsul solid raised dengan shadow mikro halus, status ditandai titik 6px.",
        demo_row(t)
            .child(solid_badge(t, "Netral", None, c.raised, c.fg_muted, r_full, true))
            .child(solid_badge(t, "Aktif", Some(c.success), c.raised, c.fg, r_full, true))
            .child(solid_badge(t, "Peringatan", Some(c.warning), c.raised, c.fg, r_full, true))
            .child(solid_badge(t, "Galat", Some(c.danger), c.raised, c.fg, r_full, true)),
    );

    let opt_b = card(
        t,
        "B · Solid Penuh Berwarna + Teks Putih",
        "Tanpa border dan tanpa tint pudar; warna solid penuh tegas dengan shadow mikro halus.",
        demo_row(t)
            .child(solid_badge(t, "Netral", None, c.accent, c.on_accent, r_full, true))
            .child(solid_badge(t, "Aktif", None, c.success, gpui::white(), r_full, true))
            .child(solid_badge(t, "Peringatan", None, c.warning, gpui::white(), r_full, true))
            .child(solid_badge(t, "Galat", None, c.danger, gpui::white(), r_full, true)),
    );

    let icon_pill = |label: &str, ic: &'static str, ic_col: Hsla| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(t.space(1))
            .px(t.space(2))
            .h(t.space(5))
            .rounded_full()
            .bg(c.raised)
            .shadow(micro_shadow(t))
            .small(t)
            .text_color(c.fg)
            .font_weight(FontWeight::MEDIUM)
            .child(icon(ic).size(IconSize::Sm).color(ic_col))
            .child(label.to_string())
    };
    let opt_c = card(
        t,
        "C · Solid Terangkat + Ikon Mikro",
        "Tanpa border; latar solid raised + shadow mikro + ikon status berwarna.",
        demo_row(t)
            .child(icon_pill("Info", "info", c.fg_muted))
            .child(icon_pill("Aktif", "badge_check", c.success))
            .child(icon_pill("Peringatan", "triangle_alert", c.warning))
            .child(icon_pill("Galat", "octagon_x", c.danger)),
    );

    let opt_d = card(
        t,
        "D · Tag Persegi Solid + Shadow Mikro",
        "Tanpa border; sudut membulat kecil (RADIUS_SM), latar solid raised + titik status.",
        demo_row(t)
            .child(solid_badge(t, "Netral", None, c.raised, c.fg_muted, r_sm, true))
            .child(solid_badge(t, "Aktif", Some(c.success), c.raised, c.fg, r_sm, true))
            .child(solid_badge(t, "Peringatan", Some(c.warning), c.raised, c.fg, r_sm, true))
            .child(solid_badge(t, "Galat", Some(c.danger), c.raised, c.fg, r_sm, true)),
    );

    let opt_e = card(
        t,
        "E · Solid Datar Bersih + Titik Status",
        "Tanpa border dan tanpa shadow; latar solid bg kontras lembut di atas kartu.",
        demo_row(t)
            .child(solid_badge(t, "Netral", None, c.bg, c.fg_muted, r_full, false))
            .child(solid_badge(t, "Aktif", Some(c.success), c.bg, c.fg, r_full, false))
            .child(solid_badge(t, "Peringatan", Some(c.warning), c.bg, c.fg, r_full, false))
            .child(solid_badge(t, "Galat", Some(c.danger), c.bg, c.fg, r_full, false)),
    );

    div()
        .flex()
        .flex_col()
        .gap(t.space(3))
        .child(div().typo(t, H3).child("2. Badge"))
        .child(current)
        .child(opt_a)
        .child(opt_b)
        .child(opt_c)
        .child(opt_d)
        .child(opt_e)
        .into_any_element()
}

// ---------- 3. Banner ----------

fn banner_card_solid(t: &Theme, ic: &'static str, ic_col: Hsla, title: &str, body: &str, icon_pill: bool) -> AnyElement {
    let c = &t.colors;
    let lead: AnyElement = if icon_pill {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(t.space(6))
            .rounded_full()
            .bg(ic_col)
            .child(icon(ic).size(IconSize::Sm).color(gpui::white()))
            .into_any_element()
    } else {
        icon(ic).size(IconSize::Md).color(ic_col).into_any_element()
    };
    div()
        .flex()
        .items_center()
        .gap(t.space(3))
        .w_full()
        .px(t.space(4))
        .py(t.space(3))
        .rounded(t.rem(rem::RADIUS_LG))
        .bg(c.raised)
        .shadow(soft_shadow(t))
        .child(lead)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().small(t).font_weight(FontWeight::SEMIBOLD).text_color(c.fg).child(title.to_string()))
                .child(div().small(t).text_color(c.fg_muted).child(body.to_string())),
        )
        .child(solid_action(t, "Coba lagi", c.surface, c.fg, false))
        .into_any_element()
}

fn section_banners(t: &Theme) -> AnyElement {
    let c = &t.colors;

    let current = card(
        t,
        "Saat ini (Referensi)",
        "Banner status saat ini memakai latar warna + border warna + ikon warna secara bersamaan.",
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(banner(BannerTone::Danger, "Koneksi provider terputus").description("Periksa kunci API atau coba hubungkan ulang."))
            .child(banner(BannerTone::Warning, "Batas kuota hampir tercapai").description("Sisa 10% kuota untuk bulan ini.")),
    );

    let opt_a = card(
        t,
        "A · Kartu Solid Terangkat + Ikon Berwarna (Rekomendasi)",
        "Tanpa border; kartu solid raised dengan shadow mulus 2-lapis, hanya ikon yang berwarna semantik.",
        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(banner_card_solid(t, "octagon_x", c.danger, "Koneksi provider terputus", "Periksa kunci API atau coba hubungkan ulang.", false))
            .child(banner_card_solid(t, "triangle_alert", c.warning, "Batas kuota hampir tercapai", "Sisa 10% kuota untuk bulan ini.", false))
            .child(banner_card_solid(t, "badge_check", c.success, "Sinkronisasi selesai", "Semua perubahan lokal sudah tersimpan.", false)),
    );

    let opt_b = card(
        t,
        "B · Kartu Solid + Lingkaran Ikon Solid",
        "Tanpa border; kartu solid raised + shadow mulus, ikon berada di dalam lingkaran solid berwarna dengan ikon putih.",
        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(banner_card_solid(t, "octagon_x", c.danger, "Koneksi provider terputus", "Periksa kunci API atau coba hubungkan ulang.", true))
            .child(banner_card_solid(t, "triangle_alert", c.warning, "Batas kuota hampir tercapai", "Sisa 10% kuota untuk bulan ini.", true))
            .child(banner_card_solid(t, "badge_check", c.success, "Sinkronisasi selesai", "Semua perubahan lokal sudah tersimpan.", true)),
    );

    let dot_row = |col: Hsla, tag: &str, msg: &str| {
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .w_full()
            .px(t.space(3))
            .py(t.space(2))
            .rounded(t.rem(rem::RADIUS_LG))
            .bg(c.raised)
            .shadow(soft_shadow(t))
            .child(div().size(px(8.)).flex_none().rounded_full().bg(col))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().small(t).font_weight(FontWeight::SEMIBOLD).text_color(c.fg).child(tag.to_string()))
                    .child(div().small(t).text_color(c.fg_muted).truncate().child(msg.to_string())),
            )
            .child(solid_action(t, "Detail", c.surface, c.fg, false))
    };
    let opt_c = card(
        t,
        "C · Baris Ringkas Solid + Shadow Mulus",
        "Tanpa border; satu baris padat solid raised + shadow halus dengan titik status 8px.",
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(dot_row(c.danger, "Galat", "Koneksi provider terputus — periksa kunci API."))
            .child(dot_row(c.warning, "Peringatan", "Batas kuota hampir tercapai (sisa 10%).")),
    );

    let solid_full = |ic: &'static str, bg: Hsla, fg: Hsla, title: &str, msg: &str| {
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .w_full()
            .px(t.space(4))
            .py(t.space(3))
            .rounded(t.rem(rem::RADIUS_LG))
            .bg(bg)
            .shadow(soft_shadow(t))
            .child(icon(ic).size(IconSize::Md).color(fg))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().small(t).font_weight(FontWeight::SEMIBOLD).text_color(fg).child(title.to_string()))
                    .child(div().small(t).text_color(fg.opacity(0.85)).child(msg.to_string())),
            )
            .child(solid_action(t, "Coba lagi", fg.opacity(0.16), fg, false))
    };
    let opt_d = card(
        t,
        "D · Banner Solid Monokrom Kontras (Accent)",
        "Tanpa border; kartu solid accent kontras tinggi + shadow mulus (teks on_accent), tegas tanpa warna merah norak.",
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(solid_full("octagon_x", c.accent, c.on_accent, "Koneksi provider terputus", "Periksa kunci API atau coba hubungkan ulang.")),
    );

    let opt_e = card(
        t,
        "E · Kartu Solid + Badge Status + Aksi Accent",
        "Tanpa border; kartu solid raised + shadow mulus, status berupa kapsul titik solid, tombol aksi solid accent.",
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .w_full()
            .px(t.space(4))
            .py(t.space(3))
            .rounded(t.rem(rem::RADIUS_LG))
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
                            .child(solid_badge(t, "Galat", Some(c.danger), c.surface, c.fg, t.rem(rem::RADIUS_FULL), false))
                            .child(div().small(t).font_weight(FontWeight::SEMIBOLD).text_color(c.fg).child("Koneksi provider terputus")),
                    )
                    .child(div().small(t).text_color(c.fg_muted).child("Periksa kunci API atau coba hubungkan ulang.")),
            )
            .child(solid_action(t, "Coba lagi", c.accent, c.on_accent, true)),
    );

    div()
        .flex()
        .flex_col()
        .gap(t.space(3))
        .child(div().typo(t, H3).child("3. Banner"))
        .child(current)
        .child(opt_a)
        .child(opt_b)
        .child(opt_c)
        .child(opt_d)
        .child(opt_e)
        .into_any_element()
}

pub fn view(t: &Theme) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(t.space(5))
        .max_w(t.rem(52.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(t.space(1))
                .child(div().typo(t, H2).child("Komponen UI: IconButton, Badge & Banner"))
                .child(div().small(t).text_color(t.colors.fg_muted).child("Eksplorasi desain solid tanpa border dengan shadow multi-lapis yang halus dan ringan. Pilih opsi favorit Anda (A–E) untuk diterapkan ke seluruh aplikasi.")),
        )
        .child(section_icon_buttons(t))
        .child(section_badges(t))
        .child(section_banners(t))
        .into_any_element()
}
