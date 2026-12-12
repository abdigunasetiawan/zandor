//! Panel alat Browser — port BrowserPanel.tsx + browser.ts: webview native (WebView2 lewat wry) sebagai jendela anak
//! di atas UI GPUI, satu webview per tab (maks 8). Hanya tab aktif yang tampil, diposisikan mengikuti area panel tiap
//! frame; disembunyikan bila panel lain dipilih atau area terlalu kecil. Konten remote tidak punya IPC ke aplikasi.
//! Webview anak digambar di atas UI ("airspace"), jadi disembunyikan selama ada menu/dialog/palet (penanda overlay_deferred).
use super::browser_devices as dev;
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{icon, icon_button, ButtonVariant, ControlSize, IconSize, InputSubmit, TextInput, TypeExt};
use gpui::{canvas, div, prelude::*, Bounds, Context, Entity, IntoElement, Pixels, SharedString, Window};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

pub const MAX_BROWSER_TABS: usize = 8;
/// Batas jumlah tab milik agent sekaligus (semuanya berbagi profil browser-agent yang sama).
pub const MAX_AGENT_TABS: usize = 3;
/// Di bawah ukuran ini (px) webview disembunyikan (mis. panel dilipat).
const MIN_SIZE: f32 = 64.;

#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub id: String,
    pub url: String,
    /// Tab milik agent (profil terpisah, navigasi dibatasi izin domain; lihat browser_agent.rs).
    pub agent: bool,
    /// Sesi pemilik tab Agent (kosong untuk tab pengguna). Tiap sesi hanya melihat dan menyentuh tabnya sendiri.
    pub owner: String,
}

/// Sesi yang sedang menjalankan aksi browser agent. Aksi agent diproses satu per satu (antrean di browser_agent.rs),
/// jadi nilai ini selalu milik aksi yang sedang berjalan.
static AGENT_OWNER: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub fn set_agent_owner(sid: &str) {
    if let Ok(mut o) = AGENT_OWNER.lock() {
        *o = sid.to_string();
    }
}

/// Nama chat pemilik tab Agent (judul sesi); "Chat tanpa judul" bila belum bernama atau tak ditemukan.
fn owner_title(sid: &str, i: &I18n, cx: &gpui::App) -> String {
    let store = crate::core::projects::ProjectStore::global(cx).read(cx);
    store
        .sessions
        .values()
        .flat_map(|g| g.items.iter())
        .find(|x| x.id == sid)
        .and_then(|x| crate::core::projects::session_title(x).map(str::to_string))
        .unwrap_or_else(|| i.t("sb.untitled"))
}

pub fn agent_owner() -> String {
    AGENT_OWNER.lock().map(|o| o.clone()).unwrap_or_default()
}

/// Penunjuk global ke panel Browser (diisi saat panel dibuat) untuk kendali agent.
pub struct BrowserHandle(pub gpui::WeakEntity<BrowserPanel>);
impl gpui::Global for BrowserHandle {}

/// Kait uji (`dev_browser_tab`, build debug): buka URL di tab baru seperti tombol "+".
pub fn dev_open_tab(url: String, cx: &mut gpui::App) -> bool {
    let Some(b) = cx.try_global::<BrowserHandle>().and_then(|h| h.0.upgrade()) else { return false };
    b.update(cx, |b, cx| {
        b.add(cx);
        b.go(url, cx);
    });
    true
}

/// (jumlah tab, webview yang hidup) untuk kait uji `dev_mem`.
pub fn dev_counts(cx: &gpui::App) -> Option<(usize, usize)> {
    let b = cx.try_global::<BrowserHandle>()?.0.upgrade()?;
    let b = b.read(cx);
    Some((b.tabs.len(), b.views.borrow().len()))
}

/// Paksa panel Browser menggambar ulang (mis. dialog modal baru dibuka/ditutup → webview harus disembunyikan/ditampilkan).
pub fn refresh(cx: &mut gpui::App) {
    if let Some(h) = cx.try_global::<BrowserHandle>().and_then(|h| h.0.upgrade()) {
        h.update(cx, |_, cx| cx.notify());
    }
}

/// Aktivitas pengguna: webview yang diparkir karena menganggur boleh dibuat ulang.
pub fn unpark(cx: &mut gpui::App) {
    if let Some(h) = cx.try_global::<BrowserHandle>().and_then(|h| h.0.upgrade()) {
        if h.read(cx).parked {
            h.update(cx, |s, cx| {
                s.parked = false;
                cx.notify();
            });
        }
    }
}

/// Port normalizeBrowserUrl: tambah https:// bila tanpa skema; hanya http/https dengan host.
pub fn normalize_browser_url(input: &str) -> Result<String, &'static str> {
    let t = input.trim();
    if t.is_empty() || t.len() > 4096 {
        return Err("URL kosong atau terlalu panjang");
    }
    let with = if t.contains("://") { t.to_string() } else { format!("https://{t}") };
    let (scheme, rest) = with.split_once("://").ok_or("URL tidak valid")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err("hanya URL http/https yang dibuka");
    }
    if with.chars().any(char::is_whitespace) {
        return Err("URL tidak valid");
    }
    let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
    let hostport = auth.rsplit('@').next().unwrap_or("");
    let (host, port) = hostport.split_once(':').unwrap_or((hostport, ""));
    if host.is_empty() {
        return Err("URL tanpa host");
    }
    if !port.is_empty() && !(port.len() <= 5 && port.chars().all(|c| c.is_ascii_digit())) {
        return Err("URL tidak valid");
    }
    let path = &rest[auth.len()..];
    Ok(format!("{scheme}://{}{}", auth.to_ascii_lowercase(), if path.is_empty() { "/" } else { path }))
}

/// Port browserTabLabel: hostname tanpa "www.".
pub fn tab_label(url: &str) -> String {
    let Some((_, rest)) = url.split_once("://") else { return String::new() };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("").rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("");
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

/// `scheme://host:port` dari URL (tanpa path).
fn origin_of(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else { return String::new() };
    format!("{scheme}://{}", rest.split(['/', '?', '#']).next().unwrap_or(""))
}

/// Kurva progres perkiraan: mulai 10%, mendekati 90% (tidak pernah penuh sebelum halaman benar-benar selesai).
fn progress_frac(secs: f32) -> f32 {
    0.1 + 0.8 * (1. - (-secs / 1.5).exp())
}

/// Format gambar dari tanda tangan byte (favicon bisa ICO/PNG/SVG/…).
fn sniff_image(b: &[u8]) -> Option<gpui::ImageFormat> {
    use gpui::ImageFormat as F;
    Some(match b {
        [0x89, b'P', b'N', b'G', ..] => F::Png,
        [0xFF, 0xD8, ..] => F::Jpeg,
        [b'G', b'I', b'F', b'8', ..] => F::Gif,
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => F::Webp,
        [0, 0, 1, 0, ..] => F::Ico,
        [b'B', b'M', ..] => F::Bmp,
        _ if String::from_utf8_lossy(&b[..b.len().min(512)]).contains("<svg") => F::Svg,
        _ => return None,
    })
}

/// Unduh favicon (maks 512 KB); bila gagal, coba `/favicon.ico` host. Berjalan di thread latar.
fn fetch_favicon(href: &str) -> Option<gpui::Image> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(8)))
        .tls_config(ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
        .build()
        .into();
    let get = |u: &str| -> Option<gpui::Image> {
        let mut r = agent.get(u).call().ok()?;
        let bytes = r.body_mut().with_config().limit(512 * 1024).read_to_vec().ok()?;
        Some(gpui::Image::from_bytes(sniff_image(&bytes)?, bytes))
    };
    get(href).or_else(|| {
        let fb = format!("{}/favicon.ico", origin_of(href));
        (fb != href).then(|| get(&fb)).flatten()
    })
}

#[cfg(test)]
mod favicon_tests {
    use super::*;
    #[test]
    fn origin_and_sniff() {
        assert_eq!(origin_of("https://kaputama.ac.id/a/b?x"), "https://kaputama.ac.id");
        assert!(matches!(sniff_image(&[0, 0, 1, 0, 1]), Some(gpui::ImageFormat::Ico)));
        assert!(matches!(sniff_image(b"<?xml?><svg/>"), Some(gpui::ImageFormat::Svg)));
        assert!(sniff_image(b"<html>").is_none());
        assert!(progress_frac(0.) >= 0.1 && progress_frac(100.) < 0.91);
    }
}

/// Lama (ms) webview tetap disembunyikan setelah overlay terakhir terdeteksi.
const OVERLAY_HOLD_MS: u64 = 250;
static LAST_OVERLAY_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
/// Waktu (ms sejak start) engine terlihat selesai start; 0 = belum.
static ENGINE_SETTLED_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Startup dianggap tenang bila: lewat 4 dtk sejak proses mulai, engine tidak lagi "starting" (siap/galat/berhenti) dan
/// sudah 1,5 dtk sesudahnya (tugas async penutup startup selesai), atau paling lama 20 dtk. Membuat WebView2 memompa pesan
/// Windows sehingga tugas async GPUI yang selesai di tengahnya memakai `App` yang masih dipinjam → panik → abort
/// (crash saat Zandor dibuka dengan panel Browser sudah aktif dari sesi sebelumnya).
fn startup_settled(now_ms: u64, engine_starting: bool) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    if now_ms < 4_000 {
        return false;
    }
    if now_ms >= 20_000 {
        return true;
    }
    if engine_starting {
        return false;
    }
    let _ = ENGINE_SETTLED_MS.compare_exchange(0, now_ms, Relaxed, Relaxed);
    now_ms >= ENGINE_SETTLED_MS.load(Relaxed) + 1_500
}

fn big_ok_and(settled: bool, big: bool) -> bool {
    settled && big
}

fn decode_snapshot(bytes: &[u8]) -> Option<gpui::RenderImage> {
    let mut rgba = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg).ok()?.to_rgba8();
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2); // GPUI memakai BGRA
    }
    Some(gpui::RenderImage::new(vec![image::Frame::new(rgba)]))
}

/// Halaman awal tab baru.
const HOME_URL: &str = "https://www.google.com/";

fn next_id(tabs: &[Tab]) -> String {
    (1..).map(|n| format!("b{n}")).find(|id| !tabs.iter().any(|t| &t.id == id)).unwrap_or_default()
}

type Views = Rc<RefCell<HashMap<String, wry::WebView>>>;
/// Id tab yang webview-nya sedang di level memori Low (hanya panggil WebView2 saat status berubah).
type LowSet = Rc<RefCell<std::collections::HashSet<String>>>;

/// Turunkan (`low`) / pulihkan level memori webview. WebView2 boleh membuang cache / men-swap memori webview yang
/// tidak aktif; skrip dan koneksi tetap jalan, jadi tidak ada state yang hilang. Hanya Windows; tempat lain no-op.
fn set_mem_level(low_set: &LowSet, id: &str, v: &wry::WebView, low: bool) {
    let changed = if low { low_set.borrow_mut().insert(id.to_string()) } else { low_set.borrow_mut().remove(id) };
    if !changed {
        return;
    }
    #[cfg(windows)]
    {
        use wry::WebViewExtWindows;
        let lvl = if low { wry::MemoryUsageLevel::Low } else { wry::MemoryUsageLevel::Normal };
        let _ = v.set_memory_usage_level(lvl);
    }
    #[cfg(not(windows))]
    let _ = v;
}

pub struct BrowserPanel {
    pub tabs: Vec<Tab>,
    pub active: String,
    address: Entity<TextInput>,
    views: Views,
    low: LowSet,
    loading: HashMap<String, bool>,
    /// Mulai/selesai muat per tab (bilah progres perkiraan; wry tidak memberi persentase).
    load_at: HashMap<String, (std::time::Instant, Option<std::time::Instant>)>,
    /// Favicon per tab: (host, gambar). Diambil dari `<link rel=icon>` halaman atau `/favicon.ico`.
    favicons: HashMap<String, (String, Option<Arc<gpui::Image>>)>,
    fav_tx: futures::channel::mpsc::UnboundedSender<(String, String, String)>,
    /// Lebar panel terakhir (px) untuk memutuskan tab ringkas (favicon saja).
    panel_w: Rc<std::cell::Cell<f32>>,
    error: Option<String>,
    /// Webview tertanam gagal dibuat: alamat dibuka di browser sistem (br.systemFallback).
    system_fallback: bool,
    /// true saat panel Browser sedang ditampilkan (diatur ToolsHost).
    pub shown: bool,
    /// Tangkapan terakhir halaman aktif (JPEG -> gambar GPUI). Digambar DI BAWAH webview: tertutup webview saat tampil,
    /// terlihat saat webview disembunyikan oleh menu/dialog (airspace), jadi panel tidak tampak kosong.
    snap: Rc<RefCell<Option<(String, Arc<gpui::RenderImage>)>>>,
    /// Gambar lama yang harus dilepas dari atlas GPU (dilakukan di canvas yang punya Window).
    trash: Rc<RefCell<Vec<Arc<gpui::RenderImage>>>>,
    /// Hasil mentah (id tab, JPEG) dari callback CDP, didekode di tick berikutnya.
    snap_raw: Rc<RefCell<Option<(String, Vec<u8>)>>>,
    snap_busy: Rc<std::cell::Cell<Option<std::time::Instant>>>,
    /// true bila webview tab aktif sedang benar-benar tampil (hanya saat itu CDP screenshot aman).
    visible_now: Rc<std::cell::Cell<bool>>,
    /// Sejak kapan panel disembunyikan (None saat tampil). Lewat `IDLE_DROP` webview dibuang (lihat `drop_idle_views`).
    hidden_at: Option<std::time::Instant>,
    /// Webview dibuang karena pengguna menganggur saat panel tampil; tidak dibuat ulang sampai `unpark` (aktivitas).
    parked: bool,
    /// Simulasi perangkat: kunci templat (`browser_devices`: RESPONSIVE / CUSTOM / id), ukuran viewport CSS, zoom.
    dev: String,
    vw: u32,
    vh: u32,
    zoom: String,
    dev_w: Entity<TextInput>,
    dev_h: Entity<TextInput>,
    show_device_bar: bool,
    /// Per tab: kunci perangkat yang UA/sentuhannya sudah diterapkan, dan zoom WebView2 terakhir.
    ua_applied: Rc<RefCell<HashMap<String, String>>>,
    zoomed: Rc<RefCell<HashMap<String, f64>>>,
    /// Per tab: parameter region sudut bulat terakhir yang dipasang pada jendela webview.
    rgn: Rc<RefCell<HashMap<String, (i32, i32, i32, u32, usize)>>>,
    /// Persegi layar simulasi relatif ke area host (x, y, lebar, tinggi), diisi canvas tiap frame.
    geo: Rc<std::cell::Cell<Option<(f32, f32, f32, f32)>>>,
    /// Antrean pembuatan webview. WebView2 dibuat DI LUAR proses gambar (lihat `spawn_creator`): pembuatannya memompa
    /// pesan Windows sehingga tugas async GPUI ikut berjalan, dan di dalam frame `App` masih dipinjam → panik/abort.
    /// Tab Agent terakhir yang dipilih (dipakai sebagai target bawaan saat pengguna sedang melihat tab non-agent).
    last_agent: Option<String>,
    create_tx: futures::channel::mpsc::UnboundedSender<CreateReq>,
    creating: Rc<RefCell<std::collections::HashSet<String>>>,
    parent: Rc<std::cell::Cell<Option<raw_window_handle::RawWindowHandle>>>,
}

/// Lama panel Browser disembunyikan sebelum webview-nya (dan proses WebView2 yang menyertainya) dibuang.
const IDLE_DROP: std::time::Duration = std::time::Duration::from_secs(180);
/// Paling banyak sekian webview tab hidup bersamaan (pola t3code/troupe: batasi yang ter-mount, sisanya dari URL).
const MAX_LIVE_VIEWS: usize = 3;

impl BrowserPanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        cx.set_global(BrowserHandle(cx.weak_entity()));
        {
            let st = crate::core::settings::SettingsStore::global(cx);
            super::browser_agent::set_enabled(st.read(cx).bool("browserAgent"));
            cx.observe(&st, |_, st, cx| super::browser_agent::set_enabled(st.read(cx).bool("browserAgent"))).detach();
        }
        cx.observe_global::<super::layout::PanelShown>(|s, cx| {
            if !cx.global::<super::layout::PanelShown>().tools {
                s.hide_all();
            }
        })
        .detach();
        START.get_or_init(std::time::Instant::now);
        let ph = cx.global::<I18n>().t("br.address");
        let address = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.size = ControlSize::Sm;
            ti.set_text(HOME_URL.to_string(), cx);
            ti
        });
        cx.subscribe(&address, |s, _, e: &InputSubmit, cx| s.go(e.0.to_string(), cx)).detach();
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<(String, String, bool)>();
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some((id, url, done)) = rx.next().await {
                if this
                    .update(cx, |s, cx| {
                        s.loading.insert(id.clone(), !done);
                        s.mark_load(&id, done, &url);
                        if let Some(t) = s.tabs.iter_mut().find(|t| t.id == id) {
                            t.url = url.clone();
                        }
                        s.publish_count(cx);
                        if s.active == id {
                            s.address.update(cx, |a, cx| a.set_text(url, cx));
                            s.error = None; // halaman berhasil dimuat/berpindah: galat alamat lama tidak relevan lagi
                        }
                        s.zoomed.borrow_mut().remove(&id); // WebView2 bisa mengembalikan zoom saat navigasi: pasang ulang
                        s.rgn.borrow_mut().remove(&id);
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let (fav_tx, mut fav_rx) = futures::channel::mpsc::unbounded::<(String, String, String)>();
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some((id, host, href)) = fav_rx.next().await {
                let img = cx.background_executor().spawn(async move { fetch_favicon(&href).map(Arc::new) }).await;
                if this
                    .update(cx, |s, cx| {
                        // Abaikan hasil bila tab sudah berpindah host selama unduhan.
                        if let Some(e) = s.favicons.get_mut(&id).filter(|e| e.0 == host) {
                            e.1 = img;
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        // Pemeriksa idle: tiap 30 dtk, buang webview bila panel lama disembunyikan.
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_secs(30)).await;
            if this.update(cx, |s, cx| s.drop_idle_views(cx)).is_err() {
                break;
            }
        })
        .detach();
        let mk_dim = |cx: &mut Context<Self>, key: &str| {
            let ph = cx.global::<I18n>().t(key);
            let e = cx.new(|cx| {
                let mut ti = TextInput::new(cx, ph);
                ti.size = ControlSize::Sm;
                ti
            });
            cx.subscribe(&e, |s, _, _: &InputSubmit, cx| s.apply_dims(cx)).detach();
            e
        };
        let (dev_w, dev_h) = (mk_dim(cx, "br.width"), mk_dim(cx, "br.height"));
        let (create_tx, mut create_rx) = futures::channel::mpsc::unbounded::<CreateReq>();
        let creating: Rc<RefCell<std::collections::HashSet<String>>> = Default::default();
        let parent: Rc<std::cell::Cell<Option<raw_window_handle::RawWindowHandle>>> = Default::default();
        let views: Views = Default::default();
        // Pembuat webview: berjalan sebagai tugas async biasa, BUKAN di dalam frame/`cx.update`, jadi tidak ada pinjaman
        // `App` yang aktif saat WebView2 memompa pesan dan menjalankan tugas async lain.
        {
            let (creating, parent, tx) = (creating.clone(), parent.clone(), tx.clone());
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while let Some((id, url, agent)) = create_rx.next().await {
                    cx.background_executor().timer(std::time::Duration::from_millis(30)).await; // biarkan frame peminta selesai
                    let result = match parent.get() {
                        Some(h) => create_view(&ParentWindow(h), &id, &url, agent, tx.clone()),
                        None => Err("jendela induk belum diketahui".to_string()),
                    };
                    creating.borrow_mut().remove(&id);
                    let _ = this.update(cx, |s, cx| {
                        match result {
                            // tab sudah ditutup selama pembuatan: webview dibuang (drop)
                            Ok(v) if s.tabs.iter().any(|t| t.id == id) => {
                                s.views.borrow_mut().insert(id.clone(), v);
                                s.cap_live_views(cx);
                            }
                            Ok(_) => {}
                            Err(e) => {
                                eprintln!("webview gagal: {e}");
                                if !s.system_fallback {
                                    s.system_fallback = true;
                                    if !url.is_empty() {
                                        cx.open_url(&url);
                                    }
                                }
                            }
                        }
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        Self { tabs: vec![Tab { id: "b1".into(), url: HOME_URL.into(), agent: false, owner: String::new() }], active: "b1".into(), address, views, low: Default::default(), loading: HashMap::new(), load_at: HashMap::new(), favicons: HashMap::new(), fav_tx, panel_w: Default::default(), error: None, system_fallback: false, shown: false, snap: Default::default(), trash: Default::default(), snap_raw: Default::default(), snap_busy: Default::default(), visible_now: Default::default(), hidden_at: None, parked: false, dev: dev::RESPONSIVE.into(), vw: 0, vh: 0, zoom: "fit".into(), dev_w, dev_h, show_device_bar: false, ua_applied: Default::default(), zoomed: Default::default(), rgn: Default::default(), geo: Default::default(), last_agent: None, create_tx, creating, parent }
    }

    /// Ukuran viewport simulasi (None = responsif).
    fn emulated(&self) -> Option<(u32, u32)> {
        (self.dev != dev::RESPONSIVE).then_some((self.vw, self.vh))
    }

    fn set_device(&mut self, key: &str, cx: &mut Context<Self>) {
        self.dev = key.to_string();
        if let Some(d) = dev::find(key) {
            (self.vw, self.vh) = (d.w, d.h);
        } else if key == dev::CUSTOM && self.vw == 0 {
            (self.vw, self.vh) = (390, 844);
        }
        let (w, h) = (self.vw, self.vh);
        self.dev_w.update(cx, |a, cx| a.set_text(if w > 0 { w.to_string() } else { String::new() }, cx));
        self.dev_h.update(cx, |a, cx| a.set_text(if h > 0 { h.to_string() } else { String::new() }, cx));
        self.sync_emulation();
        cx.notify();
    }

    /// Enter pada kolom lebar/tinggi: ukuran bebas (menjadi templat "kustom").
    fn apply_dims(&mut self, cx: &mut Context<Self>) {
        let (Some(w), Some(h)) = (dev::parse_dim(&self.dev_w.read(cx).text()), dev::parse_dim(&self.dev_h.read(cx).text())) else { return };
        (self.vw, self.vh) = (w, h);
        // Mengubah ukuran templat menjadikannya "kustom" (UA templat tetap dipakai).
        if self.dev == dev::RESPONSIVE {
            self.dev = dev::CUSTOM.into();
        }
        self.dev_w.update(cx, |a, cx| a.set_text(w.to_string(), cx));
        self.dev_h.update(cx, |a, cx| a.set_text(h.to_string(), cx));
        cx.notify();
    }

    fn rotate(&mut self, cx: &mut Context<Self>) {
        if self.emulated().is_none() {
            return;
        }
        (self.vw, self.vh) = (self.vh, self.vw);
        let (w, h) = (self.vw, self.vh);
        self.dev_w.update(cx, |a, cx| a.set_text(w.to_string(), cx));
        self.dev_h.update(cx, |a, cx| a.set_text(h.to_string(), cx));
        cx.notify();
    }

    /// Terapkan UA + sentuhan perangkat ke webview yang UA-nya belum sama (dipanggil saat ganti perangkat dan berkala).
    /// Halaman dimuat ulang setelah UA berubah agar server melayani versi seluler/desktop.
    fn sync_emulation(&mut self) {
        let ua = dev::find(&self.dev).and_then(dev::user_agent).unwrap_or("");
        let ids: Vec<String> = self.views.borrow().keys().cloned().collect();
        for id in ids {
            let prev = self.ua_applied.borrow().get(&id).cloned();
            if prev.as_deref().unwrap_or("") == ua {
                self.ua_applied.borrow_mut().insert(id, ua.to_string()); // sama dengan bawaan/terakhir: tak perlu CDP
                continue;
            }
            self.ua_applied.borrow_mut().insert(id.clone(), ua.to_string());
            let params = serde_json::json!({ "userAgent": ua }).to_string();
            let touch = serde_json::json!({ "enabled": !ua.is_empty() }).to_string();
            let _ = self.cdp_call(&id, "Emulation.setTouchEmulationEnabled", &touch, |_| {});
            let views = self.views.clone();
            let id2 = id.clone();
            let _ = self.cdp_call(&id, "Emulation.setUserAgentOverride", &params, move |_| {
                if let Some(v) = views.borrow().get(&id2) {
                    let _ = v.evaluate_script("location.reload()");
                }
            });
        }
    }

    /// Agent sedang memakai browser: aksi browser < 30 dtk lalu, atau sesi pemilik tab agent masih bekerja (model bisa
    /// berpikir lama di antara aksi; membuang webview-nya menghapus login/form dan ref snapshot).
    fn agent_working(&self, cx: &gpui::App) -> bool {
        if super::browser_agent::recently_active() {
            return true;
        }
        let Some(chat) = crate::core::chat_store::ChatStore::try_global(cx) else { return false };
        let chat = chat.read(cx);
        self.tabs.iter().filter(|t| t.agent && !t.owner.is_empty()).any(|t| chat.sessions.get(&t.owner).is_some_and(|s| s.busy()) || crate::core::acp::host().busy(&t.owner))
    }

    /// Batasi webview hidup: tiap tab WebView2 punya proses renderer sendiri (±50–150 MB). Tab non-aktif yang paling
    /// awal dibuka dibuang lebih dulu (URL tetap; dibuat ulang saat tab dibuka lagi). Tab agent dipertahankan selama
    /// agent bekerja.
    fn cap_live_views(&mut self, cx: &mut Context<Self>) {
        let max = if crate::core::memguard::under_pressure() { 1 } else { MAX_LIVE_VIEWS };
        let keep_agent = self.agent_working(cx);
        let dead: Vec<wry::WebView> = {
            let mut views = self.views.borrow_mut();
            if views.len() <= max {
                return;
            }
            let n = views.len() - max;
            let victims: Vec<String> = self
                .tabs
                .iter()
                .filter(|t| t.id != self.active && views.contains_key(&t.id) && !(keep_agent && t.agent))
                .map(|t| t.id.clone())
                .take(n)
                .collect();
            victims.iter().filter_map(|id| {
                self.low.borrow_mut().remove(id);
                self.loading.remove(id);
                views.remove(id)
            }).collect()
        };
        if dead.is_empty() {
            return;
        }
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
            drop(dead);
        })
        .detach();
        cx.notify();
    }

    /// Buang semua webview bila panel sudah lama disembunyikan. Tab, URL, dan tangkapan terakhir tetap ada; saat panel
    /// dibuka lagi, canvas membuat ulang webview tab aktif dari URL tersimpan (yang hilang hanya state halaman).
    fn drop_idle_views(&mut self, cx: &mut Context<Self>) {
        if self.views.borrow().is_empty() {
            return;
        }
        // Toleransi mengikuti "Tidurkan engine" (maks. 3 menit untuk panel tersembunyi).
        let tol = crate::core::services::sleep_after(crate::core::settings::SettingsStore::global(cx).read(cx));
        let hidden_tol = tol.map_or(IDLE_DROP, |d| d.min(IDLE_DROP));
        let agent_busy = self.agent_working(cx);
        let hidden_tol = if crate::core::memguard::under_pressure() && !agent_busy { std::time::Duration::ZERO } else { hidden_tol };
        let hidden_idle = !self.shown && self.hidden_at.is_some_and(|t| t.elapsed() >= hidden_tol);
        self.cap_live_views(cx);
        // Panel tampil tetapi pengguna menganggur (dan agent browser tidak aktif): parkir sampai ada aktivitas lagi.
        let user_idle = self.shown
            && tol.is_some_and(|d| crate::core::services::idle_for_cx(cx) >= d)
            && !super::browser_agent::recently_active();
        if !hidden_idle && !user_idle {
            return;
        }
        if user_idle {
            self.parked = true;
        }
        let dead: Vec<_> = self.views.borrow_mut().drain().map(|(_, v)| v).collect();
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
            drop(dead);
        })
        .detach();
        self.low.borrow_mut().clear();
        self.loading.clear();
        self.visible_now.set(false);
        cx.notify();
    }

    /// Sembunyikan semua webview (panel lain dipilih / panel ditutup).
    pub fn hide_all(&mut self) {
        self.shown = false;
        crate::ui::toast::clear_avoid_right();
        self.hidden_at.get_or_insert_with(std::time::Instant::now);
        for (k, v) in self.views.borrow().iter() {
            let _ = v.set_visible(false);
            set_mem_level(&self.low, k, v, true);
        }
    }

    fn clear_snap(&mut self) {
        if let Some((_, old)) = self.snap.borrow_mut().take() {
            self.trash.borrow_mut().push(old);
        }
    }

    /// Dipanggil berkala oleh Root (~2 dtk): terapkan hasil capture sebelumnya, lalu minta yang baru bila webview tampil.
    pub fn capture_snapshot(&mut self, cx: &mut Context<Self>) {
        self.sync_emulation();
        if let Some((id, bytes)) = self.snap_raw.borrow_mut().take() {
            if let Some(img) = decode_snapshot(&bytes) {
                if let Some((_, old)) = self.snap.borrow_mut().replace((id, Arc::new(img))) {
                    self.trash.borrow_mut().push(old);
                }
                cx.notify();
            }
            self.snap_busy.set(None);
        }
        if !self.shown || !self.visible_now.get() || self.loading.get(&self.active).copied().unwrap_or(false) {
            return;
        }
        if self.snap_busy.get().is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(5)) {
            return;
        }
        let (id, raw) = (self.active.clone(), self.snap_raw.clone());
        let id2 = id.clone();
        self.snap_busy.set(Some(std::time::Instant::now()));
        let r = self.cdp_call(&id, "Page.captureScreenshot", r#"{"format":"jpeg","quality":85}"#, move |s| {
            use base64::Engine;
            if s.starts_with("ERR") {
                return;
            }
            let b64 = serde_json::from_str::<serde_json::Value>(&s).ok().and_then(|v| v["data"].as_str().map(str::to_string));
            if let Some(bytes) = b64.and_then(|b| base64::engine::general_purpose::STANDARD.decode(b).ok()) {
                *raw.borrow_mut() = Some((id2, bytes));
            }
        });
        if r.is_err() {
            self.snap_busy.set(None);
        }
    }

    /// Ambil tangkapan segera (mis. sebelum dropdown menyembunyikan webview) dan terapkan hasilnya ~0,35 dtk kemudian,
    /// tanpa menunggu tick 2 dtk; supaya layar perangkat tidak kosong selama menu terbuka.
    fn capture_soon(&mut self, cx: &mut Context<Self>) {
        self.snap_busy.set(None);
        self.capture_snapshot(cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(350)).await;
            let _ = this.update(cx, |s, cx| s.capture_snapshot(cx));
        })
        .detach();
    }

    pub fn go(&mut self, raw: String, cx: &mut Context<Self>) {
        let i = cx.global::<I18n>().clone();
        match normalize_browser_url(&raw) {
            Ok(url) => {
                if self.tabs.is_empty() {
                    self.add(cx);
                }
                self.error = None;
                self.clear_snap();
                let id = self.active.clone();
                if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                    t.url = url.clone();
                }
                self.address.update(cx, |a, cx| a.set_text(url.clone(), cx));
                if self.system_fallback {
                    cx.open_url(&url);
                } else if let Some(v) = self.views.borrow().get(&id) {
                    let _ = v.load_url(&url);
                }
            }
            Err(e) => self.error = Some(format!("{} ({e})", i.t("br.badUrl"))),
        }
        cx.notify();
    }

    fn select(&mut self, id: String, cx: &mut Context<Self>) {
        self.active = id.clone();
        if self.is_agent_tab(&id) {
            self.last_agent = Some(id.clone());
        }
        self.error = None;
        let url = self.tabs.iter().find(|t| t.id == id).map(|t| t.url.clone()).unwrap_or_default();
        self.address.update(cx, |a, cx| a.set_text(url, cx));
        for (k, v) in self.views.borrow().iter() {
            if *k != id {
                let _ = v.set_visible(false);
                set_mem_level(&self.low, k, v, true);
            }
        }
        cx.notify();
    }

    /// Jumlah tab → lencana rel (satu tab kosong bawaan tidak dihitung).
    fn publish_count(&self, cx: &mut Context<Self>) {
        let n = if self.tabs.len() == 1 && self.tabs[0].url == HOME_URL { 0 } else { self.tabs.len() };
        super::layout::set_rail_counts(cx, |c| c.browser = n);
    }

    fn add(&mut self, cx: &mut Context<Self>) {
        if self.tabs.len() >= MAX_BROWSER_TABS {
            return;
        }
        let id = next_id(&self.tabs);
        self.tabs.push(Tab { id: id.clone(), url: HOME_URL.into(), agent: false, owner: String::new() });
        self.publish_count(cx);
        self.select(id, cx);
    }

    fn close(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(i) = self.tabs.iter().position(|t| t.id == id) else { return };
        self.tabs.remove(i);
        self.favicons.remove(&id);
        self.load_at.remove(&id);
        // Membuang WebView2 memompa pesan Windows; di dalam handler klik itu menjalankan tugas async lain saat `App`
        // masih dipinjam (panik/crash). Jadi webview dibuang belakangan, di luar proses gambar/event.
        let dead = self.views.borrow_mut().remove(&id);
        if let Some(v) = dead {
            cx.spawn(async move |_, cx| {
                cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
                drop(v);
            })
            .detach();
        }
        self.low.borrow_mut().remove(&id);
        self.ua_applied.borrow_mut().remove(&id);
        self.zoomed.borrow_mut().remove(&id);
        self.rgn.borrow_mut().remove(&id);
        if self.last_agent.as_deref() == Some(id.as_str()) {
            self.last_agent = self.tabs.iter().rev().find(|t| t.agent).map(|t| t.id.clone());
        }
        self.publish_count(cx);
        if self.active == id {
            // Tanpa tab tersisa: panel menampilkan keadaan kosong (tab baru lewat tombol +).
            let next = self.tabs.get(i.min(self.tabs.len().saturating_sub(1))).map(|t| t.id.clone());
            match next {
                Some(n) => self.select(n, cx),
                None => {
                    self.active = String::new();
                    self.error = None;
                    self.clear_snap();
                    self.address.update(cx, |a, cx| a.set_text(String::new(), cx));
                }
            }
        }
        cx.notify();
    }

    // ---- kendali agent (browser_agent.rs) ----

    /// Apakah tab dengan `id` adalah tab milik agent (profil terpisah).
    pub fn is_agent_tab(&self, id: &str) -> bool {
        self.tabs.iter().any(|t| t.id == id && t.agent)
    }

    /// Apakah webview tab aktif sedang benar-benar tampil di layar (tidak tertutup overlay/panel lain).
    #[allow(dead_code)]
    pub fn is_visible_now(&self) -> bool {
        self.visible_now.get()
    }

    /// Tab Agent milik sesi yang sedang beraksi ([`agent_owner`]).
    pub fn is_own_agent_tab(&self, id: &str) -> bool {
        let me = agent_owner();
        self.tabs.iter().any(|t| t.id == id && t.agent && t.owner == me)
    }

    /// Jumlah tab Agent milik sesi yang sedang beraksi.
    pub fn agent_tab_count(&self) -> usize {
        let me = agent_owner();
        self.tabs.iter().filter(|t| t.agent && t.owner == me).count()
    }

    /// Tab Agent sesi ini: tab aktif bila miliknya, lalu tab Agent terakhir yang dipakai, lalu tab Agent terbarunya.
    pub fn agent_tab_id(&self) -> Option<String> {
        if self.is_own_agent_tab(&self.active) {
            return Some(self.active.clone());
        }
        if let Some(id) = self.last_agent.as_deref().filter(|id| self.is_own_agent_tab(id)) {
            return Some(id.to_string());
        }
        let me = agent_owner();
        self.tabs.iter().rev().find(|t| t.agent && t.owner == me).map(|t| t.id.clone())
    }

    /// (url, sedang memuat, webview sudah dibuat) untuk satu tab.
    pub fn tab_state(&self, id: &str) -> (String, bool, bool) {
        let url = self.tabs.iter().find(|t| t.id == id).map(|t| t.url.clone()).unwrap_or_default();
        (url, self.loading.get(id).copied().unwrap_or(false), self.views.borrow().contains_key(id))
    }

    /// Faktor zoom WebView2 aktif pada tab (1.0 bila belum diubah).
    pub fn tab_zoom(&self, id: &str) -> f64 {
        self.zoomed.borrow().get(id).copied().unwrap_or(1.0)
    }

    /// (id, url, milik agent, aktif). Tab Agent milik sesi lain disembunyikan.
    pub fn tab_list(&self) -> Vec<(String, String, bool, bool)> {
        let me = agent_owner();
        self.tabs.iter().filter(|t| !t.agent || t.owner == me).map(|t| (t.id.clone(), t.url.clone(), t.agent, t.id == self.active)).collect()
    }

    /// Buka tab Agent baru dengan `url` (maks `MAX_AGENT_TABS` per sesi, berbagi profil agent yang sama) dan jadikan aktif.
    pub fn agent_open_tab(&mut self, url: String, cx: &mut Context<Self>) -> Result<String, String> {
        if self.agent_tab_count() >= MAX_AGENT_TABS {
            return Err(format!("Batas {MAX_AGENT_TABS} tab Agent untuk sesi ini sudah tercapai; tutup salah satu tab Agent sesi ini dulu."));
        }
        if self.tabs.len() >= MAX_BROWSER_TABS {
            return Err("Tab browser sudah penuh; tutup satu tab lalu ulangi.".into());
        }
        let id = next_id(&self.tabs);
        self.tabs.push(Tab { id: id.clone(), url: url.clone(), agent: true, owner: agent_owner() });
        self.publish_count(cx);
        self.select(id.clone(), cx);
        self.error = None;
        self.clear_snap();
        self.loading.insert(id.clone(), true);
        self.address.update(cx, |a, cx| a.set_text(url, cx));
        cx.notify();
        Ok(id)
    }

    /// Pilih tab milik agent (tab pengguna ditolak).
    pub fn agent_select_tab(&mut self, id: &str, cx: &mut Context<Self>) -> Result<String, String> {
        let Some(tab) = self.tabs.iter().find(|t| t.id == id) else {
            return Err(format!("Tab \"{id}\" tidak ditemukan."));
        };
        if !tab.agent {
            return Err(format!("Tab \"{id}\" milik pengguna dan tidak boleh disentuh agent."));
        }
        if tab.owner != agent_owner() {
            return Err(format!("Tab \"{id}\" milik sesi lain; pakai tab Agent sesi ini (open/navigate)."));
        }
        let url = tab.url.clone();
        self.select(id.to_string(), cx);
        Ok(url)
    }

    /// Tutup tab milik agent (tab pengguna ditolak).
    pub fn agent_close_tab(&mut self, id: &str, cx: &mut Context<Self>) -> Result<(), String> {
        let Some(tab) = self.tabs.iter().find(|t| t.id == id) else {
            return Err(format!("Tab \"{id}\" tidak ditemukan."));
        };
        if !tab.agent {
            return Err(format!("Tab \"{id}\" milik pengguna dan tidak boleh ditutup agent."));
        }
        if tab.owner != agent_owner() {
            return Err(format!("Tab \"{id}\" milik sesi lain dan tidak boleh ditutup."));
        }
        self.close(id.to_string(), cx);
        Ok(())
    }

    /// Buka `url` di tab Agent aktif (dibuat bila belum ada) dan jadikan aktif. URL harus sudah lolos izin domain.
    #[allow(dead_code)]
    pub fn agent_navigate(&mut self, url: String, cx: &mut Context<Self>) -> Result<String, String> {
        self.agent_navigate_in(None, url, cx)
    }

    /// Buka `url` di tab Agent tertentu (`Some(id)`) atau tab Agent aktif (`None`). Tab pengguna ditolak.
    pub fn agent_navigate_in(&mut self, target_tab: Option<&str>, url: String, cx: &mut Context<Self>) -> Result<String, String> {
        let id = match target_tab {
            Some(tid) => {
                let Some(tab) = self.tabs.iter().find(|t| t.id == tid) else {
                    return Err(format!("Tab \"{tid}\" tidak ditemukan."));
                };
                if !tab.agent {
                    return Err(format!("Tab \"{tid}\" milik pengguna dan tidak boleh dinavigasi agent."));
                }
                if tab.owner != agent_owner() {
                    return Err(format!("Tab \"{tid}\" milik sesi lain; pakai tab Agent sesi ini."));
                }
                tid.to_string()
            }
            None => match self.agent_tab_id() {
                Some(id) => id,
                None => {
                    if self.tabs.len() >= MAX_BROWSER_TABS {
                        return Err("Tab browser sudah penuh; tutup satu tab lalu ulangi.".into());
                    }
                    let id = next_id(&self.tabs);
                    self.tabs.push(Tab { id: id.clone(), url: String::new(), agent: true, owner: agent_owner() });
                    self.publish_count(cx);
                    id
                }
            },
        };
        self.select(id.clone(), cx);
        self.error = None;
        self.clear_snap();
        self.loading.insert(id.clone(), true);
        if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
            t.url = url.clone();
        }
        self.address.update(cx, |a, cx| a.set_text(url.clone(), cx));
        if let Some(v) = self.views.borrow().get(&id) {
            let _ = v.load_url(&url);
        }
        cx.notify();
        Ok(id)
    }

    /// Catat mulai/selesai muat; saat selesai di host baru, minta URL favicon dari halaman lalu unduh di latar.
    fn mark_load(&mut self, id: &str, done: bool, url: &str) {
        let now = std::time::Instant::now();
        let e = self.load_at.entry(id.to_string()).or_insert((now, None));
        if done {
            e.1 = Some(now);
        } else if e.1.is_some() {
            *e = (now, None);
        }
        let host = tab_label(url);
        if !done || host.is_empty() || !url.starts_with("http") || self.favicons.get(id).is_some_and(|f| f.0 == host) {
            return;
        }
        self.favicons.insert(id.to_string(), (host.clone(), None));
        let fallback = format!("{}/favicon.ico", origin_of(url));
        let js = r#"(()=>{const l=[...document.querySelectorAll('link[rel~="icon"],link[rel="apple-touch-icon"]')].map(x=>x.href).filter(h=>/^https?:/.test(h));return l.find(h=>!/\.svg(\?|$)/.test(h))||l[0]||''})()"#;
        let tx = self.fav_tx.clone();
        let r = self.eval_cb(id, js, {
            let (tx, id, host, fallback) = (tx.clone(), id.to_string(), host.clone(), fallback.clone());
            move |res| {
                let href = serde_json::from_str::<String>(&res).ok().filter(|h| h.starts_with("http")).unwrap_or_else(|| fallback.clone());
                let _ = tx.unbounded_send((id.clone(), host.clone(), href));
            }
        });
        if r.is_err() {
            let _ = tx.unbounded_send((id.to_string(), host, fallback));
        }
    }

    /// Fraksi bilah progres tab aktif (perkiraan: mendekati 90% selama muat, 100% sesaat setelah selesai); None = sembunyi.
    fn progress(&self) -> Option<f32> {
        let (start, end) = self.load_at.get(&self.active)?;
        match end {
            None => Some(progress_frac(start.elapsed().as_secs_f32())),
            Some(e) if e.elapsed().as_millis() < 300 => Some(1.),
            Some(_) => None,
        }
    }

    /// Jalankan JS di tab dan kirim hasilnya (JSON) ke `cb` (dipanggil di thread UI).
    pub fn eval_cb(&self, id: &str, js: &str, cb: impl Fn(String) + Send + 'static) -> Result<(), String> {
        let views = self.views.borrow();
        let v = views.get(id).ok_or("tab belum punya webview (panel Browser harus tampil)")?;
        v.evaluate_script_with_callback(js, cb).map_err(|e| e.to_string())
    }

    /// Panggil satu metode Chrome DevTools Protocol lewat WebView2; hasil (JSON) atau "ERR ..." dikirim ke `done`.
    #[cfg(windows)]
    pub fn cdp_call(&self, id: &str, method: &str, params: &str, done: impl FnOnce(String) + 'static) -> Result<(), String> {
        use webview2_com::CallDevToolsProtocolMethodCompletedHandler;
        use windows62::core::PCWSTR;
        use wry::WebViewExtWindows;
        let views = self.views.borrow();
        let v = views.get(id).ok_or("tab belum punya webview (panel Browser harus tampil)")?;
        let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
        let (m, p) = (wide(method), wide(params));
        unsafe {
            let core = v.controller().CoreWebView2().map_err(|e| format!("CoreWebView2: {e}"))?;
            let h = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |e, r| {
                done(match e {
                    Ok(()) => r,
                    Err(e) => format!("ERR {e}"),
                });
                Ok(())
            }));
            core.CallDevToolsProtocolMethod(PCWSTR(m.as_ptr()), PCWSTR(p.as_ptr()), &h).map_err(|e| format!("CDP: {e}"))
        }
    }
    #[cfg(not(windows))]
    pub fn cdp_call(&self, _id: &str, _method: &str, _params: &str, _done: impl FnOnce(String) + 'static) -> Result<(), String> {
        Err("CDP hanya tersedia di Windows (WebView2)".into())
    }

    fn script(&self, js: &str) {
        if let Some(v) = self.views.borrow().get(&self.active) {
            let _ = v.evaluate_script(js);
        }
    }
}

/// Permintaan mengembalikan fokus keyboard Win32 dari webview ke jendela GPUI (dipakai sekali oleh canvas berikutnya).
static RELEASE_FOCUS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Panggil saat input GPUI (mis. composer) difokuskan: webview anak memegang fokus Win32 sehingga ketikan masuk ke
/// halaman (mis. kotak cari Google), bukan ke GPUI.
/// Mengembalikan `true` bila ada webview yang sedang tampil (hanya itu yang perlu frame baru untuk melepas fokus);
/// tanpa webview, pemanggil tidak perlu `window.refresh()` (yang membatalkan cache view).
pub fn release_webview_focus() -> bool {
    let shown = WEBVIEW_SHOWN.load(std::sync::atomic::Ordering::Relaxed);
    if shown {
        RELEASE_FOCUS.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    shown
}
/// Diperbarui tiap paint panel Browser; basi `true` saat panel tersembunyi = aman (hanya refresh ekstra).
static WEBVIEW_SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Bulatkan sudut jendela anak webview (SetWindowRgn); `radius` logis, 0 = hapus region (persegi). Hanya Windows.
#[cfg(windows)]
fn round_view(v: &wry::WebView, w: f64, h: f64, radius: f32, sf: f32) {
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
    use wry::WebViewExtWindows;
    let mut parent = windows62::Win32::Foundation::HWND::default();
    if unsafe { v.controller().ParentWindow(&mut parent) }.is_err() {
        return;
    }
    let hwnd = parent.0 as *mut core::ffi::c_void;
    let (wp, hp) = ((w * sf as f64).round() as i32, (h * sf as f64).round() as i32);
    let d = (radius * sf * 2.).round() as i32;
    let apply = |win: *mut core::ffi::c_void| unsafe {
        if radius <= 0. {
            SetWindowRgn(win, core::ptr::null_mut(), 1);
        } else {
            let rgn = CreateRoundRectRgn(0, 0, wp + 1, hp + 1, d, d);
            SetWindowRgn(win, rgn, 1); // jendela mengambil alih region (region baru per jendela)
        }
    };
    apply(hwnd);
    // Isi WebView2 digambar di jendela anak (Chrome_WidgetWin_*) yang dibuat belakangan; region induk tidak selalu
    // memotongnya, jadi setiap anak langsung ikut dibulatkan (anak menempel di (0,0) selebar induk).
    for c in child_windows(hwnd) {
        apply(c);
    }
}
#[cfg(not(windows))]
fn round_view(_: &wry::WebView, _: f64, _: f64, _: f32, _: f32) {}

/// Jendela anak langsung dari `hwnd`.
#[cfg(windows)]
fn child_windows(hwnd: *mut core::ffi::c_void) -> Vec<*mut core::ffi::c_void> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindow, GW_CHILD, GW_HWNDNEXT};
    let mut out = vec![];
    // SAFETY: hanya membaca hierarki jendela milik proses ini.
    // Semua turunan (anak, cucu, …): isi WebView2 berada beberapa tingkat di bawah jendela pembungkus.
    let mut stack = vec![hwnd];
    while let Some(p) = stack.pop() {
        let mut c = unsafe { GetWindow(p, GW_CHILD) };
        while !c.is_null() && out.len() < 32 {
            out.push(c);
            stack.push(c);
            c = unsafe { GetWindow(c, GW_HWNDNEXT) };
        }
    }
    out
}

/// Jumlah jendela anak webview: berubah saat WebView2 selesai membuat jendela isinya → region perlu dipasang ulang.
#[cfg(windows)]
fn child_count(v: &wry::WebView) -> usize {
    use wry::WebViewExtWindows;
    let mut parent = windows62::Win32::Foundation::HWND::default();
    if unsafe { v.controller().ParentWindow(&mut parent) }.is_err() {
        return 0;
    }
    child_windows(parent.0 as *mut core::ffi::c_void).len()
}
#[cfg(not(windows))]
fn child_count(_: &wry::WebView) -> usize {
    0
}

/// HWND jendela GPUI yang disalin dari canvas supaya webview bisa dibuat di luar proses gambar.
struct ParentWindow(raw_window_handle::RawWindowHandle);
impl raw_window_handle::HasWindowHandle for ParentWindow {
    fn window_handle(&self) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        // SAFETY: handle berasal dari jendela GPUI yang hidup selama aplikasi berjalan.
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(self.0) })
    }
}

/// Permintaan membuat webview: (id tab, URL, tab agen).
type CreateReq = (String, String, bool);

/// Buat webview tab sebagai anak jendela GPUI.
fn create_view(window: &impl raw_window_handle::HasWindowHandle, id: &str, url: &str, agent: bool, tx: futures::channel::mpsc::UnboundedSender<(String, String, bool)>) -> Result<wry::WebView, String> {
    let (id1, tx1) = (id.to_string(), tx.clone());
    // Profil agen terpisah dari tab pengguna (tanpa login pengguna). WebContext dibuat SEKALI per proses (sebelumnya
    // di-leak tiap view agen dibuat) dan hanya dipinjam selama build di thread UI.
    thread_local! {
        static AGENT_CTX: RefCell<Option<wry::WebContext>> = const { RefCell::new(None) };
    }
    fn finish<'a>(b: wry::WebViewBuilder<'a>, url: &str, id1: String, tx1: futures::channel::mpsc::UnboundedSender<(String, String, bool)>) -> wry::WebViewBuilder<'a> {
        b.with_url(url)
            .with_initialization_script(SCROLLBAR_JS)
            .with_focused(false)
            .with_on_page_load_handler(move |ev, u| {
                let done = matches!(ev, wry::PageLoadEvent::Finished);
                let _ = tx1.unbounded_send((id1.clone(), u, done));
            })
            .with_new_window_req_handler(|_u, _features| wry::NewWindowResponse::Deny)
    }
    if agent {
        AGENT_CTX.with(|c| {
            let mut c = c.borrow_mut();
            let ctx = c.get_or_insert_with(|| {
                let dir = crate::core::services::app_data_dir().join("browser-agent").join("profile");
                wry::WebContext::new(Some(dir))
            });
            let b = wry::WebViewBuilder::new_with_web_context(ctx)
                .with_initialization_script(super::browser_agent::SNAPSHOT_JS)
                .with_navigation_handler(|u| super::browser_agent::nav_ok(&u))
                .with_download_started_handler(|_, _| false);
            finish(b, url, id1, tx1).build_as_child(window).map_err(|e| e.to_string())
        })
    } else {
        finish(wry::WebViewBuilder::new(), url, id1, tx1).build_as_child(window).map_err(|e| e.to_string())
    }
}

/// Skrip lapisan sudut bulat: elemen tetap selebar viewport, tembus klik, dengan bayangan lebar berwarna bingkai di
/// luar sudut bulatnya. `radius` dalam piksel CSS; 0 = lapisan dihapus.
fn corner_js(radius: f64, color: &str) -> String {
    format!(
        r#"(() => {{
  const id = '__zandor_corner';
  let el = document.getElementById(id);
  const sid = '__zandor_corner_sb';
  let sb = document.getElementById(sid);
  if ({radius} <= 0) {{ window.__zandorCornerOn = false; if (el) el.remove(); if (sb) sb.remove(); return; }}
  window.__zandorCornerOn = true;
  // Mode perangkat: scrollbar utama halaman disembunyikan (seperti HP/tablet sungguhan); halaman tetap bisa digulir.
  // Tanpa ini trek scrollbar berada di luar lapisan sudut dan tampak sebagai strip di tepi kanan.
  if (!sb) {{ sb = document.createElement('style'); sb.id = sid; sb.textContent = 'html{{scrollbar-width:none !important}}html::-webkit-scrollbar{{display:none !important}}'; (document.head || document.documentElement).appendChild(sb); }}
  if (!el) {{ el = document.createElement('div'); el.id = id; }}
  el.style.cssText = 'all:initial;position:fixed;top:0;left:0;right:0;bottom:0;pointer-events:none;z-index:2147483647;border-radius:{radius:.1}px;box-shadow:0 0 0 {spread:.1}px {color};';
  // Ditempel di <html> (bukan <body> yang bisa diganti halaman SPA) dan dipasang lagi bila dihapus / tergeser ke depan.
  const put = () => {{ const r = document.documentElement; if (r && r.lastElementChild !== el) r.appendChild(el); }};
  put();
  if (!window.__zandorCornerObs) {{
    window.__zandorCornerObs = new MutationObserver(() => {{ if (window.__zandorCornerOn && document.documentElement.lastElementChild !== el) put(); }});
    window.__zandorCornerObs.observe(document.documentElement, {{ childList: true }});
  }}
}})();"#,
        spread = radius * 2. + 2.
    )
}

/// Scrollbar halaman web yang tipis dan modern (tanpa tombol panah, trek transparan, thumb membulat yang menebal
/// saat di-hover) menggantikan scrollbar klasik Windows. Gaya halaman sendiri tetap menang bila lebih spesifik.
const SCROLLBAR_JS: &str = r#"(() => {
  // Gaya Zandor: tipis, tanpa panah, trek transparan, thumb abu netral. `scrollbar-color` (standar) dipaksa karena
  // Chromium mengabaikan ::-webkit-scrollbar begitu halaman memakai properti standar itu.
  const css = `
    html, body, * { scrollbar-width: thin !important; scrollbar-color: rgba(140,140,140,.45) transparent !important; }
  `;
  const add = () => {
    if (document.getElementById('__zandor_scrollbar')) return;
    const s = document.createElement('style');
    s.id = '__zandor_scrollbar';
    s.textContent = css;
    (document.head || document.documentElement).appendChild(s);
  };
  if (document.documentElement) add(); else document.addEventListener('DOMContentLoaded', add, { once: true });
})();"#;

impl Render for BrowserPanel {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        self.shown = true;
        self.hidden_at = None;
        // Tab ringkas (favicon saja) bila semua tab berjudul tidak muat di lebar panel.
        let (pw, rs) = (self.panel_w.get(), f32::from(w.rem_size()));
        let compact = pw > 0. && (self.tabs.len() as f32 * 8. + 3.) * rs > pw;
        let mut tabs = div().flex().items_center().gap(t.space(1)).px(t.space(2)).py(t.space(1)).overflow_hidden().border_b_1().border_color(t.colors.border_soft);
        for tab in &self.tabs {
            let title = Some(tab_label(&tab.url)).filter(|s| !s.is_empty()).unwrap_or_else(|| i.t("br.newTab"));
            // Label aksesibel tetap menyebut "Agent"; tampilan memakai badge kecil di depan judul.
            let owner = tab.agent.then(|| owner_title(&tab.owner, &i, cx));
            let label = match &owner {
                Some(o) => i.tp("br.agentTabOf", &[("chat", o), ("title", &title)]),
                None => title.clone(),
            };
            let active = tab.id == self.active;
            let (id1, id2) = (tab.id.clone(), tab.id.clone());
            let fav = match self.favicons.get(&tab.id).and_then(|f| f.1.clone()) {
                Some(img) => gpui::img(gpui::ImageSource::Image(img)).size(t.rem(1.)).flex_none().into_any_element(),
                None => div().flex_none().child(icon("globe").size(IconSize::Sm)).into_any_element(),
            };
            let show_close = !compact || active;
            tabs = tabs.child(
                div()
                    .id(SharedString::from(format!("brt-{}", tab.id)))
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .when(!compact, |d| d.max_w(t.rem(10.)))
                    .when(compact, |d| d.flex_none())
                    .pl(t.space(2))
                    .when(!show_close, |d| d.pr(t.space(2)).py(t.space(1)))
                    .when(compact || tab.agent, |d| d.tooltip(crate::ui::tooltip::text_tooltip(label.clone().into())))
                    .rounded(t.rem(rem::RADIUS_MD))
                    .cursor_pointer()
                    .small(&t)
                    .when(active, |d| d.bg(t.colors.active).text_color(t.colors.fg))
                    .when(!active, |d| d.text_color(t.colors.fg_muted).hover(|s| s.bg(t.colors.hover)))
                    .on_click(cx.listener(move |s, _, _, cx| s.select(id1.clone(), cx)))
                    // Tab agent: ikon bot menggantikan favicon (nama chat pemiliknya ada di tooltip).
                    .child(if tab.agent { div().flex_none().child(icon("bot").size(IconSize::Sm)).into_any_element() } else { fav })
                    .when(!compact, |d| d.child(div().min_w_0().pl(t.space(1)).truncate().child(title.clone())))
                    .when(show_close, |d| d.child(icon_button(SharedString::from(format!("brx-{}", tab.id)), "close", i.tp("br.closeTab", &[("title", &label)])).size(ControlSize::Sm).on_click(cx.listener(move |s, _, _, cx| {
                        cx.stop_propagation();
                        s.close(id2.clone(), cx);
                    })))),
            );
        }
        tabs = tabs.child(
            icon_button("br-new", "plus", i.t("br.newTabAction"))
                .size(ControlSize::Sm)
                .disabled(self.tabs.len() >= MAX_BROWSER_TABS)
                .on_click(cx.listener(|s, _, _, cx| s.add(cx))),
        );
        let emu = self.emulated();
        let cur_url = self.tabs.iter().find(|x| x.id == self.active).map(|x| x.url.clone()).unwrap_or_default();
        let ext = cur_url.clone();
        let bar = div()
            .flex()
            .items_center()
            .gap(t.space(1))
            .px(t.space(2))
            .py(t.space(1))
            .border_b_1()
            .border_color(t.colors.border_soft)
            .child(icon_button("br-back", "arrow_left", i.t("br.back")).size(ControlSize::Sm).on_click(cx.listener(|s, _, _, _| s.script("history.back()"))))
            .child(icon_button("br-fwd", "arrow_right", i.t("br.forward")).size(ControlSize::Sm).on_click(cx.listener(|s, _, _, _| s.script("history.forward()"))))
            .child(icon_button("br-reload", "refresh", i.t("br.reload")).size(ControlSize::Sm).on_click(cx.listener(|s, _, _, _| s.script("location.reload()"))))
            .child(div().flex_1().child(self.address.clone()))
            .child(
                icon_button("br-dev-toggle", "smartphone", i.t("br.deviceResponsive"))
                    .size(ControlSize::Sm)
                    .pressed(self.show_device_bar || emu.is_some())
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.show_device_bar = !s.show_device_bar;
                        cx.notify();
                    })),
            )
            .child(
                icon_button("br-ext", "external_link", i.t("br.external"))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .disabled(cur_url.is_empty())
                    .on_click(move |_, _, cx| cx.open_url(&ext)),
            );
        let dev_items: Vec<(SharedString, SharedString)> = std::iter::once((dev::RESPONSIVE.into(), SharedString::from(i.t("br.deviceResponsive"))))
            .chain(dev::DEVICES.iter().map(|d| (d.id.into(), SharedString::from(format!("{} · {}", i.t(&format!("br.grp.{}", d.group)), d.name)))))
            .chain(std::iter::once((dev::CUSTOM.into(), SharedString::from(i.t("br.deviceCustom")))))
            .collect();
        let zoom_items: Vec<(SharedString, SharedString)> = dev::ZOOMS.iter().map(|z| ((*z).into(), SharedString::from(if *z == "fit" { i.t("br.zoomFit") } else { format!("{z}%") }))).collect();
        let lead = match dev::find(&self.dev).map(|d| d.group) {
            Some("tablet") => "tablet",
            Some("laptop") => "laptop",
            Some("desktop") => "monitor",
            Some(_) => "smartphone",
            None => if emu.is_some() { "maximize" } else { "monitor" },
        };
        let this = cx.entity();
        let dev_bar = div()
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|s, _, _, cx| s.capture_soon(cx)))
            .flex()
            .items_center()
            .gap(t.space(1))
            .px(t.space(2))
            .py(t.space(1))
            .border_b_1()
            .border_color(t.colors.border_soft)
            .child(
                crate::ui::select("br-device", dev_items, self.dev.clone())
                    .lead_icon(lead)
                    .pill(true)
                    .on_change({
                        let this = this.clone();
                        move |v, _, cx| this.update(cx, |s, cx| s.set_device(&v, cx))
                    }),
            )
            .when(emu.is_some(), |d| {
                d.child(div().w(t.rem(4.)).child(self.dev_w.clone()))
                    .child(div().text_color(t.colors.fg_subtle).small(&t).child("×"))
                    .child(div().w(t.rem(4.)).child(self.dev_h.clone()))
                    .child(icon_button("br-rotate", "rotate_square", i.t("br.rotate")).size(ControlSize::Sm).on_click(cx.listener(|s, _, _, cx| s.rotate(cx))))
            })
            .child(div().flex_1())
            .child(crate::ui::select("br-zoom", zoom_items, self.zoom.clone()).pill(true).lead_icon("search").on_change({
                let this = this.clone();
                move |v, _, cx| {
                    this.update(cx, |s, cx| {
                        s.zoom = v.to_string();
                        cx.notify();
                    })
                }
            }));
        // Strip tipis saat agent beraksi: penanda kerja + "Agent · nama chat" redup + tombol kecil. Tanpa warna aksen/merah.
        let agent_row = (super::browser_agent::session_active() || super::browser_agent::halted()).then(|| {
            let halted = super::browser_agent::halted();
            let who = self.tabs.iter().find(|tb| tb.id == self.active && tb.agent).map(|tb| owner_title(&tb.owner, &i, cx));
            let text = match (halted, who) {
                (true, _) => i.t("br.agentStopped"),
                (false, Some(w)) => i.tp("br.agentActiveOf", &[("chat", &w)]),
                (false, None) => i.t("br.agentActive"),
            };
            div()
                .flex()
                .items_center()
                .gap(t.space(2))
                .pl(t.space(3))
                .pr(t.space(1))
                .py(t.space(1) * 0.5)
                .border_b_1()
                .border_color(t.colors.border_soft)
                .small(&t)
                .text_color(t.colors.fg_muted)
                .child(if halted {
                    icon("stop").size(IconSize::Sm).color(t.colors.fg_muted).into_any_element()
                } else {
                    crate::ui::working("br-agent-working").variant(crate::ui::WorkingVariant::Ripple).into_any_element()
                })
                .child(div().flex_1().min_w_0().truncate().child(text))
                .child(
                    crate::ui::button("br-agent-stop")
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .leading_icon(if halted { "play" } else { "stop" })
                        .label(if halted { i.t("br.agentResume") } else { i.t("br.agentStop") })
                        .on_click(cx.listener(|_, _, _, cx| {
                            super::browser_agent::toggle_halt();
                            cx.notify();
                        })),
                )
        });
        let snap_el = self
            .snap
            .borrow()
            .as_ref()
            .filter(|(id, _)| *id == self.active && !cur_url.is_empty())
            .map(|(_, img)| match (emu, self.geo.get()) {
                (Some(_), Some((x, y, w, h))) => {
                    let r = dev::frame(&self.dev).map_or(0., |(b, r)| (r - b).max(0.));
                    div().absolute().left(gpui::px(x)).top(gpui::px(y)).w(gpui::px(w)).h(gpui::px(h)).rounded(gpui::px(r)).overflow_hidden().child(gpui::img(img.clone()).size_full())
                }
                (Some(_), None) => div(),
                (None, _) => div().absolute().inset_0().child(gpui::img(img.clone()).size_full()),
            });
        let frac = self.progress();
        if frac.is_some() {
            w.request_animation_frame();
        }
        let progress = div()
            .h(gpui::px(2.))
            .w_full()
            .relative()
            .children(frac.map(|f| div().absolute().left_0().top_0().h_full().w(gpui::relative(f)).rounded_r_full().bg(t.colors.accent)));

        // Host webview: canvas mengukur area tiap frame lalu menempatkan/membuat webview tab aktif.
        let (views, active, url) = (self.views.clone(), self.active.clone(), cur_url.clone());
        let emu_c = emu;
        let frame = dev::frame(&self.dev);
        let (geo_set, geo_get, fr_color) = (self.geo.clone(), self.geo.clone(), t.colors.active);
    let active_agent = self.tabs.iter().find(|t| t.id == self.active).is_some_and(|t| t.agent);
        let pw2 = self.panel_w.clone();
        let (trash2, vis2, low2) = (self.trash.clone(), self.visible_now.clone(), self.low.clone());
        let rgn2: Rc<RefCell<HashMap<String, (i32, i32, i32, u32, usize)>>> = self.rgn.clone();
        let corner_css = {
            // Warna bingkai ber-alpha digambar di atas latar panel (`bg`): campur dulu agar sama persis dengan bingkai.
            let (c, base) = (gpui::Rgba::from(fr_color), gpui::Rgba::from(t.colors.bg));
            let mix = |f: f32, b: f32| ((f * c.a + b * (1. - c.a)) * 255.).round();
            format!("rgb({},{},{})", mix(c.r, base.r), mix(c.g, base.g), mix(c.b, base.b))
        };
        let (zoomed2, zmode) = (self.zoomed.clone(), self.zoom.clone());
        let (creating2, create_tx2, parent2) = (self.creating.clone(), self.create_tx.clone(), self.parent.clone());
        let parked = self.parked;
        let host = canvas(
            move |bounds: Bounds<Pixels>, window, cx| {
                // Penanda overlay hanya menyala di frame saat menu/dialog ikut digambar. Saat hover item menu, sebagian frame
                // tidak menggambarnya → webview sempat tampil menutupi menu (kedip). Jadi overlay dianggap tetap aktif
                // OVERLAY_HOLD_MS sejak terakhir terdeteksi.
                pw2.set(f32::from(bounds.size.width));
                let now_ms = START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64;
                if crate::ui::take_overlay() {
                    LAST_OVERLAY_MS.store(now_ms + 1, std::sync::atomic::Ordering::Relaxed);
                }
                let last = LAST_OVERLAY_MS.load(std::sync::atomic::Ordering::Relaxed);
                let modal = crate::ui::modal_open() || crate::ui::covered();
                let overlay = modal || (last != 0 && now_ms < last - 1 + OVERLAY_HOLD_MS);
                if overlay {
                    // periksa lagi tiap frame sampai overlay tertutup (view bisa di-cache)
                    window.request_animation_frame();
                }
                // Membuat WebView2 memompa pesan; saat startup tugas async lain (engine, dll.) bisa berjalan ulang di tengahnya
                // dan panik ("already borrowed"). Tunda pembuatan webview pertama sampai startup tenang.
                let engine_starting = crate::core::services::EngineStatus::try_global(cx).is_none_or(|e| e.read(cx).state.status == "starting");
                let settled = startup_settled(now_ms, engine_starting);
                if !settled {
                    window.request_animation_frame();
                }
                let big = big_ok_and(settled, !overlay && f32::from(bounds.size.width) >= MIN_SIZE && f32::from(bounds.size.height) >= MIN_SIZE);
                for old in trash2.borrow_mut().drain(..) {
                    let _ = window.drop_image(old);
                }
                // Simulasi: webview berukuran viewport x skala (maks area), di tengah atas; zoom WebView2 = skala, sehingga
                // viewport CSS persis ukuran perangkat. Tanpa simulasi: penuh area, skala = zoom pilihan. Geometri dihitung
                // juga saat webview disembunyikan (menu/dialog) supaya bingkai dan tangkapan tetap tergambar.
                let bz = frame.map_or(0., |f| f.0);
                let (aw, ah) = (f32::from(bounds.size.width) - 2. * bz, f32::from(bounds.size.height) - 2. * bz);
                let s = dev::scale(&zmode, emu_c, (aw, ah));
                let (bw, bh) = match emu_c {
                    Some((vw, vh)) => ((vw as f64 * s).min(aw as f64), (vh as f64 * s).min(ah as f64)),
                    None => (aw as f64, ah as f64),
                };
                let rel_x = bz as f64 + (aw as f64 - bw) / 2.;
                let rel_y = bz as f64;
                let ox = f32::from(bounds.origin.x) as f64 + rel_x;
                let oy = f32::from(bounds.origin.y) as f64 + rel_y;
                let inner_r = frame.map_or(0., |(b, r)| (r - b).max(0.));
                geo_set.set(emu_c.map(|_| (rel_x as f32, rel_y as f32, bw as f32, bh as f32)));
                let map = views.borrow();
                if big && !parked && !url.is_empty() && !map.contains_key(&active) && !creating2.borrow().contains(&active) {
                    // Hanya mengantre: webview dibuat di luar frame (lihat `BrowserPanel::new`).
                    use raw_window_handle::HasWindowHandle;
                    parent2.set(window.window_handle().ok().map(|h| h.as_raw()));
                    creating2.borrow_mut().insert(active.clone());
                    let _ = create_tx2.unbounded_send((active.clone(), url.clone(), active_agent));
                }
                for (k, v) in map.iter() {
                    let show = big && *k == active;
                    if *k == active && big {
                        set_mem_level(&low2, k, v, false);
                    }
                    if show {
                        let rect = wry::Rect {
                            position: wry::dpi::LogicalPosition::new(ox, oy).into(),
                            size: wry::dpi::LogicalSize::new(bw, bh).into(),
                        };
                        let _ = v.set_bounds(rect);
                        let key = (bw.round() as i32, bh.round() as i32, inner_r.round() as i32, window.scale_factor().to_bits(), child_count(v));
                        if rgn2.borrow().get(k) != Some(&key) {
                            // Region jendela tidak memotong isi WebView2 dan justru menyisakan kotak gelap: dimatikan.
                            round_view(v, bw, bh, 0., window.scale_factor());
                            // Isi WebView2 (DirectComposition) tidak terpotong region jendela; sudut dibulatkan dengan
                            // lapisan tetap di dalam halaman yang mewarnai area luar sudut dengan warna bingkai.
                            let _ = v.evaluate_script(&corner_js(inner_r as f64 / s.max(0.1), &corner_css));
                            rgn2.borrow_mut().insert(k.clone(), key);
                        }
                        let prev = zoomed2.borrow().get(k).copied().unwrap_or(1.);
                        if (prev - s).abs() > 1e-6 {
                            let _ = v.zoom(s);
                            zoomed2.borrow_mut().insert(k.clone(), s);
                        }
                    }
                    let _ = v.set_visible(show);
                }
                if RELEASE_FOCUS.swap(false, std::sync::atomic::Ordering::Relaxed) {
                    if let Some(v) = map.get(&active) {
                        let _ = v.focus_parent();
                    }
                }
                let shown = big && map.contains_key(&active);
                WEBVIEW_SHOWN.store(shown, std::sync::atomic::Ordering::Relaxed);
                // Toast tidak bisa digambar di atas webview native: tumpukannya digeser ke kiri tepi webview.
                let win_w = f32::from(window.viewport_size().width);
                crate::ui::toast::set_avoid_right(shown.then(|| win_w - ox as f32), cx);
                vis2.set(shown);
            },
            move |bounds: Bounds<Pixels>, _, window, _| {
                if let (Some((x, y, w, h)), Some((bz, r))) = (geo_get.get(), frame) {
                    let (x, y) = (f32::from(bounds.origin.x) + x - bz, f32::from(bounds.origin.y) + y - bz);
                    let (w, h) = (w + 2. * bz, h + 2. * bz);
                    let b = Bounds::new(gpui::point(gpui::px(x), gpui::px(y)), gpui::size(gpui::px(w), gpui::px(h)));
                    // Diisi penuh (bukan cincin): sudut webview yang terpotong region menampakkan warna bingkai, bukan latar panel.
                    window.paint_quad(gpui::fill(b, fr_color).corner_radii(gpui::px(r)));
                }
            },
        )
        .size_full();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(tabs)
            .child(bar)
            .when(self.show_device_bar || emu.is_some(), |d| d.child(dev_bar))
            .children(agent_row)
            .child(progress)
            .children(self.error.clone().map(|e| div().px(t.space(2)).small(&t).text_color(t.colors.danger).child(e)))
            .when(self.system_fallback, |d| d.child(div().px(t.space(2)).small(&t).text_color(t.colors.fg_muted).child(i.t("br.systemFallback"))))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .when(emu.is_some(), |d| d.bg(t.colors.surface))
                    .when(!self.tabs.is_empty() && cur_url.is_empty(), |d| {
                        d.child(div().absolute().inset_0().flex().items_center().justify_center().gap(t.space(2)).text_color(t.colors.fg_subtle).child(icon("globe").size(IconSize::Md)).child(i.t("br.address")))
                    })
                    .children(snap_el)
                    .child(host)
                    .when(self.tabs.is_empty(), |d| {
                        d.child(
                            div().absolute().inset_0().flex().child(
                                crate::ui::empty_state("globe", "", i.t("br.address")).action(
                                    crate::ui::button("br-empty-new")
                                        .variant(ButtonVariant::Solid)
                                        .leading_icon("plus")
                                        .label(i.t("br.newTab"))
                                        .on_click(cx.listener(|s, _, _, cx| s.add(cx))),
                                ),
                            ),
                        )
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls() {
        assert_eq!(normalize_browser_url("contoh.id").unwrap(), "https://contoh.id/");
        assert_eq!(normalize_browser_url("http://Localhost:3000/a?b").unwrap(), "http://localhost:3000/a?b");
        assert!(normalize_browser_url("file:///c:/x").is_err());
        assert!(normalize_browser_url("javascript:alert(1)").is_err());
        assert!(normalize_browser_url("").is_err());
        assert_eq!(tab_label("https://www.contoh.id/x"), "contoh.id");
        assert_eq!(tab_label(""), "");
    }
}

#[cfg(test)]
mod startup_tests {
    use super::startup_settled;
    #[test]
    fn webview_menunggu_engine_selesai_start() {
        assert!(!startup_settled(3_000, false)); // belum 4 dtk
        assert!(!startup_settled(8_000, true)); // engine masih starting
        assert!(!startup_settled(9_000, false)); // engine baru selesai: tunggu 1,5 dtk
        assert!(startup_settled(10_600, false));
        assert!(startup_settled(25_000, true)); // batas atas: jangan menunggu selamanya
    }
}
