//! Kuota dan batas pemakaian provider (ACP: Claude Code, Codex, Gemini/Antigravity; API & endpoint OpenAI-compatible).
//!
//! Prinsip jujur (ADR-018): hanya menampilkan angka nyata dari endpoint/kredensial resmi masing-masing provider.
//! Bila provider lokal atau endpoint tidak menyediakan API kuota/saldo/rate-limit, statusnya dilaporkan apa adanya.
use crate::core::services::app_data_dir;
use crate::providers::{Kind, Provider, ProviderStore};
use crate::secrets::{Keychain, SERVICE};
use gpui::{App, AppContext, Context, Entity, Global};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const TTL_MS: i64 = 90_000;
const RENEW_COOLDOWN_MS: i64 = 60_000;
const HTTP_TIMEOUT: Duration = Duration::from_secs(10);
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
const CLI_RENEW_TIMEOUT: Duration = Duration::from_secs(12);
const HOUR_MS: i64 = 3_600_000;
const FIVE_HOURS_MS: i64 = 5 * HOUR_MS;
const SEVEN_DAYS_MS: i64 = 7 * 24 * HOUR_MS;

/// Satu jendela kuota/limit (mis. Sesi 5 jam, Mingguan, Kredit, Saldo, atau batas permintaan/token).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuotaWindow {
    pub id: String,
    pub label: String,
    /// Persentase kuota TERSISA (0.0..=100.0) bila terbatas.
    pub remaining_percent: Option<f64>,
    /// Persentase kuota TERPAKAI (0.0..=100.0) bila terbatas.
    pub used_percent: Option<f64>,
    /// Rincian angka tambahan (mis. "$7.50 / $10.00", "USD 12.40", "85 / 100 req").
    pub detail: Option<String>,
    /// Waktu reset berikutnya (epoch ms).
    pub resets_at_ms: Option<i64>,
    /// Panjang jendela kuota dalam milidetik (mis. 5 jam, 7 hari) bila diketahui dari API atau jelas
    /// dari jenis jendelanya; `None` bila tidak diketahui (mis. saldo/kredit tanpa periode reset).
    pub period_ms: Option<i64>,
    /// Petunjuk keluarga model untuk memprioritaskan jendela yang relevan dengan model aktif (huruf kecil).
    pub model_hint: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuotaSnapshot {
    pub plan: Option<String>,
    pub windows: Vec<QuotaWindow>,
    pub checked_at_ms: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum QuotaStatus {
    Idle,
    Loading,
    Available,
    Local,
    Unsupported(String),
    Error(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuotaEntry {
    pub status: QuotaStatus,
    pub snapshot: Option<QuotaSnapshot>,
    pub checked_at_ms: i64,
    pub in_flight: bool,
}

impl Default for QuotaEntry {
    fn default() -> Self {
        Self { status: QuotaStatus::Idle, snapshot: None, checked_at_ms: 0, in_flight: false }
    }
}

pub struct QuotaStore {
    entries: HashMap<String, QuotaEntry>,
    /// Daftar `provider_id` yang dilaporkan terhubung (`connected`) oleh engine OpenCode (`/provider`).
    connected_providers: Vec<String>,
    connected_in_flight: bool,
    connected_synced: bool,
}

struct QuotaHandle(Entity<QuotaStore>);
impl Global for QuotaHandle {}

impl QuotaStore {
    pub fn init(cx: &mut App) -> Entity<Self> {
        let entity = cx.new(|_| Self {
            entries: HashMap::new(),
            connected_providers: Vec::new(),
            connected_in_flight: false,
            connected_synced: false,
        });
        cx.set_global(QuotaHandle(entity.clone()));

        if let Some(projects) = crate::core::projects::ProjectStore::try_global(cx) {
            let weak = entity.downgrade();
            cx.observe(&projects, move |_, cx| {
                if let Some(store) = weak.upgrade() {
                    store.update(cx, |s, cx| s.sync_connected(false, cx));
                }
            })
            .detach();
            entity.update(cx, |s, cx| s.sync_connected(false, cx));
        }

        entity
    }

    #[allow(dead_code)]
    pub fn global(cx: &App) -> Entity<Self> {
        cx.global::<QuotaHandle>().0.clone()
    }

    pub fn try_global(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<QuotaHandle>().map(|h| h.0.clone())
    }

    pub fn get(&self, provider_id: &str) -> Option<&QuotaEntry> {
        self.entries.get(provider_id)
    }

    /// Semua entri kuota yang sudah pernah dimuat/diperiksa (untuk tampilan halaman Batas/Usage).
    #[allow(dead_code)]
    pub fn entries(&self) -> &HashMap<String, QuotaEntry> {
        &self.entries
    }

    /// Segarkan daftar provider terhubung dari engine OpenCode (`/provider`) di latar secara non-blocking.
    fn sync_connected(&mut self, force: bool, cx: &mut Context<Self>) {
        if self.connected_in_flight || (!force && self.connected_synced) {
            return;
        }
        let Some(api) = crate::core::projects::ProjectStore::try_global(cx).and_then(|p| p.read(cx).api()) else {
            return;
        };
        self.connected_in_flight = true;
        let task = cx.background_spawn(async move {
            api.list_catalog().map(|list| {
                list.into_iter()
                    .filter(|c| c.connected && !c.id.is_empty())
                    .map(|c| c.id)
                    .collect::<Vec<String>>()
            })
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            this.update(cx, |s, cx| {
                s.connected_in_flight = false;
                if let Ok(list) = res {
                    s.connected_synced = true;
                    if s.connected_providers != list {
                        s.connected_providers = list;
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// Pastikan kuota seluruh `provider_ids` yang diberikan sudah dimuat (memakai TTL 90 detik).
    #[allow(dead_code)]
    pub fn ensure_many(&mut self, provider_ids: &[String], cx: &mut Context<Self>) {
        self.sync_connected(false, cx);
        for pid in provider_ids {
            self.ensure(pid, cx);
        }
    }

    /// Paksa muat ulang kuota seluruh `provider_ids` yang diberikan.
    #[allow(dead_code)]
    pub fn refresh_many(&mut self, provider_ids: &[String], cx: &mut Context<Self>) {
        self.sync_connected(true, cx);
        for pid in provider_ids {
            self.refresh(pid, cx);
        }
    }

    /// Muat kuota provider bila belum pernah dicek atau sudah lebih tua dari TTL.
    pub fn ensure(&mut self, provider_id: &str, cx: &mut Context<Self>) {
        if provider_id.is_empty() {
            return;
        }
        let now = now_ms();
        if let Some(e) = self.entries.get(provider_id) {
            if e.in_flight {
                return;
            }
            if e.status == QuotaStatus::Local {
                return;
            }
            if e.checked_at_ms > 0 && now - e.checked_at_ms < TTL_MS {
                return;
            }
        }
        self.refresh(provider_id, cx);
    }

    /// Paksa muat ulang kuota provider di latar.
    pub fn refresh(&mut self, provider_id: &str, cx: &mut Context<Self>) {
        if provider_id.is_empty() {
            return;
        }
        let entry = self.entries.entry(provider_id.to_string()).or_default();
        if entry.in_flight {
            return;
        }
        entry.in_flight = true;
        if entry.snapshot.is_none() {
            entry.status = QuotaStatus::Loading;
        }
        cx.notify();

        let pid = provider_id.to_string();
        let data_dir = app_data_dir();
        let task = cx.background_spawn(async move { fetch_provider_quota(&pid, &data_dir) });
        let pid_done = provider_id.to_string();
        cx.spawn(async move |this, cx| {
            let outcome = task.await;
            let checked = now_ms();
            this.update(cx, |s, cx| {
                let e = s.entries.entry(pid_done).or_default();
                e.in_flight = false;
                e.checked_at_ms = checked;
                match outcome {
                    FetchOutcome::Available(snap) => {
                        e.snapshot = Some(snap);
                        e.status = QuotaStatus::Available;
                    }
                    FetchOutcome::Local => {
                        e.snapshot = None;
                        e.status = QuotaStatus::Local;
                    }
                    FetchOutcome::Unsupported(msg) => {
                        e.snapshot = None;
                        e.status = QuotaStatus::Unsupported(msg);
                    }
                    FetchOutcome::Error(msg) => {
                        // Pertahankan snapshot terakhir yang valid bila ada agar tidak mengosongkan tampilan tiba-tiba.
                        e.status = QuotaStatus::Error(msg);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

/// Ringkasan satu provider tersimpan di `ProviderStore` untuk penyaringan daftar tab Batas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredProviderInfo {
    pub id: String,
    pub kind: Kind,
    pub has_base_url: bool,
}

/// Apakah `provider_id` didukung oleh pembaca kuota bawaan (agent ACP atau provider API builtin yang
/// memiliki endpoint saldo/kredit di `quota.rs`).
pub fn supports_builtin_quota(provider_id: &str) -> bool {
    matches!(provider_id, "acp-claude" | "acp-codex" | "acp-antigravity")
        || known_builtin_base_url(provider_id).is_some()
}

/// Fungsi murni penentu daftar `provider_id` untuk tab **Batas**.
///
/// Menggabungkan tiga sumber tanpa memasukkan provider yang tidak relevan (tanpa pembaca & tanpa pemakaian):
/// (a) `detected_acp`: agent ACP yang terpasang/terdeteksi (CLI/adaptor tersedia atau diaktifkan),
/// (b) `connected_engine` dan `configured`: provider yang terhubung di engine OpenCode atau tersimpan di
///     `ProviderStore` **dan** didukung oleh pembaca kuota (`acp-*`, builtin ber-API kuota seperti
///     OpenRouter/DeepSeek/Moonshot/SiliconFlow, atau endpoint `Kind::Custom` yang memiliki `base_url`),
/// (c) `ledger_providers`: seluruh `provider_id` yang pernah tercatat di ledger pemakaian Usage.
///
/// Hasil dideduplikasi dengan urutan stabil: agent ACP terlebih dahulu (mengikuti urutan definisi
/// `crate::core::acp::agents::AGENTS`, lalu `acp-*` lain secara alfabetis), diikuti provider lainnya alfabetis.
pub fn collect_limit_providers(
    detected_acp: &[String],
    connected_engine: &[String],
    configured: &[ConfiguredProviderInfo],
    ledger_providers: &[String],
) -> Vec<String> {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut out: Vec<String> = Vec::new();
    let mut push = |raw: &str| {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        let key = trimmed.to_ascii_lowercase();
        if seen.insert(key) {
            out.push(trimmed.to_string());
        }
    };

    // (a) Agent ACP yang terpasang/terdeteksi
    for pid in detected_acp {
        push(pid);
    }

    // (b1) Provider tersimpan di ProviderStore yang didukung pembaca kuota
    let mut custom_with_url: std::collections::HashSet<String> = std::collections::HashSet::new();
    for p in configured {
        let pid = p.id.trim();
        if pid.is_empty() {
            continue;
        }
        match p.kind {
            Kind::Local => {}
            Kind::Custom => {
                if p.has_base_url {
                    custom_with_url.insert(pid.to_ascii_lowercase());
                    push(pid);
                }
            }
            Kind::Builtin => {
                if supports_builtin_quota(pid) || p.has_base_url {
                    push(pid);
                }
            }
        }
    }

    // (b2) Provider terhubung di engine/OpenCode (atau lewat env var) yang didukung pembaca kuota
    for pid in connected_engine {
        let trimmed = pid.trim();
        if trimmed.is_empty() {
            continue;
        }
        if supports_builtin_quota(trimmed) || custom_with_url.contains(&trimmed.to_ascii_lowercase()) {
            push(trimmed);
        }
    }

    // (c) Provider yang pernah dipakai di ledger Usage
    for pid in ledger_providers {
        push(pid);
    }

    let acp_order = |pid: &str| -> (u8, usize, String) {
        let lower = pid.to_ascii_lowercase();
        if let Some(idx) = crate::core::acp::agents::AGENTS
            .iter()
            .position(|a| a.provider_id.eq_ignore_ascii_case(pid))
        {
            (0, idx, lower)
        } else if lower.starts_with("acp-") {
            (1, usize::MAX, lower)
        } else {
            (2, usize::MAX, lower)
        }
    };
    out.sort_by(|a, b| acp_order(a).cmp(&acp_order(b)).then_with(|| a.cmp(b)));
    out
}

/// Daftar `provider_id` untuk tab **Batas** pada halaman Pemakaian:
/// (a) agent ACP yang terpasang/terdeteksi, (b) provider yang terhubung di engine/OpenCode atau tersimpan di
/// `ProviderStore` yang didukung pembaca kuota, dan (c) provider yang tercatat di ledger Usage.
/// Dideduplikasi dengan urutan stabil: ACP dulu, lalu lainnya alfabetis.
pub fn limit_providers(cx: &App) -> Vec<String> {
    let host = crate::core::acp::host();
    let detected_acp: Vec<String> = crate::core::acp::agents::AGENTS
        .iter()
        .filter(|def| {
            host.status(def.id)
                .is_some_and(|st| st.enabled || st.cli.is_some() || st.launch.is_ok())
        })
        .map(|def| def.provider_id.to_string())
        .collect();

    let mut connected_engine: Vec<String> = QuotaStore::try_global(cx)
        .map(|q| q.read(cx).connected_providers.clone())
        .unwrap_or_default();
    for pid in ["openrouter", "deepseek", "moonshot", "moonshotai", "siliconflow"] {
        if known_builtin_env(pid)
            .and_then(|k| std::env::var(k).ok())
            .is_some_and(|v| !v.trim().is_empty())
        {
            connected_engine.push(pid.to_string());
        }
    }

    let data_dir = app_data_dir();
    let (providers, _) = provider_store(&data_dir).load();
    let configured: Vec<ConfiguredProviderInfo> = providers
        .into_iter()
        .map(|p| ConfiguredProviderInfo {
            id: p.id,
            kind: p.kind,
            has_base_url: p.base_url.as_deref().is_some_and(|s| !s.trim().is_empty()),
        })
        .collect();

    let ledger_providers: Vec<String> = crate::core::usage_ledger::UsageStore::try_global(cx)
        .map(|u| {
            u.read(cx)
                .records()
                .iter()
                .map(|r| r.provider_id.clone())
                .collect()
        })
        .unwrap_or_default();

    collect_limit_providers(&detected_acp, &connected_engine, &configured, &ledger_providers)
}

#[derive(Debug, PartialEq)]
enum FetchOutcome {
    Available(QuotaSnapshot),
    Local,
    Unsupported(String),
    Error(String),
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn http_agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::NativeTls)
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

fn parse_rfc3339_ms(s: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s).ok().map(|dt| dt.timestamp_millis())
}

fn clamp_pct(v: f64) -> f64 {
    if v.is_finite() { v.clamp(0., 100.) } else { 0. }
}

fn window_rank(w: &QuotaWindow) -> u8 {
    let id = w.id.to_lowercase();
    let lbl = w.label.to_lowercase();
    if id.contains("5h") || id == "five_hour" || id == "primary_window" || lbl.contains("5 jam") || lbl.starts_with("sesi") {
        0
    } else if id.contains("weekly") || id.contains("seven_day") || id == "secondary_window" || lbl.contains("mingguan") {
        1
    } else if id.contains("monthly") || id.contains("extra") || id.contains("credit") || id.contains("billing") || id.contains("budget") {
        2
    } else {
        3
    }
}

/// Jendela untuk cincin ganda di rel kanan: (5 jam, mingguan). Bila ada beberapa jendela sejenis (mis. per keluarga
/// model), yang sisanya paling sedikit dipakai karena itulah yang membatasi.
pub fn ring_windows(windows: &[QuotaWindow]) -> (Option<&QuotaWindow>, Option<&QuotaWindow>) {
    let tightest = |rank: u8| {
        windows
            .iter()
            .filter(|w| window_rank(w) == rank)
            .min_by(|a, b| a.remaining_percent.unwrap_or(101.).total_cmp(&b.remaining_percent.unwrap_or(101.)))
    };
    (tightest(0), tightest(1))
}

fn window_matches_model(w: &QuotaWindow, active_model: Option<&str>) -> bool {
    let Some(hint) = w.model_hint.as_deref() else {
        return true;
    };
    let m = active_model.unwrap_or("").to_lowercase();
    if m.is_empty() {
        return true;
    }
    match hint {
        "3p" => m.contains("claude") || m.contains("gpt") || m.contains("o1") || m.contains("o3") || m.contains("o4"),
        "gemini" => m.contains("gemini") && !m.contains("argon") && !m.contains("carbon"),
        "argon" => m.contains("argon"),
        "carbon" => m.contains("carbon"),
        other => m.contains(other),
    }
}

/// Pilih jendela paling relevan (dan paling ketat sisanya) untuk cincin indikator di composer.
pub fn pick_primary_window<'a>(windows: &'a [QuotaWindow], active_model: Option<&str>) -> Option<&'a QuotaWindow> {
    if windows.is_empty() {
        return None;
    }
    let relevant: Vec<&QuotaWindow> = windows.iter().filter(|w| window_matches_model(w, active_model)).collect();
    let pool: Vec<&QuotaWindow> = if relevant.is_empty() { windows.iter().collect() } else { relevant };
    let with_pct: Vec<&QuotaWindow> = pool.iter().copied().filter(|w| w.remaining_percent.is_some()).collect();
    if !with_pct.is_empty() {
        return with_pct.into_iter().min_by(|a, b| {
            a.remaining_percent
                .unwrap_or(100.)
                .total_cmp(&b.remaining_percent.unwrap_or(100.))
                .then_with(|| window_rank(a).cmp(&window_rank(b)))
        });
    }
    pool.into_iter().next()
}

/// Pisahkan jendela kuota menjadi (cocok dengan model aktif, keluarga model lain), masing-masing diurutkan dari
/// jendela terpendek (5 jam) ke lebih panjang (Mingguan, Bulanan).
pub fn partition_windows_for_model<'a>(windows: &'a [QuotaWindow], active_model: Option<&str>) -> (Vec<&'a QuotaWindow>, Vec<&'a QuotaWindow>) {
    let mut matched = vec![];
    let mut others = vec![];
    for w in windows {
        if window_matches_model(w, active_model) {
            matched.push(w);
        } else {
            others.push(w);
        }
    }
    if matched.is_empty() {
        // Bila tidak ada yang cocok eksplisit, tampilkan semuanya sebagai daftar utama.
        others.sort_by_key(|w| window_rank(w));
        return (others, vec![]);
    }
    matched.sort_by_key(|w| window_rank(w));
    others.sort_by_key(|w| window_rank(w));
    (matched, others)
}

/// Format jam lokal pasti ("20:53:40") untuk tooltip waktu pembaruan terakhir.
/// Jendela kuota yang sudah habis (sisa ≈ 0%) dan relevan untuk model aktif. Bila beberapa, yang reset paling
/// akhir (itulah yang menahan pemakaian). Jendela yang waktu reset-nya sudah lewat diabaikan (data basi).
pub fn exhausted_window<'a>(windows: &'a [QuotaWindow], active_model: Option<&str>, now_ms: i64) -> Option<&'a QuotaWindow> {
    let (relevant, _) = partition_windows_for_model(windows, active_model);
    relevant
        .into_iter()
        .filter(|w| w.remaining_percent.is_some_and(|r| r <= 0.5) || w.used_percent.is_some_and(|u| u >= 99.5))
        .filter(|w| w.resets_at_ms.is_none_or(|r| r > now_ms))
        .max_by_key(|w| w.resets_at_ms.unwrap_or(i64::MAX))
}

pub fn format_clock_time(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|utc| utc.with_timezone(&chrono::Local).format("%H:%M:%S").to_string())
        .unwrap_or_default()
}

/// Tingkat warna sisa kuota ("high" = hampir habis/habis, "warn" = menipis, "ok" = aman).
pub fn quota_level(remaining_percent: Option<f64>) -> &'static str {
    match remaining_percent {
        Some(r) if r <= 5. => "high",
        Some(r) if r <= 20. => "warn",
        _ => "ok",
    }
}

/// Fraksi waktu yang sudah berlalu pada jendela kuota saat ini (`0.0..=1.0`), untuk arsir waktu pada
/// batang kuota: `1.0 - (resets_at_ms - now_ms) / period_ms`, di-clamp ke `0.0..=1.0`.
/// Mengembalikan `None` bila `resets_at_ms` atau `period_ms` tidak tersedia atau `period_ms <= 0`.
pub fn elapsed_fraction(w: &QuotaWindow, now_ms: i64) -> Option<f64> {
    let resets_at = w.resets_at_ms?;
    let period = w.period_ms.filter(|&p| p > 0)?;
    let frac = 1.0 - ((resets_at - now_ms) as f64 / period as f64);
    if !frac.is_finite() {
        return None;
    }
    Some(frac.clamp(0.0, 1.0))
}

/// Format sisa waktu menuju reset (mis. "2j 15m" / "3 hr 4j" untuk ID; "2h 15m" / "3d 4h" untuk EN).
pub fn format_reset(resets_at_ms: i64, now: i64, locale_id: bool) -> String {
    let diff_s = (resets_at_ms - now) / 1000;
    if diff_s <= 60 {
        return if locale_id { "segera".into() } else { "soon".into() };
    }
    let mins = diff_s / 60;
    let hours = mins / 60;
    let days = hours / 24;
    if days > 0 {
        let rem_h = hours % 24;
        if locale_id {
            if rem_h > 0 { format!("{days} hr {rem_h}j") } else { format!("{days} hr") }
        } else if rem_h > 0 {
            format!("{days}d {rem_h}h")
        } else {
            format!("{days}d")
        }
    } else if hours > 0 {
        let rem_m = mins % 60;
        if locale_id {
            if rem_m > 0 { format!("{hours}j {rem_m}m") } else { format!("{hours}j") }
        } else if rem_m > 0 {
            format!("{hours}h {rem_m}m")
        } else {
            format!("{hours}h")
        }
    } else {
        format!("{mins}m")
    }
}

/// Format usia pembaruan terakhir ("Baru saja" / "2 mnt lalu").
pub fn format_ago(checked_at_ms: i64, now: i64, locale_id: bool) -> String {
    let secs = ((now - checked_at_ms) / 1000).max(0);
    if secs < 45 {
        return if locale_id { "Baru saja".into() } else { "Just now".into() };
    }
    let mins = secs / 60;
    if mins < 60 {
        return if locale_id { format!("{mins} mnt lalu") } else { format!("{mins}m ago") };
    }
    let hrs = mins / 60;
    if locale_id { format!("{hrs} jam lalu") } else { format!("{hrs}h ago") }
}

/// Jeda per agent agar pembaruan token senyap tidak mengulang subprocess bertubi-tubi bila pengguna memang belum login.
fn take_renew_slot(agent_id: &str) -> bool {
    static LAST: OnceLock<Mutex<HashMap<String, i64>>> = OnceLock::new();
    let map = LAST.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = map.lock().unwrap_or_else(|e| e.into_inner());
    let now = now_ms();
    if guard.get(agent_id).is_some_and(|&prev| now - prev < RENEW_COOLDOWN_MS) {
        return false;
    }
    guard.insert(agent_id.to_string(), now);
    true
}

/// Jalankan perintah CLI singkat secara senyap (tanpa jendela konsol, tanpa mengirim prompt/kuota) dengan batas waktu.
fn run_silent_cli(program: &Path, args: &[&str], env_remove: &[&str], timeout: Duration) -> bool {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    for k in env_remove {
        cmd.env_remove(k);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let Ok(mut child) = cmd.spawn() else {
        return false;
    };
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => {
                if started.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return false;
                }
                std::thread::sleep(Duration::from_millis(60));
            }
            Err(_) => return false,
        }
    }
}

/// Perbarui token OAuth agent ACP secara senyap (tanpa mengirim prompt / tanpa memakan kuota) lewat handshake `session/new`.
fn renew_acp_via_host(agent_id: &str) -> bool {
    if !take_renew_slot(agent_id) {
        return false;
    }
    crate::core::acp::host().refresh_models(agent_id).is_ok()
}

/// Perbarui token Antigravity secara senyap: coba `agy models` dulu (~1,5 dtk), lalu fallback ke handshake ACP `session/new`.
fn renew_antigravity_token(http: &ureq::Agent) -> bool {
    if !take_renew_slot("antigravity") {
        return false;
    }
    // `agy models` tanpa env akun memperbarui login sistem; untuk akun terpisah langsung lewat host (env akun).
    if let Some(def) = crate::core::acp::agents::by_id("antigravity").filter(|_| acp_account_home("antigravity").is_none()) {
        if let Some(bin) = crate::core::acp::agents::find_cli(def) {
            if run_silent_cli(&bin, &["models"], def.strip_env, CLI_RENEW_TIMEOUT) {
                if matches!(read_antigravity_access_token(http), TokenLookup::Fresh(..)) {
                    return true;
                }
            }
        }
    }
    crate::core::acp::host().refresh_models("antigravity").is_ok()
}

fn fetch_provider_quota(provider_id: &str, data_dir: &Path) -> FetchOutcome {
    match provider_id {
        "acp-claude" => fetch_claude_acp(false),
        "acp-codex" => fetch_codex_acp(false),
        "acp-antigravity" => fetch_antigravity_acp(false),
        _ => fetch_api_provider(provider_id, data_dir),
    }
}

// ---------------------------------------------------------------------------
// 1. ACP — Claude Code
// ---------------------------------------------------------------------------

/// Home CLI akun ACP yang sedang dipakai (Pengaturan > Agent CLI > Akun). None = login sistem.
fn acp_account_home(agent: &str) -> Option<PathBuf> {
    crate::core::acp::host().active_home(agent)
}

fn claude_credentials_path() -> Option<PathBuf> {
    if let Some(dir) = acp_account_home("claude") {
        return Some(dir.join(".credentials.json"));
    }
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(dir).join(".credentials.json"));
    }
    Some(home_dir()?.join(".claude").join(".credentials.json"))
}

fn claude_plan_label(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    let lower = s.to_lowercase();
    Some(match lower.as_str() {
        "pro" => "Claude Pro".into(),
        "max" => "Claude Max".into(),
        "team" => "Claude Team".into(),
        "enterprise" => "Claude Enterprise".into(),
        "free" => "Claude Free".into(),
        _ => format!("Claude {s}"),
    })
}

fn fetch_claude_acp(retried: bool) -> FetchOutcome {
    let Some(path) = claude_credentials_path() else {
        return FetchOutcome::Unsupported("Folder kredensial Claude Code tidak ditemukan.".into());
    };
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return FetchOutcome::Unsupported("Login Claude Code belum ditemukan (jalankan `claude auth login`).".into());
    };
    let Ok(v) = serde_json::from_str::<Value>(&raw) else {
        return FetchOutcome::Error("Berkas kredensial Claude Code tidak valid.".into());
    };
    let Some(oauth) = v.get("claudeAiOauth") else {
        return FetchOutcome::Unsupported("Claude Code tidak memakai login langganan OAuth.".into());
    };
    if !retried {
        if let Some(exp) = oauth.get("expiresAt").and_then(Value::as_i64) {
            if exp > 0 && exp <= now_ms() + 30_000 && renew_acp_via_host("claude") {
                return fetch_claude_acp(true);
            }
        }
    }
    let Some(token) = oauth.get("accessToken").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
        return FetchOutcome::Unsupported("Token OAuth Claude Code tidak ditemukan.".into());
    };
    let plan = claude_plan_label(oauth.get("subscriptionType").and_then(Value::as_str));

    let agent = http_agent(HTTP_TIMEOUT);
    let resp = agent
        .get("https://api.anthropic.com/api/oauth/usage")
        .header("Authorization", &format!("Bearer {token}"))
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("User-Agent", "claude-code/2.1.273")
        .call();

    match resp {
        Ok(mut r) => {
            let status = r.status().as_u16();
            let body = r.body_mut().read_to_string().unwrap_or_default();
            if status == 401 || status == 403 {
                if !retried && renew_acp_via_host("claude") {
                    return fetch_claude_acp(true);
                }
                return FetchOutcome::Error("Sesi Claude Code kedaluwarsa — jalankan `claude auth login`.".into());
            }
            if status == 429 {
                return FetchOutcome::Error("Terkena batas permintaan saat memeriksa kuota Claude (HTTP 429).".into());
            }
            if !(200..300).contains(&status) {
                return FetchOutcome::Error(format!("Gagal membaca kuota Claude (HTTP {status})."));
            }
            match serde_json::from_str::<Value>(&body) {
                Ok(json) => {
                    let windows = parse_claude_usage(&json);
                    if windows.is_empty() {
                        FetchOutcome::Unsupported("Akun Claude ini tidak melaporkan jendela kuota langganan.".into())
                    } else {
                        FetchOutcome::Available(QuotaSnapshot { plan, windows, checked_at_ms: now_ms() })
                    }
                }
                Err(_) => FetchOutcome::Error("Respons kuota Claude tidak bisa dibaca.".into()),
            }
        }
        Err(e) => FetchOutcome::Error(format!("Gagal terhubung ke API kuota Claude: {e}")),
    }
}

pub fn parse_claude_usage(v: &Value) -> Vec<QuotaWindow> {
    let mut out = vec![];
    let push_bucket = |out: &mut Vec<QuotaWindow>, id: &str, label: &str, obj: &Value, period_ms: Option<i64>, hint: Option<String>| {
        let Some(util) = obj.get("utilization").and_then(Value::as_f64) else {
            return;
        };
        let used = clamp_pct(util);
        let rem = clamp_pct(100. - used);
        let resets = obj.get("resets_at").and_then(Value::as_str).and_then(parse_rfc3339_ms);
        out.push(QuotaWindow {
            id: id.into(),
            label: label.into(),
            remaining_percent: Some(rem),
            used_percent: Some(used),
            detail: None,
            resets_at_ms: resets,
            period_ms,
            model_hint: hint,
        });
    };

    if let Some(fh) = v.get("five_hour").filter(|x| x.is_object()) {
        push_bucket(&mut out, "five_hour", "Sesi (5 jam)", fh, Some(FIVE_HOURS_MS), None);
    }
    if let Some(sd) = v.get("seven_day").filter(|x| x.is_object()) {
        push_bucket(&mut out, "seven_day", "Mingguan", sd, Some(SEVEN_DAYS_MS), None);
    }
    for (key, label, hint) in [
        ("seven_day_sonnet", "Mingguan · Sonnet", "sonnet"),
        ("seven_day_opus", "Mingguan · Opus", "opus"),
    ] {
        if let Some(obj) = v.get(key).filter(|x| x.is_object()) {
            push_bucket(&mut out, key, label, obj, Some(SEVEN_DAYS_MS), Some(hint.into()));
        }
    }
    if let Some(limits) = v.get("limits").and_then(Value::as_array) {
        for item in limits {
            if item.get("kind").and_then(Value::as_str) != Some("weekly_scoped") {
                continue;
            }
            let Some(pct) = item.get("percent").and_then(Value::as_f64) else {
                continue;
            };
            let name = item.pointer("/scope/model/display_name").and_then(Value::as_str).unwrap_or("Model");
            let id = format!("weekly_{}", name.to_lowercase().replace(' ', "_"));
            if out.iter().any(|w| w.id == id) {
                continue;
            }
            let used = clamp_pct(pct);
            let resets = item.get("resets_at").and_then(Value::as_str).and_then(parse_rfc3339_ms);
            out.push(QuotaWindow {
                id,
                label: format!("Mingguan · {name}"),
                remaining_percent: Some(clamp_pct(100. - used)),
                used_percent: Some(used),
                detail: None,
                resets_at_ms: resets,
                period_ms: Some(SEVEN_DAYS_MS),
                model_hint: Some(name.to_lowercase()),
            });
        }
    }
    // Extra usage / spend budget bila aktif
    if let Some(extra) = v.get("extra_usage").filter(|x| x.get("is_enabled").and_then(Value::as_bool) == Some(true)) {
        let used_c = extra.get("used_credits").and_then(Value::as_f64);
        let lim_c = extra.get("monthly_limit").and_then(Value::as_f64);
        if let (Some(u), Some(l)) = (used_c, lim_c) {
            if l > 0. {
                let used = clamp_pct(u / l * 100.);
                let rem = clamp_pct(100. - used);
                let rem_usd = ((l - u) / 100.).max(0.);
                let lim_usd = l / 100.;
                out.push(QuotaWindow {
                    id: "extra_usage".into(),
                    label: "Extra usage (bulanan)".into(),
                    remaining_percent: Some(rem),
                    used_percent: Some(used),
                    detail: Some(format!("${rem_usd:.2} / ${lim_usd:.2}")),
                    resets_at_ms: None,
                    period_ms: None,
                    model_hint: None,
                });
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 2. ACP — Codex
// ---------------------------------------------------------------------------

fn codex_auth_path() -> Option<PathBuf> {
    if let Some(dir) = acp_account_home("codex") {
        return Some(dir.join("auth.json"));
    }
    if let Some(dir) = std::env::var_os("CODEX_HOME").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(dir).join("auth.json"));
    }
    Some(home_dir()?.join(".codex").join("auth.json"))
}

fn codex_plan_label(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    Some(match s.to_lowercase().as_str() {
        "plus" => "ChatGPT Plus".into(),
        "pro" => "ChatGPT Pro".into(),
        "team" => "ChatGPT Team".into(),
        "business" => "ChatGPT Business".into(),
        "enterprise" => "ChatGPT Enterprise".into(),
        "edu" => "ChatGPT Edu".into(),
        "free" => "ChatGPT Free".into(),
        "go" => "ChatGPT Go".into(),
        _ => format!("ChatGPT {s}"),
    })
}

fn fetch_codex_acp(retried: bool) -> FetchOutcome {
    let Some(path) = codex_auth_path() else {
        return FetchOutcome::Unsupported("Folder kredensial Codex tidak ditemukan.".into());
    };
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return FetchOutcome::Unsupported("Login Codex belum ditemukan (jalankan `codex login`).".into());
    };
    let Ok(v) = serde_json::from_str::<Value>(&raw) else {
        return FetchOutcome::Error("Berkas auth.json Codex tidak valid.".into());
    };
    let tokens = v.get("tokens");
    let access_token = tokens.and_then(|t| t.get("access_token")).and_then(Value::as_str).filter(|s| !s.is_empty());
    let Some(token) = access_token else {
        if v.get("OPENAI_API_KEY").and_then(Value::as_str).is_some_and(|s| !s.is_empty()) {
            return FetchOutcome::Unsupported("Codex memakai API key OpenAI; kuota langganan ChatGPT tidak berlaku.".into());
        }
        return FetchOutcome::Unsupported("Token langganan Codex tidak ditemukan (jalankan `codex login`).".into());
    };
    let account_id = tokens.and_then(|t| t.get("account_id")).and_then(Value::as_str).filter(|s| !s.is_empty());

    let agent = http_agent(HTTP_TIMEOUT);
    let mut req = agent
        .get("https://chatgpt.com/backend-api/wham/usage")
        .header("Authorization", &format!("Bearer {token}"))
        .header("OpenAI-Beta", "codex-1")
        .header("Originator", "Codex Desktop");
    if let Some(aid) = account_id {
        req = req.header("Chatgpt-Account-Id", aid);
    }

    match req.call() {
        Ok(mut r) => {
            let status = r.status().as_u16();
            let body = r.body_mut().read_to_string().unwrap_or_default();
            if status == 401 || status == 403 {
                if !retried && renew_acp_via_host("codex") {
                    return fetch_codex_acp(true);
                }
                return FetchOutcome::Error("Sesi Codex kedaluwarsa — jalankan `codex login`.".into());
            }
            if !(200..300).contains(&status) {
                return FetchOutcome::Error(format!("Gagal membaca kuota Codex (HTTP {status})."));
            }
            match serde_json::from_str::<Value>(&body) {
                Ok(json) => {
                    let (plan, windows) = parse_codex_usage(&json);
                    if windows.is_empty() {
                        FetchOutcome::Unsupported("Codex tidak melaporkan jendela kuota.".into())
                    } else {
                        FetchOutcome::Available(QuotaSnapshot { plan, windows, checked_at_ms: now_ms() })
                    }
                }
                Err(_) => FetchOutcome::Error("Respons kuota Codex tidak bisa dibaca.".into()),
            }
        }
        Err(e) => FetchOutcome::Error(format!("Gagal terhubung ke API kuota Codex: {e}")),
    }
}

pub fn parse_codex_usage(v: &Value) -> (Option<String>, Vec<QuotaWindow>) {
    let plan_raw = v.get("plan_type").and_then(Value::as_str);
    let plan = codex_plan_label(plan_raw);
    let is_monthly = matches!(plan_raw.map(str::to_lowercase).as_deref(), Some("free" | "go"));
    let mut out = vec![];

    let label_for_secs = |secs: i64| -> String {
        let mins = secs / 60;
        if mins >= 28 * 24 * 60 {
            "Bulanan".into()
        } else if mins >= 6 * 24 * 60 {
            "Mingguan".into()
        } else if mins >= 60 {
            format!("Sesi ({} jam)", (mins as f64 / 60.).round() as i64)
        } else {
            "Sesi".into()
        }
    };

    if let Some(rl) = v.get("rate_limit") {
        for (key, default_secs) in [
            ("primary_window", if is_monthly { 30 * 24 * 3600 } else { 5 * 3600 }),
            ("secondary_window", 7 * 24 * 3600),
        ] {
            if let Some(w) = rl.get(key).filter(|x| x.is_object()) {
                if let Some(used_raw) = w.get("used_percent").and_then(Value::as_f64) {
                    let used = clamp_pct(used_raw);
                    let rem = clamp_pct(100. - used);
                    let secs = w.get("limit_window_seconds").and_then(Value::as_i64).unwrap_or(default_secs);
                    let resets = w.get("reset_at").and_then(Value::as_i64).filter(|&t| t > 0).map(|t| t * 1000);
                    let period_ms = secs.checked_mul(1000).filter(|&p| p > 0);
                    out.push(QuotaWindow {
                        id: key.into(),
                        label: label_for_secs(secs),
                        remaining_percent: Some(rem),
                        used_percent: Some(used),
                        detail: None,
                        resets_at_ms: resets,
                        period_ms,
                        model_hint: None,
                    });
                }
            }
        }
    }

    if let Some(credits) = v.get("credits").filter(|x| x.get("has_credits").and_then(Value::as_bool) == Some(true)) {
        if let Some(bal) = credits.get("balance").and_then(|b| b.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| b.as_f64())) {
            out.push(QuotaWindow {
                id: "codex_credits".into(),
                label: "Kredit Codex".into(),
                remaining_percent: None,
                used_percent: None,
                detail: Some(format!("${bal:.2}")),
                resets_at_ms: None,
                period_ms: None,
                model_hint: None,
            });
        }
    }

    (plan, out)
}

// ---------------------------------------------------------------------------
// 3. ACP — Gemini (Antigravity)
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod win_cred {
    use std::ffi::c_void;

    const CRED_TYPE_GENERIC: u32 = 1;

    #[repr(C)]
    struct FileTime {
        dw_low_date_time: u32,
        dw_high_date_time: u32,
    }

    #[repr(C)]
    struct CredentialW {
        flags: u32,
        cred_type: u32,
        target_name: *mut u16,
        comment: *mut u16,
        last_written: FileTime,
        credential_blob_size: u32,
        credential_blob: *mut u8,
        persist: u32,
        attribute_count: u32,
        attributes: *mut c_void,
        target_alias: *mut u16,
        user_name: *mut u16,
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn CredReadW(target_name: *const u16, cred_type: u32, flags: u32, credential: *mut *mut CredentialW) -> i32;
        fn CredFree(buffer: *const c_void);
    }

    pub fn read_generic(target: &str) -> Option<Vec<u8>> {
        let wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
        let mut ptr: *mut CredentialW = std::ptr::null_mut();
        let ok = unsafe { CredReadW(wide.as_ptr(), CRED_TYPE_GENERIC, 0, &mut ptr) };
        if ok == 0 || ptr.is_null() {
            return None;
        }
        let bytes = unsafe {
            let c = &*ptr;
            if c.credential_blob.is_null() || c.credential_blob_size == 0 {
                None
            } else {
                Some(std::slice::from_raw_parts(c.credential_blob, c.credential_blob_size as usize).to_vec())
            }
        };
        unsafe { CredFree(ptr as *const c_void) };
        bytes
    }
}

/// Dekode rahasia yang ditulis `go-keyring` (UTF-8 polos, `go-keyring-base64:...`, atau `go-keyring-encoded:...` hex).
pub fn decode_go_keyring_secret(bytes: &[u8]) -> Option<String> {
    use base64::Engine;
    let text = String::from_utf8(bytes.to_vec()).ok()?;
    if let Some(rest) = text.strip_prefix("go-keyring-base64:") {
        let decoded = base64::engine::general_purpose::STANDARD.decode(rest.trim()).ok()?;
        return String::from_utf8(decoded).ok();
    }
    if let Some(rest) = text.strip_prefix("go-keyring-encoded:") {
        let hex = rest.trim();
        if hex.len() % 2 != 0 {
            return None;
        }
        let mut out = Vec::with_capacity(hex.len() / 2);
        for pair in hex.as_bytes().chunks_exact(2) {
            let s = std::str::from_utf8(pair).ok()?;
            out.push(u8::from_str_radix(s, 16).ok()?);
        }
        return String::from_utf8(out).ok();
    }
    Some(text)
}

enum TokenLookup {
    Fresh(String, Option<String>),
    Expired,
    Missing(FetchOutcome),
}

fn read_antigravity_access_token(agent: &ureq::Agent) -> TokenLookup {
    // 1. Cek berkas acp_token.json (bisa di-refresh otomatis)
    let account = acp_account_home("antigravity");
    if let Some(gemini) = account.clone().or_else(|| home_dir().map(|h| h.join(".gemini"))) {
        let base = gemini.join("antigravity-acp");
        let token_file = base.join("acp_token.json");
        if let Ok(raw) = std::fs::read_to_string(&token_file) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                let cid = v.get("client_id").and_then(Value::as_str);
                let csec = v.get("client_secret").and_then(Value::as_str);
                let rtok = v.get("refresh_token").and_then(Value::as_str);
                let proj = v.get("project_id").and_then(Value::as_str).map(String::from);
                if let (Some(cid), Some(csec), Some(rtok)) = (cid, csec, rtok) {
                    let resp = agent
                        .post("https://oauth2.googleapis.com/token")
                        .send_form([
                            ("client_id", cid),
                            ("client_secret", csec),
                            ("refresh_token", rtok),
                            ("grant_type", "refresh_token"),
                        ]);
                    if let Ok(mut r) = resp {
                        if (200..300).contains(&r.status().as_u16()) {
                            if let Ok(body) = r.body_mut().read_to_string() {
                                if let Ok(jv) = serde_json::from_str::<Value>(&body) {
                                    if let Some(at) = jv.get("access_token").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                                        return TokenLookup::Fresh(at.to_string(), proj);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // 2. Cek berkas antigravity-oauth-token (CLI tanpa keyring)
        let cli_file = base.join("antigravity-oauth-token");
        if let Ok(raw) = std::fs::read_to_string(&cli_file) {
            match extract_antigravity_cli_token(&raw) {
                TokenLookup::Fresh(tok, p) => return TokenLookup::Fresh(tok, p),
                TokenLookup::Expired => return TokenLookup::Expired,
                TokenLookup::Missing(_) => {}
            }
        }
    }

    // 3. Windows Credential Manager (`gemini:antigravity`) yang dipakai `agy` CLI 1.5.x
    // Akun terpisah menyimpan login sebagai berkas (bukan keyring bersama): keyring milik login sistem.
    #[cfg(windows)]
    if account.is_none() {
        if let Some(bytes) = win_cred::read_generic("gemini:antigravity") {
            if let Some(raw) = decode_go_keyring_secret(&bytes) {
                match extract_antigravity_cli_token(&raw) {
                    TokenLookup::Fresh(tok, p) => return TokenLookup::Fresh(tok, p),
                    TokenLookup::Expired => return TokenLookup::Expired,
                    TokenLookup::Missing(_) => {}
                }
            }
        }
    }

    // TODO(port): macOS/Linux keyring entry ("gemini", "antigravity")
    TokenLookup::Missing(FetchOutcome::Unsupported("Login Google Antigravity tidak ditemukan (jalankan `agy` untuk masuk).".into()))
}

fn extract_antigravity_cli_token(raw: &str) -> TokenLookup {
    let Ok(v) = serde_json::from_str::<Value>(raw) else {
        return TokenLookup::Missing(FetchOutcome::Unsupported("Token Antigravity tidak valid.".into()));
    };
    let tok_obj = v.get("token").unwrap_or(&v);
    let Some(at) = tok_obj.get("access_token").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
        return TokenLookup::Missing(FetchOutcome::Unsupported("Token Antigravity tidak ditemukan.".into()));
    };
    if let Some(exp) = tok_obj.get("expiry").and_then(Value::as_str).and_then(parse_rfc3339_ms) {
        if exp <= now_ms() + 30_000 {
            return TokenLookup::Expired;
        }
    }
    TokenLookup::Fresh(at.to_string(), None)
}

fn antigravity_ua() -> String {
    let os = if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" };
    let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
    format!("antigravity/hub/2.24.0 (aidev_client; os_type={os}; arch={arch}; cl=963137146)")
}

fn fetch_antigravity_acp(retried: bool) -> FetchOutcome {
    let agent = http_agent(HTTP_TIMEOUT);
    let (token, project_id) = match read_antigravity_access_token(&agent) {
        TokenLookup::Fresh(t, p) => (t, p),
        TokenLookup::Expired => {
            if !retried && renew_antigravity_token(&agent) {
                return fetch_antigravity_acp(true);
            }
            return FetchOutcome::Error("Sesi login Antigravity perlu diperbarui — buka `agy` untuk masuk ulang.".into());
        }
        TokenLookup::Missing(outcome) => return outcome,
    };
    let ua = antigravity_ua();
    let payload = match project_id {
        Some(ref p) if !p.is_empty() => serde_json::json!({ "project": p }),
        _ => serde_json::json!({}),
    };
    let endpoints = [
        "https://daily-cloudcode-pa.googleapis.com",
        "https://cloudcode-pa.googleapis.com",
    ];

    let mut windows_map: BTreeMap<String, QuotaWindow> = BTreeMap::new();
    let mut order: Vec<String> = vec![];
    let mut last_status = None;

    for ep in endpoints {
        let req_at = now_ms();
        let url = format!("{ep}/v1internal:retrieveUserQuotaSummary");
        if let Ok(mut r) = agent
            .post(&url)
            .header("Authorization", &format!("Bearer {token}"))
            .header("User-Agent", &ua)
            .send_json(&payload)
        {
            let status = r.status().as_u16();
            last_status = Some(status);
            if (200..300).contains(&status) {
                if let Ok(body) = r.body_mut().read_to_string() {
                    if let Ok(jv) = serde_json::from_str::<Value>(&body) {
                        for w in parse_antigravity_summary(&jv, req_at) {
                            if !windows_map.contains_key(&w.id) {
                                order.push(w.id.clone());
                                windows_map.insert(w.id.clone(), w);
                            }
                        }
                    }
                }
            }
        }
    }

    if windows_map.is_empty() {
        // Fallback ke fetchAvailableModels untuk akun lama
        for ep in endpoints {
            let url = format!("{ep}/v1internal:fetchAvailableModels");
            if let Ok(mut r) = agent
                .post(&url)
                .header("Authorization", &format!("Bearer {token}"))
                .header("User-Agent", &ua)
                .send_json(&payload)
            {
                let status = r.status().as_u16();
                last_status = Some(status);
                if (200..300).contains(&status) {
                    if let Ok(body) = r.body_mut().read_to_string() {
                        if let Ok(jv) = serde_json::from_str::<Value>(&body) {
                            for w in parse_antigravity_models(&jv) {
                                if !windows_map.contains_key(&w.id) {
                                    order.push(w.id.clone());
                                    windows_map.insert(w.id.clone(), w);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let windows: Vec<QuotaWindow> = order.into_iter().filter_map(|id| windows_map.remove(&id)).collect();
    if windows.is_empty() {
        if matches!(last_status, Some(401 | 403)) && !retried && renew_antigravity_token(&agent) {
            return fetch_antigravity_acp(true);
        }
        return match last_status {
            Some(401 | 403) => FetchOutcome::Error("Sesi login Antigravity perlu diperbarui — buka `agy` untuk masuk ulang.".into()),
            Some(s) => FetchOutcome::Error(format!("Antigravity tidak mengembalikan data kuota (HTTP {s}).")),
            None => FetchOutcome::Error("Gagal terhubung ke layanan kuota Antigravity.".into()),
        };
    }
    FetchOutcome::Available(QuotaSnapshot {
        plan: Some("Antigravity".into()),
        windows,
        checked_at_ms: now_ms(),
    })
}

pub fn parse_antigravity_summary(v: &Value, requested_at_ms: i64) -> Vec<QuotaWindow> {
    let mut out = vec![];
    let mut seen = std::collections::HashSet::new();

    let mut groups: Vec<(Option<&str>, &[Value])> = vec![];
    if let Some(arr) = v.get("groups").and_then(Value::as_array) {
        for g in arr {
            if let Some(b) = g.get("buckets").and_then(Value::as_array) {
                if !b.is_empty() {
                    groups.push((g.get("displayName").and_then(Value::as_str), b.as_slice()));
                }
            }
        }
    }
    if groups.is_empty() {
        if let Some(b) = v.get("buckets").and_then(Value::as_array) {
            groups.push((None, b.as_slice()));
        }
    }

    for (group_name, buckets) in groups {
        for b in buckets {
            if b.get("disabled").and_then(Value::as_bool) == Some(true) {
                continue;
            }
            let Some(bid) = b.get("bucketId").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
                continue;
            };
            let Some(rem_frac) = b.get("remainingFraction").and_then(Value::as_f64) else {
                continue;
            };
            if !rem_frac.is_finite() || !seen.insert(bid.to_string()) {
                continue;
            }
            let (family, hint) = if bid.starts_with("gemini-argon-") {
                (group_name.map(str::trim).filter(|s| !s.is_empty()).unwrap_or("Gemini Argon"), Some("argon"))
            } else if bid.starts_with("gemini-carbon-") {
                (group_name.map(str::trim).filter(|s| !s.is_empty()).unwrap_or("Gemini Carbon"), Some("carbon"))
            } else if bid.starts_with("gemini-") {
                ("Gemini", Some("gemini"))
            } else if bid.starts_with("3p-") {
                ("Claude & GPT", Some("3p"))
            } else {
                (group_name.map(str::trim).filter(|s| !s.is_empty()).unwrap_or(bid), None)
            };
            let win_raw = b.get("window").and_then(Value::as_str).unwrap_or("");
            let (win_label, win_mins) = match win_raw {
                "5h" => ("5 jam", Some(5 * 60_i64)),
                "weekly" => ("Mingguan", Some(7 * 24 * 60_i64)),
                _ => (b.get("displayName").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).unwrap_or("Kuota"), None),
            };
            let rem = clamp_pct(rem_frac.clamp(0., 1.) * 100.);
            let used = clamp_pct(100. - rem);
            let mut resets = b.get("resetTime").and_then(Value::as_str).and_then(parse_rfc3339_ms);
            // Bucket yang belum tersentuh (100% sisa) melaporkan reset bergulir penuh; sembunyikan agar tidak membingungkan.
            if let (Some(rt), Some(wm)) = (resets, win_mins) {
                if rem_frac >= 1.0 && b.get("description").is_none() && (rt - requested_at_ms - wm * 60_000).abs() <= 60_000 {
                    resets = None;
                }
            }
            out.push(QuotaWindow {
                id: bid.to_string(),
                label: format!("{family} · {win_label}"),
                remaining_percent: Some(rem),
                used_percent: Some(used),
                detail: None,
                resets_at_ms: resets,
                period_ms: win_mins.map(|m| m * 60_000),
                model_hint: hint.map(String::from),
            });
        }
    }
    out
}

pub fn parse_antigravity_models(v: &Value) -> Vec<QuotaWindow> {
    let Some(models) = v.get("models").and_then(Value::as_object) else {
        return vec![];
    };
    let mut best: BTreeMap<String, QuotaWindow> = BTreeMap::new();
    for (mid, info) in models {
        let prov = info.get("modelProvider").and_then(Value::as_str).unwrap_or("");
        let (family, hint) = if prov == "MODEL_PROVIDER_GOOGLE" || mid.starts_with("gemini-") {
            ("Gemini", "gemini")
        } else if prov == "MODEL_PROVIDER_ANTHROPIC" || mid.starts_with("claude-") {
            ("Claude", "claude")
        } else if prov == "MODEL_PROVIDER_OPENAI" || mid.starts_with("gpt-") {
            ("GPT", "gpt")
        } else {
            continue;
        };
        for (suffix, field, wlabel, period_ms) in [
            ("quota", "quotaInfo", "Kuota", None),
            ("weekly", "weeklyQuotaInfo", "Mingguan", Some(SEVEN_DAYS_MS)),
        ] {
            let Some(q) = info.get(field) else {
                continue;
            };
            let Some(rf) = q.get("remainingFraction").and_then(Value::as_f64).filter(|f| f.is_finite()) else {
                continue;
            };
            let id = format!("{hint}-{suffix}");
            let rem = clamp_pct(rf.clamp(0., 1.) * 100.);
            let used = clamp_pct(100. - rem);
            let resets = q.get("resetTime").and_then(Value::as_str).and_then(parse_rfc3339_ms);
            let cand = QuotaWindow {
                id: id.clone(),
                label: format!("{family} · {wlabel}"),
                remaining_percent: Some(rem),
                used_percent: Some(used),
                detail: None,
                resets_at_ms: resets,
                period_ms,
                model_hint: Some(hint.into()),
            };
            let replace = best.get(&id).is_none_or(|prev| prev.remaining_percent.unwrap_or(100.) > rem);
            if replace {
                best.insert(id, cand);
            }
        }
    }
    best.into_values().collect()
}

// ---------------------------------------------------------------------------
// 4. API Providers & Custom OpenAI-Compatible Endpoints
// ---------------------------------------------------------------------------

fn provider_store(data_dir: &Path) -> ProviderStore {
    ProviderStore::new(&data_dir.join("providers.json"), Box::new(Keychain::new(SERVICE)))
}

fn known_builtin_base_url(provider_id: &str) -> Option<&'static str> {
    match provider_id {
        "openrouter" => Some("https://openrouter.ai/api/v1"),
        "deepseek" => Some("https://api.deepseek.com"),
        "moonshot" | "moonshotai" => Some("https://api.moonshot.ai/v1"),
        "siliconflow" => Some("https://api.siliconflow.cn/v1"),
        _ => None,
    }
}

fn known_builtin_env(provider_id: &str) -> Option<&'static str> {
    match provider_id {
        "openrouter" => Some("OPENROUTER_API_KEY"),
        "deepseek" => Some("DEEPSEEK_API_KEY"),
        "moonshot" | "moonshotai" => Some("MOONSHOT_API_KEY"),
        "siliconflow" => Some("SILICONFLOW_API_KEY"),
        _ => None,
    }
}

fn fetch_api_provider(provider_id: &str, data_dir: &Path) -> FetchOutcome {
    let store = provider_store(data_dir);
    let (providers, _) = store.load();
    let found: Option<Provider> = providers.into_iter().find(|p| p.id == provider_id);

    if let Some(ref p) = found {
        if p.kind == Kind::Local {
            return FetchOutcome::Local;
        }
    }

    let api_key = store
        .api_key(provider_id)
        .ok()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| known_builtin_env(provider_id).and_then(|k| std::env::var(k).ok()).filter(|s| !s.trim().is_empty()));

    let base_url = found
        .as_ref()
        .and_then(|p| p.base_url.clone())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| known_builtin_base_url(provider_id).map(String::from));

    let Some(base) = base_url else {
        return FetchOutcome::Unsupported("Provider ini tidak menyediakan API sisa kuota/saldo.".into());
    };
    let Some(key) = api_key else {
        return FetchOutcome::Unsupported("Kunci API belum tersimpan di Zandor untuk memeriksa kuota.".into());
    };

    let lower_base = base.to_lowercase();
    let agent = http_agent(PROBE_TIMEOUT);

    if provider_id == "openrouter" || lower_base.contains("openrouter.ai") {
        return fetch_openrouter(&agent, &base, &key);
    }
    if provider_id == "deepseek" || lower_base.contains("deepseek.com") {
        return fetch_deepseek(&agent, &key);
    }
    if lower_base.contains("moonshot.ai") || lower_base.contains("moonshot.cn") {
        return fetch_moonshot(&agent, &base, &key);
    }
    if lower_base.contains("siliconflow.") {
        return fetch_siliconflow(&agent, &base, &key);
    }

    fetch_custom_openai_compatible(&agent, &base, &key)
}

fn normalize_v1_and_root(base: &str) -> (String, String) {
    let trimmed = base.trim().trim_end_matches('/');
    let trimmed = trimmed.strip_suffix("/chat/completions").unwrap_or(trimmed).trim_end_matches('/');
    if let Some(root) = trimmed.strip_suffix("/v1") {
        (trimmed.to_string(), root.to_string())
    } else {
        (format!("{trimmed}/v1"), trimmed.to_string())
    }
}

fn origin_of(url: &str) -> String {
    if let Some(scheme_end) = url.find("://") {
        let rest = &url[scheme_end + 3..];
        if let Some(slash) = rest.find('/') {
            return url[..scheme_end + 3 + slash].to_string();
        }
    }
    url.trim_end_matches('/').to_string()
}

fn fetch_openrouter(agent: &ureq::Agent, base: &str, key: &str) -> FetchOutcome {
    let origin = origin_of(base);
    let key_json = get_json(agent, &format!("{origin}/api/v1/key"), key);
    let credits_json = get_json(agent, &format!("{origin}/api/v1/credits"), key);
    let windows = parse_openrouter_usage(key_json.as_ref().ok().map(|(v, _)| v), credits_json.as_ref().ok().map(|(v, _)| v));
    if !windows.is_empty() {
        let plan = key_json
            .as_ref()
            .ok()
            .and_then(|(v, _)| v.pointer("/data/is_free_tier").and_then(Value::as_bool))
            .map(|free| if free { "OpenRouter Free".into() } else { "OpenRouter".into() });
        return FetchOutcome::Available(QuotaSnapshot { plan, windows, checked_at_ms: now_ms() });
    }
    if let Err(e) = key_json {
        return FetchOutcome::Error(e);
    }
    FetchOutcome::Unsupported("OpenRouter tidak mengembalikan data kredit/limit.".into())
}

pub fn parse_openrouter_usage(key_v: Option<&Value>, credits_v: Option<&Value>) -> Vec<QuotaWindow> {
    let mut out = vec![];
    if let Some(d) = key_v.and_then(|v| v.get("data")) {
        let limit = d.get("limit").and_then(Value::as_f64).filter(|&x| x > 0.);
        let rem = d.get("limit_remaining").and_then(Value::as_f64);
        let usage = d.get("usage").and_then(Value::as_f64);
        if let (Some(lim), Some(r)) = (limit, rem) {
            let rem_pct = clamp_pct(r / lim * 100.);
            out.push(QuotaWindow {
                id: "or_key_limit".into(),
                label: "Limit kunci API".into(),
                remaining_percent: Some(rem_pct),
                used_percent: Some(clamp_pct(100. - rem_pct)),
                detail: Some(format!("${:.2} / ${:.2}", r.max(0.), lim)),
                resets_at_ms: None,
                period_ms: None,
                model_hint: None,
            });
        } else if let Some(u) = usage {
            let daily = d.get("usage_daily").and_then(Value::as_f64);
            let detail = match daily {
                Some(dy) => format!("Total ${u:.2} · Hari ini ${dy:.2}"),
                None => format!("Terpakai ${u:.2}"),
            };
            out.push(QuotaWindow {
                id: "or_usage".into(),
                label: "Pemakaian kunci".into(),
                remaining_percent: None,
                used_percent: None,
                detail: Some(detail),
                resets_at_ms: None,
                period_ms: None,
                model_hint: None,
            });
        }
    }
    if let Some(d) = credits_v.and_then(|v| v.get("data")) {
        let total = d.get("total_credits").and_then(Value::as_f64);
        let used = d.get("total_usage").and_then(Value::as_f64);
        if let (Some(t), Some(u)) = (total, used) {
            if t > 0. {
                let rem_usd = (t - u).max(0.);
                let rem_pct = clamp_pct(rem_usd / t * 100.);
                out.insert(
                    0,
                    QuotaWindow {
                        id: "or_credits".into(),
                        label: "Saldo kredit".into(),
                        remaining_percent: Some(rem_pct),
                        used_percent: Some(clamp_pct(100. - rem_pct)),
                        detail: Some(format!("${rem_usd:.2} / ${t:.2}")),
                        resets_at_ms: None,
                        period_ms: None,
                        model_hint: None,
                    },
                );
            }
        }
    }
    out
}

fn fetch_deepseek(agent: &ureq::Agent, key: &str) -> FetchOutcome {
    match get_json(agent, "https://api.deepseek.com/user/balance", key) {
        Ok((v, _)) => {
            let windows = parse_deepseek_balance(&v);
            if windows.is_empty() {
                FetchOutcome::Unsupported("DeepSeek tidak mengembalikan informasi saldo.".into())
            } else {
                FetchOutcome::Available(QuotaSnapshot {
                    plan: Some("DeepSeek API".into()),
                    windows,
                    checked_at_ms: now_ms(),
                })
            }
        }
        Err(e) => FetchOutcome::Error(e),
    }
}

pub fn parse_deepseek_balance(v: &Value) -> Vec<QuotaWindow> {
    let Some(infos) = v.get("balance_infos").and_then(Value::as_array) else {
        return vec![];
    };
    let mut out = vec![];
    for info in infos {
        let cur = info.get("currency").and_then(Value::as_str).unwrap_or("USD");
        let total = info.get("total_balance").and_then(Value::as_str).unwrap_or("");
        if total.is_empty() {
            continue;
        }
        let granted = info.get("granted_balance").and_then(Value::as_str).unwrap_or("0");
        let topped = info.get("topped_up_balance").and_then(Value::as_str).unwrap_or("0");
        let detail = if granted != "0" && granted != "0.00" {
            format!("{cur} {total} (top-up {topped}, bonus {granted})")
        } else {
            format!("{cur} {total}")
        };
        out.push(QuotaWindow {
            id: format!("ds_{cur}"),
            label: format!("Saldo ({cur})"),
            remaining_percent: None,
            used_percent: None,
            detail: Some(detail),
            resets_at_ms: None,
            period_ms: None,
            model_hint: None,
        });
    }
    out
}

fn fetch_moonshot(agent: &ureq::Agent, base: &str, key: &str) -> FetchOutcome {
    let (v1, _) = normalize_v1_and_root(base);
    match get_json(agent, &format!("{v1}/users/me/balance"), key) {
        Ok((v, _)) => {
            if let Some(bal) = v.pointer("/data/available_balance").and_then(Value::as_f64) {
                return FetchOutcome::Available(QuotaSnapshot {
                    plan: Some("Moonshot API".into()),
                    windows: vec![QuotaWindow {
                        id: "moonshot_balance".into(),
                        label: "Saldo tersedia".into(),
                        remaining_percent: None,
                        used_percent: None,
                        detail: Some(format!("${bal:.2}")),
                        resets_at_ms: None,
                        period_ms: None,
                        model_hint: None,
                    }],
                    checked_at_ms: now_ms(),
                });
            }
            FetchOutcome::Unsupported("Moonshot tidak mengembalikan saldo.".into())
        }
        Err(e) => FetchOutcome::Error(e),
    }
}

fn fetch_siliconflow(agent: &ureq::Agent, base: &str, key: &str) -> FetchOutcome {
    let (v1, _) = normalize_v1_and_root(base);
    match get_json(agent, &format!("{v1}/user/info"), key) {
        Ok((v, _)) => {
            let bal = v
                .pointer("/data/totalBalance")
                .or_else(|| v.pointer("/data/balance"))
                .and_then(|x| x.as_str().map(String::from).or_else(|| x.as_f64().map(|f| format!("{f:.2}"))));
            if let Some(b) = bal {
                return FetchOutcome::Available(QuotaSnapshot {
                    plan: Some("SiliconFlow".into()),
                    windows: vec![QuotaWindow {
                        id: "sf_balance".into(),
                        label: "Saldo".into(),
                        remaining_percent: None,
                        used_percent: None,
                        detail: Some(b),
                        resets_at_ms: None,
                        period_ms: None,
                        model_hint: None,
                    }],
                    checked_at_ms: now_ms(),
                });
            }
            FetchOutcome::Unsupported("SiliconFlow tidak mengembalikan saldo.".into())
        }
        Err(e) => FetchOutcome::Error(e),
    }
}

/// Probe endpoint custom OpenAI-compatible (OneAPI, NewAPI, LiteLLM, OpenRouter-style proxy, dan header rate-limit).
fn fetch_custom_openai_compatible(agent: &ureq::Agent, base: &str, key: &str) -> FetchOutcome {
    let (v1, root) = normalize_v1_and_root(base);
    let mut header_windows: Vec<QuotaWindow> = vec![];

    // 1. OneAPI / NewAPI / OpenAI billing subscription + usage
    if let Ok((sub, hdrs)) = get_json(agent, &format!("{v1}/dashboard/billing/subscription"), key) {
        if header_windows.is_empty() {
            header_windows = parse_ratelimit_headers(&hdrs);
        }
        let hard = sub
            .get("hard_limit_usd")
            .or_else(|| sub.get("system_hard_limit_usd"))
            .and_then(Value::as_f64);
        if let Some(lim) = hard.filter(|&x| x > 0.) {
            let today = chrono::Utc::now().date_naive();
            let start = today.format("%Y-%m-01").to_string();
            let end = (today + chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
            let usage_url = format!("{v1}/dashboard/billing/usage?start_date={start}&end_date={end}");
            let used_usd = get_json(agent, &usage_url, key)
                .ok()
                .and_then(|(u, _)| u.get("total_usage").and_then(Value::as_f64))
                .map(|cents| cents / 100.);
            let windows = parse_openai_billing_subscription(lim, used_usd);
            if !windows.is_empty() {
                return FetchOutcome::Available(QuotaSnapshot { plan: None, windows, checked_at_ms: now_ms() });
            }
        }
    }

    // 2. Credit grants (proxy OpenAI kompatibel)
    if let Ok((cg, hdrs)) = get_json(agent, &format!("{v1}/dashboard/billing/credit_grants"), key) {
        if header_windows.is_empty() {
            header_windows = parse_ratelimit_headers(&hdrs);
        }
        let windows = parse_credit_grants(&cg);
        if !windows.is_empty() {
            return FetchOutcome::Available(QuotaSnapshot { plan: None, windows, checked_at_ms: now_ms() });
        }
    }

    // 3. LiteLLM proxy `/key/info`
    if let Ok((ki, hdrs)) = get_json(agent, &format!("{root}/key/info"), key) {
        if header_windows.is_empty() {
            header_windows = parse_ratelimit_headers(&hdrs);
        }
        let windows = parse_litellm_key_info(&ki);
        if !windows.is_empty() {
            return FetchOutcome::Available(QuotaSnapshot { plan: Some("LiteLLM".into()), windows, checked_at_ms: now_ms() });
        }
    }

    // 4. OpenRouter-style `/credits` pada gateway kustom
    if let Ok((cr, hdrs)) = get_json(agent, &format!("{v1}/credits"), key) {
        if header_windows.is_empty() {
            header_windows = parse_ratelimit_headers(&hdrs);
        }
        let windows = parse_openrouter_usage(None, Some(&cr));
        if !windows.is_empty() {
            return FetchOutcome::Available(QuotaSnapshot { plan: None, windows, checked_at_ms: now_ms() });
        }
    }

    // 5. Fallback: baca header x-ratelimit-* dari GET /models (tidak memakan token inferensi)
    if header_windows.is_empty() {
        if let Ok((_, hdrs)) = get_json(agent, &format!("{v1}/models"), key) {
            header_windows = parse_ratelimit_headers(&hdrs);
        }
    }
    if !header_windows.is_empty() {
        return FetchOutcome::Available(QuotaSnapshot {
            plan: None,
            windows: header_windows,
            checked_at_ms: now_ms(),
        });
    }

    FetchOutcome::Unsupported("Endpoint ini tidak menyediakan API sisa kuota atau saldo.".into())
}

pub fn parse_openai_billing_subscription(hard_limit_usd: f64, used_usd: Option<f64>) -> Vec<QuotaWindow> {
    if !hard_limit_usd.is_finite() || hard_limit_usd <= 0. {
        return vec![];
    }
    match used_usd {
        Some(used) if used.is_finite() && used >= 0. => {
            let rem_usd = (hard_limit_usd - used).max(0.);
            let rem_pct = clamp_pct(rem_usd / hard_limit_usd * 100.);
            vec![QuotaWindow {
                id: "openai_billing".into(),
                label: "Kuota kredit".into(),
                remaining_percent: Some(rem_pct),
                used_percent: Some(clamp_pct(100. - rem_pct)),
                detail: Some(format!("${rem_usd:.2} / ${hard_limit_usd:.2}")),
                resets_at_ms: None,
                period_ms: None,
                model_hint: None,
            }]
        }
        _ => vec![QuotaWindow {
            id: "openai_billing_limit".into(),
            label: "Batas kredit".into(),
            remaining_percent: None,
            used_percent: None,
            detail: Some(format!("${hard_limit_usd:.2}")),
            resets_at_ms: None,
            period_ms: None,
            model_hint: None,
        }],
    }
}

pub fn parse_credit_grants(v: &Value) -> Vec<QuotaWindow> {
    let granted = v.get("total_granted").and_then(Value::as_f64);
    let avail = v.get("total_available").and_then(Value::as_f64);
    let used = v.get("total_used").and_then(Value::as_f64);
    let Some(g) = granted.filter(|&x| x > 0.) else {
        return vec![];
    };
    let Some(rem) = avail.or_else(|| used.map(|u| (g - u).max(0.))) else {
        return vec![];
    };
    let rem_pct = clamp_pct(rem / g * 100.);
    vec![QuotaWindow {
        id: "credit_grants".into(),
        label: "Kredit tersedia".into(),
        remaining_percent: Some(rem_pct),
        used_percent: Some(clamp_pct(100. - rem_pct)),
        detail: Some(format!("${:.2} / ${:.2}", rem.max(0.), g)),
        resets_at_ms: None,
        period_ms: None,
        model_hint: None,
    }]
}

pub fn parse_litellm_key_info(v: &Value) -> Vec<QuotaWindow> {
    let info = v.get("info").unwrap_or(v);
    let max_b = info.get("max_budget").and_then(Value::as_f64);
    let spend = info.get("spend").and_then(Value::as_f64);
    match (max_b, spend) {
        (Some(lim), Some(used)) if lim > 0. => {
            let rem = (lim - used).max(0.);
            let rem_pct = clamp_pct(rem / lim * 100.);
            vec![QuotaWindow {
                id: "litellm_budget".into(),
                label: "Anggaran kunci".into(),
                remaining_percent: Some(rem_pct),
                used_percent: Some(clamp_pct(100. - rem_pct)),
                detail: Some(format!("${rem:.2} / ${lim:.2}")),
                resets_at_ms: None,
                period_ms: None,
                model_hint: None,
            }]
        }
        (None, Some(used)) => vec![QuotaWindow {
            id: "litellm_spend".into(),
            label: "Pemakaian kunci".into(),
            remaining_percent: None,
            used_percent: None,
            detail: Some(format!("Terpakai ${used:.2}")),
            resets_at_ms: None,
            period_ms: None,
            model_hint: None,
        }],
        _ => vec![],
    }
}

pub fn parse_ratelimit_headers(headers: &BTreeMap<String, String>) -> Vec<QuotaWindow> {
    let mut out = vec![];
    let get = |k: &str| headers.get(k).and_then(|s| s.trim().parse::<f64>().ok());

    for (id, label, lim_k, rem_k, unit) in [
        ("rl_req", "Batas permintaan", "x-ratelimit-limit-requests", "x-ratelimit-remaining-requests", "req"),
        ("rl_tok", "Batas token", "x-ratelimit-limit-tokens", "x-ratelimit-remaining-tokens", "tok"),
        ("rl_areq", "Batas permintaan", "anthropic-ratelimit-requests-limit", "anthropic-ratelimit-requests-remaining", "req"),
        ("rl_atok", "Batas token", "anthropic-ratelimit-tokens-limit", "anthropic-ratelimit-tokens-remaining", "tok"),
    ] {
        if out.iter().any(|w: &QuotaWindow| w.label == label) {
            continue;
        }
        if let (Some(lim), Some(rem)) = (get(lim_k), get(rem_k)) {
            if lim > 0. {
                let rem_pct = clamp_pct(rem / lim * 100.);
                out.push(QuotaWindow {
                    id: id.into(),
                    label: label.into(),
                    remaining_percent: Some(rem_pct),
                    used_percent: Some(clamp_pct(100. - rem_pct)),
                    detail: Some(format!("{} / {} {unit}", rem.round() as i64, lim.round() as i64)),
                    resets_at_ms: None,
                    period_ms: None,
                    model_hint: None,
                });
            }
        }
    }
    out
}

fn get_json(agent: &ureq::Agent, url: &str, key: &str) -> Result<(Value, BTreeMap<String, String>), String> {
    let mut r = agent
        .get(url)
        .header("Authorization", &format!("Bearer {key}"))
        .call()
        .map_err(|e| format!("Gagal menghubungi endpoint: {e}"))?;
    let status = r.status().as_u16();
    let mut hdrs = BTreeMap::new();
    for (k, v) in r.headers().iter() {
        if let Ok(val) = v.to_str() {
            hdrs.insert(k.as_str().to_lowercase(), val.to_string());
        }
    }
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}"));
    }
    let body = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let json = serde_json::from_str::<Value>(&body).map_err(|_| "Bukan JSON valid".to_string())?;
    Ok((json, hdrs))
}

#[cfg(test)]
mod tests {
    #[test]
    fn ring_windows_pilih_5jam_dan_mingguan_terketat() {
        let w = |id: &str, r: f64| QuotaWindow { id: id.into(), label: id.into(), remaining_percent: Some(r), ..Default::default() };
        let ws = vec![w("weekly_a", 70.), w("five_hour", 40.), w("weekly_b", 20.), w("monthly", 5.)];
        let (inner, outer) = super::ring_windows(&ws);
        assert_eq!(inner.map(|w| w.id.as_str()), Some("five_hour"));
        assert_eq!(outer.map(|w| w.id.as_str()), Some("weekly_b"));
        assert_eq!(super::ring_windows(&[]).0.map(|w| w.id.clone()), None);
    }

    use super::*;
    use serde_json::json;

    #[test]
    fn parse_claude_oauth_windows() {
        let j = json!({
            "five_hour": { "utilization": 28.0, "resets_at": "2026-11-29T18:00:00Z" },
            "seven_day": { "utilization": 15.5, "resets_at": "2026-12-05T00:00:00Z" },
            "limits": [
                { "kind": "weekly_scoped", "percent": 60.0, "resets_at": "2026-12-05T00:00:00Z", "scope": { "model": { "display_name": "Sonnet" } } }
            ],
            "extra_usage": { "is_enabled": true, "used_credits": 250.0, "monthly_limit": 1000.0 }
        });
        let w = parse_claude_usage(&j);
        assert_eq!(w.len(), 4);
        assert_eq!(w[0].id, "five_hour");
        assert_eq!(w[0].remaining_percent, Some(72.0));
        assert_eq!(w[0].period_ms, Some(FIVE_HOURS_MS));
        assert_eq!(w[1].id, "seven_day");
        assert_eq!(w[1].remaining_percent, Some(84.5));
        assert_eq!(w[1].period_ms, Some(SEVEN_DAYS_MS));
        assert_eq!(w[2].label, "Mingguan · Sonnet");
        assert_eq!(w[2].remaining_percent, Some(40.0));
        assert_eq!(w[2].period_ms, Some(SEVEN_DAYS_MS));
        assert_eq!(w[3].id, "extra_usage");
        assert_eq!(w[3].remaining_percent, Some(75.0));
        assert_eq!(w[3].period_ms, None);
        assert_eq!(w[3].detail.as_deref(), Some("$7.50 / $10.00"));
    }

    #[test]
    fn parse_codex_wham_windows() {
        let j = json!({
            "plan_type": "plus",
            "rate_limit": {
                "primary_window": { "used_percent": 61.0, "limit_window_seconds": 18000, "reset_at": 1777429830 },
                "secondary_window": { "used_percent": 23.0, "limit_window_seconds": 604800, "reset_at": 1777959590 }
            }
        });
        let (plan, w) = parse_codex_usage(&j);
        assert_eq!(plan.as_deref(), Some("ChatGPT Plus"));
        assert_eq!(w.len(), 2);
        assert_eq!(w[0].label, "Sesi (5 jam)");
        assert_eq!(w[0].remaining_percent, Some(39.0));
        assert_eq!(w[0].resets_at_ms, Some(1777429830_000));
        assert_eq!(w[0].period_ms, Some(18_000_000));
        assert_eq!(w[1].label, "Mingguan");
        assert_eq!(w[1].remaining_percent, Some(77.0));
        assert_eq!(w[1].period_ms, Some(604_800_000));
    }

    #[test]
    fn parse_antigravity_summary_and_untouched_reset() {
        let now = parse_rfc3339_ms("2026-11-29T12:00:00Z").unwrap();
        let j = json!({
            "groups": [{
                "displayName": "Gemini",
                "buckets": [
                    { "bucketId": "gemini-5h", "window": "5h", "remainingFraction": 1.0, "resetTime": "2026-11-29T17:00:10Z" },
                    { "bucketId": "gemini-weekly", "window": "weekly", "remainingFraction": 0.65, "resetTime": "2026-12-04T12:00:00Z" },
                    { "bucketId": "3p-5h", "window": "5h", "remainingFraction": 0.20, "resetTime": "2026-11-29T15:30:00Z" }
                ]
            }]
        });
        let w = parse_antigravity_summary(&j, now);
        assert_eq!(w.len(), 3);
        assert_eq!(w[0].remaining_percent, Some(100.0));
        assert_eq!(w[0].resets_at_ms, None); // untouched rolling reset suppressed
        assert_eq!(w[0].period_ms, Some(FIVE_HOURS_MS));
        assert_eq!(w[1].remaining_percent, Some(65.0));
        assert!(w[1].resets_at_ms.is_some());
        assert_eq!(w[1].period_ms, Some(SEVEN_DAYS_MS));
        assert_eq!(w[2].label, "Claude & GPT · 5 jam");
        assert_eq!(w[2].remaining_percent, Some(20.0));
        assert_eq!(w[2].period_ms, Some(FIVE_HOURS_MS));

        // Memilih jendela sesuai model aktif: gemini memilih gemini-weekly (65%), bukan 3p (20%)
        let p_gem = pick_primary_window(&w, Some("gemini-3-pro")).unwrap();
        assert_eq!(p_gem.id, "gemini-weekly");
        let p_claude = pick_primary_window(&w, Some("claude-sonnet-4")).unwrap();
        assert_eq!(p_claude.id, "3p-5h");

        // Partisi & urutan: 5 jam di atas Mingguan, 3p terpisah ke "lainnya"
        let (act, oth) = partition_windows_for_model(&w, Some("gemini-4-neon"));
        assert_eq!(act.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), vec!["gemini-5h", "gemini-weekly"]);
        assert_eq!(oth.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), vec!["3p-5h"]);
    }

    #[test]
    fn decode_go_keyring_variants() {
        use base64::Engine;
        let raw = r#"{"token":{"access_token":"abc"}}"#;
        assert_eq!(decode_go_keyring_secret(raw.as_bytes()).as_deref(), Some(raw));
        let b64 = format!("go-keyring-base64:{}", base64::engine::general_purpose::STANDARD.encode(raw));
        assert_eq!(decode_go_keyring_secret(b64.as_bytes()).as_deref(), Some(raw));
        let hex: String = raw.bytes().map(|b| format!("{b:02x}")).collect();
        let enc = format!("go-keyring-encoded:{hex}");
        assert_eq!(decode_go_keyring_secret(enc.as_bytes()).as_deref(), Some(raw));
    }

    #[test]
    fn parse_custom_openai_and_openrouter() {
        let or = parse_openrouter_usage(
            Some(&json!({"data": {"limit": 20.0, "limit_remaining": 15.0, "usage": 5.0}})),
            Some(&json!({"data": {"total_credits": 50.0, "total_usage": 10.0}})),
        );
        assert_eq!(or[0].id, "or_credits");
        assert_eq!(or[0].remaining_percent, Some(80.0));
        assert_eq!(or[1].id, "or_key_limit");
        assert_eq!(or[1].remaining_percent, Some(75.0));

        let ds = parse_deepseek_balance(&json!({"balance_infos": [{"currency": "USD", "total_balance": "12.50", "granted_balance": "0.00", "topped_up_balance": "12.50"}]}));
        assert_eq!(ds[0].detail.as_deref(), Some("USD 12.50"));

        let sub = parse_openai_billing_subscription(100.0, Some(25.0));
        assert_eq!(sub[0].remaining_percent, Some(75.0));
        assert_eq!(sub[0].detail.as_deref(), Some("$75.00 / $100.00"));

        let cg = parse_credit_grants(&json!({"total_granted": 50.0, "total_used": 10.0, "total_available": 40.0}));
        assert_eq!(cg[0].remaining_percent, Some(80.0));

        let ll = parse_litellm_key_info(&json!({"info": {"max_budget": 10.0, "spend": 2.0}}));
        assert_eq!(ll[0].remaining_percent, Some(80.0));

        let mut hdrs = BTreeMap::new();
        hdrs.insert("x-ratelimit-limit-requests".into(), "100".into());
        hdrs.insert("x-ratelimit-remaining-requests".into(), "40".into());
        let rl = parse_ratelimit_headers(&hdrs);
        assert_eq!(rl[0].remaining_percent, Some(40.0));
        assert_eq!(rl[0].detail.as_deref(), Some("40 / 100 req"));
    }

    #[test]
    fn format_waktu_reset() {
        let now = 1_700_000_000_000_i64;
        assert_eq!(format_reset(now + 30_000, now, true), "segera");
        let w = |id: &str, rem: f64, reset: Option<i64>| QuotaWindow { id: id.into(), label: id.into(), remaining_percent: Some(rem), used_percent: None, detail: None, resets_at_ms: reset, period_ms: None, model_hint: None };
        let ws = vec![w("5h", 0.0, Some(now + 3_600_000)), w("7d", 40.0, Some(now + 86_400_000))];
        assert_eq!(exhausted_window(&ws, None, now).map(|x| x.id.as_str()), Some("5h"));
        assert!(exhausted_window(&[w("5h", 0.0, Some(now - 1))], None, now).is_none());
        assert!(exhausted_window(&[w("5h", 12.0, None)], None, now).is_none());
        assert_eq!(format_reset(now + 45 * 60_000, now, true), "45m");
        assert_eq!(format_reset(now + (2 * 60 + 15) * 60_000, now, true), "2j 15m");
        assert_eq!(format_reset(now + (2 * 60 + 15) * 60_000, now, false), "2h 15m");
        assert_eq!(format_reset(now + (26 * 60) * 60_000, now, true), "1 hr 2j");
        assert_eq!(format_reset(now + (26 * 60) * 60_000, now, false), "1d 2h");
    }

    #[test]
    fn daftar_provider_batas_dedupe_urutan_dan_penyaringan() {
        let detected_acp = vec!["acp-antigravity".into(), "acp-claude".into()];
        let connected_engine = vec![
            "anthropic".into(),   // tidak punya pembaca & tidak ada di ledger -> abaikan
            "openai".into(),      // tidak punya pembaca & tidak ada di ledger -> abaikan
            "openrouter".into(),  // didukung pembaca builtin -> masuk
            "deepseek".into(),    // didukung pembaca builtin -> masuk
            "opencode".into(),    // tidak punya pembaca -> hanya masuk bila ada di ledger
        ];
        let configured = vec![
            ConfiguredProviderInfo { id: "ollama".into(), kind: Kind::Local, has_base_url: true }, // lokal belum dipakai -> abaikan
            ConfiguredProviderInfo { id: "proxy-kantor".into(), kind: Kind::Custom, has_base_url: true }, // custom ber-URL -> masuk
            ConfiguredProviderInfo { id: "custom-kosong".into(), kind: Kind::Custom, has_base_url: false }, // tanpa URL -> abaikan
            ConfiguredProviderInfo { id: "google".into(), kind: Kind::Builtin, has_base_url: false }, // builtin tanpa pembaca -> abaikan
            ConfiguredProviderInfo { id: "moonshot".into(), kind: Kind::Builtin, has_base_url: false }, // builtin didukung -> masuk
        ];
        let ledger = vec![
            "opencode".into(),       // pernah dipakai di ledger -> masuk
            "acp-claude".into(),     // duplikat dari detected_acp -> dedupe
            "acp-codex".into(),      // pernah dipakai walau tidak terdeteksi sekarang -> masuk di kelompok ACP
            "deepseek".into(),       // duplikat -> dedupe
            "ollama".into(),         // lokal yang pernah dipakai -> masuk
        ];

        let res = collect_limit_providers(&detected_acp, &connected_engine, &configured, &ledger);
        assert_eq!(
            res,
            vec![
                "acp-claude",
                "acp-codex",
                "acp-antigravity",
                "deepseek",
                "moonshot",
                "ollama",
                "opencode",
                "openrouter",
                "proxy-kantor",
            ]
        );
    }

    #[test]
    fn fraksi_waktu_berlalu_dan_periode_jendela_kuota() {
        let now = 1_700_000_000_000_i64;
        let mk = |resets_at_ms: Option<i64>, period_ms: Option<i64>| QuotaWindow {
            id: "w".into(),
            label: "Sesi (5 jam)".into(),
            remaining_percent: Some(50.0),
            used_percent: Some(50.0),
            detail: None,
            resets_at_ms,
            period_ms,
            model_hint: None,
        };

        // Baru mulai (sisa 1 penuh periode) -> 0.0
        assert!((elapsed_fraction(&mk(Some(now + FIVE_HOURS_MS), Some(FIVE_HOURS_MS)), now).unwrap() - 0.0).abs() < 1e-9);
        // Setengah periode berlalu -> 0.5
        assert!((elapsed_fraction(&mk(Some(now + FIVE_HOURS_MS / 2), Some(FIVE_HOURS_MS)), now).unwrap() - 0.5).abs() < 1e-9);
        // 75% berlalu (sisa 25%) -> 0.75
        assert!((elapsed_fraction(&mk(Some(now + FIVE_HOURS_MS / 4), Some(FIVE_HOURS_MS)), now).unwrap() - 0.75).abs() < 1e-9);
        // Tepat waktu reset -> 1.0
        assert!((elapsed_fraction(&mk(Some(now), Some(FIVE_HOURS_MS)), now).unwrap() - 1.0).abs() < 1e-9);
        // Sudah melewati reset -> clamp 1.0
        assert_eq!(elapsed_fraction(&mk(Some(now - 60_000), Some(FIVE_HOURS_MS)), now), Some(1.0));
        // Reset lebih jauh dari 1 periode -> clamp 0.0
        assert_eq!(elapsed_fraction(&mk(Some(now + FIVE_HOURS_MS * 2), Some(FIVE_HOURS_MS)), now), Some(0.0));
        // Tanpa resets_at_ms atau tanpa period_ms atau period <= 0 -> None
        assert_eq!(elapsed_fraction(&mk(None, Some(FIVE_HOURS_MS)), now), None);
        assert_eq!(elapsed_fraction(&mk(Some(now + 1000), None), now), None);
        assert_eq!(elapsed_fraction(&mk(Some(now + 1000), Some(0)), now), None);
        assert_eq!(elapsed_fraction(&mk(Some(now + 1000), Some(-100)), now), None);

        // Saldo/kredit tidak menebak period_ms (harus None)
        let or = parse_openrouter_usage(
            Some(&json!({"data": {"limit": 20.0, "limit_remaining": 15.0}})),
            Some(&json!({"data": {"total_credits": 50.0, "total_usage": 10.0}})),
        );
        assert!(or.iter().all(|w| w.period_ms.is_none()));
        let ds = parse_deepseek_balance(&json!({"balance_infos": [{"currency": "USD", "total_balance": "10.00"}]}));
        assert!(ds.iter().all(|w| w.period_ms.is_none()));

        // Antigravity fallback models: weekly diketahui (7 hari), quota umum tidak diketahui (None)
        let agm = parse_antigravity_models(&json!({
            "models": {
                "gemini-3-pro": {
                    "modelProvider": "MODEL_PROVIDER_GOOGLE",
                    "quotaInfo": { "remainingFraction": 0.8, "resetTime": "2026-11-29T18:00:00Z" },
                    "weeklyQuotaInfo": { "remainingFraction": 0.6, "resetTime": "2026-12-05T00:00:00Z" }
                }
            }
        }));
        let q_gen = agm.iter().find(|w| w.id == "gemini-quota").unwrap();
        let q_wk = agm.iter().find(|w| w.id == "gemini-weekly").unwrap();
        assert_eq!(q_gen.period_ms, None);
        assert_eq!(q_wk.period_ms, Some(SEVEN_DAYS_MS));
    }
}
