//! Pemberitahuan versi baru (ADR-084): kartu di pojok kanan bawah saat cek pembaruan menemukan versi lebih baru,
//! dan modal lebar "Apa yang baru" (catatan rilis + Unduh + Update sekarang). Tidak pernah memasang sendiri selama
//! masih ada proses berjalan (sesi chat, job agent, terminal, otomasi); tombol Update dinonaktifkan dengan alasan.
use crate::core::services::{busy_work, BusyWork};
use crate::core::update::{Phase, Updater};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{banner, button, icon_button, BannerTone, ButtonVariant, ControlSize, ModalGuard, TypeExt};
use gpui::{canvas, div, prelude::*, AnyElement, App, Context, Entity, Window};

pub struct UpdateNotice {
    updater: Option<Entity<Updater>>,
    /// Modal "Apa yang baru" terbuka; penjaga menyembunyikan webview Browser selama modal tampil.
    modal: Option<ModalGuard>,
}

impl UpdateNotice {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let updater = Updater::global(cx);
        // Uji tampilan di build pengembangan: `ZANDOR_UPDATE_PREVIEW=modal` membuka modal begitu versi baru ditemukan.
        let mut auto_open = std::env::var("ZANDOR_UPDATE_PREVIEW").is_ok_and(|v| v == "modal");
        if let Some(u) = &updater {
            cx.observe(u, move |s, u, cx| {
                if auto_open && u.read(cx).offered_version().is_some() {
                    auto_open = false;
                    s.open(cx);
                }
                cx.notify();
            })
            .detach();
        }
        // Status "masih ada proses" ikut berubah saat sesi chat/otomasi mulai atau selesai.
        cx.observe(&crate::core::chat_store::ChatStore::global(cx), |s, _, cx| {
            if s.modal.is_some() {
                cx.notify();
            }
        })
        .detach();
        Self { updater, modal: None }
    }

    fn open(&mut self, cx: &mut Context<Self>) {
        self.modal = Some(ModalGuard::new());
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        cx.notify();
    }
}

/// Banner rilis sederhana ala GitHub: gradasi halus dari warna tema, pola titik tipis, logo + "Rilis baru", dan nomor
/// versi besar. Tanpa ilustrasi (preferensi pemilik 05-12-2026).
fn release_banner(t: &Theme, i: &I18n, version: &str, radius_rem: f32, big: bool) -> AnyElement {
    let c = &t.colors;
    let (hi, lo) = (crate::theme::mix(c.fg, 0.09, c.bg), crate::theme::mix(c.fg, 0.025, c.bg));
    let dot = gpui::Hsla { a: if t.dark { 0.07 } else { 0.09 }, ..c.fg };
    let step = f32::from(t.rem(0.75));
    let inset = f32::from(t.rem(radius_rem));
    let grid = canvas(|_, _, _| (), move |b, _, w, _| {
        let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
        let (x1, y1) = (x0 + f32::from(b.size.width), y0 + f32::from(b.size.height));
        let mut y = y0 + inset;
        while y < y1 - inset * 0.5 {
            let mut x = x0 + inset;
            while x < x1 - inset * 0.5 {
                let q = gpui::Bounds::new(gpui::point(gpui::px(x - 0.75), gpui::px(y - 0.75)), gpui::size(gpui::px(1.5), gpui::px(1.5)));
                w.paint_quad(gpui::fill(q, dot).corner_radii(gpui::px(0.75)));
                x += step;
            }
            y += step;
        }
    })
    .absolute()
    .inset_0()
    .size_full();
    let logo = div()
        .flex_none()
        .size(t.rem(1.25))
        .flex()
        .items_center()
        .justify_center()
        .rounded(t.rem(rem::RADIUS_SM))
        .bg(c.accent)
        .child(crate::ui::icon("app_logo").size(crate::ui::IconSize::Sm).color(c.on_accent));
    let pill = div()
        .flex_none()
        .px(t.space(2))
        .rounded(t.rem(rem::RADIUS_FULL))
        .border_1()
        .border_color(c.border)
        .bg(c.bg)
        .small(t)
        .text_color(c.fg_muted)
        .child(i.t("update.banner.new"));
    div()
        .relative()
        .size_full()
        .rounded(t.rem(radius_rem))
        .border_1()
        .border_color(c.border_soft)
        .bg(gpui::linear_gradient(135., gpui::linear_color_stop(hi, 0.), gpui::linear_color_stop(lo, 1.)))
        .child(grid)
        .child(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .justify_between()
                .p(t.space(3))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .child(logo)
                        .child(div().flex_1().small(t).text_color(c.fg_muted).child("Zandor"))
                        .child(pill),
                )
                .child(div().typo(t, if big { crate::theme::H1 } else { crate::theme::H2 }).text_color(c.fg).child(format!("v{version}"))),
        )
        .into_any_element()
}

/// Kalimat proses yang masih berjalan, mis. "sesi chat, 2 terminal".
fn busy_text(i: &I18n, b: &BusyWork) -> String {
    let mut parts = vec![];
    if b.sessions {
        parts.push(i.t("update.busy.sessions"));
    }
    if b.jobs > 0 {
        parts.push(i.tp("update.busy.jobs", &[("n", &b.jobs.to_string())]));
    }
    if b.terminals > 0 {
        parts.push(i.tp("update.busy.terminals", &[("n", &b.terminals.to_string())]));
    }
    if b.automations > 0 {
        parts.push(i.tp("update.busy.automations", &[("n", &b.automations.to_string())]));
    }
    parts.join(", ")
}

impl Render for UpdateNotice {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(u) = self.updater.clone() else { return div().into_any_element() };
        let up = u.read(cx);
        let Some(version) = up.offered_version().map(String::from) else {
            self.modal = None;
            return div().into_any_element();
        };
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let phase = up.phase.clone();
        let (notes, size, preview) = (up.notes(), up.size(), up.preview);
        let history = up.history();
        let dismissed = up.dismissed.as_deref() == Some(version.as_str());
        let mut root = div();
        if !dismissed || self.modal.is_some() {
            root = root.child(self.card(&t, &i, &version, &phase, cx));
        }
        if self.modal.is_some() {
            let busy = busy_work(cx);
            root = root.child(self.modal_view(&t, &i, window, &u, &version, &phase, &notes, &history, size, preview, busy, cx));
        }
        root.into_any_element()
    }
}

impl UpdateNotice {
    fn status_line(i: &I18n, phase: &Phase) -> String {
        match phase {
            Phase::Downloading { done, total, .. } => {
                let pct = if *total > 0 { (*done as f64 / *total as f64 * 100.).floor() as u64 } else { 0 };
                i.tp("update.card.downloading", &[("pct", &pct.to_string())])
            }
            Phase::Ready { .. } => i.t("update.card.ready"),
            _ => i.t("update.card.available"),
        }
    }

    /// Kartu pojok kanan bawah (dirender di tumpukan toast agar tidak bertabrakan dengannya).
    fn card(&self, t: &Theme, i: &I18n, version: &str, phase: &Phase, cx: &mut Context<Self>) -> AnyElement {
        let pad = rem::SPACE[3];
        let img_r = rem::inner_radius_rem(rem::RADIUS_LG, pad);
        let img = div().h(t.rem(5.5)).w_full().child(release_banner(t, i, version, img_r, false));
        let progress = match phase {
            Phase::Downloading { done, total, .. } => {
                let p = if *total > 0 { (*done as f32 / *total as f32).clamp(0., 1.) } else { 0. };
                Some(crate::ui::progress_bar_colored(t, p, t.colors.fg))
            }
            _ => None,
        };
        div()
            .id("update-card")
            .occlude()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .w_full()
            .p(t.rem(pad))
            .rounded(t.rem(rem::RADIUS_LG))
            .border_1()
            .border_color(t.colors.border)
            .bg(t.colors.composer)
            .shadow(t.elev_popover())
            .child(img)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(t.space(2))
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .gap(t.space(1))
                            .child(div().typo(t, crate::theme::H4).child(i.t("update.card.title")))
                            .child(div().small(t).text_color(t.colors.fg_muted).child(Self::status_line(i, phase))),
                    )
                    .child(
                        icon_button("update-card-close", "close", i.t("update.card.later"))
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .on_click(cx.listener(|s, _, _, cx| {
                                if let Some(u) = &s.updater {
                                    u.update(cx, |u, cx| u.dismiss(cx));
                                }
                            })),
                    ),
            )
            .children(progress)
            .child(
                button("update-card-whatsnew")
                    .variant(ButtonVariant::Solid)
                    .size(ControlSize::Sm)
                    .full_width(true)
                    .leading_icon("file_text")
                    .label(i.t("update.card.whatsNew"))
                    .on_click(cx.listener(|s, _, _, cx| s.open(cx))),
            )
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn modal_view(
        &self,
        t: &Theme,
        i: &I18n,
        window: &mut Window,
        u: &Entity<Updater>,
        version: &str,
        phase: &Phase,
        notes: &str,
        history: &[crate::core::update::HistoryEntry],
        size: Option<u64>,
        preview: bool,
        busy: BusyWork,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let vp = window.viewport_size();
        let c = &t.colors;
        let current = env!("ZANDOR_VERSION");
        let downloading = matches!(phase, Phase::Downloading { .. });
        let ready = matches!(phase, Phase::Ready { .. });

        // Kolom kiri: ilustrasi + versi + rincian (selaras pola modal Pengaturan: navigasi kiri, isi kanan).
        let meta_row = |label: String, value: String| {
            div()
                .flex()
                .justify_between()
                .gap(t.space(2))
                .small(t)
                .child(div().text_color(c.fg_muted).child(label))
                .child(div().text_color(c.fg).child(value))
        };
        let mut meta = div().flex().flex_col().gap(t.space(1)).child(meta_row(i.t("update.modal.current"), current.to_string())).child(meta_row(i.t("update.modal.new"), version.to_string()));
        if let Some(s) = size {
            meta = meta.child(meta_row(i.t("update.modal.size"), crate::core::sysmon::fmt_bytes(s)));
        }
        let pad = rem::SPACE[4];
        let side = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(t.space(4))
            .w(t.rem(18.))
            .h_full()
            .p(t.rem(pad))
            .bg(c.surface)
            .rounded_l(t.rem(rem::RADIUS_XL) - gpui::px(1.))
            .child(div().h(t.rem(9.)).w_full().child(release_banner(t, i, version, rem::inner_radius_rem(rem::RADIUS_XL, pad), true)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .child(div().typo(t, crate::theme::H2).child(i.t("update.card.title")))
                    .child(div().small(t).text_color(c.fg_muted).child(i.t("update.modal.subtitle"))),
            )
            .child(meta);

        // Kolom kanan: catatan rilis + aksi.
        let latest: AnyElement = if notes.trim().is_empty() {
            div().small(t).text_color(c.fg_muted).child(i.t("update.modal.noNotes")).into_any_element()
        } else {
            crate::ui::markdown::markdown(notes, t, i)
        };
        // Riwayat: catatan versi-versi sebelumnya di bawah catatan versi baru, dipisah garis.
        let mut body = div().flex().flex_col().gap(t.space(4)).child(latest);
        if !history.is_empty() {
            body = body.child(crate::ui::divider(t)).child(div().typo(t, crate::theme::H3).child(i.t("update.modal.history")));
            for h in history {
                let date = h.date.get(..10).unwrap_or(&h.date).to_string();
                let head = div()
                    .flex()
                    .items_baseline()
                    .gap(t.space(2))
                    .child(div().typo(t, crate::theme::H4).child(format!("v{}", h.version.trim_start_matches('v'))))
                    .when(!date.is_empty(), |d| d.child(div().small(t).text_color(c.fg_muted).child(date)));
                let text: AnyElement = if h.notes.trim().is_empty() {
                    div().small(t).text_color(c.fg_muted).child(i.t("update.modal.noNotes")).into_any_element()
                } else {
                    crate::ui::markdown::markdown(&h.notes, t, i)
                };
                body = body.child(div().flex().flex_col().gap(t.space(1)).child(head).child(text));
            }
        }
        let mut notice: Option<AnyElement> = None;
        if preview {
            notice = Some(banner(BannerTone::Info, i.t("update.modal.previewTitle")).description(i.t("update.modal.previewBody")).into_any_element());
        } else if busy.any() {
            notice = Some(
                banner(BannerTone::Warning, i.t("update.modal.busyTitle"))
                    .description(i.tp("update.modal.busyBody", &[("what", &busy_text(i, &busy))]))
                    .into_any_element(),
            );
        } else if let Phase::Error(e) = phase {
            notice = Some(banner(BannerTone::Danger, i.t("update.badge.error")).description(e.clone()).into_any_element());
        } else if ready {
            notice = Some(banner(BannerTone::Success, i.t("update.modal.readyTitle")).description(i.t("update.modal.readyBody")).into_any_element());
        }
        let progress = match phase {
            Phase::Downloading { done, total, .. } => {
                let p = if *total > 0 { (*done as f32 / *total as f32).clamp(0., 1.) } else { 0. };
                Some(
                    div()
                        .flex()
                        .flex_col()
                        .gap(t.space(1))
                        .child(div().small(t).text_color(c.fg_muted).child(Self::status_line(i, phase)))
                        .child(crate::ui::progress_bar_colored(t, p, c.fg)),
                )
            }
            _ => None,
        };
        let (u1, u2) = (u.clone(), u.clone());
        let can_act = !preview && !downloading;
        let actions = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(t.space(2))
            .child(button("update-later").variant(ButtonVariant::Ghost).label(i.t("update.card.later")).on_click(cx.listener(|s, _, _, cx| {
                if let Some(u) = &s.updater {
                    u.update(cx, |u, cx| u.dismiss(cx));
                }
                s.close(cx);
            })))
            .when(!ready, |d| {
                d.child(
                    button("update-download")
                        .leading_icon("download")
                        .label(i.t("update.modal.download"))
                        .disabled(!can_act)
                        .on_click(move |_, _, cx| u1.update(cx, |u, cx| u.download(false, cx))),
                )
            })
            .child(
                button("update-install")
                    .variant(ButtonVariant::Solid)
                    .leading_icon("refresh")
                    .label(i.t("update.modal.install"))
                    .disabled(!can_act || busy.any())
                    .tooltip_text(if busy.any() { i.t("update.modal.busyTip") } else { i.t("update.modal.installTip") })
                    .on_click(move |_, _, cx| {
                        u2.update(cx, |u, cx| if matches!(u.phase, Phase::Ready { .. }) { u.restart_now(cx) } else { u.download(true, cx) })
                    }),
            );
        let main = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(t.space(5))
                    .pt(t.space(4))
                    .pb(t.space(2))
                    .child(div().typo(t, crate::theme::H3).child(i.t("update.modal.whatsNew")))
                    .child(icon_button("update-modal-close", "close", i.t("update.modal.close")).variant(ButtonVariant::Ghost).on_click(cx.listener(|s, _, _, cx| s.close(cx)))),
            )
            .child(div().id("update-notes").flex_1().min_h_0().overflow_y_scroll().px(t.space(5)).pb(t.space(4)).child(body))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(3))
                    .px(t.space(5))
                    .py(t.space(4))
                    .border_t_1()
                    .border_color(c.border)
                    .children(notice)
                    .children(progress)
                    .child(actions),
            );

        let panel = div()
            .id("update-modal")
            .occlude()
            .on_click(|_, _, cx| cx.stop_propagation())
            .flex()
            .w(t.rem(60.))
            .h(t.rem(40.))
            .max_w(vp.width - t.space(6) * 2.)
            .max_h(vp.height - t.space(6) * 2.)
            .rounded(t.rem(rem::RADIUS_XL))
            .border_1()
            .border_color(c.border)
            .bg(gpui::Hsla { a: 1., ..c.bg })
            .text_color(c.fg)
            .shadow(t.elev_modal())
            .child(side)
            .child(main);
        crate::ui::overlay_deferred(
            gpui::anchored().position(gpui::point(gpui::px(0.), gpui::px(0.))).anchor(gpui::Anchor::TopLeft).child(
                div()
                    .id("update-backdrop")
                    .w(vp.width)
                    .h(vp.height)
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(c.backdrop)
                    .occlude()
                    .on_click(cx.listener(|s, _, _, cx| s.close(cx)))
                    .child(panel),
            ),
        )
        .with_priority(60)
        .into_any_element()
    }
}

/// Isi tambahan tumpukan toast: kartu pembaruan (bila ada) menempati dasar tumpukan.
pub fn init(cx: &mut App) -> Entity<UpdateNotice> {
    cx.new(UpdateNotice::new)
}

