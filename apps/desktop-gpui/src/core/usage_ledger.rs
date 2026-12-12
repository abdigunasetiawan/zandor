//! Buku besar (ledger) pemakaian token & biaya Zandor (`<app_data>/usage/`).
//!
//! - Satu `UsageRecord` per pesan asisten yang SELESAI (`completed` terisi) dan memiliki token.
//! - Hanya mencatat sesi Zandor (engine OpenCode + agent ACP); tidak membaca log CLI luar.
//! - Penyimpanan append-only per bulan UTC: `<app_data>/usage/ledger-YYYY-MM.jsonl`.
//!   Saat dimuat, entri dideduplikasi berdasarkan `message_id` (catatan terakhir menang).
//! - `UsageStore` (entitas global GPUI) mengamati `ChatStore` untuk merekam pesan yang baru selesai secara
//!   langsung, dan menyediakan `backfill(cx)` satu kali di latar untuk memindai seluruh riwayat sesi
//!   (OpenCode + ACP + worktree anak orkestrator).
#![allow(dead_code)]

use super::chat_store::ChatStore;
use super::engine::EngineApi;
use super::orchestrator::OrchestratorStore;
use super::pricing::PriceBook;
use super::projects::{path_key, session_title, ProjectStore};
use super::quota::now_ms;
use super::services::EngineStatus;
use super::types::{ChatMessage, Role};
use super::usage_report::{build_activity, build_report, local_tz_offset_min, ActivityReport, UsageFilter, UsageReport};
use chrono::{DateTime, Datelike};
use gpui::{App, AppContext, Context, Entity, Global};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Satu catatan pemakaian untuk satu pesan asisten yang selesai dan memiliki token.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageRecord {
    /// ID unik pesan asisten (kunci dedupe di ledger).
    pub message_id: String,
    /// ID sesi tempat pesan berlangsung (bisa sesi anak orkestrator).
    pub session_id: String,
    /// ID sesi utama: ID induk bila `session_id` adalah sesi anak orkestrator/sub-agent, selain itu sama dengan `session_id`.
    pub root_session_id: String,
    /// ID project bila sesi berada di project terdaftar; `None` untuk sesi Chat tanpa project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Nama tampilan project saat direkam.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_name: Option<String>,
    /// Judul sesi (diprioritaskan judul sesi utama).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_title: Option<String>,
    /// Sumber eksekusi: `"opencode"` untuk engine OpenCode, atau id agent ACP (`"claude"`, `"codex"`, `"antigravity"`, …).
    pub source: String,
    /// ID provider (mis. `"anthropic"`, `"openai"`, `"deepseek"`, `"acp-claude"`, `"acp-codex"`, `"acp-antigravity"`).
    pub provider_id: String,
    /// ID model.
    pub model_id: String,
    /// Waktu pesan dibuat (epoch ms).
    pub created_ms: i64,
    /// Waktu pesan selesai (epoch ms); dipakai sebagai waktu pengelompokan laporan & partisi file ledger bulanan.
    pub completed_ms: i64,
    /// Token masukan non-cache.
    ///
    /// Semantik per sumber:
    /// - **OpenCode**: `tokens.input` dari engine sudah `nonCachedInputTokens` (tidak mencakup `cache.read`/`cache.write`),
    ///   sehingga `input_uncached = tokens.input.max(0.0)`.
    /// - **ACP**: `tokens.input` mencakup `inputTokens + cachedReadTokens + cachedWriteTokens` (dipertahankan sebagai ukuran
    ///   konteks untuk `context_policy`/composer), sehingga `input_uncached = (tokens.input - cache_read - cache_write).max(0.0)`.
    pub input_uncached: f64,
    /// Token pembacaan cache (`cache.read` / `cachedReadTokens`).
    pub cache_read: f64,
    /// Token penulisan cache (`cache.write` / `cachedWriteTokens`).
    pub cache_write: f64,
    /// Token keluaran terlihat (`output`).
    pub output: f64,
    /// Token penalaran (`reasoning` / `thoughtTokens`).
    pub reasoning: f64,
    /// Biaya nyata (USD) yang dilaporkan engine bila `> 0.0`; `None` bila 0 atau tidak tersedia (mis. agent ACP langganan).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_reported: Option<f64>,
    /// Apakah rincian prompt cache (`cache_read`/`cache_write`) dilaporkan oleh sumber saat catatan direkam.
    /// - `Some(true)`: rincian cache diketahui (OpenCode selalu; ACP bila payload usage memuat field cache, walau nilainya 0).
    /// - `Some(false)`: sumber tidak melaporkan rincian cache (mis. transkrip ACP lama atau agent ACP tanpa field cache).
    /// - `None`: catatan ledger lama sebelum kolom ini ada (lihat [`cache_known`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_known: Option<bool>,
}

impl UsageRecord {
    /// Total seluruh token diproses untuk catatan ini.
    pub fn total_tokens(&self) -> f64 {
        self.input_uncached.max(0.0)
            + self.cache_read.max(0.0)
            + self.cache_write.max(0.0)
            + self.output.max(0.0)
            + self.reasoning.max(0.0)
    }
}

/// Menentukan apakah rincian prompt cache (`cache_read`/`cache_write`) pada `rec` diketahui.
///
/// - Bila `rec.cache_known` terisi (`Some(v)`), nilai eksplisit tersebut dikembalikan.
/// - Untuk catatan ledger lama (`None`): sumber `"opencode"` dianggap diketahui (`true`), sedangkan
///   catatan ACP dianggap diketahui hanya bila `cache_read > 0` atau `cache_write > 0` (bila keduanya `0`,
///   rincian cache dianggap tidak diketahui karena transkrip ACP lama tidak menyimpan kolom cache).
pub fn cache_known(rec: &UsageRecord) -> bool {
    if let Some(known) = rec.cache_known {
        return known;
    }
    if rec.source.eq_ignore_ascii_case("opencode") {
        return true;
    }
    rec.cache_read > 0.0 || rec.cache_write > 0.0
}

/// Status pemindaian riwayat (`UsageStore::backfill`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BackfillState {
    /// Sedang berjalan di latar (selalu `false` saat baru dimuat dari disk).
    #[serde(skip)]
    pub running: bool,
    /// Jumlah sesi yang sudah dipindai pada jalannya backfill.
    pub done_sessions: usize,
    /// Total sesi yang ditemukan untuk dipindai.
    pub total_sessions: usize,
    /// Waktu terakhir backfill selesai penuh (epoch ms). `Some(_)` mencegah pengulangan otomatis tiap start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_run_ms: Option<i64>,
    /// Galat terakhir bila backfill gagal atau sebagian sesi gagal dibaca.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Tentukan ID sumber (`"opencode"` atau ID agent ACP) dari `provider_id`.
pub fn source_id_for_provider(provider_id: &str) -> String {
    if let Some(def) = super::acp::agents::by_provider(provider_id) {
        return def.id.to_string();
    }
    if let Some(rest) = provider_id.strip_prefix("acp-")
        && !rest.is_empty()
    {
        return rest.to_ascii_lowercase();
    }
    "opencode".to_string()
}

/// Nama tampilan sumber yang ramah pengguna: `"OpenCode"` untuk engine; nama agent resmi dari
/// `core::acp::agents::AGENTS` (`"Claude Code"`, `"Codex"`, `"Gemini (Antigravity)"`) untuk ACP.
pub fn source_display_label(source: &str) -> String {
    if source.eq_ignore_ascii_case("opencode") {
        return "OpenCode".to_string();
    }
    if let Some(def) = super::acp::agents::by_id(source) {
        return def.name.to_string();
    }
    if let Some(def) = super::acp::agents::by_provider(source) {
        return def.name.to_string();
    }
    let mut chars = source.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => "OpenCode".to_string(),
    }
}

/// Metadata sesi yang disematkan saat mengubah `ChatMessage` menjadi `UsageRecord`.
#[derive(Clone, Debug, Default)]
pub struct RecordContext {
    pub root_session_id: String,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub session_title: Option<String>,
}

/// Konversi satu `ChatMessage` menjadi `UsageRecord` bila pesan tersebut adalah pesan asisten yang sudah
/// selesai (`completed` terisi) dan memiliki token > 0. Mengembalikan `None` bila belum selesai, pesan user,
/// atau tidak memiliki data token.
pub fn record_from_message(msg: &ChatMessage, ctx: &RecordContext) -> Option<UsageRecord> {
    let info = &msg.info;
    if info.role != Role::Assistant {
        return None;
    }
    let completed = info.completed.filter(|c| c.is_finite() && *c > 0.0)?;
    let tk = info.tokens.as_ref()?;

    let provider_id = info.provider_id.clone().unwrap_or_default();
    let model_id = info.model_id.clone().unwrap_or_default();
    let is_acp = super::acp::is_acp_provider(&provider_id) || provider_id.starts_with("acp-");

    let safe = |v: f64| if v.is_finite() && v > 0.0 { v } else { 0.0 };
    let cache_read = safe(tk.cache_read);
    let cache_write = safe(tk.cache_write);
    // OpenCode sudah mengirim nonCachedInputTokens di `tk.input`.
    // ACP menggabungkan inputTokens + cachedReadTokens + cachedWriteTokens di `tk.input` (untuk ukuran konteks).
    let input_uncached = if is_acp {
        (safe(tk.input) - cache_read - cache_write).max(0.0)
    } else {
        safe(tk.input)
    };
    let output = safe(tk.output);
    let reasoning = safe(tk.reasoning);

    let total = input_uncached + cache_read + cache_write + output + reasoning;
    if total <= 0.0 {
        return None;
    }

    let completed_ms = completed.round() as i64;
    let created_ms = if info.created.is_finite() && info.created > 0.0 {
        info.created.round() as i64
    } else {
        completed_ms
    };
    let root_session_id = if ctx.root_session_id.is_empty() {
        info.session_id.clone()
    } else {
        ctx.root_session_id.clone()
    };
    let cost_reported = info.cost.filter(|c| c.is_finite() && *c > 0.0);
    // OpenCode selalu melaporkan rincian cache; ACP diketahui bila usage memuat field cache (walau nilainya 0)
    // atau memang sudah membawa angka cache positif.
    let is_cache_known = !is_acp || tk.cache_reported || cache_read > 0.0 || cache_write > 0.0;

    Some(UsageRecord {
        message_id: info.id.clone(),
        session_id: info.session_id.clone(),
        root_session_id,
        project_id: ctx.project_id.clone(),
        project_name: ctx.project_name.clone(),
        session_title: ctx.session_title.clone(),
        source: source_id_for_provider(&provider_id),
        provider_id,
        model_id,
        created_ms,
        completed_ms,
        input_uncached,
        cache_read,
        cache_write,
        output,
        reasoning,
        cost_reported,
        cache_known: Some(is_cache_known),
    })
}

/// Nama berkas ledger bulanan UTC (`ledger-YYYY-MM.jsonl`) untuk timestamp `completed_ms`.
pub fn ledger_filename_for_ms(completed_ms: i64) -> String {
    let dt = DateTime::from_timestamp_millis(completed_ms).unwrap_or_else(|| DateTime::from_timestamp(0, 0).expect("epoch"));
    format!("ledger-{:04}-{:02}.jsonl", dt.year(), dt.month())
}

/// Deduplikasi daftar catatan berdasarkan `message_id` (catatan terakhir menang),
/// lalu urutkan berdasarkan `(completed_ms, message_id)` menaik.
pub fn dedupe_records(records: Vec<UsageRecord>) -> Vec<UsageRecord> {
    let mut by_id: HashMap<String, UsageRecord> = HashMap::with_capacity(records.len());
    for rec in records {
        if rec.message_id.is_empty() {
            continue;
        }
        by_id.insert(rec.message_id.clone(), rec);
    }
    let mut out: Vec<UsageRecord> = by_id.into_values().collect();
    out.sort_by(|a, b| a.completed_ms.cmp(&b.completed_ms).then_with(|| a.message_id.cmp(&b.message_id)));
    out
}

/// Muat seluruh berkas `ledger-*.jsonl` dari folder `dir`, toleran terhadap baris rusak,
/// lalu dedupe berdasarkan `message_id` (catatan terakhir menang).
pub fn load_ledger_dir(dir: &Path) -> Vec<UsageRecord> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return vec![];
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("ledger-") && n.ends_with(".jsonl"))
        })
        .collect();
    files.sort();

    let mut raw = Vec::new();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(rec) = serde_json::from_str::<UsageRecord>(trimmed) {
                raw.push(rec);
            }
        }
    }
    dedupe_records(raw)
}

/// Tambahkan catatan baru secara aman (append per partisi bulan `ledger-YYYY-MM.jsonl`).
/// Setiap partisi diserialisasi utuh ke memori lalu ditulis satu `write_all` agar tidak terpotong per baris.
pub fn append_records(dir: &Path, records: &[UsageRecord]) -> Result<(), String> {
    if records.is_empty() {
        return Ok(());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("gagal membuat folder ledger {}: {e}", dir.display()))?;
    let mut by_file: BTreeMap<String, String> = BTreeMap::new();
    for rec in records {
        let fname = ledger_filename_for_ms(rec.completed_ms);
        let line = serde_json::to_string(rec).map_err(|e| format!("gagal serialisasi UsageRecord: {e}"))?;
        let buf = by_file.entry(fname).or_default();
        buf.push_str(&line);
        buf.push('\n');
    }
    for (fname, buf) in by_file {
        let path = dir.join(fname);
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| format!("gagal membuka {}: {e}", path.display()))?;
        f.write_all(buf.as_bytes()).map_err(|e| format!("gagal menulis {}: {e}", path.display()))?;
    }
    Ok(())
}

fn load_state_file(path: &Path) -> BackfillState {
    let Ok(text) = std::fs::read_to_string(path) else {
        return BackfillState::default();
    };
    let mut st: BackfillState = serde_json::from_str(&text).unwrap_or_default();
    st.running = false;
    st
}

fn save_state_file(path: &Path, state: &BackfillState) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("gagal membuat folder {}: {e}", parent.display()))?;
    }
    let body = serde_json::to_string_pretty(state).map_err(|e| format!("gagal serialisasi state.json: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, body).map_err(|e| format!("gagal menulis {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("gagal memindah {} -> {}: {e}", tmp.display(), path.display()))
}

// =============================================================================
// UsageStore (GPUI Global Entity)
// =============================================================================

struct UsageHandle(Entity<UsageStore>);
impl Global for UsageHandle {}

/// Entitas global pengelola buku besar pemakaian, cache harga, perekaman langsung, dan backfill.
pub struct UsageStore {
    root: PathBuf,
    records: Vec<UsageRecord>,
    recorded_ids: HashSet<String>,
    /// Revisi terakhir `ChatState::rev` per sesi yang sudah dipindai (menghindari pemindaian ulang saat streaming).
    last_chat_rev: HashMap<String, u64>,
    prices: PriceBook,
    backfill: BackfillState,
    loaded: bool,
    prices_fetched: bool,
    auto_backfill_started: bool,
    cancel_flag: Arc<AtomicBool>,
    disk_lock: Arc<Mutex<()>>,
}

struct BackfillScanInput {
    api: EngineApi,
    /// `(dir, project_id, project_name)` untuk project + folder Chat + worktree anak orkestrator.
    scan_dirs: Vec<(String, Option<String>, Option<String>)>,
    /// Peta `child_session_id -> parent_session_id` dari `OrchestratorStore`.
    parent_map: HashMap<String, String>,
    /// Peta `path_key(project_path) -> (project_id, project_name)` untuk sesi ACP yang hanya ada di disk.
    project_by_path: Vec<(String, String, String)>,
    /// ID pesan yang sudah ada di ledger (dilewati).
    existing_ids: HashSet<String>,
    /// ID sesi induk yang sudah diketahui judulnya dari `ProjectStore`.
    known_titles: HashMap<String, String>,
}

struct BackfillProgress {
    done_sessions: usize,
    total_sessions: usize,
}

enum BackfillMsg {
    Progress(BackfillProgress),
    Prices(PriceBook),
    Batch(Vec<UsageRecord>),
    Finished { done_sessions: usize, total_sessions: usize, error: Option<String>, cancelled: bool },
}

fn resolve_root_session(sid: &str, parent_map: &HashMap<String, String>) -> String {
    let mut cur = sid;
    for _ in 0..4 {
        match parent_map.get(cur) {
            Some(parent) if !parent.is_empty() && parent != cur => cur = parent.as_str(),
            _ => break,
        }
    }
    cur.to_string()
}

impl UsageStore {
    /// Inisialisasi global `UsageStore` dari `<app_data>/usage`.
    /// Harus dipanggil setelah `ProjectStore`, `ChatStore`, dan `OrchestratorStore` diinisialisasi.
    pub fn init(root: PathBuf, cx: &mut App) -> Entity<Self> {
        let prices = PriceBook::load(&root.join("prices.json"));
        let backfill = load_state_file(&root.join("state.json"));
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let disk_lock = Arc::new(Mutex::new(()));

        let entity = cx.new(|_| Self {
            root: root.clone(),
            records: vec![],
            recorded_ids: HashSet::new(),
            last_chat_rev: HashMap::new(),
            prices,
            backfill,
            loaded: false,
            prices_fetched: false,
            auto_backfill_started: false,
            cancel_flag,
            disk_lock,
        });
        cx.set_global(UsageHandle(entity.clone()));

        // Muat ledger JSONL di background agar tidak memblokir startup UI.
        let load_root = root.clone();
        let load_task = cx.background_spawn(async move { load_ledger_dir(&load_root) });
        let weak_load = entity.downgrade();
        cx.spawn(async move |cx| {
            let disk_records = load_task.await;
            if let Some(store) = weak_load.upgrade() {
                cx.update(|cx| {
                    store.update(cx, |s, cx| {
                        // Gabung: catatan disk + catatan live yang mungkin sudah masuk sebelum load selesai (live menang).
                        let mut combined = disk_records;
                        combined.extend(std::mem::take(&mut s.records));
                        s.records = dedupe_records(combined);
                        s.recorded_ids = s.records.iter().map(|r| r.message_id.clone()).collect();
                        s.loaded = true;
                        s.maybe_start_initial_sync(cx);
                        cx.notify();
                    });
                });
            }
        })
        .detach();

        // Amati ChatStore untuk merekam pesan asisten yang baru selesai secara langsung.
        let chat = ChatStore::global(cx);
        let weak_chat = entity.downgrade();
        cx.observe(&chat, move |_, cx| {
            if let Some(store) = weak_chat.upgrade() {
                store.update(cx, |s, cx| s.sync_from_chat(cx));
            }
        })
        .detach();

        // Amati ProjectStore untuk mendeteksi saat engine siap (memicu refresh harga & backfill awal sekali).
        let projects = ProjectStore::global(cx);
        let weak_proj = entity.downgrade();
        cx.observe(&projects, move |_, cx| {
            if let Some(store) = weak_proj.upgrade() {
                store.update(cx, |s, cx| s.maybe_start_initial_sync(cx));
            }
        })
        .detach();

        // Amati EngineStatus bila sudah terdaftar (daftar model berubah → perbarui harga).
        if let Some(engine) = EngineStatus::try_global(cx) {
            let weak_eng = entity.downgrade();
            cx.observe(&engine, move |_, cx| {
                if let Some(store) = weak_eng.upgrade() {
                    store.update(cx, |s, cx| s.maybe_start_initial_sync(cx));
                }
            })
            .detach();
        }

        entity
    }

    /// Ambil entitas global `UsageStore`.
    pub fn global(cx: &App) -> Entity<Self> {
        cx.global::<UsageHandle>().0.clone()
    }

    /// Ambil entitas global `UsageStore` bila sudah diinisialisasi.
    pub fn try_global(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<UsageHandle>().map(|h| h.0.clone())
    }

    /// Batalkan proses backfill yang sedang berjalan saat aplikasi ditutup.
    pub fn shutdown(cx: &mut App) {
        if let Some(e) = Self::try_global(cx) {
            e.update(cx, |s, _| s.cancel_backfill());
        }
    }

    /// Seluruh catatan ledger yang sudah dimuat (terdedupe, urut kronologis).
    pub fn records(&self) -> &[UsageRecord] {
        &self.records
    }

    /// Buku harga model saat ini (di memori + cache `<app_data>/usage/prices.json`).
    pub fn prices(&self) -> &PriceBook {
        &self.prices
    }

    /// Status pemindaian riwayat (`backfill`).
    pub fn backfill_state(&self) -> &BackfillState {
        &self.backfill
    }

    /// Apakah pemuatan awal berkas ledger dari disk sudah selesai.
    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    /// Hitung laporan pemakaian sesuai `filter` memakai waktu saat ini dan zona waktu lokal OS.
    pub fn report(&self, filter: &UsageFilter) -> UsageReport {
        build_report(&self.records, &self.prices, filter, now_ms(), local_tz_offset_min())
    }

    /// Hitung laporan aktivitas 365 hari memakai waktu saat ini dan zona waktu lokal OS.
    pub fn activity(&self) -> ActivityReport {
        build_activity(&self.records, now_ms(), local_tz_offset_min())
    }

    /// Batalkan backfill yang sedang berjalan (aman dipanggil meski tidak sedang berjalan).
    pub fn cancel_backfill(&mut self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }

    fn maybe_start_initial_sync(&mut self, cx: &mut Context<Self>) {
        let api_ready = ProjectStore::global(cx).read(cx).api().is_some();
        if !api_ready {
            return;
        }
        if !self.prices_fetched {
            self.prices_fetched = true;
            self.refresh_prices(cx);
        }
        if self.loaded && self.backfill.last_run_ms.is_none() && !self.backfill.running && !self.auto_backfill_started {
            self.auto_backfill_started = true;
            self.backfill(cx);
        }
    }

    /// Ambil ulang katalog harga dari engine (`/provider` + `/config/providers`) lalu simpan ke `prices.json`.
    pub fn refresh_prices(&mut self, cx: &mut Context<Self>) {
        let Some(api) = ProjectStore::global(cx).read(cx).api() else { return };
        let path = self.root.join("prices.json");
        let work = cx.background_spawn(async move {
            let book = api.list_catalog_prices().map_err(|e| e.0)?;
            if !book.is_empty() {
                let _ = book.save(&path);
            }
            Ok::<PriceBook, String>(book)
        });
        cx.spawn(async move |this, cx| {
            let Ok(book) = work.await else { return };
            if book.is_empty() {
                return;
            }
            this.update(cx, |s, cx| {
                s.prices.merge(book);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Pindai perubahan terbaru di `ChatStore` dan rekam pesan asisten yang baru selesai ke ledger.
    fn sync_from_chat(&mut self, cx: &mut Context<Self>) {
        let chat = ChatStore::global(cx);
        let projects = ProjectStore::global(cx);
        let orch = OrchestratorStore::try_global(cx);

        // Kumpulkan sesi yang rev-nya berubah sejak pengecekan terakhir.
        let changed_sessions: Vec<(String, u64, Vec<ChatMessage>, Option<String>)> = {
            let cr = chat.read(cx);
            cr.sessions
                .iter()
                .filter_map(|(sid, st)| {
                    if self.last_chat_rev.get(sid) == Some(&st.rev) {
                        return None;
                    }
                    let candidates: Vec<ChatMessage> = st
                        .messages
                        .iter()
                        .filter(|m| {
                            m.info.role == Role::Assistant
                                && m.info.completed.is_some()
                                && m.info.tokens.is_some()
                                && !self.recorded_ids.contains(&m.info.id)
                        })
                        .cloned()
                        .collect();
                    Some((sid.clone(), st.rev, candidates, cr.session_dir(sid)))
                })
                .collect()
        };

        if changed_sessions.is_empty() {
            return;
        }

        let mut new_records = Vec::new();
        for (sid, rev, msgs, dir_opt) in changed_sessions {
            self.last_chat_rev.insert(sid.clone(), rev);
            if msgs.is_empty() {
                continue;
            }
            // Resolusi sesi induk (bila anak orkestrator) & metadata project/judul.
            let orch_task = orch.as_ref().and_then(|o| o.read(cx).task_of_child(&sid));
            let root_sid = orch_task
                .as_ref()
                .map(|t| t.parent_session_id.clone())
                .unwrap_or_else(|| sid.clone());

            let (project_id, project_name, session_title) = {
                let pr = projects.read(cx);
                let root_meta = pr.session_meta(&root_sid);
                let self_meta = if root_sid != sid { pr.session_meta(&sid) } else { None };
                let (mut pid, mut pname, mut title) = root_meta
                    .or(self_meta)
                    .unwrap_or((None, None, None));
                if pid.is_none()
                    && let Some(t) = &orch_task
                {
                    pid = Some(t.project_id.clone());
                    pname = pr.projects.iter().find(|p| p.id == t.project_id).map(|p| p.name.clone());
                }
                if pid.is_none()
                    && let Some(d) = dir_opt.as_deref()
                {
                    let dk = path_key(d);
                    if let Some(p) = pr.projects.iter().find(|p| path_key(&p.path) == dk) {
                        pid = Some(p.id.clone());
                        pname = Some(p.name.clone());
                    }
                }
                if title.is_none()
                    && let Some(t) = &orch_task
                {
                    title = Some(t.title.clone());
                }
                (pid, pname, title)
            };

            let rctx = RecordContext { root_session_id: root_sid, project_id, project_name, session_title };
            for m in &msgs {
                if let Some(rec) = record_from_message(m, &rctx)
                    && self.recorded_ids.insert(rec.message_id.clone())
                {
                    new_records.push(rec);
                }
            }
        }

        if new_records.is_empty() {
            return;
        }
        self.records.extend(new_records.iter().cloned());
        self.records.sort_by(|a, b| a.completed_ms.cmp(&b.completed_ms).then_with(|| a.message_id.cmp(&b.message_id)));
        cx.notify();

        let root = self.root.clone();
        let disk_lock = self.disk_lock.clone();
        cx.background_spawn(async move {
            let _g = disk_lock.lock().unwrap_or_else(|e| e.into_inner());
            if let Err(e) = append_records(&root, &new_records) {
                eprintln!("[zandor] usage ledger append gagal: {e}");
            }
        })
        .detach();
    }

    /// Pindai seluruh riwayat sesi Zandor (semua project, folder Chat, worktree anak orkestrator, dan
    /// berkas transkrip ACP lokal) secara sekuensial di latar untuk mengisi ledger.
    /// Aman dipanggil ulang (mis. tombol "Perbarui" di UI); bila sudah berjalan, panggilan kedua diabaikan.
    pub fn backfill(&mut self, cx: &mut Context<Self>) {
        if self.backfill.running {
            return;
        }
        let Some(api) = ProjectStore::global(cx).read(cx).api() else {
            self.backfill.error = Some("Engine belum siap.".into());
            cx.notify();
            return;
        };

        // Siapkan snapshot input pemindaian di thread UI sebelum pindah ke background.
        let mut scan_dirs: Vec<(String, Option<String>, Option<String>)> = Vec::new();
        let mut seen_dir_keys: HashSet<String> = HashSet::new();
        let mut push_dir = |dir: String, pid: Option<String>, pname: Option<String>| {
            let k = path_key(&dir);
            if !k.is_empty() && seen_dir_keys.insert(k) {
                scan_dirs.push((dir, pid, pname));
            }
        };

        let mut project_by_path: Vec<(String, String, String)> = Vec::new();
        let mut known_titles: HashMap<String, String> = HashMap::new();
        {
            let pr = ProjectStore::global(cx).read(cx);
            for p in &pr.projects {
                project_by_path.push((path_key(&p.path), p.id.clone(), p.name.clone()));
                push_dir(p.path.clone(), Some(p.id.clone()), Some(p.name.clone()));
            }
            for d in pr.chat_dirs() {
                push_dir(d, None, None);
            }
            for g in pr.sessions.values() {
                for s in &g.items {
                    if let Some(t) = session_title(s) {
                        known_titles.insert(s.id.clone(), t.to_string());
                    }
                }
            }
        }

        let mut parent_map: HashMap<String, String> = HashMap::new();
        if let Some(orch) = OrchestratorStore::try_global(cx) {
            let or = orch.read(cx);
            let pr = ProjectStore::global(cx).read(cx);
            for t in or.all_tasks() {
                parent_map.insert(t.child_session_id.clone(), t.parent_session_id.clone());
                if let Some(wt) = &t.worktree {
                    let pname = pr.projects.iter().find(|p| p.id == t.project_id).map(|p| p.name.clone());
                    push_dir(wt.path.clone(), Some(t.project_id.clone()), pname);
                }
            }
        }

        let input = BackfillScanInput {
            api,
            scan_dirs,
            parent_map,
            project_by_path,
            existing_ids: self.recorded_ids.clone(),
            known_titles,
        };

        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel_flag = cancel.clone();
        self.backfill.running = true;
        self.backfill.done_sessions = 0;
        self.backfill.total_sessions = 0;
        self.backfill.error = None;
        cx.notify();

        let root = self.root.clone();
        let disk_lock = self.disk_lock.clone();
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<BackfillMsg>();

        cx.background_spawn(async move {
            run_backfill_worker(input, root, disk_lock, cancel, tx);
        })
        .detach();

        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some(msg) = rx.next().await {
                let ok = this
                    .update(cx, |s, cx| match msg {
                        BackfillMsg::Progress(p) => {
                            s.backfill.done_sessions = p.done_sessions;
                            s.backfill.total_sessions = p.total_sessions;
                            cx.notify();
                        }
                        BackfillMsg::Prices(book) => {
                            if !book.is_empty() {
                                s.prices.merge(book);
                                cx.notify();
                            }
                        }
                        BackfillMsg::Batch(batch) => {
                            let mut added = false;
                            for rec in batch {
                                if s.recorded_ids.insert(rec.message_id.clone()) {
                                    s.records.push(rec);
                                    added = true;
                                }
                            }
                            if added {
                                s.records.sort_by(|a, b| {
                                    a.completed_ms.cmp(&b.completed_ms).then_with(|| a.message_id.cmp(&b.message_id))
                                });
                                cx.notify();
                            }
                        }
                        BackfillMsg::Finished { done_sessions, total_sessions, error, cancelled } => {
                            s.backfill.running = false;
                            s.backfill.done_sessions = done_sessions;
                            s.backfill.total_sessions = total_sessions;
                            s.backfill.error = error;
                            if !cancelled {
                                s.backfill.last_run_ms = Some(now_ms());
                            }
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !ok {
                    break;
                }
            }
        })
        .detach();
    }
}

fn match_project_by_dir(dir: &str, project_by_path: &[(String, String, String)]) -> (Option<String>, Option<String>) {
    let dk = path_key(dir);
    if dk.is_empty() {
        return (None, None);
    }
    project_by_path
        .iter()
        .filter(|(pk, _, _)| {
            let base = pk.trim_end_matches(['/', '\\']);
            dk == *pk || dk.starts_with(&format!("{base}/")) || dk.starts_with(&format!("{base}\\"))
        })
        .max_by_key(|(pk, _, _)| pk.len())
        .map(|(_, pid, pname)| (Some(pid.clone()), Some(pname.clone())))
        .unwrap_or((None, None))
}

fn run_backfill_worker(
    mut input: BackfillScanInput,
    root: PathBuf,
    disk_lock: Arc<Mutex<()>>,
    cancel: Arc<AtomicBool>,
    tx: futures::channel::mpsc::UnboundedSender<BackfillMsg>,
) {
    // 1. Segarkan harga model dulu agar laporan langsung akurat.
    if !cancel.load(Ordering::Relaxed)
        && let Ok(book) = input.api.list_catalog_prices()
        && !book.is_empty()
    {
        let _ = book.save(&root.join("prices.json"));
        let _ = tx.unbounded_send(BackfillMsg::Prices(book));
    }

    // 2. Kumpulkan seluruh sesi dari engine (project + Chat + worktree anak) dan dari berkas ACP lokal.
    struct TargetSession {
        id: String,
        dir: String,
        project_id: Option<String>,
        project_name: Option<String>,
        title: Option<String>,
        acp_only: bool,
    }

    let mut targets: Vec<TargetSession> = Vec::new();
    let mut seen_sids: HashSet<String> = HashSet::new();
    let mut session_titles: HashMap<String, String> = input.known_titles;
    let mut session_projects: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();
    let mut first_err: Option<String> = None;

    for (dir, pid, pname) in &input.scan_dirs {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        match input.api.list_sessions(dir) {
            Ok(list) => {
                for s in list {
                    if let Some(parent) = s.parent_id.as_deref().filter(|p| !p.is_empty()) {
                        input.parent_map.entry(s.id.clone()).or_insert_with(|| parent.to_string());
                    }
                    if let Some(t) = session_title(&s) {
                        session_titles.insert(s.id.clone(), t.to_string());
                    }
                    session_projects.entry(s.id.clone()).or_insert_with(|| (pid.clone(), pname.clone()));
                    if seen_sids.insert(s.id.clone()) {
                        let sdir = if s.directory.is_empty() { dir.clone() } else { s.directory };
                        let title = session_titles.get(&s.id).cloned();
                        targets.push(TargetSession {
                            id: s.id,
                            dir: sdir,
                            project_id: pid.clone(),
                            project_name: pname.clone(),
                            title,
                            acp_only: false,
                        });
                    }
                }
            }
            Err(e) => {
                // Jangan menggagalkan seluruh backfill hanya karena satu folder/remote tak terjangkau.
                first_err.get_or_insert(e.0);
            }
        }
    }

    // Tambahkan sesi ACP yang tersimpan di `<app_data>/acp/sessions/*.json` bila belum termasuk daftar di atas.
    for (sid, dir) in super::acp::host().stored_sessions() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        if seen_sids.insert(sid.clone()) {
            let (pid, pname) = match_project_by_dir(&dir, &input.project_by_path);
            session_projects.entry(sid.clone()).or_insert_with(|| (pid.clone(), pname.clone()));
            targets.push(TargetSession {
                id: sid,
                dir,
                project_id: pid,
                project_name: pname,
                title: None,
                acp_only: true,
            });
        }
    }

    let total_sessions = targets.len();
    let _ = tx.unbounded_send(BackfillMsg::Progress(BackfillProgress { done_sessions: 0, total_sessions }));

    // 3. Pindai pesan per sesi secara sekuensial agar tidak membebani engine & disk.
    let mut done_sessions = 0usize;
    let mut pending_write: Vec<UsageRecord> = Vec::new();
    let mut existing = input.existing_ids;

    let flush_batch = |pending: &mut Vec<UsageRecord>| {
        if pending.is_empty() {
            return;
        }
        let batch = std::mem::take(pending);
        {
            let _g = disk_lock.lock().unwrap_or_else(|e| e.into_inner());
            if let Err(e) = append_records(&root, &batch) {
                eprintln!("[zandor] usage backfill append gagal: {e}");
            }
        }
        let _ = tx.unbounded_send(BackfillMsg::Batch(batch));
    };

    for t in targets {
        if cancel.load(Ordering::Relaxed) {
            flush_batch(&mut pending_write);
            let _ = tx.unbounded_send(BackfillMsg::Finished {
                done_sessions,
                total_sessions,
                error: None,
                cancelled: true,
            });
            return;
        }

        let msgs: Vec<ChatMessage> = if t.acp_only {
            super::acp::host().messages(&t.id)
        } else {
            match input.api.list_messages(&t.dir, &t.id) {
                Ok(m) => m,
                Err(_) => super::acp::host().messages(&t.id),
            }
        };

        let root_sid = resolve_root_session(&t.id, &input.parent_map);
        let (proj_id, proj_name) = session_projects
            .get(&root_sid)
            .cloned()
            .filter(|(pid, _)| pid.is_some())
            .unwrap_or((t.project_id, t.project_name));
        let title = session_titles
            .get(&root_sid)
            .cloned()
            .or_else(|| session_titles.get(&t.id).cloned())
            .or(t.title);

        let rctx = RecordContext {
            root_session_id: root_sid,
            project_id: proj_id,
            project_name: proj_name,
            session_title: title,
        };

        for m in &msgs {
            if existing.contains(&m.info.id) {
                continue;
            }
            if let Some(rec) = record_from_message(m, &rctx) {
                existing.insert(rec.message_id.clone());
                pending_write.push(rec);
            }
        }

        done_sessions += 1;
        if pending_write.len() >= 32 {
            flush_batch(&mut pending_write);
        }
        if done_sessions % 5 == 0 || done_sessions == total_sessions {
            let _ = tx.unbounded_send(BackfillMsg::Progress(BackfillProgress { done_sessions, total_sessions }));
        }
    }

    flush_batch(&mut pending_write);

    // Hanya anggap error serius bila tidak ada satu sesi pun yang ditemukan dan ada galat engine.
    let final_error = if total_sessions == 0 { first_err } else { None };
    let final_state = BackfillState {
        running: false,
        done_sessions,
        total_sessions,
        last_run_ms: Some(now_ms()),
        error: final_error.clone(),
    };
    {
        let _g = disk_lock.lock().unwrap_or_else(|e| e.into_inner());
        let _ = save_state_file(&root.join("state.json"), &final_state);
    }

    let _ = tx.unbounded_send(BackfillMsg::Finished {
        done_sessions,
        total_sessions,
        error: final_error,
        cancelled: false,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{MessageInfo, TokenUsage};

    fn mk_msg(id: &str, sid: &str, provider: &str, model: &str, tokens: TokenUsage, cost: Option<f64>, completed: Option<f64>) -> ChatMessage {
        ChatMessage {
            info: MessageInfo {
                id: id.into(),
                session_id: sid.into(),
                role: Role::Assistant,
                created: 1_760_000_000_000.0,
                completed,
                parent_id: None,
                agent: None,
                provider_id: Some(provider.into()),
                variant: None,
                model_id: Some(model.into()),
                finish: Some("stop".into()),
                error: None,
                tokens: Some(tokens),
                cost,
            },
            parts: vec![],
        }
    }

    #[test]
    fn konversi_input_uncached_opencode_vs_acp() {
        let ctx = RecordContext {
            root_session_id: "s1".into(),
            project_id: Some("p1".into()),
            project_name: Some("Zandor".into()),
            session_title: Some("Uji".into()),
        };

        // OpenCode: `input` sudah nonCachedInputTokens (tidak dikurangi cache)
        let oc = mk_msg(
            "m_oc",
            "s1",
            "anthropic",
            "claude-sonnet-4-5",
            TokenUsage { input: 200.0, output: 80.0, reasoning: 20.0, cache_read: 5000.0, cache_write: 400.0, total: 5700.0, cache_reported: true, ..Default::default() },
            Some(0.015),
            Some(1_760_000_010_000.0),
        );
        let r_oc = record_from_message(&oc, &ctx).unwrap();
        assert_eq!(r_oc.source, "opencode");
        assert_eq!(r_oc.input_uncached, 200.0);
        assert_eq!(r_oc.cache_read, 5000.0);
        assert_eq!(r_oc.cache_write, 400.0);
        assert_eq!(r_oc.output, 80.0);
        assert_eq!(r_oc.reasoning, 20.0);
        assert_eq!(r_oc.cost_reported, Some(0.015));
        assert_eq!(r_oc.cache_known, Some(true));

        // ACP: `input` menyertakan cache_read + cache_write, jadi input_uncached = input - cache_read - cache_write
        let acp = mk_msg(
            "m_acp",
            "s1",
            "acp-claude",
            "claude-sonnet-4-5",
            TokenUsage { input: 39_151.0, output: 120.0, reasoning: 15.0, cache_read: 10.0, cache_write: 39_139.0, total: 39_286.0, cache_reported: true, ..Default::default() },
            Some(0.0),
            Some(1_760_000_020_000.0),
        );
        let r_acp = record_from_message(&acp, &ctx).unwrap();
        assert_eq!(r_acp.source, "claude");
        assert_eq!(r_acp.input_uncached, 2.0);
        assert_eq!(r_acp.cache_read, 10.0);
        assert_eq!(r_acp.cache_write, 39_139.0);
        assert_eq!(r_acp.cost_reported, None); // 0 diabaikan → akan diestimasi
        assert_eq!(r_acp.cache_known, Some(true));

        // ACP: jangan pernah negatif bila input lebih kecil dari jumlah cache
        let acp_clamp = mk_msg(
            "m_acp2",
            "s1",
            "acp-codex",
            "gpt-5.2-codex",
            TokenUsage { input: 100.0, output: 50.0, reasoning: 0.0, cache_read: 500.0, cache_write: 0.0, total: 150.0, cache_reported: true, ..Default::default() },
            None,
            Some(1_760_000_030_000.0),
        );
        let r_clamp = record_from_message(&acp_clamp, &ctx).unwrap();
        assert_eq!(r_clamp.input_uncached, 0.0);

        // ACP tanpa rincian cache vs ACP melaporkan cache = 0
        let acp_unknown = mk_msg(
            "m_acp_unk",
            "s1",
            "acp-antigravity",
            "gemini-4-argon",
            TokenUsage { input: 50_000.0, output: 500.0, reasoning: 0.0, cache_read: 0.0, cache_write: 0.0, total: 50_500.0, cache_reported: false, ..Default::default() },
            None,
            Some(1_760_000_040_000.0),
        );
        let r_unk = record_from_message(&acp_unknown, &ctx).unwrap();
        assert_eq!(r_unk.cache_known, Some(false));
        assert!(!cache_known(&r_unk));

        let acp_zero_known = mk_msg(
            "m_acp_zero",
            "s1",
            "acp-claude",
            "haiku",
            TokenUsage { input: 500.0, output: 50.0, reasoning: 0.0, cache_read: 0.0, cache_write: 0.0, total: 550.0, cache_reported: true, ..Default::default() },
            None,
            Some(1_760_000_050_000.0),
        );
        let r_zk = record_from_message(&acp_zero_known, &ctx).unwrap();
        assert_eq!(r_zk.cache_known, Some(true));
        assert!(cache_known(&r_zk));

        // Pesan belum selesai (`completed == None`) tidak direkam
        let incomplete = mk_msg(
            "m_inc",
            "s1",
            "anthropic",
            "claude-sonnet-4-5",
            TokenUsage { input: 10.0, output: 5.0, ..Default::default() },
            None,
            None,
        );
        assert!(record_from_message(&incomplete, &ctx).is_none());
    }

    #[test]
    fn deteksi_cache_known_catatan_lama_dan_baru() {
        let base = UsageRecord {
            message_id: "m0".into(),
            session_id: "s1".into(),
            root_session_id: "s1".into(),
            project_id: None,
            project_name: None,
            session_title: None,
            source: "opencode".into(),
            provider_id: "opencode".into(),
            model_id: "deepseek".into(),
            created_ms: 1000,
            completed_ms: 2000,
            input_uncached: 1000.0,
            cache_read: 0.0,
            cache_write: 0.0,
            output: 100.0,
            reasoning: 0.0,
            cost_reported: None,
            cache_known: None,
        };
        // Catatan lama (None) OpenCode -> diketahui walau cache 0
        assert!(cache_known(&base));
        // Catatan lama (None) ACP dengan cacheRead=cacheWrite=0 -> tidak diketahui
        let acp_old_zero = UsageRecord { source: "antigravity".into(), provider_id: "acp-antigravity".into(), ..base.clone() };
        assert!(!cache_known(&acp_old_zero));
        // Catatan lama (None) ACP dengan cacheRead > 0 -> diketahui
        let acp_old_cached = UsageRecord { cache_read: 500.0, ..acp_old_zero.clone() };
        assert!(cache_known(&acp_old_cached));
        // Nilai eksplisit Some(true) / Some(false) menang
        assert!(cache_known(&UsageRecord { cache_known: Some(true), ..acp_old_zero.clone() }));
        assert!(!cache_known(&UsageRecord { cache_known: Some(false), ..base.clone() }));
        // Serialisasi skip_serializing_if None
        let json_none = serde_json::to_string(&acp_old_zero).unwrap();
        assert!(!json_none.contains("cacheKnown"));
        let json_false = serde_json::to_string(&UsageRecord { cache_known: Some(false), ..acp_old_zero }).unwrap();
        assert!(json_false.contains("\"cacheKnown\":false"));
    }

    #[test]
    fn ledger_jsonl_append_muat_dan_dedupe_terakhir_menang() {
        let dir = std::env::temp_dir().join(format!("zandor-ledger-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);

        let r1 = UsageRecord {
            message_id: "m1".into(),
            session_id: "s1".into(),
            root_session_id: "s1".into(),
            project_id: Some("p1".into()),
            project_name: Some("App".into()),
            session_title: Some("Judul Lama".into()),
            source: "opencode".into(),
            provider_id: "anthropic".into(),
            model_id: "claude-sonnet-4-5".into(),
            created_ms: 1_760_000_000_000,
            completed_ms: 1_760_000_005_000, // 2025-10-09 UTC
            input_uncached: 100.0,
            cache_read: 500.0,
            cache_write: 0.0,
            output: 50.0,
            reasoning: 0.0,
            cost_reported: Some(0.01),
            cache_known: Some(true),
        };
        let mut r1_updated = r1.clone();
        r1_updated.session_title = Some("Judul Baru".into());
        r1_updated.output = 75.0;

        let r2 = UsageRecord {
            message_id: "m2".into(),
            completed_ms: 1_763_000_000_000, // 2025-11-13 UTC (bulan berbeda → file berbeda)
            ..r1.clone()
        };

        append_records(&dir, &[r1, r2]).unwrap();
        // Tambahkan baris rusak + pembaruan m1 di bulan yang sama
        let mut f = std::fs::OpenOptions::new().append(true).open(dir.join("ledger-2025-10.jsonl")).unwrap();
        writeln!(f, "{{rusak bukan json").unwrap();
        drop(f);
        append_records(&dir, &[r1_updated]).unwrap();

        assert!(dir.join("ledger-2025-10.jsonl").is_file());
        assert!(dir.join("ledger-2025-11.jsonl").is_file());

        let loaded = load_ledger_dir(&dir);
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].message_id, "m1");
        assert_eq!(loaded[0].session_title.as_deref(), Some("Judul Baru"));
        assert_eq!(loaded[0].output, 75.0);
        assert_eq!(loaded[1].message_id, "m2");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn label_sumber_tampilan_mengikuti_definisi_agent() {
        assert_eq!(source_display_label("opencode"), "OpenCode");
        assert_eq!(source_display_label("claude"), "Claude Code");
        assert_eq!(source_display_label("codex"), "Codex");
        assert_eq!(source_display_label("antigravity"), "Gemini (Antigravity)");
    }
}
