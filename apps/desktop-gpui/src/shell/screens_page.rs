//! Halaman Dev Tools → Screens (`/screens`): katalog visual seluruh layar dan state aplikasi
//! di Light Mode & Dark Mode (berdampingan per card), penangkap layar Win32 terisolasi, serta Lightbox pratinjau.
use super::state::AppState;
use crate::i18n::I18n;
use crate::theme::{rem, Theme, H3, H4, P};
use crate::ui::{
    badge, button, card, chip, dialog, empty_state, icon_button, progress_bar, search_box,
    BadgeTone, ButtonVariant, ChipTone, ControlSize, InputChanged, SurfaceKind, TextInput, TypeExt,
};
use gpui::{div, prelude::*, px, AnyElement, App, Context, Entity, FontWeight, IntoElement, SharedString, Window};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenCategory {
    Onboarding,
    Workspace,
    Tools,
    Overlay,
    Settings,
    DevTools,
}

impl ScreenCategory {
    pub const ALL: [Self; 6] = [
        Self::Onboarding,
        Self::Workspace,
        Self::Tools,
        Self::Overlay,
        Self::Settings,
        Self::DevTools,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Onboarding => "onboarding",
            Self::Workspace => "workspace",
            Self::Tools => "tools",
            Self::Overlay => "overlay",
            Self::Settings => "settings",
            Self::DevTools => "devtools",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Onboarding => "Onboarding",
            Self::Workspace => "Workspace",
            Self::Tools => "Alat",
            Self::Overlay => "Overlay",
            Self::Settings => "Pengaturan",
            Self::DevTools => "Dev Tools",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ScreenSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub category: ScreenCategory,
    pub route_hint: &'static str,
    pub state_desc: &'static str,
}

pub const ALL_SCREENS: &[ScreenSpec] = &[
    // --- Onboarding (7) ---
    ScreenSpec { id: "01-onboarding-welcome", name: "Onboarding · Sambutan", category: ScreenCategory::Onboarding, route_hint: "/welcome (step 0)", state_desc: "Layar sambutan awal: logo, pengantar, pemilih bahasa & tema." },
    ScreenSpec { id: "02-onboarding-profile", name: "Onboarding · Profil", category: ScreenCategory::Onboarding, route_hint: "/welcome (step 1)", state_desc: "Pengisian nama & avatar pengguna." },
    ScreenSpec { id: "03-onboarding-provider", name: "Onboarding · Provider & Model", category: ScreenCategory::Onboarding, route_hint: "/welcome (step 2)", state_desc: "Ringkasan model tersedia, Agent CLI, dan koneksi provider." },
    ScreenSpec { id: "04-onboarding-system", name: "Onboarding · Cek Sistem", category: ScreenCategory::Onboarding, route_hint: "/welcome (step 3)", state_desc: "Pemeriksaan runtime Python, Git, Node, dan utilitas." },
    ScreenSpec { id: "05-onboarding-memory", name: "Onboarding · Memori & Skill", category: ScreenCategory::Onboarding, route_hint: "/welcome (step 4)", state_desc: "Pemilihan mode memori dan pembuat skill otomatis/manual." },
    ScreenSpec { id: "06-onboarding-import", name: "Onboarding · Impor Memori", category: ScreenCategory::Onboarding, route_hint: "/welcome (step 5)", state_desc: "Salin prompt impor & gabung memori dari AI lain." },
    ScreenSpec { id: "07-onboarding-thanks", name: "Onboarding · Selesai", category: ScreenCategory::Onboarding, route_hint: "/welcome (step 6)", state_desc: "Penutup orientasi sebelum masuk ruang kerja." },
    // --- Workspace (7) ---
    ScreenSpec { id: "08-workspace-default", name: "Workspace · Default", category: ScreenCategory::Workspace, route_hint: "/ (Sidebar + Chat + Rail)", state_desc: "Tata letak awal: bilah judul, sidebar, kanvas percakapan, rail." },
    ScreenSpec { id: "09-workspace-sidebar-search", name: "Workspace · Cari Sesi", category: ScreenCategory::Workspace, route_hint: "/ (Sidebar search aktif)", state_desc: "Kotak pencarian sesi terbuka di bagian atas sidebar." },
    ScreenSpec { id: "10-workspace-sidebar-files", name: "Workspace · Tab Berkas", category: ScreenCategory::Workspace, route_hint: "/ (Sidebar tab Files)", state_desc: "Pohon berkas project di sidebar menggantikan daftar sesi." },
    ScreenSpec { id: "11-workspace-chat-only", name: "Workspace · Fokus Chat", category: ScreenCategory::Workspace, route_hint: "/ (Chat tunggal)", state_desc: "Sidebar, dokumen, alat, dan rail dilipat untuk fokus penuh." },
    ScreenSpec { id: "12-workspace-docs-empty", name: "Workspace · Dokumen Kosong", category: ScreenCategory::Workspace, route_hint: "/ (Docs terbuka, kosong)", state_desc: "Area dokumen terbuka tanpa berkas aktif (empty state)." },
    ScreenSpec { id: "13-workspace-docs-markdown", name: "Workspace · Penampil Dokumen", category: ScreenCategory::Workspace, route_hint: "/ (Docs: design.md)", state_desc: "Dokumen Markdown dirender lengkap beserta tab & toolbar aksi." },
    ScreenSpec { id: "14-workspace-all-panels", name: "Workspace · Semua Area Terbuka", category: ScreenCategory::Workspace, route_hint: "/ (Sidebar + Chat + Docs + Alat + Rail)", state_desc: "Kondisi terpadat saat seluruh area kerja tampil bersamaan." },
    // --- Alat / Tools (10) ---
    ScreenSpec { id: "15-tool-terminal", name: "Alat · Terminal", category: ScreenCategory::Tools, route_hint: "/ (Alat: terminal)", state_desc: "Bilah konteks shell, daftar tab terminal, & kanvas PTY." },
    ScreenSpec { id: "16-tool-jobs", name: "Alat · Jobs Latar", category: ScreenCategory::Tools, route_hint: "/ (Alat: jobs)", state_desc: "Pemantauan proses latar, filter cakupan, & log job." },
    ScreenSpec { id: "17-tool-git", name: "Alat · Git", category: ScreenCategory::Tools, route_hint: "/ (Alat: git)", state_desc: "Status perubahan, staging, commit, cabang, dan riwayat log." },
    ScreenSpec { id: "18-tool-changes", name: "Alat · Changes (Diff)", category: ScreenCategory::Tools, route_hint: "/ (Alat: changes)", state_desc: "Ringkasan berkas diubah dalam sesi & tinjau diff." },
    ScreenSpec { id: "19-tool-files", name: "Alat · Session Files", category: ScreenCategory::Tools, route_hint: "/ (Alat: files)", state_desc: "Daftar berkas yang dibaca/diubah agent pada sesi aktif." },
    ScreenSpec { id: "20-tool-browser", name: "Alat · Browser Bawaan", category: ScreenCategory::Tools, route_hint: "/ (Alat: browser)", state_desc: "Bilah tab, URL bar, simulasi perangkat, dan area webview." },
    ScreenSpec { id: "21-tool-overview", name: "Alat · Overview Sesi", category: ScreenCategory::Tools, route_hint: "/ (Alat: info)", state_desc: "Lingkungan kerja, pemakaian konteks, perubahan, & rincian sesi." },
    ScreenSpec { id: "22-tool-activity", name: "Alat · Aktivitas Sesi", category: ScreenCategory::Tools, route_hint: "/ (Alat: session)", state_desc: "Garis waktu kejadian pesan, tool, & filter aktivitas." },
    ScreenSpec { id: "23-tool-trajectory", name: "Alat · Trajectory", category: ScreenCategory::Tools, route_hint: "/ (Alat: trajectory)", state_desc: "Jalur Input/Model/Tool, filter chip, & inspektur langkah." },
    ScreenSpec { id: "24-tool-log", name: "Alat · Log Aplikasi", category: ScreenCategory::Tools, route_hint: "/ (Alat: log)", state_desc: "Catatan diagnostik aplikasi per sumber peristiwa." },
    // --- Overlay & Dialog (5) ---
    ScreenSpec { id: "25-overlay-command-palette", name: "Overlay · Palet Perintah", category: ScreenCategory::Overlay, route_hint: "Ctrl+K", state_desc: "Spotlight pencarian perintah & sesi dengan hint keyboard." },
    ScreenSpec { id: "26-overlay-global-search", name: "Overlay · Pencarian Global", category: ScreenCategory::Overlay, route_hint: "Ctrl+Shift+F", state_desc: "Modal pencarian isi pesan lintas project dan sesi." },
    ScreenSpec { id: "27-overlay-image-generate", name: "Overlay · Buat Gambar", category: ScreenCategory::Overlay, route_hint: "Dialog image.generate", state_desc: "Formulir prompt, pilihan rasio gambar, & banner status." },
    ScreenSpec { id: "28-overlay-confirm-delete", name: "Overlay · Dialog Konfirmasi", category: ScreenCategory::Overlay, route_hint: "Dialog hapus chat", state_desc: "Modal konfirmasi destruktif tanpa dialog bawaan OS." },
    ScreenSpec { id: "29-overlay-titlebar-menu", name: "Overlay · Menu Dev Tools", category: ScreenCategory::Overlay, route_hint: "TitleBar dropdown", state_desc: "Menu popover terangkat dengan shortcut & pemisah hairline." },
    // --- Pengaturan & Sub-tab (21) ---
    ScreenSpec { id: "30-settings-profile", name: "Pengaturan · Profil", category: ScreenCategory::Settings, route_hint: "/settings/profile", state_desc: "Sunting profil pengguna, nama sapaan, dan avatar." },
    ScreenSpec { id: "31-settings-general", name: "Pengaturan · Umum", category: ScreenCategory::Settings, route_hint: "/settings/general", state_desc: "Bahasa, perilaku umum, & pemeriksaan pembaruan." },
    ScreenSpec { id: "32-settings-appearance-themes", name: "Pengaturan · Tampilan (Tema)", category: ScreenCategory::Settings, route_hint: "/settings/appearance · themes", state_desc: "Grid tema dengan Mini-Harness Preview Card interaktif." },
    ScreenSpec { id: "33-settings-appearance-type", name: "Pengaturan · Tampilan (Tipografi)", category: ScreenCategory::Settings, route_hint: "/settings/appearance · type", state_desc: "Pemilih font UI/kode & penyesuaian gaya tipografi." },
    ScreenSpec { id: "34-settings-appearance-chat", name: "Pengaturan · Tampilan (Gaya Chat)", category: ScreenCategory::Settings, route_hint: "/settings/appearance · chat", state_desc: "Lebar kolom chat, spasi, & opasitas gelembung." },
    ScreenSpec { id: "35-settings-appearance-projects", name: "Pengaturan · Tampilan (Project)", category: ScreenCategory::Settings, route_hint: "/settings/appearance · projects", state_desc: "Kustomisasi badge/logo warna per project." },
    ScreenSpec { id: "36-settings-appearance-editor", name: "Pengaturan · Tampilan (Editor)", category: ScreenCategory::Settings, route_hint: "/settings/appearance · editor", state_desc: "Pemilih tema highlight blok kode & penampil sumber." },
    ScreenSpec { id: "37-settings-appearance-keys", name: "Pengaturan · Tampilan (Pintasan)", category: ScreenCategory::Settings, route_hint: "/settings/appearance · keys", state_desc: "Penyesuaian pintasan keyboard aplikasi." },
    ScreenSpec { id: "38-settings-chat", name: "Pengaturan · Chat & Dikte", category: ScreenCategory::Settings, route_hint: "/settings/chat", state_desc: "Tombol kirim, paste teks panjang, & model/koreksi dikte suara." },
    ScreenSpec { id: "39-settings-notifications", name: "Pengaturan · Notifikasi", category: ScreenCategory::Settings, route_hint: "/settings/notifications", state_desc: "Kanal notifikasi OS, toast dalam aplikasi, & suara uji." },
    ScreenSpec { id: "40-settings-tools", name: "Pengaturan · Alat", category: ScreenCategory::Settings, route_hint: "/settings/tools", state_desc: "Preferensi kontrol agent, terminal default, & alat sesi." },
    ScreenSpec { id: "41-settings-layout", name: "Pengaturan · Tata Letak", category: ScreenCategory::Settings, route_hint: "/settings/layout", state_desc: "Atur ulang posisi & ukuran tata letak ruang kerja." },
    ScreenSpec { id: "42-settings-documents", name: "Pengaturan · Gaya Dokumen", category: ScreenCategory::Settings, route_hint: "/settings/documents", state_desc: "Tipografi & lebar pembaca dokumen Markdown/tabel." },
    ScreenSpec { id: "43-settings-models", name: "Pengaturan · Model & Provider", category: ScreenCategory::Settings, route_hint: "/settings/models", state_desc: "Model bawaan, adaptor Agent CLI, dan provider API." },
    ScreenSpec { id: "44-settings-engines", name: "Pengaturan · Engine Jarak Jauh", category: ScreenCategory::Settings, route_hint: "/settings/engines", state_desc: "Koneksi & manajemen engine lokal maupun remote." },
    ScreenSpec { id: "45-settings-memory-settings", name: "Pengaturan · Memori (Setelan)", category: ScreenCategory::Settings, route_hint: "/settings/memory · settings", state_desc: "Aktivasi memori global & override per project." },
    ScreenSpec { id: "46-settings-memory-notes", name: "Pengaturan · Memori (Catatan)", category: ScreenCategory::Settings, route_hint: "/settings/memory · notes", state_desc: "Editor berkas memori terstruktur & pemindai secret." },
    ScreenSpec { id: "47-settings-memory-queue", name: "Pengaturan · Memori (Antrean)", category: ScreenCategory::Settings, route_hint: "/settings/memory · queue", state_desc: "Draf skill hasil ekstraksi yang menunggu persetujuan." },
    ScreenSpec { id: "48-settings-memory-skills", name: "Pengaturan · Memori (Skill)", category: ScreenCategory::Settings, route_hint: "/settings/memory · skills", state_desc: "Daftar & sunting skill global maupun per project." },
    ScreenSpec { id: "49-settings-automation", name: "Pengaturan · Automasi", category: ScreenCategory::Settings, route_hint: "/settings/automation", state_desc: "Jadwal tugas agent berkala, harian, atau sekali jalan." },
    ScreenSpec { id: "50-settings-data", name: "Pengaturan · Data & Cadangan", category: ScreenCategory::Settings, route_hint: "/settings/data", state_desc: "Ekspor/impor konfigurasi JSON, reset, & pratinjau JSON." },
    // --- Dev Tools (4) ---
    ScreenSpec { id: "51-devtools-design-system-tokens", name: "Design System · Tokens", category: ScreenCategory::DevTools, route_hint: "/design-system (Tokens)", state_desc: "Tema live, palet warna + kontras WCAG, tipografi, nested radius, 93 ikon." },
    ScreenSpec { id: "52-devtools-design-system-organisms", name: "Design System · Organisme", category: ScreenCategory::DevTools, route_hint: "/design-system (Organisms)", state_desc: "Simulasi bilah judul, sidebar, thread chat, composer, & dock izin." },
    ScreenSpec { id: "53-devtools-labs-inline-code", name: "Labs · Inline Code", category: ScreenCategory::DevTools, route_hint: "/labs (inline-code)", state_desc: "Eksperimen 30 variasi gaya tampilan inline code." },
    ScreenSpec { id: "54-devtools-labs-notification", name: "Labs · Notifikasi", category: ScreenCategory::DevTools, route_hint: "/labs (notification)", state_desc: "Eksperimen tata letak & nada visual toast notifikasi." },
];

pub fn screens_dir() -> PathBuf {
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("screens");
    if dev.parent().is_some_and(|p| p.exists()) {
        return dev;
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("screens")))
        .unwrap_or(dev)
}

pub fn shot_path(id: &str, dark: bool) -> PathBuf {
    screens_dir().join(format!("{id}.{}.png", if dark { "dark" } else { "light" }))
}

#[cfg(windows)]
pub fn set_window_topmost(window: &Window, topmost: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetForegroundWindow, SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    };
    let Ok(h) = HasWindowHandle::window_handle(window) else { return };
    if let RawWindowHandle::Win32(w) = h.as_raw() {
        let hwnd = w.hwnd.get() as _;
        unsafe {
            let after = if topmost { HWND_TOPMOST } else { HWND_NOTOPMOST };
            SetWindowPos(hwnd, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
            if topmost {
                SetForegroundWindow(hwnd);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn set_window_topmost(_window: &Window, _topmost: bool) {}

#[cfg(windows)]
pub fn capture_window_png(window: &Window, out: &Path) -> Result<(), String> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows_sys::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC,
        SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

    let h = HasWindowHandle::window_handle(window).map_err(|e| format!("window_handle gagal: {e:?}"))?;
    let RawWindowHandle::Win32(w) = h.as_raw() else {
        return Err("bukan window Win32".into());
    };
    let hwnd = w.hwnd.get() as _;
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let dwm_ok = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&mut rect as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        ) == 0
    };
    if !dwm_ok {
        let ok = unsafe { GetWindowRect(hwnd, &mut rect) != 0 };
        if !ok {
            return Err("GetWindowRect gagal".into());
        }
    }
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width <= 0 || height <= 0 {
        return Err(format!("ukuran window tidak valid: {width}x{height}"));
    }

    let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
    unsafe {
        let screen_dc = GetDC(std::ptr::null_mut());
        if screen_dc.is_null() {
            return Err("GetDC layar gagal".into());
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmp = CreateCompatibleBitmap(screen_dc, width, height);
        if mem_dc.is_null() || bmp.is_null() {
            if !bmp.is_null() {
                DeleteObject(bmp);
            }
            if !mem_dc.is_null() {
                DeleteDC(mem_dc);
            }
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            return Err("alokasi GDI bitmap gagal".into());
        }
        let prev = SelectObject(mem_dc, bmp);
        let mut blt_ok = BitBlt(mem_dc, 0, 0, width, height, screen_dc, rect.left, rect.top, SRCCOPY) != 0;
        let blt_err = if blt_ok { None } else { Some(std::io::Error::last_os_error().to_string()) };
        #[link(name = "user32")]
        unsafe extern "system" {
            fn PrintWindow(hwnd: *mut core::ffi::c_void, hdc_blt: *mut core::ffi::c_void, n_flags: u32) -> i32;
        }
        if !blt_ok {
            blt_ok = PrintWindow(hwnd as _, mem_dc as _, 2) != 0;
        }
        SelectObject(mem_dc, prev);
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [Default::default()],
        };
        let mut rows = if blt_ok {
            GetDIBits(screen_dc, bmp, 0, height as u32, rgba.as_mut_ptr().cast(), &mut bi, DIB_RGB_COLORS)
        } else {
            0
        };
        if rows > 0 && rgba.chunks_exact(4).all(|p| p[0] == 0 && p[1] == 0 && p[2] == 0) {
            let p2 = SelectObject(mem_dc, bmp);
            if PrintWindow(hwnd as _, mem_dc as _, 2) != 0 {
                SelectObject(mem_dc, p2);
                let r2 = GetDIBits(screen_dc, bmp, 0, height as u32, rgba.as_mut_ptr().cast(), &mut bi, DIB_RGB_COLORS);
                if r2 > 0 {
                    rows = r2;
                }
            } else {
                SelectObject(mem_dc, p2);
            }
        }
        let dib_err = if rows == 0 { Some(std::io::Error::last_os_error().to_string()) } else { None };
        DeleteObject(bmp);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);
        if rows == 0 {
            return Err(format!("capture gagal ({width}x{height} rect={:?}): blt_ok={blt_ok} blt_err={blt_err:?} dib_err={dib_err:?}", (rect.left, rect.top, rect.right, rect.bottom)));
        }
    }

    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2); // BGRA -> RGBA untuk PNG
        px[3] = 255;
    }
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let img = image::RgbaImage::from_raw(width as u32, height as u32, rgba)
        .ok_or_else(|| "gagal membangun RgbaImage".to_string())?;
    img.save_with_format(out, image::ImageFormat::Png).map_err(|e| format!("simpan PNG gagal: {e}"))
}

#[cfg(not(windows))]
pub fn capture_window_png(_window: &Window, _out: &Path) -> Result<(), String> {
    Err("tangkapan layar hanya didukung di Windows".into())
}

fn load_render_image(path: &Path, max_width: Option<u32>) -> Option<Arc<gpui::RenderImage>> {
    let dyn_img = image::open(path).ok()?;
    let dyn_img = match max_width {
        Some(mw) if dyn_img.width() > mw => {
            let h = ((dyn_img.height() as f32) * (mw as f32 / dyn_img.width() as f32)).round().max(1.) as u32;
            dyn_img.resize_exact(mw, h, image::imageops::FilterType::Triangle)
        }
        _ => dyn_img,
    };
    let mut bgra = dyn_img.into_rgba8();
    for px in bgra.chunks_exact_mut(4) {
        px.swap(0, 2); // GPUI RenderImage memakai BGRA
    }
    Some(Arc::new(gpui::RenderImage::new(vec![image::Frame::new(bgra)])))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModeView {
    Both,
    LightOnly,
    DarkOnly,
}

pub struct ScreensPage {
    app: Entity<AppState>,
    search: Entity<TextInput>,
    category: Option<ScreenCategory>,
    mode_view: ModeView,
    thumbs: HashMap<PathBuf, Option<Arc<gpui::RenderImage>>>,
    lightbox: Option<(usize, bool)>,
    lightbox_img: Option<(PathBuf, Arc<gpui::RenderImage>)>,
    pub capturing: Option<(usize, usize, String)>,
    pub on_capture: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl ScreensPage {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| {
            let mut ti = TextInput::new(cx, "Cari nama screen, rute, atau state...");
            ti.bare = true;
            ti.size = ControlSize::Sm;
            ti
        });
        cx.subscribe(&search, |_, _, _: &InputChanged, cx| cx.notify()).detach();
        Self {
            app,
            search,
            category: None,
            mode_view: ModeView::Both,
            thumbs: HashMap::new(),
            lightbox: None,
            lightbox_img: None,
            capturing: None,
            on_capture: None,
        }
    }

    pub fn reload_images(&mut self, cx: &mut Context<Self>) {
        self.thumbs.clear();
        self.lightbox_img = None;
        cx.notify();
    }

    pub fn set_progress(&mut self, prog: Option<(usize, usize, String)>, cx: &mut Context<Self>) {
        self.capturing = prog;
        cx.notify();
    }

    fn thumb(&mut self, id: &str, dark: bool) -> Option<Arc<gpui::RenderImage>> {
        let path = shot_path(id, dark);
        if let Some(cached) = self.thumbs.get(&path) {
            return cached.clone();
        }
        let loaded = load_render_image(&path, Some(540));
        self.thumbs.insert(path, loaded.clone());
        loaded
    }

    fn open_lightbox(&mut self, index: usize, dark: bool, cx: &mut Context<Self>) {
        let spec = &ALL_SCREENS[index];
        let path = shot_path(spec.id, dark);
        self.lightbox = Some((index, dark));
        self.lightbox_img = load_render_image(&path, None).map(|im| (path, im));
        cx.notify();
    }

    fn shot_slot(&mut self, idx: usize, spec: &ScreenSpec, dark: bool, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let c = &t.colors;
        let inner_r = t.inner_radius(rem::RADIUS_LG, rem::SPACE[3]);
        let label = if dark { "Dark Mode" } else { "Light Mode" };
        let has_file = shot_path(spec.id, dark).is_file();
        let img = if has_file { self.thumb(spec.id, dark) } else { None };
        let body: AnyElement = match img {
            Some(im) => div()
                .flex_1()
                .w_full()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .child(gpui::img(im).size_full().object_fit(gpui::ObjectFit::Contain))
                .into_any_element(),
            None => empty_state("image", "", if has_file { "Gagal memuat PNG" } else { "Belum ditangkap" })
                .compact(true)
                .into_any_element(),
        };
        div()
            .id(SharedString::from(format!("scr-shot-{}-{}", spec.id, if dark { "d" } else { "l" })))
            .flex_1()
            .min_w(t.rem(13.))
            .flex()
            .flex_col()
            .gap(t.space(1))
            .cursor_pointer()
            .on_click(cx.listener(move |s, _, _, cx| s.open_lightbox(idx, dark, cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().small(t).font_weight(FontWeight::MEDIUM).text_color(c.fg_muted).child(label))
                    .when(has_file, |d| d.child(badge("PNG").tone(BadgeTone::Outline))),
            )
            .child(
                div()
                    .h(t.rem(11.5))
                    .w_full()
                    .rounded(inner_r)
                    .border_1()
                    .border_color(c.border_soft)
                    .bg(c.bg)
                    .overflow_hidden()
                    .p(t.space(1))
                    .flex()
                    .child(body),
            )
            .into_any_element()
    }
}

impl Render for ScreensPage {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let c = &t.colors;
        let _i = cx.global::<I18n>().clone();
        let app = self.app.clone();
        let q = self.search.read(cx).text().trim().to_lowercase();

        let total = ALL_SCREENS.len();
        let captured_files = ALL_SCREENS
            .iter()
            .map(|s| usize::from(shot_path(s.id, false).is_file()) + usize::from(shot_path(s.id, true).is_file()))
            .sum::<usize>();
        let busy = self.capturing.is_some();

        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(t.space(3))
            .min_h(t.rem(rem::PANEL_HEADER_HEIGHT))
            .px(t.space(4))
            .py(t.space(2))
            .bg(c.surface)
            .border_b_1()
            .border_color(c.border_soft)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(t.space(2))
                    .child(
                        button("scr-back")
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .leading_icon("arrow_left")
                            .label("Aplikasi")
                            .on_click(move |_, _, cx| app.update(cx, |a, cx| a.push("/", cx))),
                    )
                    .child(div().typo(&t, H3).child("Screens"))
                    .child(badge(format!("{total} layar · {captured_files}/{} PNG", total * 2)).tone(BadgeTone::Outline)),
            )
            .child(div().flex_1().min_w(t.rem(14.)).max_w(t.rem(26.)).child(search_box(self.search.clone()).compact(true).bg(c.bg)))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(t.space(2))
                    .child(
                        icon_button("scr-reload", "refresh", "Muat ulang cache gambar")
                            .size(ControlSize::Sm)
                            .disabled(busy)
                            .on_click(cx.listener(|s, _, _, cx| s.reload_images(cx))),
                    )
                    .child(
                        button("scr-cap-all")
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Solid)
                            .leading_icon("image")
                            .loading(busy)
                            .disabled(busy)
                            .label(if busy { "Menangkap..." } else { "Tangkap Ulang Semua" })
                            .on_click(cx.listener(|s, _, w, cx| {
                                if let Some(cb) = s.on_capture.clone() {
                                    cb(w, cx);
                                }
                            })),
                    ),
            );

        let mut filters = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(t.space(2))
            .px(t.space(4))
            .py(t.space(2))
            .bg(c.bg)
            .border_b_1()
            .border_color(c.border_soft);
        let mut cat_chips = div().flex().flex_wrap().items_center().gap(t.space(1)).child(
            chip("scr-cat-all", format!("Semua ({total})"))
                .active(self.category.is_none())
                .on_click(cx.listener(|s, _, _, cx| {
                    s.category = None;
                    cx.notify();
                })),
        );
        for cat in ScreenCategory::ALL {
            let count = ALL_SCREENS.iter().filter(|s| s.category == cat).count();
            cat_chips = cat_chips.child(
                chip(SharedString::from(format!("scr-cat-{}", cat.key())), format!("{} ({count})", cat.label()))
                    .active(self.category == Some(cat))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.category = Some(cat);
                        cx.notify();
                    })),
            );
        }
        let mode_chips = div()
            .flex()
            .items_center()
            .gap(t.space(1))
            .child(
                chip("scr-m-both", "Light + Dark")
                    .tone(ChipTone::Outline)
                    .active(self.mode_view == ModeView::Both)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.mode_view = ModeView::Both;
                        cx.notify();
                    })),
            )
            .child(
                chip("scr-m-light", "Light")
                    .tone(ChipTone::Outline)
                    .active(self.mode_view == ModeView::LightOnly)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.mode_view = ModeView::LightOnly;
                        cx.notify();
                    })),
            )
            .child(
                chip("scr-m-dark", "Dark")
                    .tone(ChipTone::Outline)
                    .active(self.mode_view == ModeView::DarkOnly)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.mode_view = ModeView::DarkOnly;
                        cx.notify();
                    })),
            );
        filters = filters.child(cat_chips).child(mode_chips);

        let progress_banner = self.capturing.as_ref().map(|(done, all, cur)| {
            let ratio = if *all == 0 { 0. } else { *done as f32 / *all as f32 };
            div()
                .px(t.space(4))
                .py(t.space(2))
                .bg(c.surface)
                .border_b_1()
                .border_color(c.border_soft)
                .flex()
                .flex_col()
                .gap(t.space(1))
                .child(div().small(&t).text_color(c.fg_muted).child(format!("Menangkap {done}/{all}: {cur}")))
                .child(progress_bar(&t, ratio))
        });

        let indices: Vec<usize> = ALL_SCREENS
            .iter()
            .enumerate()
            .filter(|(_, s)| self.category.is_none_or(|cat| s.category == cat))
            .filter(|(_, s)| {
                q.is_empty()
                    || s.id.to_lowercase().contains(&q)
                    || s.name.to_lowercase().contains(&q)
                    || s.route_hint.to_lowercase().contains(&q)
                    || s.state_desc.to_lowercase().contains(&q)
            })
            .map(|(idx, _)| idx)
            .collect();

        let mut grid = div().flex().flex_wrap().gap(t.space(4));
        for idx in &indices {
            let spec = ALL_SCREENS[*idx];
            let mut shots = div().flex().flex_wrap().gap(t.space(3));
            if self.mode_view != ModeView::DarkOnly {
                shots = shots.child(self.shot_slot(*idx, &spec, false, &t, cx));
            }
            if self.mode_view != ModeView::LightOnly {
                shots = shots.child(self.shot_slot(*idx, &spec, true, &t, cx));
            }
            grid = grid.child(
                card(&t, SurfaceKind::Chrome)
                    .w(t.rem(33.))
                    .flex_grow(1.)
                    .p(t.space(3))
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap(t.space(2))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(t.rem(0.125))
                                    .min_w_0()
                                    .child(div().typo(&t, H4).truncate().child(spec.name))
                                    .child(div().small(&t).text_color(c.fg_muted).child(spec.state_desc)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .gap(t.space(1))
                                    .child(badge(spec.category.label()).tone(BadgeTone::Neutral))
                                    .child(badge(spec.id).tone(BadgeTone::Outline)),
                            ),
                    )
                    .child(div().code(&t).text_color(c.fg_subtle).child(spec.route_hint))
                    .child(shots),
            );
        }

        let body: AnyElement = if indices.is_empty() {
            empty_state("search", "Tidak ada screen cocok", "Ubah kata kunci pencarian atau reset filter kategori.")
                .action(button("scr-clear-filter").size(ControlSize::Sm).label("Reset filter").on_click(cx.listener(|s, _, _, cx| {
                    s.category = None;
                    s.search.update(cx, |i, cx| i.set_text("", cx));
                    cx.notify();
                })))
                .into_any_element()
        } else {
            div()
                .id("scr-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .p(t.space(4))
                .child(grid)
                .into_any_element()
        };

        let lightbox = self.lightbox.map(|(idx, dark)| {
            let spec = ALL_SCREENS[idx];
            let next = (idx + 1) % ALL_SCREENS.len();
            let prev = if idx == 0 { ALL_SCREENS.len() - 1 } else { idx - 1 };
            let preview_el: AnyElement = match self.lightbox_img.as_ref().map(|(_, im)| im.clone()) {
                Some(im) => div()
                    .h(t.rem(30.))
                    .w_full()
                    .rounded(t.inner_radius(rem::RADIUS_XL, rem::SPACE[3]))
                    .border_1()
                    .border_color(c.border_soft)
                    .bg(c.bg)
                    .p(t.space(1))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(gpui::img(im).size_full().object_fit(gpui::ObjectFit::Contain))
                    .into_any_element(),
                None => div()
                    .h(t.rem(20.))
                    .w_full()
                    .flex()
                    .child(empty_state("image", "Screenshot belum ada", "Tekan Tangkap Ulang Semua untuk mengambil gambar layar ini."))
                    .into_any_element(),
            };
            dialog(format!("{} · {}", spec.name, if dark { "Dark Mode" } else { "Light Mode" }))
                .width_rem(62.)
                .description(format!("{} — {}", spec.route_hint, spec.state_desc))
                .on_dismiss(cx.listener(|s, _, _, cx| {
                    s.lightbox = None;
                    s.lightbox_img = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(t.space(3))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(t.space(2))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(t.space(1))
                                        .child(
                                            button("lb-light")
                                                .size(ControlSize::Sm)
                                                .variant(if !dark { ButtonVariant::Solid } else { ButtonVariant::Outline })
                                                .label("Light Mode")
                                                .on_click(cx.listener(move |s, _, _, cx| s.open_lightbox(idx, false, cx))),
                                        )
                                        .child(
                                            button("lb-dark")
                                                .size(ControlSize::Sm)
                                                .variant(if dark { ButtonVariant::Solid } else { ButtonVariant::Outline })
                                                .label("Dark Mode")
                                                .on_click(cx.listener(move |s, _, _, cx| s.open_lightbox(idx, true, cx))),
                                        ),
                                )
                                .child(div().code(&t).text_color(c.fg_subtle).child(shot_path(spec.id, dark).to_string_lossy().to_string())),
                        )
                        .child(preview_el),
                )
                .footer(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(t.space(2))
                                .child(
                                    button("lb-prev")
                                        .size(ControlSize::Sm)
                                        .leading_icon("arrow_left")
                                        .label("Sebelumnya")
                                        .on_click(cx.listener(move |s, _, _, cx| s.open_lightbox(prev, dark, cx))),
                                )
                                .child(
                                    button("lb-next")
                                        .size(ControlSize::Sm)
                                        .trailing_icon("arrow_right")
                                        .label("Berikutnya")
                                        .on_click(cx.listener(move |s, _, _, cx| s.open_lightbox(next, dark, cx))),
                                ),
                        )
                        .child(button("lb-close").size(ControlSize::Sm).variant(ButtonVariant::Solid).label("Tutup").on_click(cx.listener(|s, _, _, cx| {
                            s.lightbox = None;
                            s.lightbox_img = None;
                            cx.notify();
                        }))),
                )
        });

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(c.bg)
            .child(header)
            .child(filters)
            .children(progress_banner)
            .child(body)
            .children(lightbox)
            .text_size(px(f32::from(t.rem(t.ty(P).size))))
    }
}
