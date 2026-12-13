//! Sidebar — port shell/Sidebar.tsx: kepala (logo, nama, badge, cari), tab Chat/Berkas, aksi, daftar project & sesi,
//! kelompok Chat, dan kaki (profil + status engine).
use super::state::AppState;
use crate::core::engine::SessionInfo;
use crate::core::projects::{session_title, LoadStatus, ProjectStore, SessionsState, CHAT_KEY};
use crate::core::services::EngineStatus;
use crate::i18n::I18n;
use crate::theme::{rem, Theme, H4};
use crate::ui::{
    badge, button, dialog, entry, icon, icon_button, kbd, menu_popup, search_box, section_header, status_dot, tabs,
    BadgeTone, ButtonVariant, ControlSize, IconSize, MenuEntry, StatusKind, TabItem, TextInput, ToastInput, ToastTone,
    Toasts, TypeExt,
};
use gpui::{
    div, prelude::*, Focusable, Anchor, AnyElement, App, ClipboardItem, Context, Entity, IntoElement, PathPromptOptions,
    SharedString, WeakEntity, Window,
};
use std::collections::HashSet;
use std::sync::Arc;

#[derive(Clone)]
enum SbDialog {
    Trust(String),
    /// Tambah project dengan pilihan engine (tampil bila ada engine remote): "local" atau id engine remote.
    AddWithEngine(String),
    RemoveProject(String, String),
    DeleteSession(String, String, String),
    RenameProject(String),
    RenameSession(String, String),
}

pub struct Sidebar {
    app: Entity<AppState>,
    store: Entity<ProjectStore>,
    engine: Entity<EngineStatus>,
    search: Entity<TextInput>,
    rename: Entity<TextInput>,
    show_search: bool,
    /// Penjalan perintah dari Root (tombol cari kepala sidebar membuka Command Palette).
    pub on_command: Option<std::rc::Rc<dyn Fn(&str, &mut Window, &mut App)>>,
    tab: SharedString,
    collapsed: HashSet<String>,
    /// Item yang disematkan: `p:<idProject>` atau `s:<idSesi>`. Disimpan di pref `sidebarPinned`.
    pinned: HashSet<String>,
    /// Urutan kustom hasil seret-lepas per kelompok (`projects`, id project, `CHAT_KEY`). Pref `sidebarOrder`.
    order: std::collections::HashMap<String, Vec<String>>,
    open_menu: Option<String>,
    hovered_row: Option<String>,
    dialog: Option<SbDialog>,
    /// Aktif selama `dialog` terbuka agar webview Browser disembunyikan dan tidak menutupi dialog.
    dialog_modal: Option<crate::ui::ModalGuard>,
    pstyle: Option<Entity<super::project_style_dialog::ProjectStyleDialog>>,
    /// Dialog pengaturan orkestrator project yang terbuka (ADR-086).
    orch_dlg: Option<Entity<super::orchestrator_dialog::OrchestratorDialog>>,
    /// Dialog "Arena baru" yang terbuka (ADR-090).
    arena_dlg: Option<Entity<super::arena_dialog::ArenaDialog>>,
    /// Lipatan sesi anak per sesi induk (pilihan pengguna); tanpa entri = terbuka bila ada tugas aktif.
    nest: std::collections::HashMap<String, bool>,
    files: Entity<super::files_tree::FilesTree>,
    /// Fokus keyboard daftar sesi: diambil saat sesi diklik agar tombol Delete menghapus sesi terpilih.
    focus: gpui::FocusHandle,
}


impl Sidebar {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let store = ProjectStore::global(cx);
        let engine = EngineStatus::global(cx);
        let i = cx.global::<I18n>();
        let (ph, ph2) = (i.t("sb.search"), i.t("sb.name"));
        let search = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.bare = true;
            ti
        });
        let rename = cx.new(|cx| TextInput::new(cx, ph2));
        cx.observe(&store, |_, _, cx| cx.notify()).detach();
        cx.observe(&crate::core::profile::Profile::global(cx), |_, _, cx| cx.notify()).detach();
        cx.observe(&crate::core::appearance::AppearanceStore::global(cx), |_, _, cx| cx.notify()).detach();
        cx.observe(&engine, |_, _, cx| cx.notify()).detach();
        cx.observe(&crate::core::settings::SettingsStore::global(cx), |_, _, cx| cx.notify()).detach();
        cx.observe_global::<crate::theme::Theme>(|_, cx| cx.notify()).detach();
        cx.observe_global::<crate::i18n::I18n>(|_, cx| cx.notify()).detach();
        // titik status sesi membaca ChatStore + Attention (panel di-cache: perlu notify eksplisit)
        cx.observe(&crate::core::chat_store::ChatStore::global(cx), |_, _, cx| cx.notify()).detach();
        if let Some(a) = super::notification_driver::Attention::global(cx) {
            cx.observe(&a, |_, _, cx| cx.notify()).detach();
        }
        if let Some(o) = crate::core::orchestrator::OrchestratorStore::try_global(cx) {
            cx.observe(&o, |_, _, cx| cx.notify()).detach();
        }
        if let Some(a) = crate::core::arena::ArenaStore::try_global(cx) {
            cx.subscribe(&a, |_, _, _: &crate::core::arena::ArenaEvent, cx| cx.notify()).detach();
        }
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&search, |_, _, _: &crate::ui::InputChanged, cx| cx.notify()).detach();
        if let Some(a) = crate::core::archive::ArchiveStore::global(cx) {
            cx.observe(&a, |_, _, cx| cx.notify()).detach();
        }
        let all_projects: HashSet<String> = store.read(cx).projects.iter().map(|p| p.id.clone()).collect();
        Self {
            app,
            store,
            engine,
            search,
            rename,
            show_search: false,
            on_command: None,
            tab: "sessions".into(),
            // Saat aplikasi dibuka semua folder proyek dilipat agar rapi (tidak memulihkan state terakhir).
            collapsed: all_projects,
            pinned: crate::core::chat_store::read_pref("sidebarPinned").and_then(|v| serde_json::from_str::<Vec<String>>(&v).ok()).unwrap_or_default().into_iter().collect(),
            order: crate::core::chat_store::read_pref("sidebarOrder").and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default(),
            open_menu: None,
            hovered_row: None,
            dialog: None,
            dialog_modal: None,
            pstyle: None,
            orch_dlg: None,
            arena_dlg: None,
            nest: Default::default(),
            files: cx.new(super::files_tree::FilesTree::new),
            focus: cx.focus_handle(),
        }
    }

    fn weak(cx: &Context<Self>) -> WeakEntity<Self> {
        cx.entity().downgrade()
    }

    fn set_hovered_row(&mut self, key: &str, hovered: bool, cx: &mut Context<Self>) {
        if hovered {
            if self.hovered_row.as_deref() != Some(key) {
                self.hovered_row = Some(key.to_string());
                cx.notify();
            }
        } else if self.hovered_row.as_deref() == Some(key) {
            self.hovered_row = None;
            cx.notify();
        }
    }

    fn pick_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: None });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(p) = paths.first() {
                    let p = p.to_string_lossy().to_string();
                    this.update(cx, |s, cx| {
                        s.dialog = Some(SbDialog::Trust(p));
                        cx.notify();
                    })
                    .ok();
                }
            }
        })
        .detach();
    }

    fn save_collapsed(&self) {
        let v: Vec<&String> = self.collapsed.iter().collect();
        crate::core::chat_store::write_pref("sidebarCollapsed", &serde_json::to_string(&v).unwrap_or_default());
    }

    /// Sematkan/lepas sematan satu item (`p:<id>` atau `s:<id>`) dan simpan ke pref.
    fn toggle_pin(&mut self, key: String, cx: &mut Context<Self>) {
        if !self.pinned.remove(&key) {
            self.pinned.insert(key);
        }
        let mut v: Vec<&String> = self.pinned.iter().collect();
        v.sort();
        crate::core::chat_store::write_pref("sidebarPinned", &serde_json::to_string(&v).unwrap_or_default());
        cx.notify();
    }

    /// Seret-lepas: pindahkan `dragged` ke posisi `target` dalam kelompok `group` (daftar penuh, bukan hasil cari).
    fn reorder(&mut self, group: &str, dragged: &str, target: &str, cx: &mut Context<Self>) {
        let st = self.store.read(cx);
        let (prefix, mut items): (&str, Vec<String>) = if group == "projects" {
            ("p", st.projects.iter().map(|p| p.id.clone()).collect())
        } else {
            ("s", st.sessions.get(group).map(|g| g.items.iter().map(|s| s.id.clone()).collect()).unwrap_or_default())
        };
        let order = self.order.get(group).cloned().unwrap_or_default();
        arrange(&mut items, |x| x.clone(), &order, |x| self.pinned.contains(&format!("{prefix}:{x}")));
        move_to(&mut items, dragged, target);
        self.order.insert(group.to_string(), items);
        crate::core::chat_store::write_pref("sidebarOrder", &serde_json::to_string(&self.order).unwrap_or_default());
        cx.notify();
    }

    fn new_session(&mut self, key: String, cx: &mut Context<Self>) {
        // Draf di project ini: sesi engine dibuat saat pesan pertama dikirim (lihat ChatPanel::send).
        self.store.update(cx, |s, cx| s.select(Some(key), None, cx));
        self.app.update(cx, |a, cx| a.push("/", cx));
    }

    /// Sesi biasa (bukan sesi utama orkestrator) di project bermode Orkestrator.
    fn new_plain_session(&mut self, key: String, cx: &mut Context<Self>) {
        let task = self.store.update(cx, |s, cx| s.create_session(&key, None, true, cx));
        cx.spawn(async move |_, cx| {
            let r = task.await;
            cx.update(|cx| match r {
                Ok(info) => {
                    if let Some(o) = crate::core::orchestrator::OrchestratorStore::try_global(cx) {
                        o.update(cx, |o, cx| o.set_plain_session(&info.id, true, cx));
                    }
                }
                Err(e) => toast_err(e, cx),
            });
        })
        .detach();
        self.app.update(cx, |a, cx| a.push("/", cx));
    }

    pub(crate) fn open_arena(&mut self, id: String, name: String, cx: &mut Context<Self>) {
        let d = cx.new(|cx| super::arena_dialog::ArenaDialog::new(id, name, cx));
        cx.subscribe(&d, |sb, _, _: &super::arena_dialog::ArenaClosed, cx| {
            sb.arena_dlg = None;
            cx.notify();
            super::browser::refresh(cx);
        })
        .detach();
        self.arena_dlg = Some(d);
        cx.notify();
        super::browser::refresh(cx);
    }

    fn open_orchestrator(&mut self, id: String, name: String, cx: &mut Context<Self>) {
        let d = cx.new(|cx| super::orchestrator_dialog::OrchestratorDialog::new(id, name, cx));
        cx.subscribe(&d, |sb, _, _: &super::orchestrator_dialog::OrchClosed, cx| {
            sb.orch_dlg = None;
            cx.notify();
            super::browser::refresh(cx);
        })
        .detach();
        self.orch_dlg = Some(d);
        cx.notify();
        super::browser::refresh(cx);
    }

    fn open_rename(&mut self, d: SbDialog, current: String, window: &mut Window, cx: &mut Context<Self>) {
        self.rename.update(cx, |r, cx| r.set_text(current, cx));
        self.dialog = Some(d);
        let fh = self.rename.read(cx).focus_handle(cx);
        window.focus(&fh, cx);
        cx.notify();
    }

    fn confirm(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.dialog.take() else { return };
        let name = self.rename.read(cx).text().trim().to_string();
        let store = self.store.clone();
        match d {
            SbDialog::Trust(path) => {
                let r = store.update(cx, |s, cx| s.add_project(&path, cx));
                match r {
                    Ok(p) => store.update(cx, |s, cx| s.select(Some(p.id), None, cx)),
                    Err(e) => toast_err(e, cx),
                }
            }
            SbDialog::AddWithEngine(eng) if eng == "local" => self.pick_folder(cx),
            SbDialog::AddWithEngine(eng) => {
                if let Err(e) = store.update(cx, |s, cx| s.add_remote_project(&name, &eng, cx)) {
                    toast_err(e, cx);
                }
            }
            SbDialog::RemoveProject(id, _) => store.update(cx, |s, cx| s.remove_project(&id, cx)),
            SbDialog::DeleteSession(key, sid, _) => store.update(cx, |s, cx| s.delete_session(&key, &sid, cx)),
            SbDialog::RenameProject(id) if !name.is_empty() => {
                if let Err(e) = store.update(cx, |s, cx| s.rename_project(&id, &name, cx)) {
                    toast_err(e, cx);
                }
            }
            SbDialog::RenameSession(key, sid) if !name.is_empty() => {
                store.update(cx, |s, cx| s.rename_session(&key, &sid, &name, cx))
            }
            _ => {}
        }
        cx.notify();
    }
}

fn toast_err(e: String, cx: &mut App) {
    Toasts::show(ToastInput { title: e.into(), description: None, tone: ToastTone::Danger, timeout_ms: None, action: None }, cx);
}

struct Ctx<'a> {
    t: &'a Theme,
    i: &'a I18n,
    me: WeakEntity<Sidebar>,
    open_menu: Option<String>,
    hovered_row: Option<String>,
    sel: (Option<String>, Option<String>),
    query: String,
    ind: std::collections::HashMap<String, crate::core::attention::Indicator>,
    pinned: HashSet<String>,
    order: std::collections::HashMap<String, Vec<String>>,
    orch: OrchView,
    /// Nama project per id, untuk tooltip sesi.
    project_names: std::collections::HashMap<String, String>,
    /// Logo model per sesi; terisi hanya bila pengaturan `sessionDotModelLogo` aktif.
    logos: std::collections::HashMap<String, Arc<gpui::Image>>,
}

/// Potret data orkestrator untuk satu render sidebar (ADR-086).
#[derive(Default)]
struct OrchView {
    /// Sesi anak (tidak tampil rata; dirender di bawah induknya).
    child_ids: HashSet<String>,
    /// Tugas per sesi induk (urut dibuat).
    children: std::collections::HashMap<String, Vec<crate::core::orchestrator::DelegatedTask>>,
    /// Sesi utama project orkestrator.
    main: HashSet<String>,
    /// Sesi wadah Arena (ADR-090): ikon trofi menggantikan titik status.
    arena: HashSet<String>,
    nest: std::collections::HashMap<String, bool>,
}

/// Apakah daftar anak sesi induk terbuka: pilihan pengguna, atau bawaan terbuka bila ada tugas aktif.
fn nest_open(choice: Option<bool>, tasks: &[crate::core::orchestrator::DelegatedTask]) -> bool {
    choice.unwrap_or_else(|| tasks.iter().any(|t| t.status.is_active()))
}

/// Urutan tampil: yang disematkan di atas, lalu menurut urutan kustom (`order`). Item yang belum ada di `order`
/// (mis. sesi baru) tampil lebih dulu dengan urutan relatif aslinya. Sort stabil.
fn arrange<T>(items: &mut [T], id: impl Fn(&T) -> String, order: &[String], is_pinned: impl Fn(&T) -> bool) {
    items.sort_by_key(|x| {
        let i = id(x);
        (!is_pinned(x), order.iter().position(|o| *o == i).map_or(0, |p| p + 1))
    });
}

/// Pindahkan `dragged` ke posisi `target` (turun → setelah target, naik → sebelum target).
fn move_to(ids: &mut Vec<String>, dragged: &str, target: &str) {
    let (Some(from), Some(to)) = (ids.iter().position(|x| x == dragged), ids.iter().position(|x| x == target)) else { return };
    if from != to {
        let x = ids.remove(from);
        ids.insert(to, x);
    }
}

/// Nilai yang diseret di sidebar: kelompok (`projects`, id project, atau `CHAT_KEY`) + id item. Juga jadi pratinjau seret.
#[derive(Clone)]
struct DragSb {
    group: String,
    id: String,
    label: SharedString,
}

impl Render for DragSb {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        div()
            .max_w(t.rem(20.))
            .truncate()
            .px(t.space(2))
            .py(t.space(1))
            .rounded(t.rem(rem::RADIUS_MD))
            .bg(t.colors.raised)
            .text_color(t.colors.fg)
            .text_size(t.rem(crate::theme::LABEL.size))
            .border_1()
            .border_color(t.colors.border)
            .shadow(t.shadow_2())
            .child(self.label.clone())
    }
}

/// Penanda lokasi jatuh: garis fokus lurus (tanpa radius sudut atas) di atas baris, hanya untuk seretan dari kelompok yang sama.
fn drop_marker(group: String) -> impl Fn(gpui::StyleRefinement, &DragSb, &mut Window, &mut App) -> gpui::StyleRefinement + 'static {
    move |s, d, _, cx| {
        if d.group == group {
            s.rounded_t_none().border_t_2().border_color(cx.global::<Theme>().colors.focus)
        } else {
            s
        }
    }
}

#[cfg(test)]
mod pin_tests {
    use super::{arrange, move_to};

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn pinned_naik_dan_urutan_relatif_tetap() {
        let mut v = vec!["a", "b", "c", "d", "e"];
        arrange(&mut v, |x| x.to_string(), &[], |x| *x == "d" || *x == "b");
        assert_eq!(v, ["b", "d", "a", "c", "e"]);
    }

    #[test]
    fn urutan_kustom_dan_item_baru_di_atas() {
        let mut v = vec!["n", "a", "b", "c"];
        arrange(&mut v, |x| x.to_string(), &ids(&["c", "a", "b"]), |_| false);
        assert_eq!(v, ["n", "c", "a", "b"]);
    }

    #[test]
    fn pin_menang_atas_urutan_kustom() {
        let mut v = vec!["a", "b", "c"];
        arrange(&mut v, |x| x.to_string(), &ids(&["c", "b", "a"]), |x| *x == "a");
        assert_eq!(v, ["a", "c", "b"]);
    }

    #[test]
    fn pindah_turun_dan_naik() {
        let mut v = ids(&["a", "b", "c", "d"]);
        move_to(&mut v, "a", "c");
        assert_eq!(v, ids(&["b", "c", "a", "d"]));
        move_to(&mut v, "d", "b");
        assert_eq!(v, ids(&["d", "b", "c", "a"]));
        move_to(&mut v, "x", "b");
        assert_eq!(v, ids(&["d", "b", "c", "a"]));
    }

    #[test]
    fn hover_sheen_adaptif_untuk_teks_terang_dan_gelap() {
        let putih = crate::core::appearance::parse_color("#ffffff").unwrap();
        let gelap = crate::core::appearance::parse_color("#141414").unwrap();
        let h_putih = super::custom_row_hover_overlay(putih, false);
        let a_putih = super::custom_row_hover_overlay(putih, true);
        let h_gelap = super::custom_row_hover_overlay(gelap, false);
        let a_gelap = super::custom_row_hover_overlay(gelap, true);
        assert!(h_putih.l >= 0.99 && (h_putih.a - 0.12).abs() < 1e-3);
        assert!(a_putih.l >= 0.99 && (a_putih.a - 0.16).abs() < 1e-3);
        assert!(h_gelap.l < 0.2 && (h_gelap.a - 0.08).abs() < 1e-3);
        assert!(a_gelap.l < 0.2 && (a_gelap.a - 0.11).abs() < 1e-3);
    }
}

/// Lapisan latar baris project: gambar (posisi/zoom) > gradien, lalu overlay. Port rowStyle + CSS overlay (Sidebar.tsx).
/// Gradien dirasterisasi penuh (semua titik, sudut, radial) sesuai ukuran baris — lihat `gradient_layer`.
fn project_layers(ap: &crate::core::appearance::AppearanceStore, id: &str, radius: gpui::Pixels) -> Vec<gpui::AnyElement> {
    style_layers(&|k| ap.project_style(id, k), radius)
}

/// Lapisan latar gaya project (gambar/gradien + overlay) dari pembaca nilai gaya — dipakai baris sidebar dan
/// pratinjau dialog Kustomisasi project. `radius` = radius sudut wadah: `overflow_hidden` GPUI hanya memotong
/// persegi, jadi tiap lapisan harus membulatkan sudutnya sendiri.
pub(crate) fn style_layers(get: &dyn Fn(&str) -> Option<String>, radius: gpui::Pixels) -> Vec<gpui::AnyElement> {
    use crate::core::appearance::parse_color;
    use gpui::{linear_color_stop, linear_gradient};
    let mut out = vec![];
    let num = |k: &str, d: f32| get(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
    if let Some(img) = get("image").and_then(|u| crate::core::gradient::image_of(&u)) {
        let z = num("imageZoom", 100.) / 100.;
        let y = num("imageY", 50.) / 100.;
        out.push(image_layer(img, z, y, radius));
    } else if let Some(spec) = get("gradient").and_then(|g| crate::core::gradient::parse_gradient(&g)) {
        let stops: Vec<(f32, [f32; 4])> = spec
            .stops
            .iter()
            .filter_map(|s| parse_color(&s.color).map(|c| (s.pos / 100., gpui::Rgba::from(c))))
            .map(|(p, c)| (p, [c.r, c.g, c.b, c.a]))
            .collect();
        if stops.len() == spec.stops.len() && !stops.is_empty() {
            out.push(gradient_layer(stops, spec.radial, spec.angle, radius));
        }
    }
    if let Some(kind) = get("overlay") {
        let mut c = get("overlayColor").and_then(|v| parse_color(&v)).unwrap_or(gpui::black());
        c.a = num("overlayOpacity", 50.) / 100.;
        let clear = gpui::Hsla { a: 0., ..c };
        let layer = div().absolute().inset_0().rounded(radius);
        let layer = match kind.as_str() {
            "full" => layer.bg(c),
            "gradient" => layer.bg(linear_gradient(90., linear_color_stop(c, 0.), linear_color_stop(clear, 1.))),
            "gradient-rtl" => layer.bg(linear_gradient(270., linear_color_stop(c, 0.), linear_color_stop(clear, 1.))),
            "gradient-ttb" => layer.bg(linear_gradient(180., linear_color_stop(c, 0.), linear_color_stop(clear, 1.))),
            _ => layer.bg(linear_gradient(0., linear_color_stop(c, 0.), linear_color_stop(clear, 1.))),
        };
        out.push(layer.into_any_element());
    }
    out
}

thread_local! {
    static IMG_CACHE: std::cell::RefCell<std::collections::HashMap<u64, std::sync::Arc<gpui::RenderImage>>> = Default::default();
}

/// Lapisan gambar latar: dilukis langsung dengan `paint_image` — area terlihat = batas baris (dengan sudut tumpul),
/// sedangkan gambar (zoom/geser, mode cover) boleh melebihinya. Membulatkan elemen `img` yang diperbesar tidak
/// cukup: sudutnya jatuh di luar baris lalu dipotong persegi oleh `overflow_hidden`.
fn image_layer(img: std::sync::Arc<gpui::Image>, zoom: f32, y: f32, radius: gpui::Pixels) -> gpui::AnyElement {
    gpui::canvas(
        move |_, _, cx| {
            if let Some(i) = IMG_CACHE.with(|c| c.borrow().get(&img.id).cloned()) {
                return Some(i);
            }
            let data = img.to_image_data(cx.svg_renderer()).ok()?;
            IMG_CACHE.with(|c| {
                let mut c = c.borrow_mut();
                if c.len() > 32 {
                    c.clear();
                }
                c.insert(img.id, data.clone());
            });
            Some(data)
        },
        move |b, data, window, _| {
            let Some(data) = data else { return };
            if data.frame_count() == 0 {
                return;
            }
            let zoomed = gpui::Bounds {
                origin: gpui::point(b.origin.x - b.size.width * ((zoom - 1.) / 2.), b.origin.y - b.size.height * ((zoom - 1.) * y)),
                size: gpui::size(b.size.width * zoom, b.size.height * zoom),
            };
            let fitted = gpui::ObjectFit::Cover.get_bounds(zoomed, data.size(0));
            let _ = window.paint_image(b, fitted, gpui::Corners::all(radius), data, 0, false);
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

thread_local! {
    static GRAD_CACHE: std::cell::RefCell<std::collections::HashMap<String, std::sync::Arc<gpui::RenderImage>>> = Default::default();
}

/// Lapisan gradien: dirender ke bitmap seukuran elemen (dibulatkan ke 4 px) lalu digambar sebagai gambar.
fn gradient_layer(stops: Vec<(f32, [f32; 4])>, radial: bool, angle: f32, radius: gpui::Pixels) -> gpui::AnyElement {
    gpui::canvas(
        move |b, window, _| {
            let sf = window.scale_factor();
            let q = |v: f32| (((v * sf) / 4.).ceil() as u32 * 4).clamp(4, 4096);
            let (w, h) = (q(f32::from(b.size.width)), q(f32::from(b.size.height)));
            let key = format!("{stops:?}|{radial}|{angle}|{w}x{h}");
            if let Some(i) = GRAD_CACHE.with(|c| c.borrow().get(&key).cloned()) {
                return Some(i);
            }
            let buf = crate::core::gradient::raster(&stops, radial, angle, w, h);
            let frame = image::Frame::new(image::RgbaImage::from_raw(w, h, buf)?);
            let img = std::sync::Arc::new(gpui::RenderImage::new(smallvec::smallvec![frame]));
            GRAD_CACHE.with(|c| {
                let mut c = c.borrow_mut();
                if c.len() > 128 {
                    c.clear();
                }
                c.insert(key, img.clone());
            });
            Some(img)
        },
        move |b, img, window, _| {
            if let Some(img) = img {
                let _ = window.paint_image(b, b, gpui::Corners::all(radius), img, 0, false);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn custom_row_hover_overlay(fg: gpui::Hsla, active: bool) -> gpui::Hsla {
    if fg.l >= 0.5 {
        fg.opacity(if active { 0.16 } else { 0.12 })
    } else {
        fg.opacity(if active { 0.11 } else { 0.08 })
    }
}

fn row_base(t: &Theme, id: impl Into<SharedString>, active: bool) -> gpui::Stateful<gpui::Div> {
    row_base_styled(t, id, active, false, None)
}

fn row_base_styled(
    t: &Theme,
    id: impl Into<SharedString>,
    active: bool,
    custom_bg: bool,
    custom_fg: Option<gpui::Hsla>,
) -> gpui::Stateful<gpui::Div> {
    let c = &t.colors;
    let (active_bg, hover_bg, fg_hover) = (c.active, c.hover, c.fg);
    let mut d = div()
        .id(gpui::ElementId::Name(id.into()))
        .group("row")
        .flex()
        .items_center()
        .gap(t.space(2))
        .h(t.rem(rem::CONTROL_MD))
        // Padding = tombol aksi (border 1px + pad 12px) agar ikon/teks sejajar dengan "Project baru"/"Otomasi".
        .px(t.space(3) + gpui::px(1.))
        .rounded(t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]))
        .cursor_pointer()
        .text_color(custom_fg.unwrap_or(if active { c.fg } else { c.fg_muted }));
    if !custom_bg {
        d = d
            .when(active, |d| d.bg(active_bg))
            .when(!active, |d| {
                d.hover(move |s| {
                    let s = s.bg(hover_bg);
                    if custom_fg.is_some() { s } else { s.text_color(fg_hover) }
                })
            });
    } else if custom_fg.is_none() && !active {
        d = d.hover(move |s| s.text_color(fg_hover));
    }
    d
}

/// Tombol ⋯ baris. Bila `pinned`, ikon pin menempati kotak yang sama (kolom kanan) dan digantikan ⋯ saat hover/menu terbuka.
/// Saat tidak di-hover, tidak disematkan, dan menu tertutup, kembalikan `None` agar ikon lain (mis. orkestrator) rapat di ujung kanan.
fn menu_trigger(
    cx: &Ctx,
    key: String,
    entries: Vec<MenuEntry>,
    pinned: bool,
    label: String,
    on_surface: Option<gpui::Hsla>,
) -> Option<AnyElement> {
    let open = cx.open_menu.as_deref() == Some(key.as_str());
    let hovered = cx.hovered_row.as_deref() == Some(key.as_str());
    if !pinned && !open && !hovered {
        return None;
    }
    let pin_color = on_surface.map(|c| c.opacity(0.75)).unwrap_or(cx.t.colors.fg_subtle);
    if pinned && !open && !hovered {
        return Some(
            div()
                .flex_none()
                .size(cx.t.rem(rem::CONTROL_SM))
                .flex()
                .items_center()
                .justify_center()
                .text_color(pin_color)
                .child(icon("pin").size(IconSize::Sm).color(pin_color))
                .into_any_element(),
        );
    }
    let me = cx.me.clone();
    let me2 = cx.me.clone();
    let k2 = key.clone();
    Some(
        div()
            .relative()
            .flex_none()
            .child(
                icon_button(SharedString::from(format!("mt-{key}")), "more", label)
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_surface(on_surface)
                    .pressed(open)
                    .on_click(move |_, _, cx| {
                        let k = k2.clone();
                        me.update(cx, |s, cx| {
                            s.open_menu = if s.open_menu.as_deref() == Some(k.as_str()) { None } else { Some(k) };
                            cx.notify();
                        })
                        .ok();
                    }),
            )
            .when(open, |d| {
                d.child(menu_popup(SharedString::from(format!("m-{key}")), cx.t, entries, Anchor::TopRight, move |_, cx| {
                    me2.update(cx, |s, cx| {
                        s.open_menu = None;
                        cx.notify();
                    })
                    .ok();
                }))
            })
            .into_any_element(),
    )
}

/// Titik status sesi (port SessionDot): idle redup, bekerja = indikator grid, butuh aksi = titik berdenyut,
/// selesai belum dilihat = hijau, gagal = bahaya, batas = bahaya dengan cincin.
pub fn session_dot(t: &Theme, i: &I18n, st: crate::core::attention::Indicator, id: &str) -> AnyElement {
    use crate::core::attention::Indicator;
    let label: SharedString = i.t(&format!("sdot.{}", st.key())).into();
    let wrap = div().id(SharedString::from(format!("sdot-{id}"))).flex_none().size(t.rem(rem::ICON_MD)).flex().items_center().justify_center().tooltip(crate::ui::tooltip::text_tooltip(label));
    if st == Indicator::Busy {
        return wrap.child(crate::ui::working(format!("sdotw-{id}")).variant(crate::ui::feedback::WorkingVariant::Grid).size(crate::ui::feedback::WorkingSize::Dot)).into_any_element();
    }
    if st == Indicator::Idle {
        return wrap.child(status_dot(t, StatusKind::Idle, id.to_string())).into_any_element();
    }
    let wrap = if st == Indicator::Limit {
        wrap.border_1().border_dashed().border_color(t.colors.danger).rounded_full()
    } else {
        wrap
    };
    wrap.child(plain_dot(t, st, id)).into_any_element()
}

/// Titik polos tanpa halo (pilihan pemilik): butuh aksi = warna teks berdenyut, selesai = hijau, gagal/batas = bahaya.
fn plain_dot(t: &Theme, st: crate::core::attention::Indicator, id: &str) -> AnyElement {
    use crate::core::attention::Indicator;
    use gpui::{Animation, AnimationExt};
    let col = match st {
        Indicator::Done => t.colors.success,
        Indicator::Failed | Indicator::Limit => t.colors.danger,
        _ => t.colors.fg,
    };
    let d = div().flex_none().size(t.rem(0.375)).rounded_full().bg(col);
    if st != Indicator::Action {
        return d.into_any_element();
    }
    d.with_animation(SharedString::from(format!("sdotp-{id}")), Animation::new(std::time::Duration::from_millis(1600)).repeat(), |d, k| {
        d.opacity(0.35 + 0.65 * (1. - ((k * 2.) - 1.).abs()))
    })
    .into_any_element()
}

/// Mode logo model (pengaturan `sessionDotModelLogo`): logo model sesi menggantikan titik; status selain idle
/// tampil sebagai titik polos kecil di pojok, bekerja = logo berdenyut.
fn session_logo(t: &Theme, i: &I18n, st: crate::core::attention::Indicator, id: &str, logo: Arc<gpui::Image>) -> AnyElement {
    use crate::core::attention::Indicator;
    use gpui::{Animation, AnimationExt};
    let label: SharedString = i.t(&format!("sdot.{}", st.key())).into();
    let img = div().size_full().child(gpui::img(logo).size_full());
    let img = if st == Indicator::Busy {
        img.with_animation(SharedString::from(format!("sdotl-{id}")), Animation::new(std::time::Duration::from_millis(1200)).repeat(), |d, k| {
            d.opacity(1. - 0.75 * (1. - ((k * 2.) - 1.).abs()))
        })
        .into_any_element()
    } else {
        img.into_any_element()
    };
    div()
        .id(SharedString::from(format!("sdot-{id}")))
        .relative()
        .flex_none()
        .size(t.rem(rem::ICON_MD))
        .tooltip(crate::ui::tooltip::text_tooltip(label))
        .child(img)
        .when(!matches!(st, Indicator::Idle | Indicator::Busy), |d| {
            d.child(div().absolute().right(-t.rem(0.125)).bottom(-t.rem(0.125)).child(plain_dot(t, st, id)))
        })
        .into_any_element()
}

/// Tooltip rincian sesi saat baris di-hover: judul, lalu ikon + nilai untuk project (bila ada), mesin, branch, model.
/// Branch: repo yang memuat folder sesi; bila folder itu bukan repo (monorepo/multi-repo), branch tiap sub-repo.
/// Branch & model dibaca saat tooltip dibuka agar selalu terkini tanpa membebani render sidebar.
fn session_tooltip(title: String, project: Option<String>, sid: String, dir: String) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView + 'static {
    use crate::ui::tooltip::{info_tooltip, InfoRow};
    const MAX_REPOS: usize = 4;
    info_tooltip(move |cx| {
        let i = cx.global::<I18n>();
        let row = |icon: &str, value: String| InfoRow { icon: icon.to_string().into(), logo: None, value: value.into() };
        let mut rows = vec![];
        if let Some(p) = &project {
            rows.push(row("folder", p.clone()));
        }
        let machine = match std::env::var("COMPUTERNAME").ok().filter(|h| !h.is_empty()) {
            Some(h) => i.tp("sb.tip.thisMachineNamed", &[("name", &h)]),
            None => i.t("sb.tip.thisMachine"),
        };
        rows.push(row("laptop", machine));
        if !dir.is_empty() {
            let path = std::path::Path::new(&dir);
            if let Some(b) = crate::core::worktree::current_branch(path) {
                rows.push(row("git", b));
            } else {
                let subs: Vec<(String, String)> = crate::git::find_repos(path)
                    .into_iter()
                    .filter_map(|r| {
                        let rp = std::path::Path::new(&r);
                        let b = crate::core::worktree::current_branch(rp)?;
                        let name = rp.strip_prefix(path).ok().map(|x| x.to_string_lossy().replace('\\', "/")).filter(|s| !s.is_empty()).unwrap_or(r.clone());
                        Some((name, b))
                    })
                    .collect();
                for (name, b) in subs.iter().take(MAX_REPOS) {
                    rows.push(row("git", format!("{name} · {b}")));
                }
                if subs.len() > MAX_REPOS {
                    rows.push(row("git", i.tp("sb.tip.moreRepos", &[("n", &(subs.len() - MAX_REPOS).to_string())])));
                }
            }
        }
        let (m, variant) = crate::core::chat_store::ChatStore::global(cx).read(cx).effective_model(&sid);
        if let Some(m) = m {
            let mut v = format!("{} · {}", crate::core::model_switch::title_case(&m.provider_id), m.model_id);
            if let Some(var) = variant {
                v.push_str(&format!(" ({var})"));
            }
            rows.push(InfoRow { icon: "brain".into(), logo: Some((m.provider_id.clone(), m.model_id.clone())), value: v.into() });
        }
        (title.clone().into(), rows)
    })
}

fn session_row(cx: &Ctx, key: &str, s: &SessionInfo) -> AnyElement {
    let t = cx.t;
    let active = cx.sel.0.as_deref() == Some(key) && cx.sel.1.as_deref() == Some(s.id.as_str());
    let title = session_title(s).map(str::to_string).unwrap_or_else(|| cx.i.t("sb.untitled"));
    let mk = |f: fn(&mut Sidebar, String, String, String, &mut Window, &mut Context<Sidebar>)| {
        let me = cx.me.clone();
        let (k, id, ti) = (key.to_string(), s.id.clone(), title.clone());
        move |w: &mut Window, cx: &mut App| {
            me.update(cx, |sb, cx| f(sb, k.clone(), id.clone(), ti.clone(), w, cx)).ok();
        }
    };
    let is_pinned = cx.pinned.contains(&format!("s:{}", s.id));
    let entries = vec![
        entry(cx.i.t(if is_pinned { "sb.unpin" } else { "sb.pin" }), mk(|sb, _, id, _, _, cx| sb.toggle_pin(format!("s:{id}"), cx))).icon("pin"),
        entry(cx.i.t("sb.rename"), mk(|sb, k, id, ti, w, cx| sb.open_rename(SbDialog::RenameSession(k, id), ti, w, cx))).icon("edit"),
        entry(cx.i.t("sb.copyId"), {
            let id = s.id.clone();
            move |_, cx: &mut App| cx.write_to_clipboard(ClipboardItem::new_string(id.clone()))
        })
        .icon("copy"),
        MenuEntry::Separator,
        entry(cx.i.t("sb.deleteSession"), mk(|sb, k, id, ti, _, cx| sb.request_delete_session(k, id, ti, cx)))
        .icon("trash")
        .danger(),
    ];
    let me = cx.me.clone();
    let hme = cx.me.clone();
    let (k, id) = (key.to_string(), s.id.clone());
    let skey = format!("s:{key}:{}", s.id);
    let hskey = skey.clone();
    let s_hovered = cx.hovered_row.as_deref() == Some(skey.as_str()) || cx.open_menu.as_deref() == Some(skey.as_str());
    let drag = DragSb { group: key.to_string(), id: s.id.clone(), label: title.clone().into() };
    let (dg, did) = (key.to_string(), s.id.clone());
    let dme = cx.me.clone();
    row_base(t, format!("s-{key}-{}", s.id), active)
        .text_color(t.colors.fg)
        .on_hover(move |h, _, cx| {
            let k = hskey.clone();
            hme.update(cx, |sb, cx| sb.set_hovered_row(&k, *h, cx)).ok();
        })
        .on_drag(drag, |d, _, _, cx| cx.new(|_| d.clone()))
        .drag_over::<DragSb>(drop_marker(key.to_string()))
        .on_drop(move |d: &DragSb, _, cx| {
            if d.group == dg {
                dme.update(cx, |sb, cx| sb.reorder(&dg, &d.id, &did, cx)).ok();
            }
        })
        .on_click(move |_, w, cx| {
            let (k, id) = (k.clone(), id.clone());
            me.update(cx, |sb, cx| {
                // Fokus ke daftar sesi agar Delete menghapus sesi yang baru diklik.
                w.focus(&sb.focus, cx);
                // Hanya bila sesi benar-benar berganti (kalau tidak, penanda tak pernah dipakai dan basi).
                if sb.store.read(cx).selection.session_id.as_deref() != Some(id.as_str()) {
                    KEEP_FOCUS.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                sb.store.update(cx, |st, cx| st.select(Some(k), Some(id), cx));
                sb.app.update(cx, |a, cx| a.push("/", cx));
            })
            .ok();
        })
        .tooltip(session_tooltip(title.clone(), (key != CHAT_KEY).then(|| cx.project_names.get(key).cloned()).flatten(), s.id.clone(), s.directory.clone()))
        .child({
            let st = cx.ind.get(&s.id).copied().unwrap_or(crate::core::attention::Indicator::Idle);
            if cx.orch.arena.contains(&s.id) {
                div()
                    .id(SharedString::from(format!("sarena-{}", s.id)))
                    .flex_none()
                    .size(t.rem(rem::ICON_MD))
                    .flex()
                    .items_center()
                    .justify_center()
                    .tooltip(crate::ui::tooltip::text_tooltip(cx.i.t("arena.sidebarTip").into()))
                    .child(icon("trophy").size(IconSize::Sm).color(t.colors.fg_muted))
                    .into_any_element()
            } else {
            match cx.logos.get(&s.id) {
                Some(l) => session_logo(t, cx.i, st, &s.id, l.clone()),
                None => session_dot(t, cx.i, st, &s.id),
            }
            }
        })
        .child(div().flex_1().min_w_0().truncate().child(title.clone()))
        .when(s_hovered || is_pinned, |d| {
            d.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(t.space(1))
                    .when(s_hovered, |d| {
                        d.children(cx.orch.main.contains(&s.id).then(|| {
                            div()
                                .id(SharedString::from(format!("smain-{}", s.id)))
                                .flex_none()
                                .size(t.rem(rem::CONTROL_SM))
                                .flex()
                                .items_center()
                                .justify_center()
                                .tooltip(crate::ui::tooltip::text_tooltip(cx.i.t("orch.mainSession").into()))
                                .child(icon("bot").size(IconSize::Sm).color(t.colors.fg_subtle))
                        }))
                        .children(cx.orch.children.get(&s.id).map(|tasks| {
                            let open = nest_open(cx.orch.nest.get(&s.id).copied(), tasks);
                            let me = cx.me.clone();
                            let sid = s.id.clone();
                            icon_button(SharedString::from(format!("snest-{}", s.id)), if open { "chevron_down" } else { "chevron_right" }, cx.i.t(if open { "orch.collapseChildren" } else { "orch.expandChildren" }))
                                .variant(ButtonVariant::Ghost)
                                .size(ControlSize::Sm)
                                .on_click(move |_, _, cx| {
                                    cx.stop_propagation();
                                    let sid = sid.clone();
                                    me.update(cx, |sb, cx| {
                                        sb.nest.insert(sid, !open);
                                        cx.notify();
                                    })
                                    .ok();
                                })
                        }))
                    })
                    .children(menu_trigger(cx, skey, entries, is_pinned, cx.i.tp("sb.menuFor", &[("name", &title)]), None)),
            )
        })
        .into_any_element()
}

fn note(t: &Theme, text: String) -> AnyElement {
    div().pl(t.space(5)).pr(t.space(2)).py(t.space(1)).small(t).text_color(t.colors.fg_subtle).child(text).into_any_element()
}

fn sessions_list(cx: &Ctx, key: &str, st: Option<&SessionsState>, engine_ready: bool) -> Vec<AnyElement> {
    let t = cx.t;
    // Engine tidur/memulai: daftar terakhir tetap ditampilkan (bukan "menunggu engine") bila sudah pernah dimuat.
    if !engine_ready && st.is_none_or(|s| s.items.is_empty() && s.status != LoadStatus::Ready) {
        return vec![note(t, cx.i.t("sb.engineWait"))];
    }
    let Some(st) = st else { return vec![note(t, cx.i.t("sb.loading"))] };
    match st.status {
        LoadStatus::Error => return vec![note(t, st.error.clone().unwrap_or_else(|| cx.i.t("sb.loadError")))],
        LoadStatus::Loading | LoadStatus::Idle if st.items.is_empty() => return vec![note(t, cx.i.t("sb.loading"))],
        _ => {}
    }
    let q = cx.query.to_lowercase();
    let mut items: Vec<&SessionInfo> = st
        .items
        .iter()
        .filter(|s| !cx.orch.child_ids.contains(&s.id))
        .filter(|s| q.is_empty() || session_title(s).unwrap_or("").to_lowercase().contains(&q))
        .collect();
    arrange(&mut items, |s| s.id.clone(), cx.order.get(key).map(Vec::as_slice).unwrap_or(&[]), |s| cx.pinned.contains(&format!("s:{}", s.id)));
    if items.is_empty() {
        return vec![note(t, cx.i.t(if q.is_empty() { "sb.noSessions" } else { "sb.noMatch" }))];
    }
    let mut out = vec![];
    for s in items {
        out.push(session_row(cx, key, s));
        if let Some(tasks) = cx.orch.children.get(&s.id)
            && nest_open(cx.orch.nest.get(&s.id).copied(), tasks)
        {
            let rows: Vec<AnyElement> = tasks.iter().map(|tk| child_row(cx, key, tk)).collect();
            out.push(div().flex().flex_col().gap(t.space(1)).children(rows).into_any_element());
        }
    }
    out
}

/// Titik status tugas anak (running/waiting/done/failed/cancelled).
pub(crate) fn task_dot(t: &Theme, i: &I18n, st: crate::core::orchestrator::TaskStatus, id: &str) -> AnyElement {
    use crate::core::orchestrator::TaskStatus as S;
    let label: SharedString = i.t(&format!("orch.status.{}", st.as_str())).into();
    let wrap = div().id(SharedString::from(format!("tdot-{id}"))).flex_none().size(t.rem(rem::ICON_MD)).flex().items_center().justify_center().tooltip(crate::ui::tooltip::text_tooltip(label));
    if matches!(st, S::Running | S::Pending) {
        return wrap.child(crate::ui::working(format!("tdotw-{id}")).variant(crate::ui::feedback::WorkingVariant::Grid).size(crate::ui::feedback::WorkingSize::Dot)).into_any_element();
    }
    let kind = match st {
        S::Waiting => StatusKind::Attention,
        S::Done => StatusKind::Success,
        S::Failed => StatusKind::Danger,
        _ => StatusKind::Idle,
    };
    wrap.child(status_dot(t, kind, id.to_string())).into_any_element()
}

/// Baris sesi anak di bawah sesi induknya: titik status tugas · peran · judul.
fn child_row(cx: &Ctx, key: &str, tk: &crate::core::orchestrator::DelegatedTask) -> AnyElement {
    let t = cx.t;
    let sid = tk.child_session_id.clone();
    let active = cx.sel.1.as_deref() == Some(sid.as_str());
    let me = cx.me.clone();
    let (k, id) = (key.to_string(), sid.clone());
    row_base(t, format!("c-{key}-{sid}"), active)
        .h(t.rem(rem::CONTROL_SM))
        // Indikator tepat di bawah ikon induk, judul sejajar teks induk (padding sama dengan baris induk).
        .text_color(t.colors.fg)
        .on_click(move |_, _, cx| {
            let (k, id) = (k.clone(), id.clone());
            me.update(cx, |sb, cx| {
                sb.store.update(cx, |st, cx| st.select(Some(k), Some(id), cx));
                sb.app.update(cx, |a, cx| a.push("/", cx));
            })
            .ok();
        })
        .child(task_dot(t, cx.i, tk.status, &tk.id))
        .child(div().flex_none().small(t).font_weight(gpui::FontWeight::MEDIUM).child(tk.display_role().to_string()))
        .child(div().flex_1().min_w_0().truncate().small(t).text_color(t.colors.fg_muted).child(tk.title.clone()))
        .into_any_element()
}

fn section_head(t: &Theme, (label, n): (String, usize), extra: Vec<AnyElement>) -> AnyElement {
    // Aksi judul bagian (tambah, buka/tutup semua) hanya tampil saat judul di-hover.
    let extra = extra.into_iter().map(|a| div().opacity(0.).group_hover("sb-section-head", |s| s.opacity(1.)).child(a).into_any_element()).collect();
    div()
        .group("sb-section-head")
        .pr(t.space(2))
        .mt(t.space(2))
        .mb(t.space(1))
        .child(section_header(t, label, Some(n), extra))
        .into_any_element()
}

impl Sidebar {
    pub(super) fn set_capture_state(&mut self, tab: &'static str, show_search: bool, cx: &mut Context<Self>) {
        self.tab = tab.into();
        self.show_search = show_search;
        cx.notify();
    }
}

/// Sesi baru dipilih dari klik sidebar: panel chat tidak merebut fokus ke composer (agar Delete bekerja).
pub static KEEP_FOCUS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Sidebar {
    /// Hapus sesi — jalur yang sama dengan menu "Hapus sesi": dialog konfirmasi bila `confirmDelete` aktif.
    fn request_delete_session(&mut self, key: String, id: String, title: String, cx: &mut Context<Self>) {
        if crate::core::settings::SettingsStore::global(cx).read(cx).bool("confirmDelete") {
            self.dialog = Some(SbDialog::DeleteSession(key, id, title));
            cx.notify();
        } else {
            self.store.update(cx, |s, cx| s.delete_session(&key, &id, cx));
        }
    }

    /// Tombol Delete di daftar sesi: hapus sesi yang sedang terpilih. `false` bila tidak ada sesi terpilih.
    fn delete_selected_session(&mut self, cx: &mut Context<Self>) -> bool {
        let found = {
            let st = self.store.read(cx);
            let (Some(key), Some(id)) = (st.selection.key.clone(), st.selection.session_id.clone()) else { return false };
            st.sessions.get(&key).and_then(|g| g.items.iter().find(|x| x.id == id)).map(|s| (key, id, session_title(s).map(str::to_string)))
        };
        let Some((key, id, title)) = found else { return false };
        let title = title.unwrap_or_else(|| cx.global::<I18n>().t("sb.untitled"));
        self.request_delete_session(key, id, title, cx);
        true
    }
}

impl Render for Sidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.dialog.is_some() != self.dialog_modal.is_some() {
            self.dialog_modal = self.dialog.is_some().then(crate::ui::ModalGuard::new);
        }
        let t = cx.global::<Theme>().clone();
        let c = t.colors.clone();
        let me = Self::weak(cx);
        // Sesi dan folder yang diarsipkan (Pengaturan → Sesi dan folder) tidak tampil di sidebar.
        let archive = crate::core::archive::ArchiveStore::global(cx).map(|a| a.read(cx).data.clone()).unwrap_or_default();
        let store = self.store.read(cx);
        let mut projects = store.projects.clone();
        projects.retain(|p| !archive.projects.contains(&p.id));
        let mut sessions = store.sessions.clone();
        if !archive.sessions.is_empty() {
            for g in sessions.values_mut() {
                g.items.retain(|s| !archive.sessions.contains(&s.id));
            }
        }
        let engine_ready = store.engine_ready;
        let sel = (store.selection.key.clone(), store.selection.session_id.clone());
        let est = self.engine.read(cx).state.clone();
        let query = if self.show_search { self.search.read(cx).text().to_string() } else { String::new() };
        let ind = sessions
            .values()
            .flat_map(|g| g.items.iter())
            .map(|s| (s.id.clone(), super::notification_driver::Attention::indicator_of(&s.id, cx)))
            .collect();
        let mut logos = std::collections::HashMap::new();
        if crate::core::settings::SettingsStore::global(cx).read(cx).bool("sessionDotModelLogo") {
            let chat_e = crate::core::chat_store::ChatStore::global(cx);
            let chat = chat_e.read(cx);
            let prefs = crate::core::model_prefs::ModelPrefsStore::global(cx).map(|p| p.read(cx));
            let mut unknown = Vec::new();
            for s in sessions.values().flat_map(|g| g.items.iter()) {
                let Some(m) = chat.logo_model(&s.id) else {
                    unknown.push((s.id.clone(), s.directory.clone()));
                    continue;
                };
                let custom = prefs.and_then(|p| p.override_for(Some(&m.provider_id), Some(&m.model_id))).and_then(|u| crate::core::gradient::image_of(&u));
                if let Some(img) = custom.or_else(|| crate::core::model_logo::auto_logo(Some(&m.provider_id), Some(&m.model_id), None, t.colors.fg)) {
                    logos.insert(s.id.clone(), img);
                }
            }
            if !unknown.is_empty() {
                cx.defer(move |cx| chat_e.update(cx, |c, cx| c.probe_models(unknown, cx)));
            }
        }
        let i = cx.global::<I18n>();
        let mut orch = OrchView { nest: self.nest.clone(), ..Default::default() };
        let mut orch_projects: HashSet<String> = HashSet::new();
        if let Some(o) = crate::core::orchestrator::OrchestratorStore::try_global(cx) {
            let o = o.read(cx);
            for (key, g) in &sessions {
                if o.is_orchestrator(key) {
                    orch_projects.insert(key.clone());
                }
                for tk in o.tasks_of_project(key) {
                    orch.child_ids.insert(tk.child_session_id.clone());
                    orch.children.entry(tk.parent_session_id.clone()).or_default().push(tk);
                }
                for s in &g.items {
                    if o.is_main_session(key, &s.id) {
                        orch.main.insert(s.id.clone());
                    }
                }
            }
            for p in &projects {
                if o.is_orchestrator(&p.id) {
                    orch_projects.insert(p.id.clone());
                }
            }
        }
        if let Some(a) = crate::core::arena::ArenaStore::try_global(cx) {
            orch.arena = a.read(cx).arenas().iter().map(|x| x.session_id.clone()).collect();
        }
        let ctx = Ctx { t: &t, i: &i, me: me.clone(), open_menu: self.open_menu.clone(), hovered_row: self.hovered_row.clone(), sel, query, ind, pinned: self.pinned.clone(), order: self.order.clone(), orch, project_names: projects.iter().map(|p| (p.id.clone(), p.name.clone())).collect(), logos };
        let mut projects = projects;
        arrange(&mut projects, |p| p.id.clone(), self.order.get("projects").map(Vec::as_slice).unwrap_or(&[]), |p| self.pinned.contains(&format!("p:{}", p.id)));

        // ---- kepala ----
        let head = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(3))
            // Setinggi kepala panel lain agar garis pemisah antarpanel sejajar.
            .flex_none()
            .h(t.rem(rem::PANEL_HEADER_HEIGHT))
            .child(
                div()
                    .flex_none()
                    .size(t.rem(rem::CONTROL_SM))
                    .rounded(t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]))
                    .bg(c.accent)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon("app_logo").size(IconSize::Sm).color(c.on_accent)),
            )
            .child(div().typo(&t, H4).child("Zandor"))
            // Lencana hanya di build dev (pembeda dari Zandor terpasang); build rilis tanpa lencana.
            .when(cfg!(debug_assertions), |d| d.child(badge("Dev").tone(BadgeTone::Neutral)))
            // Titlebar menyatu dengan panel: ruang kosong kepala sidebar = area seret jendela.
            .child(div().flex_1().self_stretch().window_control_area(gpui::WindowControlArea::Drag))
            .child(
                // Tombol cari membuka Command Palette (Ctrl+K), bukan lagi kolom cari sesi.
                icon_button("sb-search", "search", format!("{} (Ctrl+K)", i.t("palette.placeholder"))).muted(true)
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click({
                        let cb = self.on_command.clone();
                        move |_, w, cx| {
                            if let Some(f) = cb.clone() {
                                f("app.palette", w, cx);
                            }
                        }
                    }),
            )
            .child(div().flex_none().w(crate::ui::header_reserve("sidebar", cx)));

        let search = self.show_search.then(|| {
            div().px(t.space(3)).pb(t.space(2)).child(
                search_box(self.search.clone())
                    .compact(true)
                    .radius_rem(rem::inner_radius_rem(rem::RADIUS_LG, rem::SPACE[1]))
                    .bg(if t.distinct_chrome { c.bg } else { c.surface }),
            )
        });

        // Opsi Pengaturan: tiap tab (Projects, Chat, Berkas) bisa dimunculkan/disembunyikan sendiri-sendiri.
        let list = sidebar_tab_list(cx);
        let tab = effective_tab(self.tab.as_ref(), &list);
        let (show_projects, show_chats) = (matches!(tab, "sessions" | "projects"), matches!(tab, "sessions" | "chats"));
        let tab_items: Vec<TabItem> = list
            .iter()
            .map(|v| match *v {
                "projects" => TabItem { value: "projects".into(), label: i.t("sb.section.projects").into(), icon: Some("folder"), disabled: false },
                "files" => TabItem { value: "files".into(), label: i.t("sb.tab.files").into(), icon: Some("file"), disabled: false },
                v => TabItem { value: v.into(), label: i.t("sb.tab.sessions").into(), icon: Some("chat"), disabled: false },
            })
            .collect();
        let tab_bar = (tab_items.len() > 1).then(|| div().mx(t.space(3)).mt(t.space(2)).child(
            tabs("sb-tabs", tab_items, SharedString::from(tab))
            .stretch(true)
            .on_change({
                let me = me.clone();
                move |v, _, cx| {
                    me.update(cx, |s, cx| {
                        s.tab = v;
                        cx.notify();
                    })
                    .ok();
                }
            }),
        ));

        // ---- aksi ----
        let act_r = t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]);
        let actions = div()
            .flex()
            .flex_col()
            .gap(t.space(1))
            .mx(t.space(3))
            .mt(t.space(2))
            // Tab Projects (mode pisah): aksi utama = Project baru, bukan Chat baru.
            .when(tab == "projects", |d| d.child(
                button("sb-newproject")
                    .full_width(true)
                    .align_start(true)
                    .variant(ButtonVariant::Outline)
                    .soft(true)
                    .leading_icon("folder_plus")
                    .radius(act_r)
                    .row_align(true)
                    .child(div().flex_1().truncate().child(i.t("sb.newProject")))
                    .on_click(cx.listener(|s, _, _, cx| {
                        if s.store.read(cx).remotes.is_empty() {
                            s.pick_folder(cx);
                        } else {
                            s.rename.update(cx, |r, cx| r.set_text("", cx));
                            s.dialog = Some(SbDialog::AddWithEngine("local".into()));
                            cx.notify();
                        }
                    })),
            ))
            .when(tab != "projects", |d| d.child(
                button("sb-newchat")
                    .full_width(true)
                    .align_start(true)
                    // Aksi utama sidebar: berlatar (raised + border lembut), tidak polos seperti Ghost.
                    .variant(ButtonVariant::Outline)
                    .soft(true)
                    .leading_icon("plus")
                    .radius(act_r)
                    .row_align(true)
                    .child(div().flex_1().truncate().child(i.t("sb.newChat")))
                    .child(kbd("Ctrl+N"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.store.update(cx, |st, cx| st.select(Some(CHAT_KEY.into()), None, cx));
                        s.app.update(cx, |a, cx| a.push("/", cx));
                    })),
            ))
            .child(
                button("sb-auto")
                    .full_width(true)
                    .align_start(true)
                    .variant(ButtonVariant::Ghost)
                    .leading_icon("clock")
                    .radius(act_r)
                    .row_align(true)
                    .label(i.t("auto.manage"))
                    .on_click(cx.listener(|s, _, _, cx| s.app.update(cx, |a, cx| a.push("/automation", cx)))),
            );

        // ---- daftar ----
        let mut list = div().id("sb-list").flex().flex_col().flex_1().min_h_0().overflow_y_scroll();
        if tab != "files" {
            list = list.px(t.space(3)).pb(t.space(3));
        }
        if tab == "files" {
            list = list.child(self.files.clone());
        } else {
            // Isi dibungkus satu wadah flex_none agar baris tidak menyusut (flex-shrink) saat konten
            // melebihi tinggi daftar — penyebab posisi elemen bergeser saat expand/collapse proyek.
            let mut inner = div().flex().flex_col().flex_none().w_full();
            if show_projects {
                let all_collapsed = !projects.is_empty() && projects.iter().all(|p| self.collapsed.contains(&p.id));
                inner = inner.child(section_head(
                    &t,
                    (i.t("sb.section.projects"), projects.len()),
                    vec![
                        icon_button("sb-add", "plus", i.t("sb.addProject"))
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .on_click(cx.listener(|s, _, _, cx| {
                                if s.store.read(cx).remotes.is_empty() {
                                    s.pick_folder(cx);
                                } else {
                                    s.rename.update(cx, |r, cx| r.set_text("", cx));
                                    s.dialog = Some(SbDialog::AddWithEngine("local".into()));
                                    cx.notify();
                                }
                            }))
                            .into_any_element(),
                        icon_button(
                            "sb-collapse",
                            if all_collapsed { "expand_all" } else { "collapse_all" },
                            i.t(if all_collapsed { "sb.restoreProjects" } else { "sb.collapseProjects" }),
                        )
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            let ids: Vec<String> = s.store.read(cx).projects.iter().map(|p| p.id.clone()).collect();
                            if all_collapsed { s.collapsed.clear() } else { s.collapsed.extend(ids) }
                            s.save_collapsed();
                            cx.notify();
                        }))
                        .into_any_element(),
                    ],
                ));
                if projects.is_empty() {
                    inner = inner.child(note(&t, i.t("sb.noProjects")));
                }
                let mut first_project = true;
                for p in &projects {
                    let open = !self.collapsed.contains(&p.id);
                    let active = ctx.sel.0.as_deref() == Some(p.id.as_str());
                    let pid = p.id.clone();
                    let mkp = |f: fn(&mut Sidebar, String, String, &mut Window, &mut Context<Sidebar>)| {
                        let me = me.clone();
                        let (id, name) = (p.id.clone(), p.name.clone());
                        move |w: &mut Window, cx: &mut App| {
                            me.update(cx, |sb, cx| f(sb, id.clone(), name.clone(), w, cx)).ok();
                        }
                    };
                    let p_pinned = self.pinned.contains(&format!("p:{}", p.id));
                    let p_orch = orch_projects.contains(&p.id);
                    let mut entries = vec![
                        entry(i.t("sb.newSession"), mkp(|sb, id, _, _, cx| sb.new_session(id, cx))).icon("plus"),
                        entry(i.t(if p_pinned { "sb.unpin" } else { "sb.pin" }), mkp(|sb, id, _, _, cx| sb.toggle_pin(format!("p:{id}"), cx))).icon("pin"),
                        entry(i.t("sb.rename"), mkp(|sb, id, n, w, cx| sb.open_rename(SbDialog::RenameProject(id), n, w, cx))).icon("edit"),
                        entry(i.t("sb.customize"), mkp(|sb, id, n, _, cx| {
                            let d = cx.new(|cx| super::project_style_dialog::ProjectStyleDialog::new(id, n, cx));
                            cx.subscribe(&d, |sb, _, _: &super::project_style_dialog::StyleClosed, cx| {
                                sb.pstyle = None;
                                cx.notify();
                                super::browser::refresh(cx);
                            })
                            .detach();
                            sb.pstyle = Some(d);
                            cx.notify();
                            super::browser::refresh(cx);
                        }))
                        .icon("image"),
                        entry(i.t("arena.menu"), mkp(|sb, id, n, _, cx| sb.open_arena(id, n, cx))).icon("trophy"),
                        entry(i.t("orch.menu"), mkp(|sb, id, n, _, cx| sb.open_orchestrator(id, n, cx))).icon("bot"),
                        entry(i.t("sb.refresh"), mkp(|sb, id, _, _, cx| sb.store.update(cx, |s, cx| s.refresh(&id, cx)))).icon("refresh"),
                        MenuEntry::Separator,
                        entry(i.t("sb.removeProject"), mkp(|sb, id, n, _, cx| {
                            sb.dialog = Some(SbDialog::RemoveProject(id, n));
                            cx.notify();
                        }))
                        .icon("trash")
                        .danger(),
                    ];
                    if p_orch {
                        entries.insert(1, entry(i.t("orch.newPlain"), mkp(|sb, id, _, _, cx| sb.new_plain_session(id, cx))).icon("chat"));
                    }
                    let pid2 = pid.clone();
                    let (logo, logo_img, pborder, pbg, pfg, layers) = {
                        let ap = crate::core::appearance::AppearanceStore::global(cx).read(cx);
                        let col = |k: &str| ap.project_style(&p.id, k).and_then(|v| crate::core::appearance::parse_color(&v));
                        let logo_img = ap.project_style(&p.id, "logoImage").and_then(|u| crate::core::gradient::image_of(&u));
                        (ap.project_style(&p.id, "logo"), logo_img, col("border"), col("background"), col("fg"), project_layers(&ap, &p.id, t.rem(rem::RADIUS_MD)))
                    };
                    let drag = DragSb { group: "projects".into(), id: p.id.clone(), label: p.name.clone().into() };
                    let (dme, did) = (me.clone(), p.id.clone());
                    let row_active = active && ctx.sel.1.is_none();
                    let has_custom_bg = pbg.is_some() || !layers.is_empty();
                    let sheen = has_custom_bg.then(|| {
                        let eff_fg = pfg.unwrap_or(t.colors.fg);
                        let hover_sheen = custom_row_hover_overlay(eff_fg, false);
                        let active_sheen = custom_row_hover_overlay(eff_fg, true);
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(t.rem(rem::RADIUS_MD))
                            .when(row_active, |d| d.bg(active_sheen))
                            .when(!row_active, |d| d.group_hover("row", move |s| s.bg(hover_sheen)))
                    });
                    let pkey = format!("p:{}", p.id);
                    let hpkey = pkey.clone();
                    let p_hovered = self.hovered_row.as_deref() == Some(pkey.as_str()) || self.open_menu.as_deref() == Some(pkey.as_str());
                    let row = row_base_styled(&t, format!("p-{}", p.id), row_active, has_custom_bg, pfg)
                        .on_hover(cx.listener(move |s, h, _, cx| s.set_hovered_row(&hpkey, *h, cx)))
                        .on_drag(drag, |d, _, _, cx| cx.new(|_| d.clone()))
                        .drag_over::<DragSb>(drop_marker("projects".into()))
                        .on_drop(move |d: &DragSb, _, cx| {
                            if d.group == "projects" {
                                dme.update(cx, |sb, cx| sb.reorder("projects", &d.id, &did, cx)).ok();
                            }
                        })
                        .when(has_custom_bg, |d| d.relative().overflow_hidden())
                        .when_some(pbg, |d, c| d.bg(c))
                        .children(layers)
                        .children(sheen)
                        .when_some(pborder, |d, c| d.border_1().border_color(c).px(t.space(3)))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if !s.collapsed.remove(&pid) {
                                s.collapsed.insert(pid.clone());
                            }
                            s.save_collapsed();
                            cx.notify();
                        }))
                        .child(match (logo_img, logo) {
                            (Some(img), _) => gpui::img(img).flex_none().size(t.rem(rem::ICON_MD)).rounded(t.rem(rem::RADIUS_SM)).object_fit(gpui::ObjectFit::Cover).into_any_element(),
                            (None, Some(l)) => div().flex_none().w(t.rem(rem::ICON_MD)).flex().justify_center().child(l).into_any_element(),
                            (None, None) => div().flex_none().w(t.rem(rem::ICON_MD)).flex().justify_center().child(super::project_style_dialog::tinted(icon(if open { "folder_open" } else { "folder" }).size(IconSize::Md), pfg)).into_any_element(),
                        })
                        .child(div().flex_1().min_w_0().truncate().child(p.name.clone()))
                        .when(p_hovered || p_pinned, |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .gap(t.space(1))
                                    .when(p_hovered, |d| {
                                        d.children(p_orch.then(|| {
                                            div()
                                                .id(SharedString::from(format!("porch-{}", p.id)))
                                                .flex_none()
                                                .size(t.rem(rem::CONTROL_SM))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .tooltip(crate::ui::tooltip::text_tooltip(i.t("orch.badge").into()))
                                                .child(icon("bot").size(IconSize::Sm).color(pfg.unwrap_or(t.colors.fg_subtle)))
                                        }))
                                        .children(p.engine.as_ref().map(|eid| {
                                            use crate::core::projects::RemoteStatus;
                                            let st = ProjectStore::global(cx).read(cx);
                                            let name = st.remote_by_id(eid).map(|r| r.name.clone()).unwrap_or_else(|| eid.clone());
                                            let (status, color) = match st.remote_status.get(eid) {
                                                Some(RemoteStatus::Ready(v)) => (i.tp("remote.ready", &[("version", if v.is_empty() { "?" } else { v })]), t.colors.success),
                                                Some(RemoteStatus::Error(e)) => (format!("{}: {e}", i.t("remote.failed")), t.colors.danger),
                                                _ => (i.t("remote.checking"), t.colors.fg_subtle),
                                            };
                                            let tip = format!("{} · {status}", i.tp("remote.badge", &[("name", &name)]));
                                            div()
                                                .id(SharedString::from(format!("prm-{}", p.id)))
                                                .flex_none()
                                                .size(t.rem(rem::CONTROL_SM))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_color(color)
                                                .tooltip(crate::ui::tooltip::text_tooltip(tip.into()))
                                                .child(icon("globe").size(IconSize::Sm))
                                        }))
                                        .child(
                                            icon_button(SharedString::from(format!("pn-{}", p.id)), "plus", i.tp("sb.newSessionIn", &[("name", &p.name)]))
                                                .variant(ButtonVariant::Ghost)
                                                .size(ControlSize::Sm)
                                                .on_surface(pfg)
                                                .on_click(cx.listener(move |s, _, _, cx| s.new_session(pid2.clone(), cx))),
                                        )
                                    })
                                    .children(menu_trigger(&ctx, pkey, entries, p_pinned, i.tp("sb.menuFor", &[("name", &p.name)]), pfg)),
                            )
                        });
                    inner = inner.child(row.mt(t.space(if first_project { 0 } else { 1 })));
                    first_project = false;
                    if open {
                        let items = sessions_list(&ctx, &p.id, sessions.get(&p.id), engine_ready);
                        if !items.is_empty() {
                            inner = inner.child(div().flex().flex_col().mt(t.space(1)).gap(t.space(1)).children(items));
                        }
                    }
                }
            }
            if show_chats {
                inner = inner.child(section_head(
                    &t,
                    (i.t("sb.section.chats"), sessions.get(CHAT_KEY).map(|g| g.items.len()).unwrap_or(0)),
                    vec![icon_button("sb-chat-new", "plus", i.t("sb.newChat"))
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(cx.listener(|s, _, _, cx| s.new_session(CHAT_KEY.into(), cx)))
                        .into_any_element()],
                ));
                inner = inner.child(div().flex().flex_col().gap(t.space(1)).children(sessions_list(&ctx, CHAT_KEY, sessions.get(CHAT_KEY), engine_ready)));
            }
            list = list.child(inner);
        }

        // ---- kaki ----
        let est_kind = match est.status.as_str() {
            "ready" => StatusKind::Success,
            "error" | "stopped" => StatusKind::Danger,
            "sleeping" => StatusKind::Idle,
            _ => StatusKind::Warning,
        };
        let failed = matches!(est.status.as_str(), "error" | "stopped");
        let name = crate::core::profile::Profile::global(cx).read(cx).display_name();
        let menu_open = self.open_menu.as_deref() == Some("user");
        let nav = |route: &'static str| {
            let me = me.clone();
            move |_: &mut Window, cx: &mut App| {
                me.update(cx, |s, cx| s.app.update(cx, |a, cx| a.push(route, cx))).ok();
            }
        };
        let user_entries = vec![
            // v2: dikelompokkan — akun · pengaturan · data/pemakaian.
            entry(i.t("profile.manage"), nav("/settings/profile")).icon("user"),
            MenuEntry::Separator,
            entry(i.t("settings.title"), nav("/settings")).icon("settings"),
            entry(i.t("cmd.appearance"), nav("/appearance")).icon("eye"),
            entry(i.t("pv.manage"), nav("/settings/models")).icon("globe"),
            MenuEntry::Separator,
            entry(i.t("mem.manage"), nav("/memory")).icon("brain"),
            entry(i.t("usage.page.menu"), nav("/usage")).icon("activity"),
        ];
        let foot = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(3))
            .py(t.space(2))
            .border_t_1()
            .border_color(c.border_soft)
            .child(
                div()
                    .relative()
                    .id("sb-user")
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(t.space(2))
                    .child(crate::core::profile::profile_avatar(cx).size(ControlSize::Md))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(div().truncate().font_weight(gpui::FontWeight::MEDIUM).child(name))
                            // Label versi hanya di build dev (`dev.N`); build rilis (publik/insider) cukup avatar + nama.
                            .when(cfg!(debug_assertions) && !env!("ZANDOR_DEV_BUILD").is_empty(), |d| {
                                let tag = env!("ZANDOR_DEV_BUILD");
                                d.child(
                                    div()
                                        .truncate()
                                        .small(&t)
                                        .font_family(crate::theme::FONT_CODE)
                                        .text_color(c.fg_subtle)
                                        .child(format!("v{} · {}", env!("ZANDOR_VERSION"), tag)),
                                )
                            })
                            // Engine tidur = keadaan normal hemat RAM: tidak ditampilkan sama sekali.
                            .when(est.status != "ready" && est.status != "sleeping", |d| {
                                d.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(t.space(1))
                                        .small(&t)
                                        .text_color(c.fg_subtle)
                                        // Engine tidur = keadaan normal hemat RAM: cukup teks, tanpa titik status.
                                        .when(est.status != "sleeping", |d| d.child(status_dot(&t, est_kind, "sb-eng")))
                                        .child(i.t(&format!("engine.{}", est.status))),
                                )
                            }),
                    ),
            )
            .when(failed, |d| {
                d.child(
                    icon_button("sb-retry", "refresh", i.t("engine.retry"))
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(cx.listener(|s, _, _, cx| s.engine.read(cx).restart())),
                )
            })
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(
                        icon_button("sb-user-menu", "more", i.t("sb.user.menu"))
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .pressed(menu_open)
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.open_menu = if s.open_menu.as_deref() == Some("user") { None } else { Some("user".into()) };
                                cx.notify();
                            })),
                    )
                    .when(menu_open, |d| {
                        let me = me.clone();
                        d.child(menu_popup("m-user", &t, user_entries, Anchor::BottomLeft, move |_, cx| {
                            me.update(cx, |s, cx| {
                                s.open_menu = None;
                                cx.notify();
                            })
                            .ok();
                        }))
                    }),
            );

        // ---- dialog ----
        let dlg = self.dialog.clone().map(|d| {
            let (title, body, input, danger, ok) = match &d {
                SbDialog::Trust(p) => (i.t("sb.trustTitle"), Some(i.tp("sb.trustBody", &[("path", p)])), false, false, i.t("sb.trustYes")),
                SbDialog::AddWithEngine(e) if e == "local" => (i.t("sb.addByPathTitle"), None, false, false, i.t("sb.addProject")),
                SbDialog::AddWithEngine(_) => (i.t("sb.addByPathTitle"), Some(i.t("remote.pathHint")), true, false, i.t("sb.add")),
                SbDialog::RemoveProject(_, n) => {
                    (i.tp("sb.confirmRemoveTitle", &[("name", n)]), Some(i.t("sb.confirmRemoveBody")), false, true, i.t("sb.removeProject"))
                }
                SbDialog::DeleteSession(_, _, n) => {
                    (i.tp("sb.confirmDeleteTitle", &[("name", n)]), Some(i.t("sb.confirmDeleteBody")), false, true, i.t("sb.deleteSession"))
                }
                SbDialog::RenameProject(_) => (i.t("sb.renameProjectTitle"), None, true, false, i.t("sb.save")),
                SbDialog::RenameSession(..) => (i.t("sb.renameSessionTitle"), None, true, false, i.t("sb.save")),
            };
            let mut dl = dialog(title).on_dismiss(cx.listener(|s, _, _, cx| {
                s.dialog = None;
                cx.notify();
            }));
            if let Some(b) = body {
                dl = dl.description(b);
            }
            if let SbDialog::AddWithEngine(cur) = &d {
                let mut items: Vec<(SharedString, SharedString)> = vec![("local".into(), i.t("remote.local").into())];
                items.extend(self.store.read(cx).remotes.iter().map(|r| (SharedString::from(r.id.clone()), SharedString::from(r.name.clone()))));
                let me = cx.entity();
                dl = dl.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .child(div().flex_1().child(i.t("remote.engine")))
                        .child(crate::ui::select("sb-engine", items, cur.clone()).on_change(move |v, _, cx| {
                            me.update(cx, |s, cx| {
                                s.dialog = Some(SbDialog::AddWithEngine(v.to_string()));
                                cx.notify();
                            })
                        })),
                );
                if cur != "local" {
                    let name = self.store.read(cx).remote_by_id(cur).map(|r| r.name.clone()).unwrap_or_default();
                    dl = dl.child(crate::ui::badge(i.tp("remote.badge", &[("name", &name)]))).child(div().small(&t).text_color(c.fg_muted).child(i.t("remote.noMemory")));
                }
            }
            if input {
                dl = dl.child(self.rename.clone());
            }
            dl.footer(
                div()
                    .flex()
                    .justify_end()
                    .gap(t.space(2))
                    .child(button("dlg-cancel").label(i.t("ui.cancel")).variant(ButtonVariant::Ghost).on_click(cx.listener(|s, _, _, cx| {
                        s.dialog = None;
                        cx.notify();
                    })))
                    .child(
                        button("dlg-ok")
                            .label(ok)
                            .variant(if danger { ButtonVariant::Danger } else { ButtonVariant::Solid })
                            .on_click(cx.listener(|s, _, _, cx| s.confirm(cx))),
                    ),
            )
        });

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|sb, e: &gpui::KeyDownEvent, w, cx| {
                // Hanya saat fokus tepat di daftar (bukan kotak cari/ganti nama yang sedang diketik).
                if e.keystroke.key == "delete" && !e.keystroke.modifiers.modified() && sb.focus.is_focused(w) && sb.dialog.is_none() && sb.tab.as_ref() != "files" {
                    if sb.delete_selected_session(cx) {
                        cx.stop_propagation();
                    }
                }
            }))
            .flex()
            .flex_col()
            .size_full()
            .bg(t.side_panel_bg())
            .child(head)
            .children(search)
            .children(tab_bar)
            .children((tab != "files").then_some(actions))
            .child(list)
            .child(foot)
            .children(dlg)
            .children(self.pstyle.clone())
            .children(self.orch_dlg.clone())
            .children(self.arena_dlg.clone())
    }
}

/// Daftar tab sidebar dari Pengaturan: Projects/Chat terpisah atau digabung (`sessions`), Berkas opsional.
/// Bila semua dimatikan, daftar gabungan tetap tampil agar sidebar tidak kosong.
pub(super) fn sidebar_tab_list(cx: &gpui::App) -> Vec<&'static str> {
    let get = |k: &str| crate::core::settings::SettingsStore::try_global(cx).map(|s| s.read(cx).bool(k));
    tab_list(
        get("sidebarSplitTabs").unwrap_or(false),
        get("sidebarTabProjects").unwrap_or(true),
        get("sidebarTabChat").unwrap_or(true),
        get("sidebarFilesTab").unwrap_or(true),
    )
}

fn tab_list(split: bool, projects: bool, chat: bool, files: bool) -> Vec<&'static str> {
    let mut v = Vec::new();
    if split {
        if projects {
            v.push("projects");
        }
        if chat {
            v.push("chats");
        }
    } else if projects || chat {
        v.push("sessions");
    }
    if files {
        v.push("files");
    }
    if v.is_empty() {
        v.push("sessions");
    }
    v
}

/// Tab yang berlaku: tab tersimpan bila masih ditampilkan, selain itu tab pertama.
fn effective_tab(tab: &str, list: &[&'static str]) -> &'static str {
    list.iter().copied().find(|v| *v == tab).unwrap_or(list[0])
}

#[cfg(test)]
mod tab_option_tests {
    use super::{effective_tab, tab_list};
    #[test]
    fn tab_sidebar_mengikuti_opsi() {
        assert_eq!(tab_list(false, true, true, true), vec!["sessions", "files"]);
        assert_eq!(tab_list(true, true, true, true), vec!["projects", "chats", "files"]);
        assert_eq!(tab_list(true, false, true, false), vec!["chats"]);
        assert_eq!(tab_list(true, false, false, false), vec!["sessions"]);
        assert_eq!(effective_tab("files", &["projects", "chats"]), "projects");
        assert_eq!(effective_tab("chats", &["projects", "chats"]), "chats");
    }
}
