//! Halaman Design System (`/design-system`) — katalog komponen tunggal & hidup Zandor GPUI.
//! Seluruh nilai (warna, tipografi, spasi, nested border radius konsentris, elevasi, tema, dan komponen harness)
//! dibaca langsung dari tema aktif serta `crate::ui::*` tanpa nilai terpisah.
use super::state::AppState;
use crate::core::appearance::{resolved_colors, AppearanceStore, SWATCH_KEYS};
use crate::i18n::I18n;
use crate::theme::{rem, Theme, BUTTON, CODE, H1, H2, H3, H4, LABEL, LINK, P, SMALL, UI_SCALES};
use crate::ui::{
    avatar, badge, banner, button, card, checkbox, chip, divider, empty_state, entry, field, icon, icon_button, kbd,
    list_row, menu_popup, panel_header, progress_bar, progress_bar_colored, search_box, section_header, select,
    settings_group, settings_row, skeleton, spinner, status_dot, surface, switch, tabs, v_divider, working, BadgeTone,
    BannerTone, ButtonVariant, ChipTone, ControlSize, IconSize, StatusKind, SurfaceKind, TabItem, TextInput, ToastInput,
    ToastTone, Toasts, TypeExt, WorkingVariant,
};
use gpui::{div, prelude::*, px, AnyElement, Context, Entity, FontWeight, Hsla, IntoElement, SharedString, Window};

const SECTIONS: [(&str, &str, &str); 10] = [
    ("tokens", "Tokens & Tema", "palette"),
    ("atoms", "Atom", "customize"),
    ("molecules", "Molekul", "smart_layout"),
    ("organisms", "Organisme Harness", "bot"),
    ("panels", "Layout Workspace", "layout"),
    ("menus", "Menu & Popover", "list"),
    ("modals", "Modal & Overlay", "maximize"),
    ("pages", "Halaman Aplikasi", "files"),
    ("principles", "Prinsip & Copywriting", "file_text"),
    ("shortcuts", "Pintasan", "terminal"),
];

const ALL_ICONS: [&str; 92] = [
    "activity", "app_logo", "archive", "arrow_left", "arrow_right", "arrow_up", "badge_check", "bell", "bookmark",
    "bot", "brain", "chat", "check", "chevron_down", "chevron_right", "chevron_up", "clipboard_paste", "clock",
    "close", "code", "collapse_all", "copy", "customize", "database", "diff", "download", "edit", "expand_all",
    "external_link", "eye", "eye_off", "file", "file_plus", "file_text", "files", "folder", "folder_open",
    "folder_plus", "git", "globe", "grip", "image", "image_down", "info", "laptop", "layout", "link", "list",
    "list_checks", "maximize", "mic", "minimize", "monitor", "more", "octagon_x", "palette", "panel_doc",
    "panel_left", "panel_rail", "panel_right", "paperclip", "pin", "ping", "play", "plus", "refresh", "restore",
    "rotate_square", "save", "scissors", "search", "server", "settings", "shield", "shuffle", "sigma", "smart_layout",
    "smartphone", "spinner_arc", "spinner_ring", "stop", "table", "tablet", "terminal", "trajectory",
    "trash", "triangle_alert", "undo", "upload", "user", "wrap", "wrench",
];

pub struct DesignSystemPage {
    app: Entity<AppState>,
    scroll: gpui::ScrollHandle,
    active_sec: usize,
    input: Entity<TextInput>,
    folder: Entity<TextInput>,
    search_demo: Entity<TextInput>,
    scale_slider: Entity<crate::ui::Slider>,
    color_picker: Entity<crate::ui::color_picker::ColorPicker>,
    sw: bool,
    cb: bool,
    chip_tools: bool,
    chip_files: bool,
    chip_removable: bool,
    banner_open: bool,
    sel: SharedString,
    tab: SharedString,
    menu: Option<gpui::Point<gpui::Pixels>>,
    dialog: bool,
    confirm: bool,
}

impl DesignSystemPage {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextInput::new(cx, "Nama project"));
        let folder = cx.new(|cx| TextInput::new(cx, "Folder"));
        let search_demo = cx.new(|cx| {
            let mut ti = TextInput::new(cx, "Cari sesi atau berkas...");
            ti.bare = true;
            ti.size = ControlSize::Sm;
            ti
        });
        let cur = crate::core::settings::SettingsStore::global(cx).read(cx).num("uiScale") as f32;
        let scale_slider = cx.new(|_| crate::ui::Slider::new(cur * 100., UI_SCALES[0] * 100., UI_SCALES[UI_SCALES.len() - 1] * 100., 12.5, "Skala UI"));
        cx.subscribe(&scale_slider, |_, _, e: &crate::ui::SliderChanged, cx| {
            let v = UI_SCALES.iter().copied().find(|s| (s * 100. - e.0).abs() < 0.01).unwrap_or(1.);
            let st = crate::core::settings::SettingsStore::global(cx);
            let _ = st.update(cx, |s, cx| s.set("uiScale", serde_json::json!(v), cx));
        })
        .detach();
        let color_picker = cx.new(|cx| crate::ui::color_picker::ColorPicker::new("#22c55e", cx));
        cx.observe(&AppearanceStore::global(cx), |_, _, cx| cx.notify()).detach();
        Self {
            app,
            scroll: gpui::ScrollHandle::new(),
            active_sec: 0,
            input,
            folder,
            search_demo,
            scale_slider,
            color_picker,
            sw: true,
            cb: false,
            chip_tools: true,
            chip_files: false,
            chip_removable: true,
            banner_open: true,
            sel: "claude".into(),
            tab: "a".into(),
            menu: None,
            dialog: false,
            confirm: false,
        }
    }

    pub(super) fn jump_section(&mut self, idx: usize, cx: &mut Context<Self>) {
        let idx = idx.min(SECTIONS.len() - 1);
        self.active_sec = idx;
        self.scroll.scroll_to_item(idx);
        cx.notify();
    }
}

/// Demo komponen grafik `ui::chart` dengan pola nilai deterministik (bukan data pemakaian).
fn chart_demo(t: &Theme) -> AnyElement {
    use crate::ui::chart::{area_chart, heat_legend, heatmap, segment_bar, ChartSeries, HeatCell};
    let p = t.chart_series();
    let wave = |k: f64, a: f64| (0..14).map(|x| (a * (1.2 + ((x as f64) * k).sin())).max(0.)).collect::<Vec<_>>();
    let cols = (0..20)
        .map(|w| std::array::from_fn(|d| Some(HeatCell { level: ((w * 7 + d) * 37 % 5) as u8, tip: format!("{w}/{d}").into() })))
        .collect::<Vec<_>>();
    div()
        .flex()
        .flex_col()
        .gap(t.space(4))
        .w_full()
        .child(
            area_chart("ds-chart", vec![ChartSeries { color: p[1], values: wave(0.6, 3.) }, ChartSeries { color: p[3], values: wave(0.9, 2.) }])
                .x_labels(vec!["1".into(), "7".into(), "14".into()])
                .tooltips((1..=14).map(|n| format!("#{n}").into()).collect())
                .height_rem(8.),
        )
        .child(segment_bar(t, &[(4., p[3]), (2., p[2]), (1., p[4]), (3., p[1])]))
        .child(heatmap("ds-heat", cols, t.colors.accent))
        .child(heat_legend(t, t.colors.accent, "−", "+"))
        .into_any_element()
}

fn section(t: &Theme, id: &str, title: &str, subtitle: &str, body: impl IntoElement) -> AnyElement {
    div()
        .id(SharedString::from(format!("ds-{id}")))
        .flex()
        .flex_col()
        .gap(t.space(3))
        .pb(t.space(6))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(t.rem(0.125))
                .pb(t.space(2))
                .border_b_1()
                .border_color(t.colors.border_soft)
                .child(div().typo(t, H2).child(title.to_string()))
                .child(div().small(t).text_color(t.colors.fg_muted).child(subtitle.to_string())),
        )
        .child(body)
        .into_any_element()
}

fn demo(t: &Theme, name: &str, body: impl IntoElement) -> AnyElement {
    card(t, SurfaceKind::Chrome)
        .flex()
        .flex_col()
        .gap(t.space(3))
        .p(t.space(4))
        .child(div().typo(t, H4).child(name.to_string()))
        .child(body)
        .into_any_element()
}

fn demo_desc(t: &Theme, name: &str, desc: &str, body: impl IntoElement) -> AnyElement {
    card(t, SurfaceKind::Chrome)
        .flex()
        .flex_col()
        .gap(t.space(3))
        .p(t.space(4))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(t.rem(0.125))
                .child(div().typo(t, H4).child(name.to_string()))
                .child(div().small(t).text_color(t.colors.fg_muted).child(desc.to_string())),
        )
        .child(body)
        .into_any_element()
}

fn row(t: &Theme) -> gpui::Div {
    div().flex().flex_wrap().items_center().gap(t.space(2))
}

fn hex(c: Hsla) -> String {
    let r = gpui::Rgba::from(c);
    let b = |x: f32| (x.clamp(0., 1.) * 255.).round() as u8;
    if r.a < 0.999 {
        format!("#{:02x}{:02x}{:02x} ({:.0}%)", b(r.r), b(r.g), b(r.b), r.a * 100.)
    } else {
        format!("#{:02x}{:02x}{:02x}", b(r.r), b(r.g), b(r.b))
    }
}

fn composite(fg: Hsla, bg: Hsla) -> gpui::Rgba {
    let f = gpui::Rgba::from(fg);
    let b = gpui::Rgba::from(bg);
    let a = f.a.clamp(0., 1.);
    gpui::Rgba {
        r: f.r * a + b.r * (1. - a),
        g: f.g * a + b.g * (1. - a),
        b: f.b * a + b.b * (1. - a),
        a: 1.,
    }
}

fn lum(c: gpui::Rgba) -> f32 {
    let lin = |u: f32| if u <= 0.03928 { u / 12.92 } else { ((u + 0.055) / 1.055).powf(2.4) };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

fn wcag_ratio(fg: Hsla, bg: Hsla) -> f32 {
    let l1 = lum(composite(fg, bg));
    let l2 = lum(gpui::Rgba::from(bg));
    let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

impl DesignSystemPage {
    fn tokens(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let c = &t.colors;
        let ap = AppearanceStore::global(cx).read(cx);
        let (active_preset, themes) = (ap.preset.clone(), ap.themes());
        let h = |s: &str| div().typo(t, H4).child(s.to_string());
        let note = |s: &str| div().small(t).text_color(t.colors.fg_muted).child(s.to_string());

        // 1. Live Theme Preset Strip
        let mut preset_row = row(t).gap(t.space(2));
        let card_pad = rem::SPACE[2];
        let swatch_r = t.inner_radius(rem::RADIUS_LG, card_pad);
        for th in themes {
            let on = th.id == active_preset;
            let tc = resolved_colors(&th, t.dark);
            let id = th.id.clone();
            let mut sw = div()
                .flex()
                .h(t.rem(0.75))
                .w_full()
                .rounded(swatch_r)
                .overflow_hidden()
                .border_1()
                .border_color(tc.border_soft);
            for k in SWATCH_KEYS {
                let col = match k {
                    "bg" => tc.bg,
                    "raised" => tc.raised,
                    "fg" => tc.fg,
                    "accent" => tc.accent,
                    _ => tc.border_strong,
                };
                sw = sw.child(div().flex_1().h_full().bg(col));
            }
            preset_row = preset_row.child(
                div()
                    .id(SharedString::from(format!("ds-th-{}", th.id)))
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .min_w(t.rem(11.5))
                    .p(t.space(2))
                    .rounded(t.rem(rem::RADIUS_LG))
                    .border_1()
                    .border_color(c.border_soft)
                    .bg(if on { c.raised } else { c.surface })
                    .cursor_pointer()
                    .hover(|s| s.bg(c.hover))
                    .on_click(move |_, _, cx| {
                        let st = AppearanceStore::global(cx);
                        st.update(cx, |a, cx| a.set_preset(&id, cx));
                    })
                    .child(sw)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(1))
                            .child(div().flex_1().truncate().small(t).font_weight(FontWeight::MEDIUM).child(th.name))
                            .when(on, |d| d.child(badge("Aktif").tone(BadgeTone::Success))),
                    ),
            );
        }

        // 2. Color Tokens grouped cleanly + WCAG contrast vs c.bg
        let color_groups: [(&str, Vec<(&str, Hsla, bool)>); 4] = [
            (
                "Permukaan (Surfaces)",
                vec![
                    ("bg", c.bg, false),
                    ("frame", c.frame, false),
                    ("chrome", c.chrome, false),
                    ("surface", c.surface, false),
                    ("raised", c.raised, false),
                    ("composer", c.composer, false),
                    ("bubble", c.bubble, false),
                    ("segment", c.segment, false),
                    ("segment-active", c.segment_active, false),
                    ("hover", c.hover, false),
                    ("active", c.active, false),
                ],
            ),
            (
                "Teks & Garis Tepi (Ink & Borders)",
                vec![
                    ("fg", c.fg, true),
                    ("fg-muted", c.fg_muted, true),
                    ("fg-subtle", c.fg_subtle, true),
                    ("border", c.border, false),
                    ("border-soft", c.border_soft, false),
                    ("border-strong", c.border_strong, true),
                    ("focus", c.focus, true),
                ],
            ),
            (
                "Aksen & Semantik",
                vec![
                    ("accent", c.accent, true),
                    ("on-accent", c.on_accent, false),
                    ("danger", c.danger, true),
                    ("success", c.success, true),
                    ("warning", c.warning, true),
                ],
            ),
            (
                "Sorotan Kode (Syntax & Diff)",
                vec![
                    ("code-keyword", c.code_keyword, true),
                    ("code-string", c.code_string, true),
                    ("code-number", c.code_number, true),
                    ("code-function", c.code_function, true),
                    ("code-type", c.code_type, true),
                    ("code-add", c.code_add, true),
                    ("code-del", c.code_del, true),
                ],
            ),
        ];

        let mut palette_groups = div().flex().flex_col().gap(t.space(4));
        for (gname, items) in color_groups {
            let sw_grid = row(t).gap(t.space(2)).children(items.into_iter().map(|(n, col, check_contrast)| {
                let ratio = wcag_ratio(col, c.bg);
                let badge_txt = if !check_contrast {
                    None
                } else if ratio >= 7.0 {
                    Some(("AAA", BadgeTone::Success))
                } else if ratio >= 4.5 {
                    Some(("AA", BadgeTone::Success))
                } else if ratio >= 3.0 {
                    Some(("UI 3:1", BadgeTone::Neutral))
                } else {
                    Some(("Rendah", BadgeTone::Warning))
                };
                card(t, SurfaceKind::Chrome)
                    .w(t.rem(11.5))
                    .p(t.space(2))
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .child(
                        div()
                            .h(t.rem(2.0))
                            .rounded(t.inner_radius(rem::RADIUS_LG, rem::SPACE[2]))
                            .border_1()
                            .border_color(c.border)
                            .bg(col),
                    )
                    .child(div().code(t).truncate().child(format!("--z-color-{n}")))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(t.space(1))
                            .child(div().small(t).text_color(c.fg_muted).child(hex(col)))
                            .when_some(badge_txt, |d, (lbl, tone)| d.child(badge(format!("{lbl} {ratio:.1}")).tone(tone))),
                    )
            }));
            palette_groups = palette_groups.child(div().flex().flex_col().gap(t.space(2)).child(h(gname)).child(sw_grid));
        }

        // 3. Typography scale
        let types = [
            ("h1", H1),
            ("h2", H2),
            ("h3", H3),
            ("h4", H4),
            ("p", P),
            ("small", SMALL),
            ("link", LINK),
            ("button", BUTTON),
            ("label", LABEL),
            ("code", CODE),
        ];
        let mut type_rows = card(t, SurfaceKind::Chrome).flex().flex_col().overflow_hidden();
        for (idx, (n, s)) in types.into_iter().enumerate() {
            let s2 = t.ty(s);
            type_rows = type_rows.child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(t.space(4))
                    .px(t.space(3))
                    .py(t.space(2))
                    .when(idx > 0, |d| d.border_t_1().border_color(c.border_soft))
                    .child(div().w(t.rem(15.)).flex_none().code(t).text_color(c.fg_muted).child(format!("{n} · {}rem / w{} · lh {}", s2.size, s2.weight as i32, s2.lh)))
                    .child(div().flex_1().min_w_0().typo(t, s).when(n == "link", |d| d.text_color(c.accent).underline()).when(n == "code", |d| d.font_family(t.font_code.clone())).child("Zandor menyusun alur agent dengan tenang dan terbaca.")),
            );
        }

        // 4. Spacing scale
        let spaces = card(t, SurfaceKind::Chrome).flex().flex_col().gap(t.space(2)).p(t.space(3)).children((1..=7).map(|n| {
            div()
                .flex()
                .items_center()
                .gap(t.space(3))
                .child(div().w(t.rem(8.5)).code(t).child(format!("--z-space-{n}")))
                .child(div().h(t.rem(0.75)).w(t.space(n)).bg(c.fg_muted).rounded(t.rem(rem::RADIUS_XS)))
                .child(div().small(t).text_color(c.fg_muted).child(format!("{}rem ({}px)", rem::SPACE[n], (rem::SPACE[n] * 16.0) as i32)))
        }));

        // 5. Nested Border Radius visual proof
        let nest_proof = |title: &str, outer_r: f32, pad_r: f32, bg_out: Hsla, bg_in: Hsla| {
            let inner_r = rem::inner_radius_rem(outer_r, pad_r);
            div()
                .flex()
                .flex_col()
                .gap(t.space(1))
                .w(t.rem(15.5))
                .child(
                    div()
                        .p(t.rem(pad_r))
                        .rounded(t.rem(outer_r))
                        .border_1()
                        .border_color(c.border_strong)
                        .bg(bg_out)
                        .child(
                            div()
                                .h(t.rem(3.25))
                                .rounded(t.rem(inner_r))
                                .border_1()
                                .border_color(c.border)
                                .bg(bg_in)
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .child(div().code(t).child(format!("outer {outer_r} − pad {pad_r} = {inner_r}rem"))),
                        ),
                )
                .child(div().small(t).font_weight(FontWeight::MEDIUM).child(title.to_string()))
        };
        let nested_radii = row(t)
            .gap(t.space(3))
            .child(nest_proof("Composer (XL − space[2] = MD)", rem::RADIUS_XL, rem::SPACE[2], c.composer, c.surface))
            .child(nest_proof("Panel/Menu (LG − space[1] = MD)", rem::RADIUS_LG, rem::SPACE[1], c.raised, c.surface))
            .child(nest_proof("Card (LG − space[2] = XS)", rem::RADIUS_LG, rem::SPACE[2], c.surface, c.bg))
            .child(nest_proof("Inset (MD − space[1] = XS)", rem::RADIUS_MD, rem::SPACE[1], c.surface, c.raised))
            .child(nest_proof("Capsule (FULL = FULL)", rem::RADIUS_FULL, rem::SPACE[2], c.surface, c.hover));

        // 6. Elevation / Shadows
        let shadows = row(t)
            .gap(t.space(4))
            .child(div().size(t.rem(7.)).rounded(t.rem(rem::RADIUS_MD)).border_1().border_color(c.border).bg(c.surface).shadow(t.shadow_1()).flex().items_center().justify_center().child(div().code(t).child("shadow-1")))
            .child(div().size(t.rem(7.)).rounded(t.rem(rem::RADIUS_LG)).border_1().border_color(c.border).bg(c.raised).shadow(t.shadow_2()).flex().items_center().justify_center().child(div().code(t).child("shadow-2")))
            .child(div().size(t.rem(7.)).rounded(t.rem(rem::RADIUS_XL)).border_1().border_color(c.border).bg(c.raised).shadow(t.shadow_3()).flex().items_center().justify_center().child(div().code(t).child("shadow-3")));

        // 7. Full Icon Gallery (91 Lucide SVGs)
        let icons_grid = row(t).gap(t.space(2)).children(ALL_ICONS.iter().map(|name| {
            card(t, SurfaceKind::Chrome)
                .w(t.rem(8.5))
                .px(t.space(2))
                .py(t.space(1))
                .flex()
                .items_center()
                .gap(t.space(2))
                .child(icon(*name).size(IconSize::Sm).color(c.fg))
                .child(div().flex_1().min_w_0().truncate().small(t).text_color(c.fg_muted).child(*name))
        }));

        div()
            .flex()
            .flex_col()
            .gap(t.space(5))
            .child(div().flex().flex_col().gap(t.space(2)).child(h("Tema Preset & Kustom (Live)")).child(note("Pilih tema untuk menguji sinkronisasi token di seluruh komponen. Zandor Monokrom adalah default.")).child(preset_row))
            .child(palette_groups)
            .child(div().flex().flex_col().gap(t.space(2)).child(h("Skala Tipografi")).child(note("Setiap gaya punya ukuran, ketebalan, tinggi baris, dan tracking tetap.")).child(type_rows))
            .child(div().flex().flex_col().gap(t.space(2)).child(h("Skala Spasi")).child(spaces))
            .child(div().flex().flex_col().gap(t.space(2)).child(h("Bukti Rumus Nested Border Radius")).child(note("Aturan wajib: R_inner = max(RADIUS_XS, R_outer − padding_wadah) agar kelengkungan paralel.")).child(nested_radii))
            .child(div().flex().flex_col().gap(t.space(2)).child(h("Elevasi (Shadow)")).child(note("Panel workspace datar tanpa bayangan. Shadow hanya untuk tab aktif (1), menu (2), dan dialog/palet (3).")).child(shadows))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .child(h("Font"))
                    .child(div().font_family(t.font_ui.clone()).child(format!("UI — {} (OFL)", t.font_ui)))
                    .child(div().font_family(t.font_code.clone()).code(t).child(format!("Kode — {} (OFL): fn inner_radius(outer, pad) -> f32", t.font_code)))
                    .child(div().font_family(t.font_terminal.clone()).code(t).child(format!("Terminal — {} (OFL): ❯ git status  main ✓", t.font_terminal)))
                    .child(note("Font antarmuka, kode, dan terminal dapat diatur terpisah di Pengaturan → Tampilan.")),
            )
            .child(div().flex().flex_col().gap(t.space(2)).child(h("Galeri Ikon SVG (93 ikon)")).child(icons_grid))
            .into_any_element()
    }

    fn atoms(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let me = cx.entity().downgrade();
        let me2 = me.clone();
        let me3 = me.clone();
        let me4 = me.clone();
        let me5 = me.clone();
        let me6 = me.clone();
        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(demo_desc(
                t,
                "SurfaceKind (Permukaan Dasar)",
                "Enam kontrak permukaan di ui::surface yang mengikuti tema aktif.",
                row(t)
                    .gap(t.space(2))
                    .child(surface(t, SurfaceKind::Panel).w(t.rem(8.5)).p(t.space(2)).child(div().code(t).child("Panel")))
                    .child(surface(t, SurfaceKind::Chrome).w(t.rem(8.5)).p(t.space(2)).child(div().code(t).child("Chrome")))
                    .child(surface(t, SurfaceKind::Card).w(t.rem(8.5)).p(t.space(2)).child(div().code(t).child("Card")))
                    .child(surface(t, SurfaceKind::Inset).w(t.rem(8.5)).p(t.space(2)).child(div().code(t).child("Inset")))
                    .child(surface(t, SurfaceKind::Composer).w(t.rem(8.5)).p(t.space(2)).child(div().code(t).child("Composer")))
                    .child(surface(t, SurfaceKind::Dashed).w(t.rem(8.5)).p(t.space(2)).child(div().code(t).child("Dashed"))),
            ))
            .child(demo(
                t,
                "Button",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .child(
                        row(t)
                            .child(button("ds-b1").variant(ButtonVariant::Solid).label("Solid"))
                            .child(button("ds-b2").variant(ButtonVariant::Outline).label("Outline"))
                            .child(button("ds-b3").variant(ButtonVariant::Ghost).label("Ghost"))
                            .child(button("ds-b4").variant(ButtonVariant::Danger).label("Danger"))
                            .child(button("ds-b5").pressed(true).label("Ditekan"))
                            .child(button("ds-b6").disabled(true).label("Nonaktif"))
                            .child(button("ds-b7").loading(true).label("Memuat")),
                    )
                    .child(
                        row(t)
                            .child(button("ds-s1").size(ControlSize::Sm).leading_icon("plus").label("Kecil"))
                            .child(button("ds-s2").size(ControlSize::Md).label("Sedang"))
                            .child(button("ds-s3").size(ControlSize::Lg).trailing_icon("arrow_right").label("Besar")),
                    )
                    .child(div().w(t.rem(18.)).child(button("ds-fw").variant(ButtonVariant::Outline).full_width(true).align_start(true).leading_icon("folder_plus").label("Lebar penuh (Sidebar)"))),
            ))
            .child(demo(
                t,
                "IconButton",
                row(t)
                    .child(icon_button("ds-i1", "plus", "Tambah"))
                    .child(icon_button("ds-i2", "settings", "Outline").variant(ButtonVariant::Outline))
                    .child(icon_button("ds-i3", "trash", "Bahaya").variant(ButtonVariant::Danger))
                    .child(icon_button("ds-i4", "pin", "Aktif").pressed(true))
                    .child(icon_button("ds-i5", "close", "Kecil").size(ControlSize::Sm))
                    .child(icon_button("ds-i6", "shield", "Nonaktif").disabled(true)),
            ))
            .child(demo(
                t,
                "TextInput & SearchBox",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .w(t.rem(22.))
                    .child(search_box(self.search_demo.clone()))
                    .child(self.input.clone()),
            ))
            .child(demo(
                t,
                "Select, Switch, Checkbox & Slider",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(3))
                    .child(div().w(t.rem(20.)).child(
                        select("ds-sel", vec![("claude".into(), "Claude".into()), ("gpt".into(), "GPT".into()), ("gemini".into(), "Gemini".into())], self.sel.clone()).on_change(move |v, _, cx| {
                            me.update(cx, |s, cx| {
                                s.sel = v;
                                cx.notify();
                            })
                            .ok();
                        }),
                    ))
                    .child(
                        row(t)
                            .gap(t.space(4))
                            .child(switch("ds-sw", "Notifikasi", self.sw).on_change(move |v, _, cx| {
                                me2.update(cx, |s, cx| {
                                    s.sw = v;
                                    cx.notify();
                                })
                                .ok();
                            }))
                            .child(checkbox("ds-cb", "Ingat pilihan", self.cb).on_change(move |v, _, cx| {
                                me3.update(cx, |s, cx| {
                                    s.cb = v;
                                    cx.notify();
                                })
                                .ok();
                            })),
                    )
                    .child(div().w(t.rem(18.)).child(self.scale_slider.clone())),
            ))
            .child(demo(
                t,
                "Color Picker (Interaktif)",
                div().max_w(t.rem(30.)).child(self.color_picker.clone()),
            ))
            .child(demo(
                t,
                "Badge & Chip (Interaktif)",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .child(
                        row(t)
                            .child(badge("Netral"))
                            .child(badge("Outline").tone(BadgeTone::Outline))
                            .child(badge("Aktif").tone(BadgeTone::Success))
                            .child(badge("Peringatan").tone(BadgeTone::Warning))
                            .child(badge("Galat").tone(BadgeTone::Danger)),
                    )
                    .child(
                        row(t)
                            .child(chip("ds-ch1", "Filter alat").icon("wrench").active(self.chip_tools).on_click(move |_, _, cx| {
                                me4.update(cx, |s, cx| {
                                    s.chip_tools = !s.chip_tools;
                                    cx.notify();
                                })
                                .ok();
                            }))
                            .child(chip("ds-ch2", "Berkas diubah").icon("diff").tone(ChipTone::Outline).active(self.chip_files).on_click(move |_, _, cx| {
                                me5.update(cx, |s, cx| {
                                    s.chip_files = !s.chip_files;
                                    cx.notify();
                                })
                                .ok();
                            }))
                            .child(chip("ds-ch3", "Sukses").tone(ChipTone::Success))
                            .child(chip("ds-ch4", "Peringatan").tone(ChipTone::Warning))
                            .child(chip("ds-ch5", "Bahaya").tone(ChipTone::Danger))
                            .when(self.chip_removable, |d| {
                                d.child(chip("ds-ch-rem-wrap", "main.rs").icon("file").on_remove("ds-ch-rem", move |_, _, cx| {
                                    me6.update(cx, |s, cx| {
                                        s.chip_removable = false;
                                        cx.notify();
                                    })
                                    .ok();
                                }))
                            })
                            .when(!self.chip_removable, |d| {
                                d.child(button("ds-ch-res").size(ControlSize::Sm).variant(ButtonVariant::Ghost).label("Pulihkan chip").on_click(cx.listener(|s, _, _, cx| {
                                    s.chip_removable = true;
                                    cx.notify();
                                })))
                            }),
                    ),
            ))
            .child(demo(
                t,
                "StatusDot & Indikator Proses",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(3))
                    .child(
                        row(t)
                            .gap(t.space(4))
                            .child(div().flex().items_center().gap(t.space(1)).child(status_dot(t, StatusKind::Idle, "ds-st1")).child(div().small(t).child("Diam")))
                            .child(div().flex().items_center().gap(t.space(1)).child(status_dot(t, StatusKind::Working, "ds-st2")).child(div().small(t).child("Berjalan")))
                            .child(div().flex().items_center().gap(t.space(1)).child(status_dot(t, StatusKind::Attention, "ds-st3")).child(div().small(t).child("Perlu izin")))
                            .child(div().flex().items_center().gap(t.space(1)).child(status_dot(t, StatusKind::Success, "ds-st4")).child(div().small(t).child("Selesai")))
                            .child(div().flex().items_center().gap(t.space(1)).child(status_dot(t, StatusKind::Warning, "ds-st5")).child(div().small(t).child("Peringatan")))
                            .child(div().flex().items_center().gap(t.space(1)).child(status_dot(t, StatusKind::Danger, "ds-st6")).child(div().small(t).child("Gagal"))),
                    )
                    .child(
                        row(t)
                            .gap(t.space(4))
                            .child(spinner(IconSize::Sm))
                            .child(spinner(IconSize::Md))
                            .children([WorkingVariant::Wave, WorkingVariant::Ripple, WorkingVariant::Orbit, WorkingVariant::Grid].into_iter().enumerate().map(|(n, v)| working(format!("ds-w{n}")).variant(v))),
                    ),
            ))
            .child(demo(t, "Chart (area, segment bar, heatmap)", chart_demo(t)))
            .child(demo(
                t,
                "ProgressBar, Kbd, Avatar, Skeleton & Divider",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(3))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(t.space(2))
                            .w(t.rem(22.))
                            .child(progress_bar(t, 0.35))
                            .child(progress_bar_colored(t, 0.72, t.colors.warning))
                            .child(progress_bar_colored(t, 0.92, t.colors.danger)),
                    )
                    .child(row(t).child(kbd("Ctrl+K")).child(kbd("Ctrl+Shift+F")).child(kbd("Alt+ArrowLeft")).child(kbd("↵")))
                    .child(row(t).child(avatar("Abdi Guna")).child(avatar("Zandor").size(ControlSize::Sm)).child(avatar("Agent").size(ControlSize::Lg)))
                    .child(div().flex().flex_col().gap(t.space(2)).w(t.rem(20.)).child(skeleton("ds-sk1")).child(skeleton("ds-sk2")))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(3))
                            .h(t.rem(1.5))
                            .child(div().small(t).child("Kiri"))
                            .child(v_divider(t))
                            .child(div().small(t).child("Kanan")),
                    )
                    .child(divider(t)),
            ))
            .into_any_element()
    }

    /// Toggle kanal notifikasi memakai pengaturan nyata `notifySystem`/`notifyToast`/`notifySound`.
    fn notification_demo(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        use crate::core::settings::SettingsStore;
        let i = cx.global::<I18n>().clone();
        let (win_on, app_on, snd_on) = {
            let s = SettingsStore::global(cx).read(cx);
            (s.bool("notifySystem"), s.bool("notifyToast"), s.bool("notifySound"))
        };
        let toggle = |id: &'static str, label: String, key: &'static str, on: bool, cx: &mut Context<Self>| {
            let me = cx.entity().downgrade();
            switch(id, label, on).on_change(move |v, _, cx| {
                let st = SettingsStore::global(cx);
                let _ = st.update(cx, |s, cx| s.set(key, serde_json::json!(v), cx));
                me.update(cx, |_, cx| cx.notify()).ok();
            })
        };
        let kinds: [(&str, &str, ToastTone, &str, &str); 5] = [
            ("ds-n-done", "notify.done", ToastTone::Success, "done", "soundDone"),
            ("ds-n-failed", "notify.failed", ToastTone::Danger, "failed", "soundFailed"),
            ("ds-n-limit", "notify.limit", ToastTone::Danger, "failed", "soundFailed"),
            ("ds-n-perm", "notify.permission", ToastTone::Warning, "action", "soundAction"),
            ("ds-n-q", "notify.question", ToastTone::Warning, "action", "soundAction"),
        ];
        let buttons = kinds.iter().map(|(id, key, tone, ev, skey)| {
            let (title, tone, ev, skey) = (i.t(key), *tone, *ev, *skey);
            button(*id).size(ControlSize::Sm).label(title.clone()).on_click(move |_, _, cx| {
                let s = SettingsStore::global(cx).read(cx);
                let (sys, app, snd) = (s.bool("notifySystem"), s.bool("notifyToast"), s.bool("notifySound"));
                let (choice, vol) = (s.str(skey), s.num("notifyVolume"));
                if snd {
                    crate::sound::play(&choice, vol, ev);
                }
                let body = "Sesi contoh".to_string();
                if app {
                    Toasts::show(ToastInput { title: title.clone().into(), description: Some(body.clone().into()), tone, timeout_ms: Some(6000), action: None }, cx);
                }
                if sys {
                    let (t2, b2) = (title.clone(), body.clone());
                    std::thread::spawn(move || {
                        let _ = crate::sound::system_notify(&t2, &b2);
                    });
                }
                if !sys && !app && !snd {
                    Toasts::show(ToastInput::new("Semua kanal notifikasi nonaktif"), cx);
                }
            })
        });
        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(row(t).gap(t.space(4)).child(toggle("ds-n-win", "Notifikasi Windows".into(), "notifySystem", win_on, cx)).child(toggle("ds-n-app", "Notifikasi Zandor".into(), "notifyToast", app_on, cx)).child(toggle("ds-n-snd", "Suara".into(), "notifySound", snd_on, cx)))
            .child(row(t).children(buttons))
            .into_any_element()
    }

    fn molecules(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let me = cx.entity().downgrade();
        let me2 = me.clone();
        let items = vec![
            TabItem { value: "a".into(), label: "Ringkasan".into(), icon: Some("list"), disabled: false },
            TabItem { value: "b".into(), label: "Detail".into(), icon: Some("file_text"), disabled: false },
            TabItem { value: "c".into(), label: "Nonaktif".into(), icon: Some("close"), disabled: true },
        ];
        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(demo_desc(
                t,
                "PanelHeader & SectionHeader",
                "Kepala panel seragam tepi-ke-tepi dan judul seksi dengan jumlah opsional.",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(3))
                    .child(
                        surface(t, SurfaceKind::Panel)
                            .overflow_hidden()
                            .child(
                                panel_header()
                                    .left(div().pl(t.space(3)).small(t).font_weight(FontWeight::MEDIUM).child("zandor-gpui · main · Redesign UI"))
                                    .right(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(t.space(1))
                                            .child(icon_button("ds-ph-1", "customize", "Kustomisasi").size(ControlSize::Sm))
                                            .child(icon_button("ds-ph-2", "close", "Tutup").size(ControlSize::Sm)),
                                    ),
                            )
                            .child(div().p(t.space(3)).small(t).text_color(t.colors.fg_muted).child("Konten panel dimulai tepat di bawah pemisah hairline.")),
                    )
                    .child(
                        div()
                            .w(t.rem(18.))
                            .child(section_header(t, "PROJECT", Some(3), vec![icon_button("ds-sh-add", "plus", "Tambah project").size(ControlSize::Sm).into_any_element()])),
                    ),
            ))
            .child(demo_desc(
                t,
                "ListRow",
                "Satu komponen baris daftar untuk Sidebar, Pengaturan, Pencarian Global, dan Daftar Sesi.",
                card(t, SurfaceKind::Chrome)
                    .w(t.rem(22.))
                    .p(t.space(2))
                    .flex()
                    .flex_col()
                    .gap(t.rem(0.125))
                    .child(list_row("ds-lr-1").icon("folder_open").title("Zandor-gpui").meta("3 sesi"))
                    .child(list_row("ds-lr-2").active(true).leading(status_dot(t, StatusKind::Working, "ds-lr-s")).title("Redesign UI & Design System").subtitle("desktop-gpui · 2m lalu"))
                    .child(list_row("ds-lr-3").compact(true).icon("settings").title("Tampilan & Tema").trailing(badge("Default"))),
            ))
            .child(demo(
                t,
                "Tabs (Segmented dengan Ikon)",
                tabs("ds-tabs", items, self.tab.clone()).on_change(move |v, _, cx| {
                    me.update(cx, |s, cx| {
                        s.tab = v;
                        cx.notify();
                    })
                    .ok();
                }),
            ))
            .child(demo(
                t,
                "Banner (5 Nada Semantik)",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .child(banner(BannerTone::Neutral, "Catatan Netral").description("Konteks sesi dipadatkan otomatis agar ruang tetap lega."))
                    .when(self.banner_open, |d| {
                        d.child(
                            banner(BannerTone::Info, "Pembaruan Tersedia")
                                .description("Versi dev terbaru siap dibangun ulang.")
                                .action(button("ds-bn-act").size(ControlSize::Sm).variant(ButtonVariant::Solid).radius(t.rem(rem::RADIUS_FULL)).label("Tutup").on_click(move |_, _, cx| {
                                    me2.update(cx, |s, cx| {
                                        s.banner_open = false;
                                        cx.notify();
                                    })
                                    .ok();
                                })),
                        )
                    })
                    .when(!self.banner_open, |d| {
                        d.child(button("ds-bn-res").size(ControlSize::Sm).variant(ButtonVariant::Ghost).label("Tampilkan lagi banner Info").on_click(cx.listener(|s, _, _, cx| {
                            s.banner_open = true;
                            cx.notify();
                        })))
                    })
                    .child(banner(BannerTone::Success, "Kompilasi Berhasil"))
                    .child(banner(BannerTone::Warning, "Izin Browser Terbatas"))
                    .child(banner(BannerTone::Danger, "Koneksi Engine Terputus")),
            ))
            .child(demo(
                t,
                "EmptyState",
                row(t)
                    .gap(t.space(3))
                    .child(card(t, SurfaceKind::Panel).w(t.rem(20.)).h(t.rem(13.)).flex().child(empty_state("file_text", "Belum ada berkas terbuka", "Pilih berkas dari Sidebar atau buka lewat alat perubahan.").action(button("ds-es-act").size(ControlSize::Sm).label("Buka Explorer"))))
                    .child(card(t, SurfaceKind::Panel).w(t.rem(18.)).h(t.rem(13.)).flex().child(empty_state("terminal", "", "Belum ada terminal di project ini.").compact(true))),
            ))
            .child(demo(
                t,
                "SettingsGroup & SettingsRow",
                div().w(t.rem(30.)).child(settings_group(
                    t,
                    "Preferensi Ruang Kerja",
                    Some("Contoh standar baris pengaturan dengan pemisah hairline penuh.".into()),
                    vec![
                        settings_row(t, "Simpan otomatis", Some("Simpan draf pesan sebelum berpindah sesi.".into()), switch("ds-sg-1", "", true), None),
                        settings_row(t, "Mode tampilan", None, select("ds-sg-2", vec![("dark".into(), "Gelap".into()), ("light".into(), "Terang".into())], "dark"), None),
                    ],
                )),
            ))
            .child(demo(
                t,
                "SettingsRow bertumpuk — untuk popup sempit",
                div().w(t.rem(22.)).child(settings_group(
                    t,
                    "",
                    None,
                    vec![
                        crate::ui::settings_row_stacked(t, "Jenis huruf", select("ds-sgs-1", vec![("ui".into(), "Bawaan (font antarmuka)".into()), ("serif".into(), "Serif".into())], "ui")),
                        settings_row(t, "Bungkus baris", None, switch("ds-sgs-2", "", true), None),
                    ],
                )),
            ))
            .child(demo(
                t,
                "ListGroup (v2) — daftar dalam satu kartu",
                div().w(t.rem(30.)).child(crate::ui::list_group(
                    t,
                    "Skill terpasang",
                    None,
                    ["ringkas-commit", "format-laporan", "cek-dependensi"]
                        .into_iter()
                        .enumerate()
                        .map(|(n, name)| {
                            let gid = SharedString::from(format!("ds-lg-{n}"));
                            div()
                                .group(gid.clone())
                                .flex()
                                .items_center()
                                .gap(t.space(3))
                                .px(t.space(4))
                                .py(t.space(2))
                                .min_h(t.rem(3.25))
                                .child(icon("file_text").color(t.colors.fg_muted))
                                .child(div().flex_1().min_w_0().child(name).child(div().small(t).text_color(t.colors.fg_muted).child("Hover baris: latar ikut sudut kartu, × muncul.")))
                                .child(div().opacity(0.).group_hover(gid, |s| s.opacity(1.)).child(icon_button(SharedString::from(format!("ds-lg-x-{n}")), "close", "Hapus").variant(ButtonVariant::Ghost)))
                                .into_any_element()
                        })
                        .collect(),
                )),
            ))
            .child(demo(
                t,
                "Callout dengan aksi & badge di menu",
                div()
                    .w(t.rem(30.))
                    .flex()
                    .flex_col()
                    .gap(t.space(3))
                    .child(banner(BannerTone::Info, "Tugas hanya berjalan saat Zandor terbuka.").description("Callout info = satu-satunya pemakaian biru selain toggle/centang/fokus."))
                    .child(banner(BannerTone::Warning, "Memori sedang mati.").action(button("ds-co-act").variant(ButtonVariant::Outline).label("Atur memori")))
                    .child(
                        select("ds-tag", vec![("auto-safe".into(), "Otomatis".into()), ("ask".into(), "Tanya dulu".into())], "auto-safe")
                            .tags(|v| (v == "auto-safe").then(|| "Bawaan".into()))
                            .descriptions(|v| Some(if v == "ask" { "Selalu minta persetujuan." } else { "Aksi berisiko tetap ditanyakan." }.into())),
                    ),
            ))
            .child(demo(
                t,
                "Toast & Notifikasi (Tanpa Bayangan)",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(3))
                    .child(
                        row(t)
                            .child(button("ds-t1").label("Netral").on_click(|_, _, cx| { Toasts::show(ToastInput::new("Perubahan disimpan"), cx); }))
                            .child(button("ds-t2").label("Sukses").on_click(|_, _, cx| { Toasts::show(ToastInput { tone: ToastTone::Success, ..ToastInput::new("Project ditambahkan") }, cx); }))
                            .child(button("ds-t3").label("Peringatan").on_click(|_, _, cx| { Toasts::show(ToastInput { tone: ToastTone::Warning, ..ToastInput::new("Periksa koneksi provider") }, cx); }))
                            .child(button("ds-t4").label("Galat").on_click(|_, _, cx| { Toasts::show(ToastInput { tone: ToastTone::Danger, ..ToastInput::new("Engine tidak merespons") }, cx); })),
                    )
                    .child(self.notification_demo(t, cx)),
            ))
            .child(demo(
                t,
                "Field (Input, Helper, & Error)",
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(3))
                    .w(t.rem(22.))
                    .child(field(t, "Nama project", self.input.clone(), Some("Huruf kecil, tanpa spasi.".into()), None))
                    .child(field(t, "Folder", self.folder.clone(), None, Some("Folder tidak ditemukan.".into()))),
            ))
            .into_any_element()
    }

    fn organisms(&self, t: &Theme, _cx: &mut Context<Self>) -> AnyElement {
        let c = &t.colors;
        let composer_pad = rem::SPACE[2];
        let inner_chip_r = t.inner_radius(rem::RADIUS_XL, composer_pad);

        // 1. Mini Titlebar & Omnibox
        let mini_titlebar = card(t, SurfaceKind::Panel)
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(t.rem(rem::TITLEBAR_HEIGHT))
                    .px(t.space(3))
                    .bg(c.surface)
                    .border_b_1()
                    .border_color(c.border_soft)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(2))
                            .child(icon("app_logo").size(IconSize::Sm))
                            .child(div().small(t).font_weight(FontWeight::SEMIBOLD).child("Zandor")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(2))
                            .w(t.rem(18.))
                            .h(t.rem(rem::CONTROL_SM))
                            .px(t.space(2))
                            .rounded(t.rem(rem::RADIUS_MD))
                            .border_1()
                            .border_color(c.border_soft)
                            .bg(c.bg)
                            .child(icon("search").size(IconSize::Sm).color(c.fg_subtle))
                            .child(div().flex_1().small(t).text_color(c.fg_subtle).child("Cari atau jalankan perintah"))
                            .child(kbd("Ctrl+K")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(1))
                            .child(icon_button("ds-tb-1", "panel_left", "Sidebar").size(ControlSize::Sm).pressed(true))
                            .child(icon_button("ds-tb-2", "panel_doc", "Dokumen").size(ControlSize::Sm))
                            .child(icon_button("ds-tb-3", "panel_rail", "Alat").size(ControlSize::Sm).pressed(true)),
                    ),
            );

        // 2. Mini Sidebar + Mini Chat Thread side by side
        let mini_sidebar = surface(t, SurfaceKind::SidePanel)
            .w(t.rem(16.))
            .p(t.space(2))
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(search_box(self.search_demo.clone()).compact(true).bg(if t.distinct_chrome { c.bg } else { c.surface }))
            .child(section_header(t, "PROJECT", Some(2), vec![icon_button("ds-ms-add", "plus", "Tambah").size(ControlSize::Sm).into_any_element()]))
            .child(list_row("ds-ms-p1").radius_rem(rem::RADIUS_MD).icon("folder_open").title("Zandor-gpui"))
            .child(list_row("ds-ms-s1").radius_rem(rem::RADIUS_MD).active(true).leading(status_dot(t, StatusKind::Working, "ds-ms-w")).title("Redesign UI Harness"))
            .child(list_row("ds-ms-s2").radius_rem(rem::RADIUS_MD).leading(status_dot(t, StatusKind::Idle, "ds-ms-i")).title("Audit tema monokrom"))
            .child(list_row("ds-ms-p2").radius_rem(rem::RADIUS_MD).icon("folder").title("Docs & Specs"));

        let mini_chat = surface(t, SurfaceKind::Panel)
            .flex_1()
            .p(t.space(3))
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(
                div()
                    .self_end()
                    .max_w(t.rem(22.))
                    .px(t.space(3))
                    .py(t.space(2))
                    .rounded(t.rem(rem::RADIUS_LG))
                    .bg(c.bubble)
                    .child("Selaraskan seluruh komponen ke Design System."),
            )
            .child(
                card(t, SurfaceKind::Inset)
                    .p(t.space(2))
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(2))
                            .child(icon("edit").size(IconSize::Sm).color(c.success))
                            .child(div().small(t).font_weight(FontWeight::MEDIUM).child("edit · apps/desktop-gpui/src/theme.rs")),
                    )
                    .child(
                        card(t, SurfaceKind::Panel)
                            .rounded(t.inner_radius(rem::RADIUS_MD, rem::SPACE[1]))
                            .p(t.space(2))
                            .code(t)
                            .child(div().text_color(c.code_add).child("+ pub fn inner_radius_rem(outer: f32, pad: f32) -> f32")),
                    ),
            )
            .child(
                surface(t, SurfaceKind::Composer)
                    .p(t.space(2))
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(1))
                            .child(chip("ds-comp-chip", "surface.rs").radius_rem(rem::inner_radius_rem(rem::RADIUS_XL, composer_pad)).icon("file")),
                    )
                    .child(div().px(t.space(1)).small(t).text_color(c.fg_subtle).child("Tulis instruksi untuk Zandor..."))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(button("ds-comp-m").size(ControlSize::Sm).soft(true).radius(inner_chip_r).leading_icon("brain").label("Claude Sonnet"))
                            .child(icon_button("ds-comp-send", "arrow_up", "Kirim").size(ControlSize::Sm).variant(ButtonVariant::Solid).radius(inner_chip_r)),
                    ),
            );

        // 3. Monochrome Prompt Dock & Todo Progress
        let mini_prompt_dock = surface(t, SurfaceKind::Composer)
            .w(t.rem(30.))
            .p(t.space(3))
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(status_dot(t, StatusKind::Attention, "ds-pd-attn"))
                    .child(div().typo(t, LABEL).child("Izin Perintah Terminal (Monokrom)")),
            )
            .child(
                card(t, SurfaceKind::Inset)
                    .rounded(t.inner_radius(rem::RADIUS_XL, rem::SPACE[2]))
                    .p(t.space(2))
                    .code(t)
                    .child("cargo test --offline"),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(t.space(2))
                    .child(button("ds-pd-no").size(ControlSize::Sm).variant(ButtonVariant::Ghost).radius(inner_chip_r).label("Tolak"))
                    .child(button("ds-pd-ok").size(ControlSize::Sm).variant(ButtonVariant::Solid).radius(inner_chip_r).label("Izinkan")),
            )
            .child(divider(t))
            .child(div().small(t).text_color(c.fg_muted).child("Daftar tugas · 3/4 selesai"))
            .child(progress_bar(t, 0.75));

        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(demo_desc(t, "Titlebar & Omnibox", "Tinggi seragam, tanpa kotak di balik tombol panel, omnibox pada permukaan surface.", mini_titlebar))
            .child(demo_desc(t, "Sidebar + Kanvas Percakapan + Composer", "Hirarki Chrome (surface) bersanding dengan Kanvas (bg) & Composer (XL -> MD konsentris).", div().flex().flex_wrap().gap(t.space(3)).child(mini_sidebar).child(mini_chat)))
            .child(demo_desc(t, "Prompt Dock & Progres Tugas", "Kartu izin tetap monokrom tanpa tinta kuning, memakai radius konsentris XL -> MD.", mini_prompt_dock))
            .into_any_element()
    }

    fn panels(&self, t: &Theme) -> AnyElement {
        let c = &t.colors;
        let pane = |name: &str, role: &str, surface_token: &str, bg: Hsla, w_rem: Option<f32>| {
            let d = div()
                .h(t.rem(11.))
                .rounded(t.rem(rem::RADIUS_MD))
                .border_1()
                .border_color(c.border_soft)
                .bg(bg)
                .p(t.space(2))
                .flex()
                .flex_col()
                .justify_between()
                .child(div().typo(t, LABEL).child(name.to_string()))
                .child(div().small(t).text_color(c.fg_muted).child(role.to_string()))
                .child(badge(surface_token.to_string()).tone(BadgeTone::Outline));
            match w_rem {
                Some(w) => d.w(t.rem(w)).flex_none(),
                None => d.flex_1().min_w(t.rem(8.)),
            }
        };
        card(t, SurfaceKind::Chrome)
            .p(t.space(3))
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(
                div()
                    .h(t.rem(rem::TITLEBAR_HEIGHT))
                    .rounded(t.rem(rem::RADIUS_MD))
                    .border_1()
                    .border_color(c.border_soft)
                    .bg(c.surface)
                    .px(t.space(3))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().typo(t, LABEL).child("Bilah Judul (Titlebar)"))
                    .child(div().small(t).text_color(c.fg_muted).child("Omnibox · Navigasi · Toggle Panel"))
                    .child(badge("Chrome / surface")),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(t.space(2))
                    .child(pane("Sidebar", "Daftar project, sesi, berkas, status engine", "surface", c.surface, Some(10.)))
                    .child(pane("Kanvas Percakapan", "Riwayat pesan, kartu tool, composer dock", "bg", c.bg, None))
                    .child(pane("Penampil Dokumen", "Tinjau diff, markdown, kode, tabel", "bg", c.bg, None))
                    .child(pane("Alat Sesi", "Git, terminal, jobs, trajectory, browser", "bg", c.bg, Some(10.5)))
                    .child(pane("Rail Alat", "Pemilih alat vertikal tenang (3rem)", "surface", c.surface, Some(6.5))),
            )
            .into_any_element()
    }

    fn menus(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let c = &t.colors;
        let item_r = t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]);
        let static_menu = div()
            .w(t.rem(15.))
            .p(t.space(1))
            .rounded(t.rem(rem::RADIUS_LG))
            .border_1()
            .border_color(c.border)
            .bg(c.raised)
            .shadow(t.shadow_2())
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .px(t.space(2))
                    .h(t.rem(rem::CONTROL_SM))
                    .rounded(item_r)
                    .bg(c.hover)
                    .child(icon("edit").size(IconSize::Sm))
                    .child(div().flex_1().small(t).child("Ganti nama"))
                    .child(kbd("F2")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .px(t.space(2))
                    .h(t.rem(rem::CONTROL_SM))
                    .rounded(item_r)
                    .child(icon("copy").size(IconSize::Sm).color(c.fg_muted))
                    .child(div().flex_1().small(t).child("Duplikat"))
                    .child(kbd("Ctrl+D")),
            )
            .child(divider(t))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .px(t.space(2))
                    .h(t.rem(rem::CONTROL_SM))
                    .rounded(item_r)
                    .text_color(c.danger)
                    .child(icon("trash").size(IconSize::Sm).color(c.danger))
                    .child(div().flex_1().small(t).child("Hapus")),
            );
        demo_desc(
            t,
            "Menu Konteks & Anatomi Popover",
            "Radius container LG dengan item konsentris SM/MD serta elevasi shadow-2.",
            row(t)
                .gap(t.space(4))
                .child(static_menu)
                .child(button("ds-menu").leading_icon("more").label("Buka menu konteks langsung").on_click(cx.listener(|s, _, w, cx| {
                    s.menu = Some(w.mouse_position());
                    cx.notify();
                }))),
        )
    }

    fn modals(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let c = &t.colors;
        let pal_row_r = t.inner_radius(rem::RADIUS_XL, rem::SPACE[2]);
        let pal_preview = div()
            .w(t.rem(26.))
            .rounded(t.rem(rem::RADIUS_XL))
            .border_1()
            .border_color(c.border)
            .bg(c.raised)
            .shadow(t.shadow_3())
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .px(t.space(4))
                    .h(t.rem(rem::CONTROL_LG))
                    .border_b_1()
                    .border_color(c.border_soft)
                    .child(icon("search").size(IconSize::Sm).color(c.fg_subtle))
                    .child(div().small(t).text_color(c.fg_subtle).child("Ketik perintah atau nama sesi...")),
            )
            .child(
                div()
                    .p(t.space(2))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(t.space(3))
                            .h(t.rem(rem::CONTROL_MD))
                            .rounded(pal_row_r)
                            .bg(c.active)
                            .child(div().small(t).font_weight(FontWeight::MEDIUM).child("Buka Pengaturan Tampilan"))
                            .child(kbd("Ctrl+,")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(t.space(3))
                            .h(t.rem(rem::CONTROL_MD))
                            .rounded(pal_row_r)
                            .child(div().small(t).text_color(c.fg_muted).child("Buat sesi baru"))
                            .child(kbd("Ctrl+N")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(t.space(4))
                    .py(t.space(2))
                    .border_t_1()
                    .border_color(c.border_soft)
                    .bg(c.surface)
                    .child(row(t).child(kbd("↑↓")).child(kbd("↵")))
                    .child(kbd("Esc")),
            );
        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(demo(
                t,
                "Dialog & ConfirmDialog (Live)",
                row(t)
                    .child(button("ds-dlg").label("Buka dialog standar").on_click(cx.listener(|s, _, _, cx| {
                        s.dialog = true;
                        cx.notify();
                    })))
                    .child(button("ds-cfm").variant(ButtonVariant::Danger).label("Buka konfirmasi hapus").on_click(cx.listener(|s, _, _, cx| {
                        s.confirm = true;
                        cx.notify();
                    }))),
            ))
            .child(demo_desc(
                t,
                "CommandPalette (Anatomi XL → MD)",
                "Wadah XL dengan shadow-3, pemisah hairline border_soft, baris terpilih bersudut konsentris.",
                pal_preview,
            ))
            .into_any_element()
    }

    fn pages(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let routes = [
            ("/", "Ruang Kerja", "Halaman utama percakapan, sidebar, dokumen, dan alat sesi.", "chat"),
            ("/settings", "Pengaturan", "Konfigurasi profil, model, tema, pintasan, dan data.", "settings"),
            ("/memory", "Memori & Skill", "Catatan konteks, antrean persetujuan, dan daftar skill.", "bookmark"),
            ("/automation", "Automasi", "Jadwal tugas harian, berkala, dan sekali jalan.", "clock"),
            ("/labs", "Labs", "Area uji komponen eksperimental.", "wrench"),
            ("/screens", "Screens", "Galeri screenshot seluruh layar aplikasi (Light & Dark).", "image"),
            ("/welcome", "Orientasi", "Alur penyiapan awal bahasa, tema, provider, dan sistem.", "compass"),
        ];
        // Note: pastikan ikon ada di ALL_ICONS (pakai `app_logo` daripada `compass` yang tidak ada di aset).
        let routes = routes.map(|(r, title, desc, ic)| (r, title, desc, if ic == "compass" { "app_logo" } else { ic }));
        row(t)
            .gap(t.space(3))
            .children(routes.into_iter().map(|(route, title, desc, ic)| {
                card(t, SurfaceKind::Chrome)
                    .w(t.rem(18.5))
                    .p(t.space(3))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(t.space(2))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(2))
                            .child(icon(ic).size(IconSize::Sm))
                            .child(div().flex_1().typo(t, H4).child(title))
                            .child(badge(route).tone(BadgeTone::Outline)),
                    )
                    .child(div().small(t).text_color(t.colors.fg_muted).child(desc))
                    .child(
                        div().flex().justify_end().child(
                            button(SharedString::from(format!("ds-pg-{route}")))
                                .size(ControlSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .trailing_icon("arrow_right")
                                .label("Buka")
                                .on_click(cx.listener(move |s, _, _, cx| s.app.update(cx, |a, cx| a.push(route, cx)))),
                        ),
                    )
            }))
            .into_any_element()
    }

    fn principles(&self, t: &Theme) -> AnyElement {
        let rules = [
            ("1. Monokrom Tenang", "Kontras permukaan dan ketajaman tipografi membentuk hierarki. Warna aksen atau semantik hanya muncul saat bermakna (status, galat, aksi utama)."),
            ("2. Satu Sumber Komponen", "Seluruh tombol, kartu, baris daftar, input cari, banner, dan empty state memanggil crate::ui::* agar perilaku & tema selalu seragam."),
            ("3. Rumus Nested Border Radius", "Radius elemen dalam mengikuti R_inner = max(RADIUS_XS, R_outer − padding) sehingga sudut wadah dan isi paralel."),
            ("4. Tanpa Bayangan Berlebih", "Panel ruang kerja dan toast tampil datar dengan garis hairline border_soft. Elevasi hanya untuk overlay."),
        ];
        let copy_examples = [
            ("Sebelum (bertele-tele)", "Sesudah (sederhana & jelas)"),
            ("Mulai percakapan baru atau pilih proyek Anda dari daftar di sebelah kiri.", "Mulai chat atau pilih project."),
            ("Belum ada sesi percakapan aktif yang ditemukan dalam riwayat Anda saat ini.", "Belum ada sesi."),
            ("Klik untuk menyinkronkan ulang dan memuat konfigurasi terbaru sekarang.", "Muat ulang"),
        ];
        let mut copy_table = card(t, SurfaceKind::Chrome).flex().flex_col().overflow_hidden();
        for (idx, (before, after)) in copy_examples.into_iter().enumerate() {
            copy_table = copy_table.child(
                div()
                    .flex()
                    .gap(t.space(3))
                    .px(t.space(3))
                    .py(t.space(2))
                    .when(idx == 0, |d| d.bg(t.colors.raised).font_weight(FontWeight::SEMIBOLD))
                    .when(idx > 0, |d| d.border_t_1().border_color(t.colors.border_soft))
                    .child(div().flex_1().small(t).text_color(if idx == 0 { t.colors.fg } else { t.colors.fg_muted }).child(before))
                    .child(div().flex_1().small(t).text_color(t.colors.fg).child(after)),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(row(t).gap(t.space(3)).children(rules.into_iter().map(|(title, desc)| {
                card(t, SurfaceKind::Chrome)
                    .w(t.rem(18.5))
                    .p(t.space(3))
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .child(div().typo(t, H4).child(title))
                    .child(div().small(t).text_color(t.colors.fg_muted).child(desc))
            })))
            .child(div().flex().flex_col().gap(t.space(2)).child(div().typo(t, H4).child("Standar Copywriting UX")).child(copy_table))
            .into_any_element()
    }

    fn shortcuts(&self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> AnyElement {
        let mut table = card(t, SurfaceKind::Chrome).flex().flex_col().overflow_hidden();
        table = table.child(
            div()
                .flex()
                .bg(t.colors.raised)
                .font_weight(FontWeight::SEMIBOLD)
                .small(t)
                .child(div().w(t.rem(12.)).px(t.space(3)).py(t.space(2)).child("Pintasan"))
                .child(div().w(t.rem(9.)).px(t.space(3)).py(t.space(2)).child("Scope"))
                .child(div().flex_1().px(t.space(3)).py(t.space(2)).child("Perintah")),
        );
        let mut rows: Vec<(String, String, String)> = vec![];
        for c in super::commands::COMMANDS {
            let Some(combo) = super::commands::shortcut_of(c.id, cx) else { continue };
            rows.push((combo, "global".into(), format!("{} — {}", c.id, i.t(c.title_key))));
        }
        for b in cx.key_bindings().borrow().bindings() {
            let Some(pred) = b.predicate() else { continue };
            let combo = b.keystrokes().iter().map(|k| combo_text(k.inner())).collect::<Vec<_>>().join(" ");
            rows.push((combo, pred.to_string(), b.action().name().to_string()));
        }
        for (combo, scope, id) in rows {
            table = table.child(
                div()
                    .flex()
                    .items_center()
                    .border_t_1()
                    .border_color(t.colors.border_soft)
                    .child(div().w(t.rem(12.)).px(t.space(3)).py(t.space(1)).child(kbd(combo)))
                    .child(div().w(t.rem(9.)).px(t.space(3)).py(t.space(1)).small(t).text_color(t.colors.fg_muted).child(scope))
                    .child(div().flex_1().px(t.space(3)).py(t.space(1)).code(t).child(id)),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(div().small(t).text_color(t.colors.fg_muted).child("Pintasan terdaftar (global dan konteks fokus aktif)."))
            .child(table)
            .into_any_element()
    }
}

/// Keystroke GPUI → teks Kbd ("Ctrl+Shift+K").
fn combo_text(k: &gpui::Keystroke) -> String {
    let m = &k.modifiers;
    let mut parts: Vec<String> = vec![];
    if m.control {
        parts.push("Ctrl".into());
    }
    if m.alt {
        parts.push("Alt".into());
    }
    if m.shift {
        parts.push("Shift".into());
    }
    if m.platform {
        parts.push("Win".into());
    }
    let key = match k.key.as_str() {
        "up" => "ArrowUp".to_string(),
        "down" => "ArrowDown".to_string(),
        "left" => "ArrowLeft".to_string(),
        "right" => "ArrowRight".to_string(),
        "escape" => "Esc".to_string(),
        "enter" => "Enter".to_string(),
        "backspace" => "Backspace".to_string(),
        "delete" => "Delete".to_string(),
        "tab" => "Tab".to_string(),
        "space" => "Space".to_string(),
        k if k.chars().count() == 1 => k.to_uppercase(),
        k => {
            let mut c = k.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        }
    };
    parts.push(key);
    parts.join("+")
}

impl Render for DesignSystemPage {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let settings = crate::core::settings::SettingsStore::global(cx);
        let theme_v = settings.read(cx).str("theme");
        let scale = settings.read(cx).num("uiScale") as f32;
        let set = |k: &'static str| {
            let st = settings.clone();
            move |v: serde_json::Value, cx: &mut gpui::App| {
                let _ = st.update(cx, |s, cx| s.set(k, v, cx));
            }
        };
        let set_theme = set("theme");
        let set_scale2 = set("uiScale");
        let theme_items = ["system", "light", "dark"].iter().map(|th| (SharedString::from(*th), SharedString::from(i.t(&format!("theme.{th}"))))).collect();
        if (self.scale_slider.read(cx).value - scale * 100.).abs() > 0.01 {
            self.scale_slider.update(cx, |s, cx| {
                s.value = scale * 100.;
                cx.notify();
            });
        }
        let app = self.app.clone();
        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(t.space(3))
            .min_h(t.rem(rem::PANEL_HEADER_HEIGHT))
            .px(t.space(4))
            .py(t.space(2))
            .bg(t.colors.surface)
            .border_b_1()
            .border_color(t.colors.border_soft)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .gap(t.space(2))
                    .child(button("ds-back").size(ControlSize::Sm).variant(ButtonVariant::Ghost).leading_icon("arrow_left").label("Aplikasi").on_click(move |_, _, cx| app.update(cx, |a, cx| a.push("/", cx))))
                    .child(div().typo(&t, H3).child("Design System Zandor"))
                    .child(badge("Monochrome-first").tone(BadgeTone::Outline)),
            )
            .child(div().flex().items_center().gap(t.space(2)).child(div().typo(&t, LABEL).child(i.t("theme.label"))).child(div().w(t.rem(9.)).child(select("ds-theme", theme_items, theme_v).on_change(move |v, _, cx| set_theme(serde_json::json!(v.to_string()), cx)))))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().typo(&t, LABEL).child("Skala"))
                    .child(div().w(t.rem(8.5)).child(self.scale_slider.clone())),
            )
            .child(
                button("ds-100")
                    .size(ControlSize::Sm)
                    .tooltip_text("Reset ke 100%")
                    .label(format!("{}%", (scale * 100.).round()))
                    .on_click(move |_, _, cx| set_scale2(serde_json::json!(1.0), cx)),
            );

        let scroll = self.scroll.clone();
        let nav = div()
            .flex_none()
            .w(t.rem(13.5))
            .p(t.space(2))
            .bg(t.colors.surface)
            .border_r_1()
            .border_color(t.colors.border_soft)
            .flex()
            .flex_col()
            .gap(t.rem(0.125))
            .children(SECTIONS.iter().enumerate().map(|(n, (id, label, ic))| {
                let scroll = scroll.clone();
                let on = self.active_sec == n;
                list_row(SharedString::from(format!("ds-nav-{id}")))
                    .active(on)
                    .compact(true)
                    .icon(*ic)
                    .title(*label)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.active_sec = n;
                        scroll.scroll_to_item(n);
                        cx.notify();
                    }))
            }));

        let content = div()
            .id("ds-content")
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .p(t.space(6))
            .child(section(&t, "tokens", "Tokens & Tema", "Tema preset/kustom, palet warna + kontras WCAG, tipografi, spasi, nested border radius, elevasi, dan 93 ikon SVG.", self.tokens(&t, cx)))
            .child(section(&t, "atoms", "Atom", "Blok pembangun terkecil: Surface, tombol, input, pilihan, badge, chip interaktif, indikator status, dan divider.", self.atoms(&t, cx)))
            .child(section(&t, "molecules", "Molekul", "Komposisi UI standar: PanelHeader, ListRow, Tabs, Banner, EmptyState, SettingsGroup, Toast, dan Field.", self.molecules(&t, cx)))
            .child(section(&t, "organisms", "Organisme Harness", "Simulasi langsung bilah judul, sidebar, thread percakapan, kartu tool, composer dock, dan izin monokrom.", self.organisms(&t, cx)))
            .child(section(&t, "panels", "Layout Workspace", "Arsitektur ruang kerja datar tanpa bayangan dengan pemisahan permukaan Chrome (surface) dan Kanvas (bg).", self.panels(&t)))
            .child(section(&t, "menus", "Menu & Popover", "Anatomi popover dan menu konteks hidup menggunakan radius LG ke item SM/MD.", self.menus(&t, cx)))
            .child(section(&t, "modals", "Modal & Overlay", "Dialog modal fokus, konfirmasi berisiko, dan palet perintah XL konsentris.", self.modals(&t, cx)))
            .child(section(&t, "pages", "Halaman Aplikasi", "Daftar rute halaman penuh yang tersambung ke aplikasi.", self.pages(&t, cx)))
            .child(section(&t, "principles", "Prinsip & Copywriting", "Panduan estetika tenang harness dan standar penulisan teks antarmuka yang jelas.", self.principles(&t)))
            .child(section(&t, "shortcuts", "Pintasan Keyboard", "Daftar pintasan aktif dari command registry dan fokus keymap GPUI.", self.shortcuts(&t, &i, cx)));

        let menu = self.menu.map(|pos| {
            let me = cx.entity().downgrade();
            let entries = vec![
                entry("Ganti nama", |_, cx| { Toasts::show(ToastInput::new("Ganti nama"), cx); }).icon("edit"),
                entry("Duplikat", |_, cx| { Toasts::show(ToastInput::new("Duplikat"), cx); }).icon("copy"),
                crate::ui::MenuEntry::Separator,
                entry("Hapus", |_, cx| { Toasts::show(ToastInput { tone: ToastTone::Danger, ..ToastInput::new("Hapus") }, cx); }).icon("trash").danger(),
            ];
            crate::ui::overlay_deferred(gpui::anchored().position(pos).snap_to_window().child(menu_popup("ds-menu-pop", &t, entries, gpui::Anchor::TopLeft, move |_, cx| {
                me.update(cx, |s, cx| {
                    s.menu = None;
                    cx.notify();
                })
                .ok();
            })))
            .with_priority(3)
        });
        let me_c = cx.entity().downgrade();
        let close = move || {
            let me = me_c.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                me.update(cx, |s, cx| {
                    s.dialog = false;
                    s.confirm = false;
                    cx.notify();
                })
                .ok();
            }
        };
        let dialog = self.dialog.then(|| {
            crate::ui::dialog("Judul dialog")
                .description("Dialog menahan fokus dan menutup dengan Esc atau klik di luar.")
                .on_dismiss(close())
                .footer(button("ds-dlg-ok").variant(ButtonVariant::Solid).label("Mengerti").on_click(close()))
        });
        let confirm = self.confirm.then(|| {
            crate::ui::dialog("Hapus project?")
                .description("Project dilepas dari daftar; berkas di disk tidak dihapus.")
                .on_dismiss(close())
                .footer(div().flex().gap(t.space(2)).child(button("ds-cf-no").label("Batal").on_click(close())).child(button("ds-cf-yes").variant(ButtonVariant::Danger).label("Hapus").on_click(close())))
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(t.colors.bg)
            .child(header)
            .child(div().flex().flex_1().min_h_0().child(nav).child(content))
            .children(menu)
            .children(dialog)
            .children(confirm)
            .text_size(px(f32::from(t.rem(t.ty(P).size))))
    }
}
