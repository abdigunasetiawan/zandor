//! Top bar (frameless) — port shell/TitleBar.tsx + .titlebar/.omnibox di styles.css.
use super::state::{format_combo, AppState, PANEL_IDS, SMART_RESIZE_SHORTCUT};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{icon, icon_button, menu_item, popup, separator, v_divider, ControlSize, IconSize};
use gpui::{
    anchored, div, prelude::*, px, App, Context, Anchor, Entity, IntoElement, MouseButton,
    SharedString, Window, WindowControlArea,
};

/// Isi menu bar: (kunci label menu, [id perintah | "-"]).
const MENUS: &[(&str, &[&str])] = &[
    ("menu.file", &["app.openSettings", "-", "window.close"]),
    (
        "menu.view",
        &[
            "view.toggleSidebar", "view.toggleChat", "view.toggleDocs", "view.toggleTools", "view.toggleRail",
            "view.smartResize", "view.resetLayout", "-", "view.zoomIn", "view.zoomOut", "view.zoomReset", "-",
            "view.toggleTheme", "view.langId", "view.langEn",
        ],
    ),
    ("menu.help", &["app.palette", "help.about"]),
    ("menu.dev", &["dev.designSystem", "dev.screens", "dev.labs", "-", "dev.deleteChats"]),
];

pub struct TitleBar {
    app: Entity<AppState>,
    /// Daftar menu utama (dari tombol ikon) terbuka.
    root_open: bool,
    /// Submenu yang terbuka di dalam daftar menu utama.
    open_menu: Option<usize>,
    sysmon_open: bool,
    pub on_command: Option<std::rc::Rc<dyn Fn(&str, &mut Window, &mut App)>>,
}

/// Geometri horizontal tombol kontrol jendela (dalam rem):
/// `(lebar_min_max, lebar_close, inset_kanan_close)`.
///
/// `ShellLayout` memberi padding luar `SEPARATOR` sebelum Rel alat (`RAIL_WIDTH`), sehingga pusat ikon
/// Rel berada di `SEPARATOR + RAIL_WIDTH / 2` dari tepi kanan. Tombol Tutup diperluas selebar
/// `RAIL_WIDTH + SEPARATOR` dengan `pr(SEPARATOR)` agar pusat ikonnya tepat segaris dengan Rel,
/// jarak pusat antar tombol `—` · `❐` · `×` tetap seragam (`RAIL_WIDTH`), dan area klik Tutup tetap
/// mencapai sudut kanan atas layar (Fitts's law saat jendela dimaksimalkan).
fn window_control_metrics_rem() -> (f32, f32, f32) {
    window_control_metrics_for(rem::SEPARATOR)
}

/// Seperti [`window_control_metrics_rem`] dengan jarak tepi kanan `sep` (gaya rapat = 0, pulau = `SEPARATOR`).
fn window_control_metrics_for(sep: f32) -> (f32, f32, f32) {
    let w = rem::RAIL_WIDTH;
    (w, w + sep, sep)
}

impl TitleBar {
    pub(super) fn set_open_menu(&mut self, idx: Option<usize>, cx: &mut Context<Self>) {
        self.root_open = idx.is_some();
        self.open_menu = idx;
        cx.notify();
    }

    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        // Segarkan indikator CPU/RAM mengikuti interval sampel pemantau (thread latar).
        crate::core::sysmon::snapshot();
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(crate::core::sysmon::INTERVAL).await;
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                break;
            }
        })
        .detach();
        Self { app, root_open: false, open_menu: None, sysmon_open: false, on_command: None }
    }

    fn window_controls(&self, window: &Window, t: &Theme, i: &I18n, cx: &App) -> gpui::AnyElement {
        let maximized = window.is_maximized();
        // Tombol Tutup segaris dengan Rel: jarak tepi kanan mengikuti gaya panel (rapat tanpa jarak).
        let flush = crate::core::settings::SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).str("panelStyle") == "flush");
        let (btn_w_rem, close_w_rem, close_pr_rem) = window_control_metrics_for(if flush { 0. } else { rem::SEPARATOR });
        let w = t.rem(btn_w_rem);
        let _ = close_w_rem;
        let radius = t.rem(rem::RADIUS_MD);
        let close_pr = t.rem(close_pr_rem);
        let (hover, danger, on_accent, fg, muted) = (t.colors.hover, t.colors.danger, t.colors.on_accent, t.colors.fg, t.colors.fg_muted);
        let ctl = |id: &'static str, glyph: &'static str, label: String, close: bool| {
            div()
                .id(id)
                .flex()
                .items_center()
                .justify_center()
                .h_full()
                // Semua tombol selebar Rel; Tutup tepat di atas kolom Rel (jarak tepi kanan lewat padding wadah),
                // jadi latar hover-nya sama lebar dan segaris dengan kartu Rel. Gaya pulau: sudut membulat seperti kartu.
                .w(w)
                .when(!flush, |d| d.rounded(radius))
                // Redup seperti ikon titlebar lain; terang saat di-hover.
                .text_color(muted)
                .tooltip(crate::ui::tooltip::text_tooltip(label.into()))
                .hover(move |s| if close { s.bg(danger).text_color(on_accent) } else { s.bg(hover).text_color(fg) })
                .child(icon(glyph))
        };
        // Minimize dan Close sengaja tombol area klien biasa (klik ditangani aplikasi), BUKAN
        // `window_control_area(Min/Close)`: area kontrol non-klien (HTMINBUTTON/HTCLOSE) membuat Windows menampilkan
        // tooltip bawaannya sendiri ("Close") di luar kendali GPUI, yang bisa tersangkut di layar. Maximize tetap
        // `WindowControlArea::Max` karena Snap Layouts Windows 11 hanya muncul dari HTMAXBUTTON.
        div()
            .flex()
            .flex_none()
            .self_stretch()
            .pr(close_pr)
            .child(ctl("win-min", "minimize", i.t("window.minimize"), false).on_click(|_, window, _| window.minimize_window()))
            .child(
                ctl("win-max", if maximized { "restore" } else { "maximize" }, i.t(if maximized { "window.restore" } else { "window.maximize" }), false)
                    .window_control_area(WindowControlArea::Max),
            )
            .child(ctl("win-close", "close", i.t("window.close"), true).on_click(|_, window, cx| {
                // Bawaan: sembunyikan ke system tray (agent tetap jalan); keluar penuh lewat menu tray.
                let to_tray = crate::core::settings::SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).bool("closeToTray"));
                if !(to_tray && crate::tray::hide_main()) {
                    window.remove_window();
                }
            }))
            .into_any_element()
    }

    /// Pil `[aktivitas] CPU% · RAM` (pohon proses Zandor); klik membuka popup rincian.
    fn sysmon(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::AnyElement {
        use crate::core::sysmon::{fmt_bytes, snapshot};
        let i = cx.global::<I18n>().clone();
        let snap = snapshot();
        let (hover, active, muted) = (t.colors.hover, t.colors.active, t.colors.fg_muted);
        let text = match &snap {
            Some(s) => format!("{:.0}% · {}", s.tree.cpu, fmt_bytes(s.tree.mem)),
            None => "—".into(),
        };
        let pill = div()
            .id("sysmon")
            .flex()
            .items_center()
            .gap(t.space(1))
            .h(t.rem(rem::CONTROL_SM))
            .px(t.space(2))
            .rounded(t.rem(rem::RADIUS_MD))
            .text_color(muted)
            .text_size(t.rem(crate::theme::SMALL.size))
            .font_family(t.font_code.clone())
            .whitespace_nowrap()
            .cursor_pointer()
            .when(self.sysmon_open, |d| d.bg(active))
            .hover(move |s| s.bg(hover))
            .tooltip(crate::ui::tooltip::text_tooltip(i.t("sysmon.label").into()))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| {
                this.sysmon_open = !this.sysmon_open;
                cx.notify();
            }))
            .child(icon("activity").size(IconSize::Sm).color(muted))
            .child(text);
        let mut wrap = div().relative().child(pill);
        if self.sysmon_open {
            wrap = wrap.child(
                crate::ui::overlay_deferred(
                    anchored().anchor(Anchor::TopRight).snap_to_window_with_margin(px(8.)).child(
                        div().mt(t.space(1)).child(sysmon_popup(t, &i, snap.as_ref()).on_mouse_down_out(cx.listener(
                            |this, _, _, cx| {
                                this.sysmon_open = false;
                                cx.notify();
                            },
                        ))),
                    ),
                )
                .with_priority(65),
            );
        }
        wrap.into_any_element()
    }

    /// Satu tombol ikon menu; klik membuka daftar menu utama (Berkas, Tampilan, Bantuan, …), dan setiap menu
    /// membuka submenu perintahnya di sebelah kanan (hover atau klik).
    fn menu_bar(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::AnyElement {
        let i = cx.global::<I18n>().clone();
        let i = &i;
        let menu_l = i.t("menu.app");
        let mut wrap = div().relative().flex_none().child(
            icon_button("app-menu", "menu", menu_l).muted(true)
                .pressed(self.root_open)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.root_open = !this.root_open;
                    this.open_menu = None;
                    cx.notify();
                })),
        );
        if !self.root_open {
            return wrap.into_any_element();
        }
        // Menu Dev Tools hanya untuk build pengembangan; pengguna rilis tidak melihatnya.
        let menus: Vec<_> = MENUS.iter().filter(|(k, _)| cfg!(debug_assertions) || *k != "menu.dev").collect();
        let mut root = popup(t).min_w(t.rem(rem::SPACE[7] * 3.));
        for (idx, (label_key, _)) in menus.iter().enumerate() {
            root = root.child(
                div()
                    .id(("menu-h", idx))
                    .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                        if *on && this.open_menu != Some(idx) {
                            this.open_menu = Some(idx);
                            cx.notify();
                        }
                    }))
                    .child(
                        menu_item(("menu", idx), i.t(label_key))
                            .submenu(true)
                            .highlighted(self.open_menu == Some(idx))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_menu = Some(idx);
                                cx.notify();
                            })),
                    ),
            );
        }
        let mut row = div().flex().items_start().gap(t.space(1)).child(root);
        if let Some(idx) = self.open_menu.filter(|ix| *ix < menus.len()) {
            let ids = menus[idx].1;
            {
                let mut list = popup(t).min_w(t.rem(rem::SPACE[7] * 4.));
                for (n, id) in ids.iter().enumerate() {
                    if *id == "-" {
                        list = list.child(separator(t));
                        continue;
                    }
                    let id_s: SharedString = (*id).into();
                    let mut item = menu_item(("mi", idx * 100 + n), i.t(super::commands::find(id).map(|c| c.title_key).unwrap_or(id)))
                        .danger(*id == "dev.deleteChats")
                        .on_click(cx.listener(
                        move |this, _, w, cx| {
                            this.open_menu = None;
                            this.root_open = false;
                            cx.notify();
                            if let Some(f) = this.on_command.clone() {
                                f(&id_s, w, cx);
                            }
                        },
                    ));
                    if let Some(s) = super::commands::shortcut_of(id, cx) {
                        item = item.shortcut(format_combo(&s));
                    }
                    list = list.child(item);
                }
                // Submenu sejajar dengan baris menu induknya (tinggi item seragam CONTROL_MD + padding popup).
                row = row.child(div().mt(t.rem(rem::CONTROL_MD) * idx as f32).child(list));
            }
        }
        wrap = wrap.child(
            crate::ui::overlay_deferred(
                anchored().anchor(Anchor::TopLeft).snap_to_window_with_margin(px(8.)).child(
                    div().mt(t.space(1)).child(row.on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.open_menu = None;
                        this.root_open = false;
                        cx.notify();
                    }))),
                ),
            )
            .with_priority(65),
        );
        wrap.into_any_element()
    }
}

/// Lebar klaster titlebar yang melayang di pojok kanan atas (diukur saat paint), dibaca `ShellLayout`
/// untuk mencadangkan ruang di kepala panel paling kanan.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TitleCluster(pub gpui::Pixels);
impl gpui::Global for TitleCluster {}

/// Titlebar menyatu dengan panel (tanpa baris sendiri) di ruang kerja dan modal Pengaturan (ruang kerja tetap
/// tampil di belakangnya); halaman lain (Design System, Pemakaian, onboarding, dll.) tetap memakai baris titlebar.
pub(crate) fn is_merged(route: &str) -> bool {
    route.is_empty() || route == "/" || is_settings_modal(route)
}

/// Rute yang tampil sebagai modal Pengaturan di atas ruang kerja.
pub(crate) fn is_settings_modal(route: &str) -> bool {
    matches!(route, "/settings" | "/appearance" | "/shortcuts" | "/memory" | "/automation") || route.starts_with("/settings/")
}

impl Render for TitleBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let route = self.app.read(cx).current().to_string();
        let i18n = cx.global::<I18n>();
        let on_settings = route.starts_with("/settings");
        let modal = is_settings_modal(&route);
        let full_page = modal || matches!(route.as_str(), "/design-system" | "/screens" | "/labs");
        let bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(t.space(2))
            .h(t.rem(rem::TITLEBAR_HEIGHT))
            .pl(t.space(2))
            .text_color(t.colors.fg)
            // Saat modal Pengaturan terbuka, top bar menyatu dengan ruang kerja di belakang backdrop.
            .when(full_page && !modal, |d| d.bg(t.colors.bg).border_b_1().border_color(t.colors.border_soft));

        // Onboarding: hanya area seret + kontrol jendela.
        if route.trim_end_matches('/') == "/welcome" {
            let controls = self.window_controls(window, &t, i18n, cx);
            return bar
                .child(div().flex_1().h_full().window_control_area(WindowControlArea::Drag))
                .child(controls)
                .into_any_element();
        }
        let (can_back, can_forward) = {
            let a = self.app.read(cx);
            (a.can_back(), a.can_forward())
        };
        let collapsed: Vec<bool> = PANEL_IDS.iter().map(|p| self.app.read(cx).is_collapsed(*p)).collect();
        let app = self.app.clone();
        let i18n = cx.global::<I18n>();
        let back_l = i18n.t("nav.back");
        let fwd_l = i18n.t("nav.forward");
        let smart_l = format!("{} ({})", i18n.t("panel.smartResize"), format_combo(SMART_RESIZE_SHORTCUT));
        let toggle_labels: Vec<String> =
            PANEL_IDS.iter().map(|p| format!("{} ({})", i18n.t(p.label_key()), format_combo(p.shortcut()))).collect();
        let settings_l = i18n.t("settings.title");
        let palette_l = i18n.t("palette.placeholder");
        let controls = self.window_controls(window, &t, cx.global::<I18n>(), cx);
        let menus = self.menu_bar(&t, cx);

        let nav = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(t.space(1))
            .child(icon_button("nav-back", "arrow_left", back_l).muted(true).disabled(!can_back).on_click({
                let app = app.clone();
                move |_, _, cx| app.update(cx, |a, cx| a.back(cx))
            }))
            .child(icon_button("nav-fwd", "arrow_right", fwd_l).muted(true).disabled(!can_forward).on_click({
                let app = app.clone();
                move |_, _, cx| app.update(cx, |a, cx| a.forward(cx))
            }));

        let drag = div().flex_1().min_w_0().h_full().window_control_area(WindowControlArea::Drag);
        // Kotak Command Palette dihapus (titlebar ringkas); fiturnya tetap lewat tombol cari dan Ctrl+K.
        let palette_btn = icon_button("palette", "search", format!("{palette_l} (Ctrl+K)")).muted(true).size(ControlSize::Sm).on_click({
            let cb = self.on_command.clone();
            move |_, w, cx| {
                if let Some(f) = cb.clone() {
                    f("app.palette", w, cx);
                }
            }
        });

        let merged = is_merged(&route);
        let sysmon = self.sysmon(&t, cx);
        let mut toggles = div().flex().flex_none().items_center().gap(t.space(1)).child(sysmon).child(
            icon_button("smart", "smart_layout", smart_l).muted(true).size(ControlSize::Sm).on_click({
                let cb = self.on_command.clone();
                move |_, w, cx| {
                    if let Some(f) = cb.clone() {
                        f("view.smartResize", w, cx);
                    }
                }
            }),
        );
        for (n, p) in PANEL_IDS.iter().enumerate() {
            let p = *p;
            let app = app.clone();
            // Bersih: semua ikon satu warna (redup) agar ketebalan garis tampak sama; panel terbuka ditandai latar
            // `hover` lembut tanpa border, tertutup tanpa latar.
            let b = icon_button(("toggle", n), p.icon(), toggle_labels[n].clone())
                .muted(true)
                .size(ControlSize::Sm)
                .on_click(move |_, _, cx| app.update(cx, |a, cx| a.toggle(p, cx)));
            let open = !collapsed[n];
            toggles = toggles.child(div().rounded(t.rem(rem::RADIUS_MD)).when(open, |d| d.bg(t.colors.hover)).child(b));
        }

        let tools = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(t.space(1))
            .when(!full_page, |d| d.child(toggles).child(v_divider(&t)))
            .child(
                icon_button("settings", "settings", settings_l).muted(true)
                    .size(ControlSize::Sm)
                    .pressed(on_settings)
                    .on_click(move |_, _, cx| {
                        app.update(cx, |a, cx| a.push("/settings", cx));
                    }),
            );

        // Peredup tanpa `occlude`, jadi tombol jendela dan area seret tetap berfungsi.
        let dim = modal.then(|| div().absolute().inset_0().bg(t.colors.backdrop));
        if merged {
            // Titlebar menyatu dengan panel: tanpa baris dan tanpa kotak Command Palette. Fitur palette tetap lewat
            // tombol cari (Ctrl+K). Klaster melayang di pojok kanan atas, tombol sejajar tengah kepala panel.
            let flush = crate::core::settings::SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).str("panelStyle") == "flush");
            let gap = if flush { px(0.) } else { t.rem(rem::SEPARATOR) };
            let left = div()
                .flex()
                .flex_none()
                .items_center()
                .gap(t.space(1))
                .h_full()
                .pt(gap)
                .pl(t.space(2))
                .pr(t.space(1))
                // Pemisah dari aksi kepala panel (kustomisasi, tutup) yang berada tepat di kiri klaster.
                // Menu, kembali/maju, dan cari tidak ditaruh di atas panel (pemilik): menu & palette tetap lewat
                // Ctrl+K, navigasi lewat pintasan.
                .child(v_divider(&t).h(t.rem(rem::CONTROL_SM) * 0.75).mr(t.space(1)))
                .child(tools);
            let _ = (menus, nav, palette_btn);
            let measure = gpui::canvas(
                |b, window, cx| {
                    let w = b.size.width;
                    if cx.try_global::<TitleCluster>().map(|c| c.0) != Some(w) {
                        cx.set_global(TitleCluster(w));
                        window.refresh();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full();
            return div()
                .id("titlebar-cluster")
                .absolute()
                .top_0()
                // Rapat: menempel tepi kanan jendela (Tutup segaris Rel). Pulau: seluruh klaster berada di dalam kepala
                // panel paling kanan (di kiri kartu Rel), jadi tidak ada tombol yang separuh di panel separuh di luar.
                .right({
                    let rail = !self.app.read(cx).is_collapsed(super::state::PanelId::Rail);
                    if flush { px(0.) } else { gap + if rail { t.rem(rem::RAIL_WIDTH) + gap } else { px(0.) } }
                })
                .flex()
                .items_stretch()
                .h(gap + t.rem(rem::PANEL_HEADER_HEIGHT))
                .text_color(t.colors.fg)
                .child(measure)
                .child(left)
                // Tombol jendela setinggi kepala panel (di bawah jarak tepi), tidak menyentuh kartu Rel.
                .child(div().flex().pt(gap).child(controls))
                .children(dim)
                .into_any_element();
        }
        bar.relative().child(nav).child(menus).child(palette_btn).child(drag).child(tools).child(controls).children(dim).into_any_element()
    }
}

/// Isi popup rincian pemakaian: tiga ringkasan (aplikasi, Zandor total, sistem), per jenis, dan daftar proses.
fn sysmon_popup(t: &Theme, i: &I18n, snap: Option<&crate::core::sysmon::Snapshot>) -> gpui::Div {
    use crate::core::sysmon::fmt_bytes;
    use crate::ui::surface::progress_bar_colored;
    let (muted, subtle) = (t.colors.fg_muted, t.colors.fg_subtle);
    let small = t.rem(crate::theme::SMALL.size);
    let mono = t.font_code.clone();
    let mut list = popup(t).w(t.rem(rem::SPACE[7] * 10.)).p(t.space(3)).gap(t.space(2));
    list = list.child(
        div().text_size(t.rem(crate::theme::LABEL.size)).font_weight(gpui::FontWeight::MEDIUM).child(i.t("sysmon.title")),
    );
    let Some(s) = snap else {
        return list.child(div().text_size(small).text_color(muted).child(i.t("sysmon.loading")));
    };
    let total = s.mem_total.max(1) as f32;
    let meter = |r: f32| if r >= 0.9 { t.colors.danger } else if r >= 0.75 { t.colors.warning } else { t.colors.fg_muted };
    let block = |title: String, hint: Option<String>, cpu: f32, mem: u64| {
        let mr = mem as f32 / total;
        let cr = cpu / 100.;
        div()
            .flex()
            .flex_col()
            .gap(t.space(1))
            .p(t.space(2))
            .rounded(t.rem(rem::RADIUS_MD))
            .bg(t.colors.hover)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().flex_1().min_w_0().truncate().text_size(small).font_weight(gpui::FontWeight::MEDIUM).child(title))
                    .child(div().text_size(small).font_family(mono.clone()).text_color(muted).child(format!("CPU {cpu:.1}%"))),
            )
            .when_some(hint, |d, h| d.child(div().text_size(small).text_color(subtle).truncate().child(h)))
            .child(progress_bar_colored(t, cr, meter(cr)))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(small)
                    .text_color(muted)
                    .font_family(mono.clone())
                    .child(format!("RAM {}", fmt_bytes(mem)))
                    .child(format!("{:.0}%", mr * 100.)),
            )
            .child(progress_bar_colored(t, mr, meter(mr)))
    };
    let sys_hint = format!("{} · {}", i.t("sysmon.cores").replace("{n}", &s.cores.to_string()), fmt_bytes(s.mem_total));
    list = list
        .child(block(i.t("sysmon.app"), None, s.app.cpu, s.app.mem))
        .child(block(i.t("sysmon.tree"), Some(i.t("sysmon.treeHint")), s.tree.cpu, s.tree.mem))
        .child(block(i.t("sysmon.system"), Some(sys_hint), s.system.cpu, s.system.mem));
    let row = |name: String, cpu: f32, mem: u64, extra: String| {
        div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(1))
            .text_size(small)
            .child(div().flex_1().min_w_0().truncate().child(name))
            .child(div().text_color(subtle).font_family(mono.clone()).child(extra))
            .child(div().w(t.rem(3.5)).flex().justify_end().font_family(mono.clone()).text_color(muted).child(format!("{cpu:.1}%")))
            .child(div().w(t.rem(4.5)).flex().justify_end().font_family(mono.clone()).text_color(muted).child(fmt_bytes(mem)))
    };
    let head = |k: &str| div().pt(t.space(1)).text_size(small).text_color(subtle).child(i.t(k));
    list = list.child(head("sysmon.byKind"));
    for (k, u, n) in s.by_kind() {
        list = list.child(row(i.t(k.label_key()), u.cpu, u.mem, format!("×{n}")));
    }
    list = list.child(head("sysmon.procs"));
    let mut procs =
        div().id("sysmon-procs").flex().flex_col().gap(t.space(1)).max_h(t.rem(rem::SPACE[7] * 6.)).overflow_y_scroll();
    for p in &s.procs {
        procs = procs.child(row(format!("{} · {}", p.name, i.t(p.kind.label_key())), p.cpu, p.mem, p.pid.to_string()));
    }
    list.child(procs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kontrol_jendela_sejajar_rel_dan_berjarak_seragam() {
        let (btn_w, close_w, close_pr) = window_control_metrics_rem();
        // Jarak pusat dari tepi kanan jendela (dalam rem).
        let rail_center_from_right = rem::SEPARATOR + rem::RAIL_WIDTH / 2.0;
        let close_content_w = close_w - close_pr;
        let close_center_from_right = close_pr + close_content_w / 2.0;
        let max_center_from_right = close_w + btn_w / 2.0;
        let min_center_from_right = close_w + btn_w + btn_w / 2.0;

        assert!((close_center_from_right - rail_center_from_right).abs() < 1e-5);
        assert!((max_center_from_right - close_center_from_right - rem::RAIL_WIDTH).abs() < 1e-5);
        assert!((min_center_from_right - max_center_from_right - rem::RAIL_WIDTH).abs() < 1e-5);
        // Pastikan selaras di seluruh skala UI yang didukung (75%–150%).
        for scale in crate::theme::UI_SCALES {
            let px_close = close_center_from_right * 16.0 * scale;
            let px_rail = rail_center_from_right * 16.0 * scale;
            assert!((px_close - px_rail).abs() < 1e-4, "skala {scale}: {px_close} != {px_rail}");
        }
    }
}
