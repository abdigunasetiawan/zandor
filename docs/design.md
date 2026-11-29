# Preferensi Visual & Design System — Zandor (GPUI)

> Token tema & skala: `apps/desktop-gpui/src/theme.rs` · Derivasi tema preset/kustom: `apps/desktop-gpui/src/core/appearance.rs` · Komponen terpusat: `apps/desktop-gpui/src/ui/` · Halaman hidup: `/design-system` (`apps/desktop-gpui/src/shell/design_system_page.rs`).

- **Tema default monokrom tenang:** tanpa warna primary hiasan; aksen netral kontras tinggi, dan warna semantik (merah/hijau/kuning) hanya untuk status, diff, atau izin.
  - **Gelap (Dark):** `bg` `#111111`, `surface` `#161616`, `raised` `#1d1d1d`, `composer` `#1b1b1b`, `fg` `#ededed`, `fg_muted` `#9e9e9e`, `fg_subtle` `#858585`, `border_strong` `#666666`.
  - **Terang (Light):** `bg` `#f8f8f8`, `surface` `#f0f0f0`, `raised` `#ffffff`, `composer` `#ffffff`, `fg` `#141414`, `fg_muted` `#575757`, `fg_subtle` `#666666`, `border_strong` `#8a8a8a`.
- **Multi-tema kustomisasi penuh:** switching preset atau tema kustom di Pengaturan → Tampilan atau Design System langsung menghitung ulang seluruh turunan permukaan (`frame`, `bubble`, `composer`, `segment`, `segment_active`, `border_soft`, `scrollbar`, `scrollbar_hover`) lewat `apply_colors` / `resolved_colors`.
- **Rumus Nested Border Radius:** elemen di dalam wadah ber-padding wajib menjaga kelengkungan paralel lewat `rem::inner_radius_rem(outer_rem, pad_rem)` = `max(RADIUS_XS, outer_rem - pad_rem)` (mempertahankan `0.0` dan `RADIUS_FULL`) atau helper `Theme::inner_radius`.
  - Skala radius `rem`: `RADIUS_XS` `0.25`, `RADIUS_SM` `0.375`, `RADIUS_MD` `0.5`, `RADIUS_LG` `0.75`, `RADIUS_XL` `1.0`, `RADIUS_FULL` `62.`.
- **Pustaka Komponen Terpusat (`crate::ui::*`):** seluruh shell dan halaman penuh memakai satu sumber komponen (`SurfaceKind`, `surface`, `card`, `panel_header`, `section_header`, `list_row`, `search_box`, `chip`, `status_dot`, `empty_state`, `banner`, `progress_bar`, `settings_row`, `settings_group`, `divider`, `button`, `tabs`, `dialog`, `toast`, `menu_popup`).
- **Font & Tipografi:** `Inter` untuk UI dan `Fira Code` untuk kode (`h1`–`h4`, `p`, `small`, `link`, `button`, `label`, `code` via `TypeStyle`). Font UI, kode, dan terminal dapat diatur pengguna.
- **Zoom UI:** lewat `uiScale` (`75–150%`), seluruh ukuran berbasis `rem`; konten webview Browser tidak ikut di-zoom UI.
- **Arsitektur Ruang Kerja:** Bilah Judul (`TITLEBAR_HEIGHT`), Sidebar (`Chrome` / `surface`), Kanvas Percakapan & Dokumen & Alat (`Panel` / `bg`, pemisah hairline penuh tanpa bayangan), dan Rail Alat (`surface`).
- **Overlay & Aksesibilitas:** dialog/palet/menu menyembunyikan webview bawaan (WebView2 airspace), tanpa dialog OS bawaan (`alert`/`confirm`), kontras teks ≥ 4.5:1 dan fokus terlihat.
- **Halaman Design System (`/design-system`):** 10 seksi interaktif lengkap (`Tokens & Tema`, `Atom`, `Molekul`, `Organisme Harness`, `Layout Workspace`, `Menu & Popover`, `Modal & Overlay`, `Halaman Aplikasi`, `Prinsip & Copywriting`, `Pintasan Keyboard`).
