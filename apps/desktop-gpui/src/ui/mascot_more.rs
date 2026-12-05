//! 30 maskot baru berdetail tinggi (satwa menggemaskan, satwa Nusantara, fantasi & karakter keseharian).
//! Semua wajah & ciri utama diposisikan di fy < 0.62 agar tampil utuh di atas tepi composer dan mendukung
//! penuh sistem animasi hidup universal (jalan-jalan, makan, minum, tidur, bermain, bersenandung, membaca).
use super::super::backdrop::{dot, ellipse, poly};
use super::{MCtx, Mascot};
use gpui::{hsla, point, px, Hsla, PathBuilder, Point, Window};

fn stroke_line(w: &mut Window, a: Point<gpui::Pixels>, b: Point<gpui::Pixels>, width: f32, col: Hsla) {
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(a);
    pb.line_to(b);
    if let Ok(path) = pb.build() {
        w.paint_path(path, col);
    }
}

pub(super) fn paint(kind: Mascot, m: &MCtx, w: &mut Window) -> bool {
    let (dark, secs, bw, s) = (m.dark, m.secs, m.bw, m.s);
    let sway = 0.015 * (secs * 1.15).sin();
    let c = |fx: f32, fy: f32| m.p(fx + sway * (1. - fy), fy);
    let bob = 0.016 * (secs * 1.8).sin();

    match kind {
        // 1. Kucing Boba krem hangat dengan sedotan boba di telinga/kepala & pipi merona
        Mascot::BobaCat => {
            let cream = hsla(0.09, 0.42, if dark { 0.82 } else { 0.76 }, 1.);
            let tea = hsla(0.07, 0.48, if dark { 0.56 } else { 0.48 }, 1.);
            let pearl = hsla(0.06, 0.3, 0.16, 1.);
            m.tail_wag(w, tea, 1.5);
            // Sedotan boba miring lucu di atas kepala
            stroke_line(w, c(0.58, 0.24), c(0.66, 0.06), 4.2, hsla(0.95, 0.68, 0.68, 1.));
            m.pointy_ears(w, sway, 0.15, 0.15, 0.34, tea, hsla(0.96, 0.55, 0.78, 1.));
            ellipse(w, c(0.5, 0.72), bw * 0.23, s * 0.28, cream);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.2, cream);
            // Bercak susu teh di dahi & mutiara boba di dada
            ellipse(w, c(0.39, 0.32), bw * 0.075, s * 0.055, tea);
            for (px_f, py_f) in [(0.42f32, 0.60f32), (0.50, 0.62), (0.58, 0.60)] {
                dot(w, c(px_f, py_f), s * 0.026, pearl);
            }
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.038, 0.4, None);
            m.nose_tri(w, sway, 0.5, 0.48, 0.026, 0.024, hsla(0.96, 0.6, 0.68, 1.));
            m.blush(w, sway, 0.34, 0.66, 0.48, s * 0.032);
        }

        // 2. Kelinci Mochi sakura empuk berdaun hijau kecil di atas kepala
        Mascot::MochiBunny => {
            let mochi = hsla(0.96, 0.45, if dark { 0.90 } else { 0.86 }, 1.);
            let pink_in = hsla(0.95, 0.72, 0.76, 1.);
            let leaf = hsla(0.36, 0.62, if dark { 0.48 } else { 0.40 }, 1.);
            m.long_ears(w, sway, 0.12, 0.19 + bob, bw * 0.068, s * 0.15, mochi, pink_in);
            ellipse(w, c(0.5, 0.68 + bob), bw * 0.25, s * 0.28, mochi);
            ellipse(w, c(0.5, 0.46 + bob), bw * 0.23, s * 0.20, mochi);
            // Daun sakura mungil di puncak kepala
            ellipse(w, c(0.5, 0.25 + bob), bw * 0.055, s * 0.03, leaf);
            m.eyes(w, sway, 0.41, 0.59, 0.44 + bob, s * 0.036, 0.8, None);
            m.nose_tri(w, sway, 0.5, 0.50 + bob, 0.024, 0.022, pink_in);
            m.blush(w, sway, 0.34, 0.66, 0.50 + bob, s * 0.036);
        }

        // 3. Anak Gajah abu-biru dengan telinga lebar mengepak & belalai kecil melengkung
        Mascot::BabyElephant => {
            let grey = hsla(0.59, 0.20, if dark { 0.66 } else { 0.56 }, 1.);
            let ear_in = hsla(0.96, 0.45, 0.78, 1.);
            let fl = 0.02 * (secs * 1.9).sin();
            for dir in [-1.0f32, 1.0] {
                ellipse(w, c(0.5 + dir * (0.26 + fl), 0.42), bw * 0.14, s * 0.18, grey);
                ellipse(w, c(0.5 + dir * (0.25 + fl), 0.43), bw * 0.085, s * 0.12, ear_in);
            }
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.30, grey);
            ellipse(w, c(0.5, 0.43), bw * 0.21, s * 0.20, grey);
            m.eyes(w, sway, 0.41, 0.59, 0.40, s * 0.036, 1.2, None);
            m.blush(w, sway, 0.35, 0.65, 0.46, s * 0.028);
            // Belalai mungil melengkung ceria
            let mut pb = PathBuilder::stroke(px((s * 0.078).max(4.5)));
            pb.move_to(c(0.5, 0.47));
            pb.curve_to(c(0.58 + 0.02 * (secs * 1.6).sin(), 0.55), c(0.49, 0.61));
            if let Ok(path) = pb.build() {
                w.paint_path(path, grey);
            }
        }

        // 4. Jerapah Mini bertutul cokelat, dua tanduk ossicone & senyum manis
        Mascot::BabyGiraffe => {
            let gold = hsla(0.11, 0.82, if dark { 0.66 } else { 0.58 }, 1.);
            let spot = hsla(0.06, 0.56, if dark { 0.38 } else { 0.30 }, 1.);
            let muzzle = hsla(0.11, 0.42, 0.88, 1.);
            for dir in [-1.0f32, 1.0] {
                stroke_line(w, c(0.5 + dir * 0.07, 0.28), c(0.5 + dir * 0.09, 0.13), 2.8, gold);
                dot(w, c(0.5 + dir * 0.09, 0.12), s * 0.036, spot);
                ellipse(w, c(0.5 + dir * 0.18, 0.29), bw * 0.075, s * 0.042, gold);
            }
            ellipse(w, c(0.5, 0.70), bw * 0.18, s * 0.32, gold);
            dot(w, c(0.45, 0.60), s * 0.034, spot);
            dot(w, c(0.55, 0.63), s * 0.028, spot);
            ellipse(w, c(0.5, 0.41), bw * 0.19, s * 0.19, gold);
            ellipse(w, c(0.5, 0.49), bw * 0.14, s * 0.09, muzzle);
            m.eyes(w, sway, 0.41, 0.59, 0.38, s * 0.036, 1.6, None);
            m.smile(w, sway, 0.5, 0.51, 0.07, 0.03);
        }

        // 5. Kuda Nil Mini ungu-abu gemuk dengan moncong bulat lucu
        Mascot::BabyHippo => {
            let body = hsla(0.75, 0.24, if dark { 0.58 } else { 0.48 }, 1.);
            let snout = hsla(0.76, 0.28, if dark { 0.70 } else { 0.60 }, 1.);
            let dark_n = hsla(0.75, 0.22, 0.24, 1.);
            m.round_ears(w, sway, 0.15, 0.24, s * 0.055, body, hsla(0.95, 0.45, 0.74, 1.));
            ellipse(w, c(0.5, 0.72), bw * 0.26, s * 0.28, body);
            ellipse(w, c(0.5, 0.41), bw * 0.20, s * 0.18, body);
            ellipse(w, c(0.5, 0.51), bw * 0.23, s * 0.13, snout);
            m.eyes(w, sway, 0.41, 0.59, 0.36, s * 0.034, 2.0, None);
            dot(w, c(0.43, 0.49), s * 0.024, dark_n);
            dot(w, c(0.57, 0.49), s * 0.024, dark_n);
            m.smile(w, sway, 0.5, 0.56, 0.09, 0.03);
        }

        // 6. Flamingo merah muda cerah berparuh lengkung ujung hitam
        Mascot::Flamingo => {
            let pink = hsla(0.96, 0.84, if dark { 0.68 } else { 0.60 }, 1.);
            let wing = hsla(0.95, 0.78, if dark { 0.58 } else { 0.50 }, 1.);
            let flap = 0.04 * (secs * 2.1).sin();
            m.wings(w, sway, 0.56, flap, wing);
            m.crest(w, sway, pink);
            ellipse(w, c(0.5, 0.68), bw * 0.22, s * 0.32, pink);
            ellipse(w, c(0.5, 0.40), bw * 0.18, s * 0.18, pink);
            m.eyes(w, sway, 0.42, 0.58, 0.38, s * 0.036, 2.4, Some(hsla(0.13, 0.9, 0.65, 1.)));
            poly(w, &[c(0.46, 0.44), c(0.54, 0.44), c(0.52, 0.52), c(0.48, 0.52)], hsla(0.96, 0.35, 0.94, 1.));
            poly(w, &[c(0.48, 0.51), c(0.52, 0.51), c(0.50, 0.58)], hsla(0., 0., 0.12, 1.));
        }

        // 7. Paus Narwhal pastel biru-toska dengan tanduk spiral emas berkilau
        Mascot::Narwhal => {
            let body = hsla(0.53, 0.62, if dark { 0.68 } else { 0.56 }, 1.);
            let belly = hsla(0.53, 0.35, 0.94, 1.);
            let horn = hsla(0.13, 0.90, 0.68, 1.);
            poly(w, &[c(0.46, 0.28 + bob), c(0.50, 0.04 + bob), c(0.54, 0.28 + bob)], horn);
            stroke_line(w, c(0.475, 0.22 + bob), c(0.52, 0.18 + bob), 1.3, hsla(0.1, 0.7, 0.45, 0.8));
            stroke_line(w, c(0.485, 0.15 + bob), c(0.512, 0.12 + bob), 1.3, hsla(0.1, 0.7, 0.45, 0.8));
            ellipse(w, c(0.5, 0.56 + bob), bw * 0.27, s * 0.29, body);
            ellipse(w, c(0.5, 0.64 + bob), bw * 0.20, s * 0.16, belly);
            m.eyes(w, sway, 0.38, 0.62, 0.47 + bob, s * 0.036, 2.8, None);
            m.smile(w, sway, 0.5, 0.53 + bob, 0.08, 0.035);
            m.blush(w, sway, 0.32, 0.68, 0.51 + bob, s * 0.032);
        }

        // 8. Gurita Lucu coral-ungu dengan tentakel kecil melambai
        Mascot::Octopus => {
            let coral = hsla(0.92, 0.72, if dark { 0.62 } else { 0.54 }, 1.);
            let spot = hsla(0.94, 0.75, if dark { 0.74 } else { 0.66 }, 1.);
            for i in -2..=2 {
                let fi = i as f32;
                let wig = 0.025 * (secs * 2.4 + fi * 1.1).sin();
                let mut pb = PathBuilder::stroke(px((s * 0.075).max(4.)));
                pb.move_to(c(0.5 + fi * 0.09, 0.56 + bob));
                pb.curve_to(c(0.5 + fi * 0.14 + wig, 0.70 + bob), c(0.5 + fi * 0.11, 0.62 + bob));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, coral);
                }
            }
            ellipse(w, c(0.5, 0.44 + bob), bw * 0.25, s * 0.24, coral);
            dot(w, c(0.39, 0.31 + bob), s * 0.032, spot);
            dot(w, c(0.61, 0.33 + bob), s * 0.026, spot);
            m.eyes(w, sway, 0.41, 0.59, 0.45 + bob, s * 0.04, 3.2, None);
            m.smile(w, sway, 0.5, 0.52 + bob, 0.07, 0.032);
            m.blush(w, sway, 0.34, 0.66, 0.49 + bob, s * 0.03);
        }

        // 9. Ikan Badut oranye-putih ceria dengan sirip melambai
        Mascot::Clownfish => {
            let orange = hsla(0.06, 0.94, if dark { 0.58 } else { 0.52 }, 1.);
            let white = hsla(0., 0., 0.97, 1.);
            let fl = 0.03 * (secs * 3.0).sin();
            ellipse(w, c(0.24, 0.50 + bob + fl), bw * 0.10, s * 0.065, orange);
            ellipse(w, c(0.76, 0.50 + bob + fl), bw * 0.10, s * 0.065, orange);
            ellipse(w, c(0.5, 0.52 + bob), bw * 0.25, s * 0.26, orange);
            // Garis putih khas ikan badut
            m.rect_centered(w, c(0.5, 0.56 + bob), bw * 0.42, s * 0.065, 3., white);
            m.eyes(w, sway, 0.40, 0.60, 0.43 + bob, s * 0.04, 0.3, None);
            m.smile(w, sway, 0.5, 0.50 + bob, 0.07, 0.03);
            m.blush(w, sway, 0.33, 0.67, 0.48 + bob, s * 0.028);
        }

        // 10. Lumba-lumba biru cerah tersenyum dengan percik air di atas kepala
        Mascot::Dolphin => {
            let blue = hsla(0.56, 0.68, if dark { 0.60 } else { 0.50 }, 1.);
            let belly = hsla(0.56, 0.35, 0.92, 1.);
            let drop_y = 0.16 - 0.03 * (secs * 2.6).sin().abs();
            dot(w, c(0.46, drop_y), s * 0.024, hsla(0.54, 0.85, 0.82, 0.85));
            dot(w, c(0.54, drop_y + 0.02), s * 0.020, hsla(0.54, 0.85, 0.82, 0.85));
            ellipse(w, c(0.5, 0.56 + bob), bw * 0.25, s * 0.31, blue);
            ellipse(w, c(0.5, 0.64 + bob), bw * 0.18, s * 0.19, belly);
            m.eyes(w, sway, 0.39, 0.61, 0.43 + bob, s * 0.036, 0.9, None);
            m.smile(w, sway, 0.5, 0.51 + bob, 0.095, 0.038);
            m.blush(w, sway, 0.33, 0.67, 0.48 + bob, s * 0.03);
        }

        // 11. Meerkat penjaga gurun bertelinga kecil & lingkaran mata gelap
        Mascot::Meerkat => {
            let sand = hsla(0.09, 0.45, if dark { 0.66 } else { 0.58 }, 1.);
            let dark_m = hsla(0.07, 0.35, 0.24, 1.);
            m.round_ears(w, sway, 0.18, 0.34, s * 0.055, dark_m, dark_m);
            ellipse(w, c(0.5, 0.72), bw * 0.20, s * 0.30, sand);
            ellipse(w, c(0.5, 0.43), bw * 0.19, s * 0.18, sand);
            ellipse(w, c(0.41, 0.41), bw * 0.068, s * 0.055, dark_m);
            ellipse(w, c(0.59, 0.41), bw * 0.068, s * 0.055, dark_m);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.032, 1.4, Some(hsla(0., 0., 0.96, 1.)));
            m.nose_tri(w, sway, 0.5, 0.48, 0.03, 0.026, dark_m);
        }

        // 12. Platipus toska-cokelat berparuh bebek & topi petualang kecil
        Mascot::Platypus => {
            let teal = hsla(0.49, 0.52, if dark { 0.48 } else { 0.38 }, 1.);
            let bill = hsla(0.09, 0.76, 0.54, 1.);
            let hat = hsla(0.07, 0.48, if dark { 0.36 } else { 0.28 }, 1.);
            ellipse(w, c(0.5, 0.70), bw * 0.24, s * 0.30, teal);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.19, teal);
            // Topi fedora petualang kecil di atas kepala
            ellipse(w, c(0.5, 0.27), bw * 0.22, s * 0.045, hat);
            m.rect_centered(w, c(0.5, 0.21), bw * 0.24, s * 0.11, 4., hat);
            m.rect_centered(w, c(0.5, 0.25), bw * 0.24, s * 0.03, 1., hsla(0., 0., 0.12, 1.));
            m.eyes(w, sway, 0.40, 0.60, 0.40, s * 0.036, 1.8, None);
            ellipse(w, c(0.5, 0.50), bw * 0.14, s * 0.065, bill);
        }

        // 13. Quokka Tersenyum cokelat hangat dengan pipi bulat & senyum lebar ceria
        Mascot::Quokka => {
            let fur = hsla(0.08, 0.46, if dark { 0.54 } else { 0.46 }, 1.);
            let cheek = hsla(0.09, 0.48, 0.72, 1.);
            m.round_ears(w, sway, 0.16, 0.26, s * 0.068, fur, cheek);
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.28, fur);
            ellipse(w, c(0.5, 0.45), bw * 0.23, s * 0.19, fur);
            ellipse(w, c(0.39, 0.49), bw * 0.09, s * 0.07, cheek);
            ellipse(w, c(0.61, 0.49), bw * 0.09, s * 0.07, cheek);
            m.eyes(w, sway, 0.41, 0.59, 0.40, s * 0.036, 2.2, None);
            dot(w, c(0.5, 0.46), s * 0.028, hsla(0., 0., 0.12, 1.));
            m.smile(w, sway, 0.5, 0.51, 0.11, 0.055);
            m.blush(w, sway, 0.34, 0.66, 0.49, s * 0.032);
        }

        // 14. Chinchilla abu-perak super lembut bertelinga bulat besar
        Mascot::Chinchilla => {
            let silver = hsla(0.60, 0.10, if dark { 0.76 } else { 0.66 }, 1.);
            let belly = hsla(0.60, 0.08, 0.94, 1.);
            let pink = hsla(0.96, 0.52, 0.80, 1.);
            m.round_ears(w, sway, 0.19, 0.24, s * 0.115, silver, pink);
            ellipse(w, c(0.5, 0.72), bw * 0.25, s * 0.28, silver);
            ellipse(w, c(0.5, 0.74), bw * 0.15, s * 0.20, belly);
            ellipse(w, c(0.5, 0.45), bw * 0.22, s * 0.20, silver);
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.04, 2.6, None);
            dot(w, c(0.5, 0.49), s * 0.025, pink);
            m.whiskers(w, sway, 0.50);
        }

        // 15. Musang Ferret bertopeng cokelat manis & kumis lincah
        Mascot::Ferret => {
            let cream = hsla(0.10, 0.32, if dark { 0.90 } else { 0.84 }, 1.);
            let mask = hsla(0.06, 0.48, if dark { 0.36 } else { 0.28 }, 1.);
            m.round_ears(w, sway, 0.16, 0.27, s * 0.065, cream, mask);
            ellipse(w, c(0.5, 0.72), bw * 0.21, s * 0.30, cream);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.19, cream);
            m.rect_centered(w, c(0.5, 0.41), bw * 0.34, s * 0.10, 8., mask);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.032, 3.0, Some(hsla(0., 0., 0.95, 1.)));
            m.nose_tri(w, sway, 0.5, 0.49, 0.028, 0.024, hsla(0.96, 0.55, 0.70, 1.));
            m.whiskers(w, sway, 0.50);
        }

        // 16. Alpaka Berbulu krem-putih berponi awan tebal & telinga panjang lembut
        Mascot::Alpaca => {
            let wool = hsla(0.11, 0.28, if dark { 0.94 } else { 0.88 }, 1.);
            let face = hsla(0.09, 0.25, if dark { 0.82 } else { 0.76 }, 1.);
            m.long_ears(w, sway, 0.14, 0.18, bw * 0.052, s * 0.11, wool, hsla(0.96, 0.45, 0.78, 1.));
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.30, wool);
            for (fx, fy) in [(0.36f32, 0.31f32), (0.45, 0.26), (0.55, 0.26), (0.64, 0.31)] {
                dot(w, c(fx, fy), s * 0.095, wool);
            }
            ellipse(w, c(0.5, 0.46), bw * 0.19, s * 0.17, face);
            m.eyes(w, sway, 0.42, 0.58, 0.44, s * 0.035, 3.4, None);
            m.smile(w, sway, 0.5, 0.52, 0.065, 0.03);
            m.blush(w, sway, 0.35, 0.65, 0.50, s * 0.03);
        }

        // 17. Sugar Glider bermata besar cemerlang & garis hitam di dahi
        Mascot::SugarGlider => {
            let grey = hsla(0.60, 0.12, if dark { 0.74 } else { 0.66 }, 1.);
            let stripe = hsla(0.60, 0.15, 0.20, 1.);
            let white = hsla(0., 0., 0.96, 1.);
            m.round_ears(w, sway, 0.18, 0.28, s * 0.08, grey, hsla(0.96, 0.5, 0.78, 1.));
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.28, grey);
            ellipse(w, c(0.5, 0.72), bw * 0.15, s * 0.22, white);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.19, grey);
            // Garis hitam khas sugar glider di tengah dahi
            m.rect_centered(w, c(0.5, 0.33), bw * 0.055, s * 0.16, 3., stripe);
            m.eyes(w, sway, 0.40, 0.60, 0.43, s * 0.048, 0.5, None);
            dot(w, c(0.5, 0.50), s * 0.026, hsla(0.96, 0.6, 0.72, 1.));
        }

        // 18. Tarsius Sulawesi bermata emas super besar & telinga lebar
        Mascot::Tarsier => {
            let fur = hsla(0.08, 0.34, if dark { 0.56 } else { 0.48 }, 1.);
            let ear_in = hsla(0.08, 0.36, 0.72, 1.);
            m.round_ears(w, sway, 0.22, 0.32, s * 0.105, fur, ear_in);
            ellipse(w, c(0.5, 0.72), bw * 0.21, s * 0.28, fur);
            ellipse(w, c(0.5, 0.45), bw * 0.22, s * 0.19, fur);
            m.eyes(w, sway, 0.40, 0.60, 0.43, s * 0.068, 1.0, Some(hsla(0.11, 0.85, 0.56, 1.)));
            m.smile(w, sway, 0.5, 0.53, 0.06, 0.025);
        }

        // 19. Badak Jawa ramah abu-batu dengan satu cula mungil khas Nusantara
        Mascot::RhinoJava => {
            let slate = hsla(0.60, 0.12, if dark { 0.54 } else { 0.44 }, 1.);
            let horn = hsla(0.11, 0.25, if dark { 0.84 } else { 0.76 }, 1.);
            m.round_ears(w, sway, 0.16, 0.28, s * 0.06, slate, hsla(0.6, 0.1, 0.32, 1.));
            ellipse(w, c(0.5, 0.72), bw * 0.26, s * 0.28, slate);
            ellipse(w, c(0.5, 0.46), bw * 0.23, s * 0.20, slate);
            m.eyes(w, sway, 0.39, 0.61, 0.41, s * 0.036, 1.5, None);
            // Cula tunggal lucu di tengah moncong
            poly(w, &[c(0.45, 0.47), c(0.50, 0.30), c(0.55, 0.47)], horn);
            m.smile(w, sway, 0.5, 0.55, 0.08, 0.03);
        }

        // 20. Beruang Madu hitam mengilap dengan tanda sabit emas di dada
        Mascot::SunBear => {
            let fur = if dark { hsla(0.08, 0.16, 0.24, 1.) } else { hsla(0.08, 0.18, 0.16, 1.) };
            let muzzle = hsla(0.10, 0.52, 0.74, 1.);
            let gold = hsla(0.12, 0.92, 0.62, 1.);
            m.round_ears(w, sway, 0.17, 0.27, s * 0.07, fur, muzzle);
            ellipse(w, c(0.5, 0.72), bw * 0.25, s * 0.30, fur);
            // Kalung emas melengkung khas beruang madu di dada atas
            let mut pb = PathBuilder::stroke(px(4.2));
            pb.move_to(c(0.38, 0.58));
            pb.curve_to(c(0.62, 0.58), c(0.50, 0.66));
            if let Ok(path) = pb.build() {
                w.paint_path(path, gold);
            }
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.20, fur);
            ellipse(w, c(0.5, 0.50), bw * 0.12, s * 0.08, muzzle);
            m.eyes(w, sway, 0.41, 0.59, 0.40, s * 0.035, 1.9, Some(hsla(0., 0., 0.95, 1.)));
            dot(w, c(0.5, 0.48), s * 0.03, fur);
        }

        // 21. Anoa Mini Sulawesi bertanduk runcing rapi
        Mascot::Anoa => {
            let dark_b = hsla(0.06, 0.26, if dark { 0.34 } else { 0.24 }, 1.);
            let muzzle = hsla(0.08, 0.25, 0.68, 1.);
            let horn = hsla(0.10, 0.22, 0.80, 1.);
            m.horns(w, sway, horn);
            m.round_ears(w, sway, 0.20, 0.34, s * 0.06, dark_b, muzzle);
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.28, dark_b);
            ellipse(w, c(0.5, 0.45), bw * 0.21, s * 0.19, dark_b);
            ellipse(w, c(0.5, 0.52), bw * 0.13, s * 0.075, muzzle);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.035, 2.3, Some(hsla(0., 0., 0.94, 1.)));
            dot(w, c(0.46, 0.52), s * 0.018, dark_b);
            dot(w, c(0.54, 0.52), s * 0.018, dark_b);
        }

        // 22. Roh Awan putih empuk dengan pipi merona & kilau pelangi kecil
        Mascot::CloudSpirit => {
            let cloud = if dark { hsla(0.58, 0.18, 0.96, 1.) } else { hsla(0.58, 0.22, 0.90, 1.) };
            let glow_b = 0.022 * (secs * 1.6).sin();
            for (fx, fy, r) in [(0.32f32, 0.48f32, 0.15f32), (0.68, 0.48, 0.15), (0.42, 0.34, 0.15), (0.58, 0.34, 0.15), (0.5, 0.52, 0.18)] {
                dot(w, c(fx, fy + glow_b), s * r, cloud);
            }
            m.eyes(w, sway, 0.42, 0.58, 0.45 + glow_b, s * 0.036, 2.7, None);
            m.smile(w, sway, 0.5, 0.52 + glow_b, 0.07, 0.03);
            m.blush(w, sway, 0.34, 0.66, 0.49 + glow_b, s * 0.036);
        }

        // 23. Penyihir Mini bertopi runcing biru berbintang emas & mata berpendar
        Mascot::MiniWizard => {
            let robe = hsla(0.67, 0.62, if dark { 0.36 } else { 0.28 }, 1.);
            let hat = hsla(0.68, 0.66, if dark { 0.30 } else { 0.22 }, 1.);
            let gold = hsla(0.13, 0.95, 0.68, 1.);
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.30, robe);
            ellipse(w, c(0.5, 0.48), bw * 0.18, s * 0.15, hsla(0.68, 0.35, 0.14, 1.));
            // Topi penyihir runcing
            ellipse(w, c(0.5, 0.36), bw * 0.30, s * 0.06, hat);
            poly(w, &[c(0.32, 0.36), c(0.53, 0.06), c(0.68, 0.36)], hat);
            dot(w, c(0.51, 0.22), s * 0.028, gold);
            dot(w, c(0.45, 0.29), s * 0.018, gold);
            m.eyes(w, sway, 0.43, 0.57, 0.48, s * 0.042, 3.1, Some(gold));
        }

        // 24. Naga Mini zamrud lucu bertanduk emas & sayap kecil mengepak
        Mascot::BabyDragon => {
            let green = hsla(0.38, 0.68, if dark { 0.46 } else { 0.38 }, 1.);
            let belly = hsla(0.15, 0.72, 0.74, 1.);
            let gold = hsla(0.12, 0.90, 0.62, 1.);
            let flap = 0.045 * (secs * 2.5).sin();
            m.wings(w, sway, 0.54, flap, hsla(0.38, 0.62, 0.32, 1.));
            m.horns(w, sway, gold);
            ellipse(w, c(0.5, 0.70), bw * 0.23, s * 0.28, green);
            ellipse(w, c(0.5, 0.72), bw * 0.14, s * 0.20, belly);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.19, green);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.04, 3.5, Some(gold));
            m.smile(w, sway, 0.5, 0.50, 0.08, 0.032);
            m.blush(w, sway, 0.34, 0.66, 0.48, s * 0.028);
        }

        // 25. Rubah Sakura pastel pink-putih dengan kelopak sakura di dahi
        Mascot::SakuraFox => {
            let pink = hsla(0.95, 0.68, if dark { 0.80 } else { 0.74 }, 1.);
            let white = hsla(0.96, 0.20, 0.97, 1.);
            let petal = hsla(0.95, 0.85, 0.64, 1.);
            m.tail_wag(w, pink, 1.5);
            m.pointy_ears(w, sway, 0.16, 0.12, 0.34, pink, white);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.28, pink);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.19, pink);
            poly(w, &[c(0.31, 0.46), c(0.38, 0.55), c(0.5, 0.58), c(0.62, 0.55), c(0.69, 0.46), c(0.5, 0.49)], white);
            dot(w, c(0.5, 0.32), s * 0.032, petal);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.038, 0.6, Some(petal));
            dot(w, c(0.5, 0.49), s * 0.028, hsla(0.95, 0.5, 0.42, 1.));
        }

        // 26. Anjing Astronot ceria di dalam helm antariksa berkilau
        Mascot::AstroDog => {
            let suit = hsla(0.60, 0.10, if dark { 0.92 } else { 0.86 }, 1.);
            let fur = hsla(0.09, 0.68, if dark { 0.62 } else { 0.54 }, 1.);
            let glass = hsla(0.56, 0.55, 0.86, 0.26);
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.28, suit);
            m.rect_centered(w, c(0.5, 0.60), bw * 0.22, s * 0.06, 2., hsla(0.04, 0.82, 0.55, 1.));
            m.floppy_ears(w, sway, 0.16, 0.44, bw * 0.06, s * 0.10, fur);
            ellipse(w, c(0.5, 0.43), bw * 0.17, s * 0.16, fur);
            m.eyes(w, sway, 0.43, 0.57, 0.41, s * 0.034, 1.1, None);
            dot(w, c(0.5, 0.47), s * 0.025, hsla(0., 0., 0.12, 1.));
            // Helm kaca transparan
            let hc = c(0.5, 0.42);
            let hr = s * 0.25;
            let hb = gpui::Bounds::new(point(hc.x - px(hr), hc.y - px(hr)), gpui::size(px(hr * 2.), px(hr * 2.)));
            w.paint_quad(gpui::fill(hb, glass).corner_radii(px(hr)).border_widths(px(1.6)).border_color(hsla(0.55, 0.6, 0.92, 0.68)));
        }

        // 27. Bot TV Retro CRT dengan antena kelinci & layar ekspresi pixel
        Mascot::RetroTv => {
            let casing = hsla(0.09, 0.35, if dark { 0.64 } else { 0.52 }, 1.);
            let screen = hsla(0.48, 0.36, 0.18, 1.);
            let glow_c = hsla(0.42, 0.92, 0.68, 1.);
            for dir in [-1.0f32, 1.0] {
                stroke_line(w, c(0.5 + dir * 0.05, 0.26), c(0.5 + dir * 0.18, 0.10), 2.2, casing);
                dot(w, c(0.5 + dir * 0.18, 0.10), s * 0.028, glow_c);
            }
            m.rect_centered(w, c(0.5, 0.47), bw * 0.54, s * 0.42, 8., casing);
            m.rect_centered(w, c(0.47, 0.46), bw * 0.38, s * 0.30, 5., screen);
            dot(w, c(0.71, 0.39), s * 0.028, hsla(0.02, 0.85, 0.58, 1.));
            dot(w, c(0.71, 0.48), s * 0.028, hsla(0.13, 0.88, 0.60, 1.));
            m.eyes(w, sway, 0.40, 0.54, 0.43, s * 0.036, 1.6, Some(glow_c));
            m.smile(w, sway, 0.47, 0.51, 0.065, 0.03);
        }

        // 28. Cangkir Kopi Lucu berbusa latte & uap hangat menari
        Mascot::CoffeeCup => {
            let mug = hsla(0.07, 0.42, if dark { 0.84 } else { 0.76 }, 1.);
            let foam = hsla(0.10, 0.40, 0.96, 1.);
            let coffee = hsla(0.07, 0.52, 0.32, 1.);
            // Uap kopi halus melayang
            for j in [-1, 1] {
                let st_x = 0.5 + j as f32 * 0.07 + 0.015 * (secs * 1.8 + j as f32).sin();
                let mut pb = PathBuilder::stroke(px(1.8));
                pb.move_to(c(st_x, 0.26));
                pb.curve_to(c(st_x + 0.02, 0.11), c(st_x - 0.03, 0.18));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, hsla(0., 0., 0.92, 0.55));
                }
            }
            // Pegangan cangkir di kanan
            let mut hdl = PathBuilder::stroke(px(4.2));
            hdl.move_to(c(0.69, 0.40));
            hdl.curve_to(c(0.69, 0.58), c(0.84, 0.49));
            if let Ok(path) = hdl.build() {
                w.paint_path(path, mug);
            }
            m.rect_centered(w, c(0.5, 0.50), bw * 0.40, s * 0.38, 8., mug);
            ellipse(w, c(0.5, 0.32), bw * 0.21, s * 0.075, foam);
            dot(w, c(0.5, 0.32), s * 0.032, coffee);
            m.eyes(w, sway, 0.42, 0.58, 0.47, s * 0.036, 2.1, None);
            m.smile(w, sway, 0.5, 0.54, 0.07, 0.03);
            m.blush(w, sway, 0.35, 0.65, 0.51, s * 0.03);
        }

        // 29. Onigiri Tersenyum nasi pulen segitiga & balutan nori renyah
        Mascot::Onigiri => {
            let rice = if dark { hsla(0.12, 0.12, 0.96, 1.) } else { hsla(0.12, 0.16, 0.91, 1.) };
            let nori = hsla(0.40, 0.32, 0.14, 1.);
            // Badan onigiri segitiga membulat
            poly(w, &[c(0.5, 0.18 + bob), c(0.75, 0.62 + bob), c(0.25, 0.62 + bob)], rice);
            dot(w, c(0.5, 0.27 + bob), s * 0.11, rice);
            dot(w, c(0.32, 0.55 + bob), s * 0.11, rice);
            dot(w, c(0.68, 0.55 + bob), s * 0.11, rice);
            m.rect_centered(w, c(0.5, 0.58 + bob), bw * 0.26, s * 0.15, 3., nori);
            m.eyes(w, sway, 0.42, 0.58, 0.40 + bob, s * 0.036, 2.5, None);
            m.smile(w, sway, 0.5, 0.46 + bob, 0.06, 0.028);
            m.blush(w, sway, 0.35, 0.65, 0.44 + bob, s * 0.032);
        }

        // 30. Kucing Penyihir hitam manis bertopi penyihir ungu bergesper emas
        Mascot::CatWitch => {
            let fur = if dark { hsla(0.72, 0.22, 0.22, 1.) } else { hsla(0.72, 0.22, 0.14, 1.) };
            let purple = hsla(0.78, 0.65, if dark { 0.46 } else { 0.38 }, 1.);
            let gold = hsla(0.13, 0.94, 0.64, 1.);
            m.tail_wag(w, fur, 1.6);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.28, fur);
            ellipse(w, c(0.5, 0.47), bw * 0.20, s * 0.18, fur);
            m.pointy_ears(w, sway, 0.15, 0.26, 0.39, fur, purple);
            // Topi penyihir ungu + pita & gesper emas
            ellipse(w, c(0.5, 0.31), bw * 0.28, s * 0.055, purple);
            poly(w, &[c(0.34, 0.31), c(0.54, 0.05), c(0.66, 0.31)], purple);
            m.rect_centered(w, c(0.5, 0.28), bw * 0.11, s * 0.045, 1.5, gold);
            m.eyes(w, sway, 0.42, 0.58, 0.46, s * 0.042, 2.9, Some(gold));
            m.nose_tri(w, sway, 0.5, 0.52, 0.024, 0.022, hsla(0.95, 0.6, 0.72, 1.));
            m.whiskers(w, sway, 0.53);
        }

        _ => return false,
    }
    true
}
