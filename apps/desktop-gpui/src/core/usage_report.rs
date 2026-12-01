//! Agregasi murni laporan pemakaian (`build_report`) dan aktivitas 1 tahun (`build_activity`).
//!
//! Seluruh fungsi bersifat deterministik (menerima `now_ms` dan `tz_offset_min`) sehingga mudah diuji
//! lintas zona waktu tanpa bergantung pada jam OS.
//!
//! Prinsip jujur (ADR-018):
//! - Biaya nyata engine (`cost_reported > 0`) diutamakan; bila tidak ada, diestimasi dari `PriceBook`
//!   dan ditandai `cost_is_estimate = true`.
//! - Model tanpa harga menghasilkan `cost = None` ("Tanpa harga") dan dicatat pada `unpriced_models`,
//!   bukan 0.
#![allow(dead_code)]

use super::pricing::{cache_savings, estimate_cost_breakdown, PriceBook, TokenBreakdown};
use super::usage_ledger::{cache_known, source_display_label, UsageRecord};
use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, Timelike};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Nilai `UsageFilter::project_id` khusus untuk menyaring sesi Chat (tanpa project).
pub const CHAT_PROJECT_FILTER: &str = "__chat__";

/// Rentang waktu laporan pemakaian.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UsageRange {
    /// 24 jam terakhir, dikelompokkan per jam lokal.
    Day,
    /// 7 hari terakhir, dikelompokkan per hari lokal.
    #[default]
    Week,
    /// 30 hari terakhir, dikelompokkan per hari lokal.
    Month,
    /// 90 hari terakhir, dikelompokkan per hari lokal.
    Quarter,
    /// 365 hari terakhir, dikelompokkan per hari lokal.
    Year,
}

/// Filter laporan untuk `build_report`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UsageFilter {
    /// Rentang waktu.
    pub range: UsageRange,
    /// Filter satu sumber (`Some("opencode")`, `Some("claude")`, `Some("codex")`, `Some("antigravity")`), atau `None` untuk semua.
    pub source: Option<String>,
    /// Filter satu project berdasarkan `project_id`, `Some(CHAT_PROJECT_FILTER)` untuk sesi Chat saja, atau `None` untuk semua.
    pub project_id: Option<String>,
}

/// Ringkasan jumlah token berdasarkan jenisnya.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TokenTotals {
    /// Total seluruh token yang diproses (`input_uncached + cache_read + cache_write + output + reasoning`).
    pub processed: f64,
    /// Token masukan baru (tidak diambil dari cache).
    pub input_uncached: f64,
    /// Token yang dibaca dari prompt cache.
    pub cache_read: f64,
    /// Token yang ditulis ke prompt cache.
    pub cache_write: f64,
    /// Token keluaran terlihat.
    pub output: f64,
    /// Token penalaran/thinking.
    pub reasoning: f64,
}

impl TokenTotals {
    fn add_record(&mut self, r: &UsageRecord) {
        let iu = r.input_uncached.max(0.0);
        let cr = r.cache_read.max(0.0);
        let cw = r.cache_write.max(0.0);
        let out = r.output.max(0.0);
        let reas = r.reasoning.max(0.0);
        self.input_uncached += iu;
        self.cache_read += cr;
        self.cache_write += cw;
        self.output += out;
        self.reasoning += reas;
        self.processed += iu + cr + cw + out + reas;
    }
}

/// Rincian biaya (USD) per jenis token.
/// Nilai `0.0` bila tidak ada catatan yang dapat dipecah tarifnya (mis. biaya nyata tanpa entri `PriceBook`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CostByType {
    /// Biaya token masukan non-cache (USD).
    pub input: f64,
    /// Biaya token pembacaan cache (USD).
    pub cache_read: f64,
    /// Biaya token penulisan cache (USD).
    pub cache_write: f64,
    /// Biaya token keluaran + reasoning (USD).
    pub output: f64,
}

/// Ringkasan pemakaian per sumber (OpenCode atau satu agent ACP).
#[derive(Clone, Debug, PartialEq)]
pub struct SourceRow {
    /// ID sumber (`"opencode"`, `"claude"`, `"codex"`, `"antigravity"`, …).
    pub source: String,
    /// Nama tampilan sumber (`"OpenCode"`, `"Claude Code"`, `"Codex"`, `"Gemini (Antigravity)"`).
    pub label: String,
    /// Jumlah sesi utama unik yang memakai sumber ini.
    pub sessions: usize,
    /// Jumlah pesan asisten dari sumber ini.
    pub messages: usize,
    /// Total biaya (USD), `None` bila semua model di sumber ini tanpa harga.
    pub cost: Option<f64>,
    /// `true` bila minimal satu catatan di sumber ini memakai biaya estimasi.
    pub cost_is_estimate: bool,
    /// Rincian token.
    pub tokens: TokenTotals,
    /// Pangsa biaya terhadap `UsageReport::total_cost` (`0.0..=1.0`).
    pub share_cost: f64,
    /// Pangsa token terhadap `UsageReport::tokens.processed` (`0.0..=1.0`).
    pub share_tokens: f64,
    /// `true` bila minimal satu catatan di sumber ini tidak memiliki rincian prompt cache.
    pub cache_unknown: bool,
}

/// Irisan satu sumber di dalam satu titik grafik (`SeriesBucket`).
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesSourceSlice {
    pub source: String,
    pub cost: Option<f64>,
    pub tokens: f64,
}

/// Satu bucket waktu untuk grafik seri (24 jam untuk `Day`, atau harian untuk `Week`/`Month`/`Quarter`/`Year`).
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesBucket {
    /// Awal bucket (epoch ms).
    pub start_ms: i64,
    /// Label lokal (`"YYYY-MM-DD"` untuk harian, `"YYYY-MM-DD HH:00"` untuk per jam).
    pub label: String,
    /// Total biaya pada bucket ini (`None` bila tidak ada catatan berharga di bucket ini).
    pub cost: Option<f64>,
    /// Total token diproses pada bucket ini.
    pub tokens: f64,
    /// Jumlah pesan asisten pada bucket ini.
    pub messages: usize,
    /// Rincian per sumber (hanya sumber yang memiliki aktivitas di bucket ini).
    pub by_source: Vec<SeriesSourceSlice>,
}

/// Ringkasan pemakaian per model.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelRow {
    pub source: String,
    pub provider_id: String,
    pub model_id: String,
    /// Total biaya (USD), atau `None` bila model tanpa harga.
    pub cost: Option<f64>,
    /// `true` bila biaya memakai estimasi dari `PriceBook`.
    pub cost_is_estimate: bool,
    /// `true` bila harga/biaya tersedia; `false` = "Tanpa harga".
    pub priced: bool,
    /// Pangsa utama (`share_cost` bila laporan punya `total_cost` dan model berharga, selain itu `share_tokens`), `0.0..=1.0`.
    pub share: f64,
    /// Pangsa biaya terhadap `total_cost` (`0.0..=1.0`).
    pub share_cost: f64,
    /// Pangsa token terhadap `tokens.processed` (`0.0..=1.0`).
    pub share_tokens: f64,
    pub messages: usize,
    pub tokens: TokenTotals,
    /// `true` bila minimal satu catatan di model ini tidak memiliki rincian prompt cache.
    pub cache_unknown: bool,
}

/// Rincian harian lokal (hanya hari yang memiliki aktivitas; urut terbaru dulu).
#[derive(Clone, Debug, PartialEq)]
pub struct DayRow {
    /// Tanggal lokal `"YYYY-MM-DD"`.
    pub date: String,
    /// Awal hari lokal (epoch ms).
    pub start_ms: i64,
    pub sessions: usize,
    pub messages: usize,
    pub cost: Option<f64>,
    pub cost_is_estimate: bool,
    pub tokens: TokenTotals,
}

/// Rincian per jam lokal (diisi khusus saat `UsageRange::Day`, hanya jam yang memiliki aktivitas; urut terbaru dulu).
#[derive(Clone, Debug, PartialEq)]
pub struct HourRow {
    /// Jam lokal `0..=23`.
    pub hour: u32,
    /// Label lokal `"YYYY-MM-DD HH:00"`.
    pub label: String,
    /// Awal jam lokal (epoch ms).
    pub start_ms: i64,
    pub sessions: usize,
    pub messages: usize,
    pub cost: Option<f64>,
    pub cost_is_estimate: bool,
    pub tokens: TokenTotals,
}

/// Rincian pemakaian per project (`project_id: None` = kelompok sesi Chat tanpa project).
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectRow {
    pub project_id: Option<String>,
    /// Nama project, atau `"Chat"` untuk sesi tanpa project.
    pub project_name: String,
    pub sessions: usize,
    pub messages: usize,
    pub cost: Option<f64>,
    pub cost_is_estimate: bool,
    pub tokens: TokenTotals,
    pub share_cost: f64,
    pub share_tokens: f64,
}

/// Rincian pemakaian per sesi utama (sesi anak orkestrator sudah digabung ke induknya).
#[derive(Clone, Debug, PartialEq)]
pub struct SessionRow {
    /// ID sesi utama (`root_session_id`).
    pub session_id: String,
    pub title: Option<String>,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub cost: Option<f64>,
    pub cost_is_estimate: bool,
    pub tokens: TokenTotals,
    pub messages: usize,
    /// Jumlah sesi anak orkestrator unik yang dijumlahkan ke sesi utama ini.
    pub children_count: usize,
    /// Waktu pesan terakhir di sesi ini atau anak-anaknya (epoch ms).
    pub last_ms: i64,
}

/// Laporan lengkap pemakaian untuk satu filter & rentang waktu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UsageReport {
    /// Total biaya (USD); `None` bila tidak ada pesan berharga pada rentang ini.
    pub total_cost: Option<f64>,
    /// `true` bila minimal satu pesan pada `total_cost` memakai estimasi tarif API.
    pub cost_is_estimate: bool,
    /// Jumlah sesi utama unik (sesi anak orkestrator tidak dihitung terpisah).
    pub sessions: usize,
    /// Jumlah pesan asisten terfilter.
    pub messages: usize,
    /// Total token berdasarkan jenisnya.
    pub tokens: TokenTotals,
    /// Total estimasi penghematan prompt cache (USD).
    pub cache_savings: f64,
    /// Rincian biaya (USD) per jenis token.
    pub cost_by_type: CostByType,
    /// Ringkasan per sumber (OpenCode, Claude Code, Codex, Gemini/Antigravity, …).
    pub by_source: Vec<SourceRow>,
    /// Seri waktu lengkap (termasuk bucket kosong = 0) untuk grafik.
    pub series: Vec<SeriesBucket>,
    /// Ringkasan per model (urut biaya/token terbesar).
    pub by_model: Vec<ModelRow>,
    /// Ringkasan per hari aktif (urut terbaru dulu).
    pub by_day: Vec<DayRow>,
    /// Ringkasan per jam aktif (khusus `UsageRange::Day`, urut terbaru dulu).
    pub by_hour: Vec<HourRow>,
    /// Ringkasan per project (+ kelompok `"Chat"` untuk sesi tanpa project).
    pub by_project: Vec<ProjectRow>,
    /// Ringkasan per sesi utama (sesi anak orkestrator digabung ke induk).
    pub by_session: Vec<SessionRow>,
    /// Daftar unik `"provider_id/model_id"` yang muncul di rentang ini tetapi tidak memiliki harga maupun biaya terlapor.
    pub unpriced_models: Vec<String>,
    /// Jumlah catatan terfilter yang rincian prompt cachenya tidak diketahui (`!cache_known(rec)`).
    pub cache_unknown_records: usize,
    /// Total token masukan non-cache (`input_uncached`) dari catatan tanpa rincian prompt cache.
    pub cache_unknown_input_tokens: f64,
    /// Porsi biaya input estimasi (USD) dari catatan tanpa rincian prompt cache.
    pub cache_unknown_cost: f64,
}

/// Satu hari pada peta aktivitas 365 hari.
#[derive(Clone, Debug, PartialEq)]
pub struct ActivityDay {
    /// Tanggal lokal `"YYYY-MM-DD"`.
    pub date: String,
    pub tokens: f64,
    pub messages: usize,
}

/// Statistik hari pekan tersibuk (`0 = Senin .. 6 = Minggu`).
#[derive(Clone, Debug, PartialEq)]
pub struct WeekdayStat {
    /// 0 = Senin, 1 = Selasa, 2 = Rabu, 3 = Kamis, 4 = Jumat, 5 = Sabtu, 6 = Minggu.
    pub weekday: u8,
    pub tokens: f64,
    pub messages: usize,
}

/// Entitas teratas beserta pangsa tokennya (`0.0..=1.0`).
#[derive(Clone, Debug, PartialEq)]
pub struct TopShare {
    pub id: String,
    pub label: String,
    pub tokens: f64,
    pub share: f64,
}

/// Pangsa penggunaan satu model dalam 365 hari terakhir.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelShare {
    pub provider_id: String,
    pub model_id: String,
    pub tokens: f64,
    pub share: f64,
}

/// Laporan aktivitas & insight 365 hari terakhir.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActivityReport {
    /// Tepat 365 hari lokal berakhir hari ini (urut terlama → terbaru).
    pub days: Vec<ActivityDay>,
    /// Jumlah hari dengan minimal 1 pesan dalam 365 hari terakhir.
    pub active_days: usize,
    /// Rentetan hari aktif saat ini hingga hari ini (tetap hidup bila hari ini masih kosong tetapi kemarin aktif).
    pub current_streak: usize,
    /// Rentetan hari aktif terpanjang dalam 365 hari terakhir.
    pub longest_streak: usize,
    /// Tanggal mulai `longest_streak` (`"YYYY-MM-DD"`).
    pub longest_streak_start: Option<String>,
    /// Tanggal akhir `longest_streak` (`"YYYY-MM-DD"`).
    pub longest_streak_end: Option<String>,
    /// Hari dengan jumlah token terbesar dalam setahun.
    pub peak_day: Option<ActivityDay>,
    /// Hari pekan tersibuk dalam setahun (berdasarkan total token).
    pub busiest_weekday: Option<WeekdayStat>,
    /// Model dengan total token terbesar dalam setahun.
    pub top_model: Option<TopShare>,
    /// Sumber dengan total token terbesar dalam setahun.
    pub top_source: Option<TopShare>,
    /// Total token diproses selama 365 hari terakhir.
    pub total_tokens: f64,
    /// Total pesan asisten selama 365 hari terakhir.
    pub total_messages: usize,
    /// Distribusi pangsa pemakaian per model dalam setahun (urut token menurun).
    pub model_usage: Vec<ModelShare>,
}

/// Offset zona waktu lokal OS saat ini dalam menit terhadap UTC (mis. WIB = `+420`, UTC = `0`).
pub fn local_tz_offset_min() -> i32 {
    chrono::Local::now().offset().local_minus_utc() / 60
}

fn tz_offset(tz_offset_min: i32) -> FixedOffset {
    let clamped = tz_offset_min.clamp(-14 * 60, 14 * 60);
    FixedOffset::east_opt(clamped * 60).unwrap_or_else(|| FixedOffset::east_opt(0).expect("utc"))
}

fn to_local_dt(ts_ms: i64, tz: FixedOffset) -> DateTime<FixedOffset> {
    DateTime::from_timestamp_millis(ts_ms)
        .unwrap_or_else(|| DateTime::from_timestamp(0, 0).expect("epoch"))
        .with_timezone(&tz)
}

fn fmt_ymd(d: NaiveDate) -> String {
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}

fn day_start_ms(d: NaiveDate, tz: FixedOffset) -> i64 {
    let naive = d.and_hms_opt(0, 0, 0).expect("midnight");
    let offset_ms = i64::from(tz.local_minus_utc()) * 1000;
    naive.and_utc().timestamp_millis() - offset_ms
}

fn hour_start_ms(ts_ms: i64, tz: FixedOffset) -> i64 {
    let offset_ms = i64::from(tz.local_minus_utc()) * 1000;
    let local_ms = ts_ms + offset_ms;
    local_ms.div_euclid(3_600_000) * 3_600_000 - offset_ms
}

#[derive(Default)]
struct CostAcc {
    sum: f64,
    priced: bool,
    estimated: bool,
}

impl CostAcc {
    fn add(&mut self, cost: Option<f64>, estimated: bool) {
        if let Some(c) = cost {
            self.sum += c;
            self.priced = true;
            if estimated {
                self.estimated = true;
            }
        }
    }
    fn opt(&self) -> Option<f64> {
        self.priced.then_some(self.sum)
    }
}

struct EvaluatedRecord {
    cost: Option<f64>,
    estimated: bool,
    priced: bool,
    savings: f64,
    by_type: CostByType,
}

fn evaluate_record(rec: &UsageRecord, prices: &PriceBook) -> EvaluatedRecord {
    let price = prices.resolve(&rec.provider_id, &rec.model_id);
    let tb = TokenBreakdown {
        input_uncached: rec.input_uncached,
        cache_read: rec.cache_read,
        cache_write: rec.cache_write,
        output: rec.output,
        reasoning: rec.reasoning,
    };

    if let Some(reported) = rec.cost_reported.filter(|c| c.is_finite() && *c > 0.0) {
        let mut by_type = CostByType::default();
        let mut savings = 0.0;
        if let Some(p) = price {
            savings = cache_savings(p, rec.cache_read);
            let bd = estimate_cost_breakdown(p, tb);
            if bd.total > 0.0 {
                let scale = reported / bd.total;
                by_type = CostByType {
                    input: bd.input * scale,
                    cache_read: bd.cache_read * scale,
                    cache_write: bd.cache_write * scale,
                    output: bd.output * scale,
                };
            }
        }
        return EvaluatedRecord {
            cost: Some(reported),
            estimated: false,
            priced: true,
            savings,
            by_type,
        };
    }

    if let Some(p) = price {
        let bd = estimate_cost_breakdown(p, tb);
        return EvaluatedRecord {
            cost: Some(bd.total),
            estimated: true,
            priced: true,
            savings: cache_savings(p, rec.cache_read),
            by_type: CostByType {
                input: bd.input,
                cache_read: bd.cache_read,
                cache_write: bd.cache_write,
                output: bd.output,
            },
        };
    }

    EvaluatedRecord {
        cost: None,
        estimated: false,
        priced: false,
        savings: 0.0,
        by_type: CostByType::default(),
    }
}

fn cmp_cost_then_tokens(a_cost: Option<f64>, a_tok: f64, b_cost: Option<f64>, b_tok: f64) -> std::cmp::Ordering {
    match (a_cost, b_cost) {
        (Some(ac), Some(bc)) => bc.total_cmp(&ac).then_with(|| b_tok.total_cmp(&a_tok)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => b_tok.total_cmp(&a_tok),
    }
}

/// Bangun laporan lengkap pemakaian untuk `filter`, `now_ms`, dan `tz_offset_min`.
pub fn build_report(
    records: &[UsageRecord],
    prices: &PriceBook,
    filter: &UsageFilter,
    now_ms: i64,
    tz_offset_min: i32,
) -> UsageReport {
    let tz = tz_offset(tz_offset_min);
    let now_local = to_local_dt(now_ms, tz);
    let today = now_local.date_naive();

    // Tentukan rentang waktu dan daftar bucket seri.
    let (window_start_ms, window_end_ms, bucket_starts, bucket_labels, is_hourly): (i64, i64, Vec<i64>, Vec<String>, bool) =
        match filter.range {
            UsageRange::Day => {
                let cur_h = hour_start_ms(now_ms, tz);
                let start = cur_h - 23 * 3_600_000;
                let end = cur_h + 3_600_000;
                let mut starts = Vec::with_capacity(24);
                let mut labels = Vec::with_capacity(24);
                for i in 0..24i64 {
                    let s = start + i * 3_600_000;
                    let dt = to_local_dt(s, tz);
                    starts.push(s);
                    labels.push(format!("{} {:02}:00", fmt_ymd(dt.date_naive()), dt.hour()));
                }
                (start, end, starts, labels, true)
            }
            UsageRange::Week | UsageRange::Month | UsageRange::Quarter | UsageRange::Year => {
                let days_n: i64 = match filter.range {
                    UsageRange::Week => 7,
                    UsageRange::Month => 30,
                    UsageRange::Quarter => 90,
                    UsageRange::Year => 365,
                    UsageRange::Day => unreachable!(),
                };
                let first_day = today - Duration::days(days_n - 1);
                let start = day_start_ms(first_day, tz);
                let end = day_start_ms(today + Duration::days(1), tz);
                let mut starts = Vec::with_capacity(days_n as usize);
                let mut labels = Vec::with_capacity(days_n as usize);
                for i in 0..days_n {
                    let d = first_day + Duration::days(i);
                    starts.push(day_start_ms(d, tz));
                    labels.push(fmt_ymd(d));
                }
                (start, end, starts, labels, false)
            }
        };

    // Akumulator
    let mut total_cost = CostAcc::default();
    let mut total_tokens = TokenTotals::default();
    let mut total_savings = 0.0;
    let mut cost_by_type = CostByType::default();
    let mut root_sessions: HashSet<String> = HashSet::new();
    let mut message_count = 0usize;
    let mut unpriced_set: BTreeSet<String> = BTreeSet::new();
    let mut cache_unknown_records = 0usize;
    let mut cache_unknown_input_tokens = 0.0;
    let mut cache_unknown_cost = 0.0;

    #[derive(Default)]
    struct BucketAcc {
        cost: CostAcc,
        tokens: f64,
        messages: usize,
        by_source: BTreeMap<String, (CostAcc, f64)>,
    }
    let mut series_acc: Vec<BucketAcc> = (0..bucket_starts.len()).map(|_| BucketAcc::default()).collect();

    #[derive(Default)]
    struct SourceAcc {
        sessions: HashSet<String>,
        messages: usize,
        cost: CostAcc,
        tokens: TokenTotals,
        cache_unknown: bool,
    }
    let mut source_map: HashMap<String, SourceAcc> = HashMap::new();

    #[derive(Default)]
    struct ModelAcc {
        messages: usize,
        cost: CostAcc,
        tokens: TokenTotals,
        cache_unknown: bool,
    }
    let mut model_map: HashMap<(String, String, String), ModelAcc> = HashMap::new();

    #[derive(Default)]
    struct DayAcc {
        start_ms: i64,
        sessions: HashSet<String>,
        messages: usize,
        cost: CostAcc,
        tokens: TokenTotals,
    }
    let mut day_map: BTreeMap<String, DayAcc> = BTreeMap::new();

    #[derive(Default)]
    struct HourAcc {
        hour: u32,
        start_ms: i64,
        sessions: HashSet<String>,
        messages: usize,
        cost: CostAcc,
        tokens: TokenTotals,
    }
    let mut hour_map: BTreeMap<String, HourAcc> = BTreeMap::new();

    #[derive(Default)]
    struct ProjectAcc {
        name: Option<String>,
        sessions: HashSet<String>,
        messages: usize,
        cost: CostAcc,
        tokens: TokenTotals,
    }
    let mut project_map: HashMap<Option<String>, ProjectAcc> = HashMap::new();

    #[derive(Default)]
    struct SessionAcc {
        root_title: Option<String>,
        fallback_title: Option<String>,
        project_id: Option<String>,
        project_name: Option<String>,
        cost: CostAcc,
        tokens: TokenTotals,
        messages: usize,
        children: HashSet<String>,
        last_ms: i64,
    }
    let mut session_map: HashMap<String, SessionAcc> = HashMap::new();

    for rec in records {
        if rec.completed_ms < window_start_ms || rec.completed_ms >= window_end_ms {
            continue;
        }
        if let Some(ref src) = filter.source
            && rec.source != *src
        {
            continue;
        }
        if let Some(ref pf) = filter.project_id {
            if pf == CHAT_PROJECT_FILTER || pf.is_empty() {
                if rec.project_id.is_some() {
                    continue;
                }
            } else if rec.project_id.as_deref() != Some(pf.as_str()) {
                continue;
            }
        }

        let eval = evaluate_record(rec, prices);
        let rec_tokens = rec.total_tokens();
        let known_cache = cache_known(rec);

        message_count += 1;
        root_sessions.insert(rec.root_session_id.clone());
        total_cost.add(eval.cost, eval.estimated);
        total_tokens.add_record(rec);
        total_savings += eval.savings;
        cost_by_type.input += eval.by_type.input;
        cost_by_type.cache_read += eval.by_type.cache_read;
        cost_by_type.cache_write += eval.by_type.cache_write;
        cost_by_type.output += eval.by_type.output;

        if !known_cache {
            cache_unknown_records += 1;
            cache_unknown_input_tokens += rec.input_uncached.max(0.0);
            if eval.estimated {
                cache_unknown_cost += eval.by_type.input;
            }
        }

        if !eval.priced {
            let label = if rec.provider_id.is_empty() {
                rec.model_id.clone()
            } else {
                format!("{}/{}", rec.provider_id, rec.model_id)
            };
            if !label.is_empty() {
                unpriced_set.insert(label);
            }
        }

        // Bucket seri
        let idx = if is_hourly {
            ((rec.completed_ms - window_start_ms) / 3_600_000) as usize
        } else {
            ((rec.completed_ms - window_start_ms) / 86_400_000) as usize
        };
        if let Some(b) = series_acc.get_mut(idx) {
            b.cost.add(eval.cost, eval.estimated);
            b.tokens += rec_tokens;
            b.messages += 1;
            let entry = b.by_source.entry(rec.source.clone()).or_default();
            entry.0.add(eval.cost, eval.estimated);
            entry.1 += rec_tokens;
        }

        // Per sumber
        let sa = source_map.entry(rec.source.clone()).or_default();
        sa.sessions.insert(rec.root_session_id.clone());
        sa.messages += 1;
        sa.cost.add(eval.cost, eval.estimated);
        sa.tokens.add_record(rec);
        if !known_cache {
            sa.cache_unknown = true;
        }

        // Per model
        let ma = model_map
            .entry((rec.source.clone(), rec.provider_id.clone(), rec.model_id.clone()))
            .or_default();
        ma.messages += 1;
        ma.cost.add(eval.cost, eval.estimated);
        ma.tokens.add_record(rec);
        if !known_cache {
            ma.cache_unknown = true;
        }

        // Per hari lokal
        let dt = to_local_dt(rec.completed_ms, tz);
        let d_ymd = fmt_ymd(dt.date_naive());
        let da = day_map.entry(d_ymd).or_insert_with(|| DayAcc {
            start_ms: day_start_ms(dt.date_naive(), tz),
            ..Default::default()
        });
        da.sessions.insert(rec.root_session_id.clone());
        da.messages += 1;
        da.cost.add(eval.cost, eval.estimated);
        da.tokens.add_record(rec);

        // Per jam lokal (khusus Day range)
        if is_hourly {
            let h_start = hour_start_ms(rec.completed_ms, tz);
            let h_label = format!("{} {:02}:00", fmt_ymd(dt.date_naive()), dt.hour());
            let ha = hour_map.entry(h_label).or_insert_with(|| HourAcc {
                hour: dt.hour(),
                start_ms: h_start,
                ..Default::default()
            });
            ha.sessions.insert(rec.root_session_id.clone());
            ha.messages += 1;
            ha.cost.add(eval.cost, eval.estimated);
            ha.tokens.add_record(rec);
        }

        // Per project
        let pa = project_map.entry(rec.project_id.clone()).or_default();
        if pa.name.is_none() && rec.project_name.is_some() {
            pa.name = rec.project_name.clone();
        }
        pa.sessions.insert(rec.root_session_id.clone());
        pa.messages += 1;
        pa.cost.add(eval.cost, eval.estimated);
        pa.tokens.add_record(rec);

        // Per sesi utama (gabungkan anak orkestrator ke induk)
        let ssa = session_map.entry(rec.root_session_id.clone()).or_default();
        if rec.session_id == rec.root_session_id {
            if let Some(t) = &rec.session_title {
                ssa.root_title = Some(t.clone());
            }
        } else {
            ssa.children.insert(rec.session_id.clone());
            if ssa.fallback_title.is_none() && rec.session_title.is_some() {
                ssa.fallback_title = rec.session_title.clone();
            }
        }
        if ssa.project_id.is_none() && rec.project_id.is_some() {
            ssa.project_id = rec.project_id.clone();
            ssa.project_name = rec.project_name.clone();
        }
        ssa.cost.add(eval.cost, eval.estimated);
        ssa.tokens.add_record(rec);
        ssa.messages += 1;
        if rec.completed_ms > ssa.last_ms {
            ssa.last_ms = rec.completed_ms;
        }
    }

    let tot_cost_val = total_cost.opt();
    let tot_tokens_val = total_tokens.processed;
    let share_c = |c: Option<f64>| match (c, tot_cost_val) {
        (Some(v), Some(t)) if t > 0.0 => (v / t).clamp(0.0, 1.0),
        _ => 0.0,
    };
    let share_t = |v: f64| if tot_tokens_val > 0.0 { (v / tot_tokens_val).clamp(0.0, 1.0) } else { 0.0 };

    // by_source
    let mut by_source: Vec<SourceRow> = source_map
        .into_iter()
        .map(|(source, a)| {
            let cost = a.cost.opt();
            SourceRow {
                label: source_display_label(&source),
                source,
                sessions: a.sessions.len(),
                messages: a.messages,
                cost,
                cost_is_estimate: a.cost.estimated,
                share_cost: share_c(cost),
                share_tokens: share_t(a.tokens.processed),
                tokens: a.tokens,
                cache_unknown: a.cache_unknown,
            }
        })
        .collect();
    by_source.sort_by(|a, b| cmp_cost_then_tokens(a.cost, a.tokens.processed, b.cost, b.tokens.processed));

    // series
    let series: Vec<SeriesBucket> = series_acc
        .into_iter()
        .zip(bucket_starts)
        .zip(bucket_labels)
        .map(|((acc, start_ms), label)| SeriesBucket {
            start_ms,
            label,
            cost: acc.cost.opt(),
            tokens: acc.tokens,
            messages: acc.messages,
            by_source: acc
                .by_source
                .into_iter()
                .map(|(source, (c, t))| SeriesSourceSlice { source, cost: c.opt(), tokens: t })
                .collect(),
        })
        .collect();

    // by_model
    let mut by_model: Vec<ModelRow> = model_map
        .into_iter()
        .map(|((source, provider_id, model_id), a)| {
            let cost = a.cost.opt();
            let priced = a.cost.priced;
            let sc = share_c(cost);
            let st = share_t(a.tokens.processed);
            let share = if tot_cost_val.is_some() && priced { sc } else { st };
            ModelRow {
                source,
                provider_id,
                model_id,
                cost,
                cost_is_estimate: a.cost.estimated,
                priced,
                share,
                share_cost: sc,
                share_tokens: st,
                messages: a.messages,
                tokens: a.tokens,
                cache_unknown: a.cache_unknown,
            }
        })
        .collect();
    by_model.sort_by(|a, b| cmp_cost_then_tokens(a.cost, a.tokens.processed, b.cost, b.tokens.processed));

    // by_day (terbaru dulu)
    let mut by_day: Vec<DayRow> = day_map
        .into_iter()
        .map(|(date, a)| DayRow {
            date,
            start_ms: a.start_ms,
            sessions: a.sessions.len(),
            messages: a.messages,
            cost: a.cost.opt(),
            cost_is_estimate: a.cost.estimated,
            tokens: a.tokens,
        })
        .collect();
    by_day.sort_by(|a, b| b.start_ms.cmp(&a.start_ms));

    // by_hour (khusus Day range, terbaru dulu)
    let mut by_hour: Vec<HourRow> = hour_map
        .into_iter()
        .map(|(label, a)| HourRow {
            hour: a.hour,
            label,
            start_ms: a.start_ms,
            sessions: a.sessions.len(),
            messages: a.messages,
            cost: a.cost.opt(),
            cost_is_estimate: a.cost.estimated,
            tokens: a.tokens,
        })
        .collect();
    by_hour.sort_by(|a, b| b.start_ms.cmp(&a.start_ms));

    // by_project
    let mut by_project: Vec<ProjectRow> = project_map
        .into_iter()
        .map(|(project_id, a)| {
            let cost = a.cost.opt();
            let project_name = match (&project_id, a.name) {
                (None, _) => "Chat".to_string(),
                (Some(id), None) => id.clone(),
                (Some(_), Some(n)) => n,
            };
            ProjectRow {
                project_id,
                project_name,
                sessions: a.sessions.len(),
                messages: a.messages,
                cost,
                cost_is_estimate: a.cost.estimated,
                share_cost: share_c(cost),
                share_tokens: share_t(a.tokens.processed),
                tokens: a.tokens,
            }
        })
        .collect();
    by_project.sort_by(|a, b| cmp_cost_then_tokens(a.cost, a.tokens.processed, b.cost, b.tokens.processed));

    // by_session
    let mut by_session: Vec<SessionRow> = session_map
        .into_iter()
        .map(|(session_id, a)| SessionRow {
            session_id,
            title: a.root_title.or(a.fallback_title),
            project_id: a.project_id,
            project_name: a.project_name,
            cost: a.cost.opt(),
            cost_is_estimate: a.cost.estimated,
            tokens: a.tokens,
            messages: a.messages,
            children_count: a.children.len(),
            last_ms: a.last_ms,
        })
        .collect();
    by_session.sort_by(|a, b| {
        cmp_cost_then_tokens(a.cost, a.tokens.processed, b.cost, b.tokens.processed)
            .then_with(|| b.last_ms.cmp(&a.last_ms))
    });

    UsageReport {
        total_cost: tot_cost_val,
        cost_is_estimate: total_cost.estimated,
        sessions: root_sessions.len(),
        messages: message_count,
        tokens: total_tokens,
        cache_savings: total_savings,
        cost_by_type,
        by_source,
        series,
        by_model,
        by_day,
        by_hour,
        by_project,
        by_session,
        unpriced_models: unpriced_set.into_iter().collect(),
        cache_unknown_records,
        cache_unknown_input_tokens,
        cache_unknown_cost,
    }
}

/// Bangun laporan aktivitas & insight 365 hari berakhir pada tanggal lokal `now_ms`.
pub fn build_activity(records: &[UsageRecord], now_ms: i64, tz_offset_min: i32) -> ActivityReport {
    let tz = tz_offset(tz_offset_min);
    let today = to_local_dt(now_ms, tz).date_naive();
    let first_day = today - Duration::days(364);
    let start_ms = day_start_ms(first_day, tz);
    let end_ms = day_start_ms(today + Duration::days(1), tz);

    let mut days: Vec<ActivityDay> = (0..365i64)
        .map(|i| ActivityDay { date: fmt_ymd(first_day + Duration::days(i)), tokens: 0.0, messages: 0 })
        .collect();

    let mut weekday_tokens = [0.0f64; 7];
    let mut weekday_msgs = [0usize; 7];
    let mut model_tokens: HashMap<(String, String), f64> = HashMap::new();
    let mut source_tokens: HashMap<String, f64> = HashMap::new();
    let mut total_tokens = 0.0;
    let mut total_messages = 0usize;

    for rec in records {
        if rec.completed_ms < start_ms || rec.completed_ms >= end_ms {
            continue;
        }
        let dt = to_local_dt(rec.completed_ms, tz);
        let day_date = dt.date_naive();
        let idx = (day_date - first_day).num_days();
        if !(0..365).contains(&idx) {
            continue;
        }
        let toks = rec.total_tokens();
        let d = &mut days[idx as usize];
        d.tokens += toks;
        d.messages += 1;

        let wd = dt.weekday().num_days_from_monday() as usize;
        weekday_tokens[wd] += toks;
        weekday_msgs[wd] += 1;

        *model_tokens.entry((rec.provider_id.clone(), rec.model_id.clone())).or_insert(0.0) += toks;
        *source_tokens.entry(rec.source.clone()).or_insert(0.0) += toks;
        total_tokens += toks;
        total_messages += 1;
    }

    let active_days = days.iter().filter(|d| d.messages > 0).count();

    // Current streak: mulai dari hari ini; bila hari ini kosong, hitung mundur dari kemarin.
    let mut current_streak = 0usize;
    let start_idx = if days[364].messages > 0 {
        Some(364usize)
    } else if days[363].messages > 0 {
        Some(363usize)
    } else {
        None
    };
    if let Some(mut i) = start_idx {
        loop {
            if days[i].messages > 0 {
                current_streak += 1;
                if i == 0 {
                    break;
                }
                i -= 1;
            } else {
                break;
            }
        }
    }

    // Longest streak (seri → pilih yang lebih baru).
    let mut longest_streak = 0usize;
    let mut longest_start: Option<String> = None;
    let mut longest_end: Option<String> = None;
    let mut run_len = 0usize;
    let mut run_start_idx = 0usize;
    for (i, d) in days.iter().enumerate() {
        if d.messages > 0 {
            if run_len == 0 {
                run_start_idx = i;
            }
            run_len += 1;
            if run_len >= longest_streak {
                longest_streak = run_len;
                longest_start = Some(days[run_start_idx].date.clone());
                longest_end = Some(d.date.clone());
            }
        } else {
            run_len = 0;
        }
    }

    // Peak day
    let peak_day = days
        .iter()
        .filter(|d| d.messages > 0)
        .max_by(|a, b| a.tokens.total_cmp(&b.tokens).then_with(|| a.date.cmp(&b.date)))
        .cloned();

    // Busiest weekday
    let busiest_weekday = (0..7)
        .filter(|&w| weekday_msgs[w] > 0)
        .max_by(|&a, &b| weekday_tokens[a].total_cmp(&weekday_tokens[b]).then_with(|| weekday_msgs[a].cmp(&weekday_msgs[b])))
        .map(|w| WeekdayStat { weekday: w as u8, tokens: weekday_tokens[w], messages: weekday_msgs[w] });

    // Distribusi model & top_model
    let mut model_usage: Vec<ModelShare> = model_tokens
        .into_iter()
        .map(|((provider_id, model_id), tokens)| ModelShare {
            provider_id,
            model_id,
            tokens,
            share: if total_tokens > 0.0 { (tokens / total_tokens).clamp(0.0, 1.0) } else { 0.0 },
        })
        .collect();
    model_usage.sort_by(|a, b| b.tokens.total_cmp(&a.tokens).then_with(|| a.model_id.cmp(&b.model_id)));

    let top_model = model_usage.first().map(|m| {
        let id = if m.provider_id.is_empty() { m.model_id.clone() } else { format!("{}/{}", m.provider_id, m.model_id) };
        TopShare { id, label: m.model_id.clone(), tokens: m.tokens, share: m.share }
    });

    // Top source
    let top_source = source_tokens
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .map(|(src, tokens)| TopShare {
            label: source_display_label(&src),
            id: src,
            tokens,
            share: if total_tokens > 0.0 { (tokens / total_tokens).clamp(0.0, 1.0) } else { 0.0 },
        });

    ActivityReport {
        days,
        active_days,
        current_streak,
        longest_streak,
        longest_streak_start: longest_start,
        longest_streak_end: longest_end,
        peak_day,
        busiest_weekday,
        top_model,
        top_source,
        total_tokens,
        total_messages,
        model_usage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::pricing::ModelPrice;
    use chrono::TimeZone;

    fn utc_ms(y: i32, m: u32, d: u32, h: u32, min: u32) -> i64 {
        chrono::Utc.with_ymd_and_hms(y, m, d, h, min, 0).unwrap().timestamp_millis()
    }

    fn mk_rec(
        mid: &str,
        sid: &str,
        root_sid: &str,
        proj: Option<(&str, &str)>,
        source: &str,
        provider: &str,
        model: &str,
        completed_ms: i64,
        input_uncached: f64,
        cache_read: f64,
        output: f64,
        cost_reported: Option<f64>,
    ) -> UsageRecord {
        UsageRecord {
            message_id: mid.into(),
            session_id: sid.into(),
            root_session_id: root_sid.into(),
            project_id: proj.map(|(id, _)| id.into()),
            project_name: proj.map(|(_, n)| n.into()),
            session_title: Some(format!("Sesi {root_sid}")),
            source: source.into(),
            provider_id: provider.into(),
            model_id: model.into(),
            created_ms: completed_ms - 1000,
            completed_ms,
            input_uncached,
            cache_read,
            cache_write: 0.0,
            output,
            reasoning: 0.0,
            cost_reported,
            cache_known: None,
        }
    }

    fn sample_prices() -> PriceBook {
        let mut b = PriceBook::new();
        b.insert(
            "anthropic",
            "claude-sonnet-4-5",
            ModelPrice { input: 3.0, output: 15.0, cache_read: Some(0.3), cache_write: Some(3.75) },
        );
        b.insert(
            "openai",
            "gpt-5.2-codex",
            ModelPrice { input: 2.0, output: 10.0, cache_read: Some(0.2), cache_write: None },
        );
        b
    }

    #[test]
    fn penggabungan_anak_orkestrator_ke_sesi_utama_dan_biaya_estimasi() {
        let prices = sample_prices();
        let now = utc_ms(2026, 11, 30, 12, 0);
        let recs = vec![
            // Sesi utama memakai OpenCode (biaya nyata dilaporkan engine)
            mk_rec("m1", "main-1", "main-1", Some(("p1", "Zandor")), "opencode", "anthropic", "claude-sonnet-4-5", utc_ms(2026, 11, 30, 10, 0), 100_000.0, 500_000.0, 20_000.0, Some(0.75)),
            // Sesi anak orkestrator 1 memakai ACP Claude (biaya 0 → diestimasi dari harga API)
            mk_rec("m2", "child-1", "main-1", Some(("p1", "Zandor")), "claude", "acp-claude", "claude-sonnet-4-5-20250929", utc_ms(2026, 11, 30, 10, 5), 200_000.0, 1_000_000.0, 100_000.0, None),
            // Sesi anak orkestrator 2 memakai ACP Codex
            mk_rec("m3", "child-2", "main-1", Some(("p1", "Zandor")), "codex", "acp-codex", "gpt-5.2-codex", utc_ms(2026, 11, 30, 10, 10), 500_000.0, 0.0, 50_000.0, None),
        ];

        let rep = build_report(&recs, &prices, &UsageFilter { range: UsageRange::Week, ..Default::default() }, now, 0);
        assert_eq!(rep.sessions, 1, "anak orkestrator harus digabung ke 1 sesi utama");
        assert_eq!(rep.messages, 3);
        assert!(rep.cost_is_estimate, "karena ada catatan estimasi ACP");

        // m1 = 0.75; m2 = 0.2*3 + 1.0*0.3 + 0.1*15 = 0.6 + 0.3 + 1.5 = 2.4; m3 = 0.5*2 + 0.05*10 = 1.0 + 0.5 = 1.5 → total = 4.65
        assert!((rep.total_cost.unwrap() - 4.65).abs() < 1e-6);
        // Penghematan cache: m1 (0.5M * 2.7 = 1.35) + m2 (1.0M * 2.7 = 2.70) = 4.05
        assert!((rep.cache_savings - 4.05).abs() < 1e-6);

        assert_eq!(rep.by_session.len(), 1);
        assert_eq!(rep.by_session[0].session_id, "main-1");
        assert_eq!(rep.by_session[0].children_count, 2);
        assert_eq!(rep.by_session[0].messages, 3);
        assert!((rep.by_session[0].cost.unwrap() - 4.65).abs() < 1e-6);
        assert_eq!(rep.by_source.len(), 3);
    }

    #[test]
    fn bucket_per_jam_dan_hari_menghormati_offset_zona_waktu() {
        let prices = sample_prices();
        // 2026-11-30 18:30 UTC = 2026-12-01 01:30 WIB (+420 menit)
        let ts_wib_next_day = utc_ms(2026, 11, 30, 18, 30);
        let now = utc_ms(2026, 11, 30, 19, 15); // 2026-12-01 02:15 WIB

        let recs = vec![mk_rec(
            "m_tz",
            "s1",
            "s1",
            None,
            "opencode",
            "anthropic",
            "claude-sonnet-4-5",
            ts_wib_next_day,
            1000.0,
            0.0,
            500.0,
            Some(0.01),
        )];

        // Dalam WIB (+420): jatuh pada 2026-12-01 jam 01:00
        let rep_day_wib = build_report(&recs, &prices, &UsageFilter { range: UsageRange::Day, ..Default::default() }, now, 420);
        assert_eq!(rep_day_wib.series.len(), 24);
        assert_eq!(rep_day_wib.by_day.len(), 1);
        assert_eq!(rep_day_wib.by_day[0].date, "2026-12-01");
        assert_eq!(rep_day_wib.by_hour.len(), 1);
        assert_eq!(rep_day_wib.by_hour[0].hour, 1);
        assert_eq!(rep_day_wib.by_hour[0].label, "2026-12-01 01:00");

        // Dalam UTC (0): jatuh pada 2026-11-30 jam 18:00
        let rep_day_utc = build_report(&recs, &prices, &UsageFilter { range: UsageRange::Day, ..Default::default() }, now, 0);
        assert_eq!(rep_day_utc.by_day[0].date, "2026-11-30");
        assert_eq!(rep_day_utc.by_hour[0].hour, 18);
        assert_eq!(rep_day_utc.by_hour[0].label, "2026-11-30 18:00");
    }

    #[test]
    fn model_tanpa_harga_menghasilkan_cost_none_dan_tercatat_unpriced() {
        let prices = PriceBook::new();
        let now = utc_ms(2026, 11, 30, 12, 0);
        let recs = vec![mk_rec(
            "m_local",
            "s1",
            "s1",
            None,
            "opencode",
            "ollama",
            "qwen3:8b",
            utc_ms(2026, 11, 30, 11, 0),
            4000.0,
            0.0,
            1000.0,
            None,
        )];

        let rep = build_report(&recs, &prices, &UsageFilter { range: UsageRange::Week, ..Default::default() }, now, 0);
        assert_eq!(rep.total_cost, None, "semua model tanpa harga → total_cost wajib None, bukan Some(0.0)");
        assert!(!rep.cost_is_estimate);
        assert_eq!(rep.tokens.processed, 5000.0);
        assert_eq!(rep.by_model.len(), 1);
        assert!(!rep.by_model[0].priced);
        assert_eq!(rep.by_model[0].cost, None);
        assert_eq!(rep.unpriced_models, vec!["ollama/qwen3:8b".to_string()]);
        assert_eq!(rep.by_project.len(), 1);
        assert_eq!(rep.by_project[0].project_id, None);
        assert_eq!(rep.by_project[0].project_name, "Chat");
    }

    #[test]
    fn aktivitas_streak_hari_ini_kosong_dan_hari_pekan_tersibuk() {
        // 2026-11-30 adalah Senin (weekday = 0).
        // Aktivitas: 27 Nov (Jumat), 28 Nov (Sabtu), 29 Nov (Minggu) → 3 hari beruntun, hari ini (30 Nov) kosong.
        // Plus rentetan lama lebih panjang: 1..5 Nov (5 hari), dengan 3 Nov (Selasa) punya token sangat besar.
        let now = utc_ms(2026, 11, 30, 15, 0);
        let mk = |id: &str, d: u32, toks: f64, src: &str, model: &str| {
            mk_rec(id, "s1", "s1", None, src, "anthropic", model, utc_ms(2026, 11, d, 10, 0), toks, 0.0, 0.0, None)
        };
        let recs = vec![
            mk("a1", 1, 1000.0, "opencode", "claude-sonnet-4-5"),
            mk("a2", 2, 1000.0, "opencode", "claude-sonnet-4-5"),
            mk("a3", 3, 50_000.0, "claude", "claude-opus-4-6"), // Selasa (weekday = 1)
            mk("a4", 4, 1000.0, "opencode", "claude-sonnet-4-5"),
            mk("a5", 5, 1000.0, "opencode", "claude-sonnet-4-5"),
            // Rentetan saat ini berakhir kemarin (27, 28, 29 Nov)
            mk("b1", 27, 2000.0, "opencode", "claude-sonnet-4-5"),
            mk("b2", 28, 2000.0, "opencode", "claude-sonnet-4-5"),
            mk("b3", 29, 2000.0, "opencode", "claude-sonnet-4-5"),
        ];

        let act = build_activity(&recs, now, 0);
        assert_eq!(act.days.len(), 365);
        assert_eq!(act.days[364].date, "2026-11-30");
        assert_eq!(act.days[364].messages, 0);
        assert_eq!(act.active_days, 8);
        assert_eq!(act.current_streak, 3, "streak tetap 3 walau hari ini masih kosong");
        assert_eq!(act.longest_streak, 5);
        assert_eq!(act.longest_streak_start.as_deref(), Some("2026-11-01"));
        assert_eq!(act.longest_streak_end.as_deref(), Some("2026-11-05"));
        assert_eq!(act.peak_day.as_ref().unwrap().date, "2026-11-03");
        assert_eq!(act.peak_day.as_ref().unwrap().tokens, 50_000.0);
        assert_eq!(act.busiest_weekday.as_ref().unwrap().weekday, 1, "Selasa tersibuk");
        assert_eq!(act.top_model.as_ref().unwrap().label, "claude-opus-4-6");
        assert_eq!(act.top_source.as_ref().unwrap().label, "Claude Code");
        assert_eq!(act.total_messages, 8);
        assert_eq!(act.total_tokens, 60_000.0);

        // Jika kemarin juga kosong → current_streak = 0
        let recs_old = vec![mk("c1", 10, 1000.0, "opencode", "claude-sonnet-4-5")];
        let act_old = build_activity(&recs_old, now, 0);
        assert_eq!(act_old.current_streak, 0);
        assert_eq!(act_old.longest_streak, 1);
    }

    #[test]
    fn filter_sumber_dan_project_serta_jumlah_bucket_rentang() {
        let prices = sample_prices();
        let now = utc_ms(2026, 11, 30, 12, 0);
        let recs = vec![
            mk_rec("m1", "s1", "s1", Some(("p1", "Alpha")), "opencode", "anthropic", "claude-sonnet-4-5", utc_ms(2026, 11, 30, 9, 0), 1000.0, 0.0, 500.0, Some(0.05)),
            mk_rec("m2", "s2", "s2", None, "claude", "acp-claude", "claude-sonnet-4-5", utc_ms(2026, 11, 29, 9, 0), 2000.0, 0.0, 1000.0, None),
        ];

        // Filter hanya sumber "claude"
        let only_claude = build_report(
            &recs,
            &prices,
            &UsageFilter { range: UsageRange::Month, source: Some("claude".into()), project_id: None },
            now,
            0,
        );
        assert_eq!(only_claude.messages, 1);
        assert_eq!(only_claude.series.len(), 30);
        assert_eq!(only_claude.by_source.len(), 1);
        assert_eq!(only_claude.by_source[0].label, "Claude Code");

        // Filter hanya sesi Chat (tanpa project)
        let only_chat = build_report(
            &recs,
            &prices,
            &UsageFilter { range: UsageRange::Quarter, source: None, project_id: Some(CHAT_PROJECT_FILTER.into()) },
            now,
            0,
        );
        assert_eq!(only_chat.messages, 1);
        assert_eq!(only_chat.series.len(), 90);
        assert_eq!(only_chat.by_project[0].project_id, None);
        assert_eq!(only_chat.by_project[0].project_name, "Chat");

        // Filter hanya project "p1" pada rentang 1 tahun
        let only_p1 = build_report(
            &recs,
            &prices,
            &UsageFilter { range: UsageRange::Year, source: None, project_id: Some("p1".into()) },
            now,
            0,
        );
        assert_eq!(only_p1.messages, 1);
        assert_eq!(only_p1.series.len(), 365);
        assert_eq!(only_p1.by_project[0].project_name, "Alpha");
    }

    #[test]
    fn laporan_menandai_catatan_tanpa_rincian_cache_dan_porsi_biayanya() {
        let mut prices = sample_prices();
        prices.insert(
            "google",
            "gemini-2.5-pro",
            ModelPrice { input: 1.25, output: 10.0, cache_read: Some(0.31), cache_write: None },
        );
        let now = utc_ms(2026, 11, 30, 12, 0);

        // 1. OpenCode lama (cache_known=None, cache=0) -> dianggap diketahui
        let r_oc = mk_rec(
            "m_oc",
            "s1",
            "s1",
            None,
            "opencode",
            "anthropic",
            "claude-sonnet-4-5",
            utc_ms(2026, 11, 30, 9, 0),
            100_000.0,
            0.0,
            10_000.0,
            Some(0.45),
        );
        // 2. ACP Antigravity lama (cache_known=None, cache=0) -> tidak diketahui; input_cost = 1.0M * 1.25 = 1.25
        let r_agy = mk_rec(
            "m_agy",
            "s2",
            "s2",
            None,
            "antigravity",
            "acp-antigravity",
            "gemini-2.5-pro",
            utc_ms(2026, 11, 30, 10, 0),
            1_000_000.0,
            0.0,
            20_000.0,
            None,
        );
        // 3. ACP Claude baru dengan cache_known = Some(true) walau cache = 0 -> diketahui
        let mut r_claude_known = mk_rec(
            "m_cl_ok",
            "s3",
            "s3",
            None,
            "claude",
            "acp-claude",
            "claude-sonnet-4-5",
            utc_ms(2026, 11, 30, 10, 30),
            200_000.0,
            0.0,
            10_000.0,
            None,
        );
        r_claude_known.cache_known = Some(true);
        // 4. ACP Antigravity model tanpa harga, cache_known = Some(false) -> tetap masuk count & input_tokens, cost = 0
        let mut r_agy_unpriced = mk_rec(
            "m_agy_u",
            "s4",
            "s4",
            None,
            "antigravity",
            "acp-antigravity",
            "gemini-khayalan",
            utc_ms(2026, 11, 30, 11, 0),
            500_000.0,
            0.0,
            5_000.0,
            None,
        );
        r_agy_unpriced.cache_known = Some(false);

        let rep = build_report(
            &[r_oc, r_agy, r_claude_known, r_agy_unpriced],
            &prices,
            &UsageFilter { range: UsageRange::Week, ..Default::default() },
            now,
            0,
        );

        assert_eq!(rep.cache_unknown_records, 2);
        assert!((rep.cache_unknown_input_tokens - 1_500_000.0).abs() < 1e-6);
        // Hanya porsi biaya input estimasi dari m_agy (1.25 USD), tidak termasuk biaya output (0.20)
        assert!((rep.cache_unknown_cost - 1.25).abs() < 1e-6);

        let src_agy = rep.by_source.iter().find(|s| s.source == "antigravity").unwrap();
        let src_oc = rep.by_source.iter().find(|s| s.source == "opencode").unwrap();
        let src_cl = rep.by_source.iter().find(|s| s.source == "claude").unwrap();
        assert!(src_agy.cache_unknown);
        assert!(!src_oc.cache_unknown);
        assert!(!src_cl.cache_unknown);

        let mod_agy = rep.by_model.iter().find(|m| m.model_id == "gemini-2.5-pro").unwrap();
        let mod_agy_u = rep.by_model.iter().find(|m| m.model_id == "gemini-khayalan").unwrap();
        let mod_cl = rep.by_model.iter().find(|m| m.source == "claude").unwrap();
        assert!(mod_agy.cache_unknown);
        assert!(mod_agy_u.cache_unknown);
        assert!(!mod_cl.cache_unknown);
    }
}
