//! Adegan latar kategori Situasi, Waktu & Cuaca (20 adegan rinci).
use super::{agrad, arc_stroke, clear, dot, ellipse, poly, rnd, rot_ellipse, star_poly, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};
use std::f32::consts::{PI, TAU};

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::Sunrise => {
            // Langit gradasi fajar: biru-ungu atas → semburat persik-oranye dari horizon
            c.sky(w, hsla(0.66, 0.48, if dark { 0.22 } else { 0.66 }, if dark { 0.24 } else { 0.16 }), 0.56);
            c.ground(w, hsla(0.07, 0.85, if dark { 0.48 } else { 0.66 }, if dark { 0.28 } else { 0.19 }), 0.56);
            // Bintang fajar samar yang mulai memudar di sepertiga atas
            c.stars(w, 26, 0.26, 0.24, 801);
            // Matahari terbit besar di kanan bawah + halo berlapis + berkas sinar fajar menyebar
            let sy = 0.85 - 0.016 * (secs * 0.25).sin();
            let sun_pt = c.p(0.87, sy);
            let sun_col = hsla(0.09, 0.95, 0.66, 0.58 * k);
            c.glow_ellipse(w, sun_pt, bw * 0.28, bh * 0.16, hsla(0.06, 0.9, 0.62, 0.24 * k));
            c.glow(w, sun_pt, m * 0.24, hsla(0.11, 0.95, 0.72, 0.28 * k));
            // 5 berkas sinar fajar radial miring menyebar ke atas-kiri
            for i in 0..5 {
                let ang = -2.75 + i as f32 * 0.26 + 0.02 * (secs * 0.2 + i as f32).sin();
                let spread = 0.09;
                let len = m * (0.48 + (i % 2) as f32 * 0.12);
                let p1 = point(sun_pt.x + px((ang - spread).cos() * len), sun_pt.y + px((ang - spread).sin() * len));
                let p2 = point(sun_pt.x + px((ang + spread).cos() * len), sun_pt.y + px((ang + spread).sin() * len));
                let ray_col = hsla(0.1, 0.92, 0.78, if dark { 0.075 } else { 0.055 });
                poly(w, &[sun_pt, p1, p2], agrad(315., ray_col, clear(ray_col)));
            }
            c.rays_from(w, 0.87, sy, -0.45, -0.45, 5, 0.65, hsla(0.09, 0.9, 0.8, if dark { 0.06 } else { 0.045 }));
            c.sun_orb(w, 0.87, sy, m * 0.064, sun_col);
            // Awan fluffy bertepi emas-merah muda di sepertiga atas
            let cl_top = hsla(0.86, 0.42, if dark { 0.44 } else { 0.76 }, if dark { 0.24 } else { 0.18 });
            let cl_rim = hsla(0.09, 0.9, if dark { 0.72 } else { 0.74 }, if dark { 0.26 } else { 0.18 });
            for (bx, by, rx, ry, spd) in [
                (0.15f32, 0.14f32, 0.105f32, 0.036f32, 0.004f32),
                (0.52, 0.09, 0.085, 0.026, 0.003),
                (0.82, 0.16, 0.115, 0.038, 0.005),
            ] {
                let fx = (bx + secs * spd) % 1.24 - 0.12;
                c.fluffy_cloud(w, fx, by, bw * rx, bh * ry, cl_top);
                c.fluffy_cloud(w, fx + 0.012, by + 0.012, bw * rx * 0.82, bh * ry * 0.46, cl_rim);
            }
            // 2 lapis perbukitan siluet + kabut lembah tipis
            c.mountain_ridge(
                w,
                &[(0., 0.84), (0.11, 0.78), (0.24, 0.88), (0.48, 0.92), (0.72, 0.89), (0.88, 0.81), (1., 0.85)],
                hsla(0.78, 0.34, if dark { 0.24 } else { 0.56 }, if dark { 0.28 } else { 0.16 }),
                hsla(0.06, 0.4, if dark { 0.16 } else { 0.5 }, 0.06 * k),
            );
            c.mist_band(w, 0.84, 0.008, 0.065, 0.22, hsla(0.08, 0.7, if dark { 0.68 } else { 0.86 }, if dark { 0.16 } else { 0.13 }), 0.4);
            c.mountain_ridge(
                w,
                &[(0., 0.89), (0.09, 0.84), (0.2, 0.93), (0.45, 0.96), (0.78, 0.94), (0.92, 0.87), (1., 0.9)],
                hsla(0.72, 0.3, if dark { 0.15 } else { 0.4 }, if dark { 0.4 } else { 0.22 }),
                hsla(0.72, 0.25, if dark { 0.1 } else { 0.32 }, 0.12 * k),
            );
            // Kawanan burung pagi terbang melintasi langit fajar dengan mulus
            let bird_col = hsla(0.06, 0.38, if dark { 0.85 } else { 0.34 }, 0.52 * k);
            c.birds_flock(w, 5, 0.19, 0.015, 1.0, 5.4, bird_col, 804);
            // Kilau embun pagi di sudut bawah kiri & kanan
            let dew = hsla(0.11, 0.85, 0.88, 1.);
            for i in 0..10u32 {
                let fx = if i < 5 { 0.02 + rnd(i, 802) * 0.17 } else { 0.81 + rnd(i, 802) * 0.17 };
                let fy = 0.89 + rnd(i, 803) * 0.09;
                let tw = 0.45 + 0.55 * (secs * (1.2 + rnd(i, 804)) + i as f32).sin().abs();
                let pt = c.p(fx, fy);
                dot(w, pt, 1.3 + rnd(i, 805) * 0.9, Hsla { a: 0.55 * tw * k, ..dew });
                if i % 3 == 0 {
                    c.star_sparkle(w, pt, 3.5, Hsla { a: 0.4 * tw * k, ..dew });
                }
            }
        }
        Scene::Morning => {
            // Langit biru pagi segar yang jernih
            c.sky(w, hsla(0.55, 0.74, if dark { 0.28 } else { 0.74 }, if dark { 0.24 } else { 0.18 }), 0.62);
            // Matahari pagi cerah di kiri atas + halo + 4 berkas sinar lembut
            let sun_pt = c.p(0.12, 0.14);
            c.glow(w, sun_pt, m * 0.2, hsla(0.14, 0.92, 0.82, 0.22 * k));
            c.sun_orb(w, 0.12, 0.14, m * 0.048, hsla(0.13, 0.96, 0.68, 0.54 * k));
            c.rays(w, 0.04, 4, 0.075, hsla(0.14, 0.82, 0.86, if dark { 0.065 } else { 0.048 }));
            // 3 gugus fluffy_cloud putih bergerak perlahan (parallax)
            let cl = hsla(0.55, 0.16, if dark { 0.88 } else { 0.99 }, if dark { 0.24 } else { 0.2 });
            for (bx, by, rx, ry, spd) in [
                (0.24f32, 0.14f32, 0.095f32, 0.036f32, 0.0065f32),
                (0.62, 0.09, 0.082, 0.03, 0.0045),
                (0.86, 0.17, 0.105, 0.038, 0.008),
            ] {
                let fx = (bx + secs * spd) % 1.24 - 0.12;
                c.fluffy_cloud(w, fx, by, bw * rx, bh * ry, cl);
            }
            // 2 lapis perbukitan hijau lembut + siluet pepohonan & rumput embun di tepi
            c.mountain_ridge(
                w,
                &[(0., 0.86), (0.14, 0.8), (0.28, 0.91), (0.52, 0.94), (0.76, 0.9), (0.9, 0.82), (1., 0.87)],
                hsla(0.38, 0.42, if dark { 0.26 } else { 0.58 }, if dark { 0.24 } else { 0.15 }),
                hsla(0.38, 0.35, if dark { 0.18 } else { 0.52 }, 0.05 * k),
            );
            c.hill(w, 0.08, 0.22, 0.11, hsla(0.34, 0.48, if dark { 0.24 } else { 0.52 }, if dark { 0.3 } else { 0.18 }));
            c.hill(w, 0.92, 0.24, 0.11, hsla(0.34, 0.48, if dark { 0.24 } else { 0.52 }, if dark { 0.3 } else { 0.18 }));
            let trunk = hsla(0.08, 0.35, if dark { 0.24 } else { 0.34 }, 0.42 * k);
            let canopy = hsla(0.34, 0.52, if dark { 0.32 } else { 0.46 }, 0.38 * k);
            c.tree(w, 0.06, 0.22, trunk, canopy, 806);
            c.tree(w, 0.93, 0.2, trunk, canopy, 807);
            // Rumput embun pagi di sudut kiri & kanan bawah (digabung dalam 1 PathBuilder::stroke)
            let mut grass = PathBuilder::stroke(px(1.4));
            let sway = 0.004 * (secs * 1.1).sin();
            for i in 0..18u32 {
                let side = if i < 9 { 0.01 + rnd(i, 808) * 0.18 } else { 0.81 + rnd(i, 808) * 0.18 };
                let h = 0.025 + rnd(i, 809) * 0.032;
                let lean = (rnd(i, 810) - 0.5) * 0.018 + sway;
                grass.move_to(c.p(side, 0.99));
                grass.curve_to(c.p(side + lean, 0.99 - h), c.p(side + lean * 0.3, 0.99 - h * 0.55));
            }
            if let Ok(path) = grass.build() {
                w.paint_path(path, hsla(0.35, 0.52, if dark { 0.38 } else { 0.42 }, 0.36 * k));
            }
            // 2 kupu-kupu di tepi bawah & 2 burung pagi melintas di kanan atas
            let bf1 = hsla(0.13, 0.85, if dark { 0.72 } else { 0.56 }, 0.62 * k);
            let bf2 = hsla(0.54, 0.78, if dark { 0.74 } else { 0.54 }, 0.58 * k);
            c.butterfly_small(w, 0.15 + 0.022 * (secs * 0.7).sin(), 0.82 + 0.018 * (secs * 1.1).cos(), 4.6, 0.4, bf1);
            c.butterfly_small(w, 0.84 + 0.02 * (secs * 0.65 + 1.5).cos(), 0.84 + 0.016 * (secs * 1.0).sin(), 4.2, 2.2, bf2);
            let bird_col = hsla(0.56, 0.3, if dark { 0.84 } else { 0.35 }, 0.45 * k);
            c.birds_flock(w, 3, 0.17, 0.014, -1.0, 5.2, bird_col, 810);
            // Serbuk cahaya pagi berkilau naik lembut
            c.rising(w, 22, 0.014, 0.022, 0.9, 1.3, hsla(0.14, 0.85, 0.84, 0.44 * k), 811);
            c.ground(w, hsla(0.35, 0.45, if dark { 0.24 } else { 0.58 }, if dark { 0.18 } else { 0.13 }), 0.1);
        }
        Scene::Sunny => {
            // Langit biru siang hari yang lapang dan cerah
            c.sky(w, hsla(0.56, 0.8, if dark { 0.3 } else { 0.72 }, if dark { 0.24 } else { 0.18 }), 0.64);
            // Matahari siang bersinar kuat di kanan atas + halo berlapis + lens flare diagonal samar
            let sun_pt = c.p(0.88, 0.13);
            let sun_col = hsla(0.13, 0.96, 0.64, 0.58 * k);
            c.glow(w, sun_pt, m * 0.23, hsla(0.13, 0.92, 0.76, 0.26 * k));
            c.sun_orb(w, 0.88, 0.13, m * 0.056, sun_col);
            // Cincin lens flare halus diagonal sangat samar (tetap di tepi kanan atas)
            let flare_pulse = 0.85 + 0.15 * (secs * 0.5).sin();
            c.glow(w, c.p(0.79, 0.2), m * 0.036, hsla(0.15, 0.85, 0.84, 0.14 * flare_pulse * k));
            arc_stroke(w, c.p(0.79, 0.2), m * 0.026, m * 0.026, 0., TAU, 0., 1.1, hsla(0.52, 0.65, 0.86, 0.14 * flare_pulse * k));
            c.glow(w, c.p(0.73, 0.25), m * 0.022, hsla(0.1, 0.8, 0.8, 0.11 * flare_pulse * k));
            // 4 gugus fluffy_cloud putih bertingkat dengan parallax & bayangan dasar lembut
            let cl_hi = hsla(0.56, 0.14, if dark { 0.9 } else { 0.99 }, if dark { 0.24 } else { 0.21 });
            let cl_sh = hsla(0.58, 0.24, if dark { 0.68 } else { 0.82 }, if dark { 0.14 } else { 0.12 });
            for (bx, by, rx, ry, spd) in [
                (0.12f32, 0.14f32, 0.095f32, 0.038f32, 0.007f32),
                (0.42, 0.08, 0.078, 0.028, 0.0045),
                (0.67, 0.16, 0.088, 0.032, 0.006),
                (0.92, 0.21, 0.105, 0.038, 0.009),
            ] {
                let fx = (bx + secs * spd) % 1.28 - 0.14;
                c.fluffy_cloud(w, fx, by + 0.008, bw * rx * 0.94, bh * ry * 0.72, cl_sh);
                c.fluffy_cloud(w, fx, by, bw * rx, bh * ry, cl_hi);
            }
            // Bukit hijau cerah & pohon rindang di sudut kiri bawah + bunga kecil di kanan bawah
            c.mountain_ridge(
                w,
                &[(0., 0.86), (0.13, 0.79), (0.28, 0.92), (0.55, 0.95), (0.78, 0.91), (0.93, 0.84), (1., 0.88)],
                hsla(0.33, 0.5, if dark { 0.26 } else { 0.56 }, if dark { 0.28 } else { 0.17 }),
                hsla(0.33, 0.42, if dark { 0.18 } else { 0.48 }, 0.06 * k),
            );
            c.tree(
                w,
                0.08,
                0.25,
                hsla(0.08, 0.38, if dark { 0.26 } else { 0.34 }, 0.46 * k),
                hsla(0.32, 0.56, if dark { 0.34 } else { 0.48 }, 0.42 * k),
                812,
            );
            // Semak & bunga kecil di sudut kanan bawah (tangkai dulu, lalu kelopak)
            let mut stems = PathBuilder::stroke(px(1.4));
            let mut buds = Vec::with_capacity(8);
            for i in 0..8u32 {
                let fx = 0.81 + i as f32 * 0.022 + (rnd(i, 813) - 0.5) * 0.008;
                let fy = 0.9 + rnd(i, 814) * 0.05;
                let sway = 0.004 * (secs * 1.1 + i as f32).sin();
                stems.move_to(c.p(fx, 0.99));
                stems.curve_to(c.p(fx + sway, fy), c.p(fx + sway * 0.4, (fy + 0.99) * 0.5));
                buds.push((i, c.p(fx + sway, fy)));
            }
            if let Ok(path) = stems.build() {
                w.paint_path(path, hsla(0.33, 0.5, if dark { 0.36 } else { 0.4 }, 0.42 * k));
            }
            for (i, tip) in buds {
                let fl_col = match i % 3 {
                    0 => hsla(0.14, 0.92, if dark { 0.72 } else { 0.58 }, 0.65 * k),
                    1 => hsla(0.95, 0.75, if dark { 0.76 } else { 0.64 }, 0.58 * k),
                    _ => hsla(0.16, 0.2, 0.96, 0.65 * k),
                };
                dot(w, tip, 2.8, fl_col);
                dot(w, tip, 1.1, hsla(0.12, 0.9, 0.7, 0.75 * k));
            }
            // 2 kupu-kupu melayang dekat tepi bawah & kawanan burung melintas mulus
            let bf1 = hsla(0.14, 0.9, if dark { 0.72 } else { 0.56 }, 0.6 * k);
            let bf2 = hsla(0.95, 0.78, if dark { 0.74 } else { 0.58 }, 0.56 * k);
            c.butterfly_small(w, 0.14 + 0.025 * (secs * 0.65).sin(), 0.84 + 0.018 * (secs * 1.1).cos(), 4.5, 0.5, bf1);
            c.butterfly_small(w, 0.86 + 0.022 * (secs * 0.6 + 1.8).cos(), 0.85 + 0.016 * (secs * 1.0).sin(), 4.2, 2.3, bf2);
            let bird_col = hsla(0.56, 0.28, if dark { 0.86 } else { 0.32 }, 0.44 * k);
            c.birds_flock(w, 3, 0.15, 0.015, 1.0, 5.4, bird_col, 814);
            c.ground(w, hsla(0.32, 0.48, if dark { 0.26 } else { 0.6 }, if dark { 0.18 } else { 0.13 }), 0.09);
        }
        Scene::Afternoon => {
            // Langit sore keemasan (golden hour) hangat
            c.sky(w, hsla(0.1, 0.68, if dark { 0.26 } else { 0.72 }, if dark { 0.24 } else { 0.18 }), 0.64);
            c.ground(w, hsla(0.08, 0.62, if dark { 0.28 } else { 0.64 }, if dark { 0.22 } else { 0.16 }), 0.18);
            // Matahari sore keemasan di kiri atas + berkas sinar miring panjang
            let sun_pt = c.p(0.13, 0.21);
            c.glow_ellipse(w, sun_pt, bw * 0.22, bh * 0.15, hsla(0.09, 0.92, 0.66, 0.24 * k));
            c.sun_orb(w, 0.13, 0.21, m * 0.054, hsla(0.09, 0.92, 0.64, 0.56 * k));
            c.rays(w, 0.06, 4, 0.12, hsla(0.11, 0.88, 0.78, if dark { 0.075 } else { 0.052 }));
            // 3 gugus awan bernuansa persik-emas berarak mulus satu arah
            let cl_warm = hsla(0.08, 0.64, if dark { 0.68 } else { 0.86 }, if dark { 0.24 } else { 0.19 });
            let cl_gold = hsla(0.11, 0.88, if dark { 0.76 } else { 0.84 }, if dark { 0.2 } else { 0.15 });
            for (bx, by, rx, ry, spd) in [
                (0.62f32, 0.11f32, 0.09f32, 0.032f32, -0.004f32),
                (0.82, 0.15, 0.11, 0.04, -0.0055),
                (0.94, 0.09, 0.08, 0.03, -0.0032),
            ] {
                c.cloud_drift(w, bx, by, spd, bw * rx, bh * ry, cl_warm);
                c.cloud_drift(w, bx - 0.014, by + 0.008, spd, bw * rx, bh * ry * 0.55, cl_gold);
            }
            // Siluet bukit & pepohonan sore dengan rim cahaya hangat di tepi kiri & kanan bawah
            c.mountain_ridge(
                w,
                &[(0., 0.84), (0.13, 0.78), (0.26, 0.9), (0.52, 0.93), (0.76, 0.89), (0.91, 0.81), (1., 0.86)],
                hsla(0.08, 0.45, if dark { 0.22 } else { 0.48 }, if dark { 0.3 } else { 0.18 }),
                hsla(0.07, 0.35, if dark { 0.14 } else { 0.38 }, 0.08 * k),
            );
            // Rim cahaya hangat di tepi pohon kiri & kanan menghadap matahari
            let rim = hsla(0.11, 0.95, 0.74, 0.22 * k);
            c.glow_ellipse(w, c.p(0.095, 0.82), bw * 0.055, bh * 0.07, rim);
            c.glow_ellipse(w, c.p(0.885, 0.84), bw * 0.05, bh * 0.065, rim);
            let trunk = hsla(0.07, 0.36, if dark { 0.2 } else { 0.3 }, 0.46 * k);
            let canopy = hsla(0.09, 0.46, if dark { 0.28 } else { 0.4 }, 0.42 * k);
            c.tree(w, 0.07, 0.24, trunk, canopy, 815);
            c.tree(w, 0.92, 0.22, trunk, canopy, 816);
            // 3 burung pulang ke sarang di sepertiga atas
            let bird_col = hsla(0.07, 0.4, if dark { 0.82 } else { 0.34 }, 0.5 * k);
            for i in 0..3u32 {
                let bx = (0.72 + i as f32 * 0.042 + secs * 0.008) % 1.15 - 0.08;
                let by = 0.18 + i as f32 * 0.022 + 0.006 * (secs * 1.4 + i as f32).sin();
                c.bird(w, bx, by, 5.5 - i as f32 * 0.5, 0.28 + 0.3 * (secs * 3.1 + i as f32 * 0.9).sin(), bird_col);
            }
            // Puluhan partikel debu cahaya emas melayang tenang di tepi
            c.rising(w, 28, 0.012, 0.022, 0.9, 1.5, hsla(0.12, 0.88, 0.78, 0.46 * k), 817);
        }
        Scene::Twilight => {
            // Langit senja (blue hour / twilight): indigo-ungu atas → magenta-jingga lembut bawah
            c.sky(w, hsla(0.74, 0.58, if dark { 0.18 } else { 0.54 }, if dark { 0.26 } else { 0.18 }), 0.68);
            c.ground(w, hsla(0.96, 0.68, if dark { 0.42 } else { 0.66 }, if dark { 0.25 } else { 0.18 }), 0.42);
            // Bintang mulai bermunculan + bintang jatuh + Venus (bintang senja) terang berkilau di kiri atas
            c.stars_rich(w, 48, 0.44, 0.48, 820);
            c.shooting_star(w, 12.0, c.star_col, 824);
            let venus = c.p(0.14, 0.14);
            let v_tw = 0.75 + 0.25 * (secs * 1.3).sin();
            let v_col = hsla(0.13, 0.45, if dark { 0.96 } else { 0.55 }, 0.82 * v_tw * k);
            c.glow(w, venus, 16., Hsla { a: 0.26 * v_tw * k, ..v_col });
            dot(w, venus, 2.3, v_col);
            c.star_sparkle(w, venus, 7.5, Hsla { a: 0.72 * v_tw * k, ..v_col });
            // Bulan sabit tipis perak-emas di kanan atas
            c.crescent(w, 0.87, 0.15, m * 0.038, hsla(0.13, 0.55, if dark { 0.92 } else { 0.74 }, 0.76 * k));
            // Awan tipis memanjang bernuansa lavender-pink melintas mulus + kawanan burung/kelelawar senja
            let cl_lav = hsla(0.86, 0.52, if dark { 0.5 } else { 0.72 }, if dark { 0.22 } else { 0.16 });
            let cl_pink = hsla(0.95, 0.62, if dark { 0.56 } else { 0.76 }, if dark { 0.18 } else { 0.14 });
            c.cloud_drift(w, 0.16, 0.21, 0.004, bw * 0.13, bh * 0.028, cl_lav);
            c.cloud_drift(w, 0.78, 0.22, -0.0035, bw * 0.11, bh * 0.024, cl_pink);
            c.cloud_drift(w, 0.48, 0.11, 0.0028, bw * 0.09, bh * 0.02, cl_lav);
            c.birds_flock(w, 4, 0.24, 0.017, -1.0, 5.2, hsla(0.75, 0.28, if dark { 0.12 } else { 0.28 }, 0.48 * k), 823);
            // 2 lapis siluet bukit & cemara jauh di sudut bawah
            c.mountain_ridge(
                w,
                &[(0., 0.85), (0.12, 0.79), (0.25, 0.9), (0.5, 0.94), (0.76, 0.9), (0.9, 0.81), (1., 0.86)],
                hsla(0.75, 0.36, if dark { 0.18 } else { 0.42 }, if dark { 0.34 } else { 0.2 }),
                hsla(0.75, 0.3, if dark { 0.1 } else { 0.32 }, 0.1 * k),
            );
            let pine_col = hsla(0.72, 0.34, if dark { 0.14 } else { 0.32 }, 0.44 * k);
            for (fx, h) in [(0.04f32, 0.18f32), (0.095, 0.14), (0.15, 0.11), (0.86, 0.12), (0.915, 0.16), (0.96, 0.2)] {
                c.pine(w, fx, h, pine_col);
            }
            // Titik lampu rumah jauh berkedip hangat di kaki bukit tepi kiri & kanan
            let lamp = hsla(0.11, 0.92, 0.72, 1.);
            for (i, (fx, fy)) in [(0.07f32, 0.91f32), (0.125, 0.93), (0.18, 0.95), (0.82, 0.94), (0.885, 0.92), (0.94, 0.93)].into_iter().enumerate() {
                let tw = 0.7 + 0.3 * (secs * (0.9 + i as f32 * 0.2) + i as f32 * 1.7).sin();
                let pt = c.p(fx, fy);
                c.glow(w, pt, 7., Hsla { a: 0.24 * tw * k, ..lamp });
                dot(w, pt, 1.5, Hsla { a: 0.78 * tw * k, ..lamp });
            }
            // Kunang-kunang pertama bermunculan
            c.fireflies(w, 10, 0.72, 0.94, hsla(0.16, 0.92, 0.76, 0.65 * k), 822);
        }
        Scene::MidnightAurora => {
            // Langit kutub tengah malam sangat dalam dengan bintang padat
            c.sky(w, hsla(0.64, 0.68, if dark { 0.11 } else { 0.44 }, if dark { 0.28 } else { 0.2 }), 0.85);
            c.stars_rich(w, 95, 0.62, 0.58, 825);
            c.shooting_star(w, 11.0, hsla(0.46, 0.8, 0.88, 0.78 * k), 829);
            // 5 pita tirai aurora hijau-toska-biru-ungu-magenta + garis tirai vertikal tipis
            let bands = [(0.42f32, 0.02f32, 0.17f32), (0.49, 0.06, 0.19), (0.57, 0.04, 0.15), (0.74, 0.08, 0.17), (0.84, 0.11, 0.15)];
            for (j, (hue, base, thick)) in bands.into_iter().enumerate() {
                let jf = j as f32;
                let mut pb = PathBuilder::fill();
                let steps = 54;
                let top = |s: f32| base + 0.042 * (s * 5.2 + secs * 0.28 + jf * 1.5).sin() + 0.018 * (s * 10.5 - secs * 0.36 + jf).sin();
                pb.move_to(c.p(0., top(0.)));
                for s in 1..=steps {
                    let fx = s as f32 / steps as f32;
                    pb.line_to(c.p(fx, top(fx)));
                }
                for s in (0..=steps).rev() {
                    let fx = s as f32 / steps as f32;
                    pb.line_to(c.p(fx, top(fx) + thick + 0.036 * (fx * 3.8 + secs * 0.24 + jf).sin()));
                }
                pb.close();
                let col = hsla(hue, 0.82, if dark { 0.54 } else { 0.56 }, if dark { 0.16 } else { 0.12 });
                if let Ok(path) = pb.build() {
                    w.paint_path(path, vgrad(col, clear(col)));
                }
                // Garis-garis tirai cahaya vertikal tipis samar di dalam pita aurora (1 stroke)
                let mut ray = PathBuilder::stroke(px(1.2));
                for r in 0..24 {
                    let fx = (r as f32 + 0.5) / 24. + 0.008 * (secs * 0.4 + r as f32 + jf).sin();
                    let ty = top(fx);
                    let len = thick * (0.55 + 0.4 * ((fx * 9. + secs * 0.5 + jf).sin() * 0.5 + 0.5));
                    ray.move_to(c.p(fx, ty));
                    ray.line_to(c.p(fx + 0.004, ty + len));
                }
                if let Ok(path) = ray.build() {
                    w.paint_path(path, Hsla { l: (col.l + 0.14).min(0.88), a: col.a * 0.65, ..col });
                }
            }
            // Pegunungan bersalju gelap & hutan cemara di tepi kiri & kanan bawah
            let rock = hsla(0.62, 0.32, if dark { 0.16 } else { 0.36 }, if dark { 0.5 } else { 0.26 });
            let snow = Some(hsla(0.47, 0.38, if dark { 0.72 } else { 0.86 }, 0.34 * k));
            c.peak(w, 0.07, 0.14, 0.72, rock, snow);
            c.peak(w, 0.18, 0.1, 0.81, rock, snow);
            c.peak(w, 0.83, 0.11, 0.8, rock, snow);
            c.peak(w, 0.94, 0.14, 0.7, rock, snow);
            let pine = hsla(0.54, 0.35, if dark { 0.15 } else { 0.32 }, 0.46 * k);
            let p_snow = Some(hsla(0.48, 0.3, 0.82, 0.28 * k));
            for (fx, h) in [(0.03f32, 0.22f32), (0.105, 0.17), (0.16, 0.13), (0.85, 0.14), (0.905, 0.19), (0.965, 0.24)] {
                c.pine_detailed(w, fx, h, pine, p_snow);
            }
            // Permukaan danau es bawah + refleksi warna aurora samar (hijau-toska & ungu)
            c.ground(w, hsla(0.6, 0.42, if dark { 0.14 } else { 0.44 }, if dark { 0.24 } else { 0.16 }), 0.12);
            c.water_shimmer(w, 0.14, 0.9, 0.98, 0.09, 9, hsla(0.45, 0.78, 0.58, 0.26 * k), 826);
            c.water_shimmer(w, 0.86, 0.9, 0.98, 0.09, 9, hsla(0.78, 0.72, 0.62, 0.24 * k), 827);
            c.water_shimmer(w, 0.5, 0.93, 0.98, 0.14, 6, hsla(0.5, 0.7, 0.58, 0.14 * k), 828);
            // Kilau serpihan salju halus melayang di udara kutub
            c.falling(w, 22, 0.018, 0.025, 0.75, 1.0, 0.014, hsla(0.48, 0.35, 0.94, 0.36 * k), 830);
        }
        Scene::Cloudy => {
            // Langit mendung lembut berlapis abu-biru
            c.sky(w, hsla(0.6, 0.2, if dark { 0.3 } else { 0.58 }, if dark { 0.24 } else { 0.18 }), 0.68);
            // Sesekali celah cahaya perak sangat lembut menembus sela awan di kanan atas
            let break_a = (0.35 + 0.65 * ((secs * 0.22).sin() * 0.5 + 0.5)) * if dark { 0.06 } else { 0.045 };
            c.rays(w, 0.7, 2, 0.09, hsla(0.58, 0.22, 0.88, break_a));
            // 3 lapis fluffy_cloud (jauh terang, tengah abu-perak, dekat lebih gelap) berarak parallax
            let cl_far = hsla(0.59, 0.14, if dark { 0.66 } else { 0.84 }, if dark { 0.2 } else { 0.16 });
            let cl_mid = hsla(0.6, 0.16, if dark { 0.5 } else { 0.68 }, if dark { 0.24 } else { 0.18 });
            let cl_near = hsla(0.61, 0.18, if dark { 0.36 } else { 0.54 }, if dark { 0.26 } else { 0.18 });
            for i in 0..4u32 {
                let fx = (rnd(i, 831) + secs * 0.0035) % 1.3 - 0.15;
                c.fluffy_cloud(w, fx, 0.08 + rnd(i, 832) * 0.08, bw * 0.12, bh * 0.042, cl_far);
            }
            for i in 0..4u32 {
                let fx = (rnd(i, 833) + secs * 0.006) % 1.3 - 0.15;
                c.fluffy_cloud(w, fx, 0.06 + rnd(i, 834) * 0.12, bw * 0.135, bh * 0.048, cl_mid);
            }
            for i in 0..3u32 {
                let fx = (rnd(i, 835) + secs * 0.009) % 1.34 - 0.17;
                c.fluffy_cloud(w, fx, 0.03 + rnd(i, 836) * 0.08, bw * 0.15, bh * 0.052, cl_near);
            }
            // 2 lapis bukit kelabu tenang & siluet pepohonan di tepi kiri/kanan bawah
            c.mountain_ridge(
                w,
                &[(0., 0.86), (0.14, 0.8), (0.28, 0.91), (0.52, 0.94), (0.76, 0.9), (0.9, 0.82), (1., 0.87)],
                hsla(0.6, 0.16, if dark { 0.26 } else { 0.52 }, if dark { 0.28 } else { 0.16 }),
                hsla(0.6, 0.14, if dark { 0.18 } else { 0.44 }, 0.06 * k),
            );
            c.mountain_ridge(
                w,
                &[(0., 0.91), (0.1, 0.86), (0.22, 0.95), (0.5, 0.97), (0.8, 0.94), (0.93, 0.88), (1., 0.92)],
                hsla(0.6, 0.18, if dark { 0.2 } else { 0.42 }, if dark { 0.36 } else { 0.2 }),
                hsla(0.6, 0.14, if dark { 0.14 } else { 0.36 }, 0.08 * k),
            );
            let tr = hsla(0.6, 0.14, if dark { 0.22 } else { 0.38 }, 0.38 * k);
            let cn = hsla(0.58, 0.18, if dark { 0.28 } else { 0.44 }, 0.34 * k);
            c.tree(w, 0.06, 0.2, tr, cn, 837);
            c.pine(w, 0.13, 0.14, cn);
            c.pine(w, 0.88, 0.15, cn);
            c.tree(w, 0.94, 0.19, tr, cn, 838);
            // Kawanan burung melintas tenang di bawah langit mendung
            let bc = hsla(0.6, 0.16, if dark { 0.72 } else { 0.34 }, 0.42 * k);
            c.birds_flock(w, 3, 0.24, 0.014, 1.0, 5.0, bc, 839);
            c.ground(w, hsla(0.6, 0.14, if dark { 0.24 } else { 0.54 }, if dark { 0.16 } else { 0.12 }), 0.09);
        }
        Scene::Thunderstorm => {
            // Langit badai gelap dramatis
            c.sky(w, hsla(0.63, 0.32, if dark { 0.18 } else { 0.42 }, if dark { 0.28 } else { 0.2 }), 0.72);
            // Awan cumulonimbus tebal bertingkat di bagian atas
            let cl_top = hsla(0.63, 0.22, if dark { 0.32 } else { 0.48 }, if dark { 0.28 } else { 0.2 });
            let cl_base = hsla(0.64, 0.26, if dark { 0.2 } else { 0.36 }, if dark { 0.34 } else { 0.22 });
            for i in 0..7u32 {
                let fx = (rnd(i, 841) * 1.15 - 0.07 + secs * 0.004).rem_euclid(1.25) - 0.12;
                c.fluffy_cloud(w, fx, 0.04 + rnd(i, 842) * 0.05, bw * 0.14, bh * 0.058, cl_top);
            }
            for i in 0..6u32 {
                let fx = (rnd(i, 843) * 1.15 - 0.07 + secs * 0.006).rem_euclid(1.25) - 0.12;
                c.fluffy_cloud(w, fx, 0.09 + rnd(i, 844) * 0.04, bw * 0.15, bh * 0.052, cl_base);
            }
            // Kilat bercabang rinci, jarang & tenang (periode 6.5 detik, bukan strobo!)
            let cyc = 6.5;
            let ph = (secs % cyc) / cyc;
            if ph < 0.065 {
                let fade = (1. - ph / 0.065).powf(1.5);
                let a = fade * 0.52 * k;
                let left = ((secs / cyc) as u32) % 2 == 0;
                let bx = if left { 0.13 } else { 0.87 };
                let dir = if left { 1.0f32 } else { -1.0 };
                let bolt = hsla(0.58, 0.65, 0.94, a);
                // Pijar lembut di dalam awan cumulonimbus
                c.glow_ellipse(w, c.p(bx, 0.12), bw * 0.15, bh * 0.08, hsla(0.59, 0.6, 0.88, a * 0.45));
                c.glow(w, c.p(bx, 0.22), m * 0.15, Hsla { a: a * 0.28, ..bolt });
                // Batang utama zig-zag + aura
                let pts = [
                    c.p(bx, 0.08),
                    c.p(bx - dir * 0.022, 0.15),
                    c.p(bx + dir * 0.014, 0.2),
                    c.p(bx - dir * 0.018, 0.28),
                    c.p(bx + dir * 0.008, 0.35),
                    c.p(bx - dir * 0.012, 0.42),
                ];
                let mut halo = PathBuilder::stroke(px(5.2));
                halo.move_to(pts[0]);
                for q in &pts[1..] {
                    halo.line_to(*q);
                }
                if let Ok(path) = halo.build() {
                    w.paint_path(path, Hsla { a: a * 0.28, ..bolt });
                }
                let mut main_b = PathBuilder::stroke(px(2.1));
                main_b.move_to(pts[0]);
                for q in &pts[1..] {
                    main_b.line_to(*q);
                }
                if let Ok(path) = main_b.build() {
                    w.paint_path(path, bolt);
                }
                // 2 cabang samping tipis (1 stroke)
                let mut br = PathBuilder::stroke(px(1.1));
                br.move_to(pts[1]);
                br.line_to(c.p(bx - dir * 0.052, 0.22));
                br.line_to(c.p(bx - dir * 0.042, 0.27));
                br.move_to(pts[3]);
                br.line_to(c.p(bx + dir * 0.024, 0.34));
                br.line_to(c.p(bx + dir * 0.016, 0.39));
                if let Ok(path) = br.build() {
                    w.paint_path(path, Hsla { a: a * 0.72, ..bolt });
                }
            }
            // Hujan deras 2 lapis (belakang tipis + depan miring tajam)
            let drop_far = if dark { hsla(0.58, 0.32, 0.82, 0.24 * k) } else { hsla(0.6, 0.34, 0.42, 0.22 * k) };
            let drop_near = if dark { hsla(0.58, 0.38, 0.86, 0.42 * k) } else { hsla(0.6, 0.38, 0.36, 0.36 * k) };
            c.rain(w, 9500., 0.032, 0.2, 0.58, drop_far, 845);
            c.rain(w, 5500., 0.05, 0.3, 0.86, drop_near, 846);
            // Siluet pepohonan merunduk tertiup angin di kiri & kanan bawah
            let bend = 0.024 + 0.01 * (secs * 2.4).sin();
            let tree_col = hsla(0.62, 0.26, if dark { 0.16 } else { 0.32 }, 0.46 * k);
            for (fx, h) in [(0.05f32, 0.2f32), (0.12, 0.15), (0.89, 0.16), (0.95, 0.21)] {
                let mut tr = PathBuilder::stroke(px(4.));
                tr.move_to(c.p(fx, 1.0));
                tr.curve_to(c.p(fx + bend, 1.0 - h), c.p(fx + bend * 0.3, 1.0 - h * 0.55));
                if let Ok(path) = tr.build() {
                    w.paint_path(path, tree_col);
                }
                rot_ellipse(w, c.p(fx + bend + 0.012, 1.0 - h), bw * 0.036, bh * 0.026, 0.32, tree_col);
                rot_ellipse(w, c.p(fx + bend - 0.008, 1.0 - h * 0.88), bw * 0.026, bh * 0.02, 0.26, Hsla { a: tree_col.a * 0.82, ..tree_col });
            }
            // Riak & cipratan air hujan di permukaan bawah tepi kiri & kanan
            let mut sp = PathBuilder::stroke(px(1.1));
            for i in 0..10u32 {
                let fx = if i % 2 == 0 { 0.03 + rnd(i, 847) * 0.19 } else { 0.78 + rnd(i, 847) * 0.19 };
                let fy = 0.93 + rnd(i, 848) * 0.05;
                let ph_s = (secs * 1.9 + rnd(i, 849) * 3.) % 1.0;
                let pt = c.p(fx, fy);
                let rx = 3. + ph_s * 12.;
                let bb = Bounds::new(point(pt.x - px(rx), pt.y - px(rx * 0.28)), size(px(rx * 2.), px(rx * 0.56)));
                w.paint_quad(fill(bb, gpui::transparent_black()).corner_radii(px(rx)).border_widths(px(1.)).border_color(Hsla { a: 0.35 * (1. - ph_s) * k, ..drop_near }));
                if ph_s < 0.35 {
                    let h_s = (1. - ph_s / 0.35) * 6.;
                    sp.move_to(point(pt.x - px(3.), pt.y));
                    sp.line_to(point(pt.x - px(5.5), pt.y - px(h_s)));
                    sp.move_to(point(pt.x + px(3.), pt.y));
                    sp.line_to(point(pt.x + px(5.5), pt.y - px(h_s)));
                }
            }
            if let Ok(path) = sp.build() {
                w.paint_path(path, Hsla { a: 0.34 * k, ..drop_near });
            }
            c.ground(w, hsla(0.62, 0.28, if dark { 0.2 } else { 0.42 }, if dark { 0.2 } else { 0.14 }), 0.09);
        }
        Scene::Drizzle => {
            // Langit gerimis abu-toska sejuk dengan awan tipis datar di atas
            c.sky(w, hsla(0.53, 0.26, if dark { 0.28 } else { 0.62 }, if dark { 0.22 } else { 0.17 }), 0.6);
            c.mist_band(w, 0.04, 0.006, 0.075, 0.18, hsla(0.54, 0.2, if dark { 0.52 } else { 0.78 }, if dark { 0.2 } else { 0.15 }), 0.2);
            c.mist_band(w, 0.11, 0.005, 0.06, 0.14, hsla(0.55, 0.18, if dark { 0.46 } else { 0.72 }, if dark { 0.16 } else { 0.13 }), 2.1);
            // Gerimis halus 2 lapis (sangat halus & lambat)
            let drop1 = if dark { hsla(0.54, 0.28, 0.84, 0.2 * k) } else { hsla(0.56, 0.32, 0.44, 0.18 * k) };
            let drop2 = if dark { hsla(0.55, 0.32, 0.88, 0.3 * k) } else { hsla(0.57, 0.36, 0.4, 0.26 * k) };
            c.rain(w, 14500., 0.018, 0.06, 0.28, drop1, 850);
            c.rain(w, 12000., 0.026, 0.1, 0.42, drop2, 851);
            // Siluet ranting & dedaunan di sudut kiri & kanan atas dengan tetes air berkumpul dan menetes jatuh
            let twig = hsla(0.48, 0.28, if dark { 0.26 } else { 0.34 }, 0.46 * k);
            let leaf_c = hsla(0.45, 0.38, if dark { 0.32 } else { 0.38 }, 0.42 * k);
            for (side_x, dir, phase_off) in [(0.0f32, 1.0f32, 0.0f32), (1.0, -1.0, 1.7)] {
                let mut pb = PathBuilder::stroke(px(2.2));
                pb.move_to(c.p(side_x, 0.05));
                pb.curve_to(c.p(side_x + dir * 0.14, 0.12), c.p(side_x + dir * 0.07, 0.07));
                pb.move_to(c.p(side_x + dir * 0.06, 0.08));
                pb.curve_to(c.p(side_x + dir * 0.11, 0.17), c.p(side_x + dir * 0.08, 0.13));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, twig);
                }
                for (j, (lx, ly, ang)) in [(0.055f32, 0.085f32, 0.5f32), (0.095, 0.115, 0.7), (0.135, 0.132, 0.45), (0.105, 0.175, 0.85)].into_iter().enumerate() {
                    let pt = c.p(side_x + dir * lx, ly);
                    rot_ellipse(w, pt, 12., 5.2, dir * ang, leaf_c);
                    // Tetes air bergelayut & sesekali jatuh dari ujung daun
                    let cyc = (secs * 0.42 + j as f32 * 0.7 + phase_off) % 1.0;
                    let tip = point(pt.x + px(dir * 9.), pt.y + px(5.));
                    if cyc < 0.65 {
                        let grow = 1.2 + (cyc / 0.65) * 2.0;
                        dot(w, tip, grow, Hsla { a: 0.68 * k, ..drop2 });
                    } else {
                        let fall = (cyc - 0.65) / 0.35;
                        let drop_pt = point(tip.x, tip.y + px(fall * fall * bh * 0.42));
                        ellipse(w, drop_pt, 1.7, 3.2, Hsla { a: 0.6 * (1. - fall) * k, ..drop2 });
                    }
                }
            }
            // Permukaan genangan tenang + pantulan langit lembut + 12 riak konsentris ganda di tepi kiri/kanan
            c.ground(w, hsla(0.55, 0.28, if dark { 0.26 } else { 0.56 }, if dark { 0.2 } else { 0.14 }), 0.11);
            c.water_shimmer(w, 0.12, 0.91, 0.98, 0.09, 5, Hsla { a: 0.18 * k, ..drop2 }, 852);
            c.water_shimmer(w, 0.88, 0.91, 0.98, 0.09, 5, Hsla { a: 0.18 * k, ..drop2 }, 853);
            for i in 0..12u32 {
                let side = if i % 2 == 0 { 0.03 + rnd(i, 854) * 0.18 } else { 0.79 + rnd(i, 854) * 0.18 };
                let ph = (secs * 0.55 + rnd(i, 855) * 3.) % 1.0;
                let pt = c.p(side, 0.89 + rnd(i, 856) * 0.09);
                for (scale, a_mul) in [(1.0f32, 0.42f32), (0.62, 0.26)] {
                    let rx = (4. + ph * 20.) * scale;
                    let ry = rx * 0.3;
                    let bb = Bounds::new(point(pt.x - px(rx), pt.y - px(ry)), size(px(rx * 2.), px(ry * 2.)));
                    w.paint_quad(fill(bb, gpui::transparent_black()).corner_radii(px(rx)).border_widths(px(1.)).border_color(Hsla { a: a_mul * (1. - ph) * k, ..drop2 }));
                }
            }
        }
        Scene::Rainbow => {
            // Langit biru sehabis hujan yang segar + 1 sisi awan hujan memudar + sinar matahari dari kanan atas
            c.sky(w, hsla(0.55, 0.68, if dark { 0.28 } else { 0.74 }, if dark { 0.22 } else { 0.17 }), 0.6);
            c.glow(w, c.p(0.9, 0.11), m * 0.18, hsla(0.13, 0.92, 0.82, 0.22 * k));
            c.rays_from(w, 0.9, 0.11, -0.45, 0.48, 4, 0.42, hsla(0.13, 0.85, 0.86, if dark { 0.06 } else { 0.045 }));
            // Awan hujan kelabu memudar melintas mulus di langit atas
            let rain_cl = hsla(0.6, 0.22, if dark { 0.42 } else { 0.62 }, if dark { 0.22 } else { 0.16 });
            c.cloud_drift(w, 0.09, 0.11, 0.004, bw * 0.11, bh * 0.042, rain_cl);
            // Pelangi sekunder (double rainbow!) lebih samar dengan urutan warna terbalik di luar
            let hues = [0.0f32, 0.06, 0.14, 0.34, 0.52, 0.64, 0.78];
            for (j, hue) in hues.iter().rev().enumerate() {
                let col = hsla(*hue, 0.72, if dark { 0.66 } else { 0.6 }, if dark { 0.065 } else { 0.052 });
                let mut pb = PathBuilder::stroke(px(3.5));
                let y_edge = 0.25 + j as f32 * 0.008;
                let y_top = -0.05 + j as f32 * 0.008;
                pb.move_to(c.p(0.01, y_edge));
                pb.curve_to(c.p(0.99, y_edge), c.p(0.5, y_top));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, col);
                }
            }
            // Pelangi utama 7 warna spektrum lembut melengkung anggun di sepertiga atas
            for (j, hue) in hues.into_iter().enumerate() {
                let col = hsla(hue, 0.8, if dark { 0.64 } else { 0.58 }, if dark { 0.16 } else { 0.13 });
                let mut pb = PathBuilder::stroke(px(4.8));
                let y_edge = 0.32 + j as f32 * 0.01;
                let y_top = 0.015 + j as f32 * 0.01;
                pb.move_to(c.p(0.06, y_edge));
                pb.curve_to(c.p(0.94, y_edge), c.p(0.5, y_top));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, col);
                }
            }
            // 3 gugus awan putih empuk berarak mulus di langit sehabis hujan
            let cl = hsla(0.55, 0.16, if dark { 0.9 } else { 0.99 }, if dark { 0.26 } else { 0.21 });
            c.cloud_drift(w, 0.07, 0.33, 0.0038, bw * 0.095, bh * 0.042, cl);
            c.cloud_drift(w, 0.15, 0.36, 0.0048, bw * 0.075, bh * 0.032, cl);
            c.cloud_drift(w, 0.92, 0.33, 0.0034, bw * 0.1, bh * 0.044, cl);
            c.birds_flock(w, 3, 0.18, 0.015, 1.0, 5.2, hsla(0.58, 0.24, if dark { 0.84 } else { 0.34 }, 0.44 * k), 863);
            // Bukit hijau basah & rumput berbunga di kiri/kanan bawah + titik gerimis terakhir berkilau
            c.mountain_ridge(
                w,
                &[(0., 0.86), (0.14, 0.8), (0.28, 0.91), (0.55, 0.94), (0.78, 0.9), (0.91, 0.82), (1., 0.87)],
                hsla(0.34, 0.52, if dark { 0.26 } else { 0.54 }, if dark { 0.28 } else { 0.17 }),
                hsla(0.34, 0.44, if dark { 0.18 } else { 0.46 }, 0.06 * k),
            );
            for i in 0..12u32 {
                let fx = if i < 6 { 0.02 + rnd(i, 858) * 0.18 } else { 0.8 + rnd(i, 858) * 0.18 };
                let fy = 0.9 + rnd(i, 859) * 0.07;
                let fc = hsla([0.14, 0.92, 0.56, 0.78][(i % 4) as usize], 0.82, if dark { 0.74 } else { 0.6 }, 0.58 * k);
                dot(w, c.p(fx, fy), 2.3, fc);
            }
            // 2 kupu-kupu ceria dekat tepi bawah
            c.butterfly_small(w, 0.14 + 0.024 * (secs * 0.72).sin(), 0.84 + 0.018 * (secs * 1.15).cos(), 4.6, 0.4, hsla(0.14, 0.9, if dark { 0.74 } else { 0.56 }, 0.62 * k));
            c.butterfly_small(w, 0.86 + 0.022 * (secs * 0.66 + 1.6).cos(), 0.85 + 0.016 * (secs * 1.05).sin(), 4.3, 2.0, hsla(0.86, 0.78, if dark { 0.76 } else { 0.58 }, 0.58 * k));
            // Titik gerimis terakhir berkilau turun pelan di tepi kiri dengan fade halus di ujung
            for i in 0..16u32 {
                let fx = 0.03 + rnd(i, 860) * 0.18;
                let ph = (rnd(i, 861) + secs * (0.09 + rnd(i, 862) * 0.06)).rem_euclid(1.0);
                let fy = 0.12 + ph * 0.76;
                let edge_fade = (ph * 6.0).min(1.0) * ((1.0 - ph) * 6.0).min(1.0);
                let tw = 0.4 + 0.6 * (secs * 2.2 + i as f32).sin().abs();
                dot(w, c.p(fx, fy), 1.2, hsla(0.54, 0.4, 0.94, 0.52 * tw * edge_fade * k));
            }
            c.ground(w, hsla(0.34, 0.48, if dark { 0.26 } else { 0.58 }, if dark { 0.18 } else { 0.13 }), 0.09);
        }
        Scene::Foggy => {
            // Langit berkabut perak-biru sunyi
            c.sky(w, hsla(0.58, 0.16, if dark { 0.36 } else { 0.68 }, if dark { 0.24 } else { 0.18 }), 0.7);
            let fog_hi = hsla(0.58, 0.12, if dark { 0.8 } else { 0.95 }, if dark { 0.18 } else { 0.16 });
            let fog_lo = hsla(0.59, 0.14, if dark { 0.72 } else { 0.9 }, if dark { 0.16 } else { 0.14 });
            // Pita kabut atas + siluet burung meluncur pelan menembus kabut atas
            c.mist_band(w, 0.05, 0.01, 0.09, 0.14, fog_hi, 0.3);
            c.birds_flock(w, 3, 0.19, 0.009, 1.0, 5.0, hsla(0.58, 0.18, if dark { 0.42 } else { 0.44 }, 0.24 * k), 865);
            c.mist_band(w, 0.15, 0.012, 0.085, -0.11, fog_lo, 2.4);
            // Kedalaman atmosferik 3 lapis cemara yang makin pudar masuk ke dalam kabut
            let p_far = hsla(0.58, 0.18, if dark { 0.42 } else { 0.56 }, 0.15 * k);
            let p_mid = hsla(0.58, 0.2, if dark { 0.3 } else { 0.44 }, 0.26 * k);
            let p_near = hsla(0.58, 0.22, if dark { 0.2 } else { 0.34 }, 0.4 * k);
            for (fx, h) in [(0.17f32, 0.15f32), (0.21, 0.12), (0.79, 0.13), (0.84, 0.16)] {
                c.pine(w, fx, h, p_far);
            }
            c.mist_band(w, 0.77, 0.011, 0.1, 0.13, fog_lo, 1.1);
            for (fx, h) in [(0.085f32, 0.2f32), (0.14, 0.17), (0.88, 0.18), (0.93, 0.21)] {
                c.pine_detailed(w, fx, h, p_mid, None);
            }
            // Tiang lampu jalan redup di tepi kiri (dengan halo kabut hangat) & kanan jauh
            let pole_c = hsla(0.6, 0.16, if dark { 0.22 } else { 0.32 }, 0.48 * k);
            let lamp_top = c.p(0.115, 0.73);
            let mut lamp_pb = PathBuilder::stroke(px(2.4));
            lamp_pb.move_to(c.p(0.115, 1.0));
            lamp_pb.line_to(lamp_top);
            lamp_pb.curve_to(c.p(0.142, 0.742), c.p(0.128, 0.715));
            if let Ok(path) = lamp_pb.build() {
                w.paint_path(path, pole_c);
            }
            let bulb = c.p(0.142, 0.748);
            let l_col = hsla(0.11, 0.85, if dark { 0.76 } else { 0.64 }, 1.);
            c.glow(w, bulb, m * 0.13, Hsla { a: 0.26 * k, ..l_col });
            c.glow_ellipse(w, bulb, bw * 0.09, bh * 0.055, Hsla { a: 0.18 * k, ..l_col });
            dot(w, bulb, 3.0, Hsla { a: 0.78 * k, ..l_col });
            // Tiang lampu jauh di kanan (lebih samar masuk kabut)
            let mut lamp2 = PathBuilder::stroke(px(1.6));
            lamp2.move_to(c.p(0.895, 1.0));
            lamp2.line_to(c.p(0.895, 0.81));
            if let Ok(path) = lamp2.build() {
                w.paint_path(path, Hsla { a: 0.24 * k, ..pole_c });
            }
            c.glow(w, c.p(0.895, 0.81), m * 0.055, Hsla { a: 0.14 * k, ..l_col });
            dot(w, c.p(0.895, 0.81), 1.8, Hsla { a: 0.42 * k, ..l_col });
            // Cemara depan paling tepi + pita kabut bawah terdepan
            c.pine_detailed(w, 0.03, 0.25, p_near, None);
            c.pine_detailed(w, 0.97, 0.25, p_near, None);
            c.mist_band(w, 0.86, 0.01, 0.12, -0.16, fog_hi, 3.6);
            // Partikel embun mikro melayang sangat lambat
            c.falling(w, 34, 0.008, 0.012, 0.7, 0.7, 0.018, hsla(0.58, 0.15, if dark { 0.9 } else { 0.55 }, 0.28 * k), 864);
            c.ground(w, hsla(0.58, 0.14, if dark { 0.44 } else { 0.82 }, if dark { 0.2 } else { 0.16 }), 0.14);
        }
        Scene::Windy => {
            // Langit biru berangin + awan memanjang tipis (lenticular/streaky) melaju perlahan
            c.sky(w, hsla(0.54, 0.54, if dark { 0.26 } else { 0.72 }, if dark { 0.22 } else { 0.17 }), 0.6);
            let streak = hsla(0.55, 0.2, if dark { 0.86 } else { 0.98 }, if dark { 0.22 } else { 0.18 });
            for (bx, by, rx, spd) in [(0.16f32, 0.1f32, 0.14f32, 0.018f32), (0.58, 0.15, 0.16, 0.024), (0.85, 0.08, 0.12, 0.015)] {
                let fx = (bx + secs * spd) % 1.32 - 0.16;
                c.cloud(w, fx, by, bw * rx, bh * 0.018, streak);
                c.cloud(w, fx + 0.04, by - 0.007, bw * rx * 0.68, bh * 0.012, Hsla { a: streak.a * 0.7, ..streak });
            }
            // 7 garis aliran embusan angin melengkung spiral (curl/swirl di ujung!)
            let gust_col = hsla(0.54, 0.28, if dark { 0.88 } else { 0.46 }, 0.28 * k);
            let mut gust = PathBuilder::stroke(px(1.5));
            for i in 0..7u32 {
                let spd = 0.15 + rnd(i, 866) * 0.1;
                let ph = (secs * spd + rnd(i, 867) * 2.) % 1.38 - 0.2;
                let fy = if i < 4 { 0.06 + i as f32 * 0.052 } else { 0.75 + (i - 4) as f32 * 0.06 };
                let len = 0.14 + rnd(i, 868) * 0.07;
                let end_x = ph + len;
                let end_y = fy - 0.012;
                gust.move_to(c.p(ph, fy));
                gust.curve_to(c.p(end_x, end_y), c.p(ph + len * 0.5, fy + 0.016));
                // Spiral ujung embusan angin
                let curl_r = 7.5 + rnd(i, 869) * 4.;
                let cc = point(c.p(end_x, end_y).x, c.p(end_x, end_y).y - px(curl_r));
                for s in 1..=12 {
                    let t = s as f32 / 12.;
                    let a = PI * 0.5 - t * TAU * 0.88;
                    let r = curl_r * (1. - t * 0.55);
                    gust.line_to(point(cc.x + px(a.cos() * r), cc.y + px(a.sin() * r)));
                }
            }
            if let Ok(path) = gust.build() {
                w.paint_path(path, gust_col);
            }
            // Pohon & semak rumput di kiri & kanan bawah yang condong & berayun kuat seirama angin
            let gust_wave = 0.022 + 0.012 * (secs * 1.9).sin() + 0.006 * (secs * 3.1).sin();
            let trunk = hsla(0.08, 0.34, if dark { 0.24 } else { 0.34 }, 0.46 * k);
            let canopy = hsla(0.33, 0.5, if dark { 0.32 } else { 0.42 }, 0.42 * k);
            for (fx, h) in [(0.06f32, 0.24f32), (0.91, 0.22)] {
                let mut tr = PathBuilder::stroke(px(4.5));
                tr.move_to(c.p(fx, 1.0));
                tr.curve_to(c.p(fx + gust_wave * 1.15, 1.0 - h), c.p(fx + gust_wave * 0.35, 1.0 - h * 0.55));
                if let Ok(path) = tr.build() {
                    w.paint_path(path, trunk);
                }
                let tx = fx + gust_wave * 1.15;
                let ty = 1.0 - h;
                rot_ellipse(w, c.p(tx + 0.018, ty), bw * 0.046, bh * 0.032, 0.28, canopy);
                rot_ellipse(w, c.p(tx - 0.008, ty + 0.016), bw * 0.036, bh * 0.025, 0.22, Hsla { l: (canopy.l * 0.86).max(0.14), ..canopy });
                rot_ellipse(w, c.p(tx + 0.034, ty + 0.012), bw * 0.03, bh * 0.02, 0.34, Hsla { l: (canopy.l * 1.12).min(0.8), ..canopy });
            }
            let mut grass = PathBuilder::stroke(px(1.5));
            for i in 0..22u32 {
                let fx = if i < 11 { 0.01 + rnd(i, 870) * 0.19 } else { 0.8 + rnd(i, 870) * 0.19 };
                let h = 0.035 + rnd(i, 871) * 0.04;
                let sw = gust_wave * (0.9 + 0.4 * (secs * 2.3 + i as f32).sin());
                grass.move_to(c.p(fx, 0.99));
                grass.curve_to(c.p(fx + sw, 0.99 - h), c.p(fx + sw * 0.35, 0.99 - h * 0.6));
            }
            if let Ok(path) = grass.build() {
                w.paint_path(path, hsla(0.33, 0.48, if dark { 0.36 } else { 0.4 }, 0.42 * k));
            }
            // 36 daun hijau & kuning + biji dandelion berputar terbawa angin menyamping
            let leaf_g = hsla(0.32, 0.55, if dark { 0.54 } else { 0.44 }, 0.52 * k);
            let leaf_y = hsla(0.13, 0.78, if dark { 0.62 } else { 0.5 }, 0.5 * k);
            let dand = hsla(0.15, 0.15, if dark { 0.94 } else { 0.52 }, 0.56 * k);
            for i in 0..36u32 {
                let spd = 0.075 + rnd(i, 872) * 0.07;
                let fx = c.wrap_x(rnd(i, 873), spd, 0.06);
                let base_y = rnd(i, 874);
                let fy = (base_y + secs * 0.015 + 0.035 * (secs * 1.4 + i as f32).sin()).rem_euclid(1.0);
                // Memudar halus saat melintas kolom tengah (tanpa menghilang mendadak)
                let dist_x = ((fx - 0.5).abs() - 0.20) / 0.08;
                let dist_y = ((fy - 0.54).abs() - 0.24) / 0.08;
                let mid_fade = if i % 3 == 0 {
                    1.0
                } else {
                    dist_x.max(dist_y).clamp(0.18, 1.0)
                };
                let pt = c.p(fx, fy);
                let ang = secs * (2.2 + rnd(i, 875) * 2.) + i as f32;
                if i % 6 == 0 {
                    // Biji dandelion mungil
                    dot(w, pt, 1.4, Hsla { a: dand.a * mid_fade, ..dand });
                    c.star_sparkle(w, point(pt.x - px(3.), pt.y - px(2.)), 3.2, Hsla { a: 0.44 * mid_fade * k, ..dand });
                } else {
                    let col = if i % 3 == 0 { leaf_y } else { leaf_g };
                    rot_ellipse(w, pt, 4.4, 2.0, ang, Hsla { a: col.a * mid_fade, ..col });
                }
            }
            c.ground(w, hsla(0.34, 0.44, if dark { 0.24 } else { 0.54 }, if dark { 0.16 } else { 0.12 }), 0.09);
        }
        Scene::Snowstorm => {
            // Langit badai salju abu-biru dingin
            c.sky(w, hsla(0.59, 0.36, if dark { 0.24 } else { 0.68 }, if dark { 0.26 } else { 0.19 }), 0.7);
            // 2 lapis pohon cemara bersalju berakar kokoh di tanah tepi kiri & kanan
            let pine_far = hsla(0.56, 0.24, if dark { 0.32 } else { 0.48 }, 0.26 * k);
            let pine_near = hsla(0.55, 0.28, if dark { 0.24 } else { 0.4 }, 0.4 * k);
            let snow_cap = Some(hsla(0.58, 0.2, if dark { 0.92 } else { 0.98 }, 0.55 * k));
            for (fx, h) in [(0.165f32, 0.16f32), (0.835, 0.17)] {
                c.pine_detailed(w, fx, h, pine_far, snow_cap);
            }
            for (fx, h) in [(0.04f32, 0.24f32), (0.105, 0.19), (0.895, 0.2), (0.96, 0.25)] {
                c.pine_detailed(w, fx, h, pine_near, snow_cap);
            }
            // Gundukan salju bergelombang di bawah + hembusan kabut salju miring
            c.mountain_ridge(
                w,
                &[(0., 0.89), (0.13, 0.85), (0.28, 0.93), (0.52, 0.95), (0.76, 0.92), (0.9, 0.86), (1., 0.9)],
                hsla(0.58, 0.22, if dark { 0.84 } else { 0.96 }, if dark { 0.24 } else { 0.2 }),
                hsla(0.58, 0.2, if dark { 0.7 } else { 0.92 }, 0.08 * k),
            );
            c.mist_band(w, 0.82, 0.012, 0.12, 0.55, hsla(0.58, 0.18, if dark { 0.88 } else { 0.98 }, if dark { 0.18 } else { 0.16 }), 0.6);
            c.mist_band(w, 0.12, 0.01, 0.08, 0.48, hsla(0.58, 0.18, if dark { 0.82 } else { 0.96 }, if dark { 0.14 } else { 0.12 }), 2.3);
            // Lampu lentera jalan kecil redup tersambung rantai/braket ke lengan tiang di sudut kiri bawah
            let post_x = 0.145;
            let post_col = hsla(0.6, 0.2, if dark { 0.24 } else { 0.34 }, 0.52 * k);
            let mut post = PathBuilder::stroke(px(2.4));
            post.move_to(c.p(post_x, 0.98));
            post.line_to(c.p(post_x, 0.82));
            post.line_to(c.p(post_x + 0.022, 0.82));
            if let Ok(path) = post.build() {
                w.paint_path(path, post_col);
            }
            let lantern_pt = c.p(post_x + 0.022, 0.836);
            let mut chain = PathBuilder::stroke(px(1.4));
            chain.move_to(c.p(post_x + 0.022, 0.82));
            chain.line_to(point(lantern_pt.x, lantern_pt.y - px(3.)));
            if let Ok(path) = chain.build() {
                w.paint_path(path, post_col);
            }
            let warm = hsla(0.1, 0.92, if dark { 0.72 } else { 0.6 }, 1.);
            let flick = 0.88 + 0.12 * (secs * 3.1).sin();
            c.glow(w, lantern_pt, m * 0.095, Hsla { a: 0.3 * flick * k, ..warm });
            poly(w, &[point(lantern_pt.x - px(4.5), lantern_pt.y - px(2.5)), point(lantern_pt.x, lantern_pt.y - px(5.5)), point(lantern_pt.x + px(4.5), lantern_pt.y - px(2.5))], post_col);
            dot(w, lantern_pt, 3.2, Hsla { a: 0.84 * flick * k, ..warm });
            // 2 lapis keping salju miring cepat (butiran halus jauh + serpihan kristal dekat)
            let flake_far = if dark { hsla(0.58, 0.18, 0.94, 0.38 * k) } else { hsla(0.58, 0.28, 0.54, 0.32 * k) };
            let flake_near = if dark { hsla(0.58, 0.2, 0.98, 0.64 * k) } else { hsla(0.58, 0.32, 0.46, 0.52 * k) };
            let n_far = ((bw * bh) / 9500.).clamp(40., 130.) as u32;
            for i in 0..n_far {
                let spd = 0.13 + rnd(i, 876) * 0.1;
                let fy = (rnd(i, 877) + secs * spd) % 1.08 - 0.04;
                let fx = (rnd(i, 878) + secs * spd * 0.95) % 1.08 - 0.04;
                dot(w, c.p(fx, fy), 0.8 + rnd(i, 879) * 0.9, flake_far);
            }
            let n_near = ((bw * bh) / 14000.).clamp(26., 85.) as u32;
            for i in 0..n_near {
                let spd = 0.21 + rnd(i, 880) * 0.14;
                let fy = (rnd(i, 881) + secs * spd) % 1.08 - 0.04;
                let fx = (rnd(i, 882) + secs * spd * 1.15) % 1.08 - 0.04;
                let pt = c.p(fx, fy);
                if i % 5 == 0 {
                    c.star_sparkle(w, pt, 3.0 + rnd(i, 883) * 1.4, Hsla { a: flake_near.a * 0.85, ..flake_near });
                } else {
                    dot(w, pt, 1.5 + rnd(i, 883) * 1.4, flake_near);
                }
            }
            c.ground(w, hsla(0.58, 0.2, if dark { 0.86 } else { 0.97 }, if dark { 0.24 } else { 0.18 }), 0.1);
        }
        Scene::SolarEclipse => {
            // Langit gerhana gelap dramatis + bintang muncul di siang hari + efek 360° sunset di horizon
            c.sky(w, hsla(0.66, 0.56, if dark { 0.11 } else { 0.42 }, if dark { 0.28 } else { 0.2 }), 0.78);
            c.ground(w, hsla(0.05, 0.82, if dark { 0.42 } else { 0.62 }, if dark { 0.22 } else { 0.16 }), 0.2);
            c.glow_ellipse(w, c.p(0.5, 0.98), bw * 0.52, bh * 0.08, hsla(0.07, 0.88, 0.58, if dark { 0.14 } else { 0.1 }));
            c.stars_rich(w, 72, 0.62, 0.52, 885);
            c.shooting_star(w, 12.5, hsla(0.12, 0.7, 0.92, 0.75 * k), 887);
            let ecl_cl = hsla(0.68, 0.34, if dark { 0.24 } else { 0.48 }, 0.16 * k);
            c.cloud_drift(w, 0.22, 0.24, 0.0035, bw * 0.11, bh * 0.026, ecl_cl);
            c.cloud_drift(w, 0.72, 0.26, 0.0028, bw * 0.095, bh * 0.022, ecl_cl);
            c.birds_flock(w, 4, 0.32, 0.018, -1.0, 4.8, hsla(0.68, 0.26, if dark { 0.12 } else { 0.28 }, 0.42 * k), 889);
            // Piringan Matahari tertutup Bulan di kanan atas: korona streamer horizontal + berkas korona + cincin berlian
            let ec = c.p(0.85, 0.17);
            let r = m * 0.052;
            let pulse = 0.92 + 0.08 * (secs * 0.75).sin();
            let corona = hsla(0.11, 0.9, if dark { 0.78 } else { 0.64 }, 0.6 * pulse * k);
            // Streamer korona memanjang horizontal khas gerhana total
            c.glow_ellipse(w, ec, r * 4.4, r * 1.35, hsla(0.1, 0.82, if dark { 0.74 } else { 0.62 }, 0.24 * pulse * k));
            c.glow(w, ec, r * 2.9, Hsla { a: 0.34 * pulse * k, ..corona });
            // 18 berkas korona tipis memancar ke segala arah (lebih panjang di ekuator matahari)
            let mut rays_pb = PathBuilder::stroke(px(1.3));
            for i in 0..18u32 {
                let ang = i as f32 / 18. * TAU + 0.04 * (secs * 0.35 + i as f32).sin();
                let eq = ang.cos().abs();
                let len = r * (1.55 + eq * 1.7 + rnd(i, 886) * 0.45);
                rays_pb.move_to(point(ec.x + px(ang.cos() * r * 1.02), ec.y + px(ang.sin() * r * 1.02)));
                rays_pb.line_to(point(ec.x + px(ang.cos() * len), ec.y + px(ang.sin() * len)));
            }
            if let Ok(path) = rays_pb.build() {
                w.paint_path(path, Hsla { a: 0.26 * pulse * k, ..corona });
            }
            // Cincin korona tipis tepat di tepi & bulatan Bulan gelap pekat
            dot(w, ec, r * 1.09, Hsla { a: 0.72 * pulse * k, ..corona });
            dot(w, ec, r, hsla(0.66, 0.3, if dark { 0.05 } else { 0.16 }, 0.95));
            // Cincin berlian (diamond ring!) berkilau di tepi kiri-atas piringan
            let dr_ang = -2.35f32;
            let dr_pt = point(ec.x + px(dr_ang.cos() * r * 1.01), ec.y + px(dr_ang.sin() * r * 1.01));
            let dr_tw = 0.82 + 0.18 * (secs * 1.4).sin();
            let dr_col = hsla(0.12, 0.45, 0.98, 0.9 * dr_tw * k);
            c.glow(w, dr_pt, r * 0.95, hsla(0.12, 0.88, 0.84, 0.48 * dr_tw * k));
            dot(w, dr_pt, 3.0, dr_col);
            c.star_sparkle(w, dr_pt, r * 0.48, Hsla { a: 0.88 * dr_tw * k, ..dr_col });
            // Siluet pegunungan gelap di bawah
            c.mountain_ridge(
                w,
                &[(0., 0.87), (0.1, 0.79), (0.21, 0.89), (0.42, 0.94), (0.68, 0.92), (0.84, 0.81), (0.94, 0.85), (1., 0.88)],
                hsla(0.68, 0.34, if dark { 0.11 } else { 0.32 }, if dark { 0.56 } else { 0.28 }),
                hsla(0.68, 0.3, if dark { 0.06 } else { 0.24 }, 0.2 * k),
            );
        }
        Scene::LunarEclipse => {
            // Langit malam gelap bertabur bintang sangat jelas
            c.sky(w, hsla(0.68, 0.48, if dark { 0.12 } else { 0.44 }, if dark { 0.26 } else { 0.19 }), 0.78);
            c.stars_rich(w, 90, 0.65, 0.62, 888);
            c.shooting_star(w, 11.5, hsla(0.08, 0.65, 0.9, 0.74 * k), 891);
            // Bulan Darah (Blood Moon) rinci di kanan atas
            let mc = c.p(0.85, 0.17);
            let r = m * 0.056;
            c.glow(w, mc, r * 3.1, hsla(0.01, 0.82, 0.46, 0.28 * k));
            c.glow(w, mc, r * 1.8, hsla(0.04, 0.88, 0.52, 0.24 * k));
            let blood_top = hsla(0.04, 0.82, if dark { 0.5 } else { 0.48 }, 0.84 * k);
            let blood_bot = hsla(0.0, 0.76, if dark { 0.3 } else { 0.34 }, 0.88 * k);
            dot(w, mc, r, vgrad(blood_top, blood_bot));
            // Kawah & maria gelap terlihat di permukaan Bulan Darah
            let crater = hsla(0.0, 0.58, if dark { 0.22 } else { 0.26 }, 0.44 * k);
            for (ox, oy, cr) in [(-0.26f32, -0.14f32, 0.22f32), (0.24, 0.18, 0.19), (-0.06, 0.3, 0.15), (0.28, -0.22, 0.12), (-0.32, 0.22, 0.11)] {
                dot(w, point(mc.x + px(r * ox), mc.y + px(r * oy)), r * cr, crater);
            }
            // Tepi sabit tipis oranye-emas (penumbra) di sisi kiri-atas piringan
            arc_stroke(w, mc, r * 0.98, r * 0.98, PI * 0.88, PI * 1.62, 0., 2.2, hsla(0.09, 0.94, 0.72, 0.62 * k));
            // Awan tipis kelabu-merah melintas mulus di langit gerhana bulan
            c.cloud_drift(
                w,
                0.81,
                0.215,
                0.004,
                bw * 0.095,
                bh * 0.024,
                hsla(0.02, 0.28, if dark { 0.32 } else { 0.54 }, if dark { 0.28 } else { 0.18 }),
            );
            // Siluet bukit & cemara tenang di tepi bawah + kawanan burung/kelelawar malam melintas mulus
            c.mountain_ridge(
                w,
                &[(0., 0.88), (0.12, 0.83), (0.25, 0.92), (0.55, 0.95), (0.8, 0.91), (0.93, 0.84), (1., 0.88)],
                hsla(0.02, 0.28, if dark { 0.14 } else { 0.34 }, if dark { 0.44 } else { 0.22 }),
                hsla(0.02, 0.24, if dark { 0.08 } else { 0.26 }, 0.14 * k),
            );
            let pine_c = hsla(0.02, 0.24, if dark { 0.12 } else { 0.3 }, 0.48 * k);
            for (fx, h) in [(0.05f32, 0.2f32), (0.115, 0.15), (0.885, 0.15), (0.95, 0.21)] {
                c.pine(w, fx, h, pine_c);
            }
            let bat_c = hsla(0.7, 0.22, if dark { 0.1 } else { 0.26 }, 0.52 * k);
            c.birds_flock(w, 3, 0.20, 0.017, 1.0, 5.5, bat_c, 890);
            c.ground(w, hsla(0.02, 0.4, if dark { 0.16 } else { 0.44 }, if dark { 0.18 } else { 0.13 }), 0.09);
        }
        Scene::Heatwave => {
            // Langit terik kuning-oranye menyengat dengan gradien panas membara
            c.sky(w, hsla(0.1, 0.86, if dark { 0.28 } else { 0.72 }, if dark { 0.24 } else { 0.19 }), 0.64);
            c.ground(w, hsla(0.08, 0.76, if dark { 0.34 } else { 0.68 }, if dark { 0.24 } else { 0.18 }), 0.18);
            // Matahari raksasa menyilaukan di kanan atas + halo luas + cincin panas berdenyut lambat + sinar terik
            let sun_pt = c.p(0.86, 0.15);
            let r = m * 0.064;
            let sun_col = hsla(0.12, 0.96, 0.62, 0.6 * k);
            c.glow(w, sun_pt, r * 3.8, hsla(0.08, 0.94, 0.6, 0.24 * k));
            c.rays_from(w, 0.86, 0.15, -0.45, 0.48, 4, 0.48, hsla(0.11, 0.92, 0.76, if dark { 0.07 } else { 0.05 }));
            c.sun_orb(w, 0.86, 0.15, r, sun_col);
            // Elang/burung gurun melayang tenang di langit terik
            c.birds_flock(w, 2, 0.24, 0.011, -1.0, 6.8, hsla(0.07, 0.38, if dark { 0.24 } else { 0.3 }, 0.48 * k), 894);
            for ring in 0..2 {
                let ph = (secs * 0.24 + ring as f32 * 0.5) % 1.0;
                let rr = r * (1.15 + ph * 1.65);
                arc_stroke(w, sun_pt, rr, rr, 0., TAU, 0., 1.4, hsla(0.11, 0.92, 0.74, 0.28 * (1. - ph) * k));
            }
            // Siluet bukit tandus & kaktus/batu gurun di tepi kiri & kanan bawah
            c.mountain_ridge(
                w,
                &[(0., 0.86), (0.12, 0.8), (0.26, 0.9), (0.52, 0.93), (0.76, 0.89), (0.9, 0.82), (1., 0.87)],
                hsla(0.08, 0.56, if dark { 0.28 } else { 0.52 }, if dark { 0.32 } else { 0.18 }),
                hsla(0.07, 0.48, if dark { 0.2 } else { 0.44 }, 0.08 * k),
            );
            let desert_sil = hsla(0.07, 0.46, if dark { 0.22 } else { 0.36 }, 0.48 * k);
            // Kaktus saguaro kiri (0.07) & kanan (0.92) + batu gurun berfaset
            for (cx, h, s_dir) in [(0.065f32, 0.16f32, 1.0f32), (0.925, 0.145, -1.0)] {
                let mut cac = PathBuilder::stroke(px(5.2));
                cac.move_to(c.p(cx, 0.96));
                cac.line_to(c.p(cx, 0.96 - h));
                if let Ok(path) = cac.build() {
                    w.paint_path(path, desert_sil);
                }
                let mut arms = PathBuilder::stroke(px(3.6));
                arms.move_to(c.p(cx, 0.96 - h * 0.45));
                arms.curve_to(c.p(cx + s_dir * 0.018, 0.96 - h * 0.72), c.p(cx + s_dir * 0.018, 0.96 - h * 0.45));
                arms.move_to(c.p(cx, 0.96 - h * 0.32));
                arms.curve_to(c.p(cx - s_dir * 0.015, 0.96 - h * 0.56), c.p(cx - s_dir * 0.015, 0.96 - h * 0.32));
                if let Ok(path) = arms.build() {
                    w.paint_path(path, desert_sil);
                }
            }
            poly(w, &[c.p(0.11, 0.97), c.p(0.125, 0.92), c.p(0.155, 0.93), c.p(0.17, 0.97)], desert_sil);
            poly(w, &[c.p(0.84, 0.97), c.p(0.855, 0.925), c.p(0.88, 0.94), c.p(0.895, 0.97)], desert_sil);
            // Pantulan genangan semu (mirage) biru pucat samar
            let mirage = hsla(0.55, 0.55, if dark { 0.72 } else { 0.68 }, if dark { 0.14 } else { 0.12 });
            c.glow_ellipse(w, c.p(0.15, 0.94), bw * 0.08, bh * 0.016, mirage);
            c.glow_ellipse(w, c.p(0.84, 0.94), bw * 0.08, bh * 0.016, mirage);
            c.water_shimmer(w, 0.15, 0.93, 0.96, 0.06, 4, Hsla { a: 0.22 * k, ..mirage }, 891);
            c.water_shimmer(w, 0.84, 0.93, 0.96, 0.06, 4, Hsla { a: 0.22 * k, ..mirage }, 892);
            // 5 garis fatamorgana (heat haze shimmer) bergelombang naik-turun lembut (1 stroke)
            let mut haze = PathBuilder::stroke(px(1.3));
            for l in 0..5 {
                let by = 0.81 + l as f32 * 0.032;
                for s in 0..=36 {
                    let fx = s as f32 / 36.;
                    let pt = c.p(fx, by + 0.005 * (fx * 18. + secs * 1.5 + l as f32 * 1.8).sin());
                    if s == 0 {
                        haze.move_to(pt);
                    } else {
                        haze.line_to(pt);
                    }
                }
            }
            if let Ok(path) = haze.build() {
                w.paint_path(path, hsla(0.11, 0.78, if dark { 0.74 } else { 0.56 }, 0.22 * k));
            }
            // Debu panas naik perlahan di tepi
            c.rising(w, 22, 0.016, 0.024, 0.8, 1.3, hsla(0.1, 0.84, 0.74, 0.4 * k), 893);
        }
        Scene::SpringDew => {
            // Langit fajar musim semi hijau-biru segar dengan sinar pagi lembut
            c.sky(w, hsla(0.43, 0.56, if dark { 0.24 } else { 0.74 }, if dark { 0.22 } else { 0.17 }), 0.6);
            c.rays(w, 0.06, 3, 0.12, hsla(0.22, 0.78, 0.84, if dark { 0.065 } else { 0.048 }));
            // Jaring laba-laba mungil berembun berkilau di sudut kiri atas (1 stroke)
            let web_o = c.p(0.0, 0.0);
            let web_r = m * 0.17;
            let mut web = PathBuilder::stroke(px(0.9));
            for s in 0..6 {
                let a = 0.12 + s as f32 * 0.27;
                web.move_to(web_o);
                web.line_to(point(web_o.x + px(a.cos() * web_r), web_o.y + px(a.sin() * web_r)));
            }
            for ring in 1..=4 {
                let rr = web_r * ring as f32 * 0.23;
                for s in 0..5 {
                    let a0 = 0.12 + s as f32 * 0.27;
                    let a1 = 0.12 + (s + 1) as f32 * 0.27;
                    let am = (a0 + a1) * 0.5;
                    web.move_to(point(web_o.x + px(a0.cos() * rr), web_o.y + px(a0.sin() * rr)));
                    web.curve_to(
                        point(web_o.x + px(a1.cos() * rr), web_o.y + px(a1.sin() * rr)),
                        point(web_o.x + px(am.cos() * rr * 0.9), web_o.y + px(am.sin() * rr * 0.9)),
                    );
                }
            }
            let dew_c = hsla(0.51, 0.72, 0.92, 1.);
            if let Ok(path) = web.build() {
                w.paint_path(path, Hsla { a: 0.26 * k, ..dew_c });
            }
            // Butir embun mungil berkilau di simpul jaring
            for (ring, spoke) in [(2, 1), (3, 3), (4, 2), (3, 0), (4, 4)] {
                let rr = web_r * ring as f32 * 0.23;
                let a = 0.12 + spoke as f32 * 0.27;
                let pt = point(web_o.x + px(a.cos() * rr), web_o.y + px(a.sin() * rr));
                let tw = 0.55 + 0.45 * (secs * 1.4 + (ring + spoke) as f32).sin();
                dot(w, pt, 1.7, Hsla { a: 0.72 * tw * k, ..dew_c });
            }
            // Pakis kecil di pangkal sudut kiri & kanan bawah
            let fern_c = hsla(0.36, 0.52, if dark { 0.34 } else { 0.38 }, 0.38 * k);
            c.fern(w, 0.01, 0.98, 1.0, 0.11, fern_c, 0.3);
            c.fern(w, 0.99, 0.98, -1.0, 0.11, fern_c, 1.9);
            // Ranting & 6 daun melengkung rinci (poligon daun + tulang tengah + highlight tepi) + tetes embun kristal
            let leaf_base = hsla(0.34, 0.56, if dark { 0.36 } else { 0.4 }, 0.46 * k);
            let leaf_hi = hsla(0.3, 0.62, if dark { 0.58 } else { 0.56 }, 0.36 * k);
            let mut veins = PathBuilder::stroke(px(1.2));
            for (fx, dir) in [(0.01f32, 1.0f32), (0.99, -1.0)] {
                for j in 0..3 {
                    let jf = j as f32;
                    let sw = 0.005 * (secs * 0.9 + jf + dir).sin();
                    let root = c.p(fx, 0.95 - jf * 0.02);
                    let tip = c.p(fx + dir * (0.13 + jf * 0.022) + sw, 0.76 + jf * 0.065);
                    let mid_top = c.p(fx + dir * (0.065 + jf * 0.01), 0.78 + jf * 0.055);
                    let mid_bot = c.p(fx + dir * (0.075 + jf * 0.01), 0.855 + jf * 0.05);
                    poly(w, &[root, mid_top, tip, mid_bot], vgrad(leaf_hi, leaf_base));
                    veins.move_to(root);
                    veins.curve_to(tip, c.p(fx + dir * 0.068, 0.82 + jf * 0.052));
                    // Tetes embun kristal berkilau di ujung daun
                    let tw = 0.65 + 0.35 * (secs * 1.4 + jf + dir).sin();
                    c.glow(w, tip, 11., Hsla { a: 0.26 * tw * k, ..dew_c });
                    dot(w, tip, 3.6, Hsla { a: 0.72 * tw * k, ..dew_c });
                    dot(w, point(tip.x - px(1.1), tip.y - px(1.1)), 1.2, hsla(0., 0., 1., 0.85 * tw * k));
                    c.star_sparkle(w, point(tip.x - px(1.), tip.y - px(1.)), 4.6, Hsla { a: 0.58 * tw * k, ..dew_c });
                    // Sebagian tetes embun di daun terendah jatuh pelan
                    if j == 2 {
                        let fph = (secs * 0.32 + if dir > 0. { 0. } else { 0.5 }) % 1.0;
                        if fph > 0.3 {
                            let u = (fph - 0.3) / 0.7;
                            let dpt = point(tip.x, tip.y + px(u * u * bh * 0.14));
                            ellipse(w, dpt, 1.9, 3.1, Hsla { a: 0.68 * (1. - u) * k, ..dew_c });
                        }
                    }
                }
            }
            if let Ok(path) = veins.build() {
                w.paint_path(path, Hsla { a: 0.52 * k, ..leaf_hi });
            }
            // 2 kupu-kupu musim semi melintas mulus & kawanan burung kecil lembut
            let bf1_x = c.wrap_x(0.18, 0.014, 0.06);
            let bf2_x = c.wrap_x(0.72, -0.012, 0.06);
            c.butterfly_small(w, bf1_x, 0.28 + 0.024 * (secs * 1.1).sin(), 4.6, 0.4, hsla(0.14, 0.88, if dark { 0.74 } else { 0.56 }, 0.58 * k));
            c.butterfly_small(w, bf2_x, 0.22 + 0.02 * (secs * 0.95 + 1.4).cos(), 4.2, 2.2, hsla(0.52, 0.82, if dark { 0.76 } else { 0.54 }, 0.54 * k));
            c.birds_flock(w, 3, 0.15, 0.013, 1.0, 4.8, hsla(0.45, 0.26, if dark { 0.82 } else { 0.34 }, 0.38 * k), 895);
            // Serbuk embun pagi naik
            c.rising(w, 24, 0.015, 0.024, 0.9, 1.4, Hsla { a: 0.46 * k, ..dew_c }, 895);
            c.ground(w, hsla(0.36, 0.48, if dark { 0.24 } else { 0.58 }, if dark { 0.18 } else { 0.13 }), 0.09);
        }
        Scene::FullMoon => {
            // Langit malam biru-perak jernih bertabur bintang
            c.sky(w, hsla(0.64, 0.54, if dark { 0.14 } else { 0.48 }, if dark { 0.26 } else { 0.19 }), 0.78);
            c.stars_rich(w, 78, 0.58, 0.52, 896);
            c.shooting_star(w, 12.0, c.star_col, 899);
            // Bulan Purnama super rinci di kiri atas (halo perak luas + moon_detailed + maria & rim kawah)
            let mc = c.p(0.15, 0.17);
            let mr = m * 0.064;
            let moon_c = hsla(0.13, 0.3, if dark { 0.93 } else { 0.78 }, 0.82 * k);
            let crater_c = hsla(0.14, 0.2, if dark { 0.74 } else { 0.6 }, 0.34 * k);
            c.glow(w, mc, mr * 3.8, hsla(0.6, 0.38, if dark { 0.78 } else { 0.68 }, 0.22 * k));
            c.moon_detailed(w, 0.15, 0.17, mr, moon_c, crater_c);
            // Laut bulan (maria) samar tambahan
            let maria = hsla(0.62, 0.18, if dark { 0.68 } else { 0.56 }, 0.24 * k);
            rot_ellipse(w, point(mc.x - px(mr * 0.22), mc.y - px(mr * 0.06)), mr * 0.26, mr * 0.16, -0.35, maria);
            rot_ellipse(w, point(mc.x + px(mr * 0.18), mc.y - px(mr * 0.14)), mr * 0.2, mr * 0.13, 0.4, maria);
            arc_stroke(w, point(mc.x - px(mr * 0.28), mc.y - px(mr * 0.18)), mr * 0.22, mr * 0.22, 0.5, 2.5, 0., 1., hsla(0.13, 0.25, 0.98, 0.22 * k));
            // 2 gugus awan malam perak tipis melintas anggun dekat bulan
            let cl_m = hsla(0.62, 0.24, if dark { 0.68 } else { 0.84 }, if dark { 0.22 } else { 0.16 });
            c.fluffy_cloud(w, (0.06 + secs * 0.006) % 1.24 - 0.12, 0.22, bw * 0.11, bh * 0.03, cl_m);
            c.fluffy_cloud(w, (0.28 + secs * 0.0045) % 1.24 - 0.12, 0.12, bw * 0.09, bh * 0.024, Hsla { a: cl_m.a * 0.75, ..cl_m });
            // Siluet pegunungan & pohon pinus di tepi kiri/kanan bawah
            c.mountain_ridge(
                w,
                &[(0., 0.86), (0.11, 0.8), (0.24, 0.9), (0.5, 0.93), (0.76, 0.9), (0.89, 0.81), (1., 0.86)],
                hsla(0.64, 0.34, if dark { 0.15 } else { 0.36 }, if dark { 0.44 } else { 0.22 }),
                hsla(0.64, 0.3, if dark { 0.1 } else { 0.28 }, 0.12 * k),
            );
            let pine_c = hsla(0.62, 0.32, if dark { 0.13 } else { 0.32 }, 0.48 * k);
            for (fx, h) in [(0.035f32, 0.22f32), (0.09, 0.16), (0.87, 0.15), (0.925, 0.2), (0.97, 0.24)] {
                c.pine_detailed(w, fx, h, pine_c, None);
            }
            // Danau tenang di bawah + jalur refleksi cahaya bulan memanjang berkilau
            c.ground(w, hsla(0.64, 0.42, if dark { 0.15 } else { 0.44 }, if dark { 0.24 } else { 0.16 }), 0.12);
            c.glow_ellipse(w, c.p(0.15, 0.94), bw * 0.085, bh * 0.032, hsla(0.13, 0.35, 0.88, 0.2 * k));
            c.water_shimmer(w, 0.15, 0.89, 0.985, 0.055, 11, hsla(0.13, 0.35, if dark { 0.92 } else { 0.76 }, 0.46 * k), 897);
            // Burung malam/hantu melintas tenang di langit purnama
            c.birds_flock(w, 2, 0.18, 0.015, -1.0, 6.5, hsla(0.65, 0.25, if dark { 0.12 } else { 0.28 }, 0.54 * k), 898);
        }
        Scene::StarryRain => {
            // Langit malam dongeng ungu-biru tua bertabur bintang + bintang jatuh
            c.sky(w, hsla(0.7, 0.58, if dark { 0.14 } else { 0.46 }, if dark { 0.26 } else { 0.19 }), 0.78);
            c.stars_rich(w, 68, 0.62, 0.5, 900);
            c.shooting_star(w, 10.5, hsla(0.13, 0.85, 0.86, 0.78 * k), 909);
            // 2 gugus awan malam lembut melintas mulus di langit atas
            let cl_night = hsla(0.72, 0.38, if dark { 0.26 } else { 0.52 }, if dark { 0.3 } else { 0.19 });
            let cl_edge = hsla(0.13, 0.85, 0.74, if dark { 0.2 } else { 0.14 });
            c.cloud_drift(w, 0.13, 0.12, 0.0036, bw * 0.12, bh * 0.04, cl_night);
            c.cloud_drift(w, 0.87, 0.13, 0.003, bw * 0.12, bh * 0.04, cl_night);
            c.cloud_drift(w, 0.13, 0.135, 0.0036, bw * 0.12, bh * 0.02, cl_edge);
            c.cloud_drift(w, 0.87, 0.145, 0.003, bw * 0.12, bh * 0.02, cl_edge);
            // Puluhan tetes cahaya bintang emas & perak-biru jatuh perlahan dengan ekor berkilau
            let gold = hsla(0.13, 0.9, if dark { 0.78 } else { 0.54 }, 1.);
            let silver = hsla(0.58, 0.65, if dark { 0.86 } else { 0.56 }, 1.);
            let mut tails_g = PathBuilder::stroke(px(1.2));
            let mut tails_s = PathBuilder::stroke(px(1.1));
            let n = ((bw * bh) / 11000.).clamp(32., 96.) as u32;
            for i in 0..n {
                let raw = rnd(i, 901);
                // Lebih padat di bawah awan tepi kiri & kanan, jarang di tengah
                let fx_base = if raw < 0.42 {
                    0.02 + (raw / 0.42) * 0.22
                } else if raw > 0.58 {
                    0.76 + ((raw - 0.58) / 0.42) * 0.22
                } else {
                    raw
                };
                let spd = 0.055 + rnd(i, 902) * 0.055;
                let fy = 0.11 + (rnd(i, 903) + secs * spd) % 0.86;
                let fx = fx_base + 0.008 * (secs * 0.65 + i as f32).sin();
                let in_mid = fx > 0.24 && fx < 0.76 && fy > 0.25;
                let mid_k = if in_mid { 0.36 } else { 1.0 };
                let pt = c.p(fx, fy);
                let tail_len = 12. + rnd(i, 904) * 14.;
                let tw = 0.58 + 0.42 * (secs * 1.9 + i as f32).sin();
                let is_gold = i % 3 != 0;
                let col = if is_gold { gold } else { silver };
                if !in_mid {
                    if is_gold {
                        tails_g.move_to(point(pt.x, pt.y - px(tail_len)));
                        tails_g.line_to(pt);
                    } else {
                        tails_s.move_to(point(pt.x, pt.y - px(tail_len)));
                        tails_s.line_to(pt);
                    }
                }
                dot(w, pt, 1.2 + rnd(i, 905) * 1.1, Hsla { a: 0.68 * tw * mid_k * k, ..col });
                if i % 7 == 0 && !in_mid {
                    c.star_sparkle(w, pt, 4.0, Hsla { a: 0.62 * tw * k, ..col });
                }
            }
            if let Ok(path) = tails_g.build() {
                w.paint_path(path, Hsla { a: 0.28 * k, ..gold });
            }
            if let Ok(path) = tails_s.build() {
                w.paint_path(path, Hsla { a: 0.26 * k, ..silver });
            }
            // Siluet bukit gelap di kiri & kanan bawah + pantulan percik emas saat tetes menyentuh tanah
            c.mountain_ridge(
                w,
                &[(0., 0.88), (0.12, 0.82), (0.24, 0.93), (0.5, 0.96), (0.76, 0.93), (0.89, 0.83), (1., 0.89)],
                hsla(0.7, 0.36, if dark { 0.14 } else { 0.34 }, if dark { 0.46 } else { 0.22 }),
                hsla(0.7, 0.32, if dark { 0.08 } else { 0.26 }, 0.14 * k),
            );
            for i in 0..8u32 {
                let fx = if i < 4 { 0.04 + rnd(i, 906) * 0.17 } else { 0.79 + rnd(i, 906) * 0.17 };
                let fy = 0.88 + rnd(i, 907) * 0.08;
                let ph = (secs * 0.85 + rnd(i, 908) * 3.) % 1.0;
                let fade = (1. - ph).powf(1.4);
                let pt = c.p(fx, fy);
                c.glow(w, pt, 5. + ph * 9., Hsla { a: 0.24 * fade * k, ..gold });
                dot(w, point(pt.x - px(ph * 7.), pt.y - px(ph * 5.)), 1.2, Hsla { a: 0.58 * fade * k, ..gold });
                dot(w, point(pt.x + px(ph * 7.), pt.y - px(ph * 4.)), 1.1, Hsla { a: 0.54 * fade * k, ..gold });
            }
            c.ground(w, hsla(0.7, 0.42, if dark { 0.16 } else { 0.46 }, if dark { 0.18 } else { 0.13 }), 0.09);
        }
        Scene::ZenGarden => {
            // Taman Zen tenang nan hidup: langit krem-batu pagi Jepang + awan lembut berarak
            c.sky(w, hsla(0.11, 0.24, if dark { 0.22 } else { 0.78 }, if dark { 0.2 } else { 0.16 }), 0.56);
            c.ground(w, hsla(0.1, 0.24, if dark { 0.3 } else { 0.74 }, if dark { 0.2 } else { 0.16 }), 0.24);
            let zcld = hsla(0.11, 0.2, if dark { 0.78 } else { 0.96 }, if dark { 0.14 } else { 0.2 });
            c.cloud_drift(w, 0.22, 0.12, 0.0028, bw * 0.1, bh * 0.024, zcld);
            c.cloud_drift(w, 0.7, 0.17, 0.0022, bw * 0.085, bh * 0.02, Hsla { a: zcld.a * 0.8, ..zcld });
            // Taman pasir Zen (Karesansui): 7 garis sisir pasir melengkung sejajar + bayangan alur halus
            let rake_main = hsla(0.1, 0.22, if dark { 0.54 } else { 0.52 }, 0.24 * k);
            let rake_hi = hsla(0.11, 0.26, if dark { 0.72 } else { 0.92 }, 0.16 * k);
            let mut pb = PathBuilder::stroke(px(1.4));
            let mut pb_hi = PathBuilder::stroke(px(0.9));
            for l in 0..7 {
                let by = 0.78 + l as f32 * 0.03;
                pb.move_to(c.p(0., by));
                pb.curve_to(c.p(0.5, by), c.p(0.25, by - 0.016));
                pb.curve_to(c.p(1., by), c.p(0.75, by + 0.016));
                pb_hi.move_to(c.p(0., by + 0.003));
                pb_hi.curve_to(c.p(0.5, by + 0.003), c.p(0.25, by - 0.013));
                pb_hi.curve_to(c.p(1., by + 0.003), c.p(0.75, by + 0.019));
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, rake_main);
            }
            if let Ok(path) = pb_hi.build() {
                w.paint_path(path, rake_hi);
            }
            // Cincin riak pasir konsentris melingkari setiap tumpukan batu
            let left_rock = c.p(0.115, 0.905);
            let right_rock = c.p(0.875, 0.9);
            for ring in 1..=3 {
                let rf = ring as f32;
                let a = (0.28 - rf * 0.05) * k;
                arc_stroke(w, left_rock, 24. + rf * 12., 12. + rf * 5.2, 0., TAU, 0., 1.2, Hsla { a, ..rake_main });
                arc_stroke(w, right_rock, 30. + rf * 13., 14. + rf * 5.6, 0., TAU, 0., 1.2, Hsla { a, ..rake_main });
            }
            // Pagar bambu rendah (takegaki berbilah) di sudut kiri bawah
            let bam_c = hsla(0.12, 0.3, if dark { 0.38 } else { 0.44 }, 0.42 * k);
            let tie_c = hsla(0.08, 0.2, if dark { 0.18 } else { 0.24 }, 0.5 * k);
            let mut fence = PathBuilder::stroke(px(2.4));
            for i in 0..6 {
                let fx = 0.008 + i as f32 * 0.013;
                fence.move_to(c.p(fx, 0.74));
                fence.line_to(c.p(fx, 0.93));
            }
            fence.move_to(c.p(0.004, 0.775));
            fence.line_to(c.p(0.078, 0.775));
            fence.move_to(c.p(0.004, 0.87));
            fence.line_to(c.p(0.078, 0.87));
            if let Ok(path) = fence.build() {
                w.paint_path(path, bam_c);
            }
            // Ikatan tali silang pada pagar bambu
            for fx in [0.021f32, 0.06] {
                dot(w, c.p(fx, 0.775), 2.1, tie_c);
                dot(w, c.p(fx, 0.87), 2.1, tie_c);
            }
            // Komposisi batu Zen kiri: bayangan bawah + tumpukan 3 batu seimbang + lumut hijau halus
            let rock_hi = hsla(0.6, 0.06, if dark { 0.52 } else { 0.54 }, 0.52 * k);
            let rock_lo = hsla(0.6, 0.08, if dark { 0.3 } else { 0.34 }, 0.56 * k);
            let shadow = hsla(0.6, 0.1, if dark { 0.1 } else { 0.26 }, 0.24 * k);
            let moss = hsla(0.31, 0.42, if dark { 0.38 } else { 0.42 }, 0.46 * k);
            ellipse(w, point(left_rock.x + px(3.), left_rock.y + px(8.)), 25., 7., shadow);
            ellipse(w, left_rock, 23., 12.5, vgrad(rock_hi, rock_lo));
            ellipse(w, point(left_rock.x - px(1.), left_rock.y - px(13.)), 14.5, 8.5, vgrad(rock_hi, rock_lo));
            ellipse(w, point(left_rock.x + px(0.5), left_rock.y - px(22.)), 8.2, 5.0, vgrad(rock_hi, rock_lo));
            ellipse(w, point(left_rock.x - px(12.), left_rock.y + px(4.)), 7.5, 3.8, moss);
            ellipse(w, point(left_rock.x + px(11.), left_rock.y + px(5.)), 5.5, 2.8, moss);
            // Komposisi batu Zen kanan: batu besar berfaset + batu pendamping + lentera batu kecil (toro)
            ellipse(w, point(right_rock.x + px(4.), right_rock.y + px(9.)), 32., 8., shadow);
            poly(
                w,
                &[
                    point(right_rock.x - px(26.), right_rock.y + px(7.)),
                    point(right_rock.x - px(18.), right_rock.y - px(16.)),
                    point(right_rock.x + px(2.), right_rock.y - px(21.)),
                    point(right_rock.x + px(22.), right_rock.y - px(10.)),
                    point(right_rock.x + px(27.), right_rock.y + px(7.)),
                ],
                vgrad(rock_hi, rock_lo),
            );
            // Faset sisi bayangan batu besar kanan
            poly(
                w,
                &[
                    point(right_rock.x + px(2.), right_rock.y - px(21.)),
                    point(right_rock.x + px(7.), right_rock.y + px(7.)),
                    point(right_rock.x + px(27.), right_rock.y + px(7.)),
                    point(right_rock.x + px(22.), right_rock.y - px(10.)),
                ],
                Hsla { a: 0.22 * k, ..rock_lo },
            );
            ellipse(w, c.p(0.812, 0.92), 13., 7.5, vgrad(rock_hi, rock_lo));
            ellipse(w, point(right_rock.x - px(16.), right_rock.y + px(6.)), 8., 3.6, moss);
            // Lentera batu kecil (tōrō) di kanan (0.948)
            let tx = 0.948;
            let stone = hsla(0.1, 0.1, if dark { 0.46 } else { 0.48 }, 0.56 * k);
            w.paint_quad(fill(Bounds::new(c.p(tx - 0.014, 0.905), size(px(bw * 0.028), px(6.))), stone).corner_radii(px(1.5)));
            w.paint_quad(fill(Bounds::new(c.p(tx - 0.005, 0.855), size(px(bw * 0.01), px(bh * 0.052))), stone));
            w.paint_quad(fill(Bounds::new(c.p(tx - 0.011, 0.835), size(px(bw * 0.022), px(bh * 0.024))), stone).corner_radii(px(1.)));
            let fire_pt = c.p(tx, 0.846);
            c.glow(w, fire_pt, 14., hsla(0.1, 0.9, 0.68, 0.32 * k));
            dot(w, fire_pt, 2.4, hsla(0.11, 0.92, 0.78, 0.84 * k));
            poly(
                w,
                &[c.p(tx - 0.022, 0.835), c.p(tx - 0.012, 0.822), c.p(tx, 0.812), c.p(tx + 0.012, 0.822), c.p(tx + 0.022, 0.835)],
                vgrad(rock_hi, stone),
            );
            // Ranting maple merah Jepang & bambu menjulur anggun dari sudut kanan atas
            let mut b_stem = PathBuilder::stroke(px(2.4));
            b_stem.move_to(c.p(0.97, 0.0));
            b_stem.line_to(c.p(0.955, 0.21));
            b_stem.move_to(c.p(0.99, 0.0));
            b_stem.line_to(c.p(0.98, 0.16));
            if let Ok(path) = b_stem.build() {
                w.paint_path(path, hsla(0.32, 0.34, if dark { 0.38 } else { 0.42 }, 0.42 * k));
            }
            let b_leaf = hsla(0.32, 0.38, if dark { 0.42 } else { 0.44 }, 0.42 * k);
            for (lx, ly, rot) in [(0.942f32, 0.14f32, -0.5f32), (0.946, 0.17, -0.8), (0.968, 0.11, -0.35), (0.972, 0.18, -0.6)] {
                rot_ellipse(w, c.p(lx, ly), 11., 2.6, rot, b_leaf);
            }
            let mut m_twig = PathBuilder::stroke(px(2.0));
            m_twig.move_to(c.p(1.0, 0.03));
            m_twig.curve_to(c.p(0.83, 0.115), c.p(0.91, 0.055));
            m_twig.move_to(c.p(0.91, 0.068));
            m_twig.curve_to(c.p(0.86, 0.165), c.p(0.89, 0.12));
            if let Ok(path) = m_twig.build() {
                w.paint_path(path, hsla(0.06, 0.32, if dark { 0.26 } else { 0.3 }, 0.5 * k));
            }
            // Helai daun maple lancip (bintang 5-cuping warna merah kirmizi & autumn)
            for (i, (lx, ly, sz, rot)) in [
                (0.832f32, 0.115f32, 8.2f32, 0.3f32),
                (0.868, 0.088, 9.0, -0.2),
                (0.902, 0.065, 8.5, 0.5),
                (0.935, 0.048, 7.6, -0.4),
                (0.862, 0.162, 8.0, 0.6),
                (0.892, 0.128, 7.4, -0.1),
                (0.922, 0.105, 6.8, 0.2),
            ]
            .into_iter()
            .enumerate()
            {
                let col = if i % 3 == 0 {
                    hsla(0.05, 0.8, if dark { 0.58 } else { 0.52 }, 0.56 * k)
                } else {
                    hsla(0.01, 0.76, if dark { 0.54 } else { 0.48 }, 0.58 * k)
                };
                star_poly(w, c.p(lx, ly), sz, sz * 0.34, 5, rot, col);
            }
            // Daun maple gugur sesekali & debu cahaya hangat melayang pelan di taman Zen
            c.petals(w, 10, hsla(0.02, 0.78, if dark { 0.58 } else { 0.5 }, 0.44 * k), 915);
            c.rising(w, 12, 0.008, 0.014, 0.8, 1.2, hsla(0.12, 0.65, 0.84, 0.34 * k), 916);
        }
        _ => return false,
    }
    true
}
