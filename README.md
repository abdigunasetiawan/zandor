<div align="center">

# Zandor

**Bahasa Indonesia** · [English](README.en.md)

Aplikasi desktop *agentic harness* native (Rust + GPUI) untuk ngoding dan pekerjaan harian dengan AI apa saja.

</div>

---

## Apa itu Zandor?

Zandor adalah aplikasi desktop untuk vibecoder dan pekerja yang memakai banyak AI sekaligus. Zandor tidak mengunci Anda
ke satu vendor: bawa kunci API sendiri (BYOK), pakai model lokal, atau masuk dengan akun provider. Satu jendela bisa
menangani banyak project dan sesi secara paralel.

Sejak ADR-078, aplikasi utama ditulis ulang sebagai aplikasi **native Rust GPUI** (`apps/desktop-gpui`). Versi
Tauri/React lama (`apps/desktop`, `packages/*`) dibekukan sebagai referensi paritas dan sumber teks/demo.

### Fitur utama

- **Lima panel** yang bisa dibuka/ditutup: Sidebar, Chat, Dokumen, Alat (terminal, berkas, dll.), dan Browser.
- **Multi-provider, multi-project:** engine [opencode](https://github.com/sst/opencode) (di-pin di `engine.json`) plus
  agent ACP (mis. Claude, Codex) sebagai warga kelas satu.
- **Mode Orkestrator multi-agent:** sesi utama mendelegasikan tugas ke agent anak (Planner/Coder/Reviewer/Tester),
  opsional di git worktree terpisah (ADR-086).
- **Browser agent:** agent bisa membaca dan mengoperasikan halaman web, dengan konfirmasi untuk aksi berisiko dan rahasia
  terenkripsi DPAPI.
- **Pemakaian (Usage):** biaya, token, kuota, dan aktivitas per model/project/sesi (ADR-087).
- **Desain sistem sendiri:** tema terang/gelap, gaya permukaan Solid/Kaca, i18n Indonesia + Inggris, keyboard-first.
- **Pembaruan otomatis** lewat GitHub Releases dengan installer bertanda tangan (ADR-084).

> Platform: **Windows dulu** (ADR-027). Dukungan macOS/Linux direncanakan.

## Mulai cepat (development)

Prasyarat: [Rust](https://rustup.rs) (versi dipin di `rust-toolchain.toml`), [Bun](https://bun.sh), dan Windows 10/11.

```bat
dev.cmd                :: build otomatis saat file disimpan, restart Zandor Dev setelah Enter
dev.cmd -Auto          :: restart otomatis tiap build sukses
dev.cmd -NoMonitor     :: tanpa jendela monitor CPU/RAM
dev.cmd -Monitor       :: hanya monitor CPU/RAM
```

`dev.cmd` adalah **satu berkas tunggal** (batch + PowerShell) yang membangun `apps/desktop-gpui` secara inkremental,
menjalankan salinan di `apps/desktop-gpui/target/run/`, dan membuka jendela monitor CPU/RAM. Build dev berjalan sebagai
**Zandor Dev** (data di `%APPDATA%\ZandorDev`), terisolasi penuh dari Zandor yang terpasang.

Perintah manual dari `apps/desktop-gpui`:

```bash
cargo check --offline --tests       # iterasi cepat (tanpa linking)
cargo test --offline <filter>       # tes modul terkait
cargo test --offline                # verifikasi penuh
```

Agar build cepat dan cache dependensi tidak dibangun ulang, pasang konfigurasi linker `rust-lld` + `incremental = true`
di `%USERPROFILE%\.cargo\config.toml` (rincian di [`AGENTS.md`](AGENTS.md)).

## Rilis

```bash
bun scripts/rilis.ts --keygen                 # sekali saja: buat kunci penanda tangan pembaruan
bun scripts/rilis.ts 0.1.0 --notes "Catatan"  # build dist, installer NSIS, tanda tangani, unggah ke GitHub Releases
bun scripts/rilis.ts 0.1.0 --dry-run          # sama, tanpa mengunggah (hasil di dist/rilis/)
```

Butuh `cargo`, NSIS (`makensis`), dan GitHub CLI (`gh`) yang sudah login.

## Struktur repo

| Folder / berkas      | Isi                                                                                          |
| -------------------- | -------------------------------------------------------------------------------------------- |
| `apps/desktop-gpui/` | **Aplikasi utama** (Rust GPUI): `src/core` logika, `src/shell` panel & halaman, `src/ui` desain sistem, `assets/`, `installer/` |
| `apps/desktop/`      | Versi Tauri/React lama (dibekukan, referensi paritas)                                        |
| `packages/`          | Paket TypeScript lama: `core`, `ui`, `i18n`, `plugin` (plugin opencode Zandor masih dipakai) |
| `crates/`            | Crate Rust pendukung workspace Tauri (`engine-supervisor`)                                   |
| `scripts/`           | Skrip Bun: rilis, penanda build dev, ekspor aset/i18n ke GPUI, audit lisensi, dll.           |
| `spikes/`            | Eksperimen Fase 0 (hanya referensi, jangan diimpor)                                          |
| `reference/`         | Clone repo pihak ketiga untuk referensi (tidak di-commit)                                    |
| `docs/`              | Dokumentasi internal (PRD, ADR, konteks sesi) — **disimpan lokal, tidak ikut repo**          |
| `dev.cmd`            | Skrip development tunggal                                                                    |
| `engine.json`        | Pin versi + sha256 engine opencode                                                           |
| `AGENTS.md`          | Aturan untuk agent AI yang mengerjakan repo ini                                              |

## Berkontribusi dengan agent AI

Baca [`AGENTS.md`](AGENTS.md) lebih dulu. Ringkasnya: kerjakan hanya di Zandor Dev, jangan sentuh Zandor terpasang, ikuti
alur verifikasi bertingkat, dan **commit setiap kali satu sesi agent selesai**.

## Lisensi

Hak cipta dilindungi (`UNLICENSED`). Dependensi pihak ketiga hanya yang berlisensi permisif (diperiksa `bun run licenses`
dan `cargo deny`).
