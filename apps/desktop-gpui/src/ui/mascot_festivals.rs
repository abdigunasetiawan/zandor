//! Maskot kategori Hari Perayaan & Festival (20 maskot baru).
//! Semua wajah & mata diposisikan pada fy < 0.55 agar selalu tampak di atas composer.
use super::super::backdrop::{dot, ellipse, poly};
use super::{MCtx, Mascot};
use gpui::{hsla, point, px, PathBuilder, Window};

pub(super) fn paint(kind: Mascot, m: &MCtx, w: &mut Window) -> bool {
    let (dark, secs, bw, s) = (m.dark, m.secs, m.bw, m.s);
    let sway = 0.016 * (secs * 1.2).sin();
    let c = |fx: f32, fy: f32| m.p(fx + sway * (1. - fy), fy);
    match kind {
        Mascot::PartyBear => {
            let fur = hsla(0.08, 0.45, if dark { 0.52 } else { 0.44 }, 1.);
            let muzzle = hsla(0.1, 0.45, 0.82, 1.);
            m.round_ears(w, sway, 0.16, 0.28, s * 0.09, fur, muzzle);
            ellipse(w, c(0.5, 0.68), bw * 0.25, s * 0.34, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.22, fur);
            m.party_hat(w, sway, hsla(0.88, 0.78, 0.58, 1.), hsla(0.13, 0.95, 0.65, 1.));
            ellipse(w, c(0.5, 0.5), bw * 0.1, s * 0.08, muzzle);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.04, 0.2, None);
            dot(w, c(0.5, 0.47), s * 0.03, hsla(0.06, 0.3, 0.14, 1.));
            m.blush(w, sway, 0.35, 0.65, 0.47, s * 0.032);
        }
        Mascot::Lamb => {
            let wool = if dark { hsla(0.12, 0.15, 0.92, 1.) } else { hsla(0.1, 0.2, 0.88, 1.) };
            let face = hsla(0.08, 0.3, if dark { 0.76 } else { 0.68 }, 1.);
            let ear_c = hsla(0.08, 0.25, if dark { 0.62 } else { 0.55 }, 1.);
            m.floppy_ears(w, sway, 0.22, 0.42, bw * 0.08, s * 0.05, ear_c);
            ellipse(w, c(0.5, 0.68), bw * 0.26, s * 0.32, wool);
            ellipse(w, c(0.5, 0.44), bw * 0.19, s * 0.19, face);
            // wol lembut di atas kepala
            for (fx, fy) in [(0.42f32, 0.26f32), (0.5, 0.23), (0.58, 0.26), (0.37, 0.31), (0.63, 0.31)] {
                dot(w, c(fx, fy), s * 0.08, wool);
            }
            m.eyes(w, sway, 0.43, 0.57, 0.42, s * 0.038, 0.6, None);
            m.smile(w, sway, 0.5, 0.49, 0.07, 0.04);
            m.blush(w, sway, 0.37, 0.63, 0.47, s * 0.03);
        }
        Mascot::Camel => {
            let tan = hsla(0.1, 0.52, if dark { 0.62 } else { 0.54 }, 1.);
            let light = hsla(0.11, 0.48, 0.8, 1.);
            m.round_ears(w, sway, 0.15, 0.26, s * 0.06, tan, light);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.32, tan);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.2, tan);
            ellipse(w, c(0.5, 0.5), bw * 0.13, s * 0.09, light);
            m.eyes(w, sway, 0.42, 0.58, 0.38, s * 0.038, 1.1, None);
            dot(w, c(0.47, 0.48), s * 0.018, hsla(0.08, 0.3, 0.2, 1.));
            dot(w, c(0.53, 0.48), s * 0.018, hsla(0.08, 0.3, 0.2, 1.));
            m.smile(w, sway, 0.5, 0.52, 0.09, 0.04);
        }
        Mascot::Dragon => {
            let red = hsla(0.0, 0.76, if dark { 0.54 } else { 0.46 }, 1.);
            let gold = hsla(0.12, 0.9, 0.62, 1.);
            m.horns(w, sway, gold);
            ellipse(w, c(0.5, 0.7), bw * 0.24, s * 0.32, red);
            ellipse(w, c(0.5, 0.72), bw * 0.13, s * 0.22, gold);
            ellipse(w, c(0.5, 0.43), bw * 0.22, s * 0.2, red);
            // kumis naga emas bergoyang
            let wag = 0.02 * (secs * 2.0).sin();
            for dir in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::stroke(px(2.));
                pb.move_to(c(0.5 + dir * 0.14, 0.48));
                pb.curve_to(c(0.5 + dir * 0.34, 0.44 + wag * dir), c(0.5 + dir * 0.24, 0.56));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, gold);
                }
            }
            m.eyes(w, sway, 0.41, 0.59, 0.4, s * 0.044, 1.5, Some(gold));
            dot(w, c(0.46, 0.48), s * 0.02, hsla(0., 0., 0.1, 1.));
            dot(w, c(0.54, 0.48), s * 0.02, hsla(0., 0., 0.1, 1.));
        }
        Mascot::Reindeer => {
            let brown = hsla(0.07, 0.45, if dark { 0.46 } else { 0.38 }, 1.);
            let tan = hsla(0.09, 0.42, 0.76, 1.);
            m.antlers(w, sway, hsla(0.08, 0.35, if dark { 0.62 } else { 0.3 }, 1.));
            m.floppy_ears(w, sway, 0.21, 0.32, bw * 0.08, s * 0.045, brown);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.3, brown);
            ellipse(w, c(0.5, 0.44), bw * 0.2, s * 0.2, brown);
            ellipse(w, c(0.5, 0.5), bw * 0.11, s * 0.08, tan);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.038, 1.9, None);
            // hidung merah berkilau
            dot(w, c(0.5, 0.48), s * 0.045, hsla(0.0, 0.88, 0.55, 1.));
        }
        Mascot::Garuda => {
            let gold = hsla(0.11, 0.75, if dark { 0.58 } else { 0.48 }, 1.);
            let dark_g = hsla(0.08, 0.6, if dark { 0.42 } else { 0.34 }, 1.);
            let flap = 0.04 * (secs * 2.2).sin();
            m.wings(w, sway, 0.56, flap, dark_g);
            m.crest(w, sway, gold);
            ellipse(w, c(0.5, 0.68), bw * 0.23, s * 0.32, dark_g);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.2, gold);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.042, 2.3, Some(hsla(0.13, 0.9, 0.75, 1.)));
            m.beak(w, sway, 0.5, 0.46, 0.06, 0.09, hsla(0.09, 0.9, 0.48, 1.));
        }
        Mascot::WhiteElephant => {
            let body = if dark { hsla(0.12, 0.14, 0.88, 1.) } else { hsla(0.12, 0.18, 0.8, 1.) };
            let ear_in = hsla(0.97, 0.45, 0.82, 1.);
            let flap = 0.02 * (secs * 1.4).sin();
            ellipse(w, c(0.24 - flap, 0.45), bw * 0.14, s * 0.19, body);
            ellipse(w, c(0.76 + flap, 0.45), bw * 0.14, s * 0.19, body);
            ellipse(w, c(0.26 - flap, 0.46), bw * 0.08, s * 0.12, ear_in);
            ellipse(w, c(0.74 + flap, 0.46), bw * 0.08, s * 0.12, ear_in);
            ellipse(w, c(0.5, 0.68), bw * 0.24, s * 0.3, body);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.2, body);
            m.eyes(w, sway, 0.42, 0.58, 0.39, s * 0.036, 2.7, None);
            // belalai kecil melengkung
            let mut pb = PathBuilder::stroke(px((s * 0.08).max(4.)));
            pb.move_to(c(0.5, 0.46));
            pb.curve_to(c(0.56, 0.54 + flap), c(0.5, 0.6));
            if let Ok(path) = pb.build() {
                w.paint_path(path, body);
            }
            m.blush(w, sway, 0.35, 0.65, 0.45, s * 0.03);
        }
        Mascot::BaliStarling => {
            let white = if dark { hsla(0.6, 0.08, 0.96, 1.) } else { hsla(0.6, 0.12, 0.9, 1.) };
            let blue_mask = hsla(0.58, 0.8, if dark { 0.58 } else { 0.48 }, 1.);
            let flap = 0.04 * (secs * 2.0).sin();
            m.wings(w, sway, 0.58, flap, hsla(0.6, 0.1, 0.78, 1.));
            m.crest(w, sway, white);
            ellipse(w, c(0.5, 0.68), bw * 0.22, s * 0.32, white);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.19, white);
            // topeng biru khas Jalak Bali di sekitar mata
            ellipse(w, c(0.42, 0.4), s * 0.07, s * 0.055, blue_mask);
            ellipse(w, c(0.58, 0.4), s * 0.07, s * 0.055, blue_mask);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.035, 3.1, None);
            m.beak(w, sway, 0.5, 0.46, 0.045, 0.07, hsla(0.12, 0.85, 0.58, 1.));
        }
        Mascot::Peacock => {
            let teal = hsla(0.52, 0.78, if dark { 0.46 } else { 0.38 }, 1.);
            let green = hsla(0.42, 0.68, if dark { 0.48 } else { 0.4 }, 1.);
            let gold = hsla(0.13, 0.9, 0.62, 1.);
            // kipas ekor merak di belakang kepala
            for i in -3..=3 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * 0.32 + 0.03 * (secs + i as f32).sin();
                let tip = point(c(0.5, 0.55).x + px(a.cos() * bw * 0.34), c(0.5, 0.55).y + px(a.sin() * s * 0.38));
                dot(w, tip, s * 0.08, green);
                dot(w, tip, s * 0.04, gold);
                dot(w, tip, s * 0.02, teal);
            }
            ellipse(w, c(0.5, 0.7), bw * 0.2, s * 0.3, teal);
            ellipse(w, c(0.5, 0.44), bw * 0.17, s * 0.18, teal);
            m.eyes(w, sway, 0.43, 0.57, 0.42, s * 0.036, 3.5, None);
            m.beak(w, sway, 0.5, 0.48, 0.045, 0.065, gold);
        }
        Mascot::Bat => {
            let dark_fur = if dark { hsla(0.75, 0.25, 0.36, 1.) } else { hsla(0.75, 0.3, 0.22, 1.) };
            let inner = hsla(0.9, 0.55, 0.65, 1.);
            let flap = 0.06 * (secs * 2.8).sin();
            poly(w, &[c(0.32, 0.52), c(0.1, 0.38 + flap), c(0.18, 0.68), c(0.32, 0.66)], dark_fur);
            poly(w, &[c(0.68, 0.52), c(0.9, 0.38 - flap), c(0.82, 0.68), c(0.68, 0.66)], dark_fur);
            m.pointy_ears(w, sway, 0.16, 0.12, 0.34, dark_fur, inner);
            ellipse(w, c(0.5, 0.66), bw * 0.2, s * 0.3, dark_fur);
            ellipse(w, c(0.5, 0.44), bw * 0.19, s * 0.19, dark_fur);
            m.eyes(w, sway, 0.42, 0.58, 0.42, s * 0.042, 0.3, Some(hsla(0.12, 0.9, 0.65, 1.)));
            // taring mungil ramah
            poly(w, &[c(0.45, 0.5), c(0.47, 0.55), c(0.49, 0.5)], hsla(0., 0., 0.96, 1.));
            poly(w, &[c(0.51, 0.5), c(0.53, 0.55), c(0.55, 0.5)], hsla(0., 0., 0.96, 1.));
        }
        Mascot::Lovebird => {
            let body = hsla(0.36, 0.65, if dark { 0.52 } else { 0.46 }, 1.);
            let head = hsla(0.97, 0.78, if dark { 0.64 } else { 0.58 }, 1.);
            let flap = 0.04 * (secs * 2.2).sin();
            m.wings(w, sway, 0.58, flap, hsla(0.34, 0.6, 0.4, 1.));
            ellipse(w, c(0.5, 0.7), bw * 0.22, s * 0.3, body);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.2, head);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.038, 0.7, None);
            m.beak(w, sway, 0.5, 0.46, 0.048, 0.065, hsla(0.11, 0.85, 0.68, 1.));
            m.blush(w, sway, 0.36, 0.64, 0.46, s * 0.032);
        }
        Mascot::Bunny => {
            let fur = if dark { hsla(0.08, 0.15, 0.9, 1.) } else { hsla(0.08, 0.2, 0.84, 1.) };
            let inner = hsla(0.96, 0.65, 0.78, 1.);
            m.long_ears(w, sway, 0.11, 0.18, bw * 0.06, s * 0.17, fur, inner);
            ellipse(w, c(0.5, 0.72), bw * 0.23, s * 0.3, fur);
            ellipse(w, c(0.5, 0.46), bw * 0.21, s * 0.19, fur);
            m.eyes(w, sway, 0.42, 0.58, 0.44, s * 0.038, 1.2, None);
            m.nose_tri(w, sway, 0.5, 0.5, 0.03, 0.03, inner);
            m.blush(w, sway, 0.36, 0.64, 0.49, s * 0.032);
        }
        Mascot::Crane => {
            let white = if dark { hsla(0.0, 0.0, 0.95, 1.) } else { hsla(0.0, 0.0, 0.88, 1.) };
            let crown = hsla(0.0, 0.82, 0.52, 1.);
            let dark_w = hsla(0.6, 0.15, 0.22, 1.);
            let flap = 0.03 * (secs * 1.6).sin();
            m.wings(w, sway, 0.6, flap, dark_w);
            ellipse(w, c(0.5, 0.72), bw * 0.21, s * 0.3, white);
            ellipse(w, c(0.5, 0.4), bw * 0.17, s * 0.18, white);
            ellipse(w, c(0.5, 0.27), bw * 0.08, s * 0.05, crown);
            m.eyes(w, sway, 0.43, 0.57, 0.39, s * 0.035, 1.6, None);
            m.beak(w, sway, 0.5, 0.45, 0.04, 0.1, hsla(0.12, 0.78, 0.58, 1.));
        }
        Mascot::MoonRabbit => {
            let fur = hsla(0.13, 0.45, if dark { 0.92 } else { 0.84 }, 1.);
            let inner = hsla(0.11, 0.75, 0.72, 1.);
            m.long_ears(w, sway, 0.11, 0.17, bw * 0.055, s * 0.17, fur, inner);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.28, fur);
            ellipse(w, c(0.5, 0.46), bw * 0.2, s * 0.19, fur);
            // tanda sabit kecil di dahi
            dot(w, c(0.5, 0.34), s * 0.032, hsla(0.12, 0.9, 0.58, 1.));
            m.eyes(w, sway, 0.42, 0.58, 0.44, s * 0.038, 2.0, Some(hsla(0.98, 0.7, 0.62, 1.)));
            m.nose_tri(w, sway, 0.5, 0.5, 0.028, 0.028, inner);
        }
        Mascot::Turkey => {
            let brown = hsla(0.06, 0.48, if dark { 0.44 } else { 0.36 }, 1.);
            let red = hsla(0.0, 0.8, 0.52, 1.);
            // kipas ekor warna musim gugur
            for i in -3..=3 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * 0.32;
                let tip = point(c(0.5, 0.58).x + px(a.cos() * bw * 0.33), c(0.5, 0.58).y + px(a.sin() * s * 0.36));
                dot(w, tip, s * 0.09, hsla([0.02, 0.07, 0.11, 0.05][(i + 3) as usize % 4], 0.75, 0.52, 1.));
            }
            ellipse(w, c(0.5, 0.7), bw * 0.23, s * 0.3, brown);
            ellipse(w, c(0.5, 0.42), bw * 0.18, s * 0.18, brown);
            m.eyes(w, sway, 0.43, 0.57, 0.4, s * 0.036, 2.4, None);
            m.beak(w, sway, 0.5, 0.46, 0.045, 0.065, hsla(0.11, 0.9, 0.56, 1.));
            ellipse(w, c(0.54, 0.52), bw * 0.035, s * 0.055, red);
        }
        Mascot::SproutSpirit => {
            let body = hsla(0.32, 0.58, if dark { 0.56 } else { 0.46 }, 1.);
            let leaf = hsla(0.35, 0.68, if dark { 0.64 } else { 0.5 }, 1.);
            let bob = 0.015 * (secs * 1.6).sin();
            // tunas daun bergoyang di kepala
            let mut pb = PathBuilder::stroke(px(2.5));
            pb.move_to(c(0.5, 0.32 + bob));
            pb.line_to(c(0.5, 0.18 + bob));
            if let Ok(path) = pb.build() {
                w.paint_path(path, leaf);
            }
            ellipse(w, c(0.42, 0.18 + bob), bw * 0.09, s * 0.05, leaf);
            ellipse(w, c(0.58, 0.18 + bob), bw * 0.09, s * 0.05, leaf);
            ellipse(w, c(0.5, 0.62 + bob), bw * 0.25, s * 0.34, body);
            m.eyes(w, sway, 0.42, 0.58, 0.44 + bob, s * 0.04, 2.8, None);
            m.smile(w, sway, 0.5, 0.51 + bob, 0.08, 0.04);
            m.blush(w, sway, 0.35, 0.65, 0.49 + bob, s * 0.032);
        }
        Mascot::Puppy => {
            let fur = hsla(0.09, 0.58, if dark { 0.64 } else { 0.56 }, 1.);
            let ear = hsla(0.06, 0.52, if dark { 0.4 } else { 0.34 }, 1.);
            m.floppy_ears(w, sway, 0.22, 0.44, bw * 0.08, s * 0.14, ear);
            ellipse(w, c(0.5, 0.72), bw * 0.23, s * 0.3, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.2, fur);
            m.eyes(w, sway, 0.42, 0.58, 0.41, s * 0.04, 3.2, None);
            dot(w, c(0.5, 0.48), s * 0.036, hsla(0., 0., 0.12, 1.));
            // lidah kecil senang
            ellipse(w, c(0.5, 0.55), bw * 0.04, s * 0.04, hsla(0.97, 0.78, 0.68, 1.));
            m.blush(w, sway, 0.35, 0.65, 0.47, s * 0.03);
        }
        Mascot::Monkey => {
            let fur = hsla(0.07, 0.5, if dark { 0.46 } else { 0.38 }, 1.);
            let face = hsla(0.09, 0.5, 0.78, 1.);
            m.round_ears(w, sway, 0.22, 0.42, s * 0.09, fur, face);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.3, fur);
            ellipse(w, c(0.5, 0.43), bw * 0.2, s * 0.2, fur);
            ellipse(w, c(0.45, 0.42), bw * 0.09, s * 0.09, face);
            ellipse(w, c(0.55, 0.42), bw * 0.09, s * 0.09, face);
            ellipse(w, c(0.5, 0.5), bw * 0.14, s * 0.09, face);
            m.eyes(w, sway, 0.43, 0.57, 0.41, s * 0.038, 3.6, None);
            m.smile(w, sway, 0.5, 0.51, 0.1, 0.045);
        }
        Mascot::Koi => {
            let white = if dark { hsla(0.0, 0.0, 0.94, 1.) } else { hsla(0.0, 0.0, 0.88, 1.) };
            let orange = hsla(0.05, 0.88, 0.56, 1.);
            let bob = 0.02 * (secs * 1.6).sin();
            // sirip samping bergoyang
            let fl = 0.03 * (secs * 2.5).sin();
            ellipse(w, c(0.24, 0.56 + bob + fl), bw * 0.1, s * 0.06, orange);
            ellipse(w, c(0.76, 0.56 + bob - fl), bw * 0.1, s * 0.06, orange);
            ellipse(w, c(0.5, 0.56 + bob), bw * 0.24, s * 0.34, white);
            // corak oranye khas koi di dahi & pipi
            dot(w, c(0.5, 0.33 + bob), s * 0.09, orange);
            dot(w, c(0.62, 0.56 + bob), s * 0.08, orange);
            m.eyes(w, sway, 0.39, 0.61, 0.42 + bob, s * 0.04, 0.5, None);
            ellipse(w, c(0.5, 0.51 + bob), bw * 0.04, s * 0.028, hsla(0.04, 0.6, 0.45, 1.));
        }
        Mascot::ScholarOwl => {
            let body = hsla(0.08, 0.38, if dark { 0.44 } else { 0.36 }, 1.);
            let face = hsla(0.09, 0.35, 0.72, 1.);
            ellipse(w, c(0.5, 0.68), bw * 0.24, s * 0.34, body);
            ellipse(w, c(0.5, 0.46), bw * 0.21, s * 0.2, body);
            // topi wisuda
            m.grad_cap(w, sway, hsla(0.64, 0.45, if dark { 0.3 } else { 0.22 }, 1.), hsla(0.12, 0.9, 0.62, 1.));
            let er = s * 0.1;
            let open = m.eye_open(1.8);
            for fx in [0.41f32, 0.59] {
                ellipse(w, c(fx, 0.44), er * 1.2, er * 1.2, face);
                if open > 0.35 {
                    ellipse(w, c(fx, 0.44), er * 0.85, er * 0.85 * open, hsla(0.14, 0.9, 0.62, 1.));
                    dot(w, c(fx + m.look_dx(), 0.44 + m.look_dy()), er * 0.42, hsla(0., 0., 0.08, 1.));
                } else {
                    m.closed_eye(w, c(fx, 0.44), er * 0.75, hsla(0., 0., 0.12, 1.));
                }
            }
            m.beak(w, sway, 0.5, 0.5, 0.04, 0.065, hsla(0.1, 0.85, 0.52, 1.));
        }
        _ => return false,
    }
    true
}
