//! Adegan latar kategori Alam & Lanskap (25 adegan rinci berlapis).
use super::{arc_stroke, clear, dot, ellipse, hgrad, poly, rnd, rot_ellipse, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};
use std::f32::consts::{PI, TAU};

/// Pohon cemara berlapis 4 tingkat yang berakar tepat di ketinggian `base_y` (tebing / tepi danau, bukan `1.0`).
fn paint_pine_at(c: &Ctx, w: &mut Window, fx: f32, base_y: f32, hgt: f32, col: Hsla) {
    let trunk = Hsla { l: (col.l * 0.7).clamp(0.1, 0.8), a: col.a * 0.9, ..col };
    w.paint_quad(fill(
        Bounds::new(c.p(fx - 0.0035, base_y - hgt * 0.16), size(px(c.bw * 0.007), px(c.bh * hgt * 0.16))),
        trunk,
    ));
    for t in 0..4 {
        let tf = t as f32;
        let ty = base_y - hgt + tf * hgt * 0.21;
        let wd = (0.015 + tf * 0.009) * (hgt / 0.22).clamp(0.6, 1.15);
        let bot = ty + hgt * 0.34;
        poly(
            w,
            &[
                c.p(fx, ty),
                c.p(fx - wd, bot),
                c.p(fx - wd * 0.45, bot - hgt * 0.03),
                c.p(fx, bot + hgt * 0.015),
                c.p(fx + wd * 0.45, bot - hgt * 0.03),
                c.p(fx + wd, bot),
            ],
            vgrad(col, Hsla { a: col.a * 0.78, ..col }),
        );
    }
}

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::MistyForest => {
            // Langit fajar/rembulan hutan berkabut + pendar lembut di kiri atas
            c.sky(w, hsla(0.47, 0.36, if dark { 0.2 } else { 0.66 }, if dark { 0.24 * k } else { 0.18 }), 0.68);
            c.glow(w, c.p(0.14, 0.15), m * 0.18, hsla(0.46, 0.35, if dark { 0.78 } else { 0.9 }, 0.2 * k));
            // Siluet bukit jauh melengkung di tepi kiri & kanan (tengah rendah tenang)
            let ridge_top = hsla(0.46, 0.26, if dark { 0.24 } else { 0.56 }, if dark { 0.22 * k } else { 0.16 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.76), (0.08, 0.68), (0.17, 0.74), (0.28, 0.88), (0.72, 0.89), (0.83, 0.72), (0.92, 0.66), (1.0, 0.75)],
                ridge_top,
                clear(ridge_top),
            );
            // Berkas sinar menembus celah pepohonan
            c.rays(w, 0.04, 3, 0.075, hsla(0.45, 0.45, if dark { 0.82 } else { 0.94 }, 0.065 * k));
            c.rays(w, 0.76, 2, 0.085, hsla(0.45, 0.45, if dark { 0.82 } else { 0.94 }, 0.055 * k));
            // 3 lapis kedalaman hutan cemara rinci (jauh pudar → sedang → dekat tajam)
            let far = hsla(0.46, 0.24, if dark { 0.28 } else { 0.56 }, 0.22 * k);
            let mid = hsla(0.44, 0.32, if dark { 0.26 } else { 0.44 }, 0.32 * k);
            let near = hsla(0.42, 0.38, if dark { 0.22 } else { 0.34 }, 0.44 * k);
            let dew = Some(hsla(0.46, 0.25, if dark { 0.66 } else { 0.86 }, 0.18 * k));
            for fx in [0.02f32, 0.07, 0.13, 0.19, 0.81, 0.87, 0.93, 0.98] {
                c.pine_detailed(w, fx, 0.26 + rnd((fx * 100.) as u32, 401) * 0.15, far, None);
            }
            for fx in [0.04f32, 0.105, 0.165, 0.835, 0.895, 0.96] {
                c.pine_detailed(w, fx, 0.22 + rnd((fx * 100.) as u32, 402) * 0.12, mid, None);
            }
            for fx in [0.025f32, 0.085, 0.915, 0.975] {
                c.pine_detailed(w, fx, 0.18 + rnd((fx * 100.) as u32, 403) * 0.09, near, dew);
            }
            // 3 lapis pita kabut organik parallax
            let fog1 = hsla(0.48, 0.2, if dark { 0.76 } else { 0.96 }, if dark { 0.14 * k } else { 0.16 });
            let fog2 = hsla(0.47, 0.18, if dark { 0.84 } else { 0.98 }, if dark { 0.16 * k } else { 0.18 });
            c.mist_band(w, 0.76, 0.012, 0.09, 0.1, fog1, 0.0);
            c.mist_band(w, 0.83, 0.015, 0.1, 0.16, fog2, 2.1);
            c.mist_band(w, 0.9, 0.011, 0.09, 0.24, fog1, 4.3);
            // Semak pakis & jamur kecil di sudut bawah kiri/kanan
            let fern_c = hsla(0.4, 0.42, if dark { 0.34 } else { 0.36 }, 0.46 * k);
            c.fern(w, 0.01, 0.99, 1.0, 0.11, fern_c, 0.2);
            c.fern(w, 0.05, 0.99, 1.0, 0.08, Hsla { a: fern_c.a * 0.85, ..fern_c }, 1.4);
            c.fern(w, 0.99, 0.99, -1.0, 0.11, fern_c, 2.6);
            c.fern(w, 0.95, 0.99, -1.0, 0.08, Hsla { a: fern_c.a * 0.85, ..fern_c }, 3.8);
            let stem_m = hsla(0.11, 0.28, if dark { 0.78 } else { 0.86 }, 0.52 * k);
            let cap_m = hsla(0.08, 0.55, if dark { 0.52 } else { 0.46 }, 0.58 * k);
            for (mx, my, sc) in [(0.115f32, 0.972f32, 1.0f32), (0.132, 0.98, 0.72), (0.875, 0.974, 0.9)] {
                let mp = c.p(mx, my);
                w.paint_quad(fill(Bounds::new(point(mp.x - px(1.5 * sc), mp.y), size(px(3. * sc), px(9. * sc))), stem_m).corner_radii(px(1.)));
                ellipse(w, point(mp.x, mp.y), 6.5 * sc, 4.2 * sc, cap_m);
                dot(w, point(mp.x - px(2. * sc), mp.y - px(1.2 * sc)), 1.1 * sc, stem_m);
            }
            // 24 kunang-kunang 2 ukuran + spora halus melayang
            c.fireflies(w, 16, 0.44, 0.92, hsla(0.18, 0.86, 0.72, 0.55 * k), 405);
            for i in 0..8u32 {
                let side = if i % 2 == 0 { 0.04 + rnd(i, 406) * 0.16 } else { 0.8 + rnd(i, 406) * 0.16 };
                let fx = side + 0.014 * (secs * 0.45 + i as f32 * 1.4).sin();
                let fy = 0.52 + rnd(i, 407) * 0.36 + 0.014 * (secs * 0.55 + i as f32).cos();
                let tw = 0.3 + 0.7 * ((secs * 0.9 + i as f32 * 2.1).sin() * 0.5 + 0.5);
                let pt = c.p(fx, fy);
                let fc = hsla(0.22, 0.82, 0.78, 0.55 * tw * k);
                c.glow(w, pt, 15., Hsla { a: fc.a * 0.4, ..fc });
                dot(w, pt, 2.5, fc);
            }
            c.rising(w, 18, 0.012, 0.02, 0.7, 1.1, hsla(0.44, 0.4, 0.86, 0.32 * k), 408);
            c.ground(w, hsla(0.43, 0.32, if dark { 0.18 } else { 0.48 }, if dark { 0.22 * k } else { 0.16 }), 0.12);
        }
        Scene::Rainforest => {
            c.sky(w, hsla(0.38, 0.52, if dark { 0.19 } else { 0.62 }, if dark { 0.24 * k } else { 0.18 }), 0.64);
            c.rays(w, 0.06, 3, 0.09, hsla(0.24, 0.68, if dark { 0.78 } else { 0.88 }, 0.075 * k));
            c.rays(w, 0.76, 2, 0.08, hsla(0.26, 0.6, if dark { 0.76 } else { 0.88 }, 0.055 * k));
            // Kanopi bertingkat di sudut kiri/kanan atas
            let can_dark = hsla(0.37, 0.55, if dark { 0.2 } else { 0.32 }, 0.42 * k);
            let can_mid = hsla(0.35, 0.52, if dark { 0.3 } else { 0.4 }, 0.38 * k);
            c.fluffy_cloud(w, 0.06, 0.05, bw * 0.14, bh * 0.08, can_dark);
            c.fluffy_cloud(w, 0.16, 0.03, bw * 0.1, bh * 0.06, can_mid);
            c.fluffy_cloud(w, 0.94, 0.05, bw * 0.14, bh * 0.08, can_dark);
            c.fluffy_cloud(w, 0.84, 0.03, bw * 0.1, bh * 0.06, can_mid);
            // Sulur liana menjuntai melengkung + dedaunan menempel tepat di kurva Bezier kuadratik sulur
            let vine_c = hsla(0.33, 0.48, if dark { 0.36 } else { 0.34 }, 0.48 * k);
            let mut vpb = PathBuilder::stroke(px(2.0));
            for (i, (vx, len, curve)) in [(0.05f32, 0.34f32, 0.03f32), (0.12, 0.26, -0.025), (0.19, 0.2, 0.02), (0.82, 0.22, -0.02), (0.89, 0.31, 0.025), (0.95, 0.37, -0.03)].into_iter().enumerate() {
                let sw = 0.01 * (secs * 0.75 + i as f32 * 1.1).sin();
                let (p0x, p0y) = (vx, 0.0f32);
                let (cx, cy) = (vx - curve * 0.6 + sw * 0.4, len * 0.52);
                let (p1x, p1y) = (vx + curve + sw, len);
                vpb.move_to(c.p(p0x, p0y));
                vpb.curve_to(c.p(p1x, p1y), c.p(cx, cy));
                for k_i in 1..=4 {
                    let t = k_i as f32 / 5.;
                    let omt = 1. - t;
                    let lx = omt * omt * p0x + 2. * omt * t * cx + t * t * p1x;
                    let ly = omt * omt * p0y + 2. * omt * t * cy + t * t * p1y;
                    let dir = if k_i % 2 == 0 { 1.0 } else { -1.0 };
                    let lp = c.p(lx, ly);
                    rot_ellipse(w, point(lp.x + px(dir * 4.2), lp.y), 5.5, 2.4, dir * 0.55, Hsla { a: vine_c.a * 0.85, ..vine_c });
                }
            }
            if let Ok(path) = vpb.build() {
                w.paint_path(path, vine_c);
            }
            // Daun monstera/tropis rinci bertangkai dengan helai berlapis di tepi kiri & kanan
            let leaf1 = hsla(0.36, 0.58, if dark { 0.34 } else { 0.34 }, 0.46 * k);
            let leaf2 = hsla(0.41, 0.52, if dark { 0.44 } else { 0.42 }, 0.4 * k);
            for (sx, dir) in [(0.0f32, 1.0f32), (1.0, -1.0)] {
                let mut spb = PathBuilder::stroke(px(2.4));
                for j in 0..4 {
                    let sw = 0.04 * (secs * 0.8 + j as f32 * 1.1).sin();
                    let ang = (if dir > 0. { -0.35 } else { PI + 0.35 }) + dir * j as f32 * 0.24 + sw;
                    let root = c.p(sx, 0.28 + j as f32 * 0.15);
                    let len = m * (0.14 + (j % 2) as f32 * 0.03);
                    let tip = point(root.x + px(ang.cos() * len), root.y + px(ang.sin() * len * 0.6 + 16.));
                    let ctrl = point(root.x + px(dir * len * 0.48), root.y - px(10.));
                    spb.move_to(root);
                    spb.curve_to(tip, ctrl);
                    let col = if j % 2 == 0 { leaf1 } else { leaf2 };
                    for seg in 1..=5 {
                        let t = seg as f32 / 6.;
                        let omt = 1. - t;
                        let lx = omt * omt * f32::from(root.x) + 2. * omt * t * f32::from(ctrl.x) + t * t * f32::from(tip.x);
                        let ly = omt * omt * f32::from(root.y) + 2. * omt * t * f32::from(ctrl.y) + t * t * f32::from(tip.y);
                        let lobe = (1. - (t - 0.5).abs() * 0.9) * m * 0.026;
                        rot_ellipse(w, point(px(lx), px(ly - lobe * 0.55)), lobe, lobe * 0.36, -0.75 * dir, col);
                        rot_ellipse(w, point(px(lx), px(ly + lobe * 0.55)), lobe * 0.9, lobe * 0.34, 0.65 * dir, Hsla { a: col.a * 0.85, ..col });
                    }
                }
                if let Ok(path) = spb.build() {
                    w.paint_path(path, leaf1);
                }
            }
            // Pakis besar & bunga anggrek/hibiscus cerah di sudut bawah kiri/kanan
            c.fern(w, 0.0, 1.0, 1.0, 0.16, leaf1, 0.3);
            c.fern(w, 0.06, 1.0, 1.0, 0.12, leaf2, 1.8);
            c.fern(w, 1.0, 1.0, -1.0, 0.16, leaf1, 2.7);
            c.fern(w, 0.94, 1.0, -1.0, 0.12, leaf2, 4.0);
            let mut fstem = PathBuilder::stroke(px(2.0));
            for &(fx, fy, _) in &[(0.08f32, 0.88f32, 0.92f32), (0.145, 0.94, 0.02), (0.91, 0.89, 0.88), (0.85, 0.945, 0.06)] {
                let lean = if fx < 0.5 { -0.008 } else { 0.008 };
                fstem.move_to(c.p(fx + lean, 1.0));
                fstem.curve_to(c.p(fx, fy), c.p(fx + lean * 0.3, (fy + 1.0) * 0.5));
            }
            if let Ok(path) = fstem.build() {
                w.paint_path(path, leaf1);
            }
            for (fx, fy, hue) in [(0.08f32, 0.88f32, 0.92f32), (0.145, 0.94, 0.02), (0.91, 0.89, 0.88), (0.85, 0.945, 0.06)] {
                let fc = c.p(fx, fy);
                let pet = hsla(hue, 0.84, if dark { 0.64 } else { 0.56 }, 0.62 * k);
                for p_i in 0..5 {
                    let a = p_i as f32 * TAU / 5. - 0.3;
                    rot_ellipse(w, point(fc.x + px(a.cos() * 5.2), fc.y + px(a.sin() * 5.2)), 4.6, 2.8, a, pet);
                }
                dot(w, fc, 2.2, hsla(0.13, 0.95, 0.72, 0.75 * k));
            }
            // 2 kupu-kupu biru morpho melintas anggun satu arah dengan c.wrap_x
            let morpho = hsla(0.57, 0.92, if dark { 0.66 } else { 0.52 }, 0.68 * k);
            let mx1 = c.wrap_x(0.14, 0.021, 0.06);
            let my1 = 0.8 + 0.026 * (secs * 0.95).cos();
            let a1 = if mx1 > 0.24 && mx1 < 0.76 { 0.45 } else { 1.0 };
            c.glow(w, c.p(mx1, my1), 16., Hsla { a: 0.18 * a1 * k, ..morpho });
            c.butterfly_small(w, mx1, my1, 7.5, 0.4, Hsla { a: morpho.a * a1, ..morpho });
            let mx2 = c.wrap_x(0.86, -0.018, 0.06);
            let my2 = 0.2 + 0.022 * (secs * 0.85 + 0.9).sin();
            let a2 = if mx2 > 0.24 && mx2 < 0.76 { 0.65 } else { 1.0 };
            c.glow(w, c.p(mx2, my2), 14., Hsla { a: 0.16 * a2 * k, ..morpho });
            c.butterfly_small(w, mx2, my2, 6.8, 2.3, Hsla { a: morpho.a * a2, ..morpho });
            // Gerimis embun halus & kabut lembab bawah
            c.falling(w, 28, 0.1, 0.14, 0.9, 1.2, 0.006, hsla(0.49, 0.5, 0.88, 0.38 * k), 410);
            c.mist_band(w, 0.88, 0.01, 0.1, 0.12, hsla(0.42, 0.25, if dark { 0.78 } else { 0.95 }, 0.14 * k), 1.0);
            c.ground(w, hsla(0.36, 0.48, if dark { 0.2 } else { 0.46 }, if dark { 0.2 * k } else { 0.15 }), 0.1);
        }
        Scene::BambooGrove => {
            c.sky(w, hsla(0.35, 0.44, if dark { 0.2 } else { 0.7 }, if dark { 0.22 * k } else { 0.17 }), 0.64);
            // Berkas sinar matahari menyamping menembus rumpun bambu
            c.rays(w, 0.06, 3, 0.11, hsla(0.22, 0.65, if dark { 0.8 } else { 0.92 }, 0.07 * k));
            c.rays(w, 0.74, 2, 0.1, hsla(0.24, 0.6, if dark { 0.78 } else { 0.9 }, 0.055 * k));
            // 3 lapis kedalaman bambu lengkap dengan ruas melintang & ranting daun lancip
            let layers: &[(f32, f32, Hsla, &[f32])] = &[
                (3.0, 0.004, hsla(0.35, 0.32, if dark { 0.38 } else { 0.56 }, 0.22 * k), &[0.02, 0.085, 0.15, 0.195, 0.805, 0.85, 0.915, 0.98]),
                (5.0, 0.007, hsla(0.34, 0.42, if dark { 0.38 } else { 0.44 }, 0.34 * k), &[0.045, 0.115, 0.17, 0.83, 0.885, 0.955]),
                (7.2, 0.01, hsla(0.32, 0.48, if dark { 0.34 } else { 0.36 }, 0.46 * k), &[0.025, 0.08, 0.92, 0.975]),
            ];
            for (li, &(thick, amp, col, xs)) in layers.iter().enumerate() {
                let node_col = Hsla { l: (col.l * 1.32).min(0.88), a: (col.a * 1.2).min(0.72), ..col };
                let leaf_col = Hsla { h: col.h - 0.02, s: (col.s + 0.1).min(0.85), a: col.a * 0.92, ..col };
                let mut stalk_pb = PathBuilder::stroke(px(thick));
                let mut node_pb = PathBuilder::stroke(px(1.6));
                let mut twig_pb = PathBuilder::stroke(px(1.1));
                for (si, &fx) in xs.iter().enumerate() {
                    let seed = (li as u32) * 31 + si as u32;
                    let sw = amp * (secs * (0.65 + li as f32 * 0.1) + seed as f32 * 0.9).sin();
                    let top_y = 0.02 + rnd(seed, 412) * 0.08;
                    stalk_pb.move_to(c.p(fx, 1.0));
                    stalk_pb.curve_to(c.p(fx + sw, top_y), c.p(fx + sw * 0.35, 0.52));
                    // Ruas melintang bambu tiap jarak teratur
                    let segs = 7 + (si % 2);
                    for r in 1..segs {
                        let t = r as f32 / segs as f32;
                        let omt = 1. - t;
                        let bx = omt * omt * fx + 2. * omt * t * (fx + sw * 0.35) + t * t * (fx + sw);
                        let by = 1.0 * omt * omt + 0.52 * 2. * omt * t + top_y * t * t;
                        let npt = c.p(bx, by);
                        node_pb.move_to(point(npt.x - px(thick * 0.62), npt.y));
                        node_pb.line_to(point(npt.x + px(thick * 0.62), npt.y));
                        // Ranting & gugusan daun bambu lancip di ruas tengah-atas
                        if li >= 1 && r >= 3 && (r + si) % 2 == 0 {
                            let dir = if fx < 0.5 { 1.0 } else { -1.0 };
                            let tip = point(npt.x + px(dir * (18. + li as f32 * 7.)), npt.y - px(10.));
                            twig_pb.move_to(npt);
                            twig_pb.line_to(tip);
                            for lf in 0..3 {
                                let a = (if dir > 0. { -0.45 } else { PI + 0.45 }) + dir * (lf as f32 - 1.) * 0.42;
                                rot_ellipse(w, point(tip.x + px(a.cos() * 7.), tip.y + px(a.sin() * 5.)), 9.5, 2.2, a, leaf_col);
                            }
                        }
                    }
                }
                if let Ok(path) = stalk_pb.build() {
                    w.paint_path(path, col);
                }
                if let Ok(path) = node_pb.build() {
                    w.paint_path(path, node_col);
                }
                if let Ok(path) = twig_pb.build() {
                    w.paint_path(path, Hsla { a: col.a * 0.8, ..col });
                }
            }
            // Lentera batu (toro) menyala redup di sudut kanan bawah
            let stone = hsla(0.32, 0.1, if dark { 0.42 } else { 0.48 }, 0.52 * k);
            let stone_hi = hsla(0.32, 0.12, if dark { 0.54 } else { 0.6 }, 0.44 * k);
            let lx = 0.875;
            let base = c.p(lx, 0.98);
            let lp = 0.78 + 0.22 * (secs * 1.6).sin();
            // alas & tiang
            w.paint_quad(fill(Bounds::new(point(base.x - px(15.), base.y - px(6.)), size(px(30.), px(7.))), stone).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(point(base.x - px(5.), base.y - px(26.)), size(px(10.), px(20.))), stone));
            // kotak api lentera + cahaya hangat
            let fire_c = point(base.x, base.y - px(34.));
            c.glow(w, fire_c, 26., hsla(0.1, 0.92, 0.65, 0.28 * lp * k));
            w.paint_quad(fill(Bounds::new(point(base.x - px(10.), base.y - px(42.)), size(px(20.), px(16.))), stone));
            w.paint_quad(fill(Bounds::new(point(base.x - px(5.), base.y - px(39.)), size(px(10.), px(10.))), hsla(0.11, 0.95, 0.72, 0.72 * lp * k)).corner_radii(px(1.5)));
            // atap batu melengkung + kuncup puncak
            poly(w, &[point(base.x - px(19.), base.y - px(42.)), point(base.x - px(11.), base.y - px(50.)), point(base.x + px(11.), base.y - px(50.)), point(base.x + px(19.), base.y - px(42.))], stone_hi);
            dot(w, point(base.x, base.y - px(52.)), 3.0, stone_hi);
            // Kabut tipis di dasar + 28 daun bambu lancip melayang berputar
            c.mist_band(w, 0.9, 0.008, 0.08, 0.1, hsla(0.36, 0.22, if dark { 0.8 } else { 0.95 }, 0.14 * k), 0.7);
            let fl_c = hsla(0.33, 0.56, if dark { 0.58 } else { 0.44 }, 0.5 * k);
            for i in 0..28u32 {
                let spd = 0.028 + rnd(i, 415) * 0.036;
                let fy = (rnd(i, 416) + secs * spd).rem_euclid(1.08) - 0.04;
                let fx = (rnd(i, 417) + secs * 0.015 + 0.025 * (secs * 0.7 + i as f32).sin()).rem_euclid(1.0);
                let edge_x = ((0.26 - fx).max(fx - 0.74) / 0.08).clamp(0.0, 1.0);
                let top_y = ((0.28 - fy) / 0.10).clamp(0.0, 1.0);
                let vis = edge_x.max(top_y);
                if vis <= 0.01 {
                    continue;
                }
                let rot = secs * (1.1 + rnd(i, 418)) + i as f32 * 1.7;
                rot_ellipse(w, c.p(fx, fy), 6.2, 1.8, rot, Hsla { a: fl_c.a * vis, ..fl_c });
            }
            c.ground(w, hsla(0.34, 0.42, if dark { 0.2 } else { 0.5 }, if dark { 0.18 * k } else { 0.14 }), 0.09);
        }
        Scene::AutumnWoods => {
            c.sky(w, hsla(0.08, 0.58, if dark { 0.24 } else { 0.72 }, if dark { 0.23 * k } else { 0.17 }), 0.62);
            // Matahari sore rendah hangat di kiri atas
            c.sun_orb(w, 0.14, 0.17, m * 0.044, hsla(0.09, 0.92, if dark { 0.72 } else { 0.6 }, 0.5 * k));
            // Bukit jauh oranye-cokelat
            let hill_c = hsla(0.06, 0.52, if dark { 0.3 } else { 0.58 }, if dark { 0.24 * k } else { 0.16 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.78), (0.12, 0.71), (0.24, 0.82), (0.4, 0.9), (0.65, 0.9), (0.8, 0.76), (0.91, 0.7), (1.0, 0.77)],
                hill_c,
                clear(hill_c),
            );
            // Burung migrasi melintas mulus penuh dari luar kiri ke luar kanan
            let bird_c = hsla(0.05, 0.35, if dark { 0.76 } else { 0.32 }, 0.46 * k);
            c.birds_flock(w, 4, 0.15, 0.017, 1.0, 5.4, bird_c, 424);
            // 4 pohon musim gugur rinci di tepi kiri & kanan
            let trunk = hsla(0.06, 0.34, if dark { 0.32 } else { 0.34 }, 0.48 * k);
            let rust = hsla(0.02, 0.74, if dark { 0.48 } else { 0.48 }, 0.44 * k);
            let orange = hsla(0.06, 0.8, if dark { 0.55 } else { 0.52 }, 0.42 * k);
            let gold = hsla(0.11, 0.82, if dark { 0.58 } else { 0.54 }, 0.38 * k);
            c.tree(w, 0.05, 0.36, trunk, rust, 420);
            c.tree(w, 0.155, 0.26, trunk, gold, 421);
            c.tree(w, 0.95, 0.35, trunk, orange, 422);
            c.tree(w, 0.845, 0.26, trunk, rust, 423);
            // Dahan melengkung menjorok dari sudut atas kiri & kanan + daun
            let mut bpb = PathBuilder::stroke(px(3.0));
            bpb.move_to(c.p(0.0, 0.08));
            bpb.curve_to(c.p(0.19, 0.16), c.p(0.09, 0.06));
            bpb.move_to(c.p(1.0, 0.07));
            bpb.curve_to(c.p(0.81, 0.15), c.p(0.91, 0.05));
            if let Ok(path) = bpb.build() {
                w.paint_path(path, trunk);
            }
            for (fx, fy, col) in [(0.06f32, 0.08f32, rust), (0.12, 0.11, gold), (0.17, 0.15, orange), (0.94, 0.07, orange), (0.88, 0.1, rust), (0.83, 0.14, gold)] {
                for j in 0..3 {
                    rot_ellipse(w, c.p(fx + (j as f32 - 1.) * 0.012, fy + (j % 2) as f32 * 0.009), 7.5, 4.2, j as f32 * 0.7, col);
                }
            }
            // Semak belukar musim gugur & 3 jamur toadstool bertopi merah berbintik di sudut kiri bawah
            c.cloud(w, 0.06, 0.96, bw * 0.08, bh * 0.045, rust);
            c.cloud(w, 0.94, 0.96, bw * 0.08, bh * 0.045, orange);
            let t_stem = hsla(0.1, 0.25, if dark { 0.84 } else { 0.92 }, 0.62 * k);
            let t_cap = hsla(0.0, 0.84, if dark { 0.52 } else { 0.48 }, 0.72 * k);
            for (mx, my, sc) in [(0.085f32, 0.965f32, 1.05f32), (0.115, 0.975, 0.8), (0.14, 0.968, 0.92)] {
                let p = c.p(mx, my);
                w.paint_quad(fill(Bounds::new(point(p.x - px(2. * sc), p.y), size(px(4. * sc), px(11. * sc))), t_stem).corner_radii(px(1.5)));
                ellipse(w, point(p.x, p.y), 7.8 * sc, 4.8 * sc, t_cap);
                dot(w, point(p.x - px(3. * sc), p.y - px(1. * sc)), 1.3 * sc, t_stem);
                dot(w, point(p.x + px(2.5 * sc), p.y - px(1.5 * sc)), 1.2 * sc, t_stem);
                dot(w, point(p.x, p.y - px(2.8 * sc)), 1.0 * sc, t_stem);
            }
            // 40 daun gugur multi-warna berputar turun dengan pudar halus melintasi tengah
            let leaf_cols = [rust, orange, gold, hsla(0.0, 0.78, if dark { 0.56 } else { 0.5 }, 0.52 * k)];
            for i in 0..40u32 {
                let spd = 0.028 + rnd(i, 425) * 0.042;
                let fy = (rnd(i, 426) + secs * spd).rem_euclid(1.1) - 0.05;
                let fx = (rnd(i, 427) + secs * 0.014 + 0.03 * (secs * 0.75 + i as f32).sin()).rem_euclid(1.0);
                let edge_x = ((0.27 - fx).max(fx - 0.73) / 0.08).clamp(0.0, 1.0);
                let top_y = ((0.28 - fy) / 0.10).clamp(0.0, 1.0);
                let vis = edge_x.max(top_y);
                if vis <= 0.01 {
                    continue;
                }
                let col = leaf_cols[i as usize % leaf_cols.len()];
                let rot = secs * (1.2 + rnd(i, 428) * 1.4) + i as f32;
                rot_ellipse(w, c.p(fx, fy), 4.8, 2.5, rot, Hsla { a: 0.58 * vis * k, ..col });
            }
            c.ground(w, hsla(0.05, 0.58, if dark { 0.26 } else { 0.58 }, if dark { 0.2 * k } else { 0.15 }), 0.1);
        }
        Scene::CrystalCave => {
            c.sky(w, hsla(0.74, 0.52, if dark { 0.16 } else { 0.52 }, if dark { 0.26 * k } else { 0.18 }), 0.72);
            // Dinding gua berfaset gelap di kiri & kanan
            let wall_d = hsla(0.72, 0.28, if dark { 0.2 } else { 0.38 }, 0.42 * k);
            let wall_l = hsla(0.7, 0.26, if dark { 0.3 } else { 0.48 }, 0.34 * k);
            poly(w, &[c.p(0.0, 0.0), c.p(0.14, 0.0), c.p(0.08, 0.28), c.p(0.13, 0.58), c.p(0.06, 0.88), c.p(0.0, 0.92)], hgrad(wall_d, wall_l));
            poly(w, &[c.p(1.0, 0.0), c.p(0.86, 0.0), c.p(0.92, 0.3), c.p(0.87, 0.6), c.p(0.94, 0.88), c.p(1.0, 0.92)], hgrad(wall_l, wall_d));
            // Langit-langit gua berstalaktit tajam bertingkat
            let rock = hsla(0.71, 0.26, if dark { 0.24 } else { 0.42 }, 0.44 * k);
            let rock_hi = hsla(0.68, 0.28, if dark { 0.36 } else { 0.54 }, 0.32 * k);
            for &(fx, w_f, h) in &[
                (0.04f32, 0.032f32, 0.16f32), (0.095, 0.025, 0.11), (0.15, 0.028, 0.14), (0.21, 0.018, 0.075),
                (0.79, 0.018, 0.08), (0.85, 0.028, 0.13), (0.905, 0.026, 0.16), (0.96, 0.032, 0.12),
            ] {
                poly(w, &[c.p(fx - w_f, 0.0), c.p(fx, h), c.p(fx + w_f, 0.0)], vgrad(rock, Hsla { a: rock.a * 0.75, ..rock }));
                poly(w, &[c.p(fx, 0.0), c.p(fx, h), c.p(fx + w_f * 0.5, 0.0)], rock_hi);
            }
            // Tetes air jatuh sesekali dari ujung stalaktit ke kolam bawah + riak lingkaran
            for (i, &(dx, start_y)) in [(0.15f32, 0.14f32), (0.85, 0.13)].iter().enumerate() {
                let cycle = (secs * 0.28 + i as f32 * 0.52) % 1.0;
                if cycle < 0.65 {
                    let t = cycle / 0.65;
                    let dy = start_y + t * t * (0.92 - start_y);
                    dot(w, c.p(dx, dy), 2.1, hsla(0.54, 0.75, 0.85, 0.68 * k));
                } else {
                    let rt = (cycle - 0.65) / 0.35;
                    arc_stroke(w, c.p(dx, 0.93), 4. + rt * 26., 1.8 + rt * 7.5, 0., TAU, 0., 1.3, hsla(0.54, 0.75, 0.82, 0.52 * (1. - rt) * k));
                }
            }
            // Kristal kecil menempel di dinding atas kiri & kanan
            for &(cx, cy, dir, hue) in &[(0.065f32, 0.38f32, 1.0f32, 0.54f32), (0.935, 0.42, -1.0, 0.8)] {
                let cc = hsla(hue, 0.8, if dark { 0.68 } else { 0.56 }, 0.52 * k);
                c.glow(w, c.p(cx + dir * 0.02, cy), m * 0.045, Hsla { a: 0.2 * k, ..cc });
                poly(w, &[c.p(cx, cy - 0.015), c.p(cx + dir * 0.045, cy - 0.03), c.p(cx + dir * 0.038, cy + 0.005), c.p(cx, cy + 0.018)], cc);
            }
            // 2 gugus kristal raksasa multifaset (ungu ametis, biru safir, toska) di kiri & kanan bawah
            let shards: &[(f32, f32, f32, f32, f32)] = &[
                // (base_fx, tip_fx, tip_fy, half_w, hue)
                (0.035, 0.025, 0.74, 0.024, 0.79),
                (0.075, 0.068, 0.68, 0.026, 0.76),
                (0.115, 0.135, 0.77, 0.022, 0.54),
                (0.145, 0.165, 0.84, 0.016, 0.61),
                (0.855, 0.835, 0.83, 0.016, 0.61),
                (0.885, 0.865, 0.76, 0.022, 0.53),
                (0.925, 0.932, 0.67, 0.027, 0.78),
                (0.965, 0.975, 0.75, 0.024, 0.82),
            ];
            for (i, &(bx, tx, ty, hw, hue)) in shards.iter().enumerate() {
                let pulse = 0.78 + 0.22 * (secs * 1.15 + i as f32 * 0.95).sin();
                let lit = hsla(hue, 0.82, if dark { 0.72 } else { 0.6 }, 0.54 * pulse * k);
                let shd = hsla(hue + 0.02, 0.74, if dark { 0.42 } else { 0.42 }, 0.48 * pulse * k);
                c.glow(w, c.p(tx, (ty + 0.96) * 0.5), m * 0.075, Hsla { a: 0.2 * pulse * k, ..lit });
                // sisi terang (kiri) & sisi gelap (kanan) multifaset
                poly(w, &[c.p(bx - hw, 0.96), c.p(tx - hw * 0.55, ty + 0.05), c.p(tx, ty), c.p(bx, 0.96)], vgrad(lit, clear(lit)));
                poly(w, &[c.p(bx, 0.96), c.p(tx, ty), c.p(tx + hw * 0.55, ty + 0.055), c.p(bx + hw, 0.96)], vgrad(shd, clear(shd)));
                if i == 1 || i == 2 || i == 5 || i == 6 {
                    c.star_sparkle(w, c.p(tx, ty), 4.5 + 2.5 * pulse, Hsla { l: 0.92, a: 0.72 * pulse * k, ..lit });
                }
            }
            // Kolam bawah dengan refleksi kristal & debu cahaya melayang
            c.ground(w, hsla(0.72, 0.42, if dark { 0.16 } else { 0.48 }, if dark { 0.26 * k } else { 0.18 }), 0.12);
            c.water_shimmer(w, 0.09, 0.91, 0.985, 0.065, 8, hsla(0.78, 0.8, 0.74, 0.42 * k), 428);
            c.water_shimmer(w, 0.91, 0.91, 0.985, 0.065, 8, hsla(0.54, 0.82, 0.74, 0.42 * k), 429);
            c.rising(w, 22, 0.015, 0.025, 0.8, 1.3, hsla(0.68, 0.75, 0.84, 0.42 * k), 430);
        }
        Scene::GlowwormCave => {
            c.sky(w, hsla(0.57, 0.62, if dark { 0.13 } else { 0.48 }, if dark { 0.28 * k } else { 0.18 }), 0.76);
            // Lengkungan langit-langit gua organik gelap + dinding batu kiri/kanan berundak
            let cave = hsla(0.59, 0.32, if dark { 0.14 } else { 0.34 }, if dark { 0.48 * k } else { 0.22 });
            let cave_edge = hsla(0.58, 0.3, if dark { 0.2 } else { 0.42 }, 0.36 * k);
            poly(
                w,
                &[
                    c.p(0.0, 0.0), c.p(1.0, 0.0), c.p(1.0, 0.26), c.p(0.86, 0.15), c.p(0.68, 0.09),
                    c.p(0.5, 0.075), c.p(0.32, 0.09), c.p(0.14, 0.15), c.p(0.0, 0.26),
                ],
                vgrad(cave, clear(cave)),
            );
            poly(w, &[c.p(0.0, 0.24), c.p(0.11, 0.34), c.p(0.07, 0.56), c.p(0.14, 0.78), c.p(0.19, 0.91), c.p(0.0, 0.94)], hgrad(cave, clear(cave)));
            poly(w, &[c.p(1.0, 0.24), c.p(0.89, 0.35), c.p(0.93, 0.58), c.p(0.86, 0.78), c.p(0.81, 0.91), c.p(1.0, 0.94)], hgrad(clear(cave), cave));
            // Stalaktit di sudut atas
            for &(fx, h) in &[(0.05f32, 0.18f32), (0.11, 0.15), (0.18, 0.11), (0.82, 0.11), (0.89, 0.15), (0.95, 0.18)] {
                poly(w, &[c.p(fx - 0.022, 0.0), c.p(fx, h), c.p(fx + 0.022, 0.0)], cave_edge);
            }
            // Ratusan cacing cahaya bioluminesensi + benang sutra vertikal menjuntai berkilau
            let glow_c = hsla(0.51, 0.88, if dark { 0.74 } else { 0.52 }, 1.);
            let mut silk_pb = PathBuilder::stroke(px(0.85));
            for i in 0..120u32 {
                let fx = rnd(i, 431);
                let arch = 0.08 + (fx - 0.5).powi(2) * 0.45;
                let fy = (rnd(i, 432).powf(1.25) * arch).min(0.27);
                let tw = 0.48 + 0.52 * (secs * (0.55 + rnd(i, 433) * 0.9) + i as f32).sin();
                let pt = c.p(fx, fy);
                let col = Hsla { h: 0.49 + rnd(i, 435) * 0.07, a: 0.68 * tw * k, ..glow_c };
                dot(w, pt, 0.85 + rnd(i, 434) * 1.5, col);
                if i % 6 == 0 {
                    c.glow(w, pt, 8.5, Hsla { a: 0.22 * tw * k, ..col });
                    let slen = 0.03 + rnd(i, 436) * 0.055;
                    let ssw = 0.002 * (secs + i as f32).sin();
                    silk_pb.move_to(pt);
                    silk_pb.line_to(c.p(fx + ssw, fy + slen));
                    dot(w, c.p(fx + ssw * 0.55, fy + slen * 0.55), 0.9, Hsla { a: 0.5 * tw * k, ..col });
                    dot(w, c.p(fx + ssw, fy + slen), 1.0, Hsla { a: 0.45 * tw * k, ..col });
                }
            }
            if let Ok(path) = silk_pb.build() {
                w.paint_path(path, hsla(0.51, 0.78, if dark { 0.82 } else { 0.58 }, 0.26 * k));
            }
            // Sungai bawah tanah gelap tenang + pantulan biru-toska & perahu kecil samar di kanan bawah
            let river = hsla(0.55, 0.65, if dark { 0.24 } else { 0.46 }, if dark { 0.3 * k } else { 0.2 });
            c.wave(w, 0.88, 0.006, 9., 0.32, 0., river);
            c.glow_ellipse(w, c.p(0.18, 0.94), bw * 0.14, bh * 0.04, hsla(0.5, 0.86, 0.68, 0.22 * k));
            c.glow_ellipse(w, c.p(0.82, 0.94), bw * 0.14, bh * 0.04, hsla(0.52, 0.86, 0.68, 0.22 * k));
            c.water_shimmer(w, 0.14, 0.9, 0.98, 0.09, 9, hsla(0.5, 0.85, 0.74, 0.44 * k), 437);
            c.water_shimmer(w, 0.84, 0.9, 0.98, 0.09, 9, hsla(0.52, 0.85, 0.74, 0.44 * k), 438);
            // Siluet perahu kecil meluncur sangat pelan melintasi sungai gua + spora bercahaya naik
            let bx = c.wrap_x(0.87, -0.0065, 0.06);
            let by = 0.905 + 0.004 * (secs * 0.9).sin();
            let boat = hsla(0.58, 0.28, if dark { 0.18 } else { 0.32 }, 0.58 * k);
            poly(w, &[c.p(bx - 0.036, by), c.p(bx + 0.034, by), c.p(bx + 0.022, by + 0.018), c.p(bx - 0.024, by + 0.018)], boat);
            c.glow(w, c.p(bx - 0.03, by - 0.006), 10., hsla(0.11, 0.9, 0.7, 0.28 * k));
            dot(w, c.p(bx - 0.03, by - 0.006), 1.8, hsla(0.12, 0.95, 0.78, 0.72 * k));
            c.rising(w, 16, 0.01, 0.018, 0.8, 1.3, hsla(0.51, 0.84, 0.78, 0.38 * k), 439);
        }
        Scene::LavaCave => {
            c.sky(w, hsla(0.02, 0.58, if dark { 0.15 } else { 0.48 }, if dark { 0.26 * k } else { 0.18 }), 0.68);
            let basalt = hsla(0.03, 0.22, if dark { 0.2 } else { 0.34 }, 0.46 * k);
            let basalt_hi = hsla(0.04, 0.26, if dark { 0.28 } else { 0.44 }, 0.36 * k);
            // Dinding basalt retak tajam & stalaktit di kiri/kanan atas
            poly(w, &[c.p(0.0, 0.0), c.p(0.18, 0.0), c.p(0.13, 0.18), c.p(0.07, 0.38), c.p(0.14, 0.64), c.p(0.18, 0.9), c.p(0.0, 0.92)], hgrad(basalt, basalt_hi));
            poly(w, &[c.p(1.0, 0.0), c.p(0.82, 0.0), c.p(0.87, 0.18), c.p(0.93, 0.4), c.p(0.86, 0.66), c.p(0.82, 0.9), c.p(1.0, 0.92)], hgrad(basalt_hi, basalt));
            for &(fx, h) in &[(0.05f32, 0.16f32), (0.12, 0.13), (0.19, 0.09), (0.81, 0.1), (0.88, 0.14), (0.95, 0.17)] {
                poly(w, &[c.p(fx - 0.025, 0.0), c.p(fx, h), c.p(fx + 0.025, 0.0)], basalt);
            }
            // Celah retakan magma bercahaya oranye-kuning di dinding kiri & kanan
            let mag_pulse = 0.76 + 0.24 * (secs * 1.5).sin();
            let mut crack_pb = PathBuilder::stroke(px(4.2));
            let mut core_pb = PathBuilder::stroke(px(1.6));
            let cracks: &[&[(f32, f32)]] = &[
                &[(0.02, 0.46), (0.06, 0.56), (0.045, 0.68), (0.09, 0.8), (0.11, 0.9)],
                &[(0.06, 0.56), (0.1, 0.62), (0.12, 0.72)],
                &[(0.98, 0.48), (0.94, 0.58), (0.955, 0.7), (0.91, 0.81), (0.89, 0.9)],
                &[(0.94, 0.58), (0.895, 0.65), (0.88, 0.74)],
            ];
            for segs in cracks {
                crack_pb.move_to(c.p(segs[0].0, segs[0].1));
                core_pb.move_to(c.p(segs[0].0, segs[0].1));
                for &(fx, fy) in &segs[1..] {
                    crack_pb.line_to(c.p(fx, fy));
                    core_pb.line_to(c.p(fx, fy));
                }
            }
            if let Ok(path) = crack_pb.build() {
                w.paint_path(path, hsla(0.05, 0.95, 0.56, 0.42 * mag_pulse * k));
            }
            if let Ok(path) = core_pb.build() {
                w.paint_path(path, hsla(0.12, 0.98, 0.76, 0.68 * mag_pulse * k));
            }
            // Sungai lava mengalir di bagian bawah (merah tua → oranye → kuning terang)
            let lava_deep = hsla(0.01, 0.9, if dark { 0.42 } else { 0.48 }, if dark { 0.34 * k } else { 0.22 });
            let lava_hot = hsla(0.07, 0.96, 0.58, if dark { 0.36 * k } else { 0.22 });
            let lava_core = hsla(0.12, 0.98, 0.72, 0.38 * mag_pulse * k);
            c.ground(w, lava_deep, 0.18);
            c.wave(w, 0.89, 0.008, 10., 0.35, 0., lava_hot);
            c.wave(w, 0.935, 0.006, 14., 0.5, 1.5, lava_core);
            // Kerak batu hitam mengapung bergeser pelan di atas sungai lava
            let crust = hsla(0.02, 0.2, if dark { 0.14 } else { 0.28 }, 0.62 * k);
            for i in 0..6u32 {
                let cx = (i as f32 * 0.18 + secs * 0.012) % 1.12 - 0.06;
                let cy = 0.915 + (i % 2) as f32 * 0.032;
                let rx = bw * (0.026 + rnd(i, 441) * 0.018);
                ellipse(w, c.p(cx, cy), rx, bh * 0.012, crust);
            }
            // Pijar panas berdenyut lembut + 36 bara api & asap tipis naik dari tepi
            c.glow_ellipse(w, c.p(0.12, 0.94), bw * 0.16, bh * 0.09, hsla(0.06, 0.95, 0.6, 0.26 * mag_pulse * k));
            c.glow_ellipse(w, c.p(0.88, 0.94), bw * 0.16, bh * 0.09, hsla(0.06, 0.95, 0.6, 0.26 * mag_pulse * k));
            c.smoke_plume(w, 0.11, 0.86, 0.03, 0.36, 5, hsla(0.04, 0.18, if dark { 0.45 } else { 0.42 }, 0.18 * k), 0.07, 442);
            c.smoke_plume(w, 0.89, 0.86, -0.03, 0.36, 5, hsla(0.04, 0.18, if dark { 0.45 } else { 0.42 }, 0.18 * k), 0.075, 443);
            c.rising(w, 36, 0.035, 0.065, 0.9, 1.8, hsla(0.09, 0.96, 0.7, 0.6 * k), 440);
        }
        Scene::DeepOcean => {
            let top = hsla(0.58, 0.7, if dark { 0.18 } else { 0.5 }, if dark { 0.26 * k } else { 0.16 });
            let bot = hsla(0.64, 0.74, if dark { 0.09 } else { 0.36 }, if dark { 0.32 * k } else { 0.2 });
            w.paint_quad(fill(c.b, vgrad(top, bot)));
            // Berkas cahaya tipis nyaris sirna dari permukaan jauh
            c.rays(w, 0.08, 3, 0.12, hsla(0.54, 0.6, 0.82, 0.038 * k));
            // Siluet karang laut dalam & celah hidrotermal kecil di sudut bawah
            let reef = hsla(0.63, 0.38, if dark { 0.15 } else { 0.34 }, 0.44 * k);
            poly(w, &[c.p(0.0, 1.0), c.p(0.0, 0.82), c.p(0.06, 0.86), c.p(0.11, 0.79), c.p(0.15, 0.89), c.p(0.22, 1.0)], reef);
            poly(w, &[c.p(1.0, 1.0), c.p(1.0, 0.84), c.p(0.93, 0.88), c.p(0.88, 0.81), c.p(0.84, 0.91), c.p(0.78, 1.0)], reef);
            // Celah hidrotermal kecil mengeluarkan gelembung & pendar mineral hangat samar
            c.glow(w, c.p(0.11, 0.8), 16., hsla(0.06, 0.85, 0.58, 0.16 * k));
            c.smoke_plume(w, 0.11, 0.79, 0.015, 0.22, 4, hsla(0.6, 0.3, 0.55, 0.14 * k), 0.08, 444);
            // 3 ubur-ubur bioluminesensi rinci di tepi kiri & kanan
            for (i, &(fx, base_y, hue, sc)) in [(0.085f32, 0.34f32, 0.86f32, 1.0f32), (0.16, 0.56, 0.56, 0.78), (0.905, 0.43, 0.5, 0.96)].iter().enumerate() {
                let phase = secs * 1.15 + i as f32 * 2.1;
                let fy = base_y + 0.026 * (secs * 0.65 + i as f32 * 1.9).sin();
                let flex = 1.0 + 0.14 * phase.sin();
                let rx = m * 0.032 * sc * flex;
                let ry = m * 0.022 * sc / flex.sqrt();
                let pt = c.p(fx, fy);
                let col = hsla(hue, 0.84, if dark { 0.72 } else { 0.56 }, 0.48 * k);
                c.glow(w, pt, m * 0.09 * sc, Hsla { a: 0.22 * k, ..col });
                // 6 tentakel melengkung berombak halus (digabung 1 stroke)
                let mut tpb = PathBuilder::stroke(px(1.35 * sc));
                for t in 0..6 {
                    let off = (t as f32 - 2.5) * rx * 0.32;
                    let len = m * (0.072 + (t % 2) as f32 * 0.022) * sc;
                    let sw = 6.5 * (secs * 1.3 + t as f32 * 0.9 + i as f32).sin();
                    tpb.move_to(point(pt.x + px(off), pt.y + px(ry * 0.55)));
                    tpb.curve_to(
                        point(pt.x + px(off * 1.15 + sw), pt.y + px(ry * 0.55 + len)),
                        point(pt.x + px(off * 0.9 - sw * 0.7), pt.y + px(ry * 0.55 + len * 0.5)),
                    );
                }
                if let Ok(path) = tpb.build() {
                    w.paint_path(path, Hsla { a: col.a * 0.72, ..col });
                }
                // Lonceng kubah transparan 2 lapis + rim bercahaya
                ellipse(w, pt, rx, ry, vgrad(col, Hsla { a: col.a * 0.25, ..col }));
                ellipse(w, point(pt.x, pt.y - px(ry * 0.15)), rx * 0.62, ry * 0.58, Hsla { l: 0.84, a: col.a * 0.55, ..col });
                arc_stroke(w, point(pt.x, pt.y + px(ry * 0.32)), rx * 0.95, ry * 0.35, 0.15, PI - 0.15, 0., 1.8, Hsla { l: 0.88, a: 0.68 * k, ..col });
            }
            // Ikan kecil bioluminesensi (lanternfish/angler mungil) di pita bawah
            for (i, &(y0, dir, hue)) in [(0.77f32, 1.0f32, 0.52f32), (0.84, -1.0, 0.48)].iter().enumerate() {
                let raw = (secs * (0.03 + i as f32 * 0.01) + i as f32 * 0.5) % 1.0;
                let fx = if dir > 0. { -0.05 + raw * 1.1 } else { 1.05 - raw * 1.1 };
                let fy = y0 + 0.012 * (secs * 0.9 + i as f32 * 2.).sin();
                let fp = c.p(fx, fy);
                let fc = hsla(hue, 0.8, if dark { 0.66 } else { 0.48 }, 0.54 * k);
                ellipse(w, fp, 6.5, 3.2, fc);
                poly(w, &[point(fp.x - px(dir * 5.5), fp.y), point(fp.x - px(dir * 10.5), fp.y - px(3.5)), point(fp.x - px(dir * 10.5), fp.y + px(3.5))], fc);
                let lure = point(fp.x + px(dir * 9.), fp.y - px(3.5));
                let mut stalk = PathBuilder::stroke(px(1.1));
                stalk.move_to(point(fp.x + px(dir * 3.2), fp.y - px(2.0)));
                stalk.curve_to(lure, point(fp.x + px(dir * 7.2), fp.y - px(7.5)));
                if let Ok(path) = stalk.build() {
                    w.paint_path(path, Hsla { l: 0.82, a: 0.65 * k, ..fc });
                }
                c.glow(w, lure, 7., Hsla { l: 0.88, a: 0.35 * k, ..fc });
                dot(w, lure, 1.4, Hsla { l: 0.92, a: 0.85 * k, ..fc });
            }
            // Salju laut (marine snow) & gelembung melayang
            c.falling(w, 34, 0.012, 0.018, 0.6, 0.9, 0.012, hsla(0.54, 0.3, 0.86, 0.28 * k), 446);
            c.rising(w, 28, 0.022, 0.04, 1.0, 1.8, hsla(0.52, 0.78, 0.82, 0.42 * k), 445);
        }
        Scene::OpenSea => {
            c.sky(w, hsla(0.56, 0.66, if dark { 0.25 } else { 0.68 }, if dark { 0.24 * k } else { 0.18 }), 0.62);
            // Matahari tinggi berkilau di kanan atas
            c.sun_orb(w, 0.86, 0.14, m * 0.045, hsla(0.13, 0.92, if dark { 0.78 } else { 0.66 }, 0.52 * k));
            // Awan fluffy berlapis melintas mulus satu arah
            let cl_c = hsla(0.56, 0.18, 0.96, if dark { 0.24 * k } else { 0.34 });
            c.cloud_drift(w, 0.15, 0.14, 0.0052, bw * 0.1, bh * 0.048, cl_c);
            c.cloud_drift(w, 0.42, 0.1, 0.0038, bw * 0.075, bh * 0.036, Hsla { a: cl_c.a * 0.7, ..cl_c });
            c.cloud_drift(w, 0.72, 0.16, 0.0046, bw * 0.085, bh * 0.04, Hsla { a: cl_c.a * 0.85, ..cl_c });
            // Kawanan burung camar terbang mulus melintasi samudra
            let gull = hsla(0.58, 0.2, if dark { 0.88 } else { 0.32 }, 0.5 * k);
            c.birds_flock(w, 4, 0.2, 0.017, 1.0, 5.6, gull, 447);
            // Perahu layar lengkap bertiang berlayar mulus satu arah di horizon
            let sx = c.wrap_x(0.14, 0.0085, 0.06);
            let ship_c = hsla(0.58, 0.35, if dark { 0.48 } else { 0.36 }, 0.48 * k);
            c.sailboat(w, sx, 0.725, (m * 0.022).clamp(11.0, 20.0), 1.0, ship_c, hsla(0.12, 0.2, 0.96, 0.56 * k), 0.4);
            // 5 lapis ombak samudra parallax + buih putih tipis di puncak gelombang
            let foam = hsla(0.55, 0.25, 0.97, 0.42 * k);
            for l in 0..5 {
                let lf = l as f32;
                let base = 0.725 + lf * 0.052;
                let amp = 0.008 + lf * 0.0022;
                let freq = 9. + lf * 2.6;
                let spd = 0.42 + lf * 0.16;
                let ph = lf * 1.45;
                let col = hsla(0.56 + lf * 0.012, 0.62, if dark { 0.36 - lf * 0.04 } else { 0.54 - lf * 0.045 }, if dark { (0.14 + lf * 0.035) * k } else { 0.11 + lf * 0.025 });
                c.wave(w, base, amp, freq, spd, ph, col);
                if l >= 1 {
                    let mut fpb = PathBuilder::stroke(px(1.2 + lf * 0.25));
                    for s in 0..=44 {
                        let fx = s as f32 / 44.;
                        let y = base + amp * (fx * freq + secs * spd + ph).sin();
                        if s == 0 {
                            fpb.move_to(c.p(fx, y));
                        } else {
                            fpb.line_to(c.p(fx, y));
                        }
                    }
                    if let Ok(path) = fpb.build() {
                        w.paint_path(path, Hsla { a: foam.a * (0.45 + lf * 0.14), ..foam });
                    }
                }
            }
            // Refleksi matahari berkilau memanjang di permukaan laut + percikan kabut laut halus
            c.water_shimmer(w, 0.85, 0.74, 0.97, 0.065, 14, hsla(0.13, 0.88, 0.86, 0.48 * k), 448);
            c.rising(w, 16, 0.02, 0.03, 0.7, 1.1, hsla(0.55, 0.3, 0.95, 0.3 * k), 449);
        }
        Scene::KelpForest => {
            let top = hsla(0.47, 0.66, if dark { 0.24 } else { 0.56 }, if dark { 0.24 * k } else { 0.16 });
            let bot = hsla(0.53, 0.66, if dark { 0.13 } else { 0.42 }, if dark { 0.28 * k } else { 0.18 });
            w.paint_quad(fill(c.b, vgrad(top, bot)));
            // 5 berkas sinar matahari bergoyang menembus air
            c.rays(w, 0.05, 5, 0.19, hsla(0.45, 0.68, 0.86, 0.065 * k));
            // 3 lapis hutan rumput laut raksasa di kiri & kanan (batang + gelembung pangkal + helai daun)
            let kelp_layers: &[(Hsla, f32, &[f32])] = &[
                (hsla(0.41, 0.48, if dark { 0.32 } else { 0.46 }, 0.24 * k), 2.5, &[0.02, 0.07, 0.13, 0.185, 0.815, 0.87, 0.93, 0.98]),
                (hsla(0.37, 0.54, if dark { 0.38 } else { 0.4 }, 0.36 * k), 3.6, &[0.045, 0.105, 0.16, 0.84, 0.895, 0.955]),
                (hsla(0.34, 0.6, if dark { 0.42 } else { 0.34 }, 0.48 * k), 4.6, &[0.03, 0.085, 0.915, 0.97]),
            ];
            for (li, &(kcol, thick, xs)) in kelp_layers.iter().enumerate() {
                let bladder_c = Hsla { h: 0.28, l: (kcol.l + 0.12).min(0.82), a: kcol.a * 1.05, ..kcol };
                let mut spb = PathBuilder::stroke(px(thick));
                for (si, &fx) in xs.iter().enumerate() {
                    let seed = (li as u32) * 23 + si as u32;
                    let hgt = 0.42 + rnd(seed, 451) * 0.28;
                    spb.move_to(c.p(fx, 1.0));
                    for s in 1..=10 {
                        let sf = s as f32 / 10.;
                        let sx = fx + (0.016 + li as f32 * 0.004) * sf * (secs * 0.95 + sf * 4.8 + seed as f32).sin();
                        let sy = 1.0 - hgt * sf;
                        let pt = c.p(sx, sy);
                        spb.line_to(pt);
                        if s >= 2 && s <= 9 && (li >= 1 || s % 2 == 0) {
                            let side = if (s + si) % 2 == 0 { 1.0 } else { -1.0 };
                            let bsz = (8.5 + li as f32 * 3.5) * (1. - sf * 0.35);
                            dot(w, point(pt.x + px(side * 2.5), pt.y), 2.1 + li as f32 * 0.4, bladder_c);
                            rot_ellipse(w, point(pt.x + px(side * (bsz * 0.95)), pt.y - px(2.)), bsz, bsz * 0.32, side * -0.45, kcol);
                        }
                    }
                }
                if let Ok(path) = spb.build() {
                    w.paint_path(path, kcol);
                }
            }
            // Batu karang & anemon laut di sudut bawah kiri/kanan
            let rock = hsla(0.52, 0.3, if dark { 0.2 } else { 0.38 }, 0.46 * k);
            c.hill(w, 0.06, 0.14, 0.1, rock);
            c.hill(w, 0.94, 0.14, 0.1, rock);
            for &(ax, hue) in &[(0.11f32, 0.92f32), (0.89, 0.06)] {
                let ac = hsla(hue, 0.78, if dark { 0.64 } else { 0.56 }, 0.56 * k);
                let mut apb = PathBuilder::stroke(px(2.0));
                for t in -3..=3 {
                    let tf = t as f32;
                    let sw = 3.5 * (secs * 1.4 + tf * 0.7).sin();
                    let root = c.p(ax + tf * 0.004, 0.96);
                    let tip = point(root.x + px(tf * 3.8 + sw), root.y - px(18. - tf.abs() * 1.6));
                    apb.move_to(root);
                    apb.curve_to(tip, point(root.x + px(tf * 1.5), root.y - px(10.)));
                    dot(w, tip, 1.8, Hsla { l: 0.82, ..ac });
                }
                if let Ok(path) = apb.build() {
                    w.paint_path(path, ac);
                }
            }
            // 4 ikan kecil berenang di pita aman bawah (fy 0.66..0.84)
            for (i, &(y0, dir, hue, spd)) in [(0.68f32, 1.0f32, 0.1f32, 0.042f32), (0.73, -1.0, 0.14, 0.036), (0.79, 1.0, 0.54, 0.048), (0.83, -1.0, 0.05, 0.032)].iter().enumerate() {
                let raw = (secs * spd + rnd(i as u32, 453)) % 1.0;
                let fx = if dir > 0. { -0.04 + raw * 1.08 } else { 1.04 - raw * 1.08 };
                let fy = y0 + 0.01 * (secs * 1.1 + i as f32 * 1.7).sin();
                let fp = c.p(fx, fy);
                let fc = hsla(hue, 0.82, if dark { 0.66 } else { 0.52 }, 0.58 * k);
                ellipse(w, fp, 6.2, 3.3, fc);
                poly(w, &[point(fp.x - px(dir * 5.), fp.y), point(fp.x - px(dir * 9.5), fp.y - px(3.4)), point(fp.x - px(dir * 9.5), fp.y + px(3.4))], fc);
                dot(w, point(fp.x + px(dir * 3.), fp.y - px(0.8)), 1.0, hsla(0., 0., 0.12, 0.7 * k));
            }
            // Puluhan gelembung udara bertepi cincin naik
            let bub_fill = hsla(0.5, 0.55, 0.9, 0.2 * k);
            let bub_rim = hsla(0.5, 0.5, 0.96, 0.52 * k);
            for i in 0..26u32 {
                let raw = rnd(i, 456);
                let side = if raw < 0.5 { raw * 0.44 } else { 0.78 + (raw - 0.5) * 0.44 };
                let fy = 1.02 - (rnd(i, 457) + secs * (0.03 + rnd(i, 458) * 0.045)) % 1.06;
                let fx = side + 0.012 * (secs * 1.1 + i as f32).sin();
                let r = 2.0 + rnd(i, 459) * 3.0;
                let bp = c.p(fx, fy);
                dot(w, bp, r, bub_fill);
                arc_stroke(w, bp, r, r, 0., TAU, 0., 1.0, bub_rim);
            }
        }
        Scene::ArcticIce => {
            c.sky(w, hsla(0.56, 0.52, if dark { 0.22 } else { 0.72 }, if dark { 0.24 * k } else { 0.18 }), 0.62);
            // Pita aurora tipis samar di sepertiga atas
            for band in 0..2 {
                let bf = band as f32;
                let acol = hsla(0.45 + bf * 0.12, 0.78, if dark { 0.64 } else { 0.56 }, if dark { 0.18 * k } else { 0.11 });
                let mut pts = Vec::with_capacity(64);
                for s in 0..=30 {
                    let fx = s as f32 / 30.;
                    let y = 0.09 + bf * 0.045 + 0.022 * (fx * 5. + secs * 0.25 + bf * 2.).sin() + 0.01 * (fx * 11. - secs * 0.18).cos();
                    pts.push(c.p(fx, y));
                }
                for s in (0..=30).rev() {
                    let fx = s as f32 / 30.;
                    let y = 0.16 + bf * 0.045 + 0.02 * (fx * 4.5 + secs * 0.22 + bf * 2. + 1.).sin();
                    pts.push(c.p(fx, y));
                }
                poly(w, &pts, vgrad(clear(acol), acol));
            }
            // Bagian es terendam samar di bawah permukaan air
            let sub = hsla(0.53, 0.65, if dark { 0.42 } else { 0.6 }, 0.22 * k);
            poly(w, &[c.p(-0.01, 0.87), c.p(0.21, 0.87), c.p(0.16, 0.97), c.p(0.05, 0.99), c.p(-0.01, 0.94)], vgrad(sub, clear(sub)));
            poly(w, &[c.p(0.79, 0.87), c.p(1.01, 0.87), c.p(1.01, 0.96), c.p(0.91, 0.99), c.p(0.83, 0.95)], vgrad(sub, clear(sub)));
            // 2 gunung es (iceberg) multifaset di kiri & kanan
            let ice_lit = hsla(0.54, 0.42, if dark { 0.84 } else { 0.95 }, if dark { 0.38 * k } else { 0.48 });
            let ice_mid = hsla(0.55, 0.52, if dark { 0.6 } else { 0.74 }, 0.34 * k);
            let ice_shd = hsla(0.57, 0.56, if dark { 0.4 } else { 0.58 }, 0.34 * k);
            // Iceberg kiri
            poly(w, &[c.p(-0.02, 0.88), c.p(0.055, 0.61), c.p(0.11, 0.7), c.p(0.15, 0.67), c.p(0.21, 0.88)], vgrad(ice_lit, ice_mid));
            poly(w, &[c.p(0.055, 0.61), c.p(0.095, 0.88), c.p(0.21, 0.88), c.p(0.15, 0.67), c.p(0.11, 0.7)], vgrad(ice_shd, clear(ice_shd)));
            // Iceberg kanan
            poly(w, &[c.p(0.79, 0.88), c.p(0.85, 0.68), c.p(0.905, 0.72), c.p(0.955, 0.56), c.p(1.02, 0.88)], vgrad(ice_lit, ice_mid));
            poly(w, &[c.p(0.955, 0.56), c.p(0.93, 0.88), c.p(1.02, 0.88)], vgrad(ice_shd, clear(ice_shd)));
            // Laut kutub bergelombang + refleksi es
            c.wave(w, 0.86, 0.007, 11., 0.35, 0., hsla(0.58, 0.58, if dark { 0.3 } else { 0.54 }, if dark { 0.28 * k } else { 0.18 }));
            c.wave(w, 0.915, 0.006, 14., 0.45, 1.9, hsla(0.59, 0.56, if dark { 0.24 } else { 0.48 }, if dark { 0.28 * k } else { 0.18 }));
            c.water_shimmer(w, 0.1, 0.88, 0.97, 0.08, 8, hsla(0.54, 0.5, 0.9, 0.36 * k), 461);
            c.water_shimmer(w, 0.9, 0.88, 0.97, 0.08, 8, hsla(0.54, 0.5, 0.9, 0.36 * k), 462);
            // Bongkahan es mengapung (ice floe) bergerak sangat pelan
            for i in 0..4u32 {
                let fx = (0.08 + i as f32 * 0.26 + secs * 0.007) % 1.12 - 0.06;
                let fy = 0.895 + (i % 2) as f32 * 0.04;
                let w_f = 0.032 + rnd(i, 463) * 0.022;
                poly(w, &[c.p(fx - w_f, fy), c.p(fx + w_f, fy), c.p(fx + w_f * 0.85, fy + 0.011), c.p(fx - w_f * 0.85, fy + 0.011)], ice_lit);
                poly(w, &[c.p(fx - w_f * 0.85, fy + 0.011), c.p(fx + w_f * 0.85, fy + 0.011), c.p(fx + w_f * 0.72, fy + 0.02), c.p(fx - w_f * 0.72, fy + 0.02)], ice_mid);
            }
            // Kilau kristal es di udara & salju halus turun
            for i in 0..8u32 {
                let fx = if i < 4 { 0.04 + rnd(i, 464) * 0.18 } else { 0.78 + rnd(i, 464) * 0.18 };
                let fy = 0.24 + rnd(i, 465) * 0.52;
                let tw = 0.35 + 0.65 * ((secs * 1.4 + i as f32 * 1.7).sin() * 0.5 + 0.5);
                c.star_sparkle(w, c.p(fx, fy), 3.4, hsla(0.54, 0.4, 0.96, 0.58 * tw * k));
            }
            c.falling(w, 34, 0.035, 0.045, 0.9, 1.5, 0.018, hsla(0.55, 0.22, 0.96, 0.44 * k), 460);
        }
        Scene::Glacier => {
            // Lanskap gletser megah dengan gerak kutub halus: awan tipis, burung laut, kabut es, & kilau salju
            c.sky(w, hsla(0.55, 0.58, if dark { 0.26 } else { 0.74 }, if dark { 0.24 * k } else { 0.18 }), 0.64);
            // Matahari kutub rendah dengan halo atmosfer cincin tipis
            let sun = hsla(0.13, 0.52, if dark { 0.88 } else { 0.76 }, 0.48 * k);
            c.sun_orb(w, 0.15, 0.16, m * 0.038, sun);
            arc_stroke(w, c.p(0.15, 0.16), m * 0.085, m * 0.085, 0., TAU, 0., 1.2, Hsla { a: 0.22 * k, ..sun });
            // Awan kutub & kabut tinggi melintas sangat pelan + burung laut melayang
            let cir = hsla(0.55, 0.2, 0.96, if dark { 0.2 * k } else { 0.28 });
            c.cloud_drift(w, 0.32, 0.12, 0.0038, bw * 0.11, bh * 0.024, cir);
            c.cloud_drift(w, 0.76, 0.15, 0.003, bw * 0.12, bh * 0.026, Hsla { a: cir.a * 0.85, ..cir });
            c.birds_flock(w, 3, 0.2, 0.014, 1.0, 5.2, hsla(0.58, 0.24, if dark { 0.88 } else { 0.32 }, 0.42 * k), 466);
            // Puncak pegunungan es jauh di tepi kiri & kanan
            let far_ice = hsla(0.56, 0.46, if dark { 0.42 } else { 0.68 }, if dark { 0.26 * k } else { 0.18 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.52), (0.08, 0.42), (0.16, 0.5), (0.24, 0.64), (0.31, 0.85), (0.69, 0.85), (0.76, 0.62), (0.84, 0.46), (0.93, 0.39), (1.0, 0.48)],
                far_ice,
                clear(far_ice),
            );
            // Dinding gletser raksasa berlapis dengan bidang terang-gelap, serac es, & celah crevasse biru-safir
            let lit = hsla(0.53, 0.46, if dark { 0.84 } else { 0.94 }, if dark { 0.42 * k } else { 0.48 });
            let mid = hsla(0.55, 0.58, if dark { 0.56 } else { 0.72 }, 0.38 * k);
            let shd = hsla(0.58, 0.66, if dark { 0.34 } else { 0.52 }, 0.42 * k);
            let crev = hsla(0.61, 0.78, if dark { 0.22 } else { 0.38 }, 0.56 * k);
            // Gletser kiri (puncak serac bergerigi + bidang faset)
            poly(w, &[c.p(0.0, 0.86), c.p(0.0, 0.48), c.p(0.05, 0.52), c.p(0.09, 0.46), c.p(0.14, 0.57), c.p(0.18, 0.54), c.p(0.24, 0.86)], vgrad(lit, mid));
            poly(w, &[c.p(0.09, 0.46), c.p(0.11, 0.86), c.p(0.24, 0.86), c.p(0.18, 0.54), c.p(0.14, 0.57)], hgrad(shd, clear(shd)));
            // Celah crevasse kiri
            poly(w, &[c.p(0.04, 0.54), c.p(0.065, 0.78), c.p(0.052, 0.82), c.p(0.028, 0.6)], crev);
            poly(w, &[c.p(0.135, 0.59), c.p(0.165, 0.84), c.p(0.15, 0.85), c.p(0.125, 0.64)], crev);
            // Gletser kanan (puncak serac + bidang faset + crevasse)
            poly(w, &[c.p(0.76, 0.86), c.p(0.82, 0.56), c.p(0.86, 0.6), c.p(0.91, 0.45), c.p(0.95, 0.5), c.p(1.0, 0.44), c.p(1.0, 0.86)], vgrad(lit, mid));
            poly(w, &[c.p(0.76, 0.86), c.p(0.82, 0.56), c.p(0.86, 0.6), c.p(0.89, 0.86)], hgrad(clear(shd), shd));
            poly(w, &[c.p(0.905, 0.48), c.p(0.87, 0.83), c.p(0.888, 0.84), c.p(0.92, 0.54)], crev);
            poly(w, &[c.p(0.96, 0.52), c.p(0.935, 0.78), c.p(0.95, 0.79), c.p(0.975, 0.58)], crev);
            // Garis punggungan es tajam (1 stroke)
            let mut rpb = PathBuilder::stroke(px(1.3));
            rpb.move_to(c.p(0.0, 0.48));
            rpb.line_to(c.p(0.05, 0.52));
            rpb.line_to(c.p(0.09, 0.46));
            rpb.line_to(c.p(0.14, 0.57));
            rpb.line_to(c.p(0.18, 0.54));
            rpb.line_to(c.p(0.24, 0.86));
            rpb.move_to(c.p(0.76, 0.86));
            rpb.line_to(c.p(0.82, 0.56));
            rpb.line_to(c.p(0.86, 0.6));
            rpb.line_to(c.p(0.91, 0.45));
            rpb.line_to(c.p(0.95, 0.5));
            rpb.line_to(c.p(1.0, 0.44));
            if let Ok(path) = rpb.build() {
                w.paint_path(path, hsla(0.53, 0.3, 0.98, 0.55 * k));
            }
            // Danau glasial biru-susu tenang + kabut dingin tipis + kilau air + bongkahan es + butiran salju
            c.mist_band(w, 0.83, 0.007, 0.06, 0.08, hsla(0.54, 0.28, 0.95, 0.12 * k), 0.5);
            let lake = hsla(0.52, 0.54, if dark { 0.34 } else { 0.66 }, if dark { 0.3 * k } else { 0.2 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.86), size(px(bw), px(bh * 0.14))), vgrad(lake, Hsla { l: (lake.l * 0.72).clamp(0.1, 0.8), ..lake })));
            let refl = hsla(0.53, 0.45, if dark { 0.72 } else { 0.92 }, 0.18 * k);
            poly(w, &[c.p(0.0, 0.86), c.p(0.22, 0.86), c.p(0.14, 0.98), c.p(0.06, 0.99), c.p(0.0, 0.97)], vgrad(refl, clear(refl)));
            poly(w, &[c.p(0.78, 0.86), c.p(1.0, 0.86), c.p(1.0, 0.98), c.p(0.91, 0.99), c.p(0.84, 0.96)], vgrad(refl, clear(refl)));
            c.water_shimmer(w, 0.14, 0.875, 0.97, 0.075, 7, hsla(0.54, 0.45, 0.94, 0.36 * k), 467);
            c.water_shimmer(w, 0.86, 0.875, 0.97, 0.075, 7, hsla(0.54, 0.45, 0.94, 0.36 * k), 468);
            for &(ix, iy, iw) in &[(0.11f32, 0.91f32, 0.036f32), (0.21, 0.945, 0.024), (0.81, 0.935, 0.032), (0.91, 0.905, 0.028)] {
                poly(w, &[c.p(ix - iw, iy), c.p(ix + iw, iy), c.p(ix + iw * 0.75, iy + 0.012), c.p(ix - iw * 0.75, iy + 0.012)], lit);
            }
            for i in 0..6u32 {
                let fx = if i < 3 { 0.04 + rnd(i, 469) * 0.17 } else { 0.79 + rnd(i, 469) * 0.17 };
                let fy = 0.48 + rnd(i, 470) * 0.34;
                let tw = 0.35 + 0.65 * ((secs * 1.2 + i as f32 * 1.9).sin() * 0.5 + 0.5);
                c.star_sparkle(w, c.p(fx, fy), 3.0, hsla(0.54, 0.35, 0.98, 0.52 * tw * k));
            }
            c.falling(w, 20, 0.016, 0.022, 0.7, 1.0, 0.014, hsla(0.54, 0.25, 0.98, 0.34 * k), 471);
        }
        Scene::DesertDunes => {
            c.sky(w, hsla(0.1, 0.68, if dark { 0.26 } else { 0.72 }, if dark { 0.24 * k } else { 0.18 }), 0.6);
            c.sun_orb(w, 0.85, 0.16, m * 0.052, hsla(0.1, 0.92, if dark { 0.7 } else { 0.58 }, 0.54 * k));
            let dcl = hsla(0.11, 0.45, 0.94, 0.2 * k);
            c.cloud_drift(w, 0.18, 0.14, 0.0044, bw * 0.12, bh * 0.024, dcl);
            c.cloud_drift(w, 0.68, 0.11, 0.0036, bw * 0.09, bh * 0.018, dcl);
            // Elang gurun melayang jauh di langit atas
            c.birds_flock(w, 2, 0.18, 0.016, -1.0, 6.2, hsla(0.05, 0.38, if dark { 0.8 } else { 0.28 }, 0.46 * k), 474);
            // 4 lapis bukit pasir berombak asimetris (sisi terang keemasan + bayangan terakota tajam)
            let far_d = hsla(0.09, 0.54, if dark { 0.42 } else { 0.72 }, if dark { 0.24 * k } else { 0.17 });
            let mid_lit = hsla(0.1, 0.66, if dark { 0.5 } else { 0.7 }, if dark { 0.3 * k } else { 0.2 });
            let mid_shd = hsla(0.06, 0.64, if dark { 0.3 } else { 0.48 }, if dark { 0.32 * k } else { 0.22 });
            let near_lit = hsla(0.09, 0.64, if dark { 0.44 } else { 0.64 }, if dark { 0.34 * k } else { 0.22 });
            let near_shd = hsla(0.05, 0.66, if dark { 0.24 } else { 0.42 }, if dark { 0.36 * k } else { 0.22 });
            let far_pts: [(f32, f32); 6] = [(0.0, 0.78), (0.14, 0.73), (0.32, 0.85), (0.68, 0.86), (0.86, 0.72), (1.0, 0.77)];
            c.mountain_ridge(w, &far_pts, far_d, clear(far_d));
            // Siluet karavan unta berjalan perlahan menapaki punggungan bukit pasir jauh (wrap mulus lewat c.wrap_x)
            let car_c = hsla(0.05, 0.45, if dark { 0.22 } else { 0.32 }, 0.54 * k);
            let ridge_y = |x: f32| -> f32 {
                let xc = x.clamp(0.0, 1.0);
                for seg in far_pts.windows(2) {
                    let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
                    if xc <= x1 {
                        let t = (xc - x0) / (x1 - x0).max(0.001);
                        return y0 + (y1 - y0) * t;
                    }
                }
                far_pts[far_pts.len() - 1].1
            };
            let lead_x = c.wrap_x(0.84, -0.007, 0.06);
            for i in 0..3u32 {
                let cx = (lead_x + i as f32 * 0.024 + 0.06).rem_euclid(1.12) - 0.06;
                let cy = ridge_y(cx) + 0.002 * (secs * 3.0 + i as f32 * 1.4).sin();
                let p = c.p(cx, cy);
                ellipse(w, point(p.x, p.y - px(4.)), 4.5, 2.6, car_c);
                dot(w, point(p.x - px(4.5), p.y - px(6.2)), 1.5, car_c);
                w.paint_quad(fill(Bounds::new(point(p.x - px(3.), p.y - px(2.)), size(px(1.2), px(4.5))), car_c));
                w.paint_quad(fill(Bounds::new(point(p.x + px(2.), p.y - px(2.)), size(px(1.2), px(4.5))), car_c));
            }
            // Dune tengah kanan (terang + sisi bayangan kiri punggungan)
            poly(w, &[c.p(0.62, 1.0), c.p(0.84, 0.77), c.p(1.0, 0.83), c.p(1.0, 1.0)], vgrad(mid_lit, near_lit));
            poly(w, &[c.p(0.62, 1.0), c.p(0.84, 0.77), c.p(0.79, 0.88), c.p(0.76, 1.0)], vgrad(mid_shd, clear(mid_shd)));
            // Dune depan kiri + bayangan punggungan
            poly(w, &[c.p(0.0, 1.0), c.p(0.0, 0.8), c.p(0.18, 0.83), c.p(0.36, 1.0)], vgrad(near_lit, mid_shd));
            poly(w, &[c.p(0.0, 1.0), c.p(0.0, 0.8), c.p(0.18, 0.83), c.p(0.12, 0.93), c.p(0.08, 1.0)], vgrad(near_shd, clear(near_shd)));
            // 2 kaktus saguaro rinci berlengan & berbatang beralur di kiri bawah + semak kering & batu gurun
            let cac = hsla(0.34, 0.48, if dark { 0.36 } else { 0.36 }, 0.54 * k);
            let rib = hsla(0.32, 0.4, if dark { 0.52 } else { 0.48 }, 0.42 * k);
            for &(cx, h, sc) in &[(0.072f32, 0.18f32, 1.0f32), (0.138, 0.12, 0.72)] {
                let mut cpb = PathBuilder::stroke(px(6.2 * sc));
                cpb.move_to(c.p(cx, 0.98));
                cpb.line_to(c.p(cx, 0.98 - h));
                cpb.move_to(c.p(cx, 0.98 - h * 0.52));
                cpb.line_to(c.p(cx - 0.022 * sc, 0.98 - h * 0.52));
                cpb.line_to(c.p(cx - 0.022 * sc, 0.98 - h * 0.82));
                cpb.move_to(c.p(cx, 0.98 - h * 0.4));
                cpb.line_to(c.p(cx + 0.022 * sc, 0.98 - h * 0.4));
                cpb.line_to(c.p(cx + 0.022 * sc, 0.98 - h * 0.72));
                if let Ok(path) = cpb.build() {
                    w.paint_path(path, cac);
                }
                let mut rpb = PathBuilder::stroke(px(1.1));
                rpb.move_to(c.p(cx, 0.97));
                rpb.line_to(c.p(cx, 0.98 - h + 0.008));
                if let Ok(path) = rpb.build() {
                    w.paint_path(path, rib);
                }
            }
            let scrub = hsla(0.11, 0.42, if dark { 0.36 } else { 0.42 }, 0.48 * k);
            let mut scpb = PathBuilder::stroke(px(1.4));
            for &(sx, sy) in &[(0.035f32, 0.975f32), (0.175, 0.98)] {
                for j in -2i32..=2 {
                    scpb.move_to(c.p(sx, sy));
                    scpb.line_to(c.p(sx + j as f32 * 0.006, sy - 0.025 + j.abs() as f32 * 0.004));
                }
            }
            if let Ok(path) = scpb.build() {
                w.paint_path(path, scrub);
            }
            ellipse(w, c.p(0.915, 0.96), 15., 6.5, near_shd);
            // Hembusan butir pasir melayang miring dengan pudar halus melintasi tengah + dasar gurun
            for i in 0..28u32 {
                let spd = 0.055 + rnd(i, 470) * 0.05;
                let fx = c.wrap_x(rnd(i, 471) * 1.06, spd, 0.03);
                let fy = (rnd(i, 472) + secs * 0.018 + 0.015 * (secs * 1.1 + i as f32).sin()).rem_euclid(1.0);
                let edge_x = ((0.27 - fx).max(fx - 0.73) / 0.08).clamp(0.0, 1.0);
                let edge_y = ((0.28 - fy).max(fy - 0.83) / 0.08).clamp(0.0, 1.0);
                let vis = edge_x.max(edge_y);
                if vis <= 0.01 {
                    continue;
                }
                dot(w, c.p(fx, fy), 0.85 + rnd(i, 473) * 1.15, hsla(0.1, 0.65, 0.8, 0.4 * vis * k));
            }
            c.ground(w, near_lit, 0.1);
        }
        Scene::Oasis => {
            // Langit senja gurun jingga-ungu + bintang & bulan sabit keemasan
            c.sky(w, hsla(0.76, 0.52, if dark { 0.2 } else { 0.62 }, if dark { 0.26 * k } else { 0.17 }), 0.52);
            c.glow_ellipse(w, c.p(0.5, 0.76), bw * 0.58, bh * 0.24, hsla(0.07, 0.75, if dark { 0.52 } else { 0.72 }, 0.18 * k));
            c.stars_rich(w, 34, 0.36, 0.44, 475);
            c.shooting_star(w, 13.0, hsla(0.13, 0.68, 0.9, 0.68 * k), 477);
            c.crescent(w, 0.14, 0.15, m * 0.038, hsla(0.13, 0.68, 0.88, 0.72 * k));
            // Bukit pasir melengkung lembut di belakang kiri & kanan
            let dune = hsla(0.08, 0.56, if dark { 0.36 } else { 0.64 }, if dark { 0.26 * k } else { 0.18 });
            c.mountain_ridge(w, &[(0.0, 0.78), (0.14, 0.73), (0.28, 0.86), (0.72, 0.86), (0.86, 0.74), (1.0, 0.79)], dune, clear(dune));
            // 3 pohon kurma rinci di tepi kiri & kanan
            let trunk = hsla(0.08, 0.4, if dark { 0.36 } else { 0.4 }, 0.48 * k);
            let frond = hsla(0.35, 0.52, if dark { 0.38 } else { 0.36 }, 0.48 * k);
            c.palm(w, 0.055, 0.045, 0.36, trunk, frond);
            c.palm(w, 0.135, 0.025, 0.27, Hsla { a: trunk.a * 0.85, ..trunk }, Hsla { a: frond.a * 0.85, ..frond });
            c.palm(w, 0.935, -0.05, 0.41, trunk, frond);
            // Semak alang-alang & batu tepi kolam
            let reed = hsla(0.33, 0.44, if dark { 0.34 } else { 0.36 }, 0.48 * k);
            let stone = hsla(0.08, 0.26, if dark { 0.34 } else { 0.48 }, 0.46 * k);
            let mut rpb = PathBuilder::stroke(px(1.8));
            let mut cat_pts = [(0.0f32, 0.0f32); 2];
            for (i, &(rx, dir)) in [(0.04f32, 1.0f32), (0.06, 1.0), (0.16, 1.0), (0.84, -1.0), (0.94, -1.0), (0.96, -1.0)].iter().enumerate() {
                let sw = 0.006 * (secs * 1.1 + i as f32).sin();
                let (p0x, p0y) = (rx, 0.97f32);
                let (cx, cy) = (rx + dir * 0.004, 0.91f32);
                let (p1x, p1y) = (rx + dir * 0.012 + sw, 0.86f32);
                rpb.move_to(c.p(p0x, p0y));
                rpb.curve_to(c.p(p1x, p1y), c.p(cx, cy));
                if i == 1 || i == 4 {
                    let t = 0.88f32;
                    let omt = 1. - t;
                    let bx = omt * omt * p0x + 2. * omt * t * cx + t * t * p1x;
                    let by = omt * omt * p0y + 2. * omt * t * cy + t * t * p1y;
                    cat_pts[if i == 1 { 0 } else { 1 }] = (bx, by);
                }
            }
            if let Ok(path) = rpb.build() {
                w.paint_path(path, reed);
            }
            let cattail = hsla(0.06, 0.52, if dark { 0.34 } else { 0.32 }, 0.62 * k);
            for (cx, cy) in cat_pts {
                ellipse(w, c.p(cx, cy), 2.4, 5.8, cattail);
            }
            ellipse(w, c.p(0.18, 0.94), 14., 6., stone);
            ellipse(w, c.p(0.83, 0.945), 16., 6.5, stone);
            // Kolam air biru jernih + riak gelombang + pantulan bulan & cahaya senja
            c.wave(w, 0.885, 0.006, 13., 0.42, 0., hsla(0.55, 0.68, if dark { 0.34 } else { 0.54 }, if dark { 0.3 * k } else { 0.2 }));
            c.glow_ellipse(w, c.p(0.15, 0.93), bw * 0.09, bh * 0.032, hsla(0.13, 0.8, 0.8, 0.22 * k));
            c.water_shimmer(w, 0.145, 0.895, 0.975, 0.055, 9, hsla(0.13, 0.85, 0.84, 0.46 * k), 476);
            let rip = (secs * 0.35) % 1.0;
            arc_stroke(w, c.p(0.82, 0.93), 6. + rip * 24., 2. + rip * 6., 0., TAU, 0., 1.1, hsla(0.53, 0.7, 0.85, 0.36 * (1. - rip) * k));
            // Kunang-kunang hangat dekat pepohonan + tepian pasir bawah
            c.fireflies(w, 16, 0.62, 0.9, hsla(0.14, 0.92, 0.74, 0.56 * k), 478);
            c.ground(w, hsla(0.1, 0.54, if dark { 0.4 } else { 0.68 }, if dark { 0.2 * k } else { 0.14 }), 0.06);
        }
        Scene::Savanna => {
            // Langit senja sabana merah-jingga-kuning membara + matahari raksasa rendah
            c.sky(w, hsla(0.04, 0.78, if dark { 0.26 } else { 0.68 }, if dark { 0.26 * k } else { 0.18 }), 0.66);
            c.glow_ellipse(w, c.p(0.18, 0.28), bw * 0.36, bh * 0.24, hsla(0.09, 0.92, 0.62, 0.2 * k));
            c.sun_orb(w, 0.14, 0.21, m * 0.058, hsla(0.09, 0.95, if dark { 0.68 } else { 0.58 }, 0.58 * k));
            // Awan pipih memanjang senja melintas mulus
            let scl = hsla(0.06, 0.78, if dark { 0.62 } else { 0.76 }, 0.22 * k);
            c.cloud_drift(w, 0.34, 0.13, 0.0042, bw * 0.12, bh * 0.022, scl);
            c.cloud_drift(w, 0.74, 0.16, 0.0034, bw * 0.13, bh * 0.024, scl);
            // Siluet bukit batu kopje & pegunungan jauh
            let kopje = hsla(0.05, 0.44, if dark { 0.26 } else { 0.48 }, if dark { 0.26 * k } else { 0.17 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.82), (0.09, 0.76), (0.16, 0.76), (0.21, 0.84), (0.34, 0.89), (0.68, 0.89), (0.78, 0.8), (0.85, 0.75), (0.93, 0.78), (1.0, 0.81)],
                kopje,
                clear(kopje),
            );
            // Pohon baobab gendut di kiri
            let sil = hsla(0.06, 0.36, if dark { 0.22 } else { 0.32 }, 0.52 * k);
            let rim = hsla(0.09, 0.82, 0.62, 0.3 * k);
            poly(w, &[c.p(0.065, 0.98), c.p(0.072, 0.78), c.p(0.098, 0.78), c.p(0.108, 0.98)], sil);
            let mut bpb = PathBuilder::stroke(px(3.2));
            for &(bx, by) in &[(0.045f32, 0.72f32), (0.075, 0.7), (0.115, 0.72), (0.125, 0.75)] {
                bpb.move_to(c.p(0.085, 0.79));
                bpb.line_to(c.p(bx, by));
            }
            if let Ok(path) = bpb.build() {
                w.paint_path(path, sil);
            }
            for &(cx, cy, rx) in &[(0.045f32, 0.715f32, 0.026f32), (0.085, 0.695, 0.032), (0.12, 0.725, 0.024)] {
                ellipse(w, c.p(cx, cy), bw * rx, bh * 0.018, sil);
            }
            // 2 pohon akasia ikonik payung datar di kanan (batang utama & cabang Y menyatu bersih ke tajuk)
            for &(ax, h, sc) in &[(0.845f32, 0.22f32, 0.78f32), (0.925, 0.3, 1.0)] {
                let ty = 0.98 - h;
                let mut apb = PathBuilder::stroke(px(4.5 * sc));
                apb.move_to(c.p(ax, 0.98));
                apb.curve_to(c.p(ax - 0.015 * sc, ty + 0.005 * sc), c.p(ax + 0.008 * sc, 0.98 - h * 0.45));
                apb.move_to(c.p(ax - 0.006 * sc, 0.98 - h * 0.56));
                apb.line_to(c.p(ax - 0.048 * sc, ty + 0.015 * sc));
                apb.move_to(c.p(ax - 0.006 * sc, 0.98 - h * 0.62));
                apb.line_to(c.p(ax + 0.032 * sc, ty + 0.02 * sc));
                if let Ok(path) = apb.build() {
                    w.paint_path(path, sil);
                }
                ellipse(w, c.p(ax - 0.015 * sc, ty), bw * 0.085 * sc, bh * 0.02 * sc, sil);
                ellipse(w, c.p(ax - 0.048 * sc, ty + 0.015 * sc), bw * 0.055 * sc, bh * 0.015 * sc, sil);
                ellipse(w, c.p(ax + 0.032 * sc, ty + 0.02 * sc), bw * 0.058 * sc, bh * 0.016 * sc, sil);
                ellipse(w, c.p(ax - 0.015 * sc, ty - 0.006 * sc), bw * 0.072 * sc, bh * 0.007 * sc, rim);
            }
            // Rumput sabana bergoyang lembut di sudut bawah
            let mut gpb = PathBuilder::stroke(px(1.5));
            for i in 0..24u32 {
                let gx = if i < 12 { 0.01 + i as f32 * 0.017 } else { 0.8 + (i - 12) as f32 * 0.017 };
                let sw = 0.007 * (secs * 1.15 + i as f32 * 0.6).sin();
                let gh = 0.04 + rnd(i, 480) * 0.045;
                gpb.move_to(c.p(gx, 1.0));
                gpb.curve_to(c.p(gx + sw, 1.0 - gh), c.p(gx + sw * 0.3, 1.0 - gh * 0.5));
            }
            if let Ok(path) = gpb.build() {
                w.paint_path(path, sil);
            }
            // Kawanan 5 burung terbang melintas mulus penuh + debu emas hangat naik
            c.birds_flock(w, 5, 0.18, 0.017, 1.0, 5.6, sil, 481);
            c.rising(w, 22, 0.015, 0.025, 0.8, 1.3, hsla(0.11, 0.9, 0.72, 0.42 * k), 479);
            c.ground(w, hsla(0.09, 0.6, if dark { 0.3 } else { 0.58 }, if dark { 0.22 * k } else { 0.16 }), 0.12);
        }
        Scene::Meadow => {
            c.sky(w, hsla(0.55, 0.68, if dark { 0.28 } else { 0.75 }, if dark { 0.22 * k } else { 0.17 }), 0.58);
            c.sun_orb(w, 0.87, 0.14, m * 0.042, hsla(0.13, 0.92, if dark { 0.76 } else { 0.66 }, 0.48 * k));
            // 3 gugus awan fluffy musim semi melintas mulus
            let cl = hsla(0.55, 0.14, 0.97, if dark { 0.24 * k } else { 0.35 });
            c.cloud_drift(w, 0.16, 0.13, 0.005, bw * 0.1, bh * 0.046, cl);
            c.cloud_drift(w, 0.46, 0.1, 0.0038, bw * 0.08, bh * 0.036, Hsla { a: cl.a * 0.75, ..cl });
            c.cloud_drift(w, 0.76, 0.16, 0.0044, bw * 0.09, bh * 0.042, cl);
            // 3 lapis perbukitan padang rumput hijau + jalur setapak samar di bukit kiri
            let h_far = hsla(0.35, 0.46, if dark { 0.3 } else { 0.6 }, if dark { 0.22 * k } else { 0.15 });
            let h_mid = hsla(0.33, 0.52, if dark { 0.34 } else { 0.56 }, if dark { 0.26 * k } else { 0.18 });
            let h_near = hsla(0.31, 0.54, if dark { 0.28 } else { 0.5 }, if dark { 0.3 * k } else { 0.2 });
            c.mountain_ridge(w, &[(0.0, 0.8), (0.14, 0.74), (0.3, 0.87), (0.7, 0.87), (0.86, 0.75), (1.0, 0.8)], h_far, clear(h_far));
            c.hill(w, 0.11, 0.26, 0.16, h_mid);
            c.hill(w, 0.89, 0.26, 0.17, h_mid);
            // Jalur setapak samar berkelok di bukit kiri
            let path_c = hsla(0.11, 0.42, if dark { 0.52 } else { 0.78 }, 0.26 * k);
            poly(w, &[c.p(0.08, 0.87), c.p(0.11, 0.87), c.p(0.16, 0.94), c.p(0.19, 1.0), c.p(0.12, 1.0), c.p(0.11, 0.94)], path_c);
            c.ground(w, h_near, 0.1);
            // Puluhan bilah rumput melengkung bergoyang di sudut kiri & kanan bawah
            let mut gpb = PathBuilder::stroke(px(1.6));
            for i in 0..36u32 {
                let gx = if i < 18 { 0.005 + i as f32 * 0.012 } else { 0.785 + (i - 18) as f32 * 0.012 };
                let sw = 0.007 * (secs * 1.2 + i as f32 * 0.55).sin();
                let gh = 0.04 + rnd(i, 482) * 0.055;
                gpb.move_to(c.p(gx, 1.0));
                gpb.curve_to(c.p(gx + sw, 1.0 - gh), c.p(gx + sw * 0.35, 1.0 - gh * 0.5));
            }
            if let Ok(path) = gpb.build() {
                w.paint_path(path, hsla(0.32, 0.54, if dark { 0.4 } else { 0.36 }, 0.5 * k));
            }
            // 14 bunga liar bertangkai melengkung (aster berkelopak + dandelion putih berbulu!) di kiri & kanan bawah
            let hues = [0.13f32, 0.95, 0.02, 0.78, 0.56];
            let mut fstem_pb = PathBuilder::stroke(px(1.5));
            for i in 0..14u32 {
                let fx = if i < 7 { 0.02 + i as f32 * 0.028 } else { 0.8 + (i - 7) as f32 * 0.028 };
                let sw = 0.005 * (secs * 1.0 + i as f32).sin();
                let fy = 0.9 + rnd(i, 481) * 0.065;
                fstem_pb.move_to(c.p(fx, 1.0));
                fstem_pb.curve_to(c.p(fx + sw, fy), c.p(fx + sw * 0.35, (fy + 1.0) * 0.5));
            }
            if let Ok(path) = fstem_pb.build() {
                w.paint_path(path, hsla(0.32, 0.54, if dark { 0.38 } else { 0.36 }, 0.52 * k));
            }
            for i in 0..14u32 {
                let fx = if i < 7 { 0.02 + i as f32 * 0.028 } else { 0.8 + (i - 7) as f32 * 0.028 };
                let sw = 0.005 * (secs * 1.0 + i as f32).sin();
                let fy = 0.9 + rnd(i, 481) * 0.065;
                let fp = c.p(fx + sw, fy);
                if i % 3 == 0 {
                    // Dandelion putih berbulu
                    let puff = hsla(0.14, 0.15, 0.96, 0.44 * k);
                    dot(w, fp, 6.0, Hsla { a: puff.a * 0.45, ..puff });
                    let mut dpb = PathBuilder::stroke(px(0.9));
                    for r_i in 0..8 {
                        let a = r_i as f32 * TAU / 8.;
                        dpb.move_to(fp);
                        dpb.line_to(point(fp.x + px(a.cos() * 6.), fp.y + px(a.sin() * 6.)));
                    }
                    if let Ok(path) = dpb.build() {
                        w.paint_path(path, Hsla { a: 0.55 * k, ..puff });
                    }
                    dot(w, fp, 1.8, hsla(0.14, 0.4, 0.72, 0.65 * k));
                } else {
                    // Aster berkelopak warna-warni
                    let pc = hsla(hues[i as usize % hues.len()], 0.82, if dark { 0.68 } else { 0.58 }, 0.62 * k);
                    for p_i in 0..5 {
                        let a = p_i as f32 * TAU / 5. + i as f32 * 0.3;
                        rot_ellipse(w, point(fp.x + px(a.cos() * 3.8), fp.y + px(a.sin() * 3.8)), 3.2, 1.8, a, pc);
                    }
                    dot(w, fp, 1.8, hsla(0.13, 0.95, 0.68, 0.75 * k));
                }
            }
            // Biji dandelion melayang pelan tertiup angin dengan pudar halus melintasi tengah
            let seed_c = hsla(0.15, 0.15, 0.96, 0.52 * k);
            for i in 0..10u32 {
                let fx = c.wrap_x(rnd(i, 484) * 1.06, 0.02 + rnd(i, 485) * 0.015, 0.03);
                let fy = 0.16 + rnd(i, 486) * 0.64 + 0.02 * (secs * 0.7 + i as f32 * 1.3).sin();
                let edge_x = ((0.26 - fx).max(fx - 0.74) / 0.08).clamp(0.0, 1.0);
                let top_y = ((0.27 - fy) / 0.10).clamp(0.0, 1.0);
                let vis = edge_x.max(top_y);
                if vis <= 0.01 {
                    continue;
                }
                let sc_col = Hsla { a: seed_c.a * vis, ..seed_c };
                let sp = c.p(fx, fy);
                dot(w, sp, 1.2, sc_col);
                arc_stroke(w, point(sp.x, sp.y - px(3.)), 3.2, 2.2, PI, TAU, 0., 0.9, sc_col);
            }
            // 3 kupu-kupu warna-warni melintas anggun satu arah dengan c.wrap_x
            for (off, spd, y0, amp, sz, ph, col) in [
                (0.11f32, 0.021f32, 0.81f32, 0.022f32, 6.5f32, 0.3f32, hsla(0.13, 0.92, 0.65, 0.62 * k)),
                (0.88, -0.018, 0.77, 0.024, 6.0, 2.1, hsla(0.56, 0.88, 0.66, 0.58 * k)),
                (0.45, 0.016, 0.21, 0.018, 5.2, 3.8, hsla(0.95, 0.85, 0.68, 0.56 * k)),
            ] {
                let bx = c.wrap_x(off, spd, 0.05);
                let by = y0 + amp * (secs * 0.85 + ph).sin();
                let a = if bx > 0.24 && bx < 0.76 && by > 0.25 { 0.48 } else { 1.0 };
                c.butterfly_small(w, bx, by, sz, ph, Hsla { a: col.a * a, ..col });
            }
        }
        Scene::Lavender => {
            // Langit senja Provence ungu-emas lembut + matahari terbenam rendah
            c.sky(w, hsla(0.77, 0.54, if dark { 0.24 } else { 0.74 }, if dark { 0.24 * k } else { 0.17 }), 0.6);
            c.glow_ellipse(w, c.p(0.84, 0.22), bw * 0.3, bh * 0.18, hsla(0.09, 0.82, 0.68, 0.18 * k));
            c.sun_orb(w, 0.86, 0.18, m * 0.044, hsla(0.09, 0.9, if dark { 0.72 } else { 0.62 }, 0.5 * k));
            c.cloud_drift(w, 0.18, 0.15, 0.0044, bw * 0.11, bh * 0.042, hsla(0.88, 0.4, 0.88, 0.22 * k));
            c.cloud_drift(w, 0.72, 0.13, 0.0036, bw * 0.09, bh * 0.036, hsla(0.09, 0.65, 0.86, 0.2 * k));
            // Perbukitan ladang lavender berbaris melengkung perspektif di kiri & kanan
            let hill_l = hsla(0.76, 0.52, if dark { 0.34 } else { 0.6 }, if dark { 0.26 * k } else { 0.18 });
            let hill_d = hsla(0.77, 0.56, if dark { 0.24 } else { 0.5 }, if dark { 0.28 * k } else { 0.18 });
            c.mountain_ridge(w, &[(0.0, 0.76), (0.13, 0.72), (0.28, 0.86), (0.72, 0.86), (0.87, 0.71), (1.0, 0.76)], hill_l, hill_d);
            // Garis barisan tanaman lavender perspektif
            let mut row_pb = PathBuilder::stroke(px(2.4));
            for r in 0..5 {
                let rf = r as f32;
                row_pb.move_to(c.p(0.0, 0.8 + rf * 0.035));
                row_pb.curve_to(c.p(0.24 - rf * 0.02, 0.98), c.p(0.11, 0.82 + rf * 0.03));
                row_pb.move_to(c.p(1.0, 0.8 + rf * 0.035));
                row_pb.curve_to(c.p(0.76 + rf * 0.02, 0.98), c.p(0.89, 0.82 + rf * 0.03));
            }
            if let Ok(path) = row_pb.build() {
                w.paint_path(path, hsla(0.77, 0.62, if dark { 0.48 } else { 0.54 }, 0.28 * k));
            }
            // Siluet kincir angin kecil jauh di bukit kanan (poros baling-baling tepat di tengah puncak menara)
            let house = hsla(0.76, 0.24, if dark { 0.36 } else { 0.44 }, 0.5 * k);
            let hp = c.p(0.87, 0.72);
            w.paint_quad(fill(Bounds::new(point(hp.x - px(7.), hp.y - px(12.)), size(px(14.), px(13.))), house));
            poly(w, &[point(hp.x - px(9.), hp.y - px(12.)), point(hp.x, hp.y - px(20.)), point(hp.x + px(9.), hp.y - px(12.))], hsla(0.05, 0.5, if dark { 0.4 } else { 0.46 }, 0.52 * k));
            let hub = point(hp.x, hp.y - px(15.));
            let mut mpb = PathBuilder::stroke(px(1.2));
            for a_i in 0..4 {
                let a = a_i as f32 * PI * 0.5 + secs * 0.22;
                mpb.move_to(hub);
                mpb.line_to(point(hub.x + px(a.cos() * 11.), hub.y + px(a.sin() * 11.)));
            }
            if let Ok(path) = mpb.build() {
                w.paint_path(path, house);
            }
            dot(w, hub, 1.8, house);
            // 24 tangkai lavender rinci di latar depan kiri & kanan bawah (bulir bunga 5 tingkat)
            let lav1 = hsla(0.76, 0.66, if dark { 0.56 } else { 0.56 }, 0.54 * k);
            let lav2 = hsla(0.79, 0.64, if dark { 0.66 } else { 0.64 }, 0.48 * k);
            let stem = hsla(0.36, 0.42, if dark { 0.36 } else { 0.36 }, 0.46 * k);
            let mut spb = PathBuilder::stroke(px(1.8));
            for i in 0..24u32 {
                let fx = if i < 12 { 0.012 + i as f32 * 0.017 } else { 0.795 + (i - 12) as f32 * 0.017 };
                let sw = 0.008 * (secs * 1.1 + i as f32 * 0.5).sin();
                let h = 0.11 + rnd(i, 491) * 0.09;
                spb.move_to(c.p(fx, 1.0));
                spb.curve_to(c.p(fx + sw, 1.0 - h), c.p(fx + sw * 0.35, 1.0 - h * 0.5));
                let lcol = if i % 2 == 0 { lav1 } else { lav2 };
                for b in 0..5 {
                    let bf = b as f32;
                    let bx = fx + sw * (1. - bf * 0.13);
                    let by = 1.0 - h + bf * 0.013;
                    let rad = 2.0 + bf * 0.42;
                    ellipse(w, c.p(bx - 0.002, by), rad, rad * 0.85, lcol);
                    ellipse(w, c.p(bx + 0.002, by + 0.003), rad * 0.9, rad * 0.8, Hsla { l: (lcol.l + 0.08).min(0.86), ..lcol });
                }
            }
            if let Ok(path) = spb.build() {
                w.paint_path(path, stem);
            }
            // 2 kupu-kupu melintas anggun satu arah + serbuk cahaya ungu-emas naik
            let bx1 = c.wrap_x(0.13, 0.019, 0.05);
            let by1 = 0.81 + 0.018 * (secs * 0.9).cos();
            let a1 = if bx1 > 0.24 && bx1 < 0.76 { 0.45 } else { 1.0 };
            c.butterfly_small(w, bx1, by1, 5.5, 0.6, hsla(0.12, 0.9, 0.68, 0.62 * a1 * k));
            let bx2 = c.wrap_x(0.86, -0.017, 0.05);
            let by2 = 0.79 + 0.016 * (secs * 0.85 + 2.0).sin();
            let a2 = if bx2 > 0.24 && bx2 < 0.76 { 0.45 } else { 1.0 };
            c.butterfly_small(w, bx2, by2, 5.2, 2.4, hsla(0.82, 0.75, 0.76, 0.58 * a2 * k));
            c.rising(w, 22, 0.018, 0.028, 0.9, 1.5, hsla(0.82, 0.72, 0.82, 0.44 * k), 495);
            c.ground(w, hsla(0.76, 0.5, if dark { 0.26 } else { 0.6 }, if dark { 0.2 * k } else { 0.14 }), 0.1);
        }
        Scene::Sunflower => {
            c.sky(w, hsla(0.55, 0.72, if dark { 0.28 } else { 0.72 }, if dark { 0.24 * k } else { 0.18 }), 0.58);
            c.rays(w, 0.68, 3, 0.11, hsla(0.13, 0.85, if dark { 0.8 } else { 0.92 }, 0.06 * k));
            c.sun_orb(w, 0.86, 0.14, m * 0.048, hsla(0.13, 0.94, if dark { 0.72 } else { 0.62 }, 0.54 * k));
            c.cloud_drift(w, 0.16, 0.14, 0.0046, bw * 0.1, bh * 0.044, hsla(0.55, 0.16, 0.97, if dark { 0.24 * k } else { 0.34 }));
            // Pagar kayu pedesaan tipis di tepi kiri & kanan bawah
            let wood = hsla(0.08, 0.38, if dark { 0.36 } else { 0.46 }, 0.42 * k);
            let mut fpb = PathBuilder::stroke(px(3.0));
            for &(x0, x1) in &[(0.0f32, 0.21f32), (0.79, 1.0)] {
                fpb.move_to(c.p(x0, 0.91));
                fpb.line_to(c.p(x1, 0.91));
                fpb.move_to(c.p(x0, 0.955));
                fpb.line_to(c.p(x1, 0.955));
                for p in 0..3 {
                    let px_f = x0 + 0.03 + p as f32 * 0.075;
                    fpb.move_to(c.p(px_f, 0.885));
                    fpb.line_to(c.p(px_f, 1.0));
                }
            }
            if let Ok(path) = fpb.build() {
                w.paint_path(path, wood);
            }
            // Lapis belakang bunga matahari lebih kecil redup lengkap dengan batang hijau ke tanah
            let stem_b = hsla(0.34, 0.46, if dark { 0.34 } else { 0.36 }, 0.38 * k);
            let pet_b = hsla(0.12, 0.84, if dark { 0.52 } else { 0.56 }, 0.36 * k);
            let ctr_b = hsla(0.07, 0.5, if dark { 0.24 } else { 0.32 }, 0.42 * k);
            for &(fx, h) in &[(0.025f32, 0.16f32), (0.19, 0.13), (0.81, 0.14), (0.975, 0.17)] {
                let top = c.p(fx, 1.0 - h);
                let mut bspb = PathBuilder::stroke(px(3.2));
                bspb.move_to(c.p(fx, 1.0));
                bspb.line_to(top);
                if let Ok(path) = bspb.build() {
                    w.paint_path(path, stem_b);
                }
                for a_i in 0..10 {
                    let a = a_i as f32 * TAU / 10.;
                    rot_ellipse(w, point(top.x + px(a.cos() * 8.5), top.y + px(a.sin() * 8.5)), 4.6, 2.0, a, pet_b);
                }
                dot(w, top, 5.2, ctr_b);
            }
            // Lapis depan: 6 bunga matahari besar rinci (batang berdaun hati + 14 kelopak 2 lapis + piringan biji bertekstur)
            let stem = hsla(0.34, 0.52, if dark { 0.38 } else { 0.36 }, 0.52 * k);
            let pet1 = hsla(0.13, 0.94, if dark { 0.64 } else { 0.56 }, 0.66 * k);
            let pet2 = hsla(0.1, 0.92, if dark { 0.54 } else { 0.5 }, 0.58 * k);
            let ctr = hsla(0.07, 0.58, if dark { 0.24 } else { 0.26 }, 0.72 * k);
            let seed_d = hsla(0.11, 0.55, if dark { 0.44 } else { 0.44 }, 0.6 * k);
            for (i, &(fx, h, sc)) in [(0.055f32, 0.25f32, 1.05f32), (0.115, 0.19, 0.92), (0.165, 0.145, 0.78), (0.835, 0.15, 0.8), (0.885, 0.2, 0.94), (0.945, 0.26, 1.08)].iter().enumerate() {
                let sw = 0.006 * (secs * 0.85 + i as f32).sin();
                let top = c.p(fx + sw, 1.0 - h);
                let mut spb = PathBuilder::stroke(px(4.2 * sc));
                spb.move_to(c.p(fx, 1.0));
                spb.curve_to(top, c.p(fx + sw * 0.35, 1.0 - h * 0.5));
                if let Ok(path) = spb.build() {
                    w.paint_path(path, stem);
                }
                // Daun hati pada batang
                let mid_p = c.p(fx + sw * 0.4, 1.0 - h * 0.45);
                rot_ellipse(w, point(mid_p.x - px(9. * sc), mid_p.y), 9. * sc, 5.2 * sc, -0.5, stem);
                rot_ellipse(w, point(mid_p.x + px(9. * sc), mid_p.y + px(4. * sc)), 8.5 * sc, 4.8 * sc, 0.5, stem);
                // 14 kelopak kuning-oranye 2 lapis
                for a_i in 0..14 {
                    let a = a_i as f32 * TAU / 14.;
                    rot_ellipse(w, point(top.x + px(a.cos() * 14.5 * sc), top.y + px(a.sin() * 14.5 * sc)), 7.2 * sc, 2.8 * sc, a, pet2);
                    let a2 = a + TAU / 28.;
                    rot_ellipse(w, point(top.x + px(a2.cos() * 13. * sc), top.y + px(a2.sin() * 13. * sc)), 6.6 * sc, 2.5 * sc, a2, pet1);
                }
                // Piringan biji cokelat + tekstur titik-titik
                dot(w, top, 8.6 * sc, ctr);
                for s_i in 0..9 {
                    let sa = s_i as f32 * 2.3999;
                    let sr = (s_i as f32 + 1.).sqrt() * 2.1 * sc;
                    dot(w, point(top.x + px(sa.cos() * sr), top.y + px(sa.sin() * sr)), 1.0 * sc, seed_d);
                }
            }
            // 2 lebah kecil berputar lembut dekat bunga + serbuk sari emas melayang
            for (i, &(bx0, by0)) in [(0.11f32, 0.72f32), (0.89, 0.7)].iter().enumerate() {
                let a = secs * 1.4 + i as f32 * 3.1;
                let bp = c.p(bx0 + 0.022 * a.cos(), by0 + 0.014 * (a * 2.).sin());
                let wf = 0.5 + 0.5 * (secs * 18. + i as f32).sin().abs();
                ellipse(w, point(bp.x, bp.y - px(3. * wf)), 3.2, 2.2 * wf, hsla(0.55, 0.3, 0.96, 0.65 * k));
                ellipse(w, bp, 3.8, 2.4, hsla(0.13, 0.95, 0.58, 0.8 * k));
                w.paint_quad(fill(Bounds::new(point(bp.x - px(1.), bp.y - px(2.2)), size(px(1.4), px(4.4))), hsla(0.08, 0.3, 0.14, 0.8 * k)));
            }
            c.rising(w, 22, 0.015, 0.024, 0.9, 1.4, hsla(0.13, 0.9, 0.76, 0.44 * k), 498);
            c.ground(w, hsla(0.32, 0.5, if dark { 0.26 } else { 0.54 }, if dark { 0.2 * k } else { 0.15 }), 0.1);
        }
        Scene::Waterfall => {
            c.sky(w, hsla(0.52, 0.58, if dark { 0.25 } else { 0.7 }, if dark { 0.22 * k } else { 0.17 }), 0.6);
            c.cloud_drift(w, 0.22, 0.13, 0.0046, bw * 0.1, bh * 0.044, hsla(0.54, 0.18, 0.96, if dark { 0.22 * k } else { 0.32 }));
            c.birds_flock(w, 2, 0.18, 0.016, 1.0, 5.5, hsla(0.54, 0.22, if dark { 0.88 } else { 0.32 }, 0.46 * k), 506);
            // Tebing batu berlapis lumut di tepi kiri & kanan
            let cliff = hsla(0.42, 0.24, if dark { 0.28 } else { 0.4 }, 0.44 * k);
            let cliff_d = hsla(0.44, 0.26, if dark { 0.2 } else { 0.32 }, 0.48 * k);
            let moss = hsla(0.35, 0.5, if dark { 0.36 } else { 0.4 }, 0.42 * k);
            poly(w, &[c.p(0.0, 1.0), c.p(0.0, 0.46), c.p(0.11, 0.52), c.p(0.16, 0.74), c.p(0.2, 1.0)], hgrad(cliff_d, cliff));
            poly(w, &[c.p(0.79, 1.0), c.p(0.81, 0.36), c.p(0.87, 0.31), c.p(1.0, 0.28), c.p(1.0, 1.0)], hgrad(cliff, cliff_d));
            // Lapisan lumut di tepi tebing
            ellipse(w, c.p(0.84, 0.34), bw * 0.055, bh * 0.025, moss);
            ellipse(w, c.p(0.95, 0.3), bw * 0.06, bh * 0.028, moss);
            ellipse(w, c.p(0.07, 0.5), bw * 0.065, bh * 0.028, moss);
            // Pohon cemara berakar tepat di atas tebing kanan & tepi kiri + pakis
            let pine_c = hsla(0.38, 0.44, if dark { 0.32 } else { 0.36 }, 0.44 * k);
            c.pine_detailed(w, 0.05, 0.28, pine_c, None);
            c.pine_detailed(w, 0.125, 0.21, Hsla { a: pine_c.a * 0.85, ..pine_c }, None);
            paint_pine_at(c, w, 0.955, 0.295, 0.135, pine_c);
            paint_pine_at(c, w, 0.905, 0.312, 0.1, Hsla { a: pine_c.a * 0.85, ..pine_c });
            c.fern(w, 0.01, 0.98, 1.0, 0.12, moss, 0.4);
            c.fern(w, 0.14, 0.98, 1.0, 0.08, moss, 1.9);
            // Air terjun 2 tingkat (aliran utama lebar + aliran samping tipis)
            let fall = hsla(0.53, 0.62, if dark { 0.78 } else { 0.88 }, 0.42 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.865, 0.33), size(px(bw * 0.07), px(bh * 0.58))), vgrad(fall, Hsla { a: fall.a * 0.45, ..fall })));
            w.paint_quad(fill(Bounds::new(c.p(0.825, 0.37), size(px(bw * 0.022), px(bh * 0.53))), vgrad(Hsla { a: fall.a * 0.78, ..fall }, clear(fall))));
            // Puluhan garis arus air jatuh berkecepatan beda + buih putih
            let mut wpb = PathBuilder::stroke(px(1.5));
            for i in 0..24u32 {
                let spd = 0.38 + rnd(i, 500) * 0.32;
                let fy = 0.34 + (rnd(i, 501) + secs * spd) % 0.56;
                let fx = if i < 18 { 0.87 + rnd(i, 502) * 0.06 } else { 0.828 + rnd(i, 502) * 0.016 };
                wpb.move_to(c.p(fx, fy));
                wpb.line_to(c.p(fx, (fy + 0.065).min(0.92)));
            }
            if let Ok(path) = wpb.build() {
                w.paint_path(path, hsla(0.54, 0.32, 0.97, 0.56 * k));
            }
            for i in 0..10u32 {
                let fy = 0.36 + (rnd(i, 503) + secs * 0.55) % 0.54;
                let fx = 0.868 + rnd(i, 504) * 0.065;
                dot(w, c.p(fx, fy), 2.0 + rnd(i, 505) * 1.6, hsla(0.54, 0.25, 0.98, 0.48 * k));
            }
            // Pelangi kecil samar melengkung di atas kabut air terjun
            for (bi, &hue) in [0.0f32, 0.13, 0.35, 0.57].iter().enumerate() {
                let r = m * (0.095 - bi as f32 * 0.008);
                arc_stroke(w, c.p(0.84, 0.89), r, r * 0.78, PI + 0.2, TAU - 0.35, 0., 2.2, hsla(hue, 0.85, if dark { 0.68 } else { 0.58 }, 0.22 * k));
            }
            // Kepulan kabut air di dasar terjunan + kolam biru-toska bergelombang dengan riak meluas
            let mist_c = hsla(0.53, 0.32, 0.96, 0.3 * k);
            c.cloud(w, 0.89, 0.9 + 0.01 * (secs * 1.1).sin(), bw * 0.1, bh * 0.048, mist_c);
            c.cloud(w, 0.82, 0.91 - 0.008 * (secs * 0.95).cos(), bw * 0.07, bh * 0.036, Hsla { a: mist_c.a * 0.8, ..mist_c });
            c.mist_band(w, 0.89, 0.008, 0.08, 0.14, Hsla { a: 0.14 * k, ..mist_c }, 0.5);
            c.rising(w, 16, 0.015, 0.025, 1.2, 2.0, hsla(0.53, 0.3, 0.96, 0.34 * k), 507);
            c.wave(w, 0.895, 0.007, 13., 0.52, 0., hsla(0.51, 0.64, if dark { 0.38 } else { 0.54 }, if dark { 0.28 * k } else { 0.19 }));
            for r_i in 0..2 {
                let rt = (secs * 0.42 + r_i as f32 * 0.5) % 1.0;
                arc_stroke(w, c.p(0.88, 0.93), 10. + rt * 44., 3. + rt * 10., 0., TAU, 0., 1.2, hsla(0.53, 0.45, 0.94, 0.42 * (1. - rt) * k));
            }
        }
        Scene::MountainLake => {
            c.sky(w, hsla(0.57, 0.58, if dark { 0.24 } else { 0.72 }, if dark { 0.24 * k } else { 0.18 }), 0.6);
            c.cloud_drift(w, 0.24, 0.14, 0.0042, bw * 0.1, bh * 0.038, hsla(0.56, 0.16, 0.96, if dark { 0.2 * k } else { 0.3 }));
            c.cloud_drift(w, 0.76, 0.12, 0.0034, bw * 0.085, bh * 0.032, hsla(0.56, 0.16, 0.96, if dark { 0.18 * k } else { 0.28 }));
            // Kawanan burung melintas mulus di langit alpen
            let bcol = hsla(0.58, 0.25, if dark { 0.82 } else { 0.32 }, 0.44 * k);
            c.birds_flock(w, 3, 0.18, 0.015, 1.0, 4.8, bcol, 509);
            // 3 lapis puncak gunung bersalju di kiri & kanan
            let far_m = hsla(0.6, 0.32, if dark { 0.32 } else { 0.62 }, if dark { 0.22 * k } else { 0.16 });
            let rock1 = hsla(0.6, 0.28, if dark { 0.36 } else { 0.48 }, 0.34 * k);
            let rock2 = hsla(0.61, 0.3, if dark { 0.28 } else { 0.4 }, 0.42 * k);
            let snow = hsla(0.58, 0.2, if dark { 0.9 } else { 0.98 }, if dark { 0.4 * k } else { 0.65 });
            c.mountain_ridge(w, &[(0.0, 0.62), (0.14, 0.48), (0.27, 0.68), (0.38, 0.84), (0.62, 0.84), (0.74, 0.64), (0.86, 0.46), (1.0, 0.6)], far_m, clear(far_m));
            c.peak(w, 0.08, 0.16, 0.52, rock1, Some(snow));
            c.peak(w, 0.18, 0.13, 0.62, rock2, Some(snow));
            c.peak(w, 0.92, 0.18, 0.48, rock1, Some(snow));
            c.peak(w, 0.82, 0.13, 0.6, rock2, Some(snow));
            // Tanggul tepian gelap & deretan cemara berakar tepat di atas garis air (y=0.84)
            let bank = hsla(0.45, 0.3, if dark { 0.18 } else { 0.32 }, 0.52 * k);
            poly(w, &[c.p(0.0, 0.852), c.p(0.0, 0.832), c.p(0.16, 0.836), c.p(0.195, 0.852)], bank);
            poly(w, &[c.p(0.805, 0.852), c.p(0.84, 0.836), c.p(1.0, 0.832), c.p(1.0, 0.852)], bank);
            let pine_c = hsla(0.42, 0.38, if dark { 0.24 } else { 0.34 }, 0.48 * k);
            for fx in [0.025f32, 0.065, 0.11, 0.155, 0.845, 0.89, 0.935, 0.975] {
                paint_pine_at(c, w, fx, 0.842, 0.11 + rnd((fx * 100.) as u32, 506) * 0.07, pine_c);
            }
            // Danau cermin tenang + pantulan samar gunung + riak halus + shimmer + perahu layar meluncur tenang
            let lake = hsla(0.57, 0.56, if dark { 0.28 } else { 0.54 }, if dark { 0.3 * k } else { 0.2 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.84), size(px(bw), px(bh * 0.16))), vgrad(lake, Hsla { l: (lake.l * 0.72).clamp(0.1, 0.8), ..lake })));
            let refl = hsla(0.58, 0.3, if dark { 0.72 } else { 0.88 }, 0.15 * k);
            poly(w, &[c.p(0.0, 0.84), c.p(0.22, 0.84), c.p(0.09, 0.99)], vgrad(refl, clear(refl)));
            poly(w, &[c.p(0.76, 0.84), c.p(1.0, 0.84), c.p(0.91, 0.99)], vgrad(refl, clear(refl)));
            c.wave(w, 0.855, 0.004, 16., 0.32, 0., Hsla { a: lake.a * 0.65, ..lake });
            let boat_x = c.wrap_x(0.68, -0.0075, 0.05);
            c.sailboat(w, boat_x, 0.878, (m * 0.018).clamp(9.0, 16.0), -1.0, hsla(0.07, 0.42, if dark { 0.38 } else { 0.34 }, 0.58 * k), hsla(0.11, 0.22, 0.96, 0.58 * k), 1.2);
            c.wave(w, 0.92, 0.004, 12., 0.42, 1.8, hsla(0.59, 0.52, if dark { 0.24 } else { 0.48 }, if dark { 0.24 * k } else { 0.16 }));
            c.water_shimmer(w, 0.16, 0.86, 0.96, 0.07, 8, hsla(0.56, 0.4, 0.92, 0.34 * k), 507);
            c.water_shimmer(w, 0.84, 0.86, 0.96, 0.07, 8, hsla(0.56, 0.4, 0.92, 0.34 * k), 508);
            // Dermaga kayu kecil di sudut kiri bawah
            let dock = hsla(0.07, 0.34, if dark { 0.32 } else { 0.38 }, 0.6 * k);
            poly(w, &[c.p(0.0, 0.905), c.p(0.135, 0.905), c.p(0.145, 0.925), c.p(0.0, 0.93)], dock);
            let mut dpb = PathBuilder::stroke(px(2.4));
            for px_f in [0.03f32, 0.08, 0.13] {
                dpb.move_to(c.p(px_f, 0.905));
                dpb.line_to(c.p(px_f, 0.975));
            }
            if let Ok(path) = dpb.build() {
                w.paint_path(path, dock);
            }
        }
        Scene::Volcano => {
            // Langit senja abu-merah dramatis + bintang samar di atas kiri
            c.sky(w, hsla(0.03, 0.48, if dark { 0.18 } else { 0.56 }, if dark { 0.26 * k } else { 0.18 }), 0.66);
            c.stars_rich(w, 24, 0.28, 0.32, 509);
            // Punggungan gunung berapi berlapis
            let ridge = hsla(0.04, 0.26, if dark { 0.24 } else { 0.46 }, if dark { 0.26 * k } else { 0.18 });
            c.mountain_ridge(w, &[(0.0, 0.82), (0.12, 0.74), (0.26, 0.86), (0.64, 0.88), (0.76, 0.74), (1.0, 0.78)], ridge, clear(ridge));
            // Kepulan awan asap vulkanik besar naik tertiup angin ke kiri
            let pulse = 0.78 + 0.22 * (secs * 1.45).sin();
            c.smoke_plume(w, 0.875, 0.55, -0.14, 0.46, 8, hsla(0.04, 0.14, if dark { 0.44 } else { 0.42 }, 0.26 * k), 0.065, 512);
            c.smoke_plume(w, 0.875, 0.55, -0.09, 0.22, 5, hsla(0.05, 0.82, 0.56, 0.18 * pulse * k), 0.09, 513);
            // Kerucut gunung berapi besar di kanan dengan kawah rata berpijar
            let cone = hsla(0.04, 0.24, if dark { 0.22 } else { 0.36 }, 0.5 * k);
            let cone_shd = hsla(0.03, 0.22, if dark { 0.15 } else { 0.28 }, 0.48 * k);
            poly(w, &[c.p(0.68, 1.0), c.p(0.845, 0.56), c.p(0.905, 0.56), c.p(1.02, 1.0)], vgrad(cone, cone_shd));
            poly(w, &[c.p(0.88, 0.56), c.p(0.905, 0.56), c.p(1.02, 1.0), c.p(0.91, 1.0)], vgrad(cone_shd, clear(cone_shd)));
            // Kawah berpijar merah-oranye berdenyut
            c.glow(w, c.p(0.875, 0.56), m * 0.13, hsla(0.05, 0.94, 0.58, 0.36 * pulse * k));
            ellipse(w, c.p(0.875, 0.56), bw * 0.032, bh * 0.008, hsla(0.11, 0.98, 0.72, 0.75 * pulse * k));
            // Aliran jalur lava tipis menuruni lereng gunung berapi
            let mut lpb1 = PathBuilder::stroke(px(3.2));
            let mut lpb2 = PathBuilder::stroke(px(1.3));
            let streams: &[&[(f32, f32)]] = &[
                &[(0.865, 0.565), (0.84, 0.65), (0.81, 0.73), (0.78, 0.84), (0.755, 0.92)],
                &[(0.885, 0.565), (0.905, 0.66), (0.93, 0.76), (0.95, 0.87)],
            ];
            for st in streams {
                lpb1.move_to(c.p(st[0].0, st[0].1));
                lpb2.move_to(c.p(st[0].0, st[0].1));
                for &(fx, fy) in &st[1..] {
                    lpb1.line_to(c.p(fx, fy));
                    lpb2.line_to(c.p(fx, fy));
                }
            }
            if let Ok(path) = lpb1.build() {
                w.paint_path(path, hsla(0.04, 0.95, 0.54, 0.52 * pulse * k));
            }
            if let Ok(path) = lpb2.build() {
                w.paint_path(path, hsla(0.12, 0.98, 0.76, 0.72 * pulse * k));
            }
            // Pohon pinus gelap di tepi kiri bawah untuk skala
            let pine_d = hsla(0.05, 0.2, if dark { 0.16 } else { 0.28 }, 0.48 * k);
            for &(fx, h) in &[(0.035f32, 0.22f32), (0.085, 0.18), (0.14, 0.15)] {
                c.pine_detailed(w, fx, h, pine_d, None);
            }
            // Bara api & abu vulkanik melayang
            c.rising(w, 26, 0.035, 0.055, 0.9, 1.7, hsla(0.08, 0.96, 0.68, 0.58 * k), 514);
            c.falling(w, 24, 0.025, 0.035, 0.8, 1.3, 0.025, hsla(0.05, 0.12, if dark { 0.65 } else { 0.35 }, 0.32 * k), 516);
            c.ground(w, hsla(0.04, 0.35, if dark { 0.18 } else { 0.44 }, if dark { 0.2 * k } else { 0.14 }), 0.09);
        }
        Scene::Canyon => {
            // Ngarai bertingkat berstratifikasi geologi rinci dengan elang melayang, awan gurun & debu sinar hangat
            c.sky(w, hsla(0.09, 0.64, if dark { 0.26 } else { 0.72 }, if dark { 0.24 * k } else { 0.18 }), 0.6);
            c.sun_orb(w, 0.84, 0.15, m * 0.048, hsla(0.1, 0.92, if dark { 0.7 } else { 0.6 }, 0.52 * k));
            let cl = hsla(0.11, 0.36, 0.95, 0.22 * k);
            c.cloud_drift(w, 0.2, 0.13, 0.0042, bw * 0.12, bh * 0.022, cl);
            c.cloud_drift(w, 0.66, 0.11, 0.0034, bw * 0.09, bh * 0.017, cl);
            // Elang ngarai melayang mulus di langit atas
            let eagle = hsla(0.05, 0.35, if dark { 0.78 } else { 0.28 }, 0.5 * k);
            c.birds_flock(w, 2, 0.19, 0.015, 1.0, 7.0, eagle, 511);
            // Lapis 1 (jauh): butte & mesa datar samar
            let far_m = hsla(0.05, 0.48, if dark { 0.38 } else { 0.64 }, if dark { 0.24 * k } else { 0.16 });
            poly(w, &[c.p(0.0, 0.92), c.p(0.0, 0.56), c.p(0.16, 0.56), c.p(0.2, 0.66), c.p(0.28, 0.66), c.p(0.32, 0.92)], far_m);
            poly(w, &[c.p(0.68, 0.92), c.p(0.73, 0.64), c.p(0.81, 0.64), c.p(0.85, 0.54), c.p(1.0, 0.54), c.p(1.0, 0.92)], far_m);
            // Lapis 2 (tengah) & Lapis 3 (dekat): tebing ngarai bertingkat kiri & kanan
            let brick = hsla(0.03, 0.62, if dark { 0.42 } else { 0.52 }, 0.44 * k);
            let terra = hsla(0.05, 0.64, if dark { 0.34 } else { 0.46 }, 0.48 * k);
            let shd = hsla(0.02, 0.52, if dark { 0.2 } else { 0.32 }, 0.46 * k);
            // Dinding kiri bertingkat
            poly(w, &[c.p(0.0, 1.0), c.p(0.0, 0.42), c.p(0.1, 0.42), c.p(0.12, 0.58), c.p(0.18, 0.59), c.p(0.2, 0.74), c.p(0.24, 0.76), c.p(0.26, 1.0)], vgrad(brick, terra));
            // Dinding kanan bertingkat
            poly(w, &[c.p(0.74, 1.0), c.p(0.77, 0.75), c.p(0.81, 0.73), c.p(0.83, 0.58), c.p(0.89, 0.56), c.p(0.91, 0.4), c.p(1.0, 0.4), c.p(1.0, 1.0)], vgrad(brick, terra));
            // Pita-pita stratifikasi geologi horizontal beragam warna (merah bata, terakota, oker, cokelat tua)
            let strata: &[(f32, f32, f32, f32, Hsla)] = &[
                // (fy, h, left_x1, right_x0, color)
                (0.47, 0.026, 0.105, 0.905, hsla(0.09, 0.68, if dark { 0.56 } else { 0.66 }, 0.38 * k)),
                (0.53, 0.024, 0.115, 0.895, hsla(0.02, 0.64, if dark { 0.34 } else { 0.44 }, 0.42 * k)),
                (0.63, 0.028, 0.185, 0.822, hsla(0.08, 0.62, if dark { 0.52 } else { 0.62 }, 0.38 * k)),
                (0.69, 0.024, 0.195, 0.815, hsla(0.03, 0.58, if dark { 0.28 } else { 0.38 }, 0.44 * k)),
                (0.79, 0.028, 0.242, 0.766, hsla(0.1, 0.56, if dark { 0.5 } else { 0.62 }, 0.36 * k)),
                (0.85, 0.026, 0.248, 0.758, hsla(0.02, 0.58, if dark { 0.26 } else { 0.36 }, 0.42 * k)),
            ];
            for &(fy, h, lx1, rx0, scol) in strata {
                w.paint_quad(fill(Bounds::new(c.p(0.0, fy), size(px(bw * lx1), px(bh * h))), scol));
                w.paint_quad(fill(Bounds::new(c.p(rx0, fy), size(px(bw * (1.0 - rx0)), px(bh * h))), scol));
            }
            // Bayangan tebing dalam (relief 3D)
            poly(w, &[c.p(0.1, 0.42), c.p(0.12, 0.58), c.p(0.08, 0.58), c.p(0.07, 0.42)], hgrad(clear(shd), shd));
            poly(w, &[c.p(0.18, 0.59), c.p(0.2, 0.74), c.p(0.16, 0.74), c.p(0.15, 0.59)], hgrad(clear(shd), shd));
            poly(w, &[c.p(0.91, 0.4), c.p(0.89, 0.56), c.p(0.93, 0.56), c.p(0.94, 0.4)], hgrad(shd, clear(shd)));
            poly(w, &[c.p(0.83, 0.58), c.p(0.81, 0.73), c.p(0.85, 0.73), c.p(0.86, 0.58)], hgrad(shd, clear(shd)));
            // Dasar ngarai & sungai berkelok sempit biru-toska dengan kilau tipis
            c.ground(w, terra, 0.11);
            let river = hsla(0.54, 0.66, if dark { 0.44 } else { 0.56 }, 0.42 * k);
            poly(
                w,
                &[c.p(0.26, 1.0), c.p(0.38, 0.94), c.p(0.52, 0.955), c.p(0.66, 0.935), c.p(0.75, 1.0)],
                vgrad(river, Hsla { a: river.a * 0.55, ..river }),
            );
            let mut rpb = PathBuilder::stroke(px(1.5));
            rpb.move_to(c.p(0.36, 0.955));
            rpb.curve_to(c.p(0.65, 0.95), c.p(0.5, 0.97));
            if let Ok(path) = rpb.build() {
                w.paint_path(path, hsla(0.52, 0.6, 0.88, 0.48 * k));
            }
            c.rising(w, 18, 0.012, 0.02, 0.8, 1.3, hsla(0.1, 0.8, 0.78, 0.36 * k), 512);
        }
        Scene::Mangrove => {
            c.sky(w, hsla(0.46, 0.48, if dark { 0.22 } else { 0.68 }, if dark { 0.22 * k } else { 0.17 }), 0.6);
            c.rays(w, 0.08, 3, 0.12, hsla(0.16, 0.62, if dark { 0.8 } else { 0.92 }, 0.055 * k));
            c.cloud_drift(w, 0.2, 0.14, 0.0044, bw * 0.1, bh * 0.04, hsla(0.48, 0.2, 0.95, if dark { 0.2 * k } else { 0.3 }));
            c.cloud_drift(w, 0.8, 0.13, 0.0035, bw * 0.09, bh * 0.038, hsla(0.48, 0.2, 0.95, if dark { 0.2 * k } else { 0.28 }));
            // Kuntul putih terbang melintas mulus di langit rawa
            c.birds_flock(w, 3, 0.19, 0.016, 1.0, 5.8, hsla(0.45, 0.12, if dark { 0.92 } else { 0.98 }, 0.56 * k), 516);
            // Tepian lumpur gelap tempat akar tunjang bakau menancap
            let mud = hsla(0.08, 0.3, if dark { 0.18 } else { 0.32 }, 0.48 * k);
            poly(w, &[c.p(0.0, 0.95), c.p(0.0, 0.915), c.p(0.17, 0.922), c.p(0.21, 0.95)], mud);
            poly(w, &[c.p(0.79, 0.95), c.p(0.84, 0.92), c.p(1.0, 0.912), c.p(1.0, 0.95)], mud);
            // 3 pohon bakau rinci (batang berhenti di pangkal akar di atas garis air 0.90 + 9 akar tunjang + kanopi rimbun)
            let bark = hsla(0.08, 0.36, if dark { 0.34 } else { 0.36 }, 0.52 * k);
            let can1 = hsla(0.36, 0.5, if dark { 0.34 } else { 0.38 }, 0.44 * k);
            let can2 = hsla(0.39, 0.46, if dark { 0.4 } else { 0.44 }, 0.38 * k);
            for (ti, &(fx, h, dir)) in [(0.055f32, 0.36f32, 1.0f32), (0.145, 0.27, 1.0), (0.925, 0.37, -1.0)].iter().enumerate() {
                let crown_y = 0.855f32;
                let top_trunk = 1.0 - h * 0.72;
                poly(w, &[c.p(fx - 0.007, crown_y), c.p(fx - 0.003, top_trunk), c.p(fx + 0.003, top_trunk), c.p(fx + 0.007, crown_y)], bark);
                let mut br_pb = PathBuilder::stroke(px(2.6));
                br_pb.move_to(c.p(fx, crown_y.min(1.0 - h * 0.56)));
                br_pb.line_to(c.p(fx - 0.022, 1.0 - h * 0.75));
                br_pb.move_to(c.p(fx, crown_y.min(1.0 - h * 0.62)));
                br_pb.line_to(c.p(fx + 0.024, 1.0 - h * 0.78));
                if let Ok(path) = br_pb.build() {
                    w.paint_path(path, bark);
                }
                let can = if ti % 2 == 0 { can1 } else { can2 };
                let shade = Hsla { l: (can.l * 0.82).clamp(0.1, 0.9), ..can };
                let hi = Hsla { l: (can.l * 1.18).min(0.92), a: can.a * 0.85, ..can };
                let cy = 1.0 - h * 0.8;
                let salt = 510 + ti as u32;
                for ci in 0..6u32 {
                    let ox = (rnd(ci, salt + 1) - 0.5) * 0.068;
                    let oy = (rnd(ci, salt + 2) - 0.5) * 0.058;
                    let col = if oy > 0.008 { shade } else if oy < -0.012 { hi } else { can };
                    c.cloud(w, fx + ox, cy + oy, bw * (0.044 + rnd(ci, salt + 3) * 0.022), bh * (0.036 + rnd(ci, salt + 4) * 0.016), col);
                }
                // 9 akar tunjang melengkung menancap ke lumpur/air
                let mut rpb = PathBuilder::stroke(px(2.4));
                let mut refl_pb = PathBuilder::stroke(px(1.6));
                for r in 0..9 {
                    let rf = (r as f32 - 4.0) / 4.0;
                    let start_y = 0.805 + (r % 3) as f32 * 0.022;
                    let end_x = fx + rf * 0.068 + dir * 0.012;
                    let ctrl_x = fx + rf * 0.046 + dir * 0.008;
                    rpb.move_to(c.p(fx, start_y));
                    rpb.curve_to(c.p(end_x, 0.935), c.p(ctrl_x, start_y + 0.045));
                    // Pantulan akar samar di air
                    refl_pb.move_to(c.p(end_x, 0.935));
                    refl_pb.line_to(c.p(end_x + 0.003 * (secs + r as f32).sin(), 0.985));
                }
                if let Ok(path) = rpb.build() {
                    w.paint_path(path, bark);
                }
                if let Ok(path) = refl_pb.build() {
                    w.paint_path(path, Hsla { a: bark.a * 0.28, ..bark });
                }
            }
            // Akar napas (pneumatophores) mencuat pendek dari lumpur tepi kiri & kanan
            let mut ppb = PathBuilder::stroke(px(1.5));
            for i in 0..14u32 {
                let px_f = if i < 7 { 0.02 + i as f32 * 0.024 } else { 0.81 + (i - 7) as f32 * 0.024 };
                let ph = 0.018 + rnd(i, 517) * 0.016;
                ppb.move_to(c.p(px_f, 0.935));
                ppb.line_to(c.p(px_f + 0.002, 0.935 - ph));
            }
            if let Ok(path) = ppb.build() {
                w.paint_path(path, bark);
            }
            // Semak pakis tepi air
            c.fern(w, 0.0, 0.94, 1.0, 0.1, can1, 0.5);
            c.fern(w, 1.0, 0.94, -1.0, 0.1, can1, 2.2);
            // Permukaan rawa air payau tenang beriak lembut + kilau cahaya
            c.wave(w, 0.9, 0.005, 13., 0.3, 0., hsla(0.47, 0.46, if dark { 0.28 } else { 0.48 }, if dark { 0.28 * k } else { 0.19 }));
            c.water_shimmer(w, 0.14, 0.91, 0.98, 0.08, 7, hsla(0.45, 0.45, 0.86, 0.34 * k), 518);
            c.water_shimmer(w, 0.86, 0.91, 0.98, 0.08, 7, hsla(0.45, 0.45, 0.86, 0.34 * k), 519);
            // 1 burung bangau siluet berdiri di sudut kiri bawah dengan anggukan leher lembut
            let heron = hsla(0.46, 0.16, if dark { 0.78 } else { 0.28 }, 0.58 * k);
            let hp = c.p(0.195, 0.925);
            let bob_x = 1.8 * (secs * 0.9).sin();
            let bob_y = 1.6 * (secs * 0.9 + 0.6).cos();
            let head = point(hp.x + px(7. + bob_x), hp.y - px(30. + bob_y));
            let mut hpb = PathBuilder::stroke(px(1.5));
            hpb.move_to(point(hp.x - px(2.), hp.y));
            hpb.line_to(point(hp.x - px(2.), hp.y - px(16.)));
            hpb.move_to(point(hp.x + px(2.), hp.y));
            hpb.line_to(point(hp.x + px(3.), hp.y - px(15.)));
            hpb.move_to(point(hp.x + px(3.), hp.y - px(18.)));
            hpb.curve_to(head, point(hp.x + px(1. + bob_x * 0.4), hp.y - px(25.)));
            hpb.line_to(point(head.x + px(8.), head.y + px(1. + bob_y * 0.3)));
            if let Ok(path) = hpb.build() {
                w.paint_path(path, heron);
            }
            rot_ellipse(w, point(hp.x - px(1.), hp.y - px(18.)), 8.5, 4.2, -0.22, heron);
            dot(w, head, 2.3, heron);
            // 18 kunang-kunang lembut di sekitar bakau
            c.fireflies(w, 18, 0.56, 0.89, hsla(0.18, 0.88, 0.74, 0.55 * k), 515);
        }
        Scene::RiceTerrace => {
            c.sky(w, hsla(0.52, 0.62, if dark { 0.26 } else { 0.72 }, if dark { 0.22 * k } else { 0.17 }), 0.58);
            // Matahari terbit hangat di kiri atas, awan pagi melintas & berkas sinar tipis
            c.sun_orb(w, 0.13, 0.15, m * 0.044, hsla(0.12, 0.92, if dark { 0.74 } else { 0.64 }, 0.52 * k));
            c.rays(w, 0.06, 3, 0.1, hsla(0.13, 0.8, if dark { 0.82 } else { 0.94 }, 0.065 * k));
            let mcl = hsla(0.14, 0.24, 0.96, if dark { 0.18 * k } else { 0.28 });
            c.cloud_drift(w, 0.28, 0.13, 0.0042, bw * 0.1, bh * 0.034, mcl);
            c.cloud_drift(w, 0.74, 0.11, 0.0034, bw * 0.085, bh * 0.03, Hsla { a: mcl.a * 0.85, ..mcl });
            // Kabut pagi tipis di lembah
            c.mist_band(w, 0.73, 0.01, 0.075, 0.09, hsla(0.45, 0.25, if dark { 0.8 } else { 0.96 }, 0.14 * k), 0.3);
            // 6 lapis undakan sawah terasering melengkung organik (pematang hijau tua + genangan air memantul langit)
            let water_sheen = hsla(0.52, 0.5, if dark { 0.66 } else { 0.88 }, if dark { 0.24 * k } else { 0.32 });
            for l in 0..6 {
                let lf = l as f32;
                let y_top = 0.72 + lf * 0.044;
                let col = hsla(0.28 + lf * 0.014, 0.54, if dark { 0.4 - lf * 0.035 } else { 0.54 - lf * 0.038 }, if dark { (0.24 + lf * 0.035) * k } else { 0.16 + lf * 0.025 });
                let bund = hsla(0.32, 0.56, if dark { 0.26 } else { 0.36 }, 0.48 * k);
                // Teras kiri
                let w_l = 0.24 + lf * 0.016;
                poly(w, &[c.p(0.0, 1.0), c.p(0.0, y_top), c.p(w_l * 0.55, y_top + 0.016), c.p(w_l, y_top + 0.055), c.p(w_l + 0.02, 1.0)], vgrad(col, Hsla { l: (col.l * 0.75).clamp(0.1, 0.8), ..col }));
                // Teras kanan
                let w_r = 0.24 + lf * 0.016;
                poly(w, &[c.p(1.0, 1.0), c.p(1.0, y_top), c.p(1.0 - w_r * 0.55, y_top + 0.016), c.p(1.0 - w_r, y_top + 0.055), c.p(1.0 - w_r - 0.02, 1.0)], vgrad(col, Hsla { l: (col.l * 0.75).clamp(0.1, 0.8), ..col }));
                // Genangan air tipis berkilau + garis pematang hijau tua
                let mut spb = PathBuilder::stroke(px(2.6));
                spb.move_to(c.p(0.0, y_top + 0.01));
                spb.curve_to(c.p(w_l * 0.94, y_top + 0.05), c.p(w_l * 0.52, y_top + 0.018));
                spb.move_to(c.p(1.0, y_top + 0.01));
                spb.curve_to(c.p(1.0 - w_r * 0.94, y_top + 0.05), c.p(1.0 - w_r * 0.52, y_top + 0.018));
                if let Ok(path) = spb.build() {
                    w.paint_path(path, water_sheen);
                }
                let mut bpb = PathBuilder::stroke(px(1.8));
                bpb.move_to(c.p(0.0, y_top));
                bpb.curve_to(c.p(w_l, y_top + 0.055), c.p(w_l * 0.55, y_top + 0.014));
                bpb.move_to(c.p(1.0, y_top));
                bpb.curve_to(c.p(1.0 - w_r, y_top + 0.055), c.p(1.0 - w_r * 0.55, y_top + 0.014));
                if let Ok(path) = bpb.build() {
                    w.paint_path(path, bund);
                }
            }
            // 2 pohon kelapa di tepi sawah
            let p_trunk = hsla(0.08, 0.36, if dark { 0.38 } else { 0.42 }, 0.48 * k);
            let p_frond = hsla(0.34, 0.54, if dark { 0.38 } else { 0.36 }, 0.48 * k);
            c.palm(w, 0.045, 0.035, 0.3, p_trunk, p_frond);
            c.palm(w, 0.955, -0.04, 0.33, p_trunk, p_frond);
            // Gubuk sawah (saung) kecil beratap jerami di tepi kanan
            let saung = c.p(0.865, 0.775);
            let bamboo = hsla(0.09, 0.42, if dark { 0.44 } else { 0.42 }, 0.56 * k);
            let thatch = hsla(0.11, 0.52, if dark { 0.48 } else { 0.52 }, 0.62 * k);
            let mut hpb = PathBuilder::stroke(px(2.0));
            hpb.move_to(point(saung.x - px(12.), saung.y + px(14.)));
            hpb.line_to(point(saung.x - px(12.), saung.y - px(6.)));
            hpb.move_to(point(saung.x + px(12.), saung.y + px(14.)));
            hpb.line_to(point(saung.x + px(12.), saung.y - px(6.)));
            hpb.move_to(point(saung.x - px(14.), saung.y + px(5.)));
            hpb.line_to(point(saung.x + px(14.), saung.y + px(5.)));
            if let Ok(path) = hpb.build() {
                w.paint_path(path, bamboo);
            }
            poly(w, &[point(saung.x - px(20.), saung.y - px(4.)), point(saung.x, saung.y - px(19.)), point(saung.x + px(20.), saung.y - px(4.))], thatch);
            // Kawanan 4 burung bangau/pipit terbang mulus + 2 capung/kupu-kupu melintas di atas sawah
            let bird_c = hsla(0.32, 0.22, if dark { 0.86 } else { 0.3 }, 0.48 * k);
            c.birds_flock(w, 4, 0.18, 0.017, 1.0, 5.4, bird_c, 521);
            for (off, spd, y0, ph, col) in [
                (0.12f32, 0.022f32, 0.8f32, 0.5f32, hsla(0.52, 0.86, 0.66, 0.62 * k)),
                (0.86, -0.02, 0.83, 2.2, hsla(0.12, 0.92, 0.68, 0.6 * k)),
            ] {
                let fx = c.wrap_x(off, spd, 0.05);
                let fy = y0 + 0.016 * (secs * 1.15 + ph).sin();
                let a = if fx > 0.24 && fx < 0.76 { 0.45 } else { 1.0 };
                c.butterfly_small(w, fx, fy, 4.8, ph, Hsla { a: col.a * a, ..col });
            }
            c.ground(w, hsla(0.3, 0.52, if dark { 0.24 } else { 0.52 }, if dark { 0.18 * k } else { 0.14 }), 0.08);
        }
        Scene::TropicalIsland => {
            c.sky(w, hsla(0.53, 0.74, if dark { 0.28 } else { 0.72 }, if dark { 0.24 * k } else { 0.18 }), 0.58);
            c.sun_orb(w, 0.86, 0.14, m * 0.048, hsla(0.13, 0.96, if dark { 0.72 } else { 0.62 }, 0.54 * k));
            let cl = hsla(0.54, 0.18, 0.97, if dark { 0.24 * k } else { 0.34 });
            c.cloud_drift(w, 0.18, 0.14, 0.005, bw * 0.1, bh * 0.044, cl);
            c.cloud_drift(w, 0.62, 0.12, 0.0038, bw * 0.08, bh * 0.036, Hsla { a: cl.a * 0.8, ..cl });
            // Kawanan burung camar melintas mulus di langit atas
            let gull = hsla(0.56, 0.2, if dark { 0.9 } else { 0.32 }, 0.5 * k);
            c.birds_flock(w, 3, 0.2, 0.018, 1.0, 5.5, gull, 522);
            // Perahu layar melaju satu arah mulus dengan c.wrap_x di pita laut bawah
            let bx = c.wrap_x(0.74, 0.009, 0.06);
            let hull = hsla(0.07, 0.48, if dark { 0.42 } else { 0.36 }, 0.62 * k);
            let sail_w = hsla(0.1, 0.2, 0.97, 0.68 * k);
            c.sailboat(w, bx, 0.835, (m * 0.026).clamp(13.0, 23.0), 1.0, hull, sail_w, 0.3);
            // 3 lapis ombak biru toska → biru laut + refleksi matahari
            c.wave(w, 0.835, 0.007, 14., 0.46, 0., hsla(0.49, 0.72, if dark { 0.44 } else { 0.6 }, if dark { 0.24 * k } else { 0.17 }));
            c.wave(w, 0.885, 0.008, 12., 0.58, 1.5, hsla(0.52, 0.7, if dark { 0.36 } else { 0.52 }, if dark { 0.28 * k } else { 0.19 }));
            c.wave(w, 0.935, 0.007, 10., 0.68, 3.0, hsla(0.55, 0.68, if dark { 0.28 } else { 0.46 }, if dark { 0.3 * k } else { 0.2 }));
            c.water_shimmer(w, 0.85, 0.84, 0.96, 0.06, 10, hsla(0.13, 0.9, 0.86, 0.44 * k), 520);
            // 2 pulau pasir melengkung di kiri & kanan + batu karang + semak tropis + 3 pohon kelapa
            let sand = hsla(0.11, 0.58, if dark { 0.56 } else { 0.76 }, 0.42 * k);
            let sand_wet = hsla(0.1, 0.52, if dark { 0.42 } else { 0.64 }, 0.34 * k);
            let rock = hsla(0.08, 0.2, if dark { 0.3 } else { 0.42 }, 0.48 * k);
            c.hill(w, 0.075, 0.19, 0.12, sand_wet);
            c.hill(w, 0.065, 0.16, 0.1, sand);
            c.hill(w, 0.925, 0.18, 0.11, sand_wet);
            c.hill(w, 0.935, 0.15, 0.09, sand);
            ellipse(w, c.p(0.175, 0.965), 11., 5.5, rock);
            ellipse(w, c.p(0.845, 0.97), 12., 5.5, rock);
            let trunk = hsla(0.08, 0.4, if dark { 0.4 } else { 0.42 }, 0.5 * k);
            let frond = hsla(0.35, 0.54, if dark { 0.4 } else { 0.38 }, 0.5 * k);
            c.palm(w, 0.04, 0.055, 0.37, trunk, frond);
            c.palm(w, 0.115, 0.035, 0.27, Hsla { a: trunk.a * 0.88, ..trunk }, Hsla { a: frond.a * 0.88, ..frond });
            c.palm(w, 0.945, -0.055, 0.35, trunk, frond);
            c.fern(w, 0.01, 0.97, 1.0, 0.095, frond, 0.6);
            c.fern(w, 0.99, 0.97, -1.0, 0.095, frond, 2.5);
        }
        _ => return false,
    }
    true
}
