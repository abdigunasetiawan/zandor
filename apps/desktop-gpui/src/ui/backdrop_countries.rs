//! Adegan latar kategori Negara & Wisata Populer Dunia (20 adegan).
use super::{agrad, arc_stroke, clear, dot, ellipse, hgrad, poly, rnd, rot_ellipse, star_poly, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};
use std::f32::consts::{PI, TAU};

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::ParisEiffel => {
            // Langit malam-senja Paris: nila gelap di atas, lembayung hangat lembut di cakrawala
            c.sky(w, hsla(0.65, 0.52, if dark { 0.16 } else { 0.56 }, if dark { 0.25 } else { 0.17 }), 0.72);
            c.glow_ellipse(w, c.p(0.86, 0.72), bw * 0.26, bh * 0.22, hsla(0.09, 0.75, 0.58, if dark { 0.16 } else { 0.12 }));
            c.stars_rich(w, 68, 0.52, 0.52, 101);
            c.shooting_star(w, 12.0, c.star_col, 111);
            c.crescent(w, 0.14, 0.14, m * 0.036, hsla(0.13, 0.48, 0.88, 0.72 * k));
            c.cloud_drift(w, 0.32, 0.16, 0.0036, bw * 0.1, bh * 0.024, hsla(0.66, 0.28, if dark { 0.48 } else { 0.84 }, 0.16 * k));

            // Kanan: Menara Eiffel super rinci (cx = 0.875)
            let ex = 0.875f32;
            let iron = hsla(0.08, 0.28, if dark { 0.34 } else { 0.36 }, if dark { 0.66 } else { 0.44 });
            let iron_hi = hsla(0.11, 0.65, if dark { 0.64 } else { 0.52 }, 0.48 * k);
            let gold = hsla(0.12, 0.92, if dark { 0.74 } else { 0.56 }, 0.68 * k);
            // Sorotan lampu puncak menyapu pelan kiri-kanan
            let sweep = 0.22 * (secs * 0.42).sin();
            let tip = c.p(ex, 0.155);
            poly(
                w,
                &[
                    tip,
                    c.p(ex - 0.26 + sweep * 0.35, 0.02),
                    c.p(ex - 0.16 + sweep * 0.35, 0.0),
                ],
                agrad(135.0, Hsla { a: 0.22 * k, ..gold }, clear(gold)),
            );
            poly(
                w,
                &[
                    tip,
                    c.p(ex + 0.14 - sweep * 0.25, 0.02),
                    c.p(ex + 0.22 - sweep * 0.25, 0.10),
                ],
                agrad(45.0, Hsla { a: 0.18 * k, ..gold }, clear(gold)),
            );
            // Siluet 2 kaki luar melengkung + ruang tengah terbuka
            poly(
                w,
                &[
                    c.p(ex - 0.095, 0.88),
                    c.p(ex - 0.062, 0.72),
                    c.p(ex - 0.036, 0.54),
                    c.p(ex - 0.014, 0.30),
                    c.p(ex - 0.008, 0.20),
                    c.p(ex + 0.008, 0.20),
                    c.p(ex + 0.014, 0.30),
                    c.p(ex + 0.036, 0.54),
                    c.p(ex + 0.062, 0.72),
                    c.p(ex + 0.095, 0.88),
                    c.p(ex + 0.058, 0.88),
                    c.p(ex + 0.038, 0.78),
                    c.p(ex, 0.755),
                    c.p(ex - 0.038, 0.78),
                    c.p(ex - 0.058, 0.88),
                ],
                vgrad(iron, Hsla { a: iron.a * 0.78, ..iron }),
            );
            // Lengkungan dekoratif kaki bawah
            arc_stroke(w, c.p(ex, 0.865), bw * 0.052, bh * 0.095, PI, TAU, 0.0, 2.2, iron_hi);
            // 3 dek observasi (dek 1, dek 2, dek puncak) + antena
            for (dy, dw, dh) in [(0.715f32, 0.132f32, 0.016f32), (0.535, 0.082, 0.014), (0.235, 0.028, 0.012)] {
                w.paint_quad(
                    fill(Bounds::new(c.p(ex - dw * 0.5, dy), size(px(bw * dw), px(bh * dh))), iron_hi).corner_radii(px(1.5)),
                );
            }
            // Kisi-kisi X besi baja dalam 1 stroke + puncak antena
            let mut lat = PathBuilder::stroke(px(1.15));
            lat.move_to(c.p(ex, 0.20));
            lat.line_to(c.p(ex, 0.135));
            let segs = [
                (0.715f32, 0.545f32, 0.056f32, 0.035f32, 4u32),
                (0.535, 0.245, 0.032, 0.011, 7),
            ];
            for (y0, y1, w0, w1, steps) in segs {
                for s in 0..steps {
                    let t0 = s as f32 / steps as f32;
                    let t1 = (s + 1) as f32 / steps as f32;
                    let ya = y0 + (y1 - y0) * t0;
                    let yb = y0 + (y1 - y0) * t1;
                    let wa = w0 + (w1 - w0) * t0;
                    let wb = w0 + (w1 - w0) * t1;
                    lat.move_to(c.p(ex - wa, ya));
                    lat.line_to(c.p(ex + wb, yb));
                    lat.move_to(c.p(ex + wa, ya));
                    lat.line_to(c.p(ex - wb, yb));
                }
            }
            if let Ok(path) = lat.build() {
                w.paint_path(path, iron_hi);
            }
            // Pendaran puncak & kilau bintang kecil berkedip elegan di badan menara
            c.glow(w, tip, 18.0, Hsla { a: 0.42 * k, ..gold });
            star_poly(w, tip, 5.2, 1.8, 4, secs * 0.35, gold);
            for i in 0..14u32 {
                let ty = 0.25 + rnd(i, 102) * 0.58;
                let max_hw = 0.008 + ((ty - 0.22) / 0.66).powf(1.35) * 0.068;
                let tx = ex + (rnd(i, 103) - 0.5) * 2.0 * max_hw;
                let tw = ((secs * (1.8 + rnd(i, 104) * 2.2) + i as f32 * 1.9).sin() * 0.5 + 0.5).powf(2.4);
                if tw > 0.35 {
                    c.star_sparkle(w, c.p(tx, ty), 2.2 + tw * 2.8, Hsla { a: 0.78 * tw * k, ..gold });
                }
            }

            // Kiri: Bangunan Haussmann beratap mansard, lampu jalan Paris & awning kafe
            let wall = hsla(0.10, 0.22, if dark { 0.28 } else { 0.68 }, if dark { 0.52 } else { 0.32 });
            let mansard = hsla(0.61, 0.24, if dark { 0.22 } else { 0.42 }, if dark { 0.58 } else { 0.36 });
            let win_c = hsla(0.11, 0.85, if dark { 0.72 } else { 0.60 }, 0.55 * k);
            for (bx, bwd, bht) in [(0.0f32, 0.105f32, 0.27f32), (0.102, 0.088, 0.225)] {
                let top_y = 0.88 - bht;
                w.paint_quad(fill(Bounds::new(c.p(bx, top_y), size(px(bw * bwd), px(bh * bht))), vgrad(wall, Hsla { a: wall.a * 0.7, ..wall })));
                poly(
                    w,
                    &[c.p(bx - 0.004, top_y + 0.004), c.p(bx + 0.012, top_y - 0.048), c.p(bx + bwd - 0.012, top_y - 0.048), c.p(bx + bwd + 0.004, top_y + 0.004)],
                    mansard,
                );
                for r in 0..3u32 {
                    for col_i in 0..3u32 {
                        let wx = bx + 0.014 + col_i as f32 * (bwd - 0.028) / 2.4;
                        let wy = top_y + 0.025 + r as f32 * 0.056;
                        if wy < 0.80 {
                            let lit = if rnd(r * 7 + col_i, 108) < 0.62 { win_c } else { Hsla { a: 0.18 * k, ..mansard } };
                            w.paint_quad(fill(Bounds::new(c.p(wx, wy), size(px(bw * 0.014), px(bh * 0.032))), lit).corner_radii(px(1.5)));
                        }
                    }
                }
            }
            // Awning kafe bergaris merah-krem & lampu jalan klasik Paris di kiri bawah
            for s in 0..6u32 {
                let sx = 0.01 + s as f32 * 0.015;
                let acol = if s % 2 == 0 { hsla(0.98, 0.68, if dark { 0.44 } else { 0.48 }, 0.55 * k) } else { hsla(0.11, 0.35, 0.86, 0.48 * k) };
                poly(w, &[c.p(sx, 0.805), c.p(sx + 0.015, 0.805), c.p(sx + 0.018, 0.832), c.p(sx + 0.003, 0.832)], acol);
            }
            let lamp_x = 0.198f32;
            let mut lp = PathBuilder::stroke(px(2.0));
            lp.move_to(c.p(lamp_x, 0.885));
            lp.line_to(c.p(lamp_x, 0.72));
            if let Ok(path) = lp.build() {
                w.paint_path(path, iron);
            }
            c.glow(w, c.p(lamp_x, 0.715), 22.0, Hsla { a: 0.38 * k, ..gold });
            dot(w, c.p(lamp_x, 0.715), 3.2, gold);

            // Bawah: Sungai Seine tenang + perahu wisata melintas mulus + pantulan emas menara
            let seine = hsla(0.62, 0.42, if dark { 0.14 } else { 0.46 }, if dark { 0.34 } else { 0.18 });
            c.wave(w, 0.885, 0.006, 9.0, 0.55, 0.4, seine);
            let sbx = c.wrap_x(0.35, 0.013, 0.09);
            let boat_c = hsla(0.64, 0.26, if dark { 0.24 } else { 0.34 }, 0.72 * k);
            poly(w, &[c.p(sbx, 0.908), c.p(sbx + 0.068, 0.908), c.p(sbx + 0.060, 0.922), c.p(sbx + 0.008, 0.922)], boat_c);
            w.paint_quad(fill(Bounds::new(c.p(sbx + 0.012, 0.896), size(px(bw * 0.044), px(bh * 0.012))), hsla(0.12, 0.88, 0.74, 0.66 * k)).corner_radii(px(2.0)));
            c.glow_ellipse(w, c.p(ex, 0.935), bw * 0.07, bh * 0.05, Hsla { a: 0.24 * k, ..gold });
            c.water_shimmer(w, ex, 0.895, 0.985, 0.055, 9, Hsla { a: 0.55 * k, ..gold }, 109);
            c.water_shimmer(w, lamp_x, 0.905, 0.975, 0.018, 5, Hsla { a: 0.42 * k, ..gold }, 110);
        }

        Scene::TokyoShibuya => {
            // Langit malam Tokyo indigo + bintang tipis + pendaran kota neon
            c.sky(w, hsla(0.66, 0.58, if dark { 0.14 } else { 0.48 }, if dark { 0.26 } else { 0.18 }), 0.68);
            c.stars(w, 42, 0.42, 0.36, 120);
            c.glow_ellipse(w, c.p(0.12, 0.78), bw * 0.24, bh * 0.22, hsla(0.88, 0.85, 0.56, if dark { 0.14 } else { 0.09 }));
            c.glow_ellipse(w, c.p(0.88, 0.76), bw * 0.22, bh * 0.24, hsla(0.02, 0.88, 0.56, if dark { 0.15 } else { 0.10 }));

            // Kanan: Tokyo Tower merah-putih berkisi baja dengan dek ganda & antena
            let tx = 0.88f32;
            let red = hsla(0.01, 0.86, if dark { 0.54 } else { 0.50 }, if dark { 0.72 } else { 0.52 });
            let wht = hsla(0.08, 0.18, if dark { 0.88 } else { 0.82 }, if dark { 0.62 } else { 0.46 });
            let bands = [
                (0.85f32, 0.73f32, 0.085f32, 0.052f32, true),
                (0.73, 0.61, 0.052, 0.036, false),
                (0.61, 0.47, 0.036, 0.023, true),
                (0.47, 0.34, 0.023, 0.014, false),
                (0.34, 0.20, 0.014, 0.006, true),
            ];
            for (y0, y1, w0, w1, is_red) in bands {
                let col = if is_red { red } else { wht };
                poly(
                    w,
                    &[c.p(tx - w0, y0), c.p(tx - w1, y1), c.p(tx + w1, y1), c.p(tx + w0, y0)],
                    vgrad(col, Hsla { a: col.a * 0.78, ..col }),
                );
            }
            // Kisi-kisi baja X Tokyo Tower dalam 1 stroke + antena
            let mut tr = PathBuilder::stroke(px(1.1));
            tr.move_to(c.p(tx, 0.20));
            tr.line_to(c.p(tx, 0.115));
            for s in 0..8u32 {
                let t0 = s as f32 / 8.0;
                let t1 = (s + 1) as f32 / 8.0;
                let ya = 0.84 - t0 * 0.62;
                let yb = 0.84 - t1 * 0.62;
                let wa = 0.075 * (1.0 - t0).powf(1.25) + 0.006;
                let wb = 0.075 * (1.0 - t1).powf(1.25) + 0.006;
                tr.move_to(c.p(tx - wa, ya));
                tr.line_to(c.p(tx + wb, yb));
                tr.move_to(c.p(tx + wa, ya));
                tr.line_to(c.p(tx - wb, yb));
            }
            if let Ok(path) = tr.build() {
                w.paint_path(path, hsla(0.06, 0.45, 0.82, 0.42 * k));
            }
            // Main Deck & Top Deck Tokyo Tower berlampu hangat
            let deck_lit = hsla(0.11, 0.92, 0.74, 0.78 * k);
            w.paint_quad(fill(Bounds::new(c.p(tx - 0.044, 0.595), size(px(bw * 0.088), px(bh * 0.022))), red).corner_radii(px(2.0)));
            w.paint_quad(fill(Bounds::new(c.p(tx - 0.040, 0.602), size(px(bw * 0.080), px(3.0))), deck_lit));
            w.paint_quad(fill(Bounds::new(c.p(tx - 0.022, 0.345), size(px(bw * 0.044), px(bh * 0.016))), wht).corner_radii(px(2.0)));
            w.paint_quad(fill(Bounds::new(c.p(tx - 0.018, 0.351), size(px(bw * 0.036), px(2.5))), deck_lit));
            let blink = 0.4 + 0.6 * ((secs * 2.1).sin() * 0.5 + 0.5);
            c.glow(w, c.p(tx, 0.115), 14.0, hsla(0.0, 0.95, 0.60, 0.45 * blink * k));
            dot(w, c.p(tx, 0.115), 2.6, hsla(0.0, 0.95, 0.68, 0.85 * blink * k));

            // Kiri: Gedung Shibuya + papan reklame neon vertikal (cyan, magenta, kuning) + lentera izakaya
            let bld = hsla(0.67, 0.32, if dark { 0.17 } else { 0.44 }, if dark { 0.58 } else { 0.28 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.42), size(px(bw * 0.11), px(bh * 0.44))), bld));
            w.paint_quad(fill(Bounds::new(c.p(0.105, 0.52), size(px(bw * 0.085), px(bh * 0.34))), Hsla { l: bld.l * 1.15, ..bld }));
            let signs = [
                (0.022f32, 0.45f32, 0.022f32, 0.17f32, hsla(0.52, 0.95, 0.62, 0.66 * k)),
                (0.064, 0.48, 0.024, 0.19, hsla(0.89, 0.92, 0.62, 0.64 * k)),
                (0.125, 0.55, 0.020, 0.15, hsla(0.14, 0.95, 0.64, 0.66 * k)),
                (0.158, 0.59, 0.018, 0.12, hsla(0.52, 0.92, 0.66, 0.56 * k)),
            ];
            for (sx, sy, sw, sh, scol) in signs {
                c.glow_ellipse(w, c.p(sx + sw * 0.5, sy + sh * 0.5), bw * sw * 1.6, bh * sh * 0.8, Hsla { a: scol.a * 0.32, ..scol });
                w.paint_quad(
                    fill(Bounds::new(c.p(sx, sy), size(px(bw * sw), px(bh * sh))), Hsla { a: scol.a * 0.24, ..scol })
                        .corner_radii(px(2.5))
                        .border_widths(px(1.5))
                        .border_color(scol),
                );
                // Garis-garis aksara neon vertikal di dalam papan
                let mut gp = PathBuilder::stroke(px(1.4));
                for r in 0..5u32 {
                    let ry = sy + 0.018 + r as f32 * (sh - 0.032) / 4.2;
                    gp.move_to(c.p(sx + sw * 0.24, ry));
                    gp.line_to(c.p(sx + sw * 0.76, ry));
                }
                if let Ok(path) = gp.build() {
                    w.paint_path(path, scol);
                }
            }
            // Lentera merah izakaya menggantung tepat dari kanopi gedung (bukan langit atas)
            w.paint_quad(fill(Bounds::new(c.p(0.024, 0.66), size(px(bw * 0.036), px(3.0))), bld));
            w.paint_quad(fill(Bounds::new(c.p(0.172, 0.68), size(px(bw * 0.028), px(3.0))), bld));
            c.lantern_from(w, 0.042, 0.72, 0.66, 11.5, hsla(0.01, 0.88, 0.52, 0.65 * k), hsla(0.06, 0.95, 0.62, 0.38 * k), 0.4);
            c.lantern_from(w, 0.188, 0.74, 0.68, 10.0, hsla(0.01, 0.88, 0.52, 0.60 * k), hsla(0.06, 0.95, 0.62, 0.34 * k), 1.9);

            // Bawah: Rel layang + kereta Yamanote melintas pelan + pantulan neon di jalan basah
            let track_col = hsla(0.65, 0.22, if dark { 0.20 } else { 0.40 }, if dark { 0.54 } else { 0.30 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.855), size(px(bw), px(bh * 0.022))), track_col));
            for p_i in 0..6u32 {
                let px_f = 0.04 + p_i as f32 * 0.185;
                if px_f < 0.24 || px_f > 0.76 {
                    w.paint_quad(fill(Bounds::new(c.p(px_f, 0.875), size(px(bw * 0.018), px(bh * 0.125))), track_col));
                }
            }
            let train_x = (secs * 0.055) % 1.38 - 0.32;
            let train_body = hsla(0.58, 0.16, if dark { 0.32 } else { 0.52 }, 0.62 * k);
            let yama_green = hsla(0.32, 0.78, 0.52, 0.72 * k);
            let train_win = hsla(0.13, 0.88, 0.78, 0.68 * k);
            for car in 0..3u32 {
                let cx = train_x + car as f32 * 0.095;
                w.paint_quad(fill(Bounds::new(c.p(cx, 0.822), size(px(bw * 0.088), px(bh * 0.032))), train_body).corner_radii(px(2.5)));
                w.paint_quad(fill(Bounds::new(c.p(cx, 0.844), size(px(bw * 0.088), px(3.0))), yama_green));
                for wi in 0..4u32 {
                    w.paint_quad(fill(Bounds::new(c.p(cx + 0.008 + wi as f32 * 0.019, 0.828), size(px(bw * 0.013), px(bh * 0.012))), train_win).corner_radii(px(1.0)));
                }
            }
            c.ground(w, hsla(0.66, 0.42, if dark { 0.12 } else { 0.44 }, if dark { 0.30 } else { 0.16 }), 0.13);
            c.water_shimmer(w, 0.09, 0.89, 0.985, 0.075, 7, hsla(0.89, 0.92, 0.62, 0.46 * k), 121);
            c.water_shimmer(w, 0.16, 0.90, 0.985, 0.045, 6, hsla(0.52, 0.92, 0.62, 0.42 * k), 122);
            c.water_shimmer(w, tx, 0.89, 0.985, 0.065, 8, hsla(0.02, 0.88, 0.58, 0.48 * k), 123);
            c.falling(w, 28, 0.04, 0.04, 0.9, 1.1, 0.006, hsla(0.54, 0.85, 0.78, 0.22 * k), 124);
        }

        Scene::KyotoTorii => {
            // Langit fajar/senja lembut Kyoto + pegunungan kuil jauh
            c.sky(w, hsla(0.97, 0.46, if dark { 0.24 } else { 0.74 }, if dark { 0.24 } else { 0.18 }), 0.68);
            c.glow_ellipse(w, c.p(0.16, 0.20), bw * 0.26, bh * 0.20, hsla(0.06, 0.88, 0.66, if dark { 0.18 } else { 0.14 }));
            c.sun_orb(w, 0.15, 0.16, m * 0.042, hsla(0.05, 0.86, 0.66, 0.48 * k));
            let hill_c = hsla(0.75, 0.26, if dark { 0.18 } else { 0.48 }, if dark { 0.28 } else { 0.16 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.76), (0.12, 0.65), (0.24, 0.78), (0.35, 0.88), (0.65, 0.88), (0.78, 0.75), (0.90, 0.64), (1.0, 0.74)],
                hill_c,
                clear(hill_c),
            );

            // Lorong 4 lapis gerbang Torii Fushimi Inari di tepi kiri & kanan (perspektif mengecil)
            let verm = hsla(0.02, 0.88, if dark { 0.48 } else { 0.46 }, if dark { 0.76 } else { 0.54 });
            let cap_blk = hsla(0.65, 0.18, if dark { 0.14 } else { 0.22 }, if dark { 0.80 } else { 0.58 });
            let gold_plaque = hsla(0.12, 0.85, 0.66, 0.68 * k);
            for side in [-1.0f32, 1.0] {
                for layer in (0..4u32).rev() {
                    let lf = layer as f32;
                    let scale = 1.0 - lf * 0.18;
                    let cx = if side < 0.0 { 0.115 + lf * 0.028 } else { 0.885 - lf * 0.028 };
                    let base_y = 0.97 - lf * 0.032;
                    let hgt = 0.34 * scale;
                    let top_y = base_y - hgt;
                    let span = 0.072 * scale;
                    let alpha_f = 1.0 - lf * 0.16;
                    let vcol = Hsla { a: verm.a * alpha_f, ..verm };
                    let bcol = Hsla { a: cap_blk.a * alpha_f, ..cap_blk };
                    let pw = 0.011 * scale;
                    // Dua tiang sedikit miring ke dalam + alas batu hitam nemaki
                    for dir in [-1.0f32, 1.0] {
                        let bx = cx + dir * span;
                        let tx = cx + dir * span * 0.88;
                        poly(
                            w,
                            &[c.p(bx - pw, base_y), c.p(tx - pw * 0.82, top_y + 0.014 * scale), c.p(tx + pw * 0.82, top_y + 0.014 * scale), c.p(bx + pw, base_y)],
                            vcol,
                        );
                        w.paint_quad(fill(Bounds::new(c.p(bx - pw * 1.25, base_y - 0.032 * scale), size(px(bw * pw * 2.5), px(bh * 0.034 * scale))), bcol));
                    }
                    // Balok nuki tembus tiang
                    w.paint_quad(fill(Bounds::new(c.p(cx - span * 1.22, top_y + 0.048 * scale), size(px(bw * span * 2.44), px(bh * 0.016 * scale))), vcol));
                    // Balok atas melengkung kasagi (vermilion bawah + hitam atas)
                    let k_w = span * 1.48;
                    poly(
                        w,
                        &[
                            c.p(cx - k_w, top_y + 0.004 * scale),
                            c.p(cx - k_w * 0.72, top_y + 0.022 * scale),
                            c.p(cx + k_w * 0.72, top_y + 0.022 * scale),
                            c.p(cx + k_w, top_y + 0.004 * scale),
                            c.p(cx + k_w * 0.92, top_y + 0.030 * scale),
                            c.p(cx - k_w * 0.92, top_y + 0.030 * scale),
                        ],
                        vcol,
                    );
                    poly(
                        w,
                        &[
                            c.p(cx - k_w * 1.04, top_y - 0.004 * scale),
                            c.p(cx - k_w * 0.65, top_y + 0.012 * scale),
                            c.p(cx + k_w * 0.65, top_y + 0.012 * scale),
                            c.p(cx + k_w * 1.04, top_y - 0.004 * scale),
                            c.p(cx + k_w, top_y + 0.016 * scale),
                            c.p(cx - k_w, top_y + 0.016 * scale),
                        ],
                        bcol,
                    );
                    // Papan tengah gakuzuka bertulis emas
                    w.paint_quad(fill(Bounds::new(c.p(cx - 0.009 * scale, top_y + 0.022 * scale), size(px(bw * 0.018 * scale), px(bh * 0.034 * scale))), bcol));
                    w.paint_quad(fill(Bounds::new(c.p(cx - 0.003 * scale, top_y + 0.028 * scale), size(px(bw * 0.006 * scale), px(bh * 0.020 * scale))), Hsla { a: gold_plaque.a * alpha_f, ..gold_plaque }));
                }
            }

            // Lentera batu toro berpijar hangat di sudut kiri & kanan bawah
            let stone = hsla(0.08, 0.12, if dark { 0.34 } else { 0.44 }, if dark { 0.66 } else { 0.46 });
            let fire_c = hsla(0.10, 0.95, 0.68, 0.78 * k);
            for lx in [0.035f32, 0.965] {
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.014, 0.945), size(px(bw * 0.028), px(bh * 0.035))), stone));
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.007, 0.875), size(px(bw * 0.014), px(bh * 0.072))), stone));
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.015, 0.842), size(px(bw * 0.030), px(bh * 0.034))), stone));
                let flk = 0.82 + 0.18 * (secs * 3.2 + lx * 20.0).sin();
                c.glow(w, c.p(lx, 0.858), 22.0, Hsla { a: 0.44 * flk * k, ..fire_c });
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.008, 0.849), size(px(bw * 0.016), px(bh * 0.020))), Hsla { a: fire_c.a * flk, ..fire_c }).corner_radii(px(2.0)));
                poly(w, &[c.p(lx - 0.024, 0.844), c.p(lx, 0.812), c.p(lx + 0.024, 0.844)], stone);
            }

            // Tajuk pohon maple merah (momiji) di sudut atas + puluhan daun maple jatuh berputar + kunang-kunang roh
            let maple1 = hsla(0.01, 0.82, if dark { 0.44 } else { 0.48 }, 0.42 * k);
            let maple2 = hsla(0.06, 0.86, if dark { 0.50 } else { 0.52 }, 0.36 * k);
            for (mx, my, rx, ry, col) in [
                (0.02f32, 0.04f32, 0.10f32, 0.07f32, maple1),
                (0.09, 0.02, 0.08, 0.055, maple2),
                (0.98, 0.05, 0.11, 0.075, maple1),
                (0.90, 0.02, 0.08, 0.055, maple2),
            ] {
                c.cloud(w, mx, my, bw * rx, bh * ry, col);
            }
            for i in 0..26u32 {
                let spd = 0.032 + rnd(i, 131) * 0.035;
                let fy = (rnd(i, 132) + secs * spd).rem_euclid(1.08) - 0.04;
                let raw = rnd(i, 133);
                let base_x = if raw < 0.44 { raw * 0.54 } else if raw > 0.56 { 0.76 + (raw - 0.56) * 0.54 } else { raw };
                let fade = if base_x > 0.22 && base_x < 0.78 {
                    ((0.26 - fy) / 0.10).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                if fade <= 0.01 {
                    continue;
                }
                let fx = (base_x + 0.024 * (secs * 0.9 + i as f32).sin()).rem_euclid(1.0);
                let rot = secs * (1.2 + rnd(i, 134)) + i as f32;
                let lcol = if i % 3 == 0 { maple2 } else { maple1 };
                rot_ellipse(w, c.p(fx, fy), 4.6, 2.3, rot, Hsla { a: 0.62 * fade * k, ..lcol });
            }
            c.fireflies(w, 14, 0.48, 0.92, hsla(0.13, 0.94, 0.74, 0.68 * k), 135);
            c.ground(w, hsla(0.04, 0.36, if dark { 0.14 } else { 0.40 }, if dark { 0.26 } else { 0.15 }), 0.08);
        }

        Scene::SeoulNamsan => {
            // Langit malam/senja Seoul ungu-biru lembut + bintang kaya + pendaran cakrawala
            c.sky(w, hsla(0.71, 0.50, if dark { 0.18 } else { 0.56 }, if dark { 0.25 } else { 0.17 }), 0.74);
            c.glow_ellipse(w, c.p(0.86, 0.68), bw * 0.24, bh * 0.18, hsla(0.84, 0.68, 0.56, if dark { 0.14 } else { 0.10 }));
            c.stars_rich(w, 64, 0.52, 0.50, 140);
            c.shooting_star(w, 12.0, c.star_col, 147);

            // Kanan: Bukit Namsan + hutan pinus + Menara N Seoul berpijar biru-pink berganti halus
            let namsan = hsla(0.68, 0.30, if dark { 0.16 } else { 0.42 }, if dark { 0.38 } else { 0.20 });
            c.hill(w, 0.88, 0.25, 0.28, namsan);
            for (px_f, ph) in [(0.76f32, 0.12f32), (0.80, 0.16), (0.94, 0.17), (0.98, 0.13)] {
                c.pine(w, px_f, ph, hsla(0.42, 0.32, if dark { 0.18 } else { 0.36 }, 0.44 * k));
            }
            let nx = 0.875f32;
            let tower_c = hsla(0.62, 0.18, if dark { 0.44 } else { 0.46 }, if dark { 0.68 } else { 0.46 });
            let blend = (secs * 0.45).sin() * 0.5 + 0.5;
            let glow_hue = 0.55 + blend * 0.35; // biru (0.55) <-> pink (0.90)
            let neon_c = hsla(glow_hue, 0.88, if dark { 0.66 } else { 0.54 }, 0.78 * k);
            // Paviliun dasar + tiang tinggi menara
            w.paint_quad(fill(Bounds::new(c.p(nx - 0.036, 0.695), size(px(bw * 0.072), px(bh * 0.055))), tower_c).corner_radii(px(2.0)));
            w.paint_quad(fill(Bounds::new(c.p(nx - 0.008, 0.36), size(px(bw * 0.016), px(bh * 0.34))), hgrad(tower_c, Hsla { l: tower_c.l * 1.25, ..tower_c })));
            // Dek observasi melingkar bertingkat 3 lapis + pendaran biru-pink
            c.glow_ellipse(w, c.p(nx, 0.345), bw * 0.072, bh * 0.055, Hsla { a: 0.34 * k, ..neon_c });
            w.paint_quad(fill(Bounds::new(c.p(nx - 0.028, 0.362), size(px(bw * 0.056), px(bh * 0.016))), tower_c).corner_radii(px(3.0)));
            w.paint_quad(fill(Bounds::new(c.p(nx - 0.036, 0.334), size(px(bw * 0.072), px(bh * 0.030))), tower_c).corner_radii(px(3.0)));
            w.paint_quad(fill(Bounds::new(c.p(nx - 0.034, 0.343), size(px(bw * 0.068), px(bh * 0.012))), neon_c).corner_radii(px(2.0)));
            w.paint_quad(fill(Bounds::new(c.p(nx - 0.024, 0.316), size(px(bw * 0.048), px(bh * 0.020))), tower_c).corner_radii(px(2.0)));
            // Puncak antena ramping + titik cahaya
            let mut ant = PathBuilder::stroke(px(2.0));
            ant.move_to(c.p(nx, 0.316));
            ant.line_to(c.p(nx, 0.165));
            if let Ok(path) = ant.build() {
                w.paint_path(path, tower_c);
            }
            c.glow(w, c.p(nx, 0.165), 14.0, Hsla { a: 0.42 * k, ..neon_c });
            dot(w, c.p(nx, 0.165), 2.8, neon_c);

            // Lampu kota jauh berkelip di kaki bukit kanan & kiri
            for i in 0..22u32 {
                let side_x = if i % 2 == 0 { 0.76 + rnd(i, 141) * 0.22 } else { 0.02 + rnd(i, 141) * 0.20 };
                let ly = 0.78 + rnd(i, 142) * 0.16;
                let tw = 0.55 + 0.45 * (secs * 1.4 + i as f32).sin();
                let lc = if i % 3 == 0 { neon_c } else { hsla(0.12, 0.85, 0.74, 0.58 * tw * k) };
                dot(w, c.p(side_x, ly), 1.4, lc);
            }

            // Kiri bawah: Rumah tradisional Hanok beratap melengkung bertingkat + jendela hanji hangat
            let roof_c = hsla(0.64, 0.22, if dark { 0.22 } else { 0.34 }, if dark { 0.70 } else { 0.46 });
            let stone_w = hsla(0.08, 0.14, if dark { 0.30 } else { 0.56 }, if dark { 0.56 } else { 0.34 });
            let hanji = hsla(0.11, 0.88, if dark { 0.74 } else { 0.64 }, 0.66 * k);
            // Badan & dinding batu Hanok
            w.paint_quad(fill(Bounds::new(c.p(0.015, 0.815), size(px(bw * 0.175), px(bh * 0.165))), vgrad(stone_w, Hsla { a: stone_w.a * 0.7, ..stone_w })));
            // Atap giwa melengkung 2 tingkat
            c.pagoda_roof(w, 0.102, 0.822, 0.205, 0.068, roof_c);
            c.pagoda_roof(w, 0.088, 0.748, 0.135, 0.052, roof_c);
            // Jendela kertas hanji berpijar hangat + kisi kayu
            for wx in [0.042f32, 0.095, 0.142] {
                c.glow(w, c.p(wx + 0.014, 0.875), 18.0, Hsla { a: 0.24 * k, ..hanji });
                w.paint_quad(fill(Bounds::new(c.p(wx, 0.852), size(px(bw * 0.028), px(bh * 0.052))), hanji).corner_radii(px(1.5)));
                let mut gr = PathBuilder::stroke(px(1.0));
                gr.move_to(c.p(wx + 0.014, 0.852));
                gr.line_to(c.p(wx + 0.014, 0.904));
                gr.move_to(c.p(wx, 0.878));
                gr.line_to(c.p(wx + 0.028, 0.878));
                if let Ok(path) = gr.build() {
                    w.paint_path(path, roof_c);
                }
            }
            // Pohon ginkgo emas di kiri & dahan sakura dari tepi kanan (1.0, 0.10) menopang tajuk sakura
            c.tree(w, 0.215, 0.22, hsla(0.08, 0.30, 0.26, 0.50 * k), hsla(0.13, 0.86, if dark { 0.54 } else { 0.52 }, 0.44 * k), 145);
            let mut sbr = PathBuilder::stroke(px(4.5));
            sbr.move_to(c.p(1.0, 0.10));
            sbr.curve_to(c.p(0.915, 0.145), c.p(0.96, 0.105));
            sbr.move_to(c.p(0.965, 0.118));
            sbr.line_to(c.p(0.94, 0.08));
            if let Ok(path) = sbr.build() {
                w.paint_path(path, hsla(0.05, 0.30, if dark { 0.22 } else { 0.30 }, 0.58 * k));
            }
            c.cloud(w, 0.97, 0.12, bw * 0.09, bh * 0.06, hsla(0.92, 0.68, if dark { 0.70 } else { 0.76 }, 0.28 * k));
            c.petals(w, 18, hsla(0.92, 0.74, if dark { 0.80 } else { 0.72 }, 0.46 * k), 146);
            c.ground(w, namsan, 0.08);
        }

        Scene::LondonBigBen => {
            // Langit berkabut senja London + awan lembut + camar Thames + 2 pita kabut halus
            c.sky(w, hsla(0.60, 0.34, if dark { 0.20 } else { 0.56 }, if dark { 0.24 } else { 0.17 }), 0.72);
            let lcld = hsla(0.60, 0.20, if dark { 0.58 } else { 0.88 }, 0.18 * k);
            c.cloud_drift(w, 0.26, 0.14, 0.004, bw * 0.10, bh * 0.028, lcld);
            c.cloud_drift(w, 0.68, 0.19, 0.0032, bw * 0.09, bh * 0.024, Hsla { a: lcld.a * 0.8, ..lcld });
            c.birds_flock(w, 4, 0.22, 0.015, 1.0, 5.2, hsla(0.58, 0.16, if dark { 0.84 } else { 0.34 }, 0.46 * k), 152);
            c.glow_ellipse(w, c.p(0.50, 0.74), bw * 0.48, bh * 0.20, hsla(0.08, 0.48, if dark { 0.44 } else { 0.68 }, if dark { 0.12 } else { 0.10 }));
            c.mist_band(w, 0.70, 0.010, 0.065, 0.18, hsla(0.58, 0.18, if dark { 0.76 } else { 0.92 }, 0.13 * k), 0.3);
            c.mist_band(w, 0.81, 0.008, 0.055, -0.14, hsla(0.10, 0.22, if dark { 0.74 } else { 0.90 }, 0.11 * k), 1.9);

            // Kiri jauh: Siluet Tower Bridge (2 menara kembar + 2 lintasan atas + kabel gantung)
            let tb = hsla(0.61, 0.22, if dark { 0.26 } else { 0.44 }, if dark { 0.42 } else { 0.24 });
            for tx in [0.075f32, 0.195] {
                w.paint_quad(fill(Bounds::new(c.p(tx - 0.014, 0.65), size(px(bw * 0.028), px(bh * 0.23))), tb));
                poly(w, &[c.p(tx - 0.016, 0.65), c.p(tx, 0.595), c.p(tx + 0.016, 0.65)], tb);
            }
            w.paint_quad(fill(Bounds::new(c.p(0.075, 0.685), size(px(bw * 0.12), px(bh * 0.012))), tb));
            w.paint_quad(fill(Bounds::new(c.p(0.075, 0.705), size(px(bw * 0.12), px(bh * 0.009))), tb));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.825), size(px(bw * 0.28), px(bh * 0.014))), tb));
            let mut cab = PathBuilder::stroke(px(1.5));
            cab.move_to(c.p(0.0, 0.82));
            cab.curve_to(c.p(0.075, 0.68), c.p(0.036, 0.80));
            cab.move_to(c.p(0.195, 0.68));
            cab.curve_to(c.p(0.275, 0.82), c.p(0.236, 0.80));
            if let Ok(path) = cab.build() {
                w.paint_path(path, tb);
            }

            // Kanan: Menara Jam Elizabeth (Big Ben) gotik super rinci (cx = 0.885)
            let bx = 0.885f32;
            let stone = hsla(0.10, 0.34, if dark { 0.36 } else { 0.52 }, if dark { 0.72 } else { 0.46 });
            let stone_dk = hsla(0.09, 0.30, if dark { 0.24 } else { 0.36 }, if dark { 0.76 } else { 0.50 });
            let roof_c = hsla(0.59, 0.24, if dark { 0.20 } else { 0.34 }, if dark { 0.78 } else { 0.52 });
            let dial_c = hsla(0.12, 0.90, if dark { 0.78 } else { 0.72 }, 0.84 * k);
            // Badan menara + galeri jam
            w.paint_quad(fill(Bounds::new(c.p(bx - 0.044, 0.44), size(px(bw * 0.088), px(bh * 0.45))), hgrad(stone, stone_dk)));
            w.paint_quad(fill(Bounds::new(c.p(bx - 0.050, 0.32), size(px(bw * 0.100), px(bh * 0.125))), hgrad(stone, stone_dk)));
            // Menara lonceng terbuka + atap runcing bertingkat + finial
            w.paint_quad(fill(Bounds::new(c.p(bx - 0.034, 0.25), size(px(bw * 0.068), px(bh * 0.072))), stone_dk));
            poly(w, &[c.p(bx - 0.052, 0.322), c.p(bx - 0.034, 0.252), c.p(bx + 0.034, 0.252), c.p(bx + 0.052, 0.322)], roof_c);
            poly(w, &[c.p(bx - 0.036, 0.252), c.p(bx - 0.012, 0.175), c.p(bx + 0.012, 0.175), c.p(bx + 0.036, 0.252)], roof_c);
            poly(w, &[c.p(bx - 0.012, 0.175), c.p(bx, 0.105), c.p(bx + 0.012, 0.175)], roof_c);
            // Garis gotik vertikal di dinding menara (1 stroke)
            let mut goth = PathBuilder::stroke(px(1.1));
            for s in -3..=3 {
                let gx = bx + s as f32 * 0.011;
                goth.move_to(c.p(gx, 0.445));
                goth.line_to(c.p(gx, 0.87));
            }
            if let Ok(path) = goth.build() {
                w.paint_path(path, Hsla { a: stone_dk.a * 0.65, ..stone_dk });
            }
            // Wajah jam bundar emas bercahaya + 12 marka + jarum jam & menit
            let clock_c = c.p(bx, 0.382);
            let cr = m * 0.036;
            c.glow(w, clock_c, cr * 2.8, Hsla { a: 0.38 * k, ..dial_c });
            dot(w, clock_c, cr, dial_c);
            arc_stroke(w, clock_c, cr, cr, 0.0, TAU, 0.0, 2.0, stone_dk);
            let mut hands = PathBuilder::stroke(px(1.3));
            for m_i in 0..12u32 {
                let a = m_i as f32 / 12.0 * TAU;
                hands.move_to(point(clock_c.x + px(a.cos() * cr * 0.72), clock_c.y + px(a.sin() * cr * 0.72)));
                hands.line_to(point(clock_c.x + px(a.cos() * cr * 0.90), clock_c.y + px(a.sin() * cr * 0.90)));
            }
            let min_a = -PI * 0.5 + secs * 0.05;
            let hr_a = -PI * 0.5 + 1.8 + secs * 0.004;
            hands.move_to(clock_c);
            hands.line_to(point(clock_c.x + px(min_a.cos() * cr * 0.70), clock_c.y + px(min_a.sin() * cr * 0.70)));
            hands.move_to(clock_c);
            hands.line_to(point(clock_c.x + px(hr_a.cos() * cr * 0.46), clock_c.y + px(hr_a.sin() * cr * 0.46)));
            if let Ok(path) = hands.build() {
                w.paint_path(path, stone_dk);
            }

            // Tanggul batu & jalan tepi Thames (y=0.87..0.892) sebagai lintasan bus tingkat merah
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.872), size(px(bw), px(bh * 0.020))), stone_dk));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.870), size(px(bw), px(2.0))), stone));
            // Sudut kiri bawah: Kotak telepon merah K6 + bus tingkat merah beroda melintas mulus penuh lintas layar
            let red_uk = hsla(0.99, 0.82, if dark { 0.48 } else { 0.46 }, 0.72 * k);
            let phone_x = 0.025f32;
            w.paint_quad(fill(Bounds::new(c.p(phone_x, 0.795), size(px(bw * 0.032), px(bh * 0.076))), red_uk).corner_radii(px(3.0)));
            for r in 0..3u32 {
                for ci in 0..2u32 {
                    w.paint_quad(fill(
                        Bounds::new(c.p(phone_x + 0.005 + ci as f32 * 0.012, 0.808 + r as f32 * 0.016), size(px(bw * 0.009), px(bh * 0.011))),
                        hsla(0.12, 0.80, 0.78, 0.58 * k),
                    ));
                }
            }
            let bus_x = c.wrap_x(0.08, 0.026, 0.10);
            let wheel_c = hsla(0.62, 0.18, if dark { 0.12 } else { 0.20 }, 0.86 * k);
            w.paint_quad(fill(Bounds::new(c.p(bus_x, 0.822), size(px(bw * 0.068), px(bh * 0.046))), red_uk).corner_radii(px(3.0)));
            for r in 0..2u32 {
                for wi in 0..4u32 {
                    w.paint_quad(fill(
                        Bounds::new(c.p(bus_x + 0.006 + wi as f32 * 0.015, 0.828 + r as f32 * 0.018), size(px(bw * 0.011), px(bh * 0.011))),
                        hsla(0.12, 0.86, 0.78, 0.62 * k),
                    ));
                }
            }
            dot(w, c.p(bus_x + 0.015, 0.869), 4.0, wheel_c);
            dot(w, c.p(bus_x + 0.053, 0.869), 4.0, wheel_c);

            // Bawah: Sungai Thames dengan pantulan jam emas berkilau
            let thames = hsla(0.59, 0.34, if dark { 0.14 } else { 0.42 }, if dark { 0.36 } else { 0.19 });
            c.wave(w, 0.885, 0.006, 8.0, 0.48, 0.9, thames);
            c.glow_ellipse(w, c.p(bx, 0.94), bw * 0.068, bh * 0.045, Hsla { a: 0.25 * k, ..dial_c });
            c.water_shimmer(w, bx, 0.895, 0.985, 0.052, 9, Hsla { a: 0.58 * k, ..dial_c }, 151);
        }

        Scene::NewYorkSkyline => {
            // Langit senja/malam Manhattan + bintang kaya + pendaran cakrawala
            c.sky(w, hsla(0.65, 0.54, if dark { 0.15 } else { 0.52 }, if dark { 0.26 } else { 0.18 }), 0.70);
            c.glow_ellipse(w, c.p(0.88, 0.78), bw * 0.26, bh * 0.22, hsla(0.08, 0.78, 0.56, if dark { 0.15 } else { 0.10 }));
            c.stars_rich(w, 66, 0.50, 0.48, 160);
            c.cloud_drift(w, 0.35, 0.16, 0.0038, bw * 0.10, bh * 0.024, hsla(0.65, 0.28, if dark { 0.48 } else { 0.82 }, 0.15 * k));
            c.birds_flock(w, 3, 0.24, 0.015, 1.0, 5.0, hsla(0.62, 0.20, if dark { 0.80 } else { 0.32 }, 0.42 * k), 168);

            // Tepi kiri: Patung Liberty rinci (cx = 0.105)
            let lx = 0.105f32;
            let ped = hsla(0.09, 0.20, if dark { 0.28 } else { 0.48 }, if dark { 0.66 } else { 0.42 });
            let patina = hsla(0.47, 0.44, if dark { 0.48 } else { 0.44 }, if dark { 0.74 } else { 0.52 });
            let torch_c = hsla(0.11, 0.95, 0.70, 0.85 * k);
            // Pedestal batu bertingkat 3 lapis
            w.paint_quad(fill(Bounds::new(c.p(lx - 0.056, 0.845), size(px(bw * 0.112), px(bh * 0.045))), ped));
            w.paint_quad(fill(Bounds::new(c.p(lx - 0.042, 0.765), size(px(bw * 0.084), px(bh * 0.084))), hgrad(ped, Hsla { l: ped.l * 0.78, ..ped })));
            w.paint_quad(fill(Bounds::new(c.p(lx - 0.032, 0.725), size(px(bw * 0.064), px(bh * 0.042))), ped));
            // Siluet jubah toska-tembaga + lengan kiri memegang tablet + lengan kanan mengangkat obor
            poly(
                w,
                &[
                    c.p(lx - 0.026, 0.725),
                    c.p(lx - 0.020, 0.575),
                    c.p(lx - 0.028, 0.515),
                    c.p(lx - 0.012, 0.485),
                    c.p(lx + 0.014, 0.485),
                    c.p(lx + 0.022, 0.525),
                    c.p(lx + 0.020, 0.585),
                    c.p(lx + 0.028, 0.725),
                ],
                vgrad(patina, Hsla { l: patina.l * 0.76, ..patina }),
            );
            // Kepala + mahkota 7 duri memancar
            let head = c.p(lx, 0.466);
            dot(w, head, m * 0.014, patina);
            let mut cr = PathBuilder::stroke(px(1.4));
            for i in 0..7u32 {
                let a = -PI + 0.22 + i as f32 * (PI - 0.44) / 6.0;
                cr.move_to(point(head.x + px(a.cos() * m * 0.012), head.y + px(a.sin() * m * 0.012)));
                cr.line_to(point(head.x + px(a.cos() * m * 0.028), head.y + px(a.sin() * m * 0.028)));
            }
            if let Ok(path) = cr.build() {
                w.paint_path(path, patina);
            }
            // Lengan kanan terangkat + obor menyala emas berhalo
            poly(
                w,
                &[c.p(lx + 0.010, 0.495), c.p(lx + 0.026, 0.362), c.p(lx + 0.036, 0.365), c.p(lx + 0.022, 0.505)],
                patina,
            );
            let torch_pt = c.p(lx + 0.031, 0.346);
            let flk = 0.85 + 0.15 * (secs * 3.8).sin();
            c.glow(w, torch_pt, 26.0, Hsla { a: 0.45 * flk * k, ..torch_c });
            star_poly(w, torch_pt, 6.2 * flk, 2.2, 4, 0.0, torch_c);
            dot(w, torch_pt, 3.0, hsla(0.14, 0.98, 0.88, 0.86 * k));

            // Tepi kanan: Skyline Manhattan Art Deco + Empire State Building berpuncak jarum berkilau
            let sky_b = hsla(0.64, 0.28, if dark { 0.20 } else { 0.42 }, if dark { 0.72 } else { 0.44 });
            let win_ny = hsla(0.12, 0.86, 0.76, 0.62 * k);
            // Gedung pendukung di sisi kanan
            for (gx, gw, gh) in [(0.775f32, 0.044f32, 0.32f32), (0.818, 0.036, 0.27), (0.935, 0.065, 0.38)] {
                w.paint_quad(fill(Bounds::new(c.p(gx, 0.88 - gh), size(px(bw * gw), px(bh * gh))), sky_b));
            }
            // Empire State Building bertingkat di cx = 0.892
            let esx = 0.892f32;
            for (ey, ew, eh) in [(0.50f32, 0.072f32, 0.38f32), (0.37, 0.050, 0.135), (0.28, 0.030, 0.095), (0.23, 0.016, 0.055)] {
                w.paint_quad(fill(Bounds::new(c.p(esx - ew * 0.5, ey), size(px(bw * ew), px(bh * eh))), hgrad(sky_b, Hsla { l: sky_b.l * 1.32, ..sky_b })));
            }
            let mut spire = PathBuilder::stroke(px(1.8));
            spire.move_to(c.p(esx, 0.23));
            spire.line_to(c.p(esx, 0.125));
            if let Ok(path) = spire.build() {
                w.paint_path(path, hsla(0.13, 0.45, 0.82, 0.72 * k));
            }
            c.glow(w, c.p(esx, 0.125), 16.0, Hsla { a: 0.40 * k, ..torch_c });
            c.star_sparkle(w, c.p(esx, 0.125), 4.6, hsla(0.13, 0.90, 0.88, 0.82 * k));
            // Jendela menyala di Empire State & gedung sekitar
            for r in 0..14u32 {
                for ci in 0..4u32 {
                    if rnd(r * 13 + ci, 165) < 0.55 {
                        let wx = esx - 0.028 + ci as f32 * 0.016;
                        let wy = 0.52 + r as f32 * 0.023;
                        w.paint_quad(fill(Bounds::new(c.p(wx, wy), size(px(3.2), px(4.5))), win_ny));
                    }
                }
            }

            // Bawah: Jembatan kabel dengan dek horizontal solid di atas air + teluk + kapal feri kuning melintas pelan
            let mut br = PathBuilder::stroke(px(1.2));
            br.move_to(c.p(0.76, 0.78));
            br.line_to(c.p(0.76, 0.888));
            for s in 1..=5u32 {
                let t = s as f32 / 5.0;
                br.move_to(c.p(0.76, 0.785));
                br.line_to(c.p(0.76 - t * 0.088, 0.873));
            }
            if let Ok(path) = br.build() {
                w.paint_path(path, Hsla { a: 0.48 * k, ..sky_b });
            }
            w.paint_quad(fill(Bounds::new(c.p(0.665, 0.871), size(px(bw * 0.125), px(bh * 0.012))), sky_b));
            let bay = hsla(0.62, 0.46, if dark { 0.13 } else { 0.44 }, if dark { 0.36 } else { 0.19 });
            c.wave(w, 0.885, 0.006, 9.0, 0.5, 0.2, bay);
            // Kapal feri kecil Staten Island melintas pelan
            let fx = (secs * 0.016 + 0.18) % 1.16 - 0.08;
            let ferry_c = hsla(0.09, 0.82, if dark { 0.56 } else { 0.50 }, 0.66 * k);
            poly(w, &[c.p(fx, 0.905), c.p(fx + 0.052, 0.905), c.p(fx + 0.046, 0.920), c.p(fx + 0.006, 0.920)], ferry_c);
            w.paint_quad(fill(Bounds::new(c.p(fx + 0.010, 0.892), size(px(bw * 0.032), px(bh * 0.013))), hsla(0.12, 0.25, 0.90, 0.58 * k)));
            c.water_shimmer(w, esx, 0.895, 0.985, 0.070, 9, Hsla { a: 0.52 * k, ..win_ny }, 166);
            c.water_shimmer(w, lx, 0.900, 0.985, 0.042, 7, Hsla { a: 0.44 * k, ..torch_c }, 167);
        }

        Scene::VeniceCanal => {
            // Langit senja keemasan Italia + awan lembut hangat + matahari rendah
            c.sky(w, hsla(0.07, 0.66, if dark { 0.24 } else { 0.72 }, if dark { 0.24 } else { 0.18 }), 0.70);
            c.glow_ellipse(w, c.p(0.22, 0.24), bw * 0.28, bh * 0.20, hsla(0.10, 0.88, 0.66, if dark { 0.18 } else { 0.14 }));
            c.sun_orb(w, 0.18, 0.17, m * 0.038, hsla(0.10, 0.92, 0.68, 0.50 * k));
            let cld = hsla(0.08, 0.55, if dark { 0.74 } else { 0.94 }, if dark { 0.22 } else { 0.24 });
            c.cloud_drift(w, 0.34, 0.14, 0.004, bw * 0.085, bh * 0.032, cld);
            c.cloud_drift(w, 0.74, 0.16, 0.0032, bw * 0.090, bh * 0.034, cld);
            c.birds_flock(w, 4, 0.21, 0.016, 1.0, 5.2, hsla(0.08, 0.28, if dark { 0.84 } else { 0.32 }, 0.46 * k), 173);

            // Jembatan lengkung Rialto samar di tepi kanan-tengah jauh
            let rialto = hsla(0.09, 0.26, if dark { 0.36 } else { 0.62 }, if dark { 0.34 } else { 0.24 });
            poly(
                w,
                &[c.p(0.68, 0.86), c.p(0.74, 0.785), c.p(0.80, 0.785), c.p(0.85, 0.86), c.p(0.81, 0.86), c.p(0.77, 0.822), c.p(0.72, 0.86)],
                rialto,
            );

            // Deretan bangunan palazzi Venesia pastel (terakota, oker, krem) di kiri & kanan
            let frame_c = hsla(0.07, 0.24, if dark { 0.24 } else { 0.38 }, 0.52 * k);
            let win_lit = hsla(0.11, 0.86, 0.72, 0.60 * k);
            let palazzi = [
                (0.00f32, 0.105f32, 0.34f32, hsla(0.04, 0.58, if dark { 0.38 } else { 0.62 }, if dark { 0.62 } else { 0.38 })),
                (0.102, 0.092, 0.28, hsla(0.10, 0.56, if dark { 0.42 } else { 0.68 }, if dark { 0.58 } else { 0.36 })),
                (0.808, 0.092, 0.30, hsla(0.09, 0.42, if dark { 0.46 } else { 0.74 }, if dark { 0.58 } else { 0.36 })),
                (0.896, 0.106, 0.36, hsla(0.03, 0.54, if dark { 0.36 } else { 0.58 }, if dark { 0.62 } else { 0.38 })),
            ];
            for (px_f, pw, ph, pcol) in palazzi {
                let ty = 0.86 - ph;
                w.paint_quad(fill(Bounds::new(c.p(px_f, ty), size(px(bw * pw), px(bh * ph))), vgrad(pcol, Hsla { a: pcol.a * 0.78, ..pcol })));
                // Atap genteng terakota miring
                poly(
                    w,
                    &[c.p(px_f - 0.005, ty + 0.004), c.p(px_f + pw * 0.14, ty - 0.034), c.p(px_f + pw * 0.86, ty - 0.034), c.p(px_f + pw + 0.005, ty + 0.004)],
                    hsla(0.03, 0.62, if dark { 0.32 } else { 0.44 }, if dark { 0.66 } else { 0.44 }),
                );
                // 2 jendela lengkung Venesia + balkon kecil
                for wi in 0..2u32 {
                    let wx = px_f + pw * (0.16 + wi as f32 * 0.44);
                    c.arch_window(w, wx, ty + 0.045, pw * 0.26, 0.075, win_lit, Hsla { a: win_lit.a * 0.55, ..win_lit }, frame_c);
                    w.paint_quad(fill(Bounds::new(c.p(wx - 0.005, ty + 0.122), size(px(bw * (pw * 0.26 + 0.010)), px(3.5))), frame_c));
                }
            }

            // Kanal Venesia berkilau + tiang tambat kayu belang merah-putih miring + 2 gondola hitam berlentera
            let canal = hsla(0.54, 0.48, if dark { 0.18 } else { 0.48 }, if dark { 0.38 } else { 0.20 });
            c.wave(w, 0.855, 0.005, 8.0, 0.45, 0.5, canal);
            c.water_shimmer(w, 0.11, 0.875, 0.985, 0.08, 8, hsla(0.10, 0.88, 0.70, 0.50 * k), 171);
            c.water_shimmer(w, 0.89, 0.875, 0.985, 0.08, 8, hsla(0.08, 0.84, 0.66, 0.48 * k), 172);
            // 4 tiang tambat kayu belang merah-putih miring
            for (tx, tilt) in [(0.055f32, -0.007f32), (0.182, 0.006), (0.818, -0.006), (0.945, 0.007)] {
                let mut post = PathBuilder::stroke(px(4.2));
                post.move_to(c.p(tx, 0.955));
                post.line_to(c.p(tx + tilt, 0.815));
                if let Ok(path) = post.build() {
                    w.paint_path(path, hsla(0.01, 0.78, if dark { 0.50 } else { 0.48 }, 0.70 * k));
                }
                for st in 0..3u32 {
                    let t = 0.22 + st as f32 * 0.26;
                    dot(w, c.p(tx + tilt * t, 0.955 - t * 0.14), 2.1, hsla(0.10, 0.20, 0.94, 0.74 * k));
                }
            }
            // 2 gondola hitam ramping berhias lentera kecil di haluan mengapung tenang
            let gond_c = hsla(0.64, 0.22, if dark { 0.10 } else { 0.20 }, if dark { 0.84 } else { 0.64 });
            for (gx, dir, phase) in [(0.115f32, 1.0f32, 0.0f32), (0.875, -1.0, 2.1)] {
                let bob = 0.005 * (secs * 1.1 + phase).sin();
                let gy = 0.918 + bob;
                poly(
                    w,
                    &[
                        c.p(gx - 0.068 * dir, gy - 0.018),
                        c.p(gx - 0.048 * dir, gy + 0.002),
                        c.p(gx + 0.046 * dir, gy + 0.002),
                        c.p(gx + 0.072 * dir, gy - 0.026),
                        c.p(gx + 0.058 * dir, gy + 0.018),
                        c.p(gx - 0.054 * dir, gy + 0.018),
                    ],
                    gond_c,
                );
                let lpt = c.p(gx + 0.052 * dir, gy - 0.012);
                c.glow(w, lpt, 14.0, hsla(0.11, 0.94, 0.72, 0.44 * k));
                dot(w, lpt, 2.4, win_lit);
            }
            // Gondola melintas tenang menyusuri kanal Venesia
            let mgx = c.wrap_x(0.42, 0.011, 0.09);
            let mgy = 0.892 + 0.003 * (secs * 1.3).sin();
            poly(
                w,
                &[c.p(mgx - 0.048, mgy - 0.012), c.p(mgx - 0.034, mgy + 0.002), c.p(mgx + 0.034, mgy + 0.002), c.p(mgx + 0.052, mgy - 0.018), c.p(mgx + 0.042, mgy + 0.012), c.p(mgx - 0.038, mgy + 0.012)],
                gond_c,
            );
            let mlpt = c.p(mgx + 0.038, mgy - 0.008);
            c.glow(w, mlpt, 10.0, hsla(0.11, 0.94, 0.72, 0.38 * k));
            dot(w, mlpt, 2.0, win_lit);
        }

        Scene::Santorini => {
            // Langit biru cerah Mediterania + matahari hangat di kanan atas + awan halus
            c.sky(w, hsla(0.57, 0.76, if dark { 0.26 } else { 0.64 }, if dark { 0.24 } else { 0.18 }), 0.66);
            c.sun_orb(w, 0.86, 0.14, m * 0.044, hsla(0.12, 0.92, 0.72, 0.56 * k));
            c.cloud_drift(w, 0.30, 0.13, 0.004, bw * 0.078, bh * 0.028, hsla(0.56, 0.18, 0.96, 0.24 * k));
            c.birds_flock(w, 4, 0.21, 0.016, -1.0, 5.4, hsla(0.58, 0.22, if dark { 0.88 } else { 0.32 }, 0.48 * k), 182);

            // Tebing kaldera curam kiri & kanan (menopang penuh rumah tingkat 2 di 0.785)
            let cliff = hsla(0.06, 0.34, if dark { 0.24 } else { 0.44 }, if dark { 0.54 } else { 0.30 });
            poly(w, &[c.p(0.0, 0.52), c.p(0.15, 0.62), c.p(0.24, 0.86), c.p(0.0, 0.88)], vgrad(cliff, clear(cliff)));
            poly(w, &[c.p(1.0, 0.48), c.p(0.83, 0.58), c.p(0.772, 0.68), c.p(0.74, 0.86), c.p(1.0, 0.88)], vgrad(cliff, clear(cliff)));

            let white_w = hsla(0.56, 0.14, if dark { 0.86 } else { 0.97 }, if dark { 0.62 } else { 0.56 });
            let white_sh = hsla(0.58, 0.24, if dark { 0.66 } else { 0.82 }, if dark { 0.52 } else { 0.36 });
            let cobalt = hsla(0.60, 0.84, if dark { 0.46 } else { 0.44 }, if dark { 0.78 } else { 0.58 });
            // Bangunan bertingkat 3 level di kanan & kiri
            let tiers = [
                // Kanan (Oia domes 3 tingkat)
                (0.835f32, 0.52f32, 0.095f32, 0.095f32, true),
                (0.785, 0.62, 0.088, 0.090, true),
                (0.870, 0.64, 0.110, 0.105, true),
                // Kiri (rumah putih bertingkat)
                (0.020, 0.60, 0.095, 0.095, false),
                (0.095, 0.66, 0.088, 0.090, true),
                (0.010, 0.71, 0.105, 0.095, false),
            ];
            for (bx, by, bw_f, bh_f, has_dome) in tiers {
                w.paint_quad(fill(Bounds::new(c.p(bx, by), size(px(bw * bw_f), px(bh * bh_f))), hgrad(white_w, white_sh)).corner_radii(px(2.0)));
                // Jendela & pintu biru kecil
                w.paint_quad(fill(Bounds::new(c.p(bx + bw_f * 0.24, by + bh_f * 0.34), size(px(bw * 0.015), px(bh * 0.026))), cobalt).corner_radii(px(2.0)));
                w.paint_quad(fill(Bounds::new(c.p(bx + bw_f * 0.60, by + bh_f * 0.38), size(px(bw * 0.014), px(bh * 0.022))), cobalt).corner_radii(px(2.0)));
                if has_dome {
                    let dcx = bx + bw_f * 0.5;
                    let dc = c.p(dcx, by);
                    let drx = bw * bw_f * 0.38;
                    let dry = bh * 0.042;
                    let mut dpts = Vec::with_capacity(18);
                    for s in 0..=16 {
                        let a = PI + (s as f32 / 16.0) * PI;
                        dpts.push(point(dc.x + px(a.cos() * drx), dc.y + px(a.sin() * dry)));
                    }
                    poly(w, &dpts, vgrad(cobalt, Hsla { l: cobalt.l * 0.78, ..cobalt }));
                    w.paint_quad(fill(Bounds::new(c.p(bx - 0.002, by - 0.003), size(px(bw * (bw_f + 0.004)), px(3.0))), white_w));
                    // Salib kecil puncak kubah
                    let mut cr = PathBuilder::stroke(px(1.2));
                    cr.move_to(c.p(dcx, by - 0.042));
                    cr.line_to(c.p(dcx, by - 0.062));
                    cr.move_to(c.p(dcx - 0.006, by - 0.054));
                    cr.line_to(c.p(dcx + 0.006, by - 0.054));
                    if let Ok(path) = cr.build() {
                        w.paint_path(path, white_w);
                    }
                }
            }
            // Tangga bertingkat di tebing kanan & kiri
            for st in 0..6u32 {
                let sf = st as f32;
                w.paint_quad(fill(Bounds::new(c.p(0.765 + sf * 0.010, 0.80 - sf * 0.014), size(px(bw * 0.022), px(bh * 0.012))), white_w));
                w.paint_quad(fill(Bounds::new(c.p(0.185 - sf * 0.010, 0.81 - sf * 0.014), size(px(bw * 0.022), px(bh * 0.012))), white_w));
            }

            // Kiri atas: Kincir angin putih Santorini beratap kerucut berputar sangat pelan
            let wx = 0.072f32;
            let wy = 0.44f32;
            w.paint_quad(fill(Bounds::new(c.p(wx - 0.024, wy), size(px(bw * 0.048), px(bh * 0.16))), hgrad(white_w, white_sh)).corner_radii(px(3.0)));
            poly(w, &[c.p(wx - 0.028, wy + 0.004), c.p(wx, wy - 0.048), c.p(wx + 0.028, wy + 0.004)], hsla(0.08, 0.48, if dark { 0.40 } else { 0.44 }, 0.72 * k));
            let hub = c.p(wx + 0.014, wy + 0.022);
            let rot = secs * 0.18;
            let sail_c = hsla(0.09, 0.34, if dark { 0.82 } else { 0.56 }, 0.68 * k);
            let mut sp = PathBuilder::stroke(px(1.5));
            for b in 0..8u32 {
                let a = rot + b as f32 * TAU / 8.0;
                let r_len = m * 0.068;
                let tip = point(hub.x + px(a.cos() * r_len), hub.y + px(a.sin() * r_len));
                sp.move_to(hub);
                sp.line_to(tip);
                // Layar segitiga kecil di tiap jari-jari kincir
                let side_a = a + 0.24;
                poly(
                    w,
                    &[
                        point(hub.x + px(a.cos() * r_len * 0.32), hub.y + px(a.sin() * r_len * 0.32)),
                        tip,
                        point(hub.x + px(side_a.cos() * r_len * 0.86), hub.y + px(side_a.sin() * r_len * 0.86)),
                    ],
                    Hsla { a: 0.34 * k, ..white_w },
                );
            }
            if let Ok(path) = sp.build() {
                w.paint_path(path, sail_c);
            }
            dot(w, hub, 3.2, cobalt);

            // Sulur bunga bougainvillea magenta cerah bertangkai hijau tersambung ke dinding kiri & kanan
            let boug = hsla(0.90, 0.88, if dark { 0.56 } else { 0.52 }, 0.66 * k);
            let leaf = hsla(0.36, 0.54, if dark { 0.34 } else { 0.38 }, 0.52 * k);
            let mut vine = PathBuilder::stroke(px(1.8));
            vine.move_to(c.p(0.0, 0.57));
            vine.curve_to(c.p(0.048, 0.60), c.p(0.025, 0.58));
            vine.move_to(c.p(0.025, 0.58));
            vine.line_to(c.p(0.018, 0.63));
            vine.move_to(c.p(1.0, 0.49));
            vine.curve_to(c.p(0.938, 0.56), c.p(0.968, 0.51));
            vine.curve_to(c.p(0.968, 0.60), c.p(0.952, 0.585));
            vine.line_to(c.p(0.955, 0.64));
            if let Ok(path) = vine.build() {
                w.paint_path(path, leaf);
            }
            for (bx, by) in [(0.025f32, 0.58f32), (0.048, 0.60), (0.018, 0.63), (0.955, 0.50), (0.975, 0.54), (0.938, 0.56), (0.968, 0.60)] {
                rot_ellipse(w, c.p(bx - 0.008, by + 0.006), 6.0, 3.2, 0.5, leaf);
                dot(w, c.p(bx, by), 5.2, boug);
                dot(w, c.p(bx + 0.007, by - 0.006), 4.0, Hsla { l: (boug.l + 0.12).min(0.86), ..boug });
            }

            // Bawah: Laut Aegea biru dalam berombak halus + perahu layar melintas & shimmer matahari
            let aegean = hsla(0.59, 0.72, if dark { 0.24 } else { 0.44 }, if dark { 0.42 } else { 0.21 });
            c.wave(w, 0.855, 0.008, 7.0, 0.62, 0.0, aegean);
            let sb_x = c.wrap_x(0.45, 0.0085, 0.08);
            c.sailboat(w, sb_x, 0.862, (m * 0.019).clamp(8., 15.), 1.0, cobalt, white_w, 0.9);
            c.wave(w, 0.915, 0.006, 11.0, 0.85, 1.8, Hsla { l: aegean.l * 0.84, ..aegean });
            c.water_shimmer(w, 0.84, 0.875, 0.985, 0.075, 10, hsla(0.13, 0.88, 0.82, 0.52 * k), 181);
        }

        Scene::AmsterdamCanal => {
            // Langit sore lembut Belanda + awan berarak tenang
            c.sky(w, hsla(0.57, 0.52, if dark { 0.24 } else { 0.68 }, if dark { 0.24 } else { 0.17 }), 0.66);
            c.glow_ellipse(w, c.p(0.50, 0.66), bw * 0.46, bh * 0.22, hsla(0.09, 0.72, if dark { 0.52 } else { 0.76 }, if dark { 0.12 } else { 0.11 }));
            let cld = hsla(0.09, 0.26, if dark { 0.82 } else { 0.97 }, if dark { 0.22 } else { 0.26 });
            c.cloud_drift(w, 0.24, 0.14, 0.0042, bw * 0.088, bh * 0.032, cld);
            c.cloud_drift(w, 0.72, 0.16, 0.0034, bw * 0.082, bh * 0.030, cld);
            c.birds_flock(w, 3, 0.22, 0.014, 1.0, 5.2, hsla(0.58, 0.20, if dark { 0.82 } else { 0.34 }, 0.46 * k), 193);

            // Tepi kiri: Deretan 4 rumah kanal sempit beratap gable (stepped / bell / neck gable)
            let houses = [
                (0.002f32, 0.052f32, 0.30f32, hsla(0.02, 0.58, if dark { 0.36 } else { 0.44 }, if dark { 0.68 } else { 0.46 }), 0u32),
                (0.055, 0.050, 0.33, hsla(0.42, 0.44, if dark { 0.26 } else { 0.36 }, if dark { 0.68 } else { 0.46 }), 1),
                (0.106, 0.048, 0.28, hsla(0.10, 0.60, if dark { 0.40 } else { 0.52 }, if dark { 0.66 } else { 0.44 }), 2),
                (0.155, 0.052, 0.31, hsla(0.05, 0.42, if dark { 0.30 } else { 0.38 }, if dark { 0.68 } else { 0.46 }), 0),
            ];
            let trim_w = hsla(0.10, 0.18, 0.94, 0.68 * k);
            let win_am = hsla(0.12, 0.84, 0.74, 0.62 * k);
            for (hx, hw, hh, hcol, gable) in houses {
                let ty = 0.85 - hh;
                w.paint_quad(fill(Bounds::new(c.p(hx, ty), size(px(bw * hw), px(bh * (hh + 0.022)))), hcol));
                // Variasi atap gable khas Amsterdam
                match gable {
                    0 => {
                        // Stepped gable (atap tangga)
                        for st in 0..3u32 {
                            let sw = hw * (1.0 - st as f32 * 0.28);
                            w.paint_quad(fill(Bounds::new(c.p(hx + (hw - sw) * 0.5, ty - (st + 1) as f32 * 0.018), size(px(bw * sw), px(bh * 0.020))), hcol));
                        }
                    }
                    1 => {
                        // Bell gable (atap lonceng)
                        poly(
                            w,
                            &[c.p(hx, ty + 0.002), c.p(hx + hw * 0.16, ty - 0.024), c.p(hx + hw * 0.30, ty - 0.054), c.p(hx + hw * 0.70, ty - 0.054), c.p(hx + hw * 0.84, ty - 0.024), c.p(hx + hw, ty + 0.002)],
                            hcol,
                        );
                    }
                    _ => {
                        // Neck gable
                        w.paint_quad(fill(Bounds::new(c.p(hx + hw * 0.24, ty - 0.048), size(px(bw * hw * 0.52), px(bh * 0.050))), hcol));
                    }
                }
                // Jendela putih bertingkat 3 baris × 2 kolom
                for r in 0..3u32 {
                    for ci in 0..2u32 {
                        let wx = hx + hw * (0.16 + ci as f32 * 0.44);
                        let wy = ty + 0.032 + r as f32 * 0.072;
                        w.paint_quad(
                            fill(Bounds::new(c.p(wx, wy), size(px(bw * hw * 0.26), px(bh * 0.046))), win_am)
                                .border_widths(px(1.3))
                                .border_color(trim_w),
                        );
                    }
                }
            }

            // Tepi kanan: Kincir angin Belanda klasik rinci dengan 4 bilah berkisi berputar pelan
            let mx = 0.89f32;
            let mill_c = hsla(0.38, 0.38, if dark { 0.28 } else { 0.36 }, if dark { 0.72 } else { 0.50 });
            let wood_c = hsla(0.08, 0.44, if dark { 0.38 } else { 0.42 }, if dark { 0.72 } else { 0.52 });
            // Badan oktagonal meruncing menapak hingga dinding dermaga (y=0.872) + balkon kayu melingkar + tutup atap
            poly(
                w,
                &[c.p(mx - 0.052, 0.872), c.p(mx - 0.026, 0.475), c.p(mx + 0.026, 0.475), c.p(mx + 0.052, 0.872)],
                hgrad(mill_c, Hsla { l: mill_c.l * 0.76, ..mill_c }),
            );
            w.paint_quad(fill(Bounds::new(c.p(mx - 0.056, 0.675), size(px(bw * 0.112), px(bh * 0.014))), wood_c).corner_radii(px(2.0)));
            ellipse(w, c.p(mx, 0.478), bw * 0.030, bh * 0.032, wood_c);
            // 4 bilah kincir berkisi kayu berputar perlahan
            let hub = c.p(mx, 0.488);
            let rot = secs * 0.24;
            let blade_len = m * 0.145;
            let mut bp = PathBuilder::stroke(px(2.2));
            let mut grid = PathBuilder::stroke(px(1.0));
            for b in 0..4u32 {
                let a = rot + b as f32 * PI * 0.5;
                let (ca, sa) = (a.cos(), a.sin());
                let (pa, pb_n) = (-sa, ca);
                let tip = point(hub.x + px(ca * blade_len), hub.y + px(sa * blade_len));
                bp.move_to(hub);
                bp.line_to(tip);
                // Kisi-kisi bilah (garis tepi samping + 6 anak tangga kisi)
                let lat_w = blade_len * 0.17;
                let s0 = point(hub.x + px(ca * blade_len * 0.22 + pa * lat_w), hub.y + px(sa * blade_len * 0.22 + pb_n * lat_w));
                let s1 = point(hub.x + px(ca * blade_len + pa * lat_w), hub.y + px(sa * blade_len + pb_n * lat_w));
                grid.move_to(s0);
                grid.line_to(s1);
                for g in 1..=6u32 {
                    let t = 0.22 + (g as f32 / 6.0) * 0.78;
                    let a_pt = point(hub.x + px(ca * blade_len * t), hub.y + px(sa * blade_len * t));
                    let b_pt = point(a_pt.x + px(pa * lat_w), a_pt.y + px(pb_n * lat_w));
                    grid.move_to(a_pt);
                    grid.line_to(b_pt);
                }
            }
            if let Ok(path) = bp.build() {
                w.paint_path(path, wood_c);
            }
            if let Ok(path) = grid.build() {
                w.paint_path(path, Hsla { a: 0.56 * k, ..trim_w });
            }
            dot(w, hub, 4.0, wood_c);

            // Deretan bunga tulip warna-warni di tepi kanal kiri & kanan
            let tulip_cols = [
                hsla(0.99, 0.85, 0.56, 0.76 * k),
                hsla(0.13, 0.92, 0.58, 0.76 * k),
                hsla(0.82, 0.78, 0.60, 0.74 * k),
                hsla(0.06, 0.90, 0.58, 0.76 * k),
            ];
            let stem_c = hsla(0.35, 0.58, if dark { 0.38 } else { 0.40 }, 0.66 * k);
            let mut stems = PathBuilder::stroke(px(1.5));
            for i in 0..16u32 {
                let tx = if i < 8 { 0.015 + i as f32 * 0.025 } else { 0.795 + (i - 8) as f32 * 0.025 };
                let sway = 0.003 * (secs * 1.3 + i as f32).sin();
                stems.move_to(c.p(tx, 0.865));
                stems.line_to(c.p(tx + sway, 0.832));
                let tc = tulip_cols[i as usize % tulip_cols.len()];
                ellipse(w, c.p(tx + sway, 0.826), 3.6, 5.0, tc);
            }
            if let Ok(path) = stems.build() {
                w.paint_path(path, stem_c);
            }

            // Dinding dermaga batu kanal (0.855..0.872) menutup celah di bawah rumah & kincir
            let quay_c = hsla(0.06, 0.24, if dark { 0.24 } else { 0.42 }, if dark { 0.76 } else { 0.52 });
            for (qx, qw) in [(0.0f32, 0.22f32), (0.78, 0.22)] {
                w.paint_quad(fill(Bounds::new(c.p(qx, 0.855), size(px(bw * qw), px(bh * 0.020))), quay_c));
                w.paint_quad(fill(Bounds::new(c.p(qx, 0.854), size(px(bw * qw), px(2.0))), Hsla { l: (quay_c.l + 0.14).min(0.85), ..quay_c }));
            }
            // Bawah: Kanal tenang + perahu kanal melintas mulus + pantulan warna rumah & kincir
            let canal = hsla(0.56, 0.42, if dark { 0.16 } else { 0.46 }, if dark { 0.36 } else { 0.19 });
            c.wave(w, 0.865, 0.005, 9.0, 0.42, 0.8, canal);
            let cbx = c.wrap_x(0.48, 0.011, 0.09);
            poly(w, &[c.p(cbx, 0.892), c.p(cbx + 0.058, 0.892), c.p(cbx + 0.050, 0.905), c.p(cbx + 0.006, 0.905)], wood_c);
            w.paint_quad(fill(Bounds::new(c.p(cbx + 0.010, 0.882), size(px(bw * 0.036), px(bh * 0.010))), win_am).corner_radii(px(2.0)));
            c.water_shimmer(w, 0.08, 0.885, 0.985, 0.085, 9, hsla(0.08, 0.78, 0.64, 0.46 * k), 191);
            c.water_shimmer(w, mx, 0.885, 0.985, 0.065, 8, hsla(0.11, 0.68, 0.74, 0.42 * k), 192);
        }

        Scene::SydneyHarbor => {
            // Langit malam/senja pelabuhan Sydney + bintang kaya
            c.sky(w, hsla(0.64, 0.56, if dark { 0.16 } else { 0.52 }, if dark { 0.25 } else { 0.17 }), 0.70);
            c.stars_rich(w, 62, 0.50, 0.50, 200);

            // 1 letupan kembang api halus periodik di atas pelabuhan (kanan atas)
            let cyc = 8.0f32;
            let ph = (secs % cyc) / cyc;
            if ph < 0.42 {
                let s = ph / 0.42;
                let seed = (secs / cyc) as u32;
                let fade = (1.0 - s).powf(1.2) * (s * 5.0).min(1.0);
                let fw_c = hsla(0.11 + (seed % 3) as f32 * 0.22, 0.92, 0.68, 0.85);
                c.firework_burst(w, 0.84, 0.22, m * (0.02 + s * 0.075), s, fade, fw_c, seed + 201);
            }

            // Kiri: Sydney Harbour Bridge megah (2 pilon batu + lengkungan baja ganda + kisi X + dek)
            let steel = hsla(0.60, 0.22, if dark { 0.30 } else { 0.38 }, if dark { 0.68 } else { 0.44 });
            let pylon = hsla(0.10, 0.16, if dark { 0.34 } else { 0.48 }, if dark { 0.70 } else { 0.46 });
            // 2 pilon batu granit kembar
            for px_f in [0.048f32, 0.262] {
                w.paint_quad(fill(Bounds::new(c.p(px_f - 0.015, 0.58), size(px(bw * 0.030), px(bh * 0.29))), pylon).corner_radii(px(1.5)));
                w.paint_quad(fill(Bounds::new(c.p(px_f - 0.018, 0.575), size(px(bw * 0.036), px(bh * 0.014))), pylon));
            }
            // Dek jembatan + lampu lalu lintas halus
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.785), size(px(bw * 0.31), px(bh * 0.014))), steel));
            // Lengkungan baja ganda + kisi & kabel vertikal dalam 1 stroke
            let mut br = PathBuilder::stroke(px(1.6));
            let steps = 16u32;
            for s in 0..steps {
                let t0 = s as f32 / steps as f32;
                let t1 = (s + 1) as f32 / steps as f32;
                let x0 = 0.048 + t0 * 0.214;
                let x1 = 0.048 + t1 * 0.214;
                let top0 = 0.785 - 0.205 * (t0 * PI).sin();
                let top1 = 0.785 - 0.205 * (t1 * PI).sin();
                let bot0 = 0.785 - 0.155 * (t0 * PI).sin();
                let bot1 = 0.785 - 0.155 * (t1 * PI).sin();
                br.move_to(c.p(x0, top0));
                br.line_to(c.p(x1, top1));
                br.move_to(c.p(x0, bot0));
                br.line_to(c.p(x1, bot1));
                br.move_to(c.p(x0, top0));
                br.line_to(c.p(x1, bot1));
                if s % 2 == 0 {
                    br.move_to(c.p(x0, bot0));
                    br.line_to(c.p(x0, 0.785));
                }
            }
            if let Ok(path) = br.build() {
                w.paint_path(path, steel);
            }

            // Kanan: Sydney Opera House (podium + 6 cangkang layar melengkung berlapis + kaca berpijar hangat)
            let shell_hi = hsla(0.11, 0.18, if dark { 0.88 } else { 0.94 }, if dark { 0.72 } else { 0.56 });
            let shell_lo = hsla(0.58, 0.20, if dark { 0.56 } else { 0.72 }, if dark { 0.62 } else { 0.42 });
            let glass_warm = hsla(0.11, 0.90, 0.68, 0.66 * k);
            // Podium batu pelabuhan
            w.paint_quad(fill(Bounds::new(c.p(0.735, 0.838), size(px(bw * 0.265), px(bh * 0.032))), pylon));
            // 6 cangkang layar melengkung (belakang -> depan)
            let shells = [
                (0.770f32, 0.838f32, 0.056f32, 0.095f32, 1.0f32),
                (0.806, 0.838, 0.068, 0.145, 1.0),
                (0.842, 0.838, 0.058, 0.115, 1.0),
                (0.886, 0.838, 0.064, 0.132, -1.0),
                (0.922, 0.838, 0.054, 0.105, -1.0),
                (0.954, 0.838, 0.044, 0.072, -1.0),
            ];
            let mut ribs = PathBuilder::stroke(px(1.0));
            for (sx, sy, sw, sh, dir) in shells {
                let peak = c.p(sx + dir * sw * 0.42, sy - sh);
                poly(
                    w,
                    &[
                        c.p(sx - dir * sw * 0.45, sy),
                        c.p(sx - dir * sw * 0.15, sy - sh * 0.62),
                        peak,
                        c.p(sx + dir * sw * 0.52, sy - sh * 0.36),
                        c.p(sx + dir * sw * 0.48, sy),
                    ],
                    vgrad(shell_hi, shell_lo),
                );
                // Kaca lengkung berpijar hangat di rongga bawah cangkang
                poly(
                    w,
                    &[c.p(sx - dir * sw * 0.20, sy), c.p(sx + dir * sw * 0.14, sy - sh * 0.34), c.p(sx + dir * sw * 0.30, sy)],
                    vgrad(glass_warm, Hsla { a: glass_warm.a * 0.35, ..glass_warm }),
                );
                ribs.move_to(c.p(sx, sy));
                ribs.line_to(peak);
            }
            if let Ok(path) = ribs.build() {
                w.paint_path(path, Hsla { a: 0.42 * k, ..shell_lo });
            }

            // Air pelabuhan + 2 perahu layar melintas mulus keluar-masuk layar + shimmer
            let harbor = hsla(0.61, 0.52, if dark { 0.15 } else { 0.42 }, if dark { 0.40 } else { 0.20 });
            c.wave(w, 0.865, 0.006, 8.0, 0.55, 0.3, harbor);
            let sb1_x = c.wrap_x(0.18, 0.009, 0.08);
            c.sailboat(w, sb1_x, 0.905, (m * 0.020).clamp(9., 16.), 1.0, shell_lo, shell_hi, 0.4);
            let sb2_x = c.wrap_x(0.76, -0.007, 0.08);
            c.sailboat(w, sb2_x, 0.892, (m * 0.016).clamp(7., 13.), -1.0, shell_lo, shell_hi, 2.1);
            c.water_shimmer(w, 0.86, 0.880, 0.985, 0.095, 10, Hsla { a: 0.56 * k, ..glass_warm }, 204);
            c.water_shimmer(w, 0.15, 0.885, 0.985, 0.075, 8, hsla(0.56, 0.70, 0.72, 0.42 * k), 205);
        }

        Scene::RioChrist => {
            // Langit senja tropis hangat Brasil (ungu -> jingga-koral) + matahari terbenam + awan hangat
            c.sky(w, hsla(0.04, 0.74, if dark { 0.24 } else { 0.68 }, if dark { 0.25 } else { 0.18 }), 0.72);
            c.glow_ellipse(w, c.p(0.22, 0.32), bw * 0.32, bh * 0.24, hsla(0.08, 0.92, 0.62, if dark { 0.20 } else { 0.14 }));
            c.sun_orb(w, 0.20, 0.24, m * 0.048, hsla(0.09, 0.94, 0.68, 0.54 * k));
            let cld = hsla(0.06, 0.68, if dark { 0.66 } else { 0.90 }, if dark { 0.22 } else { 0.24 });
            c.cloud_drift(w, 0.42, 0.15, 0.004, bw * 0.09, bh * 0.032, cld);
            c.cloud_drift(w, 0.74, 0.18, 0.0032, bw * 0.082, bh * 0.028, cld);

            // Kiri atas: Gunung Corcovado terjal berdataran puncak lebar di bawah pedestal Christ (0.081..0.109)
            let mtn_c = hsla(0.38, 0.32, if dark { 0.18 } else { 0.34 }, if dark { 0.66 } else { 0.38 });
            poly(
                w,
                &[c.p(0.0, 0.90), c.p(0.0, 0.42), c.p(0.070, 0.376), c.p(0.120, 0.378), c.p(0.155, 0.415), c.p(0.225, 0.74), c.p(0.26, 0.90)],
                vgrad(mtn_c, Hsla { a: mtn_c.a * 0.65, ..mtn_c }),
            );
            let cx = 0.095f32;
            let statue_c = hsla(0.10, 0.26, if dark { 0.78 } else { 0.40 }, if dark { 0.80 } else { 0.58 });
            let rim = hsla(0.11, 0.95, 0.76, 0.55 * k);
            // Pedestal + tubuh patung + tangan terbentang + kepala
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.014, 0.345), size(px(bw * 0.028), px(bh * 0.036))), statue_c));
            poly(w, &[c.p(cx - 0.011, 0.346), c.p(cx - 0.008, 0.258), c.p(cx + 0.008, 0.258), c.p(cx + 0.011, 0.346)], statue_c);
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.052, 0.264), size(px(bw * 0.104), px(bh * 0.014))), statue_c).corner_radii(px(2.0)));
            dot(w, c.p(cx, 0.246), m * 0.011, statue_c);
            c.glow(w, c.p(cx + 0.012, 0.268), 24.0, Hsla { a: 0.26 * k, ..rim });

            // Kanan: Bukit Sugarloaf & Morro da Urca melengkung mulus + kabel & kereta gantung bergerak pelan
            let sugar = hsla(0.75, 0.24, if dark { 0.22 } else { 0.40 }, if dark { 0.64 } else { 0.38 });
            // Morro da Urca (bukit kiri lebih rendah) & Sugarloaf (kubah granit tinggi di kanan)
            ellipse(w, c.p(0.795, 0.88), bw * 0.068, bh * 0.22, vgrad(sugar, clear(sugar)));
            ellipse(w, c.p(0.935, 0.86), bw * 0.088, bh * 0.42, vgrad(sugar, Hsla { a: sugar.a * 0.35, ..sugar }));
            let mut cable = PathBuilder::stroke(px(1.2));
            let c_start = c.p(0.798, 0.668);
            let c_end = c.p(0.922, 0.468);
            let c_ctrl = c.p(0.862, 0.610);
            cable.move_to(c_start);
            cable.curve_to(c_end, c_ctrl);
            if let Ok(path) = cable.build() {
                w.paint_path(path, hsla(0.10, 0.32, if dark { 0.72 } else { 0.34 }, 0.56 * k));
            }
            // Kereta gantung mungil bergerak bolak-balik perlahan di sepanjang kurva kabel
            let t = (secs * 0.12).sin() * 0.42 + 0.5;
            let omt = 1.0 - t;
            let car_x = omt * omt * f32::from(c_start.x) + 2.0 * omt * t * f32::from(c_ctrl.x) + t * t * f32::from(c_end.x);
            let car_y = omt * omt * f32::from(c_start.y) + 2.0 * omt * t * f32::from(c_ctrl.y) + t * t * f32::from(c_end.y);
            w.paint_quad(
                fill(Bounds::new(point(px(car_x - 5.0), px(car_y + 2.0)), size(px(10.0), px(7.0))), hsla(0.11, 0.90, 0.70, 0.80 * k))
                    .corner_radii(px(2.0)),
            );

            // Ombak Teluk Copacabana berkilau + pohon palem sudut bawah + 3 burung terbang
            let bay = hsla(0.56, 0.56, if dark { 0.18 } else { 0.46 }, if dark { 0.42 } else { 0.21 });
            c.wave(w, 0.875, 0.008, 8.0, 0.65, 0.4, bay);
            c.water_shimmer(w, 0.20, 0.89, 0.985, 0.09, 9, hsla(0.10, 0.92, 0.70, 0.52 * k), 211);
            let trunk = hsla(0.07, 0.36, if dark { 0.26 } else { 0.34 }, 0.62 * k);
            let frond = hsla(0.35, 0.48, if dark { 0.26 } else { 0.34 }, 0.58 * k);
            c.palm(w, 0.032, 0.042, 0.28, trunk, frond);
            c.palm(w, 0.968, -0.038, 0.24, trunk, frond);
            let bird_c = hsla(0.05, 0.30, if dark { 0.82 } else { 0.30 }, 0.52 * k);
            for i in 0..3u32 {
                let bx = (0.28 + i as f32 * 0.048 + secs * 0.014) % 1.08 - 0.04;
                let by = 0.16 + i as f32 * 0.020 + 0.008 * (secs * 1.8 + i as f32).sin();
                c.bird(w, bx, by, 5.8 - i as f32 * 0.7, 0.35 + 0.28 * (secs * 4.4 + i as f32).sin(), bird_c);
            }
        }

        Scene::BaliUlunDanu => {
            // Langit fajar pegunungan Bedugul tenang + kabut pagi lembut
            c.sky(w, hsla(0.76, 0.40, if dark { 0.22 } else { 0.68 }, if dark { 0.24 } else { 0.17 }), 0.68);
            c.glow_ellipse(w, c.p(0.84, 0.56), bw * 0.30, bh * 0.22, hsla(0.07, 0.82, 0.68, if dark { 0.18 } else { 0.14 }));
            let bcld = hsla(0.08, 0.32, if dark { 0.72 } else { 0.96 }, 0.18 * k);
            c.cloud_drift(w, 0.22, 0.14, 0.0036, bw * 0.10, bh * 0.026, bcld);
            c.cloud_drift(w, 0.68, 0.19, 0.0028, bw * 0.085, bh * 0.022, Hsla { a: bcld.a * 0.8, ..bcld });
            c.birds_flock(w, 4, 0.22, 0.014, 1.0, 5.0, hsla(0.75, 0.24, if dark { 0.82 } else { 0.32 }, 0.44 * k), 222);
            // Pegunungan hijau gelap di kejauhan (rendah di tengah)
            let mt_far = hsla(0.46, 0.30, if dark { 0.18 } else { 0.42 }, if dark { 0.34 } else { 0.18 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.68), (0.10, 0.56), (0.22, 0.69), (0.34, 0.80), (0.66, 0.81), (0.78, 0.66), (0.90, 0.54), (1.0, 0.66)],
                mt_far,
                clear(mt_far),
            );
            c.mist_band(w, 0.72, 0.009, 0.058, 0.16, hsla(0.08, 0.25, 0.94, 0.14 * k), 0.7);

            // Tepi kanan: Pura Ulun Danu Beratan ikonik (meru 11 tingkat + meru 3 tingkat + candi bentar)
            let ijuk = hsla(0.64, 0.16, if dark { 0.14 } else { 0.24 }, if dark { 0.82 } else { 0.58 });
            let batu = hsla(0.08, 0.26, if dark { 0.34 } else { 0.46 }, if dark { 0.72 } else { 0.48 });
            // Pulau dasar batu berpagar
            poly(w, &[c.p(0.765, 0.858), c.p(0.790, 0.825), c.p(0.975, 0.825), c.p(0.995, 0.858)], batu);
            // Meru utama bertingkat 11 ijuk hitam saling bertumpuk rapat + puncak murda emas menapak langsung
            let mx = 0.885f32;
            w.paint_quad(fill(Bounds::new(c.p(mx - 0.026, 0.745), size(px(bw * 0.052), px(bh * 0.082))), batu));
            for tier in 0..11u32 {
                let tf = tier as f32;
                let fy = 0.745 - tf * 0.030;
                let wf = 0.108 * (1.0 - tf * 0.068);
                let hf = 0.028 * (1.0 - tf * 0.022);
                c.pagoda_roof(w, mx, fy, wf, hf, ijuk);
            }
            // Puncak murda emas tepat di atas puncak tingkat ke-11 (y=0.423)
            poly(w, &[c.p(mx - 0.005, 0.425), c.p(mx, 0.388), c.p(mx + 0.005, 0.425)], hsla(0.12, 0.82, 0.68, 0.78 * k));
            // Meru pendamping bertingkat 3 di samping kiri (cx = 0.806)
            w.paint_quad(fill(Bounds::new(c.p(0.792, 0.778), size(px(bw * 0.028), px(bh * 0.048))), batu));
            for tier in 0..3u32 {
                let tf = tier as f32;
                c.pagoda_roof(w, 0.806, 0.778 - tf * 0.032, 0.062 - tf * 0.012, 0.024, ijuk);
            }
            // Gapura candi bentar kecil di kanan
            for dx in [-0.014f32, 0.014] {
                poly(w, &[c.p(0.955 + dx - 0.007, 0.825), c.p(0.955 + dx, 0.742), c.p(0.955 + dx + 0.007, 0.825)], batu);
            }

            // Danau Beratan tenang memantulkan siluet pura + perahu jukung bercadik di kiri bawah + teratai
            let lake = hsla(0.56, 0.40, if dark { 0.16 } else { 0.48 }, if dark { 0.38 } else { 0.19 });
            c.wave(w, 0.855, 0.003, 6.0, 0.32, 0.2, lake);
            // Perahu jukung jauh meluncur pelan melintasi danau
            let djx = c.wrap_x(0.45, 0.006, 0.08);
            let djy = 0.858 + 0.002 * (secs * 1.1).sin();
            poly(w, &[c.p(djx - 0.024, djy), c.p(djx + 0.024, djy), c.p(djx + 0.016, djy + 0.008), c.p(djx - 0.016, djy + 0.008)], hsla(0.06, 0.42, if dark { 0.38 } else { 0.38 }, 0.56 * k));
            poly(w, &[c.p(djx - 0.003, djy), c.p(djx + 0.005, djy - 0.032), c.p(djx + 0.016, djy - 0.003)], hsla(0.11, 0.30, 0.92, 0.48 * k));
            // Pantulan siluet meru terbalik sangat lembut di air
            poly(w, &[c.p(mx - 0.042, 0.862), c.p(mx + 0.042, 0.862), c.p(mx, 0.985)], vgrad(Hsla { a: 0.22 * k, ..ijuk }, clear(ijuk)));
            c.water_shimmer(w, mx, 0.868, 0.985, 0.070, 9, hsla(0.09, 0.82, 0.74, 0.44 * k), 221);

            // Perahu jukung Bali bercadik di kiri bawah
            let bob = 0.004 * (secs * 1.0).sin();
            let jx = 0.115f32;
            let jy = 0.892 + bob;
            poly(w, &[c.p(jx - 0.056, jy - 0.006), c.p(jx + 0.052, jy - 0.004), c.p(jx + 0.036, jy + 0.014), c.p(jx - 0.040, jy + 0.014)], hsla(0.06, 0.48, if dark { 0.44 } else { 0.42 }, 0.72 * k));
            poly(w, &[c.p(jx - 0.008, jy - 0.006), c.p(jx + 0.012, jy - 0.072), c.p(jx + 0.034, jy - 0.012)], hsla(0.11, 0.32, 0.92, 0.56 * k));
            let mut outrig = PathBuilder::stroke(px(1.3));
            outrig.move_to(c.p(jx - 0.025, jy + 0.004));
            outrig.line_to(c.p(jx - 0.064, jy + 0.018));
            outrig.line_to(c.p(jx + 0.058, jy + 0.018));
            if let Ok(path) = outrig.build() {
                w.paint_path(path, batu);
            }
            // 5 bunga teratai mekar mengapung di tepi kiri & kanan
            let pad_c = hsla(0.36, 0.48, if dark { 0.32 } else { 0.38 }, 0.58 * k);
            let lotus_c = hsla(0.93, 0.78, if dark { 0.70 } else { 0.66 }, 0.74 * k);
            for (lx, ly) in [(0.032f32, 0.942f32), (0.078, 0.960), (0.185, 0.948), (0.782, 0.946), (0.955, 0.956)] {
                ellipse(w, c.p(lx, ly), 9.0, 3.8, pad_c);
                rot_ellipse(w, c.p(lx - 0.003, ly - 0.006), 4.2, 2.2, -0.45, lotus_c);
                rot_ellipse(w, c.p(lx + 0.003, ly - 0.006), 4.2, 2.2, 0.45, lotus_c);
                dot(w, c.p(lx, ly - 0.007), 2.0, hsla(0.13, 0.90, 0.74, 0.80 * k));
            }
        }

        Scene::RajaAmpat => {
            // Langit tropis biru cerah Papua + awan putih + matahari hangat
            c.sky(w, hsla(0.55, 0.76, if dark { 0.26 } else { 0.66 }, if dark { 0.24 } else { 0.18 }), 0.64);
            c.sun_orb(w, 0.14, 0.14, m * 0.044, hsla(0.12, 0.94, 0.74, 0.54 * k));
            let cld = hsla(0.54, 0.14, 0.97, if dark { 0.24 } else { 0.28 });
            c.cloud_drift(w, 0.34, 0.13, 0.0042, bw * 0.088, bh * 0.030, cld);
            c.cloud_drift(w, 0.76, 0.16, 0.0034, bw * 0.095, bh * 0.034, cld);

            // Laguna biru-toska jernih bergradasi 3 lapis (belakang -> depan)
            let lag_far = hsla(0.54, 0.72, if dark { 0.28 } else { 0.52 }, if dark { 0.36 } else { 0.19 });
            let lag_mid = hsla(0.49, 0.76, if dark { 0.32 } else { 0.50 }, if dark { 0.40 } else { 0.20 });
            let lag_near = hsla(0.52, 0.74, if dark { 0.22 } else { 0.44 }, if dark { 0.44 } else { 0.22 });
            c.wave(w, 0.72, 0.004, 6.0, 0.35, 0.0, lag_far);
            c.wave(w, 0.81, 0.005, 8.0, 0.48, 1.3, lag_mid);
            c.wave(w, 0.90, 0.006, 10.0, 0.62, 2.6, lag_near);

            // 5 pulau karst hijau berbentuk jamur/kubah ikonik Wayag/Piaynemo di tepi kiri & kanan
            let karst_rock = hsla(0.10, 0.18, if dark { 0.34 } else { 0.52 }, if dark { 0.68 } else { 0.44 });
            let foliage_dk = hsla(0.37, 0.56, if dark { 0.26 } else { 0.34 }, if dark { 0.74 } else { 0.50 });
            let foliage_hi = hsla(0.34, 0.62, if dark { 0.36 } else { 0.42 }, if dark { 0.66 } else { 0.44 });
            let islands = [
                (0.055f32, 0.83f32, 0.052f32, 0.135f32),
                (0.155, 0.79, 0.044, 0.105),
                (0.215, 0.86, 0.030, 0.068),
                (0.835, 0.80, 0.048, 0.118),
                (0.935, 0.85, 0.062, 0.155),
            ];
            for (ix, iy, irx, iry) in islands {
                // Refleksi gelap lembut di air bawah pulau
                ellipse(w, c.p(ix, iy + 0.022), bw * irx * 0.95, bh * 0.026, Hsla { a: 0.24 * k, ..foliage_dk });
                // Dasar batu karst yang tergerus ombak (leher jamur)
                poly(
                    w,
                    &[c.p(ix - irx * 0.62, iy), c.p(ix - irx * 0.42, iy - iry * 0.26), c.p(ix + irx * 0.42, iy - iry * 0.26), c.p(ix + irx * 0.62, iy)],
                    karst_rock,
                );
                // Tajuk rimbun hijau kubah 2 nada
                ellipse(w, c.p(ix, iy - iry * 0.52), bw * irx, bh * iry * 0.58, vgrad(foliage_hi, foliage_dk));
                ellipse(w, c.p(ix - irx * 0.32, iy - iry * 0.44), bw * irx * 0.55, bh * iry * 0.38, foliage_dk);
                ellipse(w, c.p(ix + irx * 0.28, iy - iry * 0.62), bw * irx * 0.46, bh * iry * 0.34, foliage_hi);
            }

            // Perahu layar pinisi melintas satu arah mulus di horizon laguna
            let px_ship = c.wrap_x(0.74, -0.0075, 0.08);
            let hull_c = hsla(0.07, 0.36, if dark { 0.26 } else { 0.32 }, 0.68 * k);
            let sail_c = hsla(0.11, 0.24, 0.94, 0.66 * k);
            c.sailboat(w, px_ship, 0.735, (m * 0.018).clamp(8., 14.), -1.0, hull_c, sail_c, 0.6);

            c.water_shimmer(w, 0.14, 0.78, 0.96, 0.065, 9, hsla(0.49, 0.82, 0.84, 0.48 * k), 231);
            c.water_shimmer(w, 0.84, 0.86, 0.98, 0.075, 8, hsla(0.50, 0.85, 0.86, 0.46 * k), 232);
            let bird_c = hsla(0.58, 0.22, if dark { 0.86 } else { 0.32 }, 0.50 * k);
            for i in 0..3u32 {
                let bx = (0.64 + i as f32 * 0.042 + secs * 0.013) % 1.08 - 0.04;
                let by = 0.15 + i as f32 * 0.022 + 0.007 * (secs * 1.9 + i as f32).sin();
                c.bird(w, bx, by, 5.4 - i as f32 * 0.6, 0.36 + 0.26 * (secs * 4.5 + i as f32).sin(), bird_c);
            }
        }

        Scene::BromoSunrise => {
            // Langit fajar spektakuler Jawa Timur: nila -> merah-jingga -> emas membara + bintang fajar samar
            c.sky(w, hsla(0.67, 0.56, if dark { 0.16 } else { 0.50 }, if dark { 0.26 } else { 0.18 }), 0.56);
            c.stars(w, 34, 0.32, 0.38, 240);
            c.glow_ellipse(w, c.p(0.50, 0.68), bw * 0.62, bh * 0.28, hsla(0.04, 0.90, 0.56, if dark { 0.22 } else { 0.15 }));
            c.glow_ellipse(w, c.p(0.76, 0.62), bw * 0.30, bh * 0.20, hsla(0.11, 0.96, 0.66, if dark { 0.24 } else { 0.16 }));
            c.sun_orb(w, 0.79, 0.54, m * 0.036, hsla(0.11, 0.96, 0.72, 0.58 * k));
            let br_cld = hsla(0.08, 0.65, if dark { 0.68 } else { 0.88 }, 0.20 * k);
            c.cloud_drift(w, 0.26, 0.16, 0.004, bw * 0.10, bh * 0.026, br_cld);
            c.cloud_drift(w, 0.68, 0.22, 0.0032, bw * 0.09, bh * 0.024, Hsla { a: br_cld.a * 0.82, ..br_cld });
            c.birds_flock(w, 4, 0.24, 0.015, 1.0, 5.4, hsla(0.06, 0.32, if dark { 0.84 } else { 0.32 }, 0.46 * k), 243);

            // Kejauhan kiri: Gunung Semeru tinggi gagah berasap tipis di puncak
            let semeru_c = hsla(0.76, 0.30, if dark { 0.18 } else { 0.38 }, if dark { 0.58 } else { 0.32 });
            c.peak(w, 0.095, 0.145, 0.36, semeru_c, None);
            c.smoke_plume(w, 0.095, 0.355, 0.038, 0.14, 6, hsla(0.08, 0.42, 0.86, 0.26 * k), 0.10, 241);

            // Kiri-tengah tepi: Kerucut bergalur Gunung Batok khas dengan garis rusuk lereng
            let batok_c = hsla(0.05, 0.34, if dark { 0.22 } else { 0.36 }, if dark { 0.74 } else { 0.46 });
            let rim_gold = hsla(0.10, 0.92, 0.66, 0.50 * k);
            poly(w, &[c.p(0.08, 0.86), c.p(0.165, 0.58), c.p(0.195, 0.575), c.p(0.285, 0.86)], vgrad(batok_c, Hsla { a: batok_c.a * 0.55, ..batok_c }));
            let mut ridges = PathBuilder::stroke(px(1.2));
            for r in -3..=3 {
                let rf = r as f32;
                ridges.move_to(c.p(0.18 + rf * 0.004, 0.585));
                ridges.line_to(c.p(0.18 + rf * 0.028, 0.84));
            }
            if let Ok(path) = ridges.build() {
                w.paint_path(path, rim_gold);
            }

            // Kanan: Kawah lebar Gunung Bromo bergerigi mengepulkan asap putih-emas megah
            let bromo_c = hsla(0.04, 0.30, if dark { 0.19 } else { 0.34 }, if dark { 0.76 } else { 0.48 });
            poly(
                w,
                &[
                    c.p(0.71, 0.88),
                    c.p(0.79, 0.625),
                    c.p(0.835, 0.642),
                    c.p(0.905, 0.635),
                    c.p(0.945, 0.605),
                    c.p(1.0, 0.76),
                    c.p(1.0, 0.88),
                ],
                vgrad(bromo_c, Hsla { a: bromo_c.a * 0.6, ..bromo_c }),
            );
            c.glow_ellipse(w, c.p(0.87, 0.635), bw * 0.055, bh * 0.028, hsla(0.08, 0.95, 0.64, 0.36 * k));
            c.smoke_plume(w, 0.865, 0.625, 0.065, 0.28, 10, hsla(0.10, 0.62, if dark { 0.86 } else { 0.92 }, 0.34 * k), 0.11, 242);

            // Bawah: Lautan kabut tebal keemasan 3 lapis memenuhi kaldera Tengger
            c.mist_band(w, 0.75, 0.012, 0.095, 0.16, hsla(0.09, 0.74, if dark { 0.68 } else { 0.82 }, 0.24 * k), 0.2);
            c.mist_band(w, 0.82, 0.010, 0.105, -0.13, hsla(0.06, 0.68, if dark { 0.62 } else { 0.78 }, 0.22 * k), 1.8);
            c.mist_band(w, 0.89, 0.008, 0.110, 0.11, hsla(0.11, 0.56, if dark { 0.74 } else { 0.88 }, 0.22 * k), 3.4);
        }

        Scene::Cappadocia => {
            // Langit fajar merah muda-emas Turki
            c.sky(w, hsla(0.96, 0.56, if dark { 0.24 } else { 0.72 }, if dark { 0.24 } else { 0.18 }), 0.70);
            c.glow_ellipse(w, c.p(0.50, 0.64), bw * 0.52, bh * 0.24, hsla(0.10, 0.86, 0.68, if dark { 0.16 } else { 0.12 }));
            c.birds_flock(w, 4, 0.28, 0.015, 1.0, 4.8, hsla(0.04, 0.32, if dark { 0.84 } else { 0.32 }, 0.44 * k), 246);

            // 14 balon udara warna-warni bermotif garis/belah ketupat di sepertiga atas & tepi kiri-kanan
            let pal = [
                hsla(0.01, 0.84, 0.56, 0.78 * k),
                hsla(0.11, 0.90, 0.58, 0.78 * k),
                hsla(0.55, 0.78, 0.54, 0.76 * k),
                hsla(0.84, 0.72, 0.58, 0.76 * k),
                hsla(0.47, 0.74, 0.48, 0.76 * k),
                hsla(0.06, 0.88, 0.58, 0.78 * k),
            ];
            let balloons = [
                (0.07f32, 0.24f32, 18.0f32, 0u32),
                (0.15, 0.14, 13.5, 1),
                (0.22, 0.21, 10.5, 2),
                (0.32, 0.11, 9.5, 3),
                (0.44, 0.09, 8.0, 4),
                (0.57, 0.12, 9.0, 5),
                (0.68, 0.10, 10.0, 0),
                (0.78, 0.18, 12.5, 2),
                (0.86, 0.12, 16.0, 1),
                (0.93, 0.25, 19.5, 5),
                (0.11, 0.42, 14.5, 4),
                (0.19, 0.50, 10.0, 3),
                (0.82, 0.40, 13.0, 0),
                (0.91, 0.48, 15.5, 2),
            ];
            let basket_c = hsla(0.08, 0.46, if dark { 0.34 } else { 0.38 }, 0.76 * k);
            let flame_c = hsla(0.11, 0.98, 0.74, 0.86 * k);
            for (idx, (bx, by, r, ci)) in balloons.into_iter().enumerate() {
                let idxf = idx as f32;
                let bob = 0.014 * (secs * (0.42 + (idx % 3) as f32 * 0.09) + idxf * 1.3).sin();
                let fx = if (3..=5).contains(&idx) {
                    c.wrap_x(bx, 0.004 + (idx - 3) as f32 * 0.001, 0.08)
                } else {
                    bx + 0.008 * (secs * 0.24 + idxf).cos()
                };
                let pt = c.p(fx, by + bob);
                let col = pal[ci as usize % pal.len()];
                let acc = hsla((col.h + 0.12) % 1.0, 0.88, 0.78, col.a * 0.85);
                // Badan balon (elips utama + mengerucut ke mulut bawah)
                ellipse(w, pt, r * 0.88, r, vgrad(Hsla { l: (col.l + 0.10).min(0.88), ..col }, col));
                poly(
                    w,
                    &[point(pt.x - px(r * 0.62), pt.y + px(r * 0.56)), point(pt.x + px(r * 0.62), pt.y + px(r * 0.56)), point(pt.x + px(r * 0.24), pt.y + px(r * 1.18)), point(pt.x - px(r * 0.24), pt.y + px(r * 1.18))],
                    col,
                );
                // Motif garis vertikal atau belah ketupat di tengah balon
                if idx % 2 == 0 {
                    ellipse(w, pt, r * 0.34, r * 0.96, acc);
                } else {
                    poly(
                        w,
                        &[point(pt.x, pt.y - px(r * 0.45)), point(pt.x + px(r * 0.55), pt.y), point(pt.x, pt.y + px(r * 0.45)), point(pt.x - px(r * 0.55), pt.y)],
                        acc,
                    );
                }
                // Kilau nyala pembakar gas berkedip lembut + keranjang rotan
                let burn = ((secs * 1.6 + idxf * 2.1).sin() * 0.5 + 0.5).powf(3.0);
                if burn > 0.35 {
                    c.glow(w, point(pt.x, pt.y + px(r * 1.16)), r * 0.85, Hsla { a: 0.45 * burn * k, ..flame_c });
                    dot(w, point(pt.x, pt.y + px(r * 1.18)), r * 0.16, Hsla { a: flame_c.a * burn, ..flame_c });
                }
                let bw_k = (r * 0.38).max(3.0);
                // 2 tali penggantung menghubungkan amplop balon ke keranjang rotan
                let mut rig = PathBuilder::stroke(px(0.9));
                rig.move_to(point(pt.x - px(r * 0.20), pt.y + px(r * 1.16)));
                rig.line_to(point(pt.x - px(bw_k * 0.42), pt.y + px(r * 1.33)));
                rig.move_to(point(pt.x + px(r * 0.20), pt.y + px(r * 1.16)));
                rig.line_to(point(pt.x + px(bw_k * 0.42), pt.y + px(r * 1.33)));
                if let Ok(path) = rig.build() {
                    w.paint_path(path, Hsla { a: basket_c.a * 0.85, ..basket_c });
                }
                w.paint_quad(fill(Bounds::new(point(pt.x - px(bw_k * 0.5), pt.y + px(r * 1.32)), size(px(bw_k), px(bw_k * 0.75))), basket_c).corner_radii(px(1.0)));
            }

            // Formasi batuan cerobong peri (fairy chimneys) bertopi batu & jendela gua hangat di kiri & kanan bawah
            let tuff = hsla(0.08, 0.38, if dark { 0.34 } else { 0.56 }, if dark { 0.72 } else { 0.46 });
            let cap_r = hsla(0.06, 0.30, if dark { 0.22 } else { 0.38 }, if dark { 0.78 } else { 0.52 });
            let cave_lit = hsla(0.11, 0.90, 0.70, 0.74 * k);
            c.hill(w, 0.10, 0.24, 0.16, tuff);
            c.hill(w, 0.90, 0.24, 0.17, tuff);
            for (fx, fh, fw) in [(0.045f32, 0.24f32, 0.036f32), (0.118, 0.29, 0.042), (0.190, 0.18, 0.030), (0.812, 0.20, 0.032), (0.885, 0.31, 0.044), (0.955, 0.24, 0.036)] {
                let ty = 0.94 - fh;
                poly(w, &[c.p(fx - fw, 0.95), c.p(fx - fw * 0.38, ty), c.p(fx + fw * 0.38, ty), c.p(fx + fw, 0.95)], vgrad(tuff, Hsla { a: tuff.a * 0.7, ..tuff }));
                // Topi batu basalt di puncak cerobong peri
                poly(w, &[c.p(fx - fw * 0.62, ty + 0.008), c.p(fx, ty - 0.032), c.p(fx + fw * 0.62, ty + 0.008)], cap_r);
                // Jendela gua hangat menyala di dinding batu
                w.paint_quad(fill(Bounds::new(c.p(fx - 0.005, ty + fh * 0.45), size(px(bw * 0.010), px(bh * 0.020))), cave_lit).corner_radii(px(2.0)));
            }
            c.mist_band(w, 0.87, 0.008, 0.065, 0.14, hsla(0.08, 0.45, 0.88, 0.16 * k), 1.1);
        }

        Scene::DubaiSkyline => {
            // Langit malam gurun elegan + bintang kaya + bulan sabit emas
            c.sky(w, hsla(0.64, 0.58, if dark { 0.13 } else { 0.46 }, if dark { 0.28 } else { 0.18 }), 0.72);
            c.stars_rich(w, 70, 0.54, 0.54, 250);
            c.shooting_star(w, 12.0, c.star_col, 257);
            c.crescent(w, 0.16, 0.14, m * 0.038, hsla(0.13, 0.72, 0.84, 0.76 * k));

            // Tepi kanan: Burj Khalifa bertingkat meruncing dengan kilau LED vertikal & puncak jarum
            let bx = 0.895f32;
            let glass = hsla(0.57, 0.34, if dark { 0.26 } else { 0.44 }, if dark { 0.78 } else { 0.50 });
            let led = hsla(0.52, 0.88, 0.76, 0.72 * k);
            let gold = hsla(0.12, 0.92, 0.72, 0.74 * k);
            let tiers = [
                (0.72f32, 0.068f32, 0.165f32),
                (0.58, 0.052, 0.145),
                (0.45, 0.038, 0.135),
                (0.34, 0.026, 0.115),
                (0.24, 0.016, 0.105),
                (0.16, 0.009, 0.085),
            ];
            for (ty, tw, th) in tiers {
                w.paint_quad(fill(Bounds::new(c.p(bx - tw * 0.5, ty), size(px(bw * tw), px(bh * th))), hgrad(glass, Hsla { l: glass.l * 1.4, ..glass })));
            }
            // Puncak jarum Burj Khalifa + kilau LED vertikal berjalan
            let mut sp = PathBuilder::stroke(px(1.6));
            sp.move_to(c.p(bx, 0.16));
            sp.line_to(c.p(bx, 0.065));
            if let Ok(path) = sp.build() {
                w.paint_path(path, led);
            }
            c.glow(w, c.p(bx, 0.065), 16.0, Hsla { a: 0.46 * k, ..led });
            star_poly(w, c.p(bx, 0.065), 5.0, 1.6, 4, secs * 0.4, hsla(0.54, 0.90, 0.92, 0.86 * k));
            for i in 0..16u32 {
                let py = 0.17 + i as f32 * 0.042;
                let pulse = ((secs * 2.4 - i as f32 * 0.55).sin() * 0.5 + 0.5).powf(2.0);
                dot(w, c.p(bx, py), 1.4 + pulse * 1.2, Hsla { a: 0.75 * pulse * k, ..led });
            }
            // Gedung futuristik rendah di samping kanan
            w.paint_quad(fill(Bounds::new(c.p(0.79, 0.68), size(px(bw * 0.042), px(bh * 0.205))), glass));
            w.paint_quad(fill(Bounds::new(c.p(0.945, 0.71), size(px(bw * 0.048), px(bh * 0.175))), glass));

            // Tepi kiri: Burj Al Arab (layar melengkung berpijar biru-emas + eksoskeleton + helipad)
            let ax = 0.105f32;
            let sail_top = hsla(0.54, 0.72, if dark { 0.58 } else { 0.56 }, if dark { 0.68 } else { 0.48 });
            let sail_bot = hsla(0.11, 0.82, if dark { 0.58 } else { 0.54 }, if dark { 0.62 } else { 0.44 });
            c.glow_ellipse(w, c.p(ax + 0.015, 0.68), bw * 0.085, bh * 0.14, Hsla { a: 0.24 * k, ..sail_top });
            // Bentuk layar dhow melengkung
            let mut sail_pts = vec![c.p(ax - 0.012, 0.88), c.p(ax - 0.012, 0.45)];
            for s in 0..=12u32 {
                let t = s as f32 / 12.0;
                let fy = 0.45 + t * 0.43;
                let bulge = (t * PI).sin() * 0.072;
                sail_pts.push(c.p(ax - 0.012 + bulge, fy));
            }
            poly(w, &sail_pts, vgrad(sail_top, sail_bot));
            // Eksoskeleton V-truss & tiang mast + helipad tersambung kantilever baja ke tepi layar
            let mut exo = PathBuilder::stroke(px(1.5));
            exo.move_to(c.p(ax - 0.012, 0.45));
            exo.line_to(c.p(ax - 0.012, 0.365));
            exo.move_to(c.p(ax + 0.021, 0.52));
            exo.line_to(c.p(ax + 0.056, 0.52)); // dek helipad menempel langsung pada lengkung layar
            exo.move_to(c.p(ax + 0.034, 0.555));
            exo.line_to(c.p(ax + 0.050, 0.52)); // penyangga kantilever diagonal
            exo.move_to(c.p(ax - 0.012, 0.48));
            exo.line_to(c.p(ax + 0.058, 0.66));
            exo.line_to(c.p(ax - 0.012, 0.84));
            if let Ok(path) = exo.build() {
                w.paint_path(path, hsla(0.12, 0.32, 0.90, 0.68 * k));
            }

            // Bawah: Teluk Persia + kapal pesiar meluncur mulus + pantulan gemerlap cahaya emas & cyan
            let gulf = hsla(0.61, 0.54, if dark { 0.13 } else { 0.42 }, if dark { 0.40 } else { 0.20 });
            c.wave(w, 0.882, 0.005, 8.0, 0.46, 0.6, gulf);
            let yx = c.wrap_x(0.42, 0.012, 0.09);
            let yacht_w = hsla(0.12, 0.18, 0.94, 0.68 * k);
            poly(w, &[c.p(yx, 0.908), c.p(yx + 0.062, 0.908), c.p(yx + 0.052, 0.920), c.p(yx + 0.006, 0.920)], yacht_w);
            poly(w, &[c.p(yx + 0.012, 0.908), c.p(yx + 0.022, 0.896), c.p(yx + 0.044, 0.896), c.p(yx + 0.050, 0.908)], Hsla { a: 0.52 * k, ..led });
            c.water_shimmer(w, bx, 0.892, 0.985, 0.075, 10, Hsla { a: 0.56 * k, ..led }, 255);
            c.water_shimmer(w, ax + 0.015, 0.892, 0.985, 0.068, 9, Hsla { a: 0.54 * k, ..gold }, 256);
        }

        Scene::SingaporeMarina => {
            // Langit malam modern biru-ungu + bintang kaya
            c.sky(w, hsla(0.69, 0.56, if dark { 0.15 } else { 0.50 }, if dark { 0.26 } else { 0.18 }), 0.72);
            c.stars_rich(w, 58, 0.48, 0.46, 260);
            c.shooting_star(w, 11.5, c.star_col, 264);

            // Kiri: Marina Bay Sands (3 menara melengkung + SkyPark kapal langit + sorotan laser tipis)
            let mbs_c = hsla(0.63, 0.26, if dark { 0.26 } else { 0.44 }, if dark { 0.76 } else { 0.48 });
            let win_s = hsla(0.12, 0.84, 0.76, 0.62 * k);
            let laser_c = hsla(0.51, 0.95, 0.66, 0.24 * k);
            // 2 sorotan laser tipis dari atap SkyPark menyapu pelan ke langit
            let sw = 0.06 * (secs * 0.38).sin();
            poly(w, &[c.p(0.145, 0.495), c.p(0.28 + sw, 0.02), c.p(0.305 + sw, 0.02)], agrad(65.0, laser_c, clear(laser_c)));
            poly(w, &[c.p(0.085, 0.500), c.p(0.18 - sw, 0.02), c.p(0.200 - sw, 0.02)], agrad(75.0, hsla(0.88, 0.92, 0.66, 0.20 * k), clear(laser_c)));
            // 3 menara melengkung menapak hingga y=0.885 di belakang garis air teluk
            for tx in [0.042f32, 0.106, 0.170] {
                poly(
                    w,
                    &[c.p(tx - 0.020, 0.885), c.p(tx - 0.011, 0.515), c.p(tx + 0.011, 0.515), c.p(tx + 0.020, 0.885)],
                    hgrad(mbs_c, Hsla { l: mbs_c.l * 1.28, ..mbs_c }),
                );
                for r in 0..9u32 {
                    let wy = 0.54 + r as f32 * 0.034;
                    w.paint_quad(fill(Bounds::new(c.p(tx - 0.008, wy), size(px(bw * 0.016), px(2.5))), win_s));
                }
            }
            // Dek kapal langit SkyPark melengkung panjang di puncak ke-3 menara
            poly(
                w,
                &[c.p(0.012, 0.502), c.p(0.228, 0.488), c.p(0.242, 0.502), c.p(0.212, 0.520), c.p(0.022, 0.520)],
                hsla(0.11, 0.22, if dark { 0.56 } else { 0.54 }, 0.78 * k),
            );
            // Lampu tepi SkyPark
            w.paint_quad(fill(Bounds::new(c.p(0.018, 0.514), size(px(bw * 0.202), px(2.2))), win_s));

            // Kanan: 3 pohon raksasa futuristik Supertree Grove bercahaya magenta-cyan + jembatan gantung
            let mag = hsla(0.89, 0.90, if dark { 0.60 } else { 0.54 }, 0.74 * k);
            let cya = hsla(0.52, 0.92, if dark { 0.62 } else { 0.52 }, 0.74 * k);
            let trees = [(0.805f32, 0.28f32, 0.056f32, cya), (0.888, 0.36, 0.072, mag), (0.958, 0.26, 0.052, cya)];
            // Jembatan gantung OCBC Skyway antara pohon 1 & 2
            let mut skyway = PathBuilder::stroke(px(2.0));
            skyway.move_to(c.p(0.805, 0.70));
            skyway.curve_to(c.p(0.888, 0.67), c.p(0.848, 0.715));
            if let Ok(path) = skyway.build() {
                w.paint_path(path, win_s);
            }
            for (sx, sh, cw, glow_c) in trees {
                let top_y = 0.875 - sh;
                c.glow_ellipse(w, c.p(sx, top_y + 0.02), bw * cw * 1.15, bh * 0.065, Hsla { a: 0.32 * k, ..glow_c });
                // Batang hiperboloid (melebar di bawah & atas, ramping di pinggang)
                poly(
                    w,
                    &[
                        c.p(sx - 0.016, 0.875),
                        c.p(sx - 0.008, top_y + sh * 0.45),
                        c.p(sx - cw * 0.68, top_y + 0.012),
                        c.p(sx + cw * 0.68, top_y + 0.012),
                        c.p(sx + 0.008, top_y + sh * 0.45),
                        c.p(sx + 0.016, 0.875),
                    ],
                    vgrad(Hsla { a: 0.62 * k, ..mbs_c }, Hsla { a: 0.72 * k, ..mbs_c }),
                );
                // Kanopi payung bercahaya neon + rusuk sulur
                ellipse(w, c.p(sx, top_y + 0.012), bw * cw * 0.78, bh * 0.026, glow_c);
                let mut ribs = PathBuilder::stroke(px(1.2));
                for r in -2..=2 {
                    ribs.move_to(c.p(sx, 0.87));
                    ribs.curve_to(c.p(sx + r as f32 * cw * 0.30, top_y + 0.012), c.p(sx + r as f32 * 0.005, top_y + sh * 0.45));
                }
                if let Ok(path) = ribs.build() {
                    w.paint_path(path, Hsla { a: 0.66 * k, ..glow_c });
                }
            }

            // Bawah: Teluk Marina tenang + perahu bumboat melintas + pantulan cahaya warna-warni
            let bay = hsla(0.65, 0.48, if dark { 0.13 } else { 0.42 }, if dark { 0.40 } else { 0.20 });
            c.wave(w, 0.875, 0.005, 8.0, 0.45, 0.5, bay);
            let bbx = c.wrap_x(0.55, -0.010, 0.08);
            let bum_c = hsla(0.08, 0.42, if dark { 0.30 } else { 0.36 }, 0.72 * k);
            poly(w, &[c.p(bbx, 0.904), c.p(bbx + 0.046, 0.904), c.p(bbx + 0.040, 0.916), c.p(bbx + 0.006, 0.916)], bum_c);
            w.paint_quad(fill(Bounds::new(c.p(bbx + 0.010, 0.894), size(px(bw * 0.026), px(bh * 0.010))), hsla(0.11, 0.86, 0.72, 0.64 * k)).corner_radii(px(2.0)));
            c.water_shimmer(w, 0.11, 0.888, 0.985, 0.090, 9, Hsla { a: 0.54 * k, ..win_s }, 261);
            c.water_shimmer(w, 0.885, 0.888, 0.985, 0.075, 9, Hsla { a: 0.54 * k, ..mag }, 262);
            c.water_shimmer(w, 0.805, 0.895, 0.980, 0.045, 7, Hsla { a: 0.50 * k, ..cya }, 263);
        }

        Scene::IstanbulBosphorus => {
            // Langit senja lembayung-jingga dramatis Turki + bulan sabit tipis
            c.sky(w, hsla(0.78, 0.48, if dark { 0.20 } else { 0.54 }, if dark { 0.25 } else { 0.17 }), 0.62);
            c.glow_ellipse(w, c.p(0.50, 0.68), bw * 0.58, bh * 0.26, hsla(0.05, 0.88, 0.56, if dark { 0.22 } else { 0.15 }));
            c.crescent(w, 0.82, 0.14, m * 0.036, hsla(0.12, 0.78, 0.86, 0.78 * k));
            c.stars(w, 26, 0.36, 0.38, 270);

            // Kanan: Siluet Masjid Agung (Blue Mosque/Hagia Sophia) berkubah bertingkat & 6 menara ramping runcing
            let mosq = hsla(0.74, 0.28, if dark { 0.16 } else { 0.32 }, if dark { 0.82 } else { 0.54 });
            let gold = hsla(0.12, 0.88, 0.72, 0.74 * k);
            // Kubah utama + 2 kubah pendamping bertingkat
            c.dome_sil(w, 0.875, 0.865, 0.135, 0.22, mosq);
            c.dome_sil(w, 0.798, 0.865, 0.078, 0.14, mosq);
            c.dome_sil(w, 0.952, 0.865, 0.078, 0.14, mosq);
            // 6 menara ramping runcing dengan balkon serefe
            for (mx, mh) in [(0.748f32, 0.34f32), (0.778, 0.39), (0.816, 0.36), (0.934, 0.36), (0.968, 0.40), (0.990, 0.33)] {
                let ty = 0.865 - mh;
                w.paint_quad(fill(Bounds::new(c.p(mx - 0.0045, ty + 0.045), size(px(bw * 0.009), px(bh * (mh - 0.045)))), mosq));
                poly(w, &[c.p(mx - 0.005, ty + 0.046), c.p(mx, ty), c.p(mx + 0.005, ty + 0.046)], mosq);
                // 2 balkon serefe
                for by_f in [0.10f32, 0.18] {
                    w.paint_quad(fill(Bounds::new(c.p(mx - 0.008, ty + by_f), size(px(bw * 0.016), px(2.5))), mosq));
                }
                dot(w, c.p(mx, ty - 0.004), 1.6, gold);
            }

            // Kiri: Menara Galata bertopi kerucut batu di atas bukit Karakoy
            c.hill(w, 0.09, 0.20, 0.14, mosq);
            let gx = 0.095f32;
            w.paint_quad(fill(Bounds::new(c.p(gx - 0.024, 0.56), size(px(bw * 0.048), px(bh * 0.30))), hgrad(mosq, Hsla { l: mosq.l * 1.25, ..mosq })));
            w.paint_quad(fill(Bounds::new(c.p(gx - 0.030, 0.556), size(px(bw * 0.060), px(bh * 0.014))), mosq));
            poly(w, &[c.p(gx - 0.026, 0.556), c.p(gx, 0.445), c.p(gx + 0.026, 0.556)], mosq);
            for wi in -1..=1 {
                w.paint_quad(fill(Bounds::new(c.p(gx + wi as f32 * 0.013 - 0.003, 0.576), size(px(bw * 0.006), px(bh * 0.020))), gold).corner_radii(px(2.0)));
            }

            // 5 burung camar melayang di langit senja
            let gull_c = hsla(0.08, 0.28, if dark { 0.84 } else { 0.28 }, 0.54 * k);
            for i in 0..5u32 {
                let bx = (0.14 + i as f32 * 0.14 + secs * 0.016) % 1.08 - 0.04;
                let by = 0.18 + (i % 3) as f32 * 0.032 + 0.009 * (secs * 1.7 + i as f32).sin();
                c.bird(w, bx, by, 5.8 - (i % 3) as f32 * 0.7, 0.35 + 0.28 * (secs * 4.2 + i as f32).sin(), gull_c);
            }

            // Bawah: Selat Bosphorus + kapal feri kecil berlampu melintas tenang + shimmer emas-jingga
            let strait = hsla(0.66, 0.42, if dark { 0.14 } else { 0.42 }, if dark { 0.40 } else { 0.20 });
            c.wave(w, 0.865, 0.006, 8.0, 0.52, 0.4, strait);
            let fx = (secs * 0.018 + 0.62) % 1.16 - 0.08;
            poly(w, &[c.p(fx, 0.896), c.p(fx + 0.062, 0.896), c.p(fx + 0.054, 0.914), c.p(fx + 0.008, 0.914)], hsla(0.10, 0.22, 0.86, 0.66 * k));
            w.paint_quad(fill(Bounds::new(c.p(fx + 0.014, 0.882), size(px(bw * 0.034), px(bh * 0.014))), hsla(0.09, 0.74, 0.58, 0.66 * k)));
            for wi in 0..4u32 {
                dot(w, c.p(fx + 0.018 + wi as f32 * 0.008, 0.889), 1.5, gold);
            }
            c.water_shimmer(w, 0.86, 0.880, 0.985, 0.090, 9, hsla(0.07, 0.90, 0.66, 0.54 * k), 275);
            c.water_shimmer(w, gx, 0.885, 0.985, 0.050, 7, hsla(0.09, 0.86, 0.68, 0.44 * k), 276);
        }

        Scene::ReykjavikIceland => {
            // Langit malam sub-arktik bertabur bintang kaya + 3 pita aurora hijau-ungu lembut menari
            c.sky(w, hsla(0.62, 0.58, if dark { 0.13 } else { 0.48 }, if dark { 0.28 } else { 0.18 }), 0.74);
            c.stars_rich(w, 78, 0.54, 0.56, 280);
            c.shooting_star(w, 12.0, hsla(0.46, 0.75, 0.90, 0.78 * k), 287);
            for (j, (hue, base)) in [(0.42f32, 0.04f32), (0.48, 0.10), (0.79, 0.07)].into_iter().enumerate() {
                let jf = j as f32;
                let mut pts = Vec::with_capacity(98);
                let steps = 48u32;
                for s in 0..=steps {
                    let fx = s as f32 / steps as f32;
                    let ty = base + 0.042 * (fx * 5.8 + secs * 0.34 + jf * 1.6).sin() + 0.020 * (fx * 12.0 - secs * 0.48 + jf).cos();
                    pts.push(c.p(fx, ty));
                }
                for s in (0..=steps).rev() {
                    let fx = s as f32 / steps as f32;
                    let ty = base + 0.042 * (fx * 5.8 + secs * 0.34 + jf * 1.6).sin() + 0.020 * (fx * 12.0 - secs * 0.48 + jf).cos();
                    let thick = 0.16 + 0.045 * (fx * 4.2 + secs * 0.28 + jf).sin();
                    pts.push(c.p(fx, ty + thick));
                }
                let acol = hsla(hue, 0.78, if dark { 0.54 } else { 0.58 }, if dark { 0.20 } else { 0.15 });
                poly(w, &pts, vgrad(acol, clear(acol)));
            }

            // Kiri: Siluet Hallgrimskirkja (kolom batu basal bertingkat simetris + menara lonceng)
            let hx = 0.115f32;
            let basalt = hsla(0.61, 0.18, if dark { 0.34 } else { 0.46 }, if dark { 0.76 } else { 0.50 });
            let basalt_hi = hsla(0.56, 0.26, if dark { 0.50 } else { 0.62 }, if dark { 0.62 } else { 0.44 });
            // 7 pasang kolom bertingkat simetris menapak hingga tanah bersalju (y=0.90)
            for step in 0..7u32 {
                let sf = step as f32;
                let col_h = 0.10 + sf * 0.042;
                let off = (6 - step) as f32 * 0.0115 + 0.014;
                for dir in [-1.0f32, 1.0] {
                    w.paint_quad(fill(
                        Bounds::new(c.p(hx + dir * off - 0.005, 0.875 - col_h), size(px(bw * 0.010), px(bh * (col_h + 0.025)))),
                        vgrad(basalt_hi, basalt),
                    ));
                }
            }
            // Menara tengah tinggi menapak ke y=0.90 + puncak runcing + pintu hangat berpijar
            w.paint_quad(fill(Bounds::new(c.p(hx - 0.013, 0.435), size(px(bw * 0.026), px(bh * 0.465))), hgrad(basalt_hi, basalt)));
            poly(w, &[c.p(hx - 0.013, 0.435), c.p(hx, 0.355), c.p(hx + 0.013, 0.435)], basalt_hi);
            let door_c = hsla(0.11, 0.90, 0.72, 0.76 * k);
            c.glow(w, c.p(hx, 0.87), 18.0, Hsla { a: 0.34 * k, ..door_c });
            w.paint_quad(fill(Bounds::new(c.p(hx - 0.007, 0.846), size(px(bw * 0.014), px(bh * 0.054))), door_c).corner_radii(px(3.0)));

            // Kanan bawah: Gunung es bersalju + kolam panas bumi & semburan geyser air panas mengepul
            let ice_rock = hsla(0.60, 0.32, if dark { 0.24 } else { 0.44 }, if dark { 0.68 } else { 0.42 });
            let snow_cap = hsla(0.56, 0.24, if dark { 0.86 } else { 0.96 }, 0.66 * k);
            c.peak(w, 0.92, 0.13, 0.56, ice_rock, Some(snow_cap));
            c.peak(w, 0.82, 0.09, 0.68, ice_rock, Some(snow_cap));
            // Kolam panas bumi biru-toska & semburan geyser periodik
            let pool_c = hsla(0.50, 0.84, if dark { 0.56 } else { 0.54 }, 0.58 * k);
            ellipse(w, c.p(0.845, 0.895), bw * 0.056, bh * 0.022, pool_c);
            let geyser_p = ((secs * 0.45).sin() * 0.5 + 0.5).powf(1.8);
            let jet_h = 0.075 + geyser_p * 0.145;
            poly(
                w,
                &[c.p(0.838, 0.892), c.p(0.842, 0.892 - jet_h), c.p(0.848, 0.892 - jet_h), c.p(0.852, 0.892)],
                vgrad(hsla(0.52, 0.36, 0.96, 0.62 * k), pool_c),
            );
            c.smoke_plume(w, 0.845, 0.88 - jet_h * 0.85, 0.024, 0.18, 7, hsla(0.54, 0.22, 0.94, 0.32 * k), 0.18, 282);
            c.rising(w, 12, 0.08, 0.08, 1.0, 1.4, hsla(0.52, 0.42, 0.96, 0.42 * k), 283);

            // Salju halus turun + refleksi es & aurora di bawah
            c.falling(w, 38, 0.032, 0.036, 0.9, 1.3, 0.012, hsla(0.56, 0.22, 0.96, 0.48 * k), 284);
            c.ground(w, hsla(0.58, 0.34, if dark { 0.16 } else { 0.52 }, if dark { 0.34 } else { 0.18 }), 0.11);
            c.water_shimmer(w, 0.845, 0.905, 0.985, 0.080, 8, hsla(0.45, 0.78, 0.64, 0.46 * k), 285);
            c.water_shimmer(w, hx, 0.905, 0.985, 0.060, 7, hsla(0.44, 0.76, 0.62, 0.40 * k), 286);
        }

        Scene::NewZealandMilford => {
            // Langit pagi fjord megah Selandia Baru + awan rendah lembut
            c.sky(w, hsla(0.57, 0.48, if dark { 0.24 } else { 0.68 }, if dark { 0.24 } else { 0.17 }), 0.68);
            c.glow_ellipse(w, c.p(0.50, 0.22), bw * 0.42, bh * 0.18, hsla(0.11, 0.64, 0.80, if dark { 0.12 } else { 0.11 }));
            let cld = hsla(0.56, 0.16, if dark { 0.84 } else { 0.97 }, if dark { 0.24 } else { 0.28 });
            c.cloud_drift(w, 0.30, 0.20, 0.0036, bw * 0.105, bh * 0.034, cld);
            c.cloud_drift(w, 0.68, 0.23, 0.0028, bw * 0.098, bh * 0.032, cld);

            // Kanan: Puncak piramida curam nan megah Mitre Peak (puncak ganda bergerigi + sisi 3D + salju tipis)
            let cliff_dk = hsla(0.57, 0.28, if dark { 0.18 } else { 0.32 }, if dark { 0.78 } else { 0.48 });
            let cliff_lt = hsla(0.53, 0.26, if dark { 0.28 } else { 0.46 }, if dark { 0.70 } else { 0.42 });
            let snow_nz = hsla(0.56, 0.18, 0.95, 0.56 * k);
            // Badan utama Mitre Peak (sisi terang kiri & bayangan kanan)
            poly(w, &[c.p(0.68, 0.855), c.p(0.79, 0.46), c.p(0.845, 0.255), c.p(0.895, 0.365), c.p(0.945, 0.295), c.p(1.0, 0.56), c.p(1.0, 0.855)], vgrad(cliff_lt, cliff_dk));
            poly(w, &[c.p(0.845, 0.255), c.p(0.875, 0.54), c.p(0.915, 0.855), c.p(1.0, 0.855), c.p(1.0, 0.56), c.p(0.945, 0.295), c.p(0.895, 0.365)], vgrad(cliff_dk, clear(cliff_dk)));
            // Aksen salju tipis di punggungan puncak Mitre Peak
            poly(w, &[c.p(0.845, 0.255), c.p(0.822, 0.345), c.p(0.848, 0.325), c.p(0.864, 0.352)], snow_nz);

            // Kiri: Tebing fjord granit gelap vertikal berlapis + pinus berakar di tepi pantai (y<=0.855)
            poly(w, &[c.p(0.0, 0.855), c.p(0.0, 0.26), c.p(0.095, 0.31), c.p(0.145, 0.48), c.p(0.205, 0.56), c.p(0.245, 0.855)], vgrad(cliff_dk, Hsla { a: cliff_dk.a * 0.75, ..cliff_dk }));
            let nz_pine = hsla(0.41, 0.40, if dark { 0.20 } else { 0.32 }, 0.54 * k);
            for (px_f, ph) in [(0.03f32, 0.14f32), (0.07, 0.12), (0.12, 0.13), (0.18, 0.11), (0.76, 0.10), (0.96, 0.13)] {
                for t in 0..3 {
                    let tf = t as f32;
                    let ty = 0.855 - ph + tf * ph * 0.26;
                    let wd = 0.012 + tf * 0.007;
                    let bot = (ty + ph * 0.48).min(0.856);
                    poly(w, &[c.p(px_f, ty), c.p(px_f - wd, bot), c.p(px_f + wd, bot)], nz_pine);
                }
            }

            // 2 air terjun panjang putih tipis jatuh dari tebing ke air fjord + kabut halus di dasarnya
            let wf_col = hsla(0.55, 0.24, 0.96, 0.62 * k);
            for (wx, wy0, wy1, ww) in [(0.118f32, 0.44f32, 0.855f32, 0.008f32), (0.785, 0.54, 0.855, 0.006)] {
                w.paint_quad(fill(Bounds::new(c.p(wx - ww * 0.5, wy0), size(px(bw * ww), px(bh * (wy1 - wy0)))), vgrad(wf_col, Hsla { a: wf_col.a * 0.45, ..wf_col })));
                // Aliran air bergerak turun halus
                for s in 0..5u32 {
                    let ph = (secs * 0.45 + s as f32 * 0.2) % 1.0;
                    let sy = wy0 + ph * (wy1 - wy0 - 0.03);
                    w.paint_quad(fill(Bounds::new(c.p(wx - ww * 0.32, sy), size(px(bw * ww * 0.64), px(bh * 0.032))), hsla(0.55, 0.16, 0.99, 0.46 * (1.0 - ph) * k)));
                }
                c.cloud(w, wx, wy1 - 0.006, bw * 0.036, bh * 0.022, hsla(0.55, 0.20, 0.96, 0.38 * k));
            }

            // Pita kabut melayang di tengah lereng
            c.mist_band(w, 0.58, 0.010, 0.068, 0.14, hsla(0.56, 0.18, 0.95, 0.16 * k), 0.5);

            // Bawah: Air fjord cermin sangat tenang + kapal wisata fjord meluncur mulus + refleksi puncak
            let fjord = hsla(0.57, 0.44, if dark { 0.15 } else { 0.44 }, if dark { 0.42 } else { 0.20 });
            c.wave(w, 0.855, 0.002, 5.0, 0.26, 0.1, fjord);
            let sb_x = c.wrap_x(0.38, 0.0085, 0.08);
            let boat_c = hsla(0.0, 0.0, 0.94, 0.68 * k);
            let hull_nz = hsla(0.58, 0.52, if dark { 0.32 } else { 0.36 }, 0.72 * k);
            w.paint_quad(fill(Bounds::new(c.p(sb_x - 0.045, 0.898), size(px(bw * 0.05), px(1.5))), hgrad(clear(boat_c), Hsla { a: 0.36 * k, ..boat_c })));
            poly(w, &[c.p(sb_x, 0.890), c.p(sb_x + 0.048, 0.890), c.p(sb_x + 0.042, 0.900), c.p(sb_x + 0.004, 0.900)], hull_nz);
            w.paint_quad(fill(Bounds::new(c.p(sb_x + 0.008, 0.880), size(px(bw * 0.028), px(bh * 0.010))), boat_c).corner_radii(px(1.5)));
            // Refleksi terbalik samar Mitre Peak di air cermin
            poly(w, &[c.p(0.74, 0.86), c.p(0.98, 0.86), c.p(0.845, 0.99)], vgrad(Hsla { a: 0.22 * k, ..cliff_dk }, clear(cliff_dk)));
            c.water_shimmer(w, 0.845, 0.870, 0.985, 0.075, 9, hsla(0.55, 0.28, 0.92, 0.44 * k), 291);
            c.water_shimmer(w, 0.118, 0.870, 0.985, 0.045, 7, hsla(0.55, 0.24, 0.94, 0.42 * k), 292);
            let bird_c = hsla(0.58, 0.22, if dark { 0.84 } else { 0.28 }, 0.48 * k);
            for i in 0..2u32 {
                let bx = (0.24 + i as f32 * 0.075 + secs * 0.012) % 1.08 - 0.04;
                let by = 0.14 + i as f32 * 0.026 + 0.007 * (secs * 1.6 + i as f32).sin();
                c.bird(w, bx, by, 5.6 - i as f32 * 0.6, 0.36 + 0.26 * (secs * 4.0 + i as f32).sin(), bird_c);
            }
        }

        _ => return false,
    }
    true
}
