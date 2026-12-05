//! Adegan latar kategori Tempat, Arsitektur & Ruang Sehari-hari (25 adegan).
use super::{agrad, arc_stroke, clear, dot, ellipse, hgrad, poly, rnd, rot_ellipse, star_poly, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::Village => {
            c.sky(w, hsla(0.55, 0.58, if dark { 0.25 } else { 0.72 }, if dark { 0.22 } else { 0.16 }), 0.62);
            c.glow_ellipse(w, c.p(0.14, 0.2), bw * 0.22, bh * 0.16, hsla(0.11, 0.85, 0.68, 0.18 * k));
            c.sun_orb(w, 0.13, 0.15, m * 0.042, hsla(0.11, 0.92, 0.68, 0.52 * k));
            c.rays(w, 0.06, 3, 0.075, hsla(0.12, 0.82, 0.82, 0.055 * k));
            let cld = hsla(0.54, 0.16, if dark { 0.85 } else { 0.98 }, if dark { 0.22 } else { 0.26 });
            c.cloud_drift(w, 0.26, 0.13, 0.0045, bw * 0.075, bh * 0.032, cld);
            c.cloud_drift(w, 0.78, 0.16, 0.0035, bw * 0.085, bh * 0.035, cld);
            // pegunungan biru jauh & bukit hijau depan (rendah di tengah)
            let mt_top = hsla(0.59, 0.36, if dark { 0.28 } else { 0.56 }, if dark { 0.26 } else { 0.16 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.78), (0.09, 0.69), (0.18, 0.76), (0.28, 0.86), (0.72, 0.87), (0.83, 0.72), (0.93, 0.67), (1.0, 0.75)],
                mt_top,
                clear(mt_top),
            );
            let hill = hsla(0.35, 0.44, if dark { 0.28 } else { 0.48 }, if dark { 0.28 } else { 0.19 });
            c.hill(w, 0.09, 0.25, 0.14, hill);
            c.hill(w, 0.91, 0.26, 0.15, hill);
            c.mist_band(w, 0.82, 0.008, 0.045, 0.2, hsla(0.12, 0.25, 0.92, 0.11 * k), 0.4);
            // pohon kelapa & pohon mangga di samping rumah
            let trunk = hsla(0.07, 0.36, if dark { 0.34 } else { 0.38 }, 0.44 * k);
            let frond = hsla(0.34, 0.5, if dark { 0.38 } else { 0.4 }, 0.4 * k);
            c.palm(w, 0.178, 0.028, 0.26, trunk, frond);
            c.tree(w, 0.805, 0.25, trunk, hsla(0.33, 0.48, if dark { 0.36 } else { 0.38 }, 0.38 * k), 701);
            // rumah kampung rinci di kiri & kanan bawah
            let wall = hsla(0.09, 0.32, if dark { 0.4 } else { 0.76 }, 0.42 * k);
            let wall_lo = hsla(0.08, 0.28, if dark { 0.28 } else { 0.64 }, 0.26 * k);
            let roof = hsla(0.04, 0.62, if dark { 0.42 } else { 0.46 }, 0.52 * k);
            let roof_lo = hsla(0.03, 0.58, if dark { 0.3 } else { 0.36 }, 0.44 * k);
            let wood = hsla(0.07, 0.44, if dark { 0.32 } else { 0.36 }, 0.52 * k);
            let win_lit = hsla(0.12, 0.86, 0.72, 0.58 * k);
            for (idx, (fx, wf, hf)) in [(0.035f32, 0.115f32, 0.115f32), (0.845, 0.12, 0.125)].into_iter().enumerate() {
                let top_y = 0.97 - hf;
                // cerobong asap pada rumah kanan
                if idx == 1 {
                    w.paint_quad(fill(Bounds::new(c.p(fx + wf * 0.76, top_y - 0.068), size(px(bw * 0.015), px(bh * 0.048))), wood));
                    c.smoke_plume(w, fx + wf * 0.82, top_y - 0.072, 0.025, 0.18, 6, hsla(0.55, 0.1, if dark { 0.82 } else { 0.6 }, 0.22 * k), 0.14, 702);
                }
                w.paint_quad(fill(Bounds::new(c.p(fx, top_y), size(px(bw * wf), px(bh * hf))), vgrad(wall, wall_lo)));
                // atap limasan (trapesium + bubungan)
                poly(
                    w,
                    &[c.p(fx - 0.016, top_y + 0.004), c.p(fx + wf * 0.22, top_y - 0.062), c.p(fx + wf * 0.78, top_y - 0.062), c.p(fx + wf + 0.016, top_y + 0.004)],
                    vgrad(roof, roof_lo),
                );
                w.paint_quad(fill(Bounds::new(c.p(fx + wf * 0.2, top_y - 0.066), size(px(bw * wf * 0.6), px(3.))), wood).corner_radii(px(1.5)));
                // garis genteng halus & teras tiang kayu
                let mut pb = PathBuilder::stroke(px(1.));
                for r in 1..4 {
                    let t = r as f32 / 4.;
                    let ry = top_y - 0.062 * (1. - t);
                    let rx0 = fx + wf * 0.22 * (1. - t) - 0.012 * t;
                    let rx1 = fx + wf * (0.78 + 0.22 * t) + 0.012 * t;
                    pb.move_to(c.p(rx0, ry));
                    pb.line_to(c.p(rx1, ry));
                }
                for post in [fx + wf * 0.08, fx + wf * 0.92] {
                    pb.move_to(c.p(post, top_y + 0.004));
                    pb.line_to(c.p(post, 0.97));
                }
                if let Ok(path) = pb.build() {
                    w.paint_path(path, Hsla { a: wood.a * 0.7, ..wood });
                }
                // pintu kayu & jendela berbingkai
                w.paint_quad(fill(Bounds::new(c.p(fx + wf * 0.18, top_y + hf * 0.36), size(px(bw * wf * 0.22), px(bh * hf * 0.64))), wood).corner_radii(px(1.5)));
                w.paint_quad(
                    fill(Bounds::new(c.p(fx + wf * 0.54, top_y + hf * 0.28), size(px(bw * wf * 0.28), px(bh * hf * 0.32))), win_lit)
                        .corner_radii(px(1.5))
                        .border_widths(px(1.5))
                        .border_color(wood),
                );
            }
            // pagar bambu rendah di samping rumah
            let mut fence = PathBuilder::stroke(px(1.4));
            for (x0, x1) in [(0.155f32, 0.215f32), (0.78, 0.84)] {
                for y in [0.935f32, 0.955] {
                    fence.move_to(c.p(x0, y));
                    fence.line_to(c.p(x1, y));
                }
                for s in 0..=5 {
                    let fx = x0 + (x1 - x0) * s as f32 / 5.;
                    fence.move_to(c.p(fx, 0.922));
                    fence.line_to(c.p(fx, 0.972));
                }
            }
            if let Ok(path) = fence.build() {
                w.paint_path(path, hsla(0.11, 0.38, if dark { 0.42 } else { 0.45 }, 0.42 * k));
            }
            // burung pagi melintas di atas
            let bird_c = hsla(0.6, 0.2, if dark { 0.78 } else { 0.32 }, 0.42 * k);
            for i in 0..3u32 {
                let bx = (0.18 + i as f32 * 0.045 + secs * 0.014) % 1.08 - 0.04;
                let by = 0.14 + i as f32 * 0.022 + 0.008 * (secs * 1.6 + i as f32).sin();
                c.bird(w, bx, by, 5.5 - i as f32 * 0.6, 0.35 + 0.25 * (secs * 4.2 + i as f32).sin(), bird_c);
            }
            // 2 kupu-kupu mengepak lembut di tepi bawah
            let bf1 = hsla(0.13, 0.88, if dark { 0.72 } else { 0.56 }, 0.6 * k);
            let bf2 = hsla(0.05, 0.84, if dark { 0.7 } else { 0.54 }, 0.56 * k);
            c.butterfly_small(w, 0.175 + 0.02 * (secs * 0.68).sin(), 0.88 + 0.018 * (secs * 1.15).cos(), 4.5, 0.3, bf1);
            c.butterfly_small(w, 0.825 + 0.02 * (secs * 0.62 + 1.7).cos(), 0.875 + 0.016 * (secs * 1.05).sin(), 4.2, 2.1, bf2);
            c.ground(w, hill, 0.085);
        }
        Scene::KampungNight => {
            c.sky(w, hsla(0.63, 0.54, if dark { 0.15 } else { 0.48 }, if dark { 0.26 } else { 0.18 }), 0.72);
            c.stars_rich(w, 72, 0.54, 0.52, 700);
            c.shooting_star(w, 12.0, c.star_col, 706);
            c.crescent(w, 0.87, 0.13, m * 0.038, hsla(0.13, 0.52, 0.88, 0.72 * k));
            // siluet bukit malam lembut di tepi
            let hill_n = hsla(0.45, 0.32, if dark { 0.16 } else { 0.38 }, if dark { 0.24 } else { 0.16 });
            c.hill(w, 0.08, 0.22, 0.11, hill_n);
            c.hill(w, 0.92, 0.24, 0.12, hill_n);
            // pos ronda kayu rinci di kiri bawah
            let wood = hsla(0.07, 0.42, if dark { 0.34 } else { 0.38 }, 0.5 * k);
            let roof = hsla(0.04, 0.52, if dark { 0.3 } else { 0.36 }, 0.52 * k);
            poly(
                w,
                &[c.p(0.025, 0.835), c.p(0.065, 0.775), c.p(0.135, 0.775), c.p(0.175, 0.835)],
                vgrad(roof, Hsla { l: roof.l * 0.75, ..roof }),
            );
            let mut rln = PathBuilder::stroke(px(1.));
            rln.move_to(c.p(0.052, 0.796));
            rln.line_to(c.p(0.148, 0.796));
            rln.move_to(c.p(0.039, 0.816));
            rln.line_to(c.p(0.161, 0.816));
            if let Ok(path) = rln.build() {
                w.paint_path(path, Hsla { a: wood.a * 0.65, ..wood });
            }
            // tiang, bale-bale panggung, dan kentongan bambu
            w.paint_quad(fill(Bounds::new(c.p(0.048, 0.835), size(px(4.), px(bh * 0.14))), wood));
            w.paint_quad(fill(Bounds::new(c.p(0.148, 0.835), size(px(4.), px(bh * 0.14))), wood));
            w.paint_quad(fill(Bounds::new(c.p(0.042, 0.922), size(px(bw * 0.116), px(5.))), wood).corner_radii(px(1.5)));
            // tali gantung kentongan dari balok atap & kabel bohlam pos ronda ke atap (0.835)
            let bamboo = hsla(0.12, 0.48, if dark { 0.46 } else { 0.44 }, 0.55 * k);
            let k_top = c.p(0.058, 0.855);
            let k_eave = c.p(0.058, 0.835);
            let lamp = c.p(0.1, 0.852);
            let mut cord_pb = PathBuilder::stroke(px(1.2));
            cord_pb.move_to(point(k_eave.x + px(2.75), k_eave.y));
            cord_pb.line_to(point(k_top.x + px(2.75), k_top.y));
            cord_pb.move_to(c.p(0.1, 0.835));
            cord_pb.line_to(point(lamp.x, lamp.y - px(2.5)));
            if let Ok(path) = cord_pb.build() {
                w.paint_path(path, Hsla { a: wood.a * 0.85, ..wood });
            }
            // kentongan bambu menggantung di tiang kiri
            w.paint_quad(fill(Bounds::new(k_top, size(px(5.5), px(18.))), bamboo).corner_radii(px(2.5)));
            w.paint_quad(fill(Bounds::new(c.p(0.06, 0.862), size(px(1.8), px(9.))), hsla(0.07, 0.3, 0.14, 0.5 * k)));
            // lampu bohlam hangat berkedip lembut + serangga malam mengitari
            let flick = 0.92 + 0.08 * (secs * 1.7).sin() + 0.03 * (secs * 4.3).cos();
            let warm = hsla(0.1, 0.94, 0.66, 0.5 * flick * k);
            c.glow(w, lamp, m * 0.15 * flick, Hsla { a: 0.36 * flick * k, ..warm });
            c.glow_ellipse(w, c.p(0.1, 0.925), bw * 0.08, bh * 0.035, hsla(0.1, 0.9, 0.64, 0.2 * k));
            dot(w, lamp, 3.8, warm);
            for b in 0..4u32 {
                let ang = secs * (2.2 + b as f32 * 0.5) + b as f32 * 1.6;
                let rx = 10. + b as f32 * 4.5;
                let ry = 5. + b as f32 * 2.2;
                dot(w, point(lamp.x + px(ang.cos() * rx), lamp.y + px(ang.sin() * ry + 3.)), 1.2, hsla(0.12, 0.8, 0.82, 0.55 * k));
            }
            // rumah kampung berjendela hangat + pohon cemara & daun pisang di kanan bawah
            let h_wall = hsla(0.08, 0.28, if dark { 0.24 } else { 0.42 }, 0.46 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.84, 0.855), size(px(bw * 0.11), px(bh * 0.12))), vgrad(h_wall, clear(h_wall))));
            poly(w, &[c.p(0.828, 0.855), c.p(0.865, 0.8), c.p(0.925, 0.8), c.p(0.962, 0.855)], roof);
            for wx in [0.862f32, 0.908] {
                let wp = c.p(wx + 0.011, 0.898);
                c.glow(w, wp, m * 0.045, hsla(0.11, 0.9, 0.65, 0.22 * k));
                w.paint_quad(fill(Bounds::new(c.p(wx, 0.885), size(px(bw * 0.022), px(bh * 0.028))), hsla(0.11, 0.92, 0.7, 0.65 * k)).corner_radii(px(1.5)));
            }
            c.pine_detailed(w, 0.962, 0.26, hsla(0.4, 0.38, if dark { 0.22 } else { 0.34 }, 0.42 * k), None);
            c.fern(w, 0.82, 0.97, -1.0, 0.075, hsla(0.36, 0.42, if dark { 0.26 } else { 0.36 }, 0.44 * k), 0.5);
            // pagar bambu rendah
            let mut fpb = PathBuilder::stroke(px(1.3));
            for (x0, x1) in [(0.172f32, 0.222f32), (0.775, 0.83)] {
                fpb.move_to(c.p(x0, 0.94));
                fpb.line_to(c.p(x1, 0.94));
                fpb.move_to(c.p(x0, 0.96));
                fpb.line_to(c.p(x1, 0.96));
                for s in 0..=4 {
                    let fx = x0 + (x1 - x0) * s as f32 / 4.;
                    fpb.move_to(c.p(fx, 0.928));
                    fpb.line_to(c.p(fx, 0.978));
                }
            }
            if let Ok(path) = fpb.build() {
                w.paint_path(path, Hsla { a: bamboo.a * 0.7, ..bamboo });
            }
            c.fireflies(w, 26, 0.48, 0.93, hsla(0.17, 0.9, 0.74, 0.62 * k), 705);
            c.ground(w, hsla(0.42, 0.36, if dark { 0.14 } else { 0.42 }, 0.18 * k), 0.09);
        }
        Scene::Classroom => {
            c.sky(w, hsla(0.11, 0.3, if dark { 0.2 } else { 0.76 }, if dark { 0.2 } else { 0.15 }), 0.62);
            // garis lis dinding di tepi kiri & kanan
            let trim = hsla(0.08, 0.3, if dark { 0.36 } else { 0.54 }, 0.26 * k);
            let mut lpb = PathBuilder::stroke(px(1.5));
            for (x0, x1) in [(0.0f32, 0.22f32), (0.78, 1.0)] {
                lpb.move_to(c.p(x0, 0.73));
                lpb.line_to(c.p(x1, 0.73));
                lpb.move_to(c.p(x0, 0.745));
                lpb.line_to(c.p(x1, 0.745));
            }
            if let Ok(path) = lpb.build() {
                w.paint_path(path, trim);
            }
            // jam dinding bulat di atas papan tulis
            let frame = hsla(0.08, 0.42, if dark { 0.44 } else { 0.46 }, 0.52 * k);
            let clk = c.p(0.115, 0.072);
            let cr = m * 0.032;
            w.paint_quad(
                fill(Bounds::new(point(clk.x - px(cr), clk.y - px(cr)), size(px(cr * 2.), px(cr * 2.))), hsla(0.1, 0.2, if dark { 0.26 } else { 0.94 }, 0.42 * k))
                    .corner_radii(px(cr))
                    .border_widths(px(2.))
                    .border_color(frame),
            );
            let mut cpb = PathBuilder::stroke(px(1.4));
            let min_a = -FRAC_PI_2 + secs * 0.08;
            let hr_a = -FRAC_PI_2 + 0.9 + secs * 0.008;
            cpb.move_to(clk);
            cpb.line_to(point(clk.x + px(hr_a.cos() * cr * 0.46), clk.y + px(hr_a.sin() * cr * 0.46)));
            cpb.move_to(clk);
            cpb.line_to(point(clk.x + px(min_a.cos() * cr * 0.68), clk.y + px(min_a.sin() * cr * 0.68)));
            if let Ok(path) = cpb.build() {
                w.paint_path(path, frame);
            }
            // papan tulis hijau rinci di kiri atas + rak penghapus & kapur
            let board_hi = hsla(0.41, 0.44, if dark { 0.26 } else { 0.34 }, 0.44 * k);
            let board_lo = hsla(0.42, 0.42, if dark { 0.18 } else { 0.26 }, 0.42 * k);
            let bb = Bounds::new(c.p(0.025, 0.135), size(px(bw * 0.18), px(bh * 0.26)));
            w.paint_quad(fill(bb, vgrad(board_hi, board_lo)).corner_radii(px(4.)).border_widths(px(3.)).border_color(frame));
            // rak kapur & penghapus menempel tepat di tepi atas rak (y=0.395)
            let tray = c.p(0.02, 0.395);
            w.paint_quad(fill(Bounds::new(tray, size(px(bw * 0.19), px(4.5))), frame).corner_radii(px(1.5)));
            w.paint_quad(fill(Bounds::new(point(c.p(0.045, 0.395).x, tray.y - px(5.)), size(px(15.), px(5.))), hsla(0.08, 0.35, 0.32, 0.55 * k)).corner_radii(px(1.)));
            w.paint_quad(fill(Bounds::new(point(c.p(0.078, 0.395).x, tray.y - px(2.5)), size(px(9.), px(2.5))), hsla(0., 0., 0.95, 0.55 * k)));
            w.paint_quad(fill(Bounds::new(point(c.p(0.095, 0.395).x, tray.y - px(2.5)), size(px(8.), px(2.5))), hsla(0.13, 0.8, 0.85, 0.5 * k)));
            // tulisan kapur + diagram segitiga + grafik kecil di papan
            let mut ch = PathBuilder::stroke(px(1.3));
            for i in 0..3 {
                let fy = 0.175 + i as f32 * 0.032;
                ch.move_to(c.p(0.042, fy));
                ch.line_to(c.p(0.115 - i as f32 * 0.012, fy));
            }
            // segitiga siku-siku
            ch.move_to(c.p(0.044, 0.355));
            ch.line_to(c.p(0.095, 0.355));
            ch.line_to(c.p(0.044, 0.295));
            ch.line_to(c.p(0.044, 0.355));
            // sumbu & kurva grafik kecil
            ch.move_to(c.p(0.125, 0.27));
            ch.line_to(c.p(0.125, 0.355));
            ch.line_to(c.p(0.188, 0.355));
            ch.move_to(c.p(0.128, 0.348));
            ch.curve_to(c.p(0.184, 0.285), c.p(0.155, 0.34));
            if let Ok(path) = ch.build() {
                w.paint_path(path, hsla(0., 0., 0.94, 0.38 * k));
            }
            // jendela kelas besar di kanan atas: langit + awan & burung luar digambar SEBELUM palang jendela
            let (wx, wy, ww, wh) = (0.8f32, 0.085f32, 0.168f32, 0.32f32);
            let wb = Bounds::new(c.p(wx, wy), size(px(bw * ww), px(bh * wh)));
            let sky_top = hsla(0.55, 0.68, if dark { 0.34 } else { 0.72 }, 0.42 * k);
            let sky_bot = hsla(0.54, 0.52, if dark { 0.44 } else { 0.88 }, 0.28 * k);
            let curtain = hsla(0.11, 0.25, 0.88, 0.22 * k);
            w.paint_quad(fill(wb, vgrad(sky_top, sky_bot)).corner_radii(px(6.)));
            let cl_t = (secs * 0.018 + 0.25).rem_euclid(1.0);
            let cl_fade = (cl_t * 5.0).min(1.0) * ((1.0 - cl_t) * 5.0).min(1.0);
            c.cloud(w, wx + 0.036 + cl_t * (ww - 0.072), wy + 0.08, bw * 0.026, bh * 0.013, hsla(0.55, 0.15, 0.98, 0.36 * cl_fade * k));
            let br_t = (secs * 0.055 + 0.6).rem_euclid(1.0);
            let br_fade = (br_t * 6.0).min(1.0) * ((1.0 - br_t) * 6.0).min(1.0);
            c.bird(w, wx + 0.018 + br_t * (ww - 0.036), wy + 0.125 + 0.008 * (secs * 2.2).sin(), 4.0, 0.3 + 0.3 * (secs * 4.6).sin(), hsla(0.58, 0.2, if dark { 0.84 } else { 0.32 }, 0.48 * br_fade * k));
            // kilau kaca, bingkai, palang mullion, ambang & tirai di atas langit luar
            poly(w, &[c.p(wx + ww * 0.12, wy), c.p(wx + ww * 0.28, wy), c.p(wx, wy + wh * 0.42), c.p(wx, wy + wh * 0.22)], hsla(0.55, 0.2, 0.98, 0.08 * k));
            w.paint_quad(fill(wb, gpui::transparent_black()).corner_radii(px(6.)).border_widths(px(3.)).border_color(frame));
            w.paint_quad(fill(Bounds::new(c.p(wx + ww * 0.5, wy), size(px(2.), px(bh * wh))), frame));
            w.paint_quad(fill(Bounds::new(c.p(wx, wy + wh * 0.5), size(px(bw * ww), px(2.))), frame));
            w.paint_quad(fill(Bounds::new(c.p(wx - 0.012, wy + wh), size(px(bw * (ww + 0.024)), px(5.))), frame).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(c.p(wx - 0.022, wy - 0.016), size(px(bw * (ww + 0.044)), px(3.))), frame).corner_radii(px(1.5)));
            let c_sw = 0.004 * (secs * 0.6).sin();
            poly(w, &[c.p(wx - 0.015, wy - 0.015), c.p(wx + 0.028, wy - 0.015), c.p(wx + 0.006 + c_sw, wy + wh + 0.03), c.p(wx - 0.022, wy + wh + 0.03)], curtain);
            poly(w, &[c.p(wx + ww - 0.028, wy - 0.015), c.p(wx + ww + 0.015, wy - 0.015), c.p(wx + ww + 0.022, wy + wh + 0.03), c.p(wx + ww - 0.006 + c_sw, wy + wh + 0.03)], curtain);
            // berkas sinar matahari masuk miring dari jendela kanan ke dalam kelas
            c.rays_from(w, 0.88, 0.24, -0.38, 0.52, 3, 0.26, hsla(0.13, 0.75, 0.86, 0.06 * k));
            // pesawat kertas melayang lembut melintasi bagian atas kelas
            let pa_x = c.wrap_x(0.15, 0.024, 0.08);
            let pa_y = 0.095 + 0.018 * (secs * 0.85).sin();
            let pa = c.p(pa_x, pa_y);
            let paper = hsla(0.12, 0.14, if dark { 0.92 } else { 0.98 }, 0.58 * k);
            let paper_sh = hsla(0.56, 0.18, if dark { 0.68 } else { 0.76 }, 0.52 * k);
            poly(w, &[point(pa.x + px(11.), pa.y), point(pa.x - px(9.), pa.y - px(5.5)), point(pa.x - px(5.), pa.y + px(1.5))], paper);
            poly(w, &[point(pa.x + px(11.), pa.y), point(pa.x - px(5.), pa.y + px(1.5)), point(pa.x - px(7.), pa.y + px(5.5))], paper_sh);
            // permukaan meja kayu solid di bawah tumpukan buku & vas pensil kiri bawah
            let desk_c = hsla(0.08, 0.4, if dark { 0.3 } else { 0.48 }, 0.56 * k);
            let desk_y = 0.962;
            w.paint_quad(fill(Bounds::new(c.p(0.0, desk_y), size(px(bw * 0.215), px(6.5))), frame).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(c.p(0.0, desk_y + 0.008), size(px(bw * 0.205), px(bh * 0.035))), desk_c));
            // tumpukan buku & vas pensil menapak tepat di atas meja
            for (i, (hue, wf)) in [(0.58f32, 0.085f32), (0.02, 0.078), (0.38, 0.072)].into_iter().enumerate() {
                let by = desk_y - (i as f32 + 1.0) * 0.02;
                w.paint_quad(fill(Bounds::new(c.p(0.035 + i as f32 * 0.004, by), size(px(bw * wf), px(bh * 0.019))), hsla(hue, 0.46, if dark { 0.44 } else { 0.5 }, 0.46 * k)).corner_radii(px(2.)));
            }
            let cup_x = 0.145;
            let cup_top = desk_y - 0.056;
            w.paint_quad(fill(Bounds::new(c.p(cup_x, cup_top), size(px(bw * 0.026), px(bh * 0.056))), hsla(0.08, 0.36, if dark { 0.44 } else { 0.54 }, 0.48 * k)).corner_radii(px(2.5)));
            let mut pen = PathBuilder::stroke(px(2.));
            pen.move_to(c.p(cup_x + 0.006, cup_top));
            pen.line_to(c.p(cup_x - 0.002, cup_top - 0.037));
            pen.move_to(c.p(cup_x + 0.014, cup_top));
            pen.line_to(c.p(cup_x + 0.017, cup_top - 0.043));
            pen.move_to(c.p(cup_x + 0.02, cup_top));
            pen.line_to(c.p(cup_x + 0.028, cup_top - 0.033));
            if let Ok(path) = pen.build() {
                w.paint_path(path, hsla(0.12, 0.72, 0.62, 0.52 * k));
            }
            c.rising(w, 18, 0.01, 0.016, 0.8, 1.3, hsla(0.13, 0.55, 0.9, 0.36 * k), 710);
            c.ground(w, hsla(0.08, 0.32, if dark { 0.26 } else { 0.6 }, 0.18 * k), 0.095);
        }
        Scene::SchoolYard => {
            c.sky(w, hsla(0.56, 0.64, if dark { 0.26 } else { 0.74 }, if dark { 0.22 } else { 0.16 }), 0.6);
            let cld = hsla(0.55, 0.15, if dark { 0.86 } else { 0.98 }, if dark { 0.22 } else { 0.26 });
            c.cloud_drift(w, 0.2, 0.12, 0.0045, bw * 0.082, bh * 0.034, cld);
            c.cloud_drift(w, 0.72, 0.15, 0.0035, bw * 0.072, bh * 0.03, cld);
            let bird_c = hsla(0.58, 0.2, if dark { 0.82 } else { 0.32 }, 0.42 * k);
            for i in 0..3u32 {
                let bx = (0.3 + i as f32 * 0.04 + secs * 0.015) % 1.06 - 0.03;
                c.bird(w, bx, 0.12 + i as f32 * 0.024, 5.2, 0.35 + 0.25 * (secs * 4.5 + i as f32).sin(), bird_c);
            }
            // siluet gedung sekolah beratap genteng & deretan jendela di kiri bawah
            let bldg = hsla(0.1, 0.22, if dark { 0.36 } else { 0.7 }, 0.4 * k);
            let roof = hsla(0.03, 0.58, if dark { 0.4 } else { 0.46 }, 0.48 * k);
            let win_c = hsla(0.56, 0.52, if dark { 0.54 } else { 0.78 }, 0.45 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.84), size(px(bw * 0.175), px(bh * 0.135))), vgrad(bldg, clear(bldg))));
            poly(w, &[c.p(-0.005, 0.84), c.p(0.02, 0.785), c.p(0.155, 0.785), c.p(0.185, 0.84)], roof);
            for j in 0..4 {
                w.paint_quad(fill(Bounds::new(c.p(0.018 + j as f32 * 0.036, 0.865), size(px(bw * 0.022), px(bh * 0.036))), win_c).corner_radii(px(1.5)));
            }
            // pohon rindang besar di kiri dengan bangku kayu di bawahnya
            c.tree(w, 0.172, 0.37, hsla(0.07, 0.36, 0.36, 0.46 * k), hsla(0.34, 0.5, if dark { 0.38 } else { 0.4 }, 0.4 * k), 715);
            let bench = hsla(0.07, 0.44, if dark { 0.36 } else { 0.42 }, 0.48 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.118, 0.918), size(px(bw * 0.088), px(4.))), bench).corner_radii(px(1.5)));
            w.paint_quad(fill(Bounds::new(c.p(0.118, 0.942), size(px(bw * 0.088), px(4.5))), bench).corner_radii(px(1.5)));
            let mut legs = PathBuilder::stroke(px(2.));
            for lx in [0.128f32, 0.196] {
                legs.move_to(c.p(lx, 0.918));
                legs.line_to(c.p(lx, 0.975));
            }
            if let Ok(path) = legs.build() {
                w.paint_path(path, bench);
            }
            // tiang bendera tinggi menapak tepat di atas tangga beton (y=0.924) & bendera berkibar di kanan
            let concrete = hsla(0.58, 0.1, if dark { 0.44 } else { 0.62 }, 0.42 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.815, 0.948), size(px(bw * 0.082), px(bh * 0.026))), concrete).corner_radii(px(1.5)));
            w.paint_quad(fill(Bounds::new(c.p(0.83, 0.924), size(px(bw * 0.052), px(bh * 0.024))), concrete).corner_radii(px(1.5)));
            let pole_c = hsla(0.0, 0.0, 0.62, 0.46 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.855, 0.14), size(px(3.), px(bh * (0.924 - 0.14)))), pole_c));
            let (fx_f, fy_f, wf_f, hf_f) = (0.855f32, 0.15f32, 0.105f32, 0.068f32);
            let steps = 10;
            let mut top_pts = Vec::with_capacity(steps * 2 + 2);
            let mut mid_pts = Vec::with_capacity(steps + 1);
            let mut bot_pts = Vec::with_capacity(steps * 2 + 2);
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                let dy = 0.008 * t * (secs * 2.6 + t * 5. + fx_f * 6.).sin();
                top_pts.push(c.p(fx_f + t * wf_f, fy_f + dy));
                mid_pts.push(c.p(fx_f + t * wf_f, fy_f + hf_f * 0.5 + dy));
                bot_pts.push(c.p(fx_f + t * wf_f, fy_f + hf_f + dy));
            }
            let mut f1 = top_pts;
            f1.extend(mid_pts.iter().rev().copied());
            poly(w, &f1, hsla(0.0, 0.82, 0.52, 0.52 * k));
            let mut f2 = mid_pts;
            f2.extend(bot_pts.iter().rev().copied());
            poly(w, &f2, hsla(0.0, 0.0, 0.96, if dark { 0.48 * k } else { 0.7 }));
            dot(w, c.p(0.856, 0.138), 3.2, hsla(0.12, 0.85, 0.64, 0.62 * k));
            // ring basket siluet di tepi kanan bawah
            let hoop = hsla(0.6, 0.14, if dark { 0.42 } else { 0.44 }, 0.46 * k);
            let mut hpb = PathBuilder::stroke(px(2.4));
            hpb.move_to(c.p(0.968, 0.975));
            hpb.line_to(c.p(0.968, 0.765));
            hpb.line_to(c.p(0.946, 0.765));
            if let Ok(path) = hpb.build() {
                w.paint_path(path, hoop);
            }
            w.paint_quad(fill(Bounds::new(c.p(0.932, 0.735), size(px(bw * 0.016), px(bh * 0.06))), hsla(0., 0., 0.9, 0.38 * k)).border_widths(px(1.5)).border_color(hoop));
            let mut net = PathBuilder::stroke(px(1.2));
            net.move_to(c.p(0.916, 0.778));
            net.line_to(c.p(0.934, 0.778));
            net.move_to(c.p(0.917, 0.778));
            net.line_to(c.p(0.922, 0.806));
            net.line_to(c.p(0.929, 0.806));
            net.line_to(c.p(0.933, 0.778));
            if let Ok(path) = net.build() {
                w.paint_path(path, hsla(0.04, 0.8, 0.56, 0.52 * k));
            }
            c.petals(w, 16, hsla(0.32, 0.54, if dark { 0.54 } else { 0.46 }, 0.42 * k), 716);
            c.ground(w, hsla(0.34, 0.42, if dark { 0.24 } else { 0.52 }, 0.16 * k), 0.085);
        }
        Scene::Library => {
            c.sky(w, hsla(0.07, 0.34, if dark { 0.17 } else { 0.68 }, if dark { 0.24 } else { 0.16 }), 0.68);
            // jendela lengkung tinggi samar di sudut atas dalam
            let arch_f = hsla(0.08, 0.3, if dark { 0.38 } else { 0.45 }, 0.24 * k);
            c.arch_window(w, 0.768, 0.04, 0.062, 0.22, hsla(0.11, 0.5, if dark { 0.36 } else { 0.84 }, 0.16 * k), clear(hsla(0.11, 0.4, 0.5, 0.16 * k)), arch_f);
            let wood = hsla(0.07, 0.42, if dark { 0.32 } else { 0.4 }, 0.48 * k);
            let wood_hi = hsla(0.08, 0.38, if dark { 0.42 } else { 0.5 }, 0.44 * k);
            let back = hsla(0.07, 0.36, if dark { 0.18 } else { 0.54 }, if dark { 0.3 } else { 0.16 });
            let palette = [0.98f32, 0.4, 0.61, 0.07, 0.11, 0.03];
            // 2 lemari buku tinggi berbingkai + crown molding + 4 rak penuh buku (termasuk buku miring)
            for (sx, off) in [(0.012f32, 0u32), (0.835, 50)] {
                let cw = 0.153;
                w.paint_quad(fill(Bounds::new(c.p(sx, 0.12), size(px(bw * cw), px(bh * 0.85))), vgrad(back, clear(back))).border_widths(px(2.5)).border_color(wood));
                // mahkota atas (crown molding 2 lapis)
                w.paint_quad(fill(Bounds::new(c.p(sx - 0.008, 0.102), size(px(bw * (cw + 0.016)), px(6.))), wood_hi).corner_radii(px(2.)));
                w.paint_quad(fill(Bounds::new(c.p(sx - 0.004, 0.114), size(px(bw * (cw + 0.008)), px(4.))), wood));
                for row in 0..4u32 {
                    let ry = 0.275 + row as f32 * 0.185;
                    w.paint_quad(fill(Bounds::new(c.p(sx, ry), size(px(bw * cw), px(4.5))), wood).corner_radii(px(1.5)));
                    let mut bx = sx + 0.007;
                    for i in 0..7u32 {
                        let sd = off + row * 11 + i;
                        let bwid = 0.013 + rnd(sd, 721) * 0.0065;
                        let bht = 0.068 + rnd(sd, 722) * 0.052;
                        if bx + bwid > sx + cw - 0.022 {
                            break;
                        }
                        let hue = palette[(sd as usize) % palette.len()];
                        let bcol = hsla(hue, if hue == 0.11 { 0.34 } else { 0.44 }, if dark { 0.42 } else { 0.46 }, 0.46 * k);
                        if i == 5 && (row + off) % 2 == 0 {
                            // buku miring bersandar
                            poly(
                                w,
                                &[c.p(bx + 0.004, ry), c.p(bx + 0.004 + bwid, ry), c.p(bx + 0.018 + bwid, ry - bht * 0.92), c.p(bx + 0.018, ry - bht * 0.92)],
                                bcol,
                            );
                        } else {
                            w.paint_quad(fill(Bounds::new(c.p(bx, ry - bht), size(px(bw * bwid), px(bh * bht))), bcol).corner_radii(px(1.2)));
                            // garis emas tipis di punggung buku
                            w.paint_quad(fill(Bounds::new(c.p(bx + 0.001, ry - bht * 0.78), size(px(bw * (bwid - 0.002).max(0.002)), px(1.4))), hsla(0.12, 0.75, 0.68, 0.32 * k)));
                        }
                        bx += bwid + 0.0025;
                    }
                }
            }
            // tangga geser kayu tipis di sisi lemari kanan
            let mut lad = PathBuilder::stroke(px(2.));
            lad.move_to(c.p(0.836, 0.125));
            lad.line_to(c.p(0.8, 0.96));
            lad.move_to(c.p(0.858, 0.125));
            lad.line_to(c.p(0.822, 0.96));
            for step in 1..8 {
                let t = step as f32 / 8.;
                let lx = 0.836 - 0.036 * t;
                let ly = 0.125 + 0.835 * t;
                lad.move_to(c.p(lx, ly));
                lad.line_to(c.p(lx + 0.022, ly));
            }
            if let Ok(path) = lad.build() {
                w.paint_path(path, wood_hi);
            }
            // meja baca kayu solid di kiri bawah sebagai alas lampu baca bankir
            let tbl_top = c.p(0.048, 0.946);
            w.paint_quad(fill(Bounds::new(tbl_top, size(px(bw * 0.168), px(6.5))), wood_hi).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(point(tbl_top.x + px(4.), tbl_top.y + px(6.)), size(px(bw * 0.16), px(bh * 0.015))), wood));
            w.paint_quad(fill(Bounds::new(point(c.p(0.062, 0.946).x, tbl_top.y + px(6.)), size(px(5.), px(bh * 0.058))), wood));
            w.paint_quad(fill(Bounds::new(point(c.p(0.198, 0.946).x, tbl_top.y + px(6.)), size(px(5.), px(bh * 0.058))), wood));
            // lampu baca bankir hijau klasik bertumpu kokoh di atas meja baca
            let lp = c.p(0.132, 0.848);
            let glow_a = (0.38 + 0.045 * (secs * 1.1).sin()) * k;
            c.glow(w, lp, m * 0.19, hsla(0.11, 0.92, 0.68, glow_a));
            c.glow_ellipse(w, point(c.p(0.132, 0.946).x, tbl_top.y + px(1.)), bw * 0.095, bh * 0.028, hsla(0.11, 0.9, 0.66, 0.24 * k));
            let brass = hsla(0.11, 0.62, if dark { 0.54 } else { 0.46 }, 0.56 * k);
            let stem_top = c.p(0.129, 0.858);
            w.paint_quad(fill(Bounds::new(stem_top, size(px(3.5), px((f32::from(tbl_top.y) - f32::from(stem_top.y)).max(8.)))), brass));
            w.paint_quad(fill(Bounds::new(point(c.p(0.105, 0.946).x, tbl_top.y - px(5.5)), size(px(bw * 0.054), px(6.))), brass).corner_radii(px(2.5)));
            poly(w, &[c.p(0.102, 0.822), c.p(0.162, 0.822), c.p(0.175, 0.86), c.p(0.089, 0.86)], hsla(0.39, 0.58, if dark { 0.4 } else { 0.36 }, 0.64 * k));
            // debu cahaya hangat & kilau halaman melayang lembut di sekitar sinar lampu
            for i in 0..6u32 {
                let ph = (secs * (0.045 + rnd(i, 725) * 0.03) + rnd(i, 726)).rem_euclid(1.0);
                let mx = 0.065 + rnd(i, 727) * 0.135 + 0.01 * (secs * 0.7 + i as f32).sin();
                let my = 0.92 - ph * 0.22;
                let fa = (ph * 5.0).min(1.0) * ((1.0 - ph) * 5.0).min(1.0);
                let mpt = c.p(mx, my);
                if i % 2 == 0 {
                    c.star_sparkle(w, mpt, 3.2, hsla(0.12, 0.88, 0.84, 0.48 * fa * k));
                } else {
                    dot(w, mpt, 1.4, hsla(0.11, 0.85, 0.82, 0.52 * fa * k));
                }
            }
            c.rising(w, 18, 0.01, 0.015, 0.8, 1.3, hsla(0.12, 0.72, 0.82, 0.36 * k), 724);
            c.ground(w, wood, 0.085);
        }
        Scene::Cafe => {
            c.sky(w, hsla(0.07, 0.36, if dark { 0.17 } else { 0.72 }, if dark { 0.24 } else { 0.16 }), 0.66);
            // 4 lampu gantung Edison berkap logam & sangkar kawat
            let warm = hsla(0.1, 0.94, 0.66, 1.);
            let cord = hsla(0.07, 0.25, if dark { 0.44 } else { 0.36 }, 0.48 * k);
            for (i, (fx, fy)) in [(0.08f32, 0.165f32), (0.175, 0.115), (0.825, 0.115), (0.92, 0.17)].into_iter().enumerate() {
                let sw = 0.0045 * (secs * 0.72 + i as f32 * 1.1).sin();
                let pt = c.p(fx + sw, fy);
                let mut pb = PathBuilder::stroke(px(1.4));
                pb.move_to(c.p(fx, 0.));
                pb.line_to(point(pt.x, pt.y - px(10.)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, cord);
                }
                poly(w, &[point(pt.x - px(5.), pt.y - px(12.)), point(pt.x + px(5.), pt.y - px(12.)), point(pt.x + px(13.), pt.y - px(3.)), point(pt.x - px(13.), pt.y - px(3.))], cord);
                let pulse = 0.92 + 0.08 * (secs * 1.3 + i as f32).sin();
                c.glow(w, pt, m * 0.11 * pulse, Hsla { a: 0.3 * pulse * k, ..warm });
                ellipse(w, point(pt.x, pt.y + px(3.)), 4.8, 7.2, Hsla { a: 0.72 * k, ..warm });
                arc_stroke(w, point(pt.x, pt.y + px(3.)), 9., 10., 0., PI, 0., 1.1, Hsla { a: cord.a * 0.75, ..cord });
            }
            // papan menu kapur di kiri atas
            let wood = hsla(0.07, 0.42, if dark { 0.34 } else { 0.42 }, 0.5 * k);
            let mb = Bounds::new(c.p(0.025, 0.255), size(px(bw * 0.162), px(bh * 0.235)));
            w.paint_quad(fill(mb, hsla(0.06, 0.16, if dark { 0.16 } else { 0.28 }, 0.44 * k)).corner_radii(px(4.)).border_widths(px(3.)).border_color(wood));
            let mut mpb = PathBuilder::stroke(px(1.3));
            mpb.move_to(c.p(0.055, 0.292));
            mpb.line_to(c.p(0.155, 0.292));
            for r in 0..4 {
                let ry = 0.33 + r as f32 * 0.028;
                mpb.move_to(c.p(0.042, ry));
                mpb.line_to(c.p(0.115 - (r % 2) as f32 * 0.015, ry));
                mpb.move_to(c.p(0.142, ry));
                mpb.line_to(c.p(0.168, ry));
            }
            if let Ok(path) = mpb.build() {
                w.paint_path(path, hsla(0.1, 0.25, 0.92, 0.38 * k));
            }
            // ikon cangkir kapur kecil di pojok papan menu
            w.paint_quad(fill(Bounds::new(c.p(0.092, 0.445), size(px(12.), px(9.))), hsla(0.1, 0.25, 0.92, 0.35 * k)).corner_radii(px(2.)));
            // rak kayu toples biji kopi & botol sirup di kiri bawah
            for ry in [0.74f32, 0.88] {
                w.paint_quad(fill(Bounds::new(c.p(0.022, ry), size(px(bw * 0.165), px(4.5))), wood).corner_radii(px(1.5)));
            }
            for (jx, fill_c) in [(0.036f32, hsla(0.06, 0.48, 0.3, 0.52 * k)), (0.072, hsla(0.08, 0.55, 0.38, 0.5 * k)), (0.108, hsla(0.05, 0.42, 0.26, 0.5 * k))] {
                w.paint_quad(fill(Bounds::new(c.p(jx, 0.682), size(px(bw * 0.028), px(bh * 0.058))), fill_c).corner_radii(px(3.)).border_widths(px(1.2)).border_color(hsla(0.1, 0.2, 0.82, 0.32 * k)));
            }
            for (bx, hue) in [(0.038f32, 0.07f32), (0.072, 0.11), (0.106, 0.38)] {
                w.paint_quad(fill(Bounds::new(c.p(bx, 0.808), size(px(bw * 0.022), px(bh * 0.072))), hsla(hue, 0.62, if dark { 0.46 } else { 0.48 }, 0.48 * k)).corner_radii(px(3.)));
                w.paint_quad(fill(Bounds::new(c.p(bx + 0.005, 0.786), size(px(bw * 0.012), px(bh * 0.022))), wood));
            }
            // jendela kafe di kanan atas dengan lampu jalan melintas samar & titik hujan lembut di kaca
            let wb = Bounds::new(c.p(0.81, 0.25), size(px(bw * 0.165), px(bh * 0.275)));
            w.paint_quad(fill(wb, vgrad(hsla(0.59, 0.42, if dark { 0.22 } else { 0.6 }, 0.36 * k), hsla(0.62, 0.36, if dark { 0.16 } else { 0.72 }, 0.24 * k))).corner_radii(px(5.)));
            // cahaya kendaraan & siluet jalanan lewat samar di luar kaca
            for p_i in 0..2u32 {
                let t = (secs * (0.048 + p_i as f32 * 0.022) + p_i as f32 * 0.52).rem_euclid(1.0);
                let fade = (t * 6.0).min(1.0) * ((1.0 - t) * 6.0).min(1.0);
                let lx = 0.825 + if p_i == 0 { t } else { 1.0 - t } * 0.135;
                let ly = 0.465 + p_i as f32 * 0.022;
                let lcol = if p_i == 0 { hsla(0.11, 0.92, 0.74, 0.34 * fade * k) } else { hsla(0.01, 0.82, 0.62, 0.28 * fade * k) };
                c.glow(w, c.p(lx, ly), 12.0, lcol);
                dot(w, c.p(lx, ly), 2.2, Hsla { a: (lcol.a * 1.8).min(0.7), ..lcol });
            }
            for i in 0..12u32 {
                let rx = 0.822 + rnd(i, 728) * 0.14;
                let ry = 0.262 + (rnd(i, 729) + secs * (0.025 + rnd(i, 730) * 0.02)) % 0.245;
                dot(w, c.p(rx, ry), 1.4, hsla(0.56, 0.45, 0.86, 0.38 * k));
            }
            w.paint_quad(fill(wb, gpui::transparent_black()).corner_radii(px(5.)).border_widths(px(3.)).border_color(wood));
            // meja/konter kayu kafe solid di kanan bawah sebagai alas cangkir & croissant
            let tbl_pt = c.p(0.905, 0.935);
            let tbl_y = tbl_pt.y;
            let counter_body = hsla(0.07, 0.38, if dark { 0.24 } else { 0.44 }, 0.56 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.79, 0.935), size(px(bw * 0.21), px(6.5))), wood).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(point(c.p(0.795, 0.935).x, tbl_y + px(6.)), size(px(bw * 0.205), px(bh * 0.07))), counter_body));
            // cangkir kopi berpegangan di atas lepek + croissant + 3 sulur uap sejajar rapi terhadap meja & pusat cangkir
            let cup = hsla(0.08, 0.28, if dark { 0.82 } else { 0.42 }, 0.54 * k);
            let cup_cx = tbl_pt.x;
            ellipse(w, point(cup_cx, tbl_y - px(2.5)), 21., 4.0, Hsla { a: cup.a * 0.8, ..cup });
            w.paint_quad(fill(Bounds::new(point(cup_cx - px(13.), tbl_y - px(25.)), size(px(26.), px(22.))), cup).corner_radii(px(5.)));
            arc_stroke(w, point(cup_cx + px(13.), tbl_y - px(14.)), 6.5, 6.5, -FRAC_PI_2, FRAC_PI_2, 0., 2.2, cup);
            // croissant kecil berlapis menapak di meja samping cangkir
            let cr_c = hsla(0.09, 0.68, if dark { 0.56 } else { 0.52 }, 0.54 * k);
            let crp = point(cup_cx - px(42.), tbl_y - px(6.5));
            rot_ellipse(w, crp, 12., 6.5, -0.18, cr_c);
            rot_ellipse(w, point(crp.x - px(9.), crp.y + px(3.)), 6.5, 4.2, -0.55, Hsla { l: cr_c.l * 0.88, ..cr_c });
            rot_ellipse(w, point(crp.x + px(9.), crp.y + px(3.)), 6.5, 4.2, 0.55, Hsla { l: cr_c.l * 0.88, ..cr_c });
            let mut spb = PathBuilder::stroke(px(1.7));
            for s in -1..=1 {
                let sx = cup_cx + px(s as f32 * 6.5);
                let wv = 5.5 * (secs * 1.3 + (s + 1) as f32 * 1.2).sin();
                spb.move_to(point(sx, tbl_y - px(28.)));
                spb.curve_to(point(sx + px(wv), tbl_y - px(82.)), point(sx - px(wv * 1.2), tbl_y - px(55.)));
            }
            if let Ok(path) = spb.build() {
                w.paint_path(path, hsla(0.1, 0.25, if dark { 0.92 } else { 0.48 }, 0.34 * k));
            }
            c.rising(w, 16, 0.01, 0.016, 0.8, 1.3, hsla(0.11, 0.72, 0.84, 0.32 * k), 731);
            c.ground(w, hsla(0.07, 0.42, if dark { 0.24 } else { 0.54 }, 0.2 * k), 0.095);
        }
        Scene::BedroomDay => {
            c.sky(w, hsla(0.11, 0.44, if dark { 0.22 } else { 0.78 }, if dark { 0.2 } else { 0.15 }), 0.62);
            let frame = hsla(0.08, 0.28, if dark { 0.52 } else { 0.5 }, 0.48 * k);
            let cur = hsla(0.55, 0.42, if dark { 0.58 } else { 0.82 }, 0.26 * k);
            // jendela besar di kanan atas: langit + matahari + awan & burung luar SEBELUM palang mullion
            let (wx, wy, ww, wh) = (0.795f32, 0.075f32, 0.172f32, 0.33f32);
            let wb = Bounds::new(c.p(wx, wy), size(px(bw * ww), px(bh * wh)));
            w.paint_quad(
                fill(wb, vgrad(hsla(0.55, 0.68, if dark { 0.36 } else { 0.72 }, 0.42 * k), hsla(0.13, 0.64, if dark { 0.46 } else { 0.86 }, 0.32 * k)))
                    .corner_radii(px(6.)),
            );
            c.sun_orb(w, 0.92, 0.14, m * 0.022, hsla(0.12, 0.92, 0.72, 0.52 * k));
            let cl_t = (secs * 0.016 + 0.3).rem_euclid(1.0);
            let cl_fade = (cl_t * 5.0).min(1.0) * ((1.0 - cl_t) * 5.0).min(1.0);
            c.cloud(w, wx + 0.036 + cl_t * (ww - 0.072), 0.2, bw * 0.028, bh * 0.013, hsla(0.55, 0.14, 0.98, 0.36 * cl_fade * k));
            let br_t = (secs * 0.052 + 0.15).rem_euclid(1.0);
            let br_fade = (br_t * 6.0).min(1.0) * ((1.0 - br_t) * 6.0).min(1.0);
            c.bird(w, wx + 0.018 + br_t * (ww - 0.036), 0.265 + 0.008 * (secs * 2.1).sin(), 4.0, 0.3 + 0.28 * (secs * 4.4).sin(), hsla(0.58, 0.22, if dark { 0.84 } else { 0.34 }, 0.46 * br_fade * k));
            poly(w, &[c.p(wx + ww * 0.12, wy), c.p(wx + ww * 0.28, wy), c.p(wx, wy + wh * 0.42), c.p(wx, wy + wh * 0.22)], hsla(0.55, 0.2, 0.98, 0.08 * k));
            w.paint_quad(fill(wb, gpui::transparent_black()).corner_radii(px(6.)).border_widths(px(3.)).border_color(frame));
            w.paint_quad(fill(Bounds::new(c.p(wx + ww * 0.5, wy), size(px(2.), px(bh * wh))), frame));
            w.paint_quad(fill(Bounds::new(c.p(wx, wy + wh * 0.5), size(px(bw * ww), px(2.))), frame));
            w.paint_quad(fill(Bounds::new(c.p(wx - 0.012, wy + wh), size(px(bw * (ww + 0.024)), px(5.))), frame).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(c.p(wx - 0.022, wy - 0.016), size(px(bw * (ww + 0.044)), px(3.))), frame).corner_radii(px(1.5)));
            let c_sw = 0.004 * (secs * 0.6).sin();
            poly(w, &[c.p(wx - 0.015, wy - 0.015), c.p(wx + 0.028, wy - 0.015), c.p(wx + 0.006 + c_sw, wy + wh + 0.03), c.p(wx - 0.022, wy + wh + 0.03)], cur);
            poly(w, &[c.p(wx + ww - 0.028, wy - 0.015), c.p(wx + ww + 0.015, wy - 0.015), c.p(wx + ww + 0.022, wy + wh + 0.03), c.p(wx + ww - 0.006 + c_sw, wy + wh + 0.03)], cur);
            c.rays_from(w, 0.88, 0.22, -0.38, 0.5, 3, 0.26, hsla(0.13, 0.8, 0.86, 0.065 * k));
            // tanaman gantung pot makrame di kiri atas
            let pot = c.p(0.098, 0.215);
            let mut mpb = PathBuilder::stroke(px(1.3));
            mpb.move_to(c.p(0.098, 0.));
            mpb.line_to(point(pot.x, pot.y - px(28.)));
            mpb.line_to(point(pot.x - px(12.), pot.y - px(3.)));
            mpb.move_to(point(pot.x, pot.y - px(28.)));
            mpb.line_to(point(pot.x + px(12.), pot.y - px(3.)));
            mpb.move_to(point(pot.x, pot.y - px(28.)));
            mpb.line_to(point(pot.x, pot.y - px(4.)));
            if let Ok(path) = mpb.build() {
                w.paint_path(path, hsla(0.1, 0.3, if dark { 0.75 } else { 0.48 }, 0.44 * k));
            }
            ellipse(w, pot, 15., 10.5, hsla(0.05, 0.48, 0.5, 0.52 * k));
            let leaf = hsla(0.35, 0.52, if dark { 0.46 } else { 0.4 }, 0.5 * k);
            for j in -2..=2 {
                let jf = j as f32;
                let sw = 3.5 * (secs * 0.85 + jf * 0.9).sin();
                let mut vpb = PathBuilder::stroke(px(1.6));
                let end = point(pot.x + px(jf * 9. + sw), pot.y + px(38. - jf.abs() * 5.));
                let ctrl = point(pot.x + px(jf * 6.), pot.y + px(18.));
                vpb.move_to(pot);
                vpb.curve_to(end, ctrl);
                if let Ok(path) = vpb.build() {
                    w.paint_path(path, leaf);
                }
                for lv in 1..=3 {
                    let t = lv as f32 / 3.2;
                    let lx = f32::from(pot.x) + (f32::from(end.x) - f32::from(pot.x)) * t;
                    let ly = f32::from(pot.y) + (f32::from(end.y) - f32::from(pot.y)) * t;
                    rot_ellipse(w, point(px(lx + 4.), px(ly)), 4.2, 2.4, 0.4, leaf);
                    rot_ellipse(w, point(px(lx - 4.), px(ly + 2.)), 4.0, 2.2, -0.4, Hsla { a: leaf.a * 0.85, ..leaf });
                }
            }
            // rak dinding kiri dengan 2 bingkai foto
            w.paint_quad(fill(Bounds::new(c.p(0.025, 0.49), size(px(bw * 0.158), px(4.5))), frame).corner_radii(px(1.5)));
            w.paint_quad(fill(Bounds::new(c.p(0.042, 0.415), size(px(bw * 0.048), px(bh * 0.072))), hsla(0.55, 0.32, if dark { 0.44 } else { 0.78 }, 0.36 * k)).corner_radii(px(2.)).border_widths(px(2.)).border_color(frame));
            poly(w, &[c.p(0.046, 0.482), c.p(0.062, 0.452), c.p(0.076, 0.472), c.p(0.086, 0.482)], hsla(0.35, 0.42, if dark { 0.38 } else { 0.48 }, 0.4 * k));
            poly(
                w,
                &[c.p(0.112, 0.488), c.p(0.155, 0.488), c.p(0.162, 0.428), c.p(0.119, 0.428)],
                hsla(0.08, 0.45, if dark { 0.48 } else { 0.74 }, 0.36 * k),
            );
            dot(w, c.p(0.142, 0.448), 4.2, hsla(0.12, 0.85, 0.72, 0.48 * k));
            // meja nakas kayu solid di sudut kiri bawah sebagai alas lampu tidur & buku
            let ns_top = c.p(0.025, 0.922);
            let ns_y = ns_top.y;
            let ns_body = hsla(0.08, 0.3, if dark { 0.28 } else { 0.54 }, 0.52 * k);
            w.paint_quad(fill(Bounds::new(ns_top, size(px(bw * 0.172), px(5.5))), frame).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(point(c.p(0.032, 0.922).x, ns_y + px(5.)), size(px(bw * 0.158), px(bh * 0.078))), ns_body));
            w.paint_quad(fill(Bounds::new(point(c.p(0.044, 0.922).x, ns_y + px(13.)), size(px(bw * 0.134), px(1.2))), Hsla { a: frame.a * 0.7, ..frame }));
            dot(w, point(c.p(0.111, 0.922).x, ns_y + px(21.)), 2.2, frame);
            // lampu tidur bulat tersambung rapat ke dudukan di atas nakas + tumpukan 2 buku
            let lmp_x = c.p(0.068, 0.922).x;
            let lmp = point(lmp_x, ns_y - px(27.));
            c.glow(w, lmp, m * 0.11, hsla(0.11, 0.88, 0.72, 0.24 * k));
            w.paint_quad(fill(Bounds::new(point(lmp_x - px(4.), ns_y - px(18.)), size(px(8.), px(14.))), frame).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(point(lmp_x - px(11.), ns_y - px(5.)), size(px(22.), px(5.))), frame).corner_radii(px(2.)));
            ellipse(w, lmp, 13., 12., hsla(0.11, 0.55, if dark { 0.78 } else { 0.84 }, 0.52 * k));
            w.paint_quad(fill(Bounds::new(point(c.p(0.112, 0.922).x, ns_y - px(9.)), size(px(bw * 0.066), px(9.))), hsla(0.56, 0.4, 0.52, 0.46 * k)).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(point(c.p(0.118, 0.922).x, ns_y - px(17.5)), size(px(bw * 0.058), px(8.5))), hsla(0.05, 0.48, 0.56, 0.46 * k)).corner_radii(px(2.)));
            // bantal / karpet hangat samar di kanan bawah
            ellipse(w, c.p(0.9, 0.955), bw * 0.11, bh * 0.042, hsla(0.09, 0.44, if dark { 0.42 } else { 0.74 }, 0.22 * k));
            c.rising(w, 20, 0.01, 0.015, 0.8, 1.3, hsla(0.12, 0.65, 0.88, 0.36 * k), 726);
            c.ground(w, hsla(0.09, 0.34, if dark { 0.26 } else { 0.66 }, 0.16 * k), 0.09);
        }
        Scene::StudyDesk => {
            c.sky(w, hsla(0.6, 0.24, if dark { 0.16 } else { 0.72 }, if dark { 0.22 } else { 0.15 }), 0.66);
            let metal = hsla(0.6, 0.16, if dark { 0.52 } else { 0.4 }, 0.52 * k);
            let wood = hsla(0.08, 0.36, if dark { 0.32 } else { 0.46 }, 0.48 * k);
            // rak buku kecil di kiri atas
            w.paint_quad(fill(Bounds::new(c.p(0.025, 0.22), size(px(bw * 0.155), px(4.5))), wood).corner_radii(px(1.5)));
            for (i, (hue, bh_f)) in [(0.58f32, 0.062f32), (0.04, 0.054), (0.36, 0.066), (0.12, 0.05)].into_iter().enumerate() {
                w.paint_quad(fill(Bounds::new(c.p(0.036 + i as f32 * 0.022, 0.22 - bh_f), size(px(bw * 0.018), px(bh * bh_f))), hsla(hue, 0.42, if dark { 0.46 } else { 0.5 }, 0.44 * k)).corner_radii(px(1.5)));
            }
            // permukaan meja belajar kayu solid di tepi kiri & kanan bawah
            let desk_y = c.p(0.0, 0.946).y;
            let desk_lo = hsla(0.08, 0.34, if dark { 0.22 } else { 0.42 }, 0.52 * k);
            for (dx, dw) in [(0.0f32, 0.225f32), (0.775, 0.225)] {
                w.paint_quad(fill(Bounds::new(point(c.p(dx, 0.946).x, desk_y), size(px(bw * dw), px(6.5))), wood).corner_radii(px(2.)));
                w.paint_quad(fill(Bounds::new(point(c.p(dx, 0.946).x, desk_y + px(6.)), size(px(bw * dw), px(bh * 0.06))), desk_lo));
            }
            // lampu meja arsitek berengsel 2 lengan + pegas + sorotan kerucut hangat di kiri
            let base = point(c.p(0.06, 0.946).x, desk_y - px(4.));
            let elbow = c.p(0.038, 0.72);
            let head = c.p(0.118, 0.555);
            let bulb = c.p(0.132, 0.592);
            let pulse = 0.94 + 0.06 * (secs * 1.1).sin();
            // sorotan kerucut cahaya ke meja
            let cone = hsla(0.11, 0.9, 0.7, 0.15 * pulse * k);
            poly(w, &[bulb, point(c.p(0.225, 0.946).x, desk_y), point(c.p(0.04, 0.946).x, desk_y)], agrad(165., cone, clear(cone)));
            c.glow(w, bulb, m * 0.2 * pulse, hsla(0.11, 0.9, 0.68, 0.36 * pulse * k));
            c.glow_ellipse(w, point(c.p(0.145, 0.946).x, desk_y + px(1.)), bw * 0.1, bh * 0.028, hsla(0.11, 0.88, 0.68, 0.22 * pulse * k));
            let mut lpb = PathBuilder::stroke(px(3.2));
            lpb.move_to(base);
            lpb.line_to(elbow);
            lpb.line_to(head);
            if let Ok(path) = lpb.build() {
                w.paint_path(path, metal);
            }
            // pegas paralel tipis
            let mut sp = PathBuilder::stroke(px(1.1));
            sp.move_to(point(base.x + px(5.), base.y - px(6.)));
            sp.line_to(point(elbow.x + px(5.), elbow.y));
            sp.move_to(point(elbow.x + px(4.), elbow.y - px(5.)));
            sp.line_to(point(head.x - px(4.), head.y + px(5.)));
            if let Ok(path) = sp.build() {
                w.paint_path(path, Hsla { a: metal.a * 0.65, ..metal });
            }
            dot(w, elbow, 4.5, metal);
            dot(w, head, 4., metal);
            w.paint_quad(fill(Bounds::new(point(c.p(0.03, 0.946).x, desk_y - px(6.5)), size(px(bw * 0.062), px(7.))), metal).corner_radii(px(3.)));
            poly(w, &[c.p(0.095, 0.54), c.p(0.152, 0.565), c.p(0.142, 0.618), c.p(0.088, 0.588)], metal);
            dot(w, bulb, 4., hsla(0.12, 0.95, 0.82, 0.82 * pulse * k));
            // jam dinding kanan atas dengan 12 penanda jam + 3 jarum
            let clk = c.p(0.898, 0.142);
            let cr = m * 0.046;
            w.paint_quad(
                fill(Bounds::new(point(clk.x - px(cr), clk.y - px(cr)), size(px(cr * 2.), px(cr * 2.))), hsla(0., 0., if dark { 0.22 } else { 0.94 }, 0.42 * k))
                    .corner_radii(px(cr))
                    .border_widths(px(2.2))
                    .border_color(metal),
            );
            let mut cpb = PathBuilder::stroke(px(1.3));
            for h in 0..12 {
                let a = h as f32 * TAU / 12.;
                let r0 = if h % 3 == 0 { cr * 0.72 } else { cr * 0.82 };
                cpb.move_to(point(clk.x + px(a.cos() * r0), clk.y + px(a.sin() * r0)));
                cpb.line_to(point(clk.x + px(a.cos() * cr * 0.92), clk.y + px(a.sin() * cr * 0.92)));
            }
            let hr_a = -FRAC_PI_2 + 1.2 + secs * 0.005;
            let mn_a = -FRAC_PI_2 + 2.8 + secs * 0.05;
            cpb.move_to(clk);
            cpb.line_to(point(clk.x + px(hr_a.cos() * cr * 0.45), clk.y + px(hr_a.sin() * cr * 0.45)));
            cpb.move_to(clk);
            cpb.line_to(point(clk.x + px(mn_a.cos() * cr * 0.68), clk.y + px(mn_a.sin() * cr * 0.68)));
            if let Ok(path) = cpb.build() {
                w.paint_path(path, metal);
            }
            let sec_a = -FRAC_PI_2 + secs * 0.65;
            let mut sec_pb = PathBuilder::stroke(px(1.));
            sec_pb.move_to(clk);
            sec_pb.line_to(point(clk.x + px(sec_a.cos() * cr * 0.75), clk.y + px(sec_a.sin() * cr * 0.75)));
            if let Ok(path) = sec_pb.build() {
                w.paint_path(path, hsla(0.0, 0.82, 0.6, 0.65 * k));
            }
            // papan gabus & 5 sticky notes warna pastel berskala proporsional di dalam papan
            let cb = Bounds::new(c.p(0.806, 0.285), size(px(bw * 0.17), px(bh * 0.24)));
            w.paint_quad(fill(cb, hsla(0.09, 0.34, if dark { 0.26 } else { 0.66 }, 0.34 * k)).corner_radii(px(4.)).border_widths(px(2.5)).border_color(wood));
            let ns = (bw * 0.042).min(bh * 0.072).clamp(10., 22.);
            for (fx, fy, hue) in [(0.816f32, 0.305f32, 0.14f32), (0.866, 0.312, 0.54), (0.916, 0.302, 0.94), (0.836, 0.405, 0.38), (0.896, 0.412, 0.76)] {
                let np = c.p(fx, fy);
                w.paint_quad(fill(Bounds::new(np, size(px(ns), px(ns))), hsla(hue, 0.68, if dark { 0.62 } else { 0.74 }, 0.46 * k)).corner_radii(px(2.)));
                dot(w, point(np.x + px(ns * 0.5), np.y + px(ns * 0.14)), (ns * 0.09).max(1.4), hsla(0.0, 0.78, 0.58, 0.65 * k));
                w.paint_quad(fill(Bounds::new(point(np.x + px(ns * 0.18), np.y + px(ns * 0.45)), size(px(ns * 0.64), px(1.4))), hsla(0., 0., 0.22, 0.28 * k)));
                w.paint_quad(fill(Bounds::new(point(np.x + px(ns * 0.18), np.y + px(ns * 0.64)), size(px(ns * 0.45), px(1.4))), hsla(0., 0., 0.22, 0.24 * k)));
            }
            // gelas pulpen & mug hangat beruap menapak kokoh di atas meja kanan bawah
            let pen_c = hsla(0.58, 0.28, if dark { 0.42 } else { 0.52 }, 0.48 * k);
            let pen_h = (bh * 0.056).clamp(20., 44.);
            let pen_top = desk_y - px(pen_h);
            w.paint_quad(fill(Bounds::new(point(c.p(0.825, 0.946).x, pen_top), size(px(bw * 0.026), px(pen_h))), pen_c).corner_radii(px(2.5)));
            let mut ppb = PathBuilder::stroke(px(1.8));
            ppb.move_to(point(c.p(0.832, 0.946).x, pen_top));
            ppb.line_to(point(c.p(0.824, 0.946).x, pen_top - px(20.)));
            ppb.move_to(point(c.p(0.842, 0.946).x, pen_top));
            ppb.line_to(point(c.p(0.849, 0.946).x, pen_top - px(18.)));
            if let Ok(path) = ppb.build() {
                w.paint_path(path, hsla(0.11, 0.75, 0.64, 0.52 * k));
            }
            let mug_w = 22.0f32;
            let mug_h = 20.0f32;
            let mug = point(c.p(0.895, 0.946).x, desk_y - px(mug_h));
            let mug_cx = mug.x + px(mug_w * 0.5);
            let mug_c = hsla(0.06, 0.5, if dark { 0.54 } else { 0.5 }, 0.52 * k);
            w.paint_quad(fill(Bounds::new(mug, size(px(mug_w), px(mug_h))), mug_c).corner_radii(px(3.5)));
            arc_stroke(w, point(mug.x + px(mug_w), mug.y + px(mug_h * 0.5)), 5.5, 5.5, -FRAC_PI_2, FRAC_PI_2, 0., 2., mug_c);
            let mut st = PathBuilder::stroke(px(1.4));
            for s in 0..2 {
                let sx = mug_cx + px((s as f32 - 0.5) * 7.0);
                let wv = 5.0 * (secs * 1.2 + s as f32 * 1.3).sin();
                st.move_to(point(sx, mug.y - px(2.)));
                st.curve_to(point(sx + px(wv), mug.y - px(52.)), point(sx - px(wv), mug.y - px(26.)));
            }
            if let Ok(path) = st.build() {
                w.paint_path(path, hsla(0.1, 0.22, if dark { 0.9 } else { 0.45 }, 0.3 * k));
            }
            // indikator lampu meja hangat & debu cahaya lembut melayang
            let led_on = 0.5 + 0.5 * (secs * 1.6).sin();
            dot(w, point(c.p(0.075, 0.946).x, desk_y - px(3.)), 1.6, hsla(0.38, 0.85, 0.62, 0.55 * led_on * k));
            c.rising(w, 16, 0.012, 0.018, 0.8, 1.3, hsla(0.12, 0.78, 0.84, 0.34 * k), 729);
            c.ground(w, hsla(0.08, 0.32, if dark { 0.24 } else { 0.56 }, 0.2 * k), 0.09);
        }
        Scene::Rooftop => {
            c.sky(w, hsla(0.74, 0.52, if dark { 0.19 } else { 0.58 }, if dark { 0.25 } else { 0.17 }), 0.7);
            c.stars_rich(w, 55, 0.44, 0.46, 730);
            c.shooting_star(w, 11.5, c.star_col, 731);
            c.crescent(w, 0.88, 0.125, m * 0.032, hsla(0.13, 0.5, 0.88, 0.68 * k));
            let ncld = hsla(0.72, 0.3, if dark { 0.42 } else { 0.72 }, 0.14 * k);
            c.cloud_drift(w, 0.18, 0.22, 0.004, bw * 0.1, bh * 0.024, ncld);
            c.cloud_drift(w, 0.66, 0.18, 0.003, bw * 0.09, bh * 0.02, ncld);
            // pesawat kecil berlampu berkedip melintas lambat di langit atas
            let px_f = ((secs * 0.016) % 1.24) - 0.12;
            let py_f = 0.105 + 0.008 * (secs * 0.2).sin();
            let plane = c.p(px_f, py_f);
            let mut trail = PathBuilder::stroke(px(1.));
            trail.move_to(point(plane.x - px(28.), plane.y));
            trail.line_to(plane);
            if let Ok(path) = trail.build() {
                w.paint_path(path, hsla(0.6, 0.2, 0.9, 0.2 * k));
            }
            let blink = 0.3 + 0.7 * ((secs * 2.4).sin() * 0.5 + 0.5);
            dot(w, plane, 1.8, hsla(0.0, 0.92, 0.65, 0.72 * blink * k));
            dot(w, point(plane.x - px(4.), plane.y + px(1.5)), 1.4, hsla(0.55, 0.4, 0.95, 0.55 * k));
            // 2 lapis skyline gedung kota
            c.buildings(w, hsla(0.7, 0.3, if dark { 0.2 } else { 0.56 }, 0.16 * k), hsla(0.11, 0.78, 0.66, 0.65), 10, false);
            c.buildings(w, hsla(0.68, 0.32, if dark { 0.25 } else { 0.48 }, 0.26 * k), hsla(0.11, 0.88, 0.7, 1.), 42, false);
            // menara tangki air klasik & unit AC di tepi kiri
            let steel = hsla(0.66, 0.16, if dark { 0.36 } else { 0.44 }, 0.48 * k);
            let tank_w = hsla(0.07, 0.34, if dark { 0.32 } else { 0.42 }, 0.48 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.032, 0.64), size(px(bw * 0.078), px(bh * 0.125))), tank_w).corner_radii(px(2.)));
            poly(w, &[c.p(0.024, 0.64), c.p(0.071, 0.585), c.p(0.118, 0.64)], steel);
            let mut legs = PathBuilder::stroke(px(2.));
            legs.move_to(c.p(0.044, 0.765));
            legs.line_to(c.p(0.032, 0.925));
            legs.move_to(c.p(0.098, 0.765));
            legs.line_to(c.p(0.11, 0.925));
            legs.move_to(c.p(0.04, 0.825));
            legs.line_to(c.p(0.104, 0.885));
            legs.move_to(c.p(0.102, 0.825));
            legs.line_to(c.p(0.038, 0.885));
            if let Ok(path) = legs.build() {
                w.paint_path(path, steel);
            }
            // unit AC menapak kokoh di lantai atap (y=0.925)
            w.paint_quad(fill(Bounds::new(c.p(0.132, 0.871), size(px(bw * 0.044), px(bh * 0.054))), steel).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(c.p(0.128, 0.923), size(px(bw * 0.052), px(3.5))), Hsla { a: steel.a * 0.9, ..steel }));
            dot(w, c.p(0.148, 0.898), 5.5, hsla(0.65, 0.18, if dark { 0.2 } else { 0.32 }, 0.45 * k));
            // tiang penyangga ramping di (0.21, 0.14..0.93) untuk menambatkan ujung kabel string lights
            let mut pole = PathBuilder::stroke(px(2.2));
            pole.move_to(c.p(0.21, 0.138));
            pole.line_to(c.p(0.21, 0.93));
            if let Ok(path) = pole.build() {
                w.paint_path(path, steel);
            }
            // string_lights pendek hangat di sudut kiri atas
            let mut swire = PathBuilder::stroke(px(1.2));
            swire.move_to(c.p(0.0, 0.24));
            swire.curve_to(c.p(0.21, 0.14), c.p(0.1, 0.24));
            if let Ok(path) = swire.build() {
                w.paint_path(path, hsla(0., 0., if dark { 0.6 } else { 0.38 }, 0.34 * k));
            }
            for i in 1..7u32 {
                let t = i as f32 / 7.;
                let bx = 0.21 * t;
                let by = 0.24 * (1. - t) + 0.14 * t + 0.03 * 4. * t * (1. - t);
                let tw = 0.7 + 0.3 * (secs * 1.4 + i as f32).sin();
                let pt = c.p(bx, by + 0.008);
                let col = hsla(0.1, 0.92, 0.68, 0.62 * tw * k);
                c.glow(w, pt, 12., Hsla { a: col.a * 0.42, ..col });
                dot(w, pt, 2.6, col);
            }
            // pagar besi atap rinci di kiri & kanan bawah
            let rail = hsla(0.66, 0.16, if dark { 0.48 } else { 0.42 }, 0.42 * k);
            let mut pb = PathBuilder::stroke(px(1.6));
            for (x0, x1) in [(0.0f32, 0.22f32), (0.78, 1.0)] {
                pb.move_to(c.p(x0, 0.875));
                pb.line_to(c.p(x1, 0.875));
                pb.move_to(c.p(x0, 0.965));
                pb.line_to(c.p(x1, 0.965));
                for t in 0..=8 {
                    let fx = x0 + (x1 - x0) * t as f32 / 8.;
                    pb.move_to(c.p(fx, 0.875));
                    pb.line_to(c.p(fx, 0.995));
                }
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, rail);
            }
            c.ground(w, hsla(0.7, 0.24, if dark { 0.16 } else { 0.48 }, 0.18 * k), 0.075);
        }
        Scene::CyberCity => {
            c.sky(w, hsla(0.76, 0.64, if dark { 0.15 } else { 0.48 }, if dark { 0.26 } else { 0.18 }), 0.74);
            c.glow_ellipse(w, c.p(0.1, 0.82), bw * 0.2, bh * 0.14, hsla(0.88, 0.9, 0.56, 0.16 * k));
            c.glow_ellipse(w, c.p(0.9, 0.82), bw * 0.2, bh * 0.14, hsla(0.52, 0.92, 0.56, 0.16 * k));
            // 2 lapis gedung pencakar langit futuristik + menara samping tinggi penopang papan reklame
            c.buildings(w, hsla(0.74, 0.42, if dark { 0.17 } else { 0.5 }, 0.18 * k), hsla(0.86, 0.85, 0.64, 0.65), 20, false);
            c.buildings(w, hsla(0.72, 0.42, if dark { 0.22 } else { 0.45 }, 0.28 * k), hsla(0.52, 0.95, 0.66, 1.), 35, true);
            let tower_c = hsla(0.74, 0.38, if dark { 0.14 } else { 0.38 }, if dark { 0.72 } else { 0.44 });
            let tower_hi = hsla(0.72, 0.34, if dark { 0.20 } else { 0.46 }, if dark { 0.66 } else { 0.4 });
            for (tx, ty, tw, accent_h) in [
                (0.0f32, 0.28f32, 0.092f32, 0.52f32),
                (0.096, 0.34, 0.102, 0.88),
                (0.806, 0.33, 0.098, 0.14),
                (0.908, 0.27, 0.092, 0.86),
            ] {
                w.paint_quad(fill(Bounds::new(c.p(tx, ty), size(px(bw * tw), px(bh * (1.0 - ty)))), hgrad(tower_c, tower_hi)));
                w.paint_quad(fill(Bounds::new(c.p(tx, ty), size(px(bw * tw), px(2.))), hsla(accent_h, 0.9, 0.64, 0.46 * k)));
            }
            // 4 papan reklame holografik neon terpasang kokoh dengan braket baja ke menara samping
            let signs = [
                (0.022f32, 0.42f32, 0.056f32, 0.18f32, 0.52f32),
                (0.105, 0.54, 0.088, 0.078, 0.88),
                (0.815, 0.48, 0.082, 0.084, 0.14),
                (0.922, 0.39, 0.056, 0.19, 0.86),
            ];
            let brk_c = hsla(0.7, 0.2, if dark { 0.44 } else { 0.34 }, 0.62 * k);
            for (idx, (sx, sy, sw, sh, hue)) in signs.into_iter().enumerate() {
                let mut brk = PathBuilder::stroke(px(1.8));
                let anchor_x = if idx < 2 { sx - 0.009 } else { sx + sw + 0.009 };
                let edge_x = if idx < 2 { sx } else { sx + sw };
                for by_f in [sy + sh * 0.2, sy + sh * 0.8] {
                    brk.move_to(c.p(anchor_x, by_f));
                    brk.line_to(c.p(edge_x, by_f));
                }
                if let Ok(path) = brk.build() {
                    w.paint_path(path, brk_c);
                }
                let pulse = 0.84 + 0.16 * (secs * 1.1 + idx as f32 * 1.4).sin();
                let nc = hsla(hue, 0.92, if dark { 0.62 } else { 0.48 }, 0.52 * pulse * k);
                c.glow_ellipse(w, c.p(sx + sw * 0.5, sy + sh * 0.5), bw * sw * 0.95, bh * sh * 0.85, Hsla { a: 0.2 * pulse * k, ..nc });
                w.paint_quad(fill(Bounds::new(c.p(sx, sy), size(px(bw * sw), px(bh * sh))), Hsla { a: 0.16 * pulse * k, ..nc }).corner_radii(px(3.)).border_widths(px(1.8)).border_color(nc));
                // garis teks neon samar di dalam papan
                let mut gpb = PathBuilder::stroke(px(1.4));
                for line in 0..3 {
                    let ly = sy + sh * (0.26 + line as f32 * 0.24);
                    gpb.move_to(c.p(sx + sw * 0.18, ly));
                    gpb.line_to(c.p(sx + sw * (0.82 - (line % 2) as f32 * 0.18), ly));
                }
                if let Ok(path) = gpb.build() {
                    w.paint_path(path, Hsla { a: 0.58 * pulse * k, ..nc });
                }
            }
            // 5 mobil terbang & drone neon berekor jejak cahaya melintas mulus di pita atas
            for (i, (fy, dir, spd, hue, sc)) in [
                (0.115f32, -1.0f32, 0.055f32, 0.14f32, 0.72f32),
                (0.145, 1.0, 0.09, 0.52, 1.0),
                (0.19, -1.0, 0.075, 0.96, 1.0),
                (0.23, 1.0, 0.11, 0.88, 1.0),
                (0.262, -1.0, 0.062, 0.54, 0.68),
            ]
            .into_iter()
            .enumerate()
            {
                let fx = c.wrap_x(i as f32 * 0.23, spd * dir, 0.10);
                let col = hsla(hue, 0.95, 0.68, 0.65 * sc * k);
                let tail_w = 0.075 * sc;
                let tail_x = if dir > 0. { fx - tail_w } else { fx };
                let grad = if dir > 0. { hgrad(clear(col), col) } else { hgrad(col, clear(col)) };
                w.paint_quad(fill(Bounds::new(c.p(tail_x, fy - 0.002), size(px(bw * tail_w), px(2.2 * sc))), grad));
                ellipse(w, c.p(fx, fy), 4.5 * sc, 2.2 * sc, col);
            }
            c.rain(w, 12000., 0.032, 0.1, 0.55, hsla(0.86, 0.85, if dark { 0.72 } else { 0.52 }, 0.26 * k), 735);
            // refleksi warna-warni basah di bawah
            c.water_shimmer(w, 0.1, 0.93, 0.99, 0.065, 6, hsla(0.88, 0.9, 0.64, 0.38 * k), 736);
            c.water_shimmer(w, 0.9, 0.93, 0.99, 0.065, 6, hsla(0.52, 0.92, 0.64, 0.38 * k), 737);
            c.ground(w, hsla(0.84, 0.62, if dark { 0.28 } else { 0.54 }, 0.18 * k), 0.08);
        }
        Scene::OldTown => {
            c.sky(w, hsla(0.08, 0.44, if dark { 0.21 } else { 0.68 }, if dark { 0.22 } else { 0.16 }), 0.64);
            c.stars(w, 28, 0.36, 0.36, 738);
            c.shooting_star(w, 13.0, c.star_col, 740);
            let ecld = hsla(0.08, 0.35, if dark { 0.52 } else { 0.86 }, 0.16 * k);
            c.cloud_drift(w, 0.22, 0.14, 0.0038, bw * 0.095, bh * 0.024, ecld);
            c.cloud_drift(w, 0.74, 0.18, 0.003, bw * 0.085, bh * 0.022, ecld);
            let stone = hsla(0.08, 0.28, if dark { 0.32 } else { 0.5 }, 0.42 * k);
            let roof = hsla(0.04, 0.38, if dark { 0.26 } else { 0.4 }, 0.48 * k);
            let win_top = hsla(0.11, 0.9, 0.7, 0.52 * k);
            let win_bot = hsla(0.09, 0.82, 0.56, 0.28 * k);
            // deretan bangunan beratap pelana runcing + jendela lengkung + cerobong + balkoni besi
            for (idx, (fx, wf, hf)) in [(0.01f32, 0.082f32, 0.23f32), (0.092, 0.075, 0.185), (0.832, 0.075, 0.195), (0.907, 0.084, 0.245)].into_iter().enumerate() {
                let top_y = 0.96 - hf;
                w.paint_quad(fill(Bounds::new(c.p(fx, top_y), size(px(bw * wf), px(bh * hf))), vgrad(stone, clear(stone))));
                poly(w, &[c.p(fx - 0.008, top_y), c.p(fx + wf * 0.5, top_y - 0.082), c.p(fx + wf + 0.008, top_y)], roof);
                if idx == 0 || idx == 3 {
                    let ch_x = fx + wf * 0.72;
                    w.paint_quad(fill(Bounds::new(c.p(ch_x, top_y - 0.08), size(px(bw * 0.014), px(bh * 0.05))), roof));
                    c.smoke_plume(w, ch_x + 0.007, top_y - 0.085, if idx == 0 { 0.018 } else { -0.018 }, 0.14, 5, hsla(0.09, 0.2, if dark { 0.8 } else { 0.55 }, 0.18 * k), 0.12, 739 + idx as u32);
                }
                c.arch_window(w, fx + wf * 0.26, top_y + 0.032, wf * 0.48, 0.068, win_top, win_bot, roof);
                // balkoni besi tipis pada bangunan tepi dalam
                if idx == 1 || idx == 2 {
                    let by = top_y + 0.105;
                    let mut bpb = PathBuilder::stroke(px(1.3));
                    bpb.move_to(c.p(fx + wf * 0.15, by));
                    bpb.line_to(c.p(fx + wf * 0.85, by));
                    bpb.move_to(c.p(fx + wf * 0.15, by + 0.022));
                    bpb.line_to(c.p(fx + wf * 0.85, by + 0.022));
                    for s in 0..=4 {
                        let bx = fx + wf * (0.15 + 0.7 * s as f32 / 4.);
                        bpb.move_to(c.p(bx, by));
                        bpb.line_to(c.p(bx, by + 0.022));
                    }
                    if let Ok(path) = bpb.build() {
                        w.paint_path(path, roof);
                    }
                }
            }
            // 2 lampu jalan besi tempa lengkung klasik di kiri & kanan
            let iron = hsla(0.08, 0.18, if dark { 0.26 } else { 0.3 }, 0.58 * k);
            let pulse = 0.92 + 0.08 * (secs * 1.25).sin();
            let warm = hsla(0.11, 0.92, 0.68, 0.52 * pulse * k);
            for (fx, dir) in [(0.185f32, 1.0f32), (0.815, -1.0)] {
                w.paint_quad(fill(Bounds::new(c.p(fx - 0.002, 0.73), size(px(3.), px(bh * 0.24))), iron));
                w.paint_quad(fill(Bounds::new(c.p(fx - 0.006, 0.93), size(px(bw * 0.014), px(bh * 0.04))), iron).corner_radii(px(2.)));
                arc_stroke(w, c.p(fx + dir * 0.012, 0.73), bw * 0.012, bh * 0.022, PI, TAU, 0., 2., iron);
                let arch_end = c.p(fx + dir * 0.024, 0.73);
                let lp = point(arch_end.x, arch_end.y + px(11.));
                c.glow(w, lp, m * 0.11 * pulse, Hsla { a: 0.34 * pulse * k, ..warm });
                c.glow_ellipse(w, c.p(fx + dir * 0.02, 0.968), bw * 0.075, bh * 0.022, hsla(0.11, 0.88, 0.66, 0.22 * k));
                poly(w, &[point(lp.x - px(4.5), lp.y - px(6.)), point(lp.x + px(4.5), lp.y - px(6.)), point(lp.x + px(3.5), lp.y + px(5.)), point(lp.x - px(3.5), lp.y + px(5.))], warm);
                poly(w, &[point(lp.x - px(6.), lp.y - px(6.)), point(lp.x, lp.y - px(11.)), point(lp.x + px(6.), lp.y - px(6.))], iron);
                // ngengat / kunang-kunang kecil mengitari cahaya lampu jalan
                for m_i in 0..2u32 {
                    let ang = secs * (2.1 + m_i as f32 * 0.7) + m_i as f32 * 2.4 + fx * 10.;
                    let mp = point(lp.x + px(ang.cos() * (11. + m_i as f32 * 5.)), lp.y + px(ang.sin() * (6. + m_i as f32 * 3.)));
                    dot(w, mp, 1.3, hsla(0.13, 0.85, 0.84, 0.62 * k));
                }
            }
            // jalan batu koblestone samar di tepi bawah
            let cob = hsla(0.08, 0.22, if dark { 0.34 } else { 0.48 }, 0.22 * k);
            for i in 0..14u32 {
                let side = if i < 7 { 0.02 + i as f32 * 0.032 } else { 0.78 + (i - 7) as f32 * 0.032 };
                ellipse(w, c.p(side, 0.972 + (i % 2) as f32 * 0.012), 11., 3.2, cob);
            }
            c.ground(w, hsla(0.08, 0.3, if dark { 0.2 } else { 0.5 }, 0.16 * k), 0.08);
        }
        Scene::TrainStation => {
            c.sky(w, hsla(0.6, 0.45, if dark { 0.2 } else { 0.64 }, if dark { 0.22 } else { 0.16 }), 0.64);
            c.stars(w, 22, 0.32, 0.32, 741);
            let steel = hsla(0.6, 0.18, if dark { 0.4 } else { 0.44 }, 0.44 * k);
            let steel_hi = hsla(0.6, 0.16, if dark { 0.56 } else { 0.36 }, 0.42 * k);
            // kanopi atap peron melengkung bergaris rusuk baja di kiri & kanan atas
            poly(w, &[c.p(0., 0.), c.p(0.24, 0.), c.p(0.19, 0.072), c.p(0., 0.115)], vgrad(steel, clear(steel)));
            poly(w, &[c.p(0.76, 0.), c.p(1., 0.), c.p(1., 0.115), c.p(0.81, 0.072)], vgrad(steel, clear(steel)));
            let mut rpb = PathBuilder::stroke(px(1.6));
            rpb.move_to(c.p(0., 0.115));
            rpb.curve_to(c.p(0.24, 0.), c.p(0.14, 0.088));
            rpb.move_to(c.p(1., 0.115));
            rpb.curve_to(c.p(0.76, 0.), c.p(0.86, 0.088));
            for s in 1..4 {
                let t = s as f32 / 4.;
                rpb.move_to(c.p(0.05 * s as f32, 0.));
                rpb.line_to(c.p(0.048 * s as f32, 0.11 * (1. - t * 0.45)));
                rpb.move_to(c.p(1. - 0.05 * s as f32, 0.));
                rpb.line_to(c.p(1. - 0.048 * s as f32, 0.11 * (1. - t * 0.45)));
            }
            if let Ok(path) = rpb.build() {
                w.paint_path(path, steel_hi);
            }
            // lampu peron hangat menggantung dengan kabel pendek dari tepi kanopi
            for lx in [0.055f32, 0.945] {
                let lp = c.p(lx, 0.125);
                let mut lcord = PathBuilder::stroke(px(1.3));
                lcord.move_to(c.p(lx, 0.098));
                lcord.line_to(lp);
                if let Ok(path) = lcord.build() {
                    w.paint_path(path, steel_hi);
                }
                c.glow(w, lp, m * 0.085, hsla(0.11, 0.88, 0.7, 0.28 * k));
                dot(w, lp, 3.2, hsla(0.11, 0.92, 0.78, 0.68 * k));
            }
            // jam stasiun gantung bundar di kiri atas
            let clk = c.p(0.145, 0.142);
            let cr = m * 0.032;
            let mut hng = PathBuilder::stroke(px(1.5));
            hng.move_to(c.p(0.145, 0.068));
            hng.line_to(point(clk.x, clk.y - px(cr)));
            let ma = -FRAC_PI_2 + secs * 0.12;
            hng.move_to(clk);
            hng.line_to(point(clk.x + px(ma.cos() * cr * 0.65), clk.y + px(ma.sin() * cr * 0.65)));
            hng.move_to(clk);
            hng.line_to(point(clk.x + px(cr * 0.4), clk.y - px(cr * 0.2)));
            w.paint_quad(fill(Bounds::new(point(clk.x - px(cr), clk.y - px(cr)), size(px(cr * 2.), px(cr * 2.))), hsla(0.1, 0.2, if dark { 0.88 } else { 0.96 }, 0.48 * k)).corner_radii(px(cr)).border_widths(px(2.)).border_color(steel_hi));
            if let Ok(path) = hng.build() {
                w.paint_path(path, steel_hi);
            }
            // tepi lantai peron jelas di atas rel (y=0.935) + garis kuning pengaman
            let plat_c = hsla(0.6, 0.16, if dark { 0.26 } else { 0.48 }, 0.56 * k);
            for (px0, pw_f) in [(0.0f32, 0.22f32), (0.78, 0.22)] {
                w.paint_quad(fill(Bounds::new(c.p(px0, 0.935), size(px(bw * pw_f), px(bh * 0.032))), plat_c).corner_radii(px(1.5)));
                w.paint_quad(fill(Bounds::new(c.p(px0, 0.936), size(px(bw * pw_f), px(2.))), hsla(0.13, 0.88, 0.64, 0.52 * k)));
            }
            // papan nama peron & tiang menapak hingga lantai peron (y=0.938)
            w.paint_quad(fill(Bounds::new(c.p(0.818, 0.73), size(px(bw * 0.082), px(bh * 0.044))), hsla(0.58, 0.55, if dark { 0.3 } else { 0.4 }, 0.48 * k)).corner_radii(px(3.)).border_widths(px(1.5)).border_color(steel_hi));
            w.paint_quad(fill(Bounds::new(c.p(0.832, 0.748), size(px(bw * 0.054), px(2.5))), hsla(0., 0., 0.95, 0.52 * k)));
            w.paint_quad(fill(Bounds::new(c.p(0.858, 0.774), size(px(2.5), px(bh * (0.938 - 0.774)))), steel));
            // sinyal 2 lampu sejajar dalam koordinat piksel terhadap rumah sinyal
            let sig_org = c.p(0.925, 0.61);
            let sig_bot = c.p(0.925, 0.938);
            w.paint_quad(fill(Bounds::new(point(sig_org.x + px(5.5), sig_org.y + px(26.)), size(px(3.), px((f32::from(sig_bot.y) - f32::from(sig_org.y) - 26.).max(10.)))), steel));
            w.paint_quad(fill(Bounds::new(sig_org, size(px(14.), px(28.))), hsla(0.6, 0.15, 0.2, 0.55 * k)).corner_radii(px(4.)));
            let g_on = 0.25 + 0.75 * ((secs * 0.55).sin() * 0.5 + 0.5);
            let y_on = 1.15 - g_on;
            let green = hsla(0.36, 0.88, 0.58, 0.7 * g_on * k);
            let amber = hsla(0.12, 0.92, 0.6, 0.7 * y_on.clamp(0.15, 1.) * k);
            let g_pt = point(sig_org.x + px(7.), sig_org.y + px(8.));
            let y_pt = point(sig_org.x + px(7.), sig_org.y + px(20.));
            c.glow(w, g_pt, m * 0.04, Hsla { a: green.a * 0.5, ..green });
            dot(w, g_pt, 3.6, green);
            dot(w, y_pt, 3.6, amber);
            // kabel listrik aliran atas (catenary) di atas pantograf kereta + rel bawah
            let mut cat = PathBuilder::stroke(px(1.0));
            cat.move_to(c.p(0., 0.885));
            cat.line_to(c.p(1., 0.885));
            cat.move_to(c.p(0., 0.864));
            cat.curve_to(c.p(0.5, 0.864), c.p(0.25, 0.882));
            cat.curve_to(c.p(1., 0.864), c.p(0.75, 0.882));
            if let Ok(path) = cat.build() {
                w.paint_path(path, Hsla { a: steel_hi.a * 0.55, ..steel_hi });
            }
            let mut rail = PathBuilder::stroke(px(1.3));
            rail.move_to(c.p(0., 0.978));
            rail.line_to(c.p(1., 0.978));
            if let Ok(path) = rail.build() {
                w.paint_path(path, Hsla { a: steel.a * 0.65, ..steel });
            }
            // siluet kereta ekspres 3 gerbong melintas tenang (wrap -0.65..1.15 agar sorot lampu tak pop-in)
            let tx = (secs * 0.068).rem_euclid(1.80) - 0.65;
            let tr = hsla(0.58, 0.34, if dark { 0.36 } else { 0.44 }, 0.42 * k);
            let stripe = hsla(0.05, 0.75, 0.56, 0.5 * k);
            let beam = hsla(0.12, 0.9, 0.78, 0.24 * k);
            let head_x = tx + 0.445;
            poly(w, &[c.p(head_x, 0.942), c.p(head_x + 0.12, 0.905), c.p(head_x + 0.12, 0.978)], hgrad(beam, clear(beam)));
            for car in 0..3 {
                let cx = tx + car as f32 * 0.15;
                w.paint_quad(fill(Bounds::new(c.p(cx, 0.908), size(px(bw * 0.144), px(bh * 0.068))), tr).corner_radii(px(4.)));
                w.paint_quad(fill(Bounds::new(c.p(cx + 0.004, 0.954), size(px(bw * 0.136), px(2.5))), stripe));
                for j in 0..4 {
                    w.paint_quad(fill(Bounds::new(c.p(cx + 0.012 + j as f32 * 0.031, 0.922), size(px(bw * 0.022), px(bh * 0.024))), hsla(0.12, 0.88, 0.74, 0.62 * k)).corner_radii(px(1.5)));
                }
                if car == 1 {
                    let mut panto = PathBuilder::stroke(px(1.3));
                    panto.move_to(c.p(cx + 0.06, 0.908));
                    panto.line_to(c.p(cx + 0.072, 0.886));
                    panto.line_to(c.p(cx + 0.084, 0.908));
                    panto.move_to(c.p(cx + 0.058, 0.886));
                    panto.line_to(c.p(cx + 0.086, 0.886));
                    if let Ok(path) = panto.build() {
                        w.paint_path(path, steel_hi);
                    }
                }
            }
            c.ground(w, steel, 0.055);
        }
        Scene::Harbor => {
            c.sky(w, hsla(0.59, 0.52, if dark { 0.19 } else { 0.64 }, if dark { 0.24 } else { 0.16 }), 0.64);
            c.stars_rich(w, 46, 0.42, 0.44, 740);
            let hcld = hsla(0.58, 0.24, if dark { 0.56 } else { 0.86 }, 0.16 * k);
            c.cloud_drift(w, 0.22, 0.15, 0.004, bw * 0.09, bh * 0.026, hcld);
            c.cloud_drift(w, 0.72, 0.19, 0.003, bw * 0.08, bh * 0.022, Hsla { a: hcld.a * 0.8, ..hcld });
            c.birds_flock(w, 4, 0.2, 0.015, 1.0, 5.5, hsla(0.58, 0.16, if dark { 0.84 } else { 0.34 }, 0.44 * k), 744);
            // siluet derek kontainer (crane) di tepi kiri
            let crane = hsla(0.6, 0.22, if dark { 0.28 } else { 0.42 }, 0.44 * k);
            let mut cpb = PathBuilder::stroke(px(2.2));
            cpb.move_to(c.p(0.032, 0.86));
            cpb.line_to(c.p(0.048, 0.54));
            cpb.line_to(c.p(0.074, 0.54));
            cpb.line_to(c.p(0.088, 0.86));
            cpb.move_to(c.p(0.015, 0.58));
            cpb.line_to(c.p(0.165, 0.56));
            cpb.move_to(c.p(0.06, 0.54));
            cpb.line_to(c.p(0.155, 0.56));
            cpb.move_to(c.p(0.145, 0.56));
            cpb.line_to(c.p(0.145, 0.68));
            if let Ok(path) = cpb.build() {
                w.paint_path(path, crane);
            }
            // lampu kota pelabuhan jauh di horizon kanan
            let city_c = hsla(0.6, 0.26, if dark { 0.24 } else { 0.44 }, 0.34 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.79, 0.812), size(px(bw * 0.21), px(bh * 0.048))), vgrad(city_c, clear(city_c))));
            for i in 0..8u32 {
                let lx = 0.805 + i as f32 * 0.024;
                let tw = 0.65 + 0.35 * (secs * 1.1 + i as f32 * 1.4).sin();
                dot(w, c.p(lx, 0.822 + (i % 2) as f32 * 0.008), 1.8, hsla(0.11, 0.9, 0.72, 0.55 * tw * k));
            }
            // dermaga kayu rinci, tiang tambat, tali tambang & lampu dermaga di kiri bawah
            let pier = hsla(0.07, 0.34, if dark { 0.3 } else { 0.38 }, 0.48 * k);
            w.paint_quad(fill(Bounds::new(c.p(0., 0.855), size(px(bw * 0.2), px(6.5))), pier));
            for fx in [0.035f32, 0.095, 0.155, 0.192] {
                w.paint_quad(fill(Bounds::new(c.p(fx, 0.836), size(px(5.5), px(bh * 0.165))), pier));
            }
            let mut rope = PathBuilder::stroke(px(1.4));
            rope.move_to(c.p(0.038, 0.842));
            rope.curve_to(c.p(0.098, 0.842), c.p(0.068, 0.875));
            rope.move_to(c.p(0.098, 0.842));
            rope.curve_to(c.p(0.158, 0.842), c.p(0.128, 0.875));
            if let Ok(path) = rope.build() {
                w.paint_path(path, hsla(0.1, 0.38, if dark { 0.52 } else { 0.44 }, 0.46 * k));
            }
            let lamp_p = c.p(0.182, 0.732);
            w.paint_quad(fill(Bounds::new(c.p(0.18, 0.732), size(px(2.5), px(bh * 0.125))), pier));
            let warm = hsla(0.11, 0.92, 0.68, 0.5 * k);
            c.glow(w, lamp_p, m * 0.095, Hsla { a: 0.32 * k, ..warm });
            dot(w, lamp_p, 3.6, warm);
            // perahu kecil mengangguk pelan di air kanan bawah + lampu navigasi merah & hijau
            let bob = 0.006 * (secs * 1.25).sin();
            let by = 0.858 + bob;
            let hull = hsla(0.6, 0.25, if dark { 0.26 } else { 0.38 }, 0.54 * k);
            poly(w, &[c.p(0.818, by), c.p(0.916, by), c.p(0.902, by + 0.028), c.p(0.832, by + 0.028)], hull);
            w.paint_quad(fill(Bounds::new(c.p(0.848, by - 0.024), size(px(bw * 0.038), px(bh * 0.024))), hull).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(c.p(0.856, by - 0.018), size(px(bw * 0.022), px(bh * 0.011))), hsla(0.12, 0.9, 0.74, 0.68 * k)));
            dot(w, c.p(0.822, by - 0.004), 2.2, hsla(0.0, 0.92, 0.6, 0.72 * k));
            dot(w, c.p(0.912, by - 0.004), 2.2, hsla(0.36, 0.88, 0.56, 0.72 * k));
            // perahu layar melintas tenang di pelabuhan
            let sb_x = c.wrap_x(0.42, 0.0075, 0.08);
            c.sailboat(w, sb_x, 0.858, (m * 0.018).clamp(8., 14.), 1.0, hull, hsla(0.11, 0.2, 0.92, 0.48 * k), 0.7);
            // 3 lapis ombak tenang + pantulan lampu di air
            c.wave(w, 0.855, 0.006, 11., 0.38, 0., hsla(0.57, 0.52, if dark { 0.32 } else { 0.54 }, 0.22 * k));
            c.wave(w, 0.902, 0.007, 14., 0.48, 1.5, hsla(0.59, 0.5, if dark { 0.26 } else { 0.48 }, 0.24 * k));
            c.wave(w, 0.948, 0.006, 16., 0.56, 3.0, hsla(0.61, 0.48, if dark { 0.2 } else { 0.42 }, 0.26 * k));
            c.water_shimmer(w, 0.182, 0.87, 0.98, 0.038, 8, hsla(0.11, 0.9, 0.7, 0.44 * k), 742);
            c.water_shimmer(w, 0.87, 0.89, 0.98, 0.045, 7, hsla(0.11, 0.85, 0.68, 0.36 * k), 743);
        }
        Scene::Lighthouse => {
            c.sky(w, hsla(0.62, 0.52, if dark { 0.16 } else { 0.52 }, if dark { 0.25 } else { 0.17 }), 0.68);
            c.stars_rich(w, 50, 0.44, 0.46, 745);
            c.cloud_drift(w, 0.34, 0.22, 0.0045, bw * 0.1, bh * 0.028, hsla(0.62, 0.25, if dark { 0.42 } else { 0.78 }, 0.16 * k));
            c.cloud_drift(w, 0.76, 0.18, 0.0035, bw * 0.09, bh * 0.026, hsla(0.62, 0.25, if dark { 0.4 } else { 0.76 }, 0.16 * k));
            c.birds_flock(w, 4, 0.24, 0.016, -1.0, 5.6, hsla(0.6, 0.18, if dark { 0.82 } else { 0.34 }, 0.44 * k), 747);
            // berkas cahaya sorot kembar menyapu perlahan memutar
            let lamp = c.p(0.088, 0.468);
            let sweep = (secs * 0.42).sin();
            let sw_y = 0.085 * sweep;
            let reach = 0.44 + 0.12 * (secs * 0.42).cos().abs();
            let beam = hsla(0.13, 0.88, 0.78, 0.16 * k);
            poly(w, &[lamp, c.p(0.088 + reach, 0.27 + sw_y), c.p(0.088 + reach, 0.43 + sw_y)], hgrad(beam, clear(beam)));
            poly(w, &[lamp, c.p(0.0, 0.38 - sw_y * 0.4), c.p(0.0, 0.49 - sw_y * 0.4)], hgrad(clear(beam), Hsla { a: beam.a * 0.7, ..beam }));
            // tebing batu karang curam di kiri bawah
            let rock = hsla(0.62, 0.22, if dark { 0.22 } else { 0.36 }, 0.52 * k);
            let rock_hi = hsla(0.6, 0.2, if dark { 0.3 } else { 0.45 }, 0.44 * k);
            poly(w, &[c.p(0., 0.99), c.p(0., 0.79), c.p(0.06, 0.785), c.p(0.135, 0.82), c.p(0.185, 0.92), c.p(0.16, 0.99)], rock);
            poly(w, &[c.p(0.06, 0.785), c.p(0.135, 0.82), c.p(0.11, 0.96), c.p(0.04, 0.96)], vgrad(rock_hi, clear(rock_hi)));
            // menara mercusuar rinci belang merah-putih 3 garis
            let tower = hsla(0.0, 0.0, if dark { 0.82 } else { 0.86 }, 0.54 * k);
            let stripe = hsla(0.0, 0.74, if dark { 0.5 } else { 0.46 }, 0.56 * k);
            poly(w, &[c.p(0.052, 0.815), c.p(0.068, 0.495), c.p(0.108, 0.495), c.p(0.124, 0.815)], tower);
            for (y0, y1) in [(0.74f32, 0.685f32), (0.635, 0.585), (0.54, 0.505)] {
                let t0 = (0.815 - y0) / 0.32;
                let t1 = (0.815 - y1) / 0.32;
                let lx0 = 0.052 + 0.016 * t0;
                let rx0 = 0.124 - 0.016 * t0;
                let lx1 = 0.052 + 0.016 * t1;
                let rx1 = 0.124 - 0.016 * t1;
                poly(w, &[c.p(lx0, y0), c.p(lx1, y1), c.p(rx1, y1), c.p(rx0, y0)], stripe);
            }
            // jendela kecil vertikal, balkon galeri, rumah kaca lentera & kubah lancip
            for wy in [0.648f32, 0.554] {
                w.paint_quad(fill(Bounds::new(c.p(0.084, wy), size(px(bw * 0.008), px(bh * 0.022))), hsla(0.12, 0.9, 0.74, 0.65 * k)).corner_radii(px(1.)));
            }
            w.paint_quad(fill(Bounds::new(c.p(0.058, 0.49), size(px(bw * 0.06), px(4.5))), rock_hi).corner_radii(px(1.5)));
            w.paint_quad(fill(Bounds::new(c.p(0.072, 0.452), size(px(bw * 0.032), px(bh * 0.038))), hsla(0.13, 0.92, 0.8, 0.62 * k)).border_widths(px(1.5)).border_color(rock_hi));
            poly(w, &[c.p(0.066, 0.452), c.p(0.088, 0.415), c.p(0.11, 0.452)], stripe);
            c.glow(w, lamp, m * 0.1, hsla(0.13, 0.94, 0.78, 0.48 * k));
            // perahu layar melintas mulus di cakrawala laut
            let ship_x = c.wrap_x(0.84, -0.0085, 0.08);
            c.sailboat(w, ship_x, 0.854, (m * 0.019).clamp(8., 14.), -1.0, rock_hi, hsla(0.0, 0.0, 0.9, 0.42 * k), 1.3);
            // 3 lapis ombak berbusa putih tipis + water_shimmer
            c.wave(w, 0.862, 0.009, 13., 0.52, 0., hsla(0.6, 0.52, if dark { 0.3 } else { 0.5 }, 0.24 * k));
            c.wave(w, 0.908, 0.01, 15., 0.62, 1.4, hsla(0.61, 0.5, if dark { 0.24 } else { 0.44 }, 0.26 * k));
            c.wave(w, 0.952, 0.008, 17., 0.7, 2.8, hsla(0.62, 0.48, if dark { 0.18 } else { 0.38 }, 0.28 * k));
            let mut foam = PathBuilder::stroke(px(1.3));
            for s in 0..=40 {
                let fx = s as f32 / 40.;
                let fy = 0.908 + 0.01 * (fx * 15. + secs * 0.62 + 1.4).sin();
                if s == 0 {
                    foam.move_to(c.p(fx, fy));
                } else {
                    foam.line_to(c.p(fx, fy));
                }
            }
            if let Ok(path) = foam.build() {
                w.paint_path(path, hsla(0.58, 0.24, 0.96, 0.24 * k));
            }
            c.water_shimmer(w, 0.28 + 0.08 * sweep, 0.88, 0.98, 0.08, 8, hsla(0.13, 0.85, 0.82, 0.34 * k), 746);
        }
        Scene::Temple => {
            c.sky(w, hsla(0.09, 0.62, if dark { 0.24 } else { 0.7 }, if dark { 0.24 } else { 0.17 }), 0.64);
            c.glow_ellipse(w, c.p(0.14, 0.2), bw * 0.22, bh * 0.16, hsla(0.1, 0.9, 0.65, 0.2 * k));
            c.sun_orb(w, 0.14, 0.17, m * 0.052, hsla(0.1, 0.92, 0.66, 0.52 * k));
            c.rays(w, 0.08, 3, 0.075, hsla(0.11, 0.85, 0.8, 0.06 * k));
            // pegunungan fajar jauh & lapisan kabut pagi
            let mt = hsla(0.04, 0.32, if dark { 0.28 } else { 0.56 }, if dark { 0.24 } else { 0.15 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.78), (0.12, 0.68), (0.24, 0.77), (0.36, 0.86), (0.68, 0.86), (0.8, 0.71), (0.91, 0.66), (1.0, 0.75)],
                mt,
                clear(mt),
            );
            c.mist_band(w, 0.8, 0.008, 0.05, 0.18, hsla(0.11, 0.35, 0.9, 0.14 * k), 0.2);
            // 2 pohon kamboja/beringin jauh
            c.tree(w, 0.195, 0.2, hsla(0.07, 0.32, 0.32, 0.36 * k), hsla(0.32, 0.38, if dark { 0.3 } else { 0.42 }, 0.32 * k), 747);
            c.tree(w, 0.775, 0.19, hsla(0.07, 0.32, 0.32, 0.36 * k), hsla(0.32, 0.38, if dark { 0.3 } else { 0.42 }, 0.32 * k), 748);
            // candi batu megah rinci 5 tingkat di kanan
            let stone = hsla(0.08, 0.22, if dark { 0.34 } else { 0.42 }, 0.48 * k);
            let stone_hi = hsla(0.09, 0.28, if dark { 0.46 } else { 0.54 }, 0.44 * k);
            let niche = hsla(0.07, 0.22, if dark { 0.18 } else { 0.28 }, 0.5 * k);
            for tier in 0..5 {
                let tf = tier as f32;
                let wf = 0.195 - tf * 0.03;
                let fy = 0.935 - tf * 0.05;
                let x0 = 0.892 - wf * 0.5;
                w.paint_quad(fill(Bounds::new(c.p(x0, fy), size(px(bw * wf), px(bh * 0.052))), vgrad(stone, Hsla { l: stone.l * 0.78, ..stone })).corner_radii(px(1.5)));
                // lis ukiran atas tiap undakan
                w.paint_quad(fill(Bounds::new(c.p(x0 - 0.004, fy), size(px(bw * (wf + 0.008)), px(2.5))), stone_hi));
                // stupa kecil di tepi kiri & kanan tiap tingkat
                for sx in [x0 + 0.008, x0 + wf - 0.008] {
                    poly(w, &[c.p(sx - 0.005, fy), c.p(sx, fy - 0.022), c.p(sx + 0.005, fy)], stone_hi);
                }
                // relung lengkung di tingkat bawah & tengah
                if tier == 0 || tier == 2 {
                    ellipse(w, c.p(0.892, fy + 0.02), bw * 0.011, bh * 0.014, niche);
                    w.paint_quad(fill(Bounds::new(c.p(0.881, fy + 0.02), size(px(bw * 0.022), px(bh * 0.03))), niche));
                }
            }
            // stupa / puncak ratna utama menapak langsung di atas tingkat 4 (y=0.735)
            ellipse(w, c.p(0.892, 0.722), bw * 0.024, bh * 0.022, stone);
            poly(w, &[c.p(0.876, 0.715), c.p(0.892, 0.628), c.p(0.908, 0.715)], stone_hi);
            // candi perwara lebih kecil di kiri bawah
            for tier in 0..3 {
                let tf = tier as f32;
                let wf = 0.115 - tf * 0.028;
                let fy = 0.94 - tf * 0.044;
                w.paint_quad(fill(Bounds::new(c.p(0.095 - wf * 0.5, fy), size(px(bw * wf), px(bh * 0.046))), stone).corner_radii(px(1.5)));
            }
            poly(w, &[c.p(0.079, 0.854), c.p(0.095, 0.785), c.p(0.111, 0.854)], stone_hi);
            c.mist_band(w, 0.915, 0.006, 0.04, 0.24, hsla(0.11, 0.32, 0.92, 0.16 * k), 1.8);
            // burung pagi & serbuk cahaya hangat
            for i in 0..3u32 {
                let bx = (0.22 + i as f32 * 0.045 + secs * 0.013) % 1.06 - 0.03;
                c.bird(w, bx, 0.16 + i as f32 * 0.02, 5.2, 0.35 + 0.24 * (secs * 4. + i as f32).sin(), hsla(0.08, 0.28, if dark { 0.8 } else { 0.34 }, 0.4 * k));
            }
            c.rising(w, 16, 0.012, 0.02, 0.9, 1.4, hsla(0.11, 0.85, 0.78, 0.38 * k), 749);
            c.ground(w, hsla(0.32, 0.36, if dark { 0.22 } else { 0.5 }, 0.18 * k), 0.085);
        }
        Scene::Castle => {
            c.sky(w, hsla(0.68, 0.54, if dark { 0.18 } else { 0.54 }, if dark { 0.26 } else { 0.18 }), 0.72);
            c.stars_rich(w, 66, 0.48, 0.48, 750);
            c.moon_detailed(w, 0.135, 0.14, m * 0.042, hsla(0.13, 0.38, 0.9, 0.68 * k), hsla(0.14, 0.25, 0.72, 0.34 * k));
            // siluet bukit batu kiri & kanan
            let hill_c = hsla(0.68, 0.28, if dark { 0.2 } else { 0.44 }, if dark { 0.28 } else { 0.18 });
            c.hill(w, 0.09, 0.24, 0.12, hill_c);
            c.hill(w, 0.91, 0.24, 0.13, hill_c);
            let stone = hsla(0.68, 0.24, if dark { 0.3 } else { 0.44 }, 0.46 * k);
            let roof = hsla(0.7, 0.34, if dark { 0.22 } else { 0.36 }, 0.52 * k);
            let flag = hsla(0.98, 0.78, if dark { 0.56 } else { 0.48 }, 0.58 * k);
            let gold = hsla(0.12, 0.9, 0.7, 0.62 * k);
            // tembok benteng bergerigi (crenellation) penghubung di kiri & kanan
            for (wx, ww, wy) in [(0.055f32, 0.1f32, 0.81f32), (0.845, 0.1, 0.8)] {
                w.paint_quad(fill(Bounds::new(c.p(wx, wy), size(px(bw * ww), px(bh * (0.98 - wy)))), vgrad(stone, clear(stone))));
                for cr in 0..5 {
                    w.paint_quad(fill(Bounds::new(c.p(wx + cr as f32 * (ww / 5.) + 0.002, wy - 0.015), size(px(bw * 0.011), px(bh * 0.016))), stone));
                }
            }
            // 4 menara silinder tinggi + atap kerucut + jendela lengkung emas + panji berkibar
            for (fx, h) in [(0.052f32, 0.29f32), (0.148, 0.22), (0.852, 0.23), (0.948, 0.31)] {
                let top_y = 0.98 - h;
                w.paint_quad(fill(Bounds::new(c.p(fx - 0.026, top_y), size(px(bw * 0.052), px(bh * h))), vgrad(stone, clear(stone))));
                w.paint_quad(fill(Bounds::new(c.p(fx - 0.03, top_y), size(px(bw * 0.06), px(4.))), roof));
                poly(w, &[c.p(fx - 0.034, top_y), c.p(fx, top_y - 0.078), c.p(fx + 0.034, top_y)], roof);
                c.arch_window(w, fx - 0.01, top_y + 0.045, 0.02, 0.045, gold, Hsla { a: gold.a * 0.45, ..gold }, roof);
                c.glow(w, c.p(fx, top_y + 0.065), m * 0.04, Hsla { a: 0.22 * k, ..gold });
                // tiang & panji berkibar
                w.paint_quad(fill(Bounds::new(c.p(fx - 0.001, top_y - 0.105), size(px(1.6), px(bh * 0.03))), stone));
                let sw = 0.008 * (secs * 1.6 + fx * 12.).sin();
                poly(w, &[c.p(fx, top_y - 0.104), c.p(fx + 0.032, top_y - 0.092 + sw), c.p(fx, top_y - 0.08)], flag);
            }
            c.mist_band(w, 0.895, 0.007, 0.048, 0.2, hsla(0.7, 0.32, 0.86, 0.13 * k), 0.7);
            c.fireflies(w, 20, 0.56, 0.94, hsla(0.13, 0.92, 0.74, 0.58 * k), 751);
            c.ground(w, hsla(0.68, 0.32, if dark { 0.16 } else { 0.46 }, 0.16 * k), 0.085);
        }
        Scene::Pagoda => {
            c.sky(w, hsla(0.03, 0.56, if dark { 0.22 } else { 0.68 }, if dark { 0.24 } else { 0.16 }), 0.64);
            c.sun_orb(w, 0.14, 0.19, m * 0.056, hsla(0.02, 0.86, 0.62, 0.5 * k));
            // awan pipih keemasan melintas mulus & kawanan bangau di langit senja
            let gc = hsla(0.08, 0.75, if dark { 0.64 } else { 0.84 }, 0.22 * k);
            c.cloud_drift(w, 0.24, 0.15, 0.004, bw * 0.1, bh * 0.02, gc);
            c.cloud_drift(w, 0.76, 0.18, 0.0032, bw * 0.11, bh * 0.022, gc);
            c.birds_flock(w, 3, 0.22, 0.013, 1.0, 6.4, hsla(0.03, 0.22, if dark { 0.86 } else { 0.32 }, 0.44 * k), 753);
            // pagoda 5 tingkat super rinci di kanan + sorin + lonceng ujung atap
            let roof = hsla(0.01, 0.48, if dark { 0.32 } else { 0.4 }, 0.48 * k);
            let gold = hsla(0.11, 0.86, 0.66, 0.58 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.822, 0.948), size(px(bw * 0.148), px(bh * 0.036))), hsla(0.02, 0.24, if dark { 0.26 } else { 0.44 }, 0.46 * k)).corner_radii(px(2.)));
            for t in 0..5 {
                let tf = t as f32;
                let fy = 0.925 - tf * 0.072;
                let wf = 0.162 - tf * 0.02;
                c.pagoda_roof(w, 0.896, fy, wf, 0.042, roof);
                w.paint_quad(fill(Bounds::new(c.p(0.896 - wf * 0.08, fy + 0.006), size(px(bw * wf * 0.16), px(bh * 0.02))), hsla(0.11, 0.9, 0.7, 0.48 * k)));
                // lonceng kecil di ujung atap melengkung
                for dir in [-1.0f32, 1.0] {
                    dot(w, c.p(0.896 + dir * wf * 0.56, fy - 0.005), 1.8, gold);
                }
            }
            // puncak sorin (tiang logam runcing bercincin)
            w.paint_quad(fill(Bounds::new(c.p(0.895, 0.51), size(px(2.2), px(bh * 0.085))), gold));
            for r in 0..4 {
                w.paint_quad(fill(Bounds::new(c.p(0.888, 0.53 + r as f32 * 0.013), size(px(bw * 0.015), px(1.8))), gold));
            }
            // ranting sakura/maple menjulur dari sudut kiri atas + lentera kertas merah bergoyang
            let br = hsla(0.04, 0.38, if dark { 0.28 } else { 0.34 }, 0.54 * k);
            let mut bpb = PathBuilder::stroke(px(4.2));
            bpb.move_to(c.p(0.0, 0.07));
            bpb.curve_to(c.p(0.21, 0.16), c.p(0.11, 0.13));
            bpb.move_to(c.p(0.08, 0.11));
            bpb.line_to(c.p(0.15, 0.06));
            if let Ok(path) = bpb.build() {
                w.paint_path(path, br);
            }
            let blos = hsla(0.96, 0.65, if dark { 0.72 } else { 0.7 }, 0.48 * k);
            for (bx, by, r) in [(0.04f32, 0.08f32, 9.0f32), (0.09, 0.09, 10.), (0.145, 0.068, 8.5), (0.17, 0.14, 9.5), (0.205, 0.158, 7.5)] {
                ellipse(w, c.p(bx, by), r, r * 0.72, blos);
            }
            c.lantern_from(w, 0.11, 0.235, 0.123, m * 0.036, hsla(0.0, 0.82, 0.5, 0.58 * k), hsla(0.11, 0.92, 0.66, 0.38 * k), 0.6);
            // siluet bukit & jembatan merah melengkung samar di kiri bawah
            c.hill(w, 0.07, 0.2, 0.1, hsla(0.02, 0.34, if dark { 0.2 } else { 0.44 }, 0.26 * k));
            let bridge = hsla(0.0, 0.66, if dark { 0.44 } else { 0.46 }, 0.44 * k);
            arc_stroke(w, c.p(0.115, 0.98), bw * 0.078, bh * 0.068, PI, TAU, 0., 3.2, bridge);
            arc_stroke(w, c.p(0.115, 0.962), bw * 0.078, bh * 0.068, PI, TAU, 0., 1.4, bridge);
            c.petals(w, 22, hsla(0.96, 0.68, if dark { 0.74 } else { 0.64 }, 0.48 * k), 752);
            c.ground(w, hsla(0.03, 0.36, if dark { 0.2 } else { 0.5 }, 0.16 * k), 0.08);
        }
        Scene::NightMarket => {
            c.sky(w, hsla(0.68, 0.52, if dark { 0.16 } else { 0.5 }, if dark { 0.25 } else { 0.17 }), 0.7);
            // 2 tingkat string_lights warna-warni + bunting kecil di tepi atas
            c.string_lights(w, 0.018, 0.055, 20, hsla(0.1, 0.92, 0.66, 1.), true);
            c.string_lights(w, 0.072, 0.068, 16, hsla(0.1, 0.92, 0.66, 1.), true);
            let bcols = [hsla(0.0, 0.8, 0.56, 0.48 * k), hsla(0.12, 0.88, 0.62, 0.48 * k), hsla(0.54, 0.78, 0.56, 0.48 * k)];
            c.bunting(w, 0.0, 0.24, 0.125, 0.025, 7, &bcols);
            c.bunting(w, 0.76, 1.0, 0.125, 0.025, 7, &bcols);
            // deretan lampion kertas kecil menggantung tepat dari tali bunting di kedua tepi
            let l_glow = hsla(0.1, 0.92, 0.66, 0.34 * k);
            c.lantern_from(w, 0.055, 0.22, 0.143, m * 0.026, hsla(0.0, 0.82, 0.52, 0.54 * k), l_glow, 0.2);
            c.lantern_from(w, 0.155, 0.26, 0.148, m * 0.022, hsla(0.08, 0.85, 0.56, 0.52 * k), l_glow, 1.3);
            c.lantern_from(w, 0.845, 0.26, 0.148, m * 0.022, hsla(0.08, 0.85, 0.56, 0.52 * k), l_glow, 2.2);
            c.lantern_from(w, 0.945, 0.22, 0.143, m * 0.026, hsla(0.0, 0.82, 0.52, 0.54 * k), l_glow, 3.1);
            // 2 tenda kios rinci di kiri & kanan bawah
            let pole = hsla(0.07, 0.3, if dark { 0.38 } else { 0.4 }, 0.5 * k);
            let warm = hsla(0.1, 0.92, 0.68, 0.36 * k);
            for (idx, (fx, hue)) in [(0.015f32, 0.01f32), (0.815, 0.55)].into_iter().enumerate() {
                // tiang penyangga & meja dagangan
                w.paint_quad(fill(Bounds::new(c.p(fx + 0.012, 0.865), size(px(3.), px(bh * 0.115))), pole));
                w.paint_quad(fill(Bounds::new(c.p(fx + 0.156, 0.865), size(px(3.), px(bh * 0.115))), pole));
                w.paint_quad(fill(Bounds::new(c.p(fx + 0.01, 0.938), size(px(bw * 0.15), px(bh * 0.042))), hsla(0.07, 0.38, if dark { 0.28 } else { 0.44 }, 0.48 * k)).corner_radii(px(2.)));
                if idx == 1 {
                    // panggangan/wajan di bawah tenda & kepulan uap makanan naik keluar dari bawah kanopi
                    w.paint_quad(fill(Bounds::new(c.p(fx + 0.018, 0.924), size(px(bw * 0.046), px(bh * 0.014))), hsla(0.02, 0.18, if dark { 0.2 } else { 0.28 }, 0.64 * k)).corner_radii(px(2.)));
                    c.glow(w, c.p(fx + 0.04, 0.924), m * 0.04, hsla(0.06, 0.95, 0.62, 0.36 * k));
                    c.smoke_plume(w, fx + 0.032, 0.916, -0.048, 0.25, 6, hsla(0.11, 0.35, if dark { 0.88 } else { 0.65 }, 0.22 * k), 0.18, 754);
                }
                // lampu kios hangat
                c.glow(w, c.p(fx + 0.085, 0.895), m * 0.13, warm);
                dot(w, c.p(fx + 0.085, 0.878), 3.4, hsla(0.12, 0.95, 0.78, 0.75 * k));
                // kanopi bergaris warna-warni
                for st in 0..5 {
                    let sx = fx + st as f32 * 0.034;
                    let col = if st % 2 == 0 { hsla(hue, 0.72, if dark { 0.5 } else { 0.5 }, 0.52 * k) } else { hsla(0.12, 0.55, if dark { 0.8 } else { 0.88 }, 0.44 * k) };
                    poly(w, &[c.p(sx + 0.002, 0.822), c.p(sx + 0.036, 0.822), c.p(sx + 0.038, 0.872), c.p(sx, 0.872)], col);
                }
            }
            c.rising(w, 18, 0.02, 0.032, 1.0, 1.5, hsla(0.11, 0.88, 0.72, 0.42 * k), 755);
            c.fireflies(w, 14, 0.52, 0.92, hsla(0.12, 0.9, 0.74, 0.48 * k), 756);
            c.ground(w, hsla(0.09, 0.46, if dark { 0.22 } else { 0.54 }, 0.16 * k), 0.08);
        }
        Scene::Greenhouse => {
            c.sky(w, hsla(0.39, 0.48, if dark { 0.22 } else { 0.74 }, if dark { 0.22 } else { 0.15 }), 0.62);
            c.rays(w, 0.12, 3, 0.08, hsla(0.14, 0.78, 0.86, 0.06 * k));
            // kilau kaca diagonal lembut di sudut atas
            let shine = hsla(0.48, 0.25, 0.98, 0.075 * k);
            poly(w, &[c.p(0.04, 0.), c.p(0.13, 0.), c.p(0.02, 0.24), c.p(0., 0.16)], agrad(135., shine, clear(shine)));
            poly(w, &[c.p(0.88, 0.), c.p(0.97, 0.), c.p(0.86, 0.24), c.p(0.8, 0.16)], agrad(135., shine, clear(shine)));
            // rangka besi melengkung rumah kaca Victorian
            let iron = hsla(0.45, 0.26, if dark { 0.58 } else { 0.42 }, 0.38 * k);
            let mut gpb = PathBuilder::stroke(px(2.2));
            for y in [0.065f32, 0.14] {
                gpb.move_to(c.p(0., y));
                gpb.curve_to(c.p(1., y), c.p(0.5, y - 0.06));
            }
            for fx in [0.09f32, 0.19, 0.81, 0.91] {
                gpb.move_to(c.p(fx, 0.));
                gpb.line_to(c.p(fx, 1.0));
            }
            gpb.move_to(c.p(0., 0.26));
            gpb.line_to(c.p(0.19, 0.14));
            gpb.move_to(c.p(1., 0.26));
            gpb.line_to(c.p(0.81, 0.14));
            if let Ok(path) = gpb.build() {
                w.paint_path(path, iron);
            }
            // sulur tanaman rambat berdaun menjuntai dari atas kiri & kanan
            let leaf = hsla(0.35, 0.56, if dark { 0.46 } else { 0.38 }, 0.5 * k);
            let leaf_hi = hsla(0.32, 0.58, if dark { 0.56 } else { 0.46 }, 0.46 * k);
            for (i, fx) in [0.045f32, 0.135, 0.865, 0.955].into_iter().enumerate() {
                let mut spb = PathBuilder::stroke(px(1.5));
                spb.move_to(c.p(fx, 0.04));
                let sway = 0.008 * (secs * 0.8 + i as f32).sin();
                spb.curve_to(c.p(fx + sway, 0.34), c.p(fx - sway * 1.2, 0.19));
                if let Ok(path) = spb.build() {
                    w.paint_path(path, leaf);
                }
                for j in 0..5 {
                    let t = (j as f32 + 0.6) / 5.5;
                    let sw = sway * t;
                    let pt = c.p(fx + sw, 0.07 + t * 0.25);
                    let dir = if j % 2 == 0 { 1.0f32 } else { -1.0 };
                    rot_ellipse(w, point(pt.x + px(dir * 5.5), pt.y), 6.5, 3.8, dir * 0.45, if j % 2 == 0 { leaf } else { leaf_hi });
                }
            }
            // rak bertingkat penuh pot terakota lengkap dengan tiang kaki penopang hingga lantai (y=1.0)
            let shelf = hsla(0.08, 0.38, if dark { 0.34 } else { 0.44 }, 0.46 * k);
            let pot_c = hsla(0.04, 0.56, if dark { 0.48 } else { 0.52 }, 0.54 * k);
            for sx in [0.018f32, 0.812] {
                // tiang vertikal penyangga rak atas & bawah sampai lantai
                for lx in [sx + 0.018, sx + 0.15] {
                    w.paint_quad(fill(Bounds::new(c.p(lx, 0.835), size(px(3.5), px(bh * 0.165))), shelf));
                }
                for lx in [sx + 0.004, sx + 0.164] {
                    w.paint_quad(fill(Bounds::new(c.p(lx, 0.935), size(px(3.5), px(bh * 0.065))), shelf));
                }
                w.paint_quad(fill(Bounds::new(c.p(sx, 0.935), size(px(bw * 0.17), px(5.))), shelf).corner_radii(px(1.5)));
                w.paint_quad(fill(Bounds::new(c.p(sx + 0.015, 0.835), size(px(bw * 0.14), px(4.5))), shelf).corner_radii(px(1.5)));
                // pot terakota di rak atas & bawah
                for (px_f, py_f) in [(sx + 0.045, 0.835), (sx + 0.11, 0.835), (sx + 0.055, 0.935), (sx + 0.125, 0.935)] {
                    poly(w, &[c.p(px_f - 0.014, py_f - 0.036), c.p(px_f + 0.014, py_f - 0.036), c.p(px_f + 0.01, py_f), c.p(px_f - 0.01, py_f)], pot_c);
                }
            }
            // kaktus di pot kiri atas + monstera bertangkai hijau tersambung ke tanah pot + fern rimbun
            w.paint_quad(fill(Bounds::new(c.p(0.056, 0.745), size(px(bw * 0.014), px(bh * 0.055))), leaf).corner_radii(px(5.)));
            w.paint_quad(fill(Bounds::new(c.p(0.046, 0.762), size(px(bw * 0.01), px(bh * 0.022))), leaf).corner_radii(px(4.)));
            let mut mstem = PathBuilder::stroke(px(2.0));
            let pot_soil = c.p(0.128, 0.801);
            mstem.move_to(pot_soil);
            mstem.curve_to(c.p(0.125, 0.768), c.p(0.122, 0.786));
            mstem.move_to(pot_soil);
            mstem.curve_to(c.p(0.136, 0.778), c.p(0.135, 0.79));
            if let Ok(path) = mstem.build() {
                w.paint_path(path, leaf);
            }
            rot_ellipse(w, c.p(0.125, 0.768), 11., 7.5, -0.35, leaf_hi);
            rot_ellipse(w, c.p(0.136, 0.778), 10., 6.8, 0.4, leaf);
            c.fern(w, 0.072, 0.902, 1.0, 0.078, leaf, 0.3);
            c.fern(w, 0.935, 0.902, -1.0, 0.082, leaf_hi, 1.6);
            c.fern(w, 0.862, 0.802, -1.0, 0.064, leaf, 2.4);
            // 2 kupu-kupu kecil & titik embun berkilau
            c.butterfly_small(w, 0.145 + 0.022 * (secs * 0.7).sin(), 0.58 + 0.02 * (secs * 0.9).cos(), 5.5, 0.2, hsla(0.13, 0.85, 0.72, 0.58 * k));
            c.butterfly_small(w, 0.855 + 0.02 * (secs * 0.65 + 1.8).cos(), 0.54 + 0.022 * (secs * 0.85).sin(), 5.2, 2.1, hsla(0.52, 0.8, 0.72, 0.56 * k));
            c.rising(w, 18, 0.014, 0.024, 0.9, 1.5, hsla(0.48, 0.65, 0.86, 0.38 * k), 760);
            c.ground(w, hsla(0.35, 0.44, if dark { 0.22 } else { 0.52 }, 0.16 * k), 0.085);
        }
        Scene::Workshop => {
            c.sky(w, hsla(0.08, 0.34, if dark { 0.18 } else { 0.68 }, if dark { 0.22 } else { 0.16 }), 0.66);
            let wood = hsla(0.08, 0.42, if dark { 0.34 } else { 0.42 }, 0.48 * k);
            let tool = hsla(0.6, 0.12, if dark { 0.62 } else { 0.36 }, 0.52 * k);
            // lampu bengkel gantung di kiri atas dengan sorotan hangat ke bawah
            let lp = c.p(0.105, 0.125);
            let cone = hsla(0.11, 0.88, 0.68, 0.14 * k);
            poly(w, &[lp, c.p(0.21, 0.52), c.p(0.01, 0.52)], vgrad(cone, clear(cone)));
            c.glow(w, lp, m * 0.11, hsla(0.11, 0.9, 0.68, 0.3 * k));
            let mut cord = PathBuilder::stroke(px(1.6));
            cord.move_to(c.p(0.105, 0.));
            cord.line_to(point(lp.x, lp.y - px(10.)));
            if let Ok(path) = cord.build() {
                w.paint_path(path, tool);
            }
            poly(w, &[point(lp.x - px(7.), lp.y - px(11.)), point(lp.x + px(7.), lp.y - px(11.)), point(lp.x + px(19.), lp.y), point(lp.x - px(19.), lp.y)], hsla(0.42, 0.35, if dark { 0.34 } else { 0.38 }, 0.58 * k));
            dot(w, point(lp.x, lp.y + px(2.)), 4., hsla(0.12, 0.95, 0.8, 0.78 * k));
            // 2 roda gigi (gear) berputar serasi dengan gigi saling bertaut di semua rasio layar
            let g1 = c.p(0.885, 0.112);
            let r1_out = m * 0.038;
            let r1_in = m * 0.028;
            let r2_out = m * 0.029;
            let r2_in = m * 0.021;
            let pitch_dist = (r1_out + r1_in) * 0.5 + (r2_out + r2_in) * 0.5;
            let mesh_ang = 0.58f32;
            let g2 = point(g1.x + px(mesh_ang.cos() * pitch_dist), g1.y + px(mesh_ang.sin() * pitch_dist));
            let rot1 = secs * 0.25;
            let rot2 = mesh_ang + PI - PI / 6.0 - (rot1 - mesh_ang) * (8.0 / 6.0);
            let gear_c = hsla(0.08, 0.28, if dark { 0.46 } else { 0.44 }, 0.42 * k);
            star_poly(w, g1, r1_out, r1_in, 8, rot1, gear_c);
            dot(w, g1, m * 0.011, hsla(0.08, 0.3, if dark { 0.16 } else { 0.72 }, 0.75));
            star_poly(w, g2, r2_out, r2_in, 6, rot2, gear_c);
            dot(w, g2, m * 0.008, hsla(0.08, 0.3, if dark { 0.16 } else { 0.72 }, 0.75));
            // papan perkakas (pegboard) berbingkai di kiri & kanan + siluet perkakas
            for (idx, fx) in [(0usize, 0.024f32), (1, 0.816)] {
                w.paint_quad(fill(Bounds::new(c.p(fx, 0.225), size(px(bw * 0.16), px(bh * 0.29))), hsla(0.08, 0.32, if dark { 0.24 } else { 0.6 }, 0.34 * k)).corner_radii(px(4.)).border_widths(px(2.5)).border_color(wood));
                // titik lubang pegboard tipis
                for row in 0..4 {
                    for col in 0..4 {
                        dot(w, c.p(fx + 0.022 + col as f32 * 0.038, 0.265 + row as f32 * 0.068), 1.1, Hsla { a: wood.a * 0.45, ..wood });
                    }
                }
                if idx == 0 {
                    // gergaji, palu, obeng
                    poly(w, &[c.p(fx + 0.022, 0.28), c.p(fx + 0.048, 0.28), c.p(fx + 0.042, 0.46), c.p(fx + 0.026, 0.46)], tool);
                    w.paint_quad(fill(Bounds::new(c.p(fx + 0.075, 0.29), size(px(bw * 0.036), px(bh * 0.022))), tool).corner_radii(px(2.)));
                    w.paint_quad(fill(Bounds::new(c.p(fx + 0.09, 0.312), size(px(4.5), px(bh * 0.145))), wood));
                    w.paint_quad(fill(Bounds::new(c.p(fx + 0.132, 0.285), size(px(6.), px(bh * 0.048))), hsla(0.02, 0.68, 0.5, 0.54 * k)).corner_radii(px(2.)));
                    w.paint_quad(fill(Bounds::new(c.p(fx + 0.135, 0.333), size(px(2.2), px(bh * 0.11))), tool));
                } else {
                    // kunci pas, penggaris siku L, obeng 2
                    let mut tpb = PathBuilder::stroke(px(3.2));
                    tpb.move_to(c.p(fx + 0.036, 0.285));
                    tpb.line_to(c.p(fx + 0.036, 0.455));
                    tpb.move_to(c.p(fx + 0.082, 0.28));
                    tpb.line_to(c.p(fx + 0.082, 0.46));
                    tpb.line_to(c.p(fx + 0.142, 0.46));
                    if let Ok(path) = tpb.build() {
                        w.paint_path(path, tool);
                    }
                    arc_stroke(w, c.p(fx + 0.036, 0.278), 5.5, 5.5, 0.3, PI - 0.3, 0., 2.4, tool);
                    arc_stroke(w, c.p(fx + 0.036, 0.462), 5.5, 5.5, PI + 0.3, TAU - 0.3, 0., 2.4, tool);
                }
            }
            // meja kerja kayu di kanan bawah + mesin gerinda duduk + percik api gerinda halus
            let wb_y = c.p(0.8, 0.878).y;
            w.paint_quad(fill(Bounds::new(c.p(0.8, 0.878), size(px(bw * 0.2), px(7.))), wood).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(c.p(0.822, 0.885), size(px(6.), px(bh * 0.115))), wood));
            let sp_orig = point(c.p(0.895, 0.878).x, wb_y - px(4.));
            // siluet mesin gerinda duduk (bench grinder) tepat di sumber percik api
            let grind_c = hsla(0.58, 0.16, if dark { 0.34 } else { 0.32 }, 0.64 * k);
            let wheel_c = hsla(0.6, 0.1, if dark { 0.56 } else { 0.48 }, 0.58 * k);
            w.paint_quad(fill(Bounds::new(point(sp_orig.x + px(4.), wb_y - px(5.)), size(px(26.), px(5.))), grind_c).corner_radii(px(1.5)));
            w.paint_quad(fill(Bounds::new(point(sp_orig.x + px(12.), wb_y - px(18.)), size(px(16.), px(13.))), grind_c).corner_radii(px(3.)));
            dot(w, point(sp_orig.x + px(7.), wb_y - px(11.)), 8.5, wheel_c);
            arc_stroke(w, point(sp_orig.x + px(7.), wb_y - px(11.)), 9.5, 9.5, -FRAC_PI_2 - 0.3, 0.6, 0., 2.2, grind_c);
            let spark = hsla(0.1, 0.96, 0.7, 1.);
            c.glow(w, sp_orig, m * 0.13, Hsla { a: 0.28 * k, ..spark });
            let mut spb = PathBuilder::stroke(px(1.3));
            for i in 0..8u32 {
                let ph = (secs * (0.9 + rnd(i, 764) * 0.8) + i as f32 * 0.17) % 1.0;
                let ang = -2.6 + rnd(i, 766) * 2.1;
                let dist = ph * m * 0.11;
                let x = f32::from(sp_orig.x) + ang.cos() * dist;
                let y = f32::from(sp_orig.y) + ang.sin() * dist + ph * ph * 26.;
                spb.move_to(point(px(x), px(y)));
                spb.line_to(point(px(x - ang.cos() * 5.), px(y - ang.sin() * 5.)));
            }
            if let Ok(path) = spb.build() {
                w.paint_path(path, Hsla { a: 0.62 * k, ..spark });
            }
            c.rising(w, 16, 0.03, 0.05, 1.0, 1.4, Hsla { a: 0.52 * k, ..spark }, 765);
            c.ground(w, wood, 0.09);
        }
        Scene::Laboratory => {
            c.sky(w, hsla(0.54, 0.52, if dark { 0.17 } else { 0.68 }, if dark { 0.22 } else { 0.15 }), 0.68);
            // kisi koordinat tipis halus di tepi kiri & kanan
            let grid = hsla(0.54, 0.45, if dark { 0.62 } else { 0.46 }, 0.1 * k);
            let mut gpb = PathBuilder::stroke(px(1.));
            for i in 1..6 {
                let fx = i as f32 * 0.04;
                gpb.move_to(c.p(fx, 0.05));
                gpb.line_to(c.p(fx, 0.95));
                gpb.move_to(c.p(1. - fx, 0.05));
                gpb.line_to(c.p(1. - fx, 0.95));
            }
            for r in 1..9 {
                let fy = r as f32 * 0.1;
                gpb.move_to(c.p(0.02, fy));
                gpb.line_to(c.p(0.21, fy));
                gpb.move_to(c.p(0.79, fy));
                gpb.line_to(c.p(0.98, fy));
            }
            if let Ok(path) = gpb.build() {
                w.paint_path(path, grid);
            }
            // struktur molekul heksagonal (benzena) samar di sudut kiri & kanan
            let mol_c = hsla(0.51, 0.72, if dark { 0.68 } else { 0.42 }, 0.3 * k);
            for (mx, my, rad) in [(0.105f32, 0.18f32, m * 0.044), (0.885, 0.36, m * 0.038)] {
                let mc = c.p(mx, my);
                let mut mpb = PathBuilder::stroke(px(1.4));
                for s in 0..6 {
                    let a0 = s as f32 * TAU / 6.;
                    let a1 = (s + 1) as f32 * TAU / 6.;
                    let p0 = point(mc.x + px(a0.cos() * rad), mc.y + px(a0.sin() * rad));
                    let p1 = point(mc.x + px(a1.cos() * rad), mc.y + px(a1.sin() * rad));
                    mpb.move_to(p0);
                    mpb.line_to(p1);
                    if s % 2 == 0 {
                        mpb.move_to(p0);
                        mpb.line_to(point(mc.x + px(a0.cos() * rad * 1.52), mc.y + px(a0.sin() * rad * 1.52)));
                    }
                    dot(w, p0, 2.4, mol_c);
                }
                if let Ok(path) = mpb.build() {
                    w.paint_path(path, mol_c);
                }
            }
            // panel monitor osiloskop kecil kanan atas dengan gelombang sinusoidal halus
            let mon = Bounds::new(c.p(0.805, 0.075), size(px(bw * 0.17), px(bh * 0.14)));
            let osc_c = hsla(0.48, 0.88, if dark { 0.66 } else { 0.44 }, 0.65 * k);
            w.paint_quad(fill(mon, hsla(0.55, 0.42, if dark { 0.14 } else { 0.32 }, 0.46 * k)).corner_radii(px(5.)).border_widths(px(2.)).border_color(hsla(0.54, 0.4, 0.52, 0.45 * k)));
            let mut osc = PathBuilder::stroke(px(1.8));
            for s in 0..=26 {
                let t = s as f32 / 26.;
                let x = 0.816 + t * 0.148;
                let y = 0.145 + 0.036 * (t * 9.5 - secs * 2.2).sin() * (0.65 + 0.35 * (t * PI).sin());
                if s == 0 {
                    osc.move_to(c.p(x, y));
                } else {
                    osc.line_to(c.p(x, y));
                }
            }
            if let Ok(path) = osc.build() {
                w.paint_path(path, osc_c);
            }
            // permukaan meja laboratorium solid di kiri & kanan bawah sebagai alas semua peralatan kaca
            let bench_top = hsla(0.56, 0.24, if dark { 0.24 } else { 0.46 }, 0.58 * k);
            let bench_lo = hsla(0.56, 0.26, if dark { 0.16 } else { 0.38 }, 0.52 * k);
            let bench_y = c.p(0.0, 0.958).y;
            for (bx, bw_f) in [(0.0f32, 0.22f32), (0.78, 0.22)] {
                w.paint_quad(fill(Bounds::new(point(c.p(bx, 0.958).x, bench_y), size(px(bw * bw_f), px(6.))), bench_top).corner_radii(px(1.5)));
                w.paint_quad(fill(Bounds::new(point(c.p(bx, 0.958).x, bench_y + px(5.5)), size(px(bw * bw_f), px(bh * 0.05))), bench_lo));
            }
            // rak tabung reaksi warna-warni lengkap dengan tiang samping vertikal (0.862..0.958)
            let glass = hsla(0.54, 0.3, if dark { 0.82 } else { 0.42 }, 0.44 * k);
            let rack_c = hsla(0.56, 0.25, if dark { 0.42 } else { 0.46 }, 0.5 * k);
            for (i, hue) in [0.47f32, 0.35, 0.13, 0.85].into_iter().enumerate() {
                let tx = 0.032 + i as f32 * 0.019;
                w.paint_quad(fill(Bounds::new(c.p(tx, 0.835), size(px(bw * 0.011), px(bh * 0.115))), hsla(0.54, 0.2, 0.85, 0.12 * k)).corner_radii(px(4.)).border_widths(px(1.2)).border_color(glass));
                let lh = 0.055 + (i % 2) as f32 * 0.022;
                w.paint_quad(fill(Bounds::new(c.p(tx + 0.001, 0.948 - lh), size(px(bw * 0.009), px(bh * lh))), hsla(hue, 0.82, 0.58, 0.52 * k)).corner_radii(px(3.)));
            }
            w.paint_quad(fill(Bounds::new(c.p(0.024, 0.862), size(px(bw * 0.088), px(3.5))), rack_c));
            w.paint_quad(fill(Bounds::new(c.p(0.024, 0.952), size(px(bw * 0.088), px(5.5))), rack_c));
            w.paint_quad(fill(Bounds::new(c.p(0.024, 0.862), size(px(3.5), px(bh * 0.094))), rack_c));
            w.paint_quad(fill(Bounds::new(point(c.p(0.024 + 0.088, 0.862).x - px(3.5), c.p(0.024, 0.862).y), size(px(3.5), px(bh * 0.094))), rack_c));
            // 2 labu Erlenmeyer + 1 labu bulat berleher panjang berisi cairan bercahaya, uap & gelembung
            let liq1 = hsla(0.47, 0.85, if dark { 0.58 } else { 0.46 }, 0.54 * k);
            let liq2 = hsla(0.78, 0.78, if dark { 0.62 } else { 0.52 }, 0.54 * k);
            for (idx, (cx, liq)) in [(0.158f32, liq1), (0.852, liq2)].into_iter().enumerate() {
                c.smoke_plume(w, cx, 0.815, if idx == 0 { 0.012 } else { -0.012 }, 0.14, 5, Hsla { a: 0.16 * k, ..liq }, 0.16, 771 + idx as u32);
                c.glow(w, c.p(cx, 0.915), m * 0.085, Hsla { a: 0.24 * k, ..liq });
                poly(w, &[c.p(cx - 0.034, 0.958), c.p(cx - 0.018, 0.875), c.p(cx + 0.018, 0.875), c.p(cx + 0.034, 0.958)], vgrad(liq, Hsla { a: liq.a * 0.45, ..liq }));
                ellipse(w, c.p(cx, 0.875), bw * 0.018, 2.5, Hsla { l: (liq.l + 0.16).min(0.92), ..liq });
                // gelembung reaksi naik di dalam labu
                for bi in 0..3u32 {
                    let bph = (secs * (0.45 + bi as f32 * 0.16) + idx as f32 * 0.4 + bi as f32 * 0.31).rem_euclid(1.0);
                    let bx = cx + (bi as f32 - 1.0) * 0.008;
                    let by = 0.950 - bph * 0.072;
                    dot(w, c.p(bx, by), 1.6 + (1.0 - bph) * 1.0, Hsla { l: 0.88, a: 0.55 * (1.0 - bph * 0.5) * k, ..liq });
                }
                let mut fpb = PathBuilder::stroke(px(1.5));
                fpb.move_to(c.p(cx - 0.01, 0.818));
                fpb.line_to(c.p(cx - 0.01, 0.855));
                fpb.line_to(c.p(cx - 0.035, 0.958));
                fpb.line_to(c.p(cx + 0.035, 0.958));
                fpb.line_to(c.p(cx + 0.01, 0.855));
                fpb.line_to(c.p(cx + 0.01, 0.818));
                for t in 0..3 {
                    let ty = 0.892 + t as f32 * 0.02;
                    fpb.move_to(c.p(cx - 0.008, ty));
                    fpb.line_to(c.p(cx + 0.005, ty));
                }
                if let Ok(path) = fpb.build() {
                    w.paint_path(path, glass);
                }
            }
            // labu bulat berleher panjang tersambung persis di atas bola kaca dalam koordinat piksel
            let r_bulb = m * 0.034;
            let r_c = point(c.p(0.938, 0.958).x, bench_y - px(r_bulb));
            let liq3 = hsla(0.55, 0.85, if dark { 0.58 } else { 0.48 }, 0.52 * k);
            let neck_w = (r_bulb * 0.54).clamp(8., 15.);
            let neck_h = (r_bulb * 1.45).clamp(20., 40.);
            c.glow(w, r_c, m * 0.075, Hsla { a: 0.22 * k, ..liq3 });
            dot(w, r_c, r_bulb, vgrad(Hsla { a: 0.12 * k, ..liq3 }, liq3));
            arc_stroke(w, r_c, r_bulb, r_bulb, -FRAC_PI_2 + 0.28, TAU - FRAC_PI_2 - 0.28, 0., 1.4, glass);
            w.paint_quad(
                fill(Bounds::new(point(r_c.x - px(neck_w * 0.5), r_c.y - px(r_bulb * 0.92 + neck_h)), size(px(neck_w), px(neck_h))), hsla(0.54, 0.2, 0.85, 0.14 * k))
                    .border_widths(px(1.4))
                    .border_color(glass),
            );
            c.rising(w, 22, 0.03, 0.05, 1.4, 2.2, hsla(0.48, 0.78, 0.78, 0.48 * k), 770);
            c.ground(w, hsla(0.54, 0.35, if dark { 0.22 } else { 0.54 }, 0.14 * k), 0.08);
        }
        Scene::Bakery => {
            c.sky(w, hsla(0.09, 0.56, if dark { 0.22 } else { 0.78 }, if dark { 0.22 } else { 0.15 }), 0.64);
            // kanopi bergaris merah-krem bergelombang (scalloped edge) di kiri & kanan atas
            for (sx, cnt) in [(0.0f32, 5), (0.76, 5)] {
                for i in 0..cnt {
                    let fx = sx + i as f32 * 0.048;
                    let col = if i % 2 == 0 { hsla(0.03, 0.72, if dark { 0.48 } else { 0.56 }, 0.42 * k) } else { hsla(0.12, 0.52, if dark { 0.82 } else { 0.92 }, 0.38 * k) };
                    w.paint_quad(fill(Bounds::new(c.p(fx, 0.), size(px(bw * 0.048), px(bh * 0.072))), col));
                    ellipse(w, c.p(fx + 0.024, 0.072), bw * 0.024, bh * 0.018, col);
                }
            }
            // rak roti kayu di kiri: semua roti menapak langsung di papan rak (tanpa celah melayang)
            let wood = hsla(0.07, 0.44, if dark { 0.34 } else { 0.44 }, 0.5 * k);
            let bread = hsla(0.09, 0.68, if dark { 0.56 } else { 0.52 }, 0.56 * k);
            let crust = hsla(0.07, 0.62, if dark { 0.42 } else { 0.38 }, 0.5 * k);
            let sh1_y = c.p(0.022, 0.46).y;
            let sh2_y = c.p(0.022, 0.64).y;
            for ry in [0.46f32, 0.64] {
                w.paint_quad(fill(Bounds::new(c.p(0.022, ry), size(px(bw * 0.168), px(5.))), wood).corner_radii(px(2.)));
            }
            // baguette miring & roti bundar menapak langsung di rak atas
            rot_ellipse(w, point(c.p(0.068, 0.46).x, sh1_y - px(8.5)), 24., 6.5, -0.32, bread);
            ellipse(w, point(c.p(0.142, 0.46).x, sh1_y - px(9.5)), 16., 11., bread);
            arc_stroke(w, point(c.p(0.142, 0.46).x, sh1_y - px(11.)), 9., 5., PI + 0.4, TAU - 0.4, 0., 1.4, crust);
            // 2 croissant menapak langsung di rak bawah
            for cx in [0.068f32, 0.14] {
                let cp = point(c.p(cx, 0.64).x, sh2_y - px(6.));
                rot_ellipse(w, cp, 12., 6.5, 0., bread);
                rot_ellipse(w, point(cp.x - px(9.), cp.y + px(3.)), 6., 4., -0.5, crust);
                rot_ellipse(w, point(cp.x + px(9.), cp.y + px(3.)), 6., 4., 0.5, crust);
            }
            // jendela pajangan toko roti di kanan dengan papan gantung bertali ke bingkai atas
            let wb = Bounds::new(c.p(0.805, 0.22), size(px(bw * 0.17), px(bh * 0.285)));
            w.paint_quad(fill(wb, vgrad(hsla(0.11, 0.62, if dark { 0.32 } else { 0.84 }, 0.3 * k), hsla(0.09, 0.52, if dark { 0.22 } else { 0.72 }, 0.18 * k))).corner_radii(px(5.)).border_widths(px(3.)).border_color(wood));
            let mut s_cord = PathBuilder::stroke(px(1.3));
            s_cord.move_to(c.p(0.89, 0.22));
            s_cord.line_to(c.p(0.87, 0.292));
            s_cord.move_to(c.p(0.89, 0.22));
            s_cord.line_to(c.p(0.91, 0.292));
            if let Ok(path) = s_cord.build() {
                w.paint_path(path, wood);
            }
            w.paint_quad(fill(Bounds::new(c.p(0.858, 0.29), size(px(bw * 0.064), px(bh * 0.042))), hsla(0.03, 0.62, 0.46, 0.52 * k)).corner_radii(px(2.5)));
            w.paint_quad(fill(Bounds::new(c.p(0.87, 0.31), size(px(bw * 0.04), px(2.))), hsla(0.12, 0.5, 0.94, 0.6 * k)));
            let ledge_y = c.p(0.818, 0.465).y;
            w.paint_quad(fill(Bounds::new(c.p(0.818, 0.465), size(px(bw * 0.144), px(3.5))), wood));
            ellipse(w, point(c.p(0.858, 0.465).x, ledge_y - px(7.5)), 13., 8.5, bread);
            ellipse(w, point(c.p(0.922, 0.465).x, ledge_y - px(8.0)), 11., 9., crust);
            // cahaya oven keemasan berdenyut lembut + mulut oven bata lengkung di kiri & kanan bawah
            let pulse = 0.92 + 0.08 * (secs * 1.05).sin();
            let warm = hsla(0.09, 0.9, 0.66, 0.36 * pulse * k);
            let brick = hsla(0.04, 0.56, if dark { 0.32 } else { 0.42 }, 0.52 * k);
            c.glow(w, c.p(0.1, 0.89), m * 0.17 * pulse, warm);
            c.glow(w, c.p(0.9, 0.89), m * 0.16 * pulse, warm);
            for ox in [0.1f32, 0.9] {
                ellipse(w, c.p(ox, 0.94), bw * 0.064, bh * 0.074, brick);
                ellipse(w, c.p(ox, 0.94), bw * 0.052, bh * 0.062, hsla(0.08, 0.92, 0.64, 0.32 * pulse * k));
                arc_stroke(w, c.p(ox, 0.94), bw * 0.058, bh * 0.068, PI, TAU, 0., 3., wood);
            }
            // kilau tepung & aroma emas naik di sekitar oven
            for i in 0..6u32 {
                let ph = (secs * (0.08 + rnd(i, 776) * 0.05) + rnd(i, 777)).rem_euclid(1.0);
                let sx = if i < 3 { 0.05 + rnd(i, 778) * 0.12 } else { 0.83 + rnd(i, 778) * 0.12 };
                let sy = 0.89 - ph * 0.22;
                let fa = (ph * 5.0).min(1.0) * ((1.0 - ph) * 5.0).min(1.0);
                c.star_sparkle(w, c.p(sx, sy), 2.8, hsla(0.12, 0.88, 0.86, 0.45 * fa * k));
            }
            // kepulan aroma uap hangat melengkung naik
            let mut st = PathBuilder::stroke(px(1.8));
            for (i, sx) in [0.075f32, 0.125, 0.865, 0.92].into_iter().enumerate() {
                let wv = 0.01 * (secs * 1.1 + i as f32 * 1.4).sin();
                st.move_to(c.p(sx, 0.855));
                st.curve_to(c.p(sx + wv, 0.715), c.p(sx - wv * 1.3, 0.785));
            }
            if let Ok(path) = st.build() {
                w.paint_path(path, hsla(0.11, 0.42, if dark { 0.92 } else { 0.56 }, 0.32 * k));
            }
            c.rising(w, 20, 0.018, 0.028, 0.9, 1.5, hsla(0.12, 0.68, 0.86, 0.4 * k), 775);
            c.ground(w, hsla(0.08, 0.45, if dark { 0.26 } else { 0.64 }, 0.18 * k), 0.09);
        }
        Scene::MusicStudio => {
            c.sky(w, hsla(0.75, 0.48, if dark { 0.17 } else { 0.56 }, if dark { 0.24 } else { 0.17 }), 0.7);
            // panel busa akustik berpola wajik di dinding tepi kiri & kanan
            let foam_bg = hsla(0.74, 0.26, if dark { 0.22 } else { 0.46 }, 0.28 * k);
            let foam_ln = hsla(0.74, 0.3, if dark { 0.42 } else { 0.36 }, 0.26 * k);
            let mut fpb = PathBuilder::stroke(px(1.2));
            for fx in [0.022f32, 0.822] {
                let fw = 0.156;
                let fy = 0.295;
                let fh = 0.29;
                w.paint_quad(fill(Bounds::new(c.p(fx, fy), size(px(bw * fw), px(bh * fh))), foam_bg).corner_radii(px(4.)).border_widths(px(1.5)).border_color(foam_ln));
                for r in 0..4 {
                    let y0 = fy + r as f32 * (fh / 4.);
                    let y1 = y0 + fh / 4.;
                    let ym = (y0 + y1) * 0.5;
                    for col in 0..3 {
                        let x0 = fx + col as f32 * (fw / 3.);
                        let x1 = x0 + fw / 3.;
                        let xm = (x0 + x1) * 0.5;
                        fpb.move_to(c.p(xm, y0));
                        fpb.line_to(c.p(x1, ym));
                        fpb.line_to(c.p(xm, y1));
                        fpb.line_to(c.p(x0, ym));
                        fpb.line_to(c.p(xm, y0));
                    }
                }
            }
            if let Ok(path) = fpb.build() {
                w.paint_path(path, foam_ln);
            }
            // 2 piringan hitam (vinyl record) berputar perlahan di sudut kiri & kanan atas
            let disc = hsla(0.74, 0.16, if dark { 0.14 } else { 0.28 }, 0.58 * k);
            let groove = hsla(0.74, 0.25, if dark { 0.45 } else { 0.58 }, 0.32 * k);
            for (vx, lhue, dir) in [(0.1f32, 0.08f32, 1.0f32), (0.9, 0.52, -1.0)] {
                let vc = c.p(vx, 0.132);
                let vr = m * 0.056;
                dot(w, vc, vr, disc);
                for gr in [0.82f32, 0.66, 0.5] {
                    arc_stroke(w, vc, vr * gr, vr * gr, 0., TAU, 0., 1., groove);
                }
                let rot = secs * 0.45 * dir;
                arc_stroke(w, vc, vr * 0.74, vr * 0.74, rot, rot + 0.9, 0., 2.2, hsla(0., 0., 0.96, 0.22 * k));
                dot(w, vc, vr * 0.32, hsla(lhue, 0.8, if dark { 0.56 } else { 0.52 }, 0.65 * k));
                dot(w, vc, 2.5, hsla(0., 0., if dark { 0.1 } else { 0.92 }, 0.8));
            }
            // equalizer spektrum 10 batang bergradasi cyan-ungu-pink di kiri & kanan bawah
            for (idx, fx_start) in [(0u32, 0.022f32), (1, 0.808)] {
                for bar in 0..10u32 {
                    let bf = bar as f32;
                    let wave = 0.5 + 0.32 * (secs * 1.7 + bf * 0.65 + idx as f32 * 1.3).sin() + 0.18 * (secs * 2.9 - bf * 0.9).cos();
                    let h = 0.032 + 0.105 * wave.clamp(0., 1.);
                    let fx = fx_start + bf * 0.0168;
                    let hue = 0.52 + bf * 0.036;
                    let top_c = hsla(hue, 0.86, if dark { 0.68 } else { 0.5 }, 0.54 * k);
                    let bot_c = hsla(0.55, 0.82, if dark { 0.46 } else { 0.42 }, 0.28 * k);
                    w.paint_quad(fill(Bounds::new(c.p(fx, 0.962 - h), size(px(bw * 0.011), px(bh * h))), vgrad(top_c, bot_c)).corner_radii(px(2.5)));
                    w.paint_quad(fill(Bounds::new(c.p(fx, 0.954 - h), size(px(bw * 0.011), px(2.5))), hsla(hue, 0.9, 0.82, 0.65 * k)).corner_radii(px(1.)));
                }
            }
            // siluet mikrofon kondensor di sudut kiri bawah (dekat tepi dalam kiri)
            let mic_c = hsla(0.74, 0.18, if dark { 0.55 } else { 0.38 }, 0.52 * k);
            let mc = c.p(0.205, 0.785);
            ellipse(w, mc, 7., 12., mic_c);
            arc_stroke(w, point(mc.x, mc.y + px(3.)), 11., 11., 0.1, PI - 0.1, 0., 1.8, mic_c);
            w.paint_quad(fill(Bounds::new(point(mc.x - px(1.5), mc.y + px(14.)), size(px(3.), px(bh * 0.17))), mic_c));
            // 12 not musik tunggal & ganda melayang naik di tepi (memudar mulus di bawah & atas)
            for i in 0..12u32 {
                let side = if i % 2 == 0 { 0.035 + rnd(i, 781) * 0.155 } else { 0.81 + rnd(i, 781) * 0.155 };
                let fy = 0.86 - (rnd(i, 782) + secs * (0.035 + rnd(i, 783) * 0.02)).rem_euclid(0.72);
                let fade = ((0.86 - fy) / 0.08).clamp(0.0, 1.0) * ((fy - 0.14) / 0.08).clamp(0.0, 1.0);
                let pt = c.p(side + 0.008 * (secs * 0.9 + i as f32).sin(), fy);
                let col = hsla(if i % 3 == 0 { 0.54 } else if i % 3 == 1 { 0.78 } else { 0.88 }, 0.82, if dark { 0.7 } else { 0.5 }, 0.5 * fade * k);
                rot_ellipse(w, pt, 4.4, 3.1, -0.3, col);
                let mut npb = PathBuilder::stroke(px(1.5));
                npb.move_to(point(pt.x + px(3.8), pt.y));
                npb.line_to(point(pt.x + px(3.8), pt.y - px(13.)));
                if i % 3 == 0 {
                    // not ganda terhubung balok beam
                    let pt2 = point(pt.x + px(10.), pt.y - px(2.));
                    rot_ellipse(w, pt2, 4.2, 3.0, -0.3, col);
                    npb.move_to(point(pt2.x + px(3.8), pt2.y));
                    npb.line_to(point(pt2.x + px(3.8), pt2.y - px(13.)));
                    npb.move_to(point(pt.x + px(3.8), pt.y - px(13.)));
                    npb.line_to(point(pt2.x + px(3.8), pt2.y - px(15.)));
                } else {
                    npb.line_to(point(pt.x + px(9.5), pt.y - px(9.5)));
                }
                if let Ok(path) = npb.build() {
                    w.paint_path(path, col);
                }
            }
            c.ground(w, hsla(0.78, 0.55, if dark { 0.22 } else { 0.52 }, 0.16 * k), 0.075);
        }
        Scene::Campfire => {
            c.sky(w, hsla(0.64, 0.56, if dark { 0.14 } else { 0.46 }, if dark { 0.26 } else { 0.18 }), 0.74);
            // pita Bima Sakti tipis di langit atas
            for s in 0..7u32 {
                let sf = s as f32 / 6.;
                rot_ellipse(w, c.p(0.18 + sf * 0.64, 0.24 - sf * 0.15), bw * 0.085, bh * 0.028, -0.22, hsla(0.66, 0.48, if dark { 0.58 } else { 0.72 }, 0.045 * k));
            }
            c.stars_rich(w, 76, 0.55, 0.54, 785);
            // pegunungan gelap jauh
            let mt = hsla(0.62, 0.34, if dark { 0.18 } else { 0.42 }, if dark { 0.26 } else { 0.16 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.8), (0.1, 0.71), (0.21, 0.82), (0.34, 0.9), (0.68, 0.9), (0.82, 0.78), (0.93, 0.7), (1.0, 0.78)],
                mt,
                clear(mt),
            );
            // 2 lapis siluet cemara di kiri & kanan
            let pine_far = hsla(0.44, 0.34, if dark { 0.2 } else { 0.38 }, 0.32 * k);
            let pine_near = hsla(0.42, 0.38, if dark { 0.26 } else { 0.34 }, 0.46 * k);
            for (fx, h) in [(0.085f32, 0.28f32), (0.175, 0.22), (0.82, 0.23), (0.915, 0.29)] {
                c.pine_detailed(w, fx, h, pine_far, None);
            }
            for (fx, h) in [(0.032f32, 0.31f32), (0.968, 0.32)] {
                c.pine_detailed(w, fx, h, pine_near, None);
            }
            // tenda kemah A-frame rinci di kiri bawah dengan lampu hangat di dalam & tali pasak
            let tent = hsla(0.08, 0.6, if dark { 0.42 } else { 0.48 }, 0.52 * k);
            let tent_sh = hsla(0.07, 0.55, if dark { 0.3 } else { 0.38 }, 0.5 * k);
            poly(w, &[c.p(0.055, 0.965), c.p(0.118, 0.828), c.p(0.185, 0.965)], tent);
            poly(w, &[c.p(0.118, 0.828), c.p(0.185, 0.965), c.p(0.145, 0.965)], tent_sh);
            // pintu segitiga terbuka berpijar lampu tenda
            let t_glow = hsla(0.11, 0.92, 0.7, 0.52 * k);
            c.glow(w, c.p(0.118, 0.925), m * 0.08, Hsla { a: 0.26 * k, ..t_glow });
            poly(w, &[c.p(0.095, 0.965), c.p(0.118, 0.88), c.p(0.142, 0.965)], vgrad(t_glow, Hsla { a: 0.22 * k, ..t_glow }));
            let mut guy = PathBuilder::stroke(px(1.2));
            guy.move_to(c.p(0.118, 0.828));
            guy.line_to(c.p(0.032, 0.968));
            guy.move_to(c.p(0.118, 0.828));
            guy.line_to(c.p(0.208, 0.968));
            if let Ok(path) = guy.build() {
                w.paint_path(path, hsla(0.1, 0.25, 0.75, 0.34 * k));
            }
            // api unggun super rinci di kanan bawah: batu, kayu silang, 3 lapis api menari, asap & 32 bara
            let fc = c.p(0.878, 0.938);
            let flick = 0.9 + 0.1 * (secs * 3.1).sin() + 0.05 * (secs * 5.2).cos();
            let sway = 3.5 * (secs * 2.4).sin();
            c.glow(w, point(fc.x, fc.y - px(8.)), m * 0.19 * flick, hsla(0.07, 0.95, 0.6, 0.34 * k));
            c.glow_ellipse(w, point(fc.x, fc.y + px(8.)), bw * 0.11, bh * 0.032, hsla(0.08, 0.92, 0.62, 0.26 * k));
            c.smoke_plume(w, 0.878, 0.87, 0.022, 0.22, 6, hsla(0.08, 0.18, if dark { 0.72 } else { 0.5 }, 0.16 * k), 0.18, 789);
            // tumpukan kayu bakar bersilang
            let log_c = hsla(0.06, 0.45, if dark { 0.28 } else { 0.34 }, 0.62 * k);
            rot_ellipse(w, point(fc.x, fc.y + px(8.)), 19., 4., 0.28, log_c);
            rot_ellipse(w, point(fc.x, fc.y + px(8.)), 19., 4., -0.28, log_c);
            // 3 lapis lidah api (merah luar, oranye tengah, kuning inti)
            poly(
                w,
                &[point(fc.x - px(15.), fc.y + px(6.)), point(fc.x - px(8.), fc.y - px(14. * flick)), point(fc.x + px(sway), fc.y - px(29. * flick)), point(fc.x + px(9.), fc.y - px(13. * flick)), point(fc.x + px(15.), fc.y + px(6.))],
                hsla(0.03, 0.94, 0.54, 0.56 * k),
            );
            poly(
                w,
                &[point(fc.x - px(10.), fc.y + px(6.)), point(fc.x + px(sway * 0.7), fc.y - px(22. * flick)), point(fc.x + px(10.), fc.y + px(6.))],
                hsla(0.08, 0.96, 0.6, 0.68 * k),
            );
            poly(
                w,
                &[point(fc.x - px(5.5), fc.y + px(6.)), point(fc.x + px(sway * 0.4), fc.y - px(13. * flick)), point(fc.x + px(5.5), fc.y + px(6.))],
                hsla(0.13, 0.98, 0.78, 0.78 * k),
            );
            // lingkar 5 batu kecil di dasar api unggun
            let st_c = hsla(0.07, 0.18, if dark { 0.32 } else { 0.4 }, 0.56 * k);
            for ox in [-16.0f32, -8., 0., 8., 16.] {
                ellipse(w, point(fc.x + px(ox), fc.y + px(11. + (ox.abs() * 0.08))), 5.2, 3.4, st_c);
            }
            c.rising(w, 32, 0.04, 0.065, 1.0, 1.8, hsla(0.1, 0.96, 0.72, 0.58 * k), 790);
            c.fireflies(w, 18, 0.52, 0.92, hsla(0.16, 0.9, 0.74, 0.5 * k), 791);
            c.ground(w, hsla(0.07, 0.42, if dark { 0.16 } else { 0.44 }, 0.18 * k), 0.085);
        }
        Scene::Treehouse => {
            c.sky(w, hsla(0.49, 0.52, if dark { 0.22 } else { 0.72 }, if dark { 0.22 } else { 0.15 }), 0.62);
            c.cloud_drift(w, 0.34, 0.11, 0.004, bw * 0.072, bh * 0.03, hsla(0.52, 0.18, if dark { 0.82 } else { 0.98 }, 0.22 * k));
            c.rays(w, 0.14, 3, 0.09, hsla(0.14, 0.78, 0.86, 0.058 * k));
            let wood = hsla(0.07, 0.44, if dark { 0.34 } else { 0.4 }, 0.52 * k);
            let bark = hsla(0.06, 0.42, if dark { 0.24 } else { 0.3 }, 0.54 * k);
            let leaf = hsla(0.35, 0.54, if dark { 0.36 } else { 0.4 }, 0.44 * k);
            let leaf_hi = hsla(0.32, 0.56, if dark { 0.46 } else { 0.48 }, 0.38 * k);
            // batang pohon ek raksasa bertekstur kulit kayu & dahan kokoh menjulur dari tepi kiri
            poly(
                w,
                &[c.p(0.0, 1.0), c.p(0.0, 0.16), c.p(0.072, 0.18), c.p(0.066, 0.44), c.p(0.095, 1.0)],
                vgrad(wood, bark),
            );
            let mut bpb = PathBuilder::stroke(px(1.5));
            for i in 0..3 {
                let bx = 0.02 + i as f32 * 0.022;
                bpb.move_to(c.p(bx, 0.26));
                bpb.curve_to(c.p(bx + 0.008, 0.96), c.p(bx - 0.012, 0.6));
            }
            if let Ok(path) = bpb.build() {
                w.paint_path(path, Hsla { a: bark.a * 0.7, ..bark });
            }
            // dahan kokoh penopang penuh di bawah lantai rumah pohon (0.068..0.168) + penyangga bawah + dahan kanan
            let mut br = PathBuilder::stroke(px(10.));
            br.move_to(c.p(0.048, 0.362));
            br.curve_to(c.p(0.228, 0.348), c.p(0.138, 0.349));
            br.move_to(c.p(0.056, 0.43));
            br.line_to(c.p(0.158, 0.352));
            br.move_to(c.p(1.0, 0.18));
            br.curve_to(c.p(0.81, 0.12), c.p(0.9, 0.17));
            if let Ok(path) = br.build() {
                w.paint_path(path, wood);
            }
            // tangga tali beranak tangga kayu menempel tepat di dasar balkon (y=0.345)
            let sw = 0.009 * (secs * 0.9).sin();
            let mut rope = PathBuilder::stroke(px(1.5));
            for rx in [0.168f32, 0.192] {
                rope.move_to(c.p(rx, 0.345));
                rope.curve_to(c.p(rx + sw, 0.78), c.p(rx + sw * 0.4, 0.56));
            }
            for step in 1..8 {
                let t = step as f32 / 8.;
                let sy = 0.345 + 0.435 * t;
                let ox = sw * t * t;
                rope.move_to(c.p(0.166 + ox, sy));
                rope.line_to(c.p(0.194 + ox, sy));
            }
            if let Ok(path) = rope.build() {
                w.paint_path(path, hsla(0.09, 0.42, if dark { 0.52 } else { 0.44 }, 0.48 * k));
            }
            // rumah pohon kayu rinci bertengger di atas dahan kiri
            w.paint_quad(fill(Bounds::new(c.p(0.068, 0.232), size(px(bw * 0.1), px(bh * 0.115))), wood).corner_radii(px(3.)));
            // garis papan kayu horizontal + balkon pagar kayu kecil di kanan rumah
            let mut hpb = PathBuilder::stroke(px(1.2));
            for r in 1..4 {
                let py = 0.232 + r as f32 * 0.028;
                hpb.move_to(c.p(0.068, py));
                hpb.line_to(c.p(0.168, py));
            }
            // pagar balkon kecil
            hpb.move_to(c.p(0.168, 0.31));
            hpb.line_to(c.p(0.208, 0.31));
            hpb.move_to(c.p(0.168, 0.345));
            hpb.line_to(c.p(0.208, 0.345));
            for s in 0..=3 {
                let px_f = 0.168 + s as f32 * 0.0133;
                hpb.move_to(c.p(px_f, 0.31));
                hpb.line_to(c.p(px_f, 0.345));
            }
            if let Ok(path) = hpb.build() {
                w.paint_path(path, bark);
            }
            // atap miring berlumut hijau tipis di tepi atasnya
            poly(w, &[c.p(0.052, 0.235), c.p(0.118, 0.162), c.p(0.184, 0.235)], bark);
            poly(w, &[c.p(0.056, 0.23), c.p(0.118, 0.162), c.p(0.145, 0.192), c.p(0.088, 0.222)], hsla(0.34, 0.52, if dark { 0.38 } else { 0.42 }, 0.52 * k));
            // jendela kotak bercahaya hangat berpalang
            let win_c = c.p(0.118, 0.282);
            c.glow(w, win_c, m * 0.075, hsla(0.12, 0.92, 0.7, 0.28 * k));
            w.paint_quad(fill(Bounds::new(c.p(0.101, 0.264), size(px(bw * 0.034), px(bh * 0.038))), hsla(0.12, 0.92, 0.72, 0.68 * k)).corner_radii(px(2.)).border_widths(px(1.5)).border_color(bark));
            // dedaunan rimbun membingkai sudut kiri & kanan atas + lentera menggantung di dahan kanan
            c.fluffy_cloud(w, 0.08, 0.06, bw * 0.13, bh * 0.065, leaf);
            c.fluffy_cloud(w, 0.18, 0.05, bw * 0.08, bh * 0.045, leaf_hi);
            c.fluffy_cloud(w, 0.92, 0.08, bw * 0.14, bh * 0.07, leaf);
            c.fluffy_cloud(w, 0.82, 0.06, bw * 0.08, bh * 0.045, leaf_hi);
            c.lantern_from(w, 0.855, 0.215, 0.142, m * 0.028, hsla(0.09, 0.8, 0.56, 0.54 * k), hsla(0.11, 0.92, 0.68, 0.34 * k), 1.2);
            c.fern(w, 0.94, 0.97, -1.0, 0.085, leaf, 0.6);
            // 2 burung kecil & daun gugur melayang
            for i in 0..2u32 {
                let bx = (0.38 + i as f32 * 0.065 + secs * 0.015) % 1.06 - 0.03;
                c.bird(w, bx, 0.13 + i as f32 * 0.028, 5.0, 0.35 + 0.24 * (secs * 4.4 + i as f32).sin(), hsla(0.55, 0.22, if dark { 0.8 } else { 0.32 }, 0.42 * k));
            }
            c.petals(w, 18, hsla(0.32, 0.56, if dark { 0.54 } else { 0.44 }, 0.45 * k), 795);
            c.ground(w, hsla(0.35, 0.44, if dark { 0.22 } else { 0.5 }, 0.16 * k), 0.085);
        }
        _ => return false,
    }
    true
}
