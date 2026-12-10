//! DIADAPTASI dari apps/desktop/src-tauri/src/engine.rs (tanpa Tauri: status dikabarkan lewat callback).
//! Manajer engine: menjalankan `opencode serve` (sidecar) lewat `zandor-engine-supervisor`, memuat plugin guard
//! (ADR-022) dan memverifikasinya, memantau, me-restart bila mati, dan mengabarkan status ke UI (event
//! `engine-state`). Semua start/restart lewat SATU thread supervisor yang hidup sepanjang aplikasi.

use crate::providers::{self, Provider, ProviderStore};
use crate::secrets::{Keychain, SERVICE};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use std::sync::Arc;
use zandor_engine_supervisor::{http, Engine, EngineConfig, ExitInfo, BASIC_USER};

/// Versi engine yang di-pin. Harus sama dengan `engine.json` (dijaga test).
pub const PINNED_ENGINE_VERSION: &str = "2.4.4";
const MAX_RESTARTS_IN_WINDOW: usize = 3;
const RESTART_WINDOW: Duration = Duration::from_secs(60);
// Run pertama di folder data baru: opencode memasang dependensinya lewat jaringan sebelum plugin termuat (belasan detik);
// polling berhenti begitu penanda muncul, jadi batas panjang tidak memperlambat run biasa.
const GUARD_WAIT: Duration = Duration::from_secs(90);
/// Run pertama tanpa dependensi bawaan (unduh dari npm): beri waktu lebih untuk jaringan lambat.
const GUARD_WAIT_FIRST_RUN: Duration = Duration::from_secs(240);

/// Folder dependensi plugin engine yang dibawa installer (`resources/engine-deps`, disiapkan
/// `prepare-engine.ts --deps`), di sebelah berkas plugin.
#[allow(dead_code)] // sisa v1: opencode v2 tidak memasang dependensi npm untuk plugin.
fn deps_seed_dir(plugin: &Path) -> Option<PathBuf> {
    let dir = plugin.parent()?.join("engine-deps");
    dir.join("node_modules").is_dir().then_some(dir)
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Isi `<config>/opencode` dengan dependensi bawaan bila belum ada `node_modules`, supaya engine (Npm.install)
/// melewati unduhan ±60 MB dari npm saat run pertama. Disalin ke folder sementara lalu di-rename agar salinan
/// setengah jadi tidak pernah dianggap lengkap. Mengembalikan `true` bila folder dependensi sudah tersedia.
pub fn seed_engine_deps(seed: Option<&Path>, opencode_config: &Path) -> bool {
    let node_modules = opencode_config.join("node_modules");
    if node_modules.is_dir() {
        return true;
    }
    let Some(seed) = seed else {
        return false;
    };
    let tmp = opencode_config.join("node_modules.zandor-tmp");
    let _ = std::fs::remove_dir_all(&tmp);
    let result = (|| -> std::io::Result<()> {
        std::fs::create_dir_all(opencode_config)?;
        copy_dir(&seed.join("node_modules"), &tmp)?;
        for f in ["package.json", "package-lock.json"] {
            std::fs::copy(seed.join(f), opencode_config.join(f))?;
        }
        std::fs::rename(&tmp, &node_modules)
    })();
    if let Err(e) = result {
        eprintln!("[zandor] gagal menyalin dependensi engine bawaan: {e}");
        let _ = std::fs::remove_dir_all(&tmp);
        return false;
    }
    true
}

#[derive(Clone, Serialize)]
pub struct EngineSnapshot {
    /// stopped | starting | ready | restarting | error
    pub status: &'static str,
    pub url: String,
    pub username: &'static str,
    pub password: String,
    pub version: String,
    pub pid: u32,
    pub restarts: u32,
    pub error: Option<String>,
    pub startup_ms: u64,
}

impl EngineSnapshot {
    fn new(status: &'static str) -> Self {
        Self {
            status,
            url: String::new(),
            username: BASIC_USER,
            password: String::new(),
            version: String::new(),
            pid: 0,
            restarts: 0,
            error: None,
            startup_ms: 0,
        }
    }
}

/// Lokasi berkas yang dipakai engine. Semua data engine milik Zandor (terisolasi dari konfigurasi opencode user).
#[derive(Clone, Debug)]
pub struct EnginePaths {
    pub sidecar: PathBuf,
    pub plugin: PathBuf,
    /// Akar XDG_* (data/config/cache/state) untuk engine.
    pub engine_root: PathBuf,
    /// Direktori kerja sesi tanpa project ("Chat").
    pub chats: PathBuf,
    pub marker: PathBuf,
    /// Data memori dan antrean skill (dibaca/ditulis plugin Zandor dan UI).
    pub memory: PathBuf,
    /// Daftar provider model kustom (berisi kunci API; di luar repo).
    pub providers: PathBuf,
    /// Model peran untuk engine (`{"small":"provider/model"}`), dibaca saat engine dimulai.
    pub model_roles: PathBuf,
}

impl EnginePaths {
    pub fn new(app_data: &Path, sidecar: PathBuf, plugin: PathBuf) -> Self {
        let engine_root = app_data.join("engine");
        Self {
            sidecar,
            plugin,
            marker: engine_root.join("guard-loaded"),
            memory: app_data.join("memory"),
            engine_root,
            chats: app_data.join("chats"),
            providers: app_data.join("providers.json"),
            model_roles: app_data.join("model-roles.json"),
        }
    }
}

/// Path biasa tanpa awalan verbatim Windows (`\\?\`); opencode v2 hanya menerima path absolut biasa.
pub fn plain_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    raw.strip_prefix(r"\\?\").unwrap_or(&raw).to_string()
}

/// `file:///C:/a%20b/x.js` dari path Windows/Unix.
pub fn file_url(path: &Path) -> String {
    // Tauri `resource_dir()` di Windows memakai awalan verbatim `\\?\`; bila tidak dibuang, URL tidak valid dan
    // opencode melewati plugin secara diam-diam (guard tidak termuat).
    let raw = path.to_string_lossy();
    let raw = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let s = raw.replace('\\', "/");
    let encoded: String = s
        .chars()
        .map(|c| match c {
            ' ' => "%20".to_string(),
            '#' => "%23".to_string(),
            '%' => "%25".to_string(),
            '?' => "%3F".to_string(),
            c => c.to_string(),
        })
        .collect();
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

/// Percent-encode untuk query string (semua selain unreserved RFC 3986).
pub fn percent_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b => format!("%{b:02X}"),
        })
        .collect()
}

/// Rujukan model `provider/model` yang aman ditaruh di config engine: tanpa spasi/kontrol, panjang wajar.
pub fn valid_model_ref(v: &str) -> bool {
    let Some((p, m)) = v.split_once('/') else {
        return false;
    };
    v.len() <= 200
        && !p.is_empty()
        && !m.is_empty()
        && !v.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Model kecil dari `model-roles.json`; berkas tidak ada/rusak/tidak valid = None (engine memilih sendiri).
pub fn read_small_model(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let small = v.get("small")?.as_str()?;
    valid_model_ref(small).then(|| small.to_string())
}

/// Sakelar `autoCompact` dari settings.json; berkas tidak ada/rusak/tidak ada kuncinya = true (bawaan skema).
pub fn read_auto_compact(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("autoCompact")?.as_bool())
        .unwrap_or(true)
}

/// Pengaturan `webSearch` dari settings.json: "allow" (bawaan), "ask", atau "off".
pub fn read_web_search(path: &Path) -> String {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("webSearch")?.as_str().map(str::to_string))
        .filter(|m| matches!(m.as_str(), "allow" | "ask" | "off"))
        .unwrap_or_else(|| "allow".into())
}

/// Pilihan pencarian web opencode (tool `websearch`). "allow" = layanan pencarian gratis bergiliran (Exa, TinyFish, …)
/// tanpa kartu izin berbahasa Inggris dari engine; "off" = dimatikan; "ask" = biarkan engine bertanya sekali.
pub fn with_web_search(content: &str, mode: &str) -> String {
    let Ok(mut cfg) = serde_json::from_str::<serde_json::Value>(content) else { return content.to_string() };
    match mode {
        "allow" => cfg["websearch"] = serde_json::json!({ "provider": "random" }),
        "off" => cfg["websearch"] = serde_json::Value::Bool(false),
        _ => return content.to_string(),
    }
    cfg.to_string()
}

/// Isi `OPENCODE_CONFIG_CONTENT`: plugin guard + provider kustom. Tidak pernah memuat nilai secret: kunci API
/// hanya berupa rujukan `{env:...}` yang nilainya dikirim lewat environment proses engine.
pub fn config_content(
    plugin: &Path,
    marker: &Path,
    memory: &Path,
    providers: &[Provider],
    with_key: &dyn Fn(&str) -> bool,
    small_model: Option<&str>,
    auto_compact: bool,
) -> String {
    // Background job (ADR-072) tinggal di sebelah memori: `<app_data>/jobs`.
    let jobs = memory.parent().unwrap_or(memory).join("jobs");
    // Kontrol aplikasi oleh agent (ADR-077): `<app_data>/control`.
    let control = memory.parent().unwrap_or(memory).join("control");
    // Rekaman system prompt per sesi untuk panel Trajectory: `<app_data>/system-prompts`.
    let chats = memory.parent().unwrap_or(memory).join("chats");
    let orchestrator = memory.parent().unwrap_or(memory).join("orchestrator");
    let system = memory.parent().unwrap_or(memory).join(crate::core::system_prompts::DIR_NAME);
    let mut cfg = serde_json::json!({
        "$schema": "https://opencode.ai/config.json",
        "autoupdate": false,
        // opencode v2: `plugins` berisi folder plugin + opsi. Kunci lain masih berbentuk v1 dan dimigrasikan otomatis
        // oleh engine (permission → permissions, provider → providers, small_model → agents.title).
        "plugins": [{ "package": plain_path(plugin), "options": { "markerFile": marker.to_string_lossy(), "memoryDir": memory.to_string_lossy(), "jobsDir": jobs.to_string_lossy(), "controlDir": control.to_string_lossy(), "systemDir": system.to_string_lossy(), "chatsDir": chats.to_string_lossy(), "orchestratorDir": orchestrator.to_string_lossy() } }],
        // Bawaan aman: opencode mengizinkan edit/shell tanpa bertanya. Zandor meminta persetujuan (kartu izin di chat).
        "permission": { "edit": "ask", "bash": "ask", "webfetch": "ask", "external_directory": "ask" },
        "provider": providers::config_section(providers, with_key),
        // Auto compact engine (juga memadatkan saat konteks meluap) mengikuti Pengaturan → Chat → Auto compact.
        "compaction": { "auto": auto_compact },
    });
    // Model kecil (judul sesi, ringkasan) — "model peran" dari Pengaturan → Provider dan model.
    if let Some(m) = small_model.filter(|m| valid_model_ref(m)) {
        cfg["small_model"] = serde_json::Value::String(m.to_string());
    }
    // Tool Zandor (kontrol aplikasi, browser, job, memori, skill, agent, todo) lewat server MCP Zandor sendiri. opencode
    // v2 menjalankan satu server per lokasi dengan cwd = folder lokasi (`--dir .`) dan menyebut sesi di `_meta`.
    if let Ok(exe) = std::env::current_exe() {
        let data = memory.parent().unwrap_or(memory);
        cfg["mcp"] = serde_json::json!({
            "zandor": {
                "type": "local",
                "command": [plain_path(&exe), crate::core::acp::zandor::MCP_FLAG, "--data", plain_path(data), "--dir", "."],
                "enabled": true,
                // Tool tampil langsung (bukan lewat Code Mode `execute`) agar kartu tool & panel tugas Zandor mengenalinya.
                "codemode": false,
            }
        });
    }
    // Server MCP milik pengguna (Plugins di baki composer).
    let user = crate::core::mcp_user::engine_section(&crate::core::mcp_user::load(memory.parent().unwrap_or(memory)));
    if !user.is_empty() {
        if !cfg["mcp"].is_object() {
            cfg["mcp"] = serde_json::json!({});
        }
        for (k, v) in user {
            cfg["mcp"][k] = v;
        }
    }
    cfg.to_string()
}

fn engine_config(paths: &EnginePaths) -> EngineConfig {
    let mut cfg = EngineConfig::new(&paths.sidecar);
    cfg.cwd = Some(paths.engine_root.clone());
    cfg.expected_version = Some(PINNED_ENGINE_VERSION.to_string());
    cfg.ready_timeout = Duration::from_secs(20);
    for (k, dir) in [
        ("DATA", "data"),
        ("CONFIG", "config"),
        ("CACHE", "cache"),
        ("STATE", "state"),
    ] {
        cfg.env.push((
            format!("XDG_{k}_HOME"),
            paths.engine_root.join(dir).to_string_lossy().into_owned(),
        ));
    }
    let store = ProviderStore::new(&paths.providers, Box::new(Keychain::new(SERVICE)));
    let (providers, secret_env, warnings) = store.for_engine();
    for w in warnings {
        eprintln!("[zandor] {w}");
    }
    let has_key = |id: &str| {
        let name = providers
            .iter()
            .find(|p| p.id == id)
            .map(Provider::env_name);
        name.is_some_and(|n| secret_env.iter().any(|(k, _)| *k == n))
    };
    let content = config_content(
        &paths.plugin,
        &paths.marker,
        &paths.memory,
        &providers,
        &has_key,
        read_small_model(&paths.model_roles).as_deref(),
        read_auto_compact(&crate::core::services::app_data_dir().join("settings.json")),
    );
    // Provider dari konfigurasi OpenCode milik pengguna (~/.config/opencode); kuncinya ikut env rahasia.
    let user = crate::core::opencode_user::config_dir().map(|d| crate::core::opencode_user::load(&d)).unwrap_or_default();
    let content = crate::core::opencode_user::merge_into(&content, &user);
    let secret_env: Vec<(String, String)> = secret_env.into_iter().chain(user.env).collect();
    // Nama env rahasia dikosongkan di PTY engine v2 (engine menggabungkan env prosesnya ke terminal).
    crate::core::engine::set_scrub_env(secret_env.iter().map(|(k, _)| k.clone()).collect());
    cfg.env.extend(secret_env.iter().cloned());
    let content = with_web_search(&content, &read_web_search(&crate::core::services::app_data_dir().join("settings.json")));
    cfg.env.push(("OPENCODE_CONFIG_CONTENT".into(), content));
    // Tool `question`: agent bisa bertanya lewat formulir di chat (Fase 12). Tanpa ini engine hanya mengaktifkannya untuk
    // klien resmi (app/cli/desktop).
    cfg.env
        .push(("OPENCODE_ENABLE_QUESTION_TOOL".into(), "true".into()));
    cfg
}

enum Msg {
    Start,
    Restart,
    Crashed(ExitInfo),
    Shutdown,
    /// Hemat RAM: hentikan proses engine yang menganggur; `wake()` menyalakannya lagi.
    Sleep,
}

type OnChange = Box<dyn Fn(EngineSnapshot) + Send + Sync>;

pub type LogHandle = Arc<Mutex<std::collections::VecDeque<String>>>;

pub struct EngineManager {
    snapshot: Mutex<EngineSnapshot>,
    tx: Mutex<Option<Sender<Msg>>>,
    on_change: Mutex<Option<OnChange>>,
    /// Log stdout/stderr engine terakhir (tetap ada setelah engine gagal/berhenti) — untuk Dev Tools.
    logs: Mutex<Option<LogHandle>>,
    paths: Mutex<Option<EnginePaths>>,
}

impl Default for EngineManager {
    fn default() -> Self {
        Self {
            snapshot: Mutex::new(EngineSnapshot::new("stopped")),
            tx: Mutex::new(None),
            on_change: Mutex::new(None),
            logs: Mutex::new(None),
            paths: Mutex::new(None),
        }
    }
}

impl EngineManager {
    pub fn snapshot(&self) -> EngineSnapshot {
        self.snapshot.lock().unwrap().clone()
    }

    /// Daftarkan penerima perubahan status (pengganti event Tauri `engine-state`).
    pub fn on_change(&self, f: impl Fn(EngineSnapshot) + Send + Sync + 'static) {
        *self.on_change.lock().unwrap() = Some(Box::new(f));
    }

    fn set(&self, snap: EngineSnapshot) {
        *self.snapshot.lock().unwrap() = snap.clone();
        if let Some(f) = self.on_change.lock().unwrap().as_ref() {
            f(snap);
        }
    }

    fn send(&self, msg: Msg) {
        if let Some(tx) = self.tx.lock().unwrap().as_ref() {
            let _ = tx.send(msg);
        }
    }

    pub fn restart(&self) {
        self.send(Msg::Restart);
    }

    /// Baris log engine dari start terakhir (kosong bila engine belum pernah dijalankan).
    pub fn engine_logs(&self) -> Vec<String> {
        self.logs.lock().unwrap().as_ref().map(|l| l.lock().unwrap().iter().cloned().collect()).unwrap_or_default()
    }

    pub fn paths(&self) -> Option<EnginePaths> {
        self.paths.lock().unwrap().clone()
    }

    pub fn shutdown(&self) {
        self.send(Msg::Shutdown);
    }

    /// Tidurkan engine (proses dihentikan, status "sleeping"). Abaikan bila engine tidak sedang siap.
    pub fn sleep(&self) {
        if self.snapshot().status == "ready" {
            self.send(Msg::Sleep);
        }
    }

    /// Bangunkan engine yang tertidur. Tanpa efek pada status lain.
    pub fn wake(&self) {
        if self.snapshot().status == "sleeping" {
            self.send(Msg::Start);
        }
    }

    /// Siapkan supervisor tanpa menyalakan engine (status "sleeping"); [`Self::wake`] menyalakannya saat dibutuhkan.
    pub fn start_dormant(self: &Arc<Self>, paths: EnginePaths) {
        self.start_inner(paths, false);
    }

    /// Mulai thread supervisor dan jalankan engine.
    pub fn start(self: &Arc<Self>, paths: EnginePaths) {
        self.start_inner(paths, true);
    }

    fn start_inner(self: &Arc<Self>, paths: EnginePaths, launch_now: bool) {
        let manager = self.clone();
        let (tx, rx) = mpsc::channel::<Msg>();
        *manager.tx.lock().unwrap() = Some(tx.clone());
        *manager.paths.lock().unwrap() = Some(paths.clone());
        let manager_thread = self.clone();
        // cwd engine dan data XDG harus ada sebelum spawn (os error 267 bila tidak).
        for dir in [&paths.chats, &paths.engine_root] {
            let _ = std::fs::create_dir_all(dir);
        }
        // Skill bawaan dokumen (ADR-070) harus ada sebelum engine memindai folder skill.
        if let Ok(root) = crate::memory::skills_root("global", None, &paths.engine_root) {
            if let Err(e) =
                crate::bundled_skills::install(&root, &crate::bundled_skills::checker_command())
            {
                eprintln!("[zandor] gagal memasang skill bawaan: {e}");
            }
        }
        let spawned = std::thread::Builder::new().name("engine-supervisor".into()).spawn(move || {
            let manager = manager_thread;
            let mut engine: Option<Engine> = None;
            let mut restarts: Vec<Instant> = Vec::new();
            let mut total_restarts = 0u32;
            for msg in rx {
                match msg {
                    Msg::Shutdown => {
                        engine.take();
                        manager.set(EngineSnapshot::new("stopped"));
                        break;
                    }
                    Msg::Sleep => {
                        if engine.take().is_some() {
                            let mut s = EngineSnapshot::new("sleeping");
                            s.restarts = total_restarts;
                            manager.set(s);
                        }
                    }
                    Msg::Crashed(exit) => {
                        engine.take();
                        let now = Instant::now();
                        restarts.retain(|t| now.duration_since(*t) < RESTART_WINDOW);
                        let tail = exit.last_logs.iter().rev().take(5).rev().cloned().collect::<Vec<_>>().join("\n");
                        if restarts.len() >= MAX_RESTARTS_IN_WINDOW {
                            let mut s = EngineSnapshot::new("error");
                            s.restarts = total_restarts;
                            s.error = Some(format!(
                                "engine berhenti {} kali dalam {} detik; restart otomatis dihentikan.\n{tail}",
                                restarts.len() + 1,
                                RESTART_WINDOW.as_secs()
                            ));
                            manager.set(s);
                            continue;
                        }
                        restarts.push(now);
                        total_restarts += 1;
                        let mut s = EngineSnapshot::new("restarting");
                        s.restarts = total_restarts;
                        manager.set(s);
                        std::thread::sleep(Duration::from_millis(300 * restarts.len() as u64));
                        let _ = tx.send(Msg::Start);
                    }
                    Msg::Start | Msg::Restart => {
                        let user_retry = matches!(msg, Msg::Restart);
                        engine.take();
                        if user_retry {
                            restarts.clear();
                        }
                        let mut starting = EngineSnapshot::new("starting");
                        starting.restarts = total_restarts;
                        manager.set(starting);
                        match launch(&paths, tx.clone(), &manager.logs) {
                            Ok(e) => {
                                let i = e.info().clone();
                                manager.set(
                                    EngineSnapshot {
                                        status: "ready",
                                        url: i.url.clone(),
                                        username: BASIC_USER,
                                        password: i.password.clone(),
                                        version: i.version.clone(),
                                        pid: i.pid,
                                        restarts: total_restarts,
                                        error: None,
                                        startup_ms: i.startup.as_millis() as u64,
                                    },
                                );
                                engine = Some(e);
                            }
                            Err(err) => {
                                let mut s = EngineSnapshot::new("error");
                                s.restarts = total_restarts;
                                s.error = Some(err);
                                manager.set(s);
                            }
                        }
                    }
                }
            }
        });
        if let Err(e) = spawned {
            let mut s = EngineSnapshot::new("error");
            s.error = Some(format!("gagal membuat thread supervisor: {e}"));
            manager.set(s);
        } else if launch_now {
            self.send(Msg::Start);
        } else {
            self.set(EngineSnapshot::new("sleeping"));
        }
    }
}

fn launch(paths: &EnginePaths, tx: Sender<Msg>, logs_out: &Mutex<Option<LogHandle>>) -> Result<Engine, String> {
    if !paths.sidecar.exists() {
        return Err(format!(
            "binary engine tidak ditemukan: {:?} (jalankan `bun run engine:fetch`)",
            paths.sidecar
        ));
    }
    if !paths.plugin.exists() {
        return Err(format!(
            "plugin Zandor tidak ditemukan: {:?} (jalankan `bun run prepare:engine`)",
            paths.plugin
        ));
    }
    let _ = std::fs::remove_file(&paths.marker);
    let opencode_config = paths.engine_root.join("config").join("opencode");
    // opencode v2 tidak mengunduh dependensi plugin dari npm saat run pertama.
    let deps_ready = true;
    let mut engine = Engine::start(engine_config(paths), move |exit| {
        let _ = tx.send(Msg::Crashed(exit));
    })
    .map_err(|e| e.to_string())?;
    *logs_out.lock().unwrap() = Some(engine.log_handle());

    // opencode memuat plugin per-instance (saat request pertama berdirektori), bukan saat server start. Pancing
    // instance direktori chat sekarang supaya plugin guard termuat dan penandanya bisa diverifikasi.
    let warmup = {
        let info = engine.info();
        let path = format!(
            // v2: daftar sesi tidak memuat plugin; daftar agent memuat instance lokasi beserta pluginnya.
            "/api/agent?location%5Bdirectory%5D={}",
            percent_encode(&paths.chats.to_string_lossy())
        );
        match http(
            &info.host_port,
            "GET",
            &path,
            Some(&info.basic_auth_header()),
            Duration::from_secs(10),
        ) {
            Ok((code, _)) => format!("HTTP {code}"),
            Err(e) => format!("galat: {e}"),
        }
    };

    // Plugin guard wajib termuat: tanpa itu proses anak engine mewarisi secret & token server (ADR-022).
    let deadline = Instant::now() + if deps_ready { GUARD_WAIT } else { GUARD_WAIT_FIRST_RUN };
    while !paths.marker.exists() {
        if Instant::now() > deadline {
            let tail = engine
                .logs()
                .iter()
                .rev()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join(" | ");
            engine.stop();
            if !deps_ready && !opencode_config.join("node_modules").is_dir() {
                return Err(format!(
                    "Engine belum selesai mengunduh komponen yang dibutuhkan (butuh koneksi internet ke registry.npmjs.org).                      Periksa internet, proxy, atau firewall/antivirus yang memblokir opencode.exe, lalu tekan Coba lagi.                      Detail: pancingan: {warmup}; log: {tail}"
                ));
            }
            return Err(format!(
                "plugin guard env tidak termuat; engine dihentikan demi keamanan (ADR-022). Penanda: {:?}; pancingan: {warmup}; log: {tail}",
                paths.marker
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(engine)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pencarian_web_mengikuti_pengaturan() {
        let base = r#"{"autoupdate":false}"#;
        let allow: serde_json::Value = serde_json::from_str(&with_web_search(base, "allow")).unwrap();
        assert_eq!(allow["websearch"]["provider"], "random");
        let off: serde_json::Value = serde_json::from_str(&with_web_search(base, "off")).unwrap();
        assert_eq!(off["websearch"], false);
        assert_eq!(with_web_search(base, "ask"), base);
        let dir = std::env::temp_dir().join(format!("zandor-ws-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("settings.json");
        assert_eq!(read_web_search(&f), "allow");
        std::fs::write(&f, r#"{"webSearch":"off"}"#).unwrap();
        assert_eq!(read_web_search(&f), "off");
        std::fs::write(&f, r#"{"webSearch":"x"}"#).unwrap();
        assert_eq!(read_web_search(&f), "allow");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn seed_engine_deps_copies_once_and_skips_when_present() {
        let base = std::env::temp_dir().join(format!("zandor-seed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let seed = base.join("engine-deps");
        std::fs::create_dir_all(seed.join("node_modules").join("@opencode-ai").join("plugin")).unwrap();
        std::fs::write(seed.join("node_modules").join("@opencode-ai").join("plugin").join("package.json"), "{}").unwrap();
        std::fs::write(seed.join("package.json"), "{\"dependencies\":{}}").unwrap();
        std::fs::write(seed.join("package-lock.json"), "{}").unwrap();
        let cfg = base.join("config").join("opencode");
        assert!(!seed_engine_deps(None, &cfg));
        assert!(seed_engine_deps(Some(&seed), &cfg));
        assert!(cfg.join("node_modules/@opencode-ai/plugin/package.json").is_file());
        assert!(cfg.join("package-lock.json").is_file());
        assert!(!cfg.join("node_modules.zandor-tmp").exists());
        // Sudah ada: tidak menyalin ulang walau sumber tidak ada.
        assert!(seed_engine_deps(None, &cfg));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn file_url_drops_windows_verbatim_prefix() {
        assert_eq!(
            file_url(Path::new(r"\\?\C:\Program Files\Zandor\p.js")),
            "file:///C:/Program%20Files/Zandor/p.js"
        );
    }

    #[test]
    fn percent_encode_handles_windows_paths_and_spaces() {
        assert_eq!(percent_encode(r"C:\a b\ü"), "C%3A%5Ca%20b%5C%C3%BC");
        assert_eq!(percent_encode("abc-_.~09"), "abc-_.~09");
    }

    #[test]
    fn pinned_version_matches_engine_json() {
        let json = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine.json"),
        )
        .unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["version"], PINNED_ENGINE_VERSION);
    }

    #[test]
    fn file_url_windows_and_unix() {
        assert_eq!(
            file_url(Path::new(r"C:\Users\a b\p#1\x.js")),
            "file:///C:/Users/a%20b/p%231/x.js"
        );
        assert_eq!(
            file_url(Path::new("/opt/x y/z.js")),
            "file:///opt/x%20y/z.js"
        );
    }

    #[test]
    fn small_model_dari_berkas_peran_divalidasi() {
        let dir = std::env::temp_dir().join(format!("zandor-roles-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("model-roles.json");
        assert_eq!(read_small_model(&f), None);
        std::fs::write(&f, r#"{"small":"openai/gpt-mini"}"#).unwrap();
        assert_eq!(read_small_model(&f).as_deref(), Some("openai/gpt-mini"));
        std::fs::write(&f, r#"{"small":"tanpa garis miring"}"#).unwrap();
        assert_eq!(read_small_model(&f), None);
        std::fs::write(&f, "rusak").unwrap();
        assert_eq!(read_small_model(&f), None);
        let c = config_content(
            Path::new(r"C:\app\p.js"),
            Path::new(r"C:\m"),
            Path::new(r"C:\mem"),
            &[],
            &|_| false,
            Some("openai/gpt-mini"),
            false,
        );
        let v: serde_json::Value = serde_json::from_str(&c).unwrap();
        assert_eq!(v["small_model"], "openai/gpt-mini");
        assert_eq!(v["compaction"]["auto"], false);
        std::fs::write(&f, r#"{"autoCompact":false}"#).unwrap();
        assert!(!read_auto_compact(&f));
        std::fs::write(&f, "{}").unwrap();
        assert!(read_auto_compact(&f));
        std::fs::write(&f, "rusak").unwrap();
        assert!(read_auto_compact(&f));
        assert!(!valid_model_ref("a/b c") && !valid_model_ref("/b") && !valid_model_ref("a/"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_has_plugin_and_marker_but_no_secret() {
        let c = config_content(
            Path::new(r"\\?\C:\app\zandor-plugin"),
            Path::new(r"C:\data\guard-loaded"),
            Path::new(r"C:\data\memory"),
            &[],
            &|_| false,
            None,
            true,
        );
        let v: serde_json::Value = serde_json::from_str(&c).unwrap();
        assert!(v.get("small_model").is_none());
        let p = &v["plugins"][0];
        assert_eq!(p["package"], r"C:\app\zandor-plugin");
        assert_eq!(p["options"]["markerFile"], r"C:\data\guard-loaded");
        assert_eq!(p["options"]["memoryDir"], r"C:\data\memory");
        assert_eq!(p["options"]["jobsDir"], r"C:\data\jobs");
        assert_eq!(p["options"]["controlDir"], r"C:\data\control");
        assert_eq!(p["options"]["systemDir"], r"C:\data\system-prompts");
        assert_eq!(p["options"]["chatsDir"], r"C:\data\chats");
        assert_eq!(v["autoupdate"], false);
        for k in ["edit", "bash", "webfetch", "external_directory"] {
            assert_eq!(v["permission"][k], "ask", "{k} harus meminta izin");
        }
        let lower = c.to_lowercase();
        assert!(
            !lower.contains("password") && !lower.contains("token") && !lower.contains("apikey")
        );
    }

    #[test]
    fn engine_config_isolates_xdg_and_pins_version() {
        let p = EnginePaths::new(
            Path::new(r"C:\data"),
            PathBuf::from("opencode.exe"),
            PathBuf::from("p.js"),
        );
        let cfg = engine_config(&p);
        for k in [
            "XDG_DATA_HOME",
            "XDG_CONFIG_HOME",
            "XDG_CACHE_HOME",
            "XDG_STATE_HOME",
        ] {
            let v = &cfg.env.iter().find(|(n, _)| n == k).unwrap().1;
            assert!(
                v.starts_with(r"C:\data\engine")
                    || v.starts_with("C:\\data/engine")
                    || v.contains("engine"),
                "{k}={v}"
            );
        }
        assert_eq!(cfg.expected_version.as_deref(), Some(PINNED_ENGINE_VERSION));
        assert!(cfg.env.iter().any(|(n, _)| n == "OPENCODE_CONFIG_CONTENT"));
        assert!(
            cfg.env
                .iter()
                .any(|(n, v)| n == "OPENCODE_ENABLE_QUESTION_TOOL" && v == "true"),
            "tool question harus aktif"
        );
    }

    #[test]
    fn paths_layout() {
        let p = EnginePaths::new(Path::new("/d"), PathBuf::from("s"), PathBuf::from("p"));
        assert!(p.marker.ends_with("guard-loaded"));
        assert!(p.chats.ends_with("chats"));
    }
}
