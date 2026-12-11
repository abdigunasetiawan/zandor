# AGENTS.md — Zandor

**Fokus pengembangan: Rust GPUI (`apps/desktop-gpui`), bukan Tauri/React lagi** (ADR-078).

Baca **[`docs/agents.md`](docs/agents.md)** lebih dulu: aturan, urutan baca, isolasi development, dan cek wajib sebelum
menyerahkan pekerjaan. Kondisi terkini ada di [`docs/context/current.md`](docs/context/current.md).

- **Isolasi total dari Zandor terpasang:** JANGAN PERNAH menyentuh/menghentikan/mengubah aplikasi Zandor produksi (`Zandor.exe`, `%LOCALAPPDATA%\Programs\Zandor`, `%APPDATA%\Zandor`). Pengembangan hanya di **Zandor Dev** (`target\run\zandor-gpui.exe` + `%APPDATA%\ZandorDev`).
- **Build & test cepat untuk alur banyak sesi (wajib):**
  - **Jangan menginvalidasi cache 500+ dependensi (`opt-level = 3`):** DILARANG menambahkan `RUSTFLAGS` atau `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER` ad-hoc saat memanggil `cargo`. Biarkan semua perintah (`dev.cmd`, `cargo check`, `cargo build`, `cargo test`) memakai konfigurasi seragam di `%USERPROFILE%\.cargo\config.toml` (`rust-lld.exe` + `incremental = true`) agar tidak memicu rebuild ulang `windows`, `gpui`, dan `whisper-rs-sys`.
  - **Verifikasi bertingkat (hemat waktu linking):** saat iterasi kode gunakan `cargo check --offline --tests`; untuk verifikasi fitur jalankan filter tes terkait saja (`cargo test --offline <nama_modul>`). Jangan menjalankan `cargo test --offline` penuh berulang-ulang di setiap edit kecil atau `cargo build --release --offline` untuk pekerjaan harian.
  - **Anti-lock saat banyak sesi aktif bersamaan:** bila ada sesi lain bekerja di checkout yang sama, cek dulu apakah `cargo`/`rustc` lain sedang berjalan sebelum menjalankan `cargo test`/`cargo check`. Jangan menumpuk beberapa `cargo test --offline` bersamaan di satu `target/`. Jika muncul error kompilasi dari file milik sesi lain yang sedang dikerjakan paralel, jangan sentuh file sesi lain — laporkan jujur agar pemilik menjalankan 1× `cargo test --offline` gabungan setelah semua sesi selesai.
  - **Satu sesi verifikator:** pada satu waktu hanya **satu** sesi yang menjalankan `cargo` di satu checkout; sesi lain cukup mengedit kode lalu menyerahkan verifikasi.
  - **`cargo` selalu di foreground (anti-macet):** jalankan sebagai perintah biasa dengan timeout alat ≥ 600 detik dan baca hasilnya langsung. DILARANG menunggu lewat jadwal/polling ("cek lagi nanti", *Run schedule*, `sleep`) — pada beberapa penyedia (terutama antigravity/gemini) notifikasi selesai tidak datang dan sesi macet berstatus "running" padahal Cargo sudah selesai.
- **Build & laporan versi dev (wajib):** saat selesai mengerjakan fitur/perbaikan, jalankan `bun scripts/bump-dev-build.ts`, biarkan `dev.cmd` melakukan rebuild inkremental cepat (`rust-lld` + `incremental = true`), dan **wajib sertakan versi keluaran di akhir pesan** (`Versi Dev: v... · dev.N`) agar pemilik bisa mencocokkannya dengan label di bawah username pada panel Sidebar. Saat build rilis (`--release` / `bun scripts/rilis.ts`), label ini otomatis hilang.

- **Alur rilis (wajib diikuti saat merilis):**
  1. Working tree bersih, semua commit sudah di-push, dan `main` sudah memuat commit yang akan dirilis.
  2. **Rilis lewat GitHub Actions (bawaan, laptop pemilik tidak terpakai):**
     `gh workflow run rilis.yml -R abdigunasetiawan/zandor -f version=X.Y.Z -f notes="..."` (opsi `-f channel=publik|insider`,
     `-f dry_run=true` untuk uji tanpa menerbitkan). Workflow membangun dari `main`, menandatangani dengan secret
     `ZANDOR_UPDATE_SIGNING_KEY`, mengunggah dari server GitHub, lalu meng-commit `scripts/rilis-log.md` sendiri (langkah 4
     tidak perlu dilakukan manual; cukup `git pull`). Tunggu dengan `gh run watch <id> --exit-status` di latar. Durasi
     ±20 menit (build `dist` ±14 menit, installer ±3 menit). **Jangan** memakai `bun scripts/rilis.ts` lokal kecuali
     Actions tidak tersedia: unggahan ±140 MB dari koneksi lokal membuat rilis ±50 menit.
     **Bawaan = build insider** (model gratis opencode tetap ada) sebagai rilis utama/Latest (keputusan pemilik
     2026-12-10); jangan pakai `--fast` untuk rilis resmi. Skrip mencetak `⏱` durasi per langkah untuk mencari tahap lambat.
  3. Skrip mengunggah installer `Zandor-Setup-X.Y.Z.exe`, salinan bernama tetap `Zandor-Setup.exe` (dipakai tombol unduh
     README lewat `releases/latest/download/Zandor-Setup.exe`), dan `latest.json`.
  4. Skrip menambah satu baris ke **`scripts/rilis-log.md`** (tanggal, versi, profil, commit, durasi build cargo, durasi total,
     ukuran installer). Commit berkas ini segera setelah rilis: `chore(rilis): catat build vX.Y.Z`, lalu push.
  5. Laporkan ke pemilik: tautan rilis, durasi build dari log, dan ukuran installer.
- **Commit otomatis di akhir setiap sesi agent (wajib):** setiap kali satu sesi agent (T3 Code, OpenCode, Claude Code,
  Codex, Gemini/antigravity, dll.) selesai membuat atau memperbaiki sesuatu, **langsung commit** tanpa menunggu diminta:
  - Commit di branch yang sedang aktif di checkout/worktree itu; jangan pindah branch, jangan `push`, jangan `--amend`
    commit sesi lain, dan jangan `--no-verify`.
  - Stage **hanya berkas yang diubah sesi ini** (`git add <path>`), bukan `git add -A`, agar perubahan sesi lain yang
    sedang berjalan paralel tidak ikut terbawa. Jangan commit rahasia (`.env`, kunci, kredensial).
  - Pesan commit Conventional Commits dalam Bahasa Indonesia, mis. `feat(gpui): ...`, `fix(gpui): ...`,
    `chore(repo): ...`, ringkas apa dan kenapa.
  - Bila verifikasi gagal atau pekerjaan belum tuntas, tetap commit hanya bila kode bisa dikompilasi, dan tulis jujur
    status/kekurangannya di badan pesan commit serta di laporan ke pemilik.
- **`docs/` hanya lokal:** folder `docs/` di-gitignore (tidak ikut repo). Tetap baca/perbarui bila ada di mesin Anda,
  tetapi jangan meng-commit-nya.

**Pekerjaan UI** (membangun/mengubah/memperbaiki komponen, halaman, CSS, token, ikon, teks i18n, tema) **wajib memakai skill
`zandor-ui`** (`.claude/skills/zandor-ui/SKILL.md`) secara otomatis: cek dulu desain sistem (elemen sudah ada? token sesuai?)
sebelum menulis kode.

Jawab dan dokumentasikan dalam Bahasa Indonesia. Jujur bila ada yang gagal atau rencana kurang tepat.
