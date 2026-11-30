//! Color picker standar modern: pratinjau warna + bidang saturasi/kecerahan 2D mulus (gradien GPU),
//! slider hue pelangi mulus, input HEX + salin, serta kartu format RGB/CMYK/HSV/HSL.
//! Memancarkan `ColorPicked("#rrggbb")` saat pengguna memilih/mengetik; `set_hex` menyelaraskan tanpa loop.
use super::button::{icon_button, ControlSize};
use super::surface::{surface, SurfaceKind};
use super::text_input::{InputChanged, TextInput};
use super::typo::TypeExt;
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use gpui::{
    canvas, div, linear_color_stop, linear_gradient, prelude::*, px, Bounds, ClipboardItem, Context,
    Entity, EventEmitter, FontWeight, Hsla, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, Rgba, SharedString, Window,
};
use std::time::Duration;

pub struct ColorPicked(pub String);

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    None,
    Square,
    Hue,
}

pub struct ColorPicker {
    hue: f32,
    sat: f32,
    val: f32,
    square: Option<Bounds<Pixels>>,
    bar: Option<Bounds<Pixels>>,
    drag: Drag,
    hex_input: Entity<TextInput>,
    copied: Option<&'static str>,
}
impl EventEmitter<ColorPicked> for ColorPicker {}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let c = v * s;
    let hp = (h % 360. + 360.) % 360. / 60.;
    let x = c * (1. - (hp % 2. - 1.).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.),
        1 => (x, c, 0.),
        2 => (0., c, x),
        3 => (0., x, c),
        4 => (x, 0., c),
        _ => (c, 0., x),
    };
    let m = v - c;
    (r + m, g + m, b + m)
}

pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let h = if d == 0. {
        0.
    } else if max == r {
        60. * (((g - b) / d) % 6.)
    } else if max == g {
        60. * ((b - r) / d + 2.)
    } else {
        60. * ((r - g) / d + 4.)
    };
    (if h < 0. { h + 360. } else { h }, if max == 0. { 0. } else { d / max }, max)
}

/// Konversi RGB `[0, 1]` ke persen CMYK bulat `(C, M, Y, K)`.
pub fn rgb_to_cmyk(r: f32, g: f32, b: f32) -> (u8, u8, u8, u8) {
    let (r, g, b) = (r.clamp(0., 1.), g.clamp(0., 1.), b.clamp(0., 1.));
    let k = 1. - r.max(g).max(b);
    if 1. - k <= 1e-6 {
        return (0, 0, 0, 100);
    }
    let denom = 1. - k;
    let c = ((1. - r - k) / denom * 100.).round().clamp(0., 100.) as u8;
    let m = ((1. - g - k) / denom * 100.).round().clamp(0., 100.) as u8;
    let y = ((1. - b - k) / denom * 100.).round().clamp(0., 100.) as u8;
    let k = (k * 100.).round().clamp(0., 100.) as u8;
    (c, m, y, k)
}

/// Konversi HSV ke HSL `(H°, S%, L%)`, mempertahankan `hue` ketika akromatik.
pub fn hsv_to_hsl(h: f32, s: f32, v: f32) -> (u16, u8, u8) {
    let h_norm = ((h % 360.) + 360.) % 360.;
    let (s, v) = (s.clamp(0., 1.), v.clamp(0., 1.));
    let l = v * (1. - s * 0.5);
    let sl = if l <= 1e-6 || l >= 1. - 1e-6 { 0. } else { (v - l) / l.min(1. - l) };
    (
        (h_norm.round() as u16) % 360,
        (sl * 100.).round().clamp(0., 100.) as u8,
        (l * 100.).round().clamp(0., 100.) as u8,
    )
}

fn rgba(h: f32, s: f32, v: f32) -> Rgba {
    let (r, g, b) = hsv_to_rgb(h, s, v);
    Rgba { r, g, b, a: 1. }
}

fn to_hex(h: f32, s: f32, v: f32) -> String {
    let c = rgba(h, s, v);
    let f = |x: f32| (x.clamp(0., 1.) * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}", f(c.r), f(c.g), f(c.b))
}

impl ColorPicker {
    pub fn new(hex: &str, cx: &mut Context<Self>) -> Self {
        let hex_input = cx.new(|cx| {
            let mut ti = TextInput::new(cx, "#000000");
            ti.bare = true;
            ti.size = ControlSize::Sm;
            ti
        });
        let mut me = Self { hue: 0., sat: 0., val: 1., square: None, bar: None, drag: Drag::None, hex_input, copied: None };
        cx.subscribe(&me.hex_input, |this, _, ev: &InputChanged, cx| this.on_hex_typed(&ev.0, cx)).detach();
        me.set_hex(hex, cx);
        me.sync_hex_input(cx);
        me
    }

    fn current_hex(&self) -> String {
        to_hex(self.hue, self.sat, self.val)
    }

    fn sync_hex_input(&self, cx: &mut Context<Self>) {
        let target = self.current_hex();
        if self.hex_input.read(cx).text().trim().to_ascii_lowercase() != target {
            self.hex_input.update(cx, |ti, cx| ti.set_text(target, cx));
        }
    }

    fn on_hex_typed(&mut self, raw: &str, cx: &mut Context<Self>) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        let cand = if trimmed.starts_with('#') { trimmed.to_string() } else { format!("#{trimmed}") };
        let Some(c) = crate::core::appearance::parse_color(&cand) else { return };
        let c: Rgba = c.into();
        let (h, s, v) = rgb_to_hsv(c.r, c.g, c.b);
        let new_hex = to_hex(h, s, v);
        if new_hex == self.current_hex() {
            return;
        }
        if s > 0.001 && v > 0.001 {
            self.hue = h;
        }
        self.sat = s;
        self.val = v;
        cx.emit(ColorPicked(new_hex));
        cx.notify();
    }

    /// Selaraskan dengan nilai hex (abaikan bila bukan warna valid). Tidak memancarkan peristiwa.
    pub fn set_hex(&mut self, hex: &str, cx: &mut Context<Self>) {
        let Some(c) = crate::core::appearance::parse_color(hex) else { return };
        let c: Rgba = c.into();
        let (h, s, v) = rgb_to_hsv(c.r, c.g, c.b);
        if self.current_hex() == to_hex(h, s, v) {
            self.sync_hex_input(cx);
            return;
        }
        // Abu-abu/hitam tidak punya hue bermakna: pertahankan hue yang ada.
        if s > 0.001 && v > 0.001 {
            self.hue = h;
        }
        self.sat = s;
        self.val = v;
        self.sync_hex_input(cx);
        cx.notify();
    }

    fn emit_color(&mut self, cx: &mut Context<Self>) {
        let hex = self.current_hex();
        self.sync_hex_input(cx);
        cx.emit(ColorPicked(hex));
        cx.notify();
    }

    fn copy_value(&mut self, tag: &'static str, value: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(value));
        self.copied = Some(tag);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1400)).await;
            this.update(cx, |s, cx| {
                if s.copied == Some(tag) {
                    s.copied = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn pick(&mut self, pos: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        match self.drag {
            Drag::Square => {
                let Some(b) = self.square else { return };
                self.sat = ((pos.x - b.left()) / b.size.width).clamp(0., 1.);
                self.val = 1. - ((pos.y - b.top()) / b.size.height).clamp(0., 1.);
            }
            Drag::Hue => {
                let Some(b) = self.bar else { return };
                self.hue = ((pos.x - b.left()) / b.size.width).clamp(0., 1.) * 360.;
            }
            Drag::None => return,
        }
        self.emit_color(cx);
    }
}

impl Render for ColorPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let uid = cx.entity_id().as_u64();
        let (sq_entity, bar_entity) = (cx.entity(), cx.entity());
        let (hue, sat, val) = (self.hue, self.sat, self.val);
        let inner_r = t.inner_radius(rem::RADIUS_XL, rem::SPACE[2]);
        let current_rgba = rgba(hue, sat, val);
        let current_hsla: Hsla = current_rgba.into();
        let pure_hue: Hsla = rgba(hue, 1., 1.).into();
        let hex = self.current_hex();

        let (r_f, g_f, b_f) = hsv_to_rgb(hue, sat, val);
        let (r8, g8, b8) = (
            (r_f.clamp(0., 1.) * 255.).round() as u8,
            (g_f.clamp(0., 1.) * 255.).round() as u8,
            (b_f.clamp(0., 1.) * 255.).round() as u8,
        );
        let (cm, ym, yl, kk) = rgb_to_cmyk(r_f, g_f, b_f);
        let (hsl_h, hsl_s, hsl_l) = hsv_to_hsl(hue, sat, val);
        let hsv_h = ((((hue % 360.) + 360.) % 360.).round() as u16) % 360;
        let hsv_s = (sat.clamp(0., 1.) * 100.).round() as u8;
        let hsv_v = (val.clamp(0., 1.) * 100.).round() as u8;

        let preview = div()
            .w(gpui::relative(0.30))
            .h_full()
            .flex_none()
            .bg(current_hsla)
            .border_r_1()
            .border_color(t.colors.border_soft);

        let square = div()
            .id(SharedString::from(format!("cp-{uid}-square")))
            .flex_1()
            .h_full()
            .relative()
            .cursor_crosshair()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(linear_gradient(90., linear_color_stop(gpui::white(), 0.), linear_color_stop(pure_hue, 1.))),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(linear_gradient(180., linear_color_stop(gpui::transparent_black(), 0.), linear_color_stop(gpui::black(), 1.))),
            )
            .child(
                canvas(
                    move |b, _, cx| sq_entity.update(cx, |s, _| s.square = Some(b)),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .absolute()
                    .left(gpui::relative(sat))
                    .top(gpui::relative(1. - val))
                    .ml(px(-8.))
                    .mt(px(-8.))
                    .size(px(16.))
                    .rounded_full()
                    .border_2()
                    .border_color(gpui::white())
                    .bg(current_hsla)
                    .shadow(t.shadow_2()),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    s.drag = Drag::Square;
                    s.pick(e.position, cx);
                }),
            );

        let top_area = div()
            .flex()
            .w_full()
            .h(t.rem(10.5))
            .rounded(inner_r)
            .border_1()
            .border_color(t.colors.border_soft)
            .overflow_hidden()
            .child(preview)
            .child(square);

        const RAINBOW: [u32; 7] = [0xff0000, 0xffff00, 0x00ff00, 0x00ffff, 0x0000ff, 0xff00ff, 0xff0000];
        let mut track = div().flex().w_full().h(px(10.)).rounded_full().overflow_hidden();
        for seg in 0..6 {
            let c0: Hsla = gpui::rgb(RAINBOW[seg]).into();
            let c1: Hsla = gpui::rgb(RAINBOW[seg + 1]).into();
            track = track.child(
                div()
                    .flex_1()
                    .h_full()
                    .when(seg == 0, |d| d.rounded_l_full())
                    .when(seg == 5, |d| d.rounded_r_full())
                    .bg(linear_gradient(90., linear_color_stop(c0, 0.), linear_color_stop(c1, 1.))),
            );
        }

        let bar = div()
            .id(SharedString::from(format!("cp-{uid}-hue")))
            .w_full()
            .h(t.rem(1.25))
            .px(px(9.))
            .flex()
            .items_center()
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h_full()
                    .flex()
                    .items_center()
                    .child(track)
                    .child(
                        canvas(
                            move |b, _, cx| bar_entity.update(cx, |s, _| s.bar = Some(b)),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(gpui::relative(hue / 360.))
                            .top(gpui::relative(0.5))
                            .ml(px(-9.))
                            .mt(px(-9.))
                            .size(px(18.))
                            .rounded_full()
                            .border_2()
                            .border_color(gpui::white())
                            .bg(pure_hue)
                            .shadow(t.shadow_2()),
                    ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    s.drag = Drag::Hue;
                    s.pick(e.position, cx);
                }),
            );

        let hex_copied = self.copied == Some("hex");
        let hex_to_copy = hex.clone();
        let hex_box = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(3))
            .py(t.space(1))
            .rounded(inner_r)
            .border_1()
            .border_color(t.colors.border_soft)
            .bg(t.colors.bg)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().small(&t).text_color(t.colors.fg_subtle).font_weight(FontWeight::MEDIUM).child("HEX"))
                    .child(self.hex_input.clone()),
            )
            .child(
                icon_button(
                    SharedString::from(format!("cp-{uid}-copy-hex")),
                    if hex_copied { "check" } else { "copy" },
                    i.t(if hex_copied { "ui.copied" } else { "ui.copy" }),
                )
                .size(ControlSize::Sm)
                .on_click(cx.listener(move |s, _, _, cx| s.copy_value("hex", hex_to_copy.clone(), cx))),
            );

        let formats = [
            ("rgb", "RGB", format!("{r8}, {g8}, {b8}"), format!("rgb({r8}, {g8}, {b8})")),
            ("cmyk", "CMYK", format!("{cm}%, {ym}%, {yl}%, {kk}%"), format!("cmyk({cm}%, {ym}%, {yl}%, {kk}%)")),
            ("hsv", "HSV", format!("{hsv_h}°, {hsv_s}%, {hsv_v}%"), format!("hsv({hsv_h}°, {hsv_s}%, {hsv_v}%)")),
            ("hsl", "HSL", format!("{hsl_h}°, {hsl_s}%, {hsl_l}%"), format!("hsl({hsl_h}°, {hsl_s}%, {hsl_l}%)")),
        ];
        let mut fmt_row = div().flex().flex_wrap().gap(t.space(2));
        for (tag, title, display, clip) in formats {
            let is_copied = self.copied == Some(tag);
            fmt_row = fmt_row.child(
                div()
                    .id(SharedString::from(format!("cp-{uid}-fmt-{tag}")))
                    .flex_1()
                    .min_w(t.rem(6.5))
                    .px(t.space(2))
                    .py(t.space(1))
                    .rounded(inner_r)
                    .border_1()
                    .border_color(if is_copied { t.colors.success } else { t.colors.border_soft })
                    .bg(t.colors.bg)
                    .cursor_pointer()
                    .hover(|s| s.border_color(t.colors.border).bg(t.colors.hover))
                    .on_click(cx.listener(move |s, _, _, cx| s.copy_value(tag, clip.clone(), cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(t.space(1))
                            .child(div().small(&t).text_color(t.colors.fg_subtle).font_weight(FontWeight::MEDIUM).child(title))
                            .when(is_copied, |d| d.child(div().small(&t).text_color(t.colors.success).child(i.t("ui.copied")))),
                    )
                    .child(div().small(&t).code(&t).truncate().text_color(t.colors.fg).child(display)),
            );
        }

        surface(&t, SurfaceKind::Chrome)
            .w_full()
            .p(t.space(2))
            .rounded(t.rem(rem::RADIUS_XL))
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(top_area)
            .child(bar)
            .child(hex_box)
            .child(fmt_row)
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                if s.drag != Drag::None && e.dragging() {
                    s.pick(e.position, cx);
                } else {
                    s.drag = Drag::None;
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|s, _, _, _| s.drag = Drag::None))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|s, _, _, _| s.drag = Drag::None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn konversi_hsv_rgb_dan_cmyk() {
        assert_eq!(hsv_to_rgb(0., 0., 1.), (1., 1., 1.));
        assert_eq!(hsv_to_rgb(120., 1., 1.), (0., 1., 0.));
        assert_eq!(rgb_to_cmyk(1., 1., 1.), (0, 0, 0, 0));
        assert_eq!(rgb_to_cmyk(0., 0., 0.), (0, 0, 0, 100));
        assert_eq!(rgb_to_cmyk(1., 0., 0.), (0, 100, 100, 0));
    }

    #[test]
    fn konversi_hsv_ke_hsl_mempertahankan_hue_putih() {
        assert_eq!(hsv_to_hsl(136., 0., 1.), (136, 0, 100));
        assert_eq!(hsv_to_hsl(0., 0., 0.), (0, 0, 0));
        assert_eq!(hsv_to_hsl(120., 1., 1.), (120, 100, 50));
        let (h, s, v) = rgb_to_hsv(1., 0., 0.);
        assert!((h - 0.).abs() < 1e-3 && (s - 1.).abs() < 1e-3 && (v - 1.).abs() < 1e-3);
    }
}
