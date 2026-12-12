//! Button & IconButton — port 1:1 dari packages/ui/src/atoms/Button.tsx + .z-button di atoms.css.
use super::icon::{icon, IconSize};
use super::spinner::spinner;
use crate::theme::{rem, Theme, BUTTON};
use gpui::{
    div, prelude::*, AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement,
    SharedString, Window,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    Solid,
    #[default]
    Outline,
    Ghost,
    Danger,
    /// Aksi aman/disarankan: hijau lembut (mis. "Izinkan sesi ini").
    Success,
    /// Aksi berisiko tapi sah: kuning lembut (mis. "Selalu izinkan").
    Warning,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ControlSize {
    pub fn height_rem(self) -> f32 {
        match self {
            ControlSize::Sm => rem::CONTROL_SM,
            ControlSize::Md => rem::CONTROL_MD,
            ControlSize::Lg => rem::CONTROL_LG,
        }
    }
    /// Tinggi nyaman khusus elemen input teks/pencarian (`Sm` 32px, `Md` 36px, `Lg` 40px).
    pub fn input_height_rem(self) -> f32 {
        match self {
            ControlSize::Sm => rem::INPUT_SM,
            ControlSize::Md => rem::INPUT_MD,
            ControlSize::Lg => rem::INPUT_LG,
        }
    }
    fn pad_space(self) -> usize {
        match self {
            ControlSize::Sm => 2,
            ControlSize::Md => 3,
            ControlSize::Lg => 4,
        }
    }
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    variant: ButtonVariant,
    size: ControlSize,
    loading: bool,
    disabled: bool,
    square: bool,
    pressed: bool,
    tooltip: Option<SharedString>,
    /// Ikon tombol ikon: digambar saat render dengan warna teks varian (mis. putih di atas aksen solid).
    icon_name: Option<&'static str>,
    /// Ikon kecil sebelum/sesudah label, berwarna teks varian. Jangan menambah ikon lewat `.child(icon(..))`:
    /// ikon tanpa warna eksplisit memakai `fg`, sehingga tak terlihat di tombol Solid (latar aksen) atau salah warna di Danger.
    leading_icon: Option<&'static str>,
    trailing_icon: Option<&'static str>,
    round: bool,
    square_right: bool,
    square_left: bool,
    soft_border: bool,
    full_width: bool,
    align_start: bool,
    custom_radius: Option<gpui::Pixels>,
    /// Toggle aktif berwarna sukses (port `.composer__toggle[aria-pressed]`: teks hijau + tint 18%, hover 28%).
    success_on: bool,
    /// Tinggi = tinggi input berukuran sama (`input_height_rem`), untuk tombol yang bersanding dengan `TextInput`.
    match_input: bool,
    /// Tombol di atas permukaan berwarna sendiri (mis. latar blok kode dari tema editor): ikon/teks memakai warna ini,
    /// hover/tekan = warna yang sama dengan alpha, bukan token tema aplikasi (yang bisa tak terbaca di permukaan itu).
    on_surface: Option<gpui::Hsla>,
    /// Ikon/teks redup (`fg_muted`) untuk chrome shell agar tampilan bersih; saat ditekan (aktif) kembali `fg`.
    muted: bool,
    children: Vec<AnyElement>,
    on_click: Option<OnClick>,
}

pub fn button(id: impl Into<ElementId>) -> Button {
    Button {
        id: id.into(),
        variant: ButtonVariant::Outline,
        size: ControlSize::Md,
        loading: false,
        disabled: false,
        square: false,
        pressed: false,
        tooltip: None,
        icon_name: None,
        leading_icon: None,
        trailing_icon: None,
        round: false,
        square_right: false,
        square_left: false,
        soft_border: false,
        full_width: false,
        align_start: false,
        custom_radius: None,
        success_on: false,
        match_input: false,
        on_surface: None,
        muted: false,
        children: Vec::new(),
        on_click: None,
    }
}

/// Tombol ikon: varian default ghost, persegi, label wajib (tooltip).
pub fn icon_button(id: impl Into<ElementId>, icon_name: &'static str, label: impl Into<SharedString>) -> Button {
    let mut b = button(id).variant(ButtonVariant::Ghost);
    b.square = true;
    b.tooltip = Some(label.into());
    b.icon_name = Some(icon_name);
    b
}

impl Button {
    /// Warna ikon di atas permukaan kustom (lihat `on_surface`); `None` = token tema biasa.
    pub fn on_surface(mut self, fg: Option<gpui::Hsla>) -> Self {
        self.on_surface = fg;
        self
    }
    /// Ikon redup (`fg_muted`) untuk tombol chrome shell (titlebar, rel, kepala panel); aktif tetap `fg`.
    pub fn muted(mut self, v: bool) -> Self {
        self.muted = v;
        self
    }
    /// Bentuk bulat penuh (port `.composer__round`, pil).
    /// Sudut kanan siku (kontrol yang menyambung ke kontrol lain di kanannya): hanya sudut luar yang membulat.
    pub fn square_right(mut self, v: bool) -> Self {
        self.square_right = v;
        self
    }
    /// Sudut kiri siku (kontrol yang menyambung ke kontrol lain di kirinya).
    pub fn square_left(mut self, v: bool) -> Self {
        self.square_left = v;
        self
    }
    pub fn round(mut self, v: bool) -> Self {
        self.round = v;
        self
    }
    pub fn success_on(mut self, v: bool) -> Self {
        self.success_on = v;
        self
    }
    /// Garis tepi `border-soft` + latar transparan (kontrol di dalam kartu composer).
    pub fn soft(mut self, v: bool) -> Self {
        self.soft_border = v;
        self
    }
    /// Samakan tinggi dengan `TextInput` berukuran sama (tombol di samping kolom input/cari).
    pub fn match_input(mut self) -> Self {
        self.match_input = true;
        self
    }
    pub fn full_width(mut self, v: bool) -> Self {
        self.full_width = v;
        self
    }
    pub fn align_start(mut self, v: bool) -> Self {
        self.align_start = v;
        self
    }
    /// Radius kustom (mis. hasil rumus nested border radius dari wadah induk).
    pub fn radius(mut self, r: gpui::Pixels) -> Self {
        self.custom_radius = Some(r);
        self
    }
    pub fn tooltip_text(mut self, t: impl Into<SharedString>) -> Self {
        self.tooltip = Some(t.into());
        self
    }
    pub fn variant(mut self, v: ButtonVariant) -> Self {
        self.variant = v;
        self
    }
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = s;
        self
    }
    /// aria-pressed: tombol toggle aktif berlatar `active`.
    pub fn pressed(mut self, p: bool) -> Self {
        self.pressed = p;
        self
    }
    pub fn loading(mut self, l: bool) -> Self {
        self.loading = l;
        self
    }
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
    /// Ikon kecil sebelum label, berwarna teks varian (mis. `on_accent` di Solid).
    pub fn leading_icon(mut self, name: &'static str) -> Self {
        self.leading_icon = Some(name);
        self
    }
    /// Ikon kecil sesudah label (mis. panah "Berikutnya"), berwarna teks varian.
    pub fn trailing_icon(mut self, name: &'static str) -> Self {
        self.trailing_icon = Some(name);
        self
    }
    pub fn label(self, text: impl Into<SharedString>) -> Self {
        self.child(text.into())
    }
    pub fn child(mut self, c: impl IntoElement) -> Self {
        self.children.push(c.into_any_element());
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let c = &t.colors;
        let inert = self.disabled || self.loading;
        // v2 (K6): tombol berlabel tidak pernah 24px — `Sm` hanya berlaku untuk tombol ikon persegi/bulat di baris padat.
        let size = if self.size == ControlSize::Sm && !self.square && !self.round && self.on_surface.is_none() { ControlSize::Md } else { self.size };
        let h = t.rem(if self.match_input { size.input_height_rem() } else { size.height_rem() });

        let (bg, border, fg) = match self.variant {
            // Solid tanpa border (border accent tampak sebagai garis hitam saat opacity/disabled); nonaktif = latar redup, bukan opacity
            // v2: Solid = aksen biru (satu aksi utama per area); nonaktif = aksen pudar, bukan abu.
            ButtonVariant::Solid if inert => (c.accent.opacity(0.42), gpui::transparent_black(), c.on_accent),
            ButtonVariant::Solid => (c.accent, gpui::transparent_black(), c.on_accent),
            // v2: Outline = latar kartu + border kontrol bersih (bukan blok abu tanpa border).
            ButtonVariant::Outline => (gpui::Hsla { a: 1., ..c.raised }, t.control_border(), c.fg),
            ButtonVariant::Ghost => (gpui::transparent_black(), gpui::transparent_black(), c.fg),
            // v2: destructive = merah lembut + teks merah (bentuk tombol jelas, bukan teks merah telanjang).
            ButtonVariant::Danger => (c.danger.opacity(0.1), gpui::transparent_black(), c.danger),
            ButtonVariant::Success => (c.success.opacity(0.1), gpui::transparent_black(), c.success),
            ButtonVariant::Warning => (c.warning.opacity(0.1), gpui::transparent_black(), c.warning),
        };
        let (hover_bg, active_bg) = match self.variant {
            ButtonVariant::Solid => (c.accent, c.accent),
            ButtonVariant::Ghost => (c.hover, c.active),
            ButtonVariant::Danger => (c.danger.opacity(0.16), c.danger.opacity(0.22)),
            ButtonVariant::Success => (c.success.opacity(0.16), c.success.opacity(0.22)),
            ButtonVariant::Warning => (c.warning.opacity(0.16), c.warning.opacity(0.22)),
            _ => (c.hover, c.active),
        };
        let solid = self.variant == ButtonVariant::Solid;
        let bg = if self.pressed && !solid { c.active } else { bg };
        let (bg, border) = if self.soft_border && !solid && !matches!(self.variant, ButtonVariant::Danger | ButtonVariant::Success | ButtonVariant::Warning) {
            (if self.pressed { c.active } else { gpui::transparent_black() }, c.border_soft)
        } else {
            (bg, border)
        };
        let hover_bg = if self.soft_border && !solid { c.hover } else { hover_bg };
        let (bg, fg, hover_bg) = if self.success_on { (c.success.opacity(0.18), c.success, c.success.opacity(0.28)) } else { (bg, fg, hover_bg) };
        let fg = if self.muted && !self.pressed && self.variant == ButtonVariant::Ghost { c.fg_muted } else { fg };
        let (bg, fg, hover_bg, active_bg) = match self.on_surface {
            Some(s) => (if self.pressed { s.opacity(0.2) } else { gpui::transparent_black() }, s, s.opacity(0.14), s.opacity(0.22)),
            None => (bg, fg, hover_bg, active_bg),
        };

        let mut el = div()
            .id(self.id)
            .flex()
            .when(!self.full_width, |d| d.flex_none())
            .when(self.full_width, |d| d.w_full())
            .items_center()
            .when(self.align_start, |d| d.justify_start())
            .when(!self.align_start, |d| d.justify_center())
            .gap(t.space(2))
            // match_input: ikut tinggi baris (stretch) agar selalu sejajar input meski input tumbuh; minimal tinggi input
            .when(self.match_input, |d| d.min_h(h).h_full())
            .when(!self.match_input, |d| d.h(h))
            .border_1()
            .border_color(border)
            .when(self.round, |d| d.rounded_full())
            .when(!self.round, |d| d.rounded(self.custom_radius.unwrap_or_else(|| t.rem(rem::RADIUS_MD))))
            .when(self.square_right, |d| d.rounded_tr_none().rounded_br_none())
            .when(self.square_left, |d| d.rounded_tl_none().rounded_bl_none())
            .bg(bg)
            .text_color(fg)
            .text_size(t.rem(t.ty(crate::theme::BUTTON).size))
            .font_weight(FontWeight(t.ty(crate::theme::BUTTON).weight))
            .line_height(gpui::relative(t.ty(crate::theme::BUTTON).lh))
            .whitespace_nowrap();
        el = if self.square { el.w(h) } else { el.px(t.space(size.pad_space())) };
        // Obsidian Pro: tombol utama = permukaan spekular (gradien mikro + sorot atas); outline = sorot atas tipis.
        if solid && !inert && self.on_surface.is_none() && !self.success_on {
            let (g, sh) = t.solid_surface();
            el = el.bg(g).shadow(sh);
        } else if self.on_surface.is_none() && !inert {
            match self.variant {
                // Tombol ikon/ghost yang aktif (toggle panel, tab) = pelat beveled timbul.
                ButtonVariant::Ghost if self.pressed => {
                    let (g, sh) = t.tab_plate();
                    el = el.bg(g).shadow(sh);
                }
                ButtonVariant::Ghost => {}
                // Sekunder/outline/status: sorot atas tipis khas Raycast.
                _ => el = el.shadow(t.raised_highlight()),
            }
        }

        // Ghost di-hover: muncul pelat halus dengan sorot atas.
        let ghost_plate = self.variant == ButtonVariant::Ghost && self.on_surface.is_none() && !self.pressed;
        let hover_sh = t.raised_highlight();
        if inert {
            el = if solid { el.cursor_not_allowed() } else { el.opacity(0.42).cursor_not_allowed() };
        } else {
            el = el
                .cursor_pointer()
                .hover(move |s| if solid { s.opacity(0.92) } else if ghost_plate { s.bg(hover_bg).shadow(hover_sh.clone()) } else { s.bg(hover_bg) })
                .active(move |s| if solid { s.opacity(0.9) } else { s.bg(active_bg) });
            if let Some(f) = self.on_click {
                el = el.on_click(f);
            }
        }
        if let Some(tip) = self.tooltip {
            el = el.tooltip(super::tooltip::text_tooltip(tip));
        }
        if self.loading {
            el = el.child(spinner(IconSize::Sm));
        } else if let Some(name) = self.icon_name {
            el = el.child(icon(name).size(IconSize::Md).color(fg));
        } else if let Some(name) = self.leading_icon {
            el = el.child(icon(name).size(IconSize::Sm).color(fg));
        }
        el.children(self.children).when_some(self.trailing_icon, |d, name| d.child(icon(name).size(IconSize::Sm).color(fg)))
    }
}
