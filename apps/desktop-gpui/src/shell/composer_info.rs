//! Info pemakaian & kuota provider di composer — satu cincin indikator sisa limit/kuota provider aktif;
//! klik membuka popup ringkas (kuota & limit provider dengan tombol muat ulang berputar dan lipatan kuota model lain,
//! lalu jendela konteks, aksi cepat padatkan konteks/pengaturan provider, dan rincian sesi yang bisa dilipat).
use super::*;
use crate::ui::button;
use crate::core::quota::{
    format_ago, format_clock_time, format_reset, now_ms, partition_windows_for_model, pick_primary_window, quota_level,
    QuotaStatus, QuotaStore, QuotaWindow,
};
use crate::core::usage::{duration, format_tokens, session_usage, usage_level};

const RADIUS: f32 = 8.;

fn ring(t: &Theme, pct: Option<f64>, level: &str) -> AnyElement {
    let exhausted = pct.is_some_and(|v| v <= 0.5);
    let track = if exhausted { t.colors.danger.opacity(0.4) } else { t.colors.border };
    let value = match level {
        "high" => t.colors.danger,
        "warn" => t.colors.warning,
        _ => t.colors.accent,
    };
    let size = t.rem(1.25);
    gpui::canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let s = f32::from(b.size.width).min(f32::from(b.size.height));
            let scale = s / 20.;
            let c = gpui::point(b.origin.x + gpui::px(s / 2.), b.origin.y + gpui::px(s / 2.));
            let r = RADIUS * scale;
            let arc = |from: f32, to: f32, dashed: bool| {
                let mut pb = gpui::PathBuilder::stroke(gpui::px(2. * scale));
                if dashed {
                    pb = pb.dash_array(&[gpui::px(2. * scale), gpui::px(2. * scale)]);
                }
                let steps = 64;
                for k in 0..=steps {
                    let a = (from + (to - from) * k as f32 / steps as f32 - 0.25) * std::f32::consts::TAU;
                    let p = gpui::point(c.x + gpui::px(r * a.cos()), c.y + gpui::px(r * a.sin()));
                    if k == 0 { pb.move_to(p) } else { pb.line_to(p) }
                }
                pb.build()
            };
            if let Ok(p) = arc(0., 1., pct.is_none()) {
                w.paint_path(p, track);
            }
            if let Some(v) = pct.filter(|v| *v > 0.) {
                if let Ok(p) = arc(0., (v / 100.) as f32, false) {
                    w.paint_path(p, value);
                }
            }
        },
    )
    .size(size)
    .into_any_element()
}

fn quota_color(t: &Theme, lvl: &str) -> gpui::Hsla {
    match lvl {
        "high" => t.colors.danger,
        "warn" => t.colors.warning,
        _ => t.colors.accent,
    }
}

fn render_quota_window(t: &Theme, i: &I18n, w: &QuotaWindow, now: i64, id_loc: bool, subdued: bool) -> AnyElement {
    let lvl = quota_level(w.remaining_percent);
    let value_label = match w.remaining_percent {
        Some(rem) if rem <= 0.5 => i.t("usage.quotaExhausted"),
        Some(rem) => i.tp("usage.quotaRemaining", &[("pct", &format!("{rem:.0}"))]),
        None => w.detail.clone().unwrap_or_else(|| "—".into()),
    };
    let val_color = match lvl {
        "high" => t.colors.danger,
        "warn" => t.colors.warning,
        _ => if subdued { t.colors.fg_muted } else { t.colors.fg },
    };
    let reset_short = w.resets_at_ms.map(|rt| format_reset(rt, now, id_loc));
    let mut left = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(t.space(1))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(if subdued { t.colors.fg_muted } else { t.colors.fg })
                .child(w.label.clone()),
        );
    if let Some(rt) = reset_short {
        left = left.child(
            div()
                .flex_none()
                .text_color(t.colors.fg_subtle)
                .whitespace_nowrap()
                .child(format!("· {rt}")),
        );
    }

    let mut item = div()
        .flex()
        .flex_col()
        .gap(t.space(1))
        .when(subdued, |d| d.opacity(0.8))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(t.space(2))
                .child(left)
                .child(
                    div()
                        .flex_none()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(val_color)
                        .whitespace_nowrap()
                        .child(value_label),
                ),
        );
    if let Some(rem) = w.remaining_percent {
        item = item.child(crate::ui::progress_bar_colored(t, (rem / 100.) as f32, quota_color(t, lvl)));
        if let Some(d) = &w.detail {
            item = item.child(div().text_color(t.colors.fg_subtle).child(d.clone()));
        }
    }
    item.into_any_element()
}

impl ChatPanel {
    pub(super) fn composer_info(&mut self, t: &Theme, i: &I18n, sid: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = self.chat.read(cx);
        let st = c.sessions.get(sid);
        let has_session = st.is_some();
        let session_busy = st.is_some_and(|s| s.busy());
        let model = c.model.clone();
        // Tampil bila ada sesi berjalan ATAU model sudah dipilih (termasuk halaman chat baru agar sisa kuota langsung terlihat).
        if !has_session && model.is_none() {
            return None;
        }
        let msgs = st.map(|s| s.messages.as_slice()).unwrap_or(&[]);
        let last = msgs.iter().rev().find(|m| m.info.role == Role::Assistant && m.info.model_id.is_some());
        // Batas konteks mengikuti model AKTIF (permintaan berikutnya berjalan di model itu), bukan model giliran terakhir.
        let last_acp_tokens = last.is_some_and(|l| l.info.tokens.is_some() && l.info.provider_id.as_deref().is_some_and(crate::core::acp::is_acp_provider));
        let used = self
            .models
            .iter()
            .find(|m| model.as_ref().is_some_and(|r| r.provider_id == m.provider_id && r.model_id == m.model_id))
            .or_else(|| {
                self.models.iter().find(|m| {
                    last.is_some_and(|l| {
                        l.info.provider_id.as_deref() == Some(m.provider_id.as_str())
                            && l.info.model_id.as_deref() == Some(m.model_id.as_str())
                    })
                })
            })
            .cloned();
        let active_provider_id = used
            .as_ref()
            .map(|m| m.provider_id.clone())
            .or_else(|| model.as_ref().map(|m| m.provider_id.clone()));
        let active_model_id = used
            .as_ref()
            .map(|m| m.model_id.clone())
            .or_else(|| model.as_ref().map(|m| m.model_id.clone()));

        let max = crate::core::settings::SettingsStore::global(cx).read(cx).num("contextMax").max(0.) as u64;
        let limit = crate::core::context_policy::effective_limit(used.as_ref().and_then(|m| m.context_limit), max).map(|v| v as f64);
        let u = session_usage(msgs, limit, used.as_ref().and_then(|m| m.output_limit).map(|v| v as f64));
        let (variant, mode) = (c.variant.clone(), c.permission_mode.clone());
        let quota_entry = active_provider_id
            .as_deref()
            .and_then(|pid| QuotaStore::try_global(cx).and_then(|q| q.read(cx).get(pid).cloned()));

        // Picu pembacaan kuota provider aktif secara malas (dengan cache TTL di QuotaStore).
        if let Some(pid) = active_provider_id.clone() {
            cx.defer(move |cx| {
                if let Some(q) = QuotaStore::try_global(cx) {
                    q.update(cx, |s, cx| s.ensure(&pid, cx));
                }
            });
        }

        let ctx_level = usage_level(u.context_percent);
        let id_loc = i.locale == crate::i18n::Locale::Id;
        let fmt = |n: f64| format_tokens(n, id_loc);
        let model_label = used
            .as_ref()
            .map(|m| m.name.clone())
            .or_else(|| model.as_ref().map(|m| m.model_id.clone()))
            .unwrap_or_else(|| i.t("usage.noModel"));
        // Agent ACP yang tidak melaporkan isi konteks (`usage_update.used`): jangan tampilkan total per giliran.
        let agent_ctx_unknown = u.context_tokens.is_none()
            && last_acp_tokens;
        let context_text = match (u.context_tokens, u.context_limit) {
            (None, _) if agent_ctx_unknown => i.t("usage.contextAgentUnknown"),
            (None, _) => i.t("usage.contextNone"),
            (Some(ct), Some(l)) => format!("{} / {} ({:.0}%)", fmt(ct), fmt(l), u.context_percent.unwrap_or(0.)),
            (Some(ct), None) => i.tp("usage.contextTokensOnly", &[("tokens", &fmt(ct))]),
        };
        let ctx_limit_unknown = u.context_tokens.is_some() && u.context_limit.is_none();
        let ctx_pct = u.context_percent.map(|p| p.clamp(0., 100.));
        let now = now_ms();

        // Cincin tunggal di composer = sisa limit provider aktif (putus-putus bila tidak tersedia).
        let snap = quota_entry.as_ref().and_then(|e| e.snapshot.as_ref());
        let primary = snap.and_then(|s| pick_primary_window(&s.windows, active_model_id.as_deref()));
        let ring_pct = primary.and_then(|w| w.remaining_percent).map(|p| p.clamp(0., 100.));
        let ring_level = quota_level(ring_pct);

        let quota_tip = primary.and_then(|w| {
            if let Some(rem) = w.remaining_percent {
                let val = if rem <= 0.5 {
                    i.t("usage.quotaExhausted")
                } else {
                    i.tp("usage.quotaRemaining", &[("pct", &format!("{rem:.0}"))])
                };
                let reset_part = w
                    .resets_at_ms
                    .map(|ms| format!(" · {}", i.tp("usage.quotaResetIn", &[("time", &format_reset(ms, now, id_loc))])))
                    .unwrap_or_default();
                Some(format!("{}{}", i.tp("usage.quotaChipTooltip", &[("label", &w.label), ("value", &val)]), reset_part))
            } else {
                w.detail.as_ref().map(|d| i.tp("usage.quotaChipTooltip", &[("label", &w.label), ("value", d)]))
            }
        });
        let ctx_tip = format!(
            "{}: {}",
            i.t("usage.context"),
            ctx_pct
                .map(|p| format!("{p:.0}%"))
                .or_else(|| u.context_tokens.map(&fmt))
                .unwrap_or_else(|| i.t("usage.contextNone")),
        );
        let tooltip = match quota_tip {
            Some(qtip) => format!("{qtip} · {ctx_tip}"),
            None => format!("{}: {}", i.t("usage.toggle"), ctx_tip),
        };

        let trigger = div()
            .id("cinfo")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(t.rem(rem::CONTROL_SM))
            .rounded(t.rem(rem::RADIUS_MD))
            .cursor_pointer()
            .hover(|s| s.bg(t.colors.hover))
            .tooltip(crate::ui::tooltip::text_tooltip(tooltip.into()))
            .on_click(cx.listener(|s, _, _, cx| {
                s.info_open = !s.info_open;
                cx.notify();
            }))
            .child(ring(t, ring_pct, ring_level));

        let mut root = div().relative().child(trigger);
        if self.info_open {
            let dl = |k: String, v: String, tip: Option<String>| {
                let val: AnyElement = match tip {
                    Some(tt) => div()
                        .id(SharedString::from(format!("cinfo-dl-{k}")))
                        .flex_1()
                        .min_w_0()
                        .tooltip(crate::ui::tooltip::text_tooltip(tt.into()))
                        .child(v)
                        .into_any_element(),
                    None => div().flex_1().min_w_0().child(v).into_any_element(),
                };
                div()
                    .flex()
                    .gap(t.space(2))
                    .child(div().w(t.rem(7.)).flex_none().text_color(t.colors.fg_muted).child(k))
                    .child(val)
            };

            let in_flight = quota_entry.as_ref().is_some_and(|e| e.in_flight);
            let refresh_pid = active_provider_id.clone();

            let header = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(t.space(2))
                .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::SEMIBOLD).child(model_label))
                .children(refresh_pid.map(|pid| {
                    icon_button("cinfo-quota-refresh", "refresh", i.t("usage.quotaRefresh"))
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .loading(in_flight)
                        .on_click(move |_, _, cx| {
                            if let Some(q) = QuotaStore::try_global(cx) {
                                q.update(cx, |s, cx| s.refresh(&pid, cx));
                            }
                        })
                }));

            // --- Bagian 1: Kuota & limit provider
            let mut quota_sec = div().flex().flex_col().gap(t.space(2));
            let updated_ms = snap
                .map(|s| s.checked_at_ms)
                .or_else(|| quota_entry.as_ref().filter(|e| e.checked_at_ms > 0).map(|e| e.checked_at_ms));
            let ago_el = updated_ms.map(|ms| {
                let ago_txt = format_ago(ms, now, id_loc);
                let exact = i.tp("usage.quotaUpdatedAt", &[("time", &format_clock_time(ms))]);
                div()
                    .id("cinfo-quota-ago")
                    .text_color(t.colors.fg_subtle)
                    .tooltip(crate::ui::tooltip::text_tooltip(exact.into()))
                    .child(ago_txt)
            });
            quota_sec = quota_sec.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(t.space(2))
                    .child(div().font_weight(FontWeight::MEDIUM).text_color(t.colors.fg_muted).child(i.t("usage.quotaTitle")))
                    .children(ago_el),
            );

            let mut show_provider_settings = false;
            match (&active_provider_id, &quota_entry) {
                (None, _) => {
                    quota_sec = quota_sec.child(div().text_color(t.colors.fg_subtle).child(i.t("usage.quotaNoProvider")));
                }
                (_, Some(e)) if e.snapshot.is_some() => {
                    let s = e.snapshot.as_ref().unwrap();
                    let (active_ws, other_ws) = partition_windows_for_model(&s.windows, active_model_id.as_deref());
                    let mut active_list = div().flex().flex_col().gap(t.space(3));
                    for w in active_ws {
                        active_list = active_list.child(render_quota_window(t, i, w, now, id_loc, false));
                    }
                    quota_sec = quota_sec.child(active_list);

                    if !other_ws.is_empty() {
                        let open = self.info_other_quotas;
                        let count = other_ws.len().to_string();
                        quota_sec = quota_sec.child(
                            div()
                                .id("cinfo-other-quotas")
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(t.space(2))
                                .pt(t.space(1))
                                .cursor_pointer()
                                .text_color(t.colors.fg_subtle)
                                .hover(|s| s.text_color(t.colors.fg))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.info_other_quotas = !s.info_other_quotas;
                                    cx.notify();
                                }))
                                .child(i.tp("usage.quotaOtherModels", &[("n", &count)]))
                                .child(icon(if open { "chevron_up" } else { "chevron_down" }).size(IconSize::Sm)),
                        );
                        if open {
                            let mut other_list = div().flex().flex_col().gap(t.space(3));
                            for w in other_ws {
                                other_list = other_list.child(render_quota_window(t, i, w, now, id_loc, true));
                            }
                            quota_sec = quota_sec.child(other_list);
                        }
                    }

                    if let QuotaStatus::Error(err) = &e.status {
                        show_provider_settings = true;
                        quota_sec = quota_sec.child(
                            div()
                                .text_color(t.colors.warning)
                                .child(i.tp("usage.quotaStaleError", &[("error", err)])),
                        );
                    }
                }
                (_, None) | (_, Some(crate::core::quota::QuotaEntry { status: QuotaStatus::Idle | QuotaStatus::Loading, .. })) => {
                    quota_sec = quota_sec.child(div().text_color(t.colors.fg_subtle).child(i.t("usage.quotaLoading")));
                }
                (_, Some(crate::core::quota::QuotaEntry { status: QuotaStatus::Local, .. })) => {
                    quota_sec = quota_sec.child(div().text_color(t.colors.fg_subtle).child(i.t("usage.quotaLocal")));
                }
                (_, Some(crate::core::quota::QuotaEntry { status: QuotaStatus::Unsupported(reason), .. })) => {
                    show_provider_settings = true;
                    quota_sec = quota_sec.child(div().text_color(t.colors.fg_subtle).child(reason.clone()));
                }
                (_, Some(crate::core::quota::QuotaEntry { status: QuotaStatus::Error(msg), .. })) => {
                    show_provider_settings = true;
                    quota_sec = quota_sec.child(div().text_color(t.colors.warning).child(msg.clone()));
                }
                _ => {}
            }

            if show_provider_settings {
                let app = self.app.clone();
                let me_s = cx.entity().downgrade();
                quota_sec = quota_sec.child(
                    div().flex().child(
                        button("cinfo-open-providers")
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .leading_icon("settings")
                            .label(i.t("usage.openProviderSettings"))
                            .on_click(move |_, _, cx| {
                                me_s.update(cx, |s, cx| {
                                    s.info_open = false;
                                    cx.notify();
                                })
                                .ok();
                                app.update(cx, |a, cx| a.push("/settings/models", cx));
                            }),
                    ),
                );
            }

            // --- Bagian 2: Konteks & ringkasan sesi (padat, tanpa duplikat)
            let mut ctx_sec = div()
                .flex()
                .flex_col()
                .gap(t.space(2))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(t.space(2))
                        .child(div().text_color(t.colors.fg_muted).font_weight(FontWeight::MEDIUM).child(i.t("usage.context")))
                        .child(div().font_weight(FontWeight::MEDIUM).child(context_text)),
                );
            if let Some(p) = ctx_pct {
                let bar = match ctx_level {
                    "high" => t.colors.danger,
                    "warn" => t.colors.warning,
                    _ => t.colors.accent,
                };
                ctx_sec = ctx_sec.child(crate::ui::progress_bar_colored(t, (p / 100.) as f32, bar));
            } else if ctx_limit_unknown {
                ctx_sec = ctx_sec.child(div().text_color(t.colors.fg_subtle).child(i.t("usage.contextLimitUnknownNote")));
            }
            if ctx_level != "ok" {
                ctx_sec = ctx_sec.child(
                    div()
                        .text_color(if ctx_level == "high" { t.colors.danger } else { t.colors.warning })
                        .child(i.t(if u.context_percent.is_some_and(|p| p > 100.) {
                            "usage.warnOver"
                        } else if ctx_level == "high" {
                            "usage.warnHigh"
                        } else {
                            "usage.warnSoon"
                        })),
                );
            }
            if u.total > 0. {
                let mut tok_line = i.tp(
                    "info.tokensValue",
                    &[("input", &fmt(u.input)), ("output", &fmt(u.output)), ("reasoning", &fmt(u.reasoning))],
                );
                if let Some(cost) = u.cost {
                    tok_line.push_str(&format!(" · ${cost:.4}"));
                }
                ctx_sec = ctx_sec.child(div().text_color(t.colors.fg_muted).child(tok_line));
            }

            // Aksi kontekstual: Padatkan konteks saat mulai penuh (≥ 70%)
            if has_session && ctx_pct.is_some_and(|p| p >= 70.) {
                let chat = self.chat.clone();
                let sid_c = sid.to_string();
                let me_c = cx.entity().downgrade();
                ctx_sec = ctx_sec.child(
                    div().flex().child(
                        button("cinfo-compact")
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .leading_icon("scissors")
                            .disabled(session_busy)
                            .label(i.t("usage.compactContext"))
                            .on_click(move |_, _, cx| {
                                me_c.update(cx, |s, cx| {
                                    s.info_open = false;
                                    cx.notify();
                                })
                                .ok();
                                chat.update(cx, |c, cx| c.compact(&sid_c, cx));
                            }),
                    ),
                );
                if session_busy {
                    ctx_sec = ctx_sec.child(div().small(t).text_color(t.colors.fg_subtle).child(i.t("usage.compactBusy")));
                }
            }

            // --- Bagian 3: Rincian sesi (dilipat secara bawaan agar popup pendek dan bebas scroll)
            let total_msgs = u.user_messages + u.assistant_messages;
            let mut summary_bits: Vec<String> = vec![];
            if total_msgs > 0 {
                summary_bits.push(format!("{total_msgs} {}", i.t("usage.messages").to_lowercase()));
            }
            if u.work_ms > 0. {
                summary_bits.push(duration(u.work_ms));
            }
            let detail_open = self.info_session_detail;
            let mut detail_sec = div().flex().flex_col().gap(t.space(2)).child(
                div()
                    .id("cinfo-session-details")
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(t.space(2))
                    .cursor_pointer()
                    .text_color(t.colors.fg_muted)
                    .hover(|s| s.text_color(t.colors.fg))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.info_session_detail = !s.info_session_detail;
                        cx.notify();
                    }))
                    .child(div().font_weight(FontWeight::MEDIUM).child(i.t("usage.sessionDetails")))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(1))
                            .text_color(t.colors.fg_subtle)
                            .when(!summary_bits.is_empty(), |d| d.child(summary_bits.join(" · ")))
                            .child(icon(if detail_open { "chevron_up" } else { "chevron_down" }).size(IconSize::Sm)),
                    ),
            );

            if detail_open {
                let provider_name = used
                    .as_ref()
                    .map(|m| m.provider_name.clone())
                    .or_else(|| active_provider_id.clone())
                    .unwrap_or_else(|| "—".into());
                let provider_tip = active_provider_id.filter(|id| *id != provider_name);
                let reasoning_val = match variant {
                    Some(v) => v,
                    None => match used.as_ref().and_then(|m| m.default_variant.as_deref()) {
                        Some(d) => i.tp("chat.variant.defaultOf", &[("value", d)]),
                        None => i.t("chat.variant.default"),
                    },
                };

                detail_sec = detail_sec
                    .child(dl(i.t("usage.provider"), provider_name, provider_tip))
                    .child(dl(i.t("usage.modelId"), active_model_id.unwrap_or_else(|| "—".into()), None));
                if let Some(rem) = u.context_remaining {
                    detail_sec = detail_sec.child(dl(i.t("usage.remaining"), fmt(rem), None));
                }
                if let Some(out_lim) = u.output_limit {
                    detail_sec = detail_sec.child(dl(i.t("usage.outputLimit"), fmt(out_lim), None));
                }
                if let Some(cost) = u.cost {
                    detail_sec = detail_sec.child(dl(i.t("usage.cost"), format!("${cost:.4}"), None));
                }
                if total_msgs > 0 {
                    detail_sec = detail_sec.child(dl(
                        i.t("usage.messages"),
                        i.tp("info.messagesValue", &[("user", &u.user_messages.to_string()), ("assistant", &u.assistant_messages.to_string())]),
                        None,
                    ));
                }
                if u.tool_total > 0 {
                    detail_sec = detail_sec.child(dl(i.t("usage.tools"), u.tool_total.to_string(), None));
                }
                if u.work_ms > 0. {
                    detail_sec = detail_sec.child(dl(i.t("usage.work"), duration(u.work_ms), None));
                }
                detail_sec = detail_sec
                    .child(dl(i.t("usage.permission"), i.t(&format!("chat.mode.{mode}")), None))
                    .child(dl(i.t("usage.variant"), reasoning_val, None));
            }

            let body = div()
                .id("cinfo-pop-body")
                .flex()
                .flex_col()
                .gap(t.space(3))
                .small(t)
                .max_h(t.rem(34.))
                .overflow_y_scroll()
                .child(header)
                .child(crate::ui::divider(t))
                .child(quota_sec)
                .child(crate::ui::divider(t))
                .child(ctx_sec)
                .child(crate::ui::divider(t))
                .child(detail_sec);

            let me = cx.entity().downgrade();
            root = root.child(
                crate::ui::overlay_deferred(
                    gpui::anchored().anchor(gpui::Anchor::BottomRight).snap_to_window_with_margin(gpui::px(8.)).child(
                        crate::ui::popup(t)
                            .mb(t.space(1))
                            .w(t.rem(22.))
                            .p(t.space(3))
                            .occlude()
                            .on_mouse_down_out(move |_, _, cx| {
                                me.update(cx, |s, cx| {
                                    s.info_open = false;
                                    cx.notify();
                                })
                                .ok();
                            })
                            .child(body),
                    ),
                )
                .with_priority(65),
            );
        }
        Some(root.into_any_element())
    }
}
