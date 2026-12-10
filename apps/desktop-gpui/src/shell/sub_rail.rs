//! Daftar langganan di bagian bawah rel kanan (Panel 5): satu tombol per agent ACP yang terhubung (Claude, Codex,
//! Antigravity, …) berisi logo model dikelilingi **dua cincin sisa limit** — dalam = jendela 5 jam, luar = mingguan.
//! Hover menampilkan popup rincian (paket, akun aktif, tiap jendela + waktu reset); klik membuka Pemakaian › Batas.
use super::state::AppState;
use super::usage_page::{open_limits, provider_name};
use super::widgets::model_logo_sized;
use crate::core::quota::{format_ago, format_reset, now_ms, quota_level, ring_windows, QuotaStatus, QuotaStore, QuotaWindow};
use crate::i18n::{I18n, Locale};
use crate::theme::{rem, Theme, H4, SMALL};
use crate::ui::TypeExt;
use gpui::{div, prelude::*, AnyElement, AnyView, App, Context, Entity, Hsla, IntoElement, Window};

/// Agent ACP yang terpasang/terdeteksi: `(provider_id, agent_id)`. Memeriksa CLI di disk, jadi pemanggil menyimpannya
/// dalam cache, bukan memanggilnya tiap frame.
pub fn detect() -> Vec<(String, String)> {
    let host = crate::core::acp::host();
    crate::core::acp::agents::AGENTS
        .iter()
        .filter(|def| host.status(def.id).is_some_and(|st| st.enabled || st.cli.is_some() || st.launch.is_ok()))
        .map(|def| (def.provider_id.to_string(), def.id.to_string()))
        .collect()
}

/// Warna lembut per cincin: dalam (5 jam) biru, luar (mingguan) hijau; menipis/habis tetap kuning/merah (juga lembut).
/// Ukuran logo di dalam cincin (rem): pada tombol 2rem, cincin dalam bertepi ±0,5rem dari pusat, jadi persegi 0,75rem
/// (setengah diagonal ±0,53rem) hanya bersinggungan dengan garis cincin yang digambar di atasnya.
const LOGO_IN_RING: f32 = 0.75;

fn ring_color(t: &Theme, pct: Option<f64>, outer: bool) -> Hsla {
    match quota_level(pct) {
        "high" => t.colors.danger.opacity(0.7),
        "warn" => t.colors.warning.opacity(0.7),
        _ if outer => t.colors.success.opacity(0.55),
        _ => t.colors.focus.opacity(0.6),
    }
}

fn level_color(t: &Theme, pct: Option<f64>) -> Hsla {
    match quota_level(pct) {
        "high" => t.colors.danger,
        "warn" => t.colors.warning,
        _ => t.colors.accent,
    }
}

/// Dua cincin konsentris: `inner` (5 jam) dan `outer` (mingguan), nilai = sisa persen. `None` = garis putus-putus
/// (data tidak tersedia), jujur alih-alih cincin penuh palsu.
fn double_ring(t: &Theme, inner: Option<f64>, outer: Option<f64>, size: gpui::Pixels) -> AnyElement {
    let track = t.colors.border.opacity(0.7);
    let ci = ring_color(t, inner, false);
    let co = ring_color(t, outer, true);
    gpui::canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let s = f32::from(b.size.width).min(f32::from(b.size.height));
            let scale = s / 32.;
            let stroke = 2. * scale;
            let c = gpui::point(b.origin.x + gpui::px(s / 2.), b.origin.y + gpui::px(s / 2.));
            let arc = |r: f32, to: f32, dashed: bool| {
                let mut pb = gpui::PathBuilder::stroke(gpui::px(stroke));
                if dashed {
                    pb = pb.dash_array(&[gpui::px(2. * scale), gpui::px(2. * scale)]);
                }
                let steps = 72;
                for k in 0..=steps {
                    let a = (to * k as f32 / steps as f32 - 0.25) * std::f32::consts::TAU;
                    let p = gpui::point(c.x + gpui::px(r * a.cos()), c.y + gpui::px(r * a.sin()));
                    if k == 0 { pb.move_to(p) } else { pb.line_to(p) }
                }
                pb.build()
            };
            let ro = s / 2. - stroke;
            let ri = ro - 5. * scale;
            for (r, pct, col) in [(ro, outer, co), (ri, inner, ci)] {
                let exhausted = pct.is_some_and(|v| v <= 0.5);
                if let Ok(p) = arc(r, 1., pct.is_none()) {
                    w.paint_path(p, if exhausted { col.opacity(0.4) } else { track });
                }
                if let Some(v) = pct.filter(|v| *v > 0.) {
                    if let Ok(p) = arc(r, (v.min(100.) / 100.) as f32, false) {
                        w.paint_path(p, col);
                    }
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size(size)
    .into_any_element()
}

/// Daftar tombol langganan untuk rel. Kosong bila tidak ada agent ACP terhubung.
pub fn list(t: &Theme, app: &Entity<AppState>, subs: &[(String, String)], cx: &mut App) -> Option<AnyElement> {
    if subs.is_empty() {
        return None;
    }
    let q = QuotaStore::try_global(cx)?;
    let missing: Vec<String> = subs.iter().filter(|(p, _)| !q.read(cx).entries().contains_key(p)).map(|(p, _)| p.clone()).collect();
    if !missing.is_empty() {
        q.update(cx, |q, cx| q.ensure_many(&missing, cx));
    }
    let size = t.rem(rem::CONTROL_MD);
    let radius = t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]);
    let mut col = div().flex().flex_col().items_center().gap(t.space(1));
    for (n, (pid, agent)) in subs.iter().enumerate() {
        let entry = q.read(cx).get(pid).cloned().unwrap_or_default();
        let (inner, outer) = entry.snapshot.as_ref().map(|s| ring_windows(&s.windows)).unwrap_or((None, None));
        let (inner, outer) = (inner.and_then(|w| w.remaining_percent), outer.and_then(|w| w.remaining_percent));
        let name = provider_name(pid);
        // Logo berbentuk ubin persegi (mis. Codex) tidak boleh menutupi cincin: ukuran dipilih agar diagonalnya muat di
        // dalam cincin dalam, dan cincin digambar SETELAH logo sehingga selalu di atas.
        let logo = model_logo_sized(t, cx, Some(pid), None, &name, entry.in_flight, &format!("subr-{pid}"), LOGO_IN_RING);
        let (pid_t, agent_t) = (pid.clone(), agent.clone());
        let app = app.clone();
        col = col.child(
            div()
                .id(("sub-rail", n))
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(size)
                .rounded(radius)
                .cursor_pointer()
                .hover(|s| s.bg(t.colors.hover))
                .child(logo)
                .child(double_ring(t, inner, outer, size))
                .tooltip(move |_, cx: &mut App| -> AnyView { cx.new(|_| QuotaTip { pid: pid_t.clone(), agent: agent_t.clone() }).into() })
                .on_click(move |_, _, cx| open_limits(&app, cx)),
        );
    }
    Some(col.into_any_element())
}

/// Popup hover: rincian kuota satu provider, dibaca saat dibuka (selalu terkini).
struct QuotaTip {
    pid: String,
    agent: String,
}

impl Render for QuotaTip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let c = &t.colors;
        let id_loc = i.locale == Locale::Id;
        let now = now_ms();
        let entry = QuotaStore::try_global(cx).and_then(|q| q.read(cx).get(&self.pid).cloned()).unwrap_or_default();
        let name = provider_name(&self.pid);
        let plan = entry.snapshot.as_ref().and_then(|s| s.plan.clone());
        let account = crate::core::acp::host().active_label(&self.agent);
        let small = |s: String, col: Hsla| div().small(&t).text_color(col).child(s);

        let mut head = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .child(model_logo_sized(&t, cx, Some(&self.pid), None, &name, false, &format!("subt-{}", self.pid), rem::ICON_MD))
            .child(div().flex_1().min_w_0().truncate().typo(&t, H4).child(name.clone()));
        if let Some(p) = plan {
            head = head.child(div().flex_none().small(&t).text_color(c.fg_muted).child(i.tp("usage.page.limits.plan", &[("plan", &p)])));
        }
        let mut body = div().flex().flex_col().gap(t.space(2));
        if let Some(a) = account {
            body = body.child(small(i.tp("rail.subs.account", &[("name", &a)]), c.fg_muted));
        }
        match &entry.status {
            QuotaStatus::Idle | QuotaStatus::Loading => body = body.child(small(i.t("usage.page.limits.loading"), c.fg_muted)),
            QuotaStatus::Local => body = body.child(small(i.t("usage.quotaLocal"), c.fg_muted)),
            QuotaStatus::Unsupported(r) => body = body.child(small(i.tp("usage.page.limits.unsupported", &[("reason", r)]), c.fg_muted)),
            QuotaStatus::Error(e) => body = body.child(small(i.tp("usage.page.limits.error", &[("error", e)]), c.warning)),
            QuotaStatus::Available => {}
        }
        if let Some(snap) = &entry.snapshot {
            let (w5, wk) = ring_windows(&snap.windows);
            let rows: Vec<(&QuotaWindow, bool)> = [(w5, false), (wk, true)].into_iter().filter_map(|(w, outer)| w.map(|w| (w, outer))).collect();
            if rows.is_empty() {
                body = body.child(small(i.t("usage.page.limits.noWindows"), c.fg_muted));
            }
            for (w, outer) in rows {
                let value = match w.remaining_percent {
                    Some(r) if r <= 0.5 => i.t("usage.quotaExhausted"),
                    Some(r) => i.tp("usage.quotaRemaining", &[("pct", &format!("{r:.0}"))]),
                    None => w.detail.clone().unwrap_or_else(|| "—".into()),
                };
                let reset = w.resets_at_ms.map(|rt| i.tp("rail.subs.reset", &[("time", &format_reset(rt, now, id_loc))]));
                let meta = match (outer, reset) {
                    (true, reset) => reset,
                    (false, Some(reset)) => Some(format!("{} · {reset}", i.t("rail.subs.inner"))),
                    (false, None) => Some(i.t("rail.subs.inner")),
                };
                let mut item = div()
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(t.space(3))
                            .small(&t)
                            .child(div().min_w_0().truncate().text_color(c.fg).child(w.label.clone()))
                            .child(div().flex_none().text_color(level_color(&t, w.remaining_percent)).child(value)),
                    );
                if let Some(r) = w.remaining_percent {
                    item = item.child(crate::ui::progress_bar_colored(&t, (r / 100.) as f32, ring_color(&t, Some(r), outer)));
                }
                body = body.child(item.children(meta.map(|m| small(m, c.fg_muted))));
            }
            let extra = snap.windows.len().saturating_sub(2);
            if extra > 0 {
                body = body.child(small(i.tp("rail.subs.more", &[("n", &extra.to_string())]), c.fg_muted));
            }
        }
        if entry.checked_at_ms > 0 {
            body = body.child(small(i.tp("usage.page.limits.checked", &[("ago", &format_ago(entry.checked_at_ms, now, id_loc))]), c.fg_muted));
        }
        div()
            .w(t.rem(16.))
            .flex()
            .flex_col()
            .gap(t.space(2))
            .px(t.space(3))
            .py(t.space(3))
            .rounded(t.rem(rem::RADIUS_LG))
            .bg(c.surface)
            .border_1()
            .border_color(c.border)
            .shadow(t.elev_popover())
            .text_color(c.fg)
            .text_size(t.rem(t.ty(SMALL).size))
            .child(head)
            .child(body)
            .child(div().h(gpui::px(1.)).bg(c.border))
            .child(small(i.t("rail.subs.click"), c.fg_muted))
    }
}
