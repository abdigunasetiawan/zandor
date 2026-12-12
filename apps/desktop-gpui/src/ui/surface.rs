//! Komponen permukaan & struktur terpusat (single source of truth untuk seluruh shell):
//! Surface/Card, PanelHeader, SectionHeader, ListRow, SearchBox, Chip, StatusDot,
//! EmptyState, Banner, ProgressBar, SettingsGroup/Row, Divider.
//! Semua komponen mematuhi rumus nested border radius (`t.inner_radius`) dan 100% mengikuti token tema aktif.
use super::icon::{icon, IconSize};
use super::tooltip::text_tooltip;
use super::typo::TypeExt;
use crate::theme::{rem, Theme, H3, H4, LABEL, P, SMALL};
use gpui::{
    div, prelude::*, px, Animation, AnimationExt, AnyElement, App, ClickEvent, Div, ElementId,
    FontWeight, Hsla, IntoElement, SharedString, Window,
};
use std::time::Duration;

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

// ---------- Surface & Card ----------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceKind {
    /// Kanvas kerja utama (Chat, Dokumen, Alat): latar `bg`, hairline `border_soft`, radius `lg`.
    Panel,
    /// Permukaan navigasi/kelompok tenang (kartu pengaturan, grup kontrol): latar `raised` (v2: kartu lebih terang dari kanvas), `border_soft`, radius `lg`.
    #[default]
    Chrome,
    /// Bingkai sisi workspace (Sidebar dan rel alat): mengikuti `t.side_panel_bg()` (`chrome` jika `distinct_chrome`, else `bg`).
    SidePanel,
    /// Kartu terangkat (kartu tema, item interaktif menonjol): latar `raised`, `border_soft`, radius `lg`.
    Card,
    /// Wadah bersarang di dalam panel/kartu (blok diff, log, pohon berkas): latar `surface`, `border_soft`, radius `md`.
    Inset,
    /// Permukaan composer & dok di atas kanvas chat: latar `composer`, `border_soft`, radius `xl`.
    Composer,
    /// Area putus-putus (dropzone / status belum tersedia): transparan, `border` dashed, radius `lg`.
    Dashed,
}

impl SurfaceKind {
    pub const fn radius_rem(self) -> f32 {
        match self {
            SurfaceKind::Panel | SurfaceKind::Chrome | SurfaceKind::SidePanel | SurfaceKind::Card | SurfaceKind::Dashed => rem::RADIUS_LG,
            SurfaceKind::Inset => rem::RADIUS_MD,
            SurfaceKind::Composer => rem::RADIUS_XL,
        }
    }
}

/// Wadah permukaan terstandarisasi sesuai token tema aktif.
pub fn surface(t: &Theme, kind: SurfaceKind) -> Div {
    let c = &t.colors;
    let r = t.rem(kind.radius_rem());
    let base = div().border_1().rounded(r);
    match kind {
        SurfaceKind::Panel => base.border_color(c.border_soft).bg(c.bg),
        // Obsidian Pro: kartu/composer menangkap cahaya dari atas; wadah bersarang terasa cekung.
        SurfaceKind::Chrome => base.border_color(c.border_soft).bg(c.raised).shadow(t.raised_highlight()),
        SurfaceKind::SidePanel => base.border_color(c.border_soft).bg(t.side_panel_bg()),
        SurfaceKind::Card => base.border_color(c.border_soft).bg(c.raised).shadow(t.elev_card()),
        SurfaceKind::Inset => base.border_color(c.border_soft).bg(t.input_bg()).shadow(t.well_shadow()),
        SurfaceKind::Composer => base.border_color(if t.dark { c.border_soft } else { c.border }).bg(c.composer).shadow(t.raised_highlight()),
        SurfaceKind::Dashed => base.border_dashed().border_color(c.border),
    }
}

/// Alias semantik `surface` untuk kartu konten.
pub fn card(t: &Theme, kind: SurfaceKind) -> Div {
    surface(t, kind)
}

// ---------- Divider ----------

pub fn divider(t: &Theme) -> Div {
    div().flex_none().h(px(1.)).w_full().bg(t.colors.border_soft)
}

pub fn v_divider(t: &Theme) -> Div {
    div().flex_none().w(px(1.)).h_full().bg(t.colors.border_soft)
}

// ---------- PanelHeader ----------

/// Ruang kanan yang dicadangkan di kepala panel paling kanan untuk klaster titlebar yang melayang
/// (titlebar menyatu dengan panel: tombol jendela, toggle panel, dll. berada di atas kepala panel).
/// Diisi `ShellLayout`; dibaca `PanelHeader` (lewat `slot`) dan kepala khusus seperti tab Dokumen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeaderReserve {
    pub slot: Option<&'static str>,
    pub right: gpui::Pixels,
}
impl gpui::Global for HeaderReserve {}

/// Lebar cadangan untuk kepala panel `slot` (0 bila panel itu bukan yang paling kanan).
pub fn header_reserve(slot: &str, cx: &App) -> gpui::Pixels {
    cx.try_global::<HeaderReserve>().filter(|r| r.slot == Some(slot)).map(|r| r.right).unwrap_or(px(0.))
}

/// Bilah kepala panel seragam (tinggi `PANEL_HEADER_HEIGHT`, pemisah penuh tepi-ke-tepi).
#[derive(IntoElement)]
pub struct PanelHeader {
    left: Option<AnyElement>,
    right: Option<AnyElement>,
    border: bool,
    bg: Option<Hsla>,
    keep_actions: bool,
    slot: Option<&'static str>,
}

pub fn panel_header() -> PanelHeader {
    PanelHeader { left: None, right: None, border: true, bg: None, keep_actions: false, slot: None }
}

impl PanelHeader {
    pub fn left(mut self, el: impl IntoElement) -> Self {
        self.left = Some(el.into_any_element());
        self
    }
    pub fn right(mut self, el: impl IntoElement) -> Self {
        self.right = Some(el.into_any_element());
        self
    }
    pub fn border(mut self, v: bool) -> Self {
        self.border = v;
        self
    }
    pub fn bg(mut self, c: Hsla) -> Self {
        self.bg = Some(c);
        self
    }
    /// Nama panel pemilik kepala ini; dipakai untuk mencadangkan ruang klaster titlebar ([`HeaderReserve`]).
    pub fn slot(mut self, slot: &'static str) -> Self {
        self.slot = Some(slot);
        self
    }
    /// Aksi kanan tetap terlihat walau kepala tidak di-hover.
    pub fn keep_actions(mut self, v: bool) -> Self {
        self.keep_actions = v;
        self
    }
}

impl RenderOnce for PanelHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let reserve = self.slot.map(|s| header_reserve(s, cx)).unwrap_or(px(0.));
        let t = cx.global::<Theme>();
        let mut d = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(t.space(2))
            .h(t.rem(rem::PANEL_HEADER_HEIGHT))
            .w_full();
        if self.border {
            d = d.border_b_1().border_color(t.colors.border_soft);
        }
        if let Some(bg) = self.bg {
            d = d.bg(bg);
        }
        d.child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .items_center()
                .gap(t.space(2))
                .children(self.left)
                // Ruang kosong kepala panel = area seret jendela (titlebar menyatu dengan panel).
                .child(div().flex_1().h_full().window_control_area(gpui::WindowControlArea::Drag)),
        )
        // Aksi kanan (kustomisasi, tutup) hanya tampil saat kepala panel di-hover, atau tetap tampil bila `keep_actions`
        // (mis. popover kustomisasi sedang terbuka).
        .group("panel-header")
        .when_some(self.right, |d, r| {
            let keep = self.keep_actions;
            d.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(t.space(1))
                    .pr(t.space(2))
                    .when(!keep, |d| d.opacity(0.).group_hover("panel-header", |s| s.opacity(1.)))
                    .child(r),
            )
        })
        .when(reserve > px(0.), |d| d.child(div().flex_none().w(reserve).h_full()))
    }
}

// ---------- SectionHeader ----------

/// Header bagian ringkas: judul tenang, opsional angka jumlah, dan aksi rata kanan.
pub fn section_header(
    t: &Theme,
    title: impl Into<SharedString>,
    count: Option<usize>,
    actions: Vec<AnyElement>,
) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(t.space(1))
        .h(t.rem(rem::CONTROL_SM))
        .text_color(t.colors.fg_muted)
        .child(
            div()
                .flex_1()
                .flex()
                .items_center()
                .gap(t.space(1))
                .min_w_0()
                .typo(t, LABEL)
                .child(div().truncate().child(title.into()))
                .when_some(count, |d, n| {
                    d.child(
                        div()
                            .flex_none()
                            .small(t)
                            .text_color(t.colors.fg_subtle)
                            .font_weight(FontWeight::NORMAL)
                            .child(format!("{n}")),
                    )
                }),
        )
        .when(!actions.is_empty(), |d| d.child(div().flex().flex_none().items_center().gap(t.space(1)).children(actions)))
        .into_any_element()
}

// ---------- PageTitle ----------

/// Baris judul halaman penuh (Pemakaian, Memori, Otomasi): diletakkan **di dalam kolom isi** agar sejajar dengan konten.
/// `[tombol kembali] Judul (+ subjudul redup) …… [aksi]`. Tombol kembali dibuat pemanggil (`icon_button` panah kiri)
/// karena handler-nya berbeda per halaman. Teks panjang terpotong elipsis; aksi tidak pernah menyusut.
pub fn page_title(
    t: &Theme,
    back: Option<AnyElement>,
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    actions: Vec<AnyElement>,
) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(t.space(2))
        .min_h(t.rem(rem::CONTROL_MD))
        .when_some(back, |d, b| d.child(div().flex_none().child(b)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().typo(t, H3).truncate().child(title.into()))
                .when_some(subtitle, |d, s| d.child(div().small(t).text_color(t.colors.fg_muted).truncate().child(s))),
        )
        .when(!actions.is_empty(), |d| d.child(div().flex().flex_none().items_center().gap(t.space(2)).children(actions)))
        .into_any_element()
}

// ---------- ListRow ----------

/// Baris daftar serbaguna dengan dukungan radius konsentris, ikon/leading, subtitle, meta, dan trailing.
#[derive(IntoElement)]
pub struct ListRow {
    id: ElementId,
    active: bool,
    selected: bool,
    compact: bool,
    radius_rem: f32,
    leading: Option<AnyElement>,
    icon_name: Option<&'static str>,
    title: Option<SharedString>,
    title_el: Option<AnyElement>,
    subtitle: Option<SharedString>,
    meta: Option<SharedString>,
    trailing: Option<AnyElement>,
    disabled: bool,
    tooltip: Option<SharedString>,
    on_click: Option<OnClick>,
}

pub fn list_row(id: impl Into<ElementId>) -> ListRow {
    ListRow {
        id: id.into(),
        active: false,
        selected: false,
        compact: false,
        radius_rem: rem::RADIUS_MD,
        leading: None,
        icon_name: None,
        title: None,
        title_el: None,
        subtitle: None,
        meta: None,
        trailing: None,
        disabled: false,
        tooltip: None,
        on_click: None,
    }
}

impl ListRow {
    pub fn active(mut self, v: bool) -> Self {
        self.active = v;
        self
    }
    pub fn selected(mut self, v: bool) -> Self {
        self.selected = v;
        self
    }
    pub fn compact(mut self, v: bool) -> Self {
        self.compact = v;
        self
    }
    pub fn radius_rem(mut self, r: f32) -> Self {
        self.radius_rem = r;
        self
    }
    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading = Some(el.into_any_element());
        self
    }
    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon_name = Some(name);
        self
    }
    pub fn title(mut self, t: impl Into<SharedString>) -> Self {
        self.title = Some(t.into());
        self
    }
    pub fn title_el(mut self, el: impl IntoElement) -> Self {
        self.title_el = Some(el.into_any_element());
        self
    }
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }
    pub fn meta(mut self, m: impl Into<SharedString>) -> Self {
        self.meta = Some(m.into());
        self
    }
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_any_element());
        self
    }
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
    pub fn tooltip_text(mut self, tip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tip.into());
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for ListRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let c = &t.colors;
        let on = self.active || self.selected;
        let (hover_bg, fg) = (c.hover, c.fg);
        let icon_fg = if on { c.fg } else { c.fg_muted };
        let has_sub = self.subtitle.is_some();

        let mut mid = div().flex().flex_1().flex_col().min_w_0();
        if let Some(el) = self.title_el {
            mid = mid.child(div().min_w_0().truncate().child(el));
        } else if let Some(title) = self.title {
            mid = mid.child(
                div()
                    .min_w_0()
                    .truncate()
                    .when(on, |d| d.font_weight(FontWeight::MEDIUM))
                    .child(title),
            );
        }
        if let Some(sub) = self.subtitle {
            mid = mid.child(div().min_w_0().truncate().small(&t).text_color(c.fg_subtle).child(sub));
        }

        let mut d = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(t.space(2))
            .w_full()
            .min_w_0()
            .min_h(t.rem(if self.compact { rem::CONTROL_SM } else { rem::CONTROL_MD }))
            .px(t.space(2))
            .py(if self.compact || !has_sub { t.space(1) } else { t.rem(0.375) })
            .rounded(t.rem(self.radius_rem))
            .text_size(t.rem(t.ty(crate::theme::BUTTON).size))
            .text_color(if on { c.fg } else if self.active { c.fg } else { c.fg_muted })
            .when(on, |el| el.bg(c.active))
            .children(self.leading)
            .when(self.icon_name.is_some(), |el| {
                el.child(icon(self.icon_name.unwrap()).size(IconSize::Sm).color(icon_fg))
            })
            .child(mid)
            .when_some(self.meta, |el, m| {
                el.child(div().flex_none().small(&t).text_color(c.fg_subtle).whitespace_nowrap().child(m))
            })
            .children(self.trailing);

        if let Some(tip) = self.tooltip {
            d = d.tooltip(text_tooltip(tip));
        }
        if self.disabled {
            d.opacity(0.45).cursor_not_allowed()
        } else {
            if self.on_click.is_some() {
                d = d.cursor_pointer();
            }
            if !on {
                d = d.hover(move |s| s.bg(hover_bg).text_color(fg));
            }
            if let Some(f) = self.on_click {
                d = d.on_click(f);
            }
            d
        }
    }
}

// ---------- SearchBox ----------

/// Satu permukaan pencarian bersih (ikon + TextInput bare tanpa border ganda).
#[derive(IntoElement)]
pub struct SearchBox {
    input: gpui::Entity<super::TextInput>,
    trailing: Option<AnyElement>,
    radius_rem: f32,
    compact: bool,
    bg: Option<Hsla>,
}

pub fn search_box(input: gpui::Entity<super::TextInput>) -> SearchBox {
    SearchBox {
        input,
        trailing: None,
        radius_rem: rem::RADIUS_MD,
        compact: false,
        bg: None,
    }
}

impl SearchBox {
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_any_element());
        self
    }
    pub fn radius_rem(mut self, r: f32) -> Self {
        self.radius_rem = r;
        self
    }
    pub fn compact(mut self, v: bool) -> Self {
        self.compact = v;
        self
    }
    pub fn bg(mut self, c: Hsla) -> Self {
        self.bg = Some(c);
        self
    }
}

impl RenderOnce for SearchBox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>();
        let c = &t.colors;
        div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .w_full()
            .h(t.rem(if self.compact { rem::INPUT_SM } else { rem::INPUT_MD }))
            .px(if self.compact { t.rem(0.625) } else { t.space(3) })
            .border_1()
            .border_color(c.border_soft)
            .rounded(t.rem(self.radius_rem))
            .bg(self.bg.unwrap_or(c.raised))
            .child(icon("search").size(IconSize::Sm).color(c.fg_muted))
            .child(div().flex_1().min_w_0().child(self.input))
            .children(self.trailing)
    }
}

// ---------- Chip ----------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChipTone {
    #[default]
    Neutral,
    Outline,
    Subtle,
    Active,
    Success,
    Warning,
    Danger,
}

#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    tone: ChipTone,
    icon_name: Option<&'static str>,
    active: bool,
    disabled: bool,
    radius_rem: f32,
    tooltip: Option<SharedString>,
    on_click: Option<OnClick>,
    on_remove: Option<(ElementId, OnClick)>,
}

pub fn chip(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Chip {
    Chip {
        id: id.into(),
        label: label.into(),
        tone: ChipTone::Neutral,
        icon_name: None,
        active: false,
        disabled: false,
        radius_rem: rem::RADIUS_FULL,
        tooltip: None,
        on_click: None,
        on_remove: None,
    }
}

impl Chip {
    pub fn tone(mut self, t: ChipTone) -> Self {
        self.tone = t;
        self
    }
    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon_name = Some(name);
        self
    }
    pub fn active(mut self, v: bool) -> Self {
        self.active = v;
        self
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }
    pub fn radius_rem(mut self, r: f32) -> Self {
        self.radius_rem = r;
        self
    }
    pub fn tooltip_text(mut self, tip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tip.into());
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
    pub fn on_remove(mut self, id: impl Into<ElementId>, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some((id.into(), Box::new(f)));
        self
    }
}

impl RenderOnce for Chip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>();
        let c = &t.colors;
        let tone = if self.active { ChipTone::Active } else { self.tone };
        let (bg, border, fg, hover_bg) = match tone {
            ChipTone::Neutral => (c.surface, c.border_soft, c.fg, c.hover),
            ChipTone::Outline => (gpui::transparent_black(), c.border, c.fg, c.hover),
            ChipTone::Subtle => (c.hover, gpui::transparent_black(), c.fg_muted, c.active),
            ChipTone::Active => (c.active, c.border_soft, c.fg, c.active),
            ChipTone::Success => (c.success.opacity(0.14), c.success.opacity(0.28), c.success, c.success.opacity(0.22)),
            ChipTone::Warning => (c.warning.opacity(0.14), c.warning.opacity(0.28), c.warning, c.warning.opacity(0.22)),
            ChipTone::Danger => (c.danger.opacity(0.14), c.danger.opacity(0.28), c.danger, c.danger.opacity(0.22)),
        };

        let mut d = div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .gap(t.space(1))
            .h(t.rem(rem::CONTROL_SM))
            .px(t.space(2))
            .border_1()
            .border_color(border)
            .rounded(t.rem(self.radius_rem))
            .bg(bg)
            .text_color(fg)
            .text_size(t.rem(t.ty(SMALL).size))
            .font_weight(FontWeight(t.ty(LABEL).weight))
            .line_height(gpui::relative(1.))
            .whitespace_nowrap()
            .when_some(self.icon_name, |el, ic| el.child(icon(ic).size(IconSize::Sm).color(fg)))
            .child(self.label);

        if let Some((rid, rf)) = self.on_remove {
            let (subtle, fg_c) = (c.fg_subtle, c.fg);
            d = d.child(
                div()
                    .id(rid)
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(t.rem(rem::ICON_SM))
                    .rounded_full()
                    .cursor_pointer()
                    .hover(move |s| s.text_color(fg_c))
                    .on_click(rf)
                    .child(icon("close").size(IconSize::Sm).color(subtle)),
            );
        }
        if let Some(tip) = self.tooltip {
            d = d.tooltip(text_tooltip(tip));
        }
        if self.disabled {
            d.opacity(0.45).cursor_not_allowed()
        } else {
            if let Some(f) = self.on_click {
                d = d.cursor_pointer().hover(move |s| s.bg(hover_bg)).on_click(f);
            }
            d
        }
    }
}

// ---------- StatusDot ----------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusKind {
    #[default]
    Idle,
    Working,
    Attention,
    Success,
    Warning,
    Danger,
}

/// Titik status terstandarisasi untuk sesi, engine, remote, dan background job.
pub fn status_dot(t: &Theme, kind: StatusKind, id: impl Into<SharedString>) -> AnyElement {
    let c = &t.colors;
    let side = t.space(3);
    let dot = t.rem(0.375);
    let id: SharedString = id.into();
    let root = div().relative().flex().flex_none().items_center().justify_center().size(side);
    match kind {
        StatusKind::Idle => root.child(div().size(dot).rounded_full().bg(c.fg_subtle).opacity(0.65)).into_any_element(),
        StatusKind::Success => root
            .child(div().size(side * 0.72).rounded_full().bg(c.success.opacity(0.18)))
            .child(div().absolute().size(dot).rounded_full().bg(c.success))
            .into_any_element(),
        StatusKind::Warning => root
            .child(div().size(side * 0.72).rounded_full().bg(c.warning.opacity(0.18)))
            .child(div().absolute().size(dot).rounded_full().bg(c.warning))
            .into_any_element(),
        StatusKind::Danger => root
            .child(div().size(side * 0.72).rounded_full().bg(c.danger.opacity(0.18)))
            .child(div().absolute().size(dot).rounded_full().bg(c.danger))
            .into_any_element(),
        StatusKind::Working => {
            let fg = c.fg;
            root.child(div().absolute().size(side * 0.85).rounded_full().bg(fg).opacity(0.12))
                .child(
                    div()
                        .size(dot)
                        .rounded_full()
                        .bg(fg)
                        .with_animation(
                            SharedString::from(format!("{id}-work")),
                            Animation::new(Duration::from_millis(1400)).repeat().with_easing(gpui::ease_in_out),
                            move |el, d| {
                                let k = 1. - (2. * d - 1.).abs();
                                el.opacity(0.35 + 0.65 * k)
                            },
                        ),
                )
                .into_any_element()
        }
        StatusKind::Attention => {
            let fg = c.accent;
            root.child(
                div()
                    .absolute()
                    .size(side * 0.9)
                    .rounded_full()
                    .border_1()
                    .border_color(fg)
                    .with_animation(
                        SharedString::from(format!("{id}-attn")),
                        Animation::new(Duration::from_millis(1600)).repeat().with_easing(gpui::ease_in_out),
                        move |el, d| {
                            let k = 1. - (2. * d - 1.).abs();
                            el.opacity(0.2 + 0.6 * k)
                        },
                    ),
            )
            .child(div().size(dot).rounded_full().bg(fg))
            .into_any_element()
        }
    }
}

// ---------- EmptyState ----------

/// Keadaan kosong/tidak tersedia yang tenang dan konsisten.
#[derive(IntoElement)]
pub struct EmptyState {
    icon_name: &'static str,
    title: SharedString,
    body: SharedString,
    action: Option<AnyElement>,
    compact: bool,
}

pub fn empty_state(
    icon_name: &'static str,
    title: impl Into<SharedString>,
    body: impl Into<SharedString>,
) -> EmptyState {
    EmptyState {
        icon_name,
        title: title.into(),
        body: body.into(),
        action: None,
        compact: false,
    }
}

impl EmptyState {
    pub fn action(mut self, el: impl IntoElement) -> Self {
        self.action = Some(el.into_any_element());
        self
    }
    pub fn compact(mut self, v: bool) -> Self {
        self.compact = v;
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>();
        let c = &t.colors;
        let pad = if self.compact { t.space(4) } else { t.space(6) };
        let title_empty = self.title.is_empty();
        let body_empty = self.body.is_empty();
        div()
            .flex()
            .flex_1()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(t.space(2))
            .p(pad)
            .text_center()
            // v2: ikon tanpa bingkai (bingkai kotak terlihat seperti tombol).
            .child(icon(self.icon_name).size(if self.compact { IconSize::Md } else { IconSize::Lg }).color(c.fg_muted))
            .when(!title_empty, |d| d.child(div().typo(t, H4).text_color(c.fg).child(self.title)))
            .when(!body_empty, |d| {
                d.child(
                    div()
                        .max_w(t.rem(22.))
                        .small(t)
                        .text_color(c.fg_muted)
                        .child(self.body),
                )
            })
            .when_some(self.action, |d, a| d.child(div().pt(t.space(2)).child(a)))
    }
}

// ---------- Banner ----------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerTone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}

/// Kartu pemberitahuan/peringatan/galat inline (tanpa garis samping tebal).
#[derive(IntoElement)]
pub struct Banner {
    tone: BannerTone,
    title: SharedString,
    description: Option<SharedString>,
    icon_name: Option<&'static str>,
    action: Option<AnyElement>,
    radius_rem: f32,
}

pub fn banner(tone: BannerTone, title: impl Into<SharedString>) -> Banner {
    Banner {
        tone,
        title: title.into(),
        description: None,
        icon_name: None,
        action: None,
        radius_rem: rem::RADIUS_LG,
    }
}

impl Banner {
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }
    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon_name = Some(name);
        self
    }
    pub fn action(mut self, el: impl IntoElement) -> Self {
        self.action = Some(el.into_any_element());
        self
    }
    pub fn radius_rem(mut self, r: f32) -> Self {
        self.radius_rem = r;
        self
    }
}

impl RenderOnce for Banner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>();
        let c = &t.colors;
        // v2 Callout: latar lembut sesuai nada, ikon berwarna tanpa lingkaran, tanpa kartu abu.
        let (default_icon, icon_color) = match self.tone {
            BannerTone::Neutral => ("info", c.fg_muted),
            BannerTone::Info => ("info", c.focus),
            BannerTone::Success => ("badge_check", c.success),
            BannerTone::Warning => ("triangle_alert", c.warning),
            BannerTone::Danger => ("octagon_x", c.danger),
        };
        // Linear netral (Obsidian Pro): latar kartu + border hairline netral; status HANYA lewat pendaran pojok kiri
        // atas + warna ikon (tanpa border/latar/teks berwarna).
        let glow = if matches!(self.tone, BannerTone::Neutral) { 0.05 } else { 0.16 };
        let tint = t.semantic_glow(gpui::Hsla { a: 1., ..c.surface }, icon_color, glow);
        let edge = c.border;
        let ic = self.icon_name.unwrap_or(default_icon);
        div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .py(t.space(3))
            .rounded(t.rem(self.radius_rem))
            .bg(tint)
            .border_1()
            .border_color(edge)
            .child(div().flex_none().child(icon(ic).size(IconSize::Md).color(icon_color)))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .min_w_0()
                    .gap(t.rem(0.125))
                    .child(div().typo(t, LABEL).text_color(c.fg).child(self.title))
                    .when_some(self.description, |d, desc| d.child(div().small(t).text_color(c.fg_muted).child(desc))),
            )
            .when_some(self.action, |d, a| d.child(div().flex_none().child(a)))
    }
}

// ---------- ProgressBar ----------

pub fn progress_bar(t: &Theme, ratio: f32) -> Div {
    progress_bar_colored(t, ratio, t.colors.accent)
}

pub fn progress_bar_colored(t: &Theme, ratio: f32, fill: Hsla) -> Div {
    let r = ratio.clamp(0., 1.);
    div()
        .w_full()
        .h(t.rem(0.375))
        .rounded_full()
        .bg(t.control_border())
        .overflow_hidden()
        // v2 Meter: nilai > 0 tetap terlihat sebagai garis (min 2px), bukan titik yang hilang.
        .child(div().h_full().w(gpui::relative(r)).when(r > 0., |d| d.min_w(gpui::px(2.))).rounded_full().bg(fill))
}

// ---------- SettingsGroup & SettingsRow ----------

/// Baris pengaturan standar: label + deskripsi di kiri, kontrol rata kanan.
pub fn settings_row(
    t: &Theme,
    label: impl Into<SharedString>,
    desc: Option<SharedString>,
    control: impl IntoElement,
    extra: Option<AnyElement>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(t.space(2))
        .px(t.space(4))
        .py(t.space(3))
        .min_h(t.rem(3.5))
        .justify_center()
        .child(
            div()
                .flex()
                .items_center()
                .gap(t.space(6))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .flex_col()
                        .gap(t.rem(0.125))
                        // Pengaman: di wadah sempit label tidak boleh terjepit sampai pecah per huruf.
                        .min_w(t.rem(6.))
                        .child(div().typo(t, P).font_weight(FontWeight::MEDIUM).text_color(t.colors.fg).child(label.into()))
                        .children(desc.map(|d| div().small(t).text_color(t.colors.fg_muted).child(d))),
                )
                .child(div().flex().flex_none().justify_end().child(control)),
        )
        .children(extra)
        .into_any_element()
}

/// Baris pengaturan untuk wadah sempit (popup kustomisasi): label di atas, kontrol selebar penuh di bawahnya.
/// Pakai [`settings_row`] untuk kontrol kecil (sakelar) yang muat sebaris.
pub fn settings_row_stacked(t: &Theme, label: impl Into<SharedString>, control: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(t.space(2))
        .px(t.space(3))
        .py(t.space(3))
        .child(div().typo(t, P).font_weight(FontWeight::MEDIUM).text_color(t.colors.fg).child(label.into()))
        .child(div().w_full().child(control))
        .into_any_element()
}

/// Grup pengaturan: judul seksi (H3) DI LUAR kartu, lalu kartu `Chrome` (`raised`) dengan pemisah hairline penuh di dalamnya.
pub fn settings_group(
    t: &Theme,
    title: impl Into<SharedString>,
    desc: Option<SharedString>,
    rows: Vec<AnyElement>,
) -> AnyElement {
    group_card(t, title, desc, rows, false, true)
}

/// Seperti [`settings_group`], tanpa jarak bawah bawaan halaman pengaturan — untuk dialog dan panel yang mengatur
/// jaraknya sendiri (mis. lewat `gap` wadah).
pub fn settings_group_flush(t: &Theme, title: impl Into<SharedString>, desc: Option<SharedString>, rows: Vec<AnyElement>) -> AnyElement {
    group_card(t, title, desc, rows, false, false)
}

/// Seperti [`settings_group`], tetapi tiap baris mendapat latar hover. Latar hover dipasang di pembungkus baris
/// dengan radius bersarang di baris pertama/terakhir (GPUI tidak memotong anak mengikuti sudut bulat), jadi baris
/// yang dimasukkan JANGAN memasang `.hover(bg)` sendiri.
pub fn list_group(
    t: &Theme,
    title: impl Into<SharedString>,
    desc: Option<SharedString>,
    rows: Vec<AnyElement>,
) -> AnyElement {
    group_card(t, title, desc, rows, true, true)
}

fn group_card(t: &Theme, title: impl Into<SharedString>, desc: Option<SharedString>, rows: Vec<AnyElement>, hoverable: bool, spaced: bool) -> AnyElement {
    let mut box_card = surface(t, SurfaceKind::Chrome).flex().flex_col().overflow_hidden();
    let last = rows.len().saturating_sub(1);
    let inner = t.rem(rem::RADIUS_LG) - gpui::px(1.);
    for (n, r) in rows.into_iter().enumerate() {
        box_card = box_card.child(
            div()
                .when(n > 0, |d| d.border_t_1().border_color(t.colors.border_soft))
                .when(hoverable, |d| d.hover(|d| d.bg(t.colors.hover)).when(n == 0, |d| d.rounded_t(inner)).when(n == last, |d| d.rounded_b(inner)))
                .child(r),
        );
    }
    let title: SharedString = title.into();
    let has_head = !title.is_empty() || desc.is_some();
    div()
        .flex()
        .flex_col()
        .gap(t.space(2))
        .when(spaced, |d| d.mb(t.space(6)))
        .when(has_head, |d| {
            d.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.rem(0.125))
                    .px(t.space(1))
                    .when(!title.is_empty(), |d| d.child(div().typo(t, H3).text_color(t.colors.fg).child(title)))
                    .children(desc.map(|d| div().small(t).text_color(t.colors.fg_muted).child(d))),
            )
        })
        .child(box_card)
        .into_any_element()
}
