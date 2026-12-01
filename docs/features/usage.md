# Fitur Usage — Kontrak Backend & API untuk UI

Basis: [ADR-087](../decisions/ADR-087-usage-ledger.md), ADR-018 (prinsip jujur), ADR-083 (ACP), ADR-086 (mode Orkestrator).

Dokumen ini menjadi kontrak antara lapisan backend (`core/{pricing,usage_ledger,usage_report,quota}.rs`) dan halaman
UI Usage yang akan dibangun di `shell/`.

## 1. Gambaran Modul

| Modul | Tanggung jawab |
| --- | --- |
| `src/core/types.rs` | `TokenUsage` dengan `cache_read`, `cache_write`, dan penanda `cache_reported: bool`. |
| `src/core/acp/convert.rs` | `tokens_from_usage` mengisi `cache.{read,write}` hanya bila field cache ada di payload ACP (membedakan cache=0 vs tidak dilaporkan) sambil menjaga `input` = ukuran konteks total. |
| `src/core/pricing.rs` | `ModelPrice`, `PriceBook` (cache `<app_data>/usage/prices.json`), pencocokan model ACP ke tarif API resmi, `estimate_cost`, `estimate_cost_breakdown`, `cache_savings`. |
| `src/core/usage_ledger.rs` | `UsageRecord` (termasuk `cache_known: Option<bool>`), `cache_known(rec)`, ledger JSONL bulanan (`<app_data>/usage/ledger-YYYY-MM.jsonl`), `BackfillState` (`state.json`), entitas global `UsageStore` (observer `ChatStore` + `backfill`). |
| `src/core/usage_report.rs` | Fungsi murni `build_report`, `build_activity`, `local_tz_offset_min`, dan seluruh struct laporan UI (termasuk penanda catatan tanpa rincian cache). |
| `src/core/quota.rs` | `QuotaStore` + helper `entries()`, `ensure_many()`, `refresh_many()`, `limit_providers(cx)`, `collect_limit_providers(...)`, `QuotaWindow::period_ms`, dan `elapsed_fraction(w, now_ms)` untuk tab **Batas**. |

## 2. Cara Akses dari UI GPUI

`UsageStore` sudah diinisialisasi otomatis di `core::services::init(cx)` dan dibatalkan bersih di `core::services::shutdown(cx)`.

### Mengamati perubahan (reaktif)

```rust
let usage = crate::core::usage_ledger::UsageStore::global(cx);
cx.observe(&usage, |this, _, cx| cx.notify()).detach();
```

### Membaca laporan & status

```rust
use crate::core::usage_ledger::UsageStore;
use crate::core::usage_report::{UsageFilter, UsageRange, CHAT_PROJECT_FILTER};

let store = UsageStore::global(cx);
let u = store.read(cx);

let loaded: bool = u.is_loaded();
let bf = u.backfill_state(); // BackfillState { running, done_sessions, total_sessions, last_run_ms, error }

let filter = UsageFilter {
    range: UsageRange::Week,
    source: None,       // atau Some("opencode" | "claude" | "codex" | "antigravity")
    project_id: None,   // atau Some(project.id) atau Some(CHAT_PROJECT_FILTER.into()) untuk Chat saja
};
let report = u.report(&filter);   // UsageReport (otomatis memakai now_ms() + zona waktu lokal OS)
let activity = u.activity();      // ActivityReport (365 hari lokal berakhir hari ini)
```

### Memicu "Perbarui" (backfill & refresh harga)

```rust
UsageStore::global(cx).update(cx, |u, cx| {
    u.backfill(cx); // menyegarkan katalog harga + memindai ulang semua sesi OpenCode & ACP di latar
});
```

- Backfill berjalan **otomatis sekali** saat engine siap pertama kali apabila `<app_data>/usage/state.json` belum memiliki
  `lastRunMs`. Setelah selesai, `lastRunMs` disimpan agar tidak memindai ulang setiap aplikasi dibuka.
- Memanggil `backfill(cx)` saat `bf.running == true` aman (diabaikan / no-op).
- Untuk menyegarkan harga model saja tanpa memindai sesi: `u.refresh_prices(cx)`.

### Tab "Batas" (Kuota Provider)

```rust
use crate::core::quota::{elapsed_fraction, limit_providers, QuotaStore};

let quota = QuotaStore::global(cx);
// Daftar provider relevan: agent ACP terdeteksi + provider terhubung yang didukung pembaca kuota + provider di ledger Usage
let provider_ids = limit_providers(cx);
quota.update(cx, |q, cx| q.ensure_many(&provider_ids, cx));
// Tombol muat ulang paksa (juga menyegarkan daftar provider terhubung di latar):
quota.update(cx, |q, cx| q.refresh_many(&provider_ids, cx));
// Baca semua entri & arsir waktu berlalu per jendela kuota:
let entries = quota.read(cx).entries();
// Untuk tiap QuotaWindow `w`: elapsed_fraction(w, now_ms) -> Option<f64> dalam 0.0..=1.0
```

- `limit_providers(cx: &App) -> Vec<String>` menggabungkan (a) agent ACP yang terpasang/terdeteksi (`enabled`, `cli.is_some()`, atau `launch.is_ok()`), (b) provider yang terhubung di engine/OpenCode atau tersimpan di `ProviderStore` yang didukung pembaca kuota (ACP, OpenRouter, DeepSeek, Moonshot, SiliconFlow, endpoint `Kind::Custom` ber-`base_url`), dan (c) semua `provider_id` yang ada di ledger Usage. Dideduplikasi dengan urutan stabil: agent ACP dulu (sesuai urutan `AGENTS`), lalu lainnya alfabetis. Provider tanpa pembaca kuota dan tanpa pemakaian tidak dimasukkan.
- `QuotaWindow::period_ms: Option<i64>` mengisi panjang jendela kuota bila diketahui dari API atau jelas dari jenis jendelanya (Claude 5 jam / 7 hari, Codex dari `limit_window_seconds` atau bawaan jendelanya, Antigravity 5 jam / mingguan); `None` untuk saldo/kredit atau jendela yang periodenya tidak dilaporkan.
- `elapsed_fraction(w: &QuotaWindow, now_ms: i64) -> Option<f64>` menghitung `1.0 - (resets_at_ms - now_ms) / period_ms` di-clamp `0.0..=1.0` (`None` bila `resets_at_ms` atau `period_ms` tidak tersedia).

## 3. Kontrak Struktur Data

### `UsageRange` & `UsageFilter`
- `UsageRange::Day`: 24 jam terakhir berakhir pada jam lokal saat ini (24 `SeriesBucket` per jam + `by_hour` terisi).
- `UsageRange::Week`: 7 hari lokal berakhir hari ini (7 `SeriesBucket` harian).
- `UsageRange::Month`: 30 hari lokal berakhir hari ini (30 `SeriesBucket` harian).
- `UsageRange::Quarter`: 90 hari lokal berakhir hari ini (90 `SeriesBucket` harian).
- `UsageRange::Year`: 365 hari lokal berakhir hari ini (365 `SeriesBucket` harian).
- `UsageFilter::project_id`: `None` = semua, `Some(CHAT_PROJECT_FILTER)` (`"__chat__"`) = hanya sesi Chat tanpa project,
  `Some(id)` = hanya project tertentu.

### `UsageReport`
- `total_cost: Option<f64>`: `None` bila semua pesan pada rentang ini tanpa harga (tampilkan `"Tanpa harga"` / `"—"`, **jangan** `"$0.00"`).
- `cost_is_estimate: bool`: `true` bila minimal satu pesan yang menyumbang ke `total_cost` memakai estimasi tarif API
  (mis. agent ACP langganan). UI wajib menandai angka biaya sebagai estimasi (mis. awalan `~` atau lencana "Estimasi").
- `sessions: usize`: jumlah `root_session_id` unik (sesi anak orkestrator sudah digabung ke sesi utama).
- `messages: usize`: jumlah pesan asisten selesai terfilter.
- `tokens: TokenTotals`: `processed`, `input_uncached`, `cache_read`, `cache_write`, `output`, `reasoning`.
- `cache_savings: f64`: total estimasi penghematan prompt cache dalam USD (`cache_read * (input - cache_read_price) / 1e6`; `0.0` bila tarif cache tidak tersedia).
- `cost_by_type: CostByType`: `input`, `cache_read`, `cache_write`, `output` (dalam USD; `output` mencakup `output + reasoning`).
- `by_source: Vec<SourceRow>`: `source`, `label` (`"OpenCode"`, `"Claude Code"`, `"Codex"`, `"Gemini (Antigravity)"`),
  `sessions`, `messages`, `cost`, `cost_is_estimate`, `tokens`, `share_cost`, `share_tokens`, `cache_unknown: bool`
  (`true` bila minimal satu catatan pada sumber ini tidak memiliki rincian cache).
- `series: Vec<SeriesBucket>`: daftar kontinu seluruh bucket waktu (`start_ms`, `label`, `cost`, `tokens`, `messages`,
  `by_source: Vec<SeriesSourceSlice>`). Bucket tanpa aktivitas tetap hadir dengan `tokens = 0.0`, `messages = 0`, `cost = None`.
- `by_model: Vec<ModelRow>`: `source`, `provider_id`, `model_id`, `cost: Option<f64>`, `cost_is_estimate`, `priced: bool`,
  `share`, `share_cost`, `share_tokens`, `messages`, `tokens`, `cache_unknown: bool` (`true` bila minimal satu catatan
  pada model ini tidak memiliki rincian cache). Model tanpa harga memiliki `priced = false, cost = None`.
- `by_day: Vec<DayRow>`: hanya hari yang aktif (urut terbaru dulu).
- `by_hour: Vec<HourRow>`: hanya jam yang aktif pada `UsageRange::Day` (kosong untuk rentang lain; urut terbaru dulu).
- `by_project: Vec<ProjectRow>`: per project + satu baris dengan `project_id: None, project_name: "Chat"` bila ada sesi Chat.
- `by_session: Vec<SessionRow>`: per `root_session_id` (`session_id`, `title`, `project_id`, `project_name`, `cost`,
  `cost_is_estimate`, `tokens`, `messages`, `children_count`, `last_ms`).
- `unpriced_models: Vec<String>`: daftar unik `"provider_id/model_id"` yang tidak memiliki biaya maupun harga di katalog.
- `cache_unknown_records: usize`: jumlah catatan terfilter yang rincian prompt cachenya tidak diketahui (`!cache_known(rec)`).
- `cache_unknown_input_tokens: f64`: total `input_uncached` dari catatan tanpa rincian prompt cache.
- `cache_unknown_cost: f64`: porsi biaya input estimasi (USD) dari catatan tanpa rincian prompt cache (biaya estimasi bisa lebih tinggi dari tagihan nyata bila prompt cache aktif di sisi provider).

### `ActivityReport`
- `days: Vec<ActivityDay>`: tepat 365 hari lokal berakhir hari ini (`date: "YYYY-MM-DD"`, `tokens`, `messages`), urut lama → baru.
- `active_days: usize`: jumlah hari dengan `messages > 0`.
- `current_streak: usize`: rentetan hari aktif hingga hari ini (tetap aktif bila hari ini masih 0 tetapi kemarin aktif; 0 bila kemarin juga 0).
- `longest_streak: usize`, `longest_streak_start: Option<String>`, `longest_streak_end: Option<String>`.
- `peak_day: Option<ActivityDay>`: hari dengan token tertinggi.
- `busiest_weekday: Option<WeekdayStat>`: `weekday: u8` (`0 = Senin .. 6 = Minggu`), `tokens`, `messages`.
- `top_model: Option<TopShare>`, `top_source: Option<TopShare>`: `id`, `label`, `tokens`, `share` (`0.0..=1.0`).
- `total_tokens: f64`, `total_messages: usize`, `model_usage: Vec<ModelShare>`.

## 4. Semantik Token per Sumber & Batasan Jujur

1. **OpenCode vs ACP:**
   - OpenCode mengirim `tokens.input` sebagai `nonCachedInputTokens` (terpisah dari `tokens.cache.{read,write}`), sehingga `cache_known` selalu `Some(true)`.
   - ACP mengirim `inputTokens`, `cachedReadTokens`, `cachedWriteTokens` terpisah; `convert::tokens_from_usage` tetap
     menjumlahkan ketiganya ke `TokenUsage.input` (dipakai untuk ukuran konteks di composer/`context_policy`), dan
     hanya menyertakan objek `cache.{read,write}` bila salah satu field cache benar-benar ada pada payload `usage`
     (juga mengenali alias `cachedInputTokens`/`cacheReadInputTokens`/`cacheWriteInputTokens`/`cacheCreationInputTokens`
     serta fallback `res._meta.quota.token_count` bila `res.usage` tidak ada). `TokenUsage.cache_reported` menandai
     keberadaan field cache tersebut, dan `record_from_message` menyimpannya sebagai `UsageRecord.cache_known: Option<bool>`.
2. **Temuan investigasi info cache per agent ACP (30-11-2026):**
   - **Claude Code (`@agentclientprotocol/claude-agent-acp` v0.109.1):** mengirim `cachedReadTokens` dan `cachedWriteTokens`
     di `session/prompt` result `usage` (`dist/v1/acp-agent.js::sessionUsage`) serta di `_meta.quota.token_count`. Notifikasi
     `usage_update` hanya mengirim `{ used, size }` (jendela konteks), tanpa rincian cache.
   - **Codex (`@agentclientprotocol/codex-acp` v2.9.0):** mengirim `cachedReadTokens` dan `cachedWriteTokens` di
     `session/prompt` result `usage` (`dist/index.js::toPromptUsage`, dengan `inputTokens` sudah dikurangi cache). Notifikasi
     `usage_update` hanya mengirim `{ used, size }`.
   - **Gemini / Antigravity (`agy acp` v1.5.20):** struct protokol ACP `messages.Usage` di biner `agy.exe` memiliki tag JSON
     `cachedReadTokens` dan `cachedWriteTokens`, dan protobuf internal `ModelUsageStats` memiliki `cache_read_tokens` (tanpa
     `cache_creation_tokens`), sedangkan `UsageUpdateSessionUpdate` hanya memuat `used`/`size`. Seluruh transkrip
     `acp-antigravity` dan `acp-claude` di `ZandorDev/acp/sessions/*.json` yang dibackfill sebelumnya direkam sebelum
     `tokens_from_usage` menyimpan objek `cache`, sehingga `info.tokens` tidak memuat `cache` sama sekali dan tercatat
     `cacheRead = cacheWrite = 0`. Untuk catatan lama (`cache_known: None`), fungsi `usage_ledger::cache_known(rec)`
     menganggap OpenCode diketahui (`true`) dan ACP dengan `cacheRead == cacheWrite == 0` tidak diketahui (`false`), lalu
     melaporkannya secara jujur lewat `UsageReport::{cache_unknown_records, cache_unknown_input_tokens, cache_unknown_cost}`
     serta `SourceRow.cache_unknown` / `ModelRow.cache_unknown`.
3. **Biaya estimasi:** tarif diambil dari katalog `models.dev` yang disediakan engine (`/provider` + `/config/providers`).
   Model lokal (Ollama, LM Studio, dll.), model gratis (`cost == 0`), atau alias ACP generik (`default`, `auto`)
   menghasilkan `None` ("Tanpa harga") sesuai ADR-018.
4. **Cakupan data:** hanya sesi Zandor (OpenCode + ACP). Sesi yang telah dihapus dari engine sebelum backfill pertama
   dijalankan tidak dapat diambil lagi. Pemakaian CLI di luar Zandor (`~/.claude`, `~/.codex`) tidak pernah dibaca.
5. **Pengubahan nama project / judul sesi:** `project_name` dan `session_title` adalah snapshot saat catatan direkam ke
   ledger. UI dapat memperkaya tampilan dengan nama terbaru dari `ProjectStore` bila `project_id`/`session_id` masih ada.

## 5. Halaman UI `/usage` (`shell/usage_page.rs`)

**Cara membuka:** menu pengguna di footer Sidebar → **Pemakaian** (ikon aktivitas), atau palet perintah (Ctrl+K) →
"Buka Pemakaian" (`app.usage`; kata kunci usage/pemakaian/biaya/token/kuota). Tombol **Kembali** di bilah atas kembali ke `/`.

**Bilah atas:** judul, status pemindaian riwayat ("Memindai riwayat n/N sesi…" + indikator `working`, atau galat dengan
sebab nyata dari `BackfillState.error`), dan tombol ikon muat ulang. Di tab Biaya/Token/Aktivitas tombol itu memanggil
`UsageStore::backfill` (yang juga menyegarkan katalog harga); di tab Batas memanggil `QuotaStore::refresh_many`.

**Bilah alat:** tab segmented tampilan (Biaya, Token, Batas, Aktivitas). Khusus Biaya/Token: Select Sumber (Semua sumber +
sumber yang pernah tercatat), Select Project (Semua project, Chat tanpa project = `CHAT_PROJECT_FILTER`, tiap project — nama
terbaru dari `ProjectStore` bila project masih ada), dan tab rentang (24 jam, 7 hari, 30 hari, 90 hari, 1 tahun). Batas tidak
memakai rentang; Aktivitas selalu 1 tahun tanpa filter.

**Tab Biaya / Token:** angka besar total (biaya `$1,342.12` atau token `238M`; label "estimasi API ⓘ" + tooltip bila
`cost_is_estimate`), jumlah sesi & pesan, daftar per sumber (titik warna, logo, sesi, nilai, porsi). Grafik area bertumpuk
per sumber (per jam untuk 24 jam, harian selainnya) dengan sumbu Y berlabel, label X awal/tengah/akhir, tooltip per bucket.
Kartu **Total** (token diproses, input cache = baca+tulis, input tanpa cache, output termasuk reasoning, penghematan cache),
**per jenis** (batang tersegmentasi Input/Baca cache/Tulis cache/Output + legenda bernilai), dan **Rincian** (tab Model/Hari
(Jam untuk 24 jam)/Project/Sesi; kolom #, nama + garis porsi berwarna sumber, Biaya, Porsi, Token; maks 100 baris, sisanya
disebut jujur). Biaya `None` = "Tanpa harga"; estimasi diberi awalan `~`. `unpriced_models` ditampilkan sebagai catatan kecil.

**Tab Batas:** satu grup per provider (ACP Claude/Codex/Antigravity + semua `provider_id` yang pernah tercatat di ledger),
`ensure_many` dipanggil saat tab dibuka. Kartu per jendela kuota: label, "n% tersisa", batang progres (warna seri provider;
peringatan/bahaya mengikuti `quota_level`), lencana reset, detail. Status jujur: memuat, lokal, belum didukung (sebab),
gagal (sebab; snapshot lama tetap tampil).

**Tab Aktivitas:** kartu Token setahun, Hari puncak (+tanggal di tooltip), Pesan, Streak saat ini, Streak terpanjang (+rentang
di tooltip); peta aktivitas 53 minggu × 7 hari (Senin di atas; intensitas = akar rasio token terhadap hari puncak, 4 tingkat),
label bulan, legenda Sedikit…Banyak, tooltip tanggal + token + pesan; Insight (sumber & model teratas, hari tersibuk, estimasi
biaya setahun) dan Pemakaian model (10 teratas, batang porsi).

**Keadaan:** memuat ledger, kosong (penjelasan kapan pemakaian tercatat), tanpa data pada filter, backfill berjalan, galat.

**Performa:** `report()`/`activity()` tidak dipanggil per render; hasil di-cache di halaman dengan kunci (filter, jumlah
catatan, jumlah harga, status/kemajuan backfill, slot 5 menit). Opsi filter dihitung ulang hanya bila jumlah catatan berubah.

**Komponen grafik reusable:** `ui/chart.rs` — `area_chart` (canvas + `PathBuilder`, bertumpuk/berlapis, grid, label sumbu,
tooltip per bucket), `segment_bar`, `heatmap` + `heat_legend`, `nice_max`. Palet seri tunggal: `Theme::chart_series()`
(gelap & terang). Demo di halaman Design System (bagian Feedback).

**Batasan:** tab Rincian memakai ukuran tab segmented standar (belum ada varian kecil); sumbu Y memakai 3 garis bantu
(0, ½, maks). Grafik kini memakai kurva monotone cubic (Fritsch–Carlson, tanpa overshoot); batang kuota diberi arsir waktu.

## Catatan uji di jendela (dev.66, 30-11-2026)

- Diuji di Zandor Dev dengan data nyata: backfill 19 sesi (87 pesan, sejak 24-11), keempat tab, rincian Model.
- Perbaikan harga dari uji: harga katalog 0/0 dulu ditolak sehingga model gratis (`deepseek-v4.1-flash-free`) tampil
  "Tanpa harga"; kini `pricing::model_price` memberi harga nol hanya bila id model memuat kata `free` (0/0 pada
  model lain tetap dianggap tidak diketahui). Alias Claude Code (`haiku`/`sonnet`/`opus`) dipetakan ke versi terbaru
  keluarganya di katalog `anthropic/` (tanpa sufiks tanggal/`-fast`).

## Catatan uji di jendela (dev.67, 30-11-2026)

- Tab Biaya: catatan "Rincian cache tidak tersedia untuk 17 pesan — biaya ±$6.84 mungkin terlalu tinggi" + ikon ⓘ di baris
  Gemini (Antigravity) dan Claude Code; kurva grafik halus dan tidak turun di bawah garis dasar.
- Tab Batas: memakai `quota::limit_providers` — Codex kini tampil walau belum tercatat di ledger. Batang kuota berisi porsi
  **terpakai**; arsir = porsi waktu jendela yang sudah berlalu, garis tipis = sekarang (pemakaian melewati garis = laju lebih
  cepat dari waktu). Arsir dinaikkan ke tint `fg` 14% agar terlihat di tema gelap.
- Lulus: tema gelap & terang, zoom 75%/100%/150%, jendela sempit (~800 px) — toolbar, kartu Total, dan kartu kuota membungkus.
- Belum diverifikasi: apakah giliran Antigravity baru mengirim `cachedReadTokens` (catatan lama memang tanpa rincian cache).
