//! Adegan latar kategori Pemandangan Relaksasi: Swiss, Gunung, Lautan & Pantai Tenang (20 adegan baru).
use super::{agrad, arc_stroke, clear, dot, ellipse, hgrad, poly, rnd, rot_ellipse, star_poly, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};
use std::f32::consts::{PI, TAU};

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::SwissAlps => {
            // 1. Tanah Hijau Swiss (SHOWPIECE): langit Alpen sejernih kristal, Matterhorn bersalju, padang bunga, chalet & kereta merah mini
            c.sky(w, hsla(0.57, 0.72, if dark { 0.24 } else { 0.64 }, if dark { 0.26 * k } else { 0.18 }), 0.66);
            c.sun_orb(w, 0.14, 0.14, m * 0.032, hsla(0.13, 0.92, if dark { 0.86 } else { 0.74 }, 0.42 * k));
            c.rays(w, 0.06, 2, 0.09, hsla(0.14, 0.78, if dark { 0.88 } else { 0.94 }, 0.045 * k));
            let cl = hsla(0.56, 0.25, if dark { 0.9 } else { 0.98 }, if dark { 0.22 * k } else { 0.2 });
            c.cloud_drift(w, 0.22, 0.12, 0.0040, bw * 0.085, bh * 0.034, cl);
            c.cloud_drift(w, 0.62, 0.09, 0.0030, bw * 0.100, bh * 0.038, cl);
            c.cloud_drift(w, 0.86, 0.17, 0.0035, bw * 0.072, bh * 0.028, cl);
            // Lapis 1: pegunungan Alpen jauh kebiruan pudar (tengah rendah tenang)
            let far_m = hsla(0.58, 0.34, if dark { 0.34 } else { 0.64 }, if dark { 0.24 * k } else { 0.16 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.64), (0.09, 0.48), (0.19, 0.58), (0.28, 0.72), (0.48, 0.78), (0.7, 0.73), (0.81, 0.54), (0.91, 0.46), (1.0, 0.6)],
                far_m,
                clear(far_m),
            );
            // Lapis 2: puncak bersalju kiri & puncak tajam ikonik gaya Matterhorn kanan
            let rock_l = hsla(0.59, 0.28, if dark { 0.3 } else { 0.52 }, if dark { 0.34 * k } else { 0.22 });
            let snow_hi = hsla(0.56, 0.22, if dark { 0.94 } else { 0.98 }, if dark { 0.52 * k } else { 0.34 });
            let snow_sh = hsla(0.59, 0.42, if dark { 0.62 } else { 0.74 }, if dark { 0.32 * k } else { 0.22 });
            c.peak(w, 0.13, 0.17, 0.35, rock_l, Some(snow_hi));
            // Matterhorn ikonik kanan: piramida melengkung tajam dengan sisi terang-bayangan biru
            poly(
                w,
                &[c.p(0.73, 0.76), c.p(0.83, 0.46), c.p(0.885, 0.26), c.p(0.92, 0.42), c.p(1.02, 0.76)],
                vgrad(rock_l, clear(rock_l)),
            );
            poly(w, &[c.p(0.885, 0.26), c.p(0.865, 0.44), c.p(0.91, 0.68), c.p(1.02, 0.76), c.p(0.92, 0.42)], vgrad(snow_sh, clear(snow_sh)));
            poly(
                w,
                &[c.p(0.885, 0.26), c.p(0.835, 0.43), c.p(0.862, 0.46), c.p(0.878, 0.39), c.p(0.895, 0.45), c.p(0.916, 0.4)],
                snow_hi,
            );
            // Lapis 3: padang rumput hijau zamrud bergelombang luas (kiri & kanan penuh, tengah rendah tenang)
            let meadow_far = hsla(0.32, 0.56, if dark { 0.28 } else { 0.56 }, if dark { 0.34 * k } else { 0.19 });
            let meadow_mid = hsla(0.34, 0.62, if dark { 0.26 } else { 0.48 }, if dark { 0.44 * k } else { 0.22 });
            let meadow_near = hsla(0.35, 0.64, if dark { 0.22 } else { 0.42 }, if dark { 0.52 * k } else { 0.22 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.72), (0.12, 0.65), (0.24, 0.74), (0.46, 0.86), (0.76, 0.75), (0.89, 0.66), (1.0, 0.73)],
                meadow_far,
                clear(meadow_far),
            );
            c.hill(w, 0.12, 0.28, 0.29, meadow_mid);
            c.hill(w, 0.88, 0.28, 0.28, meadow_mid);
            c.hill(w, 0.08, 0.22, 0.18, meadow_near);
            c.hill(w, 0.92, 0.22, 0.18, meadow_near);
            // Cemara alpine di tepi bukit
            let pine_c = hsla(0.38, 0.52, if dark { 0.22 } else { 0.34 }, 0.46 * k);
            for (px_f, h) in [(0.025f32, 0.19f32), (0.06, 0.15), (0.195, 0.12), (0.805, 0.12), (0.945, 0.17), (0.978, 0.2)] {
                c.pine_detailed(w, px_f, h, pine_c, None);
            }
            // Chalet kayu Swiss mungil di bukit kiri: dinding kayu, atap miring lebar, jendela hangat & pagar kayu
            let wood = hsla(0.07, 0.52, if dark { 0.34 } else { 0.4 }, 0.58 * k);
            let roof = hsla(0.05, 0.44, if dark { 0.22 } else { 0.28 }, 0.62 * k);
            let stone_b = hsla(0.1, 0.16, if dark { 0.66 } else { 0.82 }, 0.5 * k);
            let win_warm = hsla(0.12, 0.9, if dark { 0.76 } else { 0.64 }, 0.62 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.092, 0.728), size(px(bw * 0.064), px(bh * 0.048))), wood).corner_radii(px(1.5)));
            w.paint_quad(fill(Bounds::new(c.p(0.092, 0.76), size(px(bw * 0.064), px(bh * 0.018))), stone_b));
            poly(w, &[c.p(0.078, 0.732), c.p(0.124, 0.692), c.p(0.17, 0.732), c.p(0.162, 0.738), c.p(0.124, 0.703), c.p(0.086, 0.738)], roof);
            w.paint_quad(fill(Bounds::new(c.p(0.104, 0.738), size(px(bw * 0.012), px(bh * 0.014))), win_warm).corner_radii(px(1.0)));
            w.paint_quad(fill(Bounds::new(c.p(0.132, 0.738), size(px(bw * 0.012), px(bh * 0.014))), win_warm).corner_radii(px(1.0)));
            c.smoke_plume(w, 0.144, 0.7, 0.025, 0.075, 4, hsla(0.55, 0.12, 0.94, 0.2 * k), 0.12, 9001);
            // Pagar kayu Swiss di sisi chalet
            let mut fence = PathBuilder::stroke(px(1.3));
            for i in 0..6u32 {
                let fx = 0.045 + i as f32 * 0.024;
                let fy = 0.798 + (fx - 0.11).abs() * 0.06;
                fence.move_to(c.p(fx, fy));
                fence.line_to(c.p(fx, fy + 0.024));
            }
            fence.move_to(c.p(0.045, 0.806));
            fence.line_to(c.p(0.168, 0.808));
            fence.move_to(c.p(0.045, 0.816));
            fence.line_to(c.p(0.168, 0.818));
            if let Ok(path) = fence.build() {
                w.paint_path(path, wood);
            }
            // Jembatan lengkung batu tersambung ke tanggul bukit hijau & terowongan tempat kereta merah keluar mulus
            let br_col = hsla(0.09, 0.16, if dark { 0.56 } else { 0.64 }, 0.52 * k);
            let tun_dk = hsla(0.58, 0.24, if dark { 0.09 } else { 0.20 }, if dark { 0.82 } else { 0.42 } * k);
            let emb_col = hsla(0.34, 0.60, if dark { 0.24 } else { 0.44 }, if dark { 0.66 } else { 0.30 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.794, 0.742), size(px(bw * 0.206), px(bh * 0.014))), br_col));
            for i in 0..4u32 {
                let px_b = 0.805 + i as f32 * 0.056;
                w.paint_quad(fill(Bounds::new(c.p(px_b, 0.754), size(px(bw * 0.012), px(bh * 0.055))), vgrad(br_col, clear(br_col))));
                if i < 3 {
                    arc_stroke(w, c.p(px_b + 0.034, 0.772), bw * 0.024, bh * 0.018, PI, TAU, 0.0, 2.2, br_col);
                }
            }
            // Tanggul bukit hijau & mulut terowongan batu di ujung kiri jembatan (x=0.755..0.806)
            poly(w, &[c.p(0.745, 0.84), c.p(0.768, 0.715), c.p(0.798, 0.706), c.p(0.810, 0.756), c.p(0.804, 0.84)], emb_col);
            w.paint_quad(fill(Bounds::new(c.p(0.790, 0.716), size(px(bw * 0.014), px(bh * 0.040))), tun_dk).corner_radii(px(4.0)));
            // Kereta merah Alpen keluar mulus dari mulut terowongan (x=0.798) hingga keluar layar kanan (x=1.02)
            let train_x = 0.71 + ((secs * 0.024) % 0.34);
            let tr_red = hsla(0.99, 0.78, if dark { 0.54 } else { 0.48 }, 0.72 * k);
            let tr_wh = hsla(0.0, 0.0, 0.96, 0.68 * k);
            for car in 0..3u32 {
                let cx = train_x + car as f32 * 0.033;
                let x0 = cx.max(0.798);
                let x1 = (cx + 0.029).min(1.02);
                if x1 > x0 + 0.002 {
                    w.paint_quad(fill(Bounds::new(c.p(x0, 0.725), size(px(bw * (x1 - x0)), px(bh * 0.016))), tr_red).corner_radii(px(2.0)));
                    let sx0 = (cx + 0.002).max(0.798);
                    let sx1 = (cx + 0.027).min(1.02);
                    if sx1 > sx0 + 0.001 {
                        w.paint_quad(fill(Bounds::new(c.p(sx0, 0.733), size(px(bw * (sx1 - sx0)), px(2.0))), tr_wh));
                    }
                }
            }
            // Bingkai portal batu terowongan di depan bibir terowongan
            arc_stroke(w, c.p(0.798, 0.742), bw * 0.011, bh * 0.024, PI, TAU, 0.0, 2.4, br_col);
            w.paint_quad(fill(Bounds::new(c.p(0.786, 0.716), size(px(bw * 0.012), px(bh * 0.040))), br_col));
            // Bilah rumput bergoyang dalam 1 stroke + puluhan bunga aster putih-kuning di padang kiri & kanan
            let grass_c = hsla(0.33, 0.65, if dark { 0.44 } else { 0.36 }, 0.42 * k);
            let mut gpb = PathBuilder::stroke(px(1.2));
            for i in 0..46u32 {
                let fx = if i < 23 { 0.01 + rnd(i, 9002) * 0.24 } else { 0.75 + rnd(i, 9002) * 0.24 };
                let fy = 0.85 + rnd(i, 9003) * 0.14;
                let sw = 0.005 * (secs * 1.1 + fx * 18.0).sin();
                gpb.move_to(c.p(fx, fy));
                gpb.curve_to(c.p(fx + sw, fy - 0.024), c.p(fx + sw * 0.4, fy - 0.012));
            }
            if let Ok(path) = gpb.build() {
                w.paint_path(path, grass_c);
            }
            let daisy_w = hsla(0.14, 0.25, 0.97, 0.68 * k);
            let daisy_y = hsla(0.13, 0.92, 0.62, 0.76 * k);
            for i in 0..34u32 {
                let fx = if i < 17 { 0.015 + rnd(i, 9004) * 0.22 } else { 0.765 + rnd(i, 9004) * 0.22 };
                let fy = 0.84 + rnd(i, 9005) * 0.14;
                let pt = c.p(fx, fy);
                dot(w, pt, 2.4 + rnd(i, 9006) * 1.1, daisy_w);
                dot(w, pt, 1.1, daisy_y);
            }
            // 3 burung Alpen melintas mulus & 2 kupu-kupu kecil
            let bird_c = hsla(0.58, 0.25, if dark { 0.84 } else { 0.32 }, 0.42 * k);
            c.birds_flock(w, 3, 0.18, 0.014, 1.0, 5.6, bird_c, 9007);
            c.butterfly_small(w, 0.16 + 0.018 * (secs * 0.7).sin(), 0.84 + 0.012 * (secs * 1.1).cos(), 4.2, 0.4, hsla(0.14, 0.88, 0.76, 0.62 * k));
            c.butterfly_small(w, 0.84 + 0.015 * (secs * 0.65 + 2.0).cos(), 0.86 + 0.01 * (secs * 1.0).sin(), 3.8, 2.2, hsla(0.56, 0.45, 0.92, 0.56 * k));
        }
        Scene::SwissLake => {
            // 2. Danau Biru Swiss (Brienz/Oeschinen): puncak salju, cemara lebat, air toska jernih, dermaga perahu & 2 angsa putih
            c.sky(w, hsla(0.56, 0.66, if dark { 0.22 } else { 0.64 }, if dark { 0.25 * k } else { 0.18 }), 0.62);
            c.sun_orb(w, 0.84, 0.14, m * 0.03, hsla(0.13, 0.88, if dark { 0.86 } else { 0.74 }, 0.38 * k));
            let cl = hsla(0.55, 0.2, if dark { 0.9 } else { 0.98 }, if dark { 0.2 * k } else { 0.19 });
            c.cloud_drift(w, 0.16, 0.13, 0.0030, bw * 0.090, bh * 0.034, cl);
            c.cloud_drift(w, 0.66, 0.10, 0.0025, bw * 0.085, bh * 0.030, cl);
            c.birds_flock(w, 3, 0.17, 0.013, 1.0, 5.4, hsla(0.57, 0.22, if dark { 0.86 } else { 0.32 }, 0.44 * k), 9018);
            // Pegunungan Alpen bersalju membingkai kiri & kanan
            let rock_far = hsla(0.58, 0.32, if dark { 0.3 } else { 0.58 }, if dark { 0.26 * k } else { 0.17 });
            let rock_near = hsla(0.57, 0.3, if dark { 0.26 } else { 0.48 }, if dark { 0.36 * k } else { 0.22 });
            let snow = Some(hsla(0.55, 0.22, if dark { 0.94 } else { 0.98 }, if dark { 0.5 * k } else { 0.34 }));
            c.mountain_ridge(
                w,
                &[(0.0, 0.58), (0.1, 0.42), (0.21, 0.56), (0.34, 0.68), (0.66, 0.69), (0.8, 0.52), (0.91, 0.38), (1.0, 0.54)],
                rock_far,
                clear(rock_far),
            );
            c.peak(w, 0.11, 0.14, 0.34, rock_near, snow);
            c.peak(w, 0.89, 0.15, 0.32, rock_near, snow);
            // Hutan cemara lebat di kaki tebing kiri & kanan
            let p_far = hsla(0.43, 0.42, if dark { 0.24 } else { 0.4 }, 0.34 * k);
            let p_near = hsla(0.41, 0.48, if dark { 0.2 } else { 0.32 }, 0.48 * k);
            for fx in [0.02f32, 0.065, 0.115, 0.165, 0.835, 0.885, 0.935, 0.98] {
                c.pine_detailed(w, fx, 0.28 + rnd((fx * 100.0) as u32, 9010) * 0.09, p_far, None);
            }
            for fx in [0.035f32, 0.09, 0.145, 0.855, 0.91, 0.965] {
                c.pine_detailed(w, fx, 0.22 + rnd((fx * 100.0) as u32, 9011) * 0.07, p_near, None);
            }
            // Danau biru toska jernih di bawah + pantulan samar gunung terbalik
            let lake_top = hsla(0.51, 0.68, if dark { 0.32 } else { 0.56 }, if dark { 0.34 * k } else { 0.2 });
            let lake_bot = hsla(0.54, 0.62, if dark { 0.2 } else { 0.46 }, if dark { 0.44 * k } else { 0.22 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.72), size(px(bw), px(bh * 0.28))), vgrad(lake_top, lake_bot)));
            let refl = hsla(0.55, 0.36, if dark { 0.66 } else { 0.82 }, if dark { 0.14 * k } else { 0.12 });
            poly(w, &[c.p(0.0, 0.72), c.p(0.11, 0.93), c.p(0.24, 0.72)], vgrad(refl, clear(refl)));
            poly(w, &[c.p(0.75, 0.72), c.p(0.89, 0.94), c.p(1.0, 0.72)], vgrad(refl, clear(refl)));
            c.water_shimmer(w, 0.84, 0.73, 0.94, 0.07, 12, hsla(0.14, 0.6, 0.92, 0.32 * k), 9012);
            c.water_shimmer(w, 0.18, 0.74, 0.92, 0.06, 9, hsla(0.5, 0.5, 0.88, 0.24 * k), 9013);
            // Riak lembut horizontal dalam 1 stroke
            let mut rpb = PathBuilder::stroke(px(1.1));
            for i in 0..10u32 {
                let rx = if i % 2 == 0 { 0.04 + rnd(i, 9014) * 0.18 } else { 0.76 + rnd(i, 9014) * 0.18 };
                let ry = 0.75 + rnd(i, 9015) * 0.2;
                let rw = 0.03 + rnd(i, 9016) * 0.03;
                let dx = 0.008 * (secs * 0.6 + i as f32).sin();
                rpb.move_to(c.p(rx + dx, ry));
                rpb.line_to(c.p(rx + rw + dx, ry));
            }
            if let Ok(path) = rpb.build() {
                w.paint_path(path, hsla(0.5, 0.35, 0.94, 0.24 * k));
            }
            // Dermaga kayu kecil & perahu dayung kayu tertambat mengayun pelan di sudut kiri bawah
            let pier = hsla(0.08, 0.44, if dark { 0.32 } else { 0.36 }, 0.62 * k);
            let pier_hi = hsla(0.09, 0.46, if dark { 0.46 } else { 0.48 }, 0.55 * k);
            for i in 0..4u32 {
                w.paint_quad(fill(Bounds::new(c.p(0.02 + i as f32 * 0.032, 0.835), size(px(3.5), px(bh * 0.085))), pier));
            }
            poly(w, &[c.p(0.0, 0.832), c.p(0.13, 0.836), c.p(0.13, 0.854), c.p(0.0, 0.86)], hgrad(pier_hi, pier));
            let bob = 0.004 * (secs * 1.1).sin();
            let bx = 0.155 + 0.004 * (secs * 0.7).cos();
            let by = 0.885 + bob;
            poly(w, &[c.p(bx - 0.038, by - 0.01), c.p(bx + 0.04, by - 0.008), c.p(bx + 0.028, by + 0.014), c.p(bx - 0.028, by + 0.014)], pier_hi);
            w.paint_quad(fill(Bounds::new(c.p(bx - 0.012, by - 0.008), size(px(bw * 0.024), px(2.5))), pier));
            let mut rope = PathBuilder::stroke(px(1.1));
            rope.move_to(c.p(0.122, 0.842));
            rope.curve_to(c.p(bx - 0.035, by - 0.006), c.p(0.13, 0.872));
            if let Ok(path) = rope.build() {
                w.paint_path(path, hsla(0.1, 0.3, 0.78, 0.45 * k));
            }
            // 2 angsa putih kecil berenang mulus satu arah (menghadap kiri) melintasi danau
            let swan_w = hsla(0.55, 0.1, 0.97, 0.74 * k);
            let beak = hsla(0.07, 0.88, 0.58, 0.72 * k);
            for (idx, (sx0, sy0, sc, spd)) in [(0.835f32, 0.855f32, 1.0f32, -0.009f32), (0.895, 0.89, 0.82, -0.0075)].into_iter().enumerate() {
                let sx = c.wrap_x(sx0, spd, 0.06);
                let sy = sy0 + 0.003 * (secs * 0.9 + idx as f32).cos();
                let pt = c.p(sx, sy);
                ellipse(w, pt, 9.0 * sc, 4.2 * sc, swan_w);
                let mut neck = PathBuilder::stroke(px(2.2 * sc));
                neck.move_to(point(pt.x - px(6.5 * sc), pt.y - px(1.0 * sc)));
                neck.curve_to(point(pt.x - px(9.5 * sc), pt.y - px(9.5 * sc)), point(pt.x - px(11.0 * sc), pt.y - px(4.0 * sc)));
                if let Ok(path) = neck.build() {
                    w.paint_path(path, swan_w);
                }
                dot(w, point(pt.x - px(10.0 * sc), pt.y - px(9.6 * sc)), 2.2 * sc, swan_w);
                dot(w, point(pt.x - px(12.2 * sc), pt.y - px(9.3 * sc)), 1.1 * sc, beak);
            }
        }
        Scene::SwissTrain => {
            // 3. Kereta Lembah Swiss (Landwasser): viaduk batu 4 lengkungan tinggi di kanan + kereta ekspres merah + sungai glasial
            c.sky(w, hsla(0.56, 0.65, if dark { 0.23 } else { 0.64 }, if dark { 0.25 * k } else { 0.18 }), 0.64);
            let cl = hsla(0.55, 0.22, if dark { 0.9 } else { 0.98 }, if dark { 0.22 * k } else { 0.19 });
            c.cloud_drift(w, 0.20, 0.13, 0.0035, bw * 0.095, bh * 0.036, cl);
            c.cloud_drift(w, 0.74, 0.11, 0.0028, bw * 0.088, bh * 0.032, cl);
            c.birds_flock(w, 3, 0.17, 0.014, 1.0, 5.6, hsla(0.58, 0.22, if dark { 0.86 } else { 0.30 }, 0.44 * k), 9026);
            // Puncak salju di belakang + tebing batu curam kiri & kanan
            let far = hsla(0.59, 0.3, if dark { 0.3 } else { 0.56 }, if dark { 0.28 * k } else { 0.18 });
            let snow = Some(hsla(0.55, 0.22, if dark { 0.94 } else { 0.98 }, if dark { 0.48 * k } else { 0.32 }));
            c.peak(w, 0.14, 0.16, 0.34, far, snow);
            c.peak(w, 0.85, 0.16, 0.3, far, snow);
            let cliff_l = hsla(0.08, 0.18, if dark { 0.26 } else { 0.44 }, if dark { 0.42 * k } else { 0.22 });
            let cliff_r = hsla(0.09, 0.16, if dark { 0.28 } else { 0.46 }, if dark { 0.44 * k } else { 0.22 });
            poly(w, &[c.p(0.0, 0.48), c.p(0.14, 0.56), c.p(0.22, 0.78), c.p(0.26, 1.0), c.p(0.0, 1.0)], vgrad(cliff_l, clear(cliff_l)));
            poly(w, &[c.p(1.0, 0.44), c.p(0.92, 0.52), c.p(0.9, 0.76), c.p(0.88, 1.0), c.p(1.0, 1.0)], vgrad(cliff_r, clear(cliff_r)));
            // Hutan pinus hijau zamrud di kiri & lereng kanan
            let pine_g = hsla(0.39, 0.54, if dark { 0.22 } else { 0.34 }, 0.48 * k);
            let pine_hi = hsla(0.37, 0.5, if dark { 0.28 } else { 0.42 }, 0.38 * k);
            for fx in [0.02f32, 0.065, 0.11, 0.16, 0.2, 0.93, 0.975] {
                c.pine_detailed(w, fx, 0.24 + rnd((fx * 100.0) as u32, 9020) * 0.1, pine_g, None);
            }
            for fx in [0.04f32, 0.09, 0.14, 0.955] {
                c.pine_detailed(w, fx, 0.17 + rnd((fx * 100.0) as u32, 9021) * 0.07, pine_hi, None);
            }
            // Jembatan viaduk batu Landwasser 4 lengkungan tinggi masuk ke tebing terowongan batu (Landwasser tunnel)
            let stone = hsla(0.09, 0.18, if dark { 0.54 } else { 0.62 }, 0.62 * k);
            let stone_sh = hsla(0.09, 0.16, if dark { 0.36 } else { 0.46 }, 0.54 * k);
            let tun_rock = hsla(0.09, 0.16, if dark { 0.24 } else { 0.42 }, if dark { 0.78 } else { 0.34 } * k);
            let tun_dk = hsla(0.60, 0.24, if dark { 0.08 } else { 0.18 }, if dark { 0.86 } else { 0.46 } * k);
            let vx0 = 0.72f32;
            let deck_y = 0.595f32;
            w.paint_quad(fill(Bounds::new(c.p(vx0, deck_y), size(px(bw * (1.0 - vx0)), px(bh * 0.022))), vgrad(stone, stone_sh)));
            w.paint_quad(fill(Bounds::new(c.p(vx0, deck_y - 0.007), size(px(bw * (1.0 - vx0)), px(2.5))), stone));
            for i in 0..5u32 {
                let px_p = vx0 + i as f32 * 0.066;
                let top_w = 0.015;
                let bot_w = 0.024;
                poly(
                    w,
                    &[c.p(px_p, deck_y + 0.018), c.p(px_p + top_w, deck_y + 0.018), c.p(px_p + bot_w, 0.98), c.p(px_p - 0.005, 0.98)],
                    vgrad(stone, stone_sh),
                );
                if i < 4 {
                    arc_stroke(w, c.p(px_p + 0.04, deck_y + 0.056), bw * 0.027, bh * 0.038, PI, TAU, 0.0, 5.5, stone);
                }
            }
            // Tebing karang curam Landwasser di ujung kiri viaduk lengkap mulut terowongan
            poly(w, &[c.p(0.692, 0.98), c.p(0.700, 0.65), c.p(0.708, 0.47), c.p(0.730, 0.45), c.p(0.742, 0.595), c.p(0.736, 0.98)], vgrad(tun_rock, clear(tun_rock)));
            w.paint_quad(fill(Bounds::new(c.p(0.724, deck_y - 0.034), size(px(bw * 0.016), px(bh * 0.038))), tun_dk).corner_radii(px(5.0)));
            // Kereta ekspres merah bergaris putih keluar mulus dari terowongan batu hingga melewati tepi kanan (x=1.04)
            let tx = 0.56 + ((secs * 0.030) % 0.48);
            let t_red = hsla(0.99, 0.82, if dark { 0.54 } else { 0.46 }, 0.78 * k);
            let t_wh = hsla(0.0, 0.0, 0.96, 0.74 * k);
            let t_win = hsla(0.55, 0.45, if dark { 0.84 } else { 0.94 }, 0.65 * k);
            let clip_l = 0.736f32;
            for car in 0..4u32 {
                let cx = tx + car as f32 * 0.046;
                let x0 = cx.max(clip_l);
                let x1 = (cx + 0.042).min(1.04);
                if x1 > x0 + 0.002 {
                    w.paint_quad(fill(Bounds::new(c.p(x0, deck_y - 0.024), size(px(bw * (x1 - x0)), px(bh * 0.022))), t_red).corner_radii(px(2.5)));
                    let sx0 = (cx + 0.002).max(clip_l);
                    let sx1 = (cx + 0.040).min(1.04);
                    if sx1 > sx0 + 0.001 {
                        w.paint_quad(fill(Bounds::new(c.p(sx0, deck_y - 0.011), size(px(bw * (sx1 - sx0)), px(2.2))), t_wh));
                    }
                    for j in 0..3u32 {
                        let wx = cx + 0.005 + j as f32 * 0.012;
                        if wx >= clip_l && wx + 0.008 <= 1.04 {
                            w.paint_quad(fill(Bounds::new(c.p(wx, deck_y - 0.02), size(px(bw * 0.008), px(bh * 0.008))), t_win));
                        }
                    }
                }
            }
            // Bibir batu terowongan di depan kereta agar benar-benar muncul dari dalam gunung
            arc_stroke(w, c.p(0.736, deck_y - 0.004), bw * 0.012, bh * 0.030, PI, TAU, 0.0, 3.0, stone);
            w.paint_quad(fill(Bounds::new(c.p(0.718, deck_y - 0.036), size(px(bw * 0.018), px(bh * 0.040))), tun_rock));
            // Sungai glasial biru muda beriak di dasar lembah & kabut pagi tipis
            let river = hsla(0.53, 0.58, if dark { 0.46 } else { 0.64 }, if dark { 0.3 * k } else { 0.2 });
            c.wave(w, 0.915, 0.006, 9.0, 0.45, 0.0, river);
            c.water_shimmer(w, 0.5, 0.91, 0.98, 0.24, 10, hsla(0.52, 0.4, 0.94, 0.26 * k), 9022);
            c.mist_band(w, 0.84, 0.01, 0.07, 0.1, hsla(0.54, 0.2, 0.96, if dark { 0.14 * k } else { 0.16 }), 1.4);
        }
        Scene::TuscanyHills => {
            // 4. Bukit Hijau Tuscany: langit keemasan Italia, 4 lapis bukit zaitun-emas, jalan berkelok, 10 cypress & vila terakota
            c.sky(w, hsla(0.1, 0.68, if dark { 0.26 } else { 0.72 }, if dark { 0.26 * k } else { 0.19 }), 0.65);
            c.sun_orb(w, 0.82, 0.16, m * 0.038, hsla(0.11, 0.92, if dark { 0.8 } else { 0.7 }, 0.46 * k));
            c.rays(w, 0.68, 3, 0.095, hsla(0.11, 0.84, if dark { 0.84 } else { 0.92 }, 0.06 * k));
            let t_cl = hsla(0.11, 0.36, if dark { 0.86 } else { 0.96 }, if dark { 0.16 * k } else { 0.17 });
            c.cloud_drift(w, 0.24, 0.13, 0.0034, bw * 0.095, bh * 0.028, t_cl);
            c.cloud_drift(w, 0.64, 0.10, 0.0028, bw * 0.085, bh * 0.025, t_cl);
            // 4 lapis perbukitan hijau-zaitun & emas bergelombang super halus
            let h1 = hsla(0.13, 0.48, if dark { 0.34 } else { 0.64 }, if dark { 0.24 * k } else { 0.16 });
            let h2 = hsla(0.22, 0.46, if dark { 0.3 } else { 0.54 }, if dark { 0.32 * k } else { 0.18 });
            let h3 = hsla(0.27, 0.48, if dark { 0.26 } else { 0.46 }, if dark { 0.4 * k } else { 0.2 });
            let h4 = hsla(0.3, 0.5, if dark { 0.22 } else { 0.4 }, if dark { 0.48 * k } else { 0.22 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.64), (0.14, 0.56), (0.3, 0.68), (0.52, 0.74), (0.72, 0.65), (0.86, 0.55), (1.0, 0.63)],
                h1,
                clear(h1),
            );
            c.mountain_ridge(
                w,
                &[(0.0, 0.72), (0.11, 0.64), (0.24, 0.74), (0.48, 0.84), (0.76, 0.71), (0.82, 0.632), (0.87, 0.618), (0.92, 0.630), (1.0, 0.69)],
                h2,
                clear(h2),
            );
            c.hill(w, 0.14, 0.3, 0.26, h3);
            c.hill(w, 0.86, 0.3, 0.27, h3);
            c.hill(w, 0.06, 0.22, 0.17, h4);
            c.hill(w, 0.94, 0.22, 0.17, h4);
            // Jalan tanah krem berkelok di bukit kiri & kanan
            let road_c = hsla(0.11, 0.44, if dark { 0.64 } else { 0.78 }, 0.38 * k);
            let mut road = PathBuilder::stroke(px(5.0));
            road.move_to(c.p(0.02, 0.98));
            road.curve_to(c.p(0.16, 0.73), c.p(0.22, 0.86));
            road.move_to(c.p(0.97, 0.98));
            road.curve_to(c.p(0.84, 0.64), c.p(0.76, 0.84));
            if let Ok(path) = road.build() {
                w.paint_path(path, road_c);
            }
            // Vila batu krem beratap terakota duduk mantap di puncak bukit hijau kanan
            let villa_w = hsla(0.1, 0.34, if dark { 0.74 } else { 0.86 }, 0.58 * k);
            let terra = hsla(0.04, 0.64, if dark { 0.46 } else { 0.48 }, 0.64 * k);
            let win_c = hsla(0.12, 0.88, 0.72, 0.62 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.835, 0.602), size(px(bw * 0.056), px(bh * 0.036))), villa_w));
            w.paint_quad(fill(Bounds::new(c.p(0.872, 0.580), size(px(bw * 0.018), px(bh * 0.056))), villa_w));
            poly(w, &[c.p(0.83, 0.604), c.p(0.863, 0.586), c.p(0.896, 0.604)], terra);
            poly(w, &[c.p(0.869, 0.582), c.p(0.881, 0.568), c.p(0.893, 0.582)], terra);
            for j in 0..3u32 {
                w.paint_quad(fill(Bounds::new(c.p(0.842 + j as f32 * 0.014, 0.614), size(px(bw * 0.007), px(bh * 0.011))), win_c));
            }
            // 10 pohon cemara cypress ramping tinggi khas Tuscany berjajar mantap di lereng & puncak bukit
            let cyp = hsla(0.35, 0.48, if dark { 0.2 } else { 0.28 }, 0.6 * k);
            let cyp_tr = hsla(0.08, 0.36, if dark { 0.26 } else { 0.34 }, 0.52 * k);
            let cypresses = [
                (0.04f32, 0.82f32, 0.095f32),
                (0.085, 0.79, 0.088),
                (0.13, 0.76, 0.08),
                (0.175, 0.75, 0.072),
                (0.21, 0.81, 0.068),
                (0.795, 0.74, 0.072),
                (0.822, 0.642, 0.06),
                (0.906, 0.638, 0.065),
                (0.935, 0.75, 0.086),
                (0.968, 0.8, 0.095),
            ];
            for (cx, base_y, ht) in cypresses {
                let sw = 0.0025 * (secs * 0.8 + cx * 14.0).sin();
                w.paint_quad(fill(Bounds::new(c.p(cx - 0.002, base_y - ht * 0.16), size(px(2.4), px(bh * ht * 0.2))), cyp_tr));
                poly(
                    w,
                    &[
                        c.p(cx + sw, base_y - ht),
                        c.p(cx - 0.0085, base_y - ht * 0.42),
                        c.p(cx - 0.006, base_y - ht * 0.12),
                        c.p(cx + 0.006, base_y - ht * 0.12),
                        c.p(cx + 0.0085, base_y - ht * 0.42),
                    ],
                    vgrad(cyp, Hsla { a: cyp.a * 0.8, ..cyp }),
                );
            }
            // 3 burung layang-layang & serbuk cahaya sore keemasan
            let sw_c = hsla(0.08, 0.28, if dark { 0.82 } else { 0.3 }, 0.44 * k);
            for i in 0..3u32 {
                let bx = (0.14 + i as f32 * 0.28 + secs * 0.018) % 1.06 - 0.03;
                let by = 0.15 + i as f32 * 0.032 + 0.007 * (secs * 1.4 + i as f32).sin();
                c.bird(w, bx, by, 5.2, 0.32 + 0.35 * (secs * 3.2 + i as f32).sin(), sw_c);
            }
            c.rising(w, 20, 0.01, 0.018, 0.9, 1.3, hsla(0.12, 0.88, 0.8, 0.34 * k), 9030);
        }
        Scene::ScottishHighlands => {
            // 5. Dataran Tinggi Skotlandia: awan dramatis + sinar menembus awan, gunung lumut-heather ungu, jembatan batu kuno & loch
            c.sky(w, hsla(0.58, 0.28, if dark { 0.22 } else { 0.58 }, if dark { 0.26 * k } else { 0.18 }), 0.64);
            let cl_d = hsla(0.59, 0.22, if dark { 0.62 } else { 0.78 }, if dark { 0.24 * k } else { 0.2 });
            let cl_l = hsla(0.56, 0.18, if dark { 0.84 } else { 0.94 }, if dark { 0.2 * k } else { 0.18 });
            c.cloud_drift(w, 0.18, 0.12, 0.0050, bw * 0.13, bh * 0.048, cl_d);
            c.cloud_drift(w, 0.55, 0.09, 0.0040, bw * 0.14, bh * 0.050, cl_l);
            c.cloud_drift(w, 0.86, 0.15, 0.0045, bw * 0.12, bh * 0.044, cl_d);
            // Berkas sinar matahari menembus celah awan
            c.rays(w, 0.1, 2, 0.1, hsla(0.13, 0.55, if dark { 0.84 } else { 0.94 }, 0.065 * k));
            c.rays(w, 0.74, 2, 0.09, hsla(0.13, 0.55, if dark { 0.84 } else { 0.94 }, 0.06 * k));
            // Pegunungan hijau-lumut & cokelat gambut berlapis
            let m_far = hsla(0.6, 0.22, if dark { 0.28 } else { 0.54 }, if dark { 0.28 * k } else { 0.17 });
            let m_moss = hsla(0.32, 0.34, if dark { 0.26 } else { 0.44 }, if dark { 0.4 * k } else { 0.2 });
            let m_peat = hsla(0.25, 0.3, if dark { 0.22 } else { 0.38 }, if dark { 0.48 * k } else { 0.22 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.56), (0.12, 0.42), (0.24, 0.58), (0.45, 0.72), (0.74, 0.62), (0.88, 0.4), (1.0, 0.54)],
                m_far,
                clear(m_far),
            );
            c.mountain_ridge(
                w,
                &[(0.0, 0.68), (0.1, 0.58), (0.22, 0.72), (0.48, 0.8), (0.78, 0.7), (0.91, 0.56), (1.0, 0.66)],
                m_moss,
                clear(m_moss),
            );
            c.hill(w, 0.1, 0.25, 0.22, m_peat);
            c.hill(w, 0.9, 0.25, 0.22, m_peat);
            // Hamparan bunga heather ungu lembut di lereng kiri & kanan
            let heath1 = hsla(0.81, 0.46, if dark { 0.56 } else { 0.54 }, 0.44 * k);
            let heath2 = hsla(0.85, 0.42, if dark { 0.66 } else { 0.62 }, 0.36 * k);
            for i in 0..38u32 {
                let fx = if i < 19 { 0.01 + rnd(i, 9040) * 0.22 } else { 0.77 + rnd(i, 9040) * 0.22 };
                let fy = 0.72 + rnd(i, 9041) * 0.16;
                ellipse(w, c.p(fx, fy), 4.5 + rnd(i, 9042) * 5.0, 2.2 + rnd(i, 9043) * 1.8, if i % 2 == 0 { heath1 } else { heath2 });
            }
            // Danau loch gelap tenang di bagian bawah + shimmer perak
            let loch_t = hsla(0.59, 0.36, if dark { 0.2 } else { 0.44 }, if dark { 0.42 * k } else { 0.2 });
            let loch_b = hsla(0.61, 0.38, if dark { 0.12 } else { 0.36 }, if dark { 0.5 * k } else { 0.22 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.8), size(px(bw), px(bh * 0.2))), vgrad(loch_t, loch_b)));
            c.water_shimmer(w, 0.22, 0.81, 0.96, 0.07, 10, hsla(0.56, 0.25, 0.88, 0.22 * k), 9044);
            c.water_shimmer(w, 0.78, 0.81, 0.96, 0.07, 10, hsla(0.56, 0.25, 0.88, 0.22 * k), 9045);
            // Jembatan batu lengkung kuno kecil di kiri bawah
            let st = hsla(0.12, 0.12, if dark { 0.44 } else { 0.48 }, 0.64 * k);
            let st_hi = hsla(0.28, 0.24, if dark { 0.42 } else { 0.46 }, 0.42 * k);
            poly(w, &[c.p(0.03, 0.855), c.p(0.11, 0.818), c.p(0.19, 0.855), c.p(0.19, 0.9), c.p(0.155, 0.9), c.p(0.11, 0.852), c.p(0.065, 0.9), c.p(0.03, 0.9)], st);
            arc_stroke(w, c.p(0.11, 0.89), bw * 0.046, bh * 0.038, PI, TAU, 0.0, 3.0, st_hi);
            // Kabut rendah & 3 burung jauh
            c.mist_band(w, 0.74, 0.011, 0.08, 0.09, hsla(0.58, 0.16, 0.94, if dark { 0.14 * k } else { 0.16 }), 0.7);
            c.mist_band(w, 0.82, 0.009, 0.065, 0.14, hsla(0.58, 0.14, 0.96, if dark { 0.12 * k } else { 0.14 }), 3.2);
            let bc = hsla(0.59, 0.18, if dark { 0.8 } else { 0.3 }, 0.4 * k);
            c.birds_flock(w, 3, 0.21, 0.012, 1.0, 5.0, bc, 9048);
        }
        Scene::NorwayFjord => {
            // 6. Fjord Norwegia: tebing curam bersalju tipis, 3 rumah kayu merah rorbuer di kiri, air terjun kanan & perahu kecil
            c.sky(w, hsla(0.57, 0.52, if dark { 0.22 } else { 0.64 }, if dark { 0.25 * k } else { 0.18 }), 0.62);
            let cl = hsla(0.56, 0.18, if dark { 0.9 } else { 0.98 }, if dark { 0.2 * k } else { 0.18 });
            c.cloud_drift(w, 0.28, 0.12, 0.0030, bw * 0.095, bh * 0.034, cl);
            c.cloud_drift(w, 0.72, 0.15, 0.0025, bw * 0.080, bh * 0.030, cl);
            c.birds_flock(w, 3, 0.18, 0.013, 1.0, 5.4, hsla(0.56, 0.16, if dark { 0.90 } else { 0.34 }, 0.46 * k), 9055);
            // Tebing fjord curam hijau-slate di kiri & kanan bertutup salju tipis
            let fj_far = hsla(0.56, 0.3, if dark { 0.28 } else { 0.56 }, if dark { 0.26 * k } else { 0.16 });
            let fj_l = hsla(0.46, 0.32, if dark { 0.24 } else { 0.42 }, if dark { 0.44 * k } else { 0.22 });
            let fj_r = hsla(0.48, 0.3, if dark { 0.22 } else { 0.4 }, if dark { 0.46 * k } else { 0.22 });
            let snow = hsla(0.56, 0.2, 0.96, if dark { 0.46 * k } else { 0.3 });
            c.mountain_ridge(w, &[(0.0, 0.56), (0.16, 0.44), (0.32, 0.68), (0.68, 0.68), (0.84, 0.42), (1.0, 0.55)], fj_far, clear(fj_far));
            poly(w, &[c.p(0.0, 0.34), c.p(0.08, 0.32), c.p(0.18, 0.46), c.p(0.23, 0.74), c.p(0.0, 0.74)], vgrad(fj_l, clear(fj_l)));
            poly(w, &[c.p(1.0, 0.3), c.p(0.9, 0.28), c.p(0.81, 0.44), c.p(0.77, 0.74), c.p(1.0, 0.74)], vgrad(fj_r, clear(fj_r)));
            poly(w, &[c.p(0.01, 0.34), c.p(0.08, 0.32), c.p(0.13, 0.39), c.p(0.06, 0.38)], snow);
            poly(w, &[c.p(0.99, 0.3), c.p(0.9, 0.28), c.p(0.85, 0.36), c.p(0.92, 0.35)], snow);
            // Air terjun tipis menuruni tebing kanan
            let wf_col = hsla(0.55, 0.35, 0.95, 0.46 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.855, 0.39), size(px(4.5), px(bh * 0.35))), vgrad(wf_col, Hsla { a: wf_col.a * 0.6, ..wf_col })));
            for i in 0..5u32 {
                let fy = 0.4 + ((secs * 0.18 + i as f32 * 0.2) % 0.33);
                w.paint_quad(fill(Bounds::new(c.p(0.856, fy), size(px(2.5), px(12.0))), hsla(0.55, 0.2, 0.98, 0.55 * k)));
            }
            c.cloud(w, 0.857, 0.735, bw * 0.032, bh * 0.018, hsla(0.55, 0.2, 0.96, 0.28 * k));
            // Permukaan air fjord biru Nordik tenang + refleksi
            let sea_t = hsla(0.56, 0.48, if dark { 0.24 } else { 0.5 }, if dark { 0.38 * k } else { 0.2 });
            let sea_b = hsla(0.59, 0.5, if dark { 0.14 } else { 0.4 }, if dark { 0.46 * k } else { 0.22 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.73), size(px(bw), px(bh * 0.27))), vgrad(sea_t, sea_b)));
            c.water_shimmer(w, 0.85, 0.74, 0.95, 0.06, 11, hsla(0.54, 0.32, 0.92, 0.26 * k), 9050);
            c.water_shimmer(w, 0.14, 0.78, 0.96, 0.08, 10, hsla(0.02, 0.58, 0.62, 0.2 * k), 9051);
            // 3 rumah kayu merah khas Norwegia (rorbuer) di tepi air kiri bawah
            let ror_red = hsla(0.01, 0.68, if dark { 0.44 } else { 0.42 }, 0.74 * k);
            let ror_roof = hsla(0.6, 0.16, if dark { 0.18 } else { 0.24 }, 0.72 * k);
            let ror_trim = hsla(0.0, 0.0, 0.96, 0.66 * k);
            let ror_win = hsla(0.12, 0.9, 0.76, 0.68 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.762), size(px(bw * 0.195), px(bh * 0.012))), hsla(0.08, 0.3, 0.32, 0.62 * k)));
            for (idx, (rx, rw, rh)) in [(0.014f32, 0.048f32, 0.056f32), (0.068, 0.052, 0.064), (0.126, 0.046, 0.052)].into_iter().enumerate() {
                let top_y = 0.762 - rh;
                w.paint_quad(fill(Bounds::new(c.p(rx + 0.006, 0.768), size(px(2.5), px(bh * 0.032))), ror_roof));
                w.paint_quad(fill(Bounds::new(c.p(rx + rw - 0.009, 0.768), size(px(2.5), px(bh * 0.032))), ror_roof));
                w.paint_quad(fill(Bounds::new(c.p(rx, top_y), size(px(bw * rw), px(bh * rh))), ror_red));
                poly(w, &[c.p(rx - 0.006, top_y + 0.004), c.p(rx + rw * 0.5, top_y - 0.028), c.p(rx + rw + 0.006, top_y + 0.004)], ror_roof);
                let wx = rx + rw * 0.28;
                w.paint_quad(fill(Bounds::new(c.p(wx - 0.002, top_y + rh * 0.28 - 0.002), size(px(bw * rw * 0.44 + 4.0), px(bh * rh * 0.36 + 4.0))), ror_trim));
                w.paint_quad(fill(Bounds::new(c.p(wx, top_y + rh * 0.28), size(px(bw * rw * 0.44), px(bh * rh * 0.36))), ror_win));
                if idx == 1 {
                    c.glow(w, c.p(wx + rw * 0.2, top_y + rh * 0.46), 14.0, Hsla { a: 0.24 * k, ..ror_win });
                }
            }
            // Perahu kayu berlayar satu arah mulus melintasi perairan fjord
            let boat_x = c.wrap_x(0.80, -0.011, 0.08);
            let wood = hsla(0.07, 0.48, if dark { 0.38 } else { 0.36 }, 0.68 * k);
            let sail_c = hsla(0.1, 0.16, 0.96, 0.62 * k);
            c.sailboat(w, boat_x, 0.865, 11.0, -1.0, wood, sail_c, 0.8);
        }
        Scene::MaldivesLagoon => {
            // 7. Laguna Maladewa: laut biru pirus jernih, overwater bungalows bertiang & jembatan kayu, kelapa & 3 ikan tropis
            c.sky(w, hsla(0.55, 0.74, if dark { 0.24 } else { 0.66 }, if dark { 0.24 * k } else { 0.17 }), 0.56);
            c.sun_orb(w, 0.84, 0.13, m * 0.036, hsla(0.13, 0.94, if dark { 0.86 } else { 0.74 }, 0.46 * k));
            let cl = hsla(0.54, 0.2, if dark { 0.92 } else { 0.98 }, if dark { 0.2 * k } else { 0.19 });
            c.cloud_drift(w, 0.20, 0.11, 0.0035, bw * 0.090, bh * 0.032, cl);
            c.cloud_drift(w, 0.64, 0.14, 0.0030, bw * 0.080, bh * 0.028, cl);
            c.birds_flock(w, 3, 0.17, 0.014, 1.0, 5.4, hsla(0.55, 0.16, if dark { 0.92 } else { 0.34 }, 0.46 * k), 9066);
            // Laut bergradasi biru samudra → pirus kristal
            let deep = hsla(0.56, 0.74, if dark { 0.26 } else { 0.48 }, if dark { 0.34 * k } else { 0.18 });
            let turq = hsla(0.49, 0.78, if dark { 0.38 } else { 0.58 }, if dark { 0.38 * k } else { 0.2 });
            let shal = hsla(0.47, 0.72, if dark { 0.46 } else { 0.68 }, if dark { 0.32 * k } else { 0.18 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.6), size(px(bw), px(bh * 0.14))), vgrad(deep, turq)));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.74), size(px(bw), px(bh * 0.26))), vgrad(turq, shal)));
            c.wave(w, 0.73, 0.005, 10.0, 0.4, 0.0, hsla(0.48, 0.76, if dark { 0.5 } else { 0.72 }, 0.2 * k));
            c.water_shimmer(w, 0.82, 0.62, 0.9, 0.09, 14, hsla(0.13, 0.8, 0.94, 0.36 * k), 9060);
            c.water_shimmer(w, 0.18, 0.66, 0.88, 0.07, 10, hsla(0.47, 0.6, 0.94, 0.26 * k), 9061);
            // Pulau pasir mungil & pohon kelapa di sudut kiri & kanan
            let sand = hsla(0.12, 0.54, if dark { 0.74 } else { 0.84 }, if dark { 0.42 * k } else { 0.22 });
            c.hill(w, 0.0, 0.12, 0.16, sand);
            c.hill(w, 1.0, 0.12, 0.16, sand);
            let p_tr = hsla(0.08, 0.42, if dark { 0.36 } else { 0.4 }, 0.56 * k);
            let p_fr = hsla(0.35, 0.58, if dark { 0.32 } else { 0.36 }, 0.52 * k);
            c.palm(w, 0.015, 0.045, 0.28, p_tr, p_fr);
            c.palm(w, 0.985, -0.045, 0.26, p_tr, p_fr);
            // Vila kayu di atas air (overwater bungalows) + jembatan kayu di kiri & kanan
            let deck = hsla(0.08, 0.46, if dark { 0.42 } else { 0.48 }, 0.66 * k);
            let wall = hsla(0.1, 0.36, if dark { 0.68 } else { 0.78 }, 0.64 * k);
            let thatch = hsla(0.11, 0.52, if dark { 0.44 } else { 0.5 }, 0.72 * k);
            let win_c = hsla(0.12, 0.9, 0.78, 0.65 * k);
            // Jembatan kayu kiri & kanan
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.775), size(px(bw * 0.2), px(4.5))), deck));
            w.paint_quad(fill(Bounds::new(c.p(0.8, 0.775), size(px(bw * 0.2), px(4.5))), deck));
            for &(bx, by, sc) in &[(0.075f32, 0.745f32, 0.92f32), (0.165, 0.755, 1.04), (0.835, 0.755, 1.04), (0.925, 0.745, 0.92)] {
                let hw = 0.032 * sc;
                let hh = 0.034 * sc;
                for ox in [-hw * 0.75, 0.0, hw * 0.75] {
                    w.paint_quad(fill(Bounds::new(c.p(bx + ox - 0.002, by + hh), size(px(2.4), px(bh * 0.048))), deck));
                }
                w.paint_quad(fill(Bounds::new(c.p(bx - hw * 1.15, by + hh - 0.004), size(px(bw * hw * 2.3), px(4.0))), deck));
                w.paint_quad(fill(Bounds::new(c.p(bx - hw, by), size(px(bw * hw * 2.0), px(bh * hh))), wall));
                w.paint_quad(fill(Bounds::new(c.p(bx - hw * 0.36, by + hh * 0.28), size(px(bw * hw * 0.72), px(bh * hh * 0.52))), win_c));
                poly(w, &[c.p(bx - hw * 1.4, by + 0.006), c.p(bx, by - hh * 1.25), c.p(bx + hw * 1.4, by + 0.006)], vgrad(thatch, Hsla { l: thatch.l * 0.8, ..thatch }));
            }
            // 3 ikan tropis kecil berenang pelan di pita aman bawah
            for (idx, (x0, fy, spd, col)) in [
                (0.18f32, 0.895f32, 0.022f32, hsla(0.08, 0.92, 0.62, 0.62 * k)),
                (0.55, 0.935, -0.018, hsla(0.14, 0.92, 0.66, 0.58 * k)),
                (0.8, 0.885, -0.02, hsla(0.54, 0.88, 0.64, 0.58 * k)),
            ]
            .into_iter()
            .enumerate()
            {
                let fx = c.wrap_x(x0, spd, 0.06);
                let dir = if spd >= 0.0 { 1.0 } else { -1.0 };
                let py = fy + 0.006 * (secs * 1.6 + idx as f32 * 2.0).sin();
                let pt = c.p(fx, py);
                rot_ellipse(w, pt, 6.2, 3.0, 0.0, col);
                poly(w, &[point(pt.x - px(dir * 5.2), pt.y), point(pt.x - px(dir * 10.2), pt.y - px(3.2)), point(pt.x - px(dir * 10.2), pt.y + px(3.2))], col);
            }
        }
        Scene::AmalfiCoast => {
            // 8. Pesisir Amalfi: tebing karang penuh rumah pastel bertingkat, kubah majolica, cabang lemon kiri atas & payung pantai
            c.sky(w, hsla(0.56, 0.72, if dark { 0.24 } else { 0.64 }, if dark { 0.25 * k } else { 0.18 }), 0.6);
            c.sun_orb(w, 0.82, 0.14, m * 0.034, hsla(0.13, 0.92, if dark { 0.86 } else { 0.72 }, 0.44 * k));
            let cl = hsla(0.12, 0.22, if dark { 0.92 } else { 0.98 }, if dark { 0.2 * k } else { 0.18 });
            c.cloud_drift(w, 0.34, 0.12, 0.0030, bw * 0.090, bh * 0.032, cl);
            // Tebing karang curam di kiri & kanan
            let cliff = hsla(0.08, 0.28, if dark { 0.3 } else { 0.56 }, if dark { 0.44 * k } else { 0.22 });
            let cliff_s = hsla(0.07, 0.26, if dark { 0.22 } else { 0.46 }, if dark { 0.48 * k } else { 0.22 });
            poly(w, &[c.p(0.0, 0.36), c.p(0.14, 0.46), c.p(0.24, 0.78), c.p(0.0, 0.84)], vgrad(cliff, cliff_s));
            poly(w, &[c.p(1.0, 0.32), c.p(0.84, 0.42), c.p(0.76, 0.78), c.p(1.0, 0.84)], vgrad(cliff, cliff_s));
            // Rumah-rumah pastel bertingkat rapat di tebing kiri & kanan (kuning lemon, persik, terakota, krem)
            let pastels = [
                hsla(0.13, 0.74, if dark { 0.66 } else { 0.76 }, 0.72 * k),
                hsla(0.06, 0.72, if dark { 0.64 } else { 0.74 }, 0.72 * k),
                hsla(0.03, 0.62, if dark { 0.54 } else { 0.62 }, 0.72 * k),
                hsla(0.11, 0.36, if dark { 0.78 } else { 0.88 }, 0.72 * k),
                hsla(0.97, 0.58, if dark { 0.66 } else { 0.76 }, 0.72 * k),
            ];
            let roof_t = hsla(0.04, 0.66, if dark { 0.44 } else { 0.48 }, 0.72 * k);
            let win_d = hsla(0.58, 0.35, if dark { 0.2 } else { 0.32 }, 0.64 * k);
            let houses = [
                (0.015f32, 0.52f32, 0.046f32, 0.056f32, 0usize),
                (0.064, 0.55, 0.048, 0.052, 1),
                (0.115, 0.6, 0.044, 0.05, 3),
                (0.03, 0.61, 0.052, 0.058, 2),
                (0.086, 0.645, 0.046, 0.052, 4),
                (0.138, 0.68, 0.048, 0.05, 0),
                (0.935, 0.46, 0.05, 0.058, 3),
                (0.88, 0.5, 0.052, 0.056, 0),
                (0.825, 0.56, 0.048, 0.054, 1),
                (0.91, 0.58, 0.054, 0.058, 4),
                (0.85, 0.62, 0.05, 0.056, 2),
                (0.795, 0.67, 0.05, 0.052, 3),
            ];
            for (hx, hy, hw, hh, ci) in houses {
                w.paint_quad(fill(Bounds::new(c.p(hx, hy), size(px(bw * hw), px(bh * hh))), pastels[ci]).corner_radii(px(1.0)));
                w.paint_quad(fill(Bounds::new(c.p(hx - 0.003, hy - 0.006), size(px(bw * (hw + 0.006)), px(4.0))), roof_t));
                for r in 0..2u32 {
                    for col_i in 0..2u32 {
                        w.paint_quad(fill(
                            Bounds::new(c.p(hx + hw * (0.2 + col_i as f32 * 0.44), hy + hh * (0.2 + r as f32 * 0.42)), size(px(bw * hw * 0.16), px(bh * hh * 0.22))),
                            win_d,
                        ));
                    }
                }
            }
            // Kubah majolica kuning-hijau berkilau di tebing kanan
            let maj = hsla(0.14, 0.85, if dark { 0.64 } else { 0.6 }, 0.78 * k);
            let maj_g = hsla(0.37, 0.64, if dark { 0.46 } else { 0.44 }, 0.7 * k);
            ellipse(w, c.p(0.878, 0.465), bw * 0.024, bh * 0.028, vgrad(maj, maj_g));
            dot(w, c.p(0.878, 0.432), 2.5, maj);
            // Laut Mediterania berkilau & teluk kecil dengan 2 payung pantai garis-garis
            let med_t = hsla(0.56, 0.74, if dark { 0.28 } else { 0.5 }, if dark { 0.38 * k } else { 0.2 });
            let med_b = hsla(0.53, 0.7, if dark { 0.36 } else { 0.58 }, if dark { 0.42 * k } else { 0.2 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.78), size(px(bw), px(bh * 0.22))), vgrad(med_t, med_b)));
            c.wave(w, 0.86, 0.006, 9.0, 0.5, 0.0, hsla(0.51, 0.7, if dark { 0.44 } else { 0.66 }, 0.24 * k));
            c.water_shimmer(w, 0.8, 0.79, 0.95, 0.1, 12, hsla(0.13, 0.82, 0.94, 0.34 * k), 9070);
            let sand = hsla(0.11, 0.46, if dark { 0.68 } else { 0.8 }, if dark { 0.42 * k } else { 0.22 });
            c.hill(w, 0.12, 0.17, 0.11, sand);
            c.hill(w, 0.88, 0.17, 0.11, sand);
            for (ux, uy, col1) in [(0.11f32, 0.915f32, hsla(0.0, 0.82, 0.56, 0.76 * k)), (0.875, 0.915, hsla(0.56, 0.8, 0.54, 0.76 * k))] {
                w.paint_quad(fill(Bounds::new(c.p(ux, uy), size(px(1.8), px(bh * 0.045))), hsla(0.09, 0.3, 0.4, 0.64 * k)));
                poly(w, &[c.p(ux - 0.026, uy + 0.006), c.p(ux, uy - 0.016), c.p(ux + 0.026, uy + 0.006)], col1);
                poly(w, &[c.p(ux - 0.01, uy + 0.006), c.p(ux, uy - 0.016), c.p(ux + 0.01, uy + 0.006)], hsla(0.0, 0.0, 0.98, 0.74 * k));
            }
            // Cabang pohon lemon berbuah kuning cerah di sudut kiri atas
            let branch = hsla(0.08, 0.4, if dark { 0.3 } else { 0.34 }, 0.64 * k);
            let leaf = hsla(0.34, 0.6, if dark { 0.32 } else { 0.36 }, 0.64 * k);
            let lemon = hsla(0.14, 0.94, if dark { 0.62 } else { 0.58 }, 0.84 * k);
            let mut lpb = PathBuilder::stroke(px(3.2));
            lpb.move_to(c.p(0.0, 0.04));
            lpb.curve_to(c.p(0.18, 0.14), c.p(0.08, 0.05));
            lpb.move_to(c.p(0.07, 0.06));
            lpb.curve_to(c.p(0.13, 0.21), c.p(0.09, 0.14));
            if let Ok(path) = lpb.build() {
                w.paint_path(path, branch);
            }
            for (lx, ly, rot) in [(0.04f32, 0.04f32, 0.4f32), (0.09, 0.05, -0.5), (0.14, 0.09, 0.3), (0.17, 0.13, -0.4), (0.08, 0.14, 0.6), (0.12, 0.18, -0.3)] {
                rot_ellipse(w, c.p(lx, ly), 11.0, 5.0, rot, leaf);
            }
            for (lx, ly) in [(0.06f32, 0.085f32), (0.115, 0.11), (0.158, 0.16), (0.095, 0.195)] {
                let sw = 0.002 * (secs * 1.2 + lx * 20.0).sin();
                rot_ellipse(w, c.p(lx + sw, ly), 7.5, 5.4, 0.25, lemon);
                dot(w, point(c.p(lx + sw, ly).x - px(2.0), c.p(lx + sw, ly).y - px(1.5)), 1.6, hsla(0.15, 0.8, 0.9, 0.5 * k));
            }
            // Perahu layar kecil melintas pesisir & burung camar
            let sail_x = c.wrap_x(0.62, 0.009, 0.07);
            c.sailboat(
                w,
                sail_x,
                0.825,
                8.5,
                1.0,
                hsla(0.06, 0.52, if dark { 0.38 } else { 0.36 }, 0.68 * k),
                hsla(0.11, 0.22, 0.98, 0.68 * k),
                1.4,
            );
            let gull = hsla(0.56, 0.12, if dark { 0.92 } else { 0.36 }, 0.46 * k);
            c.birds_flock(w, 3, 0.19, 0.015, 1.0, 5.4, gull, 9075);
        }
        Scene::Dolomites => {
            // 9. Puncak Dolomites: langit senja enrosadira, menara kapur bergerigi merah-emas & ungu, kapel kayu Alpen & cemara
            c.sky(w, hsla(0.64, 0.42, if dark { 0.22 } else { 0.64 }, if dark { 0.24 * k } else { 0.17 }), 0.42);
            w.paint_quad(fill(
                Bounds::new(c.p(0.0, 0.24), size(px(bw), px(bh * 0.42))),
                vgrad(clear(hsla(0.95, 0.68, 0.72, 0.0)), hsla(0.96, 0.72, if dark { 0.56 } else { 0.76 }, if dark { 0.22 * k } else { 0.16 })),
            ));
            c.glow_ellipse(w, c.p(0.5, 0.52), bw * 0.52, bh * 0.14, hsla(0.04, 0.82, if dark { 0.66 } else { 0.76 }, if dark { 0.2 * k } else { 0.14 }));
            c.stars(w, 26, 0.26, 0.36, 9080);
            let cl = hsla(0.98, 0.62, if dark { 0.74 } else { 0.88 }, if dark { 0.2 * k } else { 0.17 });
            c.cloud_drift(w, 0.24, 0.15, 0.0028, bw * 0.100, bh * 0.026, cl);
            c.cloud_drift(w, 0.70, 0.12, 0.0022, bw * 0.090, bh * 0.024, cl);
            // Menara batu kapur bergerigi dramatis (enrosadira: sisi terang merah muda-emas + sisi bayangan ungu-biru)
            let dol_lit = hsla(0.02, 0.68, if dark { 0.62 } else { 0.66 }, if dark { 0.54 * k } else { 0.24 });
            let dol_mid = hsla(0.95, 0.46, if dark { 0.42 } else { 0.54 }, if dark { 0.52 * k } else { 0.22 });
            let dol_sh = hsla(0.68, 0.38, if dark { 0.26 } else { 0.46 }, if dark { 0.52 * k } else { 0.22 });
            // Menara kiri
            poly(
                w,
                &[c.p(0.0, 0.78), c.p(0.0, 0.44), c.p(0.05, 0.32), c.p(0.09, 0.43), c.p(0.14, 0.26), c.p(0.185, 0.46), c.p(0.24, 0.78)],
                vgrad(dol_lit, dol_mid),
            );
            poly(w, &[c.p(0.14, 0.26), c.p(0.155, 0.52), c.p(0.24, 0.78), c.p(0.185, 0.46)], vgrad(dol_sh, clear(dol_sh)));
            // Tiga menara Tre Cime / Seceda di kanan
            poly(
                w,
                &[c.p(0.73, 0.78), c.p(0.79, 0.42), c.p(0.825, 0.24), c.p(0.855, 0.4), c.p(0.895, 0.2), c.p(0.93, 0.38), c.p(0.965, 0.28), c.p(1.0, 0.44), c.p(1.0, 0.78)],
                vgrad(dol_lit, dol_mid),
            );
            poly(w, &[c.p(0.895, 0.2), c.p(0.905, 0.48), c.p(0.95, 0.78), c.p(0.93, 0.38)], vgrad(dol_sh, clear(dol_sh)));
            poly(w, &[c.p(0.825, 0.24), c.p(0.835, 0.5), c.p(0.875, 0.78), c.p(0.855, 0.4)], vgrad(dol_sh, clear(dol_sh)));
            // Guratan tebing kapur vertikal halus dalam 1 stroke
            let mut crag = PathBuilder::stroke(px(1.1));
            for (x0, y0, y1) in [(0.055f32, 0.36f32, 0.64f32), (0.135, 0.31, 0.66), (0.822, 0.29, 0.66), (0.892, 0.25, 0.68), (0.962, 0.33, 0.66)] {
                crag.move_to(c.p(x0, y0));
                crag.line_to(c.p(x0 - 0.006, y1));
            }
            if let Ok(path) = crag.build() {
                w.paint_path(path, hsla(0.06, 0.75, 0.88, 0.26 * k));
            }
            // Padang rumput Alpen hijau & deretan cemara + kapel kayu Alpen beratap runcing di kiri bawah
            let grass = hsla(0.34, 0.44, if dark { 0.22 } else { 0.42 }, if dark { 0.48 * k } else { 0.22 });
            c.hill(w, 0.14, 0.32, 0.26, grass);
            c.hill(w, 0.86, 0.32, 0.25, grass);
            let pine_c = hsla(0.42, 0.42, if dark { 0.18 } else { 0.3 }, 0.52 * k);
            for fx in [0.02f32, 0.06, 0.205, 0.79, 0.84, 0.89, 0.94, 0.98] {
                c.pine_detailed(w, fx, 0.21 + rnd((fx * 100.0) as u32, 9081) * 0.08, pine_c, None);
            }
            // Kapel kayu Alpen (Santa Maddalena / Val di Funes) di lereng kiri bawah
            let ch_w = hsla(0.08, 0.24, if dark { 0.78 } else { 0.88 }, 0.68 * k);
            let ch_r = hsla(0.02, 0.46, if dark { 0.32 } else { 0.36 }, 0.72 * k);
            let ch_win = hsla(0.11, 0.92, 0.74, 0.72 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.108, 0.765), size(px(bw * 0.044), px(bh * 0.042))), ch_w));
            poly(w, &[c.p(0.102, 0.768), c.p(0.13, 0.74), c.p(0.158, 0.768)], ch_r);
            w.paint_quad(fill(Bounds::new(c.p(0.144, 0.722), size(px(bw * 0.015), px(bh * 0.085))), ch_w));
            poly(w, &[c.p(0.141, 0.724), c.p(0.1515, 0.678), c.p(0.162, 0.724)], ch_r);
            w.paint_quad(fill(Bounds::new(c.p(0.123, 0.778), size(px(bw * 0.009), px(bh * 0.015))), ch_win));
            c.glow(w, c.p(0.128, 0.786), 11.0, Hsla { a: 0.24 * k, ..ch_win });
            c.ground(w, hsla(0.36, 0.4, if dark { 0.16 } else { 0.36 }, if dark { 0.24 * k } else { 0.16 }), 0.12);
            c.mist_band(w, 0.78, 0.009, 0.065, 0.09, hsla(0.96, 0.30, 0.94, if dark { 0.13 * k } else { 0.15 }), 1.2);
            c.birds_flock(w, 2, 0.16, 0.013, 1.0, 7.6, hsla(0.66, 0.24, if dark { 0.86 } else { 0.28 }, 0.48 * k), 9085);
            c.rising(w, 16, 0.012, 0.018, 0.8, 1.3, hsla(0.08, 0.85, 0.82, 0.36 * k), 9087);
        }
        Scene::TeaPlantation => {
            // 10. Kebun Teh Pagi: langit fajar hijau-emas, 6 lapis bukit teh dengan garis lengkung barisan semak rapi, kabut & pohon pelindung
            c.sky(w, hsla(0.16, 0.62, if dark { 0.24 } else { 0.72 }, if dark { 0.24 * k } else { 0.18 }), 0.62);
            c.sun_orb(w, 0.16, 0.18, m * 0.04, hsla(0.13, 0.94, if dark { 0.84 } else { 0.74 }, 0.48 * k));
            c.rays(w, 0.08, 3, 0.095, hsla(0.14, 0.82, if dark { 0.86 } else { 0.94 }, 0.065 * k));
            // 6 lapis bukit kebun teh hijau zamrud (3 kiri, 3 kanan)
            let t1 = hsla(0.36, 0.5, if dark { 0.32 } else { 0.58 }, if dark { 0.28 * k } else { 0.16 });
            let t2 = hsla(0.35, 0.56, if dark { 0.28 } else { 0.5 }, if dark { 0.38 * k } else { 0.19 });
            let t3 = hsla(0.34, 0.6, if dark { 0.23 } else { 0.42 }, if dark { 0.48 * k } else { 0.22 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.58), (0.14, 0.5), (0.28, 0.66), (0.48, 0.78), (0.72, 0.65), (0.87, 0.49), (1.0, 0.57)],
                t1,
                clear(t1),
            );
            c.hill(w, 0.14, 0.3, 0.36, t2);
            c.hill(w, 0.86, 0.3, 0.36, t2);
            c.hill(w, 0.08, 0.24, 0.24, t3);
            c.hill(w, 0.92, 0.24, 0.24, t3);
            // Garis-garis lengkung barisan semak teh rapi dalam 1 stroke!
            let row_hi = hsla(0.28, 0.66, if dark { 0.5 } else { 0.66 }, 0.34 * k);
            let mut rpb = PathBuilder::stroke(px(1.8));
            for i in 0..8u32 {
                let y0 = 0.67 + i as f32 * 0.04;
                rpb.move_to(c.p(0.0, y0));
                rpb.curve_to(c.p(0.28, y0 + 0.075), c.p(0.13, y0 - 0.032));
                rpb.move_to(c.p(1.0, y0));
                rpb.curve_to(c.p(0.72, y0 + 0.075), c.p(0.87, y0 - 0.032));
            }
            if let Ok(path) = rpb.build() {
                w.paint_path(path, row_hi);
            }
            // 2 lapis kabut pagi lembut di lembah
            c.mist_band(w, 0.68, 0.011, 0.085, 0.08, hsla(0.18, 0.24, 0.96, if dark { 0.16 * k } else { 0.17 }), 0.4);
            c.mist_band(w, 0.79, 0.012, 0.08, 0.13, hsla(0.24, 0.2, 0.96, if dark { 0.14 * k } else { 0.16 }), 2.8);
            // Pohon pelindung tinggi di tepi kanan
            let tr_c = hsla(0.08, 0.36, if dark { 0.28 } else { 0.34 }, 0.56 * k);
            let cn_c = hsla(0.32, 0.52, if dark { 0.3 } else { 0.38 }, 0.48 * k);
            c.tree(w, 0.91, 0.36, tr_c, cn_c, 9090);
            c.tree(w, 0.07, 0.24, tr_c, Hsla { a: cn_c.a * 0.85, ..cn_c }, 9091);
            // 4 burung pagi terbang
            let bc = hsla(0.36, 0.24, if dark { 0.86 } else { 0.32 }, 0.42 * k);
            for i in 0..4u32 {
                let bx = (0.12 + i as f32 * 0.2 + secs * 0.016) % 1.06 - 0.03;
                let by = 0.14 + (i % 2) as f32 * 0.036 + 0.008 * (secs * 1.4 + i as f32).sin();
                c.bird(w, bx, by, 4.8 + (i % 2) as f32, 0.32 + 0.35 * (secs * 3.0 + i as f32 * 1.3).sin(), bc);
            }
        }
        Scene::PineValley => {
            // 11. Lembah Pinus Tenang: 4 lapis punggungan berhutan pinus (perspektif atmosferik), kabut lembah, sungai perak & 2 elang
            c.sky(w, hsla(0.57, 0.54, if dark { 0.22 } else { 0.66 }, if dark { 0.24 * k } else { 0.18 }), 0.64);
            c.sun_orb(w, 0.18, 0.14, m * 0.032, hsla(0.13, 0.85, if dark { 0.86 } else { 0.74 }, 0.4 * k));
            let cl = hsla(0.56, 0.2, if dark { 0.9 } else { 0.98 }, if dark { 0.2 * k } else { 0.18 });
            c.cloud_drift(w, 0.38, 0.12, 0.0030, bw * 0.095, bh * 0.034, cl);
            c.cloud_drift(w, 0.78, 0.15, 0.0025, bw * 0.080, bh * 0.028, cl);
            // 4 lapis perspektif atmosferik: biru pudar → hijau-biru → hijau hutan → pinus tajam dekat
            let l1 = hsla(0.58, 0.32, if dark { 0.36 } else { 0.66 }, if dark { 0.22 * k } else { 0.15 });
            let l2 = hsla(0.5, 0.34, if dark { 0.3 } else { 0.54 }, if dark { 0.3 * k } else { 0.18 });
            let l3 = hsla(0.44, 0.4, if dark { 0.25 } else { 0.42 }, if dark { 0.38 * k } else { 0.2 });
            let l4 = hsla(0.4, 0.46, if dark { 0.19 } else { 0.32 }, 0.52 * k);
            let dew = Some(hsla(0.48, 0.28, if dark { 0.72 } else { 0.86 }, 0.2 * k));
            c.mountain_ridge(
                w,
                &[(0.0, 0.54), (0.12, 0.42), (0.26, 0.58), (0.5, 0.7), (0.74, 0.58), (0.88, 0.4), (1.0, 0.52)],
                l1,
                clear(l1),
            );
            c.mountain_ridge(
                w,
                &[(0.0, 0.64), (0.1, 0.52), (0.24, 0.68), (0.48, 0.78), (0.76, 0.66), (0.9, 0.5), (1.0, 0.62)],
                l2,
                clear(l2),
            );
            c.mist_band(w, 0.69, 0.01, 0.08, 0.08, hsla(0.55, 0.22, 0.96, if dark { 0.15 * k } else { 0.16 }), 0.6);
            c.mountain_ridge(
                w,
                &[(0.0, 0.74), (0.12, 0.64), (0.24, 0.78), (0.5, 0.86), (0.76, 0.78), (0.88, 0.64), (1.0, 0.74)],
                l3,
                clear(l3),
            );
            // Pohon pinus lapis 3 & lapis 4 di tepi kiri & kanan
            for fx in [0.02f32, 0.065, 0.115, 0.165, 0.835, 0.885, 0.935, 0.98] {
                c.pine_detailed(w, fx, 0.28 + rnd((fx * 100.0) as u32, 9100) * 0.1, l3, None);
            }
            c.mist_band(w, 0.8, 0.012, 0.08, 0.13, hsla(0.52, 0.18, 0.96, if dark { 0.14 * k } else { 0.15 }), 2.9);
            for fx in [0.03f32, 0.085, 0.14, 0.86, 0.915, 0.97] {
                c.pine_detailed(w, fx, 0.21 + rnd((fx * 100.0) as u32, 9101) * 0.08, l4, dew);
            }
            // Sungai kecil berkilau di dasar lembah
            let riv = hsla(0.55, 0.52, if dark { 0.5 } else { 0.68 }, if dark { 0.26 * k } else { 0.18 });
            poly(w, &[c.p(0.46, 0.86), c.p(0.54, 0.86), c.p(0.64, 1.0), c.p(0.36, 1.0)], vgrad(clear(riv), riv));
            c.water_shimmer(w, 0.5, 0.89, 0.99, 0.09, 8, hsla(0.54, 0.35, 0.94, 0.28 * k), 9102);
            // 2 elang melayang lambat di langit atas
            let eagle = hsla(0.08, 0.26, if dark { 0.82 } else { 0.28 }, 0.5 * k);
            for (i, (cx, cy, rad)) in [(0.34f32, 0.14f32, 0.045f32), (0.68, 0.17, 0.04)].into_iter().enumerate() {
                let ex = cx + rad * (secs * 0.22 + i as f32 * 2.4).cos();
                let ey = cy + rad * 0.32 * (secs * 0.22 + i as f32 * 2.4).sin();
                c.bird(w, ex, ey, 8.2, 0.22 + 0.18 * (secs * 1.3 + i as f32).sin(), eagle);
            }
        }
        Scene::HiddenCove => {
            // 12. Teluk Pantai Tersembunyi: 2 tebing karang bersulur hijau & pakis, 3 lapis ombak zamrud berbusa, pasir putih & bintang laut
            c.sky(w, hsla(0.54, 0.72, if dark { 0.24 } else { 0.66 }, if dark { 0.24 * k } else { 0.17 }), 0.58);
            c.sun_orb(w, 0.76, 0.14, m * 0.032, hsla(0.13, 0.92, if dark { 0.86 } else { 0.74 }, 0.42 * k));
            let cl = hsla(0.53, 0.18, if dark { 0.92 } else { 0.98 }, if dark { 0.2 * k } else { 0.18 });
            c.cloud_drift(w, 0.28, 0.12, 0.0032, bw * 0.088, bh * 0.032, cl);
            c.birds_flock(w, 3, 0.16, 0.014, 1.0, 5.4, hsla(0.54, 0.14, if dark { 0.92 } else { 0.34 }, 0.46 * k), 9114);
            // Laut zamrud jernih 3 lapis ombak + buih putih
            let sea1 = hsla(0.52, 0.74, if dark { 0.28 } else { 0.5 }, if dark { 0.34 * k } else { 0.18 });
            let sea2 = hsla(0.48, 0.76, if dark { 0.38 } else { 0.58 }, if dark { 0.36 * k } else { 0.19 });
            let sea3 = hsla(0.46, 0.72, if dark { 0.46 } else { 0.68 }, if dark { 0.32 * k } else { 0.18 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.64), size(px(bw), px(bh * 0.22))), vgrad(sea1, sea2)));
            c.wave(w, 0.74, 0.007, 8.0, 0.55, 0.0, sea2);
            c.wave(w, 0.81, 0.006, 9.0, 0.68, 2.0, sea3);
            c.water_shimmer(w, 0.74, 0.65, 0.82, 0.1, 11, hsla(0.47, 0.55, 0.94, 0.3 * k), 9110);
            // Pantai pasir putih-krem melengkung di bawah + garis buih putih lembut
            let sand = hsla(0.12, 0.48, if dark { 0.72 } else { 0.84 }, if dark { 0.4 * k } else { 0.21 });
            c.hill(w, 0.5, 0.66, 0.16, sand);
            let foam_shift = 0.006 * (secs * 0.85).sin();
            let mut foam = PathBuilder::stroke(px(2.4));
            for s in 0..=36u32 {
                let fx = s as f32 / 36.0;
                let fy = 0.875 + 0.024 * ((fx - 0.5) * PI).cos() + foam_shift + 0.003 * (fx * 18.0 + secs).sin();
                if s == 0 {
                    foam.move_to(c.p(fx, fy));
                } else {
                    foam.line_to(c.p(fx, fy));
                }
            }
            if let Ok(path) = foam.build() {
                w.paint_path(path, hsla(0.5, 0.2, 0.98, 0.52 * k));
            }
            // 2 dinding tebing karang melengkung membingkai kiri & kanan
            let rock = hsla(0.09, 0.26, if dark { 0.3 } else { 0.54 }, if dark { 0.52 * k } else { 0.24 });
            let rock_d = hsla(0.08, 0.24, if dark { 0.2 } else { 0.42 }, if dark { 0.54 * k } else { 0.24 });
            poly(
                w,
                &[c.p(0.0, 0.22), c.p(0.12, 0.28), c.p(0.2, 0.48), c.p(0.18, 0.74), c.p(0.23, 0.9), c.p(0.0, 0.96)],
                vgrad(rock, rock_d),
            );
            poly(
                w,
                &[c.p(1.0, 0.2), c.p(0.88, 0.26), c.p(0.8, 0.48), c.p(0.82, 0.74), c.p(0.77, 0.9), c.p(1.0, 0.96)],
                vgrad(rock, rock_d),
            );
            // Sulur tanaman hijau menjuntai & pakis di tebing kiri & kanan
            let vine_c = hsla(0.35, 0.54, if dark { 0.34 } else { 0.36 }, 0.56 * k);
            let mut vpb = PathBuilder::stroke(px(1.8));
            for (i, (vx, vy, len)) in [(0.06f32, 0.24f32, 0.2f32), (0.13, 0.3, 0.16), (0.87, 0.28, 0.17), (0.94, 0.22, 0.22)].into_iter().enumerate() {
                let sw = 0.007 * (secs * 0.8 + i as f32).sin();
                vpb.move_to(c.p(vx, vy));
                vpb.curve_to(c.p(vx + sw, vy + len), c.p(vx - 0.012 + sw * 0.5, vy + len * 0.5));
                for j in 1..=4 {
                    let t = j as f32 / 5.0;
                    rot_ellipse(w, c.p(vx + sw * t, vy + len * t), 5.0, 2.4, if j % 2 == 0 { 0.5 } else { -0.5 }, vine_c);
                }
            }
            if let Ok(path) = vpb.build() {
                w.paint_path(path, vine_c);
            }
            c.fern(w, 0.02, 0.26, 1.0, 0.1, vine_c, 0.4);
            c.fern(w, 0.98, 0.24, -1.0, 0.1, vine_c, 2.1);
            c.fern(w, 0.03, 0.95, 1.0, 0.09, vine_c, 1.2);
            c.fern(w, 0.97, 0.95, -1.0, 0.09, vine_c, 3.0);
            // 2 bintang laut pink & 3 kerang mungil di pasir bawah
            let star_c = hsla(0.96, 0.78, if dark { 0.68 } else { 0.62 }, 0.72 * k);
            star_poly(w, c.p(0.145, 0.945), 8.2, 3.4, 5, 0.2, star_c);
            star_poly(w, c.p(0.865, 0.955), 6.8, 2.8, 5, 0.8, star_c);
            let shell = hsla(0.09, 0.32, 0.92, 0.62 * k);
            for (sx, sy) in [(0.21f32, 0.965f32), (0.79, 0.962), (0.915, 0.94)] {
                rot_ellipse(w, c.p(sx, sy), 4.2, 2.8, 0.3, shell);
            }
            // 2 siluet ikan kecil meluncur di air dangkal & 2 kupu-kupu pantai
            let fish_c = hsla(0.50, 0.56, if dark { 0.20 } else { 0.36 }, 0.44 * k);
            for (idx, (x0, fy, spd)) in [(0.34f32, 0.78f32, 0.018f32), (0.64, 0.82, -0.016)].into_iter().enumerate() {
                let fx = c.wrap_x(x0, spd, 0.06);
                let dir = if spd >= 0.0 { 1.0 } else { -1.0 };
                let py = fy + 0.005 * (secs * 1.4 + idx as f32 * 2.1).sin();
                let pt = c.p(fx, py);
                ellipse(w, pt, 5.6, 2.4, fish_c);
                poly(w, &[point(pt.x - px(dir * 4.8), pt.y), point(pt.x - px(dir * 9.0), pt.y - px(2.6)), point(pt.x - px(dir * 9.0), pt.y + px(2.6))], fish_c);
            }
            c.butterfly_small(w, 0.13 + 0.016 * (secs * 0.7).sin(), 0.72 + 0.012 * (secs * 1.1).cos(), 4.4, 0.5, hsla(0.14, 0.88, 0.74, 0.64 * k));
            c.butterfly_small(w, 0.87 + 0.015 * (secs * 0.65 + 1.8).cos(), 0.70 + 0.011 * (secs * 1.0).sin(), 4.2, 2.3, hsla(0.52, 0.72, 0.84, 0.60 * k));
        }
        Scene::CoralAtoll => {
            // 13. Atol Karang Tropis: cincin pulau pasir + kelapa, laguna pirus bening berbayangan terumbu & 2 pari manta
            c.sky(w, hsla(0.56, 0.76, if dark { 0.24 } else { 0.64 }, if dark { 0.24 * k } else { 0.17 }), 0.54);
            c.sun_orb(w, 0.16, 0.14, m * 0.034, hsla(0.13, 0.94, if dark { 0.86 } else { 0.74 }, 0.44 * k));
            let cl = hsla(0.55, 0.18, if dark { 0.92 } else { 0.98 }, if dark { 0.2 * k } else { 0.18 });
            c.cloud_drift(w, 0.36, 0.12, 0.0030, bw * 0.095, bh * 0.032, cl);
            c.cloud_drift(w, 0.78, 0.15, 0.0028, bw * 0.080, bh * 0.028, cl);
            // Gradasi samudra → laguna biru muda super bening
            let ocean = hsla(0.58, 0.76, if dark { 0.22 } else { 0.44 }, if dark { 0.34 * k } else { 0.18 });
            let lag1 = hsla(0.51, 0.78, if dark { 0.36 } else { 0.56 }, if dark { 0.36 * k } else { 0.19 });
            let lag2 = hsla(0.47, 0.74, if dark { 0.46 } else { 0.68 }, if dark { 0.34 * k } else { 0.18 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.56), size(px(bw), px(bh * 0.12))), vgrad(ocean, lag1)));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.68), size(px(bw), px(bh * 0.32))), vgrad(lag1, lag2)));
            // Bayangan terumbu karang samar di dasar laguna kiri & kanan
            let reef_sh = hsla(0.54, 0.48, if dark { 0.22 } else { 0.4 }, if dark { 0.24 * k } else { 0.13 });
            let reef_co = hsla(0.88, 0.36, if dark { 0.34 } else { 0.5 }, if dark { 0.18 * k } else { 0.1 });
            for (rx, ry, a, b, alt) in [
                (0.11f32, 0.82f32, 0.085f32, 0.032f32, false),
                (0.18, 0.88, 0.06, 0.024, true),
                (0.84, 0.84, 0.08, 0.03, false),
                (0.91, 0.9, 0.065, 0.026, true),
            ] {
                rot_ellipse(w, c.p(rx, ry), bw * a, bh * b, 0.2, if alt { reef_co } else { reef_sh });
            }
            // Ombak lembut berbusa putih + water shimmer
            c.wave(w, 0.675, 0.004, 10.0, 0.42, 0.0, hsla(0.49, 0.6, 0.94, 0.24 * k));
            c.water_shimmer(w, 0.18, 0.58, 0.86, 0.08, 12, hsla(0.13, 0.78, 0.94, 0.34 * k), 9120);
            c.water_shimmer(w, 0.8, 0.62, 0.88, 0.08, 10, hsla(0.48, 0.5, 0.94, 0.26 * k), 9121);
            // Cincin pulau pasir putih melengkung & pohon kelapa di sudut kiri & kanan
            let sand = hsla(0.12, 0.52, if dark { 0.76 } else { 0.86 }, if dark { 0.44 * k } else { 0.22 });
            c.hill(w, 0.04, 0.17, 0.14, sand);
            c.hill(w, 0.96, 0.17, 0.14, sand);
            let tr = hsla(0.08, 0.42, if dark { 0.36 } else { 0.4 }, 0.58 * k);
            let fr = hsla(0.35, 0.6, if dark { 0.32 } else { 0.36 }, 0.54 * k);
            c.palm(w, 0.03, 0.055, 0.29, tr, fr);
            c.palm(w, 0.095, 0.035, 0.21, tr, fr);
            c.palm(w, 0.965, -0.05, 0.28, tr, fr);
            // 2 siluet ikan pari manta kecil meluncur satu arah searah hadapnya (tak pernah mundur!)
            let manta = hsla(0.58, 0.46, if dark { 0.16 } else { 0.3 }, 0.42 * k);
            for (idx, (mx0, my0, dir, sc, spd)) in [(0.16f32, 0.78f32, 1.0f32, 1.0f32, 0.013f32), (0.82, 0.74, -1.0, 0.86, -0.011)].into_iter().enumerate() {
                let mx = c.wrap_x(mx0, spd, 0.12);
                let my = my0 + 0.012 * (secs * 0.35 + idx as f32).cos();
                let flap = 3.5 * (secs * 1.4 + idx as f32 * 1.5).sin();
                let pt = c.p(mx, my);
                poly(
                    w,
                    &[
                        point(pt.x + px(dir * 13.0 * sc), pt.y),
                        point(pt.x + px(dir * 1.0 * sc), pt.y - px((15.0 + flap) * sc)),
                        point(pt.x - px(dir * 9.0 * sc), pt.y - px(2.0 * sc)),
                        point(pt.x - px(dir * 13.0 * sc), pt.y),
                        point(pt.x - px(dir * 9.0 * sc), pt.y + px(2.0 * sc)),
                        point(pt.x + px(dir * 1.0 * sc), pt.y + px((15.0 + flap) * sc)),
                    ],
                    manta,
                );
                let mut tail = PathBuilder::stroke(px(1.3 * sc));
                tail.move_to(point(pt.x - px(dir * 12.0 * sc), pt.y));
                tail.curve_to(point(pt.x - px(dir * 29.0 * sc), pt.y + px(2.5 * sc)), point(pt.x - px(dir * 20.0 * sc), pt.y - px(2.0 * sc)));
                if let Ok(path) = tail.build() {
                    w.paint_path(path, manta);
                }
            }
        }
        Scene::SunsetPier => {
            // 14. Dermaga Senja Tenang: langit pastel lavender-persik-emas, dermaga kayu bertiang & 2 lentera hangat, laut berpantul & camar
            c.sky(w, hsla(0.75, 0.44, if dark { 0.24 } else { 0.66 }, if dark { 0.26 * k } else { 0.17 }), 0.44);
            w.paint_quad(fill(
                Bounds::new(c.p(0.0, 0.22), size(px(bw), px(bh * 0.46))),
                agrad(180.0, clear(hsla(0.05, 0.8, 0.72, 0.0)), hsla(0.07, 0.84, if dark { 0.54 } else { 0.72 }, if dark { 0.24 * k } else { 0.17 })),
            ));
            c.glow_ellipse(w, c.p(0.5, 0.66), bw * 0.46, bh * 0.13, hsla(0.09, 0.9, if dark { 0.68 } else { 0.76 }, if dark { 0.28 * k } else { 0.18 }));
            let sp_cl = hsla(0.06, 0.65, if dark { 0.66 } else { 0.82 }, if dark { 0.18 * k } else { 0.16 });
            c.cloud_drift(w, 0.24, 0.14, 0.0034, bw * 0.10, bh * 0.026, sp_cl);
            c.cloud_drift(w, 0.72, 0.11, 0.0028, bw * 0.09, bh * 0.024, sp_cl);
            c.sun_orb(w, 0.5, 0.635, m * 0.044, hsla(0.1, 0.95, if dark { 0.8 } else { 0.72 }, 0.46 * k));
            // Permukaan laut senja berombak halus & jalur pantulan matahari
            let sea_t = hsla(0.78, 0.36, if dark { 0.24 } else { 0.52 }, if dark { 0.38 * k } else { 0.19 });
            let sea_b = hsla(0.72, 0.4, if dark { 0.16 } else { 0.42 }, if dark { 0.46 * k } else { 0.21 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.66), size(px(bw), px(bh * 0.34))), vgrad(sea_t, sea_b)));
            c.wave(w, 0.74, 0.004, 8.0, 0.35, 0.0, hsla(0.04, 0.55, if dark { 0.36 } else { 0.6 }, 0.18 * k));
            c.wave(w, 0.84, 0.005, 7.0, 0.45, 2.0, hsla(0.76, 0.38, if dark { 0.22 } else { 0.48 }, 0.24 * k));
            c.water_shimmer(w, 0.5, 0.67, 0.97, 0.085, 16, hsla(0.1, 0.92, 0.82, 0.38 * k), 9130);
            // Perahu layar jauh meluncur tenang di cakrawala senja
            let sb_x = c.wrap_x(0.72, -0.007, 0.06);
            c.sailboat(
                w,
                sb_x,
                0.695,
                7.2,
                -1.0,
                hsla(0.74, 0.32, if dark { 0.18 } else { 0.30 }, 0.66 * k),
                hsla(0.09, 0.48, if dark { 0.82 } else { 0.88 }, 0.56 * k),
                1.1,
            );
            // Dermaga kayu rinci di tepi kiri bawah & tepi kanan bawah lengkap pagar + 2 lentera hangat
            let wood = hsla(0.06, 0.34, if dark { 0.22 } else { 0.32 }, 0.72 * k);
            let wood_hi = hsla(0.08, 0.42, if dark { 0.38 } else { 0.44 }, 0.64 * k);
            let lnt = hsla(0.11, 0.94, 0.76, 0.78 * k);
            // Dermaga kiri
            for i in 0..5u32 {
                let px_p = 0.02 + i as f32 * 0.044;
                w.paint_quad(fill(Bounds::new(c.p(px_p, 0.745), size(px(4.5), px(bh * 0.22))), vgrad(wood, clear(wood))));
            }
            poly(w, &[c.p(0.0, 0.79), c.p(0.21, 0.758), c.p(0.21, 0.778), c.p(0.0, 0.845)], hgrad(wood_hi, wood));
            let mut rail = PathBuilder::stroke(px(2.0));
            rail.move_to(c.p(0.0, 0.752));
            rail.line_to(c.p(0.205, 0.736));
            rail.move_to(c.p(0.0, 0.77));
            rail.line_to(c.p(0.205, 0.748));
            // Dermaga kanan
            for i in 0..4u32 {
                let px_p = 0.845 + i as f32 * 0.045;
                w.paint_quad(fill(Bounds::new(c.p(px_p, 0.755), size(px(4.2), px(bh * 0.2))), vgrad(wood, clear(wood))));
            }
            poly(w, &[c.p(1.0, 0.8), c.p(0.835, 0.768), c.p(0.835, 0.786), c.p(1.0, 0.848)], hgrad(wood, wood_hi));
            rail.move_to(c.p(1.0, 0.762));
            rail.line_to(c.p(0.84, 0.746));
            if let Ok(path) = rail.build() {
                w.paint_path(path, wood_hi);
            }
            // 2 lentera dermaga menyala hangat & pantulannya di air
            for (lx, ly) in [(0.198f32, 0.718f32), (0.848, 0.728)] {
                let pulse = 0.88 + 0.12 * (secs * 1.4 + lx * 10.0).sin();
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.002, ly + 0.01), size(px(3.0), px(bh * 0.036))), wood));
                c.glow(w, c.p(lx, ly), 22.0 * pulse, Hsla { a: 0.34 * pulse * k, ..lnt });
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.005, ly - 0.009), size(px(bw * 0.01), px(bh * 0.018))), lnt).corner_radii(px(2.5)));
                c.water_shimmer(w, lx, 0.82, 0.96, 0.022, 6, Hsla { a: 0.28 * pulse * k, ..lnt }, 9131);
            }
            // 3 burung camar pulang melintas mulus
            let gull = hsla(0.75, 0.24, if dark { 0.82 } else { 0.32 }, 0.44 * k);
            c.birds_flock(w, 3, 0.17, 0.013, 1.0, 5.4, gull, 9134);
        }
        Scene::CliffOcean => {
            // 15. Tebing Samudra: langit biru berangin, 2 tebing strata bertopi rumput & bunga liar, samudra biru berombak & 4 camar
            c.sky(w, hsla(0.58, 0.64, if dark { 0.23 } else { 0.62 }, if dark { 0.26 * k } else { 0.18 }), 0.62);
            c.sun_orb(w, 0.82, 0.13, m * 0.03, hsla(0.13, 0.86, if dark { 0.88 } else { 0.76 }, 0.38 * k));
            let cl = hsla(0.57, 0.18, if dark { 0.9 } else { 0.98 }, if dark { 0.22 * k } else { 0.2 });
            c.cloud_drift(w, 0.14, 0.11, 0.0065, bw * 0.10, bh * 0.034, cl);
            c.cloud_drift(w, 0.50, 0.08, 0.0055, bw * 0.11, bh * 0.036, cl);
            c.cloud_drift(w, 0.82, 0.16, 0.0060, bw * 0.09, bh * 0.030, cl);
            // Samudra biru dalam jauh di bawah + garis buih putih di kaki tebing
            let sea_t = hsla(0.59, 0.68, if dark { 0.22 } else { 0.44 }, if dark { 0.38 * k } else { 0.19 });
            let sea_b = hsla(0.61, 0.66, if dark { 0.14 } else { 0.36 }, if dark { 0.48 * k } else { 0.21 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.64), size(px(bw), px(bh * 0.36))), vgrad(sea_t, sea_b)));
            c.wave(w, 0.74, 0.007, 9.0, 0.75, 0.0, hsla(0.58, 0.62, if dark { 0.32 } else { 0.52 }, 0.24 * k));
            c.wave(w, 0.85, 0.008, 8.0, 0.9, 1.8, hsla(0.6, 0.6, if dark { 0.24 } else { 0.44 }, 0.28 * k));
            c.water_shimmer(w, 0.62, 0.66, 0.94, 0.14, 12, hsla(0.56, 0.38, 0.92, 0.26 * k), 9140);
            // Buih putih di kaki tebing kiri & kanan
            let foam = hsla(0.56, 0.2, 0.97, 0.46 * k);
            let fw = 0.01 * (secs * 1.4).sin();
            ellipse(w, c.p(0.19 + fw, 0.93), bw * 0.055, bh * 0.015, foam);
            ellipse(w, c.p(0.81 - fw, 0.93), bw * 0.055, bh * 0.015, foam);
            // 2 tebing batu tinggi berlapis strata bertopi rumput hijau segar
            let rock = hsla(0.08, 0.2, if dark { 0.28 } else { 0.48 }, if dark { 0.54 * k } else { 0.24 });
            let rock_d = hsla(0.09, 0.18, if dark { 0.18 } else { 0.38 }, if dark { 0.56 * k } else { 0.24 });
            let turf = hsla(0.34, 0.56, if dark { 0.3 } else { 0.42 }, if dark { 0.56 * k } else { 0.24 });
            poly(w, &[c.p(0.0, 0.42), c.p(0.18, 0.46), c.p(0.22, 0.62), c.p(0.19, 0.8), c.p(0.21, 1.0), c.p(0.0, 1.0)], vgrad(rock, rock_d));
            poly(w, &[c.p(1.0, 0.4), c.p(0.82, 0.44), c.p(0.78, 0.6), c.p(0.81, 0.8), c.p(0.79, 1.0), c.p(1.0, 1.0)], vgrad(rock, rock_d));
            // Lapisan strata horizontal dalam 1 stroke
            let mut strata = PathBuilder::stroke(px(1.4));
            for i in 0..6u32 {
                let sy = 0.52 + i as f32 * 0.072;
                strata.move_to(c.p(0.0, sy));
                strata.line_to(c.p(0.19 - (i % 2) as f32 * 0.012, sy + 0.014));
                strata.move_to(c.p(1.0, sy - 0.01));
                strata.line_to(c.p(0.81 + (i % 2) as f32 * 0.012, sy + 0.008));
            }
            if let Ok(path) = strata.build() {
                w.paint_path(path, hsla(0.09, 0.16, if dark { 0.46 } else { 0.32 }, 0.32 * k));
            }
            // Topi rumput hijau segar & bunga liar kecil bergoyang di puncak tebing
            poly(w, &[c.p(0.0, 0.405), c.p(0.185, 0.448), c.p(0.185, 0.482), c.p(0.0, 0.446)], turf);
            poly(w, &[c.p(1.0, 0.385), c.p(0.815, 0.428), c.p(0.815, 0.462), c.p(1.0, 0.426)], turf);
            for i in 0..16u32 {
                let left = i < 8;
                let fx = if left { 0.015 + (i as f32) * 0.02 } else { 0.835 + ((i - 8) as f32) * 0.02 };
                let fy = if left { 0.408 + fx * 0.22 } else { 0.425 - (fx - 0.82) * 0.22 };
                let sw = 0.003 * (secs * 1.8 + i as f32).sin();
                let fc = if i % 2 == 0 { hsla(0.14, 0.92, 0.68, 0.72 * k) } else { hsla(0.0, 0.0, 0.98, 0.7 * k) };
                dot(w, c.p(fx + sw, fy), 2.1, fc);
            }
            // 4 burung camar melayang tinggi
            let gull = hsla(0.56, 0.14, if dark { 0.92 } else { 0.34 }, 0.48 * k);
            for i in 0..4u32 {
                let bx = (0.14 + i as f32 * 0.22 + secs * 0.017) % 1.06 - 0.03;
                let by = 0.14 + (i % 2) as f32 * 0.04 + 0.008 * (secs * 1.4 + i as f32).sin();
                c.bird(w, bx, by, 5.6 + (i % 2) as f32, 0.3 + 0.35 * (secs * 2.9 + i as f32 * 1.2).sin(), gull);
            }
        }
        Scene::BambooSpa => {
            // 16. Pemandian Air Panas Onsen: pagar bambu & rumpun bambu kiri, batu alam & lentera toro kanan, maple, kolam & uap hangat
            c.sky(w, hsla(0.68, 0.34, if dark { 0.18 } else { 0.66 }, if dark { 0.24 * k } else { 0.16 }), 0.54);
            c.glow_ellipse(w, c.p(0.86, 0.56), bw * 0.18, bh * 0.14, hsla(0.1, 0.84, if dark { 0.64 } else { 0.76 }, 0.22 * k));
            // Pagar bambu takegaki & rumpun bambu hijau di kiri
            let fence_c = hsla(0.14, 0.36, if dark { 0.34 } else { 0.46 }, 0.5 * k);
            let mut fpb = PathBuilder::stroke(px(4.2));
            for i in 0..10u32 {
                let fx = 0.012 + i as f32 * 0.02;
                fpb.move_to(c.p(fx, 0.52));
                fpb.line_to(c.p(fx, 0.79));
            }
            if let Ok(path) = fpb.build() {
                w.paint_path(path, fence_c);
            }
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.58), size(px(bw * 0.21), px(4.5))), hsla(0.11, 0.42, if dark { 0.26 } else { 0.36 }, 0.6 * k)));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.7), size(px(bw * 0.21), px(4.5))), hsla(0.11, 0.42, if dark { 0.26 } else { 0.36 }, 0.6 * k)));
            // 4 batang bambu hijau beruas + daun bambu halus di tepi kiri
            let bam = hsla(0.33, 0.48, if dark { 0.32 } else { 0.38 }, 0.62 * k);
            let bam_nd = hsla(0.31, 0.4, if dark { 0.52 } else { 0.56 }, 0.52 * k);
            for (idx, (bx, w_px)) in [(0.035f32, 6.5f32), (0.075, 5.2), (0.125, 6.0), (0.168, 4.6)].into_iter().enumerate() {
                let lean = 0.008 * (secs * 0.65 + idx as f32 * 1.3).sin();
                let mut stalk = PathBuilder::stroke(px(w_px));
                stalk.move_to(c.p(bx, 0.8));
                stalk.curve_to(c.p(bx + lean, 0.02), c.p(bx + lean * 0.4, 0.4));
                if let Ok(path) = stalk.build() {
                    w.paint_path(path, bam);
                }
                for r in 1..=5u32 {
                    let ny = 0.78 - r as f32 * 0.14;
                    let nx = bx + lean * (1.0 - ny);
                    w.paint_quad(fill(Bounds::new(c.p(nx - 0.005, ny), size(px(w_px + 3.0), px(2.0))), bam_nd));
                    if r >= 2 {
                        rot_ellipse(w, c.p(nx + 0.022, ny - 0.01), 11.0, 3.0, -0.35, bam);
                        rot_ellipse(w, c.p(nx - 0.018, ny - 0.018), 9.5, 2.8, 0.4, bam);
                    }
                }
            }
            // Ranting maple merah (momiji) menjulur dari sudut kanan atas
            let br_m = hsla(0.06, 0.34, if dark { 0.28 } else { 0.32 }, 0.6 * k);
            let map1 = hsla(0.01, 0.76, if dark { 0.5 } else { 0.48 }, 0.66 * k);
            let map2 = hsla(0.05, 0.8, if dark { 0.56 } else { 0.54 }, 0.6 * k);
            let mut mpb = PathBuilder::stroke(px(2.8));
            mpb.move_to(c.p(1.0, 0.04));
            mpb.curve_to(c.p(0.8, 0.18), c.p(0.9, 0.08));
            mpb.move_to(c.p(0.91, 0.09));
            mpb.curve_to(c.p(0.86, 0.25), c.p(0.9, 0.17));
            if let Ok(path) = mpb.build() {
                w.paint_path(path, br_m);
            }
            for (i, (mx, my, rot)) in [
                (0.95f32, 0.06f32, 0.3f32),
                (0.91, 0.08, -0.5),
                (0.86, 0.12, 0.4),
                (0.81, 0.17, -0.3),
                (0.88, 0.19, 0.6),
                (0.85, 0.24, -0.4),
                (0.94, 0.13, 0.2),
            ]
            .into_iter()
            .enumerate()
            {
                let sw = 0.003 * (secs * 0.9 + i as f32).sin();
                rot_ellipse(w, c.p(mx + sw, my), 9.5, 4.6, rot, if i % 2 == 0 { map1 } else { map2 });
            }
            // Kolam air panas biru-toska hangat di bawah + riak konsentris halus
            let pool_t = hsla(0.5, 0.56, if dark { 0.32 } else { 0.58 }, if dark { 0.36 * k } else { 0.19 });
            let pool_b = hsla(0.53, 0.52, if dark { 0.22 } else { 0.48 }, if dark { 0.44 * k } else { 0.21 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.74), size(px(bw), px(bh * 0.26))), vgrad(pool_t, pool_b)));
            for i in 0..3u32 {
                let ph = (secs * 0.22 + i as f32 * 0.33) % 1.0;
                let a = (1.0 - ph) * 0.34 * k;
                arc_stroke(w, c.p(0.76, 0.85), bw * (0.02 + ph * 0.08), bh * (0.008 + ph * 0.03), 0.0, TAU, 0.0, 1.4, hsla(0.49, 0.4, 0.92, a));
            }
            // Tumpukan batu alam onsen & lentera batu toro berpijar hangat di kanan
            let rock1 = hsla(0.6, 0.1, if dark { 0.3 } else { 0.44 }, 0.68 * k);
            let rock2 = hsla(0.58, 0.12, if dark { 0.24 } else { 0.38 }, 0.72 * k);
            ellipse(w, c.p(0.89, 0.78), bw * 0.085, bh * 0.065, vgrad(rock1, rock2));
            ellipse(w, c.p(0.95, 0.84), bw * 0.07, bh * 0.06, rock2);
            ellipse(w, c.p(0.82, 0.82), bw * 0.05, bh * 0.038, rock1);
            // Lentera batu toro di atas batu kanan
            let toro = hsla(0.1, 0.1, if dark { 0.44 } else { 0.5 }, 0.74 * k);
            let flame = hsla(0.11, 0.94, 0.76, 0.78 * k);
            let pulse = 0.88 + 0.12 * (secs * 1.5).sin();
            w.paint_quad(fill(Bounds::new(c.p(0.878, 0.672), size(px(bw * 0.024), px(bh * 0.055))), toro));
            w.paint_quad(fill(Bounds::new(c.p(0.868, 0.638), size(px(bw * 0.044), px(bh * 0.036))), toro));
            c.glow(w, c.p(0.89, 0.656), 24.0 * pulse, Hsla { a: 0.34 * pulse * k, ..flame });
            w.paint_quad(fill(Bounds::new(c.p(0.879, 0.646), size(px(bw * 0.022), px(bh * 0.02))), flame).corner_radii(px(2.0)));
            poly(w, &[c.p(0.854, 0.64), c.p(0.89, 0.606), c.p(0.926, 0.64), c.p(0.916, 0.646), c.p(0.864, 0.646)], toro);
            dot(w, c.p(0.89, 0.602), 3.0, toro);
            // Kepulan uap air panas putih lembut terus mengepul tenang!
            let steam = hsla(0.52, 0.16, 0.97, if dark { 0.22 * k } else { 0.2 });
            c.smoke_plume(w, 0.16, 0.79, 0.025, 0.26, 6, steam, 0.1, 9150);
            c.smoke_plume(w, 0.78, 0.81, -0.02, 0.28, 6, steam, 0.09, 9151);
            c.mist_band(w, 0.73, 0.011, 0.085, 0.12, hsla(0.52, 0.14, 0.98, if dark { 0.18 * k } else { 0.18 }), 0.9);
            c.mist_band(w, 0.82, 0.01, 0.07, 0.16, hsla(0.52, 0.14, 0.98, if dark { 0.15 * k } else { 0.16 }), 3.1);
        }
        Scene::CherryRiver => {
            // 17. Sungai Bunga Sakura: langit semi merah muda-biru, pohon sakura rimbun, jembatan lengkung merah & 24 kelopak hanyut
            c.sky(w, hsla(0.58, 0.44, if dark { 0.24 } else { 0.68 }, if dark { 0.22 * k } else { 0.16 }), 0.48);
            c.glow_ellipse(w, c.p(0.82, 0.18), bw * 0.28, bh * 0.16, hsla(0.95, 0.64, if dark { 0.72 } else { 0.86 }, if dark { 0.2 * k } else { 0.15 }));
            let cl = hsla(0.95, 0.34, if dark { 0.9 } else { 0.98 }, if dark { 0.18 * k } else { 0.17 });
            c.cloud_drift(w, 0.36, 0.12, 0.0028, bw * 0.090, bh * 0.030, cl);
            // Sungai biru jernih mengalir pelan di bagian bawah
            let riv_t = hsla(0.56, 0.6, if dark { 0.28 } else { 0.56 }, if dark { 0.34 * k } else { 0.18 });
            let riv_b = hsla(0.58, 0.56, if dark { 0.2 } else { 0.48 }, if dark { 0.42 * k } else { 0.2 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.72), size(px(bw), px(bh * 0.28))), vgrad(riv_t, riv_b)));
            c.wave(w, 0.79, 0.004, 9.0, 0.45, 0.0, hsla(0.55, 0.52, if dark { 0.36 } else { 0.66 }, 0.2 * k));
            c.water_shimmer(w, 0.52, 0.74, 0.96, 0.2, 12, hsla(0.95, 0.48, 0.94, 0.26 * k), 9160);
            // Tepi sungai berbatu & berumput hijau lembut di kiri & kanan
            let bank = hsla(0.34, 0.42, if dark { 0.24 } else { 0.46 }, if dark { 0.46 * k } else { 0.21 });
            c.hill(w, 0.08, 0.24, 0.22, bank);
            c.hill(w, 0.92, 0.24, 0.22, bank);
            let stone = hsla(0.6, 0.12, if dark { 0.34 } else { 0.52 }, 0.52 * k);
            for (sx, sy, rx) in [(0.19f32, 0.86f32, 14.0f32), (0.225, 0.89, 10.0), (0.81, 0.86, 15.0), (0.775, 0.895, 11.0)] {
                ellipse(w, c.p(sx, sy), rx, rx * 0.55, stone);
            }
            // Jembatan kayu merah-cokelat melengkung kecil di tepi kiri
            let br_r = hsla(0.01, 0.66, if dark { 0.42 } else { 0.44 }, 0.72 * k);
            let br_d = hsla(0.04, 0.44, if dark { 0.24 } else { 0.3 }, 0.66 * k);
            arc_stroke(w, c.p(0.11, 0.855), bw * 0.105, bh * 0.095, PI * 1.08, PI * 1.92, 0.0, 8.0, br_d);
            arc_stroke(w, c.p(0.11, 0.832), bw * 0.105, bh * 0.095, PI * 1.08, PI * 1.92, 0.0, 3.0, br_r);
            for i in 0..5u32 {
                let fx = 0.032 + i as f32 * 0.039;
                let fy = 0.742 + (fx - 0.11).powi(2) * 3.8;
                w.paint_quad(fill(Bounds::new(c.p(fx - 0.002, fy), size(px(3.0), px(bh * 0.028))), br_r));
            }
            // Pohon sakura rimbun di kiri & kanan (batang kayu gelap + dahan menjuntai penuh bunga 3 nuansa)
            let trunk = hsla(0.06, 0.32, if dark { 0.24 } else { 0.3 }, 0.64 * k);
            let sak1 = hsla(0.95, 0.72, if dark { 0.76 } else { 0.8 }, 0.52 * k);
            let sak2 = hsla(0.96, 0.8, if dark { 0.84 } else { 0.88 }, 0.48 * k);
            let sak3 = hsla(0.94, 0.66, if dark { 0.66 } else { 0.72 }, 0.48 * k);
            let mut bpb = PathBuilder::stroke(px(5.0));
            bpb.move_to(c.p(0.02, 0.84));
            bpb.curve_to(c.p(0.16, 0.46), c.p(0.04, 0.56));
            bpb.move_to(c.p(0.98, 0.84));
            bpb.curve_to(c.p(0.82, 0.42), c.p(0.96, 0.54));
            if let Ok(path) = bpb.build() {
                w.paint_path(path, trunk);
            }
            for (fx, fy, rx, ry, ci) in [
                (0.05f32, 0.48f32, 0.09f32, 0.055f32, 0u32),
                (0.13, 0.44, 0.08, 0.048, 1),
                (0.19, 0.49, 0.065, 0.04, 2),
                (0.95, 0.44, 0.095, 0.058, 0),
                (0.86, 0.4, 0.085, 0.05, 1),
                (0.8, 0.46, 0.068, 0.042, 2),
            ] {
                let col = if ci == 0 { sak1 } else if ci == 1 { sak2 } else { sak3 };
                c.fluffy_cloud(w, fx, fy, bw * rx, bh * ry, col);
            }
            // 24 kelopak sakura mengapung hanyut mengikuti arus sungai + kelopak turun dari dahan
            let pet_w = hsla(0.96, 0.8, if dark { 0.86 } else { 0.84 }, 0.64 * k);
            for i in 0..24u32 {
                let spd = 0.014 + rnd(i, 9161) * 0.016;
                let fx = c.wrap_x(rnd(i, 9162), spd, 0.04);
                let fy = 0.75 + rnd(i, 9163) * 0.22 + 0.004 * (secs * 1.1 + i as f32).sin();
                rot_ellipse(w, c.p(fx, fy), 4.0, 1.8, 0.25 * (i as f32), pet_w);
            }
            c.petals(w, 18, hsla(0.96, 0.76, if dark { 0.84 } else { 0.8 }, 0.5 * k), 9164);
        }
        Scene::GoldenWheat => {
            // 18. Ladang Gandum Emas: langit sore keemasan, kincir angin kayu berputar pelan di kiri, 50 tangkai gandum bergoyang & layang-layang
            c.sky(w, hsla(0.11, 0.74, if dark { 0.25 } else { 0.7 }, if dark { 0.26 * k } else { 0.19 }), 0.64);
            c.sun_orb(w, 0.84, 0.18, m * 0.04, hsla(0.12, 0.94, if dark { 0.82 } else { 0.72 }, 0.48 * k));
            c.rays(w, 0.68, 3, 0.095, hsla(0.12, 0.86, if dark { 0.86 } else { 0.94 }, 0.065 * k));
            // Bukit rendah keemasan-zaitun
            let f_far = hsla(0.13, 0.56, if dark { 0.34 } else { 0.62 }, if dark { 0.3 * k } else { 0.18 });
            let f_near = hsla(0.12, 0.64, if dark { 0.28 } else { 0.54 }, if dark { 0.42 * k } else { 0.21 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.72), (0.14, 0.64), (0.3, 0.76), (0.52, 0.84), (0.76, 0.74), (0.9, 0.65), (1.0, 0.72)],
                f_far,
                clear(f_far),
            );
            c.hill(w, 0.12, 0.28, 0.22, f_near);
            c.hill(w, 0.88, 0.28, 0.22, f_near);
            // Kincir angin kayu kecil berputar pelan di kejauhan bukit kiri
            let wm_w = hsla(0.08, 0.46, if dark { 0.38 } else { 0.42 }, 0.64 * k);
            let wm_r = hsla(0.05, 0.44, if dark { 0.26 } else { 0.3 }, 0.68 * k);
            let hub = c.p(0.135, 0.595);
            poly(w, &[c.p(0.122, 0.665), c.p(0.128, 0.592), c.p(0.142, 0.592), c.p(0.148, 0.665)], wm_w);
            poly(w, &[c.p(0.124, 0.594), c.p(0.135, 0.576), c.p(0.146, 0.594)], wm_r);
            let mut blades = PathBuilder::stroke(px(2.2));
            let blade_len = m * 0.048;
            for b in 0..4u32 {
                let ang = secs * 0.45 + b as f32 * (PI * 0.5);
                let tip = point(hub.x + px(ang.cos() * blade_len), hub.y + px(ang.sin() * blade_len));
                let perp = point(px(-ang.sin() * 5.0), px(ang.cos() * 5.0));
                blades.move_to(hub);
                blades.line_to(tip);
                poly(
                    w,
                    &[
                        point(hub.x + px(ang.cos() * blade_len * 0.25), hub.y + px(ang.sin() * blade_len * 0.25)),
                        tip,
                        point(tip.x + perp.x, tip.y + perp.y),
                        point(hub.x + px(ang.cos() * blade_len * 0.25) + perp.x, hub.y + px(ang.sin() * blade_len * 0.25) + perp.y),
                    ],
                    hsla(0.11, 0.4, if dark { 0.72 } else { 0.78 }, 0.44 * k),
                );
            }
            if let Ok(path) = blades.build() {
                w.paint_path(path, wm_r);
            }
            // 50 tangkai gandum emas (25 kiri, 25 kanan) bergoyang seirama gelombang angin!
            let stalk_c = hsla(0.11, 0.68, if dark { 0.48 } else { 0.44 }, 0.54 * k);
            let ear_c = hsla(0.12, 0.86, if dark { 0.66 } else { 0.58 }, 0.68 * k);
            let ear_hi = hsla(0.14, 0.9, if dark { 0.78 } else { 0.7 }, 0.58 * k);
            let mut spb = PathBuilder::stroke(px(1.5));
            for i in 0..50u32 {
                let fx = if i < 25 { 0.01 + (i as f32 / 24.0) * 0.23 } else { 0.76 + ((i - 25) as f32 / 24.0) * 0.23 };
                let hgt = 0.14 + rnd(i, 9170) * 0.12;
                let wave = 0.016 * (secs * 1.15 - fx * 12.0).sin() + 0.008;
                let base_y = 1.0;
                let top_x = fx + wave;
                let top_y = base_y - hgt;
                spb.move_to(c.p(fx, base_y));
                spb.curve_to(c.p(top_x, top_y), c.p(fx + wave * 0.3, base_y - hgt * 0.55));
                // Bulir gandum oval bertingkat 3 ruas
                let ang = (wave * bw).atan2(hgt * bh) * 0.6;
                for g in 0..3u32 {
                    let gf = g as f32;
                    let gx = top_x - wave * gf * 0.14;
                    let gy = top_y + gf * 0.014;
                    rot_ellipse(w, c.p(gx, gy), 3.0, 5.4, ang, if g == 0 { ear_hi } else { ear_c });
                }
            }
            if let Ok(path) = spb.build() {
                w.paint_path(path, stalk_c);
            }
            // 3 burung layang-layang & debu emas melayang
            let sw_c = hsla(0.08, 0.3, if dark { 0.86 } else { 0.3 }, 0.44 * k);
            for i in 0..3u32 {
                c.bird(w, (0.18 + i as f32 * 0.26 + secs * 0.018) % 1.06 - 0.03, 0.15 + i as f32 * 0.03, 5.0, 0.34 + 0.34 * (secs * 3.1 + i as f32).sin(), sw_c);
            }
            c.rising(w, 22, 0.012, 0.018, 0.9, 1.3, hsla(0.13, 0.9, 0.82, 0.36 * k), 9171);
        }
        Scene::MistyFjordDawn => {
            // 19. Fajar Danau Kabut: langit fajar biru-persik sunyi + bintang fajar, cemara, 3 lapis kabut & perahu kayu kosong tertambat
            c.sky(w, hsla(0.62, 0.44, if dark { 0.2 } else { 0.62 }, if dark { 0.26 * k } else { 0.17 }), 0.48);
            w.paint_quad(fill(
                Bounds::new(c.p(0.0, 0.3), size(px(bw), px(bh * 0.38))),
                vgrad(clear(hsla(0.05, 0.68, 0.76, 0.0)), hsla(0.05, 0.7, if dark { 0.56 } else { 0.78 }, if dark { 0.2 * k } else { 0.15 })),
            ));
            c.glow_ellipse(w, c.p(0.76, 0.65), bw * 0.34, bh * 0.12, hsla(0.06, 0.82, if dark { 0.68 } else { 0.8 }, if dark { 0.22 * k } else { 0.14 }));
            c.stars(w, 30, 0.34, 0.38, 9180);
            let d_cl = hsla(0.06, 0.34, if dark { 0.78 } else { 0.94 }, if dark { 0.14 * k } else { 0.16 });
            c.cloud_drift(w, 0.26, 0.13, 0.0028, bw * 0.10, bh * 0.025, d_cl);
            c.cloud_drift(w, 0.72, 0.16, 0.0022, bw * 0.09, bh * 0.022, d_cl);
            c.birds_flock(w, 3, 0.18, 0.011, 1.0, 5.2, hsla(0.60, 0.24, if dark { 0.84 } else { 0.32 }, 0.42 * k), 9188);
            // Siluet bukit & cemara tenang di kiri & kanan
            let ridge_c = hsla(0.62, 0.28, if dark { 0.22 } else { 0.48 }, if dark { 0.36 * k } else { 0.19 });
            let pine_c = hsla(0.58, 0.32, if dark { 0.18 } else { 0.36 }, 0.46 * k);
            c.mountain_ridge(
                w,
                &[(0.0, 0.58), (0.11, 0.48), (0.24, 0.64), (0.48, 0.7), (0.76, 0.62), (0.89, 0.46), (1.0, 0.56)],
                ridge_c,
                clear(ridge_c),
            );
            for fx in [0.02f32, 0.06, 0.105, 0.15, 0.85, 0.895, 0.94, 0.98] {
                c.pine_detailed(w, fx, 0.24 + rnd((fx * 100.0) as u32, 9181) * 0.09, pine_c, None);
            }
            // Permukaan danau fajar amat tenang + pantulan bintang & cahaya fajar
            let lake_t = hsla(0.6, 0.38, if dark { 0.22 } else { 0.52 }, if dark { 0.36 * k } else { 0.18 });
            let lake_b = hsla(0.63, 0.42, if dark { 0.14 } else { 0.42 }, if dark { 0.44 * k } else { 0.2 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.68), size(px(bw), px(bh * 0.32))), vgrad(lake_t, lake_b)));
            c.water_shimmer(w, 0.76, 0.69, 0.94, 0.09, 12, hsla(0.06, 0.76, 0.86, 0.3 * k), 9182);
            for i in 0..16u32 {
                let sx = rnd(i, 9183);
                let sy = 0.72 + rnd(i, 9184) * 0.24;
                let tw = 0.4 + 0.6 * (secs * 0.9 + i as f32 * 1.4).sin().abs();
                dot(w, c.p(sx, sy), 1.0, hsla(0.1, 0.4, 0.94, 0.28 * tw * k));
            }
            // 3 lapis pita kabut fajar halus mengambang di atas permukaan danau
            let m1 = hsla(0.07, 0.26, 0.94, if dark { 0.15 * k } else { 0.16 });
            let m2 = hsla(0.58, 0.2, 0.94, if dark { 0.16 * k } else { 0.17 });
            c.mist_band(w, 0.66, 0.009, 0.07, 0.06, m1, 0.3);
            // Perahu layar jauh meluncur sangat pelan melintasi danau fajar berkabut
            let dist_x = c.wrap_x(0.68, -0.006, 0.06);
            c.sailboat(
                w,
                dist_x,
                0.735,
                6.8,
                -1.0,
                hsla(0.60, 0.30, if dark { 0.20 } else { 0.32 }, 0.56 * k),
                hsla(0.07, 0.35, if dark { 0.86 } else { 0.92 }, 0.46 * k),
                2.1,
            );
            c.mist_band(w, 0.73, 0.011, 0.075, 0.09, m2, 2.2);
            c.mist_band(w, 0.8, 0.008, 0.065, 0.12, m1, 4.4);
            // Perahu kayu kosong tertambat pada tiang kayu di tepi kiri bawah, mengangguk amat pelan
            let post = hsla(0.07, 0.3, if dark { 0.28 } else { 0.34 }, 0.68 * k);
            let boat = hsla(0.07, 0.38, if dark { 0.24 } else { 0.3 }, 0.74 * k);
            let boat_hi = hsla(0.08, 0.4, if dark { 0.38 } else { 0.44 }, 0.64 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.055, 0.8), size(px(5.0), px(bh * 0.12))), vgrad(post, clear(post))).corner_radii(px(1.5)));
            let bob = 0.004 * (secs * 0.85).sin();
            let bx = 0.135 + 0.003 * (secs * 0.5).cos();
            let by = 0.875 + bob;
            poly(w, &[c.p(bx - 0.048, by - 0.01), c.p(bx + 0.052, by - 0.012), c.p(bx + 0.036, by + 0.018), c.p(bx - 0.036, by + 0.018)], boat);
            w.paint_quad(fill(Bounds::new(c.p(bx - 0.02, by - 0.008), size(px(bw * 0.04), px(2.5))), boat_hi));
            // Tali tambat kendur & riak halus di sekeliling perahu
            let mut tpb = PathBuilder::stroke(px(1.2));
            tpb.move_to(c.p(0.058, 0.822));
            tpb.curve_to(c.p(bx - 0.044, by - 0.008), c.p(0.074, 0.872));
            if let Ok(path) = tpb.build() {
                w.paint_path(path, hsla(0.09, 0.26, 0.72, 0.48 * k));
            }
            arc_stroke(w, c.p(bx, by + 0.018), bw * 0.056, bh * 0.012, 0.1, PI - 0.1, 0.0, 1.3, hsla(0.56, 0.25, 0.92, 0.28 * k));
        }
        Scene::StarryOcean => {
            // 20. Samudra Cermin Bintang: langit malam jernih + Bima Sakti diagonal + bulan sabit, pulau karang & cermin bintang di laut!
            c.sky(w, hsla(0.65, 0.56, if dark { 0.15 } else { 0.48 }, if dark { 0.28 * k } else { 0.17 }), 0.66);
            // Pita Bima Sakti diagonal samar di sepertiga atas
            for i in 0..7u32 {
                let t = i as f32 / 6.0;
                let mx = 0.08 + t * 0.84;
                let my = 0.28 - t * 0.2 + 0.02 * (t * PI).sin();
                let mw_col = hsla(0.68 - t * 0.08, 0.48, if dark { 0.64 } else { 0.74 }, if dark { 0.14 * k } else { 0.1 });
                c.glow_ellipse(w, c.p(mx, my), bw * 0.11, bh * 0.045, mw_col);
            }
            for i in 0..44u32 {
                let t = rnd(i, 9190);
                let mx = 0.05 + t * 0.9 + (rnd(i, 9191) - 0.5) * 0.1;
                let my = (0.3 - t * 0.22 + (rnd(i, 9192) - 0.5) * 0.08).clamp(0.02, 0.44);
                dot(w, c.p(mx, my), 0.7 + rnd(i, 9193) * 0.8, hsla(0.62, 0.35, 0.94, 0.36 * k));
            }
            c.stars_rich(w, 64, 0.62, 0.64, 9194);
            c.shooting_star(w, 11.0, hsla(0.58, 0.35, if dark { 0.96 } else { 0.72 }, 0.78 * k), 9197);
            // Bulan sabit perak di kiri atas
            let moon_c = hsla(0.58, 0.24, if dark { 0.94 } else { 0.82 }, 0.78 * k);
            c.crescent(w, 0.14, 0.16, m * 0.036, moon_c);
            // Permukaan laut setenang kaca di bagian bawah
            let sea_t = hsla(0.65, 0.54, if dark { 0.14 } else { 0.42 }, if dark { 0.44 * k } else { 0.19 });
            let sea_b = hsla(0.67, 0.56, if dark { 0.08 } else { 0.34 }, if dark { 0.52 * k } else { 0.21 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.66), size(px(bw), px(bh * 0.34))), vgrad(sea_t, sea_b)));
            // Garis cakrawala lembut berkilau
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.659), size(px(bw), px(1.5))), hsla(0.6, 0.42, 0.84, 0.24 * k)));
            // Pantulan bulan sabit terbalik di air + shimmer perak amat pelan
            let ref_m = c.p(0.14 + 0.004 * (secs * 0.7).sin(), 0.84);
            c.glow_ellipse(w, ref_m, m * 0.065, m * 0.024, hsla(0.58, 0.32, 0.9, 0.24 * k));
            for i in 0..8u32 {
                let fi = i as f32;
                let fy = 0.805 + fi * 0.011;
                let hw = (0.022 - (fi - 3.5).abs() * 0.004).max(0.006);
                let dx = 0.004 * (secs * 1.1 + fi * 1.2).sin();
                w.paint_quad(fill(Bounds::new(c.p(0.14 + dx - hw, fy), size(px(bw * hw * 2.0), px(2.0))), hsla(0.58, 0.28, 0.94, 0.36 * k)).corner_radii(px(1.0)));
            }
            c.water_shimmer(w, 0.14, 0.68, 0.96, 0.055, 11, hsla(0.58, 0.3, 0.92, 0.28 * k), 9195);
            // Pantulan puluhan titik bintang di air cermin
            for i in 0..38u32 {
                let sx = rnd(i, 9196);
                let sy = 0.68 + rnd(i, 9197) * 0.29;
                let tw = 0.45 + 0.55 * (secs * (0.7 + rnd(i, 9198) * 1.2) + i as f32 * 1.7).sin();
                let dx = 0.003 * (secs * 0.9 + sy * 20.0).sin();
                let col = hsla(if i % 5 == 0 { 0.12 } else { 0.58 }, 0.35, 0.94, 0.42 * tw * k);
                let pt = c.p(sx + dx, sy);
                dot(w, pt, 0.75 + rnd(i, 9199) * 0.95, col);
                if i % 9 == 0 && (sx < 0.25 || sx > 0.75) {
                    star_poly(w, pt, 3.6, 0.9, 4, 0.0, Hsla { a: col.a * 0.7, ..col });
                }
            }
            // Siluet pulau karang kecil dengan 1 pohon kelapa di sudut kanan bawah
            let isl = hsla(0.65, 0.34, if dark { 0.1 } else { 0.24 }, 0.76 * k);
            c.hill(w, 0.94, 0.13, 0.12, isl);
            c.palm(w, 0.935, -0.045, 0.25, isl, isl);
            // Perahu lentera jauh meluncur sunyi di cakrawala cermin + kilau kunang/plankton malam di tepi
            let lbx = c.wrap_x(0.74, -0.0065, 0.06);
            let lby = 0.682 + 0.002 * (secs * 0.9).sin();
            let lb_hull = hsla(0.64, 0.32, if dark { 0.10 } else { 0.24 }, 0.78 * k);
            let lb_lamp = hsla(0.11, 0.95, 0.74, 0.82 * k);
            poly(
                w,
                &[c.p(lbx - 0.022, lby), c.p(lbx + 0.022, lby), c.p(lbx + 0.014, lby + 0.009), c.p(lbx - 0.014, lby + 0.009)],
                lb_hull,
            );
            let lp = c.p(lbx - 0.014, lby - 0.006);
            c.glow(w, lp, 11.0, Hsla { a: 0.34 * k, ..lb_lamp });
            dot(w, lp, 1.8, lb_lamp);
            c.water_shimmer(w, lbx - 0.014, 0.698, 0.76, 0.012, 4, Hsla { a: 0.26 * k, ..lb_lamp }, 9198);
            c.fireflies(w, 10, 0.72, 0.96, hsla(0.52, 0.88, 0.78, 0.52 * k), 9199);
        }
        _ => return false,
    }
    true
}
