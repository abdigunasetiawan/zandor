//! Pemilih model — port ModelPicker.tsx, ModelRow.tsx, ModelPingTab.tsx, dan model-ping.ts. Popover di atas pemicu dengan
//! tab vertikal: Model (cari, Terakhir digunakan, Disematkan, semua provider — bisa dilipat), Uji (ping semua/per
//! provider/per model; urut & kelompok), lalu satu tab per provider. Model tersembunyi di Pengaturan tidak tampil,
//! kecuali yang sedang dipakai.
//!
//! Komponen mandiri (`ModelPicker`) yang dipakai ulang di mana pun ada input model: composer chat, dialog Orkestrator,
//! dst. Pemilik (host) menyetel `models`/`current`/`variant`, menggambar pemicunya sendiri, menempelkan
//! [`ModelPicker::overlay`] di sebelah pemicu, dan berlangganan [`ModelPickerEvent`].
use crate::core::chat_store::ChatStore;
use crate::core::engine::{ModelOption, ModelRef};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{icon, icon_button, ButtonVariant, ControlSize, IconSize, TextInput, TypeExt};
use gpui::{div, prelude::*, AnyElement, App, Context, Entity, EventEmitter, FontWeight, IntoElement, SharedString, Window};
use std::collections::HashSet;
use crate::core::model_prefs::{ModelPrefsStore, Ref};
use crate::core::pings::{ping_label, PingState, PingStore};
use crate::shell::widgets::{model_logo_sized, model_logo_slot};

pub(super) fn model_key(m: &ModelOption) -> String {
    format!("{}/{}", m.provider_id, m.model_id)
}

/// Id grup rail untuk semua model engine OpenCode (bukan agent ACP). Sama dengan id provider Zen agar logonya OpenCode.
const ENGINE_GROUP: &str = "opencode";

/// Grup rail untuk satu provider: agent ACP dan koneksi dari Kunci API (`own`) masing-masing punya tab sendiri;
/// sisanya (model bawaan opencode + provider konfigurasi OpenCode pengguna) masuk grup OpenCode.
fn rail_group(id: &str, name: &str, engine_name: &str, own: &HashSet<String>) -> (String, String) {
    // Awalan `acp-` juga dicek: agent katalog yang belum terdaftar ulang tetap dianggap agent.
    if id.starts_with("acp-") || crate::core::acp::is_acp_provider(id) || (id != ENGINE_GROUP && own.contains(id)) {
        (id.to_string(), name.to_string())
    } else {
        (ENGINE_GROUP.to_string(), engine_name.to_string())
    }
}

/// Urutan provider di grup engine: model bawaan opencode dulu, lalu provider dari konfigurasi OpenCode
/// (urutan di antaranya tetap).
fn engine_rank(id: &str) -> u8 {
    u8::from(id != ENGINE_GROUP)
}

/// Provider di grup engine beserta jumlah modelnya, mengikuti urutan kemunculan.
fn engine_providers(models: &[ModelOption]) -> Vec<(String, String, usize)> {
    let mut out: Vec<(String, String, usize)> = vec![];
    for m in models {
        match out.iter_mut().find(|p| p.0 == m.provider_id) {
            Some(p) => p.2 += 1,
            None => out.push((m.provider_id.clone(), m.provider_name.clone(), 1)),
        }
    }
    out
}

fn matches(m: &ModelOption, q: &str) -> bool {
    q.is_empty() || m.name.to_lowercase().contains(q) || m.provider_name.to_lowercase().contains(q) || m.model_id.to_lowercase().contains(q)
}

// ---- model-ping.ts ----
const STATUS_ORDER: [&str; 10] = ["ok", "ratelimit", "auth", "notfound", "server", "network", "invalid", "pending", "untested", "unsupported"];
fn status_rank(k: &str) -> usize {
    STATUS_ORDER.iter().position(|x| *x == k).unwrap_or(STATUS_ORDER.len())
}
pub(super) fn status_key(s: Option<&PingState>) -> String {
    match s {
        None => "untested".into(),
        Some(PingState::Pending) => "pending".into(),
        Some(PingState::Done(r)) => if r.ok { "ok".into() } else { r.kind.clone() },
    }
}
fn latency_of(s: Option<&PingState>) -> u64 {
    match s {
        Some(PingState::Done(r)) => r.latency_ms,
        _ => u64::MAX,
    }
}
pub(super) fn sort_rows(rows: &mut [(ModelOption, Option<PingState>)], by: &str) {
    // Kunci dihitung sekali per baris (bukan di dalam pembanding: menghindari alokasi String O(n log n)).
    rows.sort_by_cached_key(|(m, st)| {
        let name = m.name.to_lowercase();
        match by {
            "provider" => (m.provider_name.to_lowercase(), 0u64, name),
            "status" => (String::new(), status_rank(&status_key(st.as_ref())) as u64, name),
            "latency" => (String::new(), latency_of(st.as_ref()), name),
            _ => (String::new(), 0, name),
        }
    });
}
pub(super) fn group_rows(rows: Vec<(ModelOption, Option<PingState>)>, by: &str) -> Vec<(String, Vec<(ModelOption, Option<PingState>)>)> {
    if by == "none" {
        return vec![(String::new(), rows)];
    }
    let mut out: Vec<(String, Vec<(ModelOption, Option<PingState>)>)> = vec![];
    for r in rows {
        let id = if by == "provider" { r.0.provider_id.clone() } else { status_key(r.1.as_ref()) };
        match out.iter_mut().find(|(g, _)| *g == id) {
            Some((_, v)) => v.push(r),
            None => out.push((id, vec![r])),
        }
    }
    if by == "provider" {
        out.sort_by(|a, b| a.1[0].0.provider_name.to_lowercase().cmp(&b.1[0].0.provider_name.to_lowercase()));
    } else {
        out.sort_by_key(|g| status_rank(&g.0));
    }
    out
}

/// Peristiwa pemilih model untuk host.
#[derive(Clone, Debug, PartialEq)]
pub enum ModelPickerEvent {
    /// Model dipilih; `None` = opsi warisan (mis. "Sama dengan sesi utama").
    Model(Option<ModelRef>),
    /// Tingkat penalaran dipilih; `None` = bawaan provider. Popover sudah ditutup.
    Variant(Option<String>),
    /// Popover ditutup (klik di luar, Escape, Kelola provider).
    Closed,
}

pub struct ModelPicker {
    pub open: bool,
    tab: String,
    expanded: HashSet<String>,
    folded: HashSet<String>,
    /// Grup engine: hanya tampilkan model satu provider (None = semua provider).
    engine_filter: Option<String>,
    sort: String,
    group: String,
    /// Daftar virtual tab Models (dibuat saat pertama dirender; di-reset bila jumlah entri berubah).
    list: Option<gpui::ListState>,
    ping_list: Option<gpui::ListState>,
    search: Entity<TextInput>,
    /// Semua model yang bisa dipilih (diisi host).
    pub models: Vec<ModelOption>,
    /// Model & varian yang sedang terpilih (diisi host).
    pub current: Option<ModelRef>,
    pub variant: Option<String>,
    /// Opsi khusus sesi chat di kolom kanan: Kecepatan, Ultracode, Auto compact.
    pub chat_options: bool,
    /// Label opsi warisan di atas daftar (mis. "Sama dengan sesi utama"); `None` = tidak ada.
    pub inherit: Option<String>,
}

impl EventEmitter<ModelPickerEvent> for ModelPicker {}

/// Entri daftar tab Uji: hanya data; elemennya dibangun lazy oleh list virtual untuk baris yang terlihat.
#[derive(Clone)]
enum PingItem {
    Head { gid: String, title: String, ids: Vec<(String, String)>, pending: bool },
    Row(ModelOption, Option<PingState>),
}

fn ping_status_label(i: &I18n, k: &str) -> String {
    match k {
        "untested" => i.t("mp.st.untested"),
        "unsupported" => i.t("mp.st.unsupported"),
        "pending" => i.t("pv.pinging"),
        "ok" => i.t("mp.st.ok"),
        k => i.t(&format!("pv.ping.{k}")),
    }
}

fn ping_run(list: Vec<(String, String)>) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) {
    move |_, _, cx| {
        PingStore::global(cx).update(cx, |p, cx| {
            for (a, b) in &list {
                p.ping(a, b, cx);
            }
        })
    }
}

#[derive(Clone)]
enum MpEntry {
    Empty,
    Sec(&'static str, String, usize),
    Group(String, String, usize, bool),
    Row(ModelOption, bool, &'static str, bool),
    Inherit(String),
}

/// Ambang auto compact tetap (token) di pemilih model; sama untuk model engine dan agent ACP.
const COMPACT_TOKENS: [u64; 11] = [100_000, 128_000, 160_000, 200_000, 256_000, 300_000, 400_000, 512_000, 640_000, 800_000, 1_000_000];

impl ModelPicker {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let ph = cx.global::<I18n>().t("mp.search");
        let search = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.bare = true;
            // Escape disalurkan ke pemilih (menutup popover), bukan diteruskan lewat pohon aksi.
            ti.intercept = true;
            ti
        });
        cx.subscribe(&search, |_, _, _: &crate::ui::InputChanged, cx| cx.notify()).detach();
        cx.subscribe(&search, |this, _, e: &crate::ui::InputNav, cx| {
            if matches!(e, crate::ui::InputNav::Escape) {
                this.close(cx);
            }
        })
        .detach();
        cx.observe(&crate::core::pings::PingStore::global(cx), |_, _, cx| cx.notify()).detach();
        cx.observe(&ChatStore::global(cx), |_, _, cx| cx.notify()).detach();
        Self {
            open: false,
            tab: "models".into(),
            expanded: HashSet::new(),
            folded: HashSet::new(),
            engine_filter: None,
            sort: "status".into(),
            group: "provider".into(),
            list: None,
            ping_list: None,
            search,
            models: vec![],
            current: None,
            variant: None,
            chat_options: false,
            inherit: None,
        }
    }

    /// Model yang sedang terpilih dari daftar (bila ada).
    pub fn current_option(&self) -> Option<&ModelOption> {
        let r = self.current.as_ref()?;
        self.models.iter().find(|m| m.provider_id == r.provider_id && m.model_id == r.model_id)
    }

    /// Buka popover: fokus ke kolom cari, grup provider model aktif terbuka.
    pub fn show(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.open = true;
        // Daftar model engine (provider pengguna, model gratis) hanya segar bila engine menyala: bangunkan engine
        // agar daftar dari cache diganti daftar terbaru begitu siap — juga saat model terpilih adalah agent ACP.
        crate::core::services::wake_engine(cx);
        if let Some(r) = self.current.clone() {
            self.expanded.insert(r.provider_id);
        }
        let fh = gpui::Focusable::focus_handle(self.search.read(cx), cx);
        fh.focus(w, cx);
        cx.notify();
    }

    pub fn toggle(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.close(cx);
        } else {
            self.show(w, cx);
        }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        self.open = false;
        self.tab = "models".into();
        self.search.update(cx, |s, cx| s.set_text("", cx));
        cx.emit(ModelPickerEvent::Closed);
        cx.notify();
    }

    fn visible_models(&self, cx: &App) -> Vec<ModelOption> {
        let cur = self.current.clone();
        let prefs = ModelPrefsStore::global(cx);
        self.models
            .iter()
            .filter(|m| {
                let is_cur = cur.as_ref().is_some_and(|c| c.provider_id == m.provider_id && c.model_id == m.model_id);
                is_cur || !prefs.as_ref().is_some_and(|p| p.read(cx).is_hidden(&Ref { provider_id: m.provider_id.clone(), model_id: m.model_id.clone() }))
            })
            .cloned()
            .collect()
    }

    fn choose_model(&mut self, m: Option<&ModelOption>, cx: &mut Context<Self>) {
        let r = m.map(|m| ModelRef { provider_id: m.provider_id.clone(), model_id: m.model_id.clone() });
        self.current = r.clone();
        if let Some(m) = m {
            // Varian yang tidak dikenal model baru ditolak engine: kembalikan ke bawaan provider.
            if self.variant.as_ref().is_some_and(|v| !m.variants.contains(v)) {
                self.variant = None;
            }
        }
        cx.emit(ModelPickerEvent::Model(r));
        cx.notify();
    }

    /// Baris model (ModelRow): pilih, status ping, uji, sematkan.
    fn model_row(&self, t: &Theme, i: &I18n, m: &ModelOption, show_provider: bool, scope: &str, cx: &mut Context<Self>) -> AnyElement {
        let key = model_key(m);
        let cur = self.current.clone();
        let selected = cur.as_ref().is_some_and(|r| r.provider_id == m.provider_id && r.model_id == m.model_id);
        let pinned = ChatStore::global(cx).read(cx).pinned_models.contains(&key);
        let ping = PingStore::global(cx).read(cx).get(&m.provider_id, &m.model_id).cloned();
        let id = format!("mrow-{scope}-{key}");
        let row_radius = t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]);
        let btn_radius = t.rem(rem::RADIUS_SM);
        let pick = {
            let mc = m.clone();
            div()
                .id(SharedString::from(format!("{id}-pick")))
                .flex()
                .flex_1()
                .min_w_0()
                .min_h(t.rem(rem::CONTROL_MD))
                .items_center()
                .gap(t.space(2))
                .pl(t.space(2))
                .pr(t.space(1))
                .py(t.space(1))
                .cursor_pointer()
                .on_click(cx.listener(move |s, _, _, cx| s.choose_model(Some(&mc), cx)))
                .child(model_logo_slot(t, cx, Some(&m.provider_id), Some(&m.model_id), &m.provider_name, &format!("{id}-logo")))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(div().truncate().child(m.name.clone()))
                        .when(show_provider, |d| d.child(div().text_xs().text_color(t.colors.fg_subtle).truncate().child(m.provider_name.clone()))),
                )
        };
        // Aksi baris tampil saat hover/terpilih; pin aktif dan uji yang berjalan tetap terlihat.
        let group = SharedString::from(id.clone());
        let pending = ping == Some(PingState::Pending);
        let hover_only = |always: bool, el: gpui::AnyElement| {
            let g = group.clone();
            div().flex_none().when(!always, |d| d.opacity(0.).group_hover(g, |s| s.opacity(1.))).child(el)
        };
        let status = match &ping {
            Some(PingState::Pending) => Some(crate::ui::spinner(IconSize::Sm).into_any_element()),
            Some(PingState::Done(r)) => Some(
                div()
                    .id(SharedString::from(format!("{id}-st")))
                    .small(t)
                    .whitespace_nowrap()
                    .text_color(if r.ok { t.colors.success } else { t.colors.danger })
                    .tooltip(crate::ui::tooltip::text_tooltip(ping_label(i, r).into()))
                    .child(if r.ok { i.tp("pv.ping.ok", &[("ms", &r.latency_ms.to_string())]) } else { i.t(&format!("pv.ping.{}", r.kind)) })
                    .into_any_element(),
            ),
            None => None,
        };
        let (pp, pm) = (m.provider_id.clone(), m.model_id.clone());
        let r = ModelRef { provider_id: m.provider_id.clone(), model_id: m.model_id.clone() };
        div()
            .id(SharedString::from(id.clone()))
            .w_full()
            .min_h(t.rem(rem::CONTROL_MD))
            .flex()
            .items_center()
            .gap(t.space(1))
            .pr(t.space(1))
            .rounded(row_radius)
            .group(group.clone())
            .when(selected, |d| d.bg(t.colors.active))
            .when(!selected, |d| d.hover(|s| s.bg(t.colors.hover)))
            .child(pick)
            .children(status)
            .child(hover_only(
                selected || pending,
                icon_button(SharedString::from(format!("{id}-ping")), "ping", i.tp("pv.ping", &[("name", &m.name)]))
                    .size(ControlSize::Sm)
                    .radius(btn_radius)
                    .disabled(pending)
                    .on_click(cx.listener(move |_, _, _, cx| PingStore::global(cx).update(cx, |p, cx| p.ping(&pp, &pm, cx))))
                    .into_any_element(),
            ))
            .child(hover_only(
                selected || pinned,
                icon_button(SharedString::from(format!("{id}-pin")), "pin", i.tp(if pinned { "mp.unpin" } else { "mp.pin" }, &[("name", &m.name)]))
                    .size(ControlSize::Sm)
                    .radius(btn_radius)
                    .pressed(pinned)
                    .on_click(move |_, _, cx| ChatStore::global(cx).update(cx, |c, cx| c.toggle_model_pin(&r, cx)))
                    .into_any_element(),
            ))
            .into_any_element()
    }

    fn section_head(&self, t: &Theme, id: &str, title: String, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let open = !self.folded.contains(id);
        let key = id.to_string();
        div()
            .pt(t.space(1))
            .child(
                div()
                    .id(SharedString::from(format!("msec-{id}")))
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .cursor_pointer()
                    .px(t.space(2))
                    .py(t.space(1))
                    .typo(t, crate::theme::LABEL)
                    .text_color(t.colors.fg_muted)
                    .hover(|s| s.text_color(t.colors.fg))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if !s.folded.remove(&key) {
                            s.folded.insert(key.clone());
                        }
                        cx.notify();
                    }))
                    .child(div().flex().flex_none().items_center().justify_center().pb(gpui::px(1.)).child(icon(if open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm)))
                    .child(title)
                    .child(div().text_color(t.colors.fg_subtle).font_weight(FontWeight::NORMAL).child(format!("({count})"))),
            )
            .into_any_element()
    }

    fn group_head(&self, t: &Theme, id: &str, name: &str, n: usize, is_open: bool, cx: &mut Context<Self>) -> AnyElement {
        let gid = id.to_string();
        div()
            .id(SharedString::from(format!("mgrp-{id}")))
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(2))
            .py(t.space(1))
            .rounded(t.rem(rem::RADIUS_MD))
            .cursor_pointer()
            .hover(|s| s.bg(t.colors.hover))
            .on_click(cx.listener(move |s, _, _, cx| {
                if !s.expanded.remove(&gid) {
                    s.expanded.insert(gid.clone());
                }
                cx.notify();
            }))
            .child(div().flex().flex_none().items_center().justify_center().pb(gpui::px(1.)).child(icon(if is_open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm)))
            .child(model_logo_sized(t, cx, Some(id), None, name, false, &format!("mgl-{id}"), rem::ICON_SM))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(t.space(1))
                    .child(div().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(name.to_string()))
                    .child(div().flex_none().small(t).text_color(t.colors.fg_subtle).child(format!("({n})"))),
            )
            .into_any_element()
    }

    fn picker_models_tab(&mut self, t: &Theme, i: &I18n, visible: &[ModelOption], groups: &[(String, String, Vec<ModelOption>)], cx: &mut Context<Self>) -> AnyElement {
        let q = self.search.read(cx).text().trim().to_lowercase();
        let find = |k: &String| visible.iter().find(|m| model_key(m) == *k).filter(|m| matches(m, &q)).cloned();
        let c = ChatStore::global(cx).read(cx);
        let recent: Vec<_> = c.recent_models.iter().filter_map(find).collect();
        let pinned: Vec<_> = c.pinned_models.iter().filter_map(find).collect();
        let shown: Vec<_> = groups
            .iter()
            .map(|(id, name, ms)| (id.clone(), name.clone(), ms.iter().filter(|m| matches(m, &q)).cloned().collect::<Vec<_>>()))
            .filter(|g| !g.2.is_empty())
            .collect();
        // Entri datar → gpui::list: hanya yang terlihat dirender (grup provider bisa ratusan model).
        let mut entries: Vec<MpEntry> = vec![];
        if let Some(label) = self.inherit.clone().filter(|l| q.is_empty() || l.to_lowercase().contains(&q)) {
            entries.push(MpEntry::Inherit(label));
        }
        if recent.is_empty() && pinned.is_empty() && shown.is_empty() {
            entries.push(MpEntry::Empty);
        }
        let open = |id: &str| !self.folded.contains(id);
        if !pinned.is_empty() {
            entries.push(MpEntry::Sec("pinned", i.t("mp.pinned"), pinned.len()));
            if open("pinned") {
                entries.extend(pinned.into_iter().map(|m| MpEntry::Row(m, true, "pin", false)));
            }
        }
        if !recent.is_empty() {
            entries.push(MpEntry::Sec("recent", i.t("mp.recent"), recent.len()));
            if open("recent") {
                entries.extend(recent.into_iter().map(|m| MpEntry::Row(m, true, "recent", false)));
            }
        }
        if !shown.is_empty() {
            entries.push(MpEntry::Sec("all", i.t("mp.all"), shown.len()));
            if open("all") {
                for (id, name, ms) in shown {
                    let is_open = !q.is_empty() || self.expanded.contains(&id);
                    entries.push(MpEntry::Group(id, name, ms.len(), is_open));
                    if is_open {
                        entries.extend(ms.into_iter().map(|m| MpEntry::Row(m, false, "all", true)));
                    }
                }
            }
        }
        let state = match &self.list {
            Some(l) if l.item_count() == entries.len() => {
                l.remeasure();
                l.clone()
            }
            Some(l) => {
                l.reset(entries.len());
                l.clone()
            }
            None => {
                let l = gpui::ListState::new(entries.len(), gpui::ListAlignment::Top, gpui::px(200.));
                self.list = Some(l.clone());
                l
            }
        };
        let entries = std::rc::Rc::new(entries);
        let me = cx.entity();
        let page = gpui::list(state, move |ix, _w, cx| {
            let e = entries[ix].clone();
            me.update(cx, |this, cx| {
                let t = cx.global::<Theme>().clone();
                let i = cx.global::<I18n>().clone();
                match e {
                    MpEntry::Inherit(label) => div().w_full().pb(t.space(1)).child(this.inherit_row(&t, &label, cx)).into_any_element(),
                    MpEntry::Empty => crate::ui::empty_state("bot", "", i.t("mp.none")).compact(true).into_any_element(),
                    MpEntry::Sec(id, title, n) => this.section_head(&t, id, title, n, cx),
                    MpEntry::Group(id, name, n, o) => this.group_head(&t, &id, &name, n, o, cx),
                    MpEntry::Row(m, prov, scope, indent) => div().w_full().pb(t.space(1)).when(indent, |d| d.pl(t.space(5))).child(this.model_row(&t, &i, &m, prov, scope, cx)).into_any_element(),
                }
            })
        })
        .flex_1()
        .min_h_0();
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .size_full()
            .child(crate::ui::search_box(self.search.clone()).compact(true).radius_rem(rem::RADIUS_MD).bg(t.colors.surface))
            .child(page)
            .into_any_element()
    }

    fn picker_ping_tab(&mut self, t: &Theme, i: &I18n, visible: &[ModelOption], cx: &mut Context<Self>) -> AnyElement {
        let pings = PingStore::global(cx).read(cx).pings.clone();
        let q = self.search.read(cx).text().trim().to_lowercase();
        let mut rows: Vec<(ModelOption, Option<PingState>)> =
            visible.iter().filter(|m| matches(m, &q)).map(|m| (m.clone(), pings.get(&crate::core::pings::ping_key(&m.provider_id, &m.model_id)).cloned())).collect();
        let (mut ok, mut bad, mut pending, mut todo) = (0, 0, 0, 0);
        for (_, s) in &rows {
            match status_key(s.as_ref()).as_str() {
                "ok" => ok += 1,
                "pending" => pending += 1,
                "untested" => todo += 1,
                _ => bad += 1,
            }
        }
        sort_rows(&mut rows, &self.sort);
        let all: Vec<(String, String)> = rows.iter().map(|(m, _)| (m.provider_id.clone(), m.model_id.clone())).collect();
        let run = ping_run;
        let sorts = ["status", "name", "provider", "latency"]
            .iter()
            .map(|v| (SharedString::from(*v), SharedString::from(format!("{}: {}", i.t("mp.sort.short"), i.t(&format!("mp.sort.{v}"))))))
            .collect();
        let groups_sel = ["provider", "status", "none"]
            .iter()
            .map(|v| (SharedString::from(*v), SharedString::from(format!("{}: {}", i.t("mp.group.short"), i.t(&format!("mp.group.{v}"))))))
            .collect();
        let me = cx.entity().downgrade();
        let me2 = me.clone();
        // Satu baris: [cari][urut][grup][uji semua]. Peringatan biaya ada di tooltip tombol uji.
        let bar = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .child(div().flex_1().min_w_0().child(crate::ui::search_box(self.search.clone()).compact(true).radius_rem(rem::RADIUS_MD).bg(t.colors.surface)))
            .child(div().flex_none().child(crate::ui::select("mping-sort", sorts, self.sort.clone()).size(ControlSize::Sm).match_input().on_change(move |v, _, cx| {
                me.update(cx, |s, cx| {
                    s.sort = v.to_string();
                    cx.notify();
                })
                .ok();
            })))
            .child(div().flex_none().child(crate::ui::select("mping-group", groups_sel, self.group.clone()).size(ControlSize::Sm).match_input().on_change(move |v, _, cx| {
                me2.update(cx, |s, cx| {
                    s.group = v.to_string();
                    cx.notify();
                })
                .ok();
            })))
            .child(
                crate::ui::button("mping-all")
                    .size(ControlSize::Sm)
                    .match_input()
                    .variant(ButtonVariant::Solid)
                    .disabled(pending > 0 || all.is_empty())
                    .child(icon("ping").size(IconSize::Sm).color(t.colors.on_accent))
                    .label(i.tp("mp.ping.all", &[("n", &all.len().to_string())]))
                    .tooltip_text(i.t("mp.ping.cost"))
                    .on_click(run(all.clone())),
            );
        let summary = i.tp("mp.ping.summary", &[("ok", &ok.to_string()), ("bad", &bad.to_string()), ("todo", &(todo + pending).to_string()), ("na", "0")]);
        let group_by = self.group.clone();
        // Hanya data ringan yang disusun per render; elemen (logo, tombol, tooltip) dibangun lazy untuk baris yang terlihat.
        let mut items: Vec<PingItem> = vec![];
        for (gid, rs) in group_rows(rows, &group_by) {
            if group_by != "none" {
                let title = match group_by.as_str() {
                    "provider" => rs[0].0.provider_name.clone(),
                    _ => gid.clone(),
                };
                let ids: Vec<(String, String)> = rs.iter().map(|(m, _)| (m.provider_id.clone(), m.model_id.clone())).collect();
                let pending = rs.iter().any(|(_, s)| *s == Some(PingState::Pending));
                items.push(PingItem::Head { gid: gid.clone(), title, ids, pending });
            }
            items.extend(rs.into_iter().map(|(m, st)| PingItem::Row(m, st)));
        }
        let n = items.len();
        let state = match &self.ping_list {
            Some(l) if l.item_count() == n => {
                l.remeasure();
                l.clone()
            }
            Some(l) => {
                l.reset(n);
                l.clone()
            }
            None => {
                let l = gpui::ListState::new(n, gpui::ListAlignment::Top, gpui::px(200.));
                self.ping_list = Some(l.clone());
                l
            }
        };
        let items = std::rc::Rc::new(items);
        let me = cx.entity();
        let list = gpui::list(state, move |ix, _, cx| {
            let it = items[ix].clone();
            me.update(cx, |this, cx| {
                let t = cx.global::<Theme>().clone();
                let i = cx.global::<I18n>().clone();
                this.ping_item(&t, &i, &group_by, it, cx)
            })
        })
        .flex_1()
        .min_h_0();
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .size_full()
            .child(bar)
            .child(div().text_xs().text_color(t.colors.fg_subtle).truncate().child(summary))
            .child(list)
            .into_any_element()
    }

    /// Membangun satu entri tab Uji (judul grup atau baris model) — dipanggil lazy hanya untuk yang terlihat.
    fn ping_item(&mut self, t: &Theme, i: &I18n, group_by: &str, item: PingItem, cx: &mut Context<Self>) -> AnyElement {
        match item {
            PingItem::Head { gid, title, ids, pending } => {
                let shown = if group_by == "status" { ping_status_label(i, &title) } else { title.clone() };
                let label = if group_by == "provider" { i.tp("mp.ping.provider", &[("name", &shown)]) } else { i.tp("mp.ping.group.run", &[("name", &shown)]) };
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .pt(t.space(2))
                    .px(t.space(2))
                    .when(group_by == "provider", |d| d.child(model_logo_slot(t, cx, Some(&gid), None, &title, &format!("mpg-{gid}"))))
                    .child(div().flex_1().truncate().font_weight(FontWeight::MEDIUM).child(shown))
                    .child(div().text_xs().text_color(t.colors.fg_subtle).child(format!("({})", ids.len())))
                    .child(icon_button(SharedString::from(format!("mpg-run-{gid}")), "ping", label).size(ControlSize::Sm).disabled(pending).on_click(ping_run(ids)))
                    .into_any_element()
            }
            PingItem::Row(m, st) => {
                let k = status_key(st.as_ref());
                let tone = match k.as_str() {
                    "ok" => t.colors.success,
                    "untested" | "pending" | "unsupported" => t.colors.fg_muted,
                    _ => t.colors.danger,
                };
                let meta = match &st {
                    Some(PingState::Done(r)) => Some(
                        [r.status.map(|s| format!("HTTP {s}")), Some(i.tp("mp.ping.models", &[("n", &r.models.len().to_string())])), r.error.clone()]
                            .into_iter()
                            .flatten()
                            .collect::<Vec<_>>()
                            .join(" · "),
                    ),
                    _ => None,
                };
                let rid = format!("mping-{}", model_key(&m));
                let (pp, pm) = (m.provider_id.clone(), m.model_id.clone());
                // Subteks hanya bila menambah informasi (ID sama dengan nama → disembunyikan).
                let sub = if group_by == "provider" { m.model_id.clone() } else { format!("{} · {}", m.provider_name, m.model_id) };
                let sub = (!sub.eq_ignore_ascii_case(&m.name)).then_some(sub);
                let status_label = ping_status_label(i, &k);
                // Belum diuji/tak bisa diuji = titik redup (teks di tooltip), supaya label tidak berulang di tiap baris.
                let status: AnyElement = match k.as_str() {
                    "pending" => crate::ui::spinner(IconSize::Sm).into_any_element(),
                    "untested" | "unsupported" => div()
                        .id(SharedString::from(format!("{rid}-dot")))
                        .size(t.space(2))
                        .rounded_full()
                        .bg(t.colors.border_strong)
                        .tooltip(crate::ui::tooltip::text_tooltip(status_label.into()))
                        .into_any_element(),
                    _ => div()
                        .flex()
                        .items_center()
                        .gap(t.space(1))
                        .child(status_label)
                        .children(match &st {
                            Some(PingState::Done(r)) => Some(div().text_color(t.colors.fg_subtle).child(i.tp("mp.ping.latency", &[("ms", &r.latency_ms.to_string())]))),
                            _ => None,
                        })
                        .into_any_element(),
                };
                let grp = SharedString::from(rid.clone());
                div()
                    .id(SharedString::from(format!("{rid}-row")))
                    .group(grp.clone())
                    .w_full()
                    .min_h(t.rem(rem::CONTROL_MD))
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .px(t.space(2))
                    .mb(t.space(1))
                    .rounded(t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]))
                    .hover(|s| s.bg(t.colors.hover))
                    .child(model_logo_slot(t, cx, Some(&m.provider_id), Some(&m.model_id), &m.provider_name, &rid))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .py(t.space(1))
                            .child(div().truncate().child(m.name.clone()))
                            .children(sub.map(|s| div().text_xs().text_color(t.colors.fg_subtle).truncate().child(s)))
                            .children(meta.map(|mt| {
                                div().id(SharedString::from(format!("{rid}-meta"))).text_xs().text_color(t.colors.fg_muted).truncate().tooltip(crate::ui::tooltip::text_tooltip(mt.clone().into())).child(mt)
                            })),
                    )
                    .child(div().flex().flex_none().items_center().text_xs().whitespace_nowrap().text_color(tone).child(status))
                    .child(
                        div().flex_none().when(k != "pending", |d| d.opacity(0.).group_hover(grp, |s| s.opacity(1.))).child(
                            icon_button(SharedString::from(format!("{rid}-run")), "ping", i.tp("pv.ping", &[("name", &m.name)]))
                                .size(ControlSize::Sm)
                                .radius(t.rem(rem::RADIUS_SM))
                                .disabled(k == "pending")
                                .on_click(cx.listener(move |_, _, _, cx| PingStore::global(cx).update(cx, |p, cx| p.ping(&pp, &pm, cx)))),
                        ),
                    )
                    .into_any_element()
            }
        }
    }

    fn picker_provider_tab(&self, t: &Theme, i: &I18n, id: &str, name: &str, models: &[ModelOption], cx: &mut Context<Self>) -> AnyElement {
        let owned = crate::core::pings::owned_provider(id);
        let engine = id == ENGINE_GROUP;
        let kind = i.t(if engine {
            "mp.engine.kind"
        } else if crate::core::acp::is_acp_provider(id) {
            "pv.kind.agent"
        } else if owned {
            "pv.kind.custom"
        } else {
            "pv.kind.builtin"
        });
        let sub = format!("{kind} · {}", i.tp("mp.provider.models", &[("n", &models.len().to_string())]));
        let ids: Vec<(String, String)> = models.iter().map(|m| (m.provider_id.clone(), m.model_id.clone())).collect();
        // Virtual: provider bisa punya ratusan model (mis. 831); hanya baris yang terlihat yang dirender.
        let q = self.search.read(cx).text().trim().to_lowercase();
        // Grup engine berisi beberapa provider: nama provider tampil di bawah nama model, dan bisa disaring per provider.
        let multi = models.iter().any(|m| m.provider_id != models[0].provider_id);
        let provs = if engine && multi { engine_providers(models) } else { vec![] };
        let filter = self.engine_filter.clone().filter(|f| provs.iter().any(|p| p.0 == *f));
        let rows: std::rc::Rc<Vec<ModelOption>> = std::rc::Rc::new(models.iter().filter(|m| filter.as_ref().is_none_or(|f| m.provider_id == *f) && matches(m, &q)).cloned().collect());
        let prov_select = (!provs.is_empty()).then(|| {
            let mut items = vec![(SharedString::from(""), SharedString::from(format!("{} ({})", i.t("mp.engine.allProviders"), models.len())))];
            items.extend(provs.iter().map(|(pid, pname, n)| (SharedString::from(pid.clone()), SharedString::from(format!("{pname} ({n})")))));
            let me = cx.entity().downgrade();
            crate::ui::select("mph-engine-prov", items, filter.clone().unwrap_or_default()).size(ControlSize::Sm).on_change(move |v, _, cx| {
                me.update(cx, |s, cx| {
                    s.engine_filter = (!v.is_empty()).then(|| v.to_string());
                    cx.notify();
                })
                .ok();
            })
        });
        let pinned: Vec<ModelOption> = {
            let keys = &ChatStore::global(cx).read(cx).pinned_models;
            keys.iter().filter_map(|k| rows.iter().find(|m| model_key(m) == *k).cloned()).collect()
        };
        let pin_sec_id = format!("prov-pin-{id}");
        let pin_open = !self.folded.contains(&pin_sec_id);
        let pinned_block = (!pinned.is_empty()).then(|| {
            let mut box_el = div()
                .flex()
                .flex_col()
                .gap(t.space(1))
                .child(self.section_head(t, &pin_sec_id, i.t("mp.pinned"), pinned.len(), cx));
            if pin_open {
                box_el = box_el.child(
                    div()
                        .id(SharedString::from(format!("mph-pin-{id}")))
                        .flex()
                        .flex_col()
                        .gap(t.space(1))
                        .max_h(t.rem(11.))
                        .overflow_y_scroll()
                        .children(pinned.iter().map(|m| self.model_row(t, i, m, multi, "prov-pin", cx))),
                );
            }
            box_el.child(div().pt(t.space(1)).child(crate::ui::divider(t)))
        });
        let none = rows.is_empty();
        let list = gpui::uniform_list(
            SharedString::from(format!("mph-list-{id}")),
            rows.len(),
            cx.processor(move |this: &mut Self, range: std::ops::Range<usize>, _w, cx| {
                let t = cx.global::<Theme>().clone();
                let i = cx.global::<I18n>().clone();
                range.map(|ix| div().w_full().pb(t.space(1)).child(this.model_row(&t, &i, &rows[ix], multi, "prov", cx))).collect::<Vec<_>>()
            }),
        )
        .flex_1()
        .min_h_0();
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .size_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .px(t.space(2))
                    .child(model_logo_slot(t, cx, Some(id), None, name, &format!("mph-{id}")))
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .items_baseline()
                            .gap(t.space(2))
                            .child(div().flex_none().font_weight(FontWeight::MEDIUM).child(name.to_string()))
                            .child(div().min_w_0().text_xs().text_color(t.colors.fg_subtle).truncate().child(sub)),
                    )
                    .child(
                        icon_button(SharedString::from(format!("mph-ping-{id}")), "ping", i.t("mp.provider.pingAll"))
                            .size(ControlSize::Sm)
                            .radius(t.rem(rem::RADIUS_SM))
                            .tooltip_text(format!("{} · {}", i.t("mp.provider.pingAll"), i.t("mp.ping.cost")))
                            .on_click(move |_, _, cx| {
                                PingStore::global(cx).update(cx, |p, cx| {
                                    for (a, b) in &ids {
                                        p.ping(a, b, cx);
                                    }
                                })
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(
                        div().flex_1().min_w_0().child(crate::ui::search_box(self.search.clone()).compact(true).radius_rem(rem::RADIUS_MD).bg(t.colors.surface)),
                    )
                    .children(prov_select.map(|s| div().flex_none().w(t.rem(11.)).child(s.match_input()))),
            )
            .children(pinned_block)
            .child(list)
            .when(none, |d| d.child(crate::ui::empty_state("bot", "", i.t("mp.none")).compact(true)))
            .into_any_element()
    }

    /// Kolom 3 popover: pemilih tingkat reasoning (varian) untuk model aktif.
    fn picker_reasoning_col(&self, t: &Theme, i: &I18n, current: Option<&ModelOption>, cx: &mut Context<Self>) -> AnyElement {
        let active_var = self.variant.clone().unwrap_or_default();
        let vars = current.map(|m| m.variants.clone()).unwrap_or_default();
        let def_var = current.and_then(|m| m.default_variant.clone());
        // Tanpa pilihan eksplisit, yang terpilih = bawaan provider (bila ada).
        let effective = if active_var.is_empty() { def_var.clone().unwrap_or_default() } else { active_var.clone() };
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(t.space(2))
            .pb(t.space(2))
            .border_b_1()
            .border_color(t.colors.border)
            .child(div().flex_none().text_xs().font_weight(FontWeight::MEDIUM).text_color(t.colors.fg_muted).child(i.t("chat.variant")));

        let body: AnyElement = if current.is_none() && self.inherit.is_some() {
            div().pt(t.space(2)).small(t).text_color(t.colors.fg_subtle).child(i.t("mp.variant.inherit")).into_any_element()
        } else if vars.is_empty() {
            div()
                .pt(t.space(2))
                .small(t)
                .text_color(t.colors.fg_subtle)
                .child(match def_var.as_deref() {
                    Some(v) => i.tp("chat.variant.defaultOf", &[("value", v)]),
                    None => i.t("chat.variant.default"),
                })
                .into_any_element()
        } else {
            let def_tag = i.t("chat.variant.default");
            div()
                .flex()
                .flex_col()
                .gap(t.space(1))
                .pt(t.space(2))
                .children(vars.into_iter().map(|val| {
                    let selected = effective == val;
                    let is_def = def_var.as_deref() == Some(val.as_str());
                    // Memilih bawaan provider = tanpa override.
                    let v_click = if is_def { String::new() } else { val.clone() };
                    let row_id = format!("mpr-{val}");
                    let label = val.clone();
                    let def_tag = def_tag.clone();
                    div()
                        .id(SharedString::from(row_id))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(t.space(2))
                        .px(t.space(2))
                        .py(t.space(1))
                        .rounded(t.rem(rem::RADIUS_MD))
                        .cursor_pointer()
                        .hover(|s| s.bg(t.colors.hover))
                        .when(selected, |d| d.bg(t.colors.active))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            let v = (!v_click.is_empty()).then(|| v_click.clone());
                            s.variant = v.clone();
                            cx.emit(ModelPickerEvent::Variant(v));
                            s.close(cx);
                        }))
                        .child(div().min_w_0().truncate().child(label))
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .gap(t.space(1))
                                .when(is_def, |d| d.child(crate::ui::badge(def_tag)))
                                .when(selected, |d| d.child(icon("check").size(IconSize::Sm).color(t.colors.focus))),
                        )
                }))
                .into_any_element()
        };

        let (extras, compact) = if self.chat_options { (self.picker_extras(t, i, current, cx), self.picker_auto_compact(t, i, current, cx)) } else { (vec![], None) };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(t.rem(11.5))
            .h_full()
            .pl(t.space(2))
            .border_l_1()
            .border_color(t.colors.border)
            .child(header)
            .child(div().id("mp-reasoning-list").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().child(body).children(extras).children(compact))
            .into_any_element()
    }

    /// Kepala bagian di kolom kanan (Kecepatan, Ultracode, Auto compact): label kecil + garis pemisah di atas.
    fn picker_section(t: &Theme, title: String, note: Option<String>) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap(t.space(1))
            .mt(t.space(2))
            .pt(t.space(2))
            .border_t_1()
            .border_color(t.colors.border)
            .child(div().px(t.space(1)).text_xs().font_weight(FontWeight::MEDIUM).text_color(t.colors.fg_muted).child(title))
            .children(note.map(|n| div().px(t.space(1)).text_xs().text_color(t.colors.fg_subtle).child(n)))
    }

    /// Baris pilihan di kolom kanan (gaya sama dengan baris penalaran).
    fn picker_opt_row(t: &Theme, id: String, label: String, selected: bool, cx: &mut Context<Self>, on: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> gpui::Stateful<gpui::Div> {
        div()
            .id(SharedString::from(id))
            .flex()
            .items_center()
            .justify_between()
            .gap(t.space(2))
            .px(t.space(2))
            .py(t.space(1))
            .rounded(t.rem(rem::RADIUS_MD))
            .cursor_pointer()
            .hover(|s| s.bg(t.colors.hover))
            .when(selected, |d| d.bg(t.colors.active))
            .on_click(cx.listener(move |s, _, _, cx| on(s, cx)))
            .child(div().min_w_0().truncate().child(label))
            .when(selected, |d| d.child(icon("check").size(IconSize::Sm).color(t.colors.focus)))
    }

    /// Opsi tambahan yang dilaporkan agent ACP untuk model ini (Fast mode, Ultracode). Tidak tampil bila agent tidak
    /// pernah melaporkannya untuk model tersebut.
    fn picker_extras(&self, t: &Theme, i: &I18n, current: Option<&ModelOption>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (Some(m), Some(r)) = (current, self.current.clone()) else { return vec![] };
        let mut out = vec![];
        for ex in m.extras.clone() {
            let speed = ex.category == "speed";
            let ultra = ex.id == "ultracode";
            let title = if speed { i.t("mp.speed") } else if ultra { i.t("mp.ultracode") } else { ex.name.clone() };
            let note = if speed { i.t("mp.speed.desc") } else if ultra { i.t("mp.ultracode.desc") } else { ex.description.clone() };
            let chosen = ChatStore::global(cx).read(cx).model_extra(&r, &ex.id).map(str::to_string).unwrap_or_else(|| ex.current.clone());
            let mut sec = Self::picker_section(t, title, Some(note).filter(|n| !n.is_empty()));
            for (val, name) in ex.values.clone() {
                let label = match (speed || ultra, val.as_str()) {
                    (true, "off") if speed => i.t("mp.speed.off"),
                    (true, "on") if speed => i.t("mp.speed.on"),
                    (true, "off") => i.t("mp.off"),
                    (true, "on") => i.t("mp.on"),
                    _ => name.clone(),
                };
                let (r2, id2, v2) = (r.clone(), ex.id.clone(), val.clone());
                sec = sec.child(Self::picker_opt_row(t, format!("mpx-{}-{val}", ex.id), label, chosen == val, cx, move |s, cx| {
                    let _ = s;
                    ChatStore::global(cx).update(cx, |c, cx| c.set_model_extra(&r2, &id2, &v2, cx));
                }));
            }
            out.push(sec.into_any_element());
        }
        out
    }

    /// Auto compact untuk model terpilih. Model engine: ambang dari Pengaturan (berlaku untuk semua model engine) dengan
    /// jumlah token dihitung dari batas konteks model ini. Agent ACP meringkas konteksnya sendiri, jadi hanya diberi keterangan.
    fn picker_auto_compact(&self, t: &Theme, i: &I18n, current: Option<&ModelOption>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (m, r) = (current?, self.current.clone()?);
        let acp = crate::core::acp::is_acp_provider(&m.provider_id);
        let (on, at, max) = {
            let s = crate::core::settings::SettingsStore::global(cx).read(cx);
            (s.bool("autoCompact"), s.num("autoCompactAt"), s.num("contextMax").max(0.) as u64)
        };
        let limit = crate::core::context_policy::effective_limit(m.context_limit, max);
        let loc = i.locale == crate::i18n::Locale::Id;
        let fmt = |n: f64| crate::core::usage::format_tokens(n, loc);
        let chosen = ChatStore::global(cx).read(cx).compact_tokens_for(&r);
        // Bawaan: agent ACP meringkas sendiri; engine mengikuti persentase di Pengaturan.
        let def = if acp {
            i.t("mp.autoCompact.defaultAgent")
        } else if !on {
            i.t("mp.autoCompact.defaultOff")
        } else {
            let pct = format!("{at:.0}");
            match limit {
                Some(l) => i.tp("mp.autoCompact.defaultAt", &[("pct", &pct), ("tokens", &fmt(l as f64 * at / 100.))]),
                None => i.tp("mp.autoCompact.defaultPct", &[("pct", &pct)]),
            }
        };
        // Tanpa kalimat penjelas: pilihan token sudah cukup jelas (permintaan pemilik).
        let mut sec = Self::picker_section(t, i.t("mp.autoCompact"), None);
        let mut rows: Vec<(String, String, Option<u64>)> = vec![("mpc-def".into(), def, None), ("mpc-off".into(), i.t("mp.off"), Some(0))];
        // Nilai tetap yang sama untuk engine dan ACP; hanya yang muat di bawah batas konteks model.
        for n in COMPACT_TOKENS.iter().copied().filter(|n| limit.is_none_or(|l| *n < l)) {
            rows.push((format!("mpc-{n}"), fmt(n as f64), Some(n)));
        }
        // Pilihan lama di atas batas model (mis. batas berubah) tetap terlihat agar bisa diganti.
        if let Some(c) = chosen.filter(|c| *c > 0 && !rows.iter().any(|r| r.2 == Some(*c))) {
            rows.push((format!("mpc-{c}"), fmt(c as f64), Some(c)));
        }
        for (id, label, val) in rows {
            let r2 = r.clone();
            sec = sec.child(Self::picker_opt_row(t, id, label, chosen == val, cx, move |s, cx| {
                let _ = s;
                ChatStore::global(cx).update(cx, |c, cx| c.set_compact_tokens(&r2, val, cx));
            }));
        }
        Some(sec.into_any_element())
    }

    /// Baris opsi warisan (mis. "Sama dengan sesi utama"), terpilih bila belum ada model.
    fn inherit_row(&self, t: &Theme, label: &str, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.current.is_none();
        div()
            .id("mrow-inherit")
            .w_full()
            .min_h(t.rem(rem::CONTROL_MD))
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(2))
            .rounded(t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]))
            .cursor_pointer()
            .when(selected, |d| d.bg(t.colors.active))
            .when(!selected, |d| d.hover(|s| s.bg(t.colors.hover)))
            .on_click(cx.listener(|s, _, _, cx| s.choose_model(None, cx)))
            .child(icon("link").size(IconSize::Sm).color(t.colors.fg_muted))
            .child(div().flex_1().min_w_0().truncate().child(label.to_string()))
            .when(selected, |d| d.child(icon("check").size(IconSize::Sm).color(t.colors.focus)))
            .into_any_element()
    }

    /// Popover pemilih (tanpa pemicu). Host menaruhnya di `div().relative()` bersama pemicunya; `above` = di atas
    /// pemicu rata kanan (composer), selain itu di bawah pemicu rata kanan (formulir).
    pub fn overlay(&mut self, above: bool, viewport_h: gpui::Pixels, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.open {
            return None;
        }
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let (t, i) = (&t, &i);
        let current = self.current_option().cloned();
        let root;
        {
            let visible = self.visible_models(cx);
            let mut groups: Vec<(String, String, Vec<ModelOption>)> = vec![];
            for m in &visible {
                match groups.iter_mut().find(|g| g.0 == m.provider_id) {
                    Some(g) => g.2.push(m.clone()),
                    None => groups.push((m.provider_id.clone(), m.provider_name.clone(), vec![m.clone()])),
                }
            }
            groups.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
            // Rail: model bawaan opencode + provider konfigurasi OpenCode jadi satu grup OpenCode; agent ACP dan
            // koneksi dari Kunci API masing-masing satu ikon.
            let own: HashSet<String> = crate::core::pings::provider_store().load().0.into_iter().map(|p| p.id).collect();
            let mut rail_groups: Vec<(String, String, Vec<ModelOption>)> = vec![];
            for (id, name, ms) in &groups {
                let (gid, gname) = rail_group(id, name, &i.t("mp.engine.name"), &own);
                match rail_groups.iter_mut().find(|g| g.0 == gid) {
                    Some(g) => g.2.extend(ms.iter().cloned()),
                    None => rail_groups.push((gid, gname, ms.clone())),
                }
            }
            if let Some(g) = rail_groups.iter_mut().find(|g| g.0 == ENGINE_GROUP) {
                g.2.sort_by_key(|m| engine_rank(&m.provider_id));
            }
            let tab = if self.tab.is_empty() { "models".to_string() } else { self.tab.clone() };
            let panel = if tab == "ping" {
                self.picker_ping_tab(t, i, &visible, cx)
            } else if let Some((id, name, ms)) = tab.strip_prefix("p:").and_then(|p| rail_groups.iter().find(|g| g.0 == p)) {
                self.picker_provider_tab(t, i, id, name, ms, cx)
            } else {
                self.picker_models_tab(t, i, &visible, &groups, cx)
            };
            let show_reasoning = tab != "ping";
            let reasoning_col = show_reasoning.then(|| self.picker_reasoning_col(t, i, current.as_ref(), cx));
            let me = cx.entity().downgrade();
            let me2 = me.clone();
            let me3 = me.clone();
            let rail_btn = |id: String, val: String, tip: String, active: bool, glyph: AnyElement| {
                let me = me.clone();
                div()
                    .id(SharedString::from(id))
                    .flex()
                    .items_center()
                    .justify_center()
                    // Rail menggulir (tanpa scrollbar) bila ikonnya banyak: ikon tidak boleh menyusut.
                    .flex_none()
                    .size(t.rem(rem::CONTROL_MD))
                    .rounded(t.rem(rem::RADIUS_MD))
                    .cursor_pointer()
                    .text_color(if active { t.colors.fg } else { t.colors.fg_muted })
                    .hover(|s| s.bg(t.colors.hover).text_color(t.colors.fg))
                    .when(active, |d| d.bg(t.colors.active))
                    .tooltip(crate::ui::tooltip::text_tooltip(tip.into()))
                    .on_click(move |_, w, cx| {
                        let v = val.clone();
                        me.update(cx, |s, cx| {
                            s.tab = v;
                            let fh = gpui::Focusable::focus_handle(s.search.read(cx), cx);
                            fh.focus(w, cx);
                            cx.notify();
                        })
                        .ok();
                    })
                    .child(glyph)
            };
            let mut rail = div()
                .id("mp-tablist")
                .flex()
                .flex_col()
                .items_center()
                .flex_none()
                .w(t.rem(2.75))
                .h_full()
                .pr(t.space(2))
                .border_r_1()
                .border_color(t.colors.border)
                .gap(t.space(1))
                .overflow_y_scroll()
                .child(rail_btn(
                    "mpt-models".into(),
                    "models".into(),
                    i.t("mp.tab.models"),
                    tab == "models",
                    icon("star").size(IconSize::Md).into_any_element(),
                ))
                .child(rail_btn(
                    "mpt-ping".into(),
                    "ping".into(),
                    i.t("mp.tab.ping"),
                    tab == "ping",
                    icon("ping").size(IconSize::Md).into_any_element(),
                ));
            if !rail_groups.is_empty() {
                rail = rail.child(div().flex_none().w_full().py(t.space(1)).child(crate::ui::divider(t)));
                for (id, name, _) in &rail_groups {
                    let v = format!("p:{id}");
                    rail = rail.child(rail_btn(
                        format!("mpt-p-{id}"),
                        v.clone(),
                        name.clone(),
                        tab == v,
                        model_logo_sized(t, cx, Some(id), None, name, false, &format!("mtl-{id}"), rem::ICON_MD),
                    ));
                }
            }
            // Lebar 46rem: kolom daftar cukup untuk nama model panjang tanpa terpotong; teks memakai skala SMALL (menu padat).
            let pop = crate::ui::popup(t)
                .w(t.rem(46.))
                .typo(t, crate::theme::SMALL)
                .text_color(t.colors.fg)
                // tinggi tetap min(28rem, 50vh): tidak berubah antar tab, isi tab menggulir di dalamnya
                .h(t.rem(28.))
                .max_h(viewport_h * 0.5)
                .p(t.space(2))
                .gap(t.space(2))
                .occlude()
                .on_mouse_down_out(move |_, _, cx| {
                    me2.update(cx, |s, cx| s.close(cx)).ok();
                })
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .gap(t.space(2))
                        .child(rail)
                        .child(div().flex_1().min_w_0().min_h_0().child(panel))
                        .children(reasoning_col),
                )
                .child(
                    div().flex().justify_end().pt(t.space(1)).border_t_1().border_color(t.colors.border).child(
                        crate::ui::button("mp-manage").size(ControlSize::Sm).label(i.t("mp.manage")).on_click(move |_, _, cx| {
                            me3.update(cx, |s, cx| s.close(cx)).ok();
                            crate::shell::state::AppState::global(cx).update(cx, |a, cx| a.push("/settings/models", cx));
                        }),
                    ),
                );
            // `anchored()` tanpa posisi memakai posisi statis anaknya. Pembungkus tanpa lebar di pojok kanan atas
            // (di atas pemicu) atau kanan bawah (di bawah pemicu) menjadikan itu titik tambatnya: popover rata kanan.
            root = if above {
                div().absolute().top_0().right_0().child(
                    crate::ui::overlay_deferred(gpui::anchored().anchor(gpui::Anchor::BottomRight).snap_to_window_with_margin(gpui::px(8.)).child(div().mb(t.space(1)).child(pop))).with_priority(65),
                )
            } else {
                div().absolute().bottom_0().right_0().child(
                    crate::ui::overlay_deferred(gpui::anchored().anchor(gpui::Anchor::TopRight).snap_to_window_with_margin(gpui::px(8.)).child(div().mt(t.space(1)).child(pop))).with_priority(90),
                )
            };
        }
        Some(root.into_any_element())
    }
}

#[cfg(test)]
mod picker_tests {
    use super::*;
    use crate::netprobe::ProbeResult;
    fn m(p: &str, id: &str, name: &str) -> ModelOption {
        ModelOption { provider_id: p.into(), provider_name: p.to_uppercase(), model_id: id.into(), name: name.into(), variants: vec![], default_variant: None, context_limit: None, output_limit: None, reasoning: None, tool_call: None, attachment: None, inputs: vec![], price: None, extras: vec![] }
    }
    fn done(ok: bool, kind: &str, ms: u64) -> Option<PingState> {
        Some(PingState::Done(ProbeResult { ok, status: Some(200), latency_ms: ms, models: vec![], info: Default::default(), kind: kind.into(), error: None }))
    }
    #[test]
    fn urut_dan_kelompok() {
        let mut rows = vec![(m("b", "1", "Zeta"), None), (m("a", "2", "Alpha"), done(false, "auth", 5)), (m("a", "3", "Beta"), done(true, "ok", 9))];
        sort_rows(&mut rows, "status");
        assert_eq!(rows.iter().map(|r| r.0.name.as_str()).collect::<Vec<_>>(), ["Beta", "Alpha", "Zeta"]);
        sort_rows(&mut rows, "latency");
        assert_eq!(rows[0].0.name, "Alpha");
        let g = group_rows(rows.clone(), "provider");
        assert_eq!(g.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        let g = group_rows(rows, "status");
        assert_eq!(g.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), ["ok", "auth", "untested"]);
        assert!(matches(&m("x", "gpt-4o", "GPT"), "4o"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grup_rail_engine_dan_agent() {
        let own: HashSet<String> = ["yeta".to_string(), "opencode".to_string()].into();
        assert_eq!(rail_group("opencode", "Opencode", "OpenCode", &own), ("opencode".into(), "OpenCode".into()));
        assert_eq!(rail_group("openrouter", "OpenRouter", "OpenCode", &own), ("opencode".into(), "OpenCode".into()));
        assert_eq!(rail_group("yeta", "Yeta", "OpenCode", &own), ("yeta".into(), "Yeta".into()), "koneksi Kunci API punya tab sendiri");
        assert_eq!(rail_group("acp-claude", "Claude Code", "OpenCode", &own), ("acp-claude".into(), "Claude Code".into()));
        assert_eq!(rail_group("acp-reg-kilo", "Kilo", "OpenCode", &own), ("acp-reg-kilo".into(), "Kilo".into()));
    }

    #[test]
    fn opencode_paling_atas_di_grup_engine() {
        let mo = |p: &str, id: &str| ModelOption { provider_id: p.into(), provider_name: p.into(), model_id: id.into(), name: id.into(), variants: vec![], default_variant: None, context_limit: None, output_limit: None, reasoning: None, tool_call: None, attachment: None, inputs: vec![], price: None, extras: vec![] };
        let mut ms = vec![mo("omniroute", "a"), mo("opencode", "b"), mo("freellm", "c"), mo("omniroute", "d")];
        ms.sort_by_key(|m| engine_rank(&m.provider_id));
        assert_eq!(ms.iter().map(|m| m.model_id.as_str()).collect::<Vec<_>>(), ["b", "a", "c", "d"]);
        let ps = engine_providers(&ms);
        assert_eq!(ps.iter().map(|p| (p.0.as_str(), p.2)).collect::<Vec<_>>(), [("opencode", 1), ("omniroute", 2), ("freellm", 1)]);
    }
}
