//! Adegan latar kategori Luar Angkasa & Kosmos (10 adegan baru).
use super::{clear, dot, ellipse, poly, rnd, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::DeepSpace => {
            c.sky(w, hsla(0.68, 0.65, if dark { 0.14 } else { 0.48 }, 0.24 * k), 0.85);
            c.stars(w, ((bw * bh) / 7000.).clamp(50., 180.) as u32, 0.85, 0.62, 550);
            // kabut kosmik ungu-biru lembut di sudut
            c.glow(w, c.p(0.12, 0.2), m * 0.22, hsla(0.76, 0.7, 0.55, 0.22 * k));
            c.glow(w, c.p(0.88, 0.75), m * 0.2, hsla(0.56, 0.75, 0.55, 0.2 * k));
            // planet kecil di kanan atas
            let pl = c.p(0.87, 0.16);
            c.glow(w, pl, m * 0.08, hsla(0.55, 0.7, 0.65, 0.22 * k));
            dot(w, pl, m * 0.032, hsla(0.57, 0.6, if dark { 0.55 } else { 0.5 }, 0.6 * k));
        }
        Scene::Nebula => {
            c.sky(w, hsla(0.78, 0.6, if dark { 0.16 } else { 0.5 }, 0.24 * k), 0.82);
            c.stars(w, 90, 0.8, 0.55, 560);
            let pulse = 0.88 + 0.12 * (secs * 0.5).sin();
            c.glow(w, c.p(0.14, 0.22), m * 0.26 * pulse, hsla(0.88, 0.8, 0.58, 0.26 * k));
            c.glow(w, c.p(0.86, 0.24), m * 0.24, hsla(0.52, 0.82, 0.58, 0.24 * k));
            c.glow(w, c.p(0.12, 0.82), m * 0.2, hsla(0.68, 0.75, 0.58, 0.22 * k));
            c.glow(w, c.p(0.88, 0.8), m * 0.22 * pulse, hsla(0.95, 0.75, 0.6, 0.22 * k));
        }
        Scene::MoonSurface => {
            c.sky(w, hsla(0.65, 0.45, if dark { 0.14 } else { 0.46 }, 0.24 * k), 0.72);
            c.stars(w, 75, 0.62, 0.55, 570);
            // Bumi biru kecil di kanan atas
            let earth = c.p(0.86, 0.16);
            c.glow(w, earth, m * 0.1, hsla(0.56, 0.8, 0.65, 0.28 * k));
            dot(w, earth, m * 0.042, hsla(0.57, 0.7, if dark { 0.52 } else { 0.5 }, 0.72 * k));
            ellipse(w, point(earth.x - px(4.), earth.y - px(2.)), m * 0.018, m * 0.012, hsla(0.36, 0.55, 0.5, 0.65 * k));
            // permukaan kawah abu di bawah
            let reg = hsla(0.62, 0.1, if dark { 0.55 } else { 0.65 }, 0.24 * k);
            c.hill(w, 0.1, 0.3, 0.14, reg);
            c.hill(w, 0.9, 0.3, 0.15, reg);
            for (fx, fy, rx) in [(0.08f32, 0.93f32, 16.0f32), (0.16, 0.96, 10.), (0.86, 0.94, 14.), (0.93, 0.9, 11.)] {
                ellipse(w, c.p(fx, fy), rx, rx * 0.4, hsla(0.62, 0.1, if dark { 0.3 } else { 0.42 }, 0.32 * k));
            }
            c.ground(w, reg, 0.09);
        }
        Scene::Mars => {
            c.sky(w, hsla(0.04, 0.58, if dark { 0.24 } else { 0.66 }, 0.22 * k), 0.64);
            c.stars(w, 30, 0.35, 0.35, 580);
            // dua bulan kecil Phobos & Deimos
            dot(w, c.p(0.84, 0.14), m * 0.016, hsla(0.08, 0.3, 0.78, 0.6 * k));
            dot(w, c.p(0.9, 0.2), m * 0.01, hsla(0.08, 0.3, 0.75, 0.5 * k));
            let red1 = hsla(0.03, 0.58, if dark { 0.42 } else { 0.52 }, 0.32 * k);
            let red2 = hsla(0.02, 0.55, if dark { 0.32 } else { 0.44 }, 0.36 * k);
            c.peak(w, 0.1, 0.2, 0.66, red1, None);
            c.peak(w, 0.9, 0.22, 0.62, red2, None);
            c.falling(w, 26, 0.02, 0.03, 0.9, 1.3, 0.045, hsla(0.05, 0.65, 0.72, 0.38 * k), 585);
            c.ground(w, red2, 0.11);
        }
        Scene::Saturn => {
            c.sky(w, hsla(0.67, 0.58, if dark { 0.15 } else { 0.48 }, 0.24 * k), 0.8);
            c.stars(w, 85, 0.72, 0.55, 590);
            // planet Saturnus bercincin di kanan atas
            let sc = c.p(0.85, 0.19);
            let r = m * 0.046;
            let ring_col = hsla(0.11, 0.6, if dark { 0.78 } else { 0.62 }, 0.48 * k);
            c.glow(w, sc, r * 2.4, hsla(0.11, 0.7, 0.7, 0.2 * k));
            // cincin miring dengan stroke elips miring
            let mut pb = PathBuilder::stroke(px(4.));
            for s in 0..=36 {
                let a = s as f32 / 36. * std::f32::consts::TAU;
                let (x, y) = (a.cos() * r * 2.1, a.sin() * r * 0.52);
                let tilt = -0.32f32;
                let rx = x * tilt.cos() - y * tilt.sin();
                let ry = x * tilt.sin() + y * tilt.cos();
                let pt = point(sc.x + px(rx), sc.y + px(ry));
                if s == 0 {
                    pb.move_to(pt);
                } else {
                    pb.line_to(pt);
                }
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, ring_col);
            }
            dot(w, sc, r, hsla(0.1, 0.55, if dark { 0.7 } else { 0.58 }, 0.72 * k));
            c.rising(w, 20, 0.015, 0.025, 0.9, 1.4, hsla(0.12, 0.5, 0.88, 0.4 * k), 595);
        }
        Scene::BlackHole => {
            c.sky(w, hsla(0.68, 0.5, if dark { 0.12 } else { 0.44 }, 0.25 * k), 0.8);
            c.stars(w, 80, 0.75, 0.5, 600);
            let bhc = c.p(0.14, 0.2);
            let r = m * 0.042;
            let acc = hsla(0.08, 0.92, if dark { 0.68 } else { 0.56 }, 1.);
            c.glow(w, bhc, r * 3.4, Hsla { a: 0.34 * k, ..acc });
            // cakram akresi tipis
            ellipse(w, bhc, r * 2.5, r * 0.42, Hsla { a: 0.48 * k, ..acc });
            dot(w, bhc, r, hsla(0.68, 0.2, if dark { 0.04 } else { 0.14 }, 0.92));
            // partikel mengorbit pelan
            for i in 0..10u32 {
                let a = secs * 0.5 + i as f32 * 0.63;
                dot(w, point(bhc.x + px(a.cos() * r * 2.2), bhc.y + px(a.sin() * r * 0.45)), 1.5, Hsla { a: 0.65 * k, ..acc });
            }
        }
        Scene::SpaceStation => {
            c.sky(w, hsla(0.64, 0.55, if dark { 0.14 } else { 0.46 }, 0.24 * k), 0.78);
            c.stars(w, 65, 0.65, 0.5, 610);
            // lengkung Bumi biru di bagian bawah
            let atm = hsla(0.56, 0.82, if dark { 0.58 } else { 0.55 }, 0.24 * k);
            ellipse(w, c.p(0.5, 1.52), bw * 0.72, bh * 0.64, vgrad(atm, clear(atm)));
            // bingkai jendela kapsul di kiri atas & kanan atas
            let metal = hsla(0.6, 0.15, if dark { 0.45 } else { 0.52 }, 0.38 * k);
            for (fx, fy) in [(0.04f32, 0.08f32), (0.82, 0.08)] {
                let wb = Bounds::new(c.p(fx, fy), size(px(bw * 0.14), px(bh * 0.18)));
                w.paint_quad(fill(wb, gpui::transparent_black()).corner_radii(px(14.)).border_widths(px(3.)).border_color(metal));
            }
            // lampu status berkedip pelan
            let blink = 0.5 + 0.5 * (secs * 1.4).sin();
            dot(w, c.p(0.06, 0.3), 3., hsla(0.36, 0.85, 0.6, 0.65 * blink * k));
            dot(w, c.p(0.94, 0.3), 3., hsla(0.54, 0.85, 0.65, 0.65 * (1. - blink) * k));
        }
        Scene::Comet => {
            c.sky(w, hsla(0.65, 0.58, if dark { 0.16 } else { 0.48 }, 0.24 * k), 0.78);
            c.stars(w, 80, 0.72, 0.55, 620);
            // komet berekor panjang melintas lambat di sepertiga atas
            let ph = (secs * 0.055) % 1.3 - 0.15;
            let head = c.p(ph, 0.16 + 0.04 * (ph * 3.).sin());
            let tail = c.p(ph - 0.22, 0.1 + 0.04 * (ph * 3.).sin());
            let cyan = hsla(0.53, 0.85, if dark { 0.78 } else { 0.56 }, 1.);
            c.glow(w, head, m * 0.08, Hsla { a: 0.35 * k, ..cyan });
            poly(w, &[head, point(tail.x, tail.y - px(7.)), point(tail.x, tail.y + px(7.))], vgrad(Hsla { a: 0.42 * k, ..cyan }, clear(cyan)));
            dot(w, head, m * 0.012, Hsla { a: 0.85 * k, ..cyan });
        }
        Scene::Galaxy => {
            c.sky(w, hsla(0.7, 0.58, if dark { 0.14 } else { 0.48 }, 0.24 * k), 0.8);
            c.stars(w, 75, 0.72, 0.52, 630);
            // galaksi spiral miring di kanan atas
            let gc = c.p(0.84, 0.2);
            c.glow(w, gc, m * 0.16, hsla(0.74, 0.7, 0.65, 0.26 * k));
            let spin = secs * 0.12;
            for arm in 0..2 {
                let off = arm as f32 * std::f32::consts::PI;
                for j in 1..26 {
                    let t = j as f32 / 25.;
                    let a = t * 4.5 + off + spin;
                    let rx = t * m * 0.13;
                    let ry = t * m * 0.055;
                    let col = hsla(0.56 + t * 0.22, 0.75, if dark { 0.76 } else { 0.58 }, (0.58 * (1. - t * 0.6)) * k);
                    dot(w, point(gc.x + px(a.cos() * rx), gc.y + px(a.sin() * ry)), 1.2 + (1. - t) * 1.6, col);
                }
            }
        }
        Scene::MeteorShower => {
            c.sky(w, hsla(0.64, 0.56, if dark { 0.16 } else { 0.5 }, 0.24 * k), 0.76);
            c.stars(w, 90, 0.72, 0.55, 640);
            let col = if dark { hsla(0.56, 0.5, 0.92, 1.) } else { hsla(0.62, 0.5, 0.45, 1.) };
            // 5 lintasan meteor silih berganti di sepertiga atas
            for slot in 0..5u32 {
                let cyc = 4.5 + slot as f32 * 0.7;
                let ph = ((secs + slot as f32 * 1.9) % cyc) / cyc;
                if ph < 0.22 {
                    let s = ph / 0.22;
                    let seed = ((secs + slot as f32 * 1.9) / cyc) as u32 * 11 + slot;
                    let sx = 0.08 + rnd(seed, 641) * 0.76;
                    let sy = 0.04 + rnd(seed, 642) * 0.18;
                    let head = c.p(sx + s * 0.16, sy + s * 0.1);
                    let tail = c.p(sx + s * 0.16 - 0.06, sy + s * 0.1 - 0.036);
                    let mut pb = PathBuilder::stroke(px(1.4));
                    pb.move_to(tail);
                    pb.line_to(head);
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, Hsla { a: 0.65 * (1. - s) * k, ..col });
                    }
                }
            }
            c.ground(w, hsla(0.64, 0.35, if dark { 0.16 } else { 0.48 }, 0.14 * k), 0.08);
        }
        _ => return false,
    }
    true
}
