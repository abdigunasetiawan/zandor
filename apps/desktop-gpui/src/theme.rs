//! Token desain Zandor — port 1:1 dari packages/ui/src/styles/tokens.css.
//! Ukuran dalam rem (1rem = 16px × ui_scale), warna sama persis dengan CSS.
#![allow(dead_code)]
use gpui::{SharedString, px, rgb, rgba, Global, Hsla, Pixels};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

/// Langkah skala yang didukung (ADR-025): 75-150%.
pub const UI_SCALES: [f32; 7] = [0.75, 0.875, 1.0, 1.125, 1.25, 1.375, 1.5];

/// Skala berikutnya/sebelumnya dalam daftar; berhenti di ujung.
pub fn step_scale(current: f32, dir: i32) -> f32 {
    let i = UI_SCALES
        .iter()
        .position(|s| (*s - current).abs() < 1e-4)
        .unwrap_or(2) as i32;
    UI_SCALES[(i + dir).clamp(0, UI_SCALES.len() as i32 - 1) as usize]
}

#[derive(Clone, Debug)]
pub struct Colors {
    pub frame: Hsla,
    pub bg: Hsla,
    pub surface: Hsla,
    /// Latar Sidebar & rel alat saat opsi `distinctChrome` aktif (lebih redup halus dari kanvas utama).
    pub chrome: Hsla,
    pub raised: Hsla,
    pub hover: Hsla,
    pub active: Hsla,
    pub border: Hsla,
    pub segment: Hsla,
    pub segment_active: Hsla,
    pub border_soft: Hsla,
    pub composer: Hsla,
    pub bubble: Hsla,
    pub scrollbar: Hsla,
    pub scrollbar_hover: Hsla,
    pub border_strong: Hsla,
    pub fg: Hsla,
    pub fg_muted: Hsla,
    pub fg_subtle: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub focus: Hsla,
    pub backdrop: Hsla,
    pub danger: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub shadow: Hsla,
    pub code_keyword: Hsla,
    pub code_string: Hsla,
    pub code_number: Hsla,
    pub code_comment: Hsla,
    pub code_function: Hsla,
    pub code_type: Hsla,
    pub code_attr: Hsla,
    pub code_add: Hsla,
    pub code_del: Hsla,
    /// Latar/teks blok kode dari tema editor (None = token permukaan).
    pub code_bg: Option<Hsla>,
    pub code_fg: Option<Hsla>,
    /// Warna nomor baris dari tema editor (`editorLineNumber.foreground`).
    pub code_ln: Option<Hsla>,
}

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}
fn a(hex: u32, alpha: f32) -> Hsla {
    rgba((hex << 8) | (alpha * 255.0).round() as u32).into()
}

/// Setara `color-mix(in srgb, x p, y)`.
pub fn mix(x: Hsla, p: f32, y: Hsla) -> Hsla {
    let (xa, ya) = (x.to_rgb(), y.to_rgb());
    gpui::Rgba {
        r: xa.r * p + ya.r * (1. - p),
        g: xa.g * p + ya.g * (1. - p),
        b: xa.b * p + ya.b * (1. - p),
        a: xa.a * p + ya.a * (1. - p),
    }
    .into()
}

impl Colors {
    /// Sistem Desain v2 (redesign 12-2026): latar #0b0b0c, kartu = latar + ±3% putih (lebih terang dari kanvas),
    /// hover/active/border = alpha putih (bukan abu solid), teks dua tingkat. Tema Zandor tetap MONOKROM: `accent` =
    /// hitam/putih (tombol utama); biru hanya di `focus` = aksen hemat (toggle/checkbox aktif, centang, fokus, info).
    ///
    /// Desember 2026: palet "Obsidian Pro" versi abu NETRAL (tanpa rona biru, permintaan pemilik): kanvas #0A0A0A,
    /// kartu #121212, popover #171717, track cekung #0D0D0D, hairline #262626, teks #F1F1F1 / #979797, tombol #F3F3F3.
    pub fn dark() -> Self {
        let bg = c(0x0a0a0a);
        let fg = c(0xf1f1f1);
        Self {
            frame: mix(bg, 0.6, c(0)),
            bg,
            surface: c(0x121212),
            chrome: c(0x070707),
            raised: c(0x171717),
            hover: a(0xffffff, 0.06),
            active: a(0xffffff, 0.09),
            border: c(0x262626),
            segment: c(0x0d0d0d),
            segment_active: c(0x1c1c1c),
            border_soft: a(0xffffff, 0.07),
            composer: c(0x141414),
            bubble: mix(fg, 0.075, bg),
            scrollbar: a(0xffffff, 0.14),
            scrollbar_hover: a(0xffffff, 0.26),
            border_strong: c(0x606060),
            fg,
            fg_muted: c(0x979797),
            fg_subtle: c(0x8a8a8a),
            accent: c(0xf3f3f3),
            on_accent: c(0x0b0b0b),
            focus: c(0x4a78f0),
            backdrop: a(0, 0.66),
            danger: c(0xff6363),
            success: c(0x5ccf8b),
            warning: c(0xe0b341),
            shadow: a(0, 0.6),
            code_keyword: c(0x79b8ff),
            code_string: c(0x9ecb7a),
            code_number: c(0xe6a95e),
            code_comment: c(0x8a8a8a),
            code_function: c(0xd2a8ff),
            code_type: c(0xffab70),
            code_attr: c(0x85e89d),
            code_add: c(0x9ecb7a),
            code_del: c(0xff7b72),
            code_bg: None,
            code_fg: None,
            code_ln: None,
        }
    }

    /// Terang v2: kanvas #fafafa, kartu/composer putih (lebih terang dari kanvas), alpha untuk hover/border.
    /// Desember 2026: "Obsidian Pro" terang abu netral — kanvas #F5F5F5, kartu putih, track #E6E6E6, hairline #E0E0E0,
    /// teks #131313 / #636363, tombol utama #181818.
    pub fn light() -> Self {
        let bg = c(0xf5f5f5);
        let fg = c(0x131313);
        Self {
            frame: mix(bg, 0.95, c(0)),
            bg,
            surface: c(0xffffff),
            chrome: c(0xefefef),
            raised: c(0xffffff),
            hover: a(0x131313, 0.05),
            active: a(0x131313, 0.08),
            border: c(0xe0e0e0),
            segment: c(0xe6e6e6),
            segment_active: c(0xffffff),
            border_soft: a(0x131313, 0.07),
            composer: c(0xffffff),
            bubble: mix(fg, 0.05, bg),
            scrollbar: a(0, 0.14),
            scrollbar_hover: a(0, 0.26),
            border_strong: c(0x8c8c8c),
            fg,
            fg_muted: c(0x636363),
            fg_subtle: c(0x6e6e6e),
            accent: c(0x181818),
            on_accent: c(0xffffff),
            focus: c(0x2f5fe0),
            backdrop: a(0, 0.46),
            danger: c(0xe5484d),
            success: c(0x1b7a43),
            warning: c(0x8a6100),
            shadow: a(0, 0.12),
            code_keyword: c(0x0b5cad),
            code_string: c(0x1a7f37),
            code_number: c(0xa35200),
            code_comment: c(0x6b6b6b),
            code_function: c(0x7f3fbf),
            code_type: c(0x9a4a00),
            code_attr: c(0x116329),
            code_add: c(0x1a7f37),
            code_del: c(0xc62828),
            code_bg: None,
            code_fg: None,
            code_ln: None,
        }
    }

    /// Gaya Kaca: permukaan tembus pandang di atas latar jendela buram (alpha, bukan warna baru).
    /// `strength` 0..=1 = kekuatan transparansi (0 hampir buram, 1 paling tembus). Teks, border, dan warna
    /// status tidak diubah; kontras teks tetap dari `fg`. Composer dan gelembung tetap lebih padat agar teks terbaca.
    pub fn glassify(&mut self, dark: bool, strength: f32) {
        let s = strength.clamp(0., 1.);
        let k = |x: Hsla, al: f32| Hsla { a: al, ..x };
        let base = 1. - 0.9 * s;
        let layer = base + (1. - base) * 0.2;
        self.frame = k(self.frame, 0.0);
        self.bg = k(self.bg, base);
        self.surface = k(self.surface, layer);
        self.chrome = k(self.chrome, base * 0.85);
        self.raised = k(self.raised, layer);
        self.segment = k(self.segment, layer);
        self.composer = k(self.composer, 1. - 0.25 * s);
        self.bubble = k(self.bubble, 1. - 0.5 * s);
        self.border = k(self.border, if dark { 0.16 } else { 0.14 });
    }
}

/// Satu variabel tipografi: ukuran (rem) / ketebalan / tinggi baris / jarak huruf (em).
#[derive(Clone, Copy, Debug)]
pub struct TypeStyle {
    /// Indeks di TYPE_VARS (untuk override dari Tampilan).
    pub id: usize,
    pub size: f32,
    pub weight: f32,
    pub lh: f32,
    pub tracking: f32,
}
const fn ts(id: usize, size: f32, weight: f32, lh: f32, tracking: f32) -> TypeStyle {
    TypeStyle { id, size, weight, lh, tracking }
}
pub const TYPE_VARS: [&str; 10] = ["h1", "h2", "h3", "h4", "p", "small", "link", "button", "label", "code"];
pub const H1: TypeStyle = ts(0, 1.5, 600., 1.25, -0.02);
pub const H2: TypeStyle = ts(1, 1.125, 600., 1.35, -0.01);
pub const H3: TypeStyle = ts(2, 0.9375, 600., 1.4, 0.);
pub const H4: TypeStyle = ts(3, 0.875, 500., 1.4, 0.);
pub const P: TypeStyle = ts(4, 0.875, 400., 1.55, 0.);
pub const SMALL: TypeStyle = ts(5, 0.78125, 400., 1.45, 0.);
pub const LINK: TypeStyle = ts(6, 0.875, 500., 1.55, 0.);
pub const BUTTON: TypeStyle = ts(7, 0.875, 500., 1.2, 0.);
pub const LABEL: TypeStyle = ts(8, 0.875, 500., 1.35, 0.);
pub const CODE: TypeStyle = ts(9, 0.8125, 400., 1.5, 0.);

pub const FONT_UI: &str = "Inter";
pub const FONT_CODE: &str = "IBM Plex Mono";
pub const FONT_TERMINAL: &str = "JetBrainsMono Nerd Font Mono";

/// Nilai rem dari tokens.css + skala radius terkalibrasi untuk rumus nested border radius.
pub mod rem {
    pub const SPACE: [f32; 8] = [0., 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0];
    pub const RADIUS_XS: f32 = 0.25;
    pub const RADIUS_SM: f32 = 0.375;
    pub const RADIUS_MD: f32 = 0.5;
    pub const RADIUS_LG: f32 = 0.75;
    pub const RADIUS_XL: f32 = 1.0;
    pub const RADIUS_FULL: f32 = 62.;
    pub const CONTROL_SM: f32 = 1.5;
    pub const CONTROL_MD: f32 = 2.0;
    pub const CONTROL_LG: f32 = 2.25;
    /// Kontrol besar (form utama/onboarding). Semua kontrol dalam satu baris wajib sama tinggi.
    pub const CONTROL_XL: f32 = 2.5;
    /// Tinggi nyaman khusus elemen input teks & kotak pencarian (tidak pernah sekecil `CONTROL_SM` 24px).
    pub const INPUT_SM: f32 = 2.0;
    pub const INPUT_MD: f32 = 2.0; // = CONTROL_MD: input & tombol satu baris sama tinggi
    pub const INPUT_LG: f32 = 2.25; // = CONTROL_LG
    pub const ICON_SM: f32 = 0.875;
    pub const ICON_MD: f32 = 1.0;
    pub const ICON_LG: f32 = 1.25;
    pub const TITLEBAR_HEIGHT: f32 = 2.375;
    pub const PANEL_HEADER_HEIGHT: f32 = 2.375;
    pub const RAIL_WIDTH: f32 = 3.0;
    pub const SEPARATOR: f32 = 0.375;
    pub const CHAT_WIDTH: f32 = 46.;
    pub const CHAT_COMPOSER_RATIO: f32 = 1.2;
    pub const DOC_WIDTH: f32 = 48.;

    /// Rumus nested border radius konsentris: `R_inner = max(RADIUS_XS, R_outer - padding)`.
    /// Menjaga kelengkungan paralel antara wadah luar dan elemen anak di dalamnya.
    pub fn inner_radius_rem(outer_rem: f32, pad_rem: f32) -> f32 {
        if outer_rem <= 0.0 {
            0.0
        } else if outer_rem >= RADIUS_FULL {
            RADIUS_FULL
        } else {
            (outer_rem - pad_rem).max(RADIUS_XS)
        }
    }

    /// Rumus balik nested border radius: `R_outer = R_inner + padding`.
    pub fn outer_radius_rem(inner_rem: f32, pad_rem: f32) -> f32 {
        if inner_rem >= RADIUS_FULL {
            RADIUS_FULL
        } else {
            inner_rem + pad_rem
        }
    }
}
pub const DURATION_FAST_MS: u64 = 90;
pub const DURATION_BASE_MS: u64 = 150;

#[derive(Clone)]
pub struct Theme {
    pub mode: ThemeMode,
    pub dark: bool,
    pub scale: f32,
    pub colors: Colors,
    /// Pakai warna recessed terpisah (`colors.chrome`) pada Sidebar dan rel alat; false = seragam dengan `colors.bg`.
    pub distinct_chrome: bool,
    /// Tipografi efektif (default + override Tampilan), urut TYPE_VARS.
    pub types: [TypeStyle; 10],
    pub font_ui: SharedString,
    pub font_code: SharedString,
    pub font_terminal: SharedString,
    /// Gaya panel chat dari Tampilan (None = bawaan).
    pub chat: ChatVars,
}

/// Port variabel --z-chat-* (tokens.css).
#[derive(Clone, Debug, Default)]
pub struct ChatVars {
    pub opacity: Option<f32>,
    pub weight: Option<f32>,
    pub size: Option<f32>,
    pub gap: Option<f32>,
    pub font: Option<SharedString>,
    pub width: Option<f32>,
    pub line: Option<f32>,
    pub tracking: Option<f32>,
    pub code_size: Option<f32>,
    pub composer_ratio: Option<f32>,
}

impl Global for Theme {}

impl Theme {
    pub fn new(mode: ThemeMode, system_dark: bool, scale: f32) -> Self {
        let dark = match mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => system_dark,
        };
        Self {
            mode,
            dark,
            scale,
            colors: if dark { Colors::dark() } else { Colors::light() },
            distinct_chrome: false,
            types: [H1, H2, H3, H4, P, SMALL, LINK, BUTTON, LABEL, CODE],
            font_ui: FONT_UI.into(),
            font_code: FONT_CODE.into(),
            font_terminal: FONT_TERMINAL.into(),
            chat: ChatVars::default(),
        }
    }
    /// Gaya tipografi efektif untuk variabel ini.
    pub fn ty(&self, s: TypeStyle) -> TypeStyle {
        self.types[s.id]
    }
    /// Warna latar Sidebar dan rel alat: memakai `chrome` bila opsi aktif, atau seragam dengan `bg`.
    pub fn side_panel_bg(&self) -> Hsla {
        if self.distinct_chrome { self.colors.chrome } else { self.colors.bg }
    }
    /// rem → piksel sesuai skala UI.
    pub fn rem(&self, r: f32) -> Pixels {
        px(r * 16. * self.scale)
    }
    pub fn space(&self, i: usize) -> Pixels {
        // Indeks di luar skala dijepit ke langkah terbesar (dulu panic → aplikasi crash).
        if i >= rem::SPACE.len() {
            eprintln!("peringatan: t.space({i}) di luar skala SPACE");
        }
        self.rem(rem::SPACE[i.min(rem::SPACE.len() - 1)])
    }
    /// Radius anak konsentris di dalam wadah beradius `outer_rem` dengan jarak `pad_rem`.
    pub fn inner_radius(&self, outer_rem: f32, pad_rem: f32) -> Pixels {
        self.rem(rem::inner_radius_rem(outer_rem, pad_rem))
    }
    /// Radius luar konsentris di sekitar anak beradius `inner_rem` dengan jarak `pad_rem`.
    pub fn outer_radius(&self, inner_rem: f32, pad_rem: f32) -> Pixels {
        self.rem(rem::outer_radius_rem(inner_rem, pad_rem))
    }
    /// Satu lapis bayangan hitam (opasitas kecil, blur lebar) — bahan elevasi berlapis v2.
    fn layer(&self, y: f32, blur: f32, spread: f32, alpha: f32) -> gpui::BoxShadow {
        gpui::BoxShadow {
            color: Hsla { a: alpha, ..self.colors.shadow },
            offset: gpui::point(px(0.), self.rem(y)),
            blur_radius: self.rem(blur),
            spread_radius: self.rem(spread),
            inset: false,
        }
    }
    /// Palet seri grafik (satu-satunya sumber warna seri/titik sumber di grafik). Chrome tetap monokrom; seri boleh
    /// berwarna merek: 0 = netral (OpenCode/lainnya), 1 = Claude (jingga), 2 = Codex (hijau), 3 = Gemini/Antigravity
    /// (biru), 4 = ungu, 5 = merah muda. Nilai terang digelapkan agar tetap kontras di latar putih.
    pub fn chart_series(&self) -> [Hsla; 6] {
        if self.dark {
            [c(0xb4b4b4), c(0xe0875f), c(0x3fbf8f), c(0x6ea2f7), c(0xb08cf0), c(0xec7fb0)]
        } else {
            [c(0x5c5c5c), c(0xc2603a), c(0x15845c), c(0x2f6bd8), c(0x7c4fd0), c(0xc2457e)]
        }
    }
    /// Elevasi kartu (`elev_card`): tanpa drop shadow di kedua tema (pemisah oleh
    /// warna kartu + border hairline).
    pub fn shadow_1(&self) -> Vec<gpui::BoxShadow> {
        // Obsidian Pro: kartu menangkap cahaya dari atas (garis spekular inset 1px); gelap + bayangan jatuh lembut.
        if self.dark {
            vec![self.sh(0., 1., 0., 0., 0xffffff, 0.08, true), self.sh(0., 14., 36., -12., 0, 0.78, false)]
        } else {
            vec![self.sh(0., 1., 0., 0., 0xffffff, 0.92, true)]
        }
    }
    fn sh(&self, x: f32, y: f32, blur: f32, spread: f32, rgb: u32, alpha: f32, inset: bool) -> gpui::BoxShadow {
        gpui::BoxShadow {
            color: a(rgb, alpha),
            offset: gpui::point(self.rem(x / 16.), self.rem(y / 16.)),
            blur_radius: self.rem(blur / 16.),
            spread_radius: self.rem(spread / 16.),
            inset,
        }
    }
    /// Permukaan spekular tombol utama (Raycast): gradien mikro vertikal dari `accent` + sorot atas inset.
    pub fn solid_surface(&self) -> (gpui::Background, Vec<gpui::BoxShadow>) {
        let acc = self.colors.accent;
        let (top, bottom) = if self.dark { (mix(c(0xffffff), 0.75, acc), mix(acc, 0.94, c(0x707070))) } else { (mix(c(0xffffff), 0.1, acc), mix(acc, 0.85, c(0))) };
        let bg = gpui::linear_gradient(180., gpui::linear_color_stop(top, 0.), gpui::linear_color_stop(bottom, 1.));
        let sh = if self.dark {
            vec![self.sh(0., 1., 0., 0., 0xffffff, 0.95, true), self.sh(0., 1., 2., 0., 0, 0.55, false), self.sh(0., 6., 18., -6., 0xffffff, 0.12, false)]
        } else {
            vec![self.sh(0., 1., 0., 0., 0xffffff, 0.18, true), self.sh(0., 1., 2., 0., 0, 0.25, false), self.sh(0., 6., 14., -6., 0, 0.22, false)]
        };
        (bg, sh)
    }
    /// Sorot atas tombol sekunder/outline (garis cahaya inset 1px).
    pub fn raised_highlight(&self) -> Vec<gpui::BoxShadow> {
        if self.dark { vec![self.sh(0., 1., 0., 0., 0xffffff, 0.07, true)] } else { vec![self.sh(0., 1., 0., 0., 0xffffff, 0.9, true)] }
    }
    /// Pelat timbul kontrol sekunder (pil composer, Select, badge netral): latar `secondary` + sorot atas + bayangan kecil.
    pub fn raised_plate(&self) -> (Hsla, Vec<gpui::BoxShadow>) {
        if self.dark {
            (self.colors.segment_active, vec![self.sh(0., 1., 0., 0., 0xffffff, 0.1, true), self.sh(0., 1., 2., 0., 0, 0.48, false)])
        } else {
            (mix(self.colors.fg, 0.05, c(0xffffff)), vec![self.sh(0., 1., 0., 0., 0xffffff, 0.9, true), self.sh(0., 1., 2., 0., 0, 0.08, false)])
        }
    }
    /// Latar sumur cekung (input): sedikit lebih dalam dari kartu.
    pub fn input_bg(&self) -> Hsla {
        let c = &self.colors;
        if c.surface.a < 0.99 { c.surface } else { mix(c.bg, if self.dark { 0.6 } else { 0.4 }, c.surface) }
    }
    /// Bayangan sumur cekung (input, kolom cari): inset lembut di atas + garis cahaya tipis di bawah.
    pub fn well_shadow(&self) -> Vec<gpui::BoxShadow> {
        if self.dark {
            vec![self.sh(0., 2., 6., 0., 0, 0.62, true), self.sh(0., 1., 0., 0., 0xffffff, 0.06, false)]
        } else {
            vec![self.sh(0., 2., 4., 0., 0, 0.1, true), self.sh(0., 1., 0., 0., 0xffffff, 0.55, false)]
        }
    }
    /// Track tab terukir (Brushed Metal): inset dalam + garis cahaya bawah.
    pub fn track_shadow(&self) -> Vec<gpui::BoxShadow> {
        if self.dark {
            vec![self.sh(0., 2., 6., 0., 0, 0.78, true), self.sh(0., -1., 0., 0., 0xffffff, 0.08, true)]
        } else {
            vec![self.sh(0., 2., 5., 0., 0, 0.2, true), self.sh(0., -1., 0., 0., 0xffffff, 0.78, true)]
        }
    }
    /// Tab aktif = pelat beveled timbul di dalam track.
    pub fn tab_plate(&self) -> (gpui::Background, Vec<gpui::BoxShadow>) {
        if self.dark {
            let base = self.colors.segment;
            (
                gpui::linear_gradient(180., gpui::linear_color_stop(mix(c(0xffffff), 0.13, base), 0.), gpui::linear_color_stop(mix(c(0xffffff), 0.06, base), 1.)),
                vec![self.sh(0., 1., 0., 0., 0xffffff, 0.2, true), self.sh(0., -1.5, 2., 0., 0, 0.64, true), self.sh(0., 2., 6., 0., 0, 0.48, false)],
            )
        } else {
            (
                gpui::linear_gradient(180., gpui::linear_color_stop(c(0xffffff), 0.), gpui::linear_color_stop(c(0xf2f2f2), 1.)),
                vec![self.sh(0., 1., 0., 0., 0xffffff, 0.96, true), self.sh(0., -1.5, 2., 0., 0, 0.16, true), self.sh(0., 2., 5., 0., 0, 0.12, false)],
            )
        }
    }
    /// Latar notifikasi netral ala Linear: status hanya lewat pendaran halus dari pojok kiri atas.
    pub fn semantic_glow(&self, base: Hsla, tone: Hsla, strength: f32) -> gpui::Background {
        gpui::linear_gradient(135., gpui::linear_color_stop(mix(tone, strength, base), 0.), gpui::linear_color_stop(base, 0.62))
    }
    /// Elevasi popover/menu (`elev_popover`): gelap = dua lapis lembut; terang = tanpa shadow (pemilik, 05-12-2026).
    pub fn shadow_2(&self) -> Vec<gpui::BoxShadow> {
        if self.dark {
            vec![self.layer(0.125, 0.25, 0., 0.3), self.layer(1.0, 2.25, -0.75, 0.6)]
        } else {
            vec![] // terang: tanpa shadow, cukup border hairline (gaya kartu t3code)
        }
    }
    /// Elevasi modal/dialog (`elev_modal`).
    pub fn shadow_3(&self) -> Vec<gpui::BoxShadow> {
        if self.dark {
            vec![self.layer(0.25, 0.5, 0., 0.3), self.layer(1.75, 4.0, -1.0, 0.7)]
        } else {
            vec![]
        }
    }
    /// Border kontrol berbingkai (input, select, tombol outline): alpha dari `fg`, lebih tegas dari hairline kartu
    /// tetapi tetap bersih (v2, gaya OpenBot).
    pub fn control_border(&self) -> Hsla {
        Hsla { a: if self.dark { 0.13 } else { 0.14 }, ..self.colors.fg }
    }
    /// Panel mengambang = elevasi popover.
    pub fn shadow_panel(&self) -> Vec<gpui::BoxShadow> {
        self.shadow_2()
    }
    pub fn elev_card(&self) -> Vec<gpui::BoxShadow> {
        self.shadow_1()
    }
    pub fn elev_popover(&self) -> Vec<gpui::BoxShadow> {
        self.shadow_2()
    }
    pub fn elev_modal(&self) -> Vec<gpui::BoxShadow> {
        self.shadow_3()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skala_berhenti_di_ujung() {
        assert_eq!(step_scale(1.5, 1), 1.5);
        assert_eq!(step_scale(0.75, -1), 0.75);
        assert_eq!(step_scale(1.0, 1), 1.125);
        assert_eq!(step_scale(0.9, 1), 1.125);
    }

    #[test]
    fn nested_radius_formula() {
        assert!((rem::inner_radius_rem(rem::RADIUS_LG, rem::SPACE[1]) - rem::RADIUS_MD).abs() < 1e-6);
        assert!((rem::inner_radius_rem(rem::RADIUS_XL, rem::SPACE[2]) - rem::RADIUS_MD).abs() < 1e-6);
        assert!((rem::inner_radius_rem(0.5, 0.5) - rem::RADIUS_XS).abs() < 1e-6);
        assert!((rem::outer_radius_rem(0.5, 0.25) - rem::RADIUS_LG).abs() < 1e-6);
        assert!((rem::inner_radius_rem(rem::RADIUS_FULL, 0.5) - rem::RADIUS_FULL).abs() < 1e-6);
    }

    #[test]
    fn side_panel_chrome_dan_opsi_seragam() {
        let mut t_dark = Theme::new(ThemeMode::Dark, true, 1.0);
        assert_eq!(t_dark.side_panel_bg(), t_dark.colors.bg);
        assert!(t_dark.colors.chrome.l < t_dark.colors.bg.l);
        t_dark.distinct_chrome = true;
        assert_eq!(t_dark.side_panel_bg(), t_dark.colors.chrome);

        let mut t_light = Theme::new(ThemeMode::Light, false, 1.0);
        assert_eq!(t_light.side_panel_bg(), t_light.colors.bg);
        assert!(t_light.colors.bg.l >= 0.95, "kanvas terang Obsidian Pro #F4F5F7");
        assert!(t_light.colors.raised.l > t_light.colors.bg.l, "kartu lebih terang dari kanvas (v2)");
        assert!(t_light.colors.surface.l >= 0.95);
        assert!(t_light.colors.frame.l >= 0.9);
        assert!(t_light.colors.chrome.l < t_light.colors.bg.l);
        t_light.distinct_chrome = true;
        assert_eq!(t_light.side_panel_bg(), t_light.colors.chrome);
    }

    #[test]
    fn default_fonts_terpisah() {
        let t = Theme::new(ThemeMode::Dark, true, 1.0);
        assert_eq!(t.font_ui.as_ref(), "Inter");
        assert_eq!(t.font_code.as_ref(), "IBM Plex Mono");
        assert_eq!(t.font_terminal.as_ref(), "JetBrainsMono Nerd Font Mono");
    }
}

/// Port `prefers-reduced-motion`: di Windows = "Tampilkan animasi di Windows" dimatikan
/// (SPI_GETCLIENTAREAANIMATION). Dibaca sekali per proses.
/// Durasi transisi sekali-jalan: nyaris 0 bila gerak dikurangi.
pub fn dur_ms(ms: u64) -> std::time::Duration {
    std::time::Duration::from_millis(if reduced_motion() { 1 } else { ms })
}

pub fn reduced_motion() -> bool {
    static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *V.get_or_init(|| {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION};
            let mut on: i32 = 1;
            if SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&mut on as *mut i32).cast(), 0) != 0 {
                return on == 0;
            }
            false
        }
        #[cfg(not(windows))]
        false
    })
}
