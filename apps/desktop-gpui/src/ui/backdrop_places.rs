//! Adegan latar kategori Tempat, Arsitektur & Ruang Sehari-hari (25 adegan baru).
use super::{clear, dot, ellipse, poly, rnd, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::Village => {
            c.sky(w, hsla(0.55, 0.58, if dark { 0.28 } else { 0.72 }, 0.2 * k), 0.58);
            c.sun_orb(w, 0.14, 0.18, m * 0.045, hsla(0.11, 0.9, 0.65, 0.48 * k));
            let hill = hsla(0.35, 0.42, if dark { 0.3 } else { 0.52 }, 0.24 * k);
            c.hill(w, 0.1, 0.28, 0.14, hill);
            c.hill(w, 0.9, 0.3, 0.16, hill);
            // rumah kampung beratap genteng di tepi kiri & kanan bawah
            let wall = hsla(0.09, 0.3, if dark { 0.42 } else { 0.75 }, 0.34 * k);
            let roof = hsla(0.04, 0.6, if dark { 0.42 } else { 0.48 }, 0.44 * k);
            for (fx, w_f, h_f) in [(0.05f32, 0.1f32, 0.11f32), (0.85, 0.11, 0.12)] {
                w.paint_quad(fill(Bounds::new(c.p(fx, 1. - h_f), size(px(bw * w_f), px(bh * h_f))), vgrad(wall, clear(wall))));
                poly(w, &[c.p(fx - 0.015, 1. - h_f), c.p(fx + w_f * 0.5, 1. - h_f - 0.07), c.p(fx + w_f + 0.015, 1. - h_f)], roof);
                w.paint_quad(fill(Bounds::new(c.p(fx + w_f * 0.35, 1. - h_f * 0.65), size(px(bw * 0.022), px(bh * 0.03))), hsla(0.12, 0.8, 0.7, 0.5 * k)).corner_radii(px(1.)));
            }
            // kepulan asap dapur tipis naik di kanan
            let smoke = hsla(0.55, 0.1, if dark { 0.75 } else { 0.65 }, 0.2 * k);
            for i in 0..4u32 {
                let ph = (secs * 0.1 + i as f32 * 0.25) % 1.0;
                c.cloud(w, 0.92 + ph * 0.02, 0.8 - ph * 0.2, 10. + ph * 14., 6. + ph * 7., Hsla { a: smoke.a * (1. - ph), ..smoke });
            }
            c.ground(w, hill, 0.09);
        }
        Scene::KampungNight => {
            c.sky(w, hsla(0.63, 0.52, if dark { 0.16 } else { 0.5 }, 0.24 * k), 0.72);
            c.stars(w, 60, 0.55, 0.5, 700);
            c.crescent(w, 0.86, 0.14, m * 0.038, hsla(0.13, 0.5, 0.88, 0.7 * k));
            // pos ronda hangat di tepi kiri bawah + rumah di kanan
            let wood = hsla(0.07, 0.4, if dark { 0.36 } else { 0.42 }, 0.42 * k);
            poly(w, &[c.p(0.03, 0.84), c.p(0.1, 0.77), c.p(0.17, 0.84)], wood);
            w.paint_quad(fill(Bounds::new(c.p(0.05, 0.84), size(px(4.), px(bh * 0.16))), wood));
            w.paint_quad(fill(Bounds::new(c.p(0.145, 0.84), size(px(4.), px(bh * 0.16))), wood));
            let lamp = c.p(0.1, 0.86);
            let warm = hsla(0.1, 0.92, 0.65, (0.45 + 0.06 * (secs * 1.4).sin()) * k);
            c.glow(w, lamp, m * 0.14, warm);
            dot(w, lamp, 4., warm);
            c.pine(w, 0.93, 0.26, hsla(0.4, 0.35, if dark { 0.26 } else { 0.38 }, 0.36 * k));
            c.fireflies(w, 22, 0.5, 0.92, hsla(0.17, 0.88, 0.72, 0.58 * k), 705);
            c.ground(w, hsla(0.42, 0.35, if dark { 0.16 } else { 0.45 }, 0.16 * k), 0.09);
        }
        Scene::Classroom => {
            c.sky(w, hsla(0.12, 0.28, if dark { 0.2 } else { 0.75 }, 0.18 * k), 0.6);
            // papan tulis hijau di tepi kiri atas
            let board = hsla(0.41, 0.42, if dark { 0.24 } else { 0.32 }, 0.36 * k);
            let frame = hsla(0.08, 0.4, if dark { 0.45 } else { 0.48 }, 0.45 * k);
            let bb = Bounds::new(c.p(0.03, 0.1), size(px(bw * 0.17), px(bh * 0.24)));
            w.paint_quad(fill(bb, board).corner_radii(px(4.)).border_widths(px(3.)).border_color(frame));
            // garis kapur tipis
            for i in 0..3 {
                w.paint_quad(fill(Bounds::new(c.p(0.05, 0.15 + i as f32 * 0.04), size(px(bw * (0.09 - i as f32 * 0.015)), px(2.))), hsla(0., 0., 0.92, 0.35 * k)));
            }
            // jendela kelas cerah di kanan atas
            c.window_box(w, 0.81, 0.08, 0.15, 0.3, hsla(0.55, 0.65, if dark { 0.35 } else { 0.75 }, 0.38 * k), hsla(0.55, 0.5, if dark { 0.45 } else { 0.88 }, 0.25 * k), frame, hsla(0.1, 0.25, 0.85, 0.2 * k));
            c.rays(w, 0.75, 2, 0.08, hsla(0.13, 0.7, 0.85, 0.06 * k));
            c.rising(w, 16, 0.01, 0.015, 0.8, 1.2, hsla(0.13, 0.5, 0.88, 0.35 * k), 710);
            c.ground(w, hsla(0.08, 0.32, if dark { 0.28 } else { 0.62 }, 0.18 * k), 0.1);
        }
        Scene::SchoolYard => {
            c.sky(w, hsla(0.56, 0.65, if dark { 0.28 } else { 0.74 }, 0.2 * k), 0.58);
            c.cloud(w, 0.2 + 0.02 * (secs * 0.2).sin(), 0.12, bw * 0.11, bh * 0.045, hsla(0.55, 0.15, 0.96, 0.22 * k));
            c.tree(w, 0.07, 0.36, hsla(0.07, 0.35, 0.38, 0.42 * k), hsla(0.34, 0.5, if dark { 0.4 } else { 0.42 }, 0.36 * k), 715);
            c.flag_wave(w, 0.86, 0.16, 0.1, 0.065, hsla(0.0, 0.8, 0.52, 0.48 * k), hsla(0.0, 0.0, 0.96, if dark { 0.45 * k } else { 0.68 }), hsla(0.0, 0.0, 0.6, 0.42 * k));
            // bangku taman di kanan bawah
            let bench = hsla(0.07, 0.42, if dark { 0.38 } else { 0.45 }, 0.4 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.84, 0.91), size(px(bw * 0.12), px(5.))), bench).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(c.p(0.84, 0.94), size(px(bw * 0.12), px(4.))), bench).corner_radii(px(2.)));
            c.ground(w, hsla(0.34, 0.42, if dark { 0.26 } else { 0.55 }, 0.16 * k), 0.09);
        }
        Scene::Library => {
            c.sky(w, hsla(0.07, 0.3, if dark { 0.18 } else { 0.68 }, 0.22 * k), 0.68);
            let wood = hsla(0.07, 0.38, if dark { 0.34 } else { 0.42 }, 0.42 * k);
            // rak buku bertingkat di tepi kiri & kanan
            for (sx, off) in [(0.02f32, 0u32), (0.83, 40)] {
                for row in 0..3u32 {
                    let ry = 0.24 + row as f32 * 0.24;
                    w.paint_quad(fill(Bounds::new(c.p(sx, ry), size(px(bw * 0.15), px(4.))), wood).corner_radii(px(2.)));
                    let mut bx = sx + 0.006;
                    for i in 0..6u32 {
                        let sd = off + row * 10 + i;
                        let bwid = 0.014 + rnd(sd, 721) * 0.008;
                        let bht = 0.065 + rnd(sd, 722) * 0.045;
                        let col = hsla(rnd(sd, 723), 0.42, if dark { 0.46 } else { 0.5 }, 0.4 * k);
                        w.paint_quad(fill(Bounds::new(c.p(bx, ry - bht), size(px(bw * bwid), px(bh * bht))), col).corner_radii(px(1.5)));
                        bx += bwid + 0.003;
                    }
                }
            }
            // lampu baca hijau klasik di kiri bawah
            let lp = c.p(0.11, 0.84);
            let warm = hsla(0.11, 0.9, 0.68, (0.38 + 0.05 * (secs * 1.2).sin()) * k);
            c.glow(w, lp, m * 0.18, warm);
            poly(w, &[c.p(0.08, 0.82), c.p(0.14, 0.82), c.p(0.155, 0.86), c.p(0.065, 0.86)], hsla(0.39, 0.55, if dark { 0.4 } else { 0.38 }, 0.58 * k));
            c.ground(w, wood, 0.09);
        }
        Scene::Cafe => {
            c.sky(w, hsla(0.07, 0.35, if dark { 0.18 } else { 0.72 }, 0.22 * k), 0.66);
            // lampu gantung Edison di sudut kiri & kanan atas
            let warm = hsla(0.1, 0.92, 0.66, 1.);
            let cord = hsla(0.07, 0.25, if dark { 0.45 } else { 0.38 }, 0.45 * k);
            for (i, (fx, fy)) in [(0.1f32, 0.16f32), (0.18, 0.11), (0.82, 0.11), (0.9, 0.17)].into_iter().enumerate() {
                let sw = 0.004 * (secs * 0.7 + i as f32).sin();
                let pt = c.p(fx + sw, fy);
                let mut pb = PathBuilder::stroke(px(1.5));
                pb.move_to(c.p(fx, 0.));
                pb.line_to(pt);
                if let Ok(path) = pb.build() {
                    w.paint_path(path, cord);
                }
                c.glow(w, pt, m * 0.1, Hsla { a: 0.28 * k, ..warm });
                ellipse(w, pt, 5., 7., Hsla { a: 0.72 * k, ..warm });
            }
            // cangkir kopi & uap halus naik di kanan bawah
            let cup = hsla(0.08, 0.3, if dark { 0.78 } else { 0.42 }, 0.45 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.88, 0.88), size(px(26.), px(22.))), cup).corner_radii(px(4.)));
            let steam = hsla(0.1, 0.25, if dark { 0.9 } else { 0.5 }, 0.32 * k);
            for s in 0..3 {
                let mut pb = PathBuilder::stroke(px(1.8));
                let sx = 0.89 + s as f32 * 0.012;
                pb.move_to(c.p(sx, 0.86));
                pb.curve_to(c.p(sx + 0.008 * (secs * 1.4 + s as f32).sin(), 0.77), c.p(sx - 0.008 * (secs * 1.4 + s as f32).cos(), 0.81));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, steam);
                }
            }
            c.ground(w, hsla(0.07, 0.4, if dark { 0.24 } else { 0.56 }, 0.2 * k), 0.1);
        }
        Scene::BedroomDay => {
            c.sky(w, hsla(0.11, 0.45, if dark { 0.24 } else { 0.78 }, 0.18 * k), 0.6);
            let frame = hsla(0.08, 0.25, if dark { 0.55 } else { 0.52 }, 0.42 * k);
            let cur = hsla(0.55, 0.45, if dark { 0.58 } else { 0.78 }, 0.25 * k);
            c.window_box(w, 0.8, 0.07, 0.16, 0.32, hsla(0.55, 0.7, if dark { 0.38 } else { 0.72 }, 0.42 * k), hsla(0.13, 0.65, if dark { 0.48 } else { 0.86 }, 0.32 * k), frame, cur);
            c.rays(w, 0.72, 3, 0.07, hsla(0.13, 0.78, 0.85, 0.07 * k));
            // poster & tanaman gantung di kiri
            let pot = c.p(0.09, 0.22);
            let mut pb = PathBuilder::stroke(px(1.5));
            pb.move_to(c.p(0.09, 0.));
            pb.line_to(pot);
            if let Ok(path) = pb.build() {
                w.paint_path(path, frame);
            }
            ellipse(w, pot, 14., 10., hsla(0.05, 0.45, 0.52, 0.45 * k));
            for j in -2..=2 {
                let sw = 4. * (secs * 0.9 + j as f32).sin();
                let mut pb = PathBuilder::stroke(px(3.));
                pb.move_to(pot);
                pb.curve_to(point(pot.x + px(j as f32 * 9. + sw), pot.y + px(32.)), point(pot.x + px(j as f32 * 6.), pot.y + px(16.)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, hsla(0.35, 0.5, 0.45, 0.45 * k));
                }
            }
            c.ground(w, hsla(0.09, 0.35, if dark { 0.28 } else { 0.66 }, 0.16 * k), 0.1);
        }
        Scene::StudyDesk => {
            c.sky(w, hsla(0.6, 0.22, if dark { 0.18 } else { 0.72 }, 0.2 * k), 0.65);
            // lampu arsitek di kiri
            let metal = hsla(0.6, 0.15, if dark { 0.5 } else { 0.42 }, 0.45 * k);
            let mut pb = PathBuilder::stroke(px(3.));
            pb.move_to(c.p(0.05, 0.94));
            pb.line_to(c.p(0.04, 0.7));
            pb.line_to(c.p(0.11, 0.56));
            if let Ok(path) = pb.build() {
                w.paint_path(path, metal);
            }
            let bulb = c.p(0.12, 0.59);
            c.glow(w, bulb, m * 0.22, hsla(0.11, 0.88, 0.68, (0.4 + 0.04 * (secs * 1.1).sin()) * k));
            poly(w, &[c.p(0.09, 0.54), c.p(0.14, 0.56), c.p(0.13, 0.61), c.p(0.08, 0.59)], metal);
            // jam dinding & catatan tempel di kanan atas
            let clk = c.p(0.9, 0.15);
            let cr = m * 0.042;
            let cb = Bounds::new(point(clk.x - px(cr), clk.y - px(cr)), size(px(cr * 2.), px(cr * 2.)));
            w.paint_quad(fill(cb, hsla(0., 0., if dark { 0.24 } else { 0.92 }, 0.38 * k)).corner_radii(px(cr)).border_widths(px(2.)).border_color(metal));
            let sec_a = secs * 0.6;
            let mut pb = PathBuilder::stroke(px(1.5));
            pb.move_to(clk);
            pb.line_to(point(clk.x + px(sec_a.cos() * cr * 0.65), clk.y + px(sec_a.sin() * cr * 0.65)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, metal);
            }
            for (i, (fx, fy, hue)) in [(0.84f32, 0.28f32, 0.14f32), (0.9, 0.3, 0.54), (0.87, 0.36, 0.95)].into_iter().enumerate() {
                w.paint_quad(fill(Bounds::new(c.p(fx, fy), size(px(20.), px(20.))), hsla(hue, 0.7, if dark { 0.62 } else { 0.72 }, (0.36 + i as f32 * 0.04) * k)).corner_radii(px(2.)));
            }
            c.ground(w, hsla(0.08, 0.32, if dark { 0.26 } else { 0.58 }, 0.2 * k), 0.1);
        }
        Scene::Rooftop => {
            c.sky(w, hsla(0.74, 0.5, if dark { 0.22 } else { 0.62 }, 0.22 * k), 0.68);
            c.stars(w, 35, 0.4, 0.4, 730);
            c.buildings(w, hsla(0.68, 0.3, if dark { 0.24 } else { 0.55 }, 0.22 * k), hsla(0.11, 0.85, 0.68, 1.), 10, false);
            // pagar atap tipis di tepi kiri & kanan bawah
            let rail = hsla(0.65, 0.15, if dark { 0.45 } else { 0.45 }, 0.35 * k);
            let mut pb = PathBuilder::stroke(px(1.5));
            for (x0, x1) in [(0.0f32, 0.2f32), (0.8, 1.0)] {
                pb.move_to(c.p(x0, 0.88));
                pb.line_to(c.p(x1, 0.88));
                for t in 0..5 {
                    let fx = x0 + (x1 - x0) * t as f32 / 4.;
                    pb.move_to(c.p(fx, 0.88));
                    pb.line_to(c.p(fx, 1.0));
                }
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, rail);
            }
        }
        Scene::CyberCity => {
            c.sky(w, hsla(0.76, 0.62, if dark { 0.16 } else { 0.5 }, 0.24 * k), 0.72);
            c.buildings(w, hsla(0.72, 0.4, if dark { 0.22 } else { 0.48 }, 0.26 * k), hsla(0.52, 0.95, 0.65, 1.), 30, true);
            // hujan neon halus
            c.rain(w, 12000., 0.03, 0.1, 0.55, hsla(0.86, 0.85, if dark { 0.72 } else { 0.52 }, 0.28 * k), 735);
            c.ground(w, hsla(0.86, 0.65, if dark { 0.32 } else { 0.58 }, 0.16 * k), 0.08);
        }
        Scene::OldTown => {
            c.sky(w, hsla(0.08, 0.42, if dark { 0.22 } else { 0.68 }, 0.2 * k), 0.62);
            let stone = hsla(0.08, 0.25, if dark { 0.34 } else { 0.52 }, 0.32 * k);
            // atap runcing kota tua di kiri & kanan
            for (fx, wf, hf) in [(0.02f32, 0.08f32, 0.18f32), (0.1, 0.07, 0.14), (0.83, 0.07, 0.15), (0.9, 0.09, 0.2)] {
                w.paint_quad(fill(Bounds::new(c.p(fx, 1. - hf), size(px(bw * wf), px(bh * hf))), vgrad(stone, clear(stone))));
                poly(w, &[c.p(fx - 0.008, 1. - hf), c.p(fx + wf * 0.5, 1. - hf - 0.07), c.p(fx + wf + 0.008, 1. - hf)], stone);
            }
            // lampu jalan klasik berkilau hangat di tepi kiri & kanan
            let warm = hsla(0.11, 0.9, 0.68, (0.45 + 0.05 * (secs * 1.3).sin()) * k);
            for fx in [0.18f32, 0.81] {
                w.paint_quad(fill(Bounds::new(c.p(fx, 0.76), size(px(2.5), px(bh * 0.24))), stone));
                c.glow(w, c.p(fx, 0.76), m * 0.09, warm);
                dot(w, c.p(fx, 0.76), 4., warm);
            }
            c.ground(w, hsla(0.08, 0.3, if dark { 0.22 } else { 0.52 }, 0.16 * k), 0.08);
        }
        Scene::TrainStation => {
            c.sky(w, hsla(0.6, 0.45, if dark { 0.22 } else { 0.64 }, 0.2 * k), 0.62);
            // kanopi peron di tepi atas kiri & kanan
            let steel = hsla(0.6, 0.15, if dark { 0.42 } else { 0.48 }, 0.34 * k);
            poly(w, &[c.p(0., 0.), c.p(0.24, 0.), c.p(0.18, 0.08), c.p(0., 0.12)], steel);
            poly(w, &[c.p(0.76, 0.), c.p(1., 0.), c.p(1., 0.12), c.p(0.82, 0.08)], steel);
            // lampu sinyal di kanan
            let sig = if ((secs * 0.4) as u32) % 2 == 0 { hsla(0.36, 0.85, 0.58, 0.65 * k) } else { hsla(0.12, 0.9, 0.6, 0.65 * k) };
            w.paint_quad(fill(Bounds::new(c.p(0.92, 0.68), size(px(3.), px(bh * 0.32))), steel));
            c.glow(w, c.p(0.92, 0.68), m * 0.05, Hsla { a: 0.3 * k, ..sig });
            dot(w, c.p(0.92, 0.68), 4., sig);
            // siluet kereta melintas pelan di bagian paling bawah
            let tx = ((secs * 0.07) % 1.4) - 0.3;
            let tr = hsla(0.58, 0.35, if dark { 0.4 } else { 0.46 }, 0.32 * k);
            w.paint_quad(fill(Bounds::new(c.p(tx, 0.91), size(px(bw * 0.28), px(bh * 0.07))), tr).corner_radii(px(4.)));
            for j in 0..6 {
                w.paint_quad(fill(Bounds::new(c.p(tx + 0.02 + j as f32 * 0.042, 0.925), size(px(bw * 0.028), px(bh * 0.026))), hsla(0.12, 0.85, 0.72, 0.55 * k)).corner_radii(px(1.5)));
            }
            c.ground(w, steel, 0.06);
        }
        Scene::Harbor => {
            c.sky(w, hsla(0.58, 0.52, if dark { 0.22 } else { 0.66 }, 0.22 * k), 0.62);
            c.stars(w, 30, 0.4, 0.38, 740);
            // dermaga & tiang tambat di kiri bawah
            let pier = hsla(0.08, 0.3, if dark { 0.34 } else { 0.42 }, 0.36 * k);
            w.paint_quad(fill(Bounds::new(c.p(0., 0.86), size(px(bw * 0.18), px(6.))), pier));
            for fx in [0.04f32, 0.1, 0.16] {
                w.paint_quad(fill(Bounds::new(c.p(fx, 0.84), size(px(5.), px(bh * 0.16))), pier));
            }
            // lampu pelabuhan jauh di kanan + ombak tenang
            let warm = hsla(0.11, 0.9, 0.66, 0.45 * k);
            c.glow(w, c.p(0.9, 0.74), m * 0.1, warm);
            dot(w, c.p(0.9, 0.74), 4., warm);
            c.wave(w, 0.86, 0.008, 12., 0.45, 0., hsla(0.57, 0.55, if dark { 0.34 } else { 0.54 }, 0.24 * k));
            c.wave(w, 0.92, 0.007, 15., 0.55, 1.6, hsla(0.6, 0.5, if dark { 0.28 } else { 0.48 }, 0.26 * k));
        }
        Scene::Lighthouse => {
            c.sky(w, hsla(0.62, 0.52, if dark { 0.18 } else { 0.54 }, 0.24 * k), 0.68);
            c.stars(w, 40, 0.45, 0.42, 745);
            // menara mercusuar di tepi kiri
            let tower = hsla(0.0, 0.0, if dark { 0.78 } else { 0.45 }, 0.4 * k);
            let stripe = hsla(0.0, 0.72, if dark { 0.52 } else { 0.48 }, 0.42 * k);
            poly(w, &[c.p(0.05, 0.96), c.p(0.068, 0.56), c.p(0.102, 0.56), c.p(0.12, 0.96)], tower);
            poly(w, &[c.p(0.06, 0.76), c.p(0.065, 0.67), c.p(0.105, 0.67), c.p(0.11, 0.76)], stripe);
            // berkas cahaya menyapu pelan ke kanan atas
            let lamp = c.p(0.085, 0.55);
            let sw = 0.08 * (secs * 0.45).sin();
            let beam = hsla(0.13, 0.85, 0.78, 0.14 * k);
            poly(w, &[lamp, c.p(0.55, 0.28 + sw), c.p(0.55, 0.42 + sw)], vgrad(beam, clear(beam)));
            c.glow(w, lamp, m * 0.09, hsla(0.13, 0.9, 0.75, 0.45 * k));
            c.wave(w, 0.88, 0.01, 14., 0.6, 0., hsla(0.6, 0.55, if dark { 0.3 } else { 0.5 }, 0.26 * k));
        }
        Scene::Temple => {
            c.sky(w, hsla(0.09, 0.6, if dark { 0.26 } else { 0.7 }, 0.22 * k), 0.62);
            c.sun_orb(w, 0.14, 0.18, m * 0.055, hsla(0.1, 0.9, 0.64, 0.5 * k));
            // siluet candi bertingkat di tepi kanan
            let stone = hsla(0.08, 0.2, if dark { 0.34 } else { 0.42 }, 0.36 * k);
            for tier in 0..5 {
                let tf = tier as f32;
                let wf = 0.18 - tf * 0.028;
                let fy = 0.95 - tf * 0.048;
                w.paint_quad(fill(Bounds::new(c.p(0.9 - wf * 0.5, fy), size(px(bw * wf), px(bh * 0.05))), stone).corner_radii(px(2.)));
            }
            poly(w, &[c.p(0.88, 0.72), c.p(0.9, 0.62), c.p(0.92, 0.72)], stone);
            // kabut pagi tipis bergerak lambat di bawah
            c.cloud(w, 0.85 + 0.03 * (secs * 0.2).sin(), 0.92, bw * 0.14, bh * 0.04, hsla(0.11, 0.3, 0.9, 0.18 * k));
            c.ground(w, hsla(0.32, 0.35, if dark { 0.24 } else { 0.52 }, 0.18 * k), 0.09);
        }
        Scene::Castle => {
            c.sky(w, hsla(0.68, 0.52, if dark { 0.2 } else { 0.56 }, 0.24 * k), 0.7);
            c.stars(w, 45, 0.45, 0.42, 750);
            c.sun_orb(w, 0.14, 0.15, m * 0.042, hsla(0.13, 0.4, 0.88, 0.6 * k));
            let stone = hsla(0.68, 0.22, if dark { 0.32 } else { 0.46 }, 0.36 * k);
            let flag = hsla(0.98, 0.75, if dark { 0.55 } else { 0.5 }, 0.5 * k);
            for (fx, h) in [(0.06f32, 0.26f32), (0.14, 0.2), (0.86, 0.22), (0.94, 0.28)] {
                w.paint_quad(fill(Bounds::new(c.p(fx - 0.025, 1. - h), size(px(bw * 0.05), px(bh * h))), vgrad(stone, clear(stone))));
                poly(w, &[c.p(fx - 0.032, 1. - h), c.p(fx, 1. - h - 0.07), c.p(fx + 0.032, 1. - h)], stone);
                let sw = 0.008 * (secs * 1.5 + fx * 10.).sin();
                poly(w, &[c.p(fx, 1. - h - 0.07), c.p(fx + 0.03, 1. - h - 0.055 + sw), c.p(fx, 1. - h - 0.04)], flag);
            }
            c.ground(w, hsla(0.68, 0.3, if dark { 0.18 } else { 0.48 }, 0.16 * k), 0.09);
        }
        Scene::Pagoda => {
            c.sky(w, hsla(0.03, 0.52, if dark { 0.24 } else { 0.68 }, 0.2 * k), 0.62);
            c.sun_orb(w, 0.14, 0.18, m * 0.05, hsla(0.02, 0.8, 0.6, 0.46 * k));
            let roof = hsla(0.01, 0.45, if dark { 0.34 } else { 0.42 }, 0.38 * k);
            for t in 0..4 {
                let tf = t as f32;
                c.pagoda_roof(w, 0.9, 0.92 - tf * 0.08, 0.16 - tf * 0.022, 0.045, roof);
            }
            c.lantern(w, 0.08, 0.18, m * 0.036, hsla(0.0, 0.8, 0.52, 0.52 * k), hsla(0.11, 0.9, 0.65, 0.36 * k), 0.6);
            c.ground(w, hsla(0.03, 0.35, if dark { 0.22 } else { 0.52 }, 0.16 * k), 0.08);
        }
        Scene::NightMarket => {
            c.sky(w, hsla(0.68, 0.5, if dark { 0.18 } else { 0.52 }, 0.24 * k), 0.68);
            c.string_lights(w, 0.02, 0.07, 20, hsla(0.1, 0.92, 0.66, 1.), true);
            // tenda kios di kiri & kanan bawah dengan cahaya hangat
            let warm = hsla(0.1, 0.9, 0.65, 0.3 * k);
            for (fx, hue) in [(0.02f32, 0.02f32), (0.82, 0.56)] {
                c.glow(w, c.p(fx + 0.08, 0.92), m * 0.12, warm);
                poly(w, &[c.p(fx, 0.88), c.p(fx + 0.16, 0.88), c.p(fx + 0.18, 0.94), c.p(fx - 0.01, 0.94)], hsla(hue, 0.68, if dark { 0.48 } else { 0.52 }, 0.42 * k));
            }
            c.rising(w, 18, 0.02, 0.03, 1.0, 1.6, hsla(0.11, 0.85, 0.72, 0.42 * k), 755);
            c.ground(w, hsla(0.09, 0.45, if dark { 0.22 } else { 0.55 }, 0.16 * k), 0.08);
        }
        Scene::Greenhouse => {
            c.sky(w, hsla(0.38, 0.5, if dark { 0.24 } else { 0.74 }, 0.2 * k), 0.6);
            // lengkungan rangka kaca rumah kaca di atas & tepi
            let glass = hsla(0.46, 0.3, if dark { 0.65 } else { 0.48 }, 0.3 * k);
            let mut pb = PathBuilder::stroke(px(2.));
            for y in [0.08f32, 0.16] {
                pb.move_to(c.p(0., y));
                pb.curve_to(c.p(1., y), c.p(0.5, y - 0.06));
            }
            for fx in [0.1f32, 0.2, 0.8, 0.9] {
                pb.move_to(c.p(fx, 0.));
                pb.line_to(c.p(fx, 1.0));
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, glass);
            }
            // tanaman merambat di kiri & kanan
            let leaf = hsla(0.35, 0.55, if dark { 0.46 } else { 0.4 }, 0.46 * k);
            for (i, fx) in [0.05f32, 0.13, 0.87, 0.95].into_iter().enumerate() {
                for j in 0..5 {
                    let sw = 3. * (secs * 0.8 + i as f32 + j as f32).sin();
                    let pt = c.p(fx, 0.08 + j as f32 * 0.06);
                    ellipse(w, point(pt.x + px(sw), pt.y), 7., 4., leaf);
                }
            }
            c.rising(w, 16, 0.015, 0.025, 1.0, 1.5, hsla(0.48, 0.6, 0.85, 0.38 * k), 760);
            c.ground(w, hsla(0.35, 0.45, if dark { 0.24 } else { 0.54 }, 0.16 * k), 0.09);
        }
        Scene::Workshop => {
            c.sky(w, hsla(0.08, 0.32, if dark { 0.2 } else { 0.68 }, 0.2 * k), 0.64);
            let wood = hsla(0.08, 0.4, if dark { 0.36 } else { 0.44 }, 0.4 * k);
            // papan perkakas di kiri & kanan
            for fx in [0.03f32, 0.84] {
                w.paint_quad(fill(Bounds::new(c.p(fx, 0.16), size(px(bw * 0.13), px(bh * 0.26))), hsla(0.08, 0.32, if dark { 0.26 } else { 0.6 }, 0.3 * k)).corner_radii(px(4.)).border_widths(px(2.)).border_color(wood));
            }
            // percik hangat pelan di kanan bawah
            let spark = hsla(0.1, 0.95, 0.68, 1.);
            c.glow(w, c.p(0.9, 0.88), m * 0.12, Hsla { a: 0.24 * k, ..spark });
            c.rising(w, 16, 0.03, 0.05, 1.0, 1.4, Hsla { a: 0.52 * k, ..spark }, 765);
            c.ground(w, wood, 0.1);
        }
        Scene::Laboratory => {
            c.sky(w, hsla(0.54, 0.5, if dark { 0.18 } else { 0.68 }, 0.2 * k), 0.66);
            // grid tipis halus di tepi
            let grid = hsla(0.54, 0.45, if dark { 0.6 } else { 0.48 }, 0.1 * k);
            let mut pb = PathBuilder::stroke(px(1.));
            for i in 1..6 {
                let fx = i as f32 * 0.04;
                pb.move_to(c.p(fx, 0.05));
                pb.line_to(c.p(fx, 0.95));
                pb.move_to(c.p(1. - fx, 0.05));
                pb.line_to(c.p(1. - fx, 0.95));
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, grid);
            }
            // labu erlenmeyer & gelembung kimia di kiri & kanan bawah
            let liq1 = hsla(0.47, 0.8, if dark { 0.58 } else { 0.48 }, 0.46 * k);
            let liq2 = hsla(0.78, 0.75, if dark { 0.62 } else { 0.55 }, 0.46 * k);
            poly(w, &[c.p(0.06, 0.96), c.p(0.085, 0.82), c.p(0.115, 0.82), c.p(0.14, 0.96)], vgrad(liq1, clear(liq1)));
            poly(w, &[c.p(0.86, 0.96), c.p(0.885, 0.82), c.p(0.915, 0.82), c.p(0.94, 0.96)], vgrad(liq2, clear(liq2)));
            c.rising(w, 20, 0.03, 0.05, 1.5, 2.2, hsla(0.48, 0.75, 0.78, 0.45 * k), 770);
            c.ground(w, hsla(0.54, 0.35, if dark { 0.22 } else { 0.55 }, 0.14 * k), 0.08);
        }
        Scene::Bakery => {
            c.sky(w, hsla(0.09, 0.55, if dark { 0.24 } else { 0.78 }, 0.2 * k), 0.62);
            // kanopi toko roti bergaris di sudut kiri & kanan atas
            for (sx, cnt) in [(0.0f32, 5), (0.76, 5)] {
                for i in 0..cnt {
                    let fx = sx + i as f32 * 0.048;
                    let col = if i % 2 == 0 { hsla(0.03, 0.7, if dark { 0.5 } else { 0.58 }, 0.35 * k) } else { hsla(0.12, 0.5, if dark { 0.8 } else { 0.92 }, 0.32 * k) };
                    w.paint_quad(fill(Bounds::new(c.p(fx, 0.), size(px(bw * 0.048), px(bh * 0.075))), col).corner_radii(px(4.)));
                }
            }
            // cahaya oven hangat di tepi kiri & kanan bawah
            let warm = hsla(0.09, 0.88, 0.66, (0.34 + 0.05 * (secs * 1.1).sin()) * k);
            c.glow(w, c.p(0.1, 0.88), m * 0.16, warm);
            c.glow(w, c.p(0.9, 0.88), m * 0.16, warm);
            c.rising(w, 18, 0.02, 0.03, 1.0, 1.6, hsla(0.11, 0.7, 0.82, 0.4 * k), 775);
            c.ground(w, hsla(0.08, 0.45, if dark { 0.28 } else { 0.65 }, 0.18 * k), 0.09);
        }
        Scene::MusicStudio => {
            c.sky(w, hsla(0.75, 0.45, if dark { 0.18 } else { 0.58 }, 0.22 * k), 0.68);
            // gelombang suara lembut di bagian bawah tepi kiri & kanan
            let wave_c = hsla(0.55, 0.8, if dark { 0.68 } else { 0.52 }, 0.42 * k);
            let wave_c2 = hsla(0.84, 0.75, if dark { 0.68 } else { 0.54 }, 0.38 * k);
            for (idx, fx_start) in [(0u32, 0.03f32), (1, 0.8)] {
                for bar in 0..8u32 {
                    let h = 0.04 + 0.09 * ((secs * 1.6 + bar as f32 * 0.7 + idx as f32).sin() * 0.5 + 0.5);
                    let fx = fx_start + bar as f32 * 0.02;
                    w.paint_quad(fill(Bounds::new(c.p(fx, 0.96 - h), size(px(bw * 0.012), px(bh * h))), if bar % 2 == 0 { wave_c } else { wave_c2 }).corner_radii(px(3.)));
                }
            }
            // not kecil melayang di tepi kiri & kanan
            for i in 0..8u32 {
                let side = if i % 2 == 0 { 0.05 + rnd(i, 781) * 0.14 } else { 0.81 + rnd(i, 781) * 0.14 };
                let fy = 0.82 - (rnd(i, 782) + secs * 0.04) % 0.68;
                let pt = c.p(side + 0.01 * (secs + i as f32).sin(), fy);
                let col = if i % 2 == 0 { wave_c } else { wave_c2 };
                ellipse(w, pt, 4.5, 3.2, col);
                let mut pb = PathBuilder::stroke(px(1.5));
                pb.move_to(point(pt.x + px(4.), pt.y));
                pb.line_to(point(pt.x + px(4.), pt.y - px(12.)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, col);
                }
            }
        }
        Scene::Campfire => {
            c.sky(w, hsla(0.64, 0.55, if dark { 0.16 } else { 0.48 }, 0.24 * k), 0.72);
            c.stars(w, 60, 0.55, 0.5, 785);
            c.pine(w, 0.05, 0.26, hsla(0.42, 0.35, if dark { 0.26 } else { 0.36 }, 0.38 * k));
            c.pine(w, 0.95, 0.28, hsla(0.42, 0.35, if dark { 0.26 } else { 0.36 }, 0.38 * k));
            // tenda segitiga hangat di kiri bawah
            poly(w, &[c.p(0.06, 0.97), c.p(0.13, 0.83), c.p(0.2, 0.97)], hsla(0.09, 0.65, if dark { 0.45 } else { 0.52 }, 0.42 * k));
            // api unggun berkedip lembut di kanan bawah
            let fc = c.p(0.87, 0.92);
            let flick = 0.9 + 0.1 * (secs * 3.2).sin();
            let fire = hsla(0.07, 0.95, 0.6, 0.45 * flick * k);
            c.glow(w, fc, m * 0.16 * flick, Hsla { a: 0.3 * k, ..fire });
            poly(w, &[point(fc.x - px(12.), fc.y + px(8.)), point(fc.x, fc.y - px(22. * flick)), point(fc.x + px(12.), fc.y + px(8.))], fire);
            c.rising(w, 22, 0.04, 0.06, 1.0, 1.8, hsla(0.1, 0.95, 0.7, 0.55 * k), 790);
            c.ground(w, hsla(0.07, 0.4, if dark { 0.18 } else { 0.45 }, 0.18 * k), 0.09);
        }
        Scene::Treehouse => {
            c.sky(w, hsla(0.48, 0.5, if dark { 0.24 } else { 0.7 }, 0.2 * k), 0.6);
            let wood = hsla(0.07, 0.4, if dark { 0.38 } else { 0.42 }, 0.44 * k);
            let leaf = hsla(0.35, 0.52, if dark { 0.38 } else { 0.42 }, 0.38 * k);
            // batang pohon besar & rumah kayu di kiri atas
            let mut pb = PathBuilder::stroke(px(12.));
            pb.move_to(c.p(0.04, 1.0));
            pb.curve_to(c.p(0.08, 0.35), c.p(0.02, 0.65));
            pb.line_to(c.p(0.22, 0.28));
            if let Ok(path) = pb.build() {
                w.paint_path(path, wood);
            }
            // rumah kayu kecil di atas dahan
            w.paint_quad(fill(Bounds::new(c.p(0.08, 0.2), size(px(bw * 0.1), px(bh * 0.1))), wood).corner_radii(px(3.)));
            poly(w, &[c.p(0.065, 0.2), c.p(0.13, 0.13), c.p(0.195, 0.2)], hsla(0.05, 0.45, 0.34, 0.46 * k));
            w.paint_quad(fill(Bounds::new(c.p(0.115, 0.23), size(px(bw * 0.03), px(bh * 0.035))), hsla(0.12, 0.9, 0.7, 0.62 * k)).corner_radii(px(2.)));
            // dedaunan rindang di sudut atas
            c.cloud(w, 0.08, 0.08, bw * 0.12, bh * 0.06, leaf);
            c.cloud(w, 0.92, 0.1, bw * 0.13, bh * 0.065, leaf);
            c.petals(w, 18, hsla(0.34, 0.55, if dark { 0.54 } else { 0.44 }, 0.45 * k), 795);
            c.ground(w, hsla(0.35, 0.42, if dark { 0.24 } else { 0.52 }, 0.16 * k), 0.08);
        }
        _ => return false,
    }
    true
}
