//! Host ACP: menjalankan agent (satu proses per agent, dipakai banyak sesi), memetakan sesi Zandor ↔ sesi ACP,
//! menyimpan transkrip lokal, dan mengubah `session/update` menjadi `EngineEvent` untuk ChatStore.
//!
//! Sesi Zandor tetap dibuat lewat engine OpenCode (daftar sesi, judul, hapus). Saat model yang dipilih milik agent
//! ACP, giliran dikirim ke agent; pesan giliran itu disimpan di `<data>/acp/sessions/<id>.json` dan digabung dengan
//! pesan engine saat sesi dimuat. Ganti model di tengah sesi: riwayat yang belum dilihat model baru dioper sebagai
//! konteks (lihat `convert::history_text`).
use super::agents::{self, AgentDef, AgentsConfig, Missing};
use super::login;
use super::convert::{self, ascending};
use super::{mcp, zandor};
use super::rpc::{Conn, Incoming, RpcError};
use crate::core::attachments::FileAttachment;
use crate::core::engine::ModelOption;
use crate::core::types::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

pub type EventFn = Arc<dyn Fn(EngineEvent) + Send + Sync>;

const PROTOCOL_VERSION: u64 = 1;
/// Proses agent untuk sesi yang menganggur selama ini dimatikan (dinyalakan lagi otomatis saat prompt berikutnya;
/// sesi dilanjutkan lewat `session/resume`/`session/load`, riwayat tetap ada di transkrip Zandor). Bawaan sebelum
/// pengaturan terbaca; sesudahnya mengikuti "Tidurkan engine" lewat [`set_session_idle`].
const IDLE_SESSION: Duration = Duration::from_secs(10 * 60);
/// Batas menganggur sesi agent yang berlaku (detik); `u64::MAX` = tidak pernah dimatikan.
static SESSION_IDLE_SECS: AtomicU64 = AtomicU64::new(10 * 60);

/// Atur batas menganggur proses agent sesi (`None` = jangan pernah dimatikan). Dipanggil penidur engine.
pub fn set_session_idle(limit: Option<Duration>) {
    SESSION_IDLE_SECS.store(limit.map_or(u64::MAX, |d| d.as_secs()), Ordering::Relaxed);
}

fn session_idle() -> Duration {
    Duration::from_secs(SESSION_IDLE_SECS.load(Ordering::Relaxed))
}
/// Proses agent di folder scratch (judul otomatis, uji ping, daftar model, perpanjang token kuota) cepat dimatikan.
const IDLE_SCRATCH: Duration = Duration::from_secs(2 * 60);
const REAP_EVERY: Duration = Duration::from_secs(30);
/// Batas transkrip yang dikirim untuk diringkas (compact Zandor).
const COMPACT_CHARS: usize = 120_000;
use convert::SUMMARY_TITLE as COMPACT_TITLE;
const COMPACT_PROMPT: &str = "Ringkas percakapan antara pengguna dan asisten koding di bawah ini agar asisten lain bisa melanjutkan \
pekerjaannya tanpa membaca percakapan aslinya. Tulis dalam bahasa percakapan itu, ringkas tetapi lengkap: tujuan pengguna, \
keputusan dan batasan yang disepakati, berkas yang dibuat atau diubah (path lengkap), perintah penting beserta hasilnya, \
masalah yang belum selesai, dan langkah berikutnya. Jangan memakai alat apa pun dan jangan menambahkan pembuka atau \
penutup; jawab hanya dengan ringkasannya.";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CachedModel {
    pub id: String,
    pub name: String,
    pub variants: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_variant: Option<String>,
    pub context: Option<u64>,
    pub image: bool,
    /// Opsi tambahan yang dilaporkan agent untuk model ini (Fast mode, Ultracode); lihat [`extract_extras`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extras: Vec<crate::core::engine::ModelExtra>,
}

/// Status satu agent untuk Pengaturan/Onboarding.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentStatus {
    pub id: &'static str,
    pub name: &'static str,
    pub login: &'static str,
    pub needs_adapter: bool,
    pub enabled: bool,
    pub launch: Result<String, Missing>,
    pub cli: Option<PathBuf>,
    pub models: usize,
    pub running: bool,
    pub error: Option<String>,
    /// Akun terpisah milik agent ini.
    pub accounts: Vec<agents::AgentAccount>,
    /// Akun yang dipakai (None = login sistem).
    pub active_account: Option<String>,
    /// Status masuk per akun (None = login sistem; nilai None = tidak bisa diketahui).
    pub signed_in: Vec<(Option<String>, Option<bool>)>,
    /// Identitas per akun ("email · paket") bila terbaca dari berkas CLI.
    pub identity: Vec<(Option<String>, String)>,
}

struct Sub {
    dir: String,
    stop: Arc<AtomicBool>,
    f: EventFn,
}

struct AgentRt {
    agent: &'static str,
    conn: Arc<Conn>,
    caps: Value,
    epoch: u64,
    /// Folder kerja proses (kunci `path_key`), untuk mencocokkan job latar yang masih hidup.
    dir_key: String,
    /// Proses di folder scratch (tugas sekali jalan), bukan sesi pengguna.
    scratch: bool,
    /// Terakhir dipakai: permintaan baru atau pesan dari agent.
    last_used: Instant,
}

struct Turn {
    mid: String,
    cur: Option<(String, &'static str)>,
    tools: HashMap<String, String>,
    cancelled: bool,
    /// Agent sudah mengirim isi giliran (teks, pikiran, tool, rencana, atau izin).
    heard: bool,
    /// Saat pengguna menekan Stop; agent yang tidak menanggapi dilepas setelah `CANCEL_GRACE`.
    cancel_at: Option<Instant>,
}

/// Kode galat internal untuk giliran yang dilepas Zandor (agent diam atau tidak menanggapi Stop).
const SILENT_CODE: i64 = -32096;

/// Batas agent diam sejak prompt terkirim sebelum giliran dihentikan dengan penjelasan
/// (mis. agent menunggu login tanpa memberi tahu). `ZANDOR_ACP_SILENT_SECS` mengubahnya untuk uji manual.
fn silent_limit() -> Duration {
    let secs = std::env::var("ZANDOR_ACP_SILENT_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(180);
    Duration::from_secs(secs)
}

/// Waktu tunggu agent menanggapi Stop sebelum giliran dilepas paksa.
const CANCEL_GRACE: Duration = Duration::from_secs(10);

/// Jenis `session/update` yang menandakan agent benar-benar mengerjakan giliran.
fn is_turn_content(kind: &str) -> bool {
    matches!(kind, "agent_message_chunk" | "agent_thought_chunk" | "tool_call" | "tool_call_update" | "plan")
}

fn silent_message(name: &str, limit: Duration) -> String {
    let mins = (limit.as_secs() + 59) / 60;
    format!("{name} belum merespons setelah {mins} menit, jadi giliran ini dihentikan. Coba kirim lagi; Zandor membuka sesi baru. Bila tetap diam, mungkin {name} perlu login: buka Pengaturan > Model, pilih {name}, lalu Masuk.")
}

#[derive(Default)]
struct Sess {
    dir: String,
    agent: Option<String>,
    acp_sid: Option<String>,
    live_gen: Option<u64>,
    messages: Vec<Value>,
    todos: Option<Vec<Value>>,
    synced_at: f64,
    oc_synced_at: f64,
    turn: Option<Turn>,
    config: Value,
    modes: Value,
    models: Value,
    exists: bool,
    /// Hash blok konteks Zandor yang terakhir dikirim ke sesi ACP ini (dikirim ulang bila isinya berubah).
    ctx_hash: Option<u64>,
    /// Jumlah tool call (pemicu skill creator `tool-count`).
    tool_calls: u32,
    /// Pemicu skill creator yang belum disampaikan ke agent.
    skill_hint: Option<&'static str>,
    /// Bagian yang diputar balik (revert) dan masih bisa dikembalikan (unrevert) sampai prompt berikutnya.
    reverted: Option<Reverted>,
    /// Waktu ringkasan Zandor terakhir (`compact`): sesi ACP baru hanya diberi riwayat sejak ringkasan itu.
    compact_at: f64,
    /// Akun agent saat sesi ACP dibuat (None = login sistem). Sesi akun lain tidak dilanjutkan (resume), tetapi
    /// dibuat baru dengan riwayat Zandor.
    account: Option<String>,
}

/// Simpanan redo revert ACP (padanan `session.revert` OpenCode).
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default, rename_all = "camelCase")]
struct Reverted {
    /// Pesan yang dipotong, urut waktu.
    messages: Vec<Value>,
    /// Sesi ACP yang masih memuat seluruh percakapan; dipakai lagi saat unrevert.
    acp_session_id: Option<String>,
    synced_at: f64,
    /// Isi berkas sebelum dipulihkan (path absolut, `None` = berkas belum ada), ditulis lagi saat unrevert.
    files: Vec<(String, Option<String>)>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct SessFile {
    version: u32,
    dir: String,
    agent: Option<String>,
    acp_session_id: Option<String>,
    messages: Vec<Value>,
    todos: Option<Vec<Value>>,
    synced_at: f64,
    oc_synced_at: f64,
    reverted: Option<Reverted>,
    compact_at: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    account: Option<String>,
    /// Ikut disimpan agar transkrip yang dilepas dari memori (lihat `release_idle_transcripts`) tidak mengirim ulang
    /// blok konteks ke sesi ACP yang sudah memuatnya, dan hitungan pemicu skill creator tidak mulai dari nol.
    #[serde(skip_serializing_if = "Option::is_none")]
    ctx_hash: Option<u64>,
    tool_calls: u32,
}

struct Perm {
    agent: &'static str,
    epoch: u64,
    rpc_id: Value,
    zsid: String,
    options: Vec<Value>,
    req: PermissionRequest,
}

#[derive(Default)]
struct State {
    config: AgentsConfig,
    /// Proses agent per (agent, folder kerja): sebagian agent memakai folder proses, bukan `cwd` sesi.
    agents: HashMap<String, AgentRt>,
    sessions: HashMap<String, Sess>,
    by_acp: HashMap<String, String>,
    perms: HashMap<String, Perm>,
    models: BTreeMap<String, Vec<CachedModel>>,
    permission_mode: String,
    /// Override mode izin per sesi Zandor (`zsid`), dipakai agent anak mode Orkestrator (ADR-086).
    session_permission_modes: HashMap<String, String>,
    oneshot: HashMap<String, String>,
    loading: HashSet<String>,
    errors: HashMap<&'static str, String>,
    /// Hasil uji/login terakhir per akun (`agent|akun`, akun `sys` = login sistem): true = agent bisa dipakai.
    verified: HashMap<String, bool>,
    /// Kartu pertanyaan `zandor_question` yang menunggu (id → permintaan).
    questions: HashMap<String, QuestionRequest>,
    /// Kartu pertanyaan yang tool-nya sudah berhenti menunggu (lihat `detach_question`).
    detached_questions: std::collections::HashSet<String>,
    /// Perintah garis miring per agent (`available_commands_update`), di-cache di `acp/commands.json`.
    commands: BTreeMap<String, Vec<Value>>,
    /// Pilihan opsi tambahan pengguna per model (`provider/model` → id opsi → nilai), dari ChatStore.
    model_extras: HashMap<String, HashMap<String, String>>,
    /// Opsi tambahan model berubah sejak terakhir dibaca UI (lihat `take_models_dirty`).
    models_dirty: bool,
    /// Cache `last_activity` per sesi: (waktu ubah berkas transkrip, hasil). Daftar sesi di Sidebar menanyakannya untuk
    /// SEMUA sesi ACP; tanpa cache setiap muat ulang daftar membaca & mengurai semua transkrip.
    activity: HashMap<String, (std::time::SystemTime, Option<f64>)>,
}

struct Inner {
    root: PathBuf,
    st: Mutex<State>,
    subs: Mutex<Vec<Sub>>,
    spawn_lock: Mutex<()>,
    epoch: AtomicU64,
    perm_seq: AtomicU64,
}

#[derive(Clone)]
pub struct AcpHost(Arc<Inner>);

static HOST: OnceLock<AcpHost> = OnceLock::new();

/// Host global (dibuat saat pertama dipakai, data di `<app data>/acp`).
pub fn host() -> &'static AcpHost {
    HOST.get_or_init(|| {
        let h = AcpHost::new(crate::core::services::app_data_dir().join("acp"));
        h.start_reaper();
        h
    })
}

fn now() -> f64 {
    crate::core::projects::now_ms()
}

fn key(dir: &str) -> String {
    crate::core::projects::path_key(dir)
}

/// Keputusan reaper untuk satu proses agent (dipisah agar bisa diuji tanpa proses sungguhan).
fn idle_victim(idle_for: Duration, limit: Duration, in_flight: usize, waiting_user: bool, live_job: bool) -> bool {
    idle_for >= limit && in_flight == 0 && !waiting_user && !live_job
}

/// Folder kerja (`path_key`) yang punya job latar berstatus berjalan dengan server MCP pemiliknya masih hidup.
pub(crate) fn live_job_dirs(jobs: &Path) -> HashSet<String> {
    let Ok(rd) = std::fs::read_dir(jobs) else { return HashSet::new() };
    rd.flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| serde_json::from_str::<super::jobs_rt::JobMeta>(&std::fs::read_to_string(e.path()).ok()?).ok())
        .filter(|m| matches!(m.status.as_str(), "running" | "starting") && pid_alive(m.owner))
        .map(|m| key(&m.directory))
        .collect()
}

#[cfg(windows)]
pub(crate) fn pid_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    // SAFETY: handle dari OpenProcess hanya dipakai di blok ini lalu ditutup.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let mut code = 0u32;
        let ok = GetExitCodeProcess(h, &mut code) != 0;
        CloseHandle(h);
        ok && code == STILL_ACTIVE as u32
    }
}

#[cfg(not(windows))]
pub(crate) fn pid_alive(_: u32) -> bool {
    true // TODO(port): kill(pid, 0)
}

/// Satu patch bersih untuk berkas yang diubah beberapa kali (`patches`, kronologis). Isi akhir rentang = isi berkas
/// sekarang dibalik `later` (perubahan sesudah rentang); isi awal = isi akhir dibalik `patches`. None bila isi berkas
/// tidak cocok lagi (diubah di luar agent); pemanggil lalu memakai patch gabungan apa adanya.
fn compose_patches(current: Option<&str>, patches: &[String], later: &[String], file: &str) -> Option<(String, u32, u32)> {
    use crate::core::patch::{parse_patch, reverse_apply};
    let back = |text: String, ps: &[String]| ps.iter().rev().try_fold(text, |t, p| reverse_apply(&t, &parse_patch(p)));
    let end = back(current.unwrap_or("").to_string(), later)?;
    let start = back(end.clone(), patches)?;
    Some(convert::unified_diff(file, &start, &end))
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Pilihan konfigurasi sesi (ACP `configOptions`), grup diratakan.
fn config_values(opt: &Value) -> Vec<(String, String)> {
    let mut out = vec![];
    for o in opt.get("options").and_then(Value::as_array).into_iter().flatten() {
        if let Some(sub) = o.get("options").and_then(Value::as_array) {
            for x in sub {
                if let Some(v) = x.get("value").and_then(Value::as_str) {
                    out.push((v.to_string(), x.get("name").and_then(Value::as_str).unwrap_or(v).to_string()));
                }
            }
        } else if let Some(v) = o.get("value").and_then(Value::as_str) {
            out.push((v.to_string(), o.get("name").and_then(Value::as_str).unwrap_or(v).to_string()));
        }
    }
    out
}

/// Opsi tambahan yang ditampilkan Zandor bila agent melaporkannya: kategori `speed` (Fast mode Claude Code/Codex)
/// dan `ultracode` (Claude Code). Opsi lain (model, penalaran, mode, agent) sudah punya kontrol sendiri.
pub fn extract_extras(config: &Value) -> Vec<crate::core::engine::ModelExtra> {
    config
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| o.get("category").and_then(Value::as_str) == Some("speed") || o.get("id").and_then(Value::as_str) == Some("ultracode"))
        .filter_map(|o| {
            let values = config_values(o);
            if values.is_empty() {
                return None;
            }
            let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            Some(crate::core::engine::ModelExtra { id: s("id"), name: s("name"), category: s("category"), description: s("description"), current: s("currentValue"), values })
        })
        .collect()
}

fn config_by_category<'a>(config: &'a Value, cat: &str) -> Option<&'a Value> {
    config.as_array()?.iter().find(|o| o.get("category").and_then(Value::as_str) == Some(cat))
}

/// Model yang ditawarkan agent di balasan `session/new`.
pub fn extract_models(result: &Value) -> Vec<CachedModel> {
    let config = result.get("configOptions").cloned().unwrap_or(Value::Null);
    let thought = config_by_category(&config, "thought_level");
    let default_variant = thought
        .and_then(|o| o.get("currentValue").and_then(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "default")
        .map(String::from);
    let variants: Vec<String> = thought.map(config_values).unwrap_or_default().into_iter().map(|(v, _)| v).filter(|v| v != "default").collect();
    let extras = extract_extras(&config);
    if let Some(m) = config_by_category(&config, "model") {
        let cur_model = m.get("currentValue").and_then(Value::as_str).unwrap_or("").to_string();
        let list = config_values(m);
        if !list.is_empty() {
            return list
                .into_iter()
                .map(|(id, name)| CachedModel {
                    // Opsi tambahan hanya berlaku pasti untuk model yang sedang aktif saat dilaporkan.
                    extras: if id == cur_model { extras.clone() } else { vec![] },
                    id,
                    name,
                    variants: variants.clone(),
                    default_variant: default_variant.clone(),
                    ..Default::default()
                })
                .collect();
        }
    }
    result
        .pointer("/models/availableModels")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let id = m.get("modelId").and_then(Value::as_str)?.to_string();
            Some(CachedModel {
                name: m.get("name").and_then(Value::as_str).unwrap_or(&id).to_string(),
                id,
                variants: variants.clone(),
                default_variant: default_variant.clone(),
                ..Default::default()
            })
        })
        .collect()
}

/// Mode agent yang paling sesuai dengan mode izin Zandor (agent menegakkan sendiri; Zandor tetap menjawab
/// permintaan izin yang datang sesuai mode). Urutan = preferensi.
pub fn mode_for(permission_mode: &str, available: &[String]) -> Option<String> {
    let prefs: &[&str] = match permission_mode {
        "auto-edit" => &["acceptEdits", "accept-edits", "auto"],
        "auto-safe" => &["auto", "acceptEdits", "accept-edits"],
        "auto-all" => &["bypassPermissions", "full-access", "accept-edits", "acceptEdits", "auto"],
        _ => &["default", "read-only", "manual"],
    };
    prefs.iter().find(|p| available.iter().any(|a| a == *p)).map(|p| p.to_string())
}

/// Kunci status per akun: `agent|<id akun>` atau `agent|sys` (login sistem).
fn acc_key(id: &str, cfg: &AgentsConfig) -> String {
    format!("{id}|{}", cfg.get(id).active().map(|a| a.id.as_str()).unwrap_or("sys"))
}

/// Penanda teks error "agent belum login" (dipakai UI untuk menawarkan tombol Masuk).
pub const NEEDS_LOGIN: &str = " belum login.";

fn auth_hint(def: &AgentDef, e: &RpcError) -> String {
    if e.is_auth() {
        // Rincian server (sering panjang dan teknis, mis. daftar metode auth + jalur berkas) cukup pesan utamanya.
        let short: String = e.message.chars().take(120).collect();
        if def.login.is_empty() {
            return format!("{}{NEEDS_LOGIN} Pilih Masuk di Pengaturan > Model > Agent CLI, lalu coba lagi. ({short})", def.name);
        }
        format!("{}{NEEDS_LOGIN} Pilih Masuk di Pengaturan > Model > Agent CLI (atau jalankan `{}` di terminal), lalu coba lagi. ({short})", def.name, def.login)
    } else {
        format!("{}: {}", def.name, e.describe())
    }
}

fn missing_text(def: &AgentDef, m: &Missing) -> String {
    match m {
        Missing::Cli => format!("CLI `{}` tidak ditemukan. Pasang {} lalu login dengan `{}`.", def.cli, def.name, def.login),
        Missing::Adapter { .. } => format!("Adaptor ACP {} belum dipasang. Buka Pengaturan > Model > Agent CLI lalu pilih Pasang.", def.name),
        Missing::Agent => format!("Program {} belum dipasang. Buka Pengaturan > Model > Agent CLI lalu pilih Pasang.", def.name),
        Missing::Node => format!("Node.js tidak ditemukan; adaptor ACP butuh Node.js. Buka Pengaturan > Model > Agent CLI lalu pilih Pasang untuk {}.", def.name),
        Missing::Command(c) => format!("Perintah agent `{c}` tidak ditemukan."),
    }
}

impl AcpHost {
    pub fn new(root: PathBuf) -> Self {
        let config = AgentsConfig::load(&root.join("agents.json"));
        let models = std::fs::read_to_string(root.join("models.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let commands = std::fs::read_to_string(root.join("commands.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let st = State { config, models, commands, permission_mode: "ask".into(), ..Default::default() };
        // Agent katalog yang sudah dipasang (P3) didaftarkan sebelum konfigurasi/sesi memakainya.
        super::catalog::scan(&root.join("tools"));
        AcpHost(Arc::new(Inner { root, st: Mutex::new(st), subs: Mutex::new(vec![]), spawn_lock: Mutex::new(()), epoch: AtomicU64::new(1), perm_seq: AtomicU64::new(1) }))
    }

    fn tools_dir(&self) -> PathBuf {
        self.0.root.join("tools")
    }
    fn scratch_dir(&self) -> PathBuf {
        let d = self.0.root.join("scratch");
        let _ = std::fs::create_dir_all(&d);
        d
    }
    /// Folder data Zandor (`<app_data>`): induk folder `acp`.
    fn zandor_paths(&self) -> zandor::Paths {
        zandor::Paths::new(self.0.root.parent().unwrap_or(&self.0.root))
    }

    /// Server MCP Zandor untuk sesi ini (alat yang sama dengan plugin OpenCode). Kosong bila dimatikan lewat
    /// `ZANDOR_ACP_NO_MCP` (uji) atau exe tidak diketahui.
    fn mcp_servers(&self, zsid: &str, dir: &str) -> Value {
        if std::env::var_os("ZANDOR_ACP_NO_MCP").is_some() {
            return json!([]);
        }
        let data = self.zandor_paths().data;
        let mut v: Vec<Value> = mcp::acp_server(&data, zsid, dir).into_iter().collect();
        v.extend(crate::core::mcp_user::acp_servers(&crate::core::mcp_user::load(&data)));
        json!(v)
    }

    fn sess_path(&self, zsid: &str) -> PathBuf {
        let safe: String = zsid.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
        self.0.root.join("sessions").join(format!("{safe}.json"))
    }

    // ---------------- langganan event ----------------

    pub fn subscribe(&self, dir: &str, stop: Arc<AtomicBool>, f: EventFn) {
        let mut subs = lock(&self.0.subs);
        subs.retain(|s| !s.stop.load(Ordering::Relaxed));
        subs.push(Sub { dir: key(dir), stop, f });
    }

    pub(crate) fn emit(&self, dir: &str, ev: EngineEvent) {
        let k = key(dir);
        let subs: Vec<EventFn> = lock(&self.0.subs).iter().filter(|s| !s.stop.load(Ordering::Relaxed) && s.dir == k).map(|s| s.f.clone()).collect();
        for f in subs {
            f(ev.clone());
        }
    }

    // ---------------- konfigurasi & status ----------------

    pub fn config(&self, id: &str) -> agents::AgentConfig {
        lock(&self.0.st).config.get(id)
    }

    pub fn set_enabled(&self, id: &str, on: bool) -> Result<(), String> {
        self.edit_config(id, !on, |c| {
            c.enabled = on;
            Ok(())
        })
    }

    /// Ubah konfigurasi satu agent lalu simpan. `restart` = hentikan proses agent yang berjalan (mis. ganti akun),
    /// sesi berikutnya menjalankannya lagi dengan konfigurasi baru.
    fn edit_config(&self, id: &str, restart: bool, f: impl FnOnce(&mut agents::AgentConfig) -> Result<(), String>) -> Result<(), String> {
        let def = agents::by_id(id).ok_or("agent tidak dikenal")?;
        let conn = {
            let mut st = lock(&self.0.st);
            let mut cfg = st.config.get(id);
            f(&mut cfg)?;
            let mut next = st.config.clone();
            next.agents.insert(id.to_string(), cfg);
            next.save(&self.0.root.join("agents.json"))?;
            st.config = next;
            if restart {
                st.errors.remove(def.id);
                let keys: Vec<String> = st.agents.iter().filter(|(_, a)| a.agent == def.id).map(|(k, _)| k.clone()).collect();
                keys.iter().filter_map(|k| st.agents.remove(k)).collect()
            } else {
                vec![]
            }
        };
        for rt in conn {
            rt.conn.kill();
        }
        Ok(())
    }

    // ---------------- akun & login ----------------

    /// Tambah akun terpisah (folder home sendiri). Hasil = id akun.
    pub fn add_account(&self, id: &str, label: &str) -> Result<String, String> {
        let def = agents::by_id(id).ok_or("agent tidak dikenal")?;
        let label = label.trim();
        if label.is_empty() || label.chars().count() > 60 {
            return Err("nama akun wajib diisi (maks. 60 karakter)".into());
        }
        let acc = format!("a{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
        let dir = agents::account_dir(&self.0.root, def, &acc).ok_or("id akun tidak sah")?;
        agents::prepare_account(def, &dir)?;
        self.edit_config(id, false, |c| {
            c.accounts.push(agents::AgentAccount { id: acc.clone(), label: label.to_string() });
            Ok(())
        })?;
        Ok(acc)
    }

    pub fn rename_account(&self, id: &str, acc: &str, label: &str) -> Result<(), String> {
        let label = label.trim();
        if label.is_empty() || label.chars().count() > 60 {
            return Err("nama akun wajib diisi (maks. 60 karakter)".into());
        }
        self.edit_config(id, false, |c| {
            let a = c.accounts.iter_mut().find(|a| a.id == acc).ok_or("akun tidak ditemukan")?;
            a.label = label.to_string();
            Ok(())
        })
    }

    /// Pakai akun `acc` (None = login sistem). Proses agent dimulai ulang dengan home akun itu.
    pub fn set_active_account(&self, id: &str, acc: Option<&str>) -> Result<(), String> {
        self.edit_config(id, true, |c| {
            if let Some(a) = acc {
                if !c.accounts.iter().any(|x| x.id == a) {
                    return Err("akun tidak ditemukan".into());
                }
            }
            c.active_account = acc.map(String::from);
            Ok(())
        })
    }

    /// Hapus akun beserta foldernya (termasuk kredensial akun itu). Akun aktif → kembali ke login sistem.
    pub fn remove_account(&self, id: &str, acc: &str) -> Result<(), String> {
        let def = agents::by_id(id).ok_or("agent tidak dikenal")?;
        let dir = agents::account_dir(&self.0.root, def, acc).ok_or("id akun tidak sah")?;
        if login::view(id).is_some_and(|v| v.account.as_deref() == Some(acc) && v.done.is_none()) {
            login::cancel(id);
        }
        let was_active = self.config(id).active_account.as_deref() == Some(acc);
        self.edit_config(id, was_active, |c| {
            c.accounts.retain(|a| a.id != acc);
            if was_active {
                c.active_account = None;
            }
            Ok(())
        })?;
        agents::remove_account_dir(def, &dir)
    }

    /// Mulai login CLI untuk akun `acc` (None = login sistem).
    pub fn start_login(&self, id: &str, acc: Option<&str>) -> Result<(), String> {
        let def = agents::by_id(id).ok_or("agent tidak dikenal")?;
        if let Some(a) = acc {
            if !self.config(id).accounts.iter().any(|x| x.id == a) {
                return Err("akun tidak ditemukan".into());
            }
        }
        let plan = agents::login_launch(def, acc, &self.0.root, &self.tools_dir())?;
        // Login lewat biner ACP: setelah sukses, pengaturan server ditandai agar sesi berikutnya memakai login itu.
        let on_ok: Option<Box<dyn FnOnce() -> Result<(), String> + Send>> = match (plan.acp_method, plan.home.clone()) {
            (Some(m), Some(home)) => Some(Box::new(move || agents::mark_acp_login(&home, m).map_err(|e| format!("login berhasil, tetapi gagal menyimpan pengaturan: {e}")))),
            _ => None,
        };
        login::start(def.id, acc.map(String::from), &plan.launch, &self.scratch_dir(), plan.acp_method, on_ok)
    }

    /// Login selesai dengan sukses: proses agent akun itu dimulai ulang agar memakai kredensial baru.
    pub fn login_finished(&self, id: &str, acc: Option<&str>) {
        lock(&self.0.st).verified.insert(format!("{id}|{}", acc.unwrap_or("sys")), true);
        // Hanya akun yang sedang dipakai yang perlu dimulai ulang.
        let restart = self.config(id).active_account.as_deref() == acc;
        let _ = self.edit_config(id, restart, |_| Ok(()));
    }

    /// Status masuk per akun: (None = login sistem | Some(id), sudah masuk?).
    pub fn account_sign_in(&self, id: &str) -> Vec<(Option<String>, Option<bool>)> {
        let Some(def) = agents::by_id(id) else { return vec![] };
        let cfg = self.config(id);
        let verified = lock(&self.0.st).verified.clone();
        let known = |acc: &str| verified.get(&format!("{id}|{acc}")).copied();
        let mut v = vec![(None, agents::signed_in(def, None).or_else(|| known("sys")))];
        for a in &cfg.accounts {
            let dir = agents::account_dir(&self.0.root, def, &a.id);
            v.push((Some(a.id.clone()), dir.and_then(|d| agents::signed_in(def, Some(&d))).or_else(|| known(&a.id))));
        }
        v
    }

    /// Identitas (email · paket) per akun yang terbaca.
    pub fn account_identity(&self, id: &str) -> Vec<(Option<String>, String)> {
        let Some(def) = agents::by_id(id) else { return vec![] };
        let mut v: Vec<(Option<String>, String)> = agents::account_identity(def, None).map(|e| (None, e)).into_iter().collect();
        for a in &self.config(id).accounts {
            if let Some(e) = agents::account_dir(&self.0.root, def, &a.id).and_then(|d| agents::account_identity(def, Some(&d))) {
                v.push((Some(a.id.clone()), e));
            }
        }
        v
    }

    /// Folder home akun aktif (None = login sistem / home bawaan CLI). Dipakai pembaca kuota.
    pub fn active_home(&self, id: &str) -> Option<PathBuf> {
        let def = agents::by_id(id)?;
        let cfg = self.config(id);
        agents::account_dir(&self.0.root, def, &cfg.active()?.id).map(|d| agents::cli_home(def, &d))
    }

    /// Nama akun aktif untuk tampilan (None = login sistem).
    pub fn active_label(&self, id: &str) -> Option<String> {
        self.config(id).active().map(|a| a.label.clone())
    }

    pub fn status(&self, id: &str) -> Option<AgentStatus> {
        let def = agents::by_id(id)?;
        let mut s = {
            let st = lock(&self.0.st);
            let cfg = st.config.get(id);
            AgentStatus {
                id: def.id,
                name: def.name,
                login: def.login,
                needs_adapter: def.adapter.is_some(),
                enabled: cfg.enabled,
                launch: agents::resolve(def, &cfg, &self.tools_dir()).map(|l| l.display()),
                cli: agents::login_program(def, &self.tools_dir()),
                models: st.models.get(id).map(Vec::len).unwrap_or(0),
                running: st.agents.values().any(|a| a.agent == def.id && a.conn.alive()),
                error: st.errors.get(def.id).cloned(),
                accounts: cfg.accounts.clone(),
                active_account: cfg.active().map(|a| a.id.clone()),
                signed_in: vec![],
                identity: vec![],
            }
        };
        s.signed_in = self.account_sign_in(id);
        s.identity = self.account_identity(id);
        Some(s)
    }

    /// `true` sekali bila opsi tambahan model berubah (UI perlu memuat ulang daftar model).
    pub fn take_models_dirty(&self) -> bool {
        std::mem::take(&mut lock(&self.0.st).models_dirty)
    }

    /// Pilihan opsi tambahan per model dari pengguna; diterapkan di giliran berikutnya (`apply_settings`).
    pub fn set_model_extras(&self, map: HashMap<String, HashMap<String, String>>) {
        lock(&self.0.st).model_extras = map;
    }

    pub fn set_permission_mode(&self, mode: &str) {
        lock(&self.0.st).permission_mode = mode.to_string();
    }

    /// Setel atau hapus override mode izin khusus untuk sesi `zsid` (tanpa mengubah mode global).
    pub fn set_session_permission_mode(&self, zsid: &str, mode: Option<&str>) {
        let mut st = lock(&self.0.st);
        match mode.filter(|m| !m.is_empty()) {
            Some(m) => {
                st.session_permission_modes.insert(zsid.to_string(), m.to_string());
            }
            None => {
                st.session_permission_modes.remove(zsid);
            }
        }
    }

    /// Mode izin efektif untuk sesi `zsid`: override sesi bila ada, selain itu mode global.
    #[allow(dead_code)]
    pub fn effective_permission_mode(&self, zsid: &str) -> String {
        let st = lock(&self.0.st);
        st.session_permission_modes.get(zsid).cloned().unwrap_or_else(|| st.permission_mode.clone())
    }

    /// Model semua agent yang aktif (dari cache; diperbarui setiap sesi baru dan lewat `refresh_models`).
    pub fn models(&self) -> Vec<ModelOption> {
        let st = lock(&self.0.st);
        let mut out = vec![];
        for def in agents::all() {
            if !st.config.get(def.id).enabled {
                continue;
            }
            for m in st.models.get(def.id).into_iter().flatten() {
                out.push(ModelOption {
                    provider_id: def.provider_id.into(),
                    provider_name: def.name.into(),
                    model_id: m.id.clone(),
                    name: m.name.clone(),
                    variants: m.variants.clone(),
                    default_variant: m.default_variant.clone(),
                    context_limit: m.context,
                    output_limit: None,
                    reasoning: Some(!m.variants.is_empty()),
                    tool_call: Some(true),
                    attachment: Some(m.image),
                    inputs: if m.image { vec!["text".into(), "image".into()] } else { vec!["text".into()] },
                    price: None,
                    extras: m.extras.clone(),
                });
            }
        }
        out
    }

    /// Agent aktif yang daftar modelnya belum pernah diambil (untuk pengambilan awal di latar).
    pub fn agents_needing_models(&self) -> Vec<&'static str> {
        let st = lock(&self.0.st);
        agents::all().into_iter().filter(|d| st.config.get(d.id).enabled && st.models.get(d.id).is_none_or(Vec::is_empty)).map(|d| d.id).collect()
    }

    fn record_models(&self, def: &AgentDef, result: &Value, caps: &Value) {
        let mut list = extract_models(result);
        if list.is_empty() {
            return;
        }
        let image = caps.pointer("/promptCapabilities/image").and_then(Value::as_bool).unwrap_or(false);
        for m in &mut list {
            m.image = image;
        }
        let mut st = lock(&self.0.st);
        if let Some(old) = st.models.get(def.id) {
            for m in &mut list {
                m.context = old.iter().find(|o| o.id == m.id).and_then(|o| o.context);
            }
        }
        st.models.insert(def.id.to_string(), list);
        let _ = std::fs::create_dir_all(&self.0.root);
        let _ = std::fs::write(self.0.root.join("models.json"), serde_json::to_string(&st.models).unwrap_or_default());
    }

    /// Uji agent: jalankan, buka sesi sementara, ambil daftar model. Hasil = jumlah model.
    pub fn refresh_models(&self, id: &str) -> Result<usize, String> {
        let def = agents::by_id(id).ok_or("agent tidak dikenal")?;
        let r = (|| -> Result<usize, String> {
            let (conn, caps, _) = self.ensure_conn(def, &self.scratch_dir())?;
            let res = conn.request("session/new", json!({ "cwd": self.scratch_dir(), "mcpServers": [] }), Some(Duration::from_secs(120))).map_err(|e| auth_hint(def, &e))?;
            self.record_models(def, &res, &caps);
            if let Some(sid) = res.get("sessionId").and_then(Value::as_str) {
                self.close_session(&conn, &caps, sid);
            }
            Ok(extract_models(&res).len())
        })();
        let mut st = lock(&self.0.st);
        match &r {
            Ok(_) => {
                let k = acc_key(def.id, &st.config);
                st.verified.insert(k, true);
                st.errors.remove(def.id)
            }
            Err(e) => {
                if e.contains(def.login) {
                    let k = acc_key(def.id, &st.config);
                    st.verified.insert(k, false);
                }
                st.errors.insert(def.id, e.clone())
            }
        };
        r
    }

    pub fn install(&self, id: &str) -> Result<(), String> {
        let def = agents::by_id(id).ok_or("agent tidak dikenal")?;
        agents::install(def, &self.tools_dir())
    }

    /// Katalog ACP Registry (cadangan terakhir, tanpa jaringan).
    pub fn catalog_cached(&self) -> Vec<super::catalog::CatalogEntry> {
        super::catalog::cached(&self.tools_dir())
    }

    /// Katalog ACP Registry terbaru. Memblokir; panggil dari latar.
    /// Unduh ikon registry yang belum ada. Memblokir; panggil dari latar. Hasil: jumlah ikon baru.
    pub fn catalog_fetch_icons(&self, entries: &[super::catalog::CatalogEntry]) -> usize {
        super::catalog::fetch_icons(&self.tools_dir(), entries)
    }

    pub fn catalog_refresh(&self) -> Result<Vec<super::catalog::CatalogEntry>, String> {
        super::catalog::refresh(&self.tools_dir())
    }

    /// Pasang agent dari katalog lalu aktifkan (pengguna memilihnya sendiri). Memblokir; panggil dari latar.
    pub fn catalog_install(&self, e: &super::catalog::CatalogEntry) -> Result<&'static str, String> {
        let def = super::catalog::install(e, &self.tools_dir())?;
        self.set_enabled(def.id, true)?;
        Ok(def.id)
    }

    /// Hapus agent katalog: proses dihentikan, program dihapus, model dan konfigurasinya dibuang.
    pub fn catalog_remove(&self, id: &str) -> Result<(), String> {
        if !super::catalog::is_catalog(id) {
            return Err("hanya agent dari katalog yang bisa dihapus".into());
        }
        if agents::by_id(id).is_some() {
            self.edit_config(id, true, |c| {
                c.enabled = false;
                Ok(())
            })?;
        }
        super::catalog::uninstall(id, &self.tools_dir())?;
        let mut st = lock(&self.0.st);
        st.models.remove(id);
        let _ = std::fs::write(self.0.root.join("models.json"), serde_json::to_string(&st.models).unwrap_or_default());
        st.errors.remove(id);
        let mut next = st.config.clone();
        next.agents.remove(id);
        next.save(&self.0.root.join("agents.json"))?;
        st.config = next;
        Ok(())
    }

    // ---------------- proses agent ----------------

    fn ensure_conn(&self, def: &'static AgentDef, cwd: &Path) -> Result<(Arc<Conn>, Value, u64), String> {
        let _g = lock(&self.0.spawn_lock);
        let rt_key = format!("{}|{}", def.id, key(&cwd.display().to_string()));
        let cfg = {
            let mut st = lock(&self.0.st);
            if let Some(rt) = st.agents.get_mut(&rt_key).filter(|a| a.conn.alive()) {
                rt.last_used = Instant::now();
                return Ok((rt.conn.clone(), rt.caps.clone(), rt.epoch));
            }
            st.config.get(def.id)
        };
        let mut launch = agents::resolve(def, &cfg, &self.tools_dir()).map_err(|m| missing_text(def, &m))?;
        // Akun terpisah: CLI memakai folder home akun aktif (kredensial sendiri).
        // Env bawaan program (mis. penanda mode ACP dari registry) tetap ikut.
        launch.env_set.extend(agents::active_env(def, &cfg, &self.0.root)?);
        launch.env_set.extend(agents::run_env(def));
        let epoch = self.0.epoch.fetch_add(1, Ordering::Relaxed);
        let weak: Weak<Inner> = Arc::downgrade(&self.0);
        let conn = Conn::spawn(&launch, cwd, move |m| {
            if let Some(inner) = weak.upgrade() {
                AcpHost(inner).incoming(def, epoch, m);
            }
        })?;
        let init = conn
            .request(
                "initialize",
                json!({
                    "protocolVersion": PROTOCOL_VERSION,
                    // Agent memakai alat bawaannya sendiri untuk berkas dan terminal.
                    "clientCapabilities": { "fs": { "readTextFile": false, "writeTextFile": false }, "terminal": false },
                    "clientInfo": { "name": "zandor", "title": "Zandor", "version": env!("CARGO_PKG_VERSION") }
                }),
                Some(Duration::from_secs(120)),
            )
            .map_err(|e| {
                conn.kill();
                auth_hint(def, &e)
            })?;
        let caps = init.get("agentCapabilities").cloned().unwrap_or(Value::Null);
        let dir_key = key(&cwd.display().to_string());
        let scratch = dir_key == key(&self.scratch_dir().display().to_string());
        lock(&self.0.st).agents.insert(rt_key, AgentRt { agent: def.id, conn: conn.clone(), caps: caps.clone(), epoch, dir_key, scratch, last_used: Instant::now() });
        Ok((conn, caps, epoch))
    }

    /// Thread latar yang mematikan proses agent menganggur (lihat `set_session_idle`/`IDLE_SCRATCH`).
    fn start_reaper(&self) {
        let weak: Weak<Inner> = Arc::downgrade(&self.0);
        let _ = std::thread::Builder::new().name("zandor-acp-reaper".into()).spawn(move || loop {
            std::thread::sleep(REAP_EVERY);
            let Some(inner) = weak.upgrade() else { return };
            AcpHost(inner).reap_idle(Instant::now());
        });
    }

    /// Matikan proses agent yang menganggur. Proses tidak disentuh selama ada giliran/permintaan berjalan, izin
    /// yang menunggu jawaban, atau job latar (dev server, dll.) yang masih hidup di foldernya.
    fn reap_idle(&self, now: Instant) -> usize {
        let live_jobs = live_job_dirs(&zandor::Paths::new(self.0.root.parent().unwrap_or(&self.0.root)).jobs());
        let victims: Vec<AgentRt> = {
            let mut st = lock(&self.0.st);
            let keys: Vec<String> = st
                .agents
                .iter()
                .filter(|(_, rt)| {
                    let limit = if rt.scratch { IDLE_SCRATCH } else { session_idle() };
                    let turn = st.sessions.values().any(|s| s.live_gen == Some(rt.epoch) && s.turn.is_some());
                    let perm = st.perms.values().any(|p| p.epoch == rt.epoch);
                    idle_victim(now.saturating_duration_since(rt.last_used), limit, rt.conn.in_flight(), turn || perm, live_jobs.contains(&rt.dir_key))
                })
                .map(|(k, _)| k.clone())
                .collect();
            keys.iter().filter_map(|k| st.agents.remove(k)).collect()
        };
        for rt in &victims {
            rt.conn.kill();
        }
        self.release_idle_transcripts();
        victims.len()
    }

    /// Lepas transkrip sesi yang tidak sedang dipakai (tanpa agent hidup, giliran, izin, atau pertanyaan) dari peta
    /// sesi; isinya sudah tersimpan di berkas dan dibaca lagi saat dibutuhkan (`peek`/`load_sess`).
    fn release_idle_transcripts(&self) {
        let mut st = lock(&self.0.st);
        let live: HashSet<u64> = st.agents.values().map(|a| a.epoch).collect();
        let busy: HashSet<String> = st.perms.values().map(|p| p.zsid.clone()).chain(st.questions.values().map(|q| q.session_id.clone())).collect();
        let ids: Vec<String> = st
            .sessions
            .iter()
            .filter(|(id, s)| (s.exists || !s.messages.is_empty()) && s.skill_hint.is_none() && s.turn.is_none() && s.live_gen.is_none_or(|g| !live.contains(&g)) && !busy.contains(*id) && s.acp_sid.as_ref().is_none_or(|a| !st.loading.contains(a)))
            .map(|(id, _)| id.clone())
            .collect();
        for id in ids {
            // Simpan dulu di bawah kunci (pembaca berkas berikutnya tidak melihat isi lama); gagal simpan = tetap di memori.
            let Some(s) = st.sessions.get_mut(&id) else { continue };
            if !self.save(&id, s) {
                continue;
            }
            st.sessions.remove(&id);
            // Termasuk sesi ACP lama yang disisakan revert (`cut` tidak menghapusnya).
            st.by_acp.retain(|_, z| z != &id);
        }
    }

    fn close_session(&self, conn: &Conn, caps: &Value, sid: &str) {
        if caps.pointer("/sessionCapabilities/close").is_some() {
            let _ = conn.request("session/close", json!({ "sessionId": sid }), Some(Duration::from_secs(10)));
        }
    }

    fn incoming(&self, def: &'static AgentDef, epoch: u64, m: Incoming) {
        if !matches!(m, Incoming::Closed) {
            if let Some(rt) = lock(&self.0.st).agents.values_mut().find(|a| a.epoch == epoch) {
                rt.last_used = Instant::now();
            }
        }
        match m {
            Incoming::Notification { method, params } if method == "session/update" => {
                let sid = params.get("sessionId").and_then(Value::as_str).unwrap_or("").to_string();
                if let Some(upd) = params.get("update") {
                    self.on_update(&sid, upd);
                }
            }
            Incoming::Notification { .. } => {}
            Incoming::Request { id, method, params } if method == "session/request_permission" => self.on_permission(def, epoch, id, &params),
            Incoming::Request { id, .. } => {
                // fs/terminal tidak diiklankan; permintaan lain ditolak dengan jelas.
                if let Some(c) = self.conn_of(def.id, epoch) {
                    c.respond(id, Err(RpcError::new(-32601, "metode tidak didukung oleh Zandor")));
                }
            }
            Incoming::Closed => self.on_closed(def, epoch),
        }
    }

    fn conn_of(&self, agent: &str, epoch: u64) -> Option<Arc<Conn>> {
        lock(&self.0.st).agents.values().find(|a| a.agent == agent && a.epoch == epoch).map(|a| a.conn.clone())
    }

    fn on_closed(&self, def: &AgentDef, epoch: u64) {
        let mut st = lock(&self.0.st);
        st.agents.retain(|_, a| !(a.agent == def.id && a.epoch == epoch));
        for s in st.sessions.values_mut() {
            if s.live_gen == Some(epoch) {
                s.live_gen = None;
            }
        }
        st.perms.retain(|_, p| p.epoch != epoch);
    }

    // ---------------- sesi & transkrip ----------------

    fn load_sess<'a>(&self, st: &'a mut State, zsid: &str, dir: Option<&str>) -> &'a mut Sess {
        if !st.sessions.contains_key(zsid) {
            let file: Option<SessFile> = std::fs::read_to_string(self.sess_path(zsid)).ok().and_then(|t| serde_json::from_str(&t).ok());
            let s = match file {
                Some(f) => Sess { dir: f.dir, agent: f.agent, acp_sid: f.acp_session_id, messages: f.messages, todos: f.todos, synced_at: f.synced_at, oc_synced_at: f.oc_synced_at, reverted: f.reverted, compact_at: f.compact_at, account: f.account, ctx_hash: f.ctx_hash, tool_calls: f.tool_calls, exists: true, ..Default::default() },
                None => Sess { dir: dir.unwrap_or_default().to_string(), ..Default::default() },
            };
            if let Some(a) = &s.acp_sid {
                st.by_acp.insert(a.clone(), zsid.to_string());
            }
            st.sessions.insert(zsid.to_string(), s);
        }
        let s = st.sessions.get_mut(zsid).expect("sesi baru dimasukkan");
        if s.dir.is_empty() {
            s.dir = dir.unwrap_or_default().to_string();
        }
        s
    }

    fn save(&self, zsid: &str, s: &mut Sess) -> bool {
        let f = SessFile { version: 1, dir: s.dir.clone(), agent: s.agent.clone(), acp_session_id: s.acp_sid.clone(), messages: s.messages.clone(), todos: s.todos.clone(), synced_at: s.synced_at, oc_synced_at: s.oc_synced_at, reverted: s.reverted.clone(), compact_at: s.compact_at, account: s.account.clone(), ctx_hash: s.ctx_hash, tool_calls: s.tool_calls };
        let p = self.sess_path(zsid);
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = p.with_extension("json.tmp");
        let ok = std::fs::write(&tmp, serde_json::to_string(&f).unwrap_or_default()).and_then(|_| std::fs::rename(&tmp, &p)).is_ok();
        if ok {
            s.exists = true;
        }
        ok
    }

    /// Ada transkrip ACP untuk sesi ini (tanpa membuat entri baru).
    fn has(&self, zsid: &str) -> bool {
        lock(&self.0.st).sessions.get(zsid).is_some_and(|s| s.exists || !s.messages.is_empty()) || self.sess_path(zsid).is_file()
    }

    /// Baca transkrip tanpa memasukkannya ke `State::sessions`: entri di peta hanya untuk sesi yang sedang diubah
    /// (giliran, revert, …). Dulu setiap baca (buka sesi, daftar sesi, pencarian, backfill pemakaian) menyimpan
    /// transkrip `Value` utuh sampai aplikasi ditutup — tumbuh mengikuti jumlah SEMUA sesi ACP.
    fn peek<R>(&self, zsid: &str, f: impl FnOnce(&[Value], Option<&Vec<Value>>) -> R) -> Option<R> {
        {
            let st = lock(&self.0.st);
            if let Some(s) = st.sessions.get(zsid) {
                return Some(f(&s.messages, s.todos.as_ref()));
            }
        }
        let file: SessFile = serde_json::from_str(&std::fs::read_to_string(self.sess_path(zsid)).ok()?).ok()?;
        Some(f(&file.messages, file.todos.as_ref()))
    }

    pub fn messages(&self, zsid: &str) -> Vec<ChatMessage> {
        if !self.has(zsid) {
            return vec![];
        }
        self.peek(zsid, |m, _| m.iter().filter_map(to_message).collect()).unwrap_or_default()
    }

    /// Daftar semua sesi ACP yang tersimpan di `<app_data>/acp/sessions/*.json` sebagai `(session_id, dir)`.
    /// Dipakai oleh backfill ledger pemakaian agar riwayat ACP tetap terpindai meski tidak terambil dari engine.
    pub fn stored_sessions(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let Ok(entries) = std::fs::read_dir(self.0.root.join("sessions")) else {
            return out;
        };
        for ent in entries.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = p.file_stem().and_then(|s| s.to_str()).filter(|s| !s.is_empty()) else {
                continue;
            };
            let dir = std::fs::read_to_string(&p)
                .ok()
                .and_then(|t| serde_json::from_str::<SessFile>(&t).ok())
                .map(|f| f.dir)
                .unwrap_or_default();
            out.push((stem.to_string(), dir));
        }
        out
    }

    /// Perubahan berkas dari tool edit/write agent ACP (OpenCode tidak melihatnya, jadi diff sesi engine kosong).
    /// `turn` = id pesan pengguna pembuka giliran (hanya giliran itu); None = seluruh sesi. Satu entri per berkas,
    /// path relatif terhadap `dir` bila di dalamnya (seperti diff engine).
    pub fn file_changes(&self, zsid: &str, dir: &str, turn: Option<&str>) -> Vec<crate::core::engine::SessionFileDiff> {
        let msgs = self.messages(zsid);
        let (from, until) = match turn {
            Some(t) => (t.to_string(), msgs.iter().filter(|m| m.info.role == Role::User && crate::core::types::msg_cmp(&m.info.id, t).is_gt()).map(|m| m.info.id.clone()).min_by(|a, b| crate::core::types::msg_cmp(a, b))),
            None => (String::new(), None),
        };
        let (slice, later): (Vec<ChatMessage>, Vec<ChatMessage>) = msgs
            .into_iter()
            .filter(|m| crate::core::types::msg_cmp(&m.info.id, &from).is_ge())
            .partition(|m| until.as_ref().is_none_or(|u| crate::core::types::msg_cmp(&m.info.id, u).is_lt()));
        let base = dir.replace('\\', "/").trim_end_matches('/').to_lowercase();
        let rel = |mut d: crate::core::engine::SessionFileDiff| {
            let norm = d.file.replace('\\', "/");
            if !base.is_empty() && norm.to_lowercase().starts_with(&format!("{base}/")) {
                d.file = norm[base.len() + 1..].to_string();
            }
            d
        };
        let mut out: Vec<(crate::core::engine::SessionFileDiff, Vec<String>)> = vec![];
        for d in crate::core::rewind::changes_from_messages(&slice, &from).into_iter().map(rel) {
            match out.iter_mut().find(|(o, _)| o.file.eq_ignore_ascii_case(&d.file)) {
                Some((o, ps)) => {
                    o.additions += d.additions;
                    o.deletions += d.deletions;
                    if !d.patch.is_empty() {
                        o.patch = if o.patch.is_empty() { d.patch.clone() } else { format!("{}\n{}", o.patch.trim_end(), d.patch) };
                        ps.push(d.patch);
                    }
                }
                None => {
                    let ps = if d.patch.is_empty() { vec![] } else { vec![d.patch.clone()] };
                    out.push((d, ps));
                }
            }
        }
        let later: Vec<_> = if out.iter().any(|(_, ps)| ps.len() > 1) { crate::core::rewind::changes_from_messages(&later, &from).into_iter().map(rel).collect() } else { vec![] };
        out.into_iter()
            .map(|(mut o, ps)| {
                // Berkas diubah beberapa kali (mis. ditulis lalu diedit): patch yang ditempel berurutan tidak bisa dibaca
                // penampil diff. Susun satu patch bersih dari isi awal ke isi akhir rentang ini.
                if ps.len() > 1 {
                    let path = if Path::new(&o.file).is_absolute() { PathBuf::from(&o.file) } else { Path::new(dir).join(&o.file) };
                    let cur = std::fs::read_to_string(&path).ok();
                    let after: Vec<String> = later.iter().filter(|d| d.file.eq_ignore_ascii_case(&o.file) && !d.patch.is_empty()).map(|d| d.patch.clone()).collect();
                    if let Some((p, a, d)) = compose_patches(cur.as_deref(), &ps, &after, &o.file) {
                        (o.patch, o.additions, o.deletions) = (p, a, d);
                    }
                }
                o
            })
            .collect()
    }

    /// Tampilkan kartu pertanyaan dari tool `zandor_question` (server MCP) di sesi ini, lewat jalur event yang sama
    /// dengan pertanyaan engine (panel Chat, dok "Menunggu Anda", notifikasi).
    pub fn ask_question(&self, dir: &str, q: QuestionRequest) {
        lock(&self.0.st).questions.insert(q.id.clone(), q.clone());
        self.emit(dir, EngineEvent::QuestionAsked(q));
    }

    /// Kartu pertanyaan sesi ini yang belum dijawab saat giliran berakhir: tutup (tool di agent sudah berhenti).
    fn close_questions(&self, zsid: &str, dir: &str) {
        let ids: Vec<String> = {
            let mut st = lock(&self.0.st);
            let ids: Vec<String> = st.questions.iter().filter(|(k, q)| q.session_id == zsid && !st.detached_questions.contains(*k)).map(|(k, _)| k.clone()).collect();
            for k in &ids {
                st.questions.remove(k);
            }
            ids
        };
        for id in ids {
            self.emit(dir, EngineEvent::QuestionClosed { session_id: zsid.into(), request_id: id, answered: false });
        }
    }

    /// Kartu pertanyaan ACP yang masih menunggu (dimuat ulang bersama pertanyaan engine saat sesi dibuka).
    pub fn questions(&self) -> Vec<QuestionRequest> {
        lock(&self.0.st).questions.values().cloned().collect()
    }

    /// Pertanyaan sudah dijawab/dilewati pengguna.
    pub fn question_done(&self, id: &str) {
        let mut st = lock(&self.0.st);
        st.questions.remove(id);
        st.detached_questions.remove(id);
    }

    /// Tool pertanyaan berhenti menunggu, tetapi kartunya tetap tampil; jawabannya nanti dikirim sebagai pesan baru.
    pub fn detach_question(&self, id: &str) {
        lock(&self.0.st).detached_questions.insert(id.to_string());
    }
    pub fn is_detached_question(&self, id: &str) -> bool {
        lock(&self.0.st).detached_questions.contains(id)
    }

    /// Perintah garis miring yang diiklankan agent ini (kosong sampai agent pernah mengirimnya).
    pub fn commands(&self, provider_id: &str) -> Vec<crate::core::engine::EngineCommand> {
        let Some(def) = agents::by_provider(provider_id) else { return vec![] };
        let st = lock(&self.0.st);
        st.commands
            .get(def.id)
            .into_iter()
            .flatten()
            .filter_map(|c| {
                let name = c.get("name").and_then(Value::as_str)?.trim_start_matches('/').to_string();
                let hint = c.pointer("/input/hint").and_then(Value::as_str).map(String::from);
                Some(crate::core::engine::EngineCommand { name, description: c.get("description").and_then(Value::as_str).filter(|d| !d.is_empty()).map(String::from), source: Some(def.name.to_string()), hints: hint.into_iter().collect() })
            })
            .collect()
    }

    pub fn owns_message(&self, zsid: &str, mid: &str) -> bool {
        if !self.has(zsid) {
            return false;
        }
        let mut st = lock(&self.0.st);
        self.load_sess(&mut st, zsid, None).messages.iter().any(|m| m.pointer("/info/id").and_then(Value::as_str) == Some(mid))
    }

    pub fn message_created(&self, zsid: &str, mid: &str) -> Option<f64> {
        self.messages(zsid).into_iter().find(|m| m.info.id == mid).map(|m| m.info.created)
    }

    pub fn todos(&self, zsid: &str) -> Option<Vec<Todo>> {
        if !self.has(zsid) {
            return None;
        }
        self.peek(zsid, |_, t| t.map(|t| to_todos(Some(&Value::Array(t.clone()))))).flatten()
    }

    pub fn busy(&self, zsid: &str) -> bool {
        lock(&self.0.st).sessions.get(zsid).is_some_and(|s| s.turn.is_some())
    }

    /// Waktu aktivitas ACP terakhir (untuk urutan sidebar).
    pub fn last_activity(&self, zsid: &str) -> Option<f64> {
        if !self.has(zsid) {
            return None;
        }
        let live = lock(&self.0.st).sessions.contains_key(zsid);
        let mtime = std::fs::metadata(self.sess_path(zsid)).and_then(|m| m.modified()).ok();
        if let (false, Some(t)) = (live, mtime) {
            if let Some((at, v)) = lock(&self.0.st).activity.get(zsid) {
                if *at == t {
                    return *v;
                }
            }
        }
        let v = self.messages(zsid).iter().map(|m| m.info.completed.unwrap_or(m.info.created)).reduce(f64::max);
        if let (false, Some(t)) = (live, mtime) {
            lock(&self.0.st).activity.insert(zsid.to_string(), (t, v));
        }
        v
    }

    pub fn permissions(&self, dir: &str) -> Vec<PermissionRequest> {
        let k = key(dir);
        let st = lock(&self.0.st);
        st.perms.values().filter(|p| st.sessions.get(&p.zsid).is_some_and(|s| key(&s.dir) == k)).map(|p| p.req.clone()).collect()
    }

    pub fn forget(&self, zsid: &str) {
        let mut st = lock(&self.0.st);
        st.session_permission_modes.remove(zsid);
        st.activity.remove(zsid);
        if let Some(s) = st.sessions.remove(zsid) {
            if let Some(a) = s.acp_sid {
                st.by_acp.remove(&a);
            }
        }
        let _ = std::fs::remove_file(self.sess_path(zsid));
        let safe: String = zsid.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
        if !safe.is_empty() {
            let _ = std::fs::remove_dir_all(self.0.root.join("attachments").join(safe));
        }
    }

    /// Buang pesan ACP sejak `cutoff` (waktu dibuat ≥ cutoff, atau id ≥ `from_id`). Konteks agent ikut tidak sah:
    /// giliran berikutnya membuka sesi ACP baru dengan riwayat yang tersisa.
    pub fn truncate(&self, zsid: &str, from_id: Option<&str>, cutoff: Option<f64>) -> usize {
        self.cut(zsid, from_id, cutoff, false)
    }

    /// Seperti `truncate`, tetapi bagian yang dipotong disimpan sehingga bisa dikembalikan dengan `unrevert`
    /// sampai prompt berikutnya (perilaku revert OpenCode). Revert berulang menumpuk ke simpanan yang sama.
    pub fn revert(&self, zsid: &str, from_id: Option<&str>, cutoff: Option<f64>) -> usize {
        self.cut(zsid, from_id, cutoff, true)
    }

    fn cut(&self, zsid: &str, from_id: Option<&str>, cutoff: Option<f64>, stash: bool) -> usize {
        if !self.has(zsid) {
            return 0;
        }
        let mut st = lock(&self.0.st);
        let s = self.load_sess(&mut st, zsid, None);
        if s.turn.is_some() {
            return 0;
        }
        let cut = |m: &Value| {
            let id = m.pointer("/info/id").and_then(Value::as_str).unwrap_or("");
            let created = m.pointer("/info/time/created").and_then(Value::as_f64).unwrap_or(0.);
            from_id.is_some_and(|f| id >= f) || cutoff.is_some_and(|c| created >= c)
        };
        let (gone, kept): (Vec<Value>, Vec<Value>) = std::mem::take(&mut s.messages).into_iter().partition(|m| cut(m));
        s.messages = kept;
        if gone.is_empty() {
            return 0;
        }
        let removed: Vec<String> = gone.iter().filter_map(|m| m.pointer("/info/id").and_then(Value::as_str).map(String::from)).collect();
        let old = s.acp_sid.take();
        if stash {
            // Sesi ACP lama masih memuat seluruh percakapan: disimpan untuk unrevert, tidak dilepas dari indeks.
            let r = s.reverted.get_or_insert_with(|| Reverted { acp_session_id: old.clone(), synced_at: s.synced_at, ..Default::default() });
            r.messages.splice(0..0, gone);
        } else {
            s.reverted = None;
        }
        s.live_gen = None;
        s.synced_at = 0.;
        let dir = s.dir.clone();
        self.save(zsid, s);
        if let Some(a) = old.filter(|_| !stash) {
            st.by_acp.remove(&a);
        }
        drop(st);
        for mid in &removed {
            self.emit(&dir, EngineEvent::MessageRemoved { session_id: zsid.to_string(), message_id: mid.clone() });
        }
        removed.len()
    }

    /// Id pesan pertama yang sedang di-revert (penanda revert sesi untuk UI), bila ada.
    pub fn reverted_from(&self, zsid: &str) -> Option<String> {
        if !self.has(zsid) {
            return None;
        }
        let mut st = lock(&self.0.st);
        let s = self.load_sess(&mut st, zsid, None);
        s.reverted.as_ref()?.messages.first()?.pointer("/info/id").and_then(Value::as_str).map(String::from)
    }

    /// Catat isi berkas sebelum revert memulihkannya (redo). Path yang sudah tercatat tidak ditimpa: redo kembali ke
    /// keadaan sebelum revert pertama.
    pub fn stash_files(&self, zsid: &str, files: Vec<(String, Option<String>)>) {
        if !self.has(zsid) {
            return;
        }
        let mut st = lock(&self.0.st);
        let s = self.load_sess(&mut st, zsid, None);
        let Some(r) = s.reverted.as_mut() else { return };
        for (p, text) in files {
            if !r.files.iter().any(|(q, _)| q.eq_ignore_ascii_case(&p)) {
                r.files.push((p, text));
            }
        }
        self.save(zsid, s);
    }

    /// Kembalikan bagian yang di-revert: berkas ditulis ulang ke isi sebelum revert, pesan muncul lagi, dan sesi ACP
    /// lama dipakai lagi (agent masih memuat seluruh percakapan). false = tidak ada yang bisa dikembalikan.
    pub fn unrevert(&self, zsid: &str) -> Result<bool, String> {
        if !self.has(zsid) {
            return Ok(false);
        }
        let mut st = lock(&self.0.st);
        let s = self.load_sess(&mut st, zsid, None);
        if s.turn.is_some() {
            return Err("agent masih bekerja di sesi ini".into());
        }
        let Some(r) = s.reverted.take() else { return Ok(false) };
        for (p, text) in &r.files {
            let res = match text {
                Some(t) => Path::new(p).parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(p, t)),
                None if Path::new(p).exists() => std::fs::remove_file(p),
                None => Ok(()),
            };
            if let Err(e) = res {
                s.reverted = Some(r.clone());
                return Err(format!("{p}: {e}"));
            }
        }
        s.messages.extend(r.messages.iter().cloned());
        s.messages.sort_by(|a, b| a.pointer("/info/id").and_then(Value::as_str).cmp(&b.pointer("/info/id").and_then(Value::as_str)));
        // Tidak ada prompt sejak revert (prompt membuang simpanan), jadi belum ada sesi ACP pengganti.
        let fresh_since = s.acp_sid.is_none();
        if fresh_since {
            s.acp_sid = r.acp_session_id.clone();
            s.synced_at = r.synced_at;
            s.live_gen = None;
        }
        let dir = s.dir.clone();
        self.save(zsid, s);
        if let Some(a) = r.acp_session_id.as_ref().filter(|_| fresh_since) {
            st.by_acp.insert(a.clone(), zsid.to_string());
        }
        drop(st);
        for m in &r.messages {
            self.emit_message(&dir, m);
        }
        self.emit(&dir, EngineEvent::SessionUpdated { session_id: zsid.into(), revert: None, title: None, updated: Some(now()) });
        Ok(true)
    }

    /// Salin pesan ACP sebelum `cutoff` ke sesi hasil cabang (id baru, tanpa sesi ACP: konteks dioper ulang).
    pub fn copy_for_fork(&self, src: &str, dst: &str, dir: &str, cutoff: Option<f64>) {
        if !self.has(src) {
            return;
        }
        let msgs: Vec<Value> = {
            let mut st = lock(&self.0.st);
            self.load_sess(&mut st, src, None).messages.iter().filter(|m| cutoff.is_none_or(|c| m.pointer("/info/time/created").and_then(Value::as_f64).unwrap_or(0.) < c)).cloned().collect()
        };
        if msgs.is_empty() {
            return;
        }
        let mut out = vec![];
        let mut ids: HashMap<String, String> = HashMap::new();
        for mut m in msgs {
            let old = m.pointer("/info/id").and_then(Value::as_str).unwrap_or("").to_string();
            let new = ascending("msg");
            ids.insert(old, new.clone());
            m["info"]["id"] = json!(new);
            m["info"]["sessionID"] = json!(dst);
            if let Some(p) = m["info"].get("parentID").and_then(Value::as_str).and_then(|p| ids.get(p)).cloned() {
                m["info"]["parentID"] = json!(p);
            }
            for p in m["parts"].as_array_mut().into_iter().flatten() {
                p["id"] = json!(ascending("prt"));
                p["messageID"] = json!(new);
                p["sessionID"] = json!(dst);
            }
            out.push(m);
        }
        let mut st = lock(&self.0.st);
        let s = self.load_sess(&mut st, dst, Some(dir));
        s.messages = out;
        self.save(dst, s);
    }

    /// Ada pesan ACP yang belum dilihat engine OpenCode (perlu `opencode_handoff`).
    pub fn handoff_pending(&self, zsid: &str) -> bool {
        if !self.has(zsid) {
            return false;
        }
        let mut st = lock(&self.0.st);
        let s = self.load_sess(&mut st, zsid, None);
        let since = s.oc_synced_at;
        s.messages.iter().any(|m| m.pointer("/info/time/created").and_then(Value::as_f64).unwrap_or(0.) > since)
    }

    /// Catatan sintetis untuk model OpenCode: pesan ACP yang belum pernah dilihatnya (ganti dari agent ke OpenCode),
    /// maks `max_chars` (anggaran dari jendela model tujuan).
    pub fn opencode_handoff(&self, zsid: &str, max_chars: usize) -> Option<String> {
        if !self.has(zsid) {
            return None;
        }
        let mut st = lock(&self.0.st);
        let s = self.load_sess(&mut st, zsid, None);
        let since = s.oc_synced_at;
        let msgs: Vec<ChatMessage> = s.messages.iter().filter_map(to_message).filter(|m| m.info.created > since).collect();
        if msgs.is_empty() {
            return None;
        }
        s.oc_synced_at = now();
        self.save(zsid, s);
        convert::history_text(&msgs.iter().collect::<Vec<_>>(), max_chars)
    }

    // ---------------- giliran ----------------

    /// Mulai satu giliran. Kembali segera; jawaban mengalir lewat event. `history` = semua pesan sesi (engine + ACP)
    /// sebelum pesan ini, dipakai bila agent belum melihatnya.
    #[allow(clippy::too_many_arguments)]
    pub fn prompt(&self, dir: &str, zsid: &str, text: &str, provider_id: &str, model_id: &str, variant: Option<&str>, files: &[FileAttachment], synthetic: &[String], history: Vec<ChatMessage>) -> Result<(), String> {
        let def = agents::by_provider(provider_id).ok_or("provider ACP tidak dikenal")?;
        let mut st = lock(&self.0.st);
        if !st.config.get(def.id).enabled {
            return Err(format!("{} belum diaktifkan. Aktifkan di Pengaturan > Model > Agent CLI.", def.name));
        }
        let s = self.load_sess(&mut st, zsid, Some(dir));
        if s.turn.is_some() {
            return Err("agent masih bekerja di sesi ini".into());
        }
        // Prompt baru mengesahkan revert: bagian yang dipotong tidak bisa dikembalikan lagi.
        let stale = s.reverted.take().and_then(|r| r.acp_session_id);
        let t = now();
        let uid = ascending("msg");
        let mut parts = vec![convert::text_part(&ascending("prt"), &uid, zsid, "text", text, false)];
        for f in files {
            let mut p = json!({ "id": ascending("prt"), "messageID": uid, "sessionID": zsid, "type": "file", "mime": f.mime, "url": f.url });
            if let Some(n) = &f.filename {
                p["filename"] = json!(n);
            }
            parts.push(p);
        }
        for n in synthetic {
            parts.push(convert::text_part(&ascending("prt"), &uid, zsid, "text", n, true));
        }
        let mut user = json!({ "info": convert::message_info(&uid, zsid, Role::User, t, None, Some(provider_id), Some(model_id)), "parts": parts });
        // Varian dicatat agar penanda ganti model di chat bisa menunjukkan perubahan penalaran.
        if let Some(v) = variant.filter(|v| !v.is_empty()) {
            user["info"]["variant"] = json!(v);
        }
        let aid = ascending("msg");
        let mut asst = json!({ "info": convert::message_info(&aid, zsid, Role::Assistant, t + 1., Some(&uid), Some(provider_id), Some(model_id)), "parts": [] });
        if let Some(v) = variant.filter(|v| !v.is_empty()) {
            asst["info"]["variant"] = json!(v);
        }
        s.messages.push(user.clone());
        s.messages.push(asst.clone());
        s.turn = Some(Turn { mid: aid.clone(), cur: None, tools: HashMap::new(), cancelled: false, heard: false, cancel_at: None });
        let dir_s = s.dir.clone();
        self.save(zsid, s);
        if let Some(a) = stale {
            st.by_acp.remove(&a);
        }
        drop(st);
        self.emit_message(&dir_s, &user);
        self.emit_message(&dir_s, &asst);
        self.emit(&dir_s, EngineEvent::SessionStatus { session_id: zsid.into(), status: SessionRunStatus::Busy });
        if let Some(trigger) = zandor::skill_trigger(text) {
            self.skill_trigger(zsid, &dir_s, trigger, Some(text), None);
        }

        let me = self.clone();
        let (zsid, dir, model_id, variant, files, synthetic, text) = (zsid.to_string(), dir.to_string(), model_id.to_string(), variant.map(String::from), files.to_vec(), synthetic.to_vec(), text.to_string());
        std::thread::Builder::new()
            .name("zandor-acp-turn".into())
            .spawn(move || {
                let r = me.run_turn(def, &dir, &zsid, &text, &model_id, variant.as_deref(), &files, &synthetic, &history);
                me.finish(&zsid, r);
            })
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn emit_message(&self, dir: &str, m: &Value) {
        if let Some(info) = to_message_info(m.get("info")) {
            self.emit(dir, EngineEvent::MessageUpdated(info));
        }
        for p in m.get("parts").and_then(Value::as_array).into_iter().flatten() {
            if let Some(p) = to_part(Some(p)) {
                self.emit(dir, EngineEvent::PartUpdated(p));
            }
        }
    }

    /// Pastikan sesi ACP terbuka untuk sesi Zandor ini. Hasil: (id sesi ACP, baru dibuat).
    fn ensure_session(&self, def: &'static AgentDef, conn: &Arc<Conn>, caps: &Value, epoch: u64, zsid: &str, dir: &str) -> Result<(String, bool), String> {
        let account = self.config(def.id).active().map(|a| a.id.clone());
        let (prev, live) = {
            let mut st = lock(&self.0.st);
            let s = self.load_sess(&mut st, zsid, Some(dir));
            // Sesi ACP milik akun lain tidak ada di akun ini: langsung buat baru (riwayat dikirim ulang dari Zandor).
            let same = s.agent.as_deref() == Some(def.id) && s.account == account;
            (if same { s.acp_sid.clone() } else { None }, same && s.live_gen == Some(epoch))
        };
        if let (Some(sid), true) = (&prev, live) {
            return Ok((sid.clone(), false));
        }
        let mcp = self.mcp_servers(zsid, dir);
        let params = |sid: &str| json!({ "sessionId": sid, "cwd": dir, "mcpServers": mcp });
        if let Some(sid) = prev {
            // Lanjutkan sesi ACP lama (aplikasi/agent sempat dimulai ulang). resume tidak memutar ulang riwayat;
            // load memutar ulang lewat session/update, yang diabaikan karena transkrip sudah tersimpan.
            let resumed = if caps.pointer("/sessionCapabilities/resume").is_some() {
                conn.request("session/resume", params(&sid), Some(Duration::from_secs(120))).ok()
            } else if caps.get("loadSession").and_then(Value::as_bool) == Some(true) {
                lock(&self.0.st).loading.insert(sid.clone());
                let r = conn.request("session/load", params(&sid), Some(Duration::from_secs(180))).ok();
                lock(&self.0.st).loading.remove(&sid);
                r
            } else {
                None
            };
            if let Some(res) = resumed {
                let mut st = lock(&self.0.st);
                st.by_acp.insert(sid.clone(), zsid.to_string());
                let s = self.load_sess(&mut st, zsid, Some(dir));
                s.live_gen = Some(epoch);
                Self::take_session_info(s, &res);
                return Ok((sid, false));
            }
        }
        let res = conn.request("session/new", json!({ "cwd": dir, "mcpServers": mcp }), Some(Duration::from_secs(120))).map_err(|e| auth_hint(def, &e))?;
        let sid = res.get("sessionId").and_then(Value::as_str).ok_or("agent tidak memberi sessionId")?.to_string();
        self.record_models(def, &res, caps);
        let mut st = lock(&self.0.st);
        let old = self.load_sess(&mut st, zsid, Some(dir)).acp_sid.replace(sid.clone());
        if let Some(old) = old.filter(|o| *o != sid) {
            st.by_acp.remove(&old);
        }
        st.by_acp.insert(sid.clone(), zsid.to_string());
        let s = st.sessions.get_mut(zsid).expect("sesi ada");
        s.agent = Some(def.id.to_string());
        s.account = account;
        s.live_gen = Some(epoch);
        s.synced_at = 0.;
        s.ctx_hash = None;
        Self::take_session_info(s, &res);
        Ok((sid, true))
    }

    fn take_session_info(s: &mut Sess, res: &Value) {
        if let Some(c) = res.get("configOptions").filter(|c| c.is_array()) {
            s.config = c.clone();
        }
        if let Some(m) = res.get("modes").filter(|m| !m.is_null()) {
            s.modes = m.clone();
        }
        if let Some(m) = res.get("models").filter(|m| !m.is_null()) {
            s.models = m.clone();
        }
    }

    /// Terapkan model, tingkat penalaran, dan mode izin ke sesi ACP.
    fn apply_settings(&self, def: &AgentDef, conn: &Conn, zsid: &str, sid: &str, model_id: &str, variant: Option<&str>) -> Result<(), String> {
        let (config, models, modes, perm) = {
            let st = lock(&self.0.st);
            let s = st.sessions.get(zsid).ok_or("sesi hilang")?;
            let perm = st.session_permission_modes.get(zsid).cloned().unwrap_or_else(|| st.permission_mode.clone());
            (s.config.clone(), s.models.clone(), s.modes.clone(), perm)
        };
        let set_opt = |opt: &Value, value: &str| -> Result<(), String> {
            let id = opt.get("id").and_then(Value::as_str).unwrap_or_default();
            let res = conn.request("session/set_config_option", json!({ "sessionId": sid, "configId": id, "value": value }), Some(Duration::from_secs(30))).map_err(|e| e.describe())?;
            if let Some(c) = res.get("configOptions").filter(|c| c.is_array()) {
                if let Some(s) = lock(&self.0.st).sessions.get_mut(zsid) {
                    s.config = c.clone();
                }
            }
            Ok(())
        };
        let current = |opt: &Value| opt.get("currentValue").and_then(Value::as_str).unwrap_or("").to_string();
        // model
        if let Some(opt) = config_by_category(&config, "model") {
            if current(opt) != model_id {
                if !config_values(opt).iter().any(|(v, _)| v == model_id) {
                    return Err(format!("model `{model_id}` tidak tersedia di {}", def.name));
                }
                set_opt(opt, model_id).map_err(|e| format!("gagal memilih model di {}: {e}", def.name))?;
            }
        } else if let Some(list) = models.get("availableModels").and_then(Value::as_array) {
            let cur = models.get("currentModelId").and_then(Value::as_str).unwrap_or("");
            if cur != model_id {
                if !list.iter().any(|m| m.get("modelId").and_then(Value::as_str) == Some(model_id)) {
                    return Err(format!("model `{model_id}` tidak tersedia di {}", def.name));
                }
                conn.request("session/set_model", json!({ "sessionId": sid, "modelId": model_id }), Some(Duration::from_secs(30))).map_err(|e| format!("gagal memilih model di {}: {}", def.name, e.describe()))?;
                if let Some(s) = lock(&self.0.st).sessions.get_mut(zsid) {
                    s.models["currentModelId"] = json!(model_id);
                }
            }
        }
        // tingkat penalaran (varian) — bila pengguna kembali ke "Bawaan" (`variant == None`), pulihkan ke default agent.
        let config = lock(&self.0.st).sessions.get(zsid).map(|s| s.config.clone()).unwrap_or(config);
        if let Some(opt) = config_by_category(&config, "thought_level") {
            let avail = config_values(opt);
            let cur_val = current(opt);
            let cached_def = {
                let mut st = lock(&self.0.st);
                let mut saved = None;
                let mut changed = false;
                if let Some(list) = st.models.get_mut(def.id) {
                    if let Some(m) = list.iter_mut().find(|m| m.id == model_id) {
                        if m.default_variant.is_none() && variant.is_none() && !cur_val.is_empty() && cur_val != "default" {
                            m.default_variant = Some(cur_val.clone());
                            changed = true;
                        }
                        saved = m.default_variant.clone();
                    }
                }
                if changed {
                    let _ = std::fs::create_dir_all(&self.0.root);
                    let _ = std::fs::write(self.0.root.join("models.json"), serde_json::to_string(&st.models).unwrap_or_default());
                }
                saved
            };
            let target: Option<String> = match variant {
                Some(v) => Some(v.to_string()),
                None => {
                    if avail.iter().any(|(x, _)| x == "default") {
                        Some("default".into())
                    } else {
                        cached_def
                    }
                }
            };
            if let Some(v) = target {
                if cur_val != v && avail.iter().any(|(x, _)| x == &v) {
                    let _ = set_opt(opt, &v);
                }
            }
        }
        // opsi tambahan (Fast mode, Ultracode): catat yang dilaporkan agent untuk model ini, lalu terapkan pilihan pengguna.
        let config = lock(&self.0.st).sessions.get(zsid).map(|s| s.config.clone()).unwrap_or(config);
        let reported = extract_extras(&config);
        let wanted = {
            let mut st = lock(&self.0.st);
            let mut changed = false;
            if let Some(m) = st.models.get_mut(def.id).and_then(|l| l.iter_mut().find(|m| m.id == model_id)) {
                if m.extras != reported {
                    m.extras = reported.clone();
                    changed = true;
                }
            }
            if changed {
                st.models_dirty = true;
                let _ = std::fs::create_dir_all(&self.0.root);
                let _ = std::fs::write(self.0.root.join("models.json"), serde_json::to_string(&st.models).unwrap_or_default());
            }
            st.model_extras.get(&format!("{}/{model_id}", def.provider_id)).cloned().unwrap_or_default()
        };
        for (id, v) in wanted {
            if let Some(opt) = config.as_array().and_then(|a| a.iter().find(|o| o.get("id").and_then(Value::as_str) == Some(id.as_str()))) {
                if current(opt) != v && config_values(opt).iter().any(|(x, _)| *x == v) {
                    let _ = set_opt(opt, &v);
                }
            }
        }
        // mode izin
        let config = lock(&self.0.st).sessions.get(zsid).map(|s| s.config.clone()).unwrap_or(config);
        if let Some(opt) = config_by_category(&config, "mode") {
            let avail: Vec<String> = config_values(opt).into_iter().map(|(v, _)| v).collect();
            if let Some(m) = mode_for(&perm, &avail).filter(|m| *m != current(opt)) {
                let _ = set_opt(opt, &m);
            }
        } else if let Some(list) = modes.get("availableModes").and_then(Value::as_array) {
            let avail: Vec<String> = list.iter().filter_map(|m| m.get("id").and_then(Value::as_str).map(String::from)).collect();
            let cur = modes.get("currentModeId").and_then(Value::as_str).unwrap_or("");
            if let Some(m) = mode_for(&perm, &avail).filter(|m| m != cur) {
                if conn.request("session/set_mode", json!({ "sessionId": sid, "modeId": m }), Some(Duration::from_secs(30))).is_ok() {
                    if let Some(s) = lock(&self.0.st).sessions.get_mut(zsid) {
                        s.modes["currentModeId"] = json!(m);
                    }
                }
            }
        }
        Ok(())
    }

    fn prompt_blocks(text: &str, synthetic: &[String], files: &[FileAttachment], context: Option<String>, image: bool, zandor_ctx: Option<String>) -> Vec<Value> {
        let mut blocks = vec![];
        if let Some(z) = zandor_ctx {
            blocks.push(json!({ "type": "text", "text": z }));
        }
        if let Some(c) = context {
            blocks.push(json!({ "type": "text", "text": c }));
        }
        blocks.push(json!({ "type": "text", "text": text }));
        for n in synthetic {
            blocks.push(json!({ "type": "text", "text": n }));
        }
        let mut notes = vec![];
        for f in files {
            let name = f.filename.clone().unwrap_or_else(|| "lampiran".into());
            if let (true, Some(data)) = (image && f.mime.starts_with("image/"), f.url.strip_prefix("data:").and_then(|r| r.split_once(";base64,")).map(|(_, d)| d.to_string())) {
                blocks.push(json!({ "type": "image", "mimeType": f.mime, "data": data }));
            } else if let Some(p) = crate::core::attachments::path_from_file_url(&f.url) {
                blocks.push(json!({ "type": "resource_link", "uri": f.url, "name": name }));
                notes.push(format!("- {name}: {p}"));
            } else {
                notes.push(format!("- {name}: (tidak tersimpan di disk)"));
            }
        }
        if !notes.is_empty() {
            blocks.push(json!({ "type": "text", "text": format!("Lampiran pengguna:\n{}", notes.join("\n")) }));
        }
        blocks
    }

    /// Semua lampiran (upload, DnD, tempel `data:`) disalin ke folder kerja sesi (`dir`, cwd agent) agar terlihat di
    /// struktur folder dan bisa dibaca agent lewat path relatif. Berkas yang sudah di dalam `dir` dan folder dibiarkan.
    /// Gambar untuk agent yang mendukung blok gambar tetap dikirim sebagai data URI, tetapi salinannya ikut disimpan.
    fn materialize(dir: &str, files: &[FileAttachment], image: bool) -> Vec<FileAttachment> {
        crate::core::attachments::copy_into_dir(dir, files, |f| image && f.mime.starts_with("image/"))
    }

    /// Blok konteks Zandor (padanan system prompt plugin OpenCode) bila isinya berubah sejak terakhir dikirim.
    fn zandor_context(&self, zsid: &str, dir: &str) -> Option<String> {
        let paths = self.zandor_paths();
        let (last, hint) = {
            let mut st = lock(&self.0.st);
            let s = st.sessions.get_mut(zsid)?;
            (s.ctx_hash, s.skill_hint.take())
        };
        let tools = std::env::var_os("ZANDOR_ACP_NO_MCP").is_none();
        let block = zandor::context_block(&paths, dir, zsid, tools, hint, 0);
        let h = zandor::changed(&block, last)?;
        if let Some(s) = lock(&self.0.st).sessions.get_mut(zsid) {
            s.ctx_hash = Some(h);
        }
        // Panel Trajectory membaca rekaman "system prompt" per sesi (format sama dengan system-trace plugin).
        let safe = !zsid.is_empty() && zsid.len() <= 128 && zsid.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if safe {
            use std::io::Write;
            let dir = paths.data.join(crate::core::system_prompts::DIR_NAME);
            let line = json!({ "t": zandor::now_ms(), "system": [block] });
            if std::fs::create_dir_all(&dir).is_ok() {
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(format!("{zsid}.jsonl"))) {
                    let _ = writeln!(f, "{line}");
                }
            }
        }
        Some(block)
    }

    /// Pemicu skill creator (koreksi, /reflect, banyak tool call): catat kandidat dan sampaikan petunjuk di giliran berikutnya.
    fn skill_trigger(&self, zsid: &str, dir: &str, trigger: &'static str, excerpt: Option<&str>, count: Option<u32>) {
        let paths = self.zandor_paths();
        if !zandor::Memory::new(&paths, dir, zsid).skill_creator_on() {
            return;
        }
        zandor::add_candidate(&paths, dir, zsid, trigger, excerpt, count);
        if let Some(s) = lock(&self.0.st).sessions.get_mut(zsid) {
            s.skill_hint = Some(trigger);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn run_turn(&self, def: &'static AgentDef, dir: &str, zsid: &str, text: &str, model_id: &str, variant: Option<&str>, files: &[FileAttachment], synthetic: &[String], history: &[ChatMessage]) -> Result<Value, String> {
        let (conn, caps, epoch) = self.ensure_conn(def, Path::new(dir))?;
        let (sid, fresh) = self.ensure_session(def, &conn, &caps, epoch, zsid, dir)?;
        self.apply_settings(def, &conn, zsid, &sid, model_id, variant)?;
        // Sesi baru: semua riwayat, atau sejak ringkasan Zandor terakhir (pesan ringkasan ikut terkirim).
        let since = lock(&self.0.st).sessions.get(zsid).map(|s| if fresh { (s.compact_at - 0.001).max(0.) } else { s.synced_at }).unwrap_or(0.);
        // Pesan yang belum dilihat agent ini: semua (sesi baru) atau yang datang sejak giliran terakhirnya.
        let unseen: Vec<&ChatMessage> = history.iter().filter(|m| m.info.created > since).collect();
        let zandor_ctx = self.zandor_context(zsid, dir);
        // Anggaran riwayat dari jendela model tujuan: dikurangi konteks yang sudah dipegang agent (sesi lanjutan),
        // pesan ini, dan blok konteks Zandor.
        use crate::core::context_policy::{estimate_tokens, handoff_budget, model_limit};
        let native = if fresh { 0 } else { history.iter().rev().filter(|m| m.info.provider_id.as_deref() == Some(def.provider_id)).find_map(|m| m.info.tokens.as_ref().map(|t| t.input as u64)).unwrap_or(0) };
        let current = estimate_tokens(text) + zandor_ctx.as_deref().map_or(0, estimate_tokens) + synthetic.iter().map(|t| estimate_tokens(t)).sum::<u64>();
        let budget = handoff_budget(model_limit(def.provider_id, model_id), native, current);
        let context = convert::history_text(&unseen, budget as usize * 4);
        let image = caps.pointer("/promptCapabilities/image").and_then(Value::as_bool).unwrap_or(false);
        let files = Self::materialize(dir, files, image);
        let blocks = Self::prompt_blocks(text, synthetic, &files, context, image, zandor_ctx);
        if lock(&self.0.st).sessions.get(zsid).and_then(|s| s.turn.as_ref()).is_some_and(|t| t.cancelled) {
            return Err("dibatalkan".into());
        }
        let start = Instant::now();
        let limit = silent_limit();
        let watch = || {
            let st = lock(&self.0.st);
            let t = st.sessions.get(zsid).and_then(|s| s.turn.as_ref())?;
            if t.cancel_at.is_some_and(|c| c.elapsed() > CANCEL_GRACE) {
                return Some(RpcError::new(SILENT_CODE, "dibatalkan"));
            }
            (!t.heard && start.elapsed() > limit).then(|| RpcError::new(SILENT_CODE, silent_message(def.name, limit)))
        };
        conn.request_watch("session/prompt", json!({ "sessionId": sid, "prompt": blocks }), watch).map_err(|e| {
            if e.code == SILENT_CODE {
                // Agent tidak menanggapi: minta berhenti dan buka sesi ACP baru pada giliran berikutnya.
                conn.notify("session/cancel", json!({ "sessionId": sid }));
                if let Some(s) = lock(&self.0.st).sessions.get_mut(zsid) {
                    s.live_gen = None;
                }
                return e.message;
            }
            if e.code == -32099 {
                if let Some(s) = lock(&self.0.st).sessions.get_mut(zsid) {
                    s.live_gen = None;
                }
            }
            auth_hint(def, &e)
        })
    }

    fn finish(&self, zsid: &str, r: Result<Value, String>) {
        let t = now();
        let mut st = lock(&self.0.st);
        let Some(s) = st.sessions.get_mut(zsid) else { return };
        let Some(turn) = s.turn.take() else { return };
        let dir = s.dir.clone();
        let mut err_event = None;
        if let Some(m) = s.messages.iter_mut().find(|m| m.pointer("/info/id").and_then(Value::as_str) == Some(turn.mid.as_str())) {
            m["info"]["time"]["completed"] = json!(t);
            match &r {
                Ok(res) => {
                    let stop = res.get("stopReason").and_then(Value::as_str).unwrap_or("end_turn");
                    m["info"]["finish"] = json!(match stop {
                        "end_turn" => "stop",
                        "max_tokens" => "length",
                        other => other,
                    });
                    if let Some(tk) = res
                        .get("usage")
                        .or_else(|| res.pointer("/_meta/quota/token_count"))
                        .and_then(convert::tokens_from_usage)
                    {
                        // `usage` ACP = jumlah semua panggilan model dalam giliran; isi konteks asli (`used` dari
                        // `usage_update`) dipertahankan terpisah.
                        let ctx = m.pointer("/info/tokens/context").cloned();
                        let mut tk = tk;
                        tk["perTurn"] = json!(true);
                        if let Some(c) = ctx.filter(|c| !c.is_null()) {
                            tk["context"] = c;
                        }
                        m["info"]["tokens"] = tk;
                    }
                    if stop == "cancelled" || turn.cancelled {
                        m["info"]["error"] = json!({ "name": "MessageAbortedError", "data": { "message": "Dibatalkan" } });
                    }
                }
                Err(_) if turn.cancelled => {
                    m["info"]["error"] = json!({ "name": "MessageAbortedError", "data": { "message": "Dibatalkan" } });
                }
                Err(e) => {
                    m["info"]["error"] = json!({ "name": "AcpError", "data": { "message": e } });
                    err_event = Some(MessageError { name: "AcpError".into(), message: e.clone() });
                }
            }
            // Bagian tool yang masih berjalan saat giliran berakhir ditandai berhenti.
            for p in m["parts"].as_array_mut().into_iter().flatten() {
                if matches!(p.pointer("/state/status").and_then(Value::as_str), Some("pending" | "running")) {
                    p["state"]["status"] = json!("error");
                    p["state"]["error"] = json!("tidak selesai");
                    p["state"]["time"]["end"] = json!(t);
                }
            }
        }
        if r.is_ok() {
            s.synced_at = t;
        }
        let asst = s.messages.iter().find(|m| m.pointer("/info/id").and_then(Value::as_str) == Some(turn.mid.as_str())).cloned();
        self.save(zsid, s);
        // izin yang tertinggal untuk sesi ini sudah tidak berlaku
        let stale: Vec<String> = st.perms.iter().filter(|(_, p)| p.zsid == zsid).map(|(k, _)| k.clone()).collect();
        for k in &stale {
            st.perms.remove(k);
        }
        drop(st);
        if let Some(a) = asst {
            self.emit_message(&dir, &a);
        }
        for k in stale {
            self.emit(&dir, EngineEvent::PermissionReplied { session_id: zsid.into(), request_id: k, reply: PermissionReply::Reject });
        }
        if let Some(e) = err_event {
            self.emit(&dir, EngineEvent::SessionError { session_id: Some(zsid.into()), error: e });
        }
        self.close_questions(zsid, &dir);
        self.emit(&dir, EngineEvent::SessionStatus { session_id: zsid.into(), status: SessionRunStatus::Idle });
        self.emit(&dir, EngineEvent::SessionUpdated { session_id: zsid.into(), revert: None, title: None, updated: Some(t) });
    }

    /// Hentikan giliran ACP yang sedang berjalan. false = tidak ada giliran ACP (pemanggil meneruskan ke engine).
    pub fn cancel(&self, zsid: &str) -> bool {
        let (conn, sid, perms) = {
            let mut st = lock(&self.0.st);
            let Some(s) = st.sessions.get_mut(zsid) else { return false };
            let Some(turn) = s.turn.as_mut() else { return false };
            turn.cancelled = true;
            turn.cancel_at.get_or_insert_with(Instant::now);
            let (agent, sid, epoch) = (s.agent.clone(), s.acp_sid.clone(), s.live_gen);
            let conn = st.agents.values().find(|a| Some(a.agent) == agent.as_deref() && Some(a.epoch) == epoch).map(|a| a.conn.clone());
            let ids: Vec<String> = st.perms.iter().filter(|(_, p)| p.zsid == zsid).map(|(k, _)| k.clone()).collect();
            let perms: Vec<Perm> = ids.iter().filter_map(|k| st.perms.remove(k)).collect();
            (conn, sid, perms)
        };
        if let Some(c) = &conn {
            for p in perms {
                c.respond(p.rpc_id, Ok(json!({ "outcome": { "outcome": "cancelled" } })));
            }
            if let Some(sid) = sid {
                c.notify("session/cancel", json!({ "sessionId": sid }));
            }
        }
        true
    }

    pub fn owns_permission(id: &str) -> bool {
        id.starts_with("acpperm_")
    }

    pub fn reply_permission(&self, id: &str, reply: PermissionReply) -> Result<(), String> {
        let (p, dir) = {
            let mut st = lock(&self.0.st);
            let p = st.perms.remove(id).ok_or("permintaan izin sudah tidak berlaku")?;
            let dir = st.sessions.get(&p.zsid).map(|s| s.dir.clone()).unwrap_or_default();
            (p, dir)
        };
        let conn = self.conn_of(p.agent, p.epoch).ok_or("agent sudah berhenti")?;
        let outcome = match convert::pick_option(&p.options, reply) {
            Some(opt) => json!({ "outcome": { "outcome": "selected", "optionId": opt } }),
            None => json!({ "outcome": { "outcome": "cancelled" } }),
        };
        conn.respond(p.rpc_id, Ok(outcome));
        self.emit(&dir, EngineEvent::PermissionReplied { session_id: p.zsid, request_id: id.to_string(), reply });
        Ok(())
    }

    fn on_permission(&self, def: &'static AgentDef, epoch: u64, rpc_id: Value, params: &Value) {
        let acp_sid = params.get("sessionId").and_then(Value::as_str).unwrap_or("");
        let id = format!("acpperm_{}", self.0.perm_seq.fetch_add(1, Ordering::Relaxed));
        let mut st = lock(&self.0.st);
        let Some(zsid) = st.by_acp.get(acp_sid).cloned() else {
            drop(st);
            if let Some(c) = self.conn_of(def.id, epoch) {
                c.respond(rpc_id, Ok(json!({ "outcome": { "outcome": "cancelled" } })));
            }
            return;
        };
        // Tampilkan tool yang meminta izin sebagai langkah (sama dengan tool_call).
        let tc = params.get("toolCall").cloned().unwrap_or(Value::Null);
        let mut tool_ref = None;
        let mut updated_part = None;
        let dir = {
            // Entri bisa sudah dilepas reaper (`release_idle_transcripts`): muat ulang dari berkas, jangan panik.
            let s = self.load_sess(&mut st, &zsid, None);
            if let Some(turn) = s.turn.as_mut() {
                turn.heard = true;
                let call = tc.get("toolCallId").and_then(Value::as_str).unwrap_or("").to_string();
                tool_ref = Some(ToolRef { message_id: turn.mid.clone(), call_id: call.clone() });
                if !call.is_empty() {
                    updated_part = Self::upsert_tool(s, &zsid, &call, &tc);
                }
            }
            s.dir.clone()
        };
        let req = convert::permission_request(&id, &zsid, params, tool_ref);
        st.perms.insert(id, Perm { agent: def.id, epoch, rpc_id, zsid, options: params.get("options").and_then(Value::as_array).cloned().unwrap_or_default(), req: req.clone() });
        drop(st);
        if let Some(p) = updated_part.and_then(|p| to_part(Some(&p))) {
            self.emit(&dir, EngineEvent::PartUpdated(p));
        }
        self.emit(&dir, EngineEvent::PermissionAsked(req));
    }

    /// Tambah/perbarui part tool dalam pesan asisten giliran aktif; hasil = part terbaru.
    fn upsert_tool(s: &mut Sess, zsid: &str, call: &str, upd: &Value) -> Option<Value> {
        let t = now();
        let turn = s.turn.as_mut()?;
        let mid = turn.mid.clone();
        let pid = match turn.tools.get(call) {
            Some(p) => p.clone(),
            None => {
                let p = ascending("prt");
                turn.tools.insert(call.to_string(), p.clone());
                turn.cur = None;
                let msg = s.messages.iter_mut().find(|m| m.pointer("/info/id").and_then(Value::as_str) == Some(mid.as_str()))?;
                msg["parts"].as_array_mut()?.push(json!({ "id": p, "messageID": mid, "sessionID": zsid, "type": "tool", "callID": call, "tool": "tool" }));
                p
            }
        };
        let msg = s.messages.iter_mut().find(|m| m.pointer("/info/id").and_then(Value::as_str) == Some(mid.as_str()))?;
        let part = msg["parts"].as_array_mut()?.iter_mut().find(|p| p.get("id").and_then(Value::as_str) == Some(pid.as_str()))?;
        convert::merge_tool(part, upd, t);
        convert::resolve_paths(part, &s.dir);
        Some(part.clone())
    }

    fn on_update(&self, acp_sid: &str, upd: &Value) {
        let kind = upd.get("sessionUpdate").and_then(Value::as_str).unwrap_or("");
        let mut st = lock(&self.0.st);
        if let Some(buf) = st.oneshot.get_mut(acp_sid) {
            if kind == "agent_message_chunk" {
                if let Some(t) = upd.pointer("/content/text").and_then(Value::as_str) {
                    buf.push_str(t);
                }
            }
            return;
        }
        if st.loading.contains(acp_sid) {
            return;
        }
        let Some(zsid) = st.by_acp.get(acp_sid).cloned() else { return };
        let Some(s) = st.sessions.get_mut(&zsid) else { return };
        if is_turn_content(kind) {
            if let Some(t) = s.turn.as_mut() {
                t.heard = true;
            }
        }
        let dir = s.dir.clone();
        let mut events = vec![];
        let mut tool_count_hit = false;
        match kind {
            "plan" => {
                let entries = upd.get("entries").and_then(Value::as_array).cloned().unwrap_or_default();
                let todos = to_todos(Some(&Value::Array(entries.clone())));
                s.todos = Some(entries);
                events.push(EngineEvent::TodoUpdated { session_id: zsid.clone(), todos });
            }
            "available_commands_update" => {
                let list = upd.get("availableCommands").and_then(Value::as_array).cloned().unwrap_or_default();
                if let Some(agent) = s.agent.clone() {
                    if st.commands.get(&agent) != Some(&list) {
                        st.commands.insert(agent, list);
                        let _ = std::fs::create_dir_all(&self.0.root);
                        let _ = std::fs::write(self.0.root.join("commands.json"), serde_json::to_string(&st.commands).unwrap_or_default());
                    }
                }
            }
            "config_option_update" => {
                if let Some(c) = upd.get("configOptions").filter(|c| c.is_array()) {
                    s.config = c.clone();
                }
            }
            "current_mode_update" => {
                if let Some(m) = upd.get("currentModeId") {
                    s.modes["currentModeId"] = m.clone();
                }
            }
            "usage_update" => {
                // `used` = token yang sedang mengisi jendela konteks; dicatat di pesan giliran berjalan.
                if let (Some(used), Some(mid)) = (upd.get("used").and_then(Value::as_f64).filter(|v| *v > 0.), s.turn.as_ref().map(|t| t.mid.clone())) {
                    if let Some(m) = s.messages.iter_mut().find(|m| m.pointer("/info/id").and_then(Value::as_str) == Some(mid.as_str())) {
                        if !m["info"]["tokens"].is_object() {
                            m["info"]["tokens"] = json!({ "perTurn": true });
                        }
                        m["info"]["tokens"]["context"] = json!(used);
                    }
                }
                // ukuran jendela konteks model aktif (Claude/Codex melaporkannya); simpan ke models.json bila berubah
                let model = s.messages.last().and_then(|m| m.pointer("/info/modelID")).and_then(Value::as_str).map(String::from);
                if let (Some(size), Some(agent), Some(model)) = (upd.get("size").and_then(Value::as_u64).filter(|&v| v > 0), s.agent.clone(), model) {
                    let mut changed = false;
                    if let Some(list) = st.models.get_mut(&agent) {
                        if let Some(m) = list.iter_mut().find(|m| m.id == model) {
                            if m.context != Some(size) {
                                m.context = Some(size);
                                changed = true;
                            }
                        }
                    }
                    if changed {
                        let _ = std::fs::create_dir_all(&self.0.root);
                        let _ = std::fs::write(self.0.root.join("models.json"), serde_json::to_string(&st.models).unwrap_or_default());
                    }
                }
            }
            "agent_message_chunk" | "agent_thought_chunk" => {
                let Some(text) = upd.pointer("/content/text").and_then(Value::as_str).filter(|t| !t.is_empty()) else { return };
                let pk: &'static str = if kind == "agent_message_chunk" { "text" } else { "reasoning" };
                let Some(turn) = s.turn.as_mut() else { return };
                let mid = turn.mid.clone();
                let cur = turn.cur.clone();
                let Some(msg) = s.messages.iter_mut().find(|m| m.pointer("/info/id").and_then(Value::as_str) == Some(mid.as_str())) else { return };
                let Some(parts) = msg["parts"].as_array_mut() else { return };
                match cur.filter(|(_, k)| *k == pk) {
                    Some((pid, _)) => {
                        if let Some(p) = parts.iter_mut().find(|p| p.get("id").and_then(Value::as_str) == Some(pid.as_str())) {
                            let prev = p.get("text").and_then(Value::as_str).unwrap_or("").to_string();
                            p["text"] = json!(format!("{prev}{text}"));
                            events.push(EngineEvent::PartDelta { session_id: zsid.clone(), message_id: mid.clone(), part_id: pid, field: "text".into(), delta: text.to_string() });
                        }
                    }
                    None => {
                        let pid = ascending("prt");
                        let p = convert::text_part(&pid, &mid, &zsid, pk, text, false);
                        events.extend(to_part(Some(&p)).map(EngineEvent::PartUpdated));
                        parts.push(p);
                        if let Some(t) = s.turn.as_mut() {
                            t.cur = Some((pid, pk));
                        }
                    }
                }
            }
            "tool_call" | "tool_call_update" => {
                let Some(call) = upd.get("toolCallId").and_then(Value::as_str) else { return };
                if s.turn.is_none() {
                    return;
                }
                let fresh = s.turn.as_ref().is_some_and(|t| !t.tools.contains_key(call));
                if let Some(p) = Self::upsert_tool(s, &zsid, call, upd).and_then(|p| to_part(Some(&p))) {
                    // Agent tanpa pesan `plan` (mis. Antigravity `write_todos`) tetap mengisi panel Tugas langsung dari
                    // pemanggilan tool todo-nya, tiap kali input tool tiba — bukan menunggu giliran selesai.
                    if let PartKind::Tool { tool, state, .. } = &p.kind {
                        let name = if tool == "tool" { state.title.as_deref().unwrap_or(tool) } else { tool.as_str() };
                        if let Some(todos) = todo_call(name, &state.input) {
                            if let Some(raw) = ["todos", "plan", "steps", "tasks", "items"].iter().find_map(|k| state.input.get(*k).and_then(Value::as_array)) {
                                s.todos = Some(raw.clone());
                            }
                            events.push(EngineEvent::TodoUpdated { session_id: zsid.clone(), todos });
                        }
                    }
                    events.push(EngineEvent::PartUpdated(p));
                }
                if fresh {
                    s.tool_calls += 1;
                    tool_count_hit = s.tool_calls == zandor::TOOL_COUNT_THRESHOLD;
                }
            }
            _ => {}
        }
        drop(st);
        for e in events {
            self.emit(&dir, e);
        }
        if tool_count_hit {
            self.skill_trigger(&zsid, &dir, "tool-count", None, Some(zandor::TOOL_COUNT_THRESHOLD));
        }
    }

    /// Agent ini mengiklankan perintah `/compact` sendiri (Claude Code, Codex).
    pub fn supports_compact(&self, provider_id: &str) -> bool {
        self.commands(provider_id).iter().any(|c| c.name.trim_start_matches('/').eq_ignore_ascii_case("compact"))
    }

    /// Ringkas percakapan oleh Zandor untuk agent tanpa `/compact` (pola handoff t3code): model menulis ringkasan di
    /// sesi sekali pakai, ringkasan disimpan sebagai pesan asisten, lalu sesi ACP diganti. Giliran berikutnya membuka
    /// sesi agent baru yang hanya diberi ringkasan + pesan sesudahnya. Sinkron (panggil dari thread latar).
    pub fn compact(&self, dir: &str, zsid: &str, provider_id: &str, model_id: &str, history: Vec<ChatMessage>) -> Result<(), String> {
        {
            let mut st = lock(&self.0.st);
            let s = self.load_sess(&mut st, zsid, Some(dir));
            if s.turn.is_some() {
                return Err("agent masih bekerja di sesi ini".into());
            }
            let since = s.compact_at;
            if history.iter().filter(|m| m.info.created >= since).all(|m| m.info.role != Role::User) {
                return Err("belum ada percakapan untuk diringkas".into());
            }
        }
        let since = lock(&self.0.st).sessions.get(zsid).map(|s| (s.compact_at - 0.001).max(0.)).unwrap_or(0.);
        let msgs: Vec<&ChatMessage> = history.iter().filter(|m| m.info.created > since).collect();
        let transcript = convert::history_text(&msgs, COMPACT_CHARS).ok_or("belum ada percakapan untuk diringkas")?;
        self.emit(dir, EngineEvent::SessionStatus { session_id: zsid.into(), status: SessionRunStatus::Busy });
        let prompt = format!("{COMPACT_PROMPT}\n\n<percakapan>\n{transcript}\n</percakapan>");
        let summary = self.complete_once(provider_id, model_id, &prompt).and_then(|t| Some(t.trim().to_string()).filter(|t| !t.is_empty()).ok_or_else(|| "agent tidak memberi ringkasan".to_string()));
        let summary = match summary {
            Ok(t) => t,
            Err(e) => {
                self.emit(dir, EngineEvent::SessionStatus { session_id: zsid.into(), status: SessionRunStatus::Idle });
                return Err(e);
            }
        };
        let t = now();
        let mid = ascending("msg");
        let text = format!("{COMPACT_TITLE}\n\n{summary}");
        let mut msg = json!({
            "info": convert::message_info(&mid, zsid, Role::Assistant, t, None, Some(provider_id), Some(model_id)),
            "parts": [convert::text_part(&ascending("prt"), &mid, zsid, "text", &text, false)],
        });
        let mut st = lock(&self.0.st);
        let s = self.load_sess(&mut st, zsid, Some(dir));
        msg["info"]["time"]["completed"] = json!(t);
        msg["info"]["finish"] = json!("stop");
        msg["info"]["summary"] = json!(true);
        s.messages.push(msg.clone());
        s.compact_at = t;
        s.reverted = None;
        let old = s.acp_sid.take();
        s.live_gen = None;
        s.synced_at = 0.;
        s.ctx_hash = None;
        self.save(zsid, s);
        if let Some(a) = &old {
            st.by_acp.remove(a);
        }
        drop(st);
        self.emit_message(dir, &msg);
        self.emit(dir, EngineEvent::SessionStatus { session_id: zsid.into(), status: SessionRunStatus::Idle });
        self.emit(dir, EngineEvent::SessionUpdated { session_id: zsid.into(), revert: None, title: None, updated: Some(t) });
        Ok(())
    }

    /// Satu jawaban teks sinkron dari agent (judul otomatis, ringkasan langkah berikutnya) di folder sementara.
    pub fn complete_once(&self, provider_id: &str, model_id: &str, prompt: &str) -> Result<String, String> {
        let def = agents::by_provider(provider_id).ok_or("provider ACP tidak dikenal")?;
        let (conn, caps, _) = self.ensure_conn(def, &self.scratch_dir())?;
        let res = conn.request("session/new", json!({ "cwd": self.scratch_dir(), "mcpServers": [] }), Some(Duration::from_secs(120))).map_err(|e| auth_hint(def, &e))?;
        let sid = res.get("sessionId").and_then(Value::as_str).ok_or("agent tidak memberi sessionId")?.to_string();
        let config = res.get("configOptions").cloned().unwrap_or(Value::Null);
        if let Some(opt) = config_by_category(&config, "model") {
            if config_values(opt).iter().any(|(v, _)| v == model_id) && opt.get("currentValue").and_then(Value::as_str) != Some(model_id) {
                let _ = conn.request("session/set_config_option", json!({ "sessionId": sid, "configId": opt.get("id"), "value": model_id }), Some(Duration::from_secs(30)));
            }
        }
        lock(&self.0.st).oneshot.insert(sid.clone(), String::new());
        let r = conn.request("session/prompt", json!({ "sessionId": sid, "prompt": [{ "type": "text", "text": prompt }] }), Some(Duration::from_secs(180)));
        if r.is_err() {
            conn.notify("session/cancel", json!({ "sessionId": sid }));
        }
        let text = lock(&self.0.st).oneshot.remove(&sid).unwrap_or_default();
        self.close_session(&conn, &caps, &sid);
        r.map_err(|e| auth_hint(def, &e))?;
        Ok(text)
    }
}

/// Uji tanpa proses agent: konversi model, mode, dan penyimpanan transkrip.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaper_hanya_mematikan_proses_yang_benar_benar_menganggur() {
        let m = |n: u64| Duration::from_secs(n * 60);
        assert!(idle_victim(m(11), IDLE_SESSION, 0, false, false));
        assert!(!idle_victim(m(9), IDLE_SESSION, 0, false, false), "belum lewat batas");
        assert!(!idle_victim(m(60), IDLE_SESSION, 1, false, false), "masih ada giliran/permintaan berjalan");
        assert!(!idle_victim(m(60), IDLE_SESSION, 0, true, false), "menunggu izin/jawaban pengguna");
        assert!(!idle_victim(m(60), IDLE_SESSION, 0, false, true), "job latar (dev server) masih hidup");
        assert!(idle_victim(m(3), IDLE_SCRATCH, 0, false, false), "scratch cepat dimatikan");
    }

    #[test]
    fn job_hidup_menahan_folder_dari_reaper() {
        let dir = tmp("jobs");
        std::fs::create_dir_all(&dir).unwrap();
        let job = |id: &str, directory: &str, status: &str, owner: u32| {
            let v = json!({ "id": id, "name": id, "command": "x", "cwd": directory, "sessionID": "s", "directory": directory,
                "pid": null, "owner": owner, "status": status, "exitCode": null, "ports": [], "startedAt": 1, "endedAt": null, "restarts": 0 });
            std::fs::write(dir.join(format!("{id}.json")), v.to_string()).unwrap();
        };
        job("a", "C:/proj/hidup", "running", std::process::id());
        job("b", "C:/proj/selesai", "exited", std::process::id());
        job("c", "C:/proj/yatim", "running", u32::MAX - 7); // pemilik (server MCP) sudah mati
        std::fs::write(dir.join("rusak.json"), "{").unwrap();
        let live = live_job_dirs(&dir);
        assert!(live.contains(&key("C:/proj/hidup")));
        assert!(!live.contains(&key("C:/proj/selesai")));
        assert!(!live.contains(&key("C:/proj/yatim")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("zandor-acp-{name}-{}-{}", std::process::id(), now() as u64));
        let _ = std::fs::remove_dir_all(&p);
        p
    }

    #[test]
    fn opsi_tambahan_hanya_speed_dan_ultracode() {
        let cfg = json!([
            {"id":"model","category":"model","currentValue":"opus","options":[{"value":"opus","name":"Opus"},{"value":"sonnet","name":"Sonnet"}]},
            {"id":"fast","name":"Fast mode","category":"speed","type":"select","currentValue":"off","options":[{"value":"off","name":"Off"},{"value":"on","name":"On"}]},
            {"id":"ultracode","name":"Ultracode","category":"model_config","type":"select","currentValue":"off","options":[{"value":"on","name":"On"},{"value":"off","name":"Off"}]},
            {"id":"agent","name":"Agent","category":"model_config","options":[{"value":"x","name":"X"}]}
        ]);
        let ex = extract_extras(&cfg);
        assert_eq!(ex.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), vec!["fast", "ultracode"]);
        assert_eq!(ex[0].current, "off");
        // hanya model aktif yang mendapat opsi tambahan
        let models = extract_models(&json!({"configOptions": cfg}));
        assert_eq!(models.iter().find(|m| m.id == "opus").unwrap().extras.len(), 2);
        assert!(models.iter().find(|m| m.id == "sonnet").unwrap().extras.is_empty());
    }

    #[test]
    fn model_dari_config_options_dan_cadangan_models() {
        let res = json!({"configOptions":[
            {"id":"model","category":"model","type":"select","currentValue":"default","options":[{"value":"default","name":"Default"},{"value":"opus","name":"Opus 5.5"}]},
            {"id":"effort","category":"thought_level","type":"select","currentValue":"default","options":[{"value":"default","name":"Default"},{"value":"high","name":"High"}]}]});
        let m = extract_models(&res);
        assert_eq!(m.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["default", "opus"]);
        assert_eq!(m[1].name, "Opus 5.5");
        assert_eq!(m[1].variants, vec!["high"]);
        assert_eq!(m[1].default_variant, None);

        let res_def = json!({"configOptions":[
            {"id":"model","category":"model","type":"select","currentValue":"g4","options":[{"value":"g4","name":"Gemini 4"}]},
            {"id":"effort","category":"thought_level","type":"select","currentValue":"medium","options":[{"value":"low","name":"Low"},{"value":"medium","name":"Medium"},{"value":"high","name":"High"}]}]});
        let m2 = extract_models(&res_def);
        assert_eq!(m2[0].default_variant.as_deref(), Some("medium"));
        let grouped = json!({"configOptions":[{"id":"m","category":"model","options":[{"group":"g","name":"G","options":[{"value":"a","name":"A"}]}]}]});
        assert_eq!(extract_models(&grouped)[0].id, "a");
        let legacy = json!({"models":{"availableModels":[{"modelId":"gemini-x","name":"Gemini X"}],"currentModelId":"gemini-x"}});
        assert_eq!(extract_models(&legacy)[0].name, "Gemini X");
        assert!(extract_models(&json!({})).is_empty());
    }

    #[test]
    fn mode_izin_dipetakan_per_agent() {
        let claude: Vec<String> = ["default", "acceptEdits", "plan", "auto", "bypassPermissions"].map(String::from).to_vec();
        let codex: Vec<String> = ["read-only", "auto", "full-access"].map(String::from).to_vec();
        let agy: Vec<String> = ["default", "accept-edits", "plan"].map(String::from).to_vec();
        assert_eq!(mode_for("ask", &claude).as_deref(), Some("default"));
        assert_eq!(mode_for("ask", &codex).as_deref(), Some("read-only"));
        assert_eq!(mode_for("auto-edit", &claude).as_deref(), Some("acceptEdits"));
        assert_eq!(mode_for("auto-edit", &agy).as_deref(), Some("accept-edits"));
        assert_eq!(mode_for("auto-all", &codex).as_deref(), Some("full-access"));
        assert_eq!(mode_for("auto-all", &agy).as_deref(), Some("accept-edits"));
        assert_eq!(mode_for("ask", &[]), None);
    }

    #[test]
    fn giliran_disimpan_digabung_dan_dipotong() {
        let h = AcpHost::new(tmp("sess"));
        let events = Arc::new(Mutex::new(vec![]));
        let ev2 = events.clone();
        h.subscribe("C:\\proj", Arc::new(AtomicBool::new(false)), Arc::new(move |e| ev2.lock().unwrap().push(e.name())));
        // Simulasikan giliran tanpa proses: siapkan sesi + turn seperti prompt() lalu alirkan update.
        {
            let mut st = lock(&h.0.st);
            let s = h.load_sess(&mut st, "ses_1", Some("C:\\proj"));
            let mid = ascending("msg");
            s.messages.push(json!({"info": convert::message_info(&mid, "ses_1", Role::Assistant, 10., None, Some("acp-claude"), Some("opus")), "parts": []}));
            s.turn = Some(Turn { mid, cur: None, tools: HashMap::new(), cancelled: false, heard: false, cancel_at: None });
            s.agent = Some("claude".into());
            s.acp_sid = Some("acp-1".into());
            st.by_acp.insert("acp-1".into(), "ses_1".into());
        }
        h.on_update("acp-1", &json!({"sessionUpdate":"agent_thought_chunk","content":{"type":"text","text":"pikir"}}));
        h.on_update("acp-1", &json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"ha"}}));
        h.on_update("acp-1", &json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"lo"}}));
        h.on_update("acp-1", &json!({"sessionUpdate":"tool_call","toolCallId":"t1","kind":"execute","title":"ls","status":"in_progress","rawInput":{"command":"ls"}}));
        h.on_update("acp-1", &json!({"sessionUpdate":"tool_call_update","toolCallId":"t1","status":"completed"}));
        h.on_update("acp-1", &json!({"sessionUpdate":"plan","entries":[{"content":"A","priority":"high","status":"in_progress"}]}));
        h.on_update("tidak-dikenal", &json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"x"}}));
        h.finish("ses_1", Ok(json!({"stopReason":"end_turn","usage":{"inputTokens":5,"outputTokens":2}})));

        let names = events.lock().unwrap().clone();
        assert!(names.contains(&"PartDelta") && names.contains(&"TodoUpdated") && names.contains(&"SessionStatus"), "{names:?}");
        // muat ulang dari disk lewat host baru
        let h2 = AcpHost::new(h.0.root.clone());
        let msgs = h2.messages("ses_1");
        assert_eq!(msgs.len(), 1);
        let m = &msgs[0];
        assert_eq!(m.info.finish.as_deref(), Some("stop"));
        assert_eq!(m.info.tokens.as_ref().unwrap().input, 5.);
        let kinds: Vec<&str> = m.parts.iter().map(|p| match &p.kind {
            PartKind::Reasoning { .. } => "reasoning",
            PartKind::Text { text, .. } if text == "halo" => "text",
            PartKind::Tool { tool, .. } if tool == "bash" => "bash",
            _ => "?",
        }).collect();
        assert_eq!(kinds, ["reasoning", "text", "bash"]);
        assert_eq!(h2.todos("ses_1").unwrap().len(), 1);
        assert!(!h2.busy("ses_1"));
        assert!(h2.owns_message("ses_1", &m.info.id));
        // handoff ke OpenCode hanya sekali
        assert!(h2.opencode_handoff("ses_1", 24_000).unwrap().contains("halo"));
        assert!(h2.opencode_handoff("ses_1", 24_000).is_none());
        // potong: pesan hilang, sesi ACP dilupakan
        assert_eq!(h2.truncate("ses_1", Some(&m.info.id), None), 1);
        assert!(h2.messages("ses_1").is_empty());
        assert!(lock(&h2.0.st).sessions["ses_1"].acp_sid.is_none());
        h2.forget("ses_1");
        assert!(!h2.sess_path("ses_1").exists());
        let _ = std::fs::remove_dir_all(&h.0.root);
    }

    #[test]
    fn revert_acp_bisa_dikembalikan_sampai_prompt_berikutnya() {
        let root = tmp("revert");
        let work = root.join("kerja");
        std::fs::create_dir_all(&work).unwrap();
        let file = work.join("a.txt");
        let h = AcpHost::new(root.join("acp"));
        let (u1, a1, u2, a2) = (ascending("msg"), ascending("msg"), ascending("msg"), ascending("msg"));
        {
            let mut st = lock(&h.0.st);
            let s = h.load_sess(&mut st, "ses_r", Some(work.to_str().unwrap()));
            for (i, (id, role)) in [(&u1, Role::User), (&a1, Role::Assistant), (&u2, Role::User), (&a2, Role::Assistant)].into_iter().enumerate() {
                s.messages.push(json!({"info": convert::message_info(id, "ses_r", role, i as f64 + 1., None, Some("acp-claude"), Some("opus")), "parts": []}));
            }
            s.agent = Some("claude".into());
            s.acp_sid = Some("acp-r".into());
            s.synced_at = 4.;
            st.by_acp.insert("acp-r".into(), "ses_r".into());
            let s = st.sessions.get_mut("ses_r").unwrap();
            h.save("ses_r", s);
        }
        // giliran kedua di-revert: pesan disimpan, berkas versi sesudah giliran dicatat untuk redo
        std::fs::write(&file, "lama").unwrap();
        assert_eq!(h.revert("ses_r", Some(&u2), None), 2);
        h.stash_files("ses_r", vec![(file.to_string_lossy().into_owned(), Some("baru".into())), (work.join("b.txt").to_string_lossy().into_owned(), None)]);
        assert_eq!(h.messages("ses_r").len(), 2);
        assert_eq!(h.reverted_from("ses_r").as_deref(), Some(u2.as_str()));
        // revert berulang menumpuk; redo kembali ke keadaan sebelum revert pertama
        assert_eq!(h.revert("ses_r", Some(&u1), None), 2);
        h.stash_files("ses_r", vec![(file.to_string_lossy().into_owned(), Some("lama".into()))]);
        assert_eq!(h.reverted_from("ses_r").as_deref(), Some(u1.as_str()));
        // simpanan bertahan setelah aplikasi dimulai ulang
        let h2 = AcpHost::new(root.join("acp"));
        std::fs::write(work.join("b.txt"), "sementara").unwrap();
        assert_eq!(h2.unrevert("ses_r"), Ok(true));
        assert_eq!(h2.messages("ses_r").iter().map(|m| m.info.id.clone()).collect::<Vec<_>>(), [u1.clone(), a1.clone(), u2.clone(), a2.clone()]);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "baru");
        assert!(!work.join("b.txt").exists());
        {
            let st = lock(&h2.0.st);
            let s = &st.sessions["ses_r"];
            // sesi ACP lama (yang memuat seluruh percakapan) dipakai lagi
            assert_eq!(s.acp_sid.as_deref(), Some("acp-r"));
            assert_eq!(s.synced_at, 4.);
            assert_eq!(st.by_acp.get("acp-r").map(String::as_str), Some("ses_r"));
        }
        assert_eq!(h2.unrevert("ses_r"), Ok(false));
        assert!(h2.reverted_from("ses_r").is_none());
        // truncate (hapus pesan) membuang simpanan; tidak bisa di-unrevert
        assert_eq!(h2.revert("ses_r", Some(&u2), None), 2);
        assert_eq!(h2.truncate("ses_r", Some(&u1), None), 2);
        assert_eq!(h2.unrevert("ses_r"), Ok(false));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn compact_zandor_memotong_riwayat_sesi_baru() {
        let h = AcpHost::new(tmp("compact"));
        {
            let mut st = lock(&h.0.st);
            let s = h.load_sess(&mut st, "ses_c", Some("C:\\proj"));
            s.compact_at = 50.;
        }
        // agent belum dikenal: tidak ada perintah /compact, dan prompt ditolak sebelum memanggil agent
        assert!(!h.supports_compact("acp-claude"));
        assert!(h.compact("C:\\proj", "ses_c", "acp-claude", "opus", vec![]).is_err());
        let _ = std::fs::remove_dir_all(&h.0.root);
    }

    #[test]
    fn diff_berkas_dan_perintah_agent_tercatat() {
        let h = AcpHost::new(tmp("diff"));
        let (uid, mid) = (ascending("msg"), ascending("msg"));
        {
            let mut st = lock(&h.0.st);
            let s = h.load_sess(&mut st, "ses_d", Some(r"C:\proj"));
            s.messages.push(json!({"info": convert::message_info(&uid, "ses_d", Role::User, 9., None, Some("acp-claude"), Some("opus")), "parts": []}));
            s.messages.push(json!({"info": convert::message_info(&mid, "ses_d", Role::Assistant, 10., Some(&uid), Some("acp-claude"), Some("opus")), "parts": []}));
            s.turn = Some(Turn { mid, cur: None, tools: HashMap::new(), cancelled: false, heard: false, cancel_at: None });
            s.agent = Some("claude".into());
            s.acp_sid = Some("acp-d".into());
            st.by_acp.insert("acp-d".into(), "ses_d".into());
        }
        h.on_update("acp-d", &json!({"sessionUpdate":"tool_call","toolCallId":"e1","kind":"edit","title":"Edit","status":"in_progress","content":[{"type":"diff","oldText":"a\n","newText":"b\n","path":"/C:/proj/src/a.txt"}]}));
        h.on_update("acp-d", &json!({"sessionUpdate":"tool_call_update","toolCallId":"e1","status":"completed"}));
        h.on_update("acp-d", &json!({"sessionUpdate":"available_commands_update","availableCommands":[{"name":"review","description":"Tinjau kode","input":{"hint":"berkas"}}]}));
        h.finish("ses_d", Ok(json!({"stopReason":"end_turn"})));
        let all = h.file_changes("ses_d", r"C:\proj", None);
        assert_eq!(all.len(), 1, "{all:?}");
        assert_eq!(all[0].file, "src/a.txt");
        assert_eq!((all[0].additions, all[0].deletions), (1, 1));
        assert_eq!(h.file_changes("ses_d", r"C:\proj", Some(&uid)).len(), 1);
        let c = AcpHost::new(h.0.root.clone()).commands("acp-claude");
        assert_eq!(c.len(), 1);
        assert_eq!((c[0].name.as_str(), c[0].hints.clone()), ("review", vec!["berkas".to_string()]));
        assert!(h.commands("acp-codex").is_empty());
    }

    #[test]
    fn patch_berulang_disusun_jadi_satu() {
        let write = convert::unified_diff("a.txt", "", "halo\n").0;
        let edit = convert::unified_diff("a.txt", "halo\n", "halo dunia\n").0;
        let (p, a, d) = compose_patches(Some("halo dunia\n"), &[write.clone(), edit.clone()], &[], "a.txt").unwrap();
        assert_eq!((a, d), (1, 0), "berkas baru: hanya isi akhir yang ditambah\n{p}");
        assert!(p.contains("+halo dunia") && !p.contains("-halo"), "{p}");
        // Rentang sebelum perubahan terakhir: isi akhir rentang = isi sekarang dibalik perubahan sesudahnya.
        let later = convert::unified_diff("a.txt", "halo dunia\n", "halo semua\n").0;
        let (p, ..) = compose_patches(Some("halo semua\n"), &[write.clone(), edit.clone()], &[later], "a.txt").unwrap();
        assert!(p.contains("+halo dunia"), "{p}");
        // Isi berkas sudah diubah di luar agent: tidak bisa disusun.
        assert!(compose_patches(Some("lain sama sekali\n"), &[write, edit], &[], "a.txt").is_none());
    }

    #[test]
    fn sesi_tanpa_transkrip_tidak_membuat_berkas() {
        let h = AcpHost::new(tmp("none"));
        assert!(h.messages("ses_x").is_empty());
        assert!(h.opencode_handoff("ses_x", 24_000).is_none());
        assert!(!h.owns_message("ses_x", "msg_1"));
        assert!(!h.sess_path("ses_x").exists());
        assert!(!h.cancel("ses_x"));
    }

    #[test]
    fn agent_diam_dijelaskan() {
        assert!(is_turn_content("agent_message_chunk") && is_turn_content("tool_call") && is_turn_content("plan"));
        assert!(!is_turn_content("available_commands_update") && !is_turn_content("config_option_update"));
        let m = silent_message("Kilo", Duration::from_secs(180));
        assert!(m.starts_with("Kilo belum merespons setelah 3 menit"), "{m}");
        assert!(m.contains("Masuk"));
        assert!(silent_message("X", Duration::from_secs(20)).contains("1 menit"));
    }

    #[test]
    fn prompt_ditolak_bila_agent_mati() {
        let h = AcpHost::new(tmp("off"));
        let e = h.prompt("C:\\p", "ses_1", "hai", "acp-codex", "gpt", None, &[], &[], vec![]).unwrap_err();
        assert!(e.contains("belum diaktifkan"), "{e}");
    }

    /// Uji langsung dengan agent sungguhan (memakai kuota langganan; tidak jalan di CI):
    /// `ZANDOR_ACP_LIVE=claude ZANDOR_ACP_LIVE_CMD=node ZANDOR_ACP_LIVE_ARGS="C:/…/dist/index.js" cargo test --offline live_acp -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_acp() {
        let agent = std::env::var("ZANDOR_ACP_LIVE").expect("set ZANDOR_ACP_LIVE");
        let def = agents::by_id(&agent).expect("agent dikenal");
        let root = tmp("live");
        let h = AcpHost::new(root.clone());
        {
            let mut st = lock(&h.0.st);
            let args = std::env::var("ZANDOR_ACP_LIVE_ARGS").map(|a| a.split('|').map(String::from).collect()).unwrap_or_default();
            st.config.agents.insert(agent.clone(), agents::AgentConfig { enabled: true, command: std::env::var("ZANDOR_ACP_LIVE_CMD").ok(), args, ..Default::default() });
            st.permission_mode = "auto-all".into();
        }
        let n = h.refresh_models(&agent).expect("model");
        println!("{n} model");
        let model = std::env::var("ZANDOR_ACP_LIVE_MODEL").unwrap_or_else(|_| h.models()[0].model_id.clone());
        let work = root.join("work");
        std::fs::create_dir_all(&work).unwrap();
        let dir = work.display().to_string();
        let (tx, rx) = std::sync::mpsc::channel::<EngineEvent>();
        let tx = Mutex::new(tx);
        h.subscribe(&dir, Arc::new(AtomicBool::new(false)), Arc::new(move |e| {
            let _ = tx.lock().unwrap().send(e);
        }));
        let h2 = h.clone();
        let run = |text: &str| {
            h.prompt(&dir, "ses_live", text, def.provider_id, &model, None, &[], &[], vec![]).unwrap();
            loop {
                match rx.recv_timeout(Duration::from_secs(300)).expect("event") {
                    // Izin dijawab seperti ChatStore pada mode auto-all.
                    EngineEvent::PermissionAsked(r) => {
                        println!("izin: {} {:?}", r.permission, r.patterns);
                        h2.reply_permission(&r.id, PermissionReply::Once).unwrap();
                    }
                    EngineEvent::PartUpdated(p) => {
                        if let PartKind::Tool { tool, state, .. } = &p.kind {
                            println!("tool {tool} {:?} {:?}", state.status, state.title);
                        }
                    }
                    EngineEvent::SessionError { error, .. } => println!("galat: {}", error.message),
                    EngineEvent::SessionStatus { status: SessionRunStatus::Idle, .. } => break,
                    _ => {}
                }
            }
        };
        run("Buat berkas halo.txt berisi kata halo di folder kerja saat ini, lalu balas singkat: selesai.");
        let msgs = h.messages("ses_live");
        let last = msgs.last().unwrap();
        println!("finish={:?} error={:?} tokens={:?}", last.info.finish, last.info.error, last.info.tokens);
        assert!(last.info.error.is_none(), "{:?}", last.info.error);
        assert!(work.join("halo.txt").is_file(), "berkas dibuat agent");
        // giliran kedua memakai sesi ACP yang sama (konteks tersambung)
        run("Apa nama berkas yang baru saja kamu buat? Jawab nama berkasnya saja.");
        let msgs = h.messages("ses_live");
        let answer = crate::core::chat::message_text(msgs.last().unwrap());
        println!("jawaban: {answer}");
        assert!(answer.to_lowercase().contains("halo"));
        // Compact Zandor (agent tanpa /compact): ringkasan jadi pesan, sesi agent diganti, konteks tetap tersambung.
        println!("perintah agent: {:?} (compact sendiri: {})", h.commands(def.provider_id).iter().map(|c| c.name.clone()).collect::<Vec<_>>(), h.supports_compact(def.provider_id));
        {
            let before = lock(&h.0.st).sessions["ses_live"].acp_sid.clone();
            h.compact(&dir, "ses_live", def.provider_id, &model, h.messages("ses_live")).expect("compact");
            while rx.try_recv().is_ok() {}
            let summary = crate::core::chat::message_text(h.messages("ses_live").last().unwrap());
            println!("ringkasan: {summary}");
            assert!(summary.starts_with(COMPACT_TITLE) && summary.to_lowercase().contains("halo"));
            run("Sebutkan lagi nama berkas yang kamu buat di awal percakapan. Jawab nama berkasnya saja.");
            let s = lock(&h.0.st).sessions["ses_live"].acp_sid.clone();
            assert!(s.is_some() && s != before, "sesi agent baru sesudah compact");
            let answer = crate::core::chat::message_text(h.messages("ses_live").last().unwrap());
            println!("jawaban sesudah compact: {answer}");
            assert!(answer.to_lowercase().contains("halo"));
        }
        // Alat Zandor lewat server MCP (butuh ZANDOR_MCP_EXE = exe aplikasi hasil build).
        if std::env::var_os("ZANDOR_MCP_EXE").is_some() {
            run("Panggil tool job_start dari server MCP zandor dengan command `echo siap di http://localhost:4567`, lalu balas port yang terdeteksi.");
            let msgs = h.messages("ses_live");
            let answer = crate::core::chat::message_text(msgs.last().unwrap());
            println!("jawaban mcp: {answer}");
            let jobs = root.parent().unwrap().join("jobs");
            let found = std::fs::read_dir(&jobs).into_iter().flatten().flatten().any(|e| std::fs::read_to_string(e.path()).is_ok_and(|t| t.contains("localhost:4567") && t.contains("\"sessionID\":\"ses_live\"")));
            assert!(found, "job dibuat lewat MCP Zandor di {jobs:?}");
            assert!(answer.contains("4567"));
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn blok_prompt_dengan_konteks_dan_lampiran() {
        let files = vec![
            FileAttachment { mime: "image/png".into(), url: "data:image/png;base64,QUJD".into(), filename: Some("a.png".into()) },
            FileAttachment { mime: "text/plain".into(), url: "file:///C:/w/b.txt".into(), filename: Some("b.txt".into()) },
        ];
        let b = AcpHost::prompt_blocks("tanya", &["catatan".into()], &files, Some("riwayat".into()), true, None);
        assert_eq!(b[0]["text"], "riwayat");
        assert_eq!(b[1]["text"], "tanya");
        assert_eq!(b[2]["text"], "catatan");
        assert_eq!(b[3]["type"], "image");
        assert_eq!(b[3]["data"], "QUJD");
        assert_eq!(b[4]["type"], "resource_link");
        assert!(b[5]["text"].as_str().unwrap().contains("b.txt"));
        // tanpa dukungan gambar: gambar data-URL jadi catatan
        let b = AcpHost::prompt_blocks("x", &[], &files[..1], None, false, None);
        assert!(b.last().unwrap()["text"].as_str().unwrap().contains("a.png"));
    }
}
