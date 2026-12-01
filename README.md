<div align="center">

<img src=".github/assets/logo.svg" alt="Logo Zandor" width="96" height="96">

# Zandor

**Bahasa Indonesia** · [English](README.en.md)

Aplikasi desktop *agentic harness* native (Rust + GPUI) untuk ngoding dan pekerjaan harian dengan AI apa saja.

</div>

<p align="center">
  <img src=".github/assets/hero.png" alt="Zandor" width="100%">
</p>

<p align="center">
  <a href="https://github.com/abdigunasetiawan/zandor/releases/latest/download/Zandor-Setup.exe"><img src="https://img.shields.io/github/v/release/abdigunasetiawan/zandor?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0iI2ZmZiIgZD0iTTAgMy40IDkuOCAydjkuNUgwek0xMSAxLjggMjQgMHYxMS40SDExek0wIDEyLjZoOS44VjIyTDAgMjAuNnpNMTEgMTIuNmgxM1YyNGwtMTMtMS44eiIvPjwvc3ZnPg%3D%3D&label=Unduh%20Zandor%20untuk%20Windows&color=111111&labelColor=000000" alt="Unduh" height="64"></a>
</p>

---

## Apa itu Zandor?

Zandor adalah aplikasi desktop untuk vibecoder dan pekerja yang memakai banyak AI sekaligus. Zandor tidak mengunci Anda
ke satu vendor: bawa kunci API sendiri (BYOK), pakai model lokal, atau masuk dengan akun provider. Satu jendela bisa
menangani banyak project dan sesi secara paralel.

Aplikasi utama kini ditulis ulang sebagai aplikasi **native Rust GPUI** (`apps/desktop-gpui`). Versi
Tauri/React lama (`apps/desktop`, `packages/*`) dibekukan sebagai referensi paritas dan sumber teks/demo.

### Fitur utama

- **Lima panel** yang bisa dibuka/ditutup: Sidebar, Chat, Dokumen, Alat (terminal, berkas, dll.), dan Browser.
- **Multi-provider, multi-project:** engine [opencode](https://github.com/sst/opencode) (di-pin di `engine.json`) plus
  agent ACP (mis. Claude, Codex) sebagai warga kelas satu.
- **Mode Orkestrator multi-agent:** sesi utama mendelegasikan tugas ke agent anak (Planner/Coder/Reviewer/Tester),
  opsional di git worktree terpisah.
- **Browser agent:** agent bisa membaca dan mengoperasikan halaman web, dengan konfirmasi untuk aksi berisiko dan rahasia
  terenkripsi DPAPI.
- **Pemakaian (Usage):** biaya, token, kuota, dan aktivitas per model/project/sesi.
- **Desain sistem sendiri:** tema terang/gelap, gaya permukaan Solid/Kaca, i18n Indonesia + Inggris, keyboard-first.
- **Pembaruan otomatis** lewat GitHub Releases dengan installer bertanda tangan.

> Platform: **Windows dulu**. Dukungan macOS/Linux direncanakan.

## Tangkapan layar

<table>
  <tr>
    <td colspan="2"><img src=".github/assets/screenshots/semua-panel.png" alt="Zandor dengan panel Chat, Dokumen, dan Browser terbuka berdampingan"></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/screenshots/beranda.png" alt="Beranda chat baru dengan pemilih model dan mode akses"></td>
    <td width="50%" valign="top"><img src=".github/assets/screenshots/jelaskan-project.png" alt="Agent menjelaskan isi project yang sedang dibuka"></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/screenshots/render-markdown.png" alt="Render kaya: Markdown, daftar bersarang, daftar tugas, dan tabel"></td>
    <td width="50%" valign="top"><img src=".github/assets/screenshots/pertanyaan-agent.png" alt="Agent bertanya lewat kartu pilihan sebelum melanjutkan"></td>
  </tr>
</table>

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
| `docs/`              | Dokumentasi internal (PRD, keputusan arsitektur, konteks sesi) — **disimpan lokal, tidak ikut repo**          |
| `dev.cmd`            | Skrip development tunggal                                                                    |
| `engine.json`        | Pin versi + sha256 engine opencode                                                           |
| `AGENTS.md`          | Aturan untuk agent AI yang mengerjakan repo ini                                              |

## Berkontribusi dengan agent AI

Baca [`AGENTS.md`](AGENTS.md) lebih dulu. Ringkasnya: kerjakan hanya di Zandor Dev, jangan sentuh Zandor terpasang, ikuti
alur verifikasi bertingkat, dan **commit setiap kali satu sesi agent selesai**.

## Lisensi

Hak cipta dilindungi (`UNLICENSED`). Dependensi pihak ketiga hanya yang berlisensi permisif (diperiksa `bun run licenses`
dan `cargo deny`).
