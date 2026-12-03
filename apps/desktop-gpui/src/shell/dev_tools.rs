//! Dev Tools (Ctrl+Shift+D): jendela diagnostik yang bisa dibuka dari mana saja, termasuk onboarding — log aplikasi
//! (galat dulu), log stdout/stderr engine, dan ringkasan diagnostik yang bisa disalin/dikirim saat menolong pengguna.
//! Lahir dari kasus engine gagal start di laptop baru: galat hanya tampil sepotong dan tidak ada cara melihat log.

use crate::core::activity::{self, Activity};
use crate::core::services::EngineStatus;
use crate::i18n::I18n;
use crate::theme::Theme;
use crate::ui::{button, dialog, icon, tabs, ButtonVariant, ControlSize, IconSize, TabItem, TypeExt, ToastInput, Toasts};
use gpui::{div, prelude::*, ClipboardItem, Context, EventEmitter, IntoElement, SharedString, Window};
use std::path::Path;

pub enum DevToolsEvent {
    Close,
}

pub struct DevTools {
    tab: SharedString,
    errors_only: bool,
}

impl EventEmitter<DevToolsEvent> for DevTools {}

impl DevTools {
    pub fn new(cx: &mut Context<Self>) -> Self {
        if let Some(act) = Activity::global(cx) {
            cx.observe(&act, |_, _, cx| cx.notify()).detach();
        }
        cx.observe(&EngineStatus::global(cx), |_, _, cx| cx.notify()).detach();
        // Log engine tidak punya notifikasi; segarkan berkala selama jendela terbuka.
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_secs(1)).await;
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                break;
            }
        })
        .detach();
        Self { tab: "app".into(), errors_only: false }
    }
}

fn exists(p: &Path) -> &'static str {
    if p.exists() { "ada" } else { "TIDAK ADA" }
}

/// Laporan teks lengkap untuk disalin (tanpa rahasia: kata sandi engine tidak disertakan).
pub fn report(cx: &gpui::App) -> String {
    let st = EngineStatus::global(cx);
    let st = st.read(cx);
    let snap = st.manager.snapshot();
    let mut out = String::new();
    out.push_str(&format!("Zandor {} ({})\n", env!("ZANDOR_VERSION"), if cfg!(debug_assertions) { env!("ZANDOR_DEV_BUILD") } else { "rilis" }));
    out.push_str(&format!("OS: {} {}\n", std::env::consts::OS, std::env::consts::ARCH));
    out.push_str(&format!("Folder data: {}\n", crate::core::services::app_data_dir().display()));
    out.push_str(&format!("Berkas log: {}\n", activity::log_file().display()));
    out.push_str(&format!("\n[Engine]\nstatus: {}\nversi: {}\nrestart: {}\nstartup: {} ms\n", snap.status, snap.version, snap.restarts, snap.startup_ms));
    if let Some(e) = &snap.error {
        out.push_str(&format!("galat: {e}\n"));
    }
    if let Some(p) = st.manager.paths() {
        let deps = p.engine_root.join("config").join("opencode").join("node_modules");
        let seed = p.plugin.parent().map(|d| d.join("engine-deps").join("node_modules"));
        out.push_str(&format!("binary: {} ({})\n", p.sidecar.display(), exists(&p.sidecar)));
        out.push_str(&format!("plugin: {} ({})\n", p.plugin.display(), exists(&p.plugin)));
        out.push_str(&format!("dependensi engine: {}\n", exists(&deps)));
        out.push_str(&format!("dependensi bawaan installer: {}\n", seed.as_deref().map(exists).unwrap_or("-")));
        out.push_str(&format!("penanda guard: {}\n", exists(&p.marker)));
        if let Some(home) = std::env::var_os("USERPROFILE") {
            out.push_str(&format!("~/.opencode: {}\n", exists(&Path::new(&home).join(".opencode"))));
        }
        // Log internal opencode (bootstrap instance) — kunci diagnosis saat engine "listening" tapi menggantung.
        let dir = p.engine_root.join("data").join("opencode").join("log");
        let newest = std::fs::read_dir(&dir).ok().and_then(|r| r.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "log")).max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok()));
        if let Some(f) = newest {
            let text = std::fs::read_to_string(f.path()).unwrap_or_default();
            let lines: Vec<&str> = text.lines().collect();
            out.push_str(&format!("\n[Log opencode — {}]\n", f.path().display()));
            for l in &lines[lines.len().saturating_sub(60)..] {
                out.push_str(&l.chars().take(300).collect::<String>());
                out.push('\n');
            }
        }
    }
    let logs = st.manager.engine_logs();
    out.push_str(&format!("\n[Log engine — {} baris terakhir]\n", logs.len().min(80)));
    for l in logs.iter().rev().take(80).rev() {
        out.push_str(l);
        out.push('\n');
    }
    if let Some(act) = Activity::global(cx) {
        let a = act.read(cx);
        let probs: Vec<_> = a.entries.iter().filter(|e| e.level != "info").collect();
        out.push_str(&format!("\n[Galat/peringatan aplikasi — {} terakhir]\n", probs.len().min(50)));
        for e in probs.iter().rev().take(50).rev() {
            out.push_str(&format!("{} {} {} {}\n", crate::core::automation::fmt_time(e.at), e.level, e.source, e.message));
        }
    }
    out
}

fn mono_line(t: &Theme, text: String, color: gpui::Hsla) -> gpui::Div {
    div().small(&t).font_family(t.font_code.clone()).text_color(color).child(text)
}

impl Render for DevTools {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let me = cx.entity();
        let items = vec![
            TabItem { value: "app".into(), label: i.t("devtools.tab.app").into(), icon: Some("list"), disabled: false },
            TabItem { value: "engine".into(), label: i.t("devtools.tab.engine").into(), icon: Some("server"), disabled: false },
            TabItem { value: "diag".into(), label: i.t("devtools.tab.diag").into(), icon: Some("wrench"), disabled: false },
        ];
        let me2 = me.clone();
        let bar = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .child(tabs("devtools-tabs", items, self.tab.clone()).compact(true).on_change(move |v, _, cx| {
                me2.update(cx, |s, cx| {
                    s.tab = v;
                    cx.notify();
                })
            }))
            .child(div().flex_1())
            .when(self.tab == "app", |d| {
                let on = self.errors_only;
                d.child(
                    button("devtools-errors")
                        .size(ControlSize::Sm)
                        .variant(if on { ButtonVariant::Outline } else { ButtonVariant::Ghost })
                        .child(icon("triangle_alert").size(IconSize::Sm))
                        .label(i.t("devtools.errorsOnly"))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.errors_only = !s.errors_only;
                            cx.notify();
                        })),
                )
            });

        let mut lines = div().flex().flex_col().gap(t.space(1) * 0.5);
        match self.tab.as_ref() {
            "engine" => {
                let logs = EngineStatus::global(cx).read(cx).manager.engine_logs();
                if logs.is_empty() {
                    lines = lines.child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("devtools.engine.empty")));
                }
                for l in logs.iter().rev().take(300) {
                    let color = if l.contains("[stderr]") || l.to_lowercase().contains("error") { t.colors.danger } else { t.colors.fg };
                    lines = lines.child(mono_line(&t, l.clone(), color));
                }
            }
            "diag" => {
                for l in report(cx).lines().take_while(|l| !l.starts_with("[Log engine")) {
                    lines = lines.child(mono_line(&t, l.to_string(), t.colors.fg));
                }
            }
            _ => {
                let entries: Vec<_> = Activity::global(cx).map(|a| a.read(cx).entries.iter().cloned().collect()).unwrap_or_default();
                let shown: Vec<_> = entries.into_iter().rev().filter(|e| !self.errors_only || e.level != "info").take(300).collect();
                if shown.is_empty() {
                    lines = lines.child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("act.empty")));
                }
                for e in shown {
                    let color = match e.level {
                        "error" => t.colors.danger,
                        "warn" => t.colors.warning,
                        _ => t.colors.fg,
                    };
                    lines = lines.child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(t.space(2))
                            .child(mono_line(&t, crate::core::automation::fmt_time(e.at), t.colors.fg_subtle).flex_none())
                            .child(div().flex_none().small(&t).text_color(t.colors.fg_muted).child(e.source))
                            .child(mono_line(&t, e.message, color).flex_1().min_w_0()),
                    );
                }
            }
        }

        let footer = div()
            .flex()
            .w_full()
            .items_center()
            .gap(t.space(2))
            .child(div().flex_1().small(&t).text_color(t.colors.fg_subtle).child(i.t("devtools.hint")))
            .child(button("devtools-folder").variant(ButtonVariant::Ghost).child(icon("folder_open").size(IconSize::Sm)).label(i.t("devtools.openFolder")).on_click(|_, _, cx| {
                let dir = activity::log_dir();
                let _ = std::fs::create_dir_all(&dir);
                cx.open_with_system(&dir);
            }))
            .child(button("devtools-copy").child(icon("copy").size(IconSize::Sm)).label(i.t("devtools.copy")).on_click(|_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(report(cx)));
                let title = cx.global::<I18n>().t("devtools.copied");
                Toasts::show(ToastInput { timeout_ms: Some(2500), ..ToastInput::new(title) }, cx);
            }))
            .child(button("devtools-close").variant(ButtonVariant::Solid).label(i.t("ui.close")).on_click(cx.listener(|_, _, _, cx| cx.emit(DevToolsEvent::Close))));

        dialog(i.t("devtools.title"))
            .description(i.t("devtools.desc"))
            .width_rem(crate::theme::rem::SPACE[7] * 18.)
            .on_dismiss(cx.listener(|_, _, _, cx| cx.emit(DevToolsEvent::Close)))
            .child(bar)
            .child(div().id("devtools-body").h(t.rem(26.)).overflow_y_scroll().p(t.space(2)).rounded(t.rem(crate::theme::rem::RADIUS_MD)).bg(t.colors.surface).child(lines))
            .footer(footer)
    }
}
