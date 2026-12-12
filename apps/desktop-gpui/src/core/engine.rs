//! Klien HTTP + SSE ke engine opencode v2 (`/api/...`). Data v2 diterjemahkan ke bentuk v1 yang dipakai UI lewat
//! `core::v2`. Blocking (ureq); panggil dari background executor.
#![allow(dead_code)]
use super::attachments::{attachment_parts, FileAttachment};
use super::local_sessions as ls;
use super::types::*;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub struct ConnectionInfo {
    pub url: String,
    pub username: String,
    pub password: String,
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionInfo {
    pub id: String,
    pub title: String,
    pub directory: String,
    pub created: f64,
    pub updated: f64,
    /// ID sesi induk bila sesi ini dibuat sebagai sesi anak (mode Orkestrator / sub-agent).
    pub parent_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SessionFileDiff {
    pub file: String,
    pub patch: String,
    pub additions: u32,
    pub deletions: u32,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileNode {
    pub name: String,
    pub path: String,
    pub absolute: String,
    pub is_dir: bool,
    pub ignored: bool,
}

/// Opsi tambahan model yang dilaporkan agent ACP sendiri (mis. Fast mode kategori `speed`, Ultracode Claude Code).
/// Hanya diisi dari `configOptions` agent untuk model yang pernah dipakai, jadi tidak pernah dikarang.
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct ModelExtra {
    pub id: String,
    pub name: String,
    pub category: String,
    #[serde(default)]
    pub description: String,
    /// Nilai yang sedang aktif di agent saat terakhir dilaporkan.
    #[serde(default)]
    pub current: String,
    /// (nilai, label) dari agent.
    pub values: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ModelOption {
    pub provider_id: String,
    pub provider_name: String,
    pub model_id: String,
    pub name: String,
    pub variants: Vec<String>,
    pub default_variant: Option<String>,
    pub context_limit: Option<u64>,
    pub output_limit: Option<u64>,
    pub reasoning: Option<bool>,
    pub tool_call: Option<bool>,
    pub attachment: Option<bool>,
    pub inputs: Vec<String>,
    /// Tarif API model dari katalog engine (USD per 1 juta token), bila tersedia.
    pub price: Option<super::pricing::ModelPrice>,
    /// Opsi tambahan dari agent ACP (lihat [`ModelExtra`]).
    pub extras: Vec<ModelExtra>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EngineCommand {
    pub name: String,
    pub description: Option<String>,
    pub source: Option<String>,
    pub hints: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelRef {
    pub provider_id: String,
    pub model_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogProvider {
    pub id: String,
    pub name: String,
    pub env: Vec<String>,
    pub connected: bool,
    pub model_count: usize,
}

#[derive(Debug)]
pub struct EngineError(pub String);
impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for EngineError {}
pub type Result<T> = std::result::Result<T, EngineError>;

/// Judul bawaan engine ("New session - 2026-…") = belum diberi nama.
pub fn is_default_session_title(title: &str) -> bool {
    let Some(rest) = title.strip_prefix("New session - ") else { return false };
    let b = rest.as_bytes();
    b.len() >= 11
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
        && b[10] == b'T'
}

fn b64(input: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in input.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Rentang `from`/`to` untuk `GET /api/session/:id/diff`. Tanpa `from`, v2 hanya memberi giliran terbaru, padahal
/// v1 (tanpa `messageID`) memberi seluruh sesi; jadi untuk seluruh sesi kirim pesan pengguna pertama s.d. terakhir.
/// `message_id` = satu giliran: cukup `from` (v2: `to` ikut MENYERTAKAN giliran pesan itu, jadi tidak dipakai).
/// None tanpa pesan pengguna = belum ada giliran.
fn diff_range(users: &[String], message_id: Option<&str>) -> Option<Vec<(&'static str, String)>> {
    let (from, to) = match message_id {
        Some(m) => (m.to_string(), None),
        None => {
            let first = users.iter().min_by(|a, b| super::types::msg_cmp(a, b))?.clone();
            let last = users.iter().max_by(|a, b| super::types::msg_cmp(a, b)).filter(|l| **l != first).cloned();
            (first, last)
        }
    };
    let mut v = vec![("from", from)];
    v.extend(to.map(|t| ("to", t)));
    Some(v)
}

/// Judul sesi sementara untuk panggilan sekali jalan (judul otomatis, saran langkah). Disembunyikan dari daftar sesi;
/// sisa yang tertinggal (aplikasi tertutup di tengah panggilan) dihapus saat daftar dimuat.
pub const HELPER_SESSION_TITLE: &str = "Zandor · tugas singkat";

/// Batas `before` fork untuk jawaban agent `m`: pesan pengguna pertama sesudah `m` (None = salin seluruh riwayat).
fn fork_boundary(list: &[Value], m: &str) -> Option<String> {
    list.iter()
        .filter(|x| sv(x, "type") == "user" && super::types::msg_cmp(&sv(x, "id"), m).is_gt())
        .map(|x| sv(x, "id"))
        .min_by(|a, b| super::types::msg_cmp(a, b))
}

pub fn basic_auth_header(info: &ConnectionInfo) -> String {
    format!("Basic {}", b64(format!("{}:{}", info.username, info.password).as_bytes()))
}

fn q(v: &str) -> String {
    let mut o = String::new();
    for b in v.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            _ => o.push_str(&format!("%{b:02X}")),
        }
    }
    o
}

fn sv(o: &Value, k: &str) -> String {
    o.get(k).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn arr(v: Value) -> Vec<Value> {
    match super::v2::data(v) {
        Value::Array(a) => a,
        _ => vec![],
    }
}

/// Nama env rahasia proses engine (kunci API pengguna) yang dikosongkan untuk terminal PTY engine v2.
static SCRUB_ENV: std::sync::LazyLock<std::sync::Mutex<Vec<String>>> = std::sync::LazyLock::new(Default::default);

/// Catat nama env rahasia engine (dipanggil host saat menyusun konfigurasi engine).
pub fn set_scrub_env(names: Vec<String>) {
    if let Ok(mut v) = SCRUB_ENV.lock() {
        *v = names;
    }
}

/// Override env PTY: semua kunci sensitif diisi string kosong (engine v2 menggabungkan env prosesnya ke terminal).
fn pty_env() -> Value {
    let mut o = serde_json::Map::new();
    for k in ["OPENCODE_SERVER_PASSWORD", "OPENCODE_CONFIG_CONTENT", "OPENCODE_AUTH_CONTENT", "ZANDOR_PROXY_TOKEN"] {
        o.insert(k.into(), json!(""));
    }
    for (k, _) in std::env::vars() {
        if k.starts_with("ZANDOR_SECRET_") {
            o.insert(k, json!(""));
        }
    }
    if let Ok(v) = SCRUB_ENV.lock() {
        for k in v.iter() {
            o.insert(k.clone(), json!(""));
        }
    }
    Value::Object(o)
}

/// Rute engine remote: kunci path project → (URL dasar, header Authorization). Port klien gabungan (remote.ts):
/// permintaan untuk directory project yang memakai engine remote dikirim ke engine itu, sisanya ke engine lokal.
pub type Routes = Arc<std::sync::RwLock<Vec<(String, String, String)>>>;

fn tls_agent(timeout: Option<Duration>, status_err: bool) -> ureq::Agent {
    // Hanya fitur native-tls yang aktif: penyedia TLS harus dipilih eksplisit agar https (engine remote) berfungsi.
    ureq::Agent::config_builder()
        .timeout_global(timeout)
        .http_status_as_error(status_err)
        .tls_config(ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
        .build()
        .into()
}

/// Percobaan OAuth yang sedang berjalan per integrasi (engine v2 memakai id percobaan, v1 memakai indeks metode).
static OAUTH_ATTEMPTS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, String>>> = std::sync::LazyLock::new(Default::default);

#[derive(Clone)]
pub struct EngineApi {
    info: ConnectionInfo,
    auth: String,
    agent: ureq::Agent,
    routes: Routes,
}

const LOC: &str = "location%5Bdirectory%5D";
/// Alamat penanda klien tanpa engine (tidak pernah dihubungi).
const OFFLINE_URL: &str = "http://engine-off.invalid";
pub const ENGINE_OFF: &str = "engine OpenCode belum menyala";

impl EngineApi {
    /// Klien tanpa engine (B3): engine OpenCode belum menyala. Semua panggilan HTTP gagal cepat; yang tidak butuh
    /// engine (sesi lokal, agent ACP, daftar model tersimpan) tetap berjalan.
    pub fn offline() -> Self {
        Self::new(ConnectionInfo { url: OFFLINE_URL.into(), username: String::new(), password: String::new() })
    }
    pub fn is_offline(&self) -> bool {
        self.info.url == OFFLINE_URL
    }
    pub fn new(info: ConnectionInfo) -> Self {
        Self { auth: basic_auth_header(&info), info, agent: tls_agent(Some(Duration::from_secs(120)), false), routes: Default::default() }
    }

    /// Klien untuk satu engine saja (tanpa rute), mis. untuk cek health engine remote.
    pub fn single(info: ConnectionInfo) -> Self {
        let mut a = Self::new(info);
        a.agent = tls_agent(Some(Duration::from_secs(15)), false);
        a
    }

    /// Ganti tabel rute (dibagi antar klon).
    pub fn set_routes(&self, list: Vec<(String, ConnectionInfo)>) {
        let v = list.into_iter().map(|(k, i)| (k, i.url.trim_end_matches('/').to_string(), basic_auth_header(&i))).collect();
        if let Ok(mut r) = self.routes.write() {
            *r = v;
        }
    }

    /// (URL dasar, auth) untuk directory.
    fn target(&self, dir: Option<&str>) -> (String, String) {
        if let Some(d) = dir {
            let k = super::projects::path_key(d);
            if let Ok(r) = self.routes.read() {
                // port routeOf: project yang memuat direktori (atau sama persis), path terpanjang menang
                let inside = |p: &str| {
                    let base = p.trim_end_matches(['/', '\\']);
                    k == p || k.starts_with(&format!("{base}/")) || k.starts_with(&format!("{base}\\"))
                };
                if let Some((_, u, a)) = r.iter().filter(|(p, _, _)| inside(p)).max_by_key(|(p, _, _)| p.len()) {
                    return (u.clone(), a.clone());
                }
            }
        }
        (self.info.url.trim_end_matches('/').to_string(), self.auth.clone())
    }

    fn auth_for(&self, url: &str) -> String {
        if let Ok(r) = self.routes.read() {
            if let Some((_, _, a)) = r.iter().find(|(_, u, _)| url.starts_with(&format!("{u}/"))) {
                return a.clone();
            }
        }
        self.auth.clone()
    }

    /// URL engine. `dir` memilih rute engine sekaligus dikirim sebagai `location[directory]`.
    fn url(&self, path: &str, dir: Option<&str>, extra: &[(&str, String)]) -> String {
        self.url_with(path, dir, dir.is_some(), extra)
    }

    fn url_with(&self, path: &str, dir: Option<&str>, with_location: bool, extra: &[(&str, String)]) -> String {
        let mut u = format!("{}{}", self.target(dir).0, path);
        let mut qs: Vec<String> = Vec::new();
        if let Some(d) = dir.filter(|_| with_location) {
            qs.push(format!("{LOC}={}", q(d)));
        }
        for (k, v) in extra {
            qs.push(format!("{k}={}", q(v)));
        }
        if !qs.is_empty() {
            u.push('?');
            u.push_str(&qs.join("&"));
        }
        u
    }

    fn call(&self, method: &str, url: &str, body: Option<Value>) -> Result<Value> {
        if self.is_offline() && url.starts_with(OFFLINE_URL) {
            return Err(EngineError(ENGINE_OFF.into()));
        }
        // Build debug: `ZANDOR_TRACE_LOC=1` mencetak setiap panggilan ber-`location` (memuat instance engine per folder).
        if cfg!(debug_assertions) && url.contains(LOC) && std::env::var_os("ZANDOR_TRACE_LOC").is_some() {
            eprintln!("[loc] {method} {}", url.split_once("/api/").map_or(url, |(_, r)| r));
        }
        let e = |x: ureq::Error| EngineError(format!("{method} {url}: {x}"));
        let auth = self.auth_for(url);
        let mut resp = match (method, body) {
            ("GET", _) => self.agent.get(url).header("Authorization", &auth).call().map_err(e)?,
            ("DELETE", _) => self.agent.delete(url).header("Authorization", &auth).call().map_err(e)?,
            (m, b) => {
                let req = match m {
                    "PATCH" => self.agent.patch(url),
                    "PUT" => self.agent.put(url),
                    _ => self.agent.post(url),
                };
                req.header("Authorization", &auth).send_json(b.unwrap_or(json!({}))).map_err(e)?
            }
        };
        let status = resp.status().as_u16();
        let text = resp.body_mut().read_to_string().unwrap_or_default();
        if !(200..300).contains(&status) {
            return Err(EngineError(format!("engine {status} untuk {method} {url}: {text}")));
        }
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(|x| EngineError(format!("JSON tidak valid dari engine: {x}")))
    }

    fn get(&self, path: &str, dir: Option<&str>, extra: &[(&str, String)]) -> Result<Value> {
        self.call("GET", &self.url(path, dir, extra), None)
    }
    /// GET tanpa `location` (endpoint sesi), `dir` hanya untuk memilih rute engine.
    fn get_at(&self, path: &str, dir: Option<&str>, extra: &[(&str, String)]) -> Result<Value> {
        self.call("GET", &self.url_with(path, dir, false, extra), None)
    }
    fn post(&self, path: &str, dir: Option<&str>, body: Value) -> Result<Value> {
        self.call("POST", &self.url(path, dir, &[]), Some(body))
    }
    fn post_at(&self, path: &str, dir: Option<&str>, body: Value) -> Result<Value> {
        self.call("POST", &self.url_with(path, dir, false, &[]), Some(body))
    }
    fn send_at(&self, method: &str, path: &str, dir: Option<&str>, body: Option<Value>) -> Result<Value> {
        self.call(method, &self.url_with(path, dir, false, &[]), body)
    }

    pub fn health(&self) -> Result<String> {
        Ok(sv(&super::v2::data(self.get("/api/info", None, &[])?), "version"))
    }
    /// Info satu sesi (mis. sesi anak orkestrator di folder worktree yang tidak ikut daftar sesi folder project).
    pub fn get_session(&self, dir: &str, id: &str) -> Result<SessionInfo> {
        if ls::is_local(id) {
            return ls::with(|x| x.get(id)).map(|s| with_local_activity(s.info())).ok_or_else(|| EngineError(format!("sesi {id} tidak ditemukan")));
        }
        Ok(super::v2::session_info(&super::v2::data(self.get_at(&format!("/api/session/{id}"), Some(dir), &[])?)))
    }
    fn sessions(&self, dir: Option<&str>, filter_dir: bool) -> Result<Vec<Value>> {
        let mut out = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..40 {
            let mut extra: Vec<(&str, String)> = vec![("limit", "200".into())];
            if let (true, Some(d)) = (filter_dir, dir) {
                extra.push(("directory", d.to_string()));
            }
            if let Some(c) = &cursor {
                extra.push(("cursor", c.clone()));
            }
            let v = self.get_at("/api/session", dir, &extra)?;
            let next = v.pointer("/cursor/next").and_then(Value::as_str).map(String::from);
            let page = arr(v);
            let n = page.len();
            out.extend(page);
            match next {
                Some(c) if n > 0 && cursor.as_deref() != Some(c.as_str()) => cursor = Some(c),
                _ => break,
            }
        }
        Ok(out)
    }
    pub fn list_sessions(&self, dir: &str) -> Result<Vec<SessionInfo>> {
        let mut out = self.without_helpers(with_acp_activity(self.sessions(Some(dir), true)?));
        out.extend(local_list(Some(dir)));
        Ok(out)
    }
    /// Semua sesi engine lokal dari semua folder dalam satu permintaan.
    pub fn list_all_sessions(&self) -> Result<Vec<SessionInfo>> {
        let mut out = self.without_helpers(with_acp_activity(self.sessions(None, false)?));
        out.extend(local_list(None));
        Ok(out)
    }

    /// Id sesi di engine untuk `id`: id engine itu sendiri, atau pendamping sesi lokal (None = belum punya).
    fn engine_sid(id: &str) -> Option<String> {
        if !ls::is_local(id) {
            return Some(id.to_string());
        }
        ls::with(|x| x.get(id)?.backing)
    }

    /// Seperti [`Self::engine_sid`], tetapi sesi lokal tanpa pendamping dibuatkan satu di engine. Hanya untuk aksi yang
    /// memang memakai model engine (kirim prompt, perintah, ringkas); aksi baca tidak pernah membuatnya.
    fn ensure_engine_sid(&self, dir: &str, id: &str) -> Result<String> {
        if let Some(e) = Self::engine_sid(id) {
            return Ok(e);
        }
        let local = ls::with(|x| x.get(id)).ok_or_else(|| EngineError(format!("sesi {id} tidak ditemukan")))?;
        let e = self.create_session_with_parent(dir, Some(&local.title), None)?;
        ls::with(|x| x.set_backing(id, &e.id));
        Ok(e.id)
    }

    /// Buat sesi milik Zandor (tidak dicatat engine). Dipakai saat sesi dimulai dengan model agent ACP.
    pub fn create_local_session(&self, dir: &str, title: Option<&str>, parent_id: Option<&str>) -> Result<SessionInfo> {
        if self.is_remote_dir(dir) {
            return self.create_session_with_parent(dir, title, parent_id);
        }
        let s = ls::with(|x| x.create(dir, title, parent_id));
        super::v2::remember_session(&s.id, &s.directory);
        Ok(s)
    }
    /// Sembunyikan sesi sementara `HELPER_SESSION_TITLE`; yang sudah basi (>10 menit, sisa aplikasi tertutup di
    /// tengah panggilan) dihapus di latar. Yang masih baru dibiarkan: mungkin sedang dipakai.
    fn without_helpers(&self, list: Vec<SessionInfo>) -> Vec<SessionInfo> {
        let (helpers, rest): (Vec<_>, Vec<_>) = list.into_iter().partition(|s| s.title == HELPER_SESSION_TITLE);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0);
        let stale: Vec<_> = helpers.into_iter().filter(|s| now - s.updated > 600_000.0).map(|s| (s.directory, s.id)).collect();
        if !stale.is_empty() {
            let me = self.clone();
            std::thread::spawn(move || {
                for (dir, id) in stale {
                    let _ = me.delete_session(&dir, &id);
                }
            });
        }
        rest
    }
    /// Apakah direktori ini diarahkan ke engine remote (bukan engine lokal).
    pub fn is_remote_dir(&self, dir: &str) -> bool {
        self.target(Some(dir)).0 != self.info.url.trim_end_matches('/')
    }
}

/// Sesi lokal (milik Zandor) dengan aktivitas ACP terakhirnya.
fn local_list(dir: Option<&str>) -> Vec<SessionInfo> {
    ls::with(|x| x.list(dir)).into_iter().map(with_local_activity).collect()
}

fn with_local_activity(mut s: SessionInfo) -> SessionInfo {
    super::v2::remember_session(&s.id, &s.directory);
    if let Some(t) = super::acp::host().last_activity(&s.id) {
        s.updated = s.updated.max(t);
    }
    s
}

/// Data engine dengan id sesi pendamping diganti id sesi lokalnya.
fn local_view(mut list: Vec<Value>) -> Vec<Value> {
    let map = ls::with(|x| x.backing_map());
    if !map.is_empty() {
        list.iter_mut().for_each(|v| remap_ids(v, &map));
    }
    list
}

/// Ganti setiap nilai teks yang persis sama dengan id sesi pendamping menjadi id sesi lokalnya. Id sesi engine unik
/// (`ses_…`), jadi pencocokan nilai utuh tidak salah kena teks lain.
fn remap_ids(v: &mut Value, map: &std::collections::HashMap<String, String>) {
    match v {
        Value::String(s) => {
            if let Some(l) = map.get(s.as_str()) {
                *s = l.clone();
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|x| remap_ids(x, map)),
        Value::Object(o) => o.values_mut().for_each(|x| remap_ids(x, map)),
        _ => {}
    }
}

fn with_acp_activity(list: Vec<Value>) -> Vec<SessionInfo> {
    let acp = super::acp::host();
    // Sesi pendamping sesi lokal tidak ditampilkan sendiri: sudah terwakili sesi lokalnya.
    let backing = ls::with(|x| x.backing_ids());
    list.iter()
        .filter(|v| v.get("time").and_then(|t| t.get("archived")).is_none_or(Value::is_null))
        .filter(|v| !backing.contains(&sv(v, "id")))
        .map(super::v2::session_info)
        .map(|mut s| {
            // Giliran agent ACP tidak menyentuh waktu sesi di engine: pakai aktivitas ACP terakhir bila lebih baru.
            if let Some(t) = acp.last_activity(&s.id) {
                s.updated = s.updated.max(t);
            }
            s
        })
        .collect()
}

fn model_ref(m: &ModelRef, variant: Option<&str>) -> Value {
    let mut r = json!({ "id": m.model_id, "providerID": m.provider_id });
    if let Some(v) = variant.filter(|v| !v.is_empty()) {
        r["variant"] = json!(v);
    }
    r
}

impl EngineApi {
    pub fn create_session(&self, dir: &str, title: Option<&str>) -> Result<SessionInfo> {
        self.create_session_with_parent(dir, title, None)
    }

    /// Buat sesi baru dengan induk opsional (sesi anak mode Orkestrator, ADR-086). Induk disimpan di metadata sesi,
    /// bukan `parentID` engine: di v2 sesi anak engine dipaksa di folder induk dan membangunkan induk tiap selesai.
    pub fn create_session_with_parent(&self, dir: &str, title: Option<&str>, parent_id: Option<&str>) -> Result<SessionInfo> {
        let mut body = json!({ "location": { "directory": dir } });
        if let Some(t) = title {
            body["title"] = json!(t);
        }
        if let Some(p) = parent_id.filter(|s| !s.is_empty()) {
            body["metadata"] = json!({ super::v2::PARENT_META: p });
        }
        Ok(super::v2::session_info(&super::v2::data(self.post_at("/api/session", Some(dir), body)?)))
    }
    pub fn rename_session(&self, dir: &str, id: &str, title: &str) -> Result<SessionInfo> {
        if ls::is_local(id) {
            let s = ls::with(|x| x.rename(id, title)).ok_or_else(|| EngineError(format!("sesi {id} tidak ditemukan")))?;
            if let Some(e) = Self::engine_sid(id) {
                let _ = self.send_at("PATCH", &format!("/api/session/{e}"), Some(dir), Some(json!({ "title": title })));
            }
            // Engine tidak tahu sesi ini, jadi pembaruan judul diumumkan sendiri (padanan event `session.updated`).
            super::acp::host().emit(&s.directory, EngineEvent::SessionUpdated { session_id: s.id.clone(), revert: None, title: Some(s.title.clone()), updated: Some(s.updated) });
            return Ok(with_local_activity(s));
        }
        Ok(super::v2::session_info(&super::v2::data(self.send_at("PATCH", &format!("/api/session/{id}"), Some(dir), Some(json!({ "title": title })))?)))
    }
    // ---- PTY engine (ADR-024): terminal hidup di engine, pulih setelah aplikasi dimuat ulang.
    pub fn pty_list(&self, dir: &str) -> Result<Vec<PtyInfo>> {
        // PTY engine hanya hidup di lokasi yang termuat; menanyai lokasi lain justru memuatnya (±200 MB).
        if !self.location_loaded(dir) {
            return Ok(Vec::new());
        }
        Ok(arr(self.get("/api/pty", Some(dir), &[])?).iter().filter_map(to_pty).collect())
    }

    /// Apakah engine sedang memuat lokasi (instance) untuk `dir`. Endpoint ber-`location` (izin, form, PTY, perintah)
    /// MEMUAT lokasi yang belum ada — di opencode v2 itu ±200 MB per folder (diukur, lihat docs/perf-memori.md) — padahal
    /// izin/form/PTY yang tertunda hanya mungkin ada di lokasi yang sudah termuat. `GET /api/debug/location` murah dan
    /// tidak memuat apa pun. Bila engine tidak mengenal endpoint itu, dianggap termuat (perilaku lama).
    pub fn location_loaded(&self, dir: &str) -> bool {
        if self.is_offline() {
            return false;
        }
        match self.loaded_list(Some(dir)) {
            Ok(list) => {
                let k = super::projects::path_key(dir);
                list.iter().any(|d| super::projects::path_key(d) == k)
            }
            // Engine lama tanpa endpoint ini, galat sementara, atau engine mati: perilaku lama (tanya langsung) — lebih
            // aman daripada menyembunyikan izin/PTY; saat engine mati panggilan berlokasi toh gagal tanpa memuat apa pun.
            Err(_) => true,
        }
    }

    /// Folder yang sedang dimuat engine (`None` bila endpoint tidak tersedia). `dir` hanya memilih rute engine.
    pub fn loaded_locations(&self, dir: Option<&str>) -> Option<Vec<String>> {
        self.loaded_list(dir).ok()
    }

    fn loaded_list(&self, dir: Option<&str>) -> Result<Vec<String>> {
        let v = self.get_at("/api/debug/location", dir, &[])?;
        let list = match &v {
            Value::Array(_) => arr(v),
            _ => arr(super::v2::data(v)),
        };
        Ok(list.iter().filter_map(|l| l.get("directory").and_then(Value::as_str).map(String::from)).collect())
    }
    pub fn pty_create(&self, dir: &str, command: &str, args: &[String], title: Option<&str>) -> Result<PtyInfo> {
        let mut body = json!({ "command": command, "cwd": dir, "env": pty_env() });
        if !args.is_empty() {
            body["args"] = json!(args);
        }
        if let Some(t) = title {
            body["title"] = json!(t);
        }
        to_pty(&super::v2::data(self.post("/api/pty", Some(dir), body)?)).ok_or_else(|| EngineError("respons /api/pty tidak dikenali".into()))
    }
    pub fn pty_resize(&self, dir: &str, id: &str, cols: u16, rows: u16) -> Result<()> {
        self.call("PUT", &self.url(&format!("/api/pty/{}", q(id)), Some(dir), &[]), Some(json!({ "size": { "cols": cols, "rows": rows } }))).map(|_| ())
    }
    pub fn pty_remove(&self, dir: &str, id: &str) -> Result<()> {
        self.call("DELETE", &self.url(&format!("/api/pty/{}", q(id)), Some(dir), &[]), None).map(|_| ())
    }
    /// URL `ws://…/connect` siap pakai (tiket sekali pakai sudah diminta).
    pub fn pty_connect_url(&self, dir: &str, id: &str, cursor: u64) -> Result<String> {
        let u = self.url(&format!("/api/pty/{}/connect-token", q(id)), Some(dir), &[]);
        let auth = self.auth_for(&u);
        let mut resp = self.agent.post(&u).header("Authorization", &auth).header("x-opencode-ticket", "1").send_json(json!({})).map_err(|x| EngineError(format!("POST {u}: {x}")))?;
        let text = resp.body_mut().read_to_string().unwrap_or_default();
        let v = super::v2::data(serde_json::from_str(&text).unwrap_or(Value::Null));
        let ticket = v["ticket"].as_str().filter(|t| !t.is_empty()).ok_or_else(|| EngineError("engine tidak memberi tiket terminal".into()))?;
        let base = self.target(Some(dir)).0;
        let ws = base
            .strip_prefix("http://")
            .map(|r| format!("ws://{r}"))
            .or_else(|| base.strip_prefix("https://").map(|r| format!("wss://{r}")))
            .ok_or_else(|| EngineError(format!("URL engine tidak dikenal: {base}")))?;
        Ok(format!("{ws}/api/pty/{}/connect?ticket={}&cursor={cursor}&{LOC}={}", q(id), q(ticket), q(dir)))
    }
    pub fn delete_session(&self, dir: &str, id: &str) -> Result<()> {
        if ls::is_local(id) {
            if let Some(e) = ls::with(|x| x.remove(id)).and_then(|s| s.backing) {
                let _ = self.send_at("DELETE", &format!("/api/session/{e}"), Some(dir), None);
            }
            super::acp::host().forget(id);
            return Ok(());
        }
        self.send_at("DELETE", &format!("/api/session/{id}"), Some(dir), None)?;
        super::acp::host().forget(id);
        Ok(())
    }
    pub fn list_files(&self, dir: &str, path: &str) -> Result<Vec<FileNode>> {
        let base = std::path::Path::new(dir);
        Ok(arr(self.get("/api/fs/list", Some(dir), &[("path", path.into())])?)
            .iter()
            .map(|n| {
                let rel = sv(n, "path").replace('\\', "/");
                let name = rel.rsplit('/').find(|s| !s.is_empty()).unwrap_or(&rel).to_string();
                FileNode {
                    absolute: base.join(&rel).to_string_lossy().into_owned(),
                    is_dir: sv(n, "type") == "directory",
                    ignored: false,
                    name,
                    path: rel,
                }
            })
            .collect())
    }
    fn raw_models(&self) -> Result<Vec<Value>> {
        // Katalog model dimuat engine sesudah start dan bertahap: daftar pertama bisa kosong, lalu hanya provider
        // bawaan (mis. 13 model opencode) sebelum provider kustom menyusul. Tunggu sampai jumlahnya stabil.
        // Stabil = jumlah sama pada 3 pembacaan berturut-turut (±0,8 dtk); provider login bisa menyusul lebih lambat.
        let mut last: Vec<Value> = Vec::new();
        let mut same = 0;
        for i in 0..20 {
            let now = arr(self.get("/api/model", None, &[("types", "chat".into())])?);
            same = if !now.is_empty() && now.len() == last.len() { same + 1 } else { 0 };
            last = now;
            if same >= 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(if last.is_empty() { 250 * (i + 1).min(4) } else { 400 }));
        }
        Ok(last)
    }
    pub fn list_models(&self) -> Result<Vec<ModelOption>> {
        let cache = super::services::app_data_dir().join("engine-models.json");
        if self.is_offline() {
            // Engine belum menyala: model engine dari daftar terakhir yang tersimpan, agar pemilih model tetap lengkap.
            let mut out: Vec<ModelOption> = std::fs::read_to_string(&cache).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            out.retain(|m| !super::acp::is_acp_provider(&m.provider_id));
            out.extend(super::acp::host().models());
            return Ok(out);
        }
        let providers: Vec<Value> = arr(self.get("/api/provider", None, &[]).unwrap_or(Value::Null));
        let pname = |id: &str| providers.iter().find(|p| sv(p, "id") == id).map(|p| sv(p, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| id.to_string());
        let mut out = Vec::new();
        for m in self.raw_models()? {
            if m.get("enabled").and_then(Value::as_bool) == Some(false) {
                continue;
            }
            let caps = m.get("capabilities");
            let limit = m.get("limit");
            let inputs: Vec<String> = caps.and_then(|c| c.get("input")).and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let variants: Vec<String> = m.get("variants").and_then(Value::as_array).map(|a| a.iter().map(|v| sv(v, "id")).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
            let id = sv(&m, "id");
            let pid = sv(&m, "providerID");
            out.push(ModelOption {
                provider_name: super::model_switch::title_case(&pname(&pid)),
                provider_id: pid,
                name: Some(sv(&m, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| id.clone()),
                reasoning: Some(!variants.is_empty()),
                variants,
                default_variant: None,
                context_limit: limit.and_then(|l| l.get("context")).and_then(Value::as_u64).filter(|v| *v > 0),
                output_limit: limit.and_then(|l| l.get("output")).and_then(Value::as_u64).filter(|v| *v > 0),
                tool_call: caps.map(|c| c.get("tools").and_then(Value::as_bool).unwrap_or(false)),
                attachment: Some(inputs.iter().any(|i| i != "text")),
                inputs,
                price: super::pricing::model_price(&id, m.get("cost")),
                extras: vec![],
                model_id: id,
            });
        }
        // Build publik tidak menawarkan model gratis opencode (Syarat Layanan opencode, lihat core::channel).
        out.retain(super::channel::model_allowed);
        if !out.is_empty() && !self.is_remote_dir("") {
            let _ = std::fs::write(&cache, serde_json::to_string(&out).unwrap_or_default());
        }
        // Model agent CLI (ACP) yang diaktifkan pengguna: memakai login langganan CLI masing-masing.
        out.extend(super::acp::host().models());
        Ok(out)
    }

    /// Katalog harga model dari engine (tarif tingkat pertama per model).
    pub fn list_catalog_prices(&self) -> Result<super::pricing::PriceBook> {
        let mut book = super::pricing::PriceBook::new();
        for m in self.raw_models()? {
            let (pid, id) = (sv(&m, "providerID"), sv(&m, "id"));
            if let Some(p) = super::pricing::model_price(&id, m.get("cost")) {
                book.entries.insert(format!("{}/{}", pid.to_ascii_lowercase(), id.to_ascii_lowercase()), p);
            }
        }
        book.updated_at_ms = super::quota::now_ms();
        Ok(book)
    }
    fn engine_messages(&self, dir: &str, id: &str) -> Result<Vec<Value>> {
        let mut out = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..200 {
            let mut extra: Vec<(&str, String)> = vec![("limit", "200".into())];
            match &cursor {
                Some(c) => extra.push(("cursor", c.clone())),
                None => extra.push(("order", "asc".into())),
            }
            let v = self.get_at(&format!("/api/session/{id}/message"), Some(dir), &extra)?;
            let next = v.pointer("/cursor/next").and_then(Value::as_str).map(String::from);
            let page = arr(v);
            let n = page.len();
            out.extend(page);
            match next {
                Some(c) if n > 0 && cursor.as_deref() != Some(c.as_str()) => cursor = Some(c),
                _ => break,
            }
        }
        Ok(out)
    }
    /// Pesan sesi: dari engine, digabung dengan giliran agent ACP (urut menurut id menaik).
    pub fn list_messages(&self, dir: &str, id: &str) -> Result<Vec<ChatMessage>> {
        let mut msgs = match Self::engine_sid(id) {
            Some(e) => super::v2::messages_v1(id, &self.engine_messages(dir, &e)?),
            None => Vec::new(),
        };
        let acp = super::acp::host().messages(id);
        if !acp.is_empty() {
            msgs.extend(acp);
            msgs.sort_by(|a, b| super::types::msg_cmp(&a.info.id, &b.info.id));
        }
        Ok(msgs)
    }
    pub fn list_permissions(&self, dir: &str) -> Result<Vec<PermissionRequest>> {
        let engine = if self.is_offline() || !self.location_loaded(dir) { Vec::new() } else { arr(self.get("/api/permission/request", Some(dir), &[])?) };
        let mut v: Vec<PermissionRequest> = local_view(engine).iter().filter_map(|p| to_permission(&super::v2::permission_v1(p))).collect();
        v.extend(super::acp::host().permissions(dir));
        Ok(v)
    }
    pub fn list_questions(&self, dir: &str) -> Result<Vec<QuestionRequest>> {
        let engine = if self.is_offline() || !self.location_loaded(dir) { Vec::new() } else { arr(self.get("/api/form", Some(dir), &[])?) };
        let mut v: Vec<QuestionRequest> = local_view(engine).iter().filter_map(|f| to_question(&super::v2::form_v1(f))).collect();
        v.extend(super::acp::host().questions());
        Ok(v)
    }
    /// Status jalan sesi menurut engine (`GET /api/session/active`: hanya sesi yang sedang jalan yang tercantum).
    pub fn session_status(&self, dir: &str, id: &str) -> Result<SessionRunStatus> {
        if super::acp::host().busy(id) {
            return Ok(SessionRunStatus::Busy);
        }
        let Some(e) = Self::engine_sid(id) else { return Ok(SessionRunStatus::Idle) };
        let v = super::v2::data(self.get_at("/api/session/active", Some(dir), &[])?);
        Ok(v.get(&e).and_then(Value::as_object).map(|o| {
            let mut o = o.clone();
            // v2: `running` = sedang jalan.
            if o.get("type").and_then(Value::as_str).is_some_and(|t| t != "retry" && t != "idle") {
                o.insert("type".into(), json!("busy"));
            }
            parse_run_status(&o)
        }).unwrap_or(SessionRunStatus::Idle))
    }
    pub fn list_todos(&self, dir: &str, id: &str) -> Result<Vec<Todo>> {
        if let Some(t) = super::acp::host().todos(id) {
            return Ok(t);
        }
        Ok(super::v2::todos_from(&self.list_messages(dir, id)?))
    }
    /// Seperti [`Self::list_todos`] tetapi dari pesan yang sudah dimuat (tanpa memuat ulang seluruh riwayat).
    pub fn todos_of(id: &str, msgs: &[ChatMessage]) -> Vec<Todo> {
        super::acp::host().todos(id).unwrap_or_else(|| super::v2::todos_from(msgs))
    }
    fn form_of(&self, dir: &str, req: &str) -> Result<(String, Vec<super::v2::FormField>)> {
        if let Some(f) = super::v2::form_info(req) {
            return Ok(f);
        }
        let _ = self.list_questions(dir);
        super::v2::form_info(req).ok_or_else(|| EngineError(format!("pertanyaan {req} tidak ditemukan")))
    }
    pub fn reply_question(&self, dir: &str, req: &str, answers: Vec<Vec<String>>) -> Result<()> {
        // Pertanyaan dari agent ACP (`zandor_question`): jawaban dikirim ke server MCP lewat folder kontrol.
        if let Some(ctl) = req.strip_prefix(crate::shell::agent_control::QUESTION_PREFIX) {
            super::acp::host().question_done(req);
            return crate::control::reply(&crate::shell::agent_control::control_dir(), ctl, &json!({ "ok": true, "result": answers })).map_err(EngineError);
        }
        let (sid, fields) = self.form_of(dir, req)?;
        let sid = Self::engine_sid(&sid).unwrap_or(sid);
        let answer = super::v2::form_answer(&fields, &answers);
        self.post_at(&format!("/api/session/{sid}/form/{req}/reply"), Some(dir), json!({ "answer": answer })).map(|_| ())
    }
    pub fn reject_question(&self, dir: &str, req: &str) -> Result<()> {
        if let Some(ctl) = req.strip_prefix(crate::shell::agent_control::QUESTION_PREFIX) {
            super::acp::host().question_done(req);
            return crate::control::reply(&crate::shell::agent_control::control_dir(), ctl, &json!({ "ok": true, "result": "Pengguna melewati pertanyaan ini; lanjutkan dengan asumsi yang wajar atau tanyakan lewat teks." })).map_err(EngineError);
        }
        let (sid, _) = self.form_of(dir, req)?;
        let sid = Self::engine_sid(&sid).unwrap_or(sid);
        let u = self.url_with(&format!("/api/session/{sid}/form/{req}"), Some(dir), false, &[("message", "Pengguna melewati pertanyaan ini; lanjutkan dengan asumsi yang wajar atau tanyakan lewat teks.".into())]);
        self.call("DELETE", &u, None).map(|_| ())
    }
    pub fn send_prompt(
        &self,
        dir: &str,
        id: &str,
        text: &str,
        model: Option<&ModelRef>,
        variant: Option<&str>,
        files: &[FileAttachment],
    ) -> Result<()> {
        self.send_prompt_with(dir, id, text, model, variant, files, &[])
    }

    /// Pasang model sesi (v2: model disimpan di sesi, bukan per prompt).
    /// Agent engine untuk giliran berikutnya (`build`/`plan`). Agent `plan` bawaan engine melarang mengubah berkas di
    /// tingkat izin engine. Hanya dikirim bila berubah; kegagalan (engine lama tanpa endpoint) diabaikan.
    pub fn set_agent(&self, dir: &str, id: &str, agent: &str) {
        use std::sync::{Mutex, OnceLock};
        static LAST: OnceLock<Mutex<std::collections::HashMap<String, String>>> = OnceLock::new();
        let last = LAST.get_or_init(Default::default);
        if last.lock().map(|m| m.get(id).map(String::as_str) == Some(agent)).unwrap_or(false) {
            return;
        }
        let Ok(eid) = self.ensure_engine_sid(dir, id) else { return };
        if self.post_at(&format!("/api/session/{eid}/agent"), Some(dir), json!({ "agent": agent })).is_ok() {
            if let Ok(mut m) = last.lock() {
                m.insert(id.to_string(), agent.to_string());
            }
        }
    }

    fn set_model(&self, dir: &str, id: &str, model: Option<&ModelRef>, variant: Option<&str>) -> Result<()> {
        if let Some(m) = model {
            self.post_at(&format!("/api/session/{id}/model"), Some(dir), json!({ "model": model_ref(m, variant) }))?;
        }
        Ok(())
    }

    /// Konteks Zandor (host, memori, sematan, skill, kebijakan) sebagai instruksi tetap sesi di engine v2 — padanan
    /// hook `experimental.chat.system.transform` plugin v1. Dikirim ulang hanya bila isinya berubah.
    fn sync_context(&self, dir: &str, id: &str, eid: &str, text: &str) {
        if self.is_remote_dir(dir) {
            return;
        }
        use super::acp::zandor;
        let paths = zandor::Paths::new(super::services::app_data_dir());
        // Pemicu skill creator dari pesan pengguna (koreksi, /reflect): petunjuknya ikut giliran ini saja.
        let hint = zandor::skill_trigger(text).filter(|_| zandor::Memory::new(&paths, dir, id).skill_creator_on());
        if let Some(t) = hint {
            zandor::add_candidate(&paths, dir, id, t, Some(text), None);
        }
        let hint = hint.or_else(|| super::v2::take_hint(id));
        // Engine OpenCode punya tool `question` sendiri (tampil sebagai kartu yang sama): tanpa petunjuk zandor_question.
        let block = zandor::context_block_for(&paths, dir, id, true, hint, 0, false);
        let Some(h) = zandor::changed(&block, super::v2::ctx_hash(id)) else { return };
        let put = self.send_at("PUT", &format!("/api/experimental/session/{eid}/instructions/entries/zandor"), Some(dir), Some(json!({ "value": block })));
        if put.is_err() {
            return;
        }
        super::v2::set_ctx_hash(id, h);
        // Panel Trajectory membaca rekaman "system prompt" per sesi.
        let safe = !id.is_empty() && id.len() <= 128 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if safe {
            use std::io::Write;
            let d = paths.data.join(super::system_prompts::DIR_NAME);
            let line = json!({ "t": zandor::now_ms(), "system": [block] });
            if std::fs::create_dir_all(&d).is_ok()
                && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join(format!("{id}.jsonl")))
            {
                let _ = writeln!(f, "{line}");
            }
        }
    }

    /// Lampiran → (`files` prompt v2, catatan teks untuk berkas yang tidak bisa dibaca model).
    fn prompt_files(dir: &str, files: &[FileAttachment]) -> (Vec<Value>, Vec<String>) {
        let files = super::attachments::copy_into_dir(dir, files, |_| true);
        let mut out = Vec::new();
        let mut notes = Vec::new();
        for p in attachment_parts(&files) {
            match p["type"].as_str() {
                Some("file") => {
                    let mut f = json!({ "uri": p["url"] });
                    if let Some(n) = p["filename"].as_str() {
                        f["name"] = json!(n);
                    }
                    out.push(f);
                }
                Some("text") => notes.extend(p["text"].as_str().map(String::from)),
                _ => {}
            }
        }
        (out, notes)
    }

    /// Seperti `send_prompt`, plus teks sintetis tambahan (tidak tampil sebagai teks pengguna; mis. catatan lanjutan).
    #[allow(clippy::too_many_arguments)]
    pub fn send_prompt_with(
        &self,
        dir: &str,
        id: &str,
        text: &str,
        model: Option<&ModelRef>,
        variant: Option<&str>,
        files: &[FileAttachment],
        synthetic: &[String],
    ) -> Result<()> {
        let acp = super::acp::host();
        if let Some(m) = model.filter(|m| super::acp::is_acp_provider(&m.provider_id)) {
            // Agent CLI berjalan di komputer ini; folder project remote ada di mesin lain.
            if self.is_remote_dir(dir) {
                return Err(EngineError("Agent CLI (Claude Code, Codex, Antigravity) berjalan di komputer ini dan tidak bisa bekerja di project remote. Pilih model lain untuk project ini.".into()));
            }
            // Agent ACP: riwayat sesi (engine + ACP) dioper bila agent belum melihatnya.
            let history = self.list_messages(dir, id).unwrap_or_default();
            // OpenCode tidak melihat giliran ACP, jadi tidak membuat judul dari pesan pertama. Beri judul sementara
            // dari pesan itu (hanya bila judul masih bawaan).
            if !history.iter().any(|m| m.info.role == super::types::Role::User) {
                if let Some(title) = super::acp::convert::provisional_title(text) {
                    let (api, dir, id) = (self.clone(), dir.to_string(), id.to_string());
                    std::thread::spawn(move || {
                        let current = api.get_session(&dir, &id).ok().map(|s| s.title);
                        if current.as_deref().is_some_and(|t| t.is_empty() || is_default_session_title(t)) {
                            let _ = api.rename_session(&dir, &id, &title);
                        }
                    });
                }
            }
            return acp.prompt(dir, id, text, &m.provider_id, &m.model_id, variant, files, synthetic, history).map_err(EngineError);
        }
        let (file_list, notes) = Self::prompt_files(dir, files);
        let mut extra: Vec<String> = synthetic.to_vec();
        extra.extend(notes);
        // Kembali dari agent ACP ke model engine: giliran ACP yang belum dilihat engine dioper sebagai catatan.
        if acp.handoff_pending(id) {
            use super::context_policy::{estimate_tokens, handoff_budget, model_limit};
            let native = self
                .list_messages(dir, id)
                .unwrap_or_default()
                .iter()
                .rev()
                .filter(|m| !m.info.provider_id.as_deref().is_some_and(super::acp::is_acp_provider))
                .find_map(|m| m.info.tokens.as_ref().map(|t| t.input as u64))
                .unwrap_or(0);
            let window = model.and_then(|m| model_limit(&m.provider_id, &m.model_id));
            let budget = handoff_budget(window, native, estimate_tokens(text));
            if let Some(note) = acp.opencode_handoff(id, budget as usize * 4) {
                extra.push(note);
            }
        }
        let eid = self.ensure_engine_sid(dir, id)?;
        if ls::is_local(id) {
            ls::with(|x| x.touch(id));
        }
        self.set_model(dir, &eid, model, variant)?;
        self.sync_context(dir, id, &eid, text);
        for s in extra.iter().filter(|s| !s.trim().is_empty()) {
            self.post_at(&format!("/api/session/{eid}/synthetic"), Some(dir), json!({ "text": s, "resume": false }))?;
        }
        let mut body = json!({ "text": text });
        if !file_list.is_empty() {
            body["files"] = json!(file_list);
        }
        self.post_at(&format!("/api/session/{eid}/prompt"), Some(dir), body).map(|_| ())
    }
    pub fn session_diff(&self, dir: &str, id: &str) -> Result<Vec<SessionFileDiff>> {
        self.session_diff_for(dir, id, None)
    }
    /// Diff satu giliran (`message_id` = pesan pengguna pembuka giliran); None = seluruh sesi.
    pub fn session_diff_for(&self, dir: &str, id: &str, message_id: Option<&str>) -> Result<Vec<SessionFileDiff>> {
        let message_id = message_id.map(super::v2::engine_id);
        let acp = super::acp::host();
        // Giliran agent ACP: engine tidak mengenal pesannya; diff disusun dari tool edit/write di transkrip ACP.
        if let Some(m) = message_id.filter(|m| acp.owns_message(id, m)) {
            return Ok(acp.file_changes(id, dir, Some(m)));
        }
        let mut out = match Self::engine_sid(id) {
            // Engine tidur (klien offline): hanya perubahan agent ACP yang tercatat lokal.
            Some(e) if !self.is_offline() => self.engine_diff(dir, &e, message_id)?,
            _ => Vec::new(),
        };
        if message_id.is_none() {
            // Sesi campuran/murni ACP: tambahkan berkas yang diubah agent ACP dan tidak tercatat engine.
            for d in acp.file_changes(id, dir, None) {
                let f = d.file.replace('\\', "/").to_lowercase();
                if !out.iter().any(|o| o.file.replace('\\', "/").to_lowercase() == f) {
                    out.push(d);
                }
            }
        }
        Ok(out)
    }
    fn engine_diff(&self, dir: &str, id: &str, message_id: Option<&str>) -> Result<Vec<SessionFileDiff>> {
        let users: Vec<String> = if message_id.is_some() {
            Vec::new()
        } else {
            self.engine_messages(dir, id).unwrap_or_default().iter().filter(|x| sv(x, "type") == "user").map(|x| sv(x, "id")).collect()
        };
        let Some(extra) = diff_range(&users, message_id) else { return Ok(Vec::new()) };
        Ok(arr(self.get_at(&format!("/api/session/{id}/diff"), Some(dir), &extra)?)
            .iter()
            .map(|d| SessionFileDiff {
                file: sv(d, "file"),
                patch: sv(d, "patch"),
                additions: d.get("additions").and_then(Value::as_u64).unwrap_or(0) as u32,
                deletions: d.get("deletions").and_then(Value::as_u64).unwrap_or(0) as u32,
                status: d.get("status").and_then(Value::as_str).unwrap_or("modified").into(),
            })
            .collect())
    }
    pub fn get_revert(&self, dir: &str, id: &str) -> Result<Option<String>> {
        let r = match Self::engine_sid(id) {
            Some(e) => super::v2::data(self.get_at(&format!("/api/session/{e}"), Some(dir), &[])?),
            None => Value::Null,
        };
        let engine = r.get("revert").and_then(|x| x.get("messageID")).and_then(Value::as_str).map(String::from);
        // Revert yang hanya mengenai pesan agent ACP disimpan host ACP (bisa di-unrevert).
        Ok(engine.or_else(|| super::acp::host().reverted_from(id)))
    }
    /// Id pesan engine pertama yang dibuat sejak `t` (untuk memotong bagian engine di sesi campuran).
    fn engine_message_from(&self, dir: &str, id: &str, t: f64) -> Option<String> {
        let list = self.engine_messages(dir, &Self::engine_sid(id)?).ok()?;
        super::v2::messages_v1(id, &list).into_iter().filter(|m| m.info.created >= t).min_by(|a, b| super::types::msg_cmp(&a.info.id, &b.info.id)).map(|m| m.info.id)
    }
    /// Revert v1 selalu memulihkan berkas dari snapshot; di v2 itu harus diminta (`files: true`), kalau tidak
    /// hanya batas percakapan yang dipindah dan isi berkas tetap versi sesudah giliran.
    fn stage_revert(&self, dir: &str, id: &str, message_id: &str) -> Result<()> {
        let Some(id) = Self::engine_sid(id) else { return Ok(()) };
        self.post_at(&format!("/api/session/{id}/revert/stage"), Some(dir), json!({ "messageID": message_id, "files": true })).map(|_| ())
    }
    pub fn revert(&self, dir: &str, id: &str, message_id: &str) -> Result<()> {
        let message_id = super::v2::engine_id(message_id);
        let acp = super::acp::host();
        if acp.owns_message(id, message_id) {
            // Pesan agent ACP: potong transkrip lokal (disimpan untuk unrevert) dan bagian engine sesudahnya.
            let t = acp.message_created(id, message_id).unwrap_or(0.);
            acp.revert(id, Some(message_id), None);
            if let Some(m) = self.engine_message_from(dir, id, t) {
                self.stage_revert(dir, id, &m)?;
            }
            return Ok(());
        }
        self.stage_revert(dir, id, message_id)?;
        // Giliran ACP sesudah pesan ini ikut dibuang.
        if let Some(t) = self.list_messages(dir, id).ok().and_then(|v| v.into_iter().find(|m| m.info.id == message_id)).map(|m| m.info.created) {
            acp.revert(id, None, Some(t));
        }
        Ok(())
    }
    /// Catat isi berkas sebelum rewind memulihkannya, agar unrevert sesi ACP bisa menulisnya kembali.
    pub fn stash_redo_files(&self, id: &str, files: Vec<(String, Option<String>)>) {
        super::acp::host().stash_files(id, files);
    }
    /// Hapus pesan beserta semua pesan sesudahnya. Engine v2 tidak punya hapus satu pesan; rewind Zandor menghapus
    /// dari pesan terakhir ke awal, jadi revert + commit dari pesan ini memberi hasil yang sama.
    pub fn delete_message(&self, dir: &str, id: &str, message_id: &str) -> Result<()> {
        let message_id = super::v2::engine_id(message_id);
        let acp = super::acp::host();
        if acp.owns_message(id, message_id) {
            acp.truncate(id, Some(message_id), None);
            return Ok(());
        }
        let Some(id) = Self::engine_sid(id) else { return Ok(()) };
        self.post_at(&format!("/api/session/{id}/revert/stage"), Some(dir), json!({ "messageID": message_id, "files": false }))?;
        self.post_at(&format!("/api/session/{id}/revert/commit"), Some(dir), json!({})).map(|_| ())
    }
    pub fn unrevert(&self, dir: &str, id: &str) -> Result<()> {
        let acp = super::acp::host().unrevert(id).map_err(EngineError)?;
        let Some(eid) = Self::engine_sid(id) else { return Ok(()) };
        match self.send_at("DELETE", &format!("/api/session/{eid}/revert"), Some(dir), None) {
            Ok(_) => Ok(()),
            // sesi yang hanya berisi pesan agent ACP: engine tidak punya apa-apa untuk dikembalikan
            Err(_) if acp => Ok(()),
            Err(e) => Err(e),
        }
    }
    pub fn fork(&self, dir: &str, id: &str, message_id: Option<&str>) -> Result<SessionInfo> {
        let message_id = message_id.map(super::v2::engine_id);
        let acp = super::acp::host();
        // Batas cabang: waktu pesan itu. Pesan ACP bukan milik engine, jadi engine diberi pesan engine pertama sesudahnya.
        let cutoff = message_id.and_then(|m| self.list_messages(dir, id).ok()?.into_iter().find(|x| x.info.id == m).map(|x| x.info.created));
        let engine_mid = match (message_id, cutoff) {
            (Some(m), Some(t)) if acp.owns_message(id, m) => self.engine_message_from(dir, id, t),
            (m, _) => m.map(String::from),
        };
        // "Cabangkan dari sini" pada jawaban agent: cabang memuat giliran itu utuh. v2 menyalin riwayat *sebelum*
        // `before`, dan satu giliran terdiri dari beberapa pesan agent (satu per langkah), jadi batasnya adalah pesan
        // pengguna berikutnya; tanpa pesan pengguna sesudahnya = salin semua.
        let engine_mid = match engine_mid {
            Some(m) => {
                let list = Self::engine_sid(id).and_then(|e| self.engine_messages(dir, &e).ok()).unwrap_or_default();
                if list.iter().any(|x| sv(x, "id") == m && sv(x, "type") == "assistant") {
                    fork_boundary(&list, &m)
                } else {
                    Some(m)
                }
            }
            None => None,
        };
        let body = engine_mid.map(|m| json!({ "before": m })).unwrap_or(json!({}));
        if ls::is_local(id) {
            // Sesi lokal: cabangnya juga sesi lokal; bagian engine (bila ada pendamping) dicabangkan sebagai pendampingnya.
            let src = ls::with(|x| x.get(id)).ok_or_else(|| EngineError(format!("sesi {id} tidak ditemukan")))?;
            let backing = match &src.backing {
                Some(e) => Some(super::v2::session_info(&super::v2::data(self.post_at(&format!("/api/session/{e}/fork"), Some(dir), body)?)).id),
                None => None,
            };
            let s = ls::with(|x| {
                let s = x.create(dir, Some(&src.title), src.parent_id.as_deref());
                if let Some(b) = &backing {
                    x.set_backing(&s.id, b);
                }
                s
            });
            acp.copy_for_fork(id, &s.id, dir, cutoff);
            return Ok(with_local_activity(s));
        }
        let s = super::v2::session_info(&super::v2::data(self.post_at(&format!("/api/session/{id}/fork"), Some(dir), body)?));
        acp.copy_for_fork(id, &s.id, dir, cutoff);
        Ok(s)
    }
    pub fn find_files(&self, dir: &str, query: &str, limit: u32) -> Result<Vec<String>> {
        let r = self.get("/api/fs/find", Some(dir), &[("query", query.into()), ("type", "file".into()), ("limit", limit.to_string())])?;
        Ok(arr(r).into_iter().filter_map(|v| v.get("path").and_then(Value::as_str).map(|p| p.replace('\\', "/"))).collect())
    }
    pub fn list_commands(&self, dir: &str) -> Result<Vec<EngineCommand>> {
        Ok(arr(self.get("/api/command", Some(dir), &[])?)
            .iter()
            .map(|c| EngineCommand {
                name: sv(c, "name"),
                description: c.get("description").and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from),
                source: c.get("source").and_then(Value::as_str).map(String::from),
                hints: c.get("hints").and_then(Value::as_array).map(|a| a.iter().filter_map(|h| h.as_str().map(String::from)).collect()).unwrap_or_default(),
            })
            .collect())
    }
    #[allow(clippy::too_many_arguments)]
    pub fn run_command(
        &self,
        dir: &str,
        id: &str,
        command: &str,
        arguments: &str,
        model: Option<&ModelRef>,
        variant: Option<&str>,
        files: &[FileAttachment],
    ) -> Result<()> {
        if model.is_some_and(|m| super::acp::is_acp_provider(&m.provider_id)) {
            // Agent ACP menangani perintah garis miring sendiri (Claude Code, Codex, Antigravity).
            let text = if arguments.trim().is_empty() { format!("/{command}") } else { format!("/{command} {arguments}") };
            return self.send_prompt(dir, id, &text, model, variant, files);
        }
        let (file_list, notes) = Self::prompt_files(dir, files);
        let mut args: Vec<String> = vec![arguments.to_string()];
        args.extend(notes);
        let args: Vec<String> = args.into_iter().filter(|s| !s.is_empty()).collect();
        let eid = self.ensure_engine_sid(dir, id)?;
        self.set_model(dir, &eid, model, variant)?;
        self.sync_context(dir, id, &eid, arguments);
        let mut body = json!({ "name": command, "text": args.join("\n\n") });
        if !file_list.is_empty() {
            body["files"] = json!(file_list);
        }
        self.post_at(&format!("/api/session/{eid}/command"), Some(dir), body).map(|_| ())
    }
    /// Satu panggilan model sinkron tanpa sesi (mis. membuat judul).
    pub fn complete_once(&self, dir: &str, prompt: &str, model: Option<&ModelRef>) -> Result<String> {
        if let Some(m) = model.filter(|m| super::acp::is_acp_provider(&m.provider_id)) {
            return super::acp::host().complete_once(&m.provider_id, &m.model_id, prompt).map_err(EngineError);
        }
        let mut body = json!({ "prompt": prompt });
        if let Some(m) = model {
            body["model"] = model_ref(m, None);
        }
        match self.post_at("/api/experimental/generate/text", Some(dir), body) {
            Ok(v) => Ok(sv(&super::v2::data(v), "text")),
            // `generate/text` hanya mengenal model katalog; model dari konfigurasi (provider kustom) lewat sesi sementara.
            Err(_) => self.complete_in_session(dir, prompt, model),
        }
    }
    /// Sesi sementara (judul `HELPER_SESSION_TITLE`) → `POST /session/:id/generate` → teks; sesi selalu dihapus.
    /// `generate` tidak menjalankan agent/tool dan tidak menulis riwayat — dulu prompt biasa di sesi ini membuat model
    /// menjalankan tool (perintah shell) dan sesi yang terputus tertinggal di sidebar.
    fn complete_in_session(&self, dir: &str, prompt: &str, model: Option<&ModelRef>) -> Result<String> {
        let s = self.create_session(dir, Some(HELPER_SESSION_TITLE))?;
        let run = || -> Result<String> {
            self.set_model(dir, &s.id, model, None)?;
            let r = self.post_at(&format!("/api/session/{}/generate", s.id), Some(dir), json!({ "prompt": prompt }))?;
            Ok(sv(&super::v2::data(r), "text"))
        };
        let out = run();
        let _ = self.delete_session(dir, &s.id);
        out
    }
    /// Ringkas sebelum riwayat dioper ke engine/agent lain: ringkasannya harus terlihat di transkrip Zandor, jadi agent
    /// ACP diringkas Zandor walau punya `/compact` (ringkasan bawaan agent hanya ada di dalam agent itu).
    pub fn summarize_for_handoff(&self, dir: &str, id: &str, model: &ModelRef) -> Result<()> {
        if super::acp::is_acp_provider(&model.provider_id) {
            let history = self.list_messages(dir, id).unwrap_or_default();
            return super::acp::host().compact(dir, id, &model.provider_id, &model.model_id, history).map_err(EngineError);
        }
        self.summarize(dir, id, model)
    }
    pub fn summarize(&self, dir: &str, id: &str, model: &ModelRef) -> Result<()> {
        if super::acp::is_acp_provider(&model.provider_id) {
            let acp = super::acp::host();
            // Agent yang mengiklankan /compact (Claude Code, Codex) meringkas konteksnya sendiri; agent lain diringkas
            // Zandor lalu dilanjutkan di sesi agent baru (ADR-085).
            if acp.supports_compact(&model.provider_id) {
                return self.send_prompt(dir, id, "/compact", Some(model), None, &[]);
            }
            let history = self.list_messages(dir, id).unwrap_or_default();
            return acp.compact(dir, id, &model.provider_id, &model.model_id, history).map_err(EngineError);
        }
        let eid = self.ensure_engine_sid(dir, id)?;
        self.set_model(dir, &eid, Some(model), None)?;
        self.post_at(&format!("/api/session/{eid}/compact"), Some(dir), json!({})).map(|_| ())
    }
    pub fn abort(&self, dir: &str, id: &str) -> Result<()> {
        if super::acp::host().cancel(id) {
            return Ok(());
        }
        let Some(eid) = Self::engine_sid(id) else { return Ok(()) };
        self.post_at(&format!("/api/session/{eid}/interrupt"), Some(dir), json!({})).map(|_| ())
    }
    /// Lepas lokasi dari memori engine (padanan `instance/dispose` v1).
    pub fn dispose_instance(&self, dir: &str) -> Result<()> {
        self.call("DELETE", &self.url("/api/debug/location", Some(dir), &[]), None).map(|_| ())
    }
    pub fn reply_permission(&self, dir: &str, req: &str, reply: PermissionReply) -> Result<()> {
        if super::acp::host::AcpHost::owns_permission(req) {
            return super::acp::host().reply_permission(req, reply).map_err(EngineError);
        }
        let sid = match super::v2::permission_session(req) {
            Some(s) => s,
            None => {
                let _ = self.list_permissions(dir);
                super::v2::permission_session(req).ok_or_else(|| EngineError(format!("izin {req} tidak ditemukan")))?
            }
        };
        let sid = Self::engine_sid(&sid).unwrap_or(sid);
        self.post_at(&format!("/api/session/{sid}/permission/{req}/reply"), Some(dir), json!({ "decision": reply.as_str() })).map(|_| ())
    }
    fn integrations(&self) -> Result<Vec<Value>> {
        Ok(arr(self.get("/api/integration", None, &[])?))
    }
    pub fn list_catalog(&self) -> Result<Vec<CatalogProvider>> {
        let models = self.raw_models().unwrap_or_default();
        Ok(self
            .integrations()?
            .iter()
            .map(|p| {
                let id = sv(p, "id");
                let env = p
                    .get("methods")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter(|m| sv(m, "type") == "env")
                    .flat_map(|m| m.get("names").and_then(Value::as_array).cloned().unwrap_or_default())
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect();
                CatalogProvider {
                    connected: p.get("connections").and_then(Value::as_array).is_some_and(|c| !c.is_empty()),
                    name: Some(sv(p, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| id.clone()),
                    env,
                    model_count: models.iter().filter(|m| sv(m, "providerID") == id).count(),
                    id,
                }
            })
            .collect())
    }
    /// Metode login per integrasi dalam bentuk v1 (`{id: [{type, label, prompts}]}`; indeks = posisi metode).
    pub fn list_auth_methods(&self) -> Result<Value> {
        let mut out = serde_json::Map::new();
        for p in self.integrations()? {
            let id = sv(&p, "id");
            let allowed = super::channel::oauth_allowed(&id);
            let list: Vec<Value> = p
                .get("methods")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|m| {
                    let ty = sv(m, "type");
                    let prompts: Vec<Value> = m
                        .get("form")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter(|f| sv(f, "type") != "external")
                        .map(|f| {
                            let opts: Vec<Value> = f.get("options").and_then(Value::as_array).into_iter().flatten().map(|o| json!({ "label": sv(o, "label"), "value": sv(o, "value"), "hint": sv(o, "description") })).collect();
                            json!({ "type": if opts.is_empty() { "text" } else { "select" }, "key": sv(f, "key"), "message": sv(f, "title"), "placeholder": sv(f, "placeholder"), "options": opts })
                        })
                        .collect();
                    json!({ "type": if ty == "oauth" && !allowed { "blocked".to_string() } else { ty }, "label": sv(m, "label"), "id": sv(m, "id"), "prompts": prompts })
                })
                .collect();
            out.insert(id, Value::Array(list));
        }
        Ok(Value::Object(out))
    }
    pub fn oauth_authorize(&self, provider: &str, method: u32, inputs: Option<Value>) -> Result<(String, String, String)> {
        if !super::channel::oauth_allowed(provider) {
            return Err(EngineError("Login langganan vendor ini tidak tersedia di Zandor. Pakai kunci API atau agent CLI resminya.".into()));
        }
        let p = super::v2::data(self.get(&format!("/api/integration/{}", q(provider)), None, &[])?);
        let m = p.get("methods").and_then(Value::as_array).and_then(|a| a.get(method as usize)).cloned().ok_or_else(|| EngineError("metode login tidak ditemukan".into()))?;
        let mut body = json!({ "methodID": sv(&m, "id") });
        if let Some(i) = inputs {
            body["answer"] = i;
        }
        let d = super::v2::data(self.post(&format!("/api/integration/{}/connect/oauth", q(provider)), None, body)?);
        if let Ok(mut a) = OAUTH_ATTEMPTS.lock() {
            a.insert(provider.to_string(), sv(&d, "attemptID"));
        }
        let mode = if sv(&d, "mode") == "code" { "code" } else { "auto" };
        Ok((sv(&d, "url"), mode.into(), sv(&d, "instructions")))
    }
    pub fn oauth_callback(&self, provider: &str, _method: u32, code: Option<&str>) -> Result<()> {
        let attempt = OAUTH_ATTEMPTS.lock().ok().and_then(|a| a.get(provider).cloned()).filter(|s| !s.is_empty()).ok_or_else(|| EngineError("belum ada login yang berjalan".into()))?;
        let base = format!("/api/integration/{}/connect/oauth/{}", q(provider), q(&attempt));
        if let Some(c) = code {
            self.post(&format!("{base}/complete"), None, json!({ "code": c }))?;
            return Ok(());
        }
        // Mode otomatis: engine menerima callback sendiri; tunggu statusnya (pemanggil membatasi 5 menit).
        for _ in 0..330 {
            let st = super::v2::data(self.get(&base, None, &[])?);
            match st.get("status").and_then(Value::as_str) {
                Some("complete") => return Ok(()),
                Some("pending") | None => std::thread::sleep(Duration::from_secs(1)),
                Some(other) => return Err(EngineError(st.get("message").and_then(Value::as_str).map(String::from).unwrap_or_else(|| format!("login {other}")))),
            }
        }
        Err(EngineError("waktu habis menunggu login".into()))
    }

    /// Berlangganan event engine untuk satu direktori dengan reconnect otomatis (500ms → maks 5s). Engine v2 memakai
    /// satu aliran global; event disaring per lokasi dan diterjemahkan ke bentuk v1 (`core::v2::EventConv`).
    /// `on_state(true)` setiap (re)koneksi berhasil: pemanggil wajib sinkron ulang. Kembalikan flag berhenti.
    pub fn subscribe(
        &self,
        dir: &str,
        on_event: impl Fn(EngineEvent) + Send + Sync + 'static,
        on_state: impl Fn(bool) + Send + 'static,
    ) -> Arc<AtomicBool> {
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        // Event agent ACP untuk direktori ini lewat jalur yang sama.
        let on_event: Arc<dyn Fn(EngineEvent) + Send + Sync> = Arc::new(on_event);
        super::acp::host().subscribe(dir, stop.clone(), on_event.clone());
        if self.is_offline() {
            // Tanpa engine hanya event agent ACP; langganan dipasang ulang dengan klien nyata saat engine menyala.
            return stop;
        }
        let url = self.url_with("/api/event", Some(dir), false, &[]);
        let auth = self.target(Some(dir)).1;
        let dir = dir.to_string();
        std::thread::Builder::new()
            .name("zandor-sse".into())
            .spawn(move || {
                let agent = tls_agent(None, true);
                let mut delay = 500u64;
                let mut conv = super::v2::EventConv::new(&dir);
                while !stop2.load(Ordering::Relaxed) {
                    if let Ok(resp) = agent.get(&url).header("Authorization", &auth).header("Accept", "text/event-stream").call() {
                        delay = 500;
                        on_state(true);
                        let reader = BufReader::new(resp.into_body().into_reader());
                        let mut data = String::new();
                        for line in reader.lines() {
                            if stop2.load(Ordering::Relaxed) {
                                return;
                            }
                            let Ok(line) = line else { break };
                            if line.is_empty() {
                                if !data.is_empty() {
                                    if let Ok(mut v) = serde_json::from_str::<Value>(&data) {
                                        // Event sesi pendamping dilaporkan atas nama sesi lokalnya.
                                        let backing = ls::with(|x| x.backing_map());
                                        if !backing.is_empty() {
                                            remap_ids(&mut v, &backing);
                                        }
                                        for raw in conv.push(&v) {
                                            if let Some(ev) = to_engine_event(&raw) {
                                                on_event(ev);
                                            }
                                        }
                                    }
                                    data.clear();
                                }
                            } else if let Some(d) = line.strip_prefix("data:") {
                                if !data.is_empty() {
                                    data.push('\n');
                                }
                                data.push_str(d.trim_start());
                            }
                        }
                    }
                    if stop2.load(Ordering::Relaxed) {
                        return;
                    }
                    on_state(false);
                    std::thread::sleep(Duration::from_millis(delay));
                    delay = (delay * 2).min(5000);
                }
            })
            .expect("thread SSE");
        stop
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn id_pendamping_diganti_id_lokal() {
        let map: std::collections::HashMap<String, String> = [("ses_eng".to_string(), "zses_lokal".to_string())].into();
        let mut v = json!({ "type": "session.updated", "properties": { "sessionID": "ses_eng", "info": { "id": "ses_eng", "title": "ses_eng!" } }, "list": ["ses_eng", "ses_lain"] });
        remap_ids(&mut v, &map);
        assert_eq!(v["properties"]["sessionID"], "zses_lokal");
        assert_eq!(v["properties"]["info"]["id"], "zses_lokal");
        assert_eq!(v["properties"]["info"]["title"], "ses_eng!", "hanya nilai utuh yang diganti");
        assert_eq!(v["list"], json!(["zses_lokal", "ses_lain"]));
    }
    #[test]
    fn klien_offline_gagal_cepat_tanpa_jaringan() {
        let api = EngineApi::offline();
        assert!(api.is_offline());
        assert_eq!(api.health().unwrap_err().0, ENGINE_OFF);
        assert!(api.list_permissions("C:\\x").is_ok(), "izin tanpa engine = hanya izin agent ACP");
        assert!(api.session_diff("C:\\x", "ses_engine").is_ok_and(|d| d.is_empty()), "diff tanpa engine = hanya perubahan agent ACP");
        assert!(!EngineApi::new(ConnectionInfo { url: "http://127.0.0.1:1".into(), username: "u".into(), password: "p".into() }).is_offline());
    }
    #[test]
    fn judul_bawaan() {
        assert!(is_default_session_title("New session - 2026-11-18T01:02:03.000Z"));
        assert!(!is_default_session_title("Rapat"));
    }
    #[test]
    fn auth() {
        let i = ConnectionInfo { url: "x".into(), username: "opencode".into(), password: "pw".into() };
        assert_eq!(basic_auth_header(&i), "Basic b3BlbmNvZGU6cHc=");
    }
    #[test]
    fn rentang_diff_v2() {
        let u: Vec<String> = ["msg_a", "msg_c", "msg_e"].iter().map(|s| s.to_string()).collect();
        assert_eq!(diff_range(&u, None).unwrap(), vec![("from", "msg_a".into()), ("to", "msg_e".into())], "seluruh sesi");
        assert_eq!(diff_range(&u, Some("msg_c")).unwrap(), vec![("from", "msg_c".to_string())], "satu giliran saja");
        assert_eq!(diff_range(&u, Some("msg_e")).unwrap(), vec![("from", "msg_e".to_string())]);
        assert_eq!(diff_range(&u[..1], None).unwrap(), vec![("from", "msg_a".to_string())]);
        assert!(diff_range(&[], None).is_none(), "sesi tanpa pesan: tidak ada diff");
    }
    #[test]
    fn urutan_id_fork_v2_dan_batas_fork() {
        use crate::core::types::msg_cmp;
        let mut ids = vec!["msg_9AB_100", "msg_9AB_21", "msg_9AB_5", "msg_9AB_6"];
        ids.sort_by(|a, b| msg_cmp(a, b));
        assert_eq!(ids, vec!["msg_9AB_5", "msg_9AB_6", "msg_9AB_21", "msg_9AB_100"]);
        assert!(msg_cmp("msg_241b9cd7b001NZ8", "msg_241b9cd7b002AA").is_lt(), "id biasa tetap urut teks");
        let list = vec![
            json!({"id":"msg_a","type":"user"}),
            json!({"id":"msg_b","type":"assistant"}),
            json!({"id":"msg_c","type":"assistant"}),
            json!({"id":"msg_d","type":"user"}),
            json!({"id":"msg_e","type":"assistant"}),
        ];
        assert_eq!(fork_boundary(&list, "msg_b").as_deref(), Some("msg_d"), "giliran utuh");
        assert_eq!(fork_boundary(&list, "msg_e"), None, "giliran terakhir: salin semua");
    }
    #[test]
    fn url_lokasi_v2() {
        let api = EngineApi::new(ConnectionInfo { url: "http://127.0.0.1:1/".into(), username: "opencode".into(), password: "pw".into() });
        assert_eq!(api.url("/api/command", Some(r"C:\a b"), &[]), "http://127.0.0.1:1/api/command?location%5Bdirectory%5D=C%3A%5Ca%20b");
        assert_eq!(api.url_with("/api/session", Some("C:\\a"), false, &[("limit", "5".into())]), "http://127.0.0.1:1/api/session?limit=5");
    }
    #[test]
    fn env_pty_mengosongkan_rahasia() {
        set_scrub_env(vec!["ZANDOR_KEY_OPENAI".into()]);
        let e = pty_env();
        assert_eq!(e["OPENCODE_SERVER_PASSWORD"], "");
        assert_eq!(e["ZANDOR_KEY_OPENAI"], "");
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PtyInfo {
    pub id: String,
    pub title: String,
    pub command: String,
    pub cwd: String,
    pub running: bool,
}

fn to_pty(v: &Value) -> Option<PtyInfo> {
    let id = v["id"].as_str()?.to_string();
    Some(PtyInfo {
        id,
        title: v["title"].as_str().unwrap_or("terminal").to_string(),
        command: sv(v, "command"),
        cwd: sv(v, "cwd"),
        running: v["status"].as_str() != Some("exited"),
    })
}
