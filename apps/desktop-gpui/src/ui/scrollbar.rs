//! Scrollbar vertikal tipis untuk wadah `overflow_y_scroll().track_scroll(handle)`. GPUI tidak menggambar scrollbar
//! sendiri, jadi lapisan ini dilukis di atas wadah (posisi `absolute`, kanan) dan membaca `ScrollHandle` saat paint —
//! posisi thumb selalu mengikuti gulir tanpa perlu `notify`. Thumb bisa diseret; klik di trek melompat ke posisi itu.
//! Pakai: bungkus wadah gulir dalam `div().relative()` lalu tambahkan `.child(vscrollbar(&handle, &drag))`.
use crate::theme::Theme;
use gpui::{point, prelude::FluentBuilder, px, Bounds, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, ScrollHandle, Styled};
use std::cell::Cell;
use std::rc::Rc;

/// Status seret (posisi kursor awal, offset awal). Simpan satu per wadah di struct pemilik.
pub type ScrollDrag = Rc<Cell<Option<(Pixels, Pixels)>>>;

const WIDTH: f32 = 10.;
const THUMB: f32 = 4.;
const THUMB_HOVER: f32 = 6.;
const MIN_THUMB: f32 = 24.;

pub fn vscrollbar(handle: &ScrollHandle, drag: &ScrollDrag) -> impl IntoElement {
    let (handle, drag) = (handle.clone(), drag.clone());
    gpui::canvas(
        |_, _, _| (),
        move |track: Bounds<Pixels>, _, window, cx| {
            let max = handle.max_offset().y;
            if max <= px(0.5) || track.size.height <= px(MIN_THUMB) {
                return;
            }
            let view_h = track.size.height;
            let off = (-handle.offset().y).clamp(px(0.), max);
            let thumb_h = (view_h * (view_h / (view_h + max))).max(px(MIN_THUMB));
            let travel = view_h - thumb_h;
            let thumb_y = track.origin.y + travel * (off / max);
            let mouse = window.mouse_position();
            let active = drag.get().is_some();
            let hover = active || track.contains(&mouse);
            let w = px(if hover { THUMB_HOVER } else { THUMB });
            let colors = &cx.global::<Theme>().colors;
            let thumb = Bounds { origin: point(track.right() - w - px(2.), thumb_y), size: gpui::size(w, thumb_h) };
            window.paint_quad(gpui::fill(thumb, if hover { colors.scrollbar_hover } else { colors.scrollbar }).corner_radii(w / 2.));

            let (h1, d1) = (handle.clone(), drag.clone());
            window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                if !phase.bubble() || ev.button != MouseButton::Left || !track.contains(&ev.position) {
                    return;
                }
                let cur = -h1.offset().y;
                let on_thumb = ev.position.y >= thumb_y && ev.position.y <= thumb_y + thumb_h;
                let start = if on_thumb {
                    cur
                } else {
                    // lompat: pusatkan thumb di titik klik
                    let to = ((ev.position.y - track.origin.y - thumb_h / 2.) / travel.max(px(1.))).clamp(0., 1.);
                    let o = max * to;
                    h1.set_offset(point(h1.offset().x, -o));
                    o
                };
                d1.set(Some((ev.position.y, start)));
                cx.stop_propagation();
                window.refresh();
            });
            let (h2, d2) = (handle.clone(), drag.clone());
            window.on_mouse_event(move |ev: &MouseMoveEvent, _, window, _| {
                let Some((y0, o0)) = d2.get() else {
                    if track.contains(&ev.position) || track.contains(&(ev.position - point(px(WIDTH), px(0.)))) {
                        window.refresh();
                    }
                    return;
                };
                if ev.pressed_button != Some(MouseButton::Left) {
                    d2.set(None);
                    window.refresh();
                    return;
                }
                let o = (o0 + (ev.position.y - y0) * (max / travel.max(px(1.)))).clamp(px(0.), max);
                h2.set_offset(point(h2.offset().x, -o));
                window.refresh();
            });
            let d3 = drag.clone();
            window.on_mouse_event(move |_: &MouseUpEvent, _, window, _| {
                if d3.take().is_some() {
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .top_0()
    .right_0()
    .h_full()
    .w(px(WIDTH))
}

/// Daftar tervirtualisasi (`uniform_list`, hanya baris terlihat yang dirender) dengan tinggi maksimum `visible` baris
/// dan scrollbar tipis. `row` = tinggi satu baris termasuk jarak antarbaris (baris wajib setinggi itu).
pub fn capped_list<R: IntoElement + 'static>(
    id: impl Into<gpui::ElementId>,
    count: usize,
    row: Pixels,
    visible: usize,
    handle: &gpui::UniformListScrollHandle,
    drag: &ScrollDrag,
    render: impl 'static + Fn(std::ops::Range<usize>, &mut gpui::Window, &mut gpui::App) -> Vec<R>,
) -> impl IntoElement {
    use gpui::{InteractiveElement, ParentElement};
    let base = handle.0.borrow().base_handle.clone();
    let scroll = count > visible;
    gpui::div()
        .relative()
        .w_full()
        .h(row * count.min(visible) as f32)
        .child(gpui::uniform_list(id, count, render).track_scroll(handle).size_full().when(scroll, |l| l.pr(px(WIDTH + 2.))))
        // gulir di dalam daftar tidak ikut menggulir halaman (event roda berhenti di sini)
        .when(scroll, |d| d.on_scroll_wheel(|_, _, cx| cx.stop_propagation()).child(vscrollbar(&base, drag)))
}
