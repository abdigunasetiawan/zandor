# Alat (Panel 4)

Buka lewat ikon di rel kanan atau tab di panel Tools.

- **Terminal:** terminal baru per project (PowerShell/cmd), beberapa tab, dipulihkan setelah aplikasi dibuka ulang.
- **Git:** status cabang, perubahan staged/unstaged, klik berkas untuk diff, `+`/`−` untuk stage/unstage, tulis pesan lalu
  **Commit**, buat atau pindah cabang. Memakai identitas dari konfigurasi git Anda.
- **Browser:** ketik alamat (http/https). Disembunyikan sementara saat dialog/menu terbuka. Konten situs tidak punya akses ke aplikasi.
- **Agent mengendalikan browser (opsional, bawaan mati):** nyalakan Pengaturan → Umum → "Agent boleh mengendalikan panel Browser". Agent lalu bisa membuka halaman (maks 3 tab **Agent** di profil terpisah, tanpa login Anda; tab pengguna tidak disentuh), membaca snapshot (`text`/`full`/`hybrid`), berinteraksi (klik, ketik, isi form, pilih opsi, tekan tombol, hover, scroll, tunggu), dan mengambil screenshot (halaman penuh atau per elemen). Tiap domain meminta izin Anda saat pertama dibuka (Sesi ini / Selalu / Tolak); situs keuangan/pembayaran diblokir. Aksi berisiko (bayar, beli, hapus, publikasi, form `POST` lintas domain, atau semua aksi ubah halaman pada mode **Tanya tiap aksi**) meminta konfirmasi eksplisit Anda. Kolom sandi/sensitif menolak teks bebas dari model — gunakan placeholder rahasia `{{nama}}` yang Anda simpan sendiri; screenshot otomatis dimatikan pada halaman sensitif (kartu/OTP/finansial) maupun setelah rahasia diisi. Tombol **Hentikan agent** menolak semua aksi berikutnya sampai Anda menekan **Izinkan lagi**. Isi halaman web tidak tepercaya dan bisa berisi instruksi berbahaya: izinkan hanya situs yang Anda percaya.
- **Info sesi:** model, token, konteks terpakai, biaya (bila provider melaporkan), jumlah tool call, waktu kerja.
- **Log aktivitas:** tool call, izin, retry, galat, status engine; saring per sumber, bersihkan.
