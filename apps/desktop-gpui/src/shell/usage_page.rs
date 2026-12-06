//! Halaman Pemakaian (`/usage`) — biaya & token, batas provider, aktivitas setahun, dan rincian per model/hari/project/
//! sesi. Data dari `UsageStore` (ledger lokal, hanya sesi Zandor; ADR-087) dan `QuotaStore`. Laporan dihitung ulang hanya
//! bila kunci cache berubah (filter, jumlah catatan, jumlah harga, status pemindaian, atau jendela waktu 5 menit).
use super::state::AppState;
use super::widgets::model_logo_sized;
use crate::core::quota::{format_ago, format_reset, now_ms, quota_level, QuotaStatus, QuotaStore, QuotaWindow};
use crate::core::usage_ledger::{source_display_label, UsageStore};
use crate::core::usage_report::{ActivityReport, TokenTotals, UsageFilter, UsageRange, UsageReport, CHAT_PROJECT_FILTER};
use crate::i18n::{I18n, Locale};
use crate::theme::{rem, Theme, H1, H2, H4, LABEL};
use crate::ui::chart::{area_chart, heat_legend, heatmap, segment_bar, ChartSeries, HeatCell};
use crate::ui::feedback::WorkingSize;
use crate::ui::tooltip::text_tooltip;
use crate::ui::{empty_state, icon, icon_button, page_title, progress_bar_colored, select, tabs, working, ButtonVariant, ControlSize, IconSize, TabItem, TypeExt};
use gpui::{div, prelude::*, AnyElement, Context, Div, Entity, FontWeight, Hsla, IntoElement, SharedString, WeakEntity, Window};
use std::collections::BTreeMap;
use std::rc::Rc;

const ALL: &str = "__all__";
/// Batas baris tabel rincian (sisanya diringkas jujur sebagai "n baris lainnya").
const MAX_ROWS: usize = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Cost,
    Tokens,
    Limits,
    Activity,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Detail {
    Model,
    Day,
    Project,
    Session,
}

/// Kunci cache laporan: hitung ulang hanya bila salah satu berubah.
#[derive(Clone, PartialEq, Debug)]
struct CacheKey {
    filter: UsageFilter,
    records: usize,
    prices: usize,
    running: bool,
    done: usize,
    /// Jendela waktu 5 menit (rentang "berakhir sekarang" tetap segar bila halaman lama terbuka).
    slot: i64,
}

/// Opsi filter & daftar provider kuota yang diturunkan dari catatan (kunci: jumlah catatan).
#[derive(Default)]
struct Options {
    sources: Vec<(String, String)>,
    projects: Vec<(String, String)>,
}

struct ActivityData {
    report: ActivityReport,
    year_cost: Option<f64>,
    year_estimate: bool,
}

pub struct UsagePage {
    app: Entity<AppState>,
    view: View,
    range: UsageRange,
    source: Option<String>,
    project: Option<String>,
    detail: Detail,
    report: Option<(CacheKey, Rc<UsageReport>)>,
    activity: Option<(CacheKey, Rc<ActivityData>)>,
    options: Option<(usize, Rc<Options>)>,
}

/// Permintaan membuka tab **Batas** (mis. dari daftar langganan di rel kanan) sebelum rute `/usage` dibuka.
#[derive(Default)]
pub struct OpenLimitsRequest(pub bool);
impl gpui::Global for OpenLimitsRequest {}

/// Buka halaman Pemakaian langsung di tab Batas.
pub fn open_limits(app: &Entity<AppState>, cx: &mut gpui::App) {
    cx.set_global(OpenLimitsRequest(true));
    app.update(cx, |a, cx| a.push("/usage", cx));
}

impl UsagePage {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.set_global(OpenLimitsRequest(false));
        cx.observe_global::<OpenLimitsRequest>(|s, cx| {
            if cx.global::<OpenLimitsRequest>().0 {
                cx.set_global(OpenLimitsRequest(false));
                s.set_view(View::Limits, cx);
            }
        })
        .detach();
        if let Some(u) = UsageStore::try_global(cx) {
            cx.observe(&u, |_, _, cx| cx.notify()).detach();
        }
        if let Some(q) = QuotaStore::try_global(cx) {
            cx.observe(&q, |_, _, cx| cx.notify()).detach();
        }
        Self { app, view: View::Cost, range: UsageRange::Week, source: None, project: None, detail: Detail::Model, report: None, activity: None, options: None }
    }

    fn key(&self, filter: UsageFilter, cx: &Context<Self>) -> Option<CacheKey> {
        let u = UsageStore::try_global(cx)?;
        let u = u.read(cx);
        let bf = u.backfill_state();
        Some(CacheKey { filter, records: u.records().len(), prices: u.prices().len(), running: bf.running, done: bf.done_sessions, slot: now_ms() / 300_000 })
    }

    fn filter(&self) -> UsageFilter {
        UsageFilter { range: self.range, source: self.source.clone(), project_id: self.project.clone() }
    }

    fn ensure_report(&mut self, cx: &Context<Self>) -> Option<Rc<UsageReport>> {
        let key = self.key(self.filter(), cx)?;
        if let Some((k, r)) = &self.report
            && *k == key
        {
            return Some(r.clone());
        }
        let r = Rc::new(UsageStore::global(cx).read(cx).report(&key.filter));
        self.report = Some((key, r.clone()));
        Some(r)
    }

    fn ensure_activity(&mut self, cx: &Context<Self>) -> Option<Rc<ActivityData>> {
        let key = self.key(UsageFilter { range: UsageRange::Year, source: None, project_id: None }, cx)?;
        if let Some((k, a)) = &self.activity
            && *k == key
        {
            return Some(a.clone());
        }
        let u = UsageStore::global(cx);
        let u = u.read(cx);
        let year = u.report(&key.filter);
        let a = Rc::new(ActivityData { report: u.activity(), year_cost: year.total_cost, year_estimate: year.cost_is_estimate });
        self.activity = Some((key, a.clone()));
        Some(a)
    }

    fn ensure_options(&mut self, cx: &Context<Self>) -> Rc<Options> {
        let Some(u) = UsageStore::try_global(cx) else { return Rc::default() };
        let u = u.read(cx);
        let n = u.records().len();
        if let Some((k, o)) = &self.options
            && *k == n
        {
            return o.clone();
        }
        let mut sources: BTreeMap<String, String> = BTreeMap::new();
        let mut projects: BTreeMap<String, (i64, String)> = BTreeMap::new();
        for r in u.records() {
            sources.entry(r.source.clone()).or_insert_with(|| source_display_label(&r.source));
            if let Some(pid) = &r.project_id {
                let e = projects.entry(pid.clone()).or_insert((i64::MIN, pid.clone()));
                if r.completed_ms >= e.0 {
                    *e = (r.completed_ms, r.project_name.clone().unwrap_or_else(|| pid.clone()));
                }
            }
        }
        // Nama project terbaru dari ProjectStore bila project masih ada.
        let live = crate::core::projects::ProjectStore::global(cx).read(cx);
        let mut projects: Vec<(String, String)> = projects
            .into_iter()
            .map(|(id, (_, name))| {
                let name = live.projects.iter().find(|p| p.id == id).map(|p| p.name.clone()).unwrap_or(name);
                (id, name)
            })
            .collect();
        projects.sort_by_key(|p| p.1.to_lowercase());
        let o = Rc::new(Options { sources: sources.into_iter().collect(), projects });
        self.options = Some((n, o.clone()));
        o
    }

    fn set_view(&mut self, v: View, cx: &mut Context<Self>) {
        self.view = v;
        if v == View::Limits {
            let ids = crate::core::quota::limit_providers(cx);
            if let Some(q) = QuotaStore::try_global(cx) {
                q.update(cx, |q, cx| q.ensure_many(&ids, cx));
            }
        }
        cx.notify();
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        if self.view == View::Limits {
            let ids = crate::core::quota::limit_providers(cx);
            if let Some(q) = QuotaStore::try_global(cx) {
                q.update(cx, |q, cx| q.refresh_many(&ids, cx));
            }
        } else if let Some(u) = UsageStore::try_global(cx) {
            // `backfill` juga menyegarkan katalog harga sebelum memindai ulang sesi.
            u.update(cx, |u, cx| u.backfill(cx));
        }
    }
}

// ---------- format ----------

fn group_thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (k, ch) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// "$1,342.12"; nilai positif sangat kecil = "<$0.01".
pub(crate) fn fmt_usd(v: f64) -> String {
    if v > 0. && v < 0.01 {
        return "<$0.01".into();
    }
    let cents = (v.max(0.) * 100.).round() as u64;
    format!("${}.{:02}", group_thousands(cents / 100), cents % 100)
}

/// "238M", "1.2K", "3.4B"; di bawah seribu ditulis utuh.
pub(crate) fn fmt_tokens(v: f64) -> String {
    let v = v.max(0.);
    let (div, suf) = if v >= 1e9 {
        (1e9, "B")
    } else if v >= 1e6 {
        (1e6, "M")
    } else if v >= 1e3 {
        (1e3, "K")
    } else {
        return format!("{}", v.round() as u64);
    };
    let x = v / div;
    crate::i18n::localize_decimal(if x >= 100. { format!("{:.0}{suf}", x) } else { format!("{:.1}{suf}", x).replace(".0", "") })
}

fn fmt_pct(share: f64) -> String {
    let p = share * 100.;
    if p > 0. && p < 1. { "<1%".into() } else { format!("{p:.0}%") }
}

fn cost_text(i: &I18n, cost: Option<f64>, estimate: bool) -> String {
    match cost {
        Some(c) if estimate => format!("~{}", fmt_usd(c)),
        Some(c) => fmt_usd(c),
        None => i.t("usage.page.unpriced"),
    }
}

/// "2026-11-30" → "30 Nov 2026" (nama bulan dari i18n).
fn fmt_date(i: &I18n, date: &str) -> String {
    let months = i.t("usage.page.months");
    let months: Vec<&str> = months.split(',').collect();
    let mut p = date.split('-');
    match (p.next(), p.next().and_then(|m| m.parse::<usize>().ok()), p.next().and_then(|d| d.parse::<u32>().ok())) {
        (Some(y), Some(m), Some(d)) if (1..=12).contains(&m) => format!("{d} {} {y}", months.get(m - 1).copied().unwrap_or("")),
        _ => date.to_string(),
    }
}

fn all_tokens(tk: &TokenTotals) -> f64 {
    tk.processed
}

fn source_color(t: &Theme, source: &str) -> Hsla {
    let p = t.chart_series();
    match source {
        "opencode" => p[0],
        "claude" => p[1],
        "codex" => p[2],
        "antigravity" | "gemini" => p[3],
        other => p[4 + other.bytes().map(|b| b as usize).sum::<usize>() % 2],
    }
}

fn source_provider(source: &str) -> String {
    if source == "opencode" { "opencode".into() } else { format!("acp-{source}") }
}

pub(super) fn provider_name(pid: &str) -> String {
    if let Some(a) = crate::core::acp::agents::by_provider(pid) {
        return a.name.to_string();
    }
    let mut ch = pid.chars();
    match ch.next() {
        Some(f) => format!("{}{}", f.to_uppercase(), ch.as_str()),
        None => pid.to_string(),
    }
}

fn dot(t: &Theme, color: Hsla) -> Div {
    div().flex_none().size(t.rem(0.5)).rounded_full().bg(color)
}

fn section_title(t: &Theme, text: impl Into<SharedString>) -> Div {
    div().typo(t, H4).child(text.into())
}

/// Kartu angka; keterangan `tip` hanya sebagai tooltip. Pakai [`tile_ex`] untuk menampilkannya langsung.
fn tile(t: &Theme, label: String, value: String, tip: Option<String>, id: &'static str) -> AnyElement {
    tile_ex(t, label, value, tip, false, id)
}

/// `note_visible = false`: keterangan hanya sebagai tooltip (untuk penjelasan panjang).
fn tile_ex(t: &Theme, label: String, value: String, tip: Option<String>, note_visible: bool, id: &'static str) -> AnyElement {
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap(t.space(1))
        .flex_1()
        .min_w(t.rem(9.))
        .p(t.space(3))
        .rounded(t.rem(rem::RADIUS_LG))
        .bg(t.colors.surface)
        .child(div().small(t).text_color(t.colors.fg_muted).child(label))
        .child(div().typo(t, H2).child(value))
        // Keterangan (tanggal puncak, rentang streak, hari aktif) tampil langsung, juga sebagai tooltip bila terpotong.
        .when_some(tip, |d, tip| d.when(note_visible, |d| d.child(div().small(t).text_color(t.colors.fg_subtle).truncate().child(tip.clone()))).tooltip(text_tooltip(tip.into())))
        .into_any_element()
}

// ---------- render ----------

impl UsagePage {
    fn toolbar(&self, t: &Theme, i: &I18n, opts: &Options, me: WeakEntity<Self>) -> AnyElement {
        let views = [(View::Cost, "cost", "sigma"), (View::Tokens, "tokens", "database"), (View::Limits, "limits", "shield"), (View::Activity, "activity", "activity")];
        let cur_view = views.iter().find(|v| v.0 == self.view).map(|v| v.1).unwrap_or("cost");
        let me_v = me.clone();
        let view_tabs = tabs(
            "usage-view",
            views.iter().map(|(_, id, ic)| TabItem { value: (*id).into(), label: i.t(&format!("usage.page.view.{id}")).into(), icon: Some(*ic), disabled: false }).collect(),
            cur_view,
        )
        .on_change(move |v, _, cx| {
            let view = match v.as_ref() {
                "tokens" => View::Tokens,
                "limits" => View::Limits,
                "activity" => View::Activity,
                _ => View::Cost,
            };
            me_v.update(cx, |s, cx| s.set_view(view, cx)).ok();
        });
        let mut bar = div().flex().flex_wrap().items_center().gap(t.space(2)).child(view_tabs);
        if matches!(self.view, View::Cost | View::Tokens) {
            let ranges = [(UsageRange::Day, "day"), (UsageRange::Week, "week"), (UsageRange::Month, "month"), (UsageRange::Quarter, "quarter"), (UsageRange::Year, "year")];
            let cur = ranges.iter().find(|r| r.0 == self.range).map(|r| r.1).unwrap_or("week");
            let me_r = me.clone();
            let range_tabs = tabs("usage-range", ranges.iter().map(|(_, id)| TabItem { value: (*id).into(), label: i.t(&format!("usage.page.range.{id}")).into(), icon: None, disabled: false }).collect(), cur).on_change(move |v, _, cx| {
                let r = ranges.iter().find(|r| r.1 == v.as_ref()).map(|r| r.0).unwrap_or_default();
                me_r.update(cx, |s, cx| {
                    s.range = r;
                    cx.notify();
                })
                .ok();
            });
            let mut src_items: Vec<(SharedString, SharedString)> = vec![(ALL.into(), i.t("usage.page.allSources").into())];
            src_items.extend(opts.sources.iter().map(|(id, l)| (SharedString::from(id.clone()), SharedString::from(l.clone()))));
            let me_s = me.clone();
            let src = select("usage-source", src_items, self.source.clone().unwrap_or_else(|| ALL.into())).lead_icon("bot").on_change(move |v, _, cx| {
                me_s.update(cx, |s, cx| {
                    s.source = (v.as_ref() != ALL).then(|| v.to_string());
                    cx.notify();
                })
                .ok();
            });
            let mut proj_items: Vec<(SharedString, SharedString)> = vec![(ALL.into(), i.t("usage.page.allProjects").into()), (CHAT_PROJECT_FILTER.into(), i.t("usage.page.chatOnly").into())];
            proj_items.extend(opts.projects.iter().map(|(id, n)| (SharedString::from(id.clone()), SharedString::from(n.clone()))));
            let me_p = me.clone();
            let proj = select("usage-project", proj_items, self.project.clone().unwrap_or_else(|| ALL.into())).lead_icon("folder").on_change(move |v, _, cx| {
                me_p.update(cx, |s, cx| {
                    s.project = (v.as_ref() != ALL).then(|| v.to_string());
                    cx.notify();
                })
                .ok();
            });
            bar = bar.child(div().flex_1()).child(src).child(proj).child(range_tabs);
        }
        bar.into_any_element()
    }

    fn cost_tokens(&self, t: &Theme, i: &I18n, r: &UsageReport, cost_view: bool, cx: &Context<Self>, me: WeakEntity<Self>) -> AnyElement {
        let c = &t.colors;
        let pal = t.chart_series();
        let hourly = self.range == UsageRange::Day;
        // ---- ringkasan kiri ----
        let big = if cost_view {
            match r.total_cost {
                Some(v) => fmt_usd(v),
                None => i.t("usage.page.unpriced"),
            }
        } else {
            fmt_tokens(r.tokens.processed)
        };
        let mut summary = div()
            .flex()
            .flex_col()
            .gap(t.space(1))
            .child(div().typo(t, H1).child(big))
            .when(cost_view && r.cost_is_estimate, |d| {
                d.child(
                    div()
                        .id("usage-estimate")
                        .flex()
                        .items_center()
                        .gap(t.space(1))
                        .small(t)
                        .text_color(c.fg_muted)
                        .child(i.t("usage.page.estimate"))
                        .child(icon("info").size(IconSize::Sm).color(c.fg_subtle))
                        .tooltip(text_tooltip(i.t("usage.page.estimateTip").into())),
                )
            })
            .when(cost_view && r.cache_unknown_records > 0, |d| {
                d.child(
                    div()
                        .id("usage-cache-unknown")
                        .flex()
                        .items_start()
                        .gap(t.space(1))
                        .small(t)
                        .text_color(c.fg_muted)
                        .child(div().flex_none().pt(t.rem(0.125)).child(icon("info").size(IconSize::Sm).color(c.warning)))
                        .child(div().flex_1().min_w_0().child(i.tp(
                            "usage.page.cacheUnknown",
                            &[("n", &group_thousands(r.cache_unknown_records as u64)), ("cost", &fmt_usd(r.cache_unknown_cost))],
                        )))
                        .tooltip(text_tooltip(i.tp("usage.page.cacheUnknownTip", &[("tokens", &fmt_tokens(r.cache_unknown_input_tokens))]).into())),
                )
            })
            .child(
                div().small(t).text_color(c.fg_muted).child(format!(
                    "{} · {}",
                    i.tp("usage.page.sessions", &[("n", &group_thousands(r.sessions as u64))]),
                    i.tp("usage.page.messages", &[("n", &group_thousands(r.messages as u64))])
                )),
            );
        let rows = r.by_source.iter().map(|s| {
            let color = source_color(t, &s.source);
            let value = if cost_view { cost_text(i, s.cost, s.cost_is_estimate) } else { fmt_tokens(s.tokens.processed) };
            let line = if cost_view {
                i.tp("usage.page.shareCost", &[("pct", &fmt_pct(s.share_cost)), ("tokens", &fmt_tokens(s.tokens.processed))])
            } else {
                i.tp("usage.page.shareTokens", &[("pct", &fmt_pct(s.share_tokens)), ("cost", &cost_text(i, s.cost, s.cost_is_estimate))])
            };
            div()
                .flex()
                .flex_col()
                .gap(t.rem(0.125))
                .py(t.space(1))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .child(dot(t, color))
                        .child(model_logo_sized(t, cx, Some(&source_provider(&s.source)), None, &s.label, false, &format!("usage-src-{}", s.source), rem::ICON_SM))
                        .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(s.label.clone()))
                        .when(s.cache_unknown, |d| d.child(cache_mark(t, i, format!("usage-src-cu-{}", s.source))))
                        .child(div().small(t).text_color(c.fg_subtle).whitespace_nowrap().child(i.tp("usage.page.sessions", &[("n", &s.sessions.to_string())])))
                        .child(div().font_weight(FontWeight::MEDIUM).whitespace_nowrap().child(value)),
                )
                .child(div().pl(t.space(4)).small(t).text_color(c.fg_subtle).child(line))
        });
        summary = summary.child(div().mt(t.space(3)).flex().flex_col().children(rows));

        // ---- grafik ----
        let n = r.series.len();
        let series: Vec<ChartSeries> = r
            .by_source
            .iter()
            .map(|s| ChartSeries {
                color: source_color(t, &s.source),
                values: r
                    .series
                    .iter()
                    .map(|b| b.by_source.iter().find(|x| x.source == s.source).map(|x| if cost_view { x.cost.unwrap_or(0.) } else { x.tokens }).unwrap_or(0.))
                    .collect(),
            })
            .collect();
        let labels: Vec<SharedString> = if n == 0 {
            Vec::new()
        } else {
            let mut idx = vec![0, n / 2, n - 1];
            idx.dedup();
            idx.into_iter().map(|k| SharedString::from(r.series[k].label.clone())).collect()
        };
        let label_of = |src: &str| r.by_source.iter().find(|s| s.source == src).map(|s| s.label.clone()).unwrap_or_else(|| source_display_label(src));
        let tips: Vec<SharedString> = r
            .series
            .iter()
            .map(|b| {
                let total = if cost_view { cost_text(i, b.cost, false) } else { fmt_tokens(b.tokens) };
                let mut s = format!("{}\n{}: {}", b.label, i.t("usage.page.total"), total);
                for x in &b.by_source {
                    let v = if cost_view { cost_text(i, x.cost, false) } else { fmt_tokens(x.tokens) };
                    s.push_str(&format!("\n{}: {}", label_of(&x.source), v));
                }
                s.into()
            })
            .collect();
        let chart_title = match (cost_view, hourly) {
            (true, true) => "usage.page.chart.costHourly",
            (true, false) => "usage.page.chart.costDaily",
            (false, true) => "usage.page.chart.tokensHourly",
            (false, false) => "usage.page.chart.tokensDaily",
        };
        let chart = area_chart("usage-chart", series)
            .x_labels(labels)
            .tooltips(tips)
            .height_rem(13.)
            .y_format(move |v| if cost_view { fmt_usd(v).replace(".00", "") } else { fmt_tokens(v) });
        let top = div()
            .flex()
            .flex_wrap()
            .gap(t.space(5))
            .child(div().w(t.rem(18.)).flex_none().child(summary))
            .child(div().flex_1().min_w(t.rem(20.)).flex().flex_col().gap(t.space(2)).child(section_title(t, i.t(chart_title))).child(chart));

        // ---- total ----
        let tk = &r.tokens;
        let totals = div().flex().flex_col().gap(t.space(2)).child(section_title(t, i.t("usage.page.totals"))).child(
            div()
                .flex()
                .flex_wrap()
                .gap(t.space(2))
                .child(tile(t, i.t("usage.page.tokProcessed"), fmt_tokens(tk.processed), None, "usage-t-proc"))
                .child(tile(
                    t,
                    i.t("usage.page.tokCacheIn"),
                    fmt_tokens(tk.cache_read + tk.cache_write),
                    Some(i.tp("usage.page.cacheTip", &[("read", &fmt_tokens(tk.cache_read)), ("write", &fmt_tokens(tk.cache_write))])),
                    "usage-t-cache",
                ))
                .child(tile(t, i.t("usage.page.tokUncached"), fmt_tokens(tk.input_uncached), None, "usage-t-unc"))
                .child(tile(t, i.t("usage.page.tokOutput"), fmt_tokens(tk.output + tk.reasoning), Some(i.tp("usage.page.reasoningTip", &[("n", &fmt_tokens(tk.reasoning))])), "usage-t-out"))
                .child(tile(t, i.t("usage.page.cacheSavings"), fmt_usd(r.cache_savings), Some(i.t("usage.page.cacheSavingsTip")), "usage-t-save")),
        );

        // ---- per jenis ----
        let kinds: [(&str, f64, Hsla); 4] = if cost_view {
            let ct = &r.cost_by_type;
            [("input", ct.input, pal[3]), ("cacheRead", ct.cache_read, pal[2]), ("cacheWrite", ct.cache_write, pal[4]), ("output", ct.output, pal[1])]
        } else {
            [("input", tk.input_uncached, pal[3]), ("cacheRead", tk.cache_read, pal[2]), ("cacheWrite", tk.cache_write, pal[4]), ("output", tk.output + tk.reasoning, pal[1])]
        };
        let kind_total: f64 = kinds.iter().map(|k| k.1).sum();
        let legend = kinds.iter().map(|(id, v, color)| {
            let val = if cost_view { fmt_usd(*v) } else { fmt_tokens(*v) };
            let share = if kind_total > 0. { v / kind_total } else { 0. };
            div()
                .flex()
                .items_center()
                .gap(t.space(2))
                .child(dot(t, *color))
                .child(div().text_color(c.fg_muted).child(i.t(&format!("usage.page.type.{id}"))))
                .child(div().font_weight(FontWeight::MEDIUM).child(val))
                .child(div().small(t).text_color(c.fg_subtle).child(fmt_pct(share)))
        });
        let by_type = div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(section_title(t, i.t(if cost_view { "usage.page.costByType" } else { "usage.page.tokensByType" })))
            .child(segment_bar(t, &kinds.iter().map(|k| (k.1, k.2)).collect::<Vec<_>>()))
            .child(div().flex().flex_wrap().gap_x(t.space(5)).gap_y(t.space(1)).children(legend));

        // ---- rincian ----
        let breakdown = self.breakdown(t, i, r, cost_view, cx, me);

        let mut col = div().flex().flex_col().gap(t.space(6)).child(top).child(totals).child(by_type).child(breakdown);
        if !r.unpriced_models.is_empty() {
            col = col.child(div().small(t).text_color(c.fg_subtle).child(i.tp("usage.page.unpricedNote", &[("list", &r.unpriced_models.join(", "))])));
        }
        col.into_any_element()
    }

    fn breakdown(&self, t: &Theme, i: &I18n, r: &UsageReport, cost_view: bool, cx: &Context<Self>, me: WeakEntity<Self>) -> AnyElement {
        let c = &t.colors;
        let hourly = self.range == UsageRange::Day;
        let details = [(Detail::Model, "model", "brain"), (Detail::Day, if hourly { "hour" } else { "day" }, "clock"), (Detail::Project, "project", "folder"), (Detail::Session, "session", "chat")];
        let cur = details.iter().find(|d| d.0 == self.detail).map(|d| d.1).unwrap_or("model");
        let dtabs = tabs("usage-detail", details.iter().map(|(_, id, ic)| TabItem { value: (*id).into(), label: i.t(&format!("usage.page.detail.{id}")).into(), icon: Some(*ic), disabled: false }).collect(), cur).on_change(move |v, _, cx| {
            let d = match v.as_ref() {
                "day" | "hour" => Detail::Day,
                "project" => Detail::Project,
                "session" => Detail::Session,
                _ => Detail::Model,
            };
            me.update(cx, |s, cx| {
                s.detail = d;
                cx.notify();
            })
            .ok();
        });

        // Baris generik: (lead, nama, sub, warna garis, biaya teks, porsi, token).
        struct Row {
            lead: AnyElement,
            name: String,
            sub: Option<String>,
            color: Hsla,
            cost: String,
            share: f64,
            tokens: f64,
            cache_unknown: bool,
        }
        let total_cost = r.total_cost.unwrap_or(0.);
        let total_tok = r.tokens.processed;
        let share_of = |cost: Option<f64>, tok: f64| {
            if cost_view {
                if total_cost > 0. { cost.unwrap_or(0.) / total_cost } else { 0. }
            } else if total_tok > 0. {
                tok / total_tok
            } else {
                0.
            }
        };
        let neutral = t.chart_series()[0];
        let folder = |t: &Theme| icon("folder").size(IconSize::Sm).color(t.colors.fg_muted).into_any_element();
        let rows: Vec<Row> = match self.detail {
            Detail::Model => r
                .by_model
                .iter()
                .enumerate()
                .map(|(k, m)| Row {
                    lead: model_logo_sized(t, cx, Some(&m.provider_id), Some(&m.model_id), &m.model_id, false, &format!("usage-m-{k}"), rem::ICON_SM),
                    name: m.model_id.clone(),
                    sub: Some({
                        // Provider dan sumber sering sama (mis. agent ACP): tampilkan sekali.
                        let (p, src) = (provider_name(&m.provider_id), source_display_label(&m.source));
                        if p.eq_ignore_ascii_case(&src) { src } else { format!("{p} · {src}") }
                    }),
                    color: source_color(t, &m.source),
                    cost: if m.priced || m.cost.is_some() { cost_text(i, m.cost, m.cost_is_estimate) } else { i.t("usage.page.unpriced") },
                    share: if cost_view { m.share_cost } else { m.share_tokens },
                    tokens: all_tokens(&m.tokens),
                    cache_unknown: m.cache_unknown,
                })
                .collect(),
            Detail::Day if hourly => r
                .by_hour
                .iter()
                .map(|h| Row {
                    lead: icon("clock").size(IconSize::Sm).color(c.fg_muted).into_any_element(),
                    name: h.label.clone(),
                    sub: Some(i.tp("usage.page.messages", &[("n", &h.messages.to_string())])),
                    color: neutral,
                    cost: cost_text(i, h.cost, h.cost_is_estimate),
                    share: share_of(h.cost, h.tokens.processed),
                    tokens: h.tokens.processed,
                    cache_unknown: false,
                })
                .collect(),
            Detail::Day => r
                .by_day
                .iter()
                .map(|d| Row {
                    lead: icon("clock").size(IconSize::Sm).color(c.fg_muted).into_any_element(),
                    name: fmt_date(i, &d.date),
                    sub: Some(format!("{} · {}", i.tp("usage.page.sessions", &[("n", &d.sessions.to_string())]), i.tp("usage.page.messages", &[("n", &d.messages.to_string())]))),
                    color: neutral,
                    cost: cost_text(i, d.cost, d.cost_is_estimate),
                    share: share_of(d.cost, d.tokens.processed),
                    tokens: d.tokens.processed,
                    cache_unknown: false,
                })
                .collect(),
            Detail::Project => r
                .by_project
                .iter()
                .map(|p| Row {
                    lead: if p.project_id.is_none() { icon("chat").size(IconSize::Sm).color(c.fg_muted).into_any_element() } else { folder(t) },
                    name: if p.project_id.is_none() { i.t("usage.page.chatOnly") } else { p.project_name.clone() },
                    sub: Some(i.tp("usage.page.sessions", &[("n", &p.sessions.to_string())])),
                    color: neutral,
                    cost: cost_text(i, p.cost, p.cost_is_estimate),
                    share: if cost_view { p.share_cost } else { p.share_tokens },
                    tokens: p.tokens.processed,
                    cache_unknown: false,
                })
                .collect(),
            Detail::Session => r
                .by_session
                .iter()
                .map(|s| {
                    let mut sub = s.project_name.clone().unwrap_or_else(|| i.t("usage.page.chatOnly"));
                    if s.children_count > 0 {
                        sub.push_str(&format!(" · {}", i.tp("usage.page.subagents", &[("n", &s.children_count.to_string())])));
                    }
                    Row {
                        lead: icon("chat").size(IconSize::Sm).color(c.fg_muted).into_any_element(),
                        name: s.title.clone().filter(|x| !x.trim().is_empty()).unwrap_or_else(|| i.t("usage.page.untitled")),
                        sub: Some(sub),
                        color: neutral,
                        cost: cost_text(i, s.cost, s.cost_is_estimate),
                        share: share_of(s.cost, s.tokens.processed),
                        tokens: s.tokens.processed,
                        cache_unknown: false,
                    }
                })
                .collect(),
        };
        let hidden = rows.len().saturating_sub(MAX_ROWS);
        let num_w = t.rem(2.);
        let cost_w = t.rem(6.5);
        let share_w = t.rem(4.);
        let tok_w = t.rem(5.);
        let head = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(2))
            .pb(t.space(1))
            .small(t)
            .text_color(c.fg_subtle)
            .child(div().w(num_w).child("#"))
            .child(div().flex_1().child(i.t("usage.page.col.name")))
            .child(div().w(cost_w).text_right().child(i.t("usage.page.col.cost")))
            .child(div().w(share_w).text_right().child(i.t("usage.page.col.share")))
            .child(div().w(tok_w).text_right().child(i.t("usage.page.col.tokens")));
        let hover = c.hover;
        let body = rows.into_iter().take(MAX_ROWS).enumerate().map(|(k, row)| {
            div()
                .id(("usage-row", k))
                .flex()
                .items_center()
                .gap(t.space(2))
                .px(t.space(2))
                .py(t.space(1) * 1.5)
                .rounded(t.rem(rem::RADIUS_MD))
                .hover(move |s| s.bg(hover))
                .child(div().w(num_w).small(t).text_color(c.fg_subtle).child((k + 1).to_string()))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .child(row.lead)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w_0()
                                .gap(t.rem(0.125))
                                .child(div().flex().items_center().gap(t.space(1)).min_w_0().child(div().min_w_0().truncate().child(row.name)).when(row.cache_unknown, |d| d.child(cache_mark(t, i, format!("usage-row-cu-{k}")))))
                                .child(div().h(t.rem(0.125)).w(gpui::relative(row.share.clamp(0.02, 1.) as f32)).rounded_full().bg(row.color.opacity(0.7)))
                                .children(row.sub.map(|s| div().truncate().small(t).text_color(c.fg_subtle).child(s))),
                        ),
                )
                .child(div().w(cost_w).text_right().whitespace_nowrap().child(row.cost))
                .child(div().w(share_w).text_right().text_color(c.fg_muted).child(fmt_pct(row.share)))
                .child(div().w(tok_w).text_right().text_color(c.fg_muted).child(fmt_tokens(row.tokens)))
        });
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(div().flex().flex_wrap().items_center().justify_between().gap(t.space(2)).child(section_title(t, i.t("usage.page.breakdown"))).child(dtabs))
            .child(div().flex().flex_col().child(head).children(body))
            .when(hidden > 0, |d| d.child(div().small(t).text_color(c.fg_subtle).child(i.tp("usage.page.more", &[("n", &hidden.to_string())]))))
            .into_any_element()
    }

    fn limits(&mut self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> AnyElement {
        let c = &t.colors;
        let ids = crate::core::quota::limit_providers(cx);
        let Some(q) = QuotaStore::try_global(cx) else { return div().into_any_element() };
        // Provider baru (mis. agent ACP yang baru terdeteksi) belum punya entri: minta datanya sekali (idempoten).
        if ids.iter().any(|p| !q.read(cx).entries().contains_key(p)) {
            let ids2 = ids.clone();
            q.update(cx, |q, cx| q.ensure_many(&ids2, cx));
        }
        let entries = q.read(cx).entries().clone();
        let id_loc = i.locale == Locale::Id;
        let now = now_ms();
        let groups = ids.iter().map(|pid| {
            let entry = entries.get(pid).cloned().unwrap_or_default();
            let name = provider_name(pid);
            let mut head = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(t.space(2))
                .child(model_logo_sized(t, cx, Some(pid), None, &name, entry.in_flight, &format!("usage-q-{pid}"), rem::ICON_MD))
                .child(div().min_w_0().truncate().typo(t, H4).child(name.clone()));
            if let Some(plan) = entry.snapshot.as_ref().and_then(|s| s.plan.clone()) {
                head = head.child(crate::ui::badge(i.tp("usage.page.limits.plan", &[("plan", &plan)])));
            }
            head = head.child(div().flex_1());
            if entry.checked_at_ms > 0 {
                head = head.child(div().small(t).text_color(c.fg_subtle).child(i.tp("usage.page.limits.checked", &[("ago", &format_ago(entry.checked_at_ms, now, id_loc))])));
            }
            let mut body = div().flex().flex_col().gap(t.space(2));
            let status_line = |text: String, color: Hsla| div().small(t).text_color(color).child(text);
            match &entry.status {
                QuotaStatus::Idle | QuotaStatus::Loading => {
                    body = body.child(div().flex().items_center().gap(t.space(2)).child(working(format!("usage-ql-{pid}")).size(WorkingSize::Sm)).child(status_line(i.t("usage.page.limits.loading"), c.fg_subtle)));
                }
                QuotaStatus::Local => body = body.child(status_line(i.t("usage.quotaLocal"), c.fg_subtle)),
                QuotaStatus::Unsupported(reason) => body = body.child(status_line(i.tp("usage.page.limits.unsupported", &[("reason", reason)]), c.fg_subtle)),
                QuotaStatus::Error(msg) => body = body.child(status_line(i.tp("usage.page.limits.error", &[("error", msg)]), c.warning)),
                QuotaStatus::Available => {}
            }
            if let Some(snap) = &entry.snapshot {
                if snap.windows.is_empty() {
                    body = body.child(status_line(i.t("usage.page.limits.noWindows"), c.fg_subtle));
                } else {
                    let accent = source_color(t, &crate::core::usage_ledger::source_id_for_provider(pid));
                    body = body.child(div().flex().flex_wrap().gap(t.space(2)).children(snap.windows.iter().map(|w| quota_card(t, i, w, now, id_loc, accent))));
                }
            }
            div().flex().flex_col().gap(t.space(2)).child(head).child(body).into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .gap(t.space(6))
            .child(div().small(t).text_color(c.fg_subtle).child(i.t("usage.page.limits.note")))
            .children(groups)
            .into_any_element()
    }

    fn activity_view(&self, t: &Theme, i: &I18n, a: &ActivityData, cx: &Context<Self>) -> AnyElement {
        let c = &t.colors;
        let r = &a.report;
        let weekdays = i.t("usage.page.weekdays");
        let weekdays: Vec<&str> = weekdays.split(',').collect();
        let months = i.t("usage.page.months");
        let months: Vec<&str> = months.split(',').collect();
        let days_n = |n: usize| i.tp("usage.page.days", &[("n", &n.to_string())]);
        let longest_tip = match (&r.longest_streak_start, &r.longest_streak_end) {
            (Some(s), Some(e)) if r.longest_streak > 0 => Some(format!("{} – {}", fmt_date(i, s), fmt_date(i, e))),
            _ => None,
        };
        let stats = div()
            .flex()
            .flex_wrap()
            .gap(t.space(2))
            .child(tile_ex(t, i.t("usage.page.yearTokens"), fmt_tokens(r.total_tokens), Some(i.tp("usage.page.activeDays", &[("n", &r.active_days.to_string())])), true, "usage-a-tok"))
            .child(tile_ex(
                t,
                i.t("usage.page.peakDay"),
                r.peak_day.as_ref().map(|d| fmt_tokens(d.tokens)).unwrap_or_else(|| "—".into()),
                r.peak_day.as_ref().map(|d| fmt_date(i, &d.date)),
                true,
                "usage-a-peak",
            ))
            .child(tile(t, i.t("usage.page.messagesStat"), group_thousands(r.total_messages as u64), None, "usage-a-msg"))
            .child(tile(t, i.t("usage.page.currentStreak"), days_n(r.current_streak), None, "usage-a-cur"))
            .child(tile_ex(t, i.t("usage.page.longestStreak"), days_n(r.longest_streak), longest_tip, true, "usage-a-long"));

        // ---- peta aktivitas: kolom = minggu (Senin..Minggu) ----
        let max_tok = r.days.iter().map(|d| d.tokens).fold(0f64, f64::max);
        let parse = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
        let lead = r.days.first().and_then(|d| parse(&d.date)).map(|d| chrono::Datelike::weekday(&d).num_days_from_monday() as usize).unwrap_or(0);
        let mut cols: Vec<[Option<HeatCell>; 7]> = Vec::new();
        let mut labels: Vec<Option<SharedString>> = Vec::new();
        let mut last_month: Option<u32> = None;
        for (k, d) in r.days.iter().enumerate() {
            let pos = k + lead;
            let (col, row) = (pos / 7, pos % 7);
            if col >= cols.len() {
                cols.push(Default::default());
                labels.push(None);
            }
            let date = parse(&d.date);
            if let Some(m) = date.map(|x| chrono::Datelike::month(&x))
                && last_month != Some(m)
            {
                last_month = Some(m);
                // Label hanya pada kolom yang memuat awal bulan (kecuali kolom pertama), agar tidak berimpitan.
                if col > 0 || row == 0 {
                    labels[col] = months.get(m as usize - 1).map(|s| SharedString::from(s.to_string()));
                }
            }
            let level = if d.tokens <= 0. || max_tok <= 0. { 0 } else { (1. + 3.999 * (d.tokens / max_tok).sqrt()).floor().clamp(1., 4.) as u8 };
            let tip = i.tp("usage.page.heatTip", &[("date", &fmt_date(i, &d.date)), ("tokens", &fmt_tokens(d.tokens)), ("n", &d.messages.to_string())]);
            cols[col][row] = Some(HeatCell { level, tip: tip.into() });
        }
        let heat_color = c.accent;
        let heat = div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(section_title(t, i.t("usage.page.heatTitle")))
            .child(div().id("usage-heat-scroll").overflow_x_scroll().child(heatmap("usage-heat", cols, heat_color).month_labels(labels)))
            .child(div().flex().justify_end().child(heat_legend(t, heat_color, i.t("usage.page.heatLess"), i.t("usage.page.heatMore"))));

        // ---- insight ----
        let insight_row = |label: String, value: String, sub: Option<String>| {
            div()
                .flex()
                .items_center()
                .gap(t.space(2))
                .py(t.space(1))
                .child(div().flex_1().text_color(c.fg_muted).child(label))
                .children(sub.map(|s| div().small(t).text_color(c.fg_subtle).child(s)))
                .child(div().font_weight(FontWeight::MEDIUM).child(value))
        };
        let none = || "—".to_string();
        let insight = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(t.rem(18.))
            .gap(t.space(1))
            .child(section_title(t, i.t("usage.page.insight")))
            .child(insight_row(i.t("usage.page.topSource"), r.top_source.as_ref().map(|s| s.label.clone()).unwrap_or_else(none), r.top_source.as_ref().map(|s| fmt_pct(s.share))))
            .child(insight_row(i.t("usage.page.topModel"), r.top_model.as_ref().map(|s| s.label.clone()).unwrap_or_else(none), r.top_model.as_ref().map(|s| fmt_pct(s.share))))
            .child(insight_row(
                i.t("usage.page.busiestDay"),
                r.busiest_weekday.as_ref().and_then(|w| weekdays.get(w.weekday as usize)).map(|s| s.to_string()).unwrap_or_else(none),
                r.busiest_weekday.as_ref().map(|w| fmt_tokens(w.tokens)),
            ))
            .child(insight_row(i.t("usage.page.estCost"), cost_text(i, a.year_cost, a.year_estimate), None));
        let bar_color = c.fg_muted;
        let usage_rows = r.model_usage.iter().take(10).enumerate().map(|(k, m)| {
            div()
                .flex()
                .items_center()
                .gap(t.space(2))
                .py(t.space(1))
                .child(model_logo_sized(t, cx, Some(&m.provider_id), Some(&m.model_id), &m.model_id, false, &format!("usage-mu-{k}"), rem::ICON_SM))
                .child(div().w(t.rem(10.)).flex_none().truncate().child(m.model_id.clone()))
                .child(div().flex_1().child(progress_bar_colored(t, m.share as f32, bar_color)))
                .child(div().w(t.rem(3.)).text_right().small(t).text_color(c.fg_muted).child(fmt_pct(m.share)))
        });
        let model_usage = div().flex().flex_col().flex_1().min_w(t.rem(18.)).gap(t.space(1)).child(section_title(t, i.t("usage.page.modelUsage"))).children(usage_rows);
        div()
            .flex()
            .flex_col()
            .gap(t.space(6))
            .child(stats)
            .child(heat)
            .child(div().flex().flex_wrap().gap(t.space(6)).child(insight).child(model_usage))
            .into_any_element()
    }
}

/// Penanda kecil "rincian cache tidak diketahui" (ikon info + tooltip) untuk baris sumber/model.
fn cache_mark(t: &Theme, i: &I18n, id: String) -> AnyElement {
    div()
        .id(SharedString::from(id))
        .flex_none()
        .child(icon("info").size(IconSize::Sm).color(t.colors.warning))
        .tooltip(text_tooltip(i.t("usage.page.cacheUnknownRowTip").into()))
        .into_any_element()
}

/// Batang kuota: isi = porsi terpakai (`used`), arsir tint = porsi waktu jendela yang sudah berjalan, garis tipis = "sekarang".
/// Pemakaian melewati garis berarti laju lebih cepat dari waktu. Tanpa data periode → batang biasa.
fn quota_bar(t: &Theme, i: &I18n, w: &QuotaWindow, used: f32, fill: Hsla, now: i64, id_loc: bool) -> AnyElement {
    let c = &t.colors;
    let Some(elapsed) = crate::core::quota::elapsed_fraction(w, now) else {
        return progress_bar_colored(t, used, fill).into_any_element();
    };
    let e = elapsed as f32;
    let reset = w.resets_at_ms.map(|ms| format_reset(ms, now, id_loc)).unwrap_or_default();
    let tip = i.tp("usage.page.limits.elapsedTip", &[("pct", &format!("{:.0}", elapsed * 100.)), ("reset", &reset)]);
    let bar_h = t.rem(0.5);
    div()
        .id(SharedString::from(format!("usage-qbar-{}", w.label)))
        .relative()
        .w_full()
        .h(bar_h)
        .rounded_full()
        .overflow_hidden()
        .bg(c.hover)
        // Arsir waktu berjalan (tint transparan dari teks, terlihat di gelap & terang).
        .child(div().absolute().top_0().left_0().h_full().w(gpui::relative(e)).bg(c.fg.opacity(0.14)))
        .child(div().absolute().top_0().left_0().h_full().w(gpui::relative(used.clamp(0., 1.))).rounded_full().bg(fill))
        // Garis penanda "sekarang".
        .child(div().absolute().top_0().h_full().left(gpui::relative(e)).w(t.rem(0.125)).ml(-t.rem(0.0625)).bg(c.fg_muted))
        .tooltip(text_tooltip(tip.into()))
        .into_any_element()
}

fn quota_card(t: &Theme, i: &I18n, w: &QuotaWindow, now: i64, id_loc: bool, accent: Hsla) -> AnyElement {
    let c = &t.colors;
    let lvl = quota_level(w.remaining_percent);
    let fill = match lvl {
        "high" => c.danger,
        "warn" => c.warning,
        _ => accent.opacity(0.75),
    };
    let value = match w.remaining_percent {
        Some(r) if r <= 0.5 => i.t("usage.page.limits.exhausted"),
        Some(r) => i.tp("usage.page.limits.left", &[("pct", &format!("{r:.0}"))]),
        None => w.detail.clone().unwrap_or_else(|| "—".into()),
    };
    let reset = w.resets_at_ms.map(|ms| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(t.space(1))
            .px(t.space(2))
            .h(t.rem(rem::CONTROL_SM))
            .rounded_full()
            .bg(c.hover)
            .small(t)
            .text_color(c.fg_muted)
            .child(icon("refresh").size(IconSize::Sm).color(c.fg_subtle))
            .child(format_reset(ms, now, id_loc))
    });
    div()
        .flex()
        .flex_col()
        .gap(t.space(2))
        .flex_1()
        .min_w(t.rem(14.))
        .p(t.space(3))
        .rounded(t.rem(rem::RADIUS_LG))
        .bg(c.surface)
        .child(div().flex().items_center().gap(t.space(2)).child(div().flex_1().min_w_0().truncate().typo(t, LABEL).text_color(c.fg_muted).child(w.label.clone())).children(reset))
        .child(div().typo(t, H2).text_color(if lvl == "ok" { c.fg } else { fill }).child(value))
        .when_some(w.remaining_percent, |d, r| d.child(quota_bar(t, i, w, (1. - r / 100.) as f32, fill, now, id_loc)))
        .when(w.remaining_percent.is_some(), |d| d.children(w.detail.clone().map(|x| div().small(t).text_color(c.fg_subtle).child(x))))
        .into_any_element()
}

impl Render for UsagePage {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let c = t.colors.clone();
        let me = cx.entity().downgrade();
        let app = self.app.clone();
        let store = UsageStore::try_global(cx);
        let (loaded, bf, empty) = store
            .as_ref()
            .map(|u| {
                let u = u.read(cx);
                (u.is_loaded(), u.backfill_state().clone(), u.records().is_empty())
            })
            .unwrap_or((false, Default::default(), true));

        // ---- status pemindaian & tombol muat ulang ----
        let mut status = div().flex().items_center().gap(t.space(2)).small(&t).text_color(c.fg_muted);
        if bf.running {
            let text = if bf.total_sessions > 0 {
                i.tp("usage.page.scanning", &[("done", &bf.done_sessions.to_string()), ("total", &bf.total_sessions.to_string())])
            } else {
                i.t("usage.page.scanningStart")
            };
            status = status.child(working("usage-scan").size(WorkingSize::Sm)).child(text);
        } else if let Some(err) = &bf.error {
            status = status.child(div().id("usage-scan-err").max_w(t.rem(24.)).truncate().text_color(c.warning).child(i.tp("usage.page.scanError", &[("error", err)])).tooltip(text_tooltip(err.clone().into())));
        }
        let limits_loading = self.view == View::Limits && QuotaStore::try_global(cx).is_some_and(|q| q.read(cx).entries().values().any(|e| e.in_flight));
        let me_r = me.clone();
        let reload = icon_button("usage-reload", "refresh", i.t(if self.view == View::Limits { "usage.page.refreshLimits" } else { "usage.page.refresh" }))
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Ghost)
            .loading(if self.view == View::Limits { limits_loading } else { bf.running })
            .on_click(move |_, _, cx| {
                me_r.update(cx, |s, cx| s.reload(cx)).ok();
            });
        let back = icon_button("usage-back", "arrow_left", i.t("usage.page.back"))
            .variant(ButtonVariant::Ghost)
            .on_click(move |_, _, cx| app.update(cx, |a, cx| a.push("/", cx)))
            .into_any_element();
        let header = page_title(&t, Some(back), i.t("usage.page.title"), Some(i.t("usage.page.subtitle").into()), vec![status.into_any_element(), reload.into_any_element()]);

        // ---- isi ----
        let opts = self.ensure_options(cx);
        let toolbar = self.toolbar(&t, &i, &opts, me.clone());
        let body: AnyElement = if self.view == View::Limits {
            self.limits(&t, &i, cx)
        } else if !loaded {
            div().flex().items_center().gap(t.space(2)).py(t.space(7)).justify_center().text_color(c.fg_muted).child(working("usage-loading")).child(i.t("usage.page.loading")).into_any_element()
        } else if empty {
            empty_state("activity", i.t("usage.page.emptyTitle"), i.t("usage.page.emptyBody")).into_any_element()
        } else if self.view == View::Activity {
            match self.ensure_activity(cx) {
                Some(a) => self.activity_view(&t, &i, &a, cx),
                None => div().into_any_element(),
            }
        } else {
            match self.ensure_report(cx) {
                Some(r) if r.messages == 0 => div()
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .py(t.space(7))
                    .items_center()
                    .text_color(c.fg_muted)
                    .child(icon("activity").size(IconSize::Lg).color(c.fg_subtle))
                    .child(i.t("usage.page.noData"))
                    .into_any_element(),
                Some(r) => self.cost_tokens(&t, &i, &r, self.view == View::Cost, cx, me.clone()),
                None => div().into_any_element(),
            }
        };
        div().flex().flex_col().size_full().bg(c.bg).child(
            div()
                .id("usage-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(div().mx_auto().w_full().max_w(t.rem(64.)).p(t.space(5)).flex().flex_col().gap(t.space(5)).child(header).child(toolbar).child(body)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_format_helpers() {
        assert_eq!(fmt_usd(1342.123), "$1,342.12");
        assert_eq!(fmt_usd(0.004), "<$0.01");
        assert_eq!(fmt_usd(0.), "$0.00");
        assert_eq!(fmt_tokens(238_400_000.), "238M");
        assert_eq!(fmt_tokens(1_200.).replace(',', "."), "1.2K");
        assert_eq!(fmt_tokens(2_000.), "2K");
        assert_eq!(fmt_tokens(512.), "512");
        assert_eq!(fmt_pct(0.004), "<1%");
        assert_eq!(fmt_pct(0.5), "50%");
        assert_eq!(group_thousands(1234567), "1,234,567");
    }
}
