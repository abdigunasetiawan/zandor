//! Adegan latar kategori Dunia Fiksi, Fantasi & Sci-Fi (20 adegan baru).
use super::{agrad, arc_stroke, clear, dot, ellipse, hgrad, poly, rnd, rot_ellipse, star_poly, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Pixels, Point, Window};
use std::f32::consts::{PI, TAU};

/// Putar offset lokal `(x, y)` mengelilingi titik pusat `c` sebesar `rot` radian.
fn rot_pt(c: Point<Pixels>, x: f32, y: f32, rot: f32) -> Point<Pixels> {
    let (cr, sr) = (rot.cos(), rot.sin());
    point(c.x + px(x * cr - y * sr), c.y + px(x * sr + y * cr))
}

/// Pilar kristal multifaset (sisi terang, tengah, bayangan, dan kilau punggung).
fn crystal_spire(
    w: &mut Window,
    base: Point<Pixels>,
    len: f32,
    half_w: f32,
    tilt: f32,
    lit: Hsla,
    mid: Hsla,
    shade: Hsla,
) {
    let tip = rot_pt(base, 0.0, -len, tilt);
    let sh_l = rot_pt(base, -half_w, -len * 0.72, tilt);
    let sh_r = rot_pt(base, half_w, -len * 0.72, tilt);
    let b_l = rot_pt(base, -half_w * 0.88, 0.0, tilt);
    let b_r = rot_pt(base, half_w * 0.88, 0.0, tilt);
    let ridge_t = rot_pt(base, -half_w * 0.14, -len * 0.76, tilt);
    let ridge_b = rot_pt(base, -half_w * 0.1, 0.0, tilt);
    poly(w, &[b_l, sh_l, tip, ridge_t, ridge_b], vgrad(lit, mid));
    poly(w, &[ridge_b, ridge_t, tip, sh_r, b_r], vgrad(mid, shade));
    let mut pb = PathBuilder::stroke(px(1.1));
    pb.move_to(tip);
    pb.line_to(ridge_t);
    pb.line_to(ridge_b);
    if let Ok(path) = pb.build() {
        w.paint_path(path, Hsla { l: (lit.l + 0.16).min(0.97), a: (lit.a * 1.15).min(0.85), ..lit });
    }
}

/// Pilar marmer Yunani kuno beralur (dapat utuh atau patah miring di puncak).
fn marble_pillar(
    w: &mut Window,
    c: &Ctx,
    fx: f32,
    base_y: f32,
    wf: f32,
    hf: f32,
    broken: bool,
    marble: Hsla,
    shade: Hsla,
) {
    let top_y = base_y - hf;
    // alas kotak bertingkat
    w.paint_quad(fill(Bounds::new(c.p(fx - wf * 0.68, base_y - 0.016), size(px(c.bw * wf * 1.36), px(c.bh * 0.016))), marble));
    w.paint_quad(fill(Bounds::new(c.p(fx - wf * 0.58, base_y - 0.028), size(px(c.bw * wf * 1.16), px(c.bh * 0.012))), shade));
    if broken {
        poly(
            w,
            &[
                c.p(fx - wf * 0.45, base_y - 0.028),
                c.p(fx - wf * 0.42, top_y + hf * 0.08),
                c.p(fx - wf * 0.12, top_y + hf * 0.15),
                c.p(fx + wf * 0.18, top_y),
                c.p(fx + wf * 0.44, top_y + hf * 0.12),
                c.p(fx + wf * 0.45, base_y - 0.028),
            ],
            hgrad(marble, shade),
        );
    } else {
        poly(
            w,
            &[
                c.p(fx - wf * 0.45, base_y - 0.028),
                c.p(fx - wf * 0.41, top_y),
                c.p(fx + wf * 0.41, top_y),
                c.p(fx + wf * 0.45, base_y - 0.028),
            ],
            hgrad(marble, shade),
        );
        // kepala pilar Ionik/Dorik
        w.paint_quad(fill(Bounds::new(c.p(fx - wf * 0.62, top_y - 0.016), size(px(c.bw * wf * 1.24), px(c.bh * 0.016))), marble));
        dot(w, c.p(fx - wf * 0.52, top_y), c.bw * wf * 0.14, shade);
        dot(w, c.p(fx + wf * 0.52, top_y), c.bw * wf * 0.14, shade);
    }
    // alur vertikal kolom digabung dalam 1 PathBuilder
    let mut pb = PathBuilder::stroke(px(1.0));
    for g in -1..=1 {
        let gx = fx + g as f32 * wf * 0.22;
        pb.move_to(c.p(gx, top_y + if broken { hf * 0.16 } else { 0.008 }));
        pb.line_to(c.p(gx, base_y - 0.032));
    }
    if let Ok(path) = pb.build() {
        w.paint_path(path, Hsla { l: (shade.l * 0.78).clamp(0.1, 0.85), a: shade.a * 0.65, ..shade });
    }
}

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::FloatingIslands => {
            // 1. Langit biru cerah + kabut langit bawah lembut
            c.sky(w, hsla(0.56, 0.72, if dark { 0.26 } else { 0.62 }, if dark { 0.28 } else { 0.18 } * k), 0.72);
            c.ground(w, hsla(0.55, 0.48, if dark { 0.36 } else { 0.82 }, if dark { 0.2 } else { 0.14 } * k), 0.28);
            // Awan tinggi & lautan awan bawah melintas satu arah mulus
            let cl_top = hsla(0.56, 0.3, if dark { 0.84 } else { 0.96 }, if dark { 0.28 } else { 0.2 } * k);
            let cl_bot = hsla(0.55, 0.35, if dark { 0.78 } else { 0.97 }, if dark { 0.3 } else { 0.22 } * k);
            for (cx, cy, rx, ry, spd) in [
                (0.28f32, 0.11f32, 0.11f32, 0.038f32, 0.0042f32),
                (0.66, 0.09, 0.12, 0.040, 0.0034),
                (0.48, 0.17, 0.09, 0.030, 0.0048),
            ] {
                c.cloud_drift(w, cx, cy, spd, bw * rx, bh * ry, cl_top);
            }
            for (cx, cy, rx, ry, spd) in [
                (0.08f32, 0.94f32, 0.15f32, 0.055f32, 0.0032f32),
                (0.26, 0.97, 0.16, 0.052, 0.0028),
                (0.50, 0.98, 0.18, 0.048, 0.0030),
                (0.75, 0.96, 0.16, 0.054, 0.0026),
                (0.93, 0.93, 0.15, 0.058, 0.0034),
            ] {
                c.cloud_drift(w, cx, cy, spd, bw * rx, bh * ry, cl_bot);
            }

            // 2. Tiga pulau batu melayang (2 kiri, 1 besar kanan) lengkap kerucut batu berfaset, akar, rumput, pohon & air terjun
            let rock_lit = hsla(0.08, 0.28, if dark { 0.44 } else { 0.56 }, if dark { 0.72 } else { 0.22 } * k);
            let rock_mid = hsla(0.07, 0.24, if dark { 0.32 } else { 0.46 }, if dark { 0.78 } else { 0.22 } * k);
            let rock_sh = hsla(0.62, 0.26, if dark { 0.2 } else { 0.36 }, if dark { 0.82 } else { 0.22 } * k);
            let grass = hsla(0.36, 0.58, if dark { 0.42 } else { 0.46 }, if dark { 0.78 } else { 0.22 } * k);
            let grass_hi = hsla(0.33, 0.65, if dark { 0.56 } else { 0.58 }, if dark { 0.68 } else { 0.2 } * k);
            let root_col = hsla(0.08, 0.35, if dark { 0.34 } else { 0.4 }, if dark { 0.55 } else { 0.22 } * k);
            let water_col = hsla(0.53, 0.82, if dark { 0.78 } else { 0.62 }, if dark { 0.58 } else { 0.22 } * k);

            let islands = [
                (0.115f32, 0.31f32, 0.078f32, 0.135f32, 0.0f32, true),
                (0.105, 0.69, 0.064, 0.11, 2.1, false),
                (0.875, 0.44, 0.105, 0.185, 4.0, true),
            ];
            for (idx, (ix, base_iy, rw, rh, ph, has_fall)) in islands.into_iter().enumerate() {
                let bob = 0.012 * (secs * 0.65 + ph).sin();
                let iy = base_iy + bob;
                // Akar menjuntai bergoyang halus di bawah kerucut
                let mut rpb = PathBuilder::stroke(px(1.3));
                for r in 0..4u32 {
                    let rf = (r as f32 - 1.5) * rw * 0.34;
                    let rlen = rh * (0.36 + rnd(idx as u32 * 9 + r, 701) * 0.32);
                    let sw = 0.008 * (secs * 0.9 + r as f32 + ph).sin();
                    rpb.move_to(c.p(ix + rf, iy + rh * 0.48));
                    rpb.curve_to(c.p(ix + rf + sw, iy + rh * 0.75 + rlen), c.p(ix + rf * 0.8 - sw, iy + rh * 0.65 + rlen * 0.45));
                }
                if let Ok(path) = rpb.build() {
                    w.paint_path(path, root_col);
                }
                // Kerucut batu terbalik berfaset 3 sisi
                poly(
                    w,
                    &[c.p(ix - rw, iy), c.p(ix - rw * 0.25, iy + rh * 0.28), c.p(ix - rw * 0.06, iy + rh), c.p(ix - rw * 0.62, iy + rh * 0.56)],
                    vgrad(rock_lit, rock_mid),
                );
                poly(
                    w,
                    &[c.p(ix - rw * 0.25, iy + rh * 0.28), c.p(ix + rw * 0.32, iy + rh * 0.22), c.p(ix + rw * 0.24, iy + rh * 0.62), c.p(ix - rw * 0.06, iy + rh)],
                    vgrad(rock_mid, rock_sh),
                );
                poly(
                    w,
                    &[c.p(ix + rw * 0.32, iy + rh * 0.22), c.p(ix + rw, iy), c.p(ix + rw * 0.58, iy + rh * 0.54), c.p(ix + rw * 0.24, iy + rh * 0.62)],
                    vgrad(rock_sh, clear(rock_sh)),
                );
                // Padang rumput berlapis di atas pulau
                ellipse(w, c.p(ix, iy), bw * rw * 1.04, bh * 0.022, grass);
                ellipse(w, c.p(ix - rw * 0.14, iy - 0.006), bw * rw * 0.74, bh * 0.015, grass_hi);
                // Pohon mini & reruntuhan kecil di atas pulau
                for t in 0..3u32 {
                    let tx = ix + (t as f32 - 1.0) * rw * 0.42;
                    let th = 0.032 + (t % 2) as f32 * 0.014;
                    w.paint_quad(fill(Bounds::new(c.p(tx - 0.0025, iy - th), size(px(3.0), px(bh * th))), root_col));
                    dot(w, c.p(tx, iy - th - 0.008), m * (0.013 + (t % 2) as f32 * 0.004), grass);
                    dot(w, c.p(tx - 0.004, iy - th - 0.012), m * 0.009, grass_hi);
                }
                if idx == 2 {
                    // Gerbang reruntuhan batu kecil di pulau utama kanan
                    let ru = hsla(0.11, 0.18, if dark { 0.72 } else { 0.52 }, if dark { 0.68 } else { 0.22 } * k);
                    w.paint_quad(fill(Bounds::new(c.p(ix - 0.022, iy - 0.048), size(px(bw * 0.009), px(bh * 0.046))), ru));
                    w.paint_quad(fill(Bounds::new(c.p(ix + 0.014, iy - 0.048), size(px(bw * 0.009), px(bh * 0.046))), ru));
                    w.paint_quad(fill(Bounds::new(c.p(ix - 0.028, iy - 0.056), size(px(bw * 0.056), px(bh * 0.01))), ru));
                }
                // Air terjun tipis mengalir jatuh lalu buyar menjadi kabut
                if has_fall {
                    let wf_x = if idx == 2 { ix - rw * 0.56 } else { ix + rw * 0.52 };
                    let wf_len = if idx == 2 { 0.28 } else { 0.20 };
                    w.paint_quad(fill(
                        Bounds::new(c.p(wf_x - 0.006, iy + 0.004), size(px(bw * 0.012), px(bh * wf_len))),
                        vgrad(water_col, clear(water_col)),
                    ));
                    // Garis buih air jatuh bergerak
                    let mut fpb = PathBuilder::stroke(px(1.3));
                    for d in 0..5u32 {
                        let t = (secs * 0.55 + d as f32 * 0.2 + ph) % 1.0;
                        let dy = iy + 0.008 + t * wf_len * 0.88;
                        let dx = wf_x + (d as f32 - 2.0) * 0.0018;
                        fpb.move_to(c.p(dx, dy));
                        fpb.line_to(c.p(dx, dy + 0.018));
                    }
                    if let Ok(path) = fpb.build() {
                        w.paint_path(path, hsla(0.53, 0.5, 0.96, 0.52 * k));
                    }
                    // Kabut buyar di ujung bawah air terjun
                    c.glow_ellipse(w, c.p(wf_x, iy + wf_len), bw * 0.028, bh * 0.022, hsla(0.54, 0.45, 0.94, 0.34 * k));
                }
            }

            // 3. Batu-batu kecil melayang mengitari pulau + burung putih melintas
            for i in 0..10u32 {
                let left_side = i < 5;
                let bx = if left_side { 0.03 + rnd(i, 705) * 0.18 } else { 0.78 + rnd(i, 705) * 0.19 };
                let by = 0.22 + rnd(i, 706) * 0.56 + 0.015 * (secs * (0.5 + rnd(i, 707) * 0.6) + i as f32).sin();
                let r = 3.0 + rnd(i, 708) * 4.5;
                let bc = c.p(bx, by);
                poly(
                    w,
                    &[
                        point(bc.x - px(r), bc.y),
                        point(bc.x, bc.y - px(r * 0.7)),
                        point(bc.x + px(r), bc.y - px(r * 0.1)),
                        point(bc.x + px(r * 0.2), bc.y + px(r * 1.15)),
                    ],
                    rock_mid,
                );
            }
            let bird_col = hsla(0.56, 0.2, if dark { 0.94 } else { 0.35 }, 0.55 * k);
            for i in 0..4u32 {
                let fx = ((0.18 + i as f32 * 0.19 + secs * (0.018 + i as f32 * 0.003)) % 1.1) - 0.05;
                let fy = 0.12 + (i % 2) as f32 * 0.05 + 0.01 * (secs * 0.8 + i as f32).sin();
                let fl = 0.25 + 0.3 * (secs * 3.8 + i as f32 * 1.7).sin();
                c.bird(w, fx, fy, 6.5 + (i % 2) as f32 * 2.0, fl, bird_col);
            }
        }

        Scene::AtlantisRuins => {
            // 1. Gradien laut biru-toska mistis + 4 berkas sinar matahari menembus permukaan
            c.sky(w, hsla(0.51, 0.74, if dark { 0.26 } else { 0.56 }, if dark { 0.3 } else { 0.18 } * k), 0.78);
            c.ground(w, hsla(0.59, 0.72, if dark { 0.14 } else { 0.42 }, if dark { 0.36 } else { 0.2 } * k), 0.38);
            c.rays(w, 0.08, 4, 0.24, hsla(0.5, 0.78, 0.82, if dark { 0.085 } else { 0.065 } * k));
            c.mist_band(w, 0.86, 0.012, 0.14, 0.25, hsla(0.55, 0.65, if dark { 0.24 } else { 0.52 }, 0.18 * k), 0.4);

            // 2. Reruntuhan pilar marmer Yunani & gerbang lengkung kuil di kiri dan kanan bawah
            let marble = hsla(0.52, 0.24, if dark { 0.68 } else { 0.56 }, if dark { 0.52 } else { 0.22 } * k);
            let m_shade = hsla(0.56, 0.32, if dark { 0.42 } else { 0.42 }, if dark { 0.56 } else { 0.22 } * k);
            // Dasar bukit pasir karang di sudut kiri & kanan
            c.hill(w, 0.10, 0.22, 0.11, hsla(0.57, 0.42, if dark { 0.2 } else { 0.44 }, if dark { 0.44 } else { 0.18 } * k));
            c.hill(w, 0.90, 0.22, 0.12, hsla(0.57, 0.42, if dark { 0.2 } else { 0.44 }, if dark { 0.44 } else { 0.18 } * k));
            // Kuil kiri: 2 pilar + balok lengkung + 1 pilar patah
            marble_pillar(w, c, 0.055, 0.95, 0.032, 0.34, false, marble, m_shade);
            marble_pillar(w, c, 0.145, 0.95, 0.032, 0.34, false, marble, m_shade);
            // Balok entablatur & lengkung kuil kiri
            w.paint_quad(fill(Bounds::new(c.p(0.032, 0.575), size(px(bw * 0.136), px(bh * 0.022))), hgrad(marble, m_shade)));
            poly(w, &[c.p(0.028, 0.575), c.p(0.10, 0.525), c.p(0.172, 0.575)], vgrad(marble, m_shade));
            arc_stroke(w, c.p(0.10, 0.64), bw * 0.04, bh * 0.045, PI, TAU, 0.0, 3.0, marble);
            marble_pillar(w, c, 0.205, 0.96, 0.026, 0.18, true, marble, m_shade);
            // Potongan pilar rebah di dasar laut
            rot_ellipse(w, c.p(0.17, 0.96), bw * 0.022, bh * 0.011, 0.16, m_shade);
            // Altar batu kanan & pilar patah
            marble_pillar(w, c, 0.805, 0.96, 0.028, 0.22, true, marble, m_shade);
            marble_pillar(w, c, 0.955, 0.95, 0.032, 0.32, false, marble, m_shade);
            // Tangga altar batu kanan
            w.paint_quad(fill(Bounds::new(c.p(0.835, 0.89), size(px(bw * 0.10), px(bh * 0.035))), hgrad(marble, m_shade)));
            w.paint_quad(fill(Bounds::new(c.p(0.85, 0.845), size(px(bw * 0.07), px(bh * 0.045))), hgrad(marble, m_shade)));

            // 3. Kristal energi cyan-biru melayang berdenyut di atas altar kanan dengan cincin rune cahaya
            let pulse = 0.72 + 0.28 * (secs * 1.6).sin();
            let cry_y = 0.69 + 0.015 * (secs * 1.1).sin();
            let cry_c = c.p(0.885, cry_y);
            let cyan = hsla(0.51, 0.95, if dark { 0.68 } else { 0.52 }, 0.75 * pulse * k);
            let cyan_hi = hsla(0.49, 0.98, 0.86, 0.82 * pulse * k);
            let cyan_sh = hsla(0.57, 0.88, if dark { 0.42 } else { 0.38 }, 0.75 * k);
            c.glow(w, cry_c, m * 0.11 * (0.9 + 0.12 * pulse), Hsla { a: 0.32 * pulse * k, ..cyan });
            // Cincin rune energi miring berputar
            arc_stroke(w, cry_c, m * 0.068, m * 0.022, secs * 0.5, secs * 0.5 + PI * 1.55, -0.25, 1.6, Hsla { a: 0.52 * pulse * k, ..cyan_hi });
            arc_stroke(w, cry_c, m * 0.052, m * 0.016, -secs * 0.8, -secs * 0.8 + PI * 1.4, 0.22, 1.3, Hsla { a: 0.46 * k, ..cyan });
            // Bentuk kristal berlian atas + bawah
            let cr_h = m * 0.058;
            let cr_w = m * 0.022;
            poly(w, &[point(cry_c.x, cry_c.y - px(cr_h)), point(cry_c.x - px(cr_w), cry_c.y), point(cry_c.x, cry_c.y + px(cr_h)), point(cry_c.x - px(cr_w * 0.15), cry_c.y)], vgrad(cyan_hi, cyan));
            poly(w, &[point(cry_c.x, cry_c.y - px(cr_h)), point(cry_c.x + px(cr_w), cry_c.y), point(cry_c.x, cry_c.y + px(cr_h)), point(cry_c.x - px(cr_w * 0.15), cry_c.y)], vgrad(cyan, cyan_sh));
            c.star_sparkle(w, point(cry_c.x, cry_c.y - px(cr_h * 0.85)), 5.0 * pulse, cyan_hi);

            // 4. Rumput laut melambai, 4 ikan kecil di pita bawah, dan gelembung bercahaya naik
            let kelp = hsla(0.42, 0.58, if dark { 0.36 } else { 0.38 }, if dark { 0.56 } else { 0.22 } * k);
            let mut kpb = PathBuilder::stroke(px(3.2));
            for (i, kx) in [0.025f32, 0.085, 0.185, 0.79, 0.92, 0.975].into_iter().enumerate() {
                let kh = 0.09 + (i % 3) as f32 * 0.035;
                let sw = 0.014 * (secs * 1.1 + i as f32 * 1.3).sin();
                kpb.move_to(c.p(kx, 1.0));
                kpb.curve_to(c.p(kx + sw, 1.0 - kh), c.p(kx - sw * 0.8, 1.0 - kh * 0.55));
            }
            if let Ok(path) = kpb.build() {
                w.paint_path(path, kelp);
            }
            let fish_col = hsla(0.5, 0.72, if dark { 0.72 } else { 0.42 }, 0.52 * k);
            for i in 0..4u32 {
                let dir = if i % 2 == 0 { 1.0f32 } else { -1.0f32 };
                let fx = if dir > 0.0 {
                    (rnd(i, 712) + secs * (0.022 + i as f32 * 0.004)) % 1.06 - 0.03
                } else {
                    1.03 - (rnd(i, 712) + secs * (0.02 + i as f32 * 0.004)) % 1.06
                };
                let fy = 0.86 + i as f32 * 0.024 + 0.008 * (secs * 1.4 + i as f32).sin();
                let pt = c.p(fx, fy);
                let sz = 5.5 + (i % 2) as f32 * 2.0;
                ellipse(w, pt, sz, sz * 0.45, fish_col);
                poly(
                    w,
                    &[
                        point(pt.x - px(dir * sz * 0.8), pt.y),
                        point(pt.x - px(dir * sz * 1.45), pt.y - px(sz * 0.45)),
                        point(pt.x - px(dir * sz * 1.45), pt.y + px(sz * 0.45)),
                    ],
                    fish_col,
                );
            }
            c.rising(w, 26, 0.04, 0.05, 1.2, 2.0, hsla(0.5, 0.85, if dark { 0.88 } else { 0.55 }, 0.45 * k), 715);
        }

        Scene::ElvenForest => {
            // 1. Langit malam perak-zamrud dengan bintang & berkas cahaya rembulan lembut
            c.sky(w, hsla(0.48, 0.52, if dark { 0.14 } else { 0.48 }, if dark { 0.3 } else { 0.18 } * k), 0.76);
            c.ground(w, hsla(0.45, 0.48, if dark { 0.14 } else { 0.44 }, if dark { 0.28 } else { 0.18 } * k), 0.24);
            c.stars_rich(w, 64, 0.52, 0.52, 720);
            c.rays(w, 0.56, 3, 0.14, hsla(0.49, 0.42, 0.9, if dark { 0.075 } else { 0.055 } * k));
            c.mist_band(w, 0.84, 0.01, 0.16, 0.18, hsla(0.47, 0.45, if dark { 0.55 } else { 0.72 }, 0.14 * k), 1.1);

            // 2. Dua pohon raksasa kuno bertajuk perak-hijau di tepi kiri & kanan
            let bark = hsla(0.53, 0.18, if dark { 0.32 } else { 0.44 }, if dark { 0.74 } else { 0.22 } * k);
            let bark_hi = hsla(0.52, 0.24, if dark { 0.54 } else { 0.58 }, if dark { 0.55 } else { 0.2 } * k);
            let leaf_deep = hsla(0.43, 0.46, if dark { 0.26 } else { 0.42 }, if dark { 0.62 } else { 0.2 } * k);
            let leaf_sil = hsla(0.47, 0.38, if dark { 0.58 } else { 0.6 }, if dark { 0.46 } else { 0.18 } * k);
            // Batang kiri melengkung berakar
            poly(
                w,
                &[c.p(-0.01, 1.0), c.p(0.01, 0.45), c.p(0.03, 0.0), c.p(0.088, 0.0), c.p(0.08, 0.52), c.p(0.125, 1.0)],
                hgrad(bark, bark_hi),
            );
            // Batang kanan
            poly(
                w,
                &[c.p(0.875, 1.0), c.p(0.92, 0.52), c.p(0.912, 0.0), c.p(1.01, 0.0), c.p(0.99, 0.48), c.p(1.01, 1.0)],
                hgrad(bark_hi, bark),
            );
            // Dahan utama kiri & kanan
            let mut bpb = PathBuilder::stroke(px(6.5));
            bpb.move_to(c.p(0.06, 0.38));
            bpb.curve_to(c.p(0.22, 0.27), c.p(0.14, 0.36));
            bpb.move_to(c.p(0.94, 0.34));
            bpb.curve_to(c.p(0.77, 0.24), c.p(0.85, 0.33));
            if let Ok(path) = bpb.build() {
                w.paint_path(path, bark);
            }
            // Tajuk daun perak-hijau bergerombol di tepi atas
            for (fx, fy, rx, ry, is_sil) in [
                (0.08f32, 0.11f32, 0.13f32, 0.075f32, false),
                (0.17, 0.08, 0.11, 0.06, true),
                (0.04, 0.23, 0.09, 0.055, true),
                (0.92, 0.10, 0.13, 0.075, false),
                (0.82, 0.07, 0.11, 0.06, true),
                (0.96, 0.22, 0.09, 0.055, true),
            ] {
                c.fluffy_cloud(w, fx, fy, bw * rx, bh * ry, if is_sil { leaf_sil } else { leaf_deep });
            }

            // 3. Menara peri ramping berlampu hangat & jembatan lengkung putih tipis bertengger mantap tepat di atas dahan
            let ivory = hsla(0.49, 0.22, if dark { 0.84 } else { 0.55 }, if dark { 0.68 } else { 0.22 } * k);
            let warm_win = hsla(0.11, 0.92, 0.72, 0.78 * k);
            for (tx, ty, tw, th) in [(0.148f32, 0.242f32, 0.028f32, 0.098f32), (0.855, 0.208, 0.032, 0.106)] {
                // Badan menara ramping menapak penuh di dahan pohon
                w.paint_quad(
                    fill(Bounds::new(c.p(tx - tw * 0.5, ty), size(px(bw * tw), px(bh * th))), vgrad(ivory, Hsla { a: ivory.a * 0.72, ..ivory }))
                        .corner_radii(px(3.0)),
                );
                // Atap runcing peri melengkung
                poly(w, &[c.p(tx - tw * 0.72, ty + 0.004), c.p(tx, ty - th * 0.72), c.p(tx + tw * 0.72, ty + 0.004)], ivory);
                // Jendela hangat bercahaya
                let wc = c.p(tx, ty + th * 0.34);
                c.glow(w, wc, m * 0.035, Hsla { a: 0.34 * k, ..warm_win });
                ellipse(w, wc, bw * tw * 0.22, bh * th * 0.16, warm_win);
            }
            // Jembatan lengkung putih tipis menghubungkan dahan ke menara kiri & kanan
            let mut br = PathBuilder::stroke(px(1.8));
            br.move_to(c.p(0.06, 0.342));
            br.curve_to(c.p(0.148, 0.332), c.p(0.105, 0.296));
            br.move_to(c.p(0.06, 0.327));
            br.curve_to(c.p(0.148, 0.317), c.p(0.105, 0.281));
            br.move_to(c.p(0.855, 0.308));
            br.curve_to(c.p(0.94, 0.318), c.p(0.898, 0.273));
            br.move_to(c.p(0.855, 0.293));
            br.curve_to(c.p(0.94, 0.303), c.p(0.898, 0.258));
            if let Ok(path) = br.build() {
                w.paint_path(path, ivory);
            }

            // 4. Pakis berkilau di bawah & 30 cahaya peri (wisps) toska-emas-lavender menari di tepi
            let fern_col = hsla(0.45, 0.65, if dark { 0.46 } else { 0.4 }, if dark { 0.56 } else { 0.22 } * k);
            for (fx, dir, len, ph) in [(0.04f32, 1.0f32, 0.12f32, 0.2f32), (0.11, 1.0, 0.095, 1.4), (0.96, -1.0, 0.12, 2.3), (0.89, -1.0, 0.095, 3.5)] {
                c.fern(w, fx, 0.99, dir, len, fern_col, ph);
            }
            for i in 0..30u32 {
                let left = i % 2 == 0;
                let base_x = if left { 0.03 + rnd(i, 725) * 0.19 } else { 0.78 + rnd(i, 725) * 0.19 };
                let fx = base_x + 0.018 * (secs * (0.45 + rnd(i, 726) * 0.45) + i as f32).sin();
                let fy = 0.18 + rnd(i, 727) * 0.74 + 0.02 * (secs * 0.55 + i as f32 * 1.4).cos();
                let tw = 0.4 + 0.6 * ((secs * (0.9 + rnd(i, 728)) + i as f32 * 1.8).sin() * 0.5 + 0.5);
                let hue = match i % 3 {
                    0 => 0.48, // toska
                    1 => 0.13, // emas
                    _ => 0.78, // lavender
                };
                let col = hsla(hue, 0.85, if dark { 0.74 } else { 0.52 }, 0.72 * tw * k);
                let pt = c.p(fx, fy);
                c.glow(w, pt, 10.5, Hsla { a: 0.36 * tw * k, ..col });
                dot(w, pt, 1.9, col);
            }
        }

        Scene::DragonPeak => {
            // 1. Langit senja merah-ungu-bara dramatis dengan awan gelap & kabut bara
            c.sky(w, hsla(0.84, 0.58, if dark { 0.16 } else { 0.48 }, if dark { 0.32 } else { 0.18 } * k), 0.68);
            c.ground(w, hsla(0.04, 0.84, if dark { 0.32 } else { 0.55 }, if dark { 0.32 } else { 0.18 } * k), 0.36);
            let dark_cl = hsla(0.88, 0.32, if dark { 0.18 } else { 0.42 }, if dark { 0.42 } else { 0.2 } * k);
            for (cx, cy, rx, ry, spd) in [(0.16f32, 0.12f32, 0.14f32, 0.045f32, 0.0046f32), (0.52, 0.08, 0.16, 0.042, 0.0036), (0.86, 0.14, 0.14, 0.048, 0.0042)] {
                c.cloud_drift(w, cx, cy, spd, bw * rx, bh * ry, dark_cl);
            }
            c.mist_band(w, 0.76, 0.014, 0.16, 0.28, hsla(0.05, 0.68, if dark { 0.38 } else { 0.55 }, 0.2 * k), 0.8);

            // 2. Puncak gunung batu bergerigi tajam di tepi kiri & kanan + retakan lava berpijar di kanan
            let rock_top = hsla(0.92, 0.28, if dark { 0.18 } else { 0.36 }, if dark { 0.88 } else { 0.22 } * k);
            let rock_bot = hsla(0.02, 0.35, if dark { 0.12 } else { 0.3 }, if dark { 0.92 } else { 0.22 } * k);
            c.mountain_ridge(
                w,
                &[(0.0, 0.42), (0.04, 0.48), (0.095, 0.28), (0.135, 0.52), (0.185, 0.44), (0.24, 0.76), (0.28, 1.0)],
                rock_top,
                rock_bot,
            );
            c.mountain_ridge(
                w,
                &[(0.72, 1.0), (0.76, 0.72), (0.815, 0.46), (0.86, 0.54), (0.915, 0.24), (0.96, 0.42), (1.0, 0.36)],
                rock_top,
                rock_bot,
            );
            // Highlight tepi bara pada puncak gunung
            let rim = hsla(0.05, 0.9, 0.62, 0.38 * k);
            let mut rpb = PathBuilder::stroke(px(1.6));
            rpb.move_to(c.p(0.095, 0.28));
            rpb.line_to(c.p(0.135, 0.52));
            rpb.move_to(c.p(0.915, 0.24));
            rpb.line_to(c.p(0.86, 0.54));
            if let Ok(path) = rpb.build() {
                w.paint_path(path, rim);
            }
            // Retakan lava berpijar di lereng gunung kanan
            let lava_p = 0.72 + 0.28 * (secs * 1.5).sin();
            c.glow_ellipse(w, c.p(0.895, 0.68), bw * 0.06, bh * 0.14, hsla(0.04, 0.95, 0.55, 0.22 * lava_p * k));
            let lava_pts = [c.p(0.912, 0.31), c.p(0.896, 0.45), c.p(0.918, 0.58), c.p(0.882, 0.72), c.p(0.905, 0.86), c.p(0.875, 0.97)];
            let mut lpb_glow = PathBuilder::stroke(px(4.5));
            let mut lpb_core = PathBuilder::stroke(px(1.8));
            lpb_glow.move_to(lava_pts[0]);
            lpb_core.move_to(lava_pts[0]);
            for &pt in &lava_pts[1..] {
                lpb_glow.line_to(pt);
                lpb_core.line_to(pt);
            }
            if let Ok(path) = lpb_glow.build() {
                w.paint_path(path, hsla(0.03, 0.96, 0.55, 0.52 * lava_p * k));
            }
            if let Ok(path) = lpb_core.build() {
                w.paint_path(path, hsla(0.12, 0.98, 0.76, 0.78 * lava_p * k));
            }

            // 3. Siluet naga bersayap lebar mengepak anggun di sepertiga atas dengan ekor panjang melengkung
            let dx = ((secs * 0.032 + 0.15) % 1.24) - 0.12;
            let dy = 0.155 + 0.018 * (secs * 0.9).sin();
            let flap = (secs * 2.4).sin();
            let dc = c.p(dx, dy);
            let s = m * 0.052;
            let drag_col = hsla(0.94, 0.35, if dark { 0.1 } else { 0.22 }, if dark { 0.82 } else { 0.42 } * k);
            // Ekor panjang melengkung bergelombang ke belakang (kiri)
            let mut tail = PathBuilder::stroke(px(3.0));
            tail.move_to(point(dc.x - px(s * 0.4), dc.y + px(s * 0.05)));
            tail.curve_to(
                point(dc.x - px(s * 2.1), dc.y + px(s * (0.28 + 0.16 * (secs * 2.4 - 1.2).sin()))),
                point(dc.x - px(s * 1.25), dc.y - px(s * 0.25)),
            );
            if let Ok(path) = tail.build() {
                w.paint_path(path, drag_col);
            }
            // Badan, leher panjang, dan kepala bertanduk menghadap kanan
            poly(
                w,
                &[
                    point(dc.x - px(s * 0.5), dc.y + px(s * 0.08)),
                    point(dc.x + px(s * 0.25), dc.y - px(s * 0.08)),
                    point(dc.x + px(s * 0.82), dc.y - px(s * 0.22)),
                    point(dc.x + px(s * 1.12), dc.y - px(s * 0.14)),
                    point(dc.x + px(s * 0.85), dc.y - px(s * 0.02)),
                    point(dc.x + px(s * 0.22), dc.y + px(s * 0.16)),
                ],
                drag_col,
            );
            // Sayap depan & belakang mengepak lebar
            let wy1 = -s * (0.35 + flap * 0.65);
            let wy2 = -s * (0.22 + (flap - 0.2) * 0.52);
            poly(
                w,
                &[
                    point(dc.x + px(s * 0.1), dc.y - px(s * 0.04)),
                    point(dc.x - px(s * 0.25), dc.y + px(wy1)),
                    point(dc.x - px(s * 1.05), dc.y + px(wy1 * 0.82)),
                    point(dc.x - px(s * 0.72), dc.y + px(wy1 * 0.32)),
                    point(dc.x - px(s * 0.35), dc.y + px(s * 0.08)),
                ],
                drag_col,
            );
            poly(
                w,
                &[
                    point(dc.x + px(s * 0.28), dc.y - px(s * 0.06)),
                    point(dc.x + px(s * 0.55), dc.y + px(wy2)),
                    point(dc.x + px(s * 0.08), dc.y + px(wy2 * 0.72)),
                    point(dc.x + px(s * 0.05), dc.y - px(s * 0.02)),
                ],
                Hsla { a: drag_col.a * 0.78, ..drag_col },
            );

            // 4. Bara api & abu melayang naik
            c.rising(w, 34, 0.055, 0.075, 1.0, 1.8, hsla(0.06, 0.96, 0.64, 0.72 * k), 731);
            c.rising(w, 20, 0.03, 0.04, 0.9, 1.3, hsla(0.02, 0.25, if dark { 0.6 } else { 0.35 }, 0.34 * k), 735);
        }

        Scene::CrystalPalace => {
            // 1. Langit kutub biru-lavender dengan 3 pita aurora pastel lembut di sepertiga atas
            c.sky(w, hsla(0.64, 0.56, if dark { 0.16 } else { 0.56 }, if dark { 0.3 } else { 0.18 } * k), 0.76);
            c.ground(w, hsla(0.58, 0.45, if dark { 0.32 } else { 0.84 }, if dark { 0.26 } else { 0.16 } * k), 0.24);
            c.stars_rich(w, 55, 0.45, 0.48, 740);
            for (j, (hue, base_y)) in [(0.52f32, 0.04f32), (0.76, 0.09), (0.45, 0.13)].into_iter().enumerate() {
                let jf = j as f32;
                let steps = 42;
                let mut pts = Vec::with_capacity((steps + 1) * 2);
                for s in 0..=steps {
                    let fx = s as f32 / steps as f32;
                    let wv = 0.028 * (fx * 5.2 + secs * 0.32 + jf * 1.8).sin() + 0.014 * (fx * 11.0 - secs * 0.42).cos();
                    pts.push(c.p(fx, base_y + wv));
                }
                for s in (0..=steps).rev() {
                    let fx = s as f32 / steps as f32;
                    let wv = 0.024 * (fx * 4.8 + secs * 0.28 + jf * 1.5).sin();
                    pts.push(c.p(fx, base_y + 0.11 + wv));
                }
                let col = hsla(hue, 0.72, if dark { 0.64 } else { 0.68 }, if dark { 0.15 } else { 0.11 } * k);
                poly(w, &pts, vgrad(col, clear(col)));
            }

            // 2. Istana kristal es transparan megah di kiri & kanan bawah (menara prisma runcing multifaset + pantulan)
            let ice_lit = hsla(0.54, 0.72, if dark { 0.86 } else { 0.68 }, if dark { 0.58 } else { 0.22 } * k);
            let ice_mid = hsla(0.62, 0.62, if dark { 0.64 } else { 0.56 }, if dark { 0.52 } else { 0.2 } * k);
            let ice_sh = hsla(0.73, 0.55, if dark { 0.44 } else { 0.46 }, if dark { 0.5 } else { 0.18 } * k);
            let spires = [
                (0.04f32, 0.94f32, 0.25f32, 0.026f32, -0.02f32),
                (0.095, 0.94, 0.36, 0.032, 0.0),
                (0.155, 0.95, 0.22, 0.022, 0.03),
                (0.205, 0.96, 0.13, 0.016, 0.05),
                (0.795, 0.96, 0.14, 0.016, -0.05),
                (0.845, 0.95, 0.24, 0.024, -0.02),
                (0.905, 0.94, 0.38, 0.034, 0.0),
                (0.962, 0.94, 0.26, 0.026, 0.02),
            ];
            for (i, (fx, by, hf, wf, tilt)) in spires.into_iter().enumerate() {
                let base = c.p(fx, by);
                crystal_spire(w, base, bh * hf, bw * wf, tilt, ice_lit, ice_mid, ice_sh);
                // Pantulan lembut ke es di bawah
                poly(
                    w,
                    &[c.p(fx - wf * 0.8, by), c.p(fx + wf * 0.8, by), c.p(fx, (by + hf * 0.24).min(1.0))],
                    vgrad(Hsla { a: ice_lit.a * 0.35, ..ice_lit }, clear(ice_lit)),
                );
                if i == 1 || i == 6 || i == 2 || i == 5 {
                    let tw = 0.5 + 0.5 * (secs * 1.7 + i as f32 * 1.3).sin();
                    let tip = rot_pt(base, 0.0, -bh * hf, tilt);
                    c.glow(w, tip, 12.0, Hsla { a: 0.28 * tw * k, ..ice_lit });
                    c.star_sparkle(w, tip, 4.5 + tw * 2.5, hsla(0.54, 0.4, 0.96, 0.72 * tw * k));
                }
            }
            // Gerbang kristal & lengkung es penghubung di dasar kiri & kanan
            arc_stroke(w, c.p(0.125, 0.92), bw * 0.035, bh * 0.055, PI, TAU, 0.0, 2.2, ice_lit);
            arc_stroke(w, c.p(0.875, 0.92), bw * 0.035, bh * 0.055, PI, TAU, 0.0, 2.2, ice_lit);
            c.water_shimmer(w, 0.10, 0.94, 0.99, 0.09, 5, hsla(0.55, 0.6, 0.9, 0.32 * k), 742);
            c.water_shimmer(w, 0.90, 0.94, 0.99, 0.09, 5, hsla(0.55, 0.6, 0.9, 0.32 * k), 743);

            // 3. Keping salju kristal segi-6 (batched stroke) & serpihan cahaya prismatik turun tenang
            let mut spb = PathBuilder::stroke(px(1.1));
            for i in 0..24u32 {
                let spd = 0.022 + rnd(i, 745) * 0.03;
                let fy = (rnd(i, 746) + secs * spd) % 1.06 - 0.03;
                let fx = (rnd(i, 747) + 0.015 * (secs * 0.5 + i as f32).sin()).rem_euclid(1.0);
                let pt = c.p(fx, fy);
                let r = 3.2 + rnd(i, 748) * 3.0;
                let rot = secs * 0.4 + i as f32;
                for arm in 0..3 {
                    let a = rot + arm as f32 * PI / 3.0;
                    spb.move_to(point(pt.x - px(a.cos() * r), pt.y - px(a.sin() * r)));
                    spb.line_to(point(pt.x + px(a.cos() * r), pt.y + px(a.sin() * r)));
                }
            }
            if let Ok(path) = spb.build() {
                w.paint_path(path, hsla(0.55, 0.45, if dark { 0.94 } else { 0.52 }, 0.48 * k));
            }
            c.falling(w, 26, 0.025, 0.035, 1.0, 1.5, 0.014, hsla(0.76, 0.65, if dark { 0.88 } else { 0.58 }, 0.42 * k), 749);
        }

        Scene::CloudKingdom => {
            // 1. Langit emas-biru surgawi + matahari bersinar hangat + 5 berkas rays + pelangi pastel tipis
            c.sky(w, hsla(0.55, 0.72, if dark { 0.3 } else { 0.64 }, if dark { 0.28 } else { 0.18 } * k), 0.72);
            c.ground(w, hsla(0.11, 0.78, if dark { 0.56 } else { 0.78 }, if dark { 0.22 } else { 0.15 } * k), 0.34);
            c.sun_orb(w, 0.84, 0.13, m * 0.048, hsla(0.12, 0.94, if dark { 0.82 } else { 0.66 }, if dark { 0.72 } else { 0.52 } * k));
            c.rays(w, 0.12, 5, 0.18, hsla(0.12, 0.88, 0.85, if dark { 0.07 } else { 0.055 } * k));
            // Pelangi pastel tipis di sepertiga atas
            for (idx, hue) in [0.02f32, 0.12, 0.34, 0.54, 0.76].into_iter().enumerate() {
                let off = idx as f32 * 4.2;
                arc_stroke(
                    w,
                    c.p(0.5, 0.42),
                    bw * 0.42 - off,
                    bh * 0.36 - off,
                    PI * 1.12,
                    PI * 1.88,
                    0.0,
                    3.2,
                    hsla(hue, 0.72, if dark { 0.72 } else { 0.64 }, if dark { 0.14 } else { 0.1 } * k),
                );
            }

            // 2. Gerbang lengkung marmer-emas & pilar awan megah di tepi kiri dan kanan bawah
            let mar = hsla(0.11, 0.32, if dark { 0.86 } else { 0.62 }, if dark { 0.62 } else { 0.22 } * k);
            let mar_sh = hsla(0.1, 0.38, if dark { 0.64 } else { 0.48 }, if dark { 0.62 } else { 0.22 } * k);
            let gold = hsla(0.12, 0.88, if dark { 0.66 } else { 0.48 }, if dark { 0.76 } else { 0.24 } * k);
            // Gerbang kiri
            marble_pillar(w, c, 0.045, 0.92, 0.028, 0.34, false, mar, mar_sh);
            marble_pillar(w, c, 0.165, 0.92, 0.028, 0.34, false, mar, mar_sh);
            arc_stroke(w, c.p(0.105, 0.62), bw * 0.06, bh * 0.075, PI, TAU, 0.0, 5.0, mar);
            arc_stroke(w, c.p(0.105, 0.62), bw * 0.06, bh * 0.075, PI, TAU, 0.0, 1.8, gold);
            star_poly(w, c.p(0.105, 0.535), 7.0, 3.2, 8, secs * 0.2, gold);
            // Gerbang kanan
            marble_pillar(w, c, 0.835, 0.92, 0.028, 0.36, false, mar, mar_sh);
            marble_pillar(w, c, 0.955, 0.92, 0.028, 0.36, false, mar, mar_sh);
            arc_stroke(w, c.p(0.895, 0.60), bw * 0.06, bh * 0.075, PI, TAU, 0.0, 5.0, mar);
            arc_stroke(w, c.p(0.895, 0.60), bw * 0.06, bh * 0.075, PI, TAU, 0.0, 1.8, gold);
            star_poly(w, c.p(0.895, 0.515), 7.0, 3.2, 8, -secs * 0.2, gold);

            // 3. Lautan awan putih-emas super empuk melintas satu arah mulus
            let cl_gold = hsla(0.11, 0.55, if dark { 0.82 } else { 0.94 }, if dark { 0.36 } else { 0.22 } * k);
            let cl_white = hsla(0.13, 0.25, if dark { 0.92 } else { 0.98 }, if dark { 0.42 } else { 0.22 } * k);
            for (i, (cx, cy, rx, ry, spd)) in [
                (0.06f32, 0.91f32, 0.14f32, 0.062f32, 0.0032f32),
                (0.20, 0.94, 0.15, 0.056, 0.0026),
                (0.36, 0.96, 0.15, 0.050, 0.0030),
                (0.52, 0.97, 0.16, 0.048, 0.0024),
                (0.68, 0.95, 0.15, 0.052, 0.0028),
                (0.82, 0.93, 0.15, 0.058, 0.0034),
                (0.95, 0.90, 0.14, 0.064, 0.0030),
                (0.44, 0.99, 0.20, 0.046, 0.0022),
            ]
            .into_iter()
            .enumerate()
            {
                c.cloud_drift(w, cx, cy, spd, bw * rx, bh * ry, if i % 2 == 0 { cl_white } else { cl_gold });
            }

            // 4. 5 burung putih/pegasus kecil melayang jauh & kilau emas naik
            let wing_col = hsla(0.12, 0.3, if dark { 0.96 } else { 0.42 }, 0.62 * k);
            for i in 0..5u32 {
                let fx = ((0.1 + i as f32 * 0.21 + secs * (0.016 + (i % 2) as f32 * 0.005)) % 1.12) - 0.06;
                let fy = 0.10 + (i % 3) as f32 * 0.042 + 0.009 * (secs * 0.9 + i as f32).sin();
                c.bird(w, fx, fy, 6.5 + (i % 2) as f32 * 2.2, 0.28 + 0.34 * (secs * 3.5 + i as f32 * 1.4).sin(), wing_col);
            }
            c.rising(w, 28, 0.03, 0.045, 1.0, 1.8, hsla(0.12, 0.95, 0.78, 0.65 * k), 755);
        }

        Scene::MushroomVillage => {
            // 1. Hutan senja ungu-toska dengan bintang samar & dasar lumut
            c.sky(w, hsla(0.74, 0.52, if dark { 0.16 } else { 0.5 }, if dark { 0.3 } else { 0.18 } * k), 0.74);
            c.ground(w, hsla(0.46, 0.48, if dark { 0.16 } else { 0.44 }, if dark { 0.32 } else { 0.18 } * k), 0.26);
            c.stars_rich(w, 42, 0.44, 0.42, 760);
            c.hill(w, 0.08, 0.24, 0.11, hsla(0.46, 0.45, if dark { 0.18 } else { 0.42 }, if dark { 0.45 } else { 0.18 } * k));
            c.hill(w, 0.92, 0.24, 0.11, hsla(0.46, 0.45, if dark { 0.18 } else { 0.42 }, if dark { 0.45 } else { 0.18 } * k));

            // 2. 4 rumah jamur raksasa ajaib (2 kiri, 2 kanan) lengkap topi berbintik, pintu bundar, jendela hangat & cerobong asap
            let stem_col = hsla(0.1, 0.34, if dark { 0.76 } else { 0.62 }, if dark { 0.68 } else { 0.22 } * k);
            let stem_sh = hsla(0.09, 0.32, if dark { 0.54 } else { 0.46 }, if dark { 0.7 } else { 0.22 } * k);
            let door_col = hsla(0.07, 0.52, if dark { 0.3 } else { 0.36 }, if dark { 0.8 } else { 0.24 } * k);
            let win_col = hsla(0.12, 0.95, 0.74, 0.85 * k);
            let smoke_col = hsla(0.72, 0.25, if dark { 0.84 } else { 0.6 }, 0.28 * k);
            let houses = [
                (0.065f32, 0.95f32, 0.062f32, 0.20f32, 0.98f32, 0.008f32), // merah kiri besar
                (0.175, 0.96, 0.044, 0.135, 0.57, -0.006),                  // biru kiri sedang
                (0.83, 0.96, 0.046, 0.14, 0.58, 0.006),                     // biru kanan sedang
                (0.935, 0.95, 0.064, 0.21, 0.99, -0.008),                   // merah kanan besar
            ];
            for (idx, (mx, by, rx, hgt, cap_h, lean)) in houses.into_iter().enumerate() {
                let top_y = by - hgt;
                let cap_col = hsla(cap_h, 0.72, if dark { 0.46 } else { 0.48 }, if dark { 0.8 } else { 0.22 } * k);
                let cap_hi = hsla(cap_h, 0.78, if dark { 0.62 } else { 0.6 }, if dark { 0.68 } else { 0.2 } * k);
                let gill = hsla(0.1, 0.3, if dark { 0.42 } else { 0.42 }, if dark { 0.68 } else { 0.22 } * k);
                // Cerobong kecil & kepulan asap tipis di sisi topi
                let ch_x = mx + rx * 0.48;
                let ch_y = top_y - hgt * 0.16;
                w.paint_quad(fill(Bounds::new(c.p(ch_x - 0.006, ch_y), size(px(bw * 0.012), px(bh * 0.036))), stem_sh));
                c.smoke_plume(w, ch_x, ch_y - 0.004, 0.015, 0.11, 5, smoke_col, 0.18, 762 + idx as u32 * 5);
                // Batang krem melengkung
                poly(
                    w,
                    &[
                        c.p(mx - rx * 0.52, by),
                        c.p(mx - rx * 0.36 + lean, top_y + hgt * 0.18),
                        c.p(mx + rx * 0.36 + lean, top_y + hgt * 0.18),
                        c.p(mx + rx * 0.54, by),
                    ],
                    hgrad(stem_col, stem_sh),
                );
                // Pintu kayu bundar & jendela bulat bercahaya hangat
                ellipse(w, c.p(mx - rx * 0.12, by - hgt * 0.18), bw * rx * 0.2, bh * hgt * 0.18, door_col);
                let wp = c.p(mx + rx * 0.2, by - hgt * 0.36);
                c.glow(w, wp, m * 0.032, Hsla { a: 0.36 * k, ..win_col });
                dot(w, wp, m * 0.011, win_col);
                // Insang bawah topi & kubah topi jamur lebar
                ellipse(w, c.p(mx + lean, top_y + hgt * 0.18), bw * rx * 0.96, bh * hgt * 0.14, gill);
                let mut cap_pts = Vec::with_capacity(20);
                for s in 0..=16 {
                    let a = PI + PI * s as f32 / 16.0;
                    cap_pts.push(c.p(mx + lean + a.cos() * rx * 1.12, top_y + hgt * 0.2 + a.sin() * hgt * 0.44));
                }
                poly(w, &cap_pts, vgrad(cap_hi, cap_col));
                // Bintik putih bulat di atas topi
                let spot = hsla(0.12, 0.25, 0.96, if dark { 0.72 } else { 0.26 } * k);
                for (ox, oy, sr) in [(-0.48f32, -0.14f32, 0.14f32), (0.04, -0.26, 0.16), (0.46, -0.12, 0.13), (-0.18, -0.04, 0.1)] {
                    dot(w, c.p(mx + lean + rx * ox, top_y + hgt * (0.2 + oy)), bw * rx * sr, spot);
                }
            }

            // 3. Pakis raksasa, jamur mini berpijar toska & 26 kunang-kunang/spora bercahaya naik
            let fern_c = hsla(0.46, 0.56, if dark { 0.36 } else { 0.38 }, if dark { 0.62 } else { 0.22 } * k);
            c.fern(w, 0.01, 0.99, 1.0, 0.13, fern_c, 0.5);
            c.fern(w, 0.99, 0.99, -1.0, 0.13, fern_c, 2.1);
            let glow_m = hsla(0.49, 0.92, if dark { 0.68 } else { 0.5 }, 0.75 * k);
            for (gx, gy, sz) in [(0.125f32, 0.97f32, 6.0f32), (0.22, 0.98, 4.5), (0.785, 0.98, 4.8), (0.88, 0.97, 6.2)] {
                let pt = c.p(gx, gy - 0.022);
                c.glow(w, pt, sz * 3.0, Hsla { a: 0.32 * k, ..glow_m });
                w.paint_quad(fill(Bounds::new(c.p(gx - 0.002, gy - 0.022), size(px(2.5), px(bh * 0.022))), stem_col));
                ellipse(w, pt, sz, sz * 0.55, glow_m);
            }
            c.fireflies(w, 16, 0.22, 0.88, hsla(0.48, 0.9, 0.72, 0.75 * k), 768);
            c.rising(w, 14, 0.025, 0.04, 1.0, 1.7, hsla(0.14, 0.92, 0.76, 0.68 * k), 769);
        }

        Scene::EnchantedLibrary => {
            // 1. Suasana perpustakaan magis ungu-emas
            c.sky(w, hsla(0.75, 0.54, if dark { 0.14 } else { 0.48 }, if dark { 0.32 } else { 0.18 } * k), 0.72);
            c.ground(w, hsla(0.09, 0.62, if dark { 0.22 } else { 0.54 }, if dark { 0.3 } else { 0.18 } * k), 0.32);

            // 2. 2 rak buku raksasa menjulang dari bawah hingga atas di tepi kiri & kanan
            let wood = hsla(0.07, 0.46, if dark { 0.2 } else { 0.38 }, if dark { 0.82 } else { 0.22 } * k);
            let wood_hi = hsla(0.09, 0.48, if dark { 0.32 } else { 0.48 }, if dark { 0.78 } else { 0.22 } * k);
            let book_hues = [0.98f32, 0.38, 0.62, 0.11, 0.78, 0.05];
            for &(sx, sw) in &[(0.0f32, 0.17f32), (0.83, 0.17)] {
                w.paint_quad(fill(Bounds::new(c.p(sx, 0.0), size(px(bw * sw), px(bh))), hgrad(wood, wood_hi)));
                for row in 0..8u32 {
                    let ry = 0.09 + row as f32 * 0.118;
                    // Papan rak kayu
                    w.paint_quad(fill(Bounds::new(c.p(sx, ry), size(px(bw * sw), px(5.0))), wood_hi));
                    // Deretan buku berwarna klasik di atas papan
                    let mut bx = sx + 0.008;
                    let mut bi = row * 19 + if sx > 0.5 { 500 } else { 100 };
                    while bx < sx + sw - 0.018 {
                        let bw_f = 0.011 + rnd(bi, 771) * 0.01;
                        let bh_f = 0.058 + rnd(bi, 772) * 0.036;
                        let hue = book_hues[(bi as usize) % book_hues.len()];
                        let bcol = hsla(hue, 0.58, if dark { 0.38 + rnd(bi, 773) * 0.16 } else { 0.46 }, if dark { 0.76 } else { 0.22 } * k);
                        w.paint_quad(fill(Bounds::new(c.p(bx, ry - bh_f), size(px(bw * bw_f), px(bh * bh_f))), bcol).corner_radii(px(1.0)));
                        // Garis emas tipis di punggung buku
                        if bi % 3 == 0 {
                            w.paint_quad(fill(Bounds::new(c.p(bx + 0.001, ry - bh_f * 0.75), size(px(bw * (bw_f - 0.002)), px(1.5))), hsla(0.12, 0.85, 0.68, 0.52 * k)));
                        }
                        bx += bw_f + 0.002;
                        bi += 1;
                    }
                }
            }

            // 3. Bola energi galaksi mini berputar di sudut kanan atas
            let gc = c.p(0.79, 0.16);
            let gr = m * 0.044;
            c.glow(w, gc, gr * 2.4, hsla(0.76, 0.85, if dark { 0.58 } else { 0.52 }, 0.28 * k));
            arc_stroke(w, gc, gr * 1.15, gr * 0.42, secs * 0.7, secs * 0.7 + PI * 1.65, -0.35, 1.8, hsla(0.54, 0.9, 0.78, 0.62 * k));
            arc_stroke(w, gc, gr * 0.82, gr * 0.3, -secs * 1.0, -secs * 1.0 + PI * 1.5, 0.35, 1.4, hsla(0.84, 0.88, 0.76, 0.58 * k));
            star_poly(w, gc, gr * 0.35, gr * 0.14, 4, secs * 0.5, hsla(0.13, 0.92, 0.88, 0.85 * k));

            // 4. 6 buku terbuka mengepakkan sayap halamannya terbang perlahan di sepertiga atas & tepi
            let page_col = hsla(0.11, 0.38, if dark { 0.9 } else { 0.55 }, if dark { 0.72 } else { 0.28 } * k);
            let cover_col = hsla(0.77, 0.62, if dark { 0.46 } else { 0.42 }, if dark { 0.75 } else { 0.28 } * k);
            for (i, (bx0, by0, sc)) in [
                (0.24f32, 0.12f32, 1.0f32),
                (0.42, 0.08, 0.85),
                (0.61, 0.13, 0.95),
                (0.20, 0.32, 0.82),
                (0.79, 0.38, 0.88),
                (0.21, 0.62, 0.8),
            ]
            .into_iter()
            .enumerate()
            {
                let fx = bx0 + 0.025 * (secs * 0.45 + i as f32 * 1.3).sin();
                let fy = by0 + 0.016 * (secs * 0.85 + i as f32 * 1.9).cos();
                let fl = (secs * 3.0 + i as f32 * 1.4).sin() * 6.5 * sc;
                let pt = c.p(fx, fy);
                let w_s = 13.0 * sc;
                let mut bpb = PathBuilder::stroke(px(2.4 * sc));
                bpb.move_to(point(pt.x - px(w_s), pt.y - px(fl)));
                bpb.curve_to(pt, point(pt.x - px(w_s * 0.5), pt.y - px(6.0 * sc + fl * 0.5)));
                bpb.curve_to(point(pt.x + px(w_s), pt.y - px(fl)), point(pt.x + px(w_s * 0.5), pt.y - px(6.0 * sc + fl * 0.5)));
                if let Ok(path) = bpb.build() {
                    w.paint_path(path, cover_col);
                }
                let mut ppb = PathBuilder::stroke(px(1.5 * sc));
                ppb.move_to(point(pt.x - px(w_s * 0.88), pt.y - px(fl + 2.0)));
                ppb.curve_to(point(pt.x, pt.y - px(1.5)), point(pt.x - px(w_s * 0.45), pt.y - px(7.5 * sc + fl * 0.5)));
                ppb.curve_to(point(pt.x + px(w_s * 0.88), pt.y - px(fl + 2.0)), point(pt.x + px(w_s * 0.45), pt.y - px(7.5 * sc + fl * 0.5)));
                if let Ok(path) = ppb.build() {
                    w.paint_path(path, page_col);
                }
            }

            // 5. 10 lilin melayang menyala hangat & debu sihir emas-ungu naik
            let wax = hsla(0.11, 0.25, if dark { 0.88 } else { 0.6 }, if dark { 0.65 } else { 0.28 } * k);
            let flame = hsla(0.11, 0.96, 0.72, 0.82 * k);
            for (i, (cx, cy)) in [
                (0.19f32, 0.19f32), (0.31, 0.16), (0.50, 0.12), (0.69, 0.18), (0.81, 0.27),
                (0.18, 0.48), (0.81, 0.54), (0.20, 0.77), (0.80, 0.76), (0.14, 0.88),
            ]
            .into_iter()
            .enumerate()
            {
                let bob = 0.01 * (secs * 1.1 + i as f32 * 0.9).sin();
                let pt = c.p(cx, cy + bob);
                let flk = 0.82 + 0.18 * (secs * 5.0 + i as f32 * 2.1).sin();
                c.glow(w, point(pt.x, pt.y - px(7.0)), 14.0 * flk, Hsla { a: 0.34 * flk * k, ..flame });
                w.paint_quad(fill(Bounds::new(point(pt.x - px(2.0), pt.y), size(px(4.0), px(13.0))), wax).corner_radii(px(1.0)));
                ellipse(w, point(pt.x, pt.y - px(5.0)), 2.2 * flk, 4.4 * flk, flame);
            }
            c.rising(w, 24, 0.025, 0.04, 1.0, 1.6, hsla(0.12, 0.92, 0.76, 0.62 * k), 776);
            c.rising(w, 16, 0.02, 0.035, 1.0, 1.5, hsla(0.78, 0.85, 0.74, 0.52 * k), 777);
        }

        Scene::AlchemistTower => {
            // 1. Dinding batu menara hangat dengan garis batu samar di tepi
            c.sky(w, hsla(0.08, 0.34, if dark { 0.16 } else { 0.52 }, if dark { 0.3 } else { 0.18 } * k), 0.75);
            c.ground(w, hsla(0.07, 0.42, if dark { 0.18 } else { 0.46 }, if dark { 0.32 } else { 0.18 } * k), 0.3);
            let stone = hsla(0.09, 0.22, if dark { 0.34 } else { 0.46 }, if dark { 0.2 } else { 0.12 } * k);
            let mut spb = PathBuilder::stroke(px(1.0));
            for row in 0..8 {
                let y = 0.1 + row as f32 * 0.11;
                spb.move_to(c.p(0.0, y));
                spb.line_to(c.p(0.18, y));
                spb.move_to(c.p(0.82, y));
                spb.line_to(c.p(1.0, y));
            }
            if let Ok(path) = spb.build() {
                w.paint_path(path, stone);
            }

            // 2. Jendela lengkung batu di kanan atas memperlihatkan bulan sabit & bintang
            let win_top = hsla(0.66, 0.58, if dark { 0.14 } else { 0.38 }, if dark { 0.85 } else { 0.22 } * k);
            let win_bot = hsla(0.71, 0.52, if dark { 0.24 } else { 0.5 }, if dark { 0.82 } else { 0.2 } * k);
            let frame = hsla(0.09, 0.24, if dark { 0.44 } else { 0.42 }, if dark { 0.78 } else { 0.28 } * k);
            c.arch_window(w, 0.81, 0.08, 0.135, 0.28, win_top, win_bot, frame);
            c.crescent(w, 0.88, 0.16, m * 0.024, hsla(0.13, 0.72, 0.86, 0.82 * k));
            for (sx, sy) in [(0.845f32, 0.14f32), (0.855, 0.21), (0.91, 0.22), (0.84, 0.28)] {
                dot(w, c.p(sx, sy), 1.3, hsla(0.14, 0.4, 0.95, 0.72 * k));
            }

            // 3. Lingkaran alkimia geometris tipis (arc_stroke + star_poly 6 sudut) samar di dinding kiri atas
            let ac = c.p(0.105, 0.22);
            let ar = m * 0.085;
            let alch_col = hsla(0.12, 0.82, if dark { 0.7 } else { 0.48 }, (0.28 + 0.12 * (secs * 0.8).sin()) * k);
            arc_stroke(w, ac, ar, ar, 0.0, TAU, 0.0, 1.5, alch_col);
            arc_stroke(w, ac, ar * 0.82, ar * 0.82, secs * 0.15, secs * 0.15 + PI * 1.75, 0.0, 1.1, alch_col);
            star_poly(w, ac, ar * 0.78, ar * 0.45, 6, secs * 0.08, Hsla { a: alch_col.a * 0.3, ..alch_col });
            // Garis geometris dalam lingkaran alkimia
            let mut apb = PathBuilder::stroke(px(1.0));
            for i in 0..6 {
                let a1 = secs * 0.08 + i as f32 * TAU / 6.0;
                let a2 = secs * 0.08 + ((i + 2) % 6) as f32 * TAU / 6.0;
                apb.move_to(rot_pt(ac, ar * 0.78, 0.0, a1));
                apb.line_to(rot_pt(ac, ar * 0.78, 0.0, a2));
            }
            if let Ok(path) = apb.build() {
                w.paint_path(path, alch_col);
            }

            // 4. Rak kayu kiri penuh 8 botol ramuan warna-warni berkilau (zamrud, ungu, rubi, emas, dll.)
            let shelf = hsla(0.08, 0.45, if dark { 0.28 } else { 0.38 }, if dark { 0.82 } else { 0.26 } * k);
            let cork = hsla(0.09, 0.4, if dark { 0.56 } else { 0.46 }, if dark { 0.78 } else { 0.28 } * k);
            let potions = [
                (0.045f32, 0.54f32, 0.39f32, 0u32), // zamrud
                (0.085, 0.54, 0.78, 1),             // ungu
                (0.125, 0.54, 0.98, 2),             // rubi
                (0.165, 0.54, 0.12, 0),             // emas
                (0.048, 0.73, 0.52, 1),             // cyan
                (0.09, 0.73, 0.88, 0),              // magenta
                (0.132, 0.73, 0.07, 2),             // amber
                (0.172, 0.73, 0.62, 1),             // safir
            ];
            for &sy in &[0.54f32, 0.73f32] {
                w.paint_quad(fill(Bounds::new(c.p(0.015, sy), size(px(bw * 0.185), px(5.5))), shelf).corner_radii(px(2.0)));
            }
            for (i, (px_f, sy, hue, shape)) in potions.into_iter().enumerate() {
                let tw = 0.78 + 0.22 * (secs * 1.4 + i as f32 * 0.9).sin();
                let pcol = hsla(hue, 0.88, if dark { 0.58 } else { 0.48 }, 0.78 * tw * k);
                let base = c.p(px_f, sy);
                let body_top_y = match shape {
                    0 => {
                        let r = 9.0f32;
                        let cy = base.y - px(r - 0.5);
                        let bc = point(base.x, cy);
                        c.glow(w, bc, 14.0, Hsla { a: 0.32 * tw * k, ..pcol });
                        dot(w, bc, r, pcol);
                        cy - px(r - 1.5)
                    }
                    1 => {
                        let h = (bh * 0.048).clamp(16.0, 28.0);
                        let hw = (bw * 0.013).clamp(8.0, 14.0);
                        let top_y = base.y - px(h);
                        c.glow(w, point(base.x, base.y - px(h * 0.45)), 14.0, Hsla { a: 0.32 * tw * k, ..pcol });
                        poly(w, &[point(base.x, top_y), point(base.x - px(hw), base.y + px(0.5)), point(base.x + px(hw), base.y + px(0.5))], pcol);
                        top_y + px(2.0)
                    }
                    _ => {
                        let h = (bh * 0.046).clamp(16.0, 26.0);
                        let rw = (bw * 0.017).clamp(11.0, 18.0);
                        let top_y = base.y - px(h);
                        c.glow(w, point(base.x, base.y - px(h * 0.5)), 14.0, Hsla { a: 0.32 * tw * k, ..pcol });
                        w.paint_quad(fill(Bounds::new(point(base.x - px(rw * 0.5), top_y), size(px(rw), px(h + 0.5))), pcol).corner_radii(px(3.5)));
                        top_y + px(1.0)
                    }
                };
                // Leher botol & sumbat gabus menempel pas di puncak tiap labu (koordinat piksel)
                let neck_h = 6.5f32;
                w.paint_quad(fill(Bounds::new(point(base.x - px(2.5), body_top_y - px(neck_h)), size(px(5.0), px(neck_h + 1.0))), hsla(0.55, 0.2, 0.9, 0.46 * k)));
                w.paint_quad(fill(Bounds::new(point(base.x - px(3.0), body_top_y - px(neck_h + 4.0)), size(px(6.0), px(4.5))), cork).corner_radii(px(1.0)));
            }

            // 5. Kuali besi hitam di kanan bawah mengepulkan asap sihir warna-warni + percik
            let cc = c.p(0.88, 0.89);
            let iron = hsla(0.65, 0.14, if dark { 0.14 } else { 0.26 }, if dark { 0.88 } else { 0.28 } * k);
            // Bara api hangat di bawah kuali
            c.glow_ellipse(w, c.p(0.88, 0.96), bw * 0.055, bh * 0.025, hsla(0.05, 0.95, 0.56, 0.38 * k));
            // Kepulan asap sihir ungu & cyan
            c.smoke_plume(w, 0.875, 0.81, -0.018, 0.26, 7, hsla(0.78, 0.85, if dark { 0.62 } else { 0.54 }, 0.32 * k), 0.22, 781);
            c.smoke_plume(w, 0.888, 0.82, 0.014, 0.24, 6, hsla(0.51, 0.88, if dark { 0.64 } else { 0.52 }, 0.28 * k), 0.26, 782);
            // Badan kuali & bibir atas + cairan bercahaya
            ellipse(w, cc, bw * 0.052, bh * 0.068, iron);
            ellipse(w, c.p(0.88, 0.835), bw * 0.044, bh * 0.014, hsla(0.5, 0.92, 0.68, 0.72 * k));
            arc_stroke(w, c.p(0.88, 0.835), bw * 0.048, bh * 0.016, 0.0, TAU, 0.0, 3.0, iron);
            // Percik sihir naik dari kuali
            for i in 0..10u32 {
                let ph = (secs * 0.42 + i as f32 * 0.1) % 1.0;
                let sx = 0.88 + (rnd(i, 785) - 0.5) * 0.065 + 0.01 * (secs * 2.0 + i as f32).sin();
                let sy = 0.82 - ph * 0.26;
                let col = hsla(if i % 2 == 0 { 0.5 } else { 0.82 }, 0.95, 0.74, (1.0 - ph) * 0.75 * k);
                dot(w, c.p(sx, sy), 1.8, col);
            }
        }

        Scene::SkyShip => {
            // 1. Langit senja keemasan-biru di atas lautan awan berlapis
            c.sky(w, hsla(0.6, 0.58, if dark { 0.22 } else { 0.56 }, if dark { 0.3 } else { 0.18 } * k), 0.66);
            c.ground(w, hsla(0.08, 0.82, if dark { 0.48 } else { 0.72 }, if dark { 0.28 } else { 0.18 } * k), 0.42);
            c.sun_orb(w, 0.16, 0.18, m * 0.045, hsla(0.1, 0.92, if dark { 0.74 } else { 0.64 }, if dark { 0.62 } else { 0.45 } * k));
            let cl_hi = hsla(0.09, 0.62, if dark { 0.76 } else { 0.92 }, if dark { 0.34 } else { 0.22 } * k);
            let cl_lo = hsla(0.64, 0.38, if dark { 0.48 } else { 0.82 }, if dark { 0.3 } else { 0.2 } * k);
            for (i, (cx, cy, rx, ry, spd)) in [
                (0.12f32, 0.93f32, 0.16f32, 0.058f32, 0.0036f32),
                (0.34, 0.96, 0.18, 0.052, 0.0028),
                (0.58, 0.97, 0.18, 0.050, 0.0032),
                (0.82, 0.94, 0.16, 0.058, 0.0030),
                (0.95, 0.90, 0.14, 0.062, 0.0038),
            ]
            .into_iter()
            .enumerate()
            {
                c.cloud_drift(w, cx, cy, spd, bw * rx, bh * ry, if i % 2 == 0 { cl_hi } else { cl_lo });
            }

            // 2. Pulau awan / mercusuar langit mungil di kiri bawah
            let lh_y = 0.77 + 0.008 * (secs * 0.7).sin();
            c.fluffy_cloud(w, 0.105, lh_y + 0.06, bw * 0.085, bh * 0.036, cl_hi);
            let rock = hsla(0.07, 0.28, if dark { 0.3 } else { 0.46 }, if dark { 0.76 } else { 0.22 } * k);
            poly(w, &[c.p(0.062, lh_y + 0.04), c.p(0.148, lh_y + 0.04), c.p(0.105, lh_y + 0.11)], rock);
            let tower_c = hsla(0.1, 0.25, if dark { 0.84 } else { 0.56 }, if dark { 0.74 } else { 0.24 } * k);
            let red_c = hsla(0.99, 0.72, if dark { 0.52 } else { 0.48 }, if dark { 0.78 } else { 0.24 } * k);
            poly(w, &[c.p(0.092, lh_y + 0.04), c.p(0.097, lh_y - 0.045), c.p(0.113, lh_y - 0.045), c.p(0.118, lh_y + 0.04)], tower_c);
            poly(w, &[c.p(0.093, lh_y - 0.045), c.p(0.105, lh_y - 0.068), c.p(0.117, lh_y - 0.045)], red_c);
            let beam_p = 0.55 + 0.45 * (secs * 1.2).sin();
            let lamp = c.p(0.105, lh_y - 0.048);
            c.glow(w, lamp, 18.0, hsla(0.12, 0.95, 0.8, 0.42 * beam_p * k));
            poly(w, &[lamp, c.p(0.24, lh_y - 0.09), c.p(0.24, lh_y - 0.01)], hgrad(hsla(0.12, 0.9, 0.82, 0.16 * beam_p * k), clear(hsla(0.12, 0.9, 0.82, 0.0))));

            // 3. Kapal udara fantasi rinci di kanan atas mengayun lembut
            let sx = 0.835 + 0.012 * (secs * 0.4).sin();
            let sy = 0.22 + 0.015 * (secs * 0.75).cos();
            let sc = c.p(sx, sy);
            let rx = m * 0.11;
            let ry = m * 0.048;
            let cream = hsla(0.1, 0.42, if dark { 0.86 } else { 0.62 }, if dark { 0.78 } else { 0.24 } * k);
            let crimson = hsla(0.99, 0.74, if dark { 0.48 } else { 0.48 }, if dark { 0.76 } else { 0.24 } * k);
            let wood = hsla(0.07, 0.52, if dark { 0.34 } else { 0.4 }, if dark { 0.84 } else { 0.26 } * k);
            let rope = hsla(0.1, 0.32, if dark { 0.68 } else { 0.44 }, if dark { 0.52 } else { 0.22 } * k);
            // Sirip ekor zeppelin
            poly(w, &[point(sc.x + px(rx * 0.62), sc.y - px(ry * 0.62)), point(sc.x + px(rx * 1.08), sc.y - px(ry * 1.15)), point(sc.x + px(rx * 0.98), sc.y - px(ry * 0.1))], crimson);
            poly(w, &[point(sc.x + px(rx * 0.68), sc.y + px(ry * 0.55)), point(sc.x + px(rx * 1.05), sc.y + px(ry * 0.98)), point(sc.x + px(rx * 0.95), sc.y + px(ry * 0.1))], crimson);
            // Balon zeppelin besar bergaris kain krem-merah
            ellipse(w, sc, rx, ry, vgrad(cream, Hsla { l: (cream.l * 0.78).clamp(0.15, 0.9), ..cream }));
            ellipse(w, sc, rx * 0.98, ry * 0.42, crimson);
            ellipse(w, sc, rx * 0.92, ry * 0.14, cream);
            // Jaringan tali penggantung ke lambung kayu (1 PathBuilder)
            let hull_y = sc.y + px(ry * 1.75);
            let mut rpb = PathBuilder::stroke(px(1.1));
            for ox in [-0.55f32, -0.25, 0.05, 0.35, 0.6] {
                rpb.move_to(point(sc.x + px(rx * ox), sc.y + px(ry * 0.82)));
                rpb.line_to(point(sc.x + px(rx * ox * 0.72), hull_y - px(ry * 0.15)));
            }
            if let Ok(path) = rpb.build() {
                w.paint_path(path, rope);
            }
            // 2 layar samping mengembang
            let sw_sail = 3.5 * (secs * 1.6).sin();
            poly(w, &[point(sc.x - px(rx * 0.35), hull_y - px(ry * 0.1)), point(sc.x - px(rx * 0.68), hull_y + px(ry * 0.12 + sw_sail)), point(sc.x - px(rx * 0.2), hull_y + px(ry * 0.25))], cream);
            poly(w, &[point(sc.x + px(rx * 0.2), hull_y - px(ry * 0.1)), point(sc.x + px(rx * 0.58), hull_y + px(ry * 0.12 - sw_sail)), point(sc.x + px(rx * 0.12), hull_y + px(ry * 0.28))], cream);
            // Lambung perahu kayu berjendela hangat
            poly(
                w,
                &[
                    point(sc.x - px(rx * 0.64), hull_y - px(ry * 0.14)),
                    point(sc.x + px(rx * 0.56), hull_y - px(ry * 0.14)),
                    point(sc.x + px(rx * 0.4), hull_y + px(ry * 0.44)),
                    point(sc.x - px(rx * 0.42), hull_y + px(ry * 0.44)),
                ],
                vgrad(wood, Hsla { l: (wood.l * 0.72).clamp(0.1, 0.8), ..wood }),
            );
            for j in -2..=2 {
                let pt = point(sc.x + px(j as f32 * rx * 0.16), hull_y + px(ry * 0.12));
                dot(w, pt, 2.3, hsla(0.12, 0.95, 0.76, 0.85 * k));
            }
            // Baling-baling belakang berputar pelan
            let prop_c = point(sc.x + px(rx * 0.62), hull_y + px(ry * 0.12));
            let pa = secs * 4.5;
            let mut ppb = PathBuilder::stroke(px(2.0));
            for b in 0..3 {
                let a = pa + b as f32 * TAU / 3.0;
                ppb.move_to(prop_c);
                ppb.line_to(point(prop_c.x + px(a.cos() * 4.5), prop_c.y + px(a.sin() * 11.0)));
            }
            if let Ok(path) = ppb.build() {
                w.paint_path(path, cream);
            }

            // 4. Burung terbang & debu emas
            let bcol = hsla(0.08, 0.35, if dark { 0.88 } else { 0.34 }, 0.52 * k);
            for i in 0..4u32 {
                let fx = ((0.08 + i as f32 * 0.17 + secs * 0.018) % 1.08) - 0.04;
                let fy = 0.12 + (i % 2) as f32 * 0.05;
                c.bird(w, fx, fy, 6.0, 0.25 + 0.3 * (secs * 3.6 + i as f32).sin(), bcol);
            }
            c.rising(w, 22, 0.025, 0.035, 1.0, 1.5, hsla(0.11, 0.92, 0.78, 0.58 * k), 791);
        }

        Scene::FairyGlade => {
            // 1. Malam hutan peri lembut + kolam cermin di bawah
            c.sky(w, hsla(0.72, 0.55, if dark { 0.14 } else { 0.5 }, if dark { 0.3 } else { 0.18 } * k), 0.72);
            c.ground(w, hsla(0.56, 0.55, if dark { 0.16 } else { 0.46 }, if dark { 0.34 } else { 0.18 } * k), 0.22);
            c.stars_rich(w, 40, 0.38, 0.44, 800);
            c.water_shimmer(w, 0.14, 0.86, 0.98, 0.11, 7, hsla(0.88, 0.8, 0.75, 0.32 * k), 801);
            c.water_shimmer(w, 0.86, 0.86, 0.98, 0.11, 7, hsla(0.51, 0.85, 0.74, 0.32 * k), 802);

            // 2. Puluhan ranting pohon willow berdaun menjuntai melambai dari tepi kiri atas & kanan atas
            let vine_col = hsla(0.45, 0.46, if dark { 0.38 } else { 0.4 }, if dark { 0.54 } else { 0.22 } * k);
            let leaf_col = hsla(0.47, 0.56, if dark { 0.54 } else { 0.46 }, if dark { 0.46 } else { 0.2 } * k);
            let mut vpb = PathBuilder::stroke(px(1.5));
            for i in 0..16u32 {
                let left = i < 8;
                let idx = (i % 8) as f32;
                let fx = if left { 0.015 + idx * 0.028 } else { 0.985 - idx * 0.028 };
                let len = 0.22 + (1.0 - idx / 8.0) * 0.24 + rnd(i, 804) * 0.08;
                let sw = 0.014 * (secs * 0.75 + i as f32 * 0.7).sin();
                vpb.move_to(c.p(fx, 0.0));
                vpb.curve_to(c.p(fx + sw, len), c.p(fx - sw * 0.4, len * 0.55));
                // Daun willow kecil berpasangan sepanjang ranting
                for k_i in 1..=5 {
                    let t = k_i as f32 / 6.0;
                    let lx = fx + sw * t * t;
                    let ly = len * t;
                    rot_ellipse(w, c.p(lx, ly), 4.6, 1.7, if k_i % 2 == 0 { 0.7 } else { -0.7 }, leaf_col);
                }
            }
            if let Ok(path) = vpb.build() {
                w.paint_path(path, vine_col);
            }

            // 3. Bunga terompet bercahaya neon lembut (merah muda, cyan, lavender) di sudut kiri & kanan bawah
            let flowers = [
                (0.055f32, 0.80f32, 0.91f32, 0.28f32),
                (0.125, 0.84, 0.51, 0.45),
                (0.185, 0.88, 0.78, 0.58),
                (0.815, 0.88, 0.78, -0.58),
                (0.875, 0.84, 0.51, -0.45),
                (0.945, 0.80, 0.91, -0.28),
            ];
            let stem = hsla(0.42, 0.52, if dark { 0.34 } else { 0.38 }, if dark { 0.62 } else { 0.24 } * k);
            let mut st_pb = PathBuilder::stroke(px(2.4));
            for (i, (fx, fy, hue, tilt)) in flowers.into_iter().enumerate() {
                let sw = 0.006 * (secs * 0.9 + i as f32).sin();
                let head = c.p(fx + sw, fy);
                st_pb.move_to(c.p(fx - tilt * 0.03, 1.0));
                st_pb.curve_to(head, c.p(fx - tilt * 0.01, (fy + 1.0) * 0.5));
                let fcol = hsla(hue, 0.88, if dark { 0.68 } else { 0.56 }, 0.74 * k);
                c.glow(w, head, 22.0, Hsla { a: 0.34 * k, ..fcol });
                // Kelopak terompet melengkung
                poly(
                    w,
                    &[
                        rot_pt(head, 0.0, 5.0, tilt),
                        rot_pt(head, -13.0, -10.0, tilt),
                        rot_pt(head, 0.0, -14.0, tilt),
                        rot_pt(head, 13.0, -10.0, tilt),
                    ],
                    vgrad(Hsla { l: (fcol.l + 0.14).min(0.95), ..fcol }, fcol),
                );
                dot(w, rot_pt(head, 0.0, -8.0, tilt), 2.4, hsla(0.14, 0.95, 0.88, 0.85 * k));
            }
            if let Ok(path) = st_pb.build() {
                w.paint_path(path, stem);
            }

            // 4. 28 bola cahaya peri pastel menari + 2 kupu-kupu bercahaya
            for i in 0..28u32 {
                let left = i % 2 == 0;
                let base_x = if left { 0.03 + rnd(i, 807) * 0.2 } else { 0.77 + rnd(i, 807) * 0.2 };
                let fx = base_x + 0.02 * (secs * (0.45 + rnd(i, 808) * 0.5) + i as f32).sin();
                let fy = 0.16 + rnd(i, 809) * 0.72 + 0.022 * (secs * 0.6 + i as f32 * 1.5).cos();
                let tw = 0.35 + 0.65 * ((secs * 1.2 + i as f32 * 1.7).sin() * 0.5 + 0.5);
                let hue = [0.91f32, 0.51, 0.78, 0.14][(i as usize) % 4];
                let col = hsla(hue, 0.88, if dark { 0.76 } else { 0.56 }, 0.74 * tw * k);
                let pt = c.p(fx, fy);
                c.glow(w, pt, 10.0, Hsla { a: 0.38 * tw * k, ..col });
                dot(w, pt, 1.9, col);
            }
            for (bx, by, hue, ph) in [(0.14f32, 0.54f32, 0.51f32, 0.4f32), (0.86, 0.50, 0.91, 2.3)] {
                let fx = bx + 0.024 * (secs * 0.6 + ph).sin();
                let fy = by + 0.02 * (secs * 0.9 + ph).cos();
                let col = hsla(hue, 0.92, if dark { 0.78 } else { 0.56 }, 0.78 * k);
                c.glow(w, c.p(fx, fy), 14.0, Hsla { a: 0.32 * k, ..col });
                c.butterfly_small(w, fx, fy, 7.5, ph, col);
            }
        }

        Scene::SamuraiMoon => {
            // 1. Langit malam dramatis Jepang + bulan purnama merah-krem raksasa di kanan atas dengan awan tipis
            c.sky(w, hsla(0.67, 0.52, if dark { 0.12 } else { 0.46 }, if dark { 0.34 } else { 0.18 } * k), 0.78);
            c.ground(w, hsla(0.65, 0.45, if dark { 0.12 } else { 0.42 }, if dark { 0.3 } else { 0.18 } * k), 0.22);
            c.stars_rich(w, 46, 0.48, 0.42, 810);
            let moon_col = hsla(0.05, 0.72, if dark { 0.78 } else { 0.62 }, if dark { 0.85 } else { 0.42 } * k);
            let crater = hsla(0.02, 0.6, if dark { 0.62 } else { 0.48 }, if dark { 0.32 } else { 0.22 } * k);
            c.moon_detailed(w, 0.84, 0.19, m * 0.105, moon_col, crater);
            // Awan tipis gelap melintas mulus satu arah di depan bulan
            let wisp = hsla(0.66, 0.34, if dark { 0.18 } else { 0.44 }, if dark { 0.44 } else { 0.2 } * k);
            c.cloud_drift(w, 0.79, 0.22, 0.0042, bw * 0.11, bh * 0.018, wisp);
            c.cloud_drift(w, 0.89, 0.15, 0.0032, bw * 0.09, bh * 0.015, wisp);

            // 2. Rumpun bambu gelap beruas & pohon pinus bonsai miring di tepi kiri
            let bam = hsla(0.42, 0.32, if dark { 0.14 } else { 0.3 }, if dark { 0.82 } else { 0.24 } * k);
            let bam_node = hsla(0.4, 0.35, if dark { 0.28 } else { 0.42 }, if dark { 0.65 } else { 0.22 } * k);
            let mut bpb = PathBuilder::stroke(px(4.8));
            let mut npb = PathBuilder::stroke(px(1.6));
            for (i, (bx, lean)) in [(0.025f32, 0.022f32), (0.055, -0.012), (0.088, 0.032), (0.118, 0.015)].into_iter().enumerate() {
                let sw = 0.008 * (secs * 0.85 + i as f32).sin();
                bpb.move_to(c.p(bx, 1.0));
                bpb.curve_to(c.p(bx + lean + sw, 0.06 + (i % 2) as f32 * 0.08), c.p(bx + lean * 0.4, 0.55));
                for seg in 1..=6 {
                    let t = seg as f32 / 7.0;
                    let nx = bx + (lean + sw) * t * 0.85;
                    let ny = 1.0 - t * 0.88;
                    npb.move_to(point(c.p(nx, ny).x - px(4.0), c.p(nx, ny).y));
                    npb.line_to(point(c.p(nx, ny).x + px(4.0), c.p(nx, ny).y));
                    if seg >= 3 {
                        rot_ellipse(w, c.p(nx + 0.016, ny - 0.01), 9.0, 2.2, -0.45, bam);
                        rot_ellipse(w, c.p(nx - 0.014, ny - 0.005), 8.0, 2.0, 0.55, bam);
                    }
                }
            }
            if let Ok(path) = bpb.build() {
                w.paint_path(path, bam);
            }
            if let Ok(path) = npb.build() {
                w.paint_path(path, bam_node);
            }
            // Pohon pinus bonsai miring di kiri bawah
            let pine_dark = hsla(0.62, 0.25, if dark { 0.12 } else { 0.28 }, if dark { 0.86 } else { 0.24 } * k);
            let mut tr = PathBuilder::stroke(px(7.5));
            tr.move_to(c.p(0.01, 0.96));
            tr.curve_to(c.p(0.175, 0.72), c.p(0.08, 0.76));
            if let Ok(path) = tr.build() {
                w.paint_path(path, pine_dark);
            }
            for (px_f, py_f, rx, ry) in [(0.11f32, 0.75f32, 0.055f32, 0.018f32), (0.17, 0.70, 0.058, 0.02), (0.14, 0.66, 0.042, 0.015)] {
                ellipse(w, c.p(px_f, py_f), bw * rx, bh * ry, pine_dark);
            }

            // 3. 2 lentera kertas merah bergoyang (kanan tergantung dari cucuran atap/dahan di tepi kanan) & jembatan lengkung
            let lan_body = hsla(0.99, 0.84, if dark { 0.52 } else { 0.48 }, if dark { 0.85 } else { 0.48 } * k);
            let lan_glow = hsla(0.05, 0.95, 0.66, 0.44 * k);
            // Dahan/cucuran atap gelap menjulur dari tepi kanan (1.0, 0.28) sebagai gantungan lentera kanan
            let mut eave = PathBuilder::stroke(px(5.2));
            eave.move_to(c.p(1.0, 0.28));
            eave.curve_to(c.p(0.912, 0.292), c.p(0.955, 0.288));
            eave.move_to(c.p(1.0, 0.305));
            eave.line_to(c.p(0.962, 0.288));
            if let Ok(path) = eave.build() {
                w.paint_path(path, pine_dark);
            }
            c.lantern(w, 0.16, 0.22, 13.0, lan_body, lan_glow, 0.3);
            c.lantern_from(w, 0.94, 0.38, 0.288, 12.0, lan_body, lan_glow, 2.2);
            // Jembatan kayu lengkung taiko-bashi di kanan bawah
            let br_col = hsla(0.98, 0.42, if dark { 0.16 } else { 0.3 }, if dark { 0.86 } else { 0.26 } * k);
            let mut br_pb = PathBuilder::stroke(px(4.5));
            br_pb.move_to(c.p(0.75, 0.96));
            br_pb.curve_to(c.p(1.0, 0.92), c.p(0.88, 0.82));
            br_pb.move_to(c.p(0.75, 0.925));
            br_pb.curve_to(c.p(1.0, 0.885), c.p(0.88, 0.785));
            for p_i in 0..5 {
                let t = p_i as f32 / 4.0;
                let px_f = 0.76 + t * 0.22;
                let py_f = 0.94 - (1.0 - (t * 2.0 - 1.0).powi(2)) * 0.075;
                br_pb.move_to(c.p(px_f, py_f));
                br_pb.line_to(c.p(px_f, py_f - 0.036));
            }
            if let Ok(path) = br_pb.build() {
                w.paint_path(path, br_col);
            }
            c.water_shimmer(w, 0.86, 0.92, 0.99, 0.11, 6, hsla(0.04, 0.82, 0.66, 0.36 * k), 815);

            // 4. 34 kelopak merah/sakura melayang tertiup angin malam
            c.petals(w, 34, hsla(0.96, 0.78, if dark { 0.76 } else { 0.6 }, 0.65 * k), 818);
        }

        Scene::NeonTokyoDrift => {
            // 1. Langit malam biru-ungu + bintang tipis + gedung neon jauh
            c.sky(w, hsla(0.68, 0.62, if dark { 0.13 } else { 0.46 }, if dark { 0.34 } else { 0.18 } * k), 0.72);
            c.ground(w, hsla(0.76, 0.55, if dark { 0.14 } else { 0.44 }, if dark { 0.32 } else { 0.18 } * k), 0.28);
            c.stars(w, 34, 0.34, 0.36, 820);
            c.buildings(
                w,
                hsla(0.69, 0.36, if dark { 0.18 } else { 0.42 }, if dark { 0.64 } else { 0.18 } * k),
                hsla(0.12, 0.85, 0.72, 0.8 * k),
                821,
                true,
            );

            // 2. Jalan layang tol melengkung perspektif di kiri bawah & kanan bawah + tiang lampu jalan berderet
            let deck = hsla(0.67, 0.24, if dark { 0.16 } else { 0.36 }, if dark { 0.86 } else { 0.22 } * k);
            let rail = hsla(0.54, 0.75, if dark { 0.64 } else { 0.48 }, if dark { 0.48 } else { 0.22 } * k);
            let pole_col = hsla(0.65, 0.2, if dark { 0.36 } else { 0.38 }, if dark { 0.72 } else { 0.24 } * k);
            // Dek tol kiri melengkung keluar dari tepi kiri ke sudut bawah
            let mut l_pts = Vec::with_capacity(24);
            for s in 0..=10 {
                let t = s as f32 / 10.0;
                l_pts.push(c.p(0.0 + t * 0.24, 0.64 + t * t * 0.36));
            }
            for s in (0..=10).rev() {
                let t = s as f32 / 10.0;
                l_pts.push(c.p(0.0 + t * 0.12, 0.75 + t * t * 0.25));
            }
            poly(w, &l_pts, deck);
            // Dek tol kanan melengkung
            let mut r_pts = Vec::with_capacity(24);
            for s in 0..=10 {
                let t = s as f32 / 10.0;
                r_pts.push(c.p(1.0 - t * 0.24, 0.62 + t * t * 0.38));
            }
            for s in (0..=10).rev() {
                let t = s as f32 / 10.0;
                r_pts.push(c.p(1.0 - t * 0.12, 0.74 + t * t * 0.26));
            }
            poly(w, &r_pts, deck);

            // Tiang lampu jalan berderet sepanjang lengkungan kiri & kanan
            let mut ppb = PathBuilder::stroke(px(1.6));
            for s in 1..=5 {
                let t = s as f32 / 6.0;
                let lx = t * 0.22;
                let ly = 0.64 + t * t * 0.34;
                ppb.move_to(c.p(lx, ly));
                ppb.line_to(c.p(lx, ly - 0.048));
                ppb.line_to(c.p(lx + 0.012, ly - 0.052));
                c.glow(w, c.p(lx + 0.012, ly - 0.052), 9.0, hsla(0.12, 0.9, 0.78, 0.36 * k));
                dot(w, c.p(lx + 0.012, ly - 0.052), 1.8, hsla(0.12, 0.9, 0.88, 0.8 * k));

                let rx = 1.0 - t * 0.22;
                let ry = 0.62 + t * t * 0.36;
                ppb.move_to(c.p(rx, ry));
                ppb.line_to(c.p(rx, ry - 0.048));
                ppb.line_to(c.p(rx - 0.012, ry - 0.052));
                c.glow(w, c.p(rx - 0.012, ry - 0.052), 9.0, hsla(0.12, 0.9, 0.78, 0.36 * k));
                dot(w, c.p(rx - 0.012, ry - 0.052), 1.8, hsla(0.12, 0.9, 0.88, 0.8 * k));
            }
            if let Ok(path) = ppb.build() {
                w.paint_path(path, pole_col);
            }

            // 3. Jejak lampu mobil merah & putih (light trails) meluncur cepat-halus mengikuti lengkungan jalan
            let red_trail = hsla(0.98, 0.96, 0.6, 0.82 * k);
            let red_glow = hsla(0.98, 0.96, 0.56, 0.34 * k);
            let wht_trail = hsla(0.13, 0.45, 0.95, 0.78 * k);
            let mut r_pb = PathBuilder::stroke(px(2.4));
            let mut rg_pb = PathBuilder::stroke(px(6.0));
            let mut w_pb = PathBuilder::stroke(px(2.0));
            for car in 0..3u32 {
                let head = (secs * 0.42 + car as f32 * 0.45).rem_euclid(1.35) - 0.05;
                let tail = head - 0.28;
                let t_start = tail.max(0.0);
                let t_end = head.min(1.0);
                // Jalur merah kiri (menuju bawah, meluncur tuntas hingga ekor keluar layar)
                if t_end > t_start + 0.005 {
                    for seg in 0..8 {
                        let t0 = t_start + (t_end - t_start) * seg as f32 / 8.0;
                        let t1 = t_start + (t_end - t_start) * (seg + 1) as f32 / 8.0;
                        let p0 = c.p(t0 * 0.19, 0.68 + t0 * t0 * 0.32);
                        let p1 = c.p(t1 * 0.19, 0.68 + t1 * t1 * 0.32);
                        r_pb.move_to(p0);
                        r_pb.line_to(p1);
                        rg_pb.move_to(p0);
                        rg_pb.line_to(p1);
                    }
                }
                // Jalur putih kanan (menuju bawah)
                let head_r = (secs * 0.48 + car as f32 * 0.45 + 0.20).rem_euclid(1.35) - 0.05;
                let tail_r = head_r - 0.26;
                let tr_start = tail_r.max(0.0);
                let tr_end = head_r.min(1.0);
                if tr_end > tr_start + 0.005 {
                    for seg in 0..8 {
                        let t0 = tr_start + (tr_end - tr_start) * seg as f32 / 8.0;
                        let t1 = tr_start + (tr_end - tr_start) * (seg + 1) as f32 / 8.0;
                        let p0 = c.p(1.0 - t0 * 0.19, 0.66 + t0 * t0 * 0.34);
                        let p1 = c.p(1.0 - t1 * 0.19, 0.66 + t1 * t1 * 0.34);
                        w_pb.move_to(p0);
                        w_pb.line_to(p1);
                    }
                }
            }
            if let Ok(path) = rg_pb.build() {
                w.paint_path(path, red_glow);
            }
            if let Ok(path) = r_pb.build() {
                w.paint_path(path, red_trail);
            }
            if let Ok(path) = w_pb.build() {
                w.paint_path(path, wht_trail);
            }
            // Garis pembatas neon tipis pada lengkungan jalan
            let mut lrail = PathBuilder::stroke(px(1.3));
            lrail.move_to(c.p(0.0, 0.64));
            lrail.curve_to(c.p(0.24, 1.0), c.p(0.12, 0.72));
            lrail.move_to(c.p(1.0, 0.62));
            lrail.curve_to(c.p(0.76, 1.0), c.p(0.88, 0.70));
            if let Ok(path) = lrail.build() {
                w.paint_path(path, rail);
            }

            // 4. Papan rambu jalan tol hijau berpijar di kanan
            let sign_c = c.p(0.87, 0.52);
            let sgreen = hsla(0.42, 0.78, if dark { 0.36 } else { 0.42 }, if dark { 0.85 } else { 0.32 } * k);
            c.glow_ellipse(w, sign_c, bw * 0.07, bh * 0.045, hsla(0.42, 0.85, 0.56, 0.24 * k));
            // Tiang rambu tol menancap mantap menembus dek jalan layang kanan hingga dasar (y=0.98)
            w.paint_quad(fill(Bounds::new(c.p(0.865, 0.55), size(px(4.5), px(bh * 0.43))), pole_col));
            w.paint_quad(
                fill(Bounds::new(c.p(0.815, 0.485), size(px(bw * 0.11), px(bh * 0.068))), sgreen)
                    .corner_radii(px(3.0))
                    .border_widths(px(1.5))
                    .border_color(hsla(0.44, 0.3, 0.94, 0.72 * k)),
            );
            // Garis tulisan & panah putih minimalis pada papan tol
            let mark = hsla(0.0, 0.0, 0.96, 0.72 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.828, 0.503), size(px(bw * 0.048), px(2.5))), mark));
            w.paint_quad(fill(Bounds::new(c.p(0.828, 0.52), size(px(bw * 0.065), px(2.0))), mark));
            w.paint_quad(fill(Bounds::new(c.p(0.892, 0.502), size(px(bw * 0.018), px(bh * 0.022))), hsla(0.12, 0.9, 0.65, 0.78 * k)).corner_radii(px(2.0)));
        }

        Scene::PortalDimension => {
            // 1. Langit ruang-waktu ungu-nila penuh bintang
            c.sky(w, hsla(0.73, 0.66, if dark { 0.12 } else { 0.48 }, if dark { 0.34 } else { 0.18 } * k), 0.82);
            c.ground(w, hsla(0.76, 0.58, if dark { 0.14 } else { 0.46 }, if dark { 0.3 } else { 0.18 } * k), 0.24);
            c.stars_rich(w, 85, 0.82, 0.58, 830);

            // 2. Gerbang portal dimensi berputar megah di kanan atas (0.84, 0.22): 5 cincin berputar berlawanan + inti + kilau
            let pc = c.p(0.84, 0.22);
            let pr = m * 0.105;
            let pulse = 0.86 + 0.14 * (secs * 1.4).sin();
            c.glow(w, pc, pr * 2.2, hsla(0.78, 0.88, if dark { 0.55 } else { 0.54 }, 0.3 * pulse * k));
            c.glow(w, pc, pr * 1.25, hsla(0.51, 0.95, 0.65, 0.28 * pulse * k));
            // Inti ruang gelap di pusat portal + cahaya dalam
            dot(w, pc, pr * 0.46, hsla(0.75, 0.78, if dark { 0.08 } else { 0.3 }, if dark { 0.85 } else { 0.32 } * k));
            dot(w, pc, pr * 0.24 * pulse, hsla(0.52, 0.95, 0.84, 0.72 * k));
            let rings = [
                (1.06f32, 0.88f32, 0.52f32, 0.78f32, 2.6f32, -0.2f32),
                (0.92, 0.76, -0.78, 0.51, 2.2, 0.15),
                (0.76, 0.64, 1.05, 0.86, 2.0, -0.1),
                (0.60, 0.50, -1.35, 0.12, 1.7, 0.25),
                (0.44, 0.38, 1.65, 0.54, 1.5, -0.3),
            ];
            for (idx, (rx_f, ry_f, spd, hue, wd, tilt)) in rings.into_iter().enumerate() {
                let a0 = secs * spd + idx as f32 * 1.1;
                let col = hsla(hue, 0.92, if dark { 0.7 } else { 0.54 }, 0.75 * k);
                arc_stroke(w, pc, pr * rx_f, pr * ry_f, a0, a0 + PI * 1.45, tilt, wd, col);
                arc_stroke(w, pc, pr * rx_f, pr * ry_f, a0 + PI * 1.65, a0 + TAU - 0.1, tilt, wd * 0.7, Hsla { a: col.a * 0.65, ..col });
            }
            for s in 0..4u32 {
                let ang = secs * 0.6 + s as f32 * PI * 0.5;
                let pt = rot_pt(pc, ang.cos() * pr * 0.95, ang.sin() * pr * 0.78, -0.15);
                c.star_sparkle(w, pt, 4.5 + (s % 2) as f32 * 1.8, hsla(0.52, 0.9, 0.92, 0.78 * k));
            }

            // 3. Reruntuhan batu kuno berukir garis rune cyan menyala di kiri bawah
            let mono = hsla(0.73, 0.24, if dark { 0.22 } else { 0.4 }, if dark { 0.84 } else { 0.22 } * k);
            let rune = hsla(0.51, 0.96, 0.72, (0.62 + 0.28 * (secs * 1.5).sin()) * k);
            poly(w, &[c.p(0.03, 1.0), c.p(0.045, 0.62), c.p(0.09, 0.58), c.p(0.115, 0.66), c.p(0.11, 1.0)], mono);
            poly(w, &[c.p(0.135, 1.0), c.p(0.145, 0.74), c.p(0.185, 0.71), c.p(0.20, 1.0)], mono);
            c.glow(w, c.p(0.075, 0.78), 26.0, Hsla { a: 0.22 * k, ..rune });
            let mut rpb = PathBuilder::stroke(px(1.6));
            // Ukiran rune geometris pada monolit kiri
            rpb.move_to(c.p(0.072, 0.64));
            rpb.line_to(c.p(0.072, 0.90));
            rpb.move_to(c.p(0.056, 0.70));
            rpb.line_to(c.p(0.072, 0.67));
            rpb.line_to(c.p(0.088, 0.70));
            rpb.move_to(c.p(0.058, 0.78));
            rpb.line_to(c.p(0.086, 0.78));
            rpb.move_to(c.p(0.165, 0.77));
            rpb.line_to(c.p(0.165, 0.93));
            rpb.move_to(c.p(0.155, 0.83));
            rpb.line_to(c.p(0.175, 0.81));
            if let Ok(path) = rpb.build() {
                w.paint_path(path, rune);
            }

            // 4. 10 pecahan batu melayang naik-turun tanpa gravitasi di tepi kiri & kanan
            for i in 0..10u32 {
                let left = i < 5;
                let bx = if left { 0.04 + rnd(i, 835) * 0.17 } else { 0.78 + rnd(i, 835) * 0.18 };
                let by = 0.34 + rnd(i, 836) * 0.54 + 0.022 * (secs * (0.55 + rnd(i, 837) * 0.55) + i as f32).sin();
                let sz = 4.5 + rnd(i, 838) * 5.5;
                let rot = secs * (if i % 2 == 0 { 0.25 } else { -0.2 }) + i as f32;
                let center = c.p(bx, by);
                poly(
                    w,
                    &[
                        rot_pt(center, -sz, -sz * 0.2, rot),
                        rot_pt(center, -sz * 0.1, -sz * 0.9, rot),
                        rot_pt(center, sz * 0.9, -sz * 0.1, rot),
                        rot_pt(center, sz * 0.2, sz * 0.85, rot),
                    ],
                    mono,
                );
                dot(w, rot_pt(center, 0.0, -sz * 0.5, rot), 1.4, rune);
            }
        }

        Scene::DystopianRuins => {
            // 1. Langit pagi damai berkabut lembut dengan rays menembus awan
            c.sky(w, hsla(0.55, 0.52, if dark { 0.24 } else { 0.64 }, if dark { 0.26 } else { 0.18 } * k), 0.66);
            c.ground(w, hsla(0.09, 0.58, if dark { 0.34 } else { 0.74 }, if dark { 0.22 } else { 0.15 } * k), 0.36);
            c.rays(w, 0.18, 4, 0.2, hsla(0.11, 0.75, 0.88, if dark { 0.075 } else { 0.055 } * k));
            c.cloud_drift(w, 0.28, 0.12, 0.0040, bw * 0.12, bh * 0.04, hsla(0.1, 0.35, 0.94, 0.24 * k));
            c.cloud_drift(w, 0.72, 0.10, 0.0032, bw * 0.13, bh * 0.042, hsla(0.1, 0.35, 0.94, 0.24 * k));
            c.mist_band(w, 0.78, 0.012, 0.16, 0.2, hsla(0.12, 0.32, if dark { 0.7 } else { 0.88 }, 0.18 * k), 0.6);

            // 2. Siluet gedung-gedung tua miring berjendela pecah di tepi kiri & kanan
            let conc = hsla(0.58, 0.14, if dark { 0.26 } else { 0.44 }, if dark { 0.78 } else { 0.22 } * k);
            let conc_sh = hsla(0.6, 0.16, if dark { 0.18 } else { 0.36 }, if dark { 0.82 } else { 0.22 } * k);
            let broken_win = hsla(0.58, 0.22, if dark { 0.1 } else { 0.26 }, if dark { 0.75 } else { 0.24 } * k);
            // Gedung kiri miring + gedung rendah di sebelahnya
            poly(w, &[c.p(0.0, 1.0), c.p(0.015, 0.38), c.p(0.11, 0.42), c.p(0.125, 0.48), c.p(0.115, 1.0)], hgrad(conc, conc_sh));
            poly(w, &[c.p(0.115, 1.0), c.p(0.125, 0.60), c.p(0.195, 0.63), c.p(0.20, 1.0)], conc_sh);
            // Gedung kanan miring
            poly(w, &[c.p(0.805, 1.0), c.p(0.815, 0.62), c.p(0.885, 0.58), c.p(0.885, 1.0)], conc_sh);
            poly(w, &[c.p(0.88, 1.0), c.p(0.885, 0.42), c.p(0.95, 0.36), c.p(1.0, 0.39), c.p(1.0, 1.0)], hgrad(conc_sh, conc));
            // Jendela pecah sebagian
            for (wx, wy, cols, rows) in [(0.028f32, 0.47f32, 3u32, 6u32), (0.90, 0.45, 3, 6)] {
                for r in 0..rows {
                    for col_i in 0..cols {
                        if (r * 3 + col_i) % 5 != 2 {
                            w.paint_quad(fill(Bounds::new(c.p(wx + col_i as f32 * 0.025, wy + r as f32 * 0.068), size(px(bw * 0.015), px(bh * 0.036))), broken_win));
                        }
                    }
                }
            }

            // 3. Dua pohon tumbuh di atas atap gedung + sulur tanaman merambat, pakis, dan bunga liar cerah
            let trunk = hsla(0.08, 0.38, if dark { 0.3 } else { 0.38 }, if dark { 0.78 } else { 0.24 } * k);
            let leaf = hsla(0.35, 0.56, if dark { 0.4 } else { 0.44 }, if dark { 0.72 } else { 0.22 } * k);
            let leaf_hi = hsla(0.31, 0.62, if dark { 0.54 } else { 0.52 }, if dark { 0.62 } else { 0.2 } * k);
            // Pohon atap kiri & kanan
            for (tx, ty) in [(0.065f32, 0.40f32), (0.94, 0.37)] {
                w.paint_quad(fill(Bounds::new(c.p(tx - 0.004, ty - 0.085), size(px(4.5), px(bh * 0.085))), trunk));
                c.cloud(w, tx, ty - 0.095, bw * 0.044, bh * 0.032, leaf);
                c.cloud(w, tx - 0.015, ty - 0.11, bw * 0.032, bh * 0.024, leaf_hi);
            }
            // Sulur tanaman merambat menjuntai di dinding gedung
            let mut iv_pb = PathBuilder::stroke(px(2.0));
            for (i, (vx, vy, vlen)) in [(0.045f32, 0.41f32, 0.34f32), (0.098, 0.44, 0.38), (0.155, 0.62, 0.26), (0.845, 0.60, 0.28), (0.915, 0.41, 0.36), (0.968, 0.39, 0.32)].into_iter().enumerate() {
                let sw = 0.008 * (secs * 0.7 + i as f32).sin();
                iv_pb.move_to(c.p(vx, vy));
                iv_pb.curve_to(c.p(vx + sw, vy + vlen), c.p(vx - 0.012, vy + vlen * 0.5));
                for d in 1..=5 {
                    let t = d as f32 / 6.0;
                    rot_ellipse(w, c.p(vx + sw * t, vy + vlen * t), 5.0, 2.2, if d % 2 == 0 { 0.6 } else { -0.6 }, leaf_hi);
                }
            }
            if let Ok(path) = iv_pb.build() {
                w.paint_path(path, leaf);
            }
            // Pakis & bunga liar cerah di bawah
            c.fern(w, 0.02, 0.99, 1.0, 0.12, leaf, 0.3);
            c.fern(w, 0.14, 0.99, 1.0, 0.09, leaf_hi, 1.8);
            c.fern(w, 0.98, 0.99, -1.0, 0.12, leaf, 2.5);
            c.fern(w, 0.86, 0.99, -1.0, 0.09, leaf_hi, 3.4);
            for i in 0..14u32 {
                let left = i < 7;
                let fx = if left { 0.02 + rnd(i, 845) * 0.19 } else { 0.79 + rnd(i, 845) * 0.19 };
                let fy = 0.92 + rnd(i, 846) * 0.07;
                let hue = [0.13f32, 0.96, 0.78, 0.06][(i as usize) % 4];
                dot(w, c.p(fx, fy), 2.5, hsla(hue, 0.88, if dark { 0.72 } else { 0.56 }, 0.78 * k));
            }

            // 4. Genangan air tenang memantulkan cahaya + 3 burung & 2 kupu-kupu damai
            c.water_shimmer(w, 0.12, 0.93, 0.99, 0.1, 5, hsla(0.11, 0.75, 0.85, 0.36 * k), 847);
            c.water_shimmer(w, 0.88, 0.93, 0.99, 0.1, 5, hsla(0.11, 0.75, 0.85, 0.36 * k), 848);
            let bcol = hsla(0.58, 0.25, if dark { 0.86 } else { 0.34 }, 0.52 * k);
            for i in 0..3u32 {
                let fx = ((0.22 + i as f32 * 0.24 + secs * 0.016) % 1.08) - 0.04;
                let fy = 0.13 + (i % 2) as f32 * 0.045;
                c.bird(w, fx, fy, 6.2, 0.24 + 0.3 * (secs * 3.4 + i as f32).sin(), bcol);
            }
            c.butterfly_small(w, 0.16 + 0.02 * (secs * 0.7).sin(), 0.76 + 0.015 * (secs * 1.1).cos(), 6.0, 0.5, hsla(0.13, 0.9, 0.72, 0.75 * k));
            c.butterfly_small(w, 0.84 + 0.02 * (secs * 0.65).cos(), 0.74 + 0.015 * (secs * 1.0).sin(), 6.0, 2.2, hsla(0.95, 0.85, 0.74, 0.75 * k));
        }

        Scene::SolarpunkCity => {
            // 1. Langit biru cerah bersih + awan empuk + matahari hangat
            c.sky(w, hsla(0.55, 0.76, if dark { 0.28 } else { 0.62 }, if dark { 0.28 } else { 0.18 } * k), 0.7);
            c.ground(w, hsla(0.42, 0.5, if dark { 0.22 } else { 0.62 }, if dark { 0.22 } else { 0.15 } * k), 0.22);
            c.sun_orb(w, 0.15, 0.14, m * 0.044, hsla(0.12, 0.92, if dark { 0.82 } else { 0.64 }, if dark { 0.7 } else { 0.5 } * k));
            c.cloud_drift(w, 0.38, 0.11, 0.0042, bw * 0.11, bh * 0.036, hsla(0.54, 0.25, 0.96, 0.28 * k));
            c.cloud_drift(w, 0.68, 0.14, 0.0034, bw * 0.12, bh * 0.038, hsla(0.54, 0.25, 0.96, 0.28 * k));

            // 2. Gedung organik putih melengkung elegan di kiri & kanan bertingkat taman gantung + panel surya biru
            let ivory = hsla(0.12, 0.22, if dark { 0.84 } else { 0.66 }, if dark { 0.72 } else { 0.22 } * k);
            let ivory_sh = hsla(0.56, 0.24, if dark { 0.6 } else { 0.52 }, if dark { 0.7 } else { 0.22 } * k);
            let solar = hsla(0.56, 0.84, if dark { 0.52 } else { 0.48 }, if dark { 0.68 } else { 0.24 } * k);
            let garden = hsla(0.37, 0.64, if dark { 0.44 } else { 0.44 }, if dark { 0.76 } else { 0.22 } * k);
            let garden_hi = hsla(0.32, 0.68, if dark { 0.58 } else { 0.56 }, if dark { 0.68 } else { 0.2 } * k);
            // Menara organik kiri (melengkung lembut)
            w.paint_quad(fill(Bounds::new(c.p(0.015, 0.36), size(px(bw * 0.115), px(bh * 0.64))), hgrad(ivory, ivory_sh)).corner_radii(px(28.0)));
            w.paint_quad(fill(Bounds::new(c.p(0.11, 0.54), size(px(bw * 0.088), px(bh * 0.46))), hgrad(ivory, ivory_sh)).corner_radii(px(22.0)));
            // Menara organik kanan
            w.paint_quad(fill(Bounds::new(c.p(0.87, 0.32), size(px(bw * 0.118), px(bh * 0.68))), hgrad(ivory_sh, ivory)).corner_radii(px(30.0)));
            w.paint_quad(fill(Bounds::new(c.p(0.80, 0.52), size(px(bw * 0.09), px(bh * 0.48))), hgrad(ivory_sh, ivory)).corner_radii(px(22.0)));
            // Panel kaca surya biru & balkon taman gantung bertingkat
            for &(bx, bw_f, y0) in &[(0.025f32, 0.095f32, 0.44f32), (0.12, 0.07, 0.62), (0.88, 0.098, 0.40), (0.81, 0.072, 0.60)] {
                for fl in 0..4 {
                    let fy = y0 + fl as f32 * 0.105;
                    w.paint_quad(fill(Bounds::new(c.p(bx + 0.008, fy), size(px(bw * (bw_f - 0.016)), px(bh * 0.038))), solar).corner_radii(px(4.0)));
                    // Taman gantung hijau di setiap balkon
                    ellipse(w, c.p(bx + bw_f * 0.5, fy + 0.044), bw * bw_f * 0.48, bh * 0.014, garden);
                    ellipse(w, c.p(bx + bw_f * 0.35, fy + 0.039), bw * bw_f * 0.26, bh * 0.01, garden_hi);
                }
            }

            // 3. Air terjun taman mengalir turun di sisi gedung kanan
            let wf_col = hsla(0.52, 0.85, if dark { 0.78 } else { 0.6 }, if dark { 0.58 } else { 0.24 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.866, 0.44), size(px(bw * 0.013), px(bh * 0.48))), vgrad(wf_col, clear(wf_col))));
            let mut wpb = PathBuilder::stroke(px(1.3));
            for d in 0..6u32 {
                let t = (secs * 0.62 + d as f32 / 6.0) % 1.0;
                let dy = 0.45 + t * 0.43;
                wpb.move_to(c.p(0.872, dy));
                wpb.line_to(c.p(0.872, dy + 0.022));
            }
            if let Ok(path) = wpb.build() {
                w.paint_path(path, hsla(0.52, 0.4, 0.96, 0.65 * k));
            }
            c.glow_ellipse(w, c.p(0.872, 0.92), bw * 0.028, bh * 0.018, hsla(0.52, 0.5, 0.94, 0.36 * k));

            // 4. 3 turbin angin ramping berputar halus di atap
            let turb_col = hsla(0.55, 0.16, if dark { 0.9 } else { 0.42 }, if dark { 0.76 } else { 0.32 } * k);
            for (i, (tx, ty, blen)) in [(0.072f32, 0.36f32, 20.0f32), (0.154, 0.54, 16.0), (0.928, 0.32, 22.0)].into_iter().enumerate() {
                let hub = c.p(tx, ty - 0.068);
                let mut tpb = PathBuilder::stroke(px(1.8));
                tpb.move_to(c.p(tx, ty));
                tpb.line_to(hub);
                let base_a = secs * (1.1 + i as f32 * 0.2) + i as f32;
                for b in 0..3 {
                    let a = base_a + b as f32 * TAU / 3.0;
                    tpb.move_to(hub);
                    tpb.line_to(rot_pt(hub, 0.0, -blen, a));
                }
                if let Ok(path) = tpb.build() {
                    w.paint_path(path, turb_col);
                }
                dot(w, hub, 2.2, turb_col);
            }

            // 5. Monorel putih ramping melintas pelan di jembatan melengkung bawah + burung & serbuk cahaya
            let track = hsla(0.56, 0.22, if dark { 0.68 } else { 0.46 }, if dark { 0.55 } else { 0.24 } * k);
            let mut tr_pb = PathBuilder::stroke(px(3.2));
            tr_pb.move_to(c.p(0.0, 0.92));
            tr_pb.curve_to(c.p(1.0, 0.91), c.p(0.5, 0.875));
            if let Ok(path) = tr_pb.build() {
                w.paint_path(path, track);
            }
            let u = (secs * 0.065) % 1.2 - 0.1;
            let ty_mono = (1.0 - u) * (1.0 - u) * 0.92 + 2.0 * (1.0 - u) * u * 0.875 + u * u * 0.91;
            if u > -0.06 && u < 1.06 {
                w.paint_quad(fill(Bounds::new(c.p(u - 0.045, ty_mono - 0.018), size(px(bw * 0.09), px(bh * 0.015))), ivory).corner_radii(px(6.0)));
                w.paint_quad(fill(Bounds::new(c.p(u - 0.032, ty_mono - 0.014), size(px(bw * 0.064), px(bh * 0.006))), solar).corner_radii(px(2.0)));
                c.glow(w, c.p(u + 0.045, ty_mono - 0.01), 10.0, hsla(0.51, 0.95, 0.78, 0.42 * k));
            }
            for i in 0..3u32 {
                let fx = ((0.2 + i as f32 * 0.26 + secs * 0.018) % 1.08) - 0.04;
                c.bird(w, fx, 0.14 + (i % 2) as f32 * 0.04, 6.0, 0.25 + 0.3 * (secs * 3.8 + i as f32).sin(), hsla(0.56, 0.2, if dark { 0.92 } else { 0.36 }, 0.52 * k));
            }
            c.rising(w, 20, 0.022, 0.032, 1.0, 1.4, hsla(0.14, 0.9, 0.82, 0.55 * k), 855);
        }

        Scene::UnderwaterCity => {
            // 1. Gradien laut dalam biru-indigo + berkas cahaya atas tipis
            c.sky(w, hsla(0.58, 0.76, if dark { 0.2 } else { 0.5 }, if dark { 0.34 } else { 0.18 } * k), 0.76);
            c.ground(w, hsla(0.64, 0.74, if dark { 0.1 } else { 0.38 }, if dark { 0.4 } else { 0.2 } * k), 0.34);
            c.rays(w, 0.14, 4, 0.22, hsla(0.52, 0.78, 0.78, if dark { 0.07 } else { 0.05 } * k));

            // 2. Siluet paus raksasa berenang super lambat di sepertiga atas (fy 0.14–0.20)
            let wx = ((secs * 0.015 + 0.25) % 1.32) - 0.16;
            let wy = 0.165 + 0.01 * (secs * 0.45).sin();
            let wc = c.p(wx, wy);
            let ws = m * 0.075;
            let whale_c = hsla(0.61, 0.55, if dark { 0.16 } else { 0.34 }, if dark { 0.52 } else { 0.24 } * k);
            let tail_sw = (secs * 1.1).sin() * ws * 0.14;
            poly(
                w,
                &[
                    point(wc.x + px(ws * 1.15), wc.y + px(ws * 0.04)),
                    point(wc.x + px(ws * 0.72), wc.y - px(ws * 0.32)),
                    point(wc.x - px(ws * 0.15), wc.y - px(ws * 0.26)),
                    point(wc.x - px(ws * 0.95), wc.y - px(ws * 0.04) + px(tail_sw * 0.5)),
                    point(wc.x - px(ws * 1.38), wc.y - px(ws * 0.34) + px(tail_sw)),
                    point(wc.x - px(ws * 1.12), wc.y + px(ws * 0.02) + px(tail_sw)),
                    point(wc.x - px(ws * 1.36), wc.y + px(ws * 0.3) + px(tail_sw)),
                    point(wc.x - px(ws * 0.85), wc.y + px(ws * 0.12) + px(tail_sw * 0.4)),
                    point(wc.x + px(ws * 0.28), wc.y + px(ws * 0.28)),
                    point(wc.x + px(ws * 0.98), wc.y + px(ws * 0.22)),
                ],
                whale_c,
            );
            // Sirip dada paus
            poly(
                w,
                &[
                    point(wc.x + px(ws * 0.38), wc.y + px(ws * 0.22)),
                    point(wc.x - px(ws * 0.05), wc.y + px(ws * 0.58)),
                    point(wc.x + px(ws * 0.16), wc.y + px(ws * 0.22)),
                ],
                whale_c,
            );

            // 3. 3 kubah kaca raksasa bawah laut di kiri & kanan bawah + gedung mini berpijar & terowongan kaca
            let seabed = hsla(0.62, 0.44, if dark { 0.14 } else { 0.38 }, if dark { 0.6 } else { 0.2 } * k);
            c.hill(w, 0.12, 0.24, 0.11, seabed);
            c.hill(w, 0.88, 0.24, 0.12, seabed);
            let glass = hsla(0.52, 0.82, if dark { 0.72 } else { 0.56 }, if dark { 0.2 } else { 0.14 } * k);
            let frame = hsla(0.51, 0.88, if dark { 0.78 } else { 0.48 }, if dark { 0.58 } else { 0.28 } * k);
            let tower_c = hsla(0.6, 0.4, if dark { 0.24 } else { 0.38 }, if dark { 0.82 } else { 0.26 } * k);
            let gold_lit = hsla(0.12, 0.94, 0.74, 0.78 * k);
            let cyan_lit = hsla(0.51, 0.95, 0.72, 0.72 * k);

            // Terowongan kaca bercahaya menghubungkan 2 kubah kiri
            let mut tpb = PathBuilder::stroke(px(8.0));
            tpb.move_to(c.p(0.12, 0.93));
            tpb.line_to(c.p(0.21, 0.95));
            if let Ok(path) = tpb.build() {
                w.paint_path(path, Hsla { a: 0.3 * k, ..cyan_lit });
            }

            for (idx, (dx, dy, rx, ry)) in [(0.095f32, 0.92f32, 0.088f32, 0.135f32), (0.215, 0.95, 0.052, 0.085), (0.875, 0.91, 0.10, 0.155)].into_iter().enumerate() {
                let dc = c.p(dx, dy);
                c.glow_ellipse(w, dc, bw * rx * 1.15, bh * ry * 0.85, hsla(0.51, 0.9, 0.62, 0.22 * k));
                // Gedung-gedung mini di dalam kubah
                let n_b = if idx == 1 { 3 } else { 5 };
                for b in 0..n_b {
                    let t = (b as f32 + 0.5) / n_b as f32 - 0.5;
                    let bx = dx + t * rx * 1.32;
                    let b_w = rx * 0.22;
                    let b_h = ry * (0.36 + (1.0 - t.abs() * 1.7).max(0.15) * 0.42);
                    w.paint_quad(fill(Bounds::new(c.p(bx - b_w * 0.5, dy - b_h), size(px(bw * b_w), px(bh * b_h))), tower_c).corner_radii(px(2.0)));
                    for r in 0..3 {
                        let wy_b = dy - b_h + 0.012 + r as f32 * 0.018;
                        if wy_b < dy - 0.008 {
                            w.paint_quad(fill(Bounds::new(c.p(bx - b_w * 0.25, wy_b), size(px(bw * b_w * 0.5), px(2.2))), if (b + r) % 2 == 0 { gold_lit } else { cyan_lit }));
                        }
                    }
                }
                // Kubah kaca transparan + bingkai lengkung + rusuk vertikal
                let mut dpts = Vec::with_capacity(24);
                for s in 0..=20 {
                    let a = PI + PI * s as f32 / 20.0;
                    dpts.push(c.p(dx + a.cos() * rx, dy + a.sin() * ry));
                }
                poly(w, &dpts, vgrad(glass, clear(glass)));
                arc_stroke(w, dc, bw * rx, bh * ry, PI, TAU, 0.0, 2.2, frame);
                arc_stroke(w, dc, bw * rx * 0.55, bh * ry, PI, TAU, 0.0, 1.1, Hsla { a: frame.a * 0.55, ..frame });
                w.paint_quad(fill(Bounds::new(c.p(dx - rx * 1.04, dy - 0.004), size(px(bw * rx * 2.08), px(4.5))), frame).corner_radii(px(2.0)));
            }

            // 4. Kapal selam mungil berlampu sorot melaju mulus satu arah ke kiri + gelembung cincin naik
            let sub_x = c.wrap_x(0.74, -0.016, 0.12);
            let sub_y = 0.68 + 0.014 * (secs * 0.6).cos();
            let sc = c.p(sub_x, sub_y);
            poly(w, &[point(sc.x - px(10.0), sc.y), point(sc.x - px(52.0), sc.y - px(14.0)), point(sc.x - px(52.0), sc.y + px(14.0))], hgrad(clear(gold_lit), Hsla { a: 0.2 * k, ..gold_lit }));
            ellipse(w, sc, 11.0, 5.2, hsla(0.11, 0.72, if dark { 0.55 } else { 0.46 }, 0.78 * k));
            dot(w, point(sc.x - px(4.0), sc.y), 2.3, cyan_lit);
            // Gelembung cincin naik
            for i in 0..16u32 {
                let left = i < 8;
                let bx = (if left { 0.04 + rnd(i, 865) * 0.18 } else { 0.78 + rnd(i, 865) * 0.18 }) + 0.01 * (secs + i as f32).sin();
                let by = 1.02 - (rnd(i, 866) + secs * (0.04 + rnd(i, 867) * 0.04)) % 1.06;
                let r = 2.0 + rnd(i, 868) * 3.0;
                arc_stroke(w, c.p(bx, by), r, r, 0.0, TAU, 0.0, 1.1, hsla(0.51, 0.85, 0.86, 0.42 * k));
            }
        }

        Scene::CrystalDesert => {
            // 1. Langit senja-malam ungu-magenta dengan 2 bulan sabit tipis & bintang
            c.sky(w, hsla(0.82, 0.58, if dark { 0.16 } else { 0.52 }, if dark { 0.32 } else { 0.18 } * k), 0.74);
            c.ground(w, hsla(0.65, 0.45, if dark { 0.2 } else { 0.56 }, if dark { 0.28 } else { 0.18 } * k), 0.34);
            c.stars_rich(w, 66, 0.56, 0.54, 870);
            c.shooting_star(w, 11.5, hsla(0.78, 0.55, if dark { 0.95 } else { 0.62 }, 0.76 * k), 873);
            c.crescent(w, 0.82, 0.14, m * 0.042, hsla(0.13, 0.52, if dark { 0.9 } else { 0.65 }, 0.78 * k));
            c.crescent(w, 0.90, 0.21, m * 0.024, hsla(0.92, 0.62, if dark { 0.84 } else { 0.6 }, 0.68 * k));

            // 2. 3 lapis bukit pasir perak-biru berkilau
            let d1 = hsla(0.67, 0.36, if dark { 0.26 } else { 0.54 }, if dark { 0.52 } else { 0.18 } * k);
            let d2 = hsla(0.64, 0.34, if dark { 0.34 } else { 0.62 }, if dark { 0.56 } else { 0.18 } * k);
            let d3 = hsla(0.62, 0.3, if dark { 0.2 } else { 0.48 }, if dark { 0.64 } else { 0.2 } * k);
            c.mountain_ridge(w, &[(0.0, 0.84), (0.18, 0.78), (0.42, 0.87), (0.68, 0.80), (0.88, 0.76), (1.0, 0.82)], d1, clear(d1));
            c.mountain_ridge(w, &[(0.0, 0.90), (0.14, 0.83), (0.36, 0.92), (0.64, 0.89), (0.84, 0.83), (1.0, 0.88)], d2, clear(d2));
            c.mountain_ridge(w, &[(0.0, 0.94), (0.22, 0.92), (0.50, 0.96), (0.78, 0.91), (1.0, 0.95)], d3, d3);

            // 3. Gugusan pilar kristal raksasa multifaset (toska, violet, merah muda) menjulang miring di kiri & kanan
            let clusters = [
                (0.045f32, 0.95f32, 0.28f32, 0.025f32, -0.18f32, 0.49f32),
                (0.095, 0.96, 0.36, 0.03, 0.08, 0.78),
                (0.148, 0.96, 0.21, 0.022, 0.26, 0.92),
                (0.19, 0.97, 0.13, 0.015, 0.35, 0.49),
                (0.81, 0.97, 0.14, 0.016, -0.34, 0.92),
                (0.855, 0.96, 0.23, 0.023, -0.22, 0.49),
                (0.91, 0.95, 0.37, 0.032, -0.06, 0.78),
                (0.962, 0.95, 0.25, 0.024, 0.18, 0.92),
            ];
            for (i, (fx, by, hf, wf, tilt, hue)) in clusters.into_iter().enumerate() {
                let base = c.p(fx, by);
                let lit = hsla(hue, 0.86, if dark { 0.76 } else { 0.62 }, if dark { 0.78 } else { 0.24 } * k);
                let mid = hsla(hue, 0.78, if dark { 0.56 } else { 0.5 }, if dark { 0.76 } else { 0.22 } * k);
                let sh = hsla((hue + 0.06) % 1.0, 0.72, if dark { 0.34 } else { 0.38 }, if dark { 0.78 } else { 0.22 } * k);
                let tip = rot_pt(base, 0.0, -bh * hf, tilt);
                if i == 1 || i == 6 {
                    c.glow(w, rot_pt(base, 0.0, -bh * hf * 0.55, tilt), m * 0.1, Hsla { a: 0.24 * k, ..lit });
                }
                crystal_spire(w, base, bh * hf, bw * wf, tilt, lit, mid, sh);
                if i % 2 == 1 {
                    let tw = 0.55 + 0.45 * (secs * 1.6 + i as f32 * 1.4).sin();
                    c.star_sparkle(w, tip, 4.5 + tw * 2.2, hsla(hue, 0.6, 0.95, 0.78 * tw * k));
                }
            }

            // 4. Badai debu bintang halus melayang miring, memudar lembut dekat kolom teks tengah
            for i in 0..34u32 {
                let spd = 0.045 + rnd(i, 875) * 0.055;
                let fx = c.wrap_x(rnd(i, 876), spd, 0.04);
                let fy = (rnd(i, 877) - secs * spd * 0.25 + 0.012 * (secs + i as f32).sin()).rem_euclid(1.0);
                let x_vis = ((0.28 - fx) / 0.10).clamp(0.0, 1.0).max(((fx - 0.72) / 0.10).clamp(0.0, 1.0));
                let y_vis = ((0.30 - fy) / 0.10).clamp(0.0, 1.0).max(((fy - 0.78) / 0.10).clamp(0.0, 1.0));
                let vis = x_vis.max(y_vis);
                if vis <= 0.02 {
                    continue;
                }
                let hue = [0.49f32, 0.78, 0.92, 0.13][(i as usize) % 4];
                dot(w, c.p(fx, fy), 0.9 + rnd(i, 878) * 1.4, hsla(hue, 0.85, if dark { 0.86 } else { 0.54 }, 0.52 * vis * k));
            }
        }

        Scene::BiolumBeach => {
            // 1. Langit malam pantai jernih bertabur bintang + 1 bintang jatuh halus
            c.sky(w, hsla(0.63, 0.64, if dark { 0.11 } else { 0.45 }, if dark { 0.34 } else { 0.18 } * k), 0.74);
            c.ground(w, hsla(0.62, 0.56, if dark { 0.1 } else { 0.38 }, if dark { 0.36 } else { 0.2 } * k), 0.3);
            c.stars_rich(w, 72, 0.58, 0.56, 880);
            let cyc = 8.0f32;
            let ph = (secs % cyc) / cyc;
            if ph < 0.14 {
                let s = ph / 0.14;
                let seed = (secs / cyc) as u32;
                let sx = 0.22 + rnd(seed, 881) * 0.46;
                let sy = 0.06 + rnd(seed, 882) * 0.12;
                let mut mpb = PathBuilder::stroke(px(1.5));
                mpb.move_to(c.p(sx + s * 0.18 - 0.065, sy + s * 0.09 - 0.032));
                mpb.line_to(c.p(sx + s * 0.18, sy + s * 0.09));
                if let Ok(path) = mpb.build() {
                    w.paint_path(path, hsla(0.53, 0.8, 0.94, 0.75 * (1.0 - s) * k));
                }
            }

            // 2. 2 pohon kelapa gelap bergoyang di tepi kiri & karang gelap di kanan
            let palm_tr = hsla(0.62, 0.28, if dark { 0.12 } else { 0.28 }, if dark { 0.86 } else { 0.24 } * k);
            let palm_fr = hsla(0.56, 0.34, if dark { 0.14 } else { 0.3 }, if dark { 0.82 } else { 0.24 } * k);
            c.palm(w, 0.045, 0.075, 0.44, palm_tr, palm_fr);
            c.palm(w, 0.115, 0.055, 0.32, palm_tr, palm_fr);
            // Karang pantai kanan
            c.mountain_ridge(
                w,
                &[(0.80, 1.0), (0.84, 0.84), (0.89, 0.79), (0.94, 0.83), (0.98, 0.74), (1.0, 0.78)],
                hsla(0.62, 0.3, if dark { 0.14 } else { 0.3 }, if dark { 0.86 } else { 0.22 } * k),
                hsla(0.63, 0.32, if dark { 0.09 } else { 0.24 }, if dark { 0.9 } else { 0.22 } * k),
            );

            // 3. 3 lapis ombak malam bergulung lembut di mana setiap garis puncak ombak berpijar bioluminesensi biru-cyan elektrik
            let bio_core = hsla(0.52, 0.98, if dark { 0.74 } else { 0.52 }, 0.82 * k);
            let bio_glow = hsla(0.54, 0.96, 0.62, 0.32 * k);
            for (i, (base, amp, freq, spd, phase)) in [
                (0.81f32, 0.011f32, 9.5f32, 0.75f32, 0.0f32),
                (0.865, 0.013, 8.0, -0.62, 1.7),
                (0.92, 0.012, 10.5, 0.9, 3.1),
            ]
            .into_iter()
            .enumerate()
            {
                let sea = hsla(0.61 - i as f32 * 0.015, 0.64, if dark { 0.13 + i as f32 * 0.02 } else { 0.36 }, if dark { 0.58 } else { 0.2 } * k);
                c.wave(w, base, amp, freq, spd, phase, sea);
                // Garis puncak ombak berpijar bioluminesensi elektrik
                let mut gpb = PathBuilder::stroke(px(5.2));
                let mut cpb = PathBuilder::stroke(px(1.8));
                for s in 0..=44 {
                    let fx = s as f32 / 44.0;
                    let fy = base + amp * (fx * freq + secs * spd + phase).sin();
                    let pt = c.p(fx, fy);
                    if s == 0 {
                        gpb.move_to(pt);
                        cpb.move_to(pt);
                    } else {
                        gpb.line_to(pt);
                        cpb.line_to(pt);
                    }
                }
                if let Ok(path) = gpb.build() {
                    w.paint_path(path, bio_glow);
                }
                if let Ok(path) = cpb.build() {
                    w.paint_path(path, bio_core);
                }
                // Halo elips bioluminesensi di tepi ombak kiri & kanan
                let gx = if i % 2 == 0 { 0.15 } else { 0.85 };
                c.glow_ellipse(w, c.p(gx, base), bw * 0.12, bh * 0.018, Hsla { a: 0.28 * k, ..bio_core });
            }

            // 4. Puluhan titik plankton biru berkilau di pasir basah sudut bawah
            for i in 0..38u32 {
                let left = i % 2 == 0;
                let fx = if left { 0.02 + rnd(i, 885) * 0.24 } else { 0.74 + rnd(i, 885) * 0.24 };
                let fy = 0.935 + rnd(i, 886) * 0.058;
                let tw = 0.3 + 0.7 * ((secs * (1.2 + rnd(i, 887) * 1.4) + i as f32).sin() * 0.5 + 0.5);
                let pt = c.p(fx, fy);
                if i % 4 == 0 {
                    c.glow(w, pt, 7.5, Hsla { a: 0.34 * tw * k, ..bio_core });
                }
                dot(w, pt, 1.1 + rnd(i, 888) * 1.3, Hsla { a: 0.82 * tw * k, ..bio_core });
            }
        }

        Scene::AstralObservatory => {
            // 1. Langit kosmos nila-emas bertabur bintang, nebula lembut & garis rasi bintang tipis
            c.sky(w, hsla(0.67, 0.62, if dark { 0.12 } else { 0.46 }, if dark { 0.34 } else { 0.18 } * k), 0.82);
            c.ground(w, hsla(0.65, 0.48, if dark { 0.12 } else { 0.42 }, if dark { 0.3 } else { 0.18 } * k), 0.22);
            c.glow_ellipse(w, c.p(0.24, 0.16), bw * 0.2, bh * 0.09, hsla(0.75, 0.7, if dark { 0.46 } else { 0.58 }, if dark { 0.14 } else { 0.09 } * k));
            c.glow_ellipse(w, c.p(0.68, 0.14), bw * 0.18, bh * 0.08, hsla(0.12, 0.75, if dark { 0.5 } else { 0.62 }, if dark { 0.12 } else { 0.08 } * k));
            c.stars_rich(w, 86, 0.78, 0.58, 890);

            // Garis-garis rasi bintang tipis menghubungkan bintang terang di bagian atas
            let const_pts = [
                (0.08f32, 0.16f32), (0.14, 0.11), (0.21, 0.15), (0.27, 0.09), (0.33, 0.14),
                (0.55, 0.10), (0.61, 0.15), (0.68, 0.11), (0.72, 0.18),
            ];
            let gold = hsla(0.12, 0.88, if dark { 0.72 } else { 0.5 }, 0.78 * k);
            let mut cpb = PathBuilder::stroke(px(1.0));
            for &(a, b) in &[(0usize, 1usize), (1, 2), (2, 3), (3, 4), (5, 6), (6, 7), (7, 8), (6, 8)] {
                cpb.move_to(c.p(const_pts[a].0, const_pts[a].1));
                cpb.line_to(c.p(const_pts[b].0, const_pts[b].1));
            }
            if let Ok(path) = cpb.build() {
                w.paint_path(path, Hsla { a: 0.34 * k, ..gold });
            }
            for (i, &(sx, sy)) in const_pts.iter().enumerate() {
                let pt = c.p(sx, sy);
                dot(w, pt, 2.2, Hsla { l: 0.9, ..gold });
                if i % 3 == 0 {
                    c.star_sparkle(w, pt, 4.6, Hsla { a: 0.65 * k, ..gold });
                }
            }

            // 2. Kubah observatorium kuningan terbuka di kiri bawah lengkap tabung teleskop panjang & jendela hangat
            let brass = hsla(0.11, 0.62, if dark { 0.48 } else { 0.46 }, if dark { 0.82 } else { 0.24 } * k);
            let brass_sh = hsla(0.09, 0.52, if dark { 0.28 } else { 0.36 }, if dark { 0.86 } else { 0.24 } * k);
            let dome_c = c.p(0.105, 0.84);
            // Badan observatorium & kubah kuningan terbuka
            let mut dome_pts = Vec::with_capacity(22);
            for s in 0..=18 {
                let a = PI + PI * s as f32 / 18.0;
                dome_pts.push(c.p(0.105 + a.cos() * 0.088, 0.84 + a.sin() * 0.115));
            }
            poly(w, &dome_pts, agrad(135.0, brass, brass_sh));
            // Celah terbuka kubah
            poly(w, &[c.p(0.105, 0.728), c.p(0.132, 0.745), c.p(0.145, 0.84), c.p(0.112, 0.84)], hsla(0.67, 0.5, if dark { 0.09 } else { 0.28 }, 0.85 * k));
            // Tabung teleskop panjang keluar dari celah kubah mengarah ke kanan-atas
            let aim = -0.66 + 0.04 * (secs * 0.22).sin();
            let t_base = c.p(0.118, 0.80);
            let t_len = m * 0.165;
            let t_w = 5.5;
            poly(
                w,
                &[
                    rot_pt(t_base, 0.0, -t_w, aim),
                    rot_pt(t_base, t_len, -t_w * 0.72, aim),
                    rot_pt(t_base, t_len, t_w * 0.72, aim),
                    rot_pt(t_base, 0.0, t_w, aim),
                ],
                vgrad(gold, brass_sh),
            );
            // Lensa ujung teleskop berkilau & lis kubah kuningan
            let lens_pt = rot_pt(t_base, t_len, 0.0, aim);
            dot(w, lens_pt, 3.8, hsla(0.53, 0.85, 0.84, 0.75 * k));
            arc_stroke(w, dome_c, bw * 0.088, bh * 0.115, PI, TAU, 0.0, 1.6, Hsla { a: 0.6 * k, ..gold });
            w.paint_quad(fill(Bounds::new(c.p(0.015, 0.84), size(px(bw * 0.18), px(bh * 0.16))), hgrad(brass, brass_sh)));
            // 3 jendela hangat di dinding observatorium
            for j in 0..3 {
                let wx = 0.045 + j as f32 * 0.052;
                c.glow(w, c.p(wx + 0.008, 0.905), 11.0, hsla(0.12, 0.95, 0.72, 0.32 * k));
                w.paint_quad(fill(Bounds::new(c.p(wx, 0.885), size(px(bw * 0.016), px(bh * 0.04))), hsla(0.12, 0.95, 0.76, 0.8 * k)).corner_radii(px(3.0)));
            }

            // 3. Astrolabe emas astronomis rinci di kanan atas (0.84, 0.22): 3 cincin kalibrasi berputar, penunjuk derajat & bintang pusat
            let ac = c.p(0.84, 0.22);
            let ar = m * 0.102;
            c.glow(w, ac, ar * 1.65, Hsla { a: 0.18 * k, ..gold });
            // Cincin luar + 24 garis skala derajat
            arc_stroke(w, ac, ar, ar, 0.0, TAU, 0.0, 2.2, gold);
            arc_stroke(w, ac, ar * 0.84, ar * 0.84, secs * 0.18, secs * 0.18 + PI * 1.7, 0.0, 1.6, Hsla { a: 0.7 * k, ..gold });
            arc_stroke(w, ac, ar * 0.62, ar * 0.62, -secs * 0.28, -secs * 0.28 + PI * 1.55, 0.0, 1.4, hsla(0.53, 0.8, 0.78, 0.62 * k));
            arc_stroke(w, ac, ar * 0.92, ar * 0.42, 0.0, TAU, secs * 0.14 - 0.3, 1.2, Hsla { a: 0.48 * k, ..gold });
            let mut tpb = PathBuilder::stroke(px(1.1));
            for i in 0..24 {
                let a = i as f32 * TAU / 24.0;
                let inner = if i % 6 == 0 { 0.86 } else { 0.92 };
                tpb.move_to(rot_pt(ac, ar * inner, 0.0, a));
                tpb.line_to(rot_pt(ac, ar, 0.0, a));
            }
            // Penunjuk alidade berputar pelan
            let ptr_a = secs * 0.22 - 0.5;
            tpb.move_to(rot_pt(ac, -ar * 0.92, 0.0, ptr_a));
            tpb.line_to(rot_pt(ac, ar * 0.92, 0.0, ptr_a));
            if let Ok(path) = tpb.build() {
                w.paint_path(path, gold);
            }
            // Bintang pusat astrolabe
            star_poly(w, ac, ar * 0.24, ar * 0.09, 8, secs * 0.12, Hsla { l: 0.84, ..gold });

            // 4. Debu emas naik lembut di tepi
            c.rising(w, 26, 0.022, 0.036, 0.9, 1.6, hsla(0.12, 0.92, 0.78, 0.58 * k), 896);
        }

        _ => return false,
    }
    true
}
