//! Adegan latar kategori Alam & Lanskap (25 adegan baru).
use super::{clear, dot, ellipse, poly, rnd, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::MistyForest => {
            c.sky(w, hsla(0.46, 0.35, if dark { 0.22 } else { 0.65 }, 0.22 * k), 0.65);
            let far = hsla(0.45, 0.28, if dark { 0.26 } else { 0.52 }, 0.22 * k);
            let near = hsla(0.42, 0.35, if dark { 0.32 } else { 0.38 }, 0.38 * k);
            for fx in [0.03f32, 0.09, 0.15, 0.85, 0.91, 0.97] {
                c.pine(w, fx, 0.24 + rnd((fx * 100.) as u32, 401) * 0.14, far);
            }
            for fx in [0.05f32, 0.12, 0.88, 0.95] {
                c.pine(w, fx, 0.18 + rnd((fx * 100.) as u32, 402) * 0.1, near);
            }
            // lapisan kabut bawah bergerak sangat lambat
            let fog = hsla(0.48, 0.2, if dark { 0.78 } else { 0.96 }, 0.16 * k);
            for i in 0..6u32 {
                let fx = (i as f32 * 0.2 + secs * 0.008) % 1.2 - 0.1;
                c.cloud(w, fx, 0.88 + (i % 2) as f32 * 0.04, bw * 0.16, bh * 0.05, fog);
            }
            c.fireflies(w, 20, 0.45, 0.9, hsla(0.18, 0.85, 0.72, 0.55 * k), 405);
            c.ground(w, hsla(0.44, 0.3, if dark { 0.2 } else { 0.5 }, 0.2 * k), 0.12);
        }
        Scene::Rainforest => {
            c.sky(w, hsla(0.38, 0.5, if dark { 0.2 } else { 0.62 }, 0.22 * k), 0.62);
            c.rays(w, 0.12, 3, 0.14, hsla(0.26, 0.6, 0.78, 0.06 * k));
            // dedaunan tropis besar di kiri dan kanan
            let leaf1 = hsla(0.36, 0.55, if dark { 0.36 } else { 0.36 }, 0.42 * k);
            let leaf2 = hsla(0.41, 0.5, if dark { 0.46 } else { 0.42 }, 0.36 * k);
            for (sx, dir) in [(0.0f32, 1.0f32), (1.0, -1.0)] {
                for j in 0..5 {
                    let a = (if dir > 0. { -0.6 } else { 3.74 }) + dir * j as f32 * 0.22 + 0.04 * (secs * 0.8 + j as f32).sin();
                    let root = c.p(sx, 0.12 + j as f32 * 0.14);
                    let tip = point(root.x + px(a.cos() * m * 0.16), root.y + px(a.sin() * m * 0.08 + 14.));
                    let mut pb = PathBuilder::stroke(px(10.));
                    pb.move_to(root);
                    pb.curve_to(tip, point(root.x + px(dir * m * 0.07), root.y - px(8.)));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, if j % 2 == 0 { leaf1 } else { leaf2 });
                    }
                }
            }
            c.falling(w, 26, 0.1, 0.12, 1.0, 1.4, 0.005, hsla(0.5, 0.5, 0.85, 0.4 * k), 410);
            c.ground(w, hsla(0.36, 0.45, if dark { 0.22 } else { 0.48 }, 0.18 * k), 0.1);
        }
        Scene::BambooGrove => {
            c.sky(w, hsla(0.35, 0.45, if dark { 0.22 } else { 0.7 }, 0.2 * k), 0.62);
            let bam1 = hsla(0.33, 0.45, if dark { 0.4 } else { 0.38 }, 0.38 * k);
            let bam2 = hsla(0.35, 0.4, if dark { 0.5 } else { 0.48 }, 0.28 * k);
            for (i, fx) in [0.03f32, 0.07, 0.12, 0.16, 0.84, 0.88, 0.93, 0.97].into_iter().enumerate() {
                let sway = 0.008 * (secs * 0.7 + i as f32).sin();
                let mut pb = PathBuilder::stroke(px(5. + (i % 2) as f32 * 2.));
                pb.move_to(c.p(fx, 1.0));
                pb.curve_to(c.p(fx + sway, 0.04), c.p(fx + sway * 0.4, 0.5));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, if i % 2 == 0 { bam1 } else { bam2 });
                }
            }
            c.petals(w, 24, hsla(0.33, 0.55, if dark { 0.58 } else { 0.45 }, 0.48 * k), 415);
            c.ground(w, hsla(0.34, 0.4, if dark { 0.24 } else { 0.52 }, 0.16 * k), 0.09);
        }
        Scene::AutumnWoods => {
            c.sky(w, hsla(0.08, 0.55, if dark { 0.26 } else { 0.72 }, 0.2 * k), 0.6);
            let trunk = hsla(0.06, 0.35, if dark { 0.36 } else { 0.38 }, 0.42 * k);
            let orange = hsla(0.05, 0.75, if dark { 0.54 } else { 0.52 }, 0.38 * k);
            let gold = hsla(0.11, 0.78, if dark { 0.58 } else { 0.55 }, 0.34 * k);
            c.tree(w, 0.06, 0.34, trunk, orange, 420);
            c.tree(w, 0.15, 0.24, trunk, gold, 421);
            c.tree(w, 0.94, 0.34, trunk, orange, 422);
            c.tree(w, 0.85, 0.25, trunk, gold, 423);
            c.petals(w, 36, hsla(0.04, 0.8, if dark { 0.62 } else { 0.52 }, 0.52 * k), 425);
            c.ground(w, hsla(0.06, 0.55, if dark { 0.3 } else { 0.6 }, 0.18 * k), 0.09);
        }
        Scene::CrystalCave => {
            c.sky(w, hsla(0.74, 0.5, if dark { 0.18 } else { 0.52 }, 0.24 * k), 0.7);
            // stalaktit di sudut atas
            let rock = hsla(0.7, 0.25, if dark { 0.28 } else { 0.45 }, 0.36 * k);
            for (fx, h) in [(0.04f32, 0.14f32), (0.1, 0.09), (0.16, 0.12), (0.84, 0.1), (0.9, 0.15), (0.96, 0.11)] {
                poly(w, &[c.p(fx - 0.03, 0.0), c.p(fx, h), c.p(fx + 0.03, 0.0)], rock);
            }
            // gugus kristal berkilau di kiri & kanan bawah
            for (i, (fx, hue)) in [(0.06f32, 0.78f32), (0.12, 0.54), (0.88, 0.54), (0.94, 0.82)].into_iter().enumerate() {
                let pulse = 0.75 + 0.25 * (secs * 1.2 + i as f32 * 1.3).sin();
                let cry = hsla(hue, 0.75, if dark { 0.65 } else { 0.55 }, 0.45 * pulse * k);
                c.glow(w, c.p(fx, 0.88), m * 0.08, Hsla { a: 0.22 * pulse * k, ..cry });
                poly(w, &[c.p(fx - 0.025, 1.0), c.p(fx - 0.01, 0.82), c.p(fx + 0.015, 0.84), c.p(fx + 0.028, 1.0)], vgrad(cry, clear(cry)));
            }
            c.ground(w, hsla(0.74, 0.35, if dark { 0.2 } else { 0.5 }, 0.18 * k), 0.1);
        }
        Scene::GlowwormCave => {
            c.sky(w, hsla(0.56, 0.6, if dark { 0.14 } else { 0.48 }, 0.26 * k), 0.75);
            // langit-langit gua bertabur titik bioluminesensi biru-toska
            let glow_c = hsla(0.5, 0.85, if dark { 0.72 } else { 0.52 }, 1.);
            for i in 0..70u32 {
                let fx = rnd(i, 431);
                let fy = rnd(i, 432).powf(1.4) * 0.26;
                let tw = 0.5 + 0.5 * (secs * (0.6 + rnd(i, 433)) + i as f32).sin();
                dot(w, c.p(fx, fy), 1.0 + rnd(i, 434) * 1.6, Hsla { a: 0.62 * tw * k, ..glow_c });
            }
            // dinding gua kiri & kanan
            let rock = hsla(0.58, 0.3, if dark { 0.22 } else { 0.42 }, 0.34 * k);
            c.hill(w, 0.03, 0.16, 0.25, rock);
            c.hill(w, 0.97, 0.16, 0.25, rock);
            c.wave(w, 0.9, 0.008, 10., 0.4, 0., hsla(0.52, 0.65, if dark { 0.42 } else { 0.52 }, 0.24 * k));
        }
        Scene::LavaCave => {
            c.sky(w, hsla(0.02, 0.55, if dark { 0.18 } else { 0.5 }, 0.22 * k), 0.65);
            let basalt = hsla(0.04, 0.2, if dark { 0.24 } else { 0.38 }, 0.38 * k);
            c.peak(w, 0.06, 0.14, 0.62, basalt, None);
            c.peak(w, 0.94, 0.14, 0.6, basalt, None);
            // pijar lava di bawah
            let lava = hsla(0.05, 0.92, if dark { 0.56 } else { 0.54 }, 0.32 * k);
            c.ground(w, lava, 0.16);
            c.glow(w, c.p(0.12, 0.94), m * 0.14, Hsla { a: 0.25 * k, ..lava });
            c.glow(w, c.p(0.88, 0.94), m * 0.14, Hsla { a: 0.25 * k, ..lava });
            c.rising(w, 28, 0.04, 0.06, 1.0, 1.8, hsla(0.08, 0.95, 0.68, 0.55 * k), 440);
        }
        Scene::DeepOcean => {
            let top = hsla(0.58, 0.7, if dark { 0.2 } else { 0.48 }, 0.26 * k);
            let bot = hsla(0.64, 0.72, if dark { 0.1 } else { 0.36 }, 0.3 * k);
            w.paint_quad(fill(c.b, vgrad(top, bot)));
            // ubur-ubur bercahaya di tepi kiri & kanan
            for (i, (fx, base_y, hue)) in [(0.09f32, 0.38f32, 0.85f32), (0.9, 0.48, 0.52)].into_iter().enumerate() {
                let fy = base_y + 0.03 * (secs * 0.7 + i as f32 * 2.).sin();
                let pt = c.p(fx, fy);
                let col = hsla(hue, 0.8, if dark { 0.72 } else { 0.58 }, 0.48 * k);
                c.glow(w, pt, m * 0.08, Hsla { a: 0.22 * k, ..col });
                ellipse(w, pt, m * 0.032, m * 0.022, col);
                for t in -2..=2 {
                    let mut pb = PathBuilder::stroke(px(1.5));
                    pb.move_to(point(pt.x + px(t as f32 * 5.), pt.y + px(m * 0.015)));
                    pb.curve_to(point(pt.x + px(t as f32 * 6. + 5. * (secs + t as f32).sin()), pt.y + px(m * 0.075)), point(pt.x + px(t as f32 * 4.), pt.y + px(m * 0.045)));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, Hsla { a: col.a * 0.75, ..col });
                    }
                }
            }
            c.rising(w, 30, 0.02, 0.04, 1.0, 1.8, hsla(0.52, 0.8, 0.8, 0.42 * k), 445);
        }
        Scene::OpenSea => {
            c.sky(w, hsla(0.56, 0.65, if dark { 0.26 } else { 0.68 }, 0.22 * k), 0.55);
            c.cloud(w, 0.16, 0.14, bw * 0.11, bh * 0.045, hsla(0.56, 0.2, 0.95, 0.22 * k));
            c.cloud(w, 0.84, 0.12, bw * 0.12, bh * 0.05, hsla(0.56, 0.2, 0.95, 0.22 * k));
            for l in 0..4 {
                let lf = l as f32;
                let col = hsla(0.56 + lf * 0.015, 0.6, if dark { 0.34 - lf * 0.04 } else { 0.54 - lf * 0.05 }, (0.14 + lf * 0.04) * k);
                c.wave(w, 0.72 + lf * 0.06, 0.012, 10. + lf * 3., 0.5 + lf * 0.18, lf * 1.4, col);
            }
        }
        Scene::KelpForest => {
            let top = hsla(0.47, 0.65, if dark { 0.26 } else { 0.55 }, 0.24 * k);
            let bot = hsla(0.53, 0.65, if dark { 0.14 } else { 0.42 }, 0.28 * k);
            w.paint_quad(fill(c.b, vgrad(top, bot)));
            c.rays(w, 0.1, 4, 0.22, hsla(0.45, 0.65, 0.85, 0.07 * k));
            let kelp = hsla(0.36, 0.55, if dark { 0.42 } else { 0.38 }, 0.42 * k);
            for (i, fx) in [0.04f32, 0.09, 0.15, 0.85, 0.91, 0.96].into_iter().enumerate() {
                let hgt = 0.42 + rnd(i as u32, 451) * 0.22;
                let mut pb = PathBuilder::stroke(px(4.));
                pb.move_to(c.p(fx, 1.0));
                for s in 1..=10 {
                    let sf = s as f32 / 10.;
                    pb.line_to(c.p(fx + 0.018 * sf * (secs * 1.0 + sf * 5. + i as f32).sin(), 1.0 - hgt * sf));
                }
                if let Ok(path) = pb.build() {
                    w.paint_path(path, kelp);
                }
            }
            c.rising(w, 22, 0.03, 0.05, 1.2, 2.2, hsla(0.5, 0.5, 0.92, 0.4 * k), 455);
        }
        Scene::ArcticIce => {
            c.sky(w, hsla(0.56, 0.5, if dark { 0.26 } else { 0.72 }, 0.22 * k), 0.6);
            let ice = hsla(0.54, 0.45, if dark { 0.78 } else { 0.92 }, if dark { 0.28 * k } else { 0.55 });
            let shade = hsla(0.56, 0.5, if dark { 0.52 } else { 0.68 }, 0.3 * k);
            // gunung es tajam di tepi kiri & kanan
            poly(w, &[c.p(-0.02, 0.92), c.p(0.06, 0.64), c.p(0.14, 0.74), c.p(0.2, 0.92)], vgrad(ice, shade));
            poly(w, &[c.p(0.8, 0.92), c.p(0.88, 0.66), c.p(0.95, 0.58), c.p(1.02, 0.92)], vgrad(ice, shade));
            c.wave(w, 0.88, 0.008, 12., 0.4, 0., hsla(0.58, 0.55, if dark { 0.35 } else { 0.58 }, 0.26 * k));
            c.falling(w, 34, 0.04, 0.05, 1.0, 1.6, 0.02, hsla(0.55, 0.2, 0.96, 0.45 * k), 460);
        }
        Scene::Glacier => {
            c.sky(w, hsla(0.55, 0.55, if dark { 0.28 } else { 0.75 }, 0.22 * k), 0.62);
            let sun = hsla(0.13, 0.5, if dark { 0.88 } else { 0.76 }, 0.45 * k);
            c.sun_orb(w, 0.14, 0.16, m * 0.04, sun);
            let top = hsla(0.53, 0.55, if dark { 0.72 } else { 0.88 }, 0.34 * k);
            let mid = hsla(0.56, 0.6, if dark { 0.46 } else { 0.64 }, 0.28 * k);
            poly(w, &[c.p(0.0, 1.0), c.p(0.0, 0.55), c.p(0.12, 0.62), c.p(0.22, 0.86), c.p(0.22, 1.0)], vgrad(top, mid));
            poly(w, &[c.p(0.78, 1.0), c.p(0.78, 0.84), c.p(0.89, 0.58), c.p(1.0, 0.5), c.p(1.0, 1.0)], vgrad(top, mid));
            c.ground(w, hsla(0.56, 0.5, if dark { 0.34 } else { 0.62 }, 0.2 * k), 0.12);
        }
        Scene::DesertDunes => {
            c.sky(w, hsla(0.1, 0.65, if dark { 0.28 } else { 0.72 }, 0.22 * k), 0.58);
            let sun = hsla(0.1, 0.92, if dark { 0.68 } else { 0.58 }, 0.52 * k);
            c.sun_orb(w, 0.85, 0.16, m * 0.055, sun);
            // bukit pasir melengkung berlapis
            let dune1 = hsla(0.09, 0.58, if dark { 0.46 } else { 0.68 }, 0.24 * k);
            let dune2 = hsla(0.08, 0.62, if dark { 0.38 } else { 0.6 }, 0.28 * k);
            c.hill(w, 0.12, 0.32, 0.16, dune1);
            c.hill(w, 0.88, 0.34, 0.18, dune2);
            // kaktus kecil di tepi kiri
            let cac = hsla(0.34, 0.45, if dark { 0.38 } else { 0.38 }, 0.42 * k);
            let mut pb = PathBuilder::stroke(px(5.));
            pb.move_to(c.p(0.08, 0.94));
            pb.line_to(c.p(0.08, 0.8));
            pb.move_to(c.p(0.08, 0.87));
            pb.line_to(c.p(0.055, 0.87));
            pb.line_to(c.p(0.055, 0.83));
            pb.move_to(c.p(0.08, 0.85));
            pb.line_to(c.p(0.105, 0.85));
            pb.line_to(c.p(0.105, 0.81));
            if let Ok(path) = pb.build() {
                w.paint_path(path, cac);
            }
            // butir pasir tertiup angin halus
            c.falling(w, 24, 0.02, 0.03, 0.9, 1.2, 0.04, hsla(0.1, 0.6, 0.78, 0.38 * k), 470);
            c.ground(w, dune2, 0.1);
        }
        Scene::Oasis => {
            c.sky(w, hsla(0.07, 0.6, if dark { 0.26 } else { 0.7 }, 0.22 * k), 0.6);
            c.stars(w, 25, 0.35, 0.35, 475);
            c.crescent(w, 0.14, 0.15, m * 0.038, hsla(0.13, 0.6, 0.86, 0.68 * k));
            let trunk = hsla(0.08, 0.38, if dark { 0.4 } else { 0.42 }, 0.42 * k);
            let frond = hsla(0.34, 0.5, if dark { 0.42 } else { 0.38 }, 0.42 * k);
            c.palm(w, 0.93, -0.05, 0.4, trunk, frond);
            c.palm(w, 0.06, 0.04, 0.32, trunk, frond);
            // kolam biru di bawah
            c.wave(w, 0.89, 0.007, 14., 0.5, 0., hsla(0.54, 0.65, if dark { 0.42 } else { 0.55 }, 0.28 * k));
            c.ground(w, hsla(0.1, 0.52, if dark { 0.45 } else { 0.7 }, 0.2 * k), 0.07);
        }
        Scene::Savanna => {
            c.sky(w, hsla(0.08, 0.72, if dark { 0.3 } else { 0.72 }, 0.22 * k), 0.62);
            let sun = hsla(0.09, 0.92, 0.6, 0.52 * k);
            c.sun_orb(w, 0.14, 0.22, m * 0.06, sun);
            // pohon akasia datar khas sabana di tepi kanan
            let aca = hsla(0.07, 0.35, if dark { 0.28 } else { 0.36 }, 0.42 * k);
            let mut pb = PathBuilder::stroke(px(5.));
            pb.move_to(c.p(0.9, 0.98));
            pb.curve_to(c.p(0.88, 0.72), c.p(0.91, 0.84));
            if let Ok(path) = pb.build() {
                w.paint_path(path, aca);
            }
            ellipse(w, c.p(0.87, 0.71), bw * 0.09, bh * 0.025, aca);
            ellipse(w, c.p(0.93, 0.74), bw * 0.06, bh * 0.02, aca);
            c.bird(w, 0.74 + 0.02 * (secs * 0.3).sin(), 0.25, 6.5, 0.35 + 0.25 * (secs * 3.).sin(), aca);
            c.ground(w, hsla(0.1, 0.58, if dark { 0.34 } else { 0.6 }, 0.2 * k), 0.12);
        }
        Scene::Meadow => {
            c.sky(w, hsla(0.55, 0.65, if dark { 0.3 } else { 0.75 }, 0.2 * k), 0.55);
            c.cloud(w, 0.18 + 0.02 * (secs * 0.18).sin(), 0.13, bw * 0.11, bh * 0.045, hsla(0.55, 0.15, 0.96, 0.24 * k));
            c.cloud(w, 0.82 - 0.02 * (secs * 0.15).sin(), 0.16, bw * 0.1, bh * 0.042, hsla(0.55, 0.15, 0.96, 0.24 * k));
            let hill = hsla(0.33, 0.52, if dark { 0.34 } else { 0.55 }, 0.26 * k);
            c.hill(w, 0.1, 0.28, 0.15, hill);
            c.hill(w, 0.9, 0.28, 0.16, hill);
            for i in 0..10u32 {
                let fx = if i < 5 { 0.03 + i as f32 * 0.036 } else { 0.82 + (i - 5) as f32 * 0.036 };
                dot(w, c.p(fx, 0.91 + rnd(i, 481) * 0.06), 3.2, hsla([0.13, 0.95, 0.0, 0.78, 0.55][i as usize % 5], 0.8, 0.68, 0.55 * k));
            }
            c.butterfly_small(w, 0.12 + 0.03 * (secs * 0.5).sin(), 0.76, 6., 0.5, hsla(0.13, 0.9, 0.65, 0.55 * k));
            c.ground(w, hill, 0.1);
        }
        Scene::Lavender => {
            c.sky(w, hsla(0.76, 0.55, if dark { 0.28 } else { 0.74 }, 0.22 * k), 0.58);
            let lav1 = hsla(0.76, 0.62, if dark { 0.55 } else { 0.58 }, 0.45 * k);
            let lav2 = hsla(0.79, 0.58, if dark { 0.64 } else { 0.66 }, 0.4 * k);
            let stem = hsla(0.36, 0.4, if dark { 0.38 } else { 0.38 }, 0.4 * k);
            for i in 0..16u32 {
                let fx = if i < 8 { 0.02 + i as f32 * 0.024 } else { 0.8 + (i - 8) as f32 * 0.024 };
                let sway = 0.008 * (secs * 1.1 + i as f32 * 0.6).sin();
                let h = 0.12 + rnd(i, 491) * 0.08;
                let mut pb = PathBuilder::stroke(px(2.));
                pb.move_to(c.p(fx, 1.0));
                pb.line_to(c.p(fx + sway, 1.0 - h));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, stem);
                }
                for b in 0..3 {
                    dot(w, c.p(fx + sway * (1. - b as f32 * 0.18), 1.0 - h + b as f32 * 0.018), 3.2, if i % 2 == 0 { lav1 } else { lav2 });
                }
            }
            c.rising(w, 18, 0.02, 0.03, 1.0, 1.5, hsla(0.78, 0.65, 0.8, 0.42 * k), 495);
            c.ground(w, hsla(0.76, 0.48, if dark { 0.3 } else { 0.62 }, 0.18 * k), 0.1);
        }
        Scene::Sunflower => {
            c.sky(w, hsla(0.55, 0.72, if dark { 0.3 } else { 0.72 }, 0.22 * k), 0.56);
            c.sun_orb(w, 0.86, 0.15, m * 0.048, hsla(0.13, 0.92, 0.62, 0.5 * k));
            let stem = hsla(0.34, 0.5, if dark { 0.4 } else { 0.38 }, 0.45 * k);
            let pet = hsla(0.13, 0.92, if dark { 0.62 } else { 0.56 }, 0.58 * k);
            let ctr = hsla(0.07, 0.55, if dark { 0.26 } else { 0.3 }, 0.65 * k);
            for (i, (fx, h)) in [(0.07f32, 0.22f32), (0.14, 0.16), (0.87, 0.18), (0.94, 0.23)].into_iter().enumerate() {
                let sway = 0.006 * (secs * 0.9 + i as f32).sin();
                let top = c.p(fx + sway, 1.0 - h);
                let mut pb = PathBuilder::stroke(px(3.5));
                pb.move_to(c.p(fx, 1.0));
                pb.line_to(top);
                if let Ok(path) = pb.build() {
                    w.paint_path(path, stem);
                }
                for a_i in 0..10 {
                    let a = a_i as f32 * std::f32::consts::TAU / 10.;
                    ellipse(w, point(top.x + px(a.cos() * 12.), top.y + px(a.sin() * 12.)), 5., 3., pet);
                }
                dot(w, top, 7.5, ctr);
            }
            c.ground(w, hsla(0.32, 0.48, if dark { 0.28 } else { 0.55 }, 0.18 * k), 0.1);
        }
        Scene::Waterfall => {
            c.sky(w, hsla(0.52, 0.55, if dark { 0.26 } else { 0.7 }, 0.2 * k), 0.58);
            let cliff = hsla(0.4, 0.22, if dark { 0.32 } else { 0.42 }, 0.38 * k);
            // tebing & aliran air terjun di tepi kanan
            poly(w, &[c.p(0.82, 1.0), c.p(0.84, 0.34), c.p(1.0, 0.3), c.p(1.0, 1.0)], vgrad(cliff, clear(cliff)));
            let fall = hsla(0.54, 0.6, if dark { 0.78 } else { 0.85 }, 0.36 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.88, 0.34), size(px(bw * 0.065), px(bh * 0.58))), vgrad(fall, Hsla { a: fall.a * 0.4, ..fall })));
            let mut pb = PathBuilder::stroke(px(1.5));
            for i in 0..14u32 {
                let fy = 0.35 + (rnd(i, 501) + secs * 0.45) % 0.55;
                let fx = 0.885 + rnd(i, 502) * 0.055;
                pb.move_to(c.p(fx, fy));
                pb.line_to(c.p(fx, (fy + 0.06).min(0.92)));
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, hsla(0.54, 0.35, 0.96, 0.5 * k));
            }
            // kabut air naik di kaki air terjun
            c.cloud(w, 0.91, 0.91 + 0.01 * (secs * 1.2).sin(), bw * 0.09, bh * 0.04, hsla(0.54, 0.3, 0.95, 0.26 * k));
            c.pine(w, 0.07, 0.24, hsla(0.38, 0.42, if dark { 0.34 } else { 0.4 }, 0.34 * k));
            c.wave(w, 0.9, 0.008, 14., 0.6, 0., hsla(0.53, 0.6, if dark { 0.4 } else { 0.55 }, 0.24 * k));
        }
        Scene::MountainLake => {
            c.sky(w, hsla(0.57, 0.55, if dark { 0.26 } else { 0.72 }, 0.2 * k), 0.58);
            let rock = hsla(0.6, 0.28, if dark { 0.38 } else { 0.48 }, 0.3 * k);
            let snow = hsla(0.58, 0.2, if dark { 0.9 } else { 0.98 }, if dark { 0.34 * k } else { 0.75 });
            c.peak(w, 0.1, 0.18, 0.56, rock, Some(snow));
            c.peak(w, 0.9, 0.2, 0.52, rock, Some(snow));
            c.wave(w, 0.86, 0.006, 16., 0.35, 0., hsla(0.56, 0.55, if dark { 0.36 } else { 0.56 }, 0.24 * k));
            c.wave(w, 0.92, 0.005, 12., 0.45, 1.8, hsla(0.58, 0.5, if dark { 0.3 } else { 0.5 }, 0.22 * k));
        }
        Scene::Volcano => {
            c.sky(w, hsla(0.04, 0.45, if dark { 0.22 } else { 0.6 }, 0.2 * k), 0.6);
            let rock = hsla(0.04, 0.22, if dark { 0.3 } else { 0.4 }, 0.36 * k);
            c.peak(w, 0.88, 0.22, 0.56, rock, None);
            let glow_c = hsla(0.05, 0.92, 0.58, (0.38 + 0.08 * (secs * 1.4).sin()) * k);
            c.glow(w, c.p(0.88, 0.56), m * 0.11, glow_c);
            // kepulan asap naik pelan dari kawah
            let smoke = hsla(0.05, 0.15, if dark { 0.6 } else { 0.52 }, 0.2 * k);
            for i in 0..5u32 {
                let ph = (secs * 0.08 + i as f32 * 0.2) % 1.0;
                c.cloud(w, 0.88 - ph * 0.07, 0.55 - ph * 0.34, bw * (0.03 + ph * 0.05), bh * (0.02 + ph * 0.025), Hsla { a: smoke.a * (1. - ph), ..smoke });
            }
            c.ground(w, hsla(0.05, 0.35, if dark { 0.22 } else { 0.48 }, 0.16 * k), 0.09);
        }
        Scene::Canyon => {
            c.sky(w, hsla(0.09, 0.62, if dark { 0.28 } else { 0.72 }, 0.22 * k), 0.58);
            c.sun_orb(w, 0.85, 0.16, m * 0.05, hsla(0.09, 0.9, 0.62, 0.48 * k));
            let c1 = hsla(0.04, 0.58, if dark { 0.42 } else { 0.52 }, 0.34 * k);
            let c2 = hsla(0.03, 0.55, if dark { 0.3 } else { 0.42 }, 0.38 * k);
            poly(w, &[c.p(0.0, 1.0), c.p(0.0, 0.46), c.p(0.11, 0.48), c.p(0.14, 0.68), c.p(0.2, 0.72), c.p(0.24, 1.0)], vgrad(c1, c2));
            poly(w, &[c.p(0.76, 1.0), c.p(0.82, 0.7), c.p(0.87, 0.66), c.p(0.9, 0.44), c.p(1.0, 0.44), c.p(1.0, 1.0)], vgrad(c1, c2));
            c.ground(w, c2, 0.1);
        }
        Scene::Mangrove => {
            c.sky(w, hsla(0.46, 0.45, if dark { 0.24 } else { 0.68 }, 0.2 * k), 0.58);
            let root_c = hsla(0.08, 0.35, if dark { 0.38 } else { 0.38 }, 0.42 * k);
            let can = hsla(0.36, 0.48, if dark { 0.36 } else { 0.4 }, 0.38 * k);
            for (fx, dir) in [(0.08f32, 1.0f32), (0.92, -1.0)] {
                c.tree(w, fx, 0.32, root_c, can, if dir > 0. { 510 } else { 511 });
                // akar tunjang bakau melengkung ke air
                for r in 0..4 {
                    let mut pb = PathBuilder::stroke(px(2.5));
                    pb.move_to(c.p(fx, 0.84));
                    pb.curve_to(c.p(fx + dir * (0.02 + r as f32 * 0.025), 0.98), c.p(fx + dir * (0.015 + r as f32 * 0.015), 0.88));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, root_c);
                    }
                }
            }
            c.fireflies(w, 14, 0.6, 0.88, hsla(0.18, 0.85, 0.72, 0.52 * k), 515);
            c.wave(w, 0.91, 0.006, 14., 0.35, 0., hsla(0.48, 0.45, if dark { 0.32 } else { 0.5 }, 0.24 * k));
        }
        Scene::RiceTerrace => {
            c.sky(w, hsla(0.52, 0.6, if dark { 0.28 } else { 0.72 }, 0.2 * k), 0.55);
            c.sun_orb(w, 0.14, 0.16, m * 0.046, hsla(0.12, 0.9, 0.65, 0.46 * k));
            // undakan sawah melengkung di kiri & kanan bawah
            for l in 0..4 {
                let lf = l as f32;
                let col = hsla(0.28 + lf * 0.02, 0.52, if dark { 0.38 - lf * 0.04 } else { 0.54 - lf * 0.04 }, (0.2 + lf * 0.04) * k);
                c.hill(w, 0.06, 0.28 - lf * 0.02, 0.22 - lf * 0.04, col);
                c.hill(w, 0.94, 0.28 - lf * 0.02, 0.22 - lf * 0.04, col);
            }
            for i in 0..3u32 {
                c.bird(w, 0.76 + i as f32 * 0.04 + 0.015 * (secs * 0.5).sin(), 0.22 + i as f32 * 0.025, 5.5, 0.3 + 0.3 * (secs * 4. + i as f32).sin(), hsla(0.3, 0.25, if dark { 0.8 } else { 0.3 }, 0.45 * k));
            }
            c.ground(w, hsla(0.3, 0.5, if dark { 0.28 } else { 0.54 }, 0.16 * k), 0.08);
        }
        Scene::TropicalIsland => {
            c.sky(w, hsla(0.54, 0.72, if dark { 0.3 } else { 0.72 }, 0.22 * k), 0.55);
            c.sun_orb(w, 0.86, 0.15, m * 0.048, hsla(0.13, 0.95, 0.64, 0.5 * k));
            let sand = hsla(0.11, 0.55, if dark { 0.56 } else { 0.74 }, 0.3 * k);
            c.hill(w, 0.08, 0.18, 0.1, sand);
            c.hill(w, 0.92, 0.16, 0.09, sand);
            c.palm(w, 0.07, 0.04, 0.34, hsla(0.08, 0.38, 0.42, 0.42 * k), hsla(0.35, 0.5, 0.42, 0.42 * k));
            // perahu layar kecil bergerak pelan di tepi kanan
            let bx = 0.76 + 0.06 * (secs * 0.22).sin();
            let by = 0.84 + 0.005 * (secs * 1.4).sin();
            poly(w, &[c.p(bx - 0.025, by), c.p(bx + 0.025, by), c.p(bx + 0.016, by + 0.02), c.p(bx - 0.016, by + 0.02)], hsla(0.07, 0.45, 0.4, 0.5 * k));
            poly(w, &[c.p(bx, by - 0.055), c.p(bx + 0.02, by - 0.005), c.p(bx, by - 0.005)], hsla(0.0, 0.0, 0.96, 0.55 * k));
            c.wave(w, 0.85, 0.009, 14., 0.55, 0., hsla(0.5, 0.7, if dark { 0.42 } else { 0.58 }, 0.24 * k));
            c.wave(w, 0.91, 0.008, 12., 0.65, 1.5, hsla(0.53, 0.65, if dark { 0.36 } else { 0.52 }, 0.26 * k));
        }
        _ => return false,
    }
    true
}
