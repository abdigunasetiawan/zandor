//! Adegan latar kategori Luar Angkasa & Kosmos (10 adegan rinci).
use super::{agrad, arc_stroke, clear, dot, ellipse, hgrad, poly, rnd, rot_ellipse, star_poly, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Pixels, Point, Window};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Putar koordinat lokal `(x, y)` mengelilingi pusat `c` sebesar `rot` radian.
fn rot_pt(c: Point<Pixels>, x: f32, y: f32, rot: f32) -> Point<Pixels> {
    let (cr, sr) = (rot.cos(), rot.sin());
    point(c.x + px(x * cr - y * sr), c.y + px(x * sr + y * cr))
}

/// Garis tipis tunggal antara dua titik (untuk antena, bingkai, meteor, kisi panel).
fn stroke_line(w: &mut Window, a: Point<Pixels>, b: Point<Pixels>, width: f32, col: Hsla) {
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(a);
    pb.line_to(b);
    if let Ok(path) = pb.build() {
        w.paint_path(path, col);
    }
}

/// Sabit bayangan sisi malam planet berbentuk elips (tepat mengikuti bola bulat maupun planet pepat seperti Saturnus/Phobos).
fn planet_shadow_elliptical(w: &mut Window, c: Point<Pixels>, rx: f32, ry: f32, rot: f32, term: f32, col: Hsla) {
    let n = 18;
    let mut pts = Vec::with_capacity(n * 2 + 2);
    for i in 0..=n {
        let a = -FRAC_PI_2 + PI * i as f32 / n as f32;
        pts.push(rot_pt(c, a.cos() * rx, a.sin() * ry, rot));
    }
    for i in (0..=n).rev() {
        let a = -FRAC_PI_2 + PI * i as f32 / n as f32;
        pts.push(rot_pt(c, a.cos() * rx * term, a.sin() * ry, rot));
    }
    poly(w, &pts, col);
}

/// Sabit bayangan sisi malam planet yang tepat mengikuti tepi bola berjari-jari `r`.
/// `term` mengatur lebar bayangan (`0.35` = sabit tipis, `0.0` = separuh, `-0.25` = sebagian besar gelap).
fn planet_shadow(w: &mut Window, c: Point<Pixels>, r: f32, rot: f32, term: f32, col: Hsla) {
    planet_shadow_elliptical(w, c, r, r, rot, term, col);
}

/// Kawah permukaan rinci dengan cincin tepi terang, dasar cekung, dan dinding bayangan dalam.
fn draw_crater(w: &mut Window, pt: Point<Pixels>, rx: f32, ry: f32, rim: Hsla, floor: Hsla, shadow: Hsla) {
    ellipse(w, point(pt.x + px(rx * 0.05), pt.y + px(ry * 0.08)), rx * 1.08, ry * 1.12, rim);
    ellipse(w, pt, rx, ry, floor);
    arc_stroke(
        w,
        point(pt.x - px(rx * 0.05), pt.y - px(ry * 0.08)),
        rx * 0.78,
        ry * 0.72,
        PI * 1.06,
        PI * 1.92,
        0.,
        (ry * 0.36).max(1.4),
        shadow,
    );
    arc_stroke(w, pt, rx * 0.96, ry * 0.94, 0.18, PI - 0.18, 0., 1.1, rim);
}

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::DeepSpace => {
            // 1. Langit luar angkasa gelap-indigo berlapis + pita debu kosmik diagonal tipis di tepi atas
            c.sky(w, hsla(0.69, 0.68, if dark { 0.12 } else { 0.46 }, if dark { 0.28 } else { 0.18 } * k), 0.9);
            c.sky(w, hsla(0.75, 0.62, if dark { 0.18 } else { 0.54 }, if dark { 0.16 } else { 0.12 } * k), 0.34);
            let band_col = hsla(0.73, 0.58, if dark { 0.52 } else { 0.58 }, if dark { 0.09 } else { 0.07 } * k);
            for (fx, fy, rx, ry, rot) in [
                (0.14f32, 0.14f32, bw * 0.22, bh * 0.042, -0.24f32),
                (0.38, 0.10, bw * 0.24, bh * 0.036, -0.22),
                (0.62, 0.07, bw * 0.22, bh * 0.034, -0.2),
            ] {
                rot_ellipse(w, c.p(fx, fy), rx, ry, rot, band_col);
                rot_ellipse(w, c.p(fx, fy), rx * 0.62, ry * 0.52, rot, hsla(0.58, 0.65, 0.68, 0.055 * k));
            }
            // taburan mikro-debu bintang sepanjang pita diagonal atas
            for i in 0..42u32 {
                let u = rnd(i, 551);
                let fx = 0.04 + u * 0.72;
                let fy = 0.16 - u * 0.11 + (rnd(i, 552) - 0.5) * 0.065;
                let a = (0.2 + rnd(i, 553) * 0.35) * k;
                dot(w, c.p(fx, fy), 0.55 + rnd(i, 554) * 0.65, hsla(0.6 + rnd(i, 555) * 0.15, 0.45, if dark { 0.88 } else { 0.45 }, a));
            }

            // 2. Bintang 2 lapis: jauh halus + dekat berwarna biru/emas/putih dengan star_sparkle
            let far_n = ((bw * bh) / 5200.).clamp(70., 210.) as u32;
            c.stars_rich(w, far_n, 0.92, 0.42, 550);
            c.stars_rich(w, (far_n / 3).max(28), 0.86, 0.72, 556);

            // 3. Gugus bintang jauh (star cluster) di sudut kiri bawah
            let cl = c.p(0.105, 0.855);
            c.glow_ellipse(w, cl, m * 0.14, m * 0.1, hsla(0.64, 0.72, if dark { 0.58 } else { 0.54 }, if dark { 0.22 } else { 0.14 } * k));
            c.glow(w, cl, m * 0.06, hsla(0.13, 0.75, 0.78, 0.18 * k));
            for i in 0..28u32 {
                let ang = rnd(i, 561) * TAU;
                let dist = rnd(i, 562).powf(1.55) * m * 0.088;
                let pt = point(cl.x + px(ang.cos() * dist), cl.y + px(ang.sin() * dist * 0.78));
                let tw = 0.55 + 0.45 * (secs * (0.7 + rnd(i, 563) * 1.4) + i as f32).sin();
                let hue = if i % 4 == 0 { 0.12 } else if i % 3 == 0 { 0.57 } else { 0.64 };
                let col = hsla(hue, 0.55, if dark { 0.9 } else { 0.48 }, (0.35 + rnd(i, 564) * 0.45) * tw * k);
                dot(w, pt, 0.6 + rnd(i, 565) * 1.15, col);
                if i < 4 {
                    c.star_sparkle(w, pt, 3.8 + i as f32 * 0.7, Hsla { a: col.a * 0.8, ..col });
                }
            }

            // 4. Planet gas raksasa biru-violet di kanan atas lengkap dengan cincin es tipis & 2 bulan
            let pl = c.p(0.865, 0.185);
            let pr = m * 0.056;
            let tilt = -0.34f32;
            c.glow(w, pl, pr * 2.5, hsla(0.64, 0.78, if dark { 0.58 } else { 0.54 }, if dark { 0.24 } else { 0.15 } * k));
            // bulan 1 & 2 (gambar yang berada di belakang planet lebih dulu)
            let m1_a = secs * 0.22 + 0.8;
            let m2_a = secs * 0.14 + 3.6;
            let m1_pt = rot_pt(pl, m1_a.cos() * pr * 2.15, m1_a.sin() * pr * 0.62, tilt);
            let m2_pt = rot_pt(pl, m2_a.cos() * pr * 2.75, m2_a.sin() * pr * 0.78, tilt + 0.12);
            let moon1_col = hsla(0.56, 0.45, if dark { 0.84 } else { 0.52 }, 0.78 * k);
            let moon2_col = hsla(0.11, 0.35, if dark { 0.78 } else { 0.48 }, 0.68 * k);
            if m1_a.sin() < 0. {
                dot(w, m1_pt, pr * 0.12, moon1_col);
            }
            if m2_a.sin() < 0. {
                dot(w, m2_pt, pr * 0.085, moon2_col);
            }
            // separuh belakang cincin es sangat tipis
            let ice_ring = hsla(0.54, 0.65, if dark { 0.84 } else { 0.55 }, 0.38 * k);
            let ice_soft = hsla(0.6, 0.6, if dark { 0.78 } else { 0.52 }, 0.2 * k);
            arc_stroke(w, pl, pr * 1.92, pr * 0.44, PI - 0.05, TAU + 0.05, tilt, 2.2, ice_soft);
            arc_stroke(w, pl, pr * 1.78, pr * 0.40, PI - 0.05, TAU + 0.05, tilt, 1.1, ice_ring);
            // bola planet gas raksasa + pita awan atmosfer melengkung
            let pl_top = hsla(0.61, 0.72, if dark { 0.62 } else { 0.54 }, 0.86 * k);
            let pl_bot = hsla(0.74, 0.65, if dark { 0.34 } else { 0.38 }, 0.9 * k);
            dot(w, pl, pr, agrad(140., pl_top, pl_bot));
            for (oy, bw_f, col) in [
                (-0.46f32, 0.84f32, hsla(0.56, 0.68, if dark { 0.74 } else { 0.6 }, 0.28 * k)),
                (-0.14, 0.97, hsla(0.71, 0.62, if dark { 0.62 } else { 0.5 }, 0.32 * k)),
                (0.18, 0.95, hsla(0.58, 0.7, if dark { 0.68 } else { 0.56 }, 0.28 * k)),
                (0.46, 0.82, hsla(0.76, 0.6, if dark { 0.48 } else { 0.44 }, 0.3 * k)),
            ] {
                let band_c = rot_pt(pl, 0., oy * pr, tilt);
                rot_ellipse(w, band_c, pr * bw_f * 0.96, pr * 0.11, tilt, col);
            }
            // pusaran badai kecil di atmosfer + sabit bayangan sisi gelap + kilau tepi terang
            rot_ellipse(w, rot_pt(pl, -pr * 0.24, pr * 0.14, tilt), pr * 0.16, pr * 0.085, tilt, hsla(0.53, 0.75, 0.84, 0.36 * k));
            planet_shadow(w, pl, pr, 0.42, 0.26, hsla(0.71, 0.58, if dark { 0.07 } else { 0.22 }, if dark { 0.68 } else { 0.42 } * k));
            arc_stroke(w, pl, pr * 0.97, pr * 0.97, PI * 0.78, PI * 1.56, 0.25, 1.5, hsla(0.55, 0.8, 0.88, 0.42 * k));
            // separuh depan cincin es melintas di depan planet
            arc_stroke(w, pl, pr * 1.92, pr * 0.44, -0.05, PI + 0.05, tilt, 2.2, ice_soft);
            arc_stroke(w, pl, pr * 1.78, pr * 0.40, -0.05, PI + 0.05, tilt, 1.2, Hsla { a: 0.5 * k, ..ice_ring });
            if m1_a.sin() >= 0. {
                c.glow(w, m1_pt, pr * 0.32, hsla(0.56, 0.7, 0.8, 0.22 * k));
                dot(w, m1_pt, pr * 0.12, moon1_col);
            }
            if m2_a.sin() >= 0. {
                dot(w, m2_pt, pr * 0.085, moon2_col);
            }

            // 5. Siluet asteroid melayang & berputar perlahan melintasi ruang (wrap mulus lewat c.wrap_x)
            let rock_col = hsla(0.67, 0.2, if dark { 0.28 } else { 0.42 }, if dark { 0.58 } else { 0.36 } * k);
            let rock_hi = hsla(0.6, 0.3, if dark { 0.58 } else { 0.62 }, 0.35 * k);
            for (idx, (ax, ay, sz, spin_spd, drift_spd)) in [
                (0.055f32, 0.34f32, 7.5f32, 0.18f32, 0.0058f32),
                (0.135, 0.48, 5.2, -0.25, -0.0046),
                (0.075, 0.62, 6.4, 0.14, 0.0052),
                (0.84, 0.74, 4.4, -0.2, -0.0042),
            ]
            .into_iter()
            .enumerate()
            {
                let fx = c.wrap_x(ax, drift_spd, 0.06);
                let fy = ay + 0.014 * (secs * 0.28 + idx as f32 * 1.9).sin();
                // redam halus saat melintasi area baca tengah
                let edge_x = ((0.25 - fx).max(fx - 0.75) / 0.08).clamp(0.0, 1.0);
                let vis = 0.25 + 0.75 * edge_x;
                let ac = c.p(fx, fy);
                let ang = secs * spin_spd + idx as f32 * 1.4;
                let mut pts = Vec::with_capacity(7);
                for v in 0..7u32 {
                    let va = ang + v as f32 * TAU / 7.;
                    let rad = sz * (0.72 + rnd(idx as u32 * 13 + v, 568) * 0.45);
                    pts.push(point(ac.x + px(va.cos() * rad), ac.y + px(va.sin() * rad * 0.82)));
                }
                poly(w, &pts, Hsla { a: rock_col.a * vis, ..rock_col });
                dot(w, point(ac.x - px(sz * 0.22), ac.y - px(sz * 0.22)), sz * 0.24, Hsla { a: rock_hi.a * vis, ..rock_hi });
            }

            // 6. Satelit / probe mungil melintas halus di sepertiga atas + bintang jatuh berkala
            let prb_x = c.wrap_x(0.18, 0.016, 0.12);
            let prb_y = 0.085 + 0.025 * (prb_x * 3.2).sin();
            let prb = c.p(prb_x, prb_y);
            let p_rot = 0.22f32;
            let wing = hsla(0.58, 0.72, if dark { 0.65 } else { 0.48 }, 0.62 * k);
            let body = hsla(0.12, 0.6, if dark { 0.8 } else { 0.55 }, 0.75 * k);
            // sayap panel surya kiri-kanan + antena piringan + lampu suar berkedip
            for side in [-1.0f32, 1.0] {
                let p0 = rot_pt(prb, side * 3.5, -2.0, p_rot);
                let p1 = rot_pt(prb, side * 12.5, -2.0, p_rot);
                let p2 = rot_pt(prb, side * 12.5, 2.0, p_rot);
                let p3 = rot_pt(prb, side * 3.5, 2.0, p_rot);
                poly(w, &[p0, p1, p2, p3], wing);
            }
            dot(w, prb, 2.4, body);
            stroke_line(w, prb, rot_pt(prb, 0., 5.5, p_rot), 1.0, body);
            let p_blink = 0.35 + 0.65 * ((secs * 2.8).sin() * 0.5 + 0.5);
            dot(w, rot_pt(prb, 0., -2.8, p_rot), 1.5, hsla(0.38, 0.9, 0.72, 0.85 * p_blink * k));
            c.shooting_star(w, 11.5, hsla(0.56, 0.72, 0.9, 0.72 * k), 569);
        }

        Scene::Nebula => {
            // 1. Langit kosmos dalam + 2 lapis bintang muda biru-putih berkilau
            c.sky(w, hsla(0.77, 0.62, if dark { 0.13 } else { 0.48 }, if dark { 0.28 } else { 0.18 } * k), 0.88);
            let star_n = ((bw * bh) / 6000.).clamp(75., 185.) as u32;
            c.stars_rich(w, star_n, 0.9, 0.58, 560);
            c.stars_rich(w, 36, 0.82, 0.78, 567);

            // 2. Awan nebula multi-warna berlapis di keempat sudut/tepi (tengah 0.22..0.78 tetap tenang)
            let p1 = 0.9 + 0.1 * (secs * 0.42).sin();
            let p2 = 0.9 + 0.1 * (secs * 0.36 + 2.1).cos();
            let na = if dark { 1.0 } else { 0.65 };
            // kiri atas: magenta-ungu + inti rose
            c.glow_ellipse(w, c.p(0.11, 0.2), bw * 0.2 * p1, bh * 0.24 * p1, hsla(0.86, 0.82, 0.56, 0.26 * na * k));
            c.glow_ellipse(w, c.p(0.17, 0.12), bw * 0.13, bh * 0.15, hsla(0.76, 0.78, 0.54, 0.2 * na * k));
            c.cloud(w, 0.09, 0.22, bw * 0.11 * p1, bh * 0.08 * p1, hsla(0.91, 0.8, 0.64, 0.22 * na * k));
            // kanan atas: cyan-toska + biru elektrik
            c.glow_ellipse(w, c.p(0.89, 0.21), bw * 0.21 * p2, bh * 0.25 * p2, hsla(0.52, 0.84, 0.56, 0.25 * na * k));
            c.glow_ellipse(w, c.p(0.82, 0.12), bw * 0.12, bh * 0.14, hsla(0.6, 0.8, 0.58, 0.18 * na * k));
            c.cloud(w, 0.91, 0.23, bw * 0.11 * p2, bh * 0.085 * p2, hsla(0.49, 0.85, 0.64, 0.22 * na * k));
            // kiri bawah: emas-persik hangat + nila
            c.glow_ellipse(w, c.p(0.11, 0.82), bw * 0.19 * p2, bh * 0.23 * p2, hsla(0.08, 0.82, 0.58, 0.23 * na * k));
            c.cloud(w, 0.14, 0.77, bw * 0.095, bh * 0.075, hsla(0.12, 0.85, 0.66, 0.2 * na * k));
            // kanan bawah: nila-violet + magenta-emas
            c.glow_ellipse(w, c.p(0.89, 0.82), bw * 0.2 * p1, bh * 0.24 * p1, hsla(0.74, 0.78, 0.54, 0.24 * na * k));
            c.cloud(w, 0.86, 0.78, bw * 0.1, bh * 0.075, hsla(0.94, 0.78, 0.62, 0.2 * na * k));

            // 3. Pilar debu kosmik (Pillars of Creation siluet gelap-berpijar tepi) di kiri bawah & kanan bawah
            let pillar_dark = hsla(0.76, 0.36, if dark { 0.11 } else { 0.38 }, if dark { 0.72 } else { 0.19 } * k);
            let pillar_mid = hsla(0.82, 0.42, if dark { 0.2 } else { 0.46 }, if dark { 0.48 } else { 0.15 } * k);
            // pilar kiri bawah (3 jari menjulang miring ke kanan-atas)
            let left_pillars: [(&[(f32, f32)], Hsla); 2] = [
                (
                    &[
                        (0.0, 1.0), (0.0, 0.62), (0.035, 0.56), (0.062, 0.58), (0.085, 0.68),
                        (0.112, 0.64), (0.135, 0.69), (0.145, 0.82), (0.185, 0.79), (0.205, 0.86), (0.22, 1.0),
                    ],
                    hsla(0.11, 0.9, if dark { 0.74 } else { 0.55 }, 0.48 * k),
                ),
                (
                    &[
                        (0.78, 1.0), (0.805, 0.86), (0.832, 0.76), (0.86, 0.79), (0.885, 0.65),
                        (0.915, 0.6), (0.942, 0.64), (0.968, 0.55), (1.0, 0.6), (1.0, 1.0),
                    ],
                    hsla(0.51, 0.88, if dark { 0.74 } else { 0.52 }, 0.46 * k),
                ),
            ];
            for (ridge, rim_col) in left_pillars {
                let pts: Vec<Point<Pixels>> = ridge.iter().map(|&(fx, fy)| c.p(fx, fy)).collect();
                poly(w, &pts, vgrad(pillar_mid, pillar_dark));
                // tepi terionisasi berpijar di puncak pilar
                let mut pb = PathBuilder::stroke(px(2.4));
                let mut pb_glow = PathBuilder::stroke(px(6.5));
                for (j, &(fx, fy)) in ridge.iter().enumerate() {
                    if fy >= 0.99 {
                        continue;
                    }
                    let pt = c.p(fx, fy);
                    if j == 1 || (j > 1 && ridge[j - 1].1 >= 0.99) {
                        pb.move_to(pt);
                        pb_glow.move_to(pt);
                    } else {
                        pb.line_to(pt);
                        pb_glow.line_to(pt);
                    }
                }
                if let Ok(path) = pb_glow.build() {
                    w.paint_path(path, Hsla { a: rim_col.a * 0.35, ..rim_col });
                }
                if let Ok(path) = pb.build() {
                    w.paint_path(path, rim_col);
                }
            }
            // gumpalan kepala pilar organik (bok globules)
            for (fx, fy, rx, ry) in [
                (0.048f32, 0.585f32, 16.0f32, 12.0f32),
                (0.118, 0.665, 13., 10.),
                (0.91, 0.625, 16., 12.),
                (0.842, 0.775, 13., 10.),
            ] {
                ellipse(w, c.p(fx, fy), rx, ry, pillar_mid);
            }

            // 4. Bintang pusat muda memancarkan halo kuat + kilau silang di gugus nebula
            for (idx, (fx, fy, hue, sz)) in [
                (0.125f32, 0.19f32, 0.56f32, 1.0f32),
                (0.875, 0.21, 0.52, 0.92),
                (0.08, 0.53, 0.12, 0.72),
                (0.92, 0.55, 0.88, 0.68),
            ]
            .into_iter()
            .enumerate()
            {
                let tw = 0.78 + 0.22 * (secs * (1.1 + idx as f32 * 0.35) + idx as f32 * 1.8).sin();
                let sp = c.p(fx, fy);
                let sc = hsla(hue, 0.75, if dark { 0.88 } else { 0.56 }, 1.);
                c.glow(w, sp, m * 0.065 * sz * tw, Hsla { a: 0.32 * k, ..sc });
                star_poly(w, sp, 10.5 * sz * tw, 1.9 * sz, 4, 0., Hsla { a: 0.72 * k, ..sc });
                star_poly(w, sp, 6.2 * sz * tw, 1.4 * sz, 4, std::f32::consts::FRAC_PI_4, Hsla { a: 0.45 * k, ..sc });
                dot(w, sp, 2.4 * sz, hsla(hue, 0.25, 0.98, 0.92 * k));
            }

            // 5. Debu bintang berkilau naik, untaian bintang parallax melintas, & meteor jauh
            c.rising(w, 26, 0.012, 0.022, 0.8, 1.5, hsla(0.54, 0.65, if dark { 0.88 } else { 0.52 }, 0.46 * k), 569);
            c.rising(w, 16, 0.01, 0.018, 0.9, 1.3, hsla(0.11, 0.8, if dark { 0.84 } else { 0.54 }, 0.42 * k), 571);
            for i in 0..10u32 {
                let spd = 0.004 + rnd(i, 573) * 0.006;
                let fx = c.wrap_x(rnd(i, 574) * 1.1, if i % 2 == 0 { spd } else { -spd }, 0.05);
                let fy = if i < 5 { 0.08 + rnd(i, 575) * 0.16 } else { 0.8 + rnd(i, 575) * 0.15 };
                let tw = 0.45 + 0.55 * (secs * (0.7 + rnd(i, 576)) + i as f32).sin();
                let hue = if i % 2 == 0 { 0.53 } else { 0.88 };
                let pt = c.p(fx, fy);
                c.glow_ellipse(w, pt, 14., 4.5, hsla(hue, 0.75, if dark { 0.74 } else { 0.56 }, 0.16 * tw * k));
                dot(w, pt, 1.1 + rnd(i, 577) * 0.9, hsla(hue, 0.5, if dark { 0.94 } else { 0.56 }, 0.58 * tw * k));
            }
            c.shooting_star(w, 10.5, hsla(0.54, 0.82, 0.9, 0.74 * k), 572);
        }

        Scene::MoonSurface => {
            // 1. Langit hitam-nila berbintang sangat tajam
            c.sky(w, hsla(0.65, 0.48, if dark { 0.1 } else { 0.44 }, if dark { 0.28 } else { 0.18 } * k), 0.76);
            let sn = ((bw * bh) / 6200.).clamp(70., 175.) as u32;
            c.stars_rich(w, sn, 0.72, 0.68, 570);
            c.stars_rich(w, 24, 0.55, 0.85, 574);
            c.shooting_star(w, 12.0, hsla(0.6, 0.35, 0.94, 0.72 * k), 575);
            // Modul komando / satelit bulan mengorbit melintasi langit berbintang + lampu navigasi berkedip
            let sat_x = c.wrap_x(0.22, 0.013, 0.08);
            let sat_y = 0.12 + 0.022 * (sat_x * PI).sin();
            let sat = c.p(sat_x, sat_y);
            let sat_col = hsla(0.6, 0.16, if dark { 0.82 } else { 0.42 }, 0.76 * k);
            let sat_pan = hsla(0.58, 0.65, if dark { 0.6 } else { 0.46 }, 0.62 * k);
            stroke_line(w, point(sat.x - px(10.), sat.y), point(sat.x + px(10.), sat.y), 1.1, sat_col);
            w.paint_quad(fill(Bounds::new(point(sat.x - px(10.5), sat.y - px(2.2)), size(px(5.5), px(4.4))), sat_pan));
            w.paint_quad(fill(Bounds::new(point(sat.x + px(5.0), sat.y - px(2.2)), size(px(5.5), px(4.4))), sat_pan));
            w.paint_quad(fill(Bounds::new(point(sat.x - px(3.5), sat.y - px(2.0)), size(px(5.5), px(4.0))), sat_col).corner_radii(px(1.)));
            poly(w, &[point(sat.x + px(2.0), sat.y - px(2.0)), point(sat.x + px(5.0), sat.y), point(sat.x + px(2.0), sat.y + px(2.0))], sat_col);
            let nav = 0.25 + 0.75 * ((secs * 2.6).sin() * 0.5 + 0.5);
            c.glow(w, point(sat.x, sat.y - px(3.)), 5.5, hsla(0.02, 0.92, 0.62, 0.35 * nav * k));
            dot(w, point(sat.x, sat.y - px(3.)), 1.3, hsla(0.02, 0.95, 0.7, 0.9 * nav * k));

            // 2. Bumi di kanan atas super detail (atmosfer, lautan, 3 benua, pusaran awan, sabit malam)
            let ec = c.p(0.86, 0.175);
            let er = m * 0.056;
            c.glow(w, ec, er * 2.45, hsla(0.56, 0.86, if dark { 0.64 } else { 0.56 }, if dark { 0.34 } else { 0.2 } * k));
            // lautan biru Bumi
            dot(w, ec, er, agrad(135., hsla(0.56, 0.78, if dark { 0.58 } else { 0.52 }, 0.92 * k), hsla(0.62, 0.74, if dark { 0.32 } else { 0.36 }, 0.95 * k)));
            // 3 gumpalan benua hijau-oker
            let land_g = hsla(0.35, 0.52, if dark { 0.46 } else { 0.44 }, 0.76 * k);
            let land_o = hsla(0.11, 0.48, if dark { 0.56 } else { 0.52 }, 0.65 * k);
            rot_ellipse(w, point(ec.x - px(er * 0.34), ec.y - px(er * 0.26)), er * 0.34, er * 0.22, -0.45, land_g);
            rot_ellipse(w, point(ec.x - px(er * 0.18), ec.y - px(er * 0.04)), er * 0.22, er * 0.14, 0.25, land_o);
            rot_ellipse(w, point(ec.x + px(er * 0.08), ec.y + px(er * 0.32)), er * 0.28, er * 0.17, 0.35, land_g);
            rot_ellipse(w, point(ec.x + px(er * 0.26), ec.y - px(er * 0.34)), er * 0.22, er * 0.13, -0.25, land_g);
            // pusaran awan putih tipis melengkung
            let cld = hsla(0.57, 0.25, 0.97, 0.52 * k);
            arc_stroke(w, point(ec.x - px(er * 0.12), ec.y - px(er * 0.1)), er * 0.62, er * 0.28, -0.8, 1.4, -0.35, 2.2, cld);
            arc_stroke(w, point(ec.x - px(er * 0.22), ec.y + px(er * 0.24)), er * 0.46, er * 0.2, 0.2, 2.4, 0.3, 1.8, Hsla { a: 0.44 * k, ..cld });
            rot_ellipse(w, point(ec.x - px(er * 0.36), ec.y + px(er * 0.08)), er * 0.22, er * 0.08, -0.5, Hsla { a: 0.48 * k, ..cld });
            // bayangan sabit di sisi malam Bumi + garis atmosfer biru-cyan terang di tepi siang
            planet_shadow(w, ec, er, 0.28, 0.18, hsla(0.65, 0.55, if dark { 0.06 } else { 0.2 }, if dark { 0.74 } else { 0.45 } * k));
            arc_stroke(w, ec, er * 1.01, er * 1.01, PI * 0.68, PI * 1.64, 0.12, 2.0, hsla(0.54, 0.92, 0.8, 0.68 * k));

            // 3. 3 lapis punggungan pegunungan bulan di kiri & kanan (tengah rendah & tenang)
            let far_r = hsla(0.62, 0.14, if dark { 0.32 } else { 0.58 }, if dark { 0.3 } else { 0.14 } * k);
            let mid_r = hsla(0.62, 0.12, if dark { 0.4 } else { 0.52 }, if dark { 0.38 } else { 0.17 } * k);
            let near_r = hsla(0.63, 0.1, if dark { 0.48 } else { 0.48 }, if dark { 0.46 } else { 0.2 } * k);
            let reg_bot = hsla(0.63, 0.1, if dark { 0.24 } else { 0.56 }, if dark { 0.32 } else { 0.14 } * k);
            // lapis jauh
            c.mountain_ridge(w, &[(0.0, 0.76), (0.06, 0.71), (0.12, 0.75), (0.19, 0.79), (0.27, 0.87), (0.31, 0.94)], far_r, clear(far_r));
            c.mountain_ridge(w, &[(0.69, 0.94), (0.75, 0.84), (0.82, 0.75), (0.89, 0.69), (0.95, 0.73), (1.0, 0.77)], far_r, clear(far_r));
            // lapis tengah
            c.mountain_ridge(w, &[(0.0, 0.81), (0.05, 0.77), (0.11, 0.81), (0.18, 0.84), (0.25, 0.92)], mid_r, reg_bot);
            c.mountain_ridge(w, &[(0.74, 0.93), (0.8, 0.85), (0.87, 0.79), (0.94, 0.77), (1.0, 0.82)], mid_r, reg_bot);
            // lapis dekat
            c.mountain_ridge(w, &[(0.0, 0.86), (0.08, 0.84), (0.16, 0.88), (0.24, 0.93)], near_r, reg_bot);
            c.mountain_ridge(w, &[(0.76, 0.93), (0.84, 0.87), (0.92, 0.84), (1.0, 0.87)], near_r, reg_bot);
            c.ground(w, hsla(0.62, 0.1, if dark { 0.44 } else { 0.56 }, if dark { 0.34 } else { 0.18 } * k), 0.11);

            // 4. 7 kawah rinci di kiri & kanan bawah + bebatuan regolith kecil
            let rim = hsla(0.6, 0.1, if dark { 0.76 } else { 0.72 }, 0.36 * k);
            let floor = hsla(0.62, 0.1, if dark { 0.32 } else { 0.52 }, 0.42 * k);
            let shad = hsla(0.64, 0.16, if dark { 0.12 } else { 0.32 }, 0.52 * k);
            for (fx, fy, rx) in [
                (0.055f32, 0.945f32, 18.0f32),
                (0.145, 0.965, 12.5),
                (0.21, 0.93, 9.0),
                (0.095, 0.895, 8.0),
                (0.81, 0.955, 11.5),
                (0.885, 0.94, 17.0),
                (0.955, 0.905, 11.0),
            ] {
                draw_crater(w, c.p(fx, fy), rx, rx * 0.38, rim, floor, shad);
            }
            for i in 0..16u32 {
                let left_side = i % 2 == 0;
                let fx = if left_side { 0.02 + rnd(i, 576) * 0.2 } else { 0.78 + rnd(i, 576) * 0.2 };
                let fy = 0.89 + rnd(i, 577) * 0.095;
                let r = 1.6 + rnd(i, 578) * 2.6;
                rot_ellipse(w, c.p(fx, fy), r * 1.25, r * 0.75, rnd(i, 579), floor);
                dot(w, point(c.p(fx, fy).x - px(r * 0.25), c.p(fx, fy).y - px(r * 0.25)), r * 0.35, rim);
            }

            // 5. Siluet modul pendarat (Lunar Lander), bendera kecil & jejak kaki di sudut kiri bawah
            let lm = c.p(0.088, 0.855);
            let gold = hsla(0.11, 0.72, if dark { 0.58 } else { 0.46 }, 0.74 * k);
            let sil = hsla(0.62, 0.15, if dark { 0.22 } else { 0.34 }, 0.76 * k);
            let hi = hsla(0.6, 0.15, if dark { 0.78 } else { 0.6 }, 0.62 * k);
            // 4 kaki penyangga + bantalan pendarat
            for (dx, pad_dx) in [(-9.0f32, -16.0f32), (-3.5, -7.0), (3.5, 7.0), (9.0, 16.0)] {
                stroke_line(w, point(lm.x + px(dx), lm.y + px(3.)), point(lm.x + px(pad_dx), lm.y + px(15.)), 1.4, sil);
                ellipse(w, point(lm.x + px(pad_dx), lm.y + px(15.5)), 2.8, 1.1, hi);
            }
            // tahap turun (emas) & kabin naik oktagonal
            poly(w, &[
                point(lm.x - px(10.), lm.y + px(4.)),
                point(lm.x - px(8.), lm.y - px(4.)),
                point(lm.x + px(8.), lm.y - px(4.)),
                point(lm.x + px(10.), lm.y + px(4.)),
            ], gold);
            poly(w, &[
                point(lm.x - px(7.), lm.y - px(4.)),
                point(lm.x - px(5.5), lm.y - px(12.)),
                point(lm.x + px(5.5), lm.y - px(12.)),
                point(lm.x + px(7.), lm.y - px(4.)),
            ], sil);
            // jendela segitiga kecil & piringan antena di atas modul
            dot(w, point(lm.x + px(2.5), lm.y - px(8.5)), 1.6, hsla(0.55, 0.7, 0.78, 0.75 * k));
            stroke_line(w, point(lm.x - px(2.), lm.y - px(12.)), point(lm.x - px(3.), lm.y - px(17.)), 1.1, hi);
            arc_stroke(w, point(lm.x - px(3.), lm.y - px(18.)), 4.2, 2.2, 0.3, PI - 0.3, -0.35, 1.3, hi);
            // bendera kecil dengan palang atas + jejak kaki dari modul ke bendera
            let fl = c.p(0.155, 0.875);
            stroke_line(w, fl, point(fl.x, fl.y - px(19.)), 1.3, hi);
            stroke_line(w, point(fl.x, fl.y - px(19.)), point(fl.x + px(12.), fl.y - px(19.)), 1.1, hi);
            let wf = 0.8 * (secs * 0.7).sin();
            poly(w, &[
                point(fl.x, fl.y - px(19.)),
                point(fl.x + px(12.), fl.y - px(18.5 - wf * 0.5)),
                point(fl.x + px(11.5), fl.y - px(11.5 - wf * 0.5)),
                point(fl.x, fl.y - px(12.)),
            ], hsla(0.02, 0.7, if dark { 0.62 } else { 0.5 }, 0.72 * k));
            poly(w, &[
                point(fl.x, fl.y - px(19.)),
                point(fl.x + px(5.2), fl.y - px(18.8)),
                point(fl.x + px(5.2), fl.y - px(15.2)),
                point(fl.x, fl.y - px(15.2)),
            ], hsla(0.62, 0.72, 0.45, 0.8 * k));
            for step in 0..6u32 {
                let t = step as f32 / 5.;
                let fx = 0.106 + t * 0.044;
                let fy = 0.872 + (step % 2) as f32 * 0.0045;
                ellipse(w, c.p(fx, fy), 2.0, 0.95, shad);
            }

            // 6. Antena reflektor / retroreflektor kecil di kanan bawah
            let ant = c.p(0.915, 0.862);
            stroke_line(w, point(ant.x, ant.y - px(6.)), point(ant.x - px(7.), ant.y + px(8.)), 1.2, sil);
            stroke_line(w, point(ant.x, ant.y - px(6.)), point(ant.x + px(7.), ant.y + px(8.)), 1.2, sil);
            stroke_line(w, point(ant.x, ant.y - px(6.)), point(ant.x, ant.y + px(7.)), 1.2, sil);
            arc_stroke(w, point(ant.x - px(2.), ant.y - px(11.)), 8.5, 5.5, 0.25, PI - 0.25, 0.55, 2.0, hi);
            stroke_line(w, point(ant.x - px(2.), ant.y - px(11.)), point(ant.x - px(7.), ant.y - px(16.)), 1.0, hi);
            let led = 0.35 + 0.65 * ((secs * 1.9).sin() * 0.5 + 0.5);
            dot(w, point(ant.x - px(7.), ant.y - px(16.)), 1.7, hsla(0.52, 0.9, 0.72, 0.82 * led * k));
            // Kilau halus debu regolith melayang sangat pelan di tepi permukaan bulan
            c.rising(w, 14, 0.008, 0.014, 0.6, 0.9, hsla(0.6, 0.22, if dark { 0.88 } else { 0.52 }, 0.32 * k), 579);
        }

        Scene::Mars => {
            // 1. Langit senja Mars berdebu salmon-karat + bintang redup di atas
            c.sky(w, hsla(0.035, 0.62, if dark { 0.22 } else { 0.62 }, if dark { 0.28 } else { 0.19 } * k), 0.7);
            c.sky(w, hsla(0.065, 0.55, if dark { 0.32 } else { 0.7 }, if dark { 0.14 } else { 0.1 } * k), 0.36);
            c.stars_rich(w, 42, 0.36, 0.42, 580);

            // 2. Matahari kecil pucat berhalo kebiruan (khas sunset Mars!) di kiri atas
            let msun = c.p(0.135, 0.175);
            let sr = m * 0.017;
            c.glow_ellipse(w, msun, sr * 8.5, sr * 6.2, hsla(0.57, 0.62, if dark { 0.62 } else { 0.68 }, if dark { 0.28 } else { 0.2 } * k));
            c.glow(w, msun, sr * 3.8, hsla(0.55, 0.55, if dark { 0.8 } else { 0.78 }, 0.34 * k));
            dot(w, msun, sr, hsla(0.54, 0.22, 0.96, 0.88 * k));

            // 3. Phobos & Deimos berdetail kecil di kanan atas (bayangan elips cocok bentuk pepat Phobos) + probe orbit Mars
            let phobos = c.p(0.835, 0.145);
            let pr = m * 0.017;
            rot_ellipse(w, phobos, pr * 1.15, pr * 0.86, 0.28, hsla(0.07, 0.26, if dark { 0.72 } else { 0.55 }, 0.72 * k));
            dot(w, point(phobos.x - px(pr * 0.3), phobos.y - px(pr * 0.1)), pr * 0.28, hsla(0.05, 0.25, if dark { 0.42 } else { 0.38 }, 0.58 * k));
            planet_shadow_elliptical(w, phobos, pr * 1.15, pr * 0.86, 0.28, 0.15, hsla(0.04, 0.3, 0.18, 0.48 * k));
            let deimos = c.p(0.91, 0.215);
            rot_ellipse(w, deimos, m * 0.0095, m * 0.0072, -0.4, hsla(0.08, 0.28, if dark { 0.78 } else { 0.58 }, 0.62 * k));
            let mp_x = c.wrap_x(0.36, 0.015, 0.06);
            let mp_y = 0.09 + 0.018 * (mp_x * PI).sin();
            let mp = c.p(mp_x, mp_y);
            let mp_col = hsla(0.08, 0.35, if dark { 0.84 } else { 0.46 }, 0.72 * k);
            let mp_wing = hsla(0.58, 0.65, if dark { 0.62 } else { 0.46 }, 0.58 * k);
            for s in [-1.0f32, 1.0] {
                poly(w, &[
                    rot_pt(mp, s * 2.5, -1.6, 0.18),
                    rot_pt(mp, s * 9.5, -1.6, 0.18),
                    rot_pt(mp, s * 9.5, 1.6, 0.18),
                    rot_pt(mp, s * 2.5, 1.6, 0.18),
                ], mp_wing);
            }
            dot(w, mp, 2.0, mp_col);
            let mp_led = 0.25 + 0.75 * ((secs * 2.4).sin() * 0.5 + 0.5);
            dot(w, rot_pt(mp, 0., -2.6, 0.18), 1.4, hsla(0.08, 0.95, 0.72, 0.88 * mp_led * k));

            // 4. 3 lapis pegunungan & tebing kawah Olympus / Valles Marineris di kiri & kanan
            let rust_far = hsla(0.045, 0.54, if dark { 0.34 } else { 0.56 }, if dark { 0.3 } else { 0.15 } * k);
            let rust_mid = hsla(0.032, 0.58, if dark { 0.28 } else { 0.5 }, if dark { 0.4 } else { 0.18 } * k);
            let rust_near = hsla(0.022, 0.56, if dark { 0.22 } else { 0.44 }, if dark { 0.5 } else { 0.21 } * k);
            let rust_bot = hsla(0.02, 0.52, if dark { 0.14 } else { 0.46 }, if dark { 0.36 } else { 0.16 } * k);
            // Olympus Mons (lereng perisai lebar) di jauh kanan & tebing kawah di kiri
            c.mountain_ridge(w, &[(0.0, 0.76), (0.07, 0.7), (0.14, 0.71), (0.21, 0.79), (0.28, 0.9)], rust_far, clear(rust_far));
            c.mountain_ridge(w, &[(0.7, 0.92), (0.78, 0.8), (0.86, 0.7), (0.93, 0.68), (1.0, 0.71)], rust_far, clear(rust_far));
            // Valles Marineris (mesa datar bertingkat) di lapis tengah
            c.mountain_ridge(w, &[(0.0, 0.82), (0.04, 0.76), (0.12, 0.765), (0.15, 0.83), (0.24, 0.91)], rust_mid, rust_bot);
            c.mountain_ridge(w, &[(0.75, 0.92), (0.81, 0.83), (0.84, 0.75), (0.94, 0.755), (0.97, 0.81), (1.0, 0.82)], rust_mid, rust_bot);
            // puncak tebing dekat
            c.peak(w, 0.07, 0.13, 0.78, rust_near, None);
            c.peak(w, 0.94, 0.14, 0.76, rust_near, None);
            c.ground(w, hsla(0.028, 0.56, if dark { 0.26 } else { 0.5 }, if dark { 0.38 } else { 0.2 } * k), 0.12);

            // 5. Kawah dangkal & bebatuan Mars di sudut bawah
            let rim = hsla(0.06, 0.62, if dark { 0.54 } else { 0.64 }, 0.34 * k);
            let floor = hsla(0.025, 0.52, if dark { 0.22 } else { 0.44 }, 0.42 * k);
            let shad = hsla(0.015, 0.5, if dark { 0.1 } else { 0.28 }, 0.5 * k);
            for (fx, fy, rx) in [(0.055f32, 0.955f32, 16.0f32), (0.205, 0.95, 10.5), (0.84, 0.945, 15.0), (0.945, 0.92, 11.0)] {
                draw_crater(w, c.p(fx, fy), rx, rx * 0.35, rim, floor, shad);
            }
            for i in 0..14u32 {
                let fx = if i % 2 == 0 { 0.02 + rnd(i, 581) * 0.21 } else { 0.77 + rnd(i, 581) * 0.21 };
                let fy = 0.885 + rnd(i, 582) * 0.095;
                let r = 2.0 + rnd(i, 583) * 3.4;
                let pt = c.p(fx, fy);
                poly(w, &[
                    point(pt.x - px(r * 1.2), pt.y + px(r * 0.5)),
                    point(pt.x - px(r * 0.6), pt.y - px(r * 0.6)),
                    point(pt.x + px(r * 0.7), pt.y - px(r * 0.4)),
                    point(pt.x + px(r * 1.1), pt.y + px(r * 0.5)),
                ], floor);
                stroke_line(w, point(pt.x - px(r * 0.6), pt.y - px(r * 0.6)), point(pt.x + px(r * 0.7), pt.y - px(r * 0.4)), 1.0, rim);
            }

            // 6. Siluet wahana penjelajah (Mars Rover) di sudut kiri bawah + lampu status berkedip
            let rv = c.p(0.115, 0.892);
            let r_sil = hsla(0.04, 0.22, if dark { 0.16 } else { 0.28 }, 0.82 * k);
            let r_hi = hsla(0.08, 0.45, if dark { 0.76 } else { 0.58 }, 0.7 * k);
            // rangka suspensi rocker-bogie & 3 roda tampak samping
            stroke_line(w, point(rv.x - px(13.), rv.y + px(7.)), point(rv.x - px(6.), rv.y + px(1.)), 1.5, r_sil);
            stroke_line(w, point(rv.x - px(6.), rv.y + px(1.)), point(rv.x + px(2.), rv.y + px(7.)), 1.5, r_sil);
            stroke_line(w, point(rv.x + px(5.), rv.y + px(1.)), point(rv.x + px(13.), rv.y + px(7.)), 1.5, r_sil);
            for wx in [-13.0f32, 1.5, 13.0] {
                dot(w, point(rv.x + px(wx), rv.y + px(8.5)), 3.2, r_sil);
                dot(w, point(rv.x + px(wx), rv.y + px(8.5)), 1.2, r_hi);
            }
            // badan rover + dek panel surya + tiang kamera (mast) + antena
            poly(w, &[
                point(rv.x - px(14.), rv.y + px(1.)),
                point(rv.x - px(12.), rv.y - px(5.)),
                point(rv.x + px(12.), rv.y - px(5.)),
                point(rv.x + px(14.), rv.y + px(1.)),
            ], r_sil);
            poly(w, &[
                point(rv.x - px(18.), rv.y - px(5.5)),
                point(rv.x - px(15.), rv.y - px(7.5)),
                point(rv.x + px(6.), rv.y - px(7.5)),
                point(rv.x + px(4.), rv.y - px(5.5)),
            ], hsla(0.59, 0.55, if dark { 0.42 } else { 0.38 }, 0.76 * k));
            // tiang kamera + kepala ChemCam
            stroke_line(w, point(rv.x + px(7.), rv.y - px(5.)), point(rv.x + px(8.), rv.y - px(17.)), 1.8, r_sil);
            w.paint_quad(fill(Bounds::new(point(rv.x + px(5.), rv.y - px(21.)), size(px(8.), px(4.5))), r_sil).corner_radii(px(1.5)));
            dot(w, point(rv.x + px(11.5), rv.y - px(18.8)), 1.3, hsla(0.54, 0.85, 0.75, 0.8 * k));
            // antena belakang + lampu status berkedip pelan
            stroke_line(w, point(rv.x - px(11.), rv.y - px(5.)), point(rv.x - px(14.), rv.y - px(14.)), 1.1, r_hi);
            let blink = 0.25 + 0.75 * ((secs * 1.7).sin() * 0.5 + 0.5);
            c.glow(w, point(rv.x + px(1.), rv.y - px(3.)), 6.5, hsla(0.36, 0.9, 0.62, 0.35 * blink * k));
            dot(w, point(rv.x + px(1.), rv.y - px(3.)), 1.6, hsla(0.36, 0.9, 0.68, 0.9 * blink * k));

            // 7. Badai debu merah halus tertiup angin (mist_band + garisan angin debu horizontal + partikel miring)
            c.mist_band(w, 0.87, 0.014, 0.08, 0.55, hsla(0.045, 0.62, if dark { 0.48 } else { 0.64 }, if dark { 0.14 } else { 0.11 } * k), 0.4);
            c.mist_band(w, 0.92, 0.01, 0.07, 0.72, hsla(0.035, 0.58, if dark { 0.42 } else { 0.58 }, if dark { 0.16 } else { 0.12 } * k), 2.1);
            let streak_c = hsla(0.05, 0.66, if dark { 0.68 } else { 0.58 }, 0.24 * k);
            for i in 0..8u32 {
                let sx = c.wrap_x(rnd(i, 586) * 1.15, 0.055 + rnd(i, 587) * 0.04, 0.1);
                let sy = 0.78 + rnd(i, 588) * 0.19;
                let slen = bw * (0.045 + rnd(i, 589) * 0.055);
                let a = if sx > 0.24 && sx < 0.76 && sy < 0.87 { 0.45 } else { 1.0 };
                w.paint_quad(fill(Bounds::new(c.p(sx, sy), size(px(slen), px(1.3))), Hsla { a: streak_c.a * a, ..streak_c }).corner_radii(px(0.8)));
            }
            c.falling(w, 28, 0.015, 0.025, 0.8, 1.2, 0.075, hsla(0.055, 0.68, if dark { 0.72 } else { 0.58 }, 0.32 * k), 585);
        }

        Scene::Saturn => {
            // 1. Langit kosmos biru-tua bertabur bintang kaya
            c.sky(w, hsla(0.67, 0.6, if dark { 0.12 } else { 0.46 }, if dark { 0.28 } else { 0.18 } * k), 0.86);
            let sn = ((bw * bh) / 6000.).clamp(70., 180.) as u32;
            c.stars_rich(w, sn, 0.88, 0.6, 590);
            c.stars_rich(w, 28, 0.75, 0.82, 593);

            // 2. Awan debu es kosmik di tepi kiri bawah
            c.glow_ellipse(w, c.p(0.11, 0.84), bw * 0.18, bh * 0.16, hsla(0.58, 0.65, if dark { 0.55 } else { 0.56 }, if dark { 0.2 } else { 0.13 } * k));
            c.cloud(w, 0.09, 0.87, bw * 0.11, bh * 0.065, hsla(0.12, 0.55, if dark { 0.72 } else { 0.6 }, if dark { 0.14 } else { 0.1 } * k));

            // 3. Saturnus super detail di kanan atas (BELAKANG -> PLANET -> DEPAN untuk 3D nyata)
            let sc = c.p(0.835, 0.21);
            let r = m * 0.055;
            let tilt = -0.31f32;
            c.glow(w, sc, r * 2.9, hsla(0.11, 0.72, if dark { 0.66 } else { 0.58 }, if dark { 0.24 } else { 0.15 } * k));

            // posisi 3 bulan: Titan (berhalo oranye), Enceladus (putih berkilau), Mimas (kecil)
            let moons = [
                (secs * 0.13 + 0.5, 3.25f32, 0.92f32, r * 0.155, hsla(0.09, 0.82, if dark { 0.68 } else { 0.52 }, 0.88 * k), true, false),
                (secs * 0.26 + 2.4, 2.75, 0.72, r * 0.095, hsla(0.55, 0.32, 0.95, 0.9 * k), false, true),
                (secs * 0.38 + 4.8, 2.48, 0.64, r * 0.068, hsla(0.12, 0.18, if dark { 0.82 } else { 0.54 }, 0.76 * k), false, false),
            ];
            let paint_moon = |w: &mut Window, pt: Point<Pixels>, mr: f32, col: Hsla, titan: bool, enc: bool| {
                if titan {
                    c.glow(w, pt, mr * 2.8, hsla(0.09, 0.9, 0.62, 0.34 * k));
                }
                dot(w, pt, mr, col);
                if enc {
                    c.star_sparkle(w, pt, mr * 2.2, hsla(0.55, 0.55, 0.96, 0.65 * k));
                }
            };
            // gambar bulan yang sedang melintas di belakang Saturnus
            for &(ang, orx, ory, mr, col, titan, enc) in &moons {
                if ang.sin() < 0. {
                    paint_moon(w, rot_pt(sc, ang.cos() * r * orx, ang.sin() * r * ory, tilt), mr, col, titan, enc);
                }
            }

            // definisi pita cincin: C redup, B lebar cerah (2 sub-pita), celah Cassini gelap, A tajam, F tipis
            let ring_c = hsla(0.11, 0.38, if dark { 0.62 } else { 0.5 }, 0.24 * k);
            let ring_b1 = hsla(0.11, 0.62, if dark { 0.82 } else { 0.64 }, 0.58 * k);
            let ring_b2 = hsla(0.1, 0.58, if dark { 0.76 } else { 0.58 }, 0.52 * k);
            let cassini = hsla(0.67, 0.48, if dark { 0.09 } else { 0.35 }, if dark { 0.65 } else { 0.26 } * k);
            let ring_a = hsla(0.12, 0.44, if dark { 0.78 } else { 0.6 }, 0.48 * k);
            let ring_f = hsla(0.13, 0.35, if dark { 0.85 } else { 0.64 }, 0.26 * k);
            let draw_ring_half = |w: &mut Window, a0: f32, a1: f32, boost: f32| {
                let s = |col: Hsla| Hsla { a: (col.a * boost).min(0.92), ..col };
                arc_stroke(w, sc, r * 1.42, r * 0.35, a0, a1, tilt, (r * 0.14).max(2.0), s(ring_c));
                arc_stroke(w, sc, r * 1.68, r * 0.42, a0, a1, tilt, (r * 0.2).max(3.0), s(ring_b2));
                arc_stroke(w, sc, r * 1.88, r * 0.47, a0, a1, tilt, (r * 0.22).max(3.2), s(ring_b1));
                arc_stroke(w, sc, r * 2.06, r * 0.515, a0, a1, tilt, (r * 0.09).max(1.6), s(cassini));
                arc_stroke(w, sc, r * 2.26, r * 0.565, a0, a1, tilt, (r * 0.18).max(2.6), s(ring_a));
                arc_stroke(w, sc, r * 2.46, r * 0.615, a0, a1, tilt, 1.0, s(ring_f));
            };

            // BELAKANG: separuh belakang cincin (PI..TAU)
            draw_ring_half(w, PI - 0.04, TAU + 0.04, 0.88);

            // PLANET: bola Saturnus agak pepat + pita atmosfer krem-emas-oker + bayangan sisi kanan-bawah
            let sat_top = hsla(0.12, 0.58, if dark { 0.82 } else { 0.68 }, 0.92 * k);
            let sat_bot = hsla(0.09, 0.55, if dark { 0.52 } else { 0.48 }, 0.94 * k);
            rot_ellipse(w, sc, r * 1.04, r * 0.94, tilt, agrad(150., sat_top, sat_bot));
            for (oy, wf, col) in [
                (-0.56f32, 0.76f32, hsla(0.1, 0.48, if dark { 0.68 } else { 0.54 }, 0.32 * k)),
                (-0.28, 0.94, hsla(0.13, 0.62, if dark { 0.88 } else { 0.72 }, 0.35 * k)),
                (0.0, 1.0, hsla(0.1, 0.56, if dark { 0.74 } else { 0.58 }, 0.36 * k)),
                (0.28, 0.93, hsla(0.08, 0.55, if dark { 0.6 } else { 0.48 }, 0.34 * k)),
                (0.54, 0.76, hsla(0.09, 0.45, if dark { 0.52 } else { 0.44 }, 0.32 * k)),
            ] {
                rot_ellipse(w, rot_pt(sc, 0., oy * r * 0.92, tilt), r * wf, r * 0.1, tilt, col);
            }
            // bayangan halus cincin di permukaan planet + bayangan sisi malam pepat tepat mengikuti bola Saturnus
            arc_stroke(w, rot_pt(sc, 0., -r * 0.12, tilt), r * 0.98, r * 0.2, 0.15, PI - 0.15, tilt, 2.2, hsla(0.08, 0.45, 0.14, 0.28 * k));
            planet_shadow_elliptical(w, sc, r * 1.04, r * 0.94, tilt, 0.28, hsla(0.09, 0.45, if dark { 0.1 } else { 0.24 }, if dark { 0.62 } else { 0.36 } * k));
            arc_stroke(w, sc, r * 0.96, r * 0.9, PI * 0.82, PI * 1.52, tilt, 1.4, hsla(0.13, 0.7, 0.94, 0.45 * k));

            // DEPAN: separuh depan cincin (0..PI) melintas DI DEPAN bola planet!
            draw_ring_half(w, -0.04, PI + 0.04, 1.06);

            // gambar bulan yang berada di depan Saturnus
            for &(ang, orx, ory, mr, col, titan, enc) in &moons {
                if ang.sin() >= 0. {
                    paint_moon(w, rot_pt(sc, ang.cos() * r * orx, ang.sin() * r * ory, tilt), mr, col, titan, enc);
                }
            }

            // 4. Kilau partikel es naik lembut di tepi + bintang jatuh berkala
            c.shooting_star(w, 11.5, hsla(0.13, 0.65, 0.92, 0.72 * k), 596);
            c.rising(w, 22, 0.013, 0.022, 0.85, 1.35, hsla(0.12, 0.55, if dark { 0.9 } else { 0.56 }, 0.42 * k), 595);
        }

        Scene::BlackHole => {
            // 1. Langit ruang waktu dalam bertabur bintang + efek lengkungan bintang dekat lubang hitam
            c.sky(w, hsla(0.69, 0.52, if dark { 0.1 } else { 0.44 }, if dark { 0.28 } else { 0.18 } * k), 0.86);
            let sn = ((bw * bh) / 6000.).clamp(70., 175.) as u32;
            c.stars_rich(w, sn, 0.86, 0.56, 600);

            let bhc = c.p(0.15, 0.22);
            let r = m * 0.045;
            let tilt = -0.22f32;
            // bintang terdistorsi melengkung (Einstein lensing streaks) di radius sekitar lubang hitam
            for i in 0..16u32 {
                let a = rnd(i, 601) * TAU;
                let dist = r * (2.2 + rnd(i, 602) * 2.1);
                let span = 0.07 + 0.12 * (r * 2.2 / dist);
                let tw = 0.5 + 0.5 * (secs * (0.8 + rnd(i, 603)) + i as f32).sin();
                arc_stroke(
                    w,
                    bhc,
                    dist,
                    dist,
                    a - span * 0.5,
                    a + span * 0.5,
                    0.,
                    1.15,
                    hsla(0.12 + rnd(i, 604) * 0.48, 0.55, if dark { 0.88 } else { 0.48 }, 0.42 * tw * k),
                );
            }

            // 2. Jet relativistik halus samar miring tegak lurus cakram akresi
            let jet_col = hsla(0.56, 0.78, if dark { 0.72 } else { 0.56 }, if dark { 0.16 } else { 0.11 } * k);
            for dir in [-1.0f32, 1.0] {
                let base_l = rot_pt(bhc, -r * 0.16, dir * r * 0.85, tilt);
                let base_r = rot_pt(bhc, r * 0.16, dir * r * 0.85, tilt);
                let tip_r = rot_pt(bhc, r * 0.65, dir * r * 4.4, tilt);
                let tip_l = rot_pt(bhc, -r * 0.65, dir * r * 4.4, tilt);
                let g = if dir < 0. { vgrad(clear(jet_col), jet_col) } else { vgrad(jet_col, clear(jet_col)) };
                poly(w, &[base_l, base_r, tip_r, tip_l], g);
            }

            // 3. Halo pijar akresi luas (oranye-emas hangat)
            let pulse = 0.94 + 0.06 * (secs * 0.8).sin();
            c.glow_ellipse(w, bhc, r * 4.2 * pulse, r * 1.45 * pulse, hsla(0.065, 0.92, if dark { 0.58 } else { 0.54 }, if dark { 0.3 } else { 0.18 } * k));
            c.glow(w, bhc, r * 2.5 * pulse, hsla(0.095, 0.95, if dark { 0.68 } else { 0.58 }, if dark { 0.28 } else { 0.16 } * k));

            // 4. Lensa gravitasi (gravitational lensing — busur cahaya atas & bawah melengkungi bayangan!)
            let lens_out = hsla(0.055, 0.92, if dark { 0.62 } else { 0.52 }, 0.34 * k);
            let lens_mid = hsla(0.095, 0.96, if dark { 0.74 } else { 0.58 }, 0.52 * k);
            let lens_hot = hsla(0.13, 0.95, if dark { 0.9 } else { 0.72 }, 0.68 * k);
            // busur lensa atas (lebih terang & tinggi — gaya Gargantua)
            arc_stroke(w, bhc, r * 1.66, r * 1.54, PI * 1.03, PI * 1.97, tilt, (r * 0.26).max(3.6), lens_out);
            arc_stroke(w, bhc, r * 1.48, r * 1.38, PI * 1.02, PI * 1.98, tilt, (r * 0.18).max(2.6), lens_mid);
            arc_stroke(w, bhc, r * 1.28, r * 1.22, PI * 1.01, PI * 1.99, tilt, (r * 0.11).max(1.7), lens_hot);
            // busur lensa bawah (lebih tipis memeluk sisi bawah)
            arc_stroke(w, bhc, r * 1.42, r * 1.26, 0.08, PI - 0.08, tilt, (r * 0.16).max(2.2), Hsla { a: 0.28 * k, ..lens_out });
            arc_stroke(w, bhc, r * 1.24, r * 1.14, 0.06, PI - 0.06, tilt, (r * 0.1).max(1.5), Hsla { a: 0.44 * k, ..lens_mid });

            // 5. Separuh belakang cakram akresi (PI..TAU)
            arc_stroke(w, bhc, r * 2.95, r * 0.44, PI - 0.05, TAU + 0.05, tilt, (r * 0.26).max(3.5), hsla(0.035, 0.88, 0.52, 0.28 * k));
            arc_stroke(w, bhc, r * 2.4, r * 0.36, PI - 0.05, TAU + 0.05, tilt, (r * 0.22).max(3.0), hsla(0.075, 0.94, 0.66, 0.42 * k));
            arc_stroke(w, bhc, r * 1.85, r * 0.28, PI - 0.05, TAU + 0.05, tilt, (r * 0.14).max(2.0), hsla(0.12, 0.96, 0.86, 0.56 * k));

            // 6. Bayangan hitam pekat Event Horizon + Photon Ring tajam di tepinya
            dot(w, bhc, r, hsla(0.68, 0.28, if dark { 0.03 } else { 0.13 }, if dark { 0.96 } else { 0.84 }));
            arc_stroke(w, bhc, r * 1.03, r * 1.03, 0., TAU, 0., 1.8, hsla(0.12, 0.95, 0.92, 0.88 * k));
            arc_stroke(w, bhc, r * 1.07, r * 1.07, 0., TAU, 0., 3.2, hsla(0.09, 0.95, 0.74, 0.32 * k));

            // 7. Separuh depan cakram akresi multi-lapis (putih panas -> kuning -> oranye -> merah pudar)
            arc_stroke(w, bhc, r * 3.1, r * 0.46, -0.05, PI + 0.05, tilt, (r * 0.32).max(4.4), hsla(0.025, 0.86, 0.5, 0.34 * k));
            arc_stroke(w, bhc, r * 2.55, r * 0.39, -0.05, PI + 0.05, tilt, (r * 0.26).max(3.6), hsla(0.065, 0.94, 0.62, 0.56 * k));
            arc_stroke(w, bhc, r * 2.05, r * 0.32, -0.05, PI + 0.05, tilt, (r * 0.2).max(2.8), hsla(0.1, 0.96, 0.76, 0.74 * k));
            arc_stroke(w, bhc, r * 1.62, r * 0.25, -0.05, PI + 0.05, tilt, (r * 0.13).max(2.0), hsla(0.13, 0.92, 0.95, 0.88 * k));
            // Doppler beaming: sisi kiri cakram (mendekati pengamat) tampak sedikit lebih terang
            arc_stroke(w, bhc, r * 1.9, r * 0.3, PI * 0.55, PI * 1.02, tilt, (r * 0.18).max(2.5), hsla(0.13, 0.9, 0.97, 0.52 * k));

            // 8. 20 partikel plasma mengorbit spiral dengan kecepatan Keplerian (lebih dekat = lebih cepat)
            for i in 0..20u32 {
                let u = rnd(i, 606);
                let dist_f = 1.38 + u * 2.15;
                let omega = 1.65 / (dist_f * dist_f.sqrt());
                let a = secs * omega + rnd(i, 607) * TAU;
                let pr_x = r * dist_f;
                let pr_y = r * (0.2 + dist_f * 0.11);
                let pt = rot_pt(bhc, a.cos() * pr_x, a.sin() * pr_y, tilt);
                // sembunyikan partikel yang tepat di balik event horizon
                let dx = f32::from(pt.x) - f32::from(bhc.x);
                let dy = f32::from(pt.y) - f32::from(bhc.y);
                if a.sin() < 0. && dx * dx + dy * dy < r * r * 1.05 {
                    continue;
                }
                let hot = 1. - u;
                let pcol = hsla(0.05 + hot * 0.08, 0.95, 0.62 + hot * 0.34, (0.48 + hot * 0.42) * k);
                dot(w, pt, 1.0 + hot * 1.35, pcol);
            }
            // 9. Kilau bintang melayang halus & bintang jatuh berkala di belahan kanan agar seluruh bingkai hidup
            c.shooting_star(w, 10.0, hsla(0.12, 0.78, 0.9, 0.72 * k), 608);
            for i in 0..14u32 {
                let fx = 0.76 + rnd(i, 609) * 0.22 + 0.01 * (secs * 0.4 + i as f32).sin();
                let fy = 1.04 - (rnd(i, 610) + secs * (0.012 + rnd(i, 611) * 0.016)).rem_euclid(1.08);
                let tw = 0.4 + 0.6 * ((secs * (0.8 + rnd(i, 612)) + i as f32 * 1.7).sin() * 0.5 + 0.5);
                let col = hsla(if i % 3 == 0 { 0.1 } else { 0.56 }, 0.72, if dark { 0.88 } else { 0.54 }, 0.48 * tw * k);
                dot(w, c.p(fx, fy), 0.9 + rnd(i, 613) * 1.1, col);
            }
        }

        Scene::SpaceStation => {
            // 1. Langit orbit rendah Bumi bertabur bintang tajam
            c.sky(w, hsla(0.65, 0.58, if dark { 0.11 } else { 0.45 }, if dark { 0.28 } else { 0.18 } * k), 0.78);
            let sn = ((bw * bh) / 6400.).clamp(65., 165.) as u32;
            c.stars_rich(w, sn, 0.76, 0.62, 610);

            // 2. Lengkungan Bumi raksasa di bagian bawah (3 lapis: samudra, daratan+awan, limb glow + sunrise)
            let ec = c.p(0.5, 1.56);
            let erx = bw * 0.78;
            let ery = bh * 0.67;
            // halo atmosfer luar tipis di atas cakrawala
            arc_stroke(w, ec, erx * 1.028, ery * 1.032, PI * 1.16, PI * 1.84, 0., 18., hsla(0.55, 0.88, if dark { 0.6 } else { 0.56 }, if dark { 0.18 } else { 0.11 } * k));
            arc_stroke(w, ec, erx * 1.012, ery * 1.014, PI * 1.15, PI * 1.85, 0., 7.5, hsla(0.54, 0.92, if dark { 0.72 } else { 0.6 }, if dark { 0.36 } else { 0.2 } * k));
            // badan Bumi biru-laut
            let ocean_top = hsla(0.58, 0.78, if dark { 0.44 } else { 0.52 }, if dark { 0.68 } else { 0.21 } * k);
            let ocean_bot = hsla(0.63, 0.7, if dark { 0.18 } else { 0.38 }, if dark { 0.76 } else { 0.22 } * k);
            ellipse(w, ec, erx, ery, vgrad(ocean_top, ocean_bot));
            // petak daratan & gumpalan awan putih mengikuti persamaan lengkungan elips Bumi secara eksak (tak pernah melayang ke ruang hampa)
            let land = hsla(0.36, 0.42, if dark { 0.38 } else { 0.46 }, if dark { 0.34 } else { 0.14 } * k);
            let desert = hsla(0.1, 0.42, if dark { 0.48 } else { 0.52 }, if dark { 0.26 } else { 0.12 } * k);
            for (theta, rad_f, rx, ry, col) in [
                (PI * 1.31f32, 0.935f32, bw * 0.08, bh * 0.025, land),
                (PI * 1.43, 0.945, bw * 0.065, bh * 0.018, desert),
                (PI * 1.57, 0.94, bw * 0.085, bh * 0.022, land),
                (PI * 1.68, 0.93, bw * 0.075, bh * 0.024, land),
            ] {
                let (rx_r, ry_r) = (erx * rad_f, ery * rad_f);
                let pt = point(ec.x + px(theta.cos() * rx_r), ec.y + px(theta.sin() * ry_r));
                let tang = (ry_r * theta.cos()).atan2(-rx_r * theta.sin());
                rot_ellipse(w, pt, rx, ry, tang, col);
            }
            let cloud_c = hsla(0.56, 0.25, 0.96, if dark { 0.26 } else { 0.22 } * k);
            let arc_start = PI * 1.12;
            let arc_span = PI * 0.76;
            for (off, rad_f, rx, ry, spd) in [
                (0.08f32, 0.965f32, bw * 0.07, bh * 0.012, 0.011f32),
                (0.31, 0.972, bw * 0.08, bh * 0.01, 0.009),
                (0.56, 0.968, bw * 0.075, bh * 0.0095, 0.0105),
                (0.81, 0.96, bw * 0.085, bh * 0.011, 0.0085),
            ] {
                let u = (off + secs * spd).rem_euclid(1.0);
                let theta = arc_start + u * arc_span;
                let edge_fade = (u / 0.1).min((1.0 - u) / 0.1).clamp(0.0, 1.0);
                let (rx_r, ry_r) = (erx * rad_f, ery * rad_f);
                let pt = point(ec.x + px(theta.cos() * rx_r), ec.y + px(theta.sin() * ry_r));
                let tang = (ry_r * theta.cos()).atan2(-rx_r * theta.sin());
                rot_ellipse(w, pt, rx, ry, tang, Hsla { a: cloud_c.a * edge_fade, ..cloud_c });
            }
            // garis atmosfer biru-cyan berpijar tajam tepat di cakrawala
            arc_stroke(w, ec, erx, ery, PI * 1.16, PI * 1.84, 0., 2.6, hsla(0.53, 0.95, 0.86, if dark { 0.78 } else { 0.45 } * k));
            // kilau matahari terbit tipis (orbital sunrise flare) di ujung kanan lengkungan Bumi
            let rise = c.p(0.84, 0.935);
            c.glow_ellipse(w, rise, m * 0.15, m * 0.055, hsla(0.09, 0.95, 0.72, 0.34 * k));
            c.glow(w, rise, m * 0.055, hsla(0.13, 0.95, 0.92, 0.48 * k));
            arc_stroke(w, ec, erx * 1.004, ery * 1.004, PI * 1.62, PI * 1.79, 0., 3.2, hsla(0.1, 0.95, 0.84, 0.65 * k));
            c.star_sparkle(w, rise, 11.5, hsla(0.13, 0.6, 0.98, 0.8 * k));

            // 3. Sayap panel surya berpetak-petak menjulur dari sudut kanan atas (di luar stasiun)
            let truss = hsla(0.6, 0.14, if dark { 0.66 } else { 0.42 }, 0.56 * k);
            let panel_bg = hsla(0.09, 0.68, if dark { 0.42 } else { 0.46 }, if dark { 0.42 } else { 0.22 } * k);
            let panel_cell = hsla(0.61, 0.55, if dark { 0.24 } else { 0.38 }, if dark { 0.45 } else { 0.2 } * k);
            let sw_p0 = c.p(0.78, 0.365);
            let sw_p1 = c.p(0.995, 0.275);
            let sw_p2 = c.p(0.995, 0.355);
            let sw_p3 = c.p(0.78, 0.445);
            poly(w, &[sw_p0, sw_p1, sw_p2, sw_p3], hgrad(panel_cell, panel_bg));
            // rangka truss tengah & petak-petak sel surya
            stroke_line(w, c.p(0.77, 0.405), c.p(1.0, 0.315), 2.2, truss);
            for col_i in 0..=8u32 {
                let t = col_i as f32 / 8.;
                let ax = 0.78 + t * 0.215;
                let ay = 0.365 - t * 0.09;
                stroke_line(w, c.p(ax, ay), c.p(ax, ay + 0.08), 1.0, Hsla { a: 0.45 * k, ..truss });
            }
            for row_f in [0.02f32, 0.04, 0.06] {
                stroke_line(w, c.p(0.78, 0.365 + row_f), c.p(0.995, 0.275 + row_f), 0.9, Hsla { a: 0.38 * k, ..truss });
            }

            // 4. Bingkai cupola / jendela pesawat antariksa bersudut di kiri atas & kanan atas
            let metal = hsla(0.61, 0.16, if dark { 0.42 } else { 0.48 }, if dark { 0.54 } else { 0.36 } * k);
            let metal_hi = hsla(0.58, 0.18, if dark { 0.68 } else { 0.62 }, 0.45 * k);
            let rivet = hsla(0.6, 0.15, if dark { 0.78 } else { 0.36 }, 0.62 * k);
            let sheen = hsla(0.54, 0.45, 0.96, if dark { 0.08 } else { 0.1 } * k);
            for (side_idx, (fx, fy, wf, hf)) in [(0.025f32, 0.055f32, 0.165f32, 0.21f32), (0.81, 0.055, 0.165, 0.21)].into_iter().enumerate() {
                let wb = Bounds::new(c.p(fx, fy), size(px(bw * wf), px(bh * hf)));
                // refleksi kaca diagonal tipis di dalam jendela
                poly(w, &[
                    c.p(fx + wf * 0.14, fy + 0.008),
                    c.p(fx + wf * 0.34, fy + 0.008),
                    c.p(fx + 0.006, fy + hf * 0.52),
                    c.p(fx + 0.006, fy + hf * 0.28),
                ], sheen);
                // bingkai luar ganda cupola
                w.paint_quad(fill(wb, gpui::transparent_black()).corner_radii(px(16.)).border_widths(px(4.5)).border_color(metal));
                let inner_b = Bounds::new(c.p(fx + 0.007, fy + 0.01), size(px(bw * (wf - 0.014)), px(bh * (hf - 0.02))));
                w.paint_quad(fill(inner_b, gpui::transparent_black()).corner_radii(px(11.)).border_widths(px(1.2)).border_color(metal_hi));
                // palang sudut trapesium halus di bagian atas jendela
                stroke_line(w, c.p(fx + wf * 0.08, fy + hf * 0.18), c.p(fx + wf * 0.2, fy + 0.01), 1.6, metal);
                stroke_line(w, c.p(fx + wf * 0.92, fy + hf * 0.18), c.p(fx + wf * 0.8, fy + 0.01), 1.6, metal);
                // baut sudut (rivets)
                for (rx, ry) in [(0.012f32, 0.016f32), (wf - 0.012, 0.016), (0.012, hf - 0.016), (wf - 0.012, hf - 0.016)] {
                    dot(w, c.p(fx + rx, fy + ry), 2.1, rivet);
                }
                // pegangan metal astronot di sisi luar bingkai
                let hx = if side_idx == 0 { fx + wf + 0.012 } else { fx - 0.012 };
                stroke_line(w, c.p(hx, fy + hf * 0.28), c.p(hx, fy + hf * 0.72), 2.8, metal_hi);
                dot(w, c.p(hx, fy + hf * 0.28), 2.4, metal);
                dot(w, c.p(hx, fy + hf * 0.72), 2.4, metal);
            }

            // 5. Panel indikator kecil berkedip hijau / biru / amber di bawah bingkai kiri & kanan
            let b_g = 0.4 + 0.6 * ((secs * 1.4).sin() * 0.5 + 0.5);
            let b_b = 0.4 + 0.6 * ((secs * 1.9 + 1.5).sin() * 0.5 + 0.5);
            let b_a = 0.35 + 0.65 * ((secs * 1.1 + 3.0).sin() * 0.5 + 0.5);
            for (px_f, leds) in [
                (0.035f32, [(0.36f32, b_g), (0.55, b_b), (0.11, b_a)]),
                (0.885, [(0.55, b_b), (0.36, b_g), (0.11, 1. - b_a * 0.6)]),
            ] {
                let pb = Bounds::new(c.p(px_f, 0.285), size(px(54.), px(14.)));
                w.paint_quad(fill(pb, Hsla { a: 0.22 * k, ..metal }).corner_radii(px(4.)).border_widths(px(1.)).border_color(metal_hi));
                for (j, (hue, br)) in leds.into_iter().enumerate() {
                    let lp = point(pb.origin.x + px(11. + j as f32 * 16.), pb.origin.y + px(7.));
                    let lc = hsla(hue, 0.88, 0.64, 0.85 * br * k);
                    c.glow(w, lp, 6.5, Hsla { a: 0.32 * br * k, ..lc });
                    dot(w, lp, 2.3, lc);
                }
            }
            // 6. Satelit kecil melintas di orbit luar + kilau partikel orbit + bintang jatuh berkala
            c.shooting_star(w, 12.0, hsla(0.54, 0.75, 0.92, 0.72 * k), 614);
            let sat_x = c.wrap_x(0.28, 0.017, 0.07);
            let sat_y = 0.22 - 0.035 * (sat_x * PI).sin();
            let sat = c.p(sat_x, sat_y);
            let sat_wing = hsla(0.57, 0.74, if dark { 0.66 } else { 0.48 }, 0.65 * k);
            for s in [-1.0f32, 1.0] {
                poly(w, &[
                    rot_pt(sat, s * 2.5, -1.6, -0.16),
                    rot_pt(sat, s * 9.0, -1.6, -0.16),
                    rot_pt(sat, s * 9.0, 1.6, -0.16),
                    rot_pt(sat, s * 2.5, 1.6, -0.16),
                ], sat_wing);
            }
            dot(w, sat, 2.0, metal_hi);
            let s_blink = 0.3 + 0.7 * ((secs * 2.5).sin() * 0.5 + 0.5);
            dot(w, rot_pt(sat, 0., -2.5, -0.16), 1.3, hsla(0.36, 0.92, 0.68, 0.88 * s_blink * k));
            for i in 0..10u32 {
                let dx = c.wrap_x(rnd(i, 615) * 1.1, 0.012 + rnd(i, 616) * 0.01, 0.04);
                let dy = if i < 5 { 0.34 + rnd(i, 617) * 0.46 } else { 0.08 + rnd(i, 617) * 0.16 };
                let edge_x = ((0.25 - dx).max(dx - 0.75) / 0.07).clamp(0.0, 1.0);
                let top_y = ((0.26 - dy) / 0.08).clamp(0.0, 1.0);
                let vis = edge_x.max(top_y);
                if vis <= 0.01 {
                    continue;
                }
                let tw = 0.35 + 0.65 * ((secs * 2.2 + i as f32 * 1.9).sin() * 0.5 + 0.5);
                dot(w, c.p(dx, dy), 0.9 + rnd(i, 618) * 0.8, hsla(0.55, 0.5, 0.94, 0.52 * tw * vis * k));
            }
        }

        Scene::Comet => {
            // 1. Langit malam kosmos dalam bertabur bintang + galaksi kecil samar jauh di kanan bawah
            c.sky(w, hsla(0.65, 0.6, if dark { 0.13 } else { 0.47 }, if dark { 0.28 } else { 0.18 } * k), 0.84);
            let sn = ((bw * bh) / 5800.).clamp(75., 185.) as u32;
            c.stars_rich(w, sn, 0.88, 0.62, 620);
            c.stars_rich(w, 26, 0.72, 0.8, 623);

            // galaksi kecil jauh di sudut kanan bawah
            let dg = c.p(0.88, 0.845);
            c.glow_ellipse(w, dg, m * 0.085, m * 0.036, hsla(0.72, 0.6, if dark { 0.62 } else { 0.54 }, if dark { 0.22 } else { 0.14 } * k));
            rot_ellipse(w, dg, m * 0.056, m * 0.016, -0.42, hsla(0.64, 0.55, if dark { 0.74 } else { 0.56 }, 0.26 * k));
            rot_ellipse(w, dg, m * 0.018, m * 0.011, -0.42, hsla(0.12, 0.7, if dark { 0.88 } else { 0.62 }, 0.52 * k));

            // 2. Komet utama megah melintas sangat pelan di sepertiga atas dengan margin lebar agar ekor 0.34*bw keluar layar sepenuhnya
            let hx_f = c.wrap_x(0.86, 0.022, 0.44);
            let hy_f = 0.155 + 0.035 * (hx_f * 2.6).sin();
            let head = c.p(hx_f, hy_f);
            let ion_col = hsla(0.54, 0.9, if dark { 0.76 } else { 0.54 }, 1.);
            let dust_col = hsla(0.11, 0.75, if dark { 0.84 } else { 0.6 }, 1.);

            // (a) Ekor debu sedikit melengkung & lebih lebar (krem-emas)
            let d_len_x = bw * 0.28;
            let d_len_y = bh * 0.125;
            let steps = 16;
            let mut top_d = Vec::with_capacity(steps + 1);
            let mut bot_d = Vec::with_capacity(steps + 1);
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                let cx = f32::from(head.x) - t * d_len_x;
                let cy = f32::from(head.y) - t * d_len_y + t * t * bh * 0.052;
                let half_w = 2.5 + t.powf(0.85) * 24.;
                top_d.push(point(px(cx), px(cy - half_w * 0.65)));
                bot_d.push(point(px(cx), px(cy + half_w)));
            }
            top_d.extend(bot_d.into_iter().rev());
            poly(w, &top_d, agrad(292., Hsla { a: 0.42 * k, ..dust_col }, clear(dust_col)));
            // lapisan dalam ekor debu lebih terang di dekat koma
            let mut in_top = Vec::with_capacity(11);
            let mut in_bot = Vec::with_capacity(11);
            for s in 0..=10 {
                let t = s as f32 / 10.;
                let cx = f32::from(head.x) - t * d_len_x * 0.62;
                let cy = f32::from(head.y) - t * d_len_y * 0.62 + t * t * bh * 0.022;
                let half_w = 1.8 + t * 10.;
                in_top.push(point(px(cx), px(cy - half_w * 0.6)));
                in_bot.push(point(px(cx), px(cy + half_w)));
            }
            in_top.extend(in_bot.into_iter().rev());
            poly(w, &in_top, agrad(292., Hsla { a: 0.46 * k, ..dust_col }, clear(dust_col)));

            // (b) Ekor ion lurus panjang berwarna biru-cyan bercahaya + filamen plasma halus
            let ion_end = point(head.x - px(bw * 0.34), head.y - px(bh * 0.095));
            poly(w, &[
                head,
                point(ion_end.x, ion_end.y - px(10.)),
                point(ion_end.x, ion_end.y + px(10.)),
            ], agrad(286., Hsla { a: 0.46 * k, ..ion_col }, clear(ion_col)));
            poly(w, &[
                head,
                point(head.x - px(bw * 0.24), head.y - px(bh * 0.068) - px(3.8)),
                point(head.x - px(bw * 0.24), head.y - px(bh * 0.068) + px(3.8)),
            ], agrad(286., Hsla { a: 0.56 * k, ..ion_col }, clear(ion_col)));
            for f_off in [-3.2f32, 0.0, 2.8] {
                let w_end = point(head.x - px(bw * 0.26), head.y - px(bh * 0.072) + px(f_off));
                stroke_line(w, head, w_end, 1.0, Hsla { a: 0.26 * k, ..ion_col });
            }

            // (c) Partikel pecahan es / debu tertinggal di sepanjang ekor
            for i in 0..22u32 {
                let u = ((rnd(i, 625) + secs * (0.08 + rnd(i, 626) * 0.08)) % 1.0).powf(0.9);
                let spread = (rnd(i, 627) - 0.45) * (4. + u * 26.);
                let px_f = f32::from(head.x) - u * d_len_x * 0.95;
                let py_f = f32::from(head.y) - u * d_len_y * 0.9 + u * u * bh * 0.04 + spread;
                let fade = (1. - u).powf(1.2);
                let col = if i % 3 == 0 { ion_col } else { dust_col };
                dot(w, point(px(px_f), px(py_f)), 0.7 + (1. - u) * 1.4, Hsla { a: 0.68 * fade * k, ..col });
            }

            // (d) Koma bercahaya berlapis + busur kejut tipis + inti komet berkilau
            c.glow(w, head, m * 0.095, Hsla { a: 0.34 * k, ..ion_col });
            c.glow(w, head, m * 0.042, hsla(0.52, 0.7, 0.92, 0.52 * k));
            arc_stroke(w, head, m * 0.022, m * 0.022, -0.75, 1.05, 0.15, 1.6, hsla(0.53, 0.9, 0.94, 0.55 * k));
            dot(w, head, m * 0.011, hsla(0.52, 0.25, 0.99, 0.95 * k));
            let sp_tw = 0.8 + 0.2 * (secs * 2.4).sin();
            c.star_sparkle(w, head, m * 0.032 * sp_tw, hsla(0.53, 0.45, 0.98, 0.82 * k));

            // 3. Komet kecil jauh melintas mulus penuh dari luar kiri ke luar kanan di pita bawah
            let h2_x = c.wrap_x(0.24, 0.012, 0.14);
            let h2_y = 0.86 - 0.06 * (h2_x + 0.14);
            let h2 = c.p(h2_x, h2_y);
            let t2 = point(h2.x - px(bw * 0.075), h2.y + px(bh * 0.028));
            poly(w, &[h2, point(t2.x, t2.y - px(3.5)), point(t2.x, t2.y + px(3.5))], agrad(248., Hsla { a: 0.32 * k, ..ion_col }, clear(ion_col)));
            c.glow(w, h2, m * 0.024, Hsla { a: 0.26 * k, ..ion_col });
            dot(w, h2, 2.2, hsla(0.53, 0.4, 0.96, 0.82 * k));
        }

        Scene::Galaxy => {
            // 1. Langit kosmos gelap bertabur bintang + awan bintang lembut di kiri atas
            c.sky(w, hsla(0.71, 0.6, if dark { 0.12 } else { 0.46 }, if dark { 0.28 } else { 0.18 } * k), 0.88);
            let sn = ((bw * bh) / 5600.).clamp(80., 190.) as u32;
            c.stars_rich(w, sn, 0.9, 0.58, 630);
            c.glow_ellipse(w, c.p(0.11, 0.18), bw * 0.14, bh * 0.12, hsla(0.64, 0.72, if dark { 0.56 } else { 0.54 }, if dark { 0.18 } else { 0.12 } * k));
            for i in 0..16u32 {
                let fx = 0.03 + rnd(i, 631) * 0.17;
                let fy = 0.09 + rnd(i, 632) * 0.18;
                dot(w, c.p(fx, fy), 0.7 + rnd(i, 633) * 1.1, hsla(0.58 + rnd(i, 634) * 0.18, 0.55, if dark { 0.88 } else { 0.48 }, 0.5 * k));
            }

            // 2. 2 galaksi eliptis/spiral mini jauh di sudut kiri bawah
            let g1 = c.p(0.09, 0.825);
            c.glow_ellipse(w, g1, m * 0.065, m * 0.028, hsla(0.12, 0.72, if dark { 0.68 } else { 0.56 }, 0.22 * k));
            rot_ellipse(w, g1, m * 0.048, m * 0.017, -0.35, hsla(0.11, 0.55, if dark { 0.78 } else { 0.58 }, 0.32 * k));
            dot(w, g1, m * 0.012, hsla(0.12, 0.45, 0.95, 0.65 * k));

            let g2 = c.p(0.175, 0.905);
            c.glow_ellipse(w, g2, m * 0.045, m * 0.018, hsla(0.76, 0.68, if dark { 0.64 } else { 0.54 }, 0.2 * k));
            rot_ellipse(w, g2, m * 0.036, m * 0.009, 0.42, hsla(0.62, 0.6, if dark { 0.76 } else { 0.55 }, 0.34 * k));
            dot(w, g2, m * 0.007, hsla(0.13, 0.5, 0.94, 0.58 * k));

            // 3. Galaksi spiral besar miring 3D di kanan atas
            let gc = c.p(0.84, 0.22);
            let tilt = -0.36f32;
            let rx_max = m * 0.185;
            let ry_max = m * 0.082;
            let spin = secs * 0.065;

            // halo bintang tua & kabut piringan galaksi
            c.glow_ellipse(w, gc, rx_max * 1.15, ry_max * 1.35, hsla(0.73, 0.65, if dark { 0.56 } else { 0.54 }, if dark { 0.22 } else { 0.13 } * k));
            rot_ellipse(w, gc, rx_max * 0.92, ry_max * 0.88, tilt, hsla(0.65, 0.68, if dark { 0.48 } else { 0.52 }, if dark { 0.14 } else { 0.09 } * k));
            for i in 0..42u32 {
                let ang = rnd(i, 635) * TAU;
                let dist = 0.28 + rnd(i, 636).powf(0.85) * 0.88;
                let pt = rot_pt(gc, ang.cos() * rx_max * dist, ang.sin() * ry_max * dist * 1.18, tilt);
                dot(w, pt, 0.6 + rnd(i, 637) * 0.85, hsla(0.12 + rnd(i, 638) * 0.1, 0.45, if dark { 0.86 } else { 0.48 }, 0.35 * k));
            }

            // 4 lengan spiral logaritmik berputar sangat lambat (2 lengan utama + 2 lengan sekunder)
            let dust_col = hsla(0.75, 0.45, if dark { 0.08 } else { 0.32 }, if dark { 0.32 } else { 0.14 } * k);
            for arm in 0..4u32 {
                let major = arm % 2 == 0;
                let base_ang = arm as f32 * FRAC_PI_2 + spin;
                let count = if major { 44u32 } else { 28u32 };
                for j in 2..=count {
                    let t = j as f32 / count as f32;
                    let seed = arm * 101 + j;
                    let a = base_ang + t * 4.2 + (rnd(seed, 639) - 0.5) * 0.22;
                    let rad_f = 0.08 + t.powf(0.88) * if major { 0.94 } else { 0.78 };
                    let jitter_r = (rnd(seed, 640) - 0.5) * 0.075 * t;
                    let lx = a.cos() * rx_max * (rad_f + jitter_r);
                    let ly = a.sin() * ry_max * (rad_f + jitter_r);
                    let pt = rot_pt(gc, lx, ly, tilt);

                    // pita debu gelap tipis di tepi dalam lengan utama
                    if major && j % 3 == 0 && t > 0.18 && t < 0.82 {
                        let dp = rot_pt(gc, a.cos() * rx_max * (rad_f - 0.045), a.sin() * ry_max * (rad_f - 0.045), tilt);
                        rot_ellipse(w, dp, 3.8 + t * 2.5, 1.5, a + tilt, dust_col);
                    }

                    // titik nebula merah-magenta (H-II star-forming regions) di sepanjang lengan
                    if j % 7 == 0 && t > 0.22 && t < 0.86 {
                        let hii = hsla(0.92, 0.88, if dark { 0.68 } else { 0.56 }, (0.58 * (1. - t * 0.45)) * k);
                        c.glow(w, pt, 6.5, Hsla { a: 0.22 * k, ..hii });
                        dot(w, pt, 1.9 + (1. - t) * 1.1, hii);
                    } else {
                        // bintang biru muda & putih-violet penyusun lengan
                        let hue = if t < 0.25 { 0.13 } else { 0.56 + rnd(seed, 641) * 0.14 };
                        let alpha = (if major { 0.72 } else { 0.48 }) * (1. - t * 0.55) * k;
                        let sz = (0.85 + (1. - t) * 1.4) * (0.75 + rnd(seed, 642) * 0.55);
                        dot(w, pt, sz, hsla(hue, 0.72, if dark { 0.82 } else { 0.56 }, alpha));
                    }
                }
            }

            // inti bulge kuning-emas hangat bercahaya kuat + batang spiral halus
            rot_ellipse(w, gc, rx_max * 0.28, ry_max * 0.16, tilt + spin * 0.15, hsla(0.11, 0.82, if dark { 0.76 } else { 0.6 }, 0.36 * k));
            c.glow_ellipse(w, gc, rx_max * 0.42, ry_max * 0.48, hsla(0.1, 0.88, if dark { 0.74 } else { 0.6 }, if dark { 0.42 } else { 0.26 } * k));
            c.glow(w, gc, m * 0.036, hsla(0.13, 0.9, 0.9, 0.58 * k));
            dot(w, gc, m * 0.014, hsla(0.13, 0.35, 0.99, 0.94 * k));
            c.star_sparkle(w, gc, m * 0.03, hsla(0.13, 0.5, 0.98, 0.65 * k));

            // 4. Bintang jatuh berkala, debu cahaya bintang melayang, & probe penjelajah jauh melintas mulus
            c.shooting_star(w, 12.5, hsla(0.6, 0.65, 0.92, 0.72 * k), 643);
            c.rising(w, 18, 0.009, 0.015, 0.7, 1.1, hsla(0.62, 0.58, if dark { 0.88 } else { 0.54 }, 0.38 * k), 644);
            let gp_x = c.wrap_x(0.24, 0.014, 0.06);
            let gp_y = 0.11 + 0.02 * (gp_x * PI).sin();
            let gp = c.p(gp_x, gp_y);
            let gp_wing = hsla(0.58, 0.72, if dark { 0.66 } else { 0.48 }, 0.62 * k);
            let gp_body = hsla(0.12, 0.55, if dark { 0.84 } else { 0.54 }, 0.74 * k);
            for s in [-1.0f32, 1.0] {
                poly(w, &[
                    rot_pt(gp, s * 2.5, -1.5, 0.15),
                    rot_pt(gp, s * 8.5, -1.5, 0.15),
                    rot_pt(gp, s * 8.5, 1.5, 0.15),
                    rot_pt(gp, s * 2.5, 1.5, 0.15),
                ], gp_wing);
            }
            dot(w, gp, 1.9, gp_body);
            let gp_blink = 0.3 + 0.7 * ((secs * 2.6).sin() * 0.5 + 0.5);
            dot(w, rot_pt(gp, 0., -2.4, 0.15), 1.3, hsla(0.52, 0.92, 0.76, 0.88 * gp_blink * k));
        }

        Scene::MeteorShower => {
            // 1. Langit malam gelap di puncak bukit bertabur bintang + pita Bima Sakti diagonal tipis
            c.sky(w, hsla(0.65, 0.58, if dark { 0.13 } else { 0.47 }, if dark { 0.28 } else { 0.18 } * k), 0.8);
            let mw_col = hsla(0.66, 0.48, if dark { 0.58 } else { 0.56 }, if dark { 0.085 } else { 0.065 } * k);
            for (fx, fy, rx, ry, rot) in [
                (0.12f32, 0.24f32, bw * 0.19, bh * 0.048, -0.34f32),
                (0.36, 0.16, bw * 0.22, bh * 0.042, -0.32),
                (0.62, 0.10, bw * 0.22, bh * 0.04, -0.3),
                (0.86, 0.06, bw * 0.18, bh * 0.038, -0.28),
            ] {
                rot_ellipse(w, c.p(fx, fy), rx, ry, rot, mw_col);
                rot_ellipse(w, c.p(fx, fy), rx * 0.55, ry * 0.45, rot, hsla(0.58, 0.55, 0.72, 0.045 * k));
            }
            for i in 0..48u32 {
                let u = rnd(i, 643);
                let fx = 0.02 + u * 0.94;
                let fy = 0.25 - u * 0.21 + (rnd(i, 644) - 0.5) * 0.075;
                if fy > 0.01 && fy < 0.34 {
                    dot(w, c.p(fx, fy), 0.5 + rnd(i, 645) * 0.65, hsla(0.6 + rnd(i, 646) * 0.14, 0.4, if dark { 0.9 } else { 0.46 }, (0.22 + rnd(i, 647) * 0.32) * k));
                }
            }
            let sn = ((bw * bh) / 5800.).clamp(80., 185.) as u32;
            c.stars_rich(w, sn, 0.82, 0.64, 640);

            // 2. 8 lintasan meteor silih berganti memancar dari satu titik radian di sepertiga atas
            let rad_x = 0.24f32;
            let rad_y = 0.09f32;
            // tanda konstelasi redup sangat halus di sekitar titik radian
            c.glow(w, c.p(rad_x, rad_y), m * 0.032, hsla(0.56, 0.65, 0.8, 0.12 * k));
            let meteor_hues = [0.54f32, 0.12, 0.44, 0.57, 0.1, 0.52, 0.46, 0.58];
            for slot in 0..8u32 {
                let cyc = 3.4 + slot as f32 * 0.58;
                let t_off = secs + slot as f32 * 1.47 + 0.6;
                let ph = (t_off % cyc) / cyc;
                if ph < 0.28 {
                    let s = ph / 0.28;
                    let seed = (t_off / cyc) as u32 * 17 + slot * 5;
                    // sudut pancaran keluar dari titik radian (dominan menyapu langit atas & sisi kiri/kanan)
                    let ang = match slot % 4 {
                        0 => 0.12 + rnd(seed, 651) * 0.42,           // kanan-bawah landai (sepertiga atas)
                        1 => 0.04 + rnd(seed, 651) * 0.28,           // kanan-atas panjang
                        2 => 2.15 + rnd(seed, 651) * 0.65,           // kiri-bawah menyapu tepi kiri
                        _ => 0.35 + rnd(seed, 651) * 0.45,           // diagonal ke kanan
                    };
                    let start_d = 0.045 + rnd(seed, 652) * 0.11;
                    let travel = 0.16 + rnd(seed, 653) * 0.14;
                    let tail_len = (0.065 + rnd(seed, 654) * 0.055) * (0.55 + 0.45 * (1. - s));
                    let d_head = start_d + s * travel;
                    let d_tail = (d_head - tail_len).max(start_d * 0.6);

                    let hx = rad_x + ang.cos() * d_head;
                    let hy = rad_y + ang.sin() * d_head * (bw / bh.max(1.)).clamp(0.7, 1.35) * 0.55;
                    let tx = rad_x + ang.cos() * d_tail;
                    let ty = rad_y + ang.sin() * d_tail * (bw / bh.max(1.)).clamp(0.7, 1.35) * 0.55;
                    if hx < -0.25 || hx > 1.25 || hy > 0.72 {
                        continue;
                    }
                    let head = c.p(hx, hy);
                    let tail = c.p(tx, ty);
                    let fade = (s * 4.5).min(1.0) * (1.0 - s).powf(0.85);
                    let hue = meteor_hues[slot as usize % meteor_hues.len()];
                    let mid_col = hsla(hue, 0.82, if dark { 0.76 } else { 0.52 }, 0.78 * fade * k);
                    let white_col = hsla(hue, 0.25, if dark { 0.98 } else { 0.78 }, 0.95 * fade * k);

                    // ekor meruncing bergradien (4 segmen menipis dari kepala ke ujung)
                    let vx = f32::from(tail.x) - f32::from(head.x);
                    let vy = f32::from(tail.y) - f32::from(head.y);
                    let len = (vx * vx + vy * vy).sqrt().max(1.);
                    let nx = -vy / len;
                    let ny = vx / len;
                    let mid_pt = point(head.x + px(vx * 0.38), head.y + px(vy * 0.38));
                    let grad_deg = vx.atan2(-vy).to_degrees().rem_euclid(360.);
                    poly(w, &[
                        point(head.x + px(nx * 1.4), head.y + px(ny * 1.4)),
                        point(head.x - px(nx * 1.4), head.y - px(ny * 1.4)),
                        point(mid_pt.x - px(nx * 0.9), mid_pt.y - px(ny * 0.9)),
                        tail,
                        point(mid_pt.x + px(nx * 0.9), mid_pt.y + px(ny * 0.9)),
                    ], agrad(grad_deg, mid_col, clear(mid_col)));
                    stroke_line(w, head, mid_pt, 1.6, white_col);

                    // kepala meteor terang bercahaya + kilau silang pada meteor besar
                    c.glow(w, head, 9.5, Hsla { a: 0.42 * fade * k, ..mid_col });
                    dot(w, head, 1.9, white_col);
                    if slot % 3 == 0 {
                        c.star_sparkle(w, head, 6.0 * fade, white_col);
                    }
                    // 3 percik ablasi kecil di belakang kepala meteor
                    for sp_i in 0..3u32 {
                        let u = 0.16 + sp_i as f32 * 0.2 + rnd(seed + sp_i, 655) * 0.1;
                        let off = (rnd(seed + sp_i, 656) - 0.5) * 6.5;
                        let sp_pt = point(head.x + px(vx * u + nx * off), head.y + px(vy * u + ny * off));
                        dot(w, sp_pt, 0.9 + rnd(seed + sp_i, 657) * 0.7, Hsla { a: 0.7 * fade * (1. - u) * k, ..mid_col });
                    }
                }
            }

            // 3. Siluet pegunungan gelap di kiri & kanan bawah + 2 cemara kecil
            let hill_far = hsla(0.65, 0.32, if dark { 0.16 } else { 0.46 }, if dark { 0.44 } else { 0.16 } * k);
            let hill_near = hsla(0.66, 0.3, if dark { 0.1 } else { 0.38 }, if dark { 0.64 } else { 0.21 } * k);
            c.mountain_ridge(w, &[(0.0, 0.8), (0.08, 0.76), (0.17, 0.82), (0.28, 0.92)], hill_far, clear(hill_far));
            c.mountain_ridge(w, &[(0.72, 0.92), (0.81, 0.83), (0.9, 0.77), (1.0, 0.81)], hill_far, clear(hill_far));
            c.mountain_ridge(w, &[(0.0, 0.86), (0.1, 0.83), (0.21, 0.89), (0.29, 0.96)], hill_near, hill_near);
            c.mountain_ridge(w, &[(0.73, 0.95), (0.83, 0.86), (0.92, 0.84), (1.0, 0.88)], hill_near, hill_near);
            c.ground(w, hsla(0.65, 0.32, if dark { 0.1 } else { 0.42 }, if dark { 0.42 } else { 0.16 } * k), 0.08);
            // 2 cemara di sudut kiri & 1 di tepi kanan
            let pine_col = hsla(0.64, 0.32, if dark { 0.12 } else { 0.36 }, if dark { 0.72 } else { 0.34 } * k);
            c.pine(w, 0.048, 0.155, pine_col);
            c.pine(w, 0.095, 0.125, pine_col);
            c.pine(w, 0.952, 0.13, pine_col);

            // 4. Siluet kubah observatorium & teleskop mungil di bukit kanan bawah
            let obs = c.p(0.875, 0.855);
            let obs_col = hsla(0.65, 0.24, if dark { 0.14 } else { 0.36 }, if dark { 0.8 } else { 0.42 } * k);
            let obs_hi = hsla(0.58, 0.35, if dark { 0.56 } else { 0.55 }, 0.45 * k);
            // badan silinder bawah kubah
            w.paint_quad(fill(Bounds::new(point(obs.x - px(16.), obs.y - px(2.)), size(px(32.), px(16.))), obs_col).corner_radii(px(2.)));
            // kubah setengah lingkaran + lis tepi terkena cahaya bintang
            ellipse(w, point(obs.x, obs.y - px(2.)), 16.5, 14.5, obs_col);
            arc_stroke(w, point(obs.x, obs.y - px(2.)), 16.5, 14.5, PI * 1.05, PI * 1.92, 0., 1.2, obs_hi);
            // celah pengamatan gelap + tabung teleskop mengintip ke langit radian
            stroke_line(w, point(obs.x - px(4.), obs.y - px(4.)), point(obs.x - px(16.), obs.y - px(16.)), 3.4, obs_col);
            stroke_line(w, point(obs.x - px(4.), obs.y - px(4.)), point(obs.x - px(16.), obs.y - px(16.)), 1.0, obs_hi);
            // lampu merah hangat kecil ruang astronom di jendela observatorium
            let lamp = 0.65 + 0.35 * (secs * 0.9).sin();
            let red_lamp = hsla(0.02, 0.9, 0.58, 0.82 * lamp * k);
            c.glow(w, point(obs.x + px(4.), obs.y + px(5.)), 6.5, Hsla { a: 0.3 * lamp * k, ..red_lamp });
            dot(w, point(obs.x + px(4.), obs.y + px(5.)), 1.8, red_lamp);
        }

        _ => return false,
    }
    true
}
