# ADR-087 — Buku Besar Pemakaian Token & Biaya (Usage Ledger)

Tanggal: 30-11-2026 · Status: diterima (implementasi backend) · Menambah: ADR-018 (prinsip jujur), ADR-083 (ACP),
ADR-084 (lokasi data), ADR-086 (mode Orkestrator)

## Konteks

Pengguna Zandor ingin halaman **Usage** untuk memantau pemakaian token, estimasi & realisasi biaya, penghematan prompt
cache, batas/kuota provider, peta aktivitas 1 tahun, serta rincian per project dan per sesi. Sesi di Zandor bisa berjalan
di engine **OpenCode** maupun lewat **agent ACP** (Claude Code, Codex, Gemini/Antigravity) dengan mode Orkestrator yang
memiliki sesi anak.

Ada dua persoalan teknis yang harus diputuskan di lapisan data:
1. Riwayat sesi tersebar di database engine OpenCode (terindeks per folder project dan per folder sesi Chat) dan transkrip
   lokal ACP (`<app_data>/acp/sessions/*.json`). Memindai semua sesi lewat HTTP di setiap pembukaan halaman Usage terlalu
   lambat.
2. Agent ACP berjalan memakai langganan CLI pengguna sehingga tidak melaporkan biaya dolar (`cost == 0` / tidak ada), dan
   `TokenUsage` sebelumnya menggabungkan token cache ACP ke dalam `input` (sebagai ukuran konteks) tanpa kolom cache terpisah.

## Keputusan (dipilih pemilik, 30-11-2026)

1. **Hanya sesi Zandor.** Buku besar hanya mencatat sesi yang berjalan melalui Zandor (engine OpenCode + agent ACP).
   Zandor **tidak** membaca log CLI eksternal (`~/.claude`, `~/.codex`, dsb.) agar angka konsisten dengan aktivitas di
   dalam Zandor dan menjaga batas privasi.
2. **Buku besar lokal append-only per bulan (JSONL).** Setiap pesan asisten yang **selesai** (`completed` terisi) dan
   memiliki token > 0 dicatat sebagai satu `UsageRecord` di `<app_data>/usage/ledger-YYYY-MM.jsonl` (partisi bulan UTC).
   Saat dimuat, entri dideduplikasi berdasarkan `message_id` dengan aturan **catatan terakhir menang**.
3. **Pemisahan token cache dan penanda ketidakpastian tanpa merusak ukuran konteks.** `TokenUsage` menambah `cache_read`,
   `cache_write`, dan `cache_reported: bool`; `UsageRecord` menambah `cache_known: Option<bool>` (skip bila `None`).
   - Pada **OpenCode**, `tokens.input` dari engine sudah berupa `nonCachedInputTokens` (terpisah dari `tokens.cache.{read,write}`),
     sehingga `UsageRecord.input_uncached = tokens.input` dan `cache_known = Some(true)`.
   - Pada **ACP**, `tokens_from_usage` tetap menjumlahkan `inputTokens + cachedReadTokens + cachedWriteTokens` ke field
     `input` agar perhitungan ukuran konteks (`context_policy`/composer) tidak berubah, tetapi hanya menyertakan objek
     `cache: { read, write }` bila salah satu field cache benar-benar hadir di payload `usage` ACP. Dengan begitu
     `record_from_message` dapat membedakan "agent melaporkan cache = 0" (`Some(true)`) dari "rincian cache tidak
     dilaporkan / transkrip lama" (`Some(false)`). Untuk catatan ledger lama (`None`), `usage_ledger::cache_known(rec)`
     menganggap OpenCode diketahui dan ACP dengan `cache_read == cache_write == 0` tidak diketahui. Laporan mengekspos
     `cache_unknown_records`, `cache_unknown_input_tokens`, `cache_unknown_cost`, serta bendera `cache_unknown` pada
     `SourceRow`/`ModelRow` agar UI dapat menjelaskan risiko overestimate biaya input secara jujur (ADR-018).
4. **Biaya nyata dulu, estimasi API sebagai cadangan, tanpa harga = `None` (ADR-018).**
   - Bila engine melaporkan `cost > 0`, angka nyata itu dipakai (`cost_is_estimate = false`).
   - Bila biaya terlapor tidak ada atau `0` (mis. agent ACP langganan), biaya diestimasi dari tarif API resmi di katalog
     engine (`/provider` seluruh katalog + `/config/providers` override) yang di-cache ke `<app_data>/usage/prices.json`,
     dan ditandai `cost_is_estimate = true`. Nama model ACP dinormalkan untuk dicocokkan ke katalog `anthropic/*`,
     `openai/*`, `google/*`.
   - Model yang tidak memiliki harga di katalog menghasilkan `cost = None` ("Tanpa harga") dan masuk `unpriced_models`,
     **bukan** `$0.00`.
5. **Perekaman langsung + backfill satu kali di latar.**
   - `UsageStore` (entitas global GPUI) mengamati `ChatStore` dan langsung merekam pesan asisten yang baru selesai tanpa
     memblokir thread UI (append disk di `background_spawn`).
   - `UsageStore::backfill(cx)` memindai seluruh project terdaftar, folder Chat (+ legacy ADR-084), worktree anak orkestrator,
     dan berkas transkrip ACP lokal secara sekuensial di latar. Setelah sukses pertama kali, penanda `lastRunMs` disimpan ke
     `<app_data>/usage/state.json` agar tidak diulang tiap aplikasi dibuka. UI dapat memicu ulang lewat tombol "Perbarui".
6. **Penggabungan sesi anak orkestrator.** Setiap catatan menyimpan `session_id` asli sekaligus `root_session_id` (ID sesi
   induk dari `OrchestratorStore` atau `SessionInfo.parent_id`). Agregasi laporan menghitung jumlah sesi dan baris
   `by_session` berdasarkan `root_session_id` sehingga biaya/token agent anak dijumlahkan ke sesi utamanya (dengan
   `children_count`).

## Berkas & Penyimpanan

Semua data tersimpan di `<app_data>/usage/` (`%APPDATA%\ZandorDev\usage\` pada dev, `%APPDATA%\Zandor\usage\` pada rilis):

- `ledger-YYYY-MM.jsonl` — catatan pemakaian per pesan asisten selesai (append-only, dedupe by `message_id`).
- `prices.json` — cache `PriceBook` dari katalog engine (tulis atomik).
- `state.json` — `BackfillState` (`doneSessions`, `totalSessions`, `lastRunMs`, `error`; tulis atomik).

## Konsekuensi

- Membuka halaman Usage instan karena membaca ledger lokal di memori dan menghitung agregasi murni (`build_report`,
  `build_activity`) tanpa panggilan jaringan.
- Harga estimasi mencerminkan katalog `models.dev` yang dibawa engine OpenCode saat ini; tarif historis atau diskon
  kontrak khusus dapat berbeda dari tagihan aktual (ditandai jelas sebagai estimasi).
- Pesan yang berasal dari sesi yang sudah dihapus dari engine *sebelum* backfill pertama kali dijalankan tidak dapat
  dipulihkan, tetapi catatan yang sudah masuk ledger tetap bertahan meski sesi dihapus di kemudian hari.
- Transkrip ACP lama yang ditulis sebelum penambahan field `cache.{read,write}` pada `tokens_from_usage` memiliki
  `cache_read = 0` dan `cache_write = 0`, sehingga seluruh token masukan lama masuk ke `input_uncached` (jujur sesuai data
  yang tersimpan).
