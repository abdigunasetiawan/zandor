# Aturan Agent — Zandor

## Fokus saat ini: Rust GPUI (ADR-078)

Pengembangan aktif hanya di **`apps/desktop-gpui`** (Rust GPUI). **Jangan menambah fitur ke
Tauri/React** (`apps/desktop`, `packages/*`): itu dibekukan sebagai referensi paritas 1:1 dan sumber teks/demo. Panduan,
perintah build/tes, dan struktur: [`docs/features/gpui.md`](features/gpui.md).

## Urutan baca di awal sesi

1. `docs/agents.md` (file ini)
2. `docs/context/current.md` — kondisi saat ini, fase aktif, pekerjaan terbuka
3. `docs/roadmap.md` — fase aktif dan definisi "selesai"
4. Bila menyentuh area tertentu: `docs/architecture.md`, `docs/rules.md`, `docs/design.md`, dan ADR terkait
   di `docs/decisions/`

## Branch aktif

Kerjakan di branch pengembangan aktif (saat ini **`zandor/release`**, atau branch kerja yang sedang aktif di worktree). Jangan checkout ke branch lain kecuali diminta secara eksplisit.

## Workflow Development & Isolasi (wajib untuk semua AI)

- **Dilarang keras menyentuh Zandor terpasang:** pemilik menjalankan aplikasi Zandor produksi sehari-hari di komputernya.
  AI **tidak boleh** membaca, mengubah, menghapus, menginstal ulang, atau mematikan proses/program/data milik Zandor produksi
  (`Zandor.exe` di luar folder repo, `%LOCALAPPDATA%\Programs\Zandor\`, maupun `%APPDATA%\Zandor\`).
- **Zandor Dev terpisah penuh:** build debug (`dev.cmd`) memakai nama jendela `"Zandor Dev"`, mutex tunggal `Local\Zandor-GPUI-dev-single-instance`,
  folder data `%APPDATA%\ZandorDev`, dan proses `apps/desktop-gpui/target/run/zandor-gpui.exe`. `scripts/dev-watch.ps1` hanya
  mengelola proses di dalam folder repo.
- **Iterasi build cepat & alur banyak sesi (anti-lambat & anti-lock):**
  - `[profile.dev]` memakai `opt-level = 0, debug = 0`, sedangkan `[profile.dev.package."*"]` memakai `opt-level = 3` (agar UI GPUI mulus). Karena ~500 dependensi (`windows`, `gpui`, `webview2-com-sys`, `whisper-rs-sys`) dikompilasi `opt-level = 3`, **semua proses Cargo wajib memakai konfigurasi linker yang persis sama** lewat `%USERPROFILE%\.cargo\config.toml`:
    ```toml
    [build]
    incremental = true

    [target.x86_64-pc-windows-msvc]
    linker = "<sysroot>/lib/rustlib/x86_64-pc-windows-msvc/bin/rust-lld.exe"
    ```
    (Perbarui path bila versi di `rust-toolchain.toml` naik.) **Dilarang** menyetel `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER` atau `RUSTFLAGS` ad-hoc di terminal agen karena mengubah hash fingerprint Cargo dan memicu rebuild ulang seluruh dependensi (3–5 menit) setiap kali bergantian dengan `dev.cmd`.
  - **Alur verifikasi cepat harian:**
    1. Saat masih mengedit: pakai `cargo check --offline --tests` (tanpa tahap linking, selesai dalam beberapa detik).
    2. Saat verifikasi fitur: pakai filter modul terkait dulu, misalnya `cargo test --offline <nama_modul>`. Jalankan `cargo test --offline` penuh sekali saja saat finalisasi/gabungan (bukan berulang-ulang di setiap edit kecil).
    3. **Jangan** menjalankan `cargo build --release --offline` di setiap perubahan kecil bila tidak sedang mengaudit performa atau menyiapkan rilis — biarkan `dev.cmd` melakukan build debug inkremental.
  - **Jalankan `cargo` di foreground, tunggu sampai selesai (anti-macet):** panggil `cargo check`/`cargo test` sebagai perintah biasa dengan timeout alat ≥ 600 detik, lalu baca hasilnya langsung. **Dilarang** melepasnya ke latar belakang lalu menunggu lewat jadwal/polling ("cek lagi nanti", *Run schedule*, `sleep`): pada beberapa penyedia (terutama antigravity/gemini) notifikasi selesai tidak pernah datang sehingga sesi diam puluhan menit dengan status "running" padahal proses Cargo sudah hilang. Bila alat memaksa latar belakang, segera tunggu hasilnya dengan alat tunggu milik penyedia (mis. `t3_background_wait`), bukan jadwal.
  - **Koordinasi bila banyak sesi AI berjalan paralel:**
    - **Satu sesi verifikator:** pada satu waktu hanya **satu** sesi yang menjalankan `cargo` di satu checkout. Sesi lain cukup menyelesaikan edit kode lalu menyerahkan verifikasi ke sesi tersebut (atau ke pemilik); jangan antre menunggu `.cargo-lock` sambil polling.
    - **Jangan menjalankan beberapa `cargo test --offline` bersamaan di 1 checkout:** Cargo mengunci `apps/desktop-gpui/target/.cargo-lock` secara eksklusif sehingga sesi lain tetap dipaksa antre serial, dan edit yang belum selesai dari sesi lain bisa menggagalkan compile. Cek dulu apakah ada proses `cargo`/`rustc` aktif sebelum menjalankan build/test.
    - **Pola 1 (banyak sesi di 1 checkout):** tiap sesi menyelesaikan edit kode (+ `cargo check --offline --tests` bila tidak ada proses Cargo lain yang aktif). Bila muncul error kompilasi di file yang sedang dikerjakan sesi lain, jangan ubah file tersebut; laporkan jujur, lalu jalankan **1× `cargo test --offline` gabungan** dan `bun scripts/bump-dev-build.ts` setelah seluruh sesi selesai.
    - **Pola 2 (banyak sesi di git worktree terpisah):** lebih aman dari bentrok kode, tetapi tiap worktree baru memiliki folder `target/` sendiri (build awal dependensi ~3–5 menit, bisa dipercepat dengan `sccache` jika dipasang). Tetap hindari menjalankan 3+ kompilasi berat serentak agar CPU/disk tidak jenuh.
    - **Tips `dev.cmd`:** saat menjalankan 3+ sesi edit berat bersamaan di 1 checkout, menutup/menjeda sementara `dev.cmd` mencegah rebutan `.cargo-lock` di sela-sela simpanan file; nyalakan lagi saat ingin menguji hasil di Zandor Dev.
- **Penanda versi build dev (wajib di akhir pesan):** di panel Sidebar di bawah username, build dev menampilkan
  `v<ZANDOR_VERSION> · <ZANDOR_DEV_BUILD>` (dari `apps/desktop-gpui/dev-build.txt`, di-gitignore). Setiap kali selesai
  menyelesaikan fitur atau perbaikan pada masa development:
  1. Jalankan `bun scripts/bump-dev-build.ts` (menaikkan `dev.<N>` di `dev-build.txt` dan memicu rebuild cepat di `dev.cmd`).
  2. **Wajib** tulis persis versinya di akhir laporan ke pemilik (contoh: `Versi Dev: v0.0.145 · dev.1`) agar pemilik tahu
     bahwa Zandor Dev yang sedang berjalan sudah memuat perubahan terbaru.
  3. Saat aplikasi dibangun untuk rilis (`--release` / `--profile dist` / `bun scripts/rilis.ts`), `cfg!(debug_assertions)`
     dan `ZANDOR_DEV_BUILD` kosong otomatis menghapus informasi versi build tersebut dari Sidebar.

## Aturan tetap

- Jawab dan dokumentasikan dalam **Bahasa Indonesia**. Jujur bila ada yang gagal, tidak teruji, atau
  rencana kurang tepat. Jangan menyatakan "selesai" tanpa bukti (test, output, atau langkah uji).
- **Tidak ada UI palsu** (ADR-018): fitur belum jadi disembunyikan atau diberi label "segera hadir".
- **Lisensi bersih** (PRD §4.8, ADR-009): hanya permisif. `bun run licenses` dan `cargo deny` wajib lulus.
  Dilarang menyalin kode dari `reference/openbot` atau folder `/ee` OpenWork.
- **Windows: jangan menyunting sumber lewat PowerShell `Get/Set-Content`** (merusak UTF-8); pakai alat edit atau Python.
- **UI selalu lewat skill `zandor-ui`** (`.claude/skills/zandor-ui/SKILL.md`): setiap membangun/mengubah/memperbaiki UI
  (komponen, halaman, CSS, token, ikon, teks i18n, tema) WAJIB memakai skill ini secara otomatis. Sebelum menulis kode,
  jalankan inventaris (`bun .claude/skills/zandor-ui/scripts/inventory.ts <kata kunci>`) untuk memeriksa apakah elemen/token/kelas
  sudah ada di desain sistem, lalu ikuti langkah token, aksesibilitas, i18n, dan verifikasinya. Agent lain tanpa skill
  mekanisme: baca berkas SKILL.md itu dan ikuti isinya.
- **Jangan menyebut nomor panel ("Panel 4") di teks untuk pengguna atau model** (i18n, deskripsi tool/skill, hasil tool): nomor tidak tampil di UI dan bergeser
  saat panel dibuka/ditutup. Pakai nama: panel Sidebar, Chat, Dokumen, Alat, Browser. Dijaga tes `i18n::tests::tanpa_nomor_panel_di_teks_pengguna_dan_model`.
- **Windows dulu** (ADR-027). Kode khusus Windows boleh; padanan unix ditandai `TODO(port)`.
- Kode di `spikes/` hanya referensi: pindahkan polanya, jangan mengimpornya.
- Bawaan wajib dari Fase 0 (lihat roadmap): plugin guard env, reset Ctrl+C, test kontrak saat upgrade
  opencode, build UI sebelum build Tauri.
- Keputusan arsitektur baru → ADR baru di `docs/decisions/` + satu baris di `docs/decisions.md`.
- Setelah menyelesaikan pekerjaan, perbarui `docs/context/current.md`.

## Cek sebelum menyerahkan pekerjaan

**Rust GPUI (utama)** — jalankan dari `apps/desktop-gpui` (pastikan tidak ada proses `cargo`/`rustc` lain yang sedang memegang lock):

```
cargo check --offline --tests           # cepat untuk iterasi (tanpa linking)
cargo test --offline <filter_modul>     # verifikasi fitur terkait
cargo test --offline                    # jalankan 1× saja untuk verifikasi akhir/gabungan
bun ../../scripts/bump-dev-build.ts     # wajib di akhir fitur dev; cantumkan hasilnya di akhir pesan
# hanya bila mengaudit performa/visual akhir atau menyiapkan rilis:
CARGO_INCREMENTAL=0 cargo build --release --offline
```

**Tauri/React (hanya bila menyentuh berkas di `apps/desktop` atau `packages/*`)**:

```
bun run check            # Biome, typecheck, Vitest, audit lisensi JS
bun run e2e              # Playwright (Edge)
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
cargo deny check licenses bans sources
```
