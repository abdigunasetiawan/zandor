//! Lima panel (ADR-015/025): P1 Sidebar | P2 Chat | P3 Dokumen | P4 Tools | P5 Rail — port ShellLayout.tsx.
//! Ukuran panel = persentase lebar grup (bawaan 18/34/22/26), minimum dalam rem; separator bisa diseret.
use super::state::{AppState, PanelId, PANEL_IDS};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{empty_state, icon, icon_button, panel_header, surface, SurfaceKind};
use gpui::{
    canvas, div, prelude::*, px, AnyView, App, Bounds, Context, Entity, IntoElement, MouseButton,
    MouseMoveEvent, Pixels, Window,
};

/// Panel yang bisa diubah ukurannya (rail hanya tampil/sembunyi).
/// Panel mana yang sedang benar-benar digambar. Webview native (Browser, media) menyembunyikan dirinya saat panelnya
/// tidak tampil, karena jendela anak tidak ikut hilang bila elemen GPUI-nya berhenti digambar.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct PanelShown {
    pub docs: bool,
    pub tools: bool,
}
impl gpui::Global for PanelShown {}

/// Perbarui PanelShown hanya bila berubah (pengamat dipanggil sekali per perubahan).
pub fn set_panel_shown(v: PanelShown, cx: &mut gpui::App) {
    if cx.try_global::<PanelShown>().copied() != Some(v) {
        cx.set_global(v);
    }
}

/// Jumlah per alat untuk lencana di rel: Terminal, Browser, dan Changes dipublikasikan panel sumbernya
/// (`set_rail_counts`); Jobs dihitung ShellLayout sendiri karena panelnya baru dibuat saat dibuka.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct RailCounts {
    pub terminal: usize,
    /// Terminal yang PTY-nya hidup di engine (menahan engine tetap bangun).
    pub engine_terminal: usize,
    pub browser: usize,
    pub changes: usize,
}
impl gpui::Global for RailCounts {}

/// Ubah `RailCounts`; pengamat dipanggil hanya bila nilainya berubah.
pub fn set_rail_counts(cx: &mut gpui::App, f: impl FnOnce(&mut RailCounts)) {
    let old = cx.try_global::<RailCounts>().copied().unwrap_or_default();
    let mut new = old;
    f(&mut new);
    if new != old {
        cx.set_global(new);
    }
}

/// Lencana jumlah di pojok kanan atas ikon rel (maks "99+").
fn rail_badge(t: &Theme, n: usize) -> impl IntoElement {
    let c = &t.colors;
    let text = if n > 99 { "99+".to_string() } else { n.to_string() };
    div()
        .absolute()
        .top(t.space(0))
        .right(t.space(0))
        .flex()
        .items_center()
        .justify_center()
        .min_w(t.rem(rem::ICON_MD))
        .h(t.rem(rem::ICON_MD))
        .px(t.space(1))
        .rounded(t.rem(rem::RADIUS_FULL))
        .bg(c.accent)
        .text_color(c.on_accent)
        .text_size(t.rem(t.ty(crate::theme::SMALL).size))
        .font_weight(gpui::FontWeight(t.ty(crate::theme::LABEL).weight))
        .line_height(gpui::relative(1.))
        .whitespace_nowrap()
        .child(text)
}

const RESIZABLE: [PanelId; 4] =[PanelId::Sidebar, PanelId::Chat, PanelId::Docs, PanelId::Tools];
/// Lebar minimum (rem).
/// Sidebar bertab tiga (Projects · Chat · Berkas) butuh lebar minimum lebih besar agar tab tidak terpotong.
static SIDEBAR_WIDE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn min_rem(p: PanelId) -> f32 {
    match p {
        PanelId::Sidebar if SIDEBAR_WIDE.load(std::sync::atomic::Ordering::Relaxed) => 23.5,
        PanelId::Sidebar => 12.,
        PanelId::Chat => 22.,
        PanelId::Docs => 16.,
        _ => 18.,
    }
}
/// Ruang label kepala panel paling kanan di luar cadangan klaster titlebar.
const LAST_LABEL_REM: f32 = 8.;
const DEFAULT_LAYOUT: [f32; 4] = [18., 34., 22., 26.];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolId {
    Terminal,
    Jobs,
    Git,
    Changes,
    Files,
    Explorer,
    Notes,
    Browser,
    Info,
    Session,
    Trajectory,
    Log,
}
/// Permintaan dari bagian lain aplikasi untuk menampilkan satu alat Panel 4 (mis. Jobs → Browser).
#[derive(Default)]
pub struct OpenToolRequest(pub Option<ToolId>);
impl gpui::Global for OpenToolRequest {}

/// Minta buka URL di Browser Panel 4 (port openInZandorBrowser); diamati ToolsHost.
pub struct BrowserOpenRequest(pub Option<String>);
impl gpui::Global for BrowserOpenRequest {}

pub fn open_in_zandor_browser(url: String, cx: &mut gpui::App) {
    cx.set_global(BrowserOpenRequest(Some(url)));
    cx.set_global(OpenToolRequest(Some(ToolId::Browser)));
}

pub const TOOL_IDS: [ToolId; 12] = [
    ToolId::Terminal, ToolId::Jobs, ToolId::Git, ToolId::Changes, ToolId::Files, ToolId::Explorer, ToolId::Notes,
    ToolId::Browser, ToolId::Info, ToolId::Session, ToolId::Trajectory, ToolId::Log,
];
impl ToolId {
    pub fn key(self) -> &'static str {
        match self {
            ToolId::Terminal => "terminal",
            ToolId::Jobs => "jobs",
            ToolId::Git => "git",
            ToolId::Changes => "changes",
            ToolId::Files => "files",
            ToolId::Explorer => "explorer",
            ToolId::Notes => "notes",
            ToolId::Browser => "browser",
            ToolId::Info => "info",
            ToolId::Session => "session",
            ToolId::Trajectory => "trajectory",
            ToolId::Log => "log",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            ToolId::Terminal => "terminal",
            ToolId::Jobs => "server",
            ToolId::Git => "git",
            ToolId::Changes => "diff",
            ToolId::Files => "files",
            ToolId::Explorer => "folder",
            ToolId::Notes => "bookmark",
            ToolId::Browser => "globe",
            ToolId::Info => "layout",
            ToolId::Session => "activity",
            ToolId::Trajectory => "trajectory",
            ToolId::Log => "list",
        }
    }
}

/// Isi panel yang dipasang dari luar (Sidebar, Chat, Docs, alat).
pub struct PanelContent {
    pub sidebar: Option<AnyView>,
    pub chat: Option<AnyView>,
    pub docs: Option<AnyView>,
    pub tool: Option<Box<dyn Fn(ToolId, &mut Window, &mut App) -> Option<AnyView>>>,
}

pub struct ShellLayout {
    app: Entity<AppState>,
    /// Persentase per panel resizable (jumlah panel terbuka dinormalisasi saat render).
    sizes: [f32; 4],
    pub active_tool: ToolId,
    group: Option<Bounds<Pixels>>,
    dragging: Option<usize>,
    pub content: PanelContent,
    saved: String,
    /// Smart resize otomatis: aktif sejak aplikasi dibuka, mati bila pengguna menyeret pemisah.
    auto_smart: bool,
    auto_w: f32,
    /// Status terlipat pada render sebelumnya, untuk mempertahankan lebar sidebar saat panel lain dibuka/ditutup.
    prev_collapsed: Option<Vec<bool>>,
    /// Jumlah background job aktif (sesi terpilih, atau semua bila belum ada sesi) untuk lencana Jobs.
    jobs_badge: usize,
    subs: Vec<(String, String)>,
}

fn layout_path() -> std::path::PathBuf {
    crate::core::services::app_data_dir().join("layout.json")
}

fn remember(cx: &App) -> bool {
    crate::core::settings::SettingsStore::global(cx).read(cx).get("rememberLayout").as_bool().unwrap_or(true)
}

impl ShellLayout {
    pub fn new(app: Entity<AppState>, content: PanelContent, cx: &mut Context<Self>) -> Self {
        cx.observe(&app, |s, _, cx| {
            s.persist(cx);
            cx.notify();
        })
        .detach();
        // Lebar klaster titlebar baru terukur setelah frame pertama; hitung ulang cadangan kepala panel saat berubah
        // (tanpa ini cadangan tetap 0 dan tab panel paling kanan tertimpa klaster).
        cx.observe_global::<super::titlebar::TitleCluster>(|_, cx| cx.notify()).detach();
        cx.set_global(OpenToolRequest(None));
        cx.observe_global::<OpenToolRequest>(|s, cx| {
            if let Some(t) = cx.global::<OpenToolRequest>().0 {
                s.open_tool(t, cx);
            }
        })
        .detach();
        let mut me = Self { app, sizes: DEFAULT_LAYOUT, active_tool: ToolId::Terminal, group: None, dragging: None, content, saved: String::new(), auto_smart: true, auto_w: 0., prev_collapsed: None, jobs_badge: 0, subs: vec![] };
        if let Some(q) = crate::core::quota::QuotaStore::try_global(cx) {
            cx.observe(&q, |s, _, cx| if !s.subs.is_empty() { cx.notify() }).detach();
        }
        // Langganan (agent ACP terhubung) untuk bagian bawah rel: dideteksi di latar tiap 30 dtk (memeriksa CLI di disk).
        cx.spawn(async move |this, cx| loop {
            let subs = cx.background_executor().spawn(async { super::sub_rail::detect() }).await;
            let alive = this
                .update(cx, |s, cx| {
                    if s.subs != subs {
                        s.subs = subs;
                        cx.notify();
                    }
                })
                .is_ok();
            if !alive {
                break;
            }
            cx.background_executor().timer(std::time::Duration::from_secs(30)).await;
        })
        .detach();
        cx.observe_global::<RailCounts>(|_, cx| cx.notify()).detach();
        // Gaya panel (pulau/rapat) dari Pengaturan berlaku langsung.
        if let Some(st) = crate::core::settings::SettingsStore::try_global(cx) {
            cx.observe(&st, |_, _, cx| cx.notify()).detach();
        }
        // Jumlah job aktif: baca berkas job di latar tiap 2 dtk (panel Jobs sendiri baru dibuat saat dibuka).
        cx.spawn(async move |this, cx| loop {
            let live: Vec<Option<String>> = cx
                .background_executor()
                .spawn(async {
                    let dir = crate::core::services::app_data_dir().join("jobs");
                    crate::jobs::list(&dir)
                        .iter()
                        .filter(|j| matches!(j["status"].as_str(), Some("running" | "starting")))
                        // Berkas job dari sesi Zandor sebelumnya bisa masih bertulis "running" walau prosesnya sudah
                        // mati (Zandor ditutup): hanya hitung job yang prosesnya benar-benar hidup.
                        .filter(|j| j["pid"].as_u64().is_some_and(|p| crate::core::acp::host::pid_alive(p as u32)))
                        .map(|j| j["sessionID"].as_str().map(String::from))
                        .collect()
                })
                .await;
            let alive = this
                .update(cx, |s, cx| {
                    let sel = crate::core::projects::ProjectStore::global(cx).read(cx).selection.session_id.clone();
                    let n = live.iter().filter(|sid| sel.is_none() || sid.as_deref() == sel.as_deref()).count();
                    if n != s.jobs_badge {
                        s.jobs_badge = n;
                        cx.notify();
                    }
                })
                .is_ok();
            if !alive {
                break;
            }
            cx.background_executor().timer(std::time::Duration::from_secs(2)).await;
        })
        .detach();
        if remember(cx) {
            me.restore(cx);
        }
        me.sync_docs(cx);
        let docs = super::docs_panel::DocsState::global(cx);
        cx.observe(&docs, |s, _, cx| s.sync_docs(cx)).detach();
        me
    }

    /// Panel 3 (dokumen) otomatis tersembunyi bila tak ada dokumen terbuka, dan tampil saat ada yang dibuka.
    fn sync_docs(&mut self, cx: &mut Context<Self>) {
        let has_docs = !super::docs_panel::DocsState::global(cx).read(cx).open.is_empty();
        if has_docs == self.app.read(cx).is_collapsed(PanelId::Docs) {
            self.app.update(cx, |a, cx| a.toggle(PanelId::Docs, cx));
        }
    }

    /// Simpan ukuran panel, panel terlipat, dan alat aktif (pengaturan `rememberLayout`).
    fn snapshot(&self, cx: &App) -> String {
        let collapsed: Vec<String> = PANEL_IDS.iter().filter(|p| self.app.read(cx).is_collapsed(**p)).map(|p| format!("{p:?}")).collect();
        serde_json::json!({ "version": 1, "sizes": self.sizes, "collapsed": collapsed, "tool": self.active_tool.key() }).to_string()
    }

    fn persist(&mut self, cx: &mut Context<Self>) {
        if !remember(cx) {
            return;
        }
        let snap = self.snapshot(cx);
        if snap != self.saved {
            let _ = std::fs::write(layout_path(), &snap);
            self.saved = snap;
        }
    }

    fn restore(&mut self, cx: &mut Context<Self>) {
        let Ok(text) = std::fs::read_to_string(layout_path()) else { return };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return };
        if let Some(a) = v["sizes"].as_array() {
            if a.len() == 4 && a.iter().all(|x| x.as_f64().is_some_and(|f| f.is_finite() && f > 0.)) {
                for (n, x) in a.iter().enumerate() {
                    self.sizes[n] = x.as_f64().unwrap_or(25.) as f32;
                }
            }
        }
        if let Some(k) = v["tool"].as_str() {
            if let Some(t) = TOOL_IDS.iter().find(|t| t.key() == k) {
                self.active_tool = *t;
            }
        }
        cx.set_global(super::agent_control::ActiveTool(self.active_tool));
        let names: Vec<String> = v["collapsed"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        self.app.update(cx, |a, _| {
            a.collapsed.clear(); // tata letak tersimpan menggantikan tampilan awal sepenuhnya
            for p in PANEL_IDS {
                if names.contains(&format!("{p:?}")) {
                    a.collapsed.insert(p);
                }
            }
        });
        self.saved = text;
    }

    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.sizes = DEFAULT_LAYOUT;
        self.persist(cx);
        cx.notify();
    }

    /// Smart resize: sidebar "secukupnya" (16rem, maks 22% grup), sisanya dibagi rata panel utama terbuka.
    pub fn smart_resize(&mut self, cx: &mut Context<Self>) {
        self.auto_smart = true;
        let Some(g) = self.group else { return };
        let scale = cx.global::<Theme>().scale;
        let w: f32 = g.size.width.into();
        self.auto_w = w;
        let side = ((16. * 16. * scale) / w * 100.).min(22.);
        let open: Vec<usize> = (1..4).filter(|i| !self.app.read(cx).is_collapsed(RESIZABLE[*i])).collect();
        let rest = (100. - side) / open.len().max(1) as f32;
        self.sizes[0] = side;
        for i in 1..4 {
            self.sizes[i] = if open.contains(&i) { rest } else { self.sizes[i] };
        }
        self.persist(cx);
        cx.notify();
    }

    pub fn open_tool(&mut self, tool: ToolId, cx: &mut Context<Self>) {
        self.active_tool = tool;
        cx.set_global(super::agent_control::ActiveTool(tool));
        if self.app.read(cx).is_collapsed(PanelId::Tools) {
            self.app.update(cx, |a, cx| a.toggle(PanelId::Tools, cx));
        }
        self.persist(cx);
        cx.notify();
    }

    fn drag_to(&mut self, sep: usize, x: Pixels, open: &[usize], cx: &mut Context<Self>) {
        let Some(g) = self.group else { return };
        let scale = cx.global::<Theme>().scale;
        let gw: f32 = g.size.width.into();
        let total: f32 = open.iter().map(|i| self.sizes[*i]).sum();
        let (a, b) = (open[sep], open[sep + 1]);
        let before: f32 = open[..sep].iter().map(|i| self.sizes[*i]).sum::<f32>() / total * gw;
        let pair = (self.sizes[a] + self.sizes[b]) / total * gw;
        let min_a = min_rem(RESIZABLE[a]) * 16. * scale;
        let mut min_b = min_rem(RESIZABLE[b]) * 16. * scale;
        if sep + 2 == open.len() {
            let r: f32 = cx.try_global::<crate::ui::HeaderReserve>().map(|r| r.right).unwrap_or(px(0.)).into();
            min_b = min_b.max(r + LAST_LABEL_REM * 16. * scale);
        }
        let xa: f32 = (x - g.left()).into();
        let new_a = (xa - before).clamp(min_a, (pair - min_b).max(min_a));
        let pa = new_a / gw * total;
        let pb = (pair - new_a) / gw * total;
        self.sizes[a] = pa;
        self.sizes[b] = pb;
        cx.notify();
    }
}

fn panel_empty(title: String, body: String) -> impl IntoElement {
    empty_state("panel_doc", title, body)
}

impl Render for ShellLayout {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let c = t.colors.clone();
        // Gaya "rapat": panel menempel tanpa jarak, tanpa radius; pemisah = garis 1px.
        let flush = crate::core::settings::SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).str("panelStyle") == "flush");
        let sep_w = if flush { px(1.) } else { t.rem(rem::SEPARATOR) };
        let gap = if flush { px(0.) } else { sep_w };
        let wide = super::sidebar::sidebar_tab_list(cx).len() >= 3;
        SIDEBAR_WIDE.store(wide, std::sync::atomic::Ordering::Relaxed);
        let collapsed: Vec<bool> = RESIZABLE.iter().map(|p| self.app.read(cx).is_collapsed(*p)).collect();
        let rail_hidden = self.app.read(cx).is_collapsed(PanelId::Rail);
        let open: Vec<usize> = (0..4).filter(|i| !collapsed[*i]).collect();
        set_panel_shown(PanelShown { docs: !collapsed[2], tools: !collapsed[3] }, cx);
        // Sidebar (P1) mempertahankan lebarnya saat panel lain dibuka/ditutup: porsi sidebar terhadap grup dijaga tetap.
        if let Some(prev) = self.prev_collapsed.as_ref().filter(|p| **p != collapsed) {
            if !prev[0] && !collapsed[0] {
                let old_total: f32 = (0..4).filter(|i| !prev[*i]).map(|i| self.sizes[i]).sum::<f32>().max(1.);
                let frac = (self.sizes[0] / old_total).clamp(0.01, 0.9);
                let others: f32 = (1..4).filter(|i| !collapsed[*i]).map(|i| self.sizes[i]).sum();
                if others > 0. {
                    self.sizes[0] = frac / (1. - frac) * others;
                }
            }
        }
        if self.prev_collapsed.as_ref().is_some_and(|p| *p != collapsed) {
            self.auto_w = 0.; // panel dibuka/ditutup: mode otomatis menghitung ulang
        }
        self.prev_collapsed = Some(collapsed.clone());
        let total: f32 = open.iter().map(|i| self.sizes[*i]).sum::<f32>().max(1.);
        let i18n = cx.global::<I18n>();
        let tool_label = i18n.t(&format!("tools.{}", self.active_tool.key()));
        let empty_p3 = (i18n.t("empty.p3.title"), i18n.t("empty.p3.body"));
        let rail_labels: Vec<String> = TOOL_IDS.iter().map(|x| i18n.t(&format!("tools.{}", x.key()))).collect();
        let this = cx.entity();

        let frame = |pid: PanelId, inner: gpui::AnyElement| {
            let kind = match pid {
                PanelId::Sidebar | PanelId::Rail => SurfaceKind::SidePanel,
                _ => SurfaceKind::Panel,
            };
            surface(&t, kind)
                .flex()
                .flex_col()
                .size_full()
                .overflow_hidden()
                .when(flush, |d| d.rounded_none().border_0())
                .child(inner)
        };

        let last_min = cx.try_global::<crate::ui::HeaderReserve>().map(|r| r.right).unwrap_or(px(0.)) + t.rem(LAST_LABEL_REM);
        let mut group = div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(
                canvas(
                    {
                        let this = this.clone();
                        move |b, _, cx| {
                            let run = this.update(cx, |s, _| {
                                s.group = Some(b);
                                let w: f32 = b.size.width.into();
                                // Mode otomatis: hitung ulang tiap lebar grup berubah (buka, ubah ukuran, maksimalkan,
                                // pulihkan, minimize) sampai pengguna menyeret pemisah; Ctrl+Alt+0 menyalakannya lagi.
                                // Lebar sangat kecil (jendela diminimalkan) dilewati agar ukuran tak rusak.
                                let run = s.auto_smart && w > 100. && (w - s.auto_w).abs() > 1.;
                                if run {
                                    s.auto_w = w;
                                }
                                run
                            });
                            // Ditunda: notify saat prepaint tidak memicu render ulang, sehingga ukuran baru tak tampil.
                            if run {
                                let this = this.clone();
                                cx.defer(move |cx| this.update(cx, |s, cx| s.smart_resize(cx)));
                            }
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            );

        for (k, idx) in open.iter().enumerate() {
            let pid = RESIZABLE[*idx];
            let inner: gpui::AnyElement = match pid {
                PanelId::Sidebar => match &self.content.sidebar {
                    Some(v) => v.clone().cached(gpui::StyleRefinement::default().flex().flex_col().size_full()).into_any_element(),
                    None => div().into_any_element(),
                },
                PanelId::Chat => match &self.content.chat {
                    // Latar & maskot dianimasikan di luar view chat agar view chat yang di-cache tak dirender ulang tiap frame.
                    Some(v) => {
                        let (scene, mascot) = super::chat_panel::chat_backdrop::layers(cx);
                        // Jatuhkan berkas di mana saja di panel chat → lampiran. Dipasang di pembungkus (bukan di view
                        // chat yang di-cache) agar area pesan juga menerima, tidak hanya composer.
                        let chat_view = v.clone().downcast::<super::chat_panel::ChatPanel>().ok();
                        // Lapisan teratas: tak terlihat dan tak menghalangi klik, muncul (ikon + judul di tengah) hanya saat
                        // berkas dari OS diseret di atas panel. Sudut mengikuti gaya panel (pulau = membulat, rapat = siku).
                        let (accent, drop_bg) = (c.accent, c.accent.opacity(0.08));
                        let drop_title = cx.global::<crate::i18n::I18n>().t("chat.dropTitle");
                        let drop_hint = cx.global::<crate::i18n::I18n>().t("chat.dropHint");
                        let drop_layer = div()
                            .id("chat-drop-layer")
                            .absolute()
                            .inset_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(t.space(2))
                            .border_2()
                            .border_dashed()
                            .border_color(gpui::transparent_black())
                            .when(!flush, |d| d.rounded(t.rem(rem::RADIUS_LG)))
                            .opacity(0.)
                            .drag_over::<gpui::ExternalPaths>(move |st, _, _, _| st.opacity(1.).bg(drop_bg).border_color(accent))
                            .child(icon("upload").size(crate::ui::IconSize::Lg).color(accent))
                            .child(div().text_size(t.rem(t.ty(crate::theme::LABEL).size)).font_weight(gpui::FontWeight::SEMIBOLD).text_color(c.fg).child(drop_title))
                            .child(crate::ui::TypeExt::small(div(), &t).text_color(c.fg_muted).child(drop_hint))
                            .when_some(chat_view, |d, cv| {
                                d.on_drop(move |paths: &gpui::ExternalPaths, _, cx| {
                                    cv.update(cx, |s, cx| s.attach_dropped(paths.paths(), cx));
                                })
                            });
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .size_full()
                            .child(scene)
                            .child(v.clone().cached(gpui::StyleRefinement::default().flex().flex_col().size_full()))
                            .child(mascot)
                            .child(drop_layer)
                            .into_any_element()
                    }
                    None => div().into_any_element(),
                },
                PanelId::Docs => match &self.content.docs {
                    Some(v) => v.clone().cached(gpui::StyleRefinement::default().flex().flex_col().size_full()).into_any_element(),
                    None => panel_empty(empty_p3.0.clone(), empty_p3.1.clone()).into_any_element(),
                },
                _ => {
                    let body = self
                        .content
                        .tool
                        .as_ref()
                        .and_then(|f| f(self.active_tool, window, cx))
                        .map(|v| v.into_any_element())
                        .unwrap_or_else(|| div().into_any_element());
                    div()
                        .flex()
                        .flex_1()
                        .flex_col()
                        .min_h_0()
                        .child(
                            panel_header()
                                .slot("tools")
                                .left(
                                    div()
                                        .flex()
                                        .flex_1()
                                        .items_center()
                                        .gap(t.space(2))
                                        .min_w_0()
                                        .pl(t.space(3))
                                        .child(icon(self.active_tool.icon()).color(c.fg_muted))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_size(t.rem(t.ty(crate::theme::LABEL).size))
                                                .font_weight(gpui::FontWeight(t.ty(crate::theme::LABEL).weight))
                                                .child(tool_label.clone()),
                                        ),
                                )
                                // Tanpa tombol tutup: label alat (Git, Terminal, …) butuh ruang di samping klaster
                                // titlebar. Panel tetap ditutup lewat ikon Rel yang aktif atau toggle panel.
                                ,
                        )
                        .child(div().flex().flex_1().flex_col().min_h_0().child(body))
                        .into_any_element()
                }
            };
            let frac = self.sizes[*idx] / total;
            let app_for_focus = self.app.clone();
            group = group.child(
                div()
                    .h_full()
                    // Panel paling kanan memuat klaster titlebar di kepalanya: lebar minimum = cadangan klaster + ruang
                    // label, agar isi kepala (mis. ikon Git) tidak masuk ke bawah klaster.
                    .min_w(if k + 1 == open.len() { t.rem(min_rem(pid)).max(last_min) } else { t.rem(min_rem(pid)) })
                    .flex_basis(px(0.))
                    .flex_grow(frac)
                    .flex_shrink(1.)
                    .w_0()
                    // fase capture: panel tercatat aktif walau anaknya menelan klik; klik tidak dihentikan
                    .capture_any_mouse_down(move |_, _, cx| app_for_focus.update(cx, |a, cx| a.set_active_panel(pid, cx)))
                    // Pulau: panel paling kanan menyatu dengan Rel menjadi satu kartu (sisi kanannya siku, tanpa border).
                    .child(frame(pid, inner).when(!flush && !rail_hidden && k + 1 == open.len(), |d| d.rounded_r_none().border_r_0())),
            );

            if k + 1 < open.len() {
                let sep = k;
                let grip_bg = c.fg_subtle;
                let dragging = self.dragging == Some(sep);
                group = group.child(
                    div()
                        .id(("sep", sep))
                        .group("sep")
                        .relative()
                        .flex_none()
                        .w(sep_w)
                        .h_full()
                        .when(flush, |d| d.bg(if dragging { c.fg_subtle } else { c.border_soft }))
                        .cursor_col_resize()
                        .on_mouse_down(MouseButton::Left, cx.listener(move |s, _, _, cx| {
                            s.dragging = Some(sep);
                            s.auto_smart = false;
                            cx.notify();
                        }))
                        // Rapat: garis 1px terlalu tipis untuk diseret; area seret diperlebar di atas tepi panel.
                        .when(flush, |d| {
                            d.child(
                                div()
                                    .id(("sep-hit", sep))
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left(px(-3.))
                                    .w(px(7.))
                                    .cursor_col_resize()
                                    .on_mouse_down(MouseButton::Left, cx.listener(move |s, _, _, cx| {
                                        s.dragging = Some(sep);
                                        s.auto_smart = false;
                                        cx.notify();
                                    })),
                            )
                        })
                        .when(!flush, |d| d.child(
                            div()
                                .absolute()
                                .top(gpui::relative(0.5))
                                .left(sep_w / 2. - sep_w / 6.)
                                .mt(-t.space(7) / 2.)
                                .w(sep_w / 3.)
                                .h(t.space(7))
                                .rounded(t.rem(rem::RADIUS_FULL))
                                .bg(grip_bg)
                                .opacity(if dragging { 1. } else { 0. })
                                .group_hover("sep", |s| s.opacity(1.)),
                        ))

                );
            }
        }

        // Titlebar menyatu dengan panel: klaster tombol (menu, navigasi, cari, pemakaian, toggle panel, pengaturan,
        // kontrol jendela) melayang di pojok kanan atas. Kepala panel paling kanan mencadangkan ruang selebar bagian
        // klaster yang menumpang di atasnya; rel alat dimulai di bawah klaster.
        {
            let cluster_w = cx.try_global::<super::titlebar::TitleCluster>().map(|c| c.0).unwrap_or(px(0.));
            let rail_w = if rail_hidden { px(0.) } else { t.rem(rem::RAIL_WIDTH) };
            let slot = open.last().map(|i| match RESIZABLE[*i] {
                PanelId::Sidebar => "sidebar",
                PanelId::Chat => "chat",
                PanelId::Docs => "docs",
                _ => "tools",
            });
            // Rel menempel pada panel paling kanan (tanpa jarak), klaster menempel tepi kanan jendela.
            let right = if cluster_w <= px(0.) { px(0.) } else { (cluster_w - rail_w - gap + t.space(1)).max(px(0.)) };
            let next = crate::ui::HeaderReserve { slot, right };
            if cx.try_global::<crate::ui::HeaderReserve>().copied() != Some(next) {
                cx.set_global(next);
                // View panel di-cache: render ulang agar kepalanya membaca cadangan baru.
                let ids: Vec<gpui::EntityId> =
                    [&self.content.sidebar, &self.content.chat, &self.content.docs].into_iter().flatten().map(|v| v.entity_id()).collect();
                // Kepala panel Alat dirender di view ini sendiri (sebelum cadangan dihitung): render ulang juga.
                let me = cx.entity().entity_id();
                cx.defer(move |cx| ids.into_iter().chain([me]).for_each(|id| cx.notify(id)));
            }
        }

        let open_for_move = open.clone();
        let mut body = div()
            .flex()
            .size_full()
            .min_h_0()
            .px(gap)
            .pt(gap)
            .pb(gap)
            .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                if let Some(sep) = s.dragging {
                    if e.dragging() {
                        s.drag_to(sep, e.position.x, &open_for_move, cx);
                    } else {
                        s.dragging = None;
                        s.persist(cx);
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|s, _, _, cx| {
                s.dragging = None;
                s.persist(cx);
                cx.notify();
            }))
            .child(group);

        if !rail_hidden {
            let tools_open = !self.app.read(cx).is_collapsed(PanelId::Tools);
            // Rel = bagian kanan panel paling kanan: kepala panel membentang di atas kolom Rel (tempat tombol jendela),
            // garis bawah kepala menyambung, lalu ikon Rel di bawahnya dipisah garis kiri.
            let mut rail = div()
                .flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .flex_col()
                .items_center()
                .gap(t.space(1))
                .py(t.space(2))
                .when(!open.is_empty(), |d| d.border_l_1().border_color(c.border_soft));
            let btn_radius = t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]);
            let rc = cx.try_global::<RailCounts>().copied().unwrap_or_default();
            for (n, tool) in TOOL_IDS.iter().enumerate() {
                if *tool == ToolId::Info {
                    rail = rail.child(div().w(t.rem(1.25)).h(gpui::px(1.)).my(t.space(1)).bg(t.colors.border_soft));
                }
                let tool = *tool;
                let pressed = tool == self.active_tool && tools_open;
                let count = match tool {
                    ToolId::Terminal => rc.terminal,
                    ToolId::Jobs => self.jobs_badge,
                    ToolId::Browser => rc.browser,
                    ToolId::Changes => rc.changes,
                    _ => 0,
                };
                let label = if count > 0 { format!("{} · {count}", rail_labels[n]) } else { rail_labels[n].clone() };
                let b = icon_button(("rail", n), tool.icon(), label).muted(true)
                    .radius(btn_radius)
                    .pressed(pressed)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        // klik ikon yang sedang aktif → tutup Panel 4
                        if tool == s.active_tool && !s.app.read(cx).is_collapsed(PanelId::Tools) {
                            s.app.update(cx, |a, cx| a.toggle(PanelId::Tools, cx));
                            s.persist(cx);
                            cx.notify();
                        } else {
                            s.open_tool(tool, cx);
                        }
                    }));
                rail = rail.child(
                    div()
                        .relative()
                        .flex_none()
                        .child(b)
                        .when(count > 0, |d| d.child(rail_badge(&t, count))),
                );
            }
            if let Some(list) = super::sub_rail::list(&t, &self.app, &self.subs, cx) {
                rail = rail.child(div().flex_1()).child(list);
            }
            let joined = !flush && !open.is_empty();
            let rail = surface(&t, SurfaceKind::SidePanel)
                .flex()
                .flex_none()
                .flex_col()
                .w(t.rem(rem::RAIL_WIDTH))
                .overflow_hidden()
                .when(flush, |d| d.rounded_none().border_0())
                .when(joined, |d| d.rounded_l_none().border_l_0())
                .capture_any_mouse_down({
                    let app = self.app.clone();
                    move |_, _, cx| app.update(cx, |a, cx| a.set_active_panel(PanelId::Rail, cx))
                })
                .child(div().flex_none().w_full().h(t.rem(rem::PANEL_HEADER_HEIGHT)).border_b_1().border_color(c.border_soft))
                .child(rail);
            body = body.child(rail);
        }
        body
    }
}

