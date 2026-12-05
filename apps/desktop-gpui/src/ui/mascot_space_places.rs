//! Maskot kategori Luar Angkasa & Tempat Sehari-hari (35 maskot baru).
use super::super::backdrop::{dot, ellipse, poly};
use super::{MCtx, Mascot};
use gpui::{fill, hsla, point, px, size, Bounds, PathBuilder, Window};

pub(super) fn paint(kind: Mascot, m: &MCtx, w: &mut Window) -> bool {
    let (dark, secs, bw, s) = (m.dark, m.secs, m.bw, m.s);
    let sway = 0.014 * (secs * 1.1).sin();
    let c = |fx: f32, fy: f32| m.p(fx + sway * (1. - fy), fy);
    match kind {
        // --- Luar angkasa (10) ---
        Mascot::Astronaut => {
            let suit = if dark { hsla(0.6, 0.1, 0.92, 1.) } else { hsla(0.6, 0.12, 0.86, 1.) };
            let visor = hsla(0.58, 0.65, if dark { 0.28 } else { 0.24 }, 1.);
            let bob = 0.02 * (secs * 1.2).sin();
            ellipse(w, c(0.5, 0.72 + bob), bw * 0.25, s * 0.28, suit);
            dot(w, c(0.5, 0.42 + bob), s * 0.24, suit);
            ellipse(w, c(0.5, 0.42 + bob), bw * 0.17, s * 0.15, visor);
            // kilap kaca helm + mata bersinar ramah
            ellipse(w, c(0.42, 0.35 + bob), bw * 0.05, s * 0.03, hsla(0.54, 0.8, 0.88, 0.55));
            m.eyes(w, sway, 0.43, 0.57, 0.43 + bob, s * 0.034, 0.2, Some(hsla(0.52, 0.9, 0.78, 1.)));
        }
        Mascot::Alien => {
            let green = hsla(0.34, 0.68, if dark { 0.56 } else { 0.46 }, 1.);
            let bob = 0.02 * (secs * 1.5).sin();
            for dir in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::stroke(px(2.5));
                pb.move_to(c(0.5 + dir * 0.08, 0.26 + bob));
                pb.line_to(c(0.5 + dir * 0.16, 0.12 + bob));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, green);
                }
                dot(w, c(0.5 + dir * 0.16, 0.12 + bob), s * 0.04, hsla(0.14, 0.95, 0.68, 1.));
            }
            ellipse(w, c(0.5, 0.72 + bob), bw * 0.22, s * 0.28, green);
            ellipse(w, c(0.5, 0.42 + bob), bw * 0.22, s * 0.2, green);
            // 3 mata lucu (semua ikut berkedip/tidur)
            m.eyes(w, sway, 0.4, 0.6, 0.42 + bob, s * 0.04, 0.6, None);
            let open3 = m.eye_open(0.6);
            if open3 > 0.35 {
                ellipse(w, c(0.5 + m.look_dx(), 0.33 + bob + m.look_dy()), s * 0.032, s * 0.034 * open3, hsla(0., 0., 0.1, 1.));
            } else {
                m.closed_eye(w, c(0.5, 0.33 + bob), s * 0.032, hsla(0., 0., 0.1, 1.));
            }
            m.smile(w, sway, 0.5, 0.5 + bob, 0.1, 0.04);
        }
        Mascot::MoonCat => {
            let fur = hsla(0.13, 0.35, if dark { 0.86 } else { 0.78 }, 1.);
            let inner = hsla(0.96, 0.55, 0.76, 1.);
            let glass = hsla(0.56, 0.5, 0.86, 0.26);
            m.pointy_ears(w, sway, 0.14, 0.18, 0.35, fur, inner);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.28, hsla(0.6, 0.1, 0.9, 1.));
            ellipse(w, c(0.5, 0.44), bw * 0.18, s * 0.17, fur);
            m.eyes(w, sway, 0.43, 0.57, 0.42, s * 0.036, 1.0, Some(hsla(0.56, 0.8, 0.58, 1.)));
            m.nose_tri(w, sway, 0.5, 0.48, 0.025, 0.024, inner);
            // helm gelembung transparan
            let hc = c(0.5, 0.42);
            let hr = s * 0.26;
            let hb = Bounds::new(point(hc.x - px(hr), hc.y - px(hr)), size(px(hr * 2.), px(hr * 2.)));
            w.paint_quad(fill(hb, glass).corner_radii(px(hr)).border_widths(px(1.5)).border_color(hsla(0.55, 0.6, 0.9, 0.65)));
        }
        Mascot::Rover => {
            let body = hsla(0.1, 0.32, if dark { 0.78 } else { 0.66 }, 1.);
            let metal = hsla(0.6, 0.12, if dark { 0.42 } else { 0.34 }, 1.);
            // tiang kamera rover Mars
            let mut pb = PathBuilder::stroke(px(4.));
            pb.move_to(c(0.5, 0.66));
            pb.line_to(c(0.5, 0.42));
            if let Ok(path) = pb.build() {
                w.paint_path(path, metal);
            }
            m.rect_centered(w, c(0.5, 0.78), bw * 0.44, s * 0.28, 6., body);
            // kepala kamera (flip-safe)
            let hc = c(0.5, 0.39);
            let hb = Bounds::new(point(hc.x - px(bw * 0.18), hc.y - px(s * 0.11)), size(px(bw * 0.36), px(s * 0.22)));
            w.paint_quad(fill(hb, body).corner_radii(px(6.)).border_widths(px(1.5)).border_color(metal));
            m.eyes(w, sway, 0.43, 0.57, 0.39, s * 0.044, 1.4, Some(hsla(0.54, 0.85, 0.65, 1.)));
            dot(w, c(0.62, 0.33), s * 0.022, hsla(0.0, 0.85, 0.58, 1.));
        }
        Mascot::StarSpirit => {
            let gold = hsla(0.13, 0.94, if dark { 0.7 } else { 0.58 }, 1.);
            let bob = 0.025 * (secs * 1.6).sin();
            // bentuk bintang 5 sudut membulat lucu
            let cc = c(0.5, 0.48 + bob);
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / 10.;
                let rad = if i % 2 == 0 { s * 0.34 } else { s * 0.17 };
                pts.push(point(cc.x + px(a.cos() * rad), cc.y + px(a.sin() * rad)));
            }
            poly(w, &pts, gold);
            m.eyes(w, sway, 0.43, 0.57, 0.45 + bob, s * 0.036, 1.8, None);
            m.smile(w, sway, 0.5, 0.52 + bob, 0.07, 0.03);
            m.blush(w, sway, 0.37, 0.63, 0.5 + bob, s * 0.028);
        }
        Mascot::VoidCat => {
            let void_c = if dark { hsla(0.72, 0.38, 0.24, 1.) } else { hsla(0.72, 0.38, 0.14, 1.) };
            let star_c = hsla(0.13, 0.95, 0.72, 1.);
            m.tail_wag(w, void_c, 1.5);
            m.pointy_ears(w, sway, 0.15, 0.14, 0.34, void_c, hsla(0.78, 0.65, 0.55, 1.));
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.28, void_c);
            ellipse(w, c(0.5, 0.44), bw * 0.2, s * 0.19, void_c);
            dot(w, c(0.5, 0.33), s * 0.026, star_c);
            m.eyes(w, sway, 0.42, 0.58, 0.42, s * 0.044, 2.2, Some(star_c));
            m.whiskers(w, sway, 0.5);
        }
        Mascot::Robot => {
            let body = hsla(0.58, 0.24, if dark { 0.72 } else { 0.6 }, 1.);
            let screen = hsla(0.62, 0.35, 0.16, 1.);
            let cyan = hsla(0.52, 0.92, 0.68, 1.);
            // antena berkedip
            let mut pb = PathBuilder::stroke(px(2.5));
            pb.move_to(c(0.5, 0.26));
            pb.line_to(c(0.5, 0.14));
            if let Ok(path) = pb.build() {
                w.paint_path(path, body);
            }
            dot(w, c(0.5, 0.13), s * 0.036, cyan);
            m.rect_centered(w, c(0.5, 0.77), bw * 0.4, s * 0.34, 8., body);
            m.rect_centered(w, c(0.5, 0.415), bw * 0.48, s * 0.33, 10., body);
            m.rect_centered(w, c(0.5, 0.415), bw * 0.36, s * 0.21, 6., screen);
            m.eyes(w, sway, 0.42, 0.58, 0.41, s * 0.038, 2.6, Some(cyan));
        }
        Mascot::Phoenix => {
            let flame = hsla(0.05, 0.9, if dark { 0.58 } else { 0.5 }, 1.);
            let gold = hsla(0.12, 0.95, 0.64, 1.);
            m.wings(w, sway, 0.56, 0.05 * (secs * 2.5).sin(), flame);
            m.crest(w, sway, gold);
            ellipse(w, c(0.5, 0.68), bw * 0.22, s * 0.32, flame);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.19, gold);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.038, 3.0, Some(hsla(0.0, 0.9, 0.55, 1.)));
            m.beak(w, sway, 0.5, 0.46, 0.048, 0.075, hsla(0.08, 0.92, 0.52, 1.));
        }
        Mascot::Ufo => {
            let metal = hsla(0.58, 0.22, if dark { 0.68 } else { 0.54 }, 1.);
            let dome = hsla(0.52, 0.78, if dark { 0.76 } else { 0.66 }, 0.85);
            let glow_c = hsla(0.36, 0.9, 0.65, 1.);
            let bob = 0.03 * (secs * 1.8).sin();
            ellipse(w, c(0.5, 0.4 + bob), bw * 0.2, s * 0.18, dome);
            ellipse(w, c(0.5, 0.52 + bob), bw * 0.34, s * 0.12, metal);
            for (i, fx) in [0.32f32, 0.5, 0.68].into_iter().enumerate() {
                let on = 0.55 + 0.45 * (secs * 3. + i as f32 * 1.8).sin();
                dot(w, c(fx, 0.53 + bob), s * 0.032, hsla(0.13 + i as f32 * 0.25, 0.9, 0.65, on));
            }
            m.eyes(w, sway, 0.44, 0.56, 0.38 + bob, s * 0.03, 3.4, Some(glow_c));
        }
        Mascot::Husky => {
            let grey = hsla(0.6, 0.14, if dark { 0.52 } else { 0.42 }, 1.);
            let white = hsla(0., 0., 0.95, 1.);
            m.pointy_ears(w, sway, 0.16, 0.14, 0.34, grey, hsla(0.96, 0.4, 0.78, 1.));
            ellipse(w, c(0.5, 0.72), bw * 0.23, s * 0.3, grey);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.2, grey);
            // topeng putih khas husky
            ellipse(w, c(0.5, 0.49), bw * 0.17, s * 0.13, white);
            ellipse(w, c(0.43, 0.41), bw * 0.06, s * 0.07, white);
            ellipse(w, c(0.57, 0.41), bw * 0.06, s * 0.07, white);
            m.eyes(w, sway, 0.42, 0.58, 0.41, s * 0.038, 0.4, Some(hsla(0.56, 0.85, 0.62, 1.)));
            dot(w, c(0.5, 0.49), s * 0.032, hsla(0., 0., 0.12, 1.));
        }
        // --- Tempat & ruang sehari-hari (25) ---
        Mascot::Rooster => {
            let white = if dark { hsla(0.1, 0.2, 0.94, 1.) } else { hsla(0.1, 0.22, 0.88, 1.) };
            let comb = hsla(0.0, 0.86, 0.52, 1.);
            // jengger merah di atas kepala
            dot(w, c(0.44, 0.22), s * 0.055, comb);
            dot(w, c(0.5, 0.18), s * 0.065, comb);
            dot(w, c(0.56, 0.22), s * 0.055, comb);
            ellipse(w, c(0.5, 0.7), bw * 0.23, s * 0.3, white);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.19, white);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.036, 0.8, None);
            m.beak(w, sway, 0.5, 0.46, 0.048, 0.07, hsla(0.11, 0.9, 0.55, 1.));
            ellipse(w, c(0.5, 0.54), bw * 0.045, s * 0.045, comb);
        }
        Mascot::Firefly => {
            let body = hsla(0.64, 0.3, if dark { 0.34 } else { 0.24 }, 1.);
            let glow_c = hsla(0.16, 0.95, 0.68, 1.);
            let bob = 0.025 * (secs * 1.9).sin();
            let fl = 0.04 * (secs * 5.0).sin();
            ellipse(w, c(0.27, 0.42 + bob + fl), bw * 0.14, s * 0.08, hsla(0.56, 0.35, 0.9, 0.65));
            ellipse(w, c(0.73, 0.42 + bob - fl), bw * 0.14, s * 0.08, hsla(0.56, 0.35, 0.9, 0.65));
            ellipse(w, c(0.5, 0.64 + bob), bw * 0.2, s * 0.22, glow_c);
            ellipse(w, c(0.5, 0.42 + bob), bw * 0.18, s * 0.17, body);
            m.eyes(w, sway, 0.43, 0.57, 0.41 + bob, s * 0.038, 1.2, Some(glow_c));
        }
        Mascot::Hamster => {
            let fur = hsla(0.09, 0.62, if dark { 0.68 } else { 0.6 }, 1.);
            let cheek = hsla(0.11, 0.45, 0.9, 1.);
            m.round_ears(w, sway, 0.17, 0.27, s * 0.07, fur, hsla(0.96, 0.55, 0.78, 1.));
            ellipse(w, c(0.5, 0.7), bw * 0.26, s * 0.32, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.24, s * 0.21, fur);
            // pipi gembil khas hamster
            ellipse(w, c(0.36, 0.49), bw * 0.1, s * 0.09, cheek);
            ellipse(w, c(0.64, 0.49), bw * 0.1, s * 0.09, cheek);
            m.eyes(w, sway, 0.41, 0.59, 0.4, s * 0.038, 1.6, None);
            m.nose_tri(w, sway, 0.5, 0.46, 0.025, 0.024, hsla(0.97, 0.6, 0.68, 1.));
            m.blush(w, sway, 0.34, 0.66, 0.49, s * 0.03);
        }
        Mascot::Sparrow => {
            let brown = hsla(0.08, 0.42, if dark { 0.5 } else { 0.42 }, 1.);
            let belly = hsla(0.1, 0.3, 0.84, 1.);
            m.wings(w, sway, 0.6, 0.04 * (secs * 2.4).sin(), brown);
            ellipse(w, c(0.5, 0.68), bw * 0.22, s * 0.3, belly);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.18, brown);
            ellipse(w, c(0.41, 0.44), bw * 0.06, s * 0.05, belly);
            ellipse(w, c(0.59, 0.44), bw * 0.06, s * 0.05, belly);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.035, 2.0, None);
            m.beak(w, sway, 0.5, 0.46, 0.042, 0.055, hsla(0.1, 0.4, 0.3, 1.));
        }
        Mascot::Hedgehog => {
            let spine = hsla(0.07, 0.35, if dark { 0.38 } else { 0.28 }, 1.);
            let face = hsla(0.1, 0.42, 0.8, 1.);
            // duri simetris membulat di belakang kepala
            let ctr = c(0.5, 0.46);
            for i in -3..=3 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * 0.36;
                let tip = point(ctr.x + px(a.cos() * bw * 0.3), ctr.y + px(a.sin() * s * 0.3));
                let px_n = -a.sin() * s * 0.055;
                let py_n = a.cos() * s * 0.055;
                let b1 = point(ctr.x + px(a.cos() * bw * 0.14 + px_n), ctr.y + px(a.sin() * s * 0.14 + py_n));
                let b2 = point(ctr.x + px(a.cos() * bw * 0.14 - px_n), ctr.y + px(a.sin() * s * 0.14 - py_n));
                poly(w, &[b1, tip, b2], spine);
            }
            ellipse(w, c(0.5, 0.64), bw * 0.26, s * 0.34, spine);
            ellipse(w, c(0.5, 0.48), bw * 0.2, s * 0.18, face);
            m.eyes(w, sway, 0.42, 0.58, 0.44, s * 0.036, 2.4, None);
            dot(w, c(0.5, 0.51), s * 0.032, hsla(0., 0., 0.12, 1.));
            m.blush(w, sway, 0.36, 0.64, 0.5, s * 0.028);
        }
        Mascot::Shiba => {
            let fur = hsla(0.09, 0.7, if dark { 0.62 } else { 0.54 }, 1.);
            let cream = hsla(0.11, 0.4, 0.92, 1.);
            m.pointy_ears(w, sway, 0.16, 0.15, 0.34, fur, cream);
            ellipse(w, c(0.5, 0.72), bw * 0.23, s * 0.3, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.2, fur);
            ellipse(w, c(0.5, 0.5), bw * 0.18, s * 0.11, cream);
            // alis bulat putih khas shiba
            dot(w, c(0.42, 0.35), s * 0.024, cream);
            dot(w, c(0.58, 0.35), s * 0.024, cream);
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.036, 2.8, None);
            dot(w, c(0.5, 0.49), s * 0.032, hsla(0., 0., 0.12, 1.));
            m.collar_bow(w, sway, 0.62, hsla(0.0, 0.8, 0.52, 1.));
        }
        Mascot::Corgi => {
            let fur = hsla(0.08, 0.72, if dark { 0.62 } else { 0.54 }, 1.);
            let white = hsla(0., 0., 0.96, 1.);
            // telinga lebar tegak khas corgi
            m.pointy_ears(w, sway, 0.18, 0.1, 0.34, fur, hsla(0.96, 0.55, 0.78, 1.));
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.3, white);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.19, fur);
            // garis putih di tengah dahi & moncong
            ellipse(w, c(0.5, 0.42), bw * 0.05, s * 0.14, white);
            ellipse(w, c(0.5, 0.5), bw * 0.15, s * 0.1, white);
            m.eyes(w, sway, 0.4, 0.6, 0.42, s * 0.038, 3.2, None);
            dot(w, c(0.5, 0.49), s * 0.032, hsla(0., 0., 0.12, 1.));
            m.smile(w, sway, 0.5, 0.54, 0.08, 0.035);
        }
        Mascot::RedPanda => {
            let rust = hsla(0.04, 0.72, if dark { 0.5 } else { 0.44 }, 1.);
            let white = hsla(0.1, 0.25, 0.94, 1.);
            let dark_m = hsla(0.04, 0.45, 0.2, 1.);
            m.round_ears(w, sway, 0.17, 0.26, s * 0.075, white, rust);
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.3, dark_m);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.2, rust);
            ellipse(w, c(0.38, 0.48), bw * 0.08, s * 0.07, white);
            ellipse(w, c(0.62, 0.48), bw * 0.08, s * 0.07, white);
            dot(w, c(0.42, 0.35), s * 0.028, white);
            dot(w, c(0.58, 0.35), s * 0.028, white);
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.036, 3.6, None);
            dot(w, c(0.5, 0.49), s * 0.03, dark_m);
        }
        Mascot::Pigeon => {
            let grey = hsla(0.6, 0.16, if dark { 0.64 } else { 0.54 }, 1.);
            let neck = hsla(0.46, 0.45, if dark { 0.54 } else { 0.44 }, 1.);
            m.wings(w, sway, 0.6, 0.04 * (secs * 2.0).sin(), hsla(0.6, 0.14, 0.46, 1.));
            ellipse(w, c(0.5, 0.7), bw * 0.23, s * 0.3, grey);
            ellipse(w, c(0.5, 0.56), bw * 0.16, s * 0.09, neck);
            ellipse(w, c(0.5, 0.41), bw * 0.18, s * 0.18, grey);
            m.eyes(w, sway, 0.42, 0.58, 0.39, s * 0.036, 0.3, Some(hsla(0.08, 0.85, 0.56, 1.)));
            m.beak(w, sway, 0.5, 0.45, 0.042, 0.06, hsla(0.1, 0.2, 0.35, 1.));
        }
        Mascot::CyberCat => {
            let body = if dark { hsla(0.7, 0.28, 0.3, 1.) } else { hsla(0.7, 0.28, 0.2, 1.) };
            let neon = hsla(0.52, 0.95, 0.64, 1.);
            let mag = hsla(0.88, 0.9, 0.64, 1.);
            m.tail_wag(w, neon, 1.8);
            m.pointy_ears(w, sway, 0.15, 0.14, 0.34, body, mag);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.28, body);
            ellipse(w, c(0.5, 0.44), bw * 0.2, s * 0.19, body);
            // visor neon tipis di mata (flip-safe)
            m.rect_centered(w, c(0.5, 0.425), bw * 0.32, s * 0.11, 4., neon);
            m.eyes(w, sway, 0.42, 0.58, 0.42, s * 0.03, 0.7, None);
            m.nose_tri(w, sway, 0.5, 0.5, 0.025, 0.022, mag);
        }
        Mascot::Dachshund => {
            let brown = hsla(0.05, 0.55, if dark { 0.42 } else { 0.34 }, 1.);
            let tan = hsla(0.09, 0.62, 0.62, 1.);
            m.floppy_ears(w, sway, 0.22, 0.46, bw * 0.08, s * 0.16, brown);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.28, brown);
            ellipse(w, c(0.5, 0.44), bw * 0.2, s * 0.19, brown);
            dot(w, c(0.42, 0.36), s * 0.025, tan);
            dot(w, c(0.58, 0.36), s * 0.025, tan);
            ellipse(w, c(0.5, 0.51), bw * 0.1, s * 0.075, tan);
            m.eyes(w, sway, 0.42, 0.58, 0.41, s * 0.038, 1.1, None);
            dot(w, c(0.5, 0.49), s * 0.032, hsla(0., 0., 0.1, 1.));
        }
        Mascot::Raccoon => {
            let grey = hsla(0.6, 0.1, if dark { 0.56 } else { 0.46 }, 1.);
            let mask = hsla(0.6, 0.1, 0.16, 1.);
            let white = hsla(0., 0., 0.92, 1.);
            m.round_ears(w, sway, 0.17, 0.26, s * 0.07, grey, white);
            ellipse(w, c(0.5, 0.72), bw * 0.24, s * 0.3, grey);
            ellipse(w, c(0.5, 0.44), bw * 0.23, s * 0.19, grey);
            ellipse(w, c(0.4, 0.42), bw * 0.09, s * 0.065, mask);
            ellipse(w, c(0.6, 0.42), bw * 0.09, s * 0.065, mask);
            ellipse(w, c(0.5, 0.51), bw * 0.11, s * 0.075, white);
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.034, 1.5, Some(white));
            dot(w, c(0.5, 0.49), s * 0.03, mask);
        }
        Mascot::Seagull => {
            let white = if dark { hsla(0.58, 0.08, 0.96, 1.) } else { hsla(0.58, 0.1, 0.9, 1.) };
            let wing = hsla(0.58, 0.14, 0.62, 1.);
            m.wings(w, sway, 0.6, 0.04 * (secs * 2.0).sin(), wing);
            ellipse(w, c(0.5, 0.7), bw * 0.23, s * 0.3, white);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.19, white);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.036, 1.9, None);
            m.beak(w, sway, 0.5, 0.46, 0.055, 0.085, hsla(0.12, 0.9, 0.56, 1.));
        }
        Mascot::Puffin => {
            let black = if dark { hsla(0.62, 0.18, 0.28, 1.) } else { hsla(0.62, 0.2, 0.16, 1.) };
            let white = hsla(0., 0., 0.95, 1.);
            let bill = hsla(0.04, 0.92, 0.55, 1.);
            m.wings(w, sway, 0.6, 0.04 * (secs * 2.1).sin(), black);
            ellipse(w, c(0.5, 0.68), bw * 0.24, s * 0.32, black);
            ellipse(w, c(0.5, 0.72), bw * 0.16, s * 0.24, white);
            ellipse(w, c(0.5, 0.42), bw * 0.2, s * 0.19, black);
            ellipse(w, c(0.5, 0.44), bw * 0.16, s * 0.14, white);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.035, 2.3, None);
            m.beak(w, sway, 0.5, 0.46, 0.06, 0.085, bill);
        }
        Mascot::JavanEagle => {
            let brown = hsla(0.07, 0.52, if dark { 0.42 } else { 0.34 }, 1.);
            let crest_c = hsla(0.09, 0.65, if dark { 0.58 } else { 0.48 }, 1.);
            // jambul tegak khas Elang Jawa
            poly(w, &[c(0.46, 0.26), c(0.5, 0.06), c(0.54, 0.26)], crest_c);
            m.wings(w, sway, 0.58, 0.04 * (secs * 1.8).sin(), brown);
            ellipse(w, c(0.5, 0.7), bw * 0.23, s * 0.3, brown);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.19, crest_c);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.038, 2.7, Some(hsla(0.13, 0.92, 0.62, 1.)));
            m.beak(w, sway, 0.5, 0.46, 0.05, 0.085, hsla(0.11, 0.85, 0.5, 1.));
        }
        Mascot::Griffin => {
            let gold = hsla(0.11, 0.72, if dark { 0.6 } else { 0.5 }, 1.);
            let wing = hsla(0.08, 0.5, if dark { 0.45 } else { 0.38 }, 1.);
            m.wings(w, sway, 0.56, 0.05 * (secs * 2.0).sin(), wing);
            m.pointy_ears(w, sway, 0.16, 0.14, 0.34, gold, hsla(0.13, 0.8, 0.78, 1.));
            ellipse(w, c(0.5, 0.7), bw * 0.24, s * 0.3, gold);
            ellipse(w, c(0.5, 0.43), bw * 0.2, s * 0.19, hsla(0.12, 0.35, 0.92, 1.));
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.04, 3.1, Some(hsla(0.12, 0.9, 0.58, 1.)));
            m.beak(w, sway, 0.5, 0.46, 0.05, 0.08, hsla(0.11, 0.9, 0.52, 1.));
        }
        Mascot::Tanuki => {
            let fur = hsla(0.08, 0.42, if dark { 0.52 } else { 0.44 }, 1.);
            let dark_m = hsla(0.07, 0.35, 0.2, 1.);
            let leaf = hsla(0.34, 0.62, 0.48, 1.);
            m.round_ears(w, sway, 0.17, 0.27, s * 0.07, dark_m, fur);
            // daun keberuntungan di atas kepala tanuki
            ellipse(w, c(0.5, 0.23), bw * 0.1, s * 0.045, leaf);
            ellipse(w, c(0.5, 0.72), bw * 0.25, s * 0.3, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.19, fur);
            ellipse(w, c(0.41, 0.42), bw * 0.075, s * 0.06, dark_m);
            ellipse(w, c(0.59, 0.42), bw * 0.075, s * 0.06, dark_m);
            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.034, 3.5, Some(hsla(0., 0., 0.94, 1.)));
            dot(w, c(0.5, 0.49), s * 0.03, dark_m);
        }
        Mascot::CalicoCat => {
            let white = if dark { hsla(0.1, 0.14, 0.94, 1.) } else { hsla(0.1, 0.18, 0.88, 1.) };
            let orange = hsla(0.07, 0.82, 0.56, 1.);
            let black = hsla(0.06, 0.18, 0.2, 1.);
            let inner = hsla(0.96, 0.55, 0.75, 1.);
            m.tail_wag(w, orange, 1.6);
            m.pointy_ears(w, sway, 0.15, 0.14, 0.34, orange, inner);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.28, white);
            ellipse(w, c(0.5, 0.44), bw * 0.2, s * 0.19, white);
            // bercak belang tiga warna
            dot(w, c(0.36, 0.34), s * 0.08, orange);
            dot(w, c(0.64, 0.36), s * 0.075, black);
            m.eyes(w, sway, 0.42, 0.58, 0.42, s * 0.038, 0.4, Some(hsla(0.13, 0.85, 0.54, 1.)));
            m.nose_tri(w, sway, 0.5, 0.49, 0.026, 0.024, inner);
            m.whiskers(w, sway, 0.5);
        }
        Mascot::Chameleon => {
            let hue = (0.34 + 0.12 * (secs * 0.3).sin()).rem_euclid(1.0);
            let skin = hsla(hue, 0.62, if dark { 0.5 } else { 0.42 }, 1.);
            // jambul khas bunglon
            poly(w, &[c(0.42, 0.32), c(0.48, 0.14), c(0.58, 0.3)], skin);
            ellipse(w, c(0.5, 0.68), bw * 0.23, s * 0.3, skin);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.19, skin);
            // mata menonjol khas bunglon
            for fx in [0.38f32, 0.62] {
                dot(w, c(fx, 0.4), s * 0.075, skin);
                dot(w, c(fx, 0.4), s * 0.048, hsla(0., 0., 0.96, 1.));
            }
            m.eyes(w, sway, 0.38, 0.62, 0.4, s * 0.028, 0.9, None);
            m.smile(w, sway, 0.5, 0.51, 0.11, 0.035);
        }
        Mascot::Beaver => {
            let fur = hsla(0.06, 0.48, if dark { 0.42 } else { 0.34 }, 1.);
            let muzzle = hsla(0.09, 0.4, 0.72, 1.);
            m.round_ears(w, sway, 0.17, 0.28, s * 0.065, fur, muzzle);
            ellipse(w, c(0.5, 0.72), bw * 0.25, s * 0.3, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.2, fur);
            ellipse(w, c(0.5, 0.5), bw * 0.12, s * 0.08, muzzle);
            // dua gigi depan lucu (flip-safe)
            m.rect_centered(w, c(0.48, 0.565), bw * 0.03, s * 0.07, 1.5, hsla(0., 0., 0.96, 1.));
            m.rect_centered(w, c(0.52, 0.565), bw * 0.03, s * 0.07, 1.5, hsla(0., 0., 0.96, 1.));
            m.eyes(w, sway, 0.41, 0.59, 0.4, s * 0.036, 1.3, None);
            dot(w, c(0.5, 0.48), s * 0.034, hsla(0., 0., 0.12, 1.));
        }
        Mascot::Mouse => {
            let grey = if dark { hsla(0.6, 0.08, 0.86, 1.) } else { hsla(0.6, 0.1, 0.76, 1.) };
            let pink = hsla(0.96, 0.65, 0.78, 1.);
            m.round_ears(w, sway, 0.19, 0.26, s * 0.12, grey, pink);
            ellipse(w, c(0.5, 0.72), bw * 0.22, s * 0.28, grey);
            ellipse(w, c(0.5, 0.46), bw * 0.2, s * 0.18, grey);
            m.eyes(w, sway, 0.42, 0.58, 0.43, s * 0.038, 1.7, None);
            dot(w, c(0.5, 0.5), s * 0.03, pink);
            m.whiskers(w, sway, 0.51);
        }
        Mascot::Bear => {
            let fur = hsla(0.07, 0.45, if dark { 0.46 } else { 0.36 }, 1.);
            let muzzle = hsla(0.09, 0.42, 0.76, 1.);
            m.round_ears(w, sway, 0.17, 0.26, s * 0.085, fur, muzzle);
            ellipse(w, c(0.5, 0.72), bw * 0.26, s * 0.32, fur);
            ellipse(w, c(0.5, 0.44), bw * 0.23, s * 0.21, fur);
            ellipse(w, c(0.5, 0.5), bw * 0.11, s * 0.08, muzzle);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.038, 2.1, None);
            dot(w, c(0.5, 0.47), s * 0.034, hsla(0., 0., 0.12, 1.));
            m.blush(w, sway, 0.34, 0.66, 0.48, s * 0.03);
        }
        Mascot::Canary => {
            let yellow = hsla(0.14, 0.94, if dark { 0.64 } else { 0.56 }, 1.);
            let wing = hsla(0.12, 0.85, 0.48, 1.);
            m.wings(w, sway, 0.58, 0.05 * (secs * 2.6).sin(), wing);
            m.crest(w, sway, yellow);
            ellipse(w, c(0.5, 0.7), bw * 0.22, s * 0.3, yellow);
            ellipse(w, c(0.5, 0.42), bw * 0.19, s * 0.19, yellow);
            m.eyes(w, sway, 0.42, 0.58, 0.4, s * 0.036, 2.5, None);
            m.beak(w, sway, 0.5, 0.46, 0.044, 0.06, hsla(0.07, 0.9, 0.52, 1.));
            m.blush(w, sway, 0.36, 0.64, 0.45, s * 0.028);
        }
        Mascot::Wolf => {
            let grey = hsla(0.6, 0.14, if dark { 0.5 } else { 0.38 }, 1.);
            let cheek = hsla(0.6, 0.1, 0.84, 1.);
            m.pointy_ears(w, sway, 0.16, 0.12, 0.34, grey, cheek);
            ellipse(w, c(0.5, 0.72), bw * 0.23, s * 0.3, grey);
            ellipse(w, c(0.5, 0.44), bw * 0.22, s * 0.19, grey);
            // pipi terang khas serigala (urutan keliling tanpa potongan diri)
            poly(w, &[c(0.32, 0.46), c(0.38, 0.55), c(0.5, 0.58), c(0.62, 0.55), c(0.68, 0.46), c(0.5, 0.49)], cheek);
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.038, 2.9, Some(hsla(0.13, 0.9, 0.6, 1.)));
            dot(w, c(0.5, 0.5), s * 0.032, hsla(0., 0., 0.12, 1.));
        }
        Mascot::Koala => {
            let grey = hsla(0.6, 0.1, if dark { 0.66 } else { 0.56 }, 1.);
            let fluff = hsla(0., 0., 0.92, 1.);
            let nose = hsla(0.6, 0.1, 0.2, 1.);
            m.round_ears(w, sway, 0.22, 0.34, s * 0.12, grey, fluff);
            ellipse(w, c(0.5, 0.72), bw * 0.23, s * 0.3, grey);
            ellipse(w, c(0.5, 0.44), bw * 0.21, s * 0.19, grey);
            m.eyes(w, sway, 0.4, 0.6, 0.42, s * 0.034, 3.3, None);
            // hidung oval besar khas koala
            ellipse(w, c(0.5, 0.46), bw * 0.055, s * 0.075, nose);
            m.blush(w, sway, 0.35, 0.65, 0.48, s * 0.028);
        }
        _ => return false,
    }
    true
}
