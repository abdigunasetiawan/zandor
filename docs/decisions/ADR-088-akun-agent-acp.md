# ADR-088 — Multi akun & login dari aplikasi untuk agent ACP

Tanggal: 01-12-2026 · Status: diterima

## Konteks
Agent ACP (Claude Code, Codex, Antigravity) memakai login CLI resmi. Sebelumnya hanya satu akun per agent (home global
`~/.claude`, `~/.codex`, `~/.gemini`) dan login harus diketik di terminal. Token langganan hanya boleh dipakai klien resmi,
jadi Zandor tetap tidak memegang token.

## Keputusan
- **Akun = folder home CLI sendiri** di `<app_data>/acp/accounts/<agent>/<id>`, diarahkan lewat `CLAUDE_CONFIG_DIR`,
  `CODEX_HOME`, atau `GEMINI_HOME` saat agent dan login dijalankan. "Login sistem" (home global) tetap bawaan.
  Satu akun aktif per agent; ganti akun = proses agent dimulai ulang.
- Skill/aturan global ditautkan (junction, tanpa hak admin) dan berkas konfigurasi disalin sekali; kredensial tidak ikut.
  Hapus akun melepas tautan dulu sehingga isi home global tidak pernah terhapus.
- Antigravity: `AGY_ACP_FORCE_FILE_STORAGE=1` + `SSH_CONNECTION` palsu agar login tiap akun disimpan sebagai berkas di
  `GEMINI_HOME`-nya, bukan satu entri keyring OS bersama (pola T3 Code).
- **Tombol Masuk** menjalankan perintah login resmi (`claude auth login --claudeai`, `codex login`, `agy acp --login`),
  menangkap tautan dari keluarannya, dan meneruskan kode tempelan pengguna ke stdin CLI. Tidak ada OAuth buatan sendiri.

## Konsekuensi
- Status "sudah masuk": berkas kredensial (`.credentials.json`, `auth.json`); bila tidak ada berkas (Antigravity) dipakai
  hasil uji koneksi/login terakhir untuk akun itu.
- Kuota (`quota.rs`) membaca home akun aktif; untuk akun terpisah Antigravity keyring bersama tidak dibaca.
- Sesi menyimpan akun pembuatnya; ganti akun → sesi ACP dibuat baru dengan riwayat Zandor (tanpa mencoba resume).
- Kuota habis (teks galat cocok `is_limit_error`, **atau** data kuota akun aktif menunjukkan jendela habis lewat `quota::exhausted_window`; kartu menyebut kapan kuota pulih) → kartu di chat menawarkan akun lain yang sudah/mungkin masuk. Tidak ada
  ganti akun atau kirim ulang otomatis: giliran bisa sudah mengubah berkas, dan rotasi otomatis untuk menghindari
  batas berisiko terhadap ketentuan layanan provider.
