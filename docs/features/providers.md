# Fitur: Provider & model

- **Status:** selesai untuk lingkup Fase 6 dengan batasan jujur di bawah. Keputusan: ADR-034.
- **Kode:** `apps/desktop/src-tauri/src/{secrets,providers,netprobe}.rs`, `packages/core/src/providers/store.ts`,
  `apps/desktop/src/shell/{ProvidersPage,ModelPicker,provider-host}.ts(x)`.
- **Buka:** tombol roda gigi di footer Sidebar, command palette ("Kelola provider & model"), atau "Kelola provider…"
  di pemilih model.

## Spek

- **Koneksi Anda**: kartu per koneksi dengan jenis, base URL, lencana _kunci tersimpan_, lencana _tersambung ke engine_
  (dari engine), daftar model dengan tombol **Uji** (hasil: OK + latensi, atau kategori + pesan server), ubah, hapus
  (dengan konfirmasi; kunci di keychain ikut dihapus).
- **Tambah koneksi** (dialog bertab):
  - _Endpoint kustom_: nama, base URL OpenAI-compatible, kunci; **Ambil daftar model** (`GET /models`), centang model,
    tambah model manual.
  - _Lokal_: **Deteksi Ollama / LM Studio** (port 11434/1234) → satu klik tambah; atau preset yang mengisi base URL.
  - _Provider katalog_: cari dari katalog engine (236 provider), hubungkan dengan kunci API.
  - _Sign-in_: provider dengan login akun (OAuth) menurut engine; mendukung metode otomatis (menunggu browser) dan metode
    kode.
- **Pemilih model**: pencarian fokus otomatis, grup Disematkan lalu per provider, sematkan, uji model, "Kelola provider…".
- Simpan/hapus memulai ulang engine sebentar agar konfigurasi terbaca.

## Keamanan

Kunci hanya di keychain OS dan di environment proses engine; tidak di berkas, konfigurasi, log, state UI, atau repo.
Plugin guard membersihkan `ZANDOR_SECRET_*` dari proses anak engine. `providers.json` lama yang berisi kunci dimigrasikan
otomatis.

## Belum / terbatas

Provider katalog yang butuh data tambahan (Account ID dsb.), login OAuth sungguhan belum diuji manusia, model lokal
sungguhan belum diuji (tak ada Ollama/LM Studio di mesin pengembang), macOS/Linux.

## Cara test

- Otomatis: `cargo test -p zandor-desktop` (keychain nyata, probe/ping), `bun run test`, `bun x playwright test providers`,
  smoke native.
- Manual: tambah endpoint (mis. `http://localhost:8045/v1`) → Ambil daftar model → Simpan → Uji model → buka
  Windows "Credential Manager" dan lihat entri `id.web.zandor`; pastikan `providers.json` tidak berisi kunci.

## Tambah koneksi (ADR-055)

Tambah/ubah koneksi adalah **tampilan inline** (bukan popup) di Pengaturan › Provider dan model dan di halaman Provider:
tab Endpoint kustom, Lokal, Katalog provider, dan Masuk (OAuth lewat engine).

## Akun ganda (ADR-056, diperbarui 29-11-2026)

- Satu provider bisa punya beberapa akun/kunci (tab Katalog untuk provider berkunci). Daftar akun:
  **Aktif** / **Gunakan** / ganti nama / hapus (konfirmasi) / **Tambah akun**. Kunci per akun di keychain
  (`provider:<id>#<akun>`); kunci akun aktif disalin ke `provider:<id>` yang dipakai engine; beralih akun memulai ulang
  engine. `providers.json` hanya menyimpan id+label akun (tanpa kunci).
- **OpenWork (dihapus di GPUI, 29-11-2026):** fitur dan tampilan "Masuk dengan OpenWork" (kartu OpenWork Cloud, device
  flow, `mod openwork`, dan string `ow.*`) telah dihapus dari `apps/desktop-gpui`. Provider `openwork` lama (jika sudah
  tersimpan sebelumnya) tetap tampil sebagai endpoint kustom biasa dan bisa dikelola/dihapus di daftar provider.
- **Batasan**: OAuth lewat engine tetap satu login per provider (engine menyimpan satu kredensial); untuk banyak akun
  pakai kunci API. Hanya satu akun aktif sekaligus (tanpa failover otomatis).

## Pengaturan › Provider dan model (ADR-054)

- Model bawaan chat dan generate gambar (gambar: preferensi saja, fiturnya belum ada).
- **Model peran — model kecil** (17-11-2026): opencode `small_model` untuk tugas ringan (judul sesi, ringkasan).
  Disimpan Rust di `<app_data>/model-roles.json` (`{"small":"provider/model"}`, divalidasi), dimasukkan ke
  `OPENCODE_CONFIG_CONTENT` saat engine dimulai; UI menawarkan **Mulai ulang engine sekarang** setelah diubah. Otomatis =
  kunci tidak ditulis (engine memilih sendiri). Model tersimpan yang hilang dari daftar ditampilkan "(tidak tersedia)".
  Di build web kontrolnya nonaktif dengan alasan. Tidak memakai `PATCH /config` engine karena itu menulis berkas config
  ke folder project pengguna.
- **Model memori: tidak dibuat.** Plugin memori tidak memanggil model sendiri; catatan memori dan draf skill ditulis oleh
  agent sesi dengan model aktifnya, jadi pengaturan "model memori" tidak akan berpengaruh (UI palsu, ADR-018). Baru masuk
  akal bila kelak ada ekstraksi memori otomatis di latar.
- Provider: id, nama tampilan, protokol API, base URL, kunci (keychain), ambil model; edit/hapus.
- Pengelola model: pencarian, kelompokkan (tanpa/keluarga/kemampuan), pilih semua/batalkan semua, saklar tampil di
  pemilih composer, lencana kemampuan (konteks, keluaran, reasoning, alat, lampiran, varian), ubah kemampuan model kustom.
- Logo provider/model: otomatis dari nama, atau unggah sendiri (dikecilkan, disimpan lokal).
- Test: `packages/core/src/models/prefs.test.ts`, `providers.test.ts`, `chat.test.ts`, `ModelLogo.test.tsx`,
  `logo-file.test.ts`, cargo `providers::tests`, e2e `model-settings.spec.ts`.

## Info model hasil fetch

`GET {base}/models` standar hanya memberi `id`. Bila endpoint menambah metadata (OpenRouter: `context_length`,
`top_provider.max_completion_tokens`, `supported_parameters`, `architecture.input_modalities`; LM Studio:
`max_context_length`, `capabilities`, `type`; vLLM: `max_model_len`), Zandor menampilkannya (nama, konteks, keluaran,
reasoning, alat, lampiran) dan menyimpannya bersama koneksi. Ollama (`/v1/models`) tidak memberi metadata; isi manual.
Tes: `model-info.test.ts`, cargo `netprobe::model_info_reads_openrouter_and_lmstudio_fields`, e2e `providers.spec.ts`.
Pilih semua / Batalkan semua tersedia di daftar hasil fetch (mengikuti filter pencarian).

## Agent CLI dengan langganan (ACP, GPUI, ADR-083)

- **Apa:** Claude Code, Codex, dan Gemini (Antigravity) dijalankan lewat Agent Client Protocol, memakai login CLI resmi
  di mesin pengguna. Zandor tidak menyimpan token. Kode ada di `apps/desktop-gpui/src/core/acp/` dan
  `shell/acp_section.rs`.
- **Persiapan pengguna:**
  1. Pasang CLI dan login (`claude auth login`, `codex login`, `agy`).
  2. Buka Pengaturan > Model > Agent CLI. Aktifkan agent; bila diminta, tekan **Pasang adaptor** (butuh Node.js + npm).
  3. Model muncul di pemilih model dengan nama provider agent itu.
- **Status yang ditampilkan:** CLI tidak ditemukan, Adaptor belum dipasang, Node.js tidak ada, Perlu login, Galat
  (dengan pesan agent), Belum diuji, atau Siap · N model. Tombol **Uji koneksi** membuka sesi sementara dan mengambil
  daftar model.
- **Data:**
  - `<data>/acp/agents.json`: aktif/nonaktif, perintah kustom.
  - `acp/models.json`: cache daftar model.
  - `acp/sessions/<id>.json`: transkrip giliran ACP.
  - `acp/tools/`: adaptor npm.
  - `acp/scratch/`: sesi uji.
- **Alat dan konteks Zandor (ADR-085):** tiap sesi ACP mendapat server MCP `zandor` (exe Zandor dengan `--zandor-mcp`)
  berisi tool yang sama dengan plugin OpenCode: `zandor_app` (panel, Browser, Dokumen, terminal, pengaturan),
  `zandor_browser`, `zandor_image`, `zandor_question` (kartu pertanyaan), `zandor_suggest_project`, `job_*` (panel Jobs),
  `memory_*`, `skill_list`/`skill_load`/`skill_propose`. Izin: `job_*` dinilai seperti perintah shell, tool Zandor lain
  disetujui otomatis (seperti tool plugin OpenCode). Edit agent tampil di panel Changes/Ikhtisar dan bisa di-Rewind;
  composer menampilkan perintah garis miring milik agent. Blok `<zandor-system>` (aturan berkas, alat, memori, sematan, skill, lingkup Chat) dikirim di awal
  giliran bila isinya berubah. Path berkas tool dinormalkan ke absolut sehingga bisa dibuka di panel Dokumen.
- **Revert/unrevert (`/undo`, `/redo`, Rewind):** pesan ACP yang di-revert disimpan di `acp/sessions/<id>.json`
  (`reverted`) beserta isi berkas sebelum dipulihkan; unrevert menulis berkas itu kembali, memunculkan pesan lagi, dan
  memakai lagi sesi agent lama. Prompt berikutnya mengesahkan revert (simpanan dibuang), seperti OpenCode. `/undo` pada
  giliran agent ACP memulihkan berkas lewat patch transkrip (engine tidak punya snapshot edit agent).
- **Compact:** agent yang mengiklankan `/compact` (Claude Code, Codex, Antigravity) meringkas sendiri. Agent lain
  diringkas Zandor: ringkasan ditulis model di sesi sekali pakai, disimpan sebagai pesan, lalu sesi agent diganti dan
  giliran berikutnya hanya membawa ringkasan + pesan sesudahnya.
- **Ganti model/engine di tengah sesi:** riwayat ikut otomatis. Sesama engine OpenCode memakai riwayat asli; ke/dari
  agent ACP atau antar agent dioper sebagai teks yang ukurannya mengikuti jendela model tujuan (mulai dari ringkasan
  terakhir, tujuan awal + pertukaran terakhir didahulukan). Bila riwayat lebih besar dari anggaran model tujuan dan
  auto compact aktif, sesi diringkas dulu dengan model lama (toast `context.handoffCompact`).
- **Batasan:**
  - Fork pada sesi campuran urutannya belum sempurna.
  - Kompaksi otomatis dilewati untuk model ACP.
  - Ping dan uji memakai kuota langganan.
  - Agent butuh engine OpenCode berjalan, karena sesi tetap dibuat oleh OpenCode.
- **Cara test:**
  - Otomatis: `cargo test --offline acp` (unit).
  - Langsung: `ZANDOR_ACP_LIVE=<claude|codex|antigravity> ZANDOR_ACP_LIVE_CMD=node ZANDOR_ACP_LIVE_ARGS=<adaptor>/dist/index.js cargo test --offline live_acp -- --ignored --nocapture`.
    Untuk Antigravity, isi `ZANDOR_ACP_LIVE_CMD` dengan jalur `agy.exe` dan `ZANDOR_ACP_LIVE_ARGS=acp`.
    Tambah `ZANDOR_MCP_EXE=<salinan target/debug/zandor-gpui.exe>` untuk menguji alat Zandor (agent memanggil `job_start`).
