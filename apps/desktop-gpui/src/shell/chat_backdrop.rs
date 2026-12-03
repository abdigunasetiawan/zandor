//! Lapisan dekorasi latar panel chat (pengaturan `chatBackdrop` + `chatBackdropFps`).
//! Entity terpisah agar hanya lapisan ini yang di-notify tiap frame. Animasi dibatasi fps pengaturan, berhenti saat
//! jendela tidak aktif, dan tidak berjalan sama sekali untuk adegan diam atau mode Hemat (0 fps).
use crate::core::settings::SettingsStore;
use crate::theme::Theme;
use crate::ui::backdrop::{self, Scene};
use gpui::{canvas, div, prelude::*, Context, Window};
use std::time::{Duration, Instant};

pub struct ChatBackdrop {
    /// Jam animasi: hanya maju saat jendela aktif, jadi adegan membeku saat dijeda.
    clock: f32,
    last: Instant,
    pending: bool,
}

impl ChatBackdrop {
    pub fn new(cx: &mut Context<Self>) -> Self {
        cx.observe(&SettingsStore::global(cx), |_, _, cx| cx.notify()).detach();
        Self { clock: 0., last: Instant::now(), pending: false }
    }

    fn scene(cx: &gpui::App) -> (Option<Scene>, u32) {
        use chrono::{Datelike, Timelike};
        let st = SettingsStore::global(cx).read(cx);
        let now = chrono::Local::now();
        (backdrop::resolve(&st.str("chatBackdrop"), now.month(), now.day(), now.hour()), st.num("chatBackdropFps").max(0.) as u32)
    }
}

impl Render for ChatBackdrop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (scene, fps) = Self::scene(cx);
        let Some(scene) = scene else { return div().into_any_element() };
        let dark = cx.global::<Theme>().dark;
        let animate = scene.animated() && fps > 0;
        // Mode Hemat: bingkai diam pada detik tetap agar adegan tetap terlihat utuh.
        let now = Instant::now();
        if window.is_window_active() {
            self.clock += (now - self.last).as_secs_f32().min(0.25);
        }
        self.last = now;
        let secs = if animate { self.clock + 3.0 } else { 3.0 };
        if animate && !self.pending {
            self.pending = true;
            // Jendela tidak aktif: animasi dijeda, cukup cek ulang tiap detik (frame yang sama, biaya minimal).
            let frame = if window.is_window_active() { Duration::from_micros(1_000_000 / fps.clamp(1, 120) as u64) } else { Duration::from_secs(1) };
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(frame).await;
                this.update(cx, |s, cx| {
                    s.pending = false;
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(canvas(|_, _, _| (), move |b, _, w, _| backdrop::paint(scene, b, dark, secs, w)).size_full())
            .into_any_element()
    }
}
