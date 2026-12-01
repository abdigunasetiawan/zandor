//! Harga model API (USD per 1 juta token), pencocokan model ACP ke katalog resmi, estimasi biaya,
//! dan perhitungan penghematan cache.
//!
//! Prinsip jujur (ADR-018): harga hanya diambil dari katalog engine (`/provider` dan `/config/providers`)
//! lalu di-cache ke `<app_data>/usage/prices.json`. Model tanpa harga di katalog atau tidak cocok
//! mengembalikan `None` (bukan 0).
#![allow(dead_code)]
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// Harga satu model dalam USD per 1 juta token.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPrice {
    /// Tarif token masukan non-cache (USD / 1 juta token).
    pub input: f64,
    /// Tarif token keluaran & reasoning (USD / 1 juta token).
    pub output: f64,
    /// Tarif pembacaan cache (USD / 1 juta token), bila disediakan provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_read: Option<f64>,
    /// Tarif penulisan cache (USD / 1 juta token), bila disediakan provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_write: Option<f64>,
}

/// Rincian jumlah token per komponen untuk perhitungan estimasi biaya.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TokenBreakdown {
    pub input_uncached: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub output: f64,
    pub reasoning: f64,
}

/// Rincian estimasi biaya (USD) per jenis token.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CostBreakdown {
    pub input: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub output: f64,
    pub total: f64,
}

fn non_neg(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite() && *x >= 0.0)
}

fn pos(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite() && *x > 0.0)
}

/// Parse objek `cost` model dari katalog engine (`/provider` atau `/config/providers`).
///
/// Mendukung dua bentuk yang digunakan OpenCode / models.dev:
/// 1. Objek OpenCode SDK v2: `{ input, output, cache: { read, write } }`
/// 2. Objek models.dev v1: `{ input, output, cache_read, cache_write }` (atau camelCase)
/// 3. Array tier OpenCode terbaru: `[{ input, output, cache: { read, write }, tier? }]` (memilih tier dasar).
///
/// Mengembalikan `None` bila objek tidak memuat tarif positif (`input == 0 && output == 0`, mis. model lokal,
/// custom tanpa harga, atau model gratis) agar tetap jujur sebagai "tanpa harga" untuk estimasi.
pub fn parse_model_price(raw: &Value) -> Option<ModelPrice> {
    let target = match raw {
        Value::Object(_) => raw,
        Value::Array(arr) => arr
            .iter()
            .find(|item| item.is_object() && item.get("tier").is_none_or(Value::is_null))
            .or_else(|| arr.iter().find(|item| item.is_object()))?,
        _ => return None,
    };
    let obj = target.as_object()?;
    let input = non_neg(obj.get("input"));
    let output = non_neg(obj.get("output"));
    let (input, output) = match (input, output) {
        (Some(i), Some(o)) => (i, o),
        (Some(i), None) => (i, 0.0),
        (None, Some(o)) => (0.0, o),
        (None, None) => return None,
    };
    let cache = obj.get("cache").and_then(Value::as_object);
    let cache_read = cache
        .and_then(|c| pos(c.get("read")))
        .or_else(|| pos(obj.get("cache_read")))
        .or_else(|| pos(obj.get("cacheRead")));
    let cache_write = cache
        .and_then(|c| pos(c.get("write")))
        .or_else(|| pos(obj.get("cache_write")))
        .or_else(|| pos(obj.get("cacheWrite")));
    if input <= 0.0 && output <= 0.0 && cache_read.is_none() && cache_write.is_none() {
        return None;
    }
    Some(ModelPrice { input, output, cache_read, cache_write })
}

/// Harga satu model dari katalog. Harga 0/0 biasanya berarti "tidak diketahui" (provider kustom) sehingga
/// `parse_model_price` menolaknya; pengecualian: model yang id-nya menandakan gratis (`free`, mis.
/// `deepseek-v4.1-flash-free`) diberi harga nol agar tampil $0, bukan "Tanpa harga".
pub fn model_price(model_id: &str, cost: Option<&Value>) -> Option<ModelPrice> {
    cost.and_then(parse_model_price).or_else(|| is_free_model_id(model_id).then(|| ModelPrice { input: 0.0, output: 0.0, cache_read: None, cache_write: None }))
}

fn is_free_model_id(model_id: &str) -> bool {
    let m = model_id.to_ascii_lowercase();
    m.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "free")
}

/// Alias keluarga Claude Code (`haiku`, `sonnet`, `opus`) → kunci versi terbaru keluarga itu di katalog Anthropic
/// (`claude-<keluarga>-<angka>[-<angka>]`, tanpa sufiks tanggal/`-fast`).
fn latest_claude_family<'a>(entries: &'a BTreeMap<String, ModelPrice>, family: &str) -> Option<&'a ModelPrice> {
    let prefix = format!("anthropic/claude-{family}-");
    entries
        .range(prefix.clone()..)
        .take_while(|(k, _)| k.starts_with(&prefix))
        .filter_map(|(k, p)| {
            let rest = &k[prefix.len()..];
            let nums: Vec<u32> = rest.split('-').map(|x| x.parse::<u32>().ok()).collect::<Option<Vec<_>>>()?;
            (!nums.is_empty() && nums.len() <= 2 && nums[0] < 1000).then_some((nums, p))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, p)| p)
}

/// Ekstrak peta harga `"provider_id/model_id"` (huruf kecil) dari array provider JSON
/// (format `/config/providers` field `providers` maupun `/provider` field `all`).
pub fn parse_providers_prices(providers: &[Value]) -> BTreeMap<String, ModelPrice> {
    let mut out = BTreeMap::new();
    for p in providers {
        let Some(pid) = p.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else { continue };
        let pid_lower = pid.to_ascii_lowercase();
        let Some(models) = p.get("models").and_then(Value::as_object) else { continue };
        for (key, m) in models {
            let mid = m.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(key);
            if let Some(price) = model_price(mid, m.get("cost")) {
                out.insert(format!("{pid_lower}/{}", mid.to_ascii_lowercase()), price);
            }
        }
    }
    out
}

/// Buku harga model di memori + persistensi ringan ke `<app_data>/usage/prices.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PriceBook {
    pub version: u32,
    pub updated_at_ms: i64,
    /// Peta `"provider_id/model_id"` (huruf kecil) → `ModelPrice`.
    pub entries: BTreeMap<String, ModelPrice>,
}

const PRICE_BOOK_VERSION: u32 = 1;

impl PriceBook {
    pub fn new() -> Self {
        Self { version: PRICE_BOOK_VERSION, updated_at_ms: 0, entries: BTreeMap::new() }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Tambahkan atau perbarui satu entri harga.
    pub fn insert(&mut self, provider_id: &str, model_id: &str, price: ModelPrice) {
        if provider_id.trim().is_empty() || model_id.trim().is_empty() {
            return;
        }
        self.entries.insert(
            format!("{}/{}", provider_id.trim().to_ascii_lowercase(), model_id.trim().to_ascii_lowercase()),
            price,
        );
    }

    /// Gabungkan buku harga lain ke buku ini (entri dari `other` menimpa yang lama).
    pub fn merge(&mut self, other: PriceBook) {
        self.entries.extend(other.entries);
        if other.updated_at_ms > self.updated_at_ms {
            self.updated_at_ms = other.updated_at_ms;
        }
        self.version = PRICE_BOOK_VERSION;
    }

    /// Bangun `PriceBook` dari daftar `ModelOption` hasil `EngineApi::list_models`.
    pub fn from_models(models: &[super::engine::ModelOption], updated_at_ms: i64) -> Self {
        let mut book = Self { version: PRICE_BOOK_VERSION, updated_at_ms, entries: BTreeMap::new() };
        for m in models {
            if let Some(p) = &m.price {
                book.insert(&m.provider_id, &m.model_id, p.clone());
            }
        }
        book
    }

    /// Muat dari berkas JSON. Bila berkas tidak ada atau rusak, mengembalikan `PriceBook` kosong.
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::new();
        };
        let mut book: Self = serde_json::from_str(&text).unwrap_or_else(|_| Self::new());
        book.version = PRICE_BOOK_VERSION;
        book
    }

    /// Simpan atomik ke berkas JSON (`*.json.tmp` → `rename`).
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("gagal membuat folder {}: {e}", parent.display()))?;
        }
        let body = serde_json::to_string_pretty(self).map_err(|e| format!("gagal serialisasi prices.json: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, body).map_err(|e| format!("gagal menulis {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("gagal memindah {} -> {}: {e}", tmp.display(), path.display()))
    }

    /// Cari harga untuk `(provider_id, model_id)`.
    ///
    /// Urutan pencarian:
    /// 1. Cocok persis `(provider_id, model_id)` (tak peka kapital).
    /// 2. Bila provider adalah agent ACP (`acp-claude`, `acp-codex`, `acp-antigravity`, `acp-gemini`),
    ///    cocokkan ke provider API resmi padanannya (`anthropic`, `openai`, `google`) lewat normalisasi nama model.
    /// 3. Cocokkan bentuk kanonik pada provider yang sama (menghapus sufiks tanggal/varian seperti `-20250929`, `-thinking`, `:free`).
    /// 4. Fallback lintas provider resmi utama untuk model router/agregator (mis. `openrouter`, `acp-antigravity` 3P)
    ///    bila kunci kanonik cocok persis.
    /// 5. Bila tidak cocok → `None`.
    pub fn resolve(&self, provider_id: &str, model_id: &str) -> Option<&ModelPrice> {
        let pid = provider_id.trim().to_ascii_lowercase();
        let mid = model_id.trim().to_ascii_lowercase();
        if mid.is_empty() {
            return None;
        }

        // 1. Cocok persis (provider/model)
        if !pid.is_empty() {
            let exact = format!("{pid}/{mid}");
            if let Some(p) = self.entries.get(&exact) {
                return Some(p);
            }
        }

        // 2. Provider kandidat sesuai sumber
        let candidates = candidate_providers(&pid, &mid);
        let target_canon = canonical_model_key(&pid, &mid);
        if target_canon.is_empty() {
            return None;
        }

        // 2a. Cocok langsung nama model ternormalisasi pada provider kandidat
        let stripped = strip_provider_prefix(&mid);
        // Alias Claude Code (`haiku`/`sonnet`/`opus`) → versi terbaru keluarganya.
        if candidates.contains(&"anthropic")
            && matches!(stripped, "haiku" | "sonnet" | "opus")
            && let Some(p) = latest_claude_family(&self.entries, stripped)
        {
            return Some(p);
        }
        for cand in &candidates {
            if let Some(p) = self.entries.get(&format!("{cand}/{stripped}")) {
                return Some(p);
            }
            if let Some(p) = self.entries.get(&format!("{cand}/{target_canon}")) {
                return Some(p);
            }
        }

        // 2b. Cocok bentuk kanonik pada provider kandidat (menangani perbedaan titik vs strip & sufiks tanggal)
        for cand in &candidates {
            if let Some(p) = self.find_canonical_in_provider(cand, &target_canon) {
                return Some(p);
            }
        }

        // 3. Bila model_id mengandung awalan provider eksplisit (mis. openrouter: "anthropic/claude-sonnet-4-5")
        if let Some((embedded_prov, embedded_model)) = mid.split_once('/') {
            let em_canon = canonical_model_key(embedded_prov, embedded_model);
            if !em_canon.is_empty() {
                if let Some(p) = self.entries.get(&format!("{embedded_prov}/{embedded_model}")) {
                    return Some(p);
                }
                if let Some(p) = self.find_canonical_in_provider(embedded_prov, &em_canon) {
                    return Some(p);
                }
            }
        }

        None
    }

    fn find_canonical_in_provider(&self, provider: &str, target_canon: &str) -> Option<&ModelPrice> {
        let prefix = format!("{provider}/");
        // Prioritaskan entri terpendek yang cocok kanonik (biasanya alias resmi tanpa sufiks tanggal)
        let mut best: Option<(&str, &ModelPrice)> = None;
        for (k, price) in self.entries.range(prefix.clone()..) {
            let Some(entry_mid) = k.strip_prefix(&prefix) else { break };
            if canonical_model_key(provider, entry_mid) == target_canon {
                match best {
                    None => best = Some((entry_mid, price)),
                    Some((prev_mid, _)) if entry_mid.len() < prev_mid.len() => best = Some((entry_mid, price)),
                    _ => {}
                }
            }
        }
        best.map(|(_, p)| p)
    }
}

/// Provider API resmi kandidat yang dicoba untuk `(provider_id, model_id)`.
fn candidate_providers(pid: &str, mid: &str) -> Vec<&'static str> {
    match pid {
        "acp-claude" | "claude" => vec!["anthropic"],
        "acp-codex" | "codex" => vec!["openai"],
        "acp-antigravity" | "acp-gemini" | "antigravity" => {
            // Antigravity melayani Gemini maupun model pihak ketiga (Claude, GPT).
            let stripped = strip_provider_prefix(mid);
            if stripped.contains("claude") || stripped.starts_with("sonnet") || stripped.starts_with("opus") || stripped.starts_with("haiku") {
                vec!["anthropic", "google", "openai"]
            } else if stripped.starts_with("gpt") || stripped.starts_with("o1") || stripped.starts_with("o3") || stripped.starts_with("o4") || stripped.contains("codex") {
                vec!["openai", "google", "anthropic"]
            } else {
                vec!["google", "anthropic", "openai"]
            }
        }
        "anthropic" => vec!["anthropic"],
        "openai" => vec!["openai"],
        "google" | "google-vertex" | "gemini" => vec!["google"],
        "deepseek" => vec!["deepseek"],
        "xai" => vec!["xai"],
        "mistral" => vec!["mistral"],
        _ => {
            // Untuk provider agregator / custom (mis. openrouter, opencode) bila exact match gagal,
            // coba provider resmi yang terdeteksi dari nama modelnya.
            let stripped = strip_provider_prefix(mid);
            if stripped.starts_with("claude") {
                vec!["anthropic"]
            } else if stripped.starts_with("gpt-") || stripped.starts_with("o1") || stripped.starts_with("o3") || stripped.starts_with("o4") {
                vec!["openai"]
            } else if stripped.starts_with("gemini-") {
                vec!["google"]
            } else if stripped.starts_with("deepseek") {
                vec!["deepseek"]
            } else {
                vec![]
            }
        }
    }
}

fn strip_provider_prefix(s: &str) -> &str {
    s.rsplit('/').next().unwrap_or(s)
}

/// Normalisasi nama model ke kunci kanonik yang deterministik untuk pencocokan harga:
/// - huruf kecil, buang awalan provider (`anthropic/...`, `models/...`)
/// - buang sufiks varian/mode (`:thinking`, `-thinking`, `-preview`, `-latest`, `-high`, `[1m]`, dll.)
/// - buang sufiks tanggal (`-YYYYMMDD`, `-YYYY-MM-DD`, `-MM-DD`, `@YYYYMMDD`)
/// - samakan pemisah versi `.` dan `-` (mis. `4.5` → `4-5`)
/// - samakan urutan Claude (`claude-3-5-sonnet` / `claude-3.5-sonnet` / `claude-sonnet-3-5` → `claude-sonnet-3-5`,
///   `claude-sonnet-4-0` → `claude-sonnet-4`).
///
/// Mengembalikan string kosong untuk alias generik tanpa model spesifik (`default`, `auto`).
pub fn canonical_model_key(provider_id: &str, model_id: &str) -> String {
    let mut s = strip_provider_prefix(model_id.trim()).to_ascii_lowercase();
    if matches!(s.as_str(), "" | "default" | "auto" | "none") {
        return String::new();
    }

    // Hapus keterangan dalam kurung / kurung siku di akhir, mis. "[1m]", "(thinking)", "(high)"
    loop {
        let trimmed = s.trim_end();
        if let Some(i) = trimmed.rfind('[') && trimmed.ends_with(']') {
            s = trimmed[..i].trim_end().to_string();
            continue;
        }
        if let Some(i) = trimmed.rfind('(') && trimmed.ends_with(')') {
            s = trimmed[..i].trim_end().to_string();
            continue;
        }
        break;
    }

    // Ganti spasi & garis bawah dengan strip
    s = s.replace([' ', '_'], "-");

    // Hapus sufiks varian/tanggal berulang dari belakang
    const SUFFIXES: &[&str] = &[
        ":thinking",
        "-thinking",
        ":extended",
        "-extended",
        ":free",
        "-free",
        ":exacto",
        ":nitro",
        ":floor",
        "@latest",
        "-latest",
        "-preview",
        "-experimental",
        "-exp",
        "-xhigh",
        "-high",
        "-medium",
        "-low",
        "-max",
        "-minimal",
        "-fast",
    ];
    loop {
        let before = s.clone();
        for suf in SUFFIXES {
            if let Some(rest) = s.strip_suffix(suf) {
                s = rest.to_string();
            }
        }
        // Tanggal @YYYYMMDD atau -YYYYMMDD (8 digit)
        if let Some(rest) = strip_date_suffix(&s) {
            s = rest.to_string();
        }
        if s == before {
            break;
        }
    }

    // Normalisasi titik di antara angka atau di pemisah versi: `4.5` -> `4-5`
    let mut norm = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c == '.' {
            let prev_digit = i > 0 && chars[i - 1].is_ascii_digit();
            let next_digit = i + 1 < chars.len() && chars[i + 1].is_ascii_digit();
            if prev_digit && next_digit {
                norm.push('-');
                continue;
            }
        }
        norm.push(c);
    }

    // Alias pendek khusus Claude Code (mis. "sonnet-4-5" -> "claude-sonnet-4-5")
    let pid_lower = provider_id.trim().to_ascii_lowercase();
    if (pid_lower == "acp-claude" || pid_lower == "anthropic")
        && (norm.starts_with("sonnet-") || norm.starts_with("opus-") || norm.starts_with("haiku-"))
    {
        norm = format!("claude-{norm}");
    }

    // Normalisasi urutan keluarga & versi Claude:
    // `claude-3-5-sonnet` / `claude-4-5-sonnet` / `claude-sonnet-4-0` -> `claude-sonnet-3-5` / `claude-sonnet-4-5` / `claude-sonnet-4`
    if let Some(rest) = norm.strip_prefix("claude-") {
        let parts: Vec<&str> = rest.split('-').filter(|p| !p.is_empty()).collect();
        if let Some(canonical_claude) = normalize_claude_parts(&parts) {
            return canonical_claude;
        }
    }

    norm.trim_matches('-').to_string()
}

fn strip_date_suffix(s: &str) -> Option<&str> {
    let b = s.as_bytes();
    // -YYYY-MM-DD (11 byte)
    if b.len() > 11
        && b[b.len() - 11] == b'-'
        && b[b.len() - 10..b.len() - 6].iter().all(u8::is_ascii_digit)
        && b[b.len() - 6] == b'-'
        && b[b.len() - 5..b.len() - 3].iter().all(u8::is_ascii_digit)
        && b[b.len() - 3] == b'-'
        && b[b.len() - 2..].iter().all(u8::is_ascii_digit)
    {
        return Some(&s[..b.len() - 11]);
    }
    // -YYYYMMDD atau @YYYYMMDD (9 byte)
    if b.len() > 9
        && (b[b.len() - 9] == b'-' || b[b.len() - 9] == b'@')
        && b[b.len() - 8..].iter().all(u8::is_ascii_digit)
    {
        return Some(&s[..b.len() - 9]);
    }
    // -MM-DD (6 byte, mis. gemini-2.5-pro-preview-06-05 setelah -preview atau sebelum)
    if b.len() > 6
        && b[b.len() - 6] == b'-'
        && b[b.len() - 5..b.len() - 3].iter().all(u8::is_ascii_digit)
        && b[b.len() - 3] == b'-'
        && b[b.len() - 2..].iter().all(u8::is_ascii_digit)
    {
        let mm: u32 = s[b.len() - 5..b.len() - 3].parse().unwrap_or(0);
        let dd: u32 = s[b.len() - 2..].parse().unwrap_or(0);
        if (1..=12).contains(&mm) && (1..=31).contains(&dd) {
            return Some(&s[..b.len() - 6]);
        }
    }
    // -MMDD (5 byte, mis. gemini-2.5-flash-0520)
    if b.len() > 5
        && b[b.len() - 5] == b'-'
        && b[b.len() - 4..].iter().all(u8::is_ascii_digit)
    {
        let mm: u32 = s[b.len() - 4..b.len() - 2].parse().unwrap_or(0);
        let dd: u32 = s[b.len() - 2..].parse().unwrap_or(0);
        if (1..=12).contains(&mm) && (1..=31).contains(&dd) {
            return Some(&s[..b.len() - 5]);
        }
    }
    None
}

fn normalize_claude_parts(parts: &[&str]) -> Option<String> {
    let is_family = |p: &str| matches!(p, "sonnet" | "opus" | "haiku");
    let is_num = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());

    let (family, nums): (&str, Vec<&str>) = match parts {
        // claude-sonnet-4, claude-sonnet-4-5, claude-sonnet-4-0
        [fam, rest @ ..] if is_family(fam) && !rest.is_empty() && rest.iter().all(|p| is_num(p)) => (*fam, rest.to_vec()),
        // claude-3-5-sonnet, claude-4-5-sonnet, claude-4-sonnet
        [rest @ .., fam] if is_family(fam) && !rest.is_empty() && rest.iter().all(|p| is_num(p)) => (*fam, rest.to_vec()),
        _ => return None,
    };

    // Buang minor ".0" di belakang (mis. `4-0` → `4`) agar `claude-sonnet-4-0` cocok dengan `claude-sonnet-4`
    let mut trimmed = nums;
    while trimmed.len() > 1 && trimmed.last() == Some(&"0") {
        trimmed.pop();
    }
    Some(format!("claude-{family}-{}", trimmed.join("-")))
}

/// Hitung rincian estimasi biaya (USD) per jenis token.
///
/// Konvensi tarif:
/// - `input_uncached` memakai `price.input`
/// - `cache_read` memakai `price.cache_read` bila ada, else `price.input`
/// - `cache_write` memakai `price.cache_write` bila ada, else `price.input`
/// - `output + reasoning` memakai `price.output` (mengikuti penagihan API & OpenCode)
pub fn estimate_cost_breakdown(price: &ModelPrice, tokens: TokenBreakdown) -> CostBreakdown {
    let f = |v: f64| if v.is_finite() && v > 0.0 { v } else { 0.0 };
    let input = f(tokens.input_uncached) * f(price.input) / 1_000_000.0;
    let cr_rate = price.cache_read.map(f).unwrap_or_else(|| f(price.input));
    let cw_rate = price.cache_write.map(f).unwrap_or_else(|| f(price.input));
    let cache_read = f(tokens.cache_read) * cr_rate / 1_000_000.0;
    let cache_write = f(tokens.cache_write) * cw_rate / 1_000_000.0;
    let output = (f(tokens.output) + f(tokens.reasoning)) * f(price.output) / 1_000_000.0;
    CostBreakdown {
        input,
        cache_read,
        cache_write,
        output,
        total: input + cache_read + cache_write + output,
    }
}

/// Hitung estimasi biaya total (USD) dari `ModelPrice` dan rincian token.
pub fn estimate_cost(price: &ModelPrice, tokens: TokenBreakdown) -> f64 {
    estimate_cost_breakdown(price, tokens).total
}

/// Penghematan cache (USD) = `cache_read_tokens * (price.input - price.cache_read) / 1_000_000`.
/// Mengembalikan `0.0` bila harga `cache_read` tidak tersedia (`None`), atau tidak lebih murah dari `input`.
pub fn cache_savings(price: &ModelPrice, cache_read_tokens: f64) -> f64 {
    if !cache_read_tokens.is_finite() || cache_read_tokens <= 0.0 {
        return 0.0;
    }
    let Some(cr) = price.cache_read.filter(|v| v.is_finite() && *v >= 0.0) else {
        return 0.0;
    };
    let diff = (price.input - cr).max(0.0);
    cache_read_tokens * diff / 1_000_000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_book() -> PriceBook {
        let mut book = PriceBook::new();
        book.insert(
            "anthropic",
            "claude-sonnet-4-5",
            ModelPrice { input: 3.0, output: 15.0, cache_read: Some(0.3), cache_write: Some(3.75) },
        );
        book.insert(
            "anthropic",
            "claude-opus-4-6",
            ModelPrice { input: 15.0, output: 75.0, cache_read: Some(1.5), cache_write: Some(18.75) },
        );
        book.insert(
            "anthropic",
            "claude-3-5-sonnet-20241022",
            ModelPrice { input: 3.0, output: 15.0, cache_read: Some(0.3), cache_write: Some(3.75) },
        );
        book.insert(
            "openai",
            "gpt-5.2-codex",
            ModelPrice { input: 1.75, output: 14.0, cache_read: Some(0.175), cache_write: None },
        );
        book.insert(
            "openai",
            "o3-mini",
            ModelPrice { input: 1.1, output: 4.4, cache_read: Some(0.55), cache_write: None },
        );
        book.insert(
            "google",
            "gemini-2.5-pro",
            ModelPrice { input: 1.25, output: 10.0, cache_read: Some(0.31), cache_write: None },
        );
        book
    }

    #[test]
    fn parse_harga_dua_format_dan_tanpa_harga() {
        // Format OpenCode SDK v2 (cache nested)
        let p1 = parse_model_price(&json!({ "input": 3.0, "output": 15.0, "cache": { "read": 0.3, "write": 3.75 } })).unwrap();
        assert_eq!(p1, ModelPrice { input: 3.0, output: 15.0, cache_read: Some(0.3), cache_write: Some(3.75) });

        // Format models.dev v1 (flat snake_case)
        let p2 = parse_model_price(&json!({ "input": 1.25, "output": 10.0, "cache_read": 0.31, "cache_write": 0.0 })).unwrap();
        assert_eq!(p2, ModelPrice { input: 1.25, output: 10.0, cache_read: Some(0.31), cache_write: None });

        // Format array tier
        let p3 = parse_model_price(&json!([
            { "input": 6.0, "output": 30.0, "tier": { "type": "context", "size": 200000 } },
            { "input": 3.0, "output": 15.0, "cache": { "read": 0.3, "write": 0 } }
        ]))
        .unwrap();
        assert_eq!(p3.input, 3.0);
        assert_eq!(p3.cache_read, Some(0.3));
        assert_eq!(p3.cache_write, None);

        // Semua nol → None (model lokal / gratis / tidak berharga)
        assert_eq!(parse_model_price(&json!({ "input": 0, "output": 0, "cache": { "read": 0, "write": 0 } })), None);
        assert_eq!(parse_model_price(&json!({})), None);
    }

    #[test]
    fn pencocokan_harga_model_acp_dan_normalisasi() {
        let book = sample_book();

        // ACP Claude Code dengan berbagai varian nama
        assert_eq!(book.resolve("acp-claude", "claude-sonnet-4-5-20250929").unwrap().input, 3.0);
        assert_eq!(book.resolve("acp-claude", "claude-sonnet-4.5").unwrap().input, 3.0);
        assert_eq!(book.resolve("acp-claude", "claude-4.5-sonnet").unwrap().input, 3.0);
        assert_eq!(book.resolve("acp-claude", "sonnet-4.5").unwrap().input, 3.0);
        assert_eq!(book.resolve("acp-claude", "anthropic/claude-opus-4-6[1m]").unwrap().input, 15.0);
        assert_eq!(book.resolve("acp-claude", "claude-3.5-sonnet").unwrap().input, 3.0);

        // ACP Codex
        assert_eq!(book.resolve("acp-codex", "gpt-5.2-codex").unwrap().input, 1.75);
        assert_eq!(book.resolve("acp-codex", "gpt-5-2-codex-high").unwrap().input, 1.75);
        assert_eq!(book.resolve("acp-codex", "openai/o3-mini-2025-01-31").unwrap().input, 1.1);

        // ACP Antigravity (Gemini + 3P Claude)
        assert_eq!(book.resolve("acp-antigravity", "gemini-2.5-pro-preview-06-05").unwrap().input, 1.25);
        assert_eq!(book.resolve("acp-antigravity", "models/gemini-2.5-pro-thinking").unwrap().input, 1.25);
        assert_eq!(book.resolve("acp-antigravity", "claude-sonnet-4-5-thinking").unwrap().input, 3.0);

        // Model tak dikenal / generik → None (jujur)
        assert_eq!(book.resolve("acp-claude", "default"), None);
        assert_eq!(book.resolve("acp-codex", "model-khayalan-99"), None);
        assert_eq!(book.resolve("ollama", "llama3:8b"), None);
    }

    #[test]
    fn estimasi_biaya_dan_penghematan_cache() {
        let price = ModelPrice { input: 3.0, output: 15.0, cache_read: Some(0.3), cache_write: Some(3.75) };
        let tokens = TokenBreakdown {
            input_uncached: 500_000.0,
            cache_read: 1_000_000.0,
            cache_write: 200_000.0,
            output: 100_000.0,
            reasoning: 50_000.0,
        };
        let bd = estimate_cost_breakdown(&price, tokens);
        // input: 0.5 * 3 = 1.5; cache_read: 1 * 0.3 = 0.3; cache_write: 0.2 * 3.75 = 0.75; output+reasoning: 0.15 * 15 = 2.25
        assert!((bd.input - 1.5).abs() < 1e-9);
        assert!((bd.cache_read - 0.3).abs() < 1e-9);
        assert!((bd.cache_write - 0.75).abs() < 1e-9);
        assert!((bd.output - 2.25).abs() < 1e-9);
        assert!((bd.total - 4.8).abs() < 1e-9);
        assert!((estimate_cost(&price, tokens) - 4.8).abs() < 1e-9);

        // Penghematan cache = 1_000_000 * (3.0 - 0.3) / 1e6 = 2.7 USD
        assert!((cache_savings(&price, 1_000_000.0) - 2.7).abs() < 1e-9);

        // Tanpa tarif cache_read → penghematan 0
        let no_cache_price = ModelPrice { input: 3.0, output: 15.0, cache_read: None, cache_write: None };
        assert_eq!(cache_savings(&no_cache_price, 1_000_000.0), 0.0);
    }

    #[test]
    fn persistensi_price_book_simpan_dan_muat() {
        let dir = std::env::temp_dir().join(format!("zandor-pricing-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("prices.json");
        let mut book = sample_book();
        book.updated_at_ms = 1_760_000_000_000;
        book.save(&path).unwrap();
        let loaded = PriceBook::load(&path);
        assert_eq!(loaded, book);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_katalog_providers_dan_from_models() {
        let providers = vec![json!({
            "id": "anthropic",
            "name": "Anthropic",
            "models": {
                "claude-sonnet-4-5": {
                    "id": "claude-sonnet-4-5",
                    "cost": { "input": 3.0, "output": 15.0, "cache": { "read": 0.3, "write": 3.75 } }
                },
                "free-demo": {
                    "id": "free-demo",
                    "cost": { "input": 0.0, "output": 0.0, "cache": { "read": 0.0, "write": 0.0 } }
                }
            }
        })];
        let map = parse_providers_prices(&providers);
        // Model gratis (id memuat "free") berharga nol, bukan "Tanpa harga".
        assert_eq!(map.len(), 2);
        assert_eq!(map["anthropic/free-demo"].input, 0.0);
        assert_eq!(map["anthropic/claude-sonnet-4-5"].cache_read, Some(0.3));

        let opts = vec![
            crate::core::engine::ModelOption {
                provider_id: "openai".into(),
                model_id: "gpt-5".into(),
                price: Some(ModelPrice { input: 2.5, output: 10.0, cache_read: Some(0.25), cache_write: None }),
                ..Default::default()
            },
            crate::core::engine::ModelOption {
                provider_id: "ollama".into(),
                model_id: "llama3".into(),
                price: None,
                ..Default::default()
            },
        ];
        let book = PriceBook::from_models(&opts, 12345);
        assert_eq!(book.len(), 1);
        assert_eq!(book.resolve("openai", "gpt-5").unwrap().input, 2.5);
        assert_eq!(book.resolve("ollama", "llama3"), None);
    }

    #[test]
    fn model_gratis_berharga_nol_dan_nol_lain_tetap_tanpa_harga() {
        let zero = json!({ "input": 0, "output": 0 });
        assert_eq!(model_price("deepseek-v4.1-flash-free", Some(&zero)).unwrap().output, 0.0);
        assert_eq!(model_price("gemma:free", None).unwrap().input, 0.0);
        assert!(model_price("custom-llm", Some(&zero)).is_none());
        assert!(model_price("freedom-7b", Some(&zero)).is_none());
    }

    #[test]
    fn alias_claude_code_ke_versi_terbaru() {
        let mut book = PriceBook::new();
        let p = |i: f64| ModelPrice { input: i, output: i * 5.0, cache_read: None, cache_write: None };
        book.insert("anthropic", "claude-haiku-4-5", p(1.0));
        book.insert("anthropic", "claude-haiku-4-5-20251001", p(9.0));
        book.insert("anthropic", "claude-haiku-5-5", p(0.1));
        book.insert("anthropic", "claude-opus-5-5", p(4.0));
        book.insert("anthropic", "claude-opus-5-5-fast", p(8.0));
        assert_eq!(book.resolve("acp-claude", "haiku").unwrap().input, 0.1);
        assert_eq!(book.resolve("acp-claude", "opus").unwrap().input, 4.0);
        assert!(book.resolve("acp-claude", "sonnet").is_none());
    }
}
