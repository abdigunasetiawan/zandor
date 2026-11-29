# Audit UI/UX Zandor GPUI (UI/UX Designer Roast & Solusi Konkret)

> **Konteks Audit:** Inspeksi visual menyeluruh terhadap **54 screen & state** × **2 mode (Light & Dark)** = **108 screenshot nyata** (`apps/desktop-gpui/screens/*.{light,dark}.png`) dari **Zandor Dev** lewat halaman **Dev Tools → Screens** (`/screens`).  
> **Tanggal:** 24 November 2026 · **Branch:** `zandor/ui-redesign`

---

## 1. Kartu Rapor Desain (Ringkasan Eksekutif)

Secara fondasi token, Zandor sudah berada di jalur yang benar: disiplin monokrom pada Light Mode (`#f8f8f8` / `#f0f0f0` / `#ffffff`) dan Dark Mode (`#111111` / `#161616` / `#1d1d1d`), skala tipografi yang bersih, serta mode fokus Chat-only yang sangat lega.

**Tetapi sebagai produk harian, eksekusi layout, kepadatan form, dan disiplin pemakaian komponennya masih bocor di banyak tempat.** Begitu keluar dari halaman Chat-only ke kondisi nyata — membuka 2–3 panel sekaligus atau masuk ke Pengaturan — desain yang katanya *"monochrome-first & nested radius"* langsung berantakan: tombol Kirim turun ke baris kedua, toolbar Dokumen terpotong, teks Pengaturan menempel `0px` ke border kartu, dan setiap baris setting memuntahkan tombol *"Kembalikan ke default"* di tengah layar.

| Dimensi Evaluasi | Skor | Vonis Singkat |
| --- | :---: | --- |
| Hierarki Permukaan & Disiplin Monokrom | **8.0 / 10** | Skala `bg → surface → raised` di Dark & Light Mode sudah seimbang dan nyaman dibaca. |
| Konsistensi Komponen & Nested Radius | **6.0 / 10** | Library `ui::surface` ada, tapi halaman lama masih bikin kontrol lokal (`onboarding_page`, `memory_page`, `settings_page`). |
| Responsivitas & Ketahanan Multi-Panel | **4.5 / 10** | Gagal di skenario kerja nyata: Composer pecah 2 baris, Dokumen & Ikhtisar terklip ke kanan. |
| Ergonomi Form & Pengaturan (Settings) | **4.5 / 10** | Spam teks *"Kembalikan ke default"*, kartu tanpa horizontal padding, dan arah toggle berlawanan. |
| Paritas Light Mode vs Dark Mode | **6.5 / 10** | Dark Mode terlihat solid; Light Mode kehilangan kontras di step bar Onboarding & danger CTA pucat. |
| Copywriting & Affordance | **6.0 / 10** | Banyak label redundant, backtick markdown mentah di tombol, teks instruksi kontradiktif, dan jargon internal. |
| Navigasi, Orientasi & Konsistensi Chrome | **6.0 / 10** | 3 halaman full-page memakai 3 posisi tombol *Kembali* yang berbeda; Omnibox muncul-hilang seenaknya. |
| **Skor Total** | **5.9 / 10** | **Pondasi estetik kelas harness modern, tapi implementasi layout masih penuh kebocoran QA visual.** |

### Apa yang Sudah Layak Dipertahankan
- **Mode Fokus Chat-Only (`11-workspace-chat-only.dark.png`)**: Bersih, proporsional, zero noise, bubble user (`surface`/`bubble`) berpadu rapi dengan Composer mengambang (`RADIUS_XL`).
- **Command Palette (`25-overlay-command-palette.light.png`, `25-overlay-command-palette.dark.png`)**: Kontras modal, radius bersarang antara container dan baris terpilih, serta keterbacaan pintasan sudah sangat baik.
- **Panel Trajectory (`23-tool-trajectory.dark.png`)**: Densitas informasi alur eksekusi agent jelas dan mudah dipindai (butuh sedikit pemolesan mikro di chip & separator).
- **Empty State Chat Terpusat & Labs Preview (`53`, `54`)**: Eksplorasi internal rapi dan membantu kalibrasi visual.

---

## 2. Daftar Dosa Besar UI/UX (Prioritas P0 — Wajib Dibereskan Dulu)

Ini adalah cacat visual dan fungsional yang langsung merusak kepercayaan user begitu aplikasi dipakai 5 menit pertama.

### P0-1 · Spam `"Kembalikan ke default"` Mengambang di Tengah Setiap Baris Pengaturan
- **Bukti Screenshot:** `31-settings-general.dark.png`, `32-settings-appearance-themes.light.png`, `32-settings-appearance-themes.dark.png`, `33-settings-appearance-type.light.png`, `37-settings-appearance-keys.dark.png`.
- **Roast:**  
  Ini dosa visual paling mencolok di seluruh aplikasi. Setiap **satu baris pengaturan** memelihara anak baris raksasa berisi teks `Kembalikan ke default` yang **nongkrong persis di tengah-tengah layar** — bahkan ketika nilai setting masih default (disabled)! Hasilnya: 4 baris setting tampak seperti 8 baris, tinggi form membengkak 2× lipat, mata user harus melompati tulisan abu-abu berulang sebelum menemukan opsi berikutnya. Di Dark Mode (`31-settings-general.dark.png`), kontras antara tombol disabled dan teks biasa bahkan hampir tidak terbaca perbedaannya, terlihat seperti label deskripsi yang salah posisi.
- **Akar Masalah:**  
  - `apps/desktop-gpui/src/shell/settings_page.rs` (`lines 301–308`): tombol `reset` selalu dibuat walau `!explicit`, lalu dikirim sebagai `extra: Some(...)` ke `row(...)`.
  - `apps/desktop-gpui/src/ui/surface.rs` (`settings_row`, `lines 832–856`): `.children(extra)` ditempatkan di level `flex_col` luar baris utama sehingga elemen tombol meregang selebar kartu dan label tombol terpusat ke tengah.
- **Solusi Konkret:**  
  1. Jika `!st.is_explicit(k)` (nilai masih default), **jangan render tombol reset sama sekali** (`None`).
  2. Ketika nilai sudah diubah (`explicit == true`), tampilkan tombol **ikon kecil `rotate_ccw`** (`icon_button(..., "rotate-ccw", i.t("settings.reset"))`) **inline di sebelah kiri kontrol** (di dalam flex row kanan bersama dropdown/switch), bukan di baris baru di tengah kartu.

---

### P0-2 · Kartu Pengaturan Tanpa Horizontal Padding (`0px` Flush ke Border)
- **Bukti Screenshot:** `30-settings-profile.light.png`, `43-settings-models.light.png`, `49-settings-automation.light.png`, `50-settings-data.dark.png`.
- **Roast:**  
  Kita sudah repot-repot merancang skala spasi `SPACE[4]` (`16px`) dan rumus nested border radius, lalu di 4 halaman Pengaturan isi kartunya malah **menempel `0px` persis ke garis border kiri dan kanan**!  
  Lihat `30-settings-profile.light.png`: kartu ringkasan profil punya padding cantik, tepat 8px di bawahnya label `"Nama tampilan"` dan inputnya langsung menghantam sisi kiri dan kanan border kotak luar tanpa napas. Di `43-settings-models.light.png` dan `49-settings-automation.light.png`, heading `"Model bawaan"`, `"Automasi Terjadwal"`, sampai tombol solid hitam `"Tugas baru"` menempel persis di garis batas kartu. Ini bukan desain minimalis, ini kelupaan padding.
- **Akar Masalah:**  
  `settings_group` di `apps/desktop-gpui/src/ui/surface.rs` (`line 866`) membuat pembungkus kartu `Chrome` tanpa padding horizontal/vertikal karena mengandalkan child memakai `settings_row` (`.px(t.space(4)).py(t.space(3))`). Setiap komponen section kustom yang dimasukkan ke `group(...)` (`profile_section.rs`, `models_section.rs`, `providers_section.rs`, `acp_section.rs`, `automation_page.rs`, dan blok JSON di `settings_page.rs:476`) akhirnya tergambar tepat dari `x = 0` sampai `width = 100%`.
- **Solusi Konkret:**  
  - Pisahkan pola pemakaian secara tegas: kalau section bukan daftar `settings_row`, berikan padding eksplisit `.p(t.space(4))` (atau `.px(t.space(4)).py(t.space(3))`) pada pembungkus child di `profile_section.rs`, `models_section.rs`, `acp_section.rs`, `automation_page.rs`, serta container JSON di `settings_page.rs:480` (ganti `.py(t.space(3))` menjadi `.px(t.space(4)).py(t.space(3))`).
  - Pastikan semua kartu anak di dalam container ber-padding memakai `t.inner_radius(RADIUS_LG, t.space(4))`.

---

### P0-3 · Overflow & Kliping Brutal Saat Multi-Panel Terbuka & di Tab Sempit
- **Bukti Screenshot:**  
  - `14-workspace-all-panels.dark.png`: toolbar Composer **pecah menjadi 2 baris pincang** (ikon mikrofon, chevron, dan **tombol Kirim** jatuh ke baris kedua rata kiri!), placeholder input `Tulis pesan... (/ perintah, @ berkas, Enter kiri` terpotong, dan di panel Ikhtisar baris **Perubahan** memotong tombol `"Lihat"` di tepi kanan sementara tombol `"Buat PR"` menghilang total!
  - `13-workspace-docs-markdown.light.png`: toolbar Dokumen melebihi lebar panel sehingga ikon buka-eksternal paling kanan terbelah dua.
  - `32-settings-appearance-themes.light.png` & `37-settings-appearance-keys.dark.png`: tab paling kanan `"Pintasan"` terpotong bagian belakangnya (`Pintasa|`) di dalam pill switcher.
  - `33-settings-appearance-type.light.png`: grid 4 kolom Tipografi (`h1 · ukuran` .. `h1 · jarak huruf`) terlalu sempit sehingga input kolom ke-4 terpotong tepi kanannya.
- **Roast:**  
  Membuat UI workspace multi-panel berarti UI wajib bertahan hidup ketika user membuka **Sidebar + Chat + Dokumen + Tools** secara bersamaan. Di `14-workspace-all-panels.dark.png`, memindahkan tombol **Kirim** dari pojok kanan bawah ke pojok kiri bawah baris kedua adalah kejahatan ergonomi: muscle memory user hancur seketika, plus ruang vertikal Composer membengkak tanpa guna. Sementara itu tombol di panel Dokumen & Ikhtisar bahkan tidak dibungkus atau diringkas — langsung terpotong oleh `overflow_hidden` seolah layar laptop user kurang lebar.
- **Akar Masalah:**  
  Toolbar horizontal memakai deretan tombol berlabel penuh + `flex_wrap` / tanpa `min_w_0` & tanpa strategi collapse responsif saat lebar panel menyempit (`< 420px`).
- **Solusi Konkret:**  
  1. **`shell/chat_panel.rs` (Composer):** Jangan pernah biarkan tombol **Kirim** pindah baris. Kunci baris aksi Composer dengan `flex_nowrap`, jadikan area tengah (model picker / progress) fleksibel (`min_w_0`, `truncate`), dan saat lebar Composer sempit sembunyikan ikon sekunder (`+`, bookmark, voice dropdown) ke satu tombol `⋯` (overflow menu) sementara `[Shield]` `[Model]` `[Send]` tetap stabil. Berikan `overflow_hidden` + ellipsis pada placeholder bila perlu.
  2. **`shell/docs_panel.rs` (Toolbar Dokumen):** Ubah tombol berlabel panjang (`Salin path`) menjadi icon button ber-tooltip, atau kelompokkan tombol sekunder (`wrap`, `copy`, `copy path`, `download`, `open external`) ke dropdown `⋯` saat lebar panel Dokumen < `440px`.
  3. **`shell/overview_panel.rs` (Kartu Perubahan):** Gunakan `flex_wrap` atau pindahkan tombol `Lihat` + `Buat PR` ke sub-baris aksi di bawah teks status agar tidak pernah terpotong di sebelah kanan.
  4. **`shell/settings_page.rs` & `shell/type_section.rs`:** Pendekkan label tab sub-Tampilan (`Panel chat` → `Chat`, `Section project` → `Project`) dan beri `overflow_x_scroll` pada tab strip bila lebar container < `520px`; ubah grid variabel Tipografi (`h1..h4`) dari 4 kolom menjadi **2 kolom × 2 baris** agar keempat input lega tanpa kliping.

---

### P0-4 · Step Bar Onboarding "Menghilang" di Light Mode
- **Bukti Screenshot:** `04-onboarding-system.light.png` (bandingkan dengan `07-onboarding-thanks.dark.png`).
- **Roast:**  
  Di Dark Mode (`07-onboarding-thanks.dark.png`), keenam bar progres di atas judul terlihat jelas. Begitu pindah ke Light Mode (`04-onboarding-system.light.png`), langkah ke-4, ke-5, dan ke-6 memakai warna latar `raised` (`#ffffff`) di atas latar halaman `bg` (`#f8f8f8`). Di monitor biasa, perbedaan `#ffffff` dan `#f8f8f8` tanpa border nyaris tidak terlihat! User di Light Mode akan mengira proses setup sudah selesai di langkah ke-3 padahal masih separuh jalan.
- **Akar Masalah:**  
  `apps/desktop-gpui/src/shell/onboarding_page.rs` (`line 842`): `.bg(if cur || done { t.colors.accent } else { t.colors.raised })`. Token `raised` memang naik ke putih di Light Mode (`#ffffff`), bukan warna track netral.
- **Solusi Konkret:**  
  Ganti warna segmen step yang belum selesai dari `t.colors.raised` menjadi `t.colors.active` (`#dcdcdc` di Light Mode, `#282828` di Dark Mode) atau `t.colors.segment` (`#e7e7e7` / `#1d1d1d`) agar memiliki kontras track yang konsisten di Light maupun Dark Mode dan langsung selaras dengan tema kustom apa pun.

---

### P0-5 · Identitas Model & Mode Izin Menguap di Composer Lebar Menengah
- **Bukti Screenshot:** `15-tool-terminal.light.png`, `16-tool-jobs.light.png`, `24-tool-log.dark.png` (bandingkan dengan `09-workspace-sidebar-search.light.png`).
- **Roast:**  
  Saat user membuka Sidebar + Chat + salah satu Tool Panel (skenario normal coding sehari-hari), apa yang terjadi pada Composer? Nama modelnya (`DeepSeek V4.1 Flash...`) **dihapus total**, dan yang disisakan justru `[logo paus] Bawaan v`! User tidak diberi tahu **model apa** yang sedang aktif, melainkan hanya diberi tahu **tingkat reasoning-nya "Bawaan"** — informasi yang paling tidak berguna ketika berdiri sendiri! Di sebelah kiri, `Otomatis v` menciut menjadi ikon perisai telanjang tanpa label dan bahkan tanpa tanda panah kecil yang menandakan ia dropdown interaktif.
- **Akar Masalah:**  
  Logika pemadatan toolbar Composer di `shell/chat_panel.rs` & `shell/model_picker.rs` menyembunyikan nama model terlebih dahulu dan membiarkan label effort/reasoning `"Bawaan"` tetap tampil saat lebar menyempit.
- **Solusi Konkret:**  
  1. **Balik prioritas informasi:** saat lebar Composer terbatas, **sembunyikan dulu badge/dropdown reasoning (`Bawaan`)** dan tetap tampilkan **nama model ringkas** (`DeepSeek V4.1...` dengan `max_w` + `text_ellipsis`). Reasoning paling penting diketahui *setelah* user tahu modelnya apa.
  2. Berikan chevron kecil `⌄` atau pill tipis pada tombol ikon mode izin saat menciut, plus indikator warna/titik mikro jika mode sedang di *Akses penuh* (karena berbahaya jika user lupa sedang bypass izin).

---

## 3. Audit Tajam Per Kategori (Temuan P1 & P2)

### A. Onboarding (`01-onboarding-welcome` s/d `07-onboarding-thanks`)
1. **Segmented control terbalik (`01-onboarding-welcome.light.png`):**  
   `onboarding_page.rs` (`line 371`) membuat helper lokal `fn segmented(...)` dengan track `t.colors.raised` (`#ffffff`) dan tombol aktif abu (`surface`/`hover`) — kebalikan persis dari komponen resmi `ui::tabs` di Sidebar/Settings (`segment` `#e7e7e7` + tab aktif `#ffffff` + `shadow_1`).  
   - **Solusi:** Hapus `fn segmented` lokal di `onboarding_page.rs`, gunakan `ui::tabs` agar seluruh aplikasi punya satu bahasa visual tab switcher.
2. **Hierarki CTA & ruang kosong Welcome (`01-onboarding-welcome`):**  
   Teks `Lewati untuk sekarang` mengambang polos tanpa gaya tombol yang tegas, dan area kiri atas/bawah terasa kosong tanpa konteks singkat kemampuan aplikasi atau ilustrasi monokrom yang memberi arah.  
   - **Solusi:** Ubah `Lewati untuk sekarang` menjadi `ButtonVariant::Ghost` berbatas jelas dan sejajarkan di footer yang rapi.
3. **Footer tergulir jauh & daftar cek tinggi di `04-onboarding-system.light.png`:**  
   Halaman `Cek sistem` merender semua item vertikal panjang dengan teks `"Memeriksa..."` berulang-ulang sehingga tombol `Kembali` / `Lanjut` terlempar jauh ke bawah viewport (tidak tampak di lipatan awal).  
   - **Solusi:** Kunci header progres & footer tombol `Kembali / Lanjut` secara tetap (`shrink_0`) dan buat area konten di tengah (`flex_1 overflow_y_scroll`), serta padatkan kartu item pemeriksaan ke 1 baris kompak.
4. **Pintasan masih teks polos (`07-onboarding-thanks.dark.png`):**  
   Kalimat `Tekan Ctrl+K kapan saja...` menulis `Ctrl+K` sebagai teks biasa padahal sudah punya komponen `ui::kbd`.  
   - **Solusi:** Pecah atau tampilkan badge `kbd` di footer ringkas.
5. **Artefak garis tipis gelap 1–2px di tepi kiri Light Mode (`01`, `04`, `30`, `49`, `51`):**  
   Terlihat garis vertikal gelap tipis di tepi kiri jendela pada hasil tangkapan Light Mode.  
   - **Solusi:** Periksa batas frame jendela GPUI vs border root element atau offset `DWMWA_EXTENDED_FRAME_BOUNDS` di `screens_page.rs` / window chrome Windows (`root.rs`) agar bingkai Light Mode bersih sampai pixel paling kiri.

---

### B. Workspace, Titlebar, Sidebar, Chat & Dokumen (`08`–`14`)
1. **Titlebar inkonsisten di halaman Full-Page (`08` vs `30` vs `51` vs `53`):**  
   - Di Workspace (`08`), 5 tombol toggle panel duduk menempel persis dengan ikon roda gigi Pengaturan (`⚙`) tanpa `v_divider` pemisah fungsi (toggle layout workspace vs navigasi halaman Pengaturan).
   - Di Pengaturan (`30`–`50`), **Omnibox (`Ctrl K`) menghilang** dari titlebar, padahal di Design System (`51`) & Labs (`53`) Omnibox tetap muncul — sementara ke-5 ikon toggle panel tetap menyala seolah sedang aktif!
   - **Solusi (`shell/titlebar.rs`):** Tambahkan `v_divider` sebelum ikon Pengaturan (`⚙`); tampilkan Omnibox secara konsisten di semua halaman (atau nonaktifkan/sembunyikan tombol layout workspace saat berada di rute `/settings`, `/design-system`, `/labs`, `/screens`).
2. **Sidebar — bobot tombol aksi & banner project (`08`, `09`, `13`, `16`):**  
   - `+ Chat baru` punya kotak latar + badge keycap `Ctrl N`, sedangkan `Automasi` tepat di bawahnya polos tanpa kotak (ketika tidak di-hover) — terlihat seperti dua tingkat hierarki berbeda padahal sama-sama aksi global di atas daftar project.
   - **Banner gambar project (`fpk`) di Light Mode (`09`, `16`):** Menaruh gambar kustom hitam-putih kontras tinggi langsung di baris project di dalam Sidebar Light Mode memecah ketenangan monokrom dan menurunkan keterbacaan nama `fpk` saat tidak terseleksi/aktif.  
   - **Solusi (`shell/sidebar.rs`):** Samakan gaya baris `+ Chat baru` dan `Automasi` (keduanya row bersih atau `+ Chat baru` menjadi primary pill yang memang menonjol sendiri dengan jarak pemisah), dan berikan gradient/scrim lembut adaptif tema pada banner project atau batasi banner sebagai thumbnail kotak kecil di kiri ikon folder.
3. **Tab `Berkas` di Sidebar (`13-workspace-docs-markdown.light.png`):**  
   - Ada 7 icon button berjejal rapat di 1 baris sempit tepat di atas kotak `Cari file di workspace...`, plus label `"Folder kosong."` menempel di pojok kiri atas kotak putih raksasa.
   - **Solusi (`shell/files_tree.rs`):** Kelompokkan aksi sekunder (upload/expand/collapse) ke menu `⋯` atau tampilkan hanya 3–4 ikon utama (Project picker, New file, New folder, Refresh); gunakan `ui::empty_state` terpusat untuk keadaan folder kosong.
4. **Chat Metadata Wrap Yatim (`13`, `14`, `15`, `16`):**  
   Saat panel agak menyempit, metadata di bawah pesan asisten:  
   `OpenCode · deepseek-v4.1-flash-free · 35d ·`  
   `24 Nov 17.40`  
   membungkus sambil meninggalkan tanda titik `·` menggantung sendirian di ujung baris pertama!  
   - **Solusi (`shell/chat_panel.rs` / `chat_parts.rs`):** Jangan gunakan trailing dot di dalam elemen fleksibel terpisah; letakkan separator `·` sebagai bagian awal item berikutnya (atau pakai `flex_nowrap` + format ringkas `OpenCode · deepseek-v4.1... · 35d`, dengan tanggal lengkap di tooltip hover).
5. **Cincin Konteks di Composer (`08`, `11`, `15`):**  
   Ikon lingkaran konteks (`O`) duduk sendirian di tengah-tengah ruang kosong antara kontrol kiri dan model picker kanan tanpa angka persentase atau label bantu.  
   - **Solusi (`shell/composer_info.rs`):** Rapikan posisi cincin tepat di samping model picker, atau tampilkan persentase mikro saat pemakaian konteks > 0% (`14%`) agar fungsinya langsung dipahami tanpa harus di-hover.

---

### C. Panel Alat & Rel Aktivitas Kanan (`15`–`24`)
1. **Posisi vertikal Empty State antar tool tidak seragam (`15` & `16` vs `17`):**  
   `15-tool-terminal.light.png` dan `16-tool-jobs.light.png` memusatkan `EmptyState` secara vertikal di tengah panel (sangat bersih), sedangkan `17-tool-git.dark.png` menempelkan kartu kosong `Pilih project untuk melihat status Git.` di **atas panel** menyisakan 80% ruang kosong hitam di bawahnya.  
   - **Solusi (`shell/git_panel.rs`, `tools.rs`):** Bungkus state kosong di Git, Perubahan, Berkas, dan seluruh tab Tool dengan `.flex_1().items_center().justify_center()`.
2. **Panel Browser menumpuk 4 bilah header sekaligus (`20-tool-browser.light.png`):**  
   Urutan dari atas: (1) Header panel `Browser ×`, (2) Bar Tab `google.com × +`, (3) Bar Alamat `← → ↻ https://...`, (4) Bar Simulasi Perangkat `Responsif | 1280×800 | Pas ke panel`. Total ~150px terbuang sebelum 1 piksel pun halaman web tampil! Dan saat konten WebView belum dirender (atau di background), area web putih polos tampak seperti halaman rusak tanpa indikator status.  
   - **Solusi (`shell/browser.rs`):** Jadikan Bar Simulasi Perangkat **terlipat secara default** (buka/tutup lewat tombol ikon HP di Bar Alamat), dan integrasikan Bar Tab dengan kontrol header panel atau rapatkan tingginya agar konten web punya ruang maksimal. Tambahkan overlay loading skeleton/spinner halus saat WebView sedang navigasi awal.
3. **Path OS Mentah Terpotong di Terminal (`15-tool-terminal.light.png`):**  
   Header konteks menampilkan `C:\Users\Abdi Guna Setiawan\AppData\Roaming...` yang selalu terpotong di panel sempit.  
   - **Solusi (`shell/terminal_panel.rs`):** Tampilkan nama folder terakhir (`ZandorDev` atau `~` / nama sesi) dengan path lengkap di tooltip saat hover.
4. **Polesan Data-Dense di Trajectory & Log (`23-tool-trajectory.dark.png`, `24-tool-log.dark.png`):**  
   - Di **Trajectory (`23`)**: chip filter (`Semua 48`, `Pesan 2`...) meluap ke 2 baris lalu ada `SearchBox` penuh di baris ke-3; teks `· 1 galat` turun baris dengan titik di depan; entri menampilkan duplikasi kata `step-start step-start`; entri `question` menampilkan double separator aneh `question — → The user...`.
   - Di **Log (`24`)**: entri `24/11 18:19 Engine engine: starting` mengulang prefiks `Engine` + `engine:`, tidak memakai font monospace (angka jam jadi tidak sejajar rapi jika log panjang), dan tombol destruktif `Bersihkan` tampil netral tanpa gaya Ghost-danger.
   - **Solusi (`shell/trajectory_panel.rs`, `session_tools.rs`):** Rapikan strip filter chip dengan horizontal scroll tipis, hapus prefix redundan (`step-start` cukup 1×, `question → ...` tanpa `—`), paksa font monospace (`t.code(t)`) di daftar Log, dan strip prefiks `engine:` ketika badge kategori sudah bertuliskan `Engine`.
5. **Rel Aktivitas Kanan (`08`, `15`, `24`):**  
   10 ikon vertikal bertumpuk seragam tanpa pemisah antara alat eksekusi (Terminal, Jobs, Git, Perubahan, Berkas, Browser) dengan alat inspeksi/diagnostik (Ikhtisar, Aktivitas, Trajectory, Log), plus highlight aktif di Light Mode (`#dcdcdc`) agak redup.  
   - **Solusi (`shell/layout.rs`):** Tambahkan pemisah `divider` horizontal tipis antara grup kerja & grup diagnostik, serta garis indikator aktif tipis `2px` di tepi kanan/kiri ikon aktif.

---

### D. Overlay, Dialog & Menu (`25`–`29`)
1. **Textarea Bug di Dialog Generate Gambar (`27-overlay-image-generate.dark.png`):**  
   Pembungkus luar diberi `min_h(5rem)`, **bukan elemen `TextInput`-nya**. Hasilnya: kotak input bergaris border hanya setinggi **1 baris tipis**, diikuti lubang ruang kosong hitam besar di bawahnya sebelum dropdown `Persegi (1024×1024)` (yang juga muncul telanjang tanpa label `"Ukuran"` di atasnya).  
   - **Solusi (`shell/image_dialog.rs`):** Pindahkan `min_h` ke `TextInput` / multiline input box, dan beri label jelas `"Ukuran gambar"` di atas `<Select>`.
2. **Global Search Kekosongan Besar (`26-overlay-global-search.light.png`):**  
   Sebelum ada hasil pencarian, modal tetap memakan tinggi tetap raksasa padahal isinya hanya satu baris teks `"Cari judul dan isi pesan di 2 sesi."`. Juga tidak ada tombol `×` atau penanda `Esc` di kanan atas.  
   - **Solusi (`shell/global_search.rs`):** Buat tinggi modal adaptif (kompak saat state kosong) dan tampilkan badge `Esc` + tombol tutup di sebelah kanan input pencarian.
3. **Konfirmasi Hapus & Menu Destruktif Kurang Tegas (`28-overlay-confirm-delete.light.png`, `29-overlay-titlebar-menu.dark.png`):**  
   - Di `28` Light Mode, tombol `ButtonVariant::Danger` (`Hapus semua`) berwarna isi merah sangat pucat dengan teks merah muda — sekilas tampak seperti tombol *disabled* ketimbang aksi destruktif yang perlu diwaspadai!
   - Di `29` Titlebar Menu (`Berkas`), aksi `"Hapus semua sesi Chat (tanpa project)"` berwarna teks putih netral tanpa penanda warna bahaya dan tanpa pemisah divider di atasnya.
   - **Solusi (`ui/button.rs`, `shell/titlebar.rs`):** Kuatkan kontras `ButtonVariant::Danger` di Light Mode (atau gunakan solid crimson `#dc2626` teks putih `#ffffff` khusus dialog konfirmasi destruktif, dan tinted hover yang lebih tegas); pisahkan item hapus di menu Berkas dengan hairline + warna teks `danger`.
4. **Kapitalisasi & Footer Command Palette (`25-overlay-command-palette`):**  
   Inkonsistensi kapitalisasi antara `"Buka design system"` (huruf kecil) vs `"Buka Screens"` & `"Buka Labs"` (huruf besar); posisi `"Tutup jendela"` menyelip di tengah grup; dan keycaps footer (`↑↓`, `↵`, `Esc`) belum punya micro-label penjelas (`Navigasi`, `Pilih`, `Tutup`).  
   - **Solusi (`assets/i18n/id.json`, `shell/command_center.rs`):** Seragamkan ke `"Buka Design System"` dan tambahkan label mikro di samping setiap keycap footer.

---

### E. Pengaturan, Tema, Memori, Automasi & Data (`30`–`50`)
1. **Arah Toggle Terbalik di dalam Modul yang Sama (`31` vs `45`):**  
   Di `Umum` (`31`), sakelar berada di **KANAN**. Begitu membuka `Memori dan skill` (`45-settings-memory-settings.dark.png`), sakelar pindah ke **KIRI**!  
   - **Solusi (`shell/memory_page.rs`):** Migrasikan baris toggle di tab Pengaturan Memori memakai `ui::settings_row` agar label di kiri dan sakelar selalu konsisten di kanan.
2. **Kontradiksi `[Toggle OFF] + Teks "Aktif"` (`43-settings-models.light.png`):**  
   Baris `Claude Code` dan `Codex` menampilkan sakelar dalam posisi **OFF (mati)**, tetapi persis 4px di sebelahnya tertulis teks tebal **"Aktif"**! Ini sangat membingungkan user apakah adaptornya sedang aktif atau nonaktif.  
   - **Solusi (`shell/acp_section.rs`):** Hapus kata statis `"Aktif"` di sebelah switch, atau jadikan dinamis (`"Aktif"` saat `true`, `"Nonaktif"` saat `false`) dengan tooltip yang jelas.
3. **Backtick Markdown Mentah di Tombol Aksi (`43-settings-models.light.png`):**  
   Tombol sekunder bertuliskan ``Salin `claude auth login` `` merender tanda backtick literal di dalam UI native.  
   - **Solusi (`assets/i18n/{id,en}.json`, `acp_section.rs`):** Ganti teks menjadi `"Salin perintah login"` atau tampilkan perintah di chip monospace terpisah.
4. **Tabrakan Label `"Tema"` & Kalimat Paradoks di Pengaturan Tampilan (`32-settings-appearance-themes`):**  
   - Dropdown paling atas berlabel **`Tema`** (pilih Terang / Gelap). Tepat di bawahnya, tab ke-1 juga berlabel **`Tema`** (pilih Zandor / Gemini / Claude).
   - Di bawah tab ada kalimat: *"Tema berlaku untuk mode gelap dan terang. Ganti mode di Pengaturan."* — padahal user **SUDAH berada di Pengaturan**, tepat di bawah dropdown pergantian mode!
   - Kartu tema yang sedang aktif punya lencana hijau **`Aktif`**, TAPI tetap menampilkan tombol **`Pakai`** yang disabled di pojok kiri bawah kartu.
   - **Solusi (`shell/settings_page.rs`, `shell/themes_section.rs`, `i18n`):** Ubah label setting paling atas menjadi **"Mode warna"** (`Terang / Gelap / Ikuti sistem`), hapus kalimat *"Ganti mode di Pengaturan."*, dan sembunyikan tombol **`Pakai`** pada kartu tema yang sudah aktif (sisakan tombol `Ekspor` + `Edit` bila kustom).
5. **Jargon Internal & Campur Bahasa di `Memori dan skill` (`45-settings-memory-settings.dark.png`):**  
   - Menyebut nama kompetitor/referensi internal `"Seperti Hermes Agent: ..."` di copy user-facing.
   - Kolom `Skill creator` di tabel `Per project` menulis `"Skill: ikuti bawaan"` (mengulang kata `Skill` yang sudah ada di header kolom).
   - Catatan kaki mencampur istilah Inggris `"panel Tools"` padahal seluruh UI Bahasa Indonesia memakai `"Alat"`.
   - **Solusi (`assets/i18n/{id,en}.json`, `memory_page.rs`):** Tulis copy netral produk (*"Mode otomatis: model memasang skill secara langsung..."*), ringkas nilai dropdown tabel ke `"Ikuti bawaan"`, dan ganti `"panel Tools"` menjadi `"panel Alat"`.
6. **Raw Keyboard Token di Pintasan (`37-settings-appearance-keys.dark.png`):**  
   Keycaps menampilkan `Alt` + `ArrowLeft` dan `Alt` + `ArrowRight` mentah-mentah.  
   - **Solusi (`shell/keys_section.rs`):** Petakan `ArrowLeft` → `←`, `ArrowRight` → `→`, `ArrowUp` → `↑`, `ArrowDown` → `↓`.
7. **Judul Ganda, Track Tab Melar, & JSON Dump Terbuka (`30`, `49`, `50`):**  
   - `49-settings-automation.light.png`: Heading halaman `Automasi` langsung disusul `Automasi Terjadwal` di bawahnya.
   - `50-settings-data.dark.png`: JSON konfigurasi 30+ baris langsung terhampar panjang di layar tanpa lipatan; cukup tampilkan di dalam disclosure/accordion `"Lihat JSON mentah"` (default tertutup) + tombol salin.
   - `30-settings-profile.light.png`: Track `Inisial | Gambar | Ilustrasi` membentang 100% menyisakan setengah latar kosong abu-abu, dan grid 12 ilustrasi membungkus 8+4 tidak simetris (lebih rapi jika `grid_cols(6)` → 6×2 seimbang).

---

### F. Dev Tools — Design System & Labs (`51`–`54`)
1. **Tiga Posisi Tombol "Kembali" di Tiga Halaman Full-Page (`30` vs `51` vs `53`):**  
   - Settings (`30`): `← Pengaturan` ada di **kiri atas sidebar**.
   - Design System (`51`): `← Aplikasi` ada di **sub-header kiri** di depan judul halaman.
   - Labs (`53`): `← Aplikasi` dilempar sendirian ke **pojok kanan atas**!
   - **Solusi (`ui/surface.rs`, `design_system_page.rs`, `labs_page.rs`, `screens_page.rs`):** Buat satu komponen seragam `full_page_header` dengan tombol `← Kembali` selalu konsisten di sisi kiri atas.
2. **Label `100%` Ganda & Nama Tema Terpotong (`51-devtools-design-system-tokens.light.png`):**  
   - Kontrol Skala UI di kanan sub-header merender **`100% [===o===] 100%`** — menampilkan angka `100%` persis dua kali mengapit slider (kanan sebenarnya tombol reset ke 100%).
   - Kartu live theme switcher tema utama sendiri terpotong menjadi **`Zandor (mon...`** akibat badge `Aktif` memakan ruang di sebelahnya.
   - **Solusi (`shell/design_system_page.rs`):** Ganti label kiri dengan judul singkat `"Skala"` dan jadikan pill kanan tombol `"Reset 100%"` hanya ketika nilai `!= 100%`; taruh badge `Aktif` atau border aksen di atas nama tema tanpa memotong nama tema default kita sendiri (`w_auto` / baris terpisah).
3. **Mockup Placeholder Terpotong (`52-devtools-design-system-organisms.dark.png`):**  
   Kotak search pada pratinjau Sidebar menunjukkan teks `Cari sesi, berkas, atau perinta|`. Gunakan teks mockup yang realistis terhadap lebar kotak pratinjau (`Cari sesi atau berkas...`).

---

## 4. Evaluasi Heuristik Nielsen (Ringkasan)

| # | Heuristik | Temuan Utama di Zandor GPUI | Status |
| :---: | --- | --- | :---: |
| 1 | Visibility of system status | Trajectory & badge jumlah rel baik; **buruk** di onboarding progress Light Mode (`04`), model tersembunyi saat panel terbuka (`15`), serta WebView loading blank (`20`). | Perlu Perbaikan |
| 2 | Match between system & real world | Raw path OS (`15`), `ArrowLeft` (`37`), backtick literal (`43`), dan jargon `Hermes Agent` / `panel Tools` (`45`). | Perlu Perbaikan |
| 3 | User control & freedom | Command Palette (`25`) & tombol kembali sudah ada, tapi 3 halaman memakai 3 posisi *Kembali* berbeda (`30`/`51`/`53`) dan Dialog Search tanpa tombol `×`/`Esc` visual (`26`). | Perlu Perbaikan |
| 4 | Consistency & standards | Toggle kanan (`31`) vs toggle kiri (`45`), segmented terbalik (`01`), `EmptyState` tengah (`15`) vs atas (`17`), label `Tema` ganda (`32`). | Kritis |
| 5 | Error prevention | Konfirmasi hapus di `28` terlalu pucat di Light Mode; aksi hapus semua di menu Berkas (`29`) tidak berwarna peringatan; toggle OFF dilabeli `Aktif` (`43`). | Perlu Perbaikan |
| 6 | Recognition rather than recall | Saat panel terbuka (`15`), user kehilangan nama model aktif dan melihat `"Bawaan"` tanpa konteks. | Kritis |
| 7 | Flexibility & efficiency of use | Pintasan & Command Palette kuat; **hancur** saat multi-panel membuat tombol Kirim Composer turun ke kiri baris ke-2 (`14`). | Kritis |
| 8 | Aesthetic & minimalist design | Chat-only (`11`) sangat rapi; Pengaturan penuh spam *"Kembalikan ke default"* (`31`) & JSON mentah (`50`), plus 4 header bertumpuk di Browser (`20`). | Perlu Perbaikan |
| 9 | Recover from errors | State error di Trajectory (`23`) jelas, tetapi empty state di Berkas (`13`) dan Git (`17`) terasa belum selesai dipoles. | Cukup |
| 10 | Help & documentation | Design System & Screens internal kuat; onboarding (`01`–`07`) dan dialog masih minim petunjuk kontekstual ringkas. | Cukup |

---

## 5. Roadmap Perbaikan Terurut (Actionable Plan)

### Sprint 1 — P0 Quick Wins (Dampak Maksimal, Risiko Rendah)
- [x] **Hapus spam *"Kembalikan ke default"* (`settings_page.rs`, `ui/surface.rs`):** Sembunyikan saat masih default; pindahkan menjadi icon button `undo` inline di kanan ketika berubah.
- [x] **Perbaiki `0px` card padding Pengaturan (`settings_page.rs`, `profile_section.rs`, `models_section.rs`, `acp_section.rs`, `automation_page.rs`, `voice_section.rs`, `update_section.rs`, `notification_section.rs`):** Seragamkan `.px(t.space(4)).py(t.space(3))` untuk seluruh child card non-`settings_row`.
- [x] **Perbaiki Progress Bar Onboarding Light Mode (`onboarding_page.rs`):** Ganti `t.colors.raised` dengan `t.colors.active`, plus kunci header/footer saat body panjang.
- [x] **Fix Textarea `min_height_rem` Dialog Generate Gambar (`ui/text_input.rs`, `image_dialog.rs`) + label `"Ukuran"`.**
- [x] **Balik prioritas Model vs `"Bawaan"` di Composer (`chat_panel.rs`, `model_picker.rs`, `ui/select.rs`):** Pertahankan nama model ringkas saat lebar menengah, sembunyikan dropdown variant/reasoning lebih dulu; tetap tampilkan chevron dropdown di `icon_only`.

### Sprint 2 — P1 Ketahanan Multi-Panel & Konsistensi Komponen
- [x] **Anti-wrap Composer (`chat_panel.rs`):** Kunci tombol Kirim tetap rata kanan 1 baris di lebar sempit (`14-workspace-all-panels`).
- [x] **Wrap toolbar Dokumen (`docs_panel.rs`, ikon `link` Salin path) & wrap tombol Ikhtisar (`overview_panel.rs`).**
- [x] **Perbaiki grid 2×2 Tipografi (`type_section.rs`) & tab strip Appearance (`settings_page.rs`).**
- [x] **Samakan `EmptyState` vertikal terpusat (`widgets.rs`, `files_tree.rs`), arah toggle `settings_row` (`memory_page.rs`), dan gaya segmented `ui::tabs` (`onboarding_page.rs`, `profile_section.rs`).**
- [x] **Bereskan UI Browser 4-header (`browser.rs`):** Lipat bar Simulasi Perangkat secara default ke toggle ikon ponsel di Address Bar.
- [x] **Bersihkan kontradiksi UI & copywriting:** Label `"Mode warna"` (`32`), hapus `"Aktif"` di sebelah switch (`43`), hapus backtick literal, ganti `ArrowLeft/Right` menjadi panah visual (`state.rs`, `37`), hapus jargon internal (`45`), rapikan header Terminal (`terminal_panel.rs`), Trajectory (`trajectory_panel.rs`), dan Log (`tools.rs`), serta cegah orphan bullet wrap di metadata chat (`chat_parts.rs`).

### Sprint 3 — P2 Estetika & Polish Profesional
- [x] **Titlebar & Header Full-Page Seragam (`titlebar.rs`, `design_system_page.rs`, `labs_page.rs`, `screens_page.rs`):** Tambahkan `v_divider` sebelum `⚙`, tampilkan Omnibox konsisten, sembunyikan toggle workspace palsu di full-page, dan samakan posisi tombol *Kembali* di kiri atas.
- [x] **Kuatkan `ButtonVariant::Danger` di Light Mode (`ui/button.rs`) & penanda destruktif di menu `Dev Tools` (`titlebar.rs`).**
- [x] **Polish Pengaturan, Overlay & Design System:** Disclosure lipat JSON Pengaturan (`settings_page.rs`), grid avatar 6×2 (`profile_section.rs`), Global Search kompak + `Esc` & `×` (`global_search.rs`), label footer Command Palette (`command_center.rs`), serta rapikan `Zandor (monokrom)` & slider Skala di Design System (`design_system_page.rs`).
- [ ] **Opsional lanjutan:** Scrim adaptif tema untuk banner kustom project di sidebar (`sidebar.rs`) dan investigasi garis tepi kiri 1–2px DWM saat Light Mode.

---

## 6. Status Pasca-Perbaikan & Verifikasi Visual (25 November 2026)

Seluruh item tercentang di **Sprint 1–3** telah diimplementasikan, dikompilasi di **Zandor Dev**, lalu dilakukan **tangkap ulang penuh 108 screenshot nyata** (`ZANDOR_CAPTURE_SCREENS=1`, keluar 0) dan inspeksi visual langsung terhadap 26 tangkapan layar utama:
- **Onboarding (`01`, `04`):** Segmented control selaras dengan `ui::tabs`, progress bar kontras di Light Mode, footer navigasi selalu terlihat di viewport.
- **Workspace & Multi-Panel (`13`, `14`):** Toolbar Dokumen tidak lagi terpotong; Composer bertahan 1 baris dengan tombol **Kirim** terkunci di kanan; **Perubahan** di Ikhtisar menampilkan `Lihat` + `Buat PR` utuh; rel kanan berpemisah & berindikator aktif vertikal; `Folder kosong.` terpusat di Sidebar.
- **Tools & Overlays (`15`, `17`, `20`, `23`, `24`, `25`, `26`, `27`, `28`, `29`):** Nama model tetap terbaca saat Terminal/Tools terbuka; Git empty state terpusat; Browser tampil 3 baris lega; Log monospace rapi & Trajectory bersih; textarea Generate Gambar setinggi `5rem`; Global Search kompak; tombol Danger dan menu destruktif berpenanda kontras jelas.
- **Settings & Dev Tools (`30`, `31`, `32`, `33`, `37`, `43`, `45`, `49`, `50`, `51`, `52`, `53`):** Spam *"Kembalikan ke default"* lenyap (ikon `undo` inline hanya saat diubah); padding kartu seragam `16px`; toggle Memori di kanan; grid Tipografi 2×2 & tab 6 item utuh; Avatar 6×2 simetris; JSON dapat dilipat; Design System & Labs seragam.
