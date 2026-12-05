//! Maskot kategori Alam & Lanskap (25 maskot baru).
use super::super::backdrop::{dot, ellipse, poly};
use super::{MCtx, Mascot};
use gpui::{hsla, point, px, PathBuilder, Window};

pub(super) fn paint(kind: Mascot, m: &MCtx, w: &mut Window) -> bool {
    let (dark, secs, bw, s) = (m.dark, m.secs, m.bw, m.s);
    let sway = 0.015 * (secs * 1.1).sin();
    let c = |fx: f32, fy: f32| m.p(fx + sway * (1. - fy), fy);
    match kind {
        Mascot::Fox => {
            let orange = hsla(0.06, 0.78, if dark { 0.56 } else { 0.48 }, 1.);
            let white = hsla(0.1, 0.18, 0.94, 1.);
            let tip = hsla(0.06, 0.35, 0.16, 1.);
            m.tail_wag(w, orange, 1.5);
            m.pointy_ears(w, sway, 0.16, 0.12, 0.34, orange, tip);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.3, orange);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.19, orange);
            // pipi putih khas rubah (urutan keliling tanpa potongan diri)
            poly(w, &[c(0.31, 0.46), c(0.38, 0.55), c(0.5, 0.59), c(0.62, 0.55), c(0.69, 0.46), c(0.5, 0.49)], white);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.038, 0.4, None);
            dot(w, c(0.5, 0.5), s * 0.032, tip);
        }
        Mascot::Orangutan => {
            let rust = hsla(0.04, 0.68, if dark { 0.46 } else { 0.4 }, 1.);
            let face = hsla(0.06, 0.35, if dark { 0.34 } else { 0.28 }, 1.);
            ellipse(w, c(0.5, 0.7), bw * 0.26, s * 0.32, rust);
            // surai pipi lebar khas orangutan
            ellipse(w, c(0.5, 0.44), bw * 0.26, s * 0.22, rust);
            ellipse(w, c(0.5, 0.45), bw * 0.18, s * 0.16, face);
            m.eyes(w, sway, 0.43, 0.57, 0.41, s * 0.038, 0.9, Some(hsla(0.08, 0.6, 0.45, 1.)));
            m.smile(w, sway, 0.5, 0.51, 0.09, 0.04);
        }
        Mascot::Panda => {
            let white = if dark { hsla(0., 0., 0.94, 1.) } else { hsla(0., 0., 0.92, 1.) };
            let black = hsla(0., 0., 0.14, 1.);
            m.round_ears(w, sway, 0.17, 0.24, s * 0.085, black, black);
            ellipse(w, c(0.5, 0.72), bw * 0.25, s * 0.3, black);
            ellipse(w, c(0.5, 0.74), bw * 0.17, s * 0.22, white);
            ellipse(w, c(0.5, 0.44), bw * 0.23, s * 0.21, white);
            ellipse(w, c(0.4, 0.42), bw * 0.075, s * 0.065, black);
            ellipse(w, c(0.6, 0.42), bw * 0.075, s * 0.065, black);
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.032, 1.3, Some(hsla(0., 0., 0.95, 1.)));
            dot(w, c(0.5, 0.49), s * 0.032, black);
            m.blush(w, sway, 0.34, 0.66, 0.49, s * 0.028);
        }
        Mascot::Squirrel => {
            let fur = hsla(0.06, 0.58, if dark { 0.5 } else { 0.42 }, 1.);
            let belly = hsla(0.1, 0.45, 0.82, 1.);
            // ekor lebat melengkung di kanan + telinga sejajar kepala (fx = 0.46)
            let wag = 0.03 * (secs * 1.8).sin();
            ellipse(w, c(0.8 + wag, 0.5), bw * 0.13, s * 0.28, fur);
            for dir in [-1.0f32, 1.0] {
                dot(w, c(0.46 + dir * 0.14, 0.26), s * 0.075, fur);
                dot(w, c(0.46 + dir * 0.14, 0.26), s * 0.042, belly);
            }
            ellipse(w, c(0.46, 0.7), bw * 0.21, s * 0.3, fur);
            ellipse(w, c(0.46, 0.74), bw * 0.12, s * 0.2, belly);
            ellipse(w, c(0.46, 0.44), bw * 0.19, s * 0.19, fur);
            m.eyes(w, sway, 0.39, 0.53, 0.41, s * 0.038, 1.7, None);
            dot(w, c(0.46, 0.48), s * 0.028, hsla(0., 0., 0.12, 1.));
            m.blush(w, sway, 0.33, 0.59, 0.47, s * 0.03);
        }
        Mascot::Mole => {
            let fur = if dark { hsla(0.07, 0.22, 0.38, 1.) } else { hsla(0.07, 0.25, 0.26, 1.) };
            let nose = hsla(0.96, 0.68, 0.74, 1.);
            ellipse(w, c(0.5, 0.66), bw * 0.26, s * 0.36, fur);
            ellipse(w, c(0.5, 0.43), bw * 0.22, s * 0.2, fur);
            // kacamata kecil menggemaskan di dahi/mata
            let gl = hsla(0.12, 0.75, 0.68, 0.9);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.034, 2.1, Some(gl));
            ellipse(w, c(0.5, 0.49), bw * 0.075, s * 0.055, nose);
            m.whiskers(w, sway, 0.49);
        }
        Mascot::Axolotl => {
            let pink = hsla(0.95, 0.72, if dark { 0.78 } else { 0.74 }, 1.);
            let gill = hsla(0.96, 0.82, if dark { 0.58 } else { 0.54 }, 1.);
            let wag = 0.02 * (secs * 2.0).sin();
            // 3 insang berbulu di kiri & kanan kepala
            for dir in [-1.0f32, 1.0] {
                for j in -1..=1 {
                    let mut pb = PathBuilder::stroke(px(4.));
                    pb.move_to(c(0.5 + dir * 0.18, 0.44 + j as f32 * 0.06));
                    pb.line_to(c(0.5 + dir * 0.33, 0.36 + j as f32 * 0.09 + wag * dir));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, gill);
                    }
                }
            }
            ellipse(w, c(0.5, 0.7), bw * 0.22, s * 0.3, pink);
            ellipse(w, c(0.5, 0.45), bw * 0.22, s * 0.19, pink);
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.038, 2.5, None);
            m.smile(w, sway, 0.5, 0.49, 0.12, 0.045);
        }
        Mascot::Salamander => {
            let body = hsla(0.05, 0.85, if dark { 0.56 } else { 0.48 }, 1.);
            let spot = hsla(0.13, 0.92, 0.65, 1.);
            ellipse(w, c(0.5, 0.68), bw * 0.23, s * 0.32, body);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.19, body);
            dot(w, c(0.5, 0.31), s * 0.045, spot);
            dot(w, c(0.38, 0.62), s * 0.045, spot);
            dot(w, c(0.62, 0.64), s * 0.04, spot);
            m.eyes(w, sway, 0.4, 0.6, 0.41, s * 0.042, 2.9, Some(spot));
            m.smile(w, sway, 0.5, 0.49, 0.1, 0.04);
        }
        Mascot::Jellyfish => {
            let bell = hsla(0.84, 0.75, if dark { 0.7 } else { 0.58 }, 0.95);
            let glow_in = hsla(0.52, 0.8, 0.78, 0.7);
            let bob = 0.025 * (secs * 1.5).sin();
            // tentakel bergoyang di bawah
            for j in -2..=2 {
                let mut pb = PathBuilder::stroke(px(2.5));
                pb.move_to(c(0.5 + j as f32 * 0.08, 0.55 + bob));
                pb.curve_to(c(0.5 + j as f32 * 0.09 + 0.04 * (secs * 2. + j as f32).sin(), 0.95), c(0.5 + j as f32 * 0.07, 0.75));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, bell);
                }
            }
            ellipse(w, c(0.5, 0.42 + bob), bw * 0.26, s * 0.22, bell);
            ellipse(w, c(0.5, 0.38 + bob), bw * 0.16, s * 0.12, glow_in);
            m.eyes(w, sway, 0.42, 0.58, 0.43 + bob, s * 0.036, 3.3, None);
            m.smile(w, sway, 0.5, 0.49 + bob, 0.08, 0.035);
        }
        Mascot::Whale => {
            let blue = hsla(0.58, 0.65, if dark { 0.48 } else { 0.4 }, 1.);
            let belly = hsla(0.56, 0.35, 0.86, 1.);
            let bob = 0.018 * (secs * 1.2).sin();
            // semburan air kecil di atas kepala
            let spout = hsla(0.54, 0.7, 0.82, 0.85);
            for dir in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::stroke(px(2.));
                pb.move_to(c(0.5, 0.25 + bob));
                pb.curve_to(c(0.5 + dir * 0.1, 0.14 + bob), c(0.5 + dir * 0.04, 0.12 + bob));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, spout);
                }
            }
            ellipse(w, c(0.5, 0.56 + bob), bw * 0.29, s * 0.32, blue);
            ellipse(w, c(0.5, 0.68 + bob), bw * 0.21, s * 0.16, belly);
            m.eyes(w, sway, 0.37, 0.63, 0.46 + bob, s * 0.038, 3.7, None);
            m.smile(w, sway, 0.5, 0.53 + bob, 0.13, 0.04);
        }
        Mascot::Otter => {
            let brown = hsla(0.07, 0.42, if dark { 0.48 } else { 0.38 }, 1.);
            let face = hsla(0.09, 0.38, 0.78, 1.);
            m.round_ears(w, sway, 0.18, 0.3, s * 0.065, brown, face);
            ellipse(w, c(0.5, 0.7), bw * 0.24, s * 0.32, brown);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.2, brown);
            ellipse(w, c(0.5, 0.48), bw * 0.15, s * 0.12, face);
            m.eyes(w, sway, 0.41, 0.59, 0.4, s * 0.036, 0.2, None);
            dot(w, c(0.5, 0.47), s * 0.036, hsla(0.06, 0.3, 0.14, 1.));
            m.whiskers(w, sway, 0.5);
            m.blush(w, sway, 0.35, 0.65, 0.47, s * 0.028);
        }
        Mascot::PolarBear => {
            let fur = if dark { hsla(0.56, 0.12, 0.94, 1.) } else { hsla(0.56, 0.18, 0.88, 1.) };
            let ear_in = hsla(0.56, 0.25, 0.74, 1.);
            m.round_ears(w, sway, 0.16, 0.26, s * 0.08, fur, ear_in);
            ellipse(w, c(0.5, 0.72), bw * 0.26, s * 0.32, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.21, fur);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.036, 0.8, None);
            dot(w, c(0.5, 0.48), s * 0.038, hsla(0.6, 0.15, 0.14, 1.));
            m.blush(w, sway, 0.35, 0.65, 0.48, s * 0.03);
        }
        Mascot::Seal => {
            let grey = hsla(0.58, 0.14, if dark { 0.74 } else { 0.62 }, 1.);
            let muzzle = hsla(0.58, 0.1, 0.9, 1.);
            ellipse(w, c(0.5, 0.68), bw * 0.26, s * 0.34, grey);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.2, grey);
            ellipse(w, c(0.46, 0.5), bw * 0.07, s * 0.055, muzzle);
            ellipse(w, c(0.54, 0.5), bw * 0.07, s * 0.055, muzzle);
            m.eyes(w, sway, 0.41, 0.59, 0.4, s * 0.042, 1.4, None);
            dot(w, c(0.5, 0.47), s * 0.032, hsla(0., 0., 0.12, 1.));
            m.whiskers(w, sway, 0.5);
        }
        Mascot::Fennec => {
            let sand = hsla(0.1, 0.5, if dark { 0.78 } else { 0.72 }, 1.);
            let inner = hsla(0.03, 0.55, 0.76, 1.);
            // telinga raksasa khas rubah fennec
            poly(w, &[c(0.35, 0.4), c(0.12, 0.12), c(0.44, 0.3)], sand);
            poly(w, &[c(0.65, 0.4), c(0.88, 0.12), c(0.56, 0.3)], sand);
            poly(w, &[c(0.34, 0.37), c(0.19, 0.19), c(0.41, 0.31)], inner);
            poly(w, &[c(0.66, 0.37), c(0.81, 0.19), c(0.59, 0.31)], inner);
            ellipse(w, c(0.5, 0.72), bw * 0.2, s * 0.28, sand);
            ellipse(w, c(0.5, 0.45), bw * 0.19, s * 0.18, sand);
            m.eyes(w, sway, 0.42, 0.58, 0.43, s * 0.04, 1.9, None);
            dot(w, c(0.5, 0.5), s * 0.028, hsla(0.06, 0.3, 0.16, 1.));
        }
        Mascot::Gecko => {
            let green = hsla(0.32, 0.65, if dark { 0.54 } else { 0.44 }, 1.);
            let belly = hsla(0.16, 0.6, 0.78, 1.);
            ellipse(w, c(0.5, 0.7), bw * 0.22, s * 0.3, green);
            ellipse(w, c(0.5, 0.74), bw * 0.13, s * 0.18, belly);
            ellipse(w, c(0.5, 0.44), bw * 0.23, s * 0.19, green);
            m.eyes(w, sway, 0.38, 0.62, 0.39, s * 0.052, 2.3, Some(hsla(0.12, 0.9, 0.58, 1.)));
            m.smile(w, sway, 0.5, 0.51, 0.13, 0.045);
        }
        Mascot::Lion => {
            let mane_c = hsla(0.06, 0.65, if dark { 0.4 } else { 0.34 }, 1.);
            let gold = hsla(0.1, 0.72, if dark { 0.62 } else { 0.56 }, 1.);
            m.mane(w, sway, 0.44, s * 0.22, mane_c);
            ellipse(w, c(0.5, 0.74), bw * 0.22, s * 0.26, gold);
            ellipse(w, c(0.5, 0.44), bw * 0.19, s * 0.18, gold);
            m.eyes(w, sway, 0.42, 0.58, 0.41, s * 0.038, 2.8, None);
            m.nose_tri(w, sway, 0.5, 0.48, 0.04, 0.035, hsla(0.05, 0.4, 0.2, 1.));
            m.whiskers(w, sway, 0.5);
        }
        Mascot::Deer => {
            let fawn = hsla(0.08, 0.5, if dark { 0.56 } else { 0.48 }, 1.);
            let light = hsla(0.1, 0.45, 0.86, 1.);
            m.antlers(w, sway, hsla(0.08, 0.35, if dark { 0.66 } else { 0.34 }, 1.));
            m.floppy_ears(w, sway, 0.2, 0.34, bw * 0.075, s * 0.045, fawn);
            ellipse(w, c(0.5, 0.72), bw * 0.21, s * 0.3, fawn);
            ellipse(w, c(0.5, 0.44), bw * 0.19, s * 0.19, fawn);
            ellipse(w, c(0.5, 0.51), bw * 0.1, s * 0.075, light);
            m.eyes(w, sway, 0.42, 0.58, 0.41, s * 0.038, 3.2, None);
            dot(w, c(0.5, 0.48), s * 0.03, hsla(0., 0., 0.12, 1.));
        }
        Mascot::Bee => {
            let yellow = hsla(0.13, 0.92, if dark { 0.6 } else { 0.55 }, 1.);
            let black = hsla(0., 0., 0.14, 1.);
            let wing = hsla(0.56, 0.4, 0.94, 0.8);
            let bob = 0.025 * (secs * 2.2).sin();
            let fl = 0.04 * (secs * 6.0).sin();
            ellipse(w, c(0.28, 0.36 + bob + fl), bw * 0.12, s * 0.08, wing);
            ellipse(w, c(0.72, 0.36 + bob - fl), bw * 0.12, s * 0.08, wing);
            ellipse(w, c(0.5, 0.52 + bob), bw * 0.23, s * 0.28, yellow);
            // belang hitam
            ellipse(w, c(0.5, 0.62 + bob), bw * 0.22, s * 0.05, black);
            ellipse(w, c(0.5, 0.73 + bob), bw * 0.18, s * 0.045, black);
            // antena
            for dir in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::stroke(px(1.8));
                pb.move_to(c(0.5 + dir * 0.07, 0.27 + bob));
                pb.line_to(c(0.5 + dir * 0.13, 0.16 + bob));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, black);
                }
                dot(w, c(0.5 + dir * 0.13, 0.16 + bob), s * 0.028, black);
            }
            m.eyes(w, sway, 0.42, 0.58, 0.42 + bob, s * 0.036, 0.5, None);
            m.smile(w, sway, 0.5, 0.49 + bob, 0.08, 0.035);
            m.blush(w, sway, 0.36, 0.64, 0.47 + bob, s * 0.03);
        }
        Mascot::Ladybug => {
            let red = hsla(0.0, 0.85, if dark { 0.54 } else { 0.48 }, 1.);
            let black = hsla(0., 0., 0.14, 1.);
            ellipse(w, c(0.5, 0.66), bw * 0.25, s * 0.3, red);
            dot(w, c(0.38, 0.62), s * 0.045, black);
            dot(w, c(0.62, 0.62), s * 0.045, black);
            dot(w, c(0.5, 0.74), s * 0.045, black);
            ellipse(w, c(0.5, 0.4), bw * 0.18, s * 0.17, black);
            for dir in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::stroke(px(1.8));
                pb.move_to(c(0.5 + dir * 0.07, 0.26));
                pb.line_to(c(0.5 + dir * 0.14, 0.16));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, black);
                }
            }
            m.eyes(w, sway, 0.43, 0.57, 0.4, s * 0.038, 1.1, Some(hsla(0., 0., 0.96, 1.)));
            m.blush(w, sway, 0.36, 0.64, 0.46, s * 0.026);
        }
        Mascot::Kingfisher => {
            let blue = hsla(0.55, 0.85, if dark { 0.5 } else { 0.42 }, 1.);
            let orange = hsla(0.07, 0.85, 0.56, 1.);
            let flap = 0.04 * (secs * 2.2).sin();
            m.wings(w, sway, 0.6, flap, blue);
            ellipse(w, c(0.5, 0.7), bw * 0.22, s * 0.3, orange);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.19, blue);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.036, 1.6, None);
            m.beak(w, sway, 0.5, 0.46, 0.042, 0.1, hsla(0.06, 0.4, 0.2, 1.));
        }
        Mascot::Swan => {
            let white = if dark { hsla(0.55, 0.1, 0.96, 1.) } else { hsla(0.55, 0.12, 0.9, 1.) };
            let orange = hsla(0.07, 0.88, 0.55, 1.);
            let bob = 0.018 * (secs * 1.1).sin();
            ellipse(w, c(0.5, 0.72 + bob), bw * 0.26, s * 0.28, white);
            ellipse(w, c(0.5, 0.4 + bob), bw * 0.17, s * 0.18, white);
            m.eyes(w, sway, 0.43, 0.57, 0.38 + bob, s * 0.035, 2.1, None);
            m.beak(w, sway, 0.5, 0.45 + bob, 0.05, 0.07, orange);
            m.blush(w, sway, 0.37, 0.63, 0.44 + bob, s * 0.028);
        }
        Mascot::Komodo => {
            let scale = hsla(0.24, 0.25, if dark { 0.44 } else { 0.34 }, 1.);
            let ridge = hsla(0.14, 0.35, if dark { 0.6 } else { 0.48 }, 1.);
            // sisik punggung di atas kepala
            for fx in [0.44f32, 0.5, 0.56] {
                poly(w, &[c(fx - 0.03, 0.28), c(fx, 0.18), c(fx + 0.03, 0.28)], ridge);
            }
            ellipse(w, c(0.5, 0.7), bw * 0.24, s * 0.32, scale);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.19, scale);
            m.eyes(w, sway, 0.4, 0.6, 0.41, s * 0.04, 2.6, Some(hsla(0.12, 0.85, 0.56, 1.)));
            m.smile(w, sway, 0.5, 0.5, 0.11, 0.035);
        }
        Mascot::Eagle => {
            let brown = hsla(0.07, 0.45, if dark { 0.36 } else { 0.28 }, 1.);
            let white = hsla(0., 0., 0.95, 1.);
            let flap = 0.04 * (secs * 1.9).sin();
            m.wings(w, sway, 0.58, flap, brown);
            ellipse(w, c(0.5, 0.7), bw * 0.24, s * 0.32, brown);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.19, white);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.038, 3.0, Some(hsla(0.13, 0.9, 0.6, 1.)));
            m.beak(w, sway, 0.5, 0.46, 0.055, 0.085, hsla(0.12, 0.9, 0.54, 1.));
        }
        Mascot::Proboscis => {
            let fur = hsla(0.07, 0.6, if dark { 0.54 } else { 0.46 }, 1.);
            let face = hsla(0.05, 0.5, 0.76, 1.);
            m.round_ears(w, sway, 0.2, 0.42, s * 0.07, fur, face);
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.3, fur);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.2, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.15, s * 0.15, face);
            m.eyes(w, sway, 0.43, 0.57, 0.39, s * 0.034, 3.4, None);
            // hidung bulat panjang khas bekantan
            ellipse(w, c(0.5, 0.5), bw * 0.065, s * 0.085, hsla(0.04, 0.58, 0.68, 1.));
        }
        Mascot::Buffalo => {
            let grey = if dark { hsla(0.6, 0.1, 0.42, 1.) } else { hsla(0.6, 0.12, 0.3, 1.) };
            let snout = hsla(0.08, 0.2, 0.64, 1.);
            // tanduk melengkung lebar khas kerbau
            for dir in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::stroke(px(4.));
                pb.move_to(c(0.5 + dir * 0.16, 0.32));
                pb.curve_to(c(0.5 + dir * 0.34, 0.18), c(0.5 + dir * 0.32, 0.34));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, hsla(0.1, 0.15, if dark { 0.78 } else { 0.22 }, 1.));
                }
            }
            ellipse(w, c(0.5, 0.72), bw * 0.25, s * 0.3, grey);
            ellipse(w, c(0.5, 0.45), bw * 0.21, s * 0.2, grey);
            ellipse(w, c(0.5, 0.52), bw * 0.15, s * 0.09, snout);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.036, 0.3, None);
            dot(w, c(0.46, 0.51), s * 0.02, hsla(0., 0., 0.14, 1.));
            dot(w, c(0.54, 0.51), s * 0.02, hsla(0., 0., 0.14, 1.));
        }
        Mascot::Parrot => {
            let red = hsla(0.0, 0.82, if dark { 0.54 } else { 0.48 }, 1.);
            let blue = hsla(0.57, 0.8, 0.52, 1.);
            let yellow = hsla(0.13, 0.92, 0.6, 1.);
            let flap = 0.04 * (secs * 2.4).sin();
            m.wings(w, sway, 0.58, flap, blue);
            m.crest(w, sway, yellow);
            ellipse(w, c(0.5, 0.7), bw * 0.22, s * 0.3, red);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.19, red);
            // pipi putih
            ellipse(w, c(0.41, 0.41), bw * 0.07, s * 0.06, hsla(0., 0., 0.96, 1.));
            ellipse(w, c(0.59, 0.41), bw * 0.07, s * 0.06, hsla(0., 0., 0.96, 1.));
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.034, 0.9, None);
            m.beak(w, sway, 0.5, 0.47, 0.055, 0.085, hsla(0.12, 0.75, 0.42, 1.));
        }
        _ => return false,
    }
    true
}
