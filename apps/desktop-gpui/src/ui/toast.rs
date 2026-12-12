//! Toast — port molecules/Toast.tsx + .z-toast (kanan-bawah, monokrom, warna status hanya di ikon).
//! Tanpa bayangan; ikon di lingkaran bertinta (alpha 16% warna status) — varian 8 di Labs → Notifikasi.
use super::icon::{icon, IconSize};
use crate::theme::{rem, Theme, H4, LABEL, SMALL};
use gpui::{
    div, prelude::*, App, Context, Entity, FontWeight, Global, IntoElement, SharedString, Window,
};
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastTone {
    #[default]
    Neutral,
    /// Informasi netral dari sistem (mis. konteks dipadatkan otomatis); tampil sama dengan `Neutral` (monokrom).
    Info,
    Success,
    Danger,
    Warning,
}

#[derive(Clone)]
pub struct ToastAction {
    pub label: SharedString,
    pub on_click: Rc<dyn Fn(&mut Window, &mut App)>,
}

#[derive(Clone)]
pub struct ToastInput {
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub tone: ToastTone,
    pub timeout_ms: Option<u64>,
    pub action: Option<ToastAction>,
}
impl ToastInput {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), description: None, tone: ToastTone::Neutral, timeout_ms: None, action: None }
    }
}

struct Item {
    id: u64,
    input: ToastInput,
}

pub struct Toasts {
    next: u64,
    items: Vec<Item>,
    /// Kartu menetap di dasar tumpukan (mis. pemberitahuan versi baru); toast muncul di atasnya.
    footer: Option<gpui::AnyView>,
}

struct ToastsHandle(Entity<Toasts>);
impl Global for ToastsHandle {}

/// Jarak (px logis, bit f32) dari tepi kanan jendela yang tertutup jendela native (webview Browser). Webview selalu
/// digambar di atas UI GPUI ("airspace"), jadi tumpukan toast digeser ke kiri tepinya. 0 = tidak ada.
static AVOID_RIGHT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Dipanggil panel Browser tiap paint (`None` saat webview tidak tampil). Bila berubah dan ada toast, tumpukan
/// digambar ulang di posisi baru.
pub fn set_avoid_right(px: Option<f32>, cx: &mut App) {
    let v = px.filter(|p| *p > 0.).unwrap_or(0.).round();
    let old = AVOID_RIGHT.swap(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
    if old != v.to_bits() {
        if let Some(h) = cx.try_global::<ToastsHandle>() {
            let e = h.0.clone();
            if !e.read(cx).items.is_empty() {
                cx.notify(e.entity_id());
            }
        }
    }
}

/// Seperti [`set_avoid_right`] tanpa menggambar ulang (dipakai saat menyembunyikan webview tanpa konteks App).
pub fn clear_avoid_right() {
    AVOID_RIGHT.store(0f32.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// Offset kanan tambahan untuk tumpukan selebar `stack_w` di jendela selebar `win_w`: 0 bila ruang di kiri area
/// yang dihindari tidak cukup (lebih baik tertutup sebagian daripada keluar layar).
fn avoid_offset(avoid: f32, stack_w: f32, margin: f32, win_w: f32) -> f32 {
    if avoid <= 0. || avoid + stack_w + 2. * margin > win_w {
        0.
    } else {
        avoid
    }
}

/// Bawaan base-ui: 5 detik.
const DEFAULT_TIMEOUT_MS: u64 = 5000;

impl Toasts {
    pub fn init(cx: &mut App) -> Entity<Toasts> {
        let e = cx.new(|_| Toasts { next: 0, items: vec![], footer: None });
        cx.set_global(ToastsHandle(e.clone()));
        e
    }
    /// Tampilkan toast; kembalikan id-nya.
    pub fn show(input: ToastInput, cx: &mut App) -> u64 {
        if matches!(input.tone, ToastTone::Danger | ToastTone::Warning) {
            let lvl = if matches!(input.tone, ToastTone::Danger) { "error" } else { "warn" };
            crate::core::activity::log(cx, "app", lvl, input.title.to_string());
        }
        let e = cx.global::<ToastsHandle>().0.clone();
        e.update(cx, |this, cx| {
            let id = this.next;
            this.next += 1;
            let timeout = input.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS);
            this.items.push(Item { id, input });
            cx.notify();
            if timeout > 0 {
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(Duration::from_millis(timeout)).await;
                    this.update(cx, |t, cx| t.close(id, cx)).ok();
                })
                .detach();
            }
            id
        })
    }
    pub fn set_footer(&mut self, view: gpui::AnyView, cx: &mut Context<Self>) {
        self.footer = Some(view);
        cx.notify();
    }
    pub fn close(&mut self, id: u64, cx: &mut Context<Self>) {
        self.items.retain(|i| i.id != id);
        cx.notify();
    }
}

impl Render for Toasts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let c = t.colors.clone();
        let rs = f32::from(window.rem_size());
        let avoid = f32::from_bits(AVOID_RIGHT.load(std::sync::atomic::Ordering::Relaxed));
        let margin = f32::from(t.space(4));
        let shift = avoid_offset(avoid, rem::SPACE[7] * 7. * rs, margin, f32::from(window.viewport_size().width));
        let mut vp = div()
            .absolute()
            .right(t.space(4) + gpui::px(shift))
            .bottom(t.space(4))
            .flex()
            .flex_col()
            .gap(t.space(2))
            .w(t.rem(rem::SPACE[7] * 7.));
        for item in &self.items {
            let id = item.id;
            let inp = &item.input;
            let (glyph, tone_fg) = match inp.tone {
                ToastTone::Neutral | ToastTone::Info => ("info", c.fg_muted),
                ToastTone::Success => ("badge_check", c.success),
                ToastTone::Danger => ("octagon_x", c.danger),
                ToastTone::Warning => ("triangle_alert", c.warning),
            };
            let mut content = div()
                .flex()
                .flex_1()
                .flex_col()
                .items_start()
                .gap(t.space(1))
                .min_w_0()
                .child(
                    div()
                        .text_size(t.rem(t.ty(crate::theme::LABEL).size))
                        .font_weight(FontWeight(t.ty(crate::theme::H4).weight))
                        .line_height(gpui::relative(t.ty(crate::theme::LABEL).lh))
                        .child(inp.title.clone()),
                );
            if let Some(d) = &inp.description {
                content = content.child(
                    div()
                        .text_size(t.rem(t.ty(crate::theme::SMALL).size))
                        .line_height(gpui::relative(t.ty(crate::theme::SMALL).lh))
                        .text_color(c.fg_muted)
                        .child(d.clone()),
                );
            }
            if let Some(a) = inp.action.clone() {
                let (hover, active) = (c.hover, c.active);
                content = content.child(
                    div()
                        .id(("toast-action", id))
                        .mt(t.space(1))
                        .h(t.rem(rem::CONTROL_SM))
                        .px(t.space(3))
                        .flex()
                        .items_center()
                        .rounded(t.inner_radius(rem::RADIUS_LG, rem::SPACE[2]))
                        .bg(hover)
                        .text_size(t.rem(t.ty(crate::theme::SMALL).size))
                        .font_weight(FontWeight(t.ty(crate::theme::LABEL).weight))
                        .cursor_pointer()
                        .hover(move |s| s.bg(active))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            (a.on_click)(w, cx);
                            this.close(id, cx);
                        }))
                        .child(a.label),
                );
            }
            let (subtle, fg, hover) = (c.fg_subtle, c.fg, c.hover);
            // Hanya judul (satu baris): ikon, teks, dan tombol tutup dipusatkan vertikal.
            // Bila ada deskripsi/aksi, rata atas agar ikon sejajar dengan judul.
            let single = inp.description.is_none() && inp.action.is_none();
            let row = div().id(("toast", id)).occlude().flex();
            let row = if single { row.items_center() } else { row.items_start() };
            vp = vp.child(
                row
                    .gap(t.space(3))
                    .pt(t.space(3))
                    .pb(t.space(3))
                    .pr(t.space(3))
                    .pl(t.space(4))
                    .border_1()
                    .border_color(c.border_soft)
                    .rounded(t.rem(rem::RADIUS_LG))
                    // Linear netral: latar/border/teks netral; status hanya lewat pendaran pojok kiri atas + warna ikon.
                    .bg(t.semantic_glow(c.composer, tone_fg, if matches!(inp.tone, ToastTone::Neutral) { 0.06 } else { 0.16 }))
                    .shadow(t.shadow_2())
                    .text_color(c.fg)
                    .child(div().size(t.rem(2.)).flex_none().flex().items_center().justify_center().child(icon(glyph).color(tone_fg)))
                    .child(content)
                    .child(
                        div()
                            .id(("toast-close", id))
                            .flex_none()
                            .p(t.space(1))
                            .rounded(t.inner_radius(rem::RADIUS_LG, rem::SPACE[2]))
                            .text_color(subtle)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover).text_color(fg))
                            .on_click(cx.listener(move |this, _, _, cx| this.close(id, cx)))
                            .child(icon("close").size(IconSize::Sm).color(subtle)),
                    ),
            );
        }
        vp.children(self.footer.clone())
    }
}

#[cfg(test)]
mod avoid_tests {
    use super::avoid_offset;

    #[test]
    fn toast_bergeser_ke_kiri_webview_bila_muat() {
        // jendela 1900, webview 750 dari kanan, tumpukan 336 + margin 16: muat → geser
        assert_eq!(avoid_offset(750., 336., 16., 1900.), 750.);
        // tidak ada webview
        assert_eq!(avoid_offset(0., 336., 16., 1900.), 0.);
        // jendela sempit: tidak muat di kiri webview → tetap di pojok (jangan keluar layar)
        assert_eq!(avoid_offset(750., 336., 16., 1000.), 0.);
    }
}
