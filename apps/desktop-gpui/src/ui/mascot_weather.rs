//! Maskot kategori Situasi, Waktu & Cuaca (20 maskot baru).
use super::super::backdrop::{dot, ellipse, poly};
use super::{MCtx, Mascot};
use gpui::{hsla, point, px, PathBuilder, Window};

pub(super) fn paint(kind: Mascot, m: &MCtx, w: &mut Window) -> bool {
    let (dark, secs, bw, s) = (m.dark, m.secs, m.bw, m.s);
    let sway = 0.015 * (secs * 1.15).sin();
    let c = |fx: f32, fy: f32| m.p(fx + sway * (1. - fy), fy);
    match kind {
        Mascot::Robin => {
            let brown = hsla(0.07, 0.35, if dark { 0.44 } else { 0.36 }, 1.);
            let breast = hsla(0.04, 0.82, 0.56, 1.);
            m.wings(w, sway, 0.6, 0.04 * (secs * 2.1).sin(), brown);
            ellipse(w, c(0.5, 0.68), bw * 0.23, s * 0.32, brown);
            ellipse(w, c(0.5, 0.64), bw * 0.16, s * 0.2, breast);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.18, brown);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.036, 0.3, None);
            m.beak(w, sway, 0.5, 0.46, 0.045, 0.065, hsla(0.11, 0.85, 0.56, 1.));
        }
        Mascot::Chick => {
            let yellow = hsla(0.13, 0.92, if dark { 0.66 } else { 0.58 }, 1.);
            let bob = 0.018 * (secs * 2.2).sin();
            poly(w, &[c(0.44, 0.27 + bob), c(0.48, 0.12 + bob), c(0.53, 0.26 + bob)], yellow);
            poly(w, &[c(0.49, 0.26 + bob), c(0.55, 0.14 + bob), c(0.58, 0.28 + bob)], yellow);
            ellipse(w, c(0.5, 0.62 + bob), bw * 0.24, s * 0.32, yellow);
            ellipse(w, c(0.5, 0.42 + bob), bw * 0.2, s * 0.2, yellow);
            m.eyes(w, sway, 0.42, 0.58, 0.4 + bob, s * 0.038, 0.7, None);
            m.beak(w, sway, 0.5, 0.46 + bob, 0.048, 0.06, hsla(0.07, 0.9, 0.54, 1.));
            m.blush(w, sway, 0.35, 0.65, 0.46 + bob, s * 0.032);
        }
        Mascot::Duck => {
            let white = if dark { hsla(0.13, 0.25, 0.94, 1.) } else { hsla(0.13, 0.3, 0.88, 1.) };
            let bill = hsla(0.08, 0.9, 0.55, 1.);
            ellipse(w, c(0.5, 0.7), bw * 0.24, s * 0.3, white);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.19, white);
            m.eyes(w, sway, 0.41, 0.59, 0.39, s * 0.038, 1.1, None);
            ellipse(w, c(0.5, 0.48), bw * 0.11, s * 0.055, bill);
            m.blush(w, sway, 0.34, 0.66, 0.46, s * 0.03);
        }
        Mascot::Capybara => {
            let brown = hsla(0.08, 0.42, if dark { 0.5 } else { 0.44 }, 1.);
            let dark_b = hsla(0.07, 0.35, 0.26, 1.);
            m.round_ears(w, sway, 0.17, 0.3, s * 0.06, brown, dark_b);
            ellipse(w, c(0.5, 0.72), bw * 0.26, s * 0.3, brown);
            // kepala kotak membulat kalem khas kapibara + jeruk kecil di atas kepala
            ellipse(w, c(0.5, 0.46), bw * 0.23, s * 0.19, brown);
            dot(w, c(0.5, 0.24), s * 0.065, hsla(0.08, 0.92, 0.56, 1.));
            ellipse(w, c(0.54, 0.18), bw * 0.04, s * 0.025, hsla(0.35, 0.65, 0.45, 1.));
            // mata santai setengah terpejam
            for fx in [0.41f32, 0.59] {
                let mut pb = PathBuilder::stroke(px(2.));
                pb.move_to(c(fx - 0.045, 0.42));
                pb.line_to(c(fx + 0.045, 0.42));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, dark_b);
                }
            }
            ellipse(w, c(0.5, 0.5), bw * 0.08, s * 0.05, dark_b);
        }
        Mascot::Moth => {
            let mint = hsla(0.45, 0.6, if dark { 0.76 } else { 0.64 }, 1.);
            let fluff = hsla(0.13, 0.25, 0.92, 1.);
            let fl = 0.05 * (secs * 2.5).sin();
            ellipse(w, c(0.24, 0.46 + fl), bw * 0.18, s * 0.14, mint);
            ellipse(w, c(0.76, 0.46 + fl), bw * 0.18, s * 0.14, mint);
            ellipse(w, c(0.5, 0.62), bw * 0.18, s * 0.28, fluff);
            ellipse(w, c(0.5, 0.42), bw * 0.17, s * 0.16, fluff);
            for dir in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::stroke(px(2.));
                pb.move_to(c(0.5 + dir * 0.07, 0.28));
                pb.curve_to(c(0.5 + dir * 0.18, 0.14), c(0.5 + dir * 0.08, 0.16));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, hsla(0.11, 0.75, 0.6, 1.));
                }
            }
            m.eyes(w, sway, 0.43, 0.57, 0.42, s * 0.042, 1.5, None);
        }
        Mascot::ArcticFox => {
            let snow = if dark { hsla(0.58, 0.12, 0.95, 1.) } else { hsla(0.58, 0.18, 0.88, 1.) };
            let ear_in = hsla(0.58, 0.35, 0.76, 1.);
            m.tail_wag(w, snow, 1.4);
            m.pointy_ears(w, sway, 0.16, 0.14, 0.34, snow, ear_in);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.3, snow);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.19, snow);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.038, 1.9, Some(hsla(0.56, 0.75, 0.62, 1.)));
            dot(w, c(0.5, 0.49), s * 0.03, hsla(0.6, 0.15, 0.18, 1.));
            m.blush(w, sway, 0.35, 0.65, 0.47, s * 0.03);
        }
        Mascot::Sheep => {
            let cloud = if dark { hsla(0.58, 0.12, 0.92, 1.) } else { hsla(0.58, 0.16, 0.86, 1.) };
            let face = hsla(0.6, 0.15, if dark { 0.45 } else { 0.35 }, 1.);
            for (fx, fy) in [(0.34f32, 0.36f32), (0.43, 0.26), (0.57, 0.26), (0.66, 0.36), (0.32, 0.56), (0.68, 0.56)] {
                dot(w, c(fx, fy), s * 0.11, cloud);
            }
            ellipse(w, c(0.5, 0.68), bw * 0.24, s * 0.3, cloud);
            ellipse(w, c(0.5, 0.46), bw * 0.18, s * 0.17, face);
            m.eyes(w, sway, 0.43, 0.57, 0.44, s * 0.036, 2.3, Some(hsla(0., 0., 0.96, 1.)));
            m.smile(w, sway, 0.5, 0.51, 0.07, 0.03);
        }
        Mascot::Raven => {
            let black = if dark { hsla(0.65, 0.2, 0.3, 1.) } else { hsla(0.65, 0.22, 0.16, 1.) };
            m.wings(w, sway, 0.58, 0.04 * (secs * 1.9).sin(), black);
            ellipse(w, c(0.5, 0.68), bw * 0.23, s * 0.32, black);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.19, black);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.038, 2.7, Some(hsla(0.56, 0.65, 0.72, 1.)));
            m.beak(w, sway, 0.5, 0.46, 0.05, 0.09, hsla(0.6, 0.1, 0.38, 1.));
        }
        Mascot::Snail => {
            let body = hsla(0.11, 0.45, if dark { 0.72 } else { 0.62 }, 1.);
            let shell = hsla(0.06, 0.52, if dark { 0.48 } else { 0.4 }, 1.);
            let spiral = hsla(0.1, 0.5, 0.72, 0.75);
            // cangkang di kiri belakang, kepala bertangkai mata di kanan
            dot(w, c(0.36, 0.64), s * 0.22, shell);
            dot(w, c(0.36, 0.64), s * 0.11, spiral);
            ellipse(w, c(0.62, 0.64), bw * 0.2, s * 0.22, body);
            let open_sn = m.eye_open(2.4);
            for fx in [0.56f32, 0.68] {
                let mut pb = PathBuilder::stroke(px(2.5));
                pb.move_to(c(fx, 0.5));
                pb.line_to(c(fx, 0.3));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, body);
                }
                dot(w, c(fx, 0.28), s * 0.055, hsla(0., 0., 0.98, 1.));
                if open_sn > 0.35 {
                    ellipse(w, c(fx + m.look_dx() * 0.5, 0.28 + m.look_dy() * 0.5), s * 0.028, s * 0.03 * open_sn, hsla(0., 0., 0.1, 1.));
                } else {
                    m.closed_eye(w, c(fx, 0.28), s * 0.034, hsla(0., 0., 0.12, 1.));
                }
            }
            m.smile(w, sway, 0.62, 0.54, 0.08, 0.04);
        }
        Mascot::Unicorn => {
            let white = if dark { hsla(0.85, 0.15, 0.95, 1.) } else { hsla(0.85, 0.18, 0.89, 1.) };
            let mane_c = hsla(0.86, 0.78, 0.72, 1.);
            let horn = hsla(0.13, 0.92, 0.66, 1.);
            m.pointy_ears(w, sway, 0.16, 0.22, 0.36, white, mane_c);
            poly(w, &[c(0.46, 0.28), c(0.5, 0.06), c(0.54, 0.28)], horn);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.3, white);
            ellipse(w, c(0.5, 0.45), bw * 0.2, s * 0.19, white);
            ellipse(w, c(0.36, 0.34), bw * 0.08, s * 0.07, mane_c);
            m.eyes(w, sway, 0.42, 0.58, 0.43, s * 0.038, 3.1, Some(hsla(0.78, 0.7, 0.62, 1.)));
            m.blush(w, sway, 0.35, 0.65, 0.49, s * 0.032);
        }
        Mascot::Badger => {
            let grey = hsla(0.6, 0.08, if dark { 0.48 } else { 0.4 }, 1.);
            let white = hsla(0., 0., 0.94, 1.);
            let black = hsla(0., 0., 0.14, 1.);
            m.round_ears(w, sway, 0.16, 0.28, s * 0.07, black, white);
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.3, grey);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.2, white);
            // dua garis hitam vertikal khas luwak/badger
            ellipse(w, c(0.41, 0.42), bw * 0.06, s * 0.14, black);
            ellipse(w, c(0.59, 0.42), bw * 0.06, s * 0.14, black);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.032, 3.5, Some(hsla(0., 0., 0.96, 1.)));
            dot(w, c(0.5, 0.5), s * 0.032, black);
        }
        Mascot::Swallow => {
            let navy = hsla(0.62, 0.65, if dark { 0.38 } else { 0.28 }, 1.);
            let white = hsla(0., 0., 0.94, 1.);
            let throat = hsla(0.02, 0.72, 0.54, 1.);
            m.wings(w, sway, 0.58, 0.05 * (secs * 2.5).sin(), navy);
            ellipse(w, c(0.5, 0.7), bw * 0.22, s * 0.3, white);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.18, navy);
            ellipse(w, c(0.5, 0.52), bw * 0.1, s * 0.06, throat);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.036, 0.2, Some(hsla(0., 0., 0.96, 1.)));
            m.beak(w, sway, 0.5, 0.45, 0.04, 0.055, hsla(0.11, 0.8, 0.55, 1.));
        }
        Mascot::SnowLeopard => {
            let fur = hsla(0.58, 0.1, if dark { 0.84 } else { 0.76 }, 1.);
            let spot = hsla(0.6, 0.1, if dark { 0.38 } else { 0.32 }, 1.);
            m.round_ears(w, sway, 0.17, 0.27, s * 0.075, fur, spot);
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.3, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.2, fur);
            dot(w, c(0.45, 0.31), s * 0.025, spot);
            dot(w, c(0.55, 0.31), s * 0.025, spot);
            dot(w, c(0.36, 0.64), s * 0.035, spot);
            dot(w, c(0.64, 0.64), s * 0.035, spot);
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.04, 0.8, Some(hsla(0.52, 0.55, 0.65, 1.)));
            m.nose_tri(w, sway, 0.5, 0.49, 0.034, 0.03, spot);
            m.whiskers(w, sway, 0.5);
        }
        Mascot::Crow => {
            let dark_c = if dark { hsla(0.68, 0.22, 0.34, 1.) } else { hsla(0.68, 0.22, 0.18, 1.) };
            let gold = hsla(0.12, 0.92, 0.66, 1.);
            m.wings(w, sway, 0.58, 0.04 * (secs * 2.0).sin(), dark_c);
            ellipse(w, c(0.5, 0.7), bw * 0.22, s * 0.3, dark_c);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.19, dark_c);
            // halo gerhana tipis di atas kepala
            dot(w, c(0.5, 0.2), s * 0.055, gold);
            dot(w, c(0.5, 0.2), s * 0.04, dark_c);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.038, 1.3, Some(gold));
            m.beak(w, sway, 0.5, 0.46, 0.045, 0.08, hsla(0.1, 0.3, 0.42, 1.));
        }
        Mascot::Lynx => {
            let fur = hsla(0.08, 0.35, if dark { 0.64 } else { 0.54 }, 1.);
            let tuft = hsla(0.08, 0.2, 0.18, 1.);
            m.pointy_ears(w, sway, 0.16, 0.12, 0.34, fur, hsla(0.96, 0.45, 0.75, 1.));
            // jumbai telinga khas lynx
            dot(w, c(0.34, 0.12), s * 0.035, tuft);
            dot(w, c(0.66, 0.12), s * 0.035, tuft);
            ellipse(w, c(0.5, 0.72), bw * 0.23, s * 0.3, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.23, s * 0.19, fur);
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.04, 1.8, Some(hsla(0.12, 0.85, 0.6, 1.)));
            m.nose_tri(w, sway, 0.5, 0.49, 0.032, 0.028, hsla(0.97, 0.5, 0.65, 1.));
            m.whiskers(w, sway, 0.5);
        }
        Mascot::Iguana => {
            let green = hsla(0.32, 0.62, if dark { 0.48 } else { 0.4 }, 1.);
            let spine = hsla(0.24, 0.7, 0.62, 1.);
            for fx in [0.43f32, 0.5, 0.57] {
                poly(w, &[c(fx - 0.03, 0.27), c(fx, 0.14), c(fx + 0.03, 0.27)], spine);
            }
            ellipse(w, c(0.5, 0.7), bw * 0.23, s * 0.3, green);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.19, green);
            m.eyes(w, sway, 0.4, 0.6, 0.41, s * 0.042, 2.2, Some(hsla(0.13, 0.85, 0.62, 1.)));
            m.smile(w, sway, 0.5, 0.5, 0.12, 0.035);
        }
        Mascot::Butterfly => {
            let w1 = hsla(0.55, 0.85, if dark { 0.64 } else { 0.54 }, 1.);
            let w2 = hsla(0.84, 0.78, if dark { 0.68 } else { 0.58 }, 1.);
            let body = hsla(0.7, 0.3, if dark { 0.3 } else { 0.22 }, 1.);
            let bob = 0.025 * (secs * 1.8).sin();
            let fl = 0.72 + 0.28 * (secs * 4.0).sin().abs();
            ellipse(w, c(0.28, 0.38 + bob), bw * 0.2 * fl, s * 0.16, w1);
            ellipse(w, c(0.72, 0.38 + bob), bw * 0.2 * fl, s * 0.16, w1);
            ellipse(w, c(0.33, 0.56 + bob), bw * 0.14 * fl, s * 0.12, w2);
            ellipse(w, c(0.67, 0.56 + bob), bw * 0.14 * fl, s * 0.12, w2);
            ellipse(w, c(0.5, 0.52 + bob), bw * 0.1, s * 0.24, body);
            m.eyes(w, sway, 0.45, 0.55, 0.38 + bob, s * 0.03, 2.6, Some(hsla(0., 0., 0.96, 1.)));
        }
        Mascot::WhiteOwl => {
            let white = if dark { hsla(0.58, 0.1, 0.94, 1.) } else { hsla(0.58, 0.14, 0.88, 1.) };
            let speck = hsla(0.6, 0.12, 0.45, 0.7);
            ellipse(w, c(0.5, 0.66), bw * 0.24, s * 0.36, white);
            dot(w, c(0.4, 0.68), s * 0.03, speck);
            dot(w, c(0.6, 0.68), s * 0.03, speck);
            dot(w, c(0.5, 0.74), s * 0.03, speck);
            ellipse(w, c(0.5, 0.42), bw * 0.21, s * 0.2, white);
            m.eyes(w, sway, 0.41, 0.59, 0.4, s * 0.055, 3.0, Some(hsla(0.13, 0.92, 0.6, 1.)));
            m.beak(w, sway, 0.5, 0.47, 0.04, 0.065, hsla(0.1, 0.35, 0.28, 1.));
        }
        Mascot::Sloth => {
            let fur = hsla(0.08, 0.28, if dark { 0.52 } else { 0.44 }, 1.);
            let face = hsla(0.1, 0.3, 0.84, 1.);
            let mask = hsla(0.07, 0.32, 0.32, 1.);
            let slow_sway = 0.01 * (secs * 0.5).sin();
            let cs = |fx: f32, fy: f32| m.p(fx + slow_sway * (1. - fy), fy);
            ellipse(w, cs(0.5, 0.7), bw * 0.24, s * 0.32, fur);
            ellipse(w, cs(0.5, 0.44), bw * 0.22, s * 0.2, fur);
            ellipse(w, cs(0.5, 0.46), bw * 0.18, s * 0.16, face);
            ellipse(w, cs(0.4, 0.44), bw * 0.07, s * 0.055, mask);
            ellipse(w, cs(0.6, 0.44), bw * 0.07, s * 0.055, mask);
            m.eyes(w, slow_sway, 0.41, 0.59, 0.44, s * 0.032, 3.4, None);
            dot(w, cs(0.5, 0.49), s * 0.03, mask);
            m.smile(w, slow_sway, 0.5, 0.53, 0.08, 0.035);
        }
        Mascot::Heron => {
            let grey = hsla(0.58, 0.16, if dark { 0.8 } else { 0.72 }, 1.);
            let plume = hsla(0.62, 0.25, 0.26, 1.);
            // jambul tipis ke belakang
            let mut pb = PathBuilder::stroke(px(2.5));
            pb.move_to(c(0.5, 0.26));
            pb.curve_to(c(0.28, 0.24), c(0.38, 0.18));
            if let Ok(path) = pb.build() {
                w.paint_path(path, plume);
            }
            ellipse(w, c(0.5, 0.72), bw * 0.21, s * 0.3, grey);
            ellipse(w, c(0.5, 0.4), bw * 0.17, s * 0.17, hsla(0., 0., 0.95, 1.));
            m.eyes(w, sway, 0.43, 0.57, 0.39, s * 0.036, 0.5, Some(hsla(0.13, 0.85, 0.6, 1.)));
            m.beak(w, sway, 0.5, 0.45, 0.04, 0.11, hsla(0.11, 0.85, 0.56, 1.));
        }
        _ => return false,
    }
    true
}
