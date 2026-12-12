//! Layanan aplikasi: lokasi data, start engine (supervisor), sambungan ke ProjectStore — pengganti setup Tauri
//! (lib.rs `run()`) dan services.tsx.
use super::engine::{ConnectionInfo, EngineApi};
use super::projects::{ProjectHost, ProjectStore};
use crate::engine::{EngineManager, EnginePaths, EngineSnapshot};
use futures::StreamExt;
use gpui::{App, AppContext, Context, Entity, Global};
use std::path::PathBuf;
use std::sync::Arc;

/// Status koneksi engine untuk UI (port engine/connection.ts).
#[derive(Clone, Debug, PartialEq)]
pub struct EngineState {
    pub status: String,
    pub version: Option<String>,
    pub error: Option<String>,
    pub restarts: u32,
    pub info: Option<ConnectionInfo>,
}

pub struct EngineStatus {
    pub state: EngineState,
    pub manager: Arc<EngineManager>,
}
impl EngineStatus {
    pub fn restart(&self) {
        self.manager.restart();
    }
}

struct EngineHandle(Entity<EngineStatus>);
impl Global for EngineHandle {}

impl EngineStatus {
    pub fn global(cx: &App) -> Entity<EngineStatus> {
        cx.global::<EngineHandle>().0.clone()
    }

    /// Seperti `global`, tetapi `None` bila engine belum diinisialisasi.
    pub fn try_global(cx: &App) -> Option<Entity<EngineStatus>> {
        cx.try_global::<EngineHandle>().map(|h| h.0.clone())
    }

    /// Beri tahu pengamat engine bahwa daftar model berubah tanpa memulai ulang engine (mis. agent CLI
    /// diaktifkan atau modelnya diambil ulang); pemilih model dan Pengaturan memuat ulang daftarnya.
    pub fn models_changed(cx: &mut App) {
        if let Some(h) = cx.try_global::<EngineHandle>().map(|h| h.0.clone()) {
            h.update(cx, |_, cx| cx.notify());
        }
    }
}

/// Nama folder data: `%APPDATA%\Zandor` (rilis) dan `%APPDATA%\ZandorDev` (build debug, agar data
/// pengembangan tidak mencampuri data harian). Nama lama (identifier Tauri) dimigrasikan sekali (ADR-084).
const DATA_NAME: &str = if cfg!(debug_assertions) { "ZandorDev" } else { "Zandor" };
const LEGACY_NAME: &str = if cfg!(debug_assertions) { "id.web.zandor.dev" } else { "id.web.zandor.app" };

struct DataDirs {
    current: PathBuf,
    /// Jalur lama yang masih menunjuk ke data yang sama (junction setelah migrasi). Sesi engine menyimpan
    /// direktori kerja sebagai jalur absolut, jadi sesi Chat lama tercatat di bawah jalur ini.
    legacy: Option<PathBuf>,
}

static DATA_DIRS: std::sync::OnceLock<DataDirs> = std::sync::OnceLock::new();

fn data_dirs() -> &'static DataDirs {
    DATA_DIRS.get_or_init(|| {
        let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        resolve_data_dirs(&base.join(DATA_NAME), &base.join(LEGACY_NAME), make_junction)
    })
}

/// Tentukan folder data dan migrasikan folder lama bila perlu: pindahkan (rename, atomik di volume yang
/// sama) lalu pasang junction di jalur lama supaya jalur absolut yang tersimpan tetap berlaku. Bila
/// pemindahan gagal (mis. Zandor versi lama masih berjalan), sesi ini tetap memakai folder lama dan
/// migrasi dicoba lagi pada start berikutnya.
fn resolve_data_dirs(
    new: &std::path::Path,
    old: &std::path::Path,
    link: impl Fn(&std::path::Path, &std::path::Path) -> bool,
) -> DataDirs {
    let legacy = |p: &std::path::Path| p.exists().then(|| p.to_path_buf());
    if new.exists() {
        return DataDirs { current: new.to_path_buf(), legacy: legacy(old) };
    }
    if !old.exists() {
        return DataDirs { current: new.to_path_buf(), legacy: None };
    }
    match std::fs::rename(old, new) {
        Ok(()) => {
            if !link(old, new) {
                eprintln!("[zandor] data: junction {} gagal; sesi Chat lama mungkin tidak terbuka", old.display());
            }
            eprintln!("[zandor] data: dipindah {} -> {}", old.display(), new.display());
            DataDirs { current: new.to_path_buf(), legacy: legacy(old) }
        }
        Err(e) => {
            eprintln!("[zandor] data: gagal memindah {} ({e}); memakai folder lama", old.display());
            DataDirs { current: old.to_path_buf(), legacy: None }
        }
    }
}

#[cfg(windows)]
fn make_junction(link: &std::path::Path, target: &std::path::Path) -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("cmd")
        .arg("/c")
        .arg("mklink")
        .arg("/J")
        .arg(link)
        .arg(target)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(not(windows))]
fn make_junction(link: &std::path::Path, target: &std::path::Path) -> bool {
    std::os::unix::fs::symlink(target, link).is_ok()
}

/// Direktori data aplikasi (lihat `DATA_NAME`). Panggilan pertama menjalankan migrasi folder lama.
pub fn app_data_dir() -> PathBuf {
    data_dirs().current.clone()
}

/// Jalur lama folder data yang masih menunjuk ke data yang sama (atau `None`).
pub fn legacy_data_dir() -> Option<PathBuf> {
    data_dirs().legacy.clone()
}

/// Folder aplikasi di repo (dev): `binaries/` (engine) dan `resources/` (plugin), diisi `bun run prepare:engine`.
fn repo_app_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Binary engine: di samping exe (rilis) atau binaries/ di repo (dev).
pub(crate) fn sidecar_path() -> PathBuf {
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_default();
    let beside = exe_dir.join(if cfg!(windows) { "opencode.exe" } else { "opencode" });
    if beside.exists() {
        return beside;
    }
    repo_app_dir().join("binaries").join(if cfg!(windows) { "opencode-x86_64-pc-windows-msvc.exe" } else { "opencode" })
}

fn plugin_path() -> PathBuf {
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_default();
    // opencode v2: plugin berupa folder berisi `server.js` (disiapkan `prepare-engine.ts --plugin`).
    let beside = exe_dir.join("resources").join("zandor-plugin");
    if beside.exists() { beside } else { repo_app_dir().join("resources").join("zandor-plugin") }
}

fn to_state(s: &EngineSnapshot) -> EngineState {
    let ready = s.status == "ready" && !s.url.is_empty();
    EngineState {
        status: s.status.to_string(),
        version: (!s.version.is_empty()).then(|| s.version.clone()),
        error: s.error.clone(),
        restarts: s.restarts,
        info: ready.then(|| ConnectionInfo { url: s.url.clone(), username: s.username.to_string(), password: s.password.clone() }),
    }
}

/// Mulai semua layanan: ProjectStore (registry) + engine. Dipanggil sekali saat aplikasi mulai.
pub fn init(cx: &mut App) {
    #[cfg(windows)]
    unsafe {
        // ADR-024: Ctrl+C di terminal/engine anak harus berfungsi.
        windows_sys::Win32::System::Console::SetConsoleCtrlHandler(None, 0);
    }
    super::activity::Activity::init(cx);
    let data = app_data_dir();
    let _ = std::fs::create_dir_all(&data);
    let projects = ProjectStore::init(
        ProjectHost {
            registry: crate::registry::registry_path(&data),
            chats: data.join("chats"),
            legacy_chats: legacy_data_dir().map(|d| d.join("chats")),
        },
        cx,
    );

    super::profile::Profile::init(cx);
    super::model_prefs::ModelPrefsStore::init(cx);
    super::archive::ArchiveStore::init(cx);
    super::pings::PingStore::init(cx);
    super::quota::QuotaStore::init(cx);
    super::appearance::AppearanceStore::init(data.join("appearance.json"), cx);
    super::settings::SettingsStore::init(data.join("settings.json"), cx);
    super::automation::AutomationStore::init(data.join("automation.json"), cx);
    super::automation::start_scheduler(cx);
    let chat = super::chat_store::ChatStore::init(cx);
    super::orchestrator::OrchestratorStore::init(data.join("orchestrator"), cx);
    super::arena::ArenaStore::init(data.join("arena"), cx);
    let manager = Arc::new(EngineManager::default());
    let initial = to_state(&manager.snapshot());
    let status = cx.new(|_| EngineStatus { state: initial, manager: manager.clone() });
    cx.set_global(EngineHandle(status.clone()));
    super::usage_ledger::UsageStore::init(data.join("usage"), cx);

    let projects_boot = projects.clone();
    let (tx, mut rx) = futures::channel::mpsc::unbounded::<EngineSnapshot>();
    manager.on_change(move |s| {
        let _ = tx.unbounded_send(s);
    });
    cx.spawn(async move |cx| {
        while let Some(snap) = rx.next().await {
            let st = to_state(&snap);
            eprintln!("[zandor] engine: {} {}", st.status, st.error.clone().unwrap_or_default());
            let api = st.info.clone().map(EngineApi::new);
            let changed_api = cx
                .update(|cx| {
                    let prev = status.read(cx).state.info.clone();
                    if status.read(cx).state.status != st.status {
                        let lvl = if st.error.is_some() { "error" } else { "info" };
                        let msg = format!("engine: {}{}", st.status, st.error.as_ref().map(|e| format!(" — {e}")).unwrap_or_default());
                        super::activity::log(cx, "engine", lvl, msg);
                    }
                    status.update(cx, |s, cx| {
                        s.state = st.clone();
                        cx.notify();
                    });
                    prev != st.info
                });
            if changed_api {
                let api2 = api.clone();
                cx.update(|cx| projects.update(cx, |p, cx| p.set_api(api2, cx)));
                let api3 = api.clone();
                cx.update(|cx| chat.update(cx, |c, cx| c.set_api(api3, cx)));
            }
        }
    })
    .detach();

    // B3: bila model terpilih agent ACP, engine tidak dinyalakan saat aplikasi dibuka. Ia menyala sendiri saat
    // dibutuhkan (model OpenCode dipilih, sesi engine dibuka, aksi yang butuh engine).
    let paths = EnginePaths::new(&data, sidecar_path(), plugin_path());
    if acp_only(cx) {
        eprintln!("[zandor] model terpilih agent ACP: engine OpenCode ditunda sampai dibutuhkan");
        manager.start_dormant(paths);
        // Daftar sesi dari simpanan + sesi lokal, tanpa menunggu engine.
        projects_boot.update(cx, |p, cx| p.refresh_all(cx));
    } else {
        manager.start(paths);
    }
    start_sleeper(cx);
}

/// Hentikan engine saat aplikasi keluar (tanpa proses yatim).
pub fn shutdown(cx: &mut App) {
    super::usage_ledger::UsageStore::shutdown(cx);
    if let Some(h) = cx.try_global::<EngineHandle>() {
        h.0.read(cx).manager.shutdown();
    }
}

/// Waktu aktivitas terakhir pengguna/engine (lihat `touch` dan penidur engine di `init`).
struct LastActivity(std::time::Instant);
impl Global for LastActivity {}

/// Toleransi menganggur sebelum engine ditidurkan (`engineSleep`). None = tidak pernah.
/// Batas menganggur proses agent ACP dari toleransi "Tidurkan engine": dijepit 2–10 menit (menyalakan ulang agent
/// seperti Claude Code makan waktu, jadi tidak ikut 30 detik). `None` ("Jangan pernah") = tidak pernah dimatikan.
pub fn acp_idle(tol: Option<std::time::Duration>) -> Option<std::time::Duration> {
    tol.map(|d| d.clamp(std::time::Duration::from_secs(2 * 60), std::time::Duration::from_secs(10 * 60)))
}

pub fn sleep_after(st: &super::settings::SettingsStore) -> Option<std::time::Duration> {
    let secs = match st.str("engineSleep").as_str() {
        "off" => return None,
        "instant" => 30.,
        "custom" => st.num("engineSleepMinutes").max(1.) * 60.,
        _ => 600.,
    };
    Some(std::time::Duration::from_secs_f64(secs))
}

/// Lama pengguna menganggur (sejak `touch` terakhir).
pub fn idle_for_cx(cx: &App) -> std::time::Duration {
    cx.try_global::<LastActivity>().map_or(std::time::Duration::ZERO, |l| l.0.elapsed())
}

/// Catat aktivitas pengguna (klik, gulir, jendela aktif): menunda tidur & memulihkan browser, tetapi TIDAK
/// membangunkan engine — klik biasa (mis. membuka panel Pemakaian sumber daya) tak butuh engine.
pub fn touch(cx: &mut App) {
    cx.set_global(LastActivity(std::time::Instant::now()));
    crate::shell::browser::unpark(cx);
}

/// Pengguna kembali bekerja (mengetik, berpindah halaman, memilih sesi): catat aktivitas dan bangunkan engine —
/// kecuali bila yang dipakai hanya agent ACP (model terpilih agent ACP), karena itu tidak butuh OpenCode (B3).
/// Aksi yang benar-benar butuh engine memakai [`wake_engine`] atau [`ready_api`].
pub fn wake(cx: &mut App) {
    cx.set_global(LastActivity(std::time::Instant::now()));
    if !acp_only(cx) {
        wake_engine(cx);
    }
}

/// Bangunkan/nyalakan engine tanpa syarat.
pub fn wake_engine(cx: &mut App) {
    cx.set_global(LastActivity(std::time::Instant::now()));
    if let Some(h) = cx.try_global::<EngineHandle>() {
        h.0.read(cx).manager.wake();
    }
}

/// Model terpilih di composer adalah agent ACP: Zandor bisa berjalan tanpa engine OpenCode.
pub fn acp_only(cx: &App) -> bool {
    super::chat_store::ChatStore::new_session_is_acp(cx)
}

/// Yang dipakai saat ini hanya agent ACP: model composer agent ACP dan sesi yang terbuka (bila ada) tidak butuh
/// OpenCode. Dalam keadaan ini engine yang terlanjur menyala ditidurkan tanpa menunggu toleransi menganggur.
fn acp_mode(cx: &App) -> bool {
    if !acp_only(cx) {
        return false;
    }
    let sel = super::projects::ProjectStore::global(cx).read(cx).selection.session_id.clone();
    sel.is_none_or(|id| !super::chat_store::ChatStore::global(cx).read(cx).send_needs_engine(Some(&id), cx))
}

/// Klien engine untuk aksi pada sesi `id`. Sesi lokal tanpa pendamping engine tidak butuh OpenCode: dipakai klien
/// nyata bila engine kebetulan menyala, selain itu klien offline (engine tidak dibangunkan). Sesi lain = [`ready_api`].
pub fn session_api(id: &str, cx: &App) -> gpui::Task<Result<EngineApi, String>> {
    let local_only = super::local_sessions::is_local(id) && super::local_sessions::with(|x| x.get(id).is_some_and(|s| s.backing.is_none()));
    if !local_only {
        return ready_api(cx);
    }
    let info = EngineStatus::try_global(cx).and_then(|h| h.read(cx).state.info.clone());
    gpui::Task::ready(Ok(info.map(EngineApi::new).unwrap_or_else(EngineApi::offline)))
}

/// Pekerjaan yang sedang berjalan: menahan engine tetap bangun dan menahan pemasangan pembaruan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BusyWork {
    /// Sesi chat yang berjalan, antre, atau menunggu jawaban izin/pertanyaan.
    pub sessions: bool,
    pub terminals: usize,
    /// Bagian yang memakai engine OpenCode (sesi engine yang berjalan, terminal PTY engine).
    pub engine_sessions: bool,
    pub engine_terminals: usize,
    pub automations: usize,
    pub jobs: usize,
}

impl BusyWork {
    pub fn any(&self) -> bool {
        self.sessions || self.terminals > 0 || self.automations > 0 || self.jobs > 0
    }
}

pub fn busy_work(cx: &App) -> BusyWork {
    BusyWork {
        sessions: super::chat_store::ChatStore::global(cx).read(cx).any_hot(),
        terminals: cx.try_global::<crate::shell::layout::RailCounts>().map_or(0, |r| r.terminal),
        engine_terminals: cx.try_global::<crate::shell::layout::RailCounts>().map_or(0, |r| r.engine_terminal),
        engine_sessions: super::chat_store::ChatStore::global(cx).read(cx).any_hot_engine(),
        automations: super::automation::AutomationStore::global(cx).read(cx).running.len(),
        jobs: super::acp::host::live_job_dirs(&app_data_dir().join("jobs")).len(),
    }
}

/// Engine masih dibutuhkan: sesi engine berjalan/antre, job agent hidup, terminal PTY engine terbuka, atau otomasi
/// sedang berjalan. Giliran agent ACP dan terminal lokal tidak menahan engine.
fn engine_busy(cx: &App) -> bool {
    let b = busy_work(cx);
    b.engine_sessions || b.engine_terminals > 0 || b.automations > 0 || b.jobs > 0
}

/// Halaman tur pengenalan sedang terbuka.
fn on_tour(cx: &App) -> bool {
    cx.has_global::<crate::shell::state::AppStateHandle>() && crate::shell::state::AppState::global(cx).read(cx).current().starts_with("/welcome")
}

/// Penidur engine: tiap 15 dtk, bila engine siap, tidak sibuk, dan pengguna menganggur ≥ toleransi → tidurkan
/// (proses opencode dihentikan, ±250–300 MB RAM kembali). Dibangunkan oleh `touch`.
/// Bila yang dipakai hanya agent ACP ([`acp_mode`]) selama ≥ 15 dtk, engine ditidurkan tanpa menunggu toleransi
/// agar OpenCode dan agent ACP tidak berjalan berdua (kecuali `engineSleep` = "off").
fn start_sleeper(cx: &mut App) {
    cx.set_global(LastActivity(std::time::Instant::now()));
    let mut acp_since: Option<std::time::Instant> = None;
    cx.spawn(async move |cx| loop {
        cx.background_executor().timer(std::time::Duration::from_secs(15)).await;
        cx.update(|cx| {
            let acp = acp_idle(sleep_after(super::settings::SettingsStore::global(cx).read(cx)));
            // RAM komputer menipis (Batas memori): agent ACP yang menganggur 1 menit dimatikan (dinyalakan lagi saat dipakai).
            let acp = if super::memguard::under_pressure() { Some(std::time::Duration::from_secs(60)) } else { acp };
            super::acp::host::set_session_idle(acp);
            let Some(h) = cx.try_global::<EngineHandle>().map(|h| h.0.clone()) else { return };
            if h.read(cx).state.status != "ready" {
                return;
            }
            // Tur pengenalan (/welcome) butuh engine bangun (daftar model, provider, pemeriksaan) → jangan ditidurkan.
            if engine_busy(cx) || on_tour(cx) {
                acp_since = None;
                cx.set_global(LastActivity(std::time::Instant::now()));
                return;
            }
            let Some(tol) = sleep_after(super::settings::SettingsStore::global(cx).read(cx)) else { return };
            acp_since = if acp_mode(cx) { acp_since.or(Some(std::time::Instant::now())) } else { None };
            if acp_since.is_some_and(|t| t.elapsed() >= std::time::Duration::from_secs(15)) {
                eprintln!("[zandor] engine ditidurkan (hanya agent ACP yang dipakai)");
                acp_since = None;
                h.read(cx).manager.sleep();
            } else if cx.global::<LastActivity>().0.elapsed() >= tol {
                eprintln!("[zandor] engine ditidurkan (menganggur ≥ {} dtk)", tol.as_secs());
                h.read(cx).manager.sleep();
            }
        });
    })
    .detach();
}

/// Engine untuk aksi yang butuh engine (cabangkan, rewind, cari berkas, sesi baru, dll.): bila tertidur, bangunkan lalu
/// tunggu siap (maks 60 dtk), alih-alih langsung gagal "engine belum siap".
pub fn ready_api(cx: &App) -> gpui::Task<Result<EngineApi, String>> {
    let Some(h) = EngineStatus::try_global(cx) else { return gpui::Task::ready(Err("engine belum siap".into())) };
    if let Some(info) = h.read(cx).state.info.clone() {
        return gpui::Task::ready(Ok(EngineApi::new(info)));
    }
    h.read(cx).manager.wake();
    cx.spawn(async move |cx| {
        let mut last_err = None;
        for _ in 0..300 {
            cx.background_executor().timer(std::time::Duration::from_millis(200)).await;
            let (info, err) = cx.update(|cx| {
                let s = &h.read(cx).state;
                (s.info.clone(), s.error.clone())
            });
            if let Some(info) = info {
                return Ok(EngineApi::new(info));
            }
            last_err = err.or(last_err);
        }
        Err(last_err.map_or_else(|| "engine tidak kunjung siap".to_string(), |e| format!("engine gagal menyala: {e}")))
    })
}

#[allow(dead_code)]
pub fn engine_ready<T>(cx: &Context<T>) -> bool {
    EngineStatus::global(cx).read(cx).state.info.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batas_acp_ikut_toleransi_dijepit_2_sampai_10_menit() {
        let m = |n: u64| std::time::Duration::from_secs(n * 60);
        assert_eq!(acp_idle(Some(std::time::Duration::from_secs(30))), Some(m(2)), "Instan tidak mematikan agent tiap 30 detik");
        assert_eq!(acp_idle(Some(m(5))), Some(m(5)));
        assert_eq!(acp_idle(Some(m(30))), Some(m(10)));
        assert_eq!(acp_idle(None), None, "Jangan pernah = agent tidak dimatikan");
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("zandor-data-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn folder_lama_dipindah_ke_nama_baru() {
        let base = tmp("pindah");
        let (new, old) = (base.join("Zandor"), base.join("id.web.zandor.app"));
        std::fs::create_dir_all(old.join("chats")).unwrap();
        std::fs::write(old.join("prefs.json"), "{}").unwrap();
        let d = resolve_data_dirs(&new, &old, |l, t| {
            assert_eq!(t, new.as_path());
            std::fs::create_dir_all(l).is_ok()
        });
        assert_eq!(d.current, new);
        assert!(new.join("prefs.json").exists() && new.join("chats").is_dir());
        assert_eq!(d.legacy.as_deref(), Some(old.as_path()));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn folder_baru_sudah_ada_tidak_dimigrasi() {
        let base = tmp("ada");
        let (new, old) = (base.join("Zandor"), base.join("lama"));
        std::fs::create_dir_all(&new).unwrap();
        let d = resolve_data_dirs(&new, &old, |_, _| panic!("tidak boleh membuat junction"));
        assert_eq!(d.current, new);
        assert!(d.legacy.is_none());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn instalasi_baru_memakai_nama_baru() {
        let base = tmp("baru");
        let d = resolve_data_dirs(&base.join("Zandor"), &base.join("lama"), |_, _| panic!("tidak ada yang dipindah"));
        assert_eq!(d.current, base.join("Zandor"));
        assert!(d.legacy.is_none());
        let _ = std::fs::remove_dir_all(&base);
    }
}
