//! Adegan latar kategori Hari Perayaan & Festival (20 adegan kaya detail).
use super::{arc_stroke, clear, dot, ellipse, poly, rnd, rot_ellipse, star_poly, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Pixels, Point, Window};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Kotak kado berpita dan simpul pita di atasnya (dipakai Natal & Ulang Tahun).
fn paint_gift_box(w: &mut Window, pt: Point<Pixels>, bw_px: f32, bh_px: f32, box_col: Hsla, rib_col: Hsla) {
    let bx = Bounds::new(point(pt.x - px(bw_px * 0.5), pt.y - px(bh_px)), size(px(bw_px), px(bh_px)));
    w.paint_quad(fill(bx, vgrad(box_col, Hsla { l: (box_col.l * 0.78).clamp(0.12, 0.9), ..box_col })).corner_radii(px(2.)));
    // tutup kotak sedikit lebih lebar
    let lid = Bounds::new(point(pt.x - px(bw_px * 0.54), pt.y - px(bh_px + 2.5)), size(px(bw_px * 1.08), px(4.5)));
    w.paint_quad(fill(lid, Hsla { l: (box_col.l * 1.12).min(0.92), ..box_col }).corner_radii(px(1.5)));
    // pita vertikal & horizontal
    w.paint_quad(fill(Bounds::new(point(pt.x - px(bw_px * 0.1), pt.y - px(bh_px + 2.)), size(px(bw_px * 0.2), px(bh_px + 2.))), rib_col));
    w.paint_quad(fill(Bounds::new(point(pt.x - px(bw_px * 0.5), pt.y - px(bh_px * 0.56)), size(px(bw_px), px(bh_px * 0.16))), rib_col));
    // simpul pita kupu-kupu di atas tutup
    rot_ellipse(w, point(pt.x - px(bw_px * 0.18), pt.y - px(bh_px + 5.5)), bw_px * 0.2, 3.2, -0.45, rib_col);
    rot_ellipse(w, point(pt.x + px(bw_px * 0.18), pt.y - px(bh_px + 5.5)), bw_px * 0.2, 3.2, 0.45, rib_col);
    dot(w, point(pt.x, pt.y - px(bh_px + 4.5)), 2.2, rib_col);
}

/// Bunga teratai mekar berlapis kelopak dengan inti cahaya hangat (dipakai Waisak & Mid-Autumn).
fn paint_lotus(c: &Ctx, w: &mut Window, fx: f32, fy: f32, sz: f32, petal_col: Hsla, glow_col: Hsla) {
    let pt = c.p(fx, fy);
    c.glow_ellipse(w, pt, sz * 2.5, sz * 1.2, Hsla { a: glow_col.a * 0.42, ..glow_col });
    // daun teratai hijau samar di bawah
    ellipse(w, point(pt.x, pt.y + px(sz * 0.25)), sz * 1.35, sz * 0.36, hsla(0.38, 0.42, if c.dark { 0.3 } else { 0.42 }, 0.32 * c.k));
    // 7 kelopak berlapis kipas
    for j in -3..=3 {
        let jf = j as f32;
        let ang = jf * 0.38;
        let px_off = jf * sz * 0.26;
        let py_off = -sz * (0.28 - jf.abs() * 0.06);
        let col = Hsla { l: (petal_col.l + (3. - jf.abs()) * 0.03).min(0.95), ..petal_col };
        rot_ellipse(w, point(pt.x + px(px_off), pt.y + px(py_off)), sz * 0.26, sz * 0.56, ang, col);
    }
    // inti cahaya hangat di tengah teratai
    dot(w, point(pt.x, pt.y - px(sz * 0.2)), sz * 0.24, glow_col);
}

/// Lampion langit bertubuh kertas, rangka kayu tipis opsional, nyala api dasar, dan halo (Waisak & LanternFest).
fn paint_sky_lantern(c: &Ctx, w: &mut Window, fx: f32, fy: f32, sz: f32, warm: Hsla, alpha: f32, detailed: bool) {
    let pt = c.p(fx, fy);
    c.glow(w, pt, sz * 2.5, Hsla { a: alpha * 0.34, ..warm });
    // badan kertas trapesium membulat (lebih lebar di atas, mengecil di dasar)
    let top_w = sz * 0.78;
    let bot_w = sz * 0.52;
    let body_top = Hsla { l: (warm.l * 0.85).clamp(0.2, 0.85), a: alpha * 0.82, ..warm };
    let body_bot = Hsla { l: (warm.l * 1.15).min(0.94), a: alpha * 0.95, ..warm };
    poly(
        w,
        &[
            point(pt.x - px(top_w * 0.7), pt.y - px(sz)),
            point(pt.x + px(top_w * 0.7), pt.y - px(sz)),
            point(pt.x + px(top_w), pt.y - px(sz * 0.35)),
            point(pt.x + px(bot_w), pt.y + px(sz * 0.92)),
            point(pt.x - px(bot_w), pt.y + px(sz * 0.92)),
            point(pt.x - px(top_w), pt.y - px(sz * 0.35)),
        ],
        vgrad(body_top, body_bot),
    );
    // nyala api kecil di dasar lampion
    dot(w, point(pt.x, pt.y + px(sz * 0.65)), sz * 0.26, hsla(0.13, 0.96, 0.86, alpha * 0.95));
    if detailed {
        let frame = hsla(0.06, 0.5, if c.dark { 0.32 } else { 0.35 }, alpha * 0.65);
        let mut pb = PathBuilder::stroke(px(0.9));
        pb.move_to(point(pt.x - px(bot_w), pt.y + px(sz * 0.92)));
        pb.line_to(point(pt.x + px(bot_w), pt.y + px(sz * 0.92)));
        pb.move_to(point(pt.x, pt.y - px(sz)));
        pb.line_to(point(pt.x, pt.y + px(sz * 0.92)));
        if let Ok(path) = pb.build() {
            w.paint_path(path, frame);
        }
    }
}

/// Labu bergalur dengan tangkai melengkung dan opsional wajah Jack-o'-lantern menyala (Halloween & Thanksgiving).
fn paint_pumpkin(c: &Ctx, w: &mut Window, fx: f32, fy: f32, r: f32, body: Hsla, stem: Hsla, lit: Option<Hsla>) {
    let pt = c.p(fx, fy);
    if let Some(gl) = lit {
        c.glow(w, pt, r * 2.8, Hsla { a: gl.a * 0.45, ..gl });
    }
    let dark_rib = Hsla { l: (body.l * 0.78).clamp(0.12, 0.82), ..body };
    // tangkai labu melengkung di puncak
    let mut pb = PathBuilder::stroke(px((r * 0.16).max(2.2)));
    pb.move_to(point(pt.x, pt.y - px(r * 0.78)));
    pb.curve_to(point(pt.x + px(r * 0.26), pt.y - px(r * 1.25)), point(pt.x - px(r * 0.04), pt.y - px(r * 1.14)));
    if let Ok(path) = pb.build() {
        w.paint_path(path, stem);
    }
    // 3 lapis segmen labu + garis alur
    ellipse(w, point(pt.x - px(r * 0.42), pt.y), r * 0.76, r * 0.84, dark_rib);
    ellipse(w, point(pt.x + px(r * 0.42), pt.y), r * 0.76, r * 0.84, dark_rib);
    ellipse(w, pt, r * 0.78, r * 0.88, vgrad(Hsla { l: (body.l * 1.1).min(0.88), ..body }, body));
    arc_stroke(w, pt, r * 0.42, r * 0.84, -FRAC_PI_2 + 0.25, FRAC_PI_2 - 0.25, 0., 1.1, Hsla { a: body.a * 0.55, ..dark_rib });
    arc_stroke(w, pt, r * 0.42, r * 0.84, FRAC_PI_2 + 0.25, PI + FRAC_PI_2 - 0.25, 0., 1.1, Hsla { a: body.a * 0.55, ..dark_rib });
    if let Some(gl) = lit {
        // mata segitiga menyala
        for dir in [-1.0f32, 1.0] {
            let ex = pt.x + px(dir * r * 0.36);
            let ey = pt.y - px(r * 0.16);
            poly(w, &[point(ex, ey - px(r * 0.2)), point(ex - px(r * 0.18), ey + px(r * 0.12)), point(ex + px(r * 0.18), ey + px(r * 0.12))], gl);
        }
        // hidung segitiga kecil
        poly(w, &[point(pt.x, pt.y - px(r * 0.02)), point(pt.x - px(r * 0.1), pt.y + px(r * 0.12)), point(pt.x + px(r * 0.1), pt.y + px(r * 0.12))], gl);
        // senyum bergigi menyala
        poly(
            w,
            &[
                point(pt.x - px(r * 0.54), pt.y + px(r * 0.22)),
                point(pt.x - px(r * 0.3), pt.y + px(r * 0.34)),
                point(pt.x - px(r * 0.22), pt.y + px(r * 0.24)),
                point(pt.x - px(r * 0.08), pt.y + px(r * 0.38)),
                point(pt.x + px(r * 0.08), pt.y + px(r * 0.38)),
                point(pt.x + px(r * 0.22), pt.y + px(r * 0.24)),
                point(pt.x + px(r * 0.3), pt.y + px(r * 0.34)),
                point(pt.x + px(r * 0.54), pt.y + px(r * 0.22)),
                point(pt.x + px(r * 0.36), pt.y + px(r * 0.5)),
                point(pt.x, pt.y + px(r * 0.56)),
                point(pt.x - px(r * 0.36), pt.y + px(r * 0.5)),
            ],
            gl,
        );
    }
}

/// Hati dengan kilau kecil di lobus kiri atas (dipakai Valentine).
fn paint_heart(w: &mut Window, pt: Point<Pixels>, r: f32, col: Hsla, k: f32) {
    dot(w, point(pt.x - px(r * 0.46), pt.y), r * 0.62, col);
    dot(w, point(pt.x + px(r * 0.46), pt.y), r * 0.62, col);
    poly(
        w,
        &[
            point(pt.x - px(r * 1.04), pt.y + px(r * 0.18)),
            point(pt.x + px(r * 1.04), pt.y + px(r * 0.18)),
            point(pt.x, pt.y + px(r * 1.38)),
        ],
        col,
    );
    if r > 3.2 {
        dot(w, point(pt.x - px(r * 0.56), pt.y - px(r * 0.18)), r * 0.18, hsla(0., 0., 1., 0.45 * k));
    }
}

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::NewYear => {
            c.sky(w, hsla(0.68, 0.58, if dark { 0.18 } else { 0.52 }, 0.22 * k), 0.72);
            c.stars_rich(w, 72, 0.56, 0.55, 200);
            let gold = hsla(0.12, 0.88, if dark { 0.7 } else { 0.5 }, 1.);
            let champagne = hsla(0.13, 0.65, if dark { 0.82 } else { 0.62 }, 0.62 * k);
            // 2 letupan kembang api bergantian halus di kiri atas & kanan atas
            for (idx, (cx, cy, hue, off)) in [(0.14f32, 0.17f32, 0.12f32, 0.0f32), (0.74, 0.15, 0.94, 0.5)].into_iter().enumerate() {
                let cyc = 5.4;
                let ph = ((secs / cyc) + off) % 1.0;
                if ph < 0.78 {
                    let s = (ph / 0.78).sqrt();
                    let fade = (1. - ph / 0.78).powf(0.85) * (ph * 12.).min(1.);
                    let seed = (secs / cyc + off) as u32 * 13 + idx as u32 * 7 + 201;
                    c.firework_burst(w, cx, cy, m * 0.088 * s, s, fade, hsla(hue, 0.9, 0.68, 1.), seed);
                }
            }
            // menara jam tengah malam di kanan atas (berakar sampai skyline + atap + pucuk + bingkai ganda + 12 marka + jarum mulus + bandul)
            let clk = c.p(0.88, 0.17);
            let cr = m * 0.062;
            let tower_c = hsla(0.67, 0.32, if dark { 0.24 } else { 0.42 }, if dark { 0.34 } else { 0.18 });
            let shaft_top = f32::from(clk.y) - cr * 0.88;
            let shaft_h = (c.y0 + bh * 0.98 - shaft_top).max(cr * 2.0);
            w.paint_quad(fill(
                Bounds::new(point(clk.x - px(cr * 0.78), px(shaft_top)), size(px(cr * 1.56), px(shaft_h))),
                vgrad(tower_c, Hsla { a: tower_c.a * 0.78, ..tower_c }),
            ));
            // lis atap & pucuk menara menempel langsung di atas badan jam
            w.paint_quad(fill(
                Bounds::new(point(clk.x - px(cr * 0.92), px(shaft_top - 2.5)), size(px(cr * 1.84), px(4.5))),
                Hsla { l: (tower_c.l * 1.2).min(0.85), ..tower_c },
            ).corner_radii(px(1.)));
            poly(
                w,
                &[
                    point(clk.x - px(cr * 0.88), px(shaft_top)),
                    point(clk.x, px(shaft_top - cr * 0.82)),
                    point(clk.x + px(cr * 0.88), px(shaft_top)),
                ],
                tower_c,
            );
            let spire_tip = point(clk.x, px(shaft_top - cr * 1.12));
            let mut spire = PathBuilder::stroke(px(1.8));
            spire.move_to(point(clk.x, px(shaft_top - cr * 0.78)));
            spire.line_to(spire_tip);
            if let Ok(path) = spire.build() {
                w.paint_path(path, Hsla { a: 0.65 * k, ..gold });
            }
            c.glow(w, clk, cr * 2.7, Hsla { a: 0.3 * k, ..gold });
            let cb_out = Bounds::new(point(clk.x - px(cr), clk.y - px(cr)), size(px(cr * 2.), px(cr * 2.)));
            w.paint_quad(fill(cb_out, Hsla { a: 0.14 * k, ..gold }).corner_radii(px(cr)).border_widths(px(2.4)).border_color(Hsla { a: 0.62 * k, ..gold }));
            let ir = cr * 0.84;
            let cb_in = Bounds::new(point(clk.x - px(ir), clk.y - px(ir)), size(px(ir * 2.), px(ir * 2.)));
            w.paint_quad(fill(cb_in, gpui::transparent_black()).corner_radii(px(ir)).border_widths(px(1.1)).border_color(Hsla { a: 0.42 * k, ..gold }));
            // 12 strip marka angka jam (digabung 1 PathBuilder)
            let mut ticks = PathBuilder::stroke(px(1.4));
            for i in 0..12 {
                let a = i as f32 * TAU / 12. - FRAC_PI_2;
                let inner = if i % 3 == 0 { cr * 0.64 } else { cr * 0.73 };
                ticks.move_to(point(clk.x + px(a.cos() * inner), clk.y + px(a.sin() * inner)));
                ticks.line_to(point(clk.x + px(a.cos() * cr * 0.82), clk.y + px(a.sin() * cr * 0.82)));
            }
            if let Ok(path) = ticks.build() {
                w.paint_path(path, Hsla { a: 0.65 * k, ..gold });
            }
            // jarum jam, menit & detik bergerak searah jarum jam secara mulus + bandul di bawah
            let sec_a = -FRAC_PI_2 + (secs * 0.55).rem_euclid(TAU);
            let min_a = -FRAC_PI_2 - 0.08 + (secs * 0.55 / 60.0).rem_euclid(TAU);
            let hr_a = -FRAC_PI_2 - 0.18 + (secs * 0.55 / 720.0).rem_euclid(TAU);
            let mut hands = PathBuilder::stroke(px(2.2));
            hands.move_to(clk);
            hands.line_to(point(clk.x + px(hr_a.cos() * cr * 0.46), clk.y + px(hr_a.sin() * cr * 0.46)));
            hands.move_to(clk);
            hands.line_to(point(clk.x + px(min_a.cos() * cr * 0.68), clk.y + px(min_a.sin() * cr * 0.68)));
            if let Ok(path) = hands.build() {
                w.paint_path(path, Hsla { a: 0.8 * k, ..gold });
            }
            let pend = 0.22 * (secs * 1.4).sin();
            let pend_end = point(clk.x + px(pend.sin() * cr * 0.9), clk.y + px(cr * 1.05 + pend.cos() * cr * 0.85));
            let mut fine = PathBuilder::stroke(px(1.1));
            fine.move_to(clk);
            fine.line_to(point(clk.x + px(sec_a.cos() * cr * 0.72), clk.y + px(sec_a.sin() * cr * 0.72)));
            fine.move_to(point(clk.x, clk.y + px(cr * 1.02)));
            fine.line_to(pend_end);
            if let Ok(path) = fine.build() {
                w.paint_path(path, champagne);
            }
            dot(w, clk, 2.5, Hsla { a: 0.85 * k, ..gold });
            dot(w, pend_end, 4.2, Hsla { a: 0.55 * k, ..gold });
            c.star_sparkle(w, spire_tip, 5.5, champagne);
            // 2 tingkat string_lights emas hangat
            c.string_lights(w, 0.015, 0.042, 16, gold, false);
            c.string_lights(w, 0.052, 0.058, 12, champagne, false);
            // siluet gedung kota di tepi kiri & kanan bawah dengan lampu jendela
            let bldg = hsla(0.68, 0.35, if dark { 0.2 } else { 0.42 }, if dark { 0.36 } else { 0.16 });
            c.buildings(w, bldg, gold, 18, false);
            // parapet balkon rendah di sudut kiri bawah sebagai alas gelas sampanye
            let parapet = hsla(0.67, 0.28, if dark { 0.22 } else { 0.4 }, if dark { 0.46 } else { 0.24 });
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.978), size(px(bw * 0.145), px(bh * 0.024))), parapet));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.975), size(px(bw * 0.148), px(2.6))), Hsla { l: (parapet.l * 1.35).min(0.85), ..parapet }).corner_radii(px(1.)));
            // gelas sampanye & gelembung berkilau naik di atas parapet kiri bawah
            let gx = 0.075f32;
            let flute_c = Hsla { a: 0.48 * k, ..champagne };
            poly(w, &[c.p(gx - 0.015, 0.85), c.p(gx + 0.015, 0.85), c.p(gx + 0.009, 0.93), c.p(gx - 0.009, 0.93)], vgrad(flute_c, Hsla { a: 0.25 * k, ..gold }));
            let mut glass = PathBuilder::stroke(px(1.4));
            glass.move_to(c.p(gx, 0.93));
            glass.line_to(c.p(gx, 0.976));
            glass.move_to(c.p(gx - 0.014, 0.976));
            glass.line_to(c.p(gx + 0.014, 0.976));
            if let Ok(path) = glass.build() {
                w.paint_path(path, flute_c);
            }
            for i in 0..10u32 {
                let ph = (rnd(i, 204) + secs * (0.09 + rnd(i, 206) * 0.08)) % 1.0;
                let bfx = gx + (rnd(i, 207) - 0.5) * 0.032 + 0.005 * (secs * 2. + i as f32).sin();
                let bfy = 0.86 - ph * 0.22;
                dot(w, c.p(bfx, bfy), 1.3 + rnd(i, 208) * 1.4, Hsla { a: (1. - ph) * 0.65 * k, ..champagne });
            }
            // pita streamer menggantung dari tepi atas (y=0.0) di kedua sisi + konfeti
            let mut rib = PathBuilder::stroke(px(1.5));
            for (rx, len, ph) in [(0.04f32, 0.24f32, 0.0f32), (0.17, 0.19, 1.4), (0.81, 0.21, 2.2), (0.955, 0.26, 3.1)] {
                let sw = 0.01 * (secs * 1.3 + ph).sin();
                let mid_x = rx + sw * 0.55;
                rib.move_to(c.p(rx, 0.0));
                rib.curve_to(c.p(mid_x, len * 0.5), c.p(rx + 0.014 + sw * 0.3, len * 0.25));
                rib.curve_to(c.p(rx + sw, len), c.p(mid_x - 0.014, len * 0.75));
            }
            if let Ok(path) = rib.build() {
                w.paint_path(path, Hsla { a: 0.45 * k, ..gold });
            }
            c.confetti(w, 46, 205);
            c.ground(w, hsla(0.12, 0.6, if dark { 0.32 } else { 0.65 }, 0.16 * k), 0.1);
        }
        Scene::Eid => {
            c.sky(w, hsla(0.45, 0.58, if dark { 0.18 } else { 0.52 }, 0.22 * k), 0.7);
            c.stars_rich(w, 64, 0.54, 0.5, 210);
            let gold = hsla(0.12, 0.85, if dark { 0.72 } else { 0.5 }, 1.);
            let em_hi = hsla(0.42, 0.62, if dark { 0.48 } else { 0.44 }, 0.22 * k);
            // pola ornamen bintang Islami 8-sudut geometris samar di kiri & kanan atas (bebas tumpang tindih bulan sabit)
            for (ox, oy, r) in [(0.08f32, 0.13f32, m * 0.065), (0.735, 0.11, m * 0.046)] {
                let pt = c.p(ox, oy);
                let rot = secs * 0.05;
                arc_stroke(w, pt, r, r, 0., TAU, 0., 1.0, Hsla { a: 0.18 * k, ..gold });
                arc_stroke(w, pt, r * 0.68, r * 0.68, 0., TAU, 0., 0.9, em_hi);
                star_poly(w, pt, r * 0.88, r * 0.46, 8, rot, Hsla { a: 0.12 * k, ..gold });
                star_poly(w, pt, r * 0.52, r * 0.24, 8, -rot + PI / 8., Hsla { a: 0.16 * k, ..gold });
            }
            c.shooting_star(w, 12.5, Hsla { a: 0.7 * k, ..gold }, 213);
            // bulan sabit emas + bintang 8-sudut bercahaya di kanan atas
            c.crescent(w, 0.85, 0.15, m * 0.048, Hsla { a: 0.78 * k, ..gold });
            let st_pt = c.p(0.895, 0.13);
            c.glow(w, st_pt, m * 0.045, Hsla { a: 0.3 * k, ..gold });
            star_poly(w, st_pt, m * 0.017, m * 0.007, 8, secs * 0.15, Hsla { a: 0.82 * k, ..gold });
            c.star_sparkle(w, st_pt, m * 0.022, Hsla { a: 0.65 * k, ..gold });
            // 3 ketupat beranyaman 3x3 bergoyang di kiri atas & kanan
            let green1 = hsla(0.36, 0.58, if dark { 0.48 } else { 0.4 }, 0.58 * k);
            let green2 = hsla(0.14, 0.76, if dark { 0.66 } else { 0.5 }, 0.58 * k);
            c.ketupat(w, 0.07, 0.19, m * 0.04, green1, green2, 0.0);
            c.ketupat(w, 0.155, 0.25, m * 0.032, green2, green1, 1.3);
            c.ketupat(w, 0.93, 0.27, m * 0.034, green1, green2, 2.2);
            // arsitektur masjid rinci di tepi kiri & kanan bawah: kubah utama + kubah pendamping + menara kembar bertingkat
            let mosq = hsla(0.46, 0.38, if dark { 0.28 } else { 0.46 }, if dark { 0.38 } else { 0.2 });
            let mosq_back = hsla(0.46, 0.34, if dark { 0.22 } else { 0.52 }, if dark { 0.28 } else { 0.15 });
            // kubah pendamping kecil
            c.dome_sil(w, 0.02, 1.0, 0.09, 0.11, mosq_back);
            c.dome_sil(w, 0.155, 1.0, 0.085, 0.105, mosq_back);
            c.dome_sil(w, 0.835, 1.0, 0.085, 0.105, mosq_back);
            c.dome_sil(w, 0.98, 1.0, 0.09, 0.11, mosq_back);
            // kubah utama
            c.dome_sil(w, 0.085, 1.0, 0.14, 0.175, mosq);
            c.dome_sil(w, 0.915, 1.0, 0.145, 0.185, mosq);
            // menara kembar bertingkat (balkon ganda + kubah lancip + bulan sabit pucuk)
            for mx in [0.195f32, 0.805f32] {
                w.paint_quad(fill(Bounds::new(c.p(mx - 0.009, 0.72), size(px(bw * 0.018), px(bh * 0.28))), vgrad(mosq, clear(mosq))));
                // 2 balkon menara
                for by in [0.76f32, 0.83f32] {
                    w.paint_quad(fill(Bounds::new(c.p(mx - 0.015, by), size(px(bw * 0.03), px(3.5))), Hsla { l: (mosq.l * 1.25).min(0.85), ..mosq }).corner_radii(px(1.)));
                }
                // kubah lancip menara + puncak sabit menempel langsung ke pucuk
                poly(w, &[c.p(mx - 0.012, 0.72), c.p(mx, 0.655), c.p(mx + 0.012, 0.72)], mosq);
                let cr_fy = 0.655 - 4.5 / bh.max(1.0);
                let mut fin = PathBuilder::stroke(px(1.3));
                fin.move_to(c.p(mx, 0.658));
                fin.line_to(c.p(mx, cr_fy));
                if let Ok(path) = fin.build() {
                    w.paint_path(path, Hsla { a: 0.7 * k, ..gold });
                }
                c.crescent(w, mx, cr_fy, 4.2, Hsla { a: 0.72 * k, ..gold });
            }
            // kilau hangat dari jendela lengkung & obor malam takbiran bertiang berkedip lembut
            c.glow_ellipse(w, c.p(0.085, 0.94), bw * 0.065, bh * 0.035, Hsla { a: 0.24 * k, ..gold });
            c.glow_ellipse(w, c.p(0.915, 0.94), bw * 0.065, bh * 0.035, Hsla { a: 0.24 * k, ..gold });
            let pole_c = hsla(0.08, 0.38, if dark { 0.34 } else { 0.38 }, 0.62 * k);
            for (tx, ph) in [(0.03f32, 0.2f32), (0.145, 1.7), (0.855, 2.8), (0.97, 4.1)] {
                let fl = 0.84 + 0.16 * (secs * 3.1 + ph).sin();
                let tp = c.p(tx, 0.935);
                let pole_h = (c.y0 + bh - f32::from(tp.y) - 2.0).max(4.0);
                w.paint_quad(fill(Bounds::new(point(tp.x - px(1.5), tp.y + px(2.0)), size(px(3.0), px(pole_h))), pole_c));
                w.paint_quad(fill(Bounds::new(point(tp.x - px(3.2), tp.y + px(1.0)), size(px(6.4), px(3.2))), Hsla { l: (pole_c.l * 1.25).min(0.85), ..pole_c }).corner_radii(px(1.)));
                c.glow(w, tp, 14. * fl, Hsla { a: 0.34 * k, ..gold });
                ellipse(w, tp, 2.6, 5.2 * fl, hsla(0.1, 0.92, 0.68, 0.75 * k));
            }
            c.fireflies(w, 16, 0.56, 0.92, Hsla { a: 0.55 * k, ..gold }, 215);
            c.rising(w, 18, 0.018, 0.03, 0.9, 1.5, Hsla { a: 0.45 * k, ..gold }, 218);
            c.ground(w, hsla(0.45, 0.42, if dark { 0.18 } else { 0.52 }, 0.16 * k), 0.1);
        }
        Scene::Ramadan => {
            c.sky(w, hsla(0.66, 0.6, if dark { 0.16 } else { 0.5 }, 0.24 * k), 0.76);
            c.stars_rich(w, 82, 0.6, 0.56, 220);
            let gold = hsla(0.11, 0.88, if dark { 0.72 } else { 0.54 }, 1.);
            let silver_gold = hsla(0.13, 0.55, if dark { 0.88 } else { 0.68 }, 0.82 * k);
            // bulan sabit perak-emas bercahaya di kiri atas + awan tipis melintas mulus & bintang jatuh
            c.crescent(w, 0.135, 0.145, m * 0.048, silver_gold);
            c.cloud_drift(w, 0.15, 0.18, 0.0048, bw * 0.085, bh * 0.026, hsla(0.64, 0.35, if dark { 0.72 } else { 0.92 }, 0.2 * k));
            c.shooting_star(w, 13.5, silver_gold, 223);
            // 3 lentera fanoos gantung standar
            let body = hsla(0.09, 0.72, if dark { 0.54 } else { 0.46 }, 0.56 * k);
            let gl = Hsla { a: 0.4 * k, ..gold };
            c.lantern(w, 0.82, 0.15, m * 0.04, body, gl, 0.2);
            c.lantern(w, 0.93, 0.21, m * 0.032, body, gl, 1.5);
            c.lantern(w, 0.055, 0.25, m * 0.032, body, gl, 2.7);
            // fanoos Maroko siluet heksagonal berpola bintang menggantung rendah di kanan
            let fsw = 0.006 * (secs * 0.85 + 0.7).sin();
            let fc = c.p(0.885 + fsw, 0.49);
            let fr = m * 0.046;
            let brass = hsla(0.1, 0.65, if dark { 0.56 } else { 0.42 }, 0.68 * k);
            c.glow(w, fc, fr * 3.0, Hsla { a: 0.35 * k, ..gold });
            let mut chain = PathBuilder::stroke(px(1.3));
            chain.move_to(c.p(0.885, 0.0));
            chain.line_to(point(fc.x, fc.y - px(fr * 1.45)));
            if let Ok(path) = chain.build() {
                w.paint_path(path, Hsla { a: 0.45 * k, ..brass });
            }
            // kubah tutup fanoos + badan heksagonal + bintang kaca di tengah + rumbai
            poly(w, &[point(fc.x - px(fr * 0.55), fc.y - px(fr * 0.82)), point(fc.x, fc.y - px(fr * 1.45)), point(fc.x + px(fr * 0.55), fc.y - px(fr * 0.82))], brass);
            poly(
                w,
                &[
                    point(fc.x - px(fr * 0.55), fc.y - px(fr * 0.82)),
                    point(fc.x + px(fr * 0.55), fc.y - px(fr * 0.82)),
                    point(fc.x + px(fr * 0.74), fc.y),
                    point(fc.x + px(fr * 0.48), fc.y + px(fr * 0.9)),
                    point(fc.x - px(fr * 0.48), fc.y + px(fr * 0.9)),
                    point(fc.x - px(fr * 0.74), fc.y),
                ],
                vgrad(Hsla { a: 0.52 * k, ..gold }, Hsla { a: 0.32 * k, ..body }),
            );
            star_poly(w, fc, fr * 0.46, fr * 0.22, 8, 0.0, hsla(0.13, 0.95, 0.82, 0.72 * k));
            let mut f_rib = PathBuilder::stroke(px(1.4));
            f_rib.move_to(point(fc.x - px(fr * 0.55), fc.y - px(fr * 0.82)));
            f_rib.line_to(point(fc.x - px(fr * 0.74), fc.y));
            f_rib.line_to(point(fc.x - px(fr * 0.48), fc.y + px(fr * 0.9)));
            f_rib.line_to(point(fc.x + px(fr * 0.48), fc.y + px(fr * 0.9)));
            f_rib.line_to(point(fc.x + px(fr * 0.74), fc.y));
            f_rib.line_to(point(fc.x + px(fr * 0.55), fc.y - px(fr * 0.82)));
            f_rib.move_to(point(fc.x, fc.y + px(fr * 0.9)));
            f_rib.line_to(point(fc.x + px(fsw * 110.), fc.y + px(fr * 1.48)));
            if let Ok(path) = f_rib.build() {
                w.paint_path(path, brass);
            }
            // gerbang lengkung timur tengah dengan tirai tipis di tepi kiri bawah
            let arch_top = hsla(0.11, 0.78, if dark { 0.48 } else { 0.62 }, if dark { 0.28 } else { 0.16 });
            let arch_frame = hsla(0.66, 0.35, if dark { 0.34 } else { 0.45 }, 0.42 * k);
            c.arch_window(w, 0.025, 0.67, 0.13, 0.33, arch_top, clear(arch_top), arch_frame);
            let sw_c = 0.005 * (secs * 0.7).sin();
            let drape = hsla(0.66, 0.35, if dark { 0.45 } else { 0.65 }, 0.22 * k);
            poly(w, &[c.p(0.025, 0.77), c.p(0.068, 0.77), c.p(0.042 + sw_c, 0.99), c.p(0.022, 0.99)], drape);
            poly(w, &[c.p(0.112, 0.77), c.p(0.155, 0.77), c.p(0.158, 0.99), c.p(0.138 + sw_c, 0.99)], drape);
            // kubah masjid jauh di kanan bawah
            let far_mosq = hsla(0.66, 0.35, if dark { 0.24 } else { 0.46 }, if dark { 0.34 } else { 0.18 });
            c.dome_sil(w, 0.91, 1.0, 0.14, 0.15, far_mosq);
            // kunang-kunang & percik cahaya emas naik tenang
            c.fireflies(w, 16, 0.52, 0.92, Hsla { a: 0.52 * k, ..gold }, 225);
            c.rising(w, 18, 0.018, 0.028, 0.9, 1.4, Hsla { a: 0.42 * k, ..gold }, 228);
            c.ground(w, hsla(0.66, 0.42, if dark { 0.16 } else { 0.48 }, 0.18 * k), 0.1);
        }
        Scene::LunarNewYear => {
            c.sky(w, hsla(0.99, 0.62, if dark { 0.2 } else { 0.58 }, 0.22 * k), 0.68);
            let red = hsla(0.0, 0.84, if dark { 0.5 } else { 0.48 }, 0.58 * k);
            let gold = hsla(0.12, 0.92, if dark { 0.68 } else { 0.52 }, 0.55 * k);
            // awan lembut merah-emas melintas mulus di langit atas
            let cl_fill = hsla(0.04, 0.68, if dark { 0.42 } else { 0.72 }, 0.22 * k);
            c.cloud_drift(w, 0.11, 0.09, 0.0046, bw * 0.08, bh * 0.026, cl_fill);
            c.cloud_drift(w, 0.89, 0.105, -0.004, bw * 0.075, bh * 0.024, cl_fill);
            // 2 letupan kembang api merah-emas di tepi atas
            for (idx, (cx, cy, off)) in [(0.21f32, 0.14f32, 0.15f32), (0.79, 0.14, 0.65)].into_iter().enumerate() {
                let ph = ((secs / 5.2) + off) % 1.0;
                if ph < 0.76 {
                    let s = (ph / 0.76).sqrt();
                    let fade = (1. - ph / 0.76) * (ph * 10.).min(1.);
                    let col = if idx == 0 { hsla(0.11, 0.95, 0.68, 1.) } else { hsla(0.0, 0.88, 0.62, 1.) };
                    c.firework_burst(w, cx, cy, m * 0.075 * s, s, fade, col, 231 + idx as u32 * 5);
                }
            }
            // 4 lampion merah besar rinci + 2 lampion kecil
            c.lantern(w, 0.07, 0.15, m * 0.048, red, gold, 0.0);
            c.lantern(w, 0.165, 0.21, m * 0.038, red, gold, 1.1);
            c.lantern(w, 0.93, 0.15, m * 0.048, red, gold, 2.0);
            c.lantern(w, 0.835, 0.21, m * 0.038, red, gold, 3.1);
            c.lantern(w, 0.115, 0.34, m * 0.024, red, gold, 1.8);
            c.lantern(w, 0.885, 0.34, m * 0.024, red, gold, 2.8);
            // simpul pita merah (Chinese knot) berlian bertali gantung dari atas + rumbai di kedua tepi
            for (kx, ph) in [(0.038f32, 0.4f32), (0.962, 2.1)] {
                let sw = 0.005 * (secs * 1.0 + ph).sin();
                let kc = c.p(kx + sw, 0.49);
                let ks = m * 0.026;
                let mut cord = PathBuilder::stroke(px(1.3));
                cord.move_to(c.p(kx, 0.0));
                cord.line_to(point(kc.x, kc.y - px(ks)));
                if let Ok(path) = cord.build() {
                    w.paint_path(path, Hsla { a: 0.52 * k, ..red });
                }
                poly(w, &[point(kc.x, kc.y - px(ks)), point(kc.x + px(ks * 0.82), kc.y), point(kc.x, kc.y + px(ks)), point(kc.x - px(ks * 0.82), kc.y)], red);
                let mut kp = PathBuilder::stroke(px(1.3));
                kp.move_to(point(kc.x - px(ks * 0.4), kc.y - px(ks * 0.45)));
                kp.line_to(point(kc.x + px(ks * 0.4), kc.y + px(ks * 0.45)));
                kp.move_to(point(kc.x + px(ks * 0.4), kc.y - px(ks * 0.45)));
                kp.line_to(point(kc.x - px(ks * 0.4), kc.y + px(ks * 0.45)));
                kp.move_to(point(kc.x, kc.y + px(ks)));
                kp.line_to(point(kc.x + px(sw * 90.), kc.y + px(ks * 2.1)));
                if let Ok(path) = kp.build() {
                    w.paint_path(path, gold);
                }
            }
            // atap pagoda bertingkat 2 di kiri & kanan bawah dengan tiang merah dan papan aksen emas
            let roof = hsla(0.01, 0.52, if dark { 0.32 } else { 0.44 }, if dark { 0.38 } else { 0.22 });
            let pillar = hsla(0.0, 0.72, if dark { 0.42 } else { 0.46 }, 0.42 * k);
            for cx in [0.095f32, 0.905f32] {
                c.pagoda_roof(w, cx, 0.92, 0.18, 0.055, roof);
                c.pagoda_roof(w, cx, 0.835, 0.135, 0.048, roof);
                // tiang merah & papan aksen emas bersih di bawah cucuran atap di antara kedua tiang
                for dx in [-0.042f32, 0.042f32] {
                    w.paint_quad(fill(Bounds::new(c.p(cx + dx - 0.004, 0.92), size(px(bw * 0.008), px(bh * 0.08))), pillar));
                }
                let plaque = Bounds::new(c.p(cx - 0.026, 0.926), size(px(bw * 0.052), px(bh * 0.022)));
                w.paint_quad(fill(plaque, Hsla { a: 0.35 * k, ..gold }).corner_radii(px(1.5)).border_widths(px(1.)).border_color(gold));
            }
            // percik emas & kelopak merah naik di tepi
            c.rising(w, 26, 0.028, 0.045, 1.1, 1.8, Hsla { a: 0.56 * k, ..gold }, 230);
            c.rising(w, 16, 0.02, 0.032, 1.6, 2.0, Hsla { a: 0.46 * k, ..red }, 236);
            c.ground(w, hsla(0.02, 0.58, if dark { 0.24 } else { 0.58 }, 0.16 * k), 0.09);
        }
        Scene::Christmas => {
            c.sky(w, hsla(0.62, 0.54, if dark { 0.18 } else { 0.55 }, 0.22 * k), 0.72);
            c.stars_rich(w, 56, 0.48, 0.48, 240);
            // bintang Bethlehem besar di kanan atas (8 sudut + sparkle + halo + sinar jatuh)
            let star = hsla(0.13, 0.92, 0.8, 0.82 * k);
            let beth = c.p(0.86, 0.14);
            c.glow(w, beth, m * 0.12, Hsla { a: 0.32 * k, ..star });
            poly(w, &[point(beth.x - px(2.), beth.y), point(beth.x + px(2.), beth.y), point(beth.x, beth.y + px(m * 0.14))], vgrad(Hsla { a: 0.45 * k, ..star }, clear(star)));
            star_poly(w, beth, m * 0.038, m * 0.014, 8, secs * 0.08, Hsla { a: 0.62 * k, ..star });
            c.star_sparkle(w, beth, m * 0.052, star);
            // karangan bunga holly (wreath) berdaun hijau + beri merah + pita gantung dari tepi atas di kiri atas
            let wr = c.p(0.085, 0.145);
            let wr_r = m * 0.042;
            let holly = hsla(0.36, 0.56, if dark { 0.38 } else { 0.36 }, 0.58 * k);
            let berry = hsla(0.0, 0.86, if dark { 0.58 } else { 0.48 }, 0.72 * k);
            let mut wr_rib = PathBuilder::stroke(px(2.8));
            wr_rib.move_to(c.p(0.085, 0.0));
            wr_rib.line_to(point(wr.x, wr.y - px(wr_r * 0.85)));
            if let Ok(path) = wr_rib.build() {
                w.paint_path(path, Hsla { a: 0.64 * k, ..berry });
            }
            for i in 0..14 {
                let a = i as f32 * TAU / 14.;
                let lp = point(wr.x + px(a.cos() * wr_r), wr.y + px(a.sin() * wr_r));
                rot_ellipse(w, lp, wr_r * 0.32, wr_r * 0.15, a + FRAC_PI_2, holly);
                if i % 3 == 0 {
                    dot(w, point(lp.x + px(a.cos() * 3.), lp.y + px(a.sin() * 3.)), 2.3, berry);
                }
            }
            rot_ellipse(w, point(wr.x - px(7.), wr.y + px(wr_r + 3.)), 7.5, 3.6, -0.4, berry);
            rot_ellipse(w, point(wr.x + px(7.), wr.y + px(wr_r + 3.)), 7.5, 3.6, 0.4, berry);
            dot(w, point(wr.x, wr.y + px(wr_r + 2.)), 2.8, berry);
            // gugusan bukit bersalju berlapis di sudut kiri & kanan bawah
            let snow_far = hsla(0.6, 0.24, if dark { 0.68 } else { 0.92 }, if dark { 0.2 } else { 0.16 });
            let snow_near = hsla(0.6, 0.18, if dark { 0.86 } else { 0.97 }, if dark { 0.28 } else { 0.2 });
            c.hill(w, 0.14, 0.22, 0.13, snow_far);
            c.hill(w, 0.86, 0.22, 0.13, snow_far);
            c.hill(w, 0.06, 0.19, 0.1, snow_near);
            c.hill(w, 0.94, 0.19, 0.1, snow_near);
            // pohon Natal rinci di kiri & kanan (bersalju + rantai tinsel + ornamen + bintang + tumpukan kado)
            let pine = hsla(0.38, 0.48, if dark { 0.32 } else { 0.36 }, 0.48 * k);
            let snow_cap = hsla(0.6, 0.22, if dark { 0.9 } else { 0.98 }, 0.48 * k);
            for (fx, hgt, off) in [(0.085f32, 0.31f32, 0u32), (0.915, 0.29, 20)] {
                c.pine_detailed(w, fx, hgt, pine, Some(snow_cap));
                // rantai tinsel melengkung zig-zag
                let mut tin = PathBuilder::stroke(px(1.5));
                for tier in 0..3 {
                    let tf = tier as f32;
                    let ty = 1. - hgt + (0.24 + tf * 0.22) * hgt;
                    let tw = 0.018 + tf * 0.011;
                    tin.move_to(c.p(fx - tw, ty));
                    tin.curve_to(c.p(fx + tw, ty + hgt * 0.06), c.p(fx, ty + hgt * 0.095));
                }
                if let Ok(path) = tin.build() {
                    w.paint_path(path, Hsla { a: 0.55 * k, ..star });
                }
                // bintang puncak
                let top_p = c.p(fx, 1. - hgt - 0.012);
                c.glow(w, top_p, m * 0.032, Hsla { a: 0.35 * k, ..star });
                star_poly(w, top_p, m * 0.015, m * 0.006, 5, -FRAC_PI_2, star);
                // ornamen bola berkilau warna-warni
                for i in 0..9u32 {
                    let t = (i as f32 + 0.5) / 9.;
                    let ox = fx + (rnd(i + off, 241) - 0.5) * 0.068 * t;
                    let oy = 1. - hgt + 0.04 + t * hgt * 0.78;
                    let tw = 0.65 + 0.35 * (secs * 1.4 + i as f32).sin();
                    let col = hsla([0.0, 0.12, 0.55, 0.34, 0.88][i as usize % 5], 0.86, 0.64, 0.72 * tw * k);
                    let op = c.p(ox, oy);
                    dot(w, op, 3.0, col);
                    dot(w, point(op.x - px(1.), op.y - px(1.)), 1.0, hsla(0., 0., 1., 0.5 * tw * k));
                }
                // tumpukan kotak kado berpita di kaki pohon
                let dir = if fx < 0.5 { 1.0 } else { -1.0 };
                paint_gift_box(w, c.p(fx + dir * 0.036, 0.992), 16., 13., hsla(0.0, 0.78, 0.5, 0.62 * k), star);
                paint_gift_box(w, c.p(fx - dir * 0.028, 0.992), 13., 10., hsla(0.57, 0.7, 0.52, 0.62 * k), hsla(0.0, 0.82, 0.6, 0.7 * k));
            }
            // salju 2 lapis (kecil jauh & besar dekat)
            let flake_far = if dark { hsla(0.6, 0.2, 0.96, 0.35 * k) } else { hsla(0.6, 0.3, 0.58, 0.32 * k) };
            let flake_near = if dark { hsla(0.6, 0.15, 0.98, 0.58 * k) } else { hsla(0.6, 0.3, 0.5, 0.5 * k) };
            c.falling(w, ((bw * bh) / 14000.).clamp(20., 70.) as u32, 0.022, 0.03, 0.8, 0.9, 0.01, flake_far, 245);
            c.falling(w, ((bw * bh) / 20000.).clamp(14., 45.) as u32, 0.042, 0.048, 1.7, 1.6, 0.018, flake_near, 249);
            c.ground(w, hsla(0.6, 0.2, if dark { 0.85 } else { 0.96 }, 0.2 * k), 0.08);
        }
        Scene::Independence => {
            c.sky(w, hsla(0.56, 0.62, if dark { 0.26 } else { 0.68 }, 0.2 * k), 0.62);
            let cl = hsla(0.56, 0.18, if dark { 0.88 } else { 0.98 }, if dark { 0.22 } else { 0.28 });
            c.cloud_drift(w, 0.26, 0.11, 0.0052, bw * 0.08, bh * 0.036, cl);
            c.cloud_drift(w, 0.72, 0.13, 0.0042, bw * 0.085, bh * 0.038, cl);
            let red = hsla(0.0, 0.86, if dark { 0.52 } else { 0.48 }, 0.58 * k);
            let white = hsla(0.0, 0.0, if dark { 0.94 } else { 0.98 }, if dark { 0.54 * k } else { 0.78 });
            let gold = hsla(0.12, 0.9, if dark { 0.7 } else { 0.52 }, 0.8 * k);
            let pole = hsla(0.08, 0.25, if dark { 0.65 } else { 0.45 }, 0.52 * k);
            // umbul-umbul bunting merah-putih di kiri & kanan atas
            c.bunting(w, 0.0, 0.27, 0.015, 0.04, 8, &[red, white]);
            c.bunting(w, 0.73, 1.0, 0.015, 0.04, 8, &[white, red]);
            // 2 tiang bendera tinggi dengan puncak bola emas tepat di sumbu tiang + bendera Merah Putih berkibar
            c.flag_wave(w, 0.045, 0.15, 0.125, 0.085, red, white, pole);
            let fp1 = c.p(0.045, 0.14);
            dot(w, point(fp1.x + px(1.5), fp1.y - px(2.0)), 4.2, gold);
            c.flag_wave(w, 0.825, 0.18, 0.12, 0.082, red, white, pole);
            let fp2 = c.p(0.825, 0.17);
            dot(w, point(fp2.x + px(1.5), fp2.y - px(2.0)), 4.2, gold);
            // siluet tugu monumen runcing (Monas) bercahaya puncak emas menempel langsung di pelataran puncak
            let mon = hsla(0.56, 0.12, if dark { 0.78 } else { 0.42 }, if dark { 0.34 } else { 0.22 });
            poly(w, &[c.p(0.865, 1.0), c.p(0.885, 0.945), c.p(0.955, 0.945), c.p(0.975, 1.0)], mon);
            poly(w, &[c.p(0.892, 0.945), c.p(0.905, 0.905), c.p(0.935, 0.905), c.p(0.948, 0.945)], mon);
            poly(w, &[c.p(0.911, 0.905), c.p(0.916, 0.72), c.p(0.924, 0.72), c.p(0.929, 0.905)], vgrad(Hsla { l: (mon.l * 1.15).min(0.95), ..mon }, mon));
            w.paint_quad(fill(Bounds::new(c.p(0.908, 0.715), size(px(bw * 0.024), px((bh * 0.006).max(4.5)))), mon));
            let flame_base = c.p(0.92, 0.715);
            c.glow(w, point(flame_base.x, flame_base.y - px(9.)), m * 0.038, Hsla { a: 0.4 * k, ..gold });
            poly(
                w,
                &[
                    point(flame_base.x - px(3.8), flame_base.y + px(0.5)),
                    point(flame_base.x - px(4.4), flame_base.y - px(6.0)),
                    point(flame_base.x, flame_base.y - px(17.5)),
                    point(flame_base.x + px(4.4), flame_base.y - px(6.0)),
                    point(flame_base.x + px(3.8), flame_base.y + px(0.5)),
                ],
                gold,
            );
            // gerbang gapura kemerdekaan di kiri bawah
            let gate = hsla(0.0, 0.55, if dark { 0.44 } else { 0.46 }, if dark { 0.36 } else { 0.22 });
            w.paint_quad(fill(Bounds::new(c.p(0.04, 0.81), size(px(bw * 0.024), px(bh * 0.19))), vgrad(gate, clear(gate))));
            w.paint_quad(fill(Bounds::new(c.p(0.136, 0.81), size(px(bw * 0.024), px(bh * 0.19))), vgrad(gate, clear(gate))));
            w.paint_quad(fill(Bounds::new(c.p(0.032, 0.79), size(px(bw * 0.136), px(bh * 0.024))), red).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(c.p(0.045, 0.775), size(px(bw * 0.11), px(bh * 0.015))), white).corner_radii(px(2.)));
            // merpati putih kecil melintas mulus di atas
            let dove = hsla(0.0, 0.0, if dark { 0.96 } else { 0.98 }, 0.62 * k);
            c.birds_flock(w, 4, 0.14, 0.018, 1.0, 7.2, dove, 256);
            // konfeti merah-putih berputar dengan pudar halus di zona baca tengah
            for i in 0..38u32 {
                let speed = 0.028 + rnd(i, 251) * 0.042;
                let fy = (rnd(i, 252) + secs * speed).rem_euclid(1.06) - 0.03;
                let raw = rnd(i, 253);
                let fx = if raw < 0.42 { raw * 0.52 } else if raw > 0.58 { 0.78 + (raw - 0.58) * 0.52 } else { raw };
                let center_fade = if fx > 0.22 && fx < 0.78 {
                    ((0.26 - fy) / 0.10).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                if center_fade <= 0.01 {
                    continue;
                }
                let base_col = if i % 2 == 0 { red } else { white };
                let col = Hsla { a: base_col.a * center_fade, ..base_col };
                let spin = (secs * 1.6 + i as f32).sin().abs().max(0.3);
                ellipse(w, c.p(fx, fy), 3.6 * spin, 2.2, col);
            }
            c.ground(w, hsla(0.0, 0.5, if dark { 0.28 } else { 0.62 }, 0.14 * k), 0.08);
        }
        Scene::Vesak => {
            c.sky(w, hsla(0.68, 0.52, if dark { 0.17 } else { 0.52 }, 0.24 * k), 0.74);
            c.stars_rich(w, 64, 0.52, 0.48, 260);
            // bulan purnama detail di kanan atas dengan awan lembut melintas
            let moon = hsla(0.13, 0.48, if dark { 0.9 } else { 0.72 }, 0.76 * k);
            let crater = hsla(0.12, 0.35, if dark { 0.75 } else { 0.56 }, 0.28 * k);
            c.moon_detailed(w, 0.86, 0.14, m * 0.048, moon, crater);
            c.cloud_drift(w, 0.81, 0.175, 0.0044, bw * 0.085, bh * 0.025, hsla(0.68, 0.28, if dark { 0.76 } else { 0.92 }, 0.2 * k));
            // 20 lampion langit berbagai ukuran naik dengan sinar hangat + pudar mulus di bawah & atas
            let warm = hsla(0.09, 0.92, 0.66, 1.);
            for i in 0..20u32 {
                let side = if i % 2 == 0 { 0.03 + rnd(i, 261) * 0.18 } else { 0.79 + rnd(i, 261) * 0.18 };
                let speed = 0.016 + rnd(i, 262) * 0.024;
                let fy = 0.96 - (rnd(i, 263) + secs * speed).rem_euclid(1.04);
                let fade_bot = ((0.96 - fy) / 0.11).clamp(0.0, 1.0);
                let fade_top = (fy / 0.05).clamp(0.0, 1.0);
                let fade = fade_bot * fade_top;
                if fade <= 0.01 {
                    continue;
                }
                let fx = side + 0.011 * (secs * 0.55 + i as f32).sin();
                let sz = 4.2 + rnd(i, 264) * 5.8;
                paint_sky_lantern(c, w, fx, fy, sz, warm, (0.38 + rnd(i, 265) * 0.26) * fade * k, sz > 7.5);
            }
            // stupa candi rinci bertingkat di kanan bawah & stupa kecil di kiri bawah
            let stupa = hsla(0.66, 0.26, if dark { 0.3 } else { 0.44 }, if dark { 0.42 } else { 0.24 });
            let stupa_hi = hsla(0.12, 0.55, if dark { 0.56 } else { 0.5 }, 0.24 * k);
            for (sx, sc) in [(0.9f32, 1.0f32), (0.095, 0.72)] {
                // 3 undak alas stupa
                for step in 0..3 {
                    let sf = step as f32;
                    let sw = (0.14 - sf * 0.026) * sc;
                    let sy = 0.92 - sf * 0.018 * sc;
                    w.paint_quad(fill(Bounds::new(c.p(sx - sw * 0.5, sy), size(px(bw * sw), px(bh * 0.02 * sc))), stupa));
                }
                // lonceng stupa + lubang wajik kecil + harmika + chattra lancip
                let bell_y = 0.875 - (1. - sc) * 0.02;
                ellipse(w, c.p(sx, bell_y), bw * 0.048 * sc, bh * 0.068 * sc, vgrad(stupa, Hsla { l: (stupa.l * 0.78).clamp(0.1, 0.8), ..stupa }));
                for d in -1..=1 {
                    let dp = c.p(sx + d as f32 * 0.018 * sc, bell_y - 0.008 * sc);
                    poly(w, &[point(dp.x, dp.y - px(3.5 * sc)), point(dp.x + px(3. * sc), dp.y), point(dp.x, dp.y + px(3.5 * sc)), point(dp.x - px(3. * sc), dp.y)], stupa_hi);
                }
                w.paint_quad(fill(Bounds::new(c.p(sx - 0.016 * sc, bell_y - 0.072 * sc), size(px(bw * 0.032 * sc), px(bh * 0.018 * sc))), stupa));
                poly(w, &[c.p(sx - 0.01 * sc, bell_y - 0.072 * sc), c.p(sx, bell_y - 0.145 * sc), c.p(sx + 0.01 * sc, bell_y - 0.072 * sc)], stupa);
            }
            // riak air & refleksi bulan
            c.wave(w, 0.91, 0.006, 11., 0.35, 0., hsla(0.66, 0.45, if dark { 0.24 } else { 0.5 }, if dark { 0.32 } else { 0.18 }));
            c.water_shimmer(w, 0.86, 0.915, 0.99, 0.05, 8, Hsla { a: 0.36 * k, ..moon }, 267);
            // bunga teratai mekar berlapis kelopak mengapung di air kiri & kanan bawah
            let lotus_c = hsla(0.93, 0.65, if dark { 0.74 } else { 0.68 }, 0.62 * k);
            let lotus_g = hsla(0.12, 0.92, 0.78, 0.72 * k);
            for (lx, ly, lsz, ph) in [(0.055f32, 0.945f32, 12.0f32, 0.0f32), (0.165, 0.96, 10., 1.4), (0.81, 0.96, 10.5, 2.3), (0.945, 0.95, 11.5, 3.6)] {
                let bob = 0.004 * (secs * 0.9 + ph).sin();
                paint_lotus(c, w, lx + bob, ly, lsz, lotus_c, lotus_g);
            }
        }
        Scene::Nyepi => {
            c.sky(w, hsla(0.66, 0.62, if dark { 0.1 } else { 0.46 }, 0.24 * k), 0.82);
            // pita galaksi Bima Sakti diagonal berdebu nebula lembut
            let neb1 = hsla(0.66, 0.58, if dark { 0.54 } else { 0.62 }, 0.085 * k);
            let neb2 = hsla(0.76, 0.52, if dark { 0.5 } else { 0.6 }, 0.065 * k);
            for i in 0..16u32 {
                let t = i as f32 / 15.;
                let pt = c.p(0.04 + t * 0.92, 0.4 - t * 0.32);
                rot_ellipse(w, pt, bw * 0.095, bh * 0.042, -0.34, neb1);
                if i % 2 == 0 {
                    rot_ellipse(w, point(pt.x + px(8.), pt.y - px(6.)), bw * 0.065, bh * 0.026, -0.34, neb2);
                }
            }
            // taburan bintang sangat kaya
            c.stars_rich(w, ((bw * bh) / 6200.).clamp(70., 190.) as u32, 0.72, 0.7, 270);
            // 1 meteor halus melintas perlahan
            let m_cyc = 8.5;
            let mph = (secs % m_cyc) / m_cyc;
            if mph < 0.13 {
                let s = mph / 0.13;
                let seed = (secs / m_cyc) as u32;
                let (sx, sy) = (0.12 + rnd(seed, 278) * 0.65, 0.05 + rnd(seed, 279) * 0.16);
                let head = c.p(sx + s * 0.19, sy + s * 0.1);
                let tail = c.p(sx + s * 0.19 - 0.065, sy + s * 0.1 - 0.034);
                let mut pb = PathBuilder::stroke(px(1.3));
                pb.move_to(tail);
                pb.line_to(head);
                if let Ok(path) = pb.build() {
                    w.paint_path(path, Hsla { a: 0.68 * (1. - s) * k, ..c.star_col });
                }
                dot(w, head, 1.8, Hsla { a: 0.85 * (1. - s) * k, ..c.star_col });
            }
            // siluet bukit gelap tenang & pohon kelapa/kamboja jauh
            let hill_c = hsla(0.66, 0.34, if dark { 0.14 } else { 0.42 }, if dark { 0.4 } else { 0.18 });
            c.hill(w, 0.12, 0.24, 0.11, hill_c);
            c.hill(w, 0.88, 0.24, 0.11, hill_c);
            let palm_c = hsla(0.66, 0.28, if dark { 0.2 } else { 0.4 }, if dark { 0.32 } else { 0.16 });
            c.palm(w, 0.18, 0.025, 0.22, palm_c, palm_c);
            c.palm(w, 0.82, -0.025, 0.21, palm_c, palm_c);
            // siluet Candi Bentar (gapura terbelah simetris khas Bali bertingkat 6 dengan celah tengah)
            let temple = hsla(0.66, 0.28, if dark { 0.24 } else { 0.38 }, if dark { 0.46 } else { 0.22 });
            for fx in [0.085f32, 0.915f32] {
                let gap = 0.011;
                for side in [-1.0f32, 1.0] {
                    for tier in 0..6 {
                        let tf = tier as f32;
                        let tw = 0.048 - tf * 0.0068;
                        let fy = 0.98 - tf * 0.034;
                        let inner_x = fx + side * gap;
                        let outer_x = fx + side * (gap + tw);
                        poly(
                            w,
                            &[
                                c.p(inner_x, fy),
                                c.p(inner_x, fy - 0.036),
                                c.p(outer_x - side * 0.004, fy - 0.036),
                                c.p(outer_x, fy - 0.018),
                                c.p(outer_x, fy),
                            ],
                            temple,
                        );
                    }
                }
            }
            // kunang-kunang hangat menari sangat lambat di semak bawah
            c.fireflies(w, 18, 0.64, 0.94, hsla(0.15, 0.88, 0.74, 0.56 * k), 275);
            c.ground(w, hsla(0.65, 0.32, if dark { 0.12 } else { 0.44 }, 0.18 * k), 0.1);
        }
        Scene::Diwali => {
            c.sky(w, hsla(0.76, 0.56, if dark { 0.18 } else { 0.52 }, 0.22 * k), 0.72);
            c.stars_rich(w, 52, 0.48, 0.44, 280);
            let gold = hsla(0.1, 0.94, 0.64, 1.);
            let mag = hsla(0.9, 0.76, if dark { 0.58 } else { 0.5 }, 0.38 * k);
            let mari = hsla(0.08, 0.92, if dark { 0.6 } else { 0.52 }, 1.);
            // 2 letupan kembang api emas & magenta di tepi atas
            for (idx, (cx, cy, col, off)) in [(0.22f32, 0.16f32, gold, 0.05f32), (0.78, 0.15, hsla(0.9, 0.88, 0.64, 1.), 0.55)].into_iter().enumerate() {
                let ph = ((secs / 5.0) + off) % 1.0;
                if ph < 0.75 {
                    let s = (ph / 0.75).sqrt();
                    let fade = (1. - ph / 0.75) * (ph * 10.).min(1.);
                    c.firework_burst(w, cx, cy, m * 0.075 * s, s, fade, col, 281 + idx as u32 * 9);
                }
            }
            // rangkaian bunga marigold melengkung di atas
            c.string_lights(w, 0.015, 0.052, 18, mari, false);
            // 2 mandala rangoli rinci di sudut kiri & kanan atas
            for (fx, fy) in [(0.085f32, 0.165f32), (0.915, 0.165)] {
                let pt = c.p(fx, fy);
                let rr = m * 0.056;
                c.glow(w, pt, rr * 2.1, Hsla { a: 0.24 * k, ..gold });
                arc_stroke(w, pt, rr, rr, 0., TAU, 0., 1.2, Hsla { a: 0.38 * k, ..gold });
                arc_stroke(w, pt, rr * 0.68, rr * 0.68, 0., TAU, 0., 1.0, mag);
                let rot = secs * 0.06;
                for a_i in 0..8 {
                    let a = a_i as f32 * TAU / 8. + rot;
                    let p_pt = point(pt.x + px(a.cos() * rr * 0.56), pt.y + px(a.sin() * rr * 0.56));
                    rot_ellipse(w, p_pt, rr * 0.28, rr * 0.14, a, mag);
                    let dot_p = point(pt.x + px(a.cos() * rr * 0.92), pt.y + px(a.sin() * rr * 0.92));
                    dot(w, dot_p, 2.0, Hsla { a: 0.68 * k, ..gold });
                }
                star_poly(w, pt, rr * 0.44, rr * 0.2, 8, -rot, Hsla { a: 0.46 * k, ..gold });
                dot(w, pt, rr * 0.14, hsla(0.13, 0.95, 0.8, 0.65 * k));
            }
            // deretan 8 lampu diya tanah liat detail (mangkuk terakota + sumbu + 2 lapis api + halo + refleksi lantai)
            let clay = hsla(0.05, 0.62, if dark { 0.42 } else { 0.44 }, 0.62 * k);
            let clay_hi = hsla(0.07, 0.7, if dark { 0.58 } else { 0.54 }, 0.55 * k);
            for fx in [0.03f32, 0.08, 0.13, 0.18, 0.82, 0.87, 0.92, 0.97] {
                let pt = c.p(fx, 0.935);
                let fl = 0.86 + 0.14 * (secs * 3.2 + fx * 22.).sin();
                c.glow_ellipse(w, point(pt.x, pt.y + px(8.)), 18., 5.5, Hsla { a: 0.25 * k, ..gold });
                c.glow(w, point(pt.x, pt.y - px(8.)), m * 0.048 * fl, Hsla { a: 0.34 * k, ..gold });
                // mangkuk terakota + bibir mangkuk
                ellipse(w, pt, 11., 4.8, vgrad(clay_hi, clay));
                arc_stroke(w, point(pt.x, pt.y - px(1.)), 10.5, 3.2, 0., PI, 0., 1.2, clay_hi);
                // sumbu kecil + 2 lapis api (luar oranye & inti kuning)
                w.paint_quad(fill(Bounds::new(point(pt.x - px(0.8), pt.y - px(5.)), size(px(1.6), px(3.5))), hsla(0.06, 0.4, 0.2, 0.7 * k)));
                ellipse(w, point(pt.x, pt.y - px(9. * fl)), 3.6, 6.8 * fl, hsla(0.07, 0.95, 0.58, 0.76 * k));
                ellipse(w, point(pt.x, pt.y - px(7.8 * fl)), 1.9, 4.0 * fl, hsla(0.14, 0.98, 0.84, 0.88 * k));
            }
            c.rising(w, 26, 0.024, 0.04, 1.0, 1.7, Hsla { a: 0.52 * k, ..gold }, 285);
            c.ground(w, hsla(0.08, 0.62, if dark { 0.26 } else { 0.6 }, 0.16 * k), 0.1);
        }
        Scene::Halloween => {
            c.sky(w, hsla(0.75, 0.56, if dark { 0.16 } else { 0.5 }, 0.24 * k), 0.74);
            // bulan purnama oranye besar berlubang kawah di kanan atas + awan seram melintas
            let moon = hsla(0.08, 0.88, if dark { 0.64 } else { 0.56 }, 0.68 * k);
            let crater = hsla(0.06, 0.65, if dark { 0.46 } else { 0.42 }, 0.34 * k);
            c.moon_detailed(w, 0.86, 0.16, m * 0.058, moon, crater);
            let eerie_cl = hsla(0.76, 0.38, if dark { 0.16 } else { 0.36 }, 0.34 * k);
            c.cloud_drift(w, 0.82, 0.19, 0.0048, bw * 0.09, bh * 0.026, eerie_cl);
            // jaring laba-laba geometris tipis di sudut kiri atas
            let web_c = hsla(0.75, 0.18, if dark { 0.8 } else { 0.42 }, 0.28 * k);
            let mut web = PathBuilder::stroke(px(0.9));
            let web_r = m * 0.2;
            let orig = c.p(0.0, 0.0);
            for i in 0..=5 {
                let a = i as f32 * (FRAC_PI_2 / 5.);
                web.move_to(orig);
                web.line_to(point(orig.x + px(a.cos() * web_r), orig.y + px(a.sin() * web_r)));
            }
            for ring in 1..=4 {
                let rr = web_r * ring as f32 / 4.2;
                for i in 0..5 {
                    let a0 = i as f32 * (FRAC_PI_2 / 5.);
                    let a1 = (i + 1) as f32 * (FRAC_PI_2 / 5.);
                    let am = (a0 + a1) * 0.5;
                    web.move_to(point(orig.x + px(a0.cos() * rr), orig.y + px(a0.sin() * rr)));
                    web.curve_to(point(orig.x + px(a1.cos() * rr), orig.y + px(a1.sin() * rr)), point(orig.x + px(am.cos() * rr * 0.86), orig.y + px(am.sin() * rr * 0.86)));
                }
            }
            if let Ok(path) = web.build() {
                w.paint_path(path, web_c);
            }
            // pohon mati beranting bengkok gelap di tepi kiri
            let dead = hsla(0.76, 0.3, if dark { 0.14 } else { 0.28 }, if dark { 0.55 } else { 0.28 });
            poly(w, &[c.p(0.025, 1.0), c.p(0.052, 0.62), c.p(0.068, 0.62), c.p(0.075, 1.0)], dead);
            let mut limbs = PathBuilder::stroke(px(3.2));
            limbs.move_to(c.p(0.058, 0.66));
            limbs.curve_to(c.p(0.145, 0.5), c.p(0.1, 0.6));
            limbs.move_to(c.p(0.055, 0.64));
            limbs.curve_to(c.p(0.015, 0.48), c.p(0.03, 0.56));
            limbs.move_to(c.p(0.105, 0.57));
            limbs.line_to(c.p(0.125, 0.45));
            limbs.move_to(c.p(0.064, 0.72));
            limbs.curve_to(c.p(0.155, 0.67), c.p(0.115, 0.72));
            if let Ok(path) = limbs.build() {
                w.paint_path(path, dead);
            }
            // siluet rumah tua/menara miring berjendela oranye menyala di kanan bawah
            let manor = hsla(0.76, 0.32, if dark { 0.15 } else { 0.3 }, if dark { 0.52 } else { 0.24 });
            poly(w, &[c.p(0.84, 1.0), c.p(0.85, 0.78), c.p(0.955, 0.77), c.p(0.965, 1.0)], manor);
            poly(w, &[c.p(0.83, 0.78), c.p(0.905, 0.68), c.p(0.97, 0.775)], manor);
            poly(w, &[c.p(0.93, 0.74), c.p(0.935, 0.64), c.p(0.965, 0.64), c.p(0.96, 0.77)], manor);
            poly(w, &[c.p(0.922, 0.64), c.p(0.95, 0.57), c.p(0.974, 0.64)], manor);
            let win_lit = hsla(0.09, 0.95, 0.64, 0.74 * k);
            for (wx, wy) in [(0.872f32, 0.82f32), (0.916, 0.815), (0.942, 0.665)] {
                c.glow(w, c.p(wx + 0.008, wy + 0.014), 14., Hsla { a: 0.26 * k, ..win_lit });
                w.paint_quad(fill(Bounds::new(c.p(wx, wy), size(px(bw * 0.016), px(bh * 0.03))), win_lit).corner_radii(px(1.5)));
            }
            // 5 kelelawar mengepak di sepertiga atas
            let bat = hsla(0.76, 0.32, if dark { 0.14 } else { 0.24 }, 0.52 * k);
            for i in 0..5u32 {
                let fx = (0.04 + i as f32 * 0.2 + secs * (0.022 + rnd(i, 294) * 0.012)) % 1.06 - 0.03;
                let fy = 0.08 + rnd(i, 291) * 0.16 + 0.016 * (secs * 2.1 + i as f32).sin();
                c.bird(w, fx, fy, 7.5 + rnd(i, 292) * 3.5, 0.35 + 0.38 * (secs * 5.2 + i as f32).sin(), bat);
            }
            // pita kabut rendah + 2 labu Jack-o'-lantern rinci di kiri & kanan bawah
            c.mist_band(w, 0.88, 0.014, 0.12, 0.28, hsla(0.75, 0.38, if dark { 0.38 } else { 0.58 }, if dark { 0.18 } else { 0.12 }), 0.6);
            let pump = hsla(0.07, 0.86, if dark { 0.52 } else { 0.48 }, 0.62 * k);
            let stem = hsla(0.32, 0.45, if dark { 0.32 } else { 0.34 }, 0.6 * k);
            let flk = 0.85 + 0.15 * (secs * 3.4).sin();
            let j_lit = hsla(0.12, 0.96, 0.74, 0.82 * flk * k);
            paint_pumpkin(c, w, 0.095, 0.935, m * 0.038, pump, stem, Some(j_lit));
            paint_pumpkin(c, w, 0.905, 0.94, m * 0.034, pump, stem, Some(j_lit));
            // kunang-kunang hantu hijau/ungu samar
            c.fireflies(w, 12, 0.58, 0.92, hsla(0.36, 0.82, 0.66, 0.4 * k), 296);
            c.fireflies(w, 8, 0.62, 0.9, hsla(0.78, 0.78, 0.7, 0.36 * k), 299);
            c.ground(w, hsla(0.76, 0.42, if dark { 0.15 } else { 0.46 }, 0.18 * k), 0.1);
        }
        Scene::Valentine => {
            c.sky(w, hsla(0.95, 0.65, if dark { 0.28 } else { 0.82 }, 0.22 * k), 0.68);
            let pink = hsla(0.95, 0.75, if dark { 0.74 } else { 0.72 }, 0.44 * k);
            let peach = hsla(0.03, 0.78, if dark { 0.7 } else { 0.82 }, 0.3 * k);
            c.cloud_drift(w, 0.16, 0.12, 0.0048, bw * 0.095, bh * 0.042, Hsla { a: 0.24 * k, ..pink });
            c.cloud_drift(w, 0.84, 0.14, 0.0038, bw * 0.1, bh * 0.044, Hsla { a: 0.24 * k, ..peach });
            // rantai string_lights hangat lembut di atas
            c.string_lights(w, 0.015, 0.04, 15, hsla(0.08, 0.82, 0.8, 1.), false);
            // ranting bunga mawar/sakura di sudut kiri & kanan atas dengan kuntum mawar berlapis
            let branch = hsla(0.96, 0.32, if dark { 0.42 } else { 0.45 }, 0.44 * k);
            let leaf = hsla(0.38, 0.42, if dark { 0.44 } else { 0.42 }, 0.42 * k);
            let rose = hsla(0.96, 0.82, if dark { 0.64 } else { 0.56 }, 0.62 * k);
            for (sx, dir) in [(0.0f32, 1.0f32), (1.0, -1.0)] {
                let mut pb = PathBuilder::stroke(px(2.4));
                pb.move_to(c.p(sx, 0.08));
                pb.curve_to(c.p(sx + dir * 0.19, 0.17), c.p(sx + dir * 0.09, 0.09));
                pb.move_to(c.p(sx + dir * 0.09, 0.11));
                pb.curve_to(c.p(sx + dir * 0.15, 0.22), c.p(sx + dir * 0.11, 0.17));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, branch);
                }
                for (bx, by, r) in [(0.06f32, 0.1f32, 7.5f32), (0.13, 0.145, 8.5), (0.18, 0.175, 6.5), (0.145, 0.215, 7.)] {
                    let bp = c.p(sx + dir * bx, by);
                    rot_ellipse(w, point(bp.x - px(dir * 6.), bp.y + px(5.)), 6.5, 3.0, -0.5 * dir, leaf);
                    dot(w, bp, r, Hsla { a: 0.48 * k, ..rose });
                    dot(w, point(bp.x + px(1.), bp.y - px(1.)), r * 0.62, rose);
                    dot(w, bp, r * 0.32, hsla(0.95, 0.9, 0.82, 0.72 * k));
                }
            }
            // 24 hati berbagai ukuran & warna naik bergoyang di tepi kiri & kanan
            for i in 0..24u32 {
                let side = if i % 2 == 0 { 0.025 + rnd(i, 301) * 0.185 } else { 0.79 + rnd(i, 301) * 0.185 };
                let fy = 1.05 - (rnd(i, 302) + secs * (0.022 + rnd(i, 303) * 0.028)) % 1.1;
                let fx = side + 0.012 * (secs * 0.85 + i as f32).sin();
                let r = 2.6 + rnd(i, 304) * 3.0;
                let col = hsla((0.94 + rnd(i, 305) * 0.07) % 1.0, 0.8, if dark { 0.68 } else { 0.58 }, 0.52 * k);
                paint_heart(w, c.p(fx, fy), r, col, k);
            }
            // 2 amplop surat cinta kecil bersegel hati mengambang di sudut kiri/kanan bawah
            let env_c = hsla(0.05, 0.35, if dark { 0.84 } else { 0.96 }, if dark { 0.48 * k } else { 0.72 });
            let env_line = hsla(0.96, 0.45, if dark { 0.62 } else { 0.62 }, 0.52 * k);
            for (ex, ey, ph) in [(0.095f32, 0.89f32, 0.0f32), (0.905, 0.87, 1.8)] {
                let bob = 0.008 * (secs * 1.0 + ph).sin();
                let ep = c.p(ex, ey + bob);
                let (ew, eh) = (26.0f32, 18.0f32);
                w.paint_quad(fill(Bounds::new(point(ep.x - px(ew * 0.5), ep.y - px(eh * 0.5)), size(px(ew), px(eh))), env_c).corner_radii(px(2.5)).border_widths(px(1.1)).border_color(env_line));
                let mut flap = PathBuilder::stroke(px(1.2));
                flap.move_to(point(ep.x - px(ew * 0.48), ep.y - px(eh * 0.46)));
                flap.line_to(point(ep.x, ep.y + px(eh * 0.08)));
                flap.line_to(point(ep.x + px(ew * 0.48), ep.y - px(eh * 0.46)));
                if let Ok(path) = flap.build() {
                    w.paint_path(path, env_line);
                }
                paint_heart(w, point(ep.x, ep.y - px(1.)), 3.4, hsla(0.98, 0.88, 0.54, 0.8 * k), k);
            }
            // kelopak mawar melayang lembut
            c.petals(w, 22, hsla(0.96, 0.78, if dark { 0.72 } else { 0.62 }, 0.42 * k), 308);
            c.ground(w, hsla(0.95, 0.55, if dark { 0.36 } else { 0.82 }, 0.16 * k), 0.09);
        }
        Scene::Easter => {
            c.sky(w, hsla(0.55, 0.64, if dark { 0.3 } else { 0.76 }, 0.2 * k), 0.6);
            c.rays(w, 0.04, 3, 0.11, hsla(0.14, 0.78, 0.84, 0.07 * k));
            let cl = hsla(0.55, 0.18, if dark { 0.9 } else { 0.98 }, if dark { 0.22 } else { 0.3 });
            c.cloud_drift(w, 0.16, 0.12, 0.005, bw * 0.09, bh * 0.042, cl);
            c.cloud_drift(w, 0.83, 0.14, 0.004, bw * 0.095, bh * 0.044, cl);
            // bukit hijau berlapis 2 tingkat di kiri & kanan bawah
            let hill_far = hsla(0.35, 0.45, if dark { 0.28 } else { 0.62 }, if dark { 0.24 } else { 0.16 });
            let hill_near = hsla(0.33, 0.52, if dark { 0.34 } else { 0.54 }, if dark { 0.32 } else { 0.2 });
            c.hill(w, 0.15, 0.22, 0.16, hill_far);
            c.hill(w, 0.85, 0.22, 0.16, hill_far);
            c.hill(w, 0.07, 0.21, 0.12, hill_near);
            c.hill(w, 0.93, 0.21, 0.12, hill_near);
            // pagar kayu putih rendah di tepi kiri & kanan
            let fence = hsla(0.1, 0.12, if dark { 0.84 } else { 0.97 }, 0.42 * k);
            for (start_x, end_x) in [(0.01f32, 0.175f32), (0.825, 0.99)] {
                w.paint_quad(fill(Bounds::new(c.p(start_x, 0.9), size(px(bw * (end_x - start_x)), px(2.2))), fence));
                w.paint_quad(fill(Bounds::new(c.p(start_x, 0.945), size(px(bw * (end_x - start_x)), px(2.2))), fence));
                for p_i in 0..5 {
                    let px_f = start_x + (end_x - start_x) * p_i as f32 / 4.;
                    w.paint_quad(fill(Bounds::new(c.p(px_f, 0.88), size(px(3.5), px(bh * 0.12))), fence).corner_radii(px(1.)));
                }
            }
            // deretan tulip & bunga aster pastel beragam tinggi di kiri & kanan bawah
            let stem_c = hsla(0.34, 0.52, if dark { 0.44 } else { 0.38 }, 0.52 * k);
            for (i, fx) in [0.035f32, 0.08, 0.125, 0.165, 0.835, 0.875, 0.92, 0.965].into_iter().enumerate() {
                let top_y = 0.835 + rnd(i as u32, 311) * 0.055;
                let sway = 0.005 * (secs * 1.1 + i as f32).sin();
                let top = c.p(fx + sway, top_y);
                let mut pb = PathBuilder::stroke(px(1.8));
                pb.move_to(c.p(fx, 0.99));
                pb.curve_to(top, c.p(fx + sway * 0.4, (top_y + 0.99) * 0.5));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, stem_c);
                }
                rot_ellipse(w, point(top.x + px(4.), top.y + px(16.)), 6., 2.4, -0.6, stem_c);
                let fl = hsla([0.95, 0.13, 0.78, 0.05, 0.52, 0.88, 0.14, 0.94][i], 0.74, if dark { 0.68 } else { 0.62 }, 0.62 * k);
                if i % 2 == 0 {
                    // tulip 3 kelopak
                    rot_ellipse(w, point(top.x - px(3.), top.y), 3.6, 6.8, -0.22, fl);
                    rot_ellipse(w, point(top.x + px(3.), top.y), 3.6, 6.8, 0.22, fl);
                    ellipse(w, point(top.x, top.y - px(1.)), 3.6, 7.2, Hsla { l: (fl.l * 1.1).min(0.9), ..fl });
                } else {
                    // bunga aster berkelopak 6 + inti kuning
                    for a_i in 0..6 {
                        let a = a_i as f32 * TAU / 6.;
                        rot_ellipse(w, point(top.x + px(a.cos() * 4.5), top.y + px(a.sin() * 4.5)), 3.6, 1.8, a, hsla(0., 0., 0.97, 0.68 * k));
                    }
                    dot(w, top, 2.6, hsla(0.13, 0.9, 0.62, 0.78 * k));
                }
            }
            // 4 telur Paskah bermotif garis/zig-zag/polkadot di antara rumput
            for (idx, (ex, ey, hue, acc)) in [(0.055f32, 0.962f32, 0.54f32, 0.13f32), (0.145, 0.968, 0.84, 0.95), (0.855, 0.968, 0.13, 0.54), (0.945, 0.96, 0.95, 0.42)].into_iter().enumerate() {
                let ep = c.p(ex, ey);
                let ec = hsla(hue, 0.7, if dark { 0.68 } else { 0.74 }, 0.68 * k);
                let ac = hsla(acc, 0.82, if dark { 0.78 } else { 0.55 }, 0.72 * k);
                ellipse(w, ep, 7.2, 9.6, ec);
                if idx % 3 == 0 {
                    // motif garis horizontal
                    w.paint_quad(fill(Bounds::new(point(ep.x - px(6.5), ep.y - px(2.)), size(px(13.), px(2.2))), ac));
                    w.paint_quad(fill(Bounds::new(point(ep.x - px(5.8), ep.y + px(2.5)), size(px(11.6), px(2.))), ac));
                } else if idx % 3 == 1 {
                    // motif zig-zag
                    let mut zz = PathBuilder::stroke(px(1.4));
                    zz.move_to(point(ep.x - px(6.), ep.y));
                    zz.line_to(point(ep.x - px(3.), ep.y - px(3.)));
                    zz.line_to(point(ep.x, ep.y + px(1.5)));
                    zz.line_to(point(ep.x + px(3.), ep.y - px(3.)));
                    zz.line_to(point(ep.x + px(6.), ep.y));
                    if let Ok(path) = zz.build() {
                        w.paint_path(path, ac);
                    }
                } else {
                    // motif polkadot
                    for (dx, dy) in [(-3.0f32, -3.0f32), (2.8, -2.0), (-2.2, 3.0), (2.6, 2.8)] {
                        dot(w, point(ep.x + px(dx), ep.y + px(dy)), 1.6, ac);
                    }
                }
            }
            // 3 kupu-kupu berwarna melintas anggun satu arah dengan kepakan & naik-turun lembut
            for (off, spd, y0, amp, sz, ph, col) in [
                (0.12f32, 0.022f32, 0.81f32, 0.024f32, 6.2f32, 0.0f32, hsla(0.14, 0.88, 0.65, 0.6 * k)),
                (0.86, -0.019, 0.78, 0.022, 5.8, 2.0, hsla(0.84, 0.78, 0.72, 0.6 * k)),
                (0.35, 0.017, 0.21, 0.018, 4.8, 3.8, hsla(0.55, 0.8, 0.68, 0.56 * k)),
            ] {
                let bx = c.wrap_x(off, spd, 0.05);
                let by = y0 + amp * (secs * 0.95 + ph).sin();
                let a = if bx > 0.24 && bx < 0.76 && by > 0.25 { 0.48 } else { 1.0 };
                c.butterfly_small(w, bx, by, sz, ph, Hsla { a: col.a * a, ..col });
            }
            // serbuk sari emas melayang
            c.rising(w, 20, 0.018, 0.026, 0.9, 1.4, hsla(0.14, 0.88, 0.76, 0.46 * k), 315);
            c.ground(w, hill_near, 0.09);
        }
        Scene::Tanabata => {
            c.sky(w, hsla(0.64, 0.6, if dark { 0.16 } else { 0.5 }, 0.24 * k), 0.76);
            // sungai bintang Amanogawa diagonal lembut
            let river = hsla(0.58, 0.62, if dark { 0.62 } else { 0.68 }, 0.095 * k);
            for i in 0..16u32 {
                let t = i as f32 / 15.;
                rot_ellipse(w, c.p(0.08 + t * 0.84, 0.34 - t * 0.24), bw * 0.085, bh * 0.034, -0.28, river);
            }
            c.stars_rich(w, 105, 0.62, 0.6, 320);
            // 2 bintang terang Vega & Altair di seberang sungai bintang
            let vega = c.p(0.21, 0.14);
            let altair = c.p(0.79, 0.19);
            let v_col = hsla(0.56, 0.75, 0.86, 0.85 * k);
            let a_col = hsla(0.12, 0.8, 0.84, 0.85 * k);
            c.glow(w, vega, m * 0.048, Hsla { a: 0.35 * k, ..v_col });
            c.star_sparkle(w, vega, m * 0.028, v_col);
            c.glow(w, altair, m * 0.045, Hsla { a: 0.35 * k, ..a_col });
            c.star_sparkle(w, altair, m * 0.025, a_col);
            // rumpun bambu melengkung rinci beruas + daun bambu di kiri & kanan
            let bam = hsla(0.35, 0.48, if dark { 0.42 } else { 0.38 }, 0.48 * k);
            let node_c = hsla(0.32, 0.35, if dark { 0.62 } else { 0.52 }, 0.46 * k);
            let leaf_c = hsla(0.36, 0.54, if dark { 0.46 } else { 0.4 }, 0.46 * k);
            for (side_idx, (fx, lean)) in [(0.055f32, 0.065f32), (0.945, -0.065)].into_iter().enumerate() {
                let dir = if lean > 0. { 1.0 } else { -1.0 };
                let mut stalk = PathBuilder::stroke(px(5.2));
                stalk.move_to(c.p(fx, 1.0));
                stalk.curve_to(c.p(fx + lean, 0.15), c.p(fx + lean * 0.25, 0.55));
                if let Ok(path) = stalk.build() {
                    w.paint_path(path, bam);
                }
                // evaluasi eksak kurva Bezier kuadratik batang: P0=(fx, 1.0), Ctrl=(fx+lean*0.25, 0.55), P1=(fx+lean, 0.15)
                let stalk_at = |t: f32| {
                    let omt = 1. - t;
                    let bx = fx + 2. * omt * t * (lean * 0.25) + t * t * lean;
                    let by = omt * omt * 1.0 + 2. * omt * t * 0.55 + t * t * 0.15;
                    (bx, by)
                };
                // ruas bambu tepat di kurva Bezier batang + daun bambu
                let mut joints = PathBuilder::stroke(px(1.8));
                for j in 1..=6 {
                    let t = j as f32 / 7.;
                    let (bx, by) = stalk_at(t);
                    let bp = c.p(bx, by);
                    joints.move_to(point(bp.x - px(4.), bp.y));
                    joints.line_to(point(bp.x + px(4.), bp.y));
                    // daun bambu ramping di tiap ruas atas
                    if j >= 2 {
                        rot_ellipse(w, point(bp.x + px(dir * 13.), bp.y - px(4.)), 12., 3.2, -0.35 * dir, leaf_c);
                        rot_ellipse(w, point(bp.x + px(dir * 9.), bp.y + px(4.)), 10., 2.8, 0.28 * dir, leaf_c);
                    }
                }
                if let Ok(path) = joints.build() {
                    w.paint_path(path, node_c);
                }
                // 5 kertas permohonan tanzaku per sisi (total 10) menggantung pada ranting bambu melengkung dari batang
                let mut twigs = PathBuilder::stroke(px(1.6));
                let mut hang_pts = [(0.0f32, 0.0f32); 5];
                for t in 0..5usize {
                    let u = 0.9 - t as f32 * 0.15;
                    let (sx, sy) = stalk_at(u);
                    let reach = dir * (0.028 + (t % 2) as f32 * 0.036);
                    let hx = sx + reach;
                    let hy = sy + 0.012 - (t % 2) as f32 * 0.008;
                    twigs.move_to(c.p(sx, sy));
                    twigs.curve_to(c.p(hx, hy), c.p(sx + reach * 0.5, sy - 0.016));
                    hang_pts[t] = (hx, hy);
                }
                if let Ok(path) = twigs.build() {
                    w.paint_path(path, bam);
                }
                for (t, &(hx, hy)) in hang_pts.iter().enumerate() {
                    let sway = 0.006 * (secs * 1.15 + t as f32 + side_idx as f32 * 2.).sin();
                    let col = hsla([0.0, 0.13, 0.54, 0.82, 0.36][(t + side_idx * 2) % 5], 0.78, if dark { 0.66 } else { 0.58 }, 0.58 * k);
                    let hang = c.p(hx, hy);
                    let slip = c.p(hx + sway, hy + 0.024);
                    let mut st = PathBuilder::stroke(px(1.0));
                    st.move_to(hang);
                    st.line_to(point(slip.x + px(4.25), slip.y));
                    if let Ok(path) = st.build() {
                        w.paint_path(path, node_c);
                    }
                    w.paint_quad(fill(Bounds::new(slip, size(px(8.5), px(24.))), col).corner_radii(px(1.5)));
                    // ornamen origami bintang / kipas / jaring kertas terhubung pada ranting & tanzaku
                    if t == 0 {
                        star_poly(w, point(slip.x + px(4.25), slip.y - px(4.)), 6.5, 2.8, 5, secs * 0.3, hsla(0.13, 0.9, 0.74, 0.7 * k));
                    } else if t == 2 {
                        // kipas kertas kecil menempel pada ujung ranting
                        poly(w, &[hang, point(hang.x - px(9.), hang.y + px(8.)), point(hang.x + px(9.), hang.y + px(8.))], hsla(0.95, 0.75, 0.68, 0.56 * k));
                    } else if t == 4 {
                        // jaring kertas belah ketupat menempel tepat di bawah tanzaku
                        let np = point(slip.x + px(4.25), slip.y + px(30.5));
                        poly(w, &[point(np.x, np.y - px(7.)), point(np.x + px(5.), np.y), point(np.x, np.y + px(7.)), point(np.x - px(5.), np.y)], Hsla { a: 0.42 * k, ..col });
                    }
                }
            }
            c.fireflies(w, 16, 0.62, 0.94, hsla(0.16, 0.88, 0.74, 0.5 * k), 325);
            c.ground(w, hsla(0.64, 0.42, if dark { 0.16 } else { 0.48 }, 0.16 * k), 0.08);
        }
        Scene::MidAutumn => {
            c.sky(w, hsla(0.64, 0.54, if dark { 0.18 } else { 0.52 }, 0.22 * k), 0.72);
            c.stars_rich(w, 54, 0.5, 0.45, 330);
            // bulan purnama raksasa keemasan + ranting osmanthus terhubung bersih ke tepi kanan (fx=1.0)
            let moon = hsla(0.12, 0.78, if dark { 0.84 } else { 0.68 }, 0.74 * k);
            let crater = hsla(0.11, 0.55, if dark { 0.66 } else { 0.52 }, 0.28 * k);
            let mr = m * 0.072;
            c.moon_detailed(w, 0.84, 0.165, mr, moon, crater);
            let mp = c.p(0.84, 0.165);
            let osm_br = hsla(0.08, 0.35, if dark { 0.3 } else { 0.36 }, 0.42 * k);
            let mut osm = PathBuilder::stroke(px(1.8));
            let osm_p0 = c.p(1.0, 0.215);
            let osm_ctrl = c.p(0.93, 0.205);
            let osm_p1 = point(mp.x + px(mr * 0.08), mp.y + px(mr * 0.06));
            osm.move_to(osm_p0);
            osm.curve_to(osm_p1, osm_ctrl);
            osm.move_to(c.p(0.95, 0.202));
            osm.curve_to(point(mp.x + px(mr * 0.45), mp.y - px(mr * 0.14)), c.p(0.915, 0.175));
            if let Ok(path) = osm.build() {
                w.paint_path(path, osm_br);
            }
            for t in [0.22f32, 0.45, 0.68, 0.86] {
                let omt = 1. - t;
                let bx = omt * omt * f32::from(osm_p0.x) + 2. * omt * t * f32::from(osm_ctrl.x) + t * t * f32::from(osm_p1.x);
                let by = omt * omt * f32::from(osm_p0.y) + 2. * omt * t * f32::from(osm_ctrl.y) + t * t * f32::from(osm_p1.y);
                dot(w, point(px(bx), px(by - 2.5)), 2.2, hsla(0.11, 0.95, 0.74, 0.72 * k));
            }
            // awan sutra berlapis melintas mulus di depan bulan
            let silk = hsla(0.12, 0.35, if dark { 0.8 } else { 0.94 }, 0.22 * k);
            c.cloud_drift(w, 0.78, 0.215, 0.0046, bw * 0.085, bh * 0.02, silk);
            c.cloud_drift(w, 0.89, 0.125, -0.0036, bw * 0.065, bh * 0.016, Hsla { a: 0.16 * k, ..silk });
            // 2 lampion kertas tradisional Cina bergoyang di kiri atas
            let l_red = hsla(0.01, 0.8, if dark { 0.54 } else { 0.48 }, 0.56 * k);
            let l_gold = hsla(0.11, 0.9, 0.68, 0.46 * k);
            c.lantern(w, 0.075, 0.16, m * 0.044, l_red, l_gold, 0.2);
            c.lantern(w, 0.165, 0.23, m * 0.034, l_red, l_gold, 1.7);
            // siluet paviliun bertiang panggung & tepian batu menancap ke danau + jembatan lengkung di kiri bawah
            let pav = hsla(0.64, 0.3, if dark { 0.24 } else { 0.42 }, if dark { 0.46 } else { 0.24 });
            let bank = hsla(0.64, 0.28, if dark { 0.18 } else { 0.38 }, if dark { 0.5 } else { 0.26 });
            poly(w, &[c.p(0.0, 0.92), c.p(0.0, 0.872), c.p(0.105, 0.875), c.p(0.135, 0.915)], bank);
            // tiang kayu & geladak paviliun menancap sampai ke air/batu
            for sx in [0.038f32, 0.058, 0.082, 0.102] {
                w.paint_quad(fill(Bounds::new(c.p(sx - 0.003, 0.828), size(px(bw * 0.006), px(bh * 0.092))), pav));
            }
            w.paint_quad(fill(Bounds::new(c.p(0.024, 0.87), size(px(bw * 0.094), px(4.0))), Hsla { l: (pav.l * 1.2).min(0.85), ..pav }).corner_radii(px(1.)));
            c.pagoda_roof(w, 0.07, 0.83, 0.11, 0.04, pav);
            arc_stroke(w, c.p(0.155, 0.92), bw * 0.06, bh * 0.055, PI, TAU, 0., 4.2, pav);
            arc_stroke(w, c.p(0.155, 0.9), bw * 0.062, bh * 0.055, PI, TAU, 0., 1.4, Hsla { l: (pav.l * 1.25).min(0.85), ..pav });
            // permukaan danau tenang dengan refleksi cahaya bulan
            c.wave(w, 0.885, 0.006, 11., 0.35, 0., hsla(0.62, 0.45, if dark { 0.26 } else { 0.5 }, if dark { 0.3 } else { 0.18 }));
            c.water_shimmer(w, 0.84, 0.895, 0.99, 0.058, 10, Hsla { a: 0.42 * k, ..moon }, 333);
            // 6 lampion teratai mengapung bercahaya hangat di tepi kiri & kanan air
            let lt_p = hsla(0.95, 0.72, if dark { 0.72 } else { 0.66 }, 0.62 * k);
            let lt_g = hsla(0.1, 0.94, 0.74, 0.76 * k);
            for (fx, fy, sz, ph) in [(0.045f32, 0.93f32, 10.5f32, 0.0f32), (0.115, 0.955, 11.5, 1.2), (0.19, 0.94, 9.0, 2.5), (0.8, 0.945, 9.5, 1.8), (0.875, 0.96, 11.5, 3.1), (0.95, 0.935, 10.5, 4.4)] {
                let drift = 0.006 * (secs * 0.55 + ph).sin();
                paint_lotus(c, w, fx + drift, fy, sz, lt_p, lt_g);
            }
            // kelopak osmanthus emas melayang pelan & kunang-kunang di tepi danau
            c.fireflies(w, 14, 0.6, 0.88, Hsla { a: 0.54 * k, ..l_gold }, 335);
            let petal_c = hsla(0.11, 0.92, if dark { 0.74 } else { 0.58 }, 0.52 * k);
            for i in 0..18u32 {
                let fx = c.wrap_x(rnd(i, 336) * 1.1, -(0.012 + rnd(i, 337) * 0.012), 0.05);
                let fy = (rnd(i, 338) + secs * (0.016 + rnd(i, 339) * 0.016)).rem_euclid(1.06) - 0.03;
                let edge_x = ((0.25 - fx).max(fx - 0.75) / 0.08).clamp(0.0, 1.0);
                let top_y = ((0.26 - fy) / 0.10).clamp(0.0, 1.0);
                let vis = edge_x.max(top_y);
                if vis <= 0.01 {
                    continue;
                }
                let rot = secs * 1.1 + i as f32 * 1.3;
                rot_ellipse(w, c.p(fx, fy), 2.8, 1.6, rot, Hsla { a: petal_c.a * vis, ..petal_c });
            }
        }
        Scene::Thanksgiving => {
            c.sky(w, hsla(0.08, 0.68, if dark { 0.26 } else { 0.72 }, 0.22 * k), 0.62);
            let sun = hsla(0.09, 0.88, if dark { 0.66 } else { 0.58 }, 0.54 * k);
            c.sun_orb(w, 0.135, 0.17, m * 0.05, sun);
            c.rays(w, 0.06, 3, 0.1, hsla(0.1, 0.85, 0.75, 0.075 * k));
            // 2 pohon maple & ek rinci berwarna oranye-merah-emas di tepi kiri
            let trunk = hsla(0.06, 0.38, if dark { 0.32 } else { 0.36 }, 0.48 * k);
            let maple = hsla(0.04, 0.8, if dark { 0.5 } else { 0.48 }, 0.42 * k);
            let oak = hsla(0.11, 0.78, if dark { 0.52 } else { 0.5 }, 0.4 * k);
            c.tree(w, 0.145, 0.27, trunk, oak, 342);
            c.tree(w, 0.055, 0.35, trunk, maple, 340);
            // lumbung kayu merah klasik di kanan bawah (atap gambrel, pintu palang X putih, jendela loteng, pagar kayu)
            let barn = hsla(0.01, 0.62, if dark { 0.38 } else { 0.44 }, if dark { 0.46 } else { 0.28 });
            let roof_c = hsla(0.04, 0.35, if dark { 0.24 } else { 0.32 }, if dark { 0.48 } else { 0.28 });
            let trim = hsla(0.08, 0.2, if dark { 0.9 } else { 0.96 }, 0.58 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.84, 0.855), size(px(bw * 0.13), px(bh * 0.145))), vgrad(barn, Hsla { a: barn.a * 0.5, ..barn })));
            // atap gambrel (patah dua sudut khas lumbung)
            poly(w, &[c.p(0.825, 0.86), c.p(0.855, 0.795), c.p(0.905, 0.765), c.p(0.955, 0.795), c.p(0.985, 0.86)], roof_c);
            // jendela loteng & pintu palang X putih
            w.paint_quad(fill(Bounds::new(c.p(0.896, 0.805), size(px(bw * 0.018), px(bh * 0.025))), hsla(0.1, 0.88, 0.68, 0.58 * k)).border_widths(px(1.2)).border_color(trim));
            let door = Bounds::new(c.p(0.882, 0.905), size(px(bw * 0.046), px(bh * 0.095)));
            w.paint_quad(fill(door, Hsla { l: (barn.l * 0.78).clamp(0.1, 0.8), ..barn }).border_widths(px(1.6)).border_color(trim));
            let mut x_br = PathBuilder::stroke(px(1.5));
            x_br.move_to(c.p(0.882, 0.905));
            x_br.line_to(c.p(0.928, 0.998));
            x_br.move_to(c.p(0.928, 0.905));
            x_br.line_to(c.p(0.882, 0.998));
            // pagar kayu di sebelah lumbung
            x_br.move_to(c.p(0.775, 0.94));
            x_br.line_to(c.p(0.84, 0.94));
            x_br.move_to(c.p(0.775, 0.97));
            x_br.line_to(c.p(0.84, 0.97));
            for px_f in [0.78f32, 0.805, 0.83] {
                x_br.move_to(c.p(px_f, 0.925));
                x_br.line_to(c.p(px_f, 1.0));
            }
            if let Ok(path) = x_br.build() {
                w.paint_path(path, trim);
            }
            // batang gandum emas bergoyang & tumpukan 3 labu panen di sudut kiri & kanan bawah
            let wheat = hsla(0.12, 0.78, if dark { 0.64 } else { 0.52 }, 0.56 * k);
            let mut stalks = PathBuilder::stroke(px(1.4));
            for (wx, hgt, ph) in [(0.025f32, 0.13f32, 0.0f32), (0.042, 0.15, 0.9), (0.165, 0.12, 1.7), (0.802, 0.12, 2.3), (0.975, 0.14, 3.1)] {
                let sw = 0.008 * (secs * 1.1 + ph).sin();
                let tip = c.p(wx + sw, 1.0 - hgt);
                stalks.move_to(c.p(wx, 1.0));
                stalks.curve_to(tip, c.p(wx + sw * 0.3, 1.0 - hgt * 0.5));
                rot_ellipse(w, point(tip.x, tip.y - px(4.)), 2.5, 6.5, sw * 12., wheat);
            }
            if let Ok(path) = stalks.build() {
                w.paint_path(path, wheat);
            }
            let p_stem = hsla(0.28, 0.42, if dark { 0.34 } else { 0.36 }, 0.6 * k);
            paint_pumpkin(c, w, 0.085, 0.952, m * 0.032, hsla(0.07, 0.84, 0.52, 0.65 * k), p_stem, None);
            paint_pumpkin(c, w, 0.125, 0.964, m * 0.022, hsla(0.1, 0.82, 0.56, 0.62 * k), p_stem, None);
            paint_pumpkin(c, w, 0.842, 0.962, m * 0.025, hsla(0.06, 0.86, 0.5, 0.64 * k), p_stem, None);
            // 36 daun musim gugur (maple/ek) berputar turun dengan pudar halus di zona tengah
            for i in 0..36u32 {
                let spd = 0.028 + rnd(i, 345) * 0.038;
                let fy = (rnd(i, 346) + secs * spd).rem_euclid(1.08) - 0.04;
                let raw = rnd(i, 347);
                let fx = if raw < 0.44 { raw * 0.5 } else if raw > 0.56 { 0.78 + (raw - 0.56) * 0.5 } else { raw };
                let center_fade = if fx > 0.22 && fx < 0.78 {
                    ((0.26 - fy) / 0.10).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                if center_fade <= 0.01 {
                    continue;
                }
                let col = hsla([0.02, 0.06, 0.1, 0.13][i as usize % 4], 0.82, if dark { 0.58 } else { 0.5 }, 0.54 * center_fade * k);
                let ang = secs * (1.2 + rnd(i, 348)) + i as f32;
                rot_ellipse(w, c.p(fx + 0.014 * (secs * 0.7 + i as f32).sin(), fy), 4.2, 2.4, ang, col);
            }
            c.ground(w, hsla(0.08, 0.52, if dark { 0.28 } else { 0.58 }, 0.18 * k), 0.1);
        }
        Scene::EarthDay => {
            c.sky(w, hsla(0.53, 0.66, if dark { 0.28 } else { 0.72 }, 0.2 * k), 0.6);
            c.rays(w, 0.05, 3, 0.11, hsla(0.14, 0.78, 0.84, 0.075 * k));
            let cl = hsla(0.54, 0.18, if dark { 0.9 } else { 0.98 }, if dark { 0.22 } else { 0.3 });
            c.cloud_drift(w, 0.18, 0.11, 0.0048, bw * 0.085, bh * 0.038, cl);
            c.cloud_drift(w, 0.66, 0.12, 0.0038, bw * 0.075, bh * 0.034, cl);
            // 3 burung melintas mulus di langit atas
            let bird_c = hsla(0.56, 0.3, if dark { 0.85 } else { 0.35 }, 0.48 * k);
            c.birds_flock(w, 3, 0.13, 0.016, 1.0, 6.5, bird_c, 355);
            // globe Bumi stilasi kecil bercahaya lembut di sudut kanan atas
            let gc = c.p(0.865, 0.16);
            let gr = m * 0.052;
            let ocean = hsla(0.56, 0.78, if dark { 0.48 } else { 0.54 }, 0.62 * k);
            let land = hsla(0.35, 0.62, if dark { 0.48 } else { 0.44 }, 0.68 * k);
            c.glow(w, gc, gr * 2.5, hsla(0.52, 0.8, 0.68, 0.28 * k));
            dot(w, gc, gr, vgrad(Hsla { l: (ocean.l * 1.15).min(0.88), ..ocean }, ocean));
            // benua hijau organik + awan tipis melayang pelan di atas globe
            rot_ellipse(w, point(gc.x - px(gr * 0.28), gc.y - px(gr * 0.18)), gr * 0.38, gr * 0.24, -0.4, land);
            rot_ellipse(w, point(gc.x + px(gr * 0.26), gc.y + px(gr * 0.12)), gr * 0.34, gr * 0.28, 0.5, land);
            rot_ellipse(w, point(gc.x - px(gr * 0.12), gc.y + px(gr * 0.42)), gr * 0.24, gr * 0.14, 0.2, land);
            let c_shift = (secs * 0.3).sin() * gr * 0.14;
            rot_ellipse(w, point(gc.x + px(c_shift), gc.y - px(gr * 0.34)), gr * 0.36, gr * 0.09, -0.15, hsla(0., 0., 1., 0.35 * k));
            rot_ellipse(w, point(gc.x - px(c_shift), gc.y + px(gr * 0.26)), gr * 0.3, gr * 0.08, 0.1, hsla(0., 0., 1., 0.3 * k));
            // bukit hijau berlapis + 2 turbin angin modern berputar pelan di punggung bukit kanan
            let hill_far = hsla(0.36, 0.48, if dark { 0.28 } else { 0.58 }, if dark { 0.28 } else { 0.16 });
            let hill_near = hsla(0.34, 0.56, if dark { 0.34 } else { 0.48 }, if dark { 0.36 } else { 0.22 });
            c.hill(w, 0.12, 0.23, 0.15, hill_far);
            c.hill(w, 0.88, 0.24, 0.17, hill_far);
            let turb_c = hsla(0.55, 0.12, if dark { 0.9 } else { 0.96 }, 0.65 * k);
            for (tx, ty, blen, spd) in [(0.835f32, 0.77f32, m * 0.042, 0.7f32), (0.915, 0.74, m * 0.052, 0.58)] {
                let hub = c.p(tx, ty);
                poly(w, &[c.p(tx - 0.004, 0.92), point(hub.x - px(1.4), hub.y), point(hub.x + px(1.4), hub.y), c.p(tx + 0.004, 0.92)], turb_c);
                let mut blades = PathBuilder::stroke(px(2.0));
                for b in 0..3 {
                    let a = secs * spd + b as f32 * TAU / 3.;
                    blades.move_to(hub);
                    blades.line_to(point(hub.x + px(a.cos() * blen), hub.y + px(a.sin() * blen)));
                }
                if let Ok(path) = blades.build() {
                    w.paint_path(path, turb_c);
                }
                dot(w, hub, 2.4, turb_c);
            }
            c.hill(w, 0.06, 0.19, 0.11, hill_near);
            c.hill(w, 0.94, 0.19, 0.11, hill_near);
            // pohon, pakis, tunas daun & bunga liar kecil di kiri & kanan bawah
            let leaf = hsla(0.35, 0.6, if dark { 0.48 } else { 0.42 }, 0.48 * k);
            let stem = hsla(0.33, 0.46, if dark { 0.36 } else { 0.34 }, 0.48 * k);
            c.tree(w, 0.06, 0.27, hsla(0.07, 0.38, if dark { 0.34 } else { 0.36 }, 0.46 * k), leaf, 352);
            c.fern(w, 0.135, 0.99, 1.0, 0.085, leaf, 0.2);
            c.fern(w, 0.875, 0.99, -1.0, 0.085, leaf, 1.9);
            // tunas daun muda di sudut kanan bawah
            let sw = 0.007 * (secs * 0.9).sin();
            let top = c.p(0.945 + sw, 0.83);
            let mut sp = PathBuilder::stroke(px(3.2));
            sp.move_to(c.p(0.945, 0.99));
            sp.curve_to(top, c.p(0.935, 0.91));
            if let Ok(path) = sp.build() {
                w.paint_path(path, stem);
            }
            rot_ellipse(w, point(top.x - px(10.), top.y - px(3.)), 12., 5.5, -0.4, leaf);
            rot_ellipse(w, point(top.x + px(9.), top.y + px(2.)), 10., 4.8, 0.35, leaf);
            for (fx, fy, hue) in [(0.04f32, 0.95f32, 0.14f32), (0.11, 0.96, 0.95), (0.17, 0.97, 0.56), (0.84, 0.97, 0.14), (0.91, 0.96, 0.85)] {
                dot(w, c.p(fx, fy), 2.5, hsla(hue, 0.82, 0.68, 0.68 * k));
            }
            c.rising(w, 26, 0.018, 0.028, 1.0, 1.6, hsla(0.24, 0.78, 0.76, 0.48 * k), 350);
            c.ground(w, hsla(0.35, 0.5, if dark { 0.26 } else { 0.52 }, 0.18 * k), 0.1);
        }
        Scene::Birthday => {
            c.sky(w, hsla(0.86, 0.54, if dark { 0.26 } else { 0.82 }, 0.2 * k), 0.6);
            // 2 untai bunting warna-warni di kiri & kanan atas
            let b_cols = [
                hsla(0.95, 0.78, 0.64, 0.55 * k),
                hsla(0.12, 0.88, 0.64, 0.55 * k),
                hsla(0.54, 0.78, 0.62, 0.55 * k),
                hsla(0.78, 0.72, 0.68, 0.55 * k),
                hsla(0.38, 0.68, 0.58, 0.55 * k),
            ];
            c.bunting(w, 0.0, 0.34, 0.012, 0.048, 9, &b_cols);
            c.bunting(w, 0.66, 1.0, 0.012, 0.048, 9, &b_cols);
            // 6 balon berkilau berbagai ukuran & warna bergoyang di tepi kiri & kanan
            let str_c = hsla(0.0, 0.0, if dark { 0.75 } else { 0.45 }, 0.38 * k);
            let specs = [
                (0.055f32, 0.25f32, 0.96f32, 1.05f32, 0.0f32),
                (0.125, 0.33, 0.54, 0.9, 1.1),
                (0.18, 0.23, 0.12, 0.76, 2.3),
                (0.82, 0.24, 0.38, 0.78, 1.7),
                (0.875, 0.33, 0.12, 0.92, 2.6),
                (0.945, 0.24, 0.78, 1.05, 3.4),
            ];
            for (fx, fy, hue, sc, ph) in specs {
                let by = fy + 0.016 * (secs * 0.9 + ph).sin();
                let col = hsla(hue, 0.76, if dark { 0.62 } else { 0.64 }, 0.5 * k);
                c.balloon(w, fx, by, m * 0.03 * sc, m * 0.038 * sc, col, str_c);
            }
            // 2 kotak kado berpita di kiri bawah
            paint_gift_box(w, c.p(0.075, 0.985), 26., 22., hsla(0.55, 0.74, 0.58, 0.58 * k), hsla(0.12, 0.92, 0.64, 0.75 * k));
            paint_gift_box(w, c.p(0.14, 0.985), 20., 16., hsla(0.95, 0.76, 0.6, 0.58 * k), hsla(0.0, 0.0, 0.96, 0.72 * k));
            // siluet kue ulang tahun bertingkat 2 di sudut kanan bawah + frosting bergelombang + 3 lilin menyala
            let cake1 = hsla(0.94, 0.62, if dark { 0.56 } else { 0.68 }, 0.56 * k);
            let cake2 = hsla(0.1, 0.72, if dark { 0.62 } else { 0.72 }, 0.58 * k);
            let frost = hsla(0.06, 0.35, if dark { 0.94 } else { 0.98 }, 0.72 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.84, 0.91), size(px(bw * 0.12), px(bh * 0.08))), cake1).corner_radii(px(3.)));
            w.paint_quad(fill(Bounds::new(c.p(0.86, 0.855), size(px(bw * 0.08), px(bh * 0.058))), cake2).corner_radii(px(3.)));
            // frosting bergelombang di tepi atas kedua tingkat kue
            for j in 0..7 {
                dot(w, c.p(0.846 + j as f32 * 0.018, 0.913), 4.2, frost);
            }
            for j in 0..5 {
                dot(w, c.p(0.867 + j as f32 * 0.0165, 0.858), 3.6, frost);
            }
            // 3 lilin menyala berkedip hangat
            let flame_c = hsla(0.11, 0.96, 0.72, 1.);
            for (ci, cx) in [0.878f32, 0.9, 0.922].into_iter().enumerate() {
                let c_col = hsla([0.55, 0.95, 0.38][ci], 0.8, 0.64, 0.72 * k);
                w.paint_quad(fill(Bounds::new(c.p(cx - 0.004, 0.818), size(px(bw * 0.008), px(bh * 0.038))), c_col).corner_radii(px(1.)));
                let fl = 0.86 + 0.14 * (secs * 3.5 + ci as f32 * 1.4).sin();
                let fp = c.p(cx, 0.808);
                c.glow(w, fp, 15. * fl, Hsla { a: 0.36 * k, ..flame_c });
                ellipse(w, fp, 2.4, 5.2 * fl, Hsla { a: 0.86 * k, ..flame_c });
            }
            // bintang kecil berkilau & konfeti berputar di tepi
            for (sx, sy, ph) in [(0.08f32, 0.54f32, 0.0f32), (0.16, 0.66, 1.3), (0.83, 0.6, 2.2), (0.93, 0.52, 3.4)] {
                let tw = 0.55 + 0.45 * (secs * 1.6 + ph).sin();
                c.star_sparkle(w, c.p(sx, sy), 6.5 * tw, hsla(0.13, 0.92, 0.74, 0.68 * tw * k));
            }
            c.confetti(w, 44, 360);
            c.ground(w, hsla(0.12, 0.48, if dark { 0.3 } else { 0.76 }, 0.14 * k), 0.08);
        }
        Scene::Carnival => {
            c.sky(w, hsla(0.72, 0.56, if dark { 0.19 } else { 0.54 }, 0.22 * k), 0.7);
            c.stars_rich(w, 56, 0.5, 0.46, 365);
            // sorotan lampu panggung menyapu pelan di atas
            let beam_c = hsla(0.14, 0.82, 0.78, 0.085 * k);
            for (bx, ph) in [(0.16f32, 0.0f32), (0.82, 2.1)] {
                let sw = 0.1 * (secs * 0.45 + ph).sin();
                poly(w, &[c.p(bx - 0.012, 1.0), c.p(bx + 0.012, 1.0), c.p(bx + sw + 0.07, 0.05), c.p(bx + sw - 0.05, 0.05)], vgrad(clear(beam_c), beam_c));
            }
            // 2 balon udara bertali keranjang melintas mulus di langit atas
            let rope_c = hsla(0.1, 0.35, if dark { 0.78 } else { 0.42 }, 0.52 * k);
            for (hx, hy, spd, hue, ph) in [(0.14f32, 0.21f32, 0.0085f32, 0.04f32, 0.0f32), (0.82, 0.18, -0.0072, 0.55, 1.8)] {
                let bx = c.wrap_x(hx, spd, 0.06);
                let hp = c.p(bx, hy + 0.01 * (secs * 0.7 + ph).cos());
                // tali pengikat balon ke keranjang
                let mut ropes = PathBuilder::stroke(px(1.0));
                ropes.move_to(point(hp.x - px(5.0), hp.y + px(11.5)));
                ropes.line_to(point(hp.x - px(3.4), hp.y + px(16.5)));
                ropes.move_to(point(hp.x + px(5.0), hp.y + px(11.5)));
                ropes.line_to(point(hp.x + px(3.4), hp.y + px(16.5)));
                if let Ok(path) = ropes.build() {
                    w.paint_path(path, rope_c);
                }
                ellipse(w, hp, 11., 13., hsla(hue, 0.82, 0.6, 0.52 * k));
                ellipse(w, hp, 5., 12.5, hsla((hue + 0.12) % 1.0, 0.9, 0.74, 0.42 * k));
                w.paint_quad(fill(Bounds::new(point(hp.x - px(4.), hp.y + px(16.5)), size(px(8.), px(5.))), hsla(0.08, 0.5, 0.42, 0.56 * k)).corner_radii(px(1.)));
            }
            // 2 tingkat string_lights warna-warni + bunting di atas
            c.bunting(w, 0.0, 0.3, 0.01, 0.038, 8, &[hsla(0.0, 0.85, 0.58, 0.55 * k), hsla(0.13, 0.92, 0.62, 0.55 * k), hsla(0.55, 0.82, 0.6, 0.55 * k)]);
            c.bunting(w, 0.7, 1.0, 0.01, 0.038, 8, &[hsla(0.13, 0.92, 0.62, 0.55 * k), hsla(0.88, 0.8, 0.62, 0.55 * k), hsla(0.42, 0.75, 0.56, 0.55 * k)]);
            c.string_lights(w, 0.028, 0.055, 18, hsla(0.12, 0.9, 0.68, 1.), true);
            c.string_lights(w, 0.068, 0.07, 14, hsla(0.12, 0.9, 0.68, 1.), true);
            // bianglala (Ferris wheel) super rinci di kanan bawah
            let fc = c.p(0.875, 0.76);
            let fr = m * 0.155;
            let wheel_c = hsla(0.11, 0.82, if dark { 0.68 } else { 0.5 }, 0.48 * k);
            // kaki penyangga segitiga
            let mut legs = PathBuilder::stroke(px(3.0));
            legs.move_to(fc);
            legs.line_to(c.p(0.815, 0.99));
            legs.move_to(fc);
            legs.line_to(c.p(0.935, 0.99));
            if let Ok(path) = legs.build() {
                w.paint_path(path, Hsla { a: 0.42 * k, ..wheel_c });
            }
            // bingkai ganda roda
            arc_stroke(w, fc, fr, fr, 0., TAU, 0., 2.4, wheel_c);
            arc_stroke(w, fc, fr * 0.76, fr * 0.76, 0., TAU, 0., 1.4, Hsla { a: 0.34 * k, ..wheel_c });
            // 12 jari-jari di belakang + lampu lingkar & 12 kabin gondola tegak lurus gravitasi di depan
            let mut spokes = PathBuilder::stroke(px(1.2));
            for i in 0..12 {
                let a = i as f32 * TAU / 12. + secs * 0.2;
                let tip = point(fc.x + px(a.cos() * fr), fc.y + px(a.sin() * fr));
                spokes.move_to(fc);
                spokes.line_to(tip);
                spokes.move_to(tip);
                spokes.line_to(point(tip.x, tip.y + px(5.)));
            }
            if let Ok(path) = spokes.build() {
                w.paint_path(path, wheel_c);
            }
            dot(w, fc, 5.5, wheel_c);
            for i in 0..12 {
                let a = i as f32 * TAU / 12. + secs * 0.2;
                let tip = point(fc.x + px(a.cos() * fr), fc.y + px(a.sin() * fr));
                let l_tw = 0.6 + 0.4 * (secs * 2.4 + i as f32 * 0.7).sin();
                dot(w, tip, 2.2, hsla(0.12, 0.96, 0.78, 0.8 * l_tw * k));
                let cab_col = hsla(i as f32 / 12., 0.84, 0.62, 0.66 * k);
                w.paint_quad(fill(Bounds::new(point(tip.x - px(5.), tip.y + px(5.)), size(px(10.), px(8.))), cab_col).corner_radii(px(2.5)));
                w.paint_quad(fill(Bounds::new(point(tip.x - px(3.), tip.y + px(6.5)), size(px(6.), px(2.5))), hsla(0.14, 0.9, 0.86, 0.68 * k)));
            }
            // tenda sirkus bergaris merah-putih dengan bendera puncak & lampu pintu di kiri bawah
            let t_red = hsla(0.0, 0.78, if dark { 0.48 } else { 0.5 }, 0.48 * k);
            let t_cream = hsla(0.11, 0.45, if dark { 0.86 } else { 0.95 }, if dark { 0.44 * k } else { 0.62 });
            let peak = c.p(0.095, 0.79);
            poly(w, &[c.p(0.015, 0.99), peak, c.p(0.175, 0.99)], t_cream);
            for (x0, x1) in [(0.015f32, 0.048f32), (0.079, 0.111), (0.142, 0.175)] {
                poly(w, &[c.p(x0, 0.99), peak, c.p(x1, 0.99)], t_red);
            }
            // pintu tenda bercahaya + bendera puncak
            let door_g = hsla(0.12, 0.94, 0.72, 0.58 * k);
            c.glow(w, c.p(0.095, 0.955), 18., Hsla { a: 0.3 * k, ..door_g });
            poly(w, &[c.p(0.078, 0.99), c.p(0.095, 0.915), c.p(0.112, 0.99)], door_g);
            poly(w, &[peak, point(peak.x, peak.y - px(14.)), point(peak.x + px(14.), peak.y - px(9.))], hsla(0.12, 0.92, 0.64, 0.72 * k));
            c.confetti(w, 34, 368);
            c.rising(w, 16, 0.025, 0.035, 1.0, 1.6, hsla(0.12, 0.9, 0.72, 0.46 * k), 369);
            c.ground(w, hsla(0.72, 0.42, if dark { 0.18 } else { 0.52 }, 0.16 * k), 0.09);
        }
        Scene::LanternFest => {
            c.sky(w, hsla(0.65, 0.58, if dark { 0.15 } else { 0.48 }, 0.24 * k), 0.76);
            c.stars_rich(w, 68, 0.54, 0.52, 370);
            let warm = hsla(0.08, 0.94, 0.65, 1.);
            // bulan sabit tipis di kiri atas
            c.crescent(w, 0.115, 0.13, m * 0.038, hsla(0.13, 0.68, if dark { 0.88 } else { 0.68 }, 0.74 * k));
            // siluet pegunungan jauh (tengah tetap rendah dan tenang)
            let mt_top = hsla(0.65, 0.36, if dark { 0.22 } else { 0.46 }, if dark { 0.36 } else { 0.16 });
            c.mountain_ridge(
                w,
                &[(0.0, 0.8), (0.1, 0.74), (0.2, 0.84), (0.35, 0.89), (0.65, 0.89), (0.8, 0.83), (0.9, 0.73), (1.0, 0.8)],
                mt_top,
                clear(mt_top),
            );
            // siluet kuil/atap kota tepi sungai di kanan & kiri bawah
            let town = hsla(0.66, 0.32, if dark { 0.2 } else { 0.4 }, if dark { 0.44 } else { 0.2 });
            c.pagoda_roof(w, 0.08, 0.885, 0.13, 0.042, town);
            c.pagoda_roof(w, 0.91, 0.88, 0.14, 0.045, town);
            for (wx, wy) in [(0.062f32, 0.895f32), (0.092, 0.895), (0.89, 0.89), (0.922, 0.89)] {
                w.paint_quad(fill(Bounds::new(c.p(wx, wy), size(px(5.), px(6.))), Hsla { a: 0.62 * k, ..warm }));
            }
            // 32 lampion langit dalam 3 skala kedalaman naik terus menembus tepi atas dengan pudar mulus
            for i in 0..32u32 {
                let raw = rnd(i, 371);
                let fx = if raw < 0.42 { 0.025 + raw * 0.45 } else if raw > 0.58 { 0.785 + (raw - 0.58) * 0.45 } else { raw };
                let depth = rnd(i, 375); // 0 = jauh, 1 = dekat
                let speed = 0.012 + depth * 0.026;
                let fy = 1.04 - (rnd(i, 373) + secs * speed).rem_euclid(1.10);
                let fade_bot = ((1.02 - fy) / 0.14).clamp(0.0, 1.0);
                let fade_top = ((fy + 0.04) / 0.10).clamp(0.0, 1.0);
                let center_fade = if fx > 0.22 && fx < 0.78 {
                    ((0.28 - fy) / 0.12).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let fade = fade_bot * fade_top * center_fade;
                if fade <= 0.01 {
                    continue;
                }
                let drift = (0.008 + depth * 0.01) * (secs * 0.5 + i as f32).sin();
                let sz = 3.2 + depth * 7.8;
                let alpha = (0.28 + depth * 0.44) * fade * k;
                paint_sky_lantern(c, w, fx + drift, fy, sz, warm, alpha, depth > 0.62);
            }
            // permukaan sungai di bawah dengan pantulan puluhan titik cahaya lampion
            c.wave(w, 0.9, 0.005, 12., 0.35, 0., hsla(0.64, 0.45, if dark { 0.2 } else { 0.46 }, if dark { 0.34 } else { 0.18 }));
            for sx in [0.07f32, 0.16, 0.84, 0.93] {
                c.water_shimmer(w, sx, 0.91, 0.99, 0.045, 7, Hsla { a: 0.38 * k, ..warm }, 377 + (sx * 100.) as u32);
            }
        }
        Scene::Graduation => {
            c.sky(w, hsla(0.62, 0.58, if dark { 0.2 } else { 0.58 }, 0.22 * k), 0.68);
            c.stars_rich(w, 54, 0.5, 0.44, 382);
            let navy = hsla(0.64, 0.48, if dark { 0.32 } else { 0.34 }, 0.55 * k);
            let gold = hsla(0.12, 0.88, if dark { 0.7 } else { 0.52 }, 0.72 * k);
            let crimson = hsla(0.99, 0.82, if dark { 0.56 } else { 0.5 }, 0.72 * k);
            // bunting navy-emas di tepi atas
            c.bunting(w, 0.0, 0.3, 0.014, 0.04, 8, &[navy, gold]);
            c.bunting(w, 0.7, 1.0, 0.014, 0.04, 8, &[gold, navy]);
            // gerbang/pilar kampus klasik dengan lengkungan & lampu pilar hangat di tepi kiri & kanan bawah
            let stone = hsla(0.62, 0.22, if dark { 0.34 } else { 0.48 }, if dark { 0.42 } else { 0.22 });
            let stone_hi = Hsla { l: (stone.l * 1.25).min(0.88), ..stone };
            for gx in [0.025f32, 0.835f32] {
                // 2 pilar klasik + balok atas + lengkungan
                w.paint_quad(fill(Bounds::new(c.p(gx + 0.015, 0.78), size(px(bw * 0.022), px(bh * 0.22))), vgrad(stone, clear(stone))));
                w.paint_quad(fill(Bounds::new(c.p(gx + 0.105, 0.78), size(px(bw * 0.022), px(bh * 0.22))), vgrad(stone, clear(stone))));
                w.paint_quad(fill(Bounds::new(c.p(gx, 0.762), size(px(bw * 0.14), px(bh * 0.022))), stone_hi).corner_radii(px(2.)));
                arc_stroke(w, c.p(gx + 0.07, 0.84), bw * 0.045, bh * 0.048, PI, TAU, 0., 2.6, stone_hi);
                // lampu pilar hangat di atas kedua tiang
                for lx in [gx + 0.026, gx + 0.116] {
                    let lp = c.p(lx, 0.748);
                    c.glow(w, lp, 16., Hsla { a: 0.34 * k, ..gold });
                    dot(w, lp, 3.8, hsla(0.13, 0.94, 0.8, 0.85 * k));
                }
            }
            // 5 topi wisuda (mortarboard) berputar & melayang lengkap dengan rumbai emas bergoyang
            let caps = [
                (0.08f32, 0.17f32, 1.0f32, 0.0f32),
                (0.165, 0.25, 0.85, 1.2),
                (0.095, 0.34, 0.76, 2.4),
                (0.835, 0.24, 0.86, 1.8),
                (0.92, 0.16, 1.0, 3.1),
            ];
            for (bx, by, sc, ph) in caps {
                let fy = by + 0.016 * (secs * 0.9 + ph).sin();
                let tilt = 0.18 * (secs * 0.75 + ph).sin();
                let pt = c.p(bx, fy);
                let sz = m * 0.032 * sc;
                let (ct, st) = (tilt.cos(), tilt.sin());
                let rot_p = |dx: f32, dy: f32| point(pt.x + px(dx * ct - dy * st), pt.y + px(dx * st + dy * ct));
                // papan mortarboard berlian
                poly(w, &[rot_p(0., -sz * 0.44), rot_p(sz, 0.), rot_p(0., sz * 0.44), rot_p(-sz, 0.)], navy);
                // dasar topi (skullcap)
                poly(w, &[rot_p(-sz * 0.48, sz * 0.22), rot_p(sz * 0.48, sz * 0.22), rot_p(sz * 0.42, sz * 0.62), rot_p(-sz * 0.42, sz * 0.62)], Hsla { l: (navy.l * 0.82).clamp(0.1, 0.8), ..navy });
                // kancing puncak + tali & rumbai emas bergoyang
                let t_sw = 5. * (secs * 1.6 + ph).sin();
                let t_end = point(pt.x + px(sz * 0.86 + t_sw), pt.y + px(sz * 0.82));
                let mut tas = PathBuilder::stroke(px(1.6));
                tas.move_to(pt);
                tas.curve_to(t_end, point(pt.x + px(sz * 0.75), pt.y + px(sz * 0.22)));
                if let Ok(path) = tas.build() {
                    w.paint_path(path, gold);
                }
                dot(w, pt, 2.0, gold);
                dot(w, t_end, 2.8, gold);
            }
            // gulungan ijazah berpita merah mengambang di sudut kiri & kanan
            let paper = hsla(0.11, 0.32, if dark { 0.88 } else { 0.96 }, if dark { 0.56 * k } else { 0.76 });
            for (dx, dy, ang, ph) in [(0.145f32, 0.48f32, -0.35f32, 0.6f32), (0.86, 0.46, 0.35, 2.3)] {
                let dp = c.p(dx, dy + 0.01 * (secs * 0.8 + ph).sin());
                rot_ellipse(w, dp, 16., 5.2, ang, paper);
                rot_ellipse(w, dp, 3.2, 5.8, ang, crimson);
                let mut rb = PathBuilder::stroke(px(1.5));
                rb.move_to(dp);
                rb.line_to(point(dp.x - px(5.), dp.y + px(12.)));
                rb.move_to(dp);
                rb.line_to(point(dp.x + px(5.), dp.y + px(11.)));
                if let Ok(path) = rb.build() {
                    w.paint_path(path, crimson);
                }
            }
            // bintang kilau emas & konfeti emas-biru di tepi
            for (sx, sy, ph) in [(0.05f32, 0.56f32, 0.2f32), (0.18, 0.62, 1.7), (0.82, 0.58, 2.6), (0.94, 0.54, 3.8)] {
                let tw = 0.55 + 0.45 * (secs * 1.5 + ph).sin();
                c.star_sparkle(w, c.p(sx, sy), 6.5 * tw, Hsla { a: 0.72 * tw * k, ..gold });
            }
            for i in 0..34u32 {
                let raw = rnd(i, 385);
                let fx = if raw < 0.44 { raw * 0.5 } else if raw > 0.56 { 0.78 + (raw - 0.56) * 0.5 } else { raw };
                let fy = (rnd(i, 386) + secs * (0.03 + rnd(i, 387) * 0.038)).rem_euclid(1.06) - 0.03;
                let center_fade = if fx > 0.22 && fx < 0.78 {
                    ((0.26 - fy) / 0.10).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                if center_fade <= 0.01 {
                    continue;
                }
                let base_col = if i % 2 == 0 { gold } else { hsla(0.6, 0.74, if dark { 0.64 } else { 0.48 }, 0.54 * k) };
                let col = Hsla { a: base_col.a * center_fade, ..base_col };
                let spin = (secs * 1.7 + i as f32).sin().abs().max(0.3);
                ellipse(w, c.p(fx, fy), 3.4 * spin, 2.2, col);
            }
            c.ground(w, hsla(0.12, 0.56, if dark { 0.28 } else { 0.65 }, 0.16 * k), 0.1);
        }
        _ => return false,
    }
    true
}
