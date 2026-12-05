//! Adegan latar kategori Kartun, Komik, Film, Anime & Cyberpunk (20 adegan kaya detail).
use super::{agrad, arc_stroke, clear, dot, ellipse, hgrad, poly, rnd, rot_ellipse, star_poly, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Pixels, Point, Window};
use std::f32::consts::{PI, TAU};

/// Jendela bundar kapal selam (porthole) berlapis cincin logam, kilau kaca, dan 8 baut.
fn paint_porthole(w: &mut Window, pt: Point<Pixels>, r: f32, glass_top: Hsla, glass_bot: Hsla, metal: Hsla, bolt: Hsla) {
    dot(w, pt, r * 1.16, metal);
    dot(w, pt, r * 0.94, vgrad(glass_top, glass_bot));
    rot_ellipse(
        w,
        point(pt.x - px(r * 0.28), pt.y - px(r * 0.28)),
        r * 0.32,
        r * 0.14,
        -0.65,
        hsla(0.55, 0.2, 0.98, glass_top.a * 0.55),
    );
    arc_stroke(w, pt, r * 0.95, r * 0.95, 0.0, TAU, 0.0, 1.8, bolt);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        dot(w, point(pt.x + px(a.cos() * r * 1.05), pt.y + px(a.sin() * r * 1.05)), (r * 0.08).max(1.5), bolt);
    }
}

/// Jaring laba-laba sudut komik (8 jari radial + 5 cincin melengkung dalam 1 PathBuilder::stroke).
fn paint_web_corner(w: &mut Window, origin: Point<Pixels>, dir_x: f32, radius: f32, col: Hsla) {
    let mut pb = PathBuilder::stroke(px(1.25));
    let rays = 8usize;
    let base_a = if dir_x > 0.0 { 0.05 } else { PI * 0.5 + 0.05 };
    let span = PI * 0.46;
    for i in 0..rays {
        let a = base_a + span * i as f32 / (rays - 1) as f32;
        pb.move_to(origin);
        pb.line_to(point(origin.x + px(a.cos() * radius), origin.y + px(a.sin() * radius)));
    }
    for ring in 1..=5 {
        let rf = radius * (ring as f32 / 5.2);
        for i in 0..(rays - 1) {
            let a0 = base_a + span * i as f32 / (rays - 1) as f32;
            let a1 = base_a + span * (i + 1) as f32 / (rays - 1) as f32;
            let am = (a0 + a1) * 0.5;
            let p0 = point(origin.x + px(a0.cos() * rf), origin.y + px(a0.sin() * rf));
            let p1 = point(origin.x + px(a1.cos() * rf), origin.y + px(a1.sin() * rf));
            let ctrl = point(origin.x + px(am.cos() * rf * 0.84), origin.y + px(am.sin() * rf * 0.84));
            pb.move_to(p0);
            pb.curve_to(p1, ctrl);
        }
    }
    if let Ok(path) = pb.build() {
        w.paint_path(path, col);
    }
}

/// Permen lolipop bertangkai putih dengan pusaran spiral warna-warni.
fn paint_lollipop(w: &mut Window, base: Point<Pixels>, head: Point<Pixels>, r: f32, body: Hsla, swirl: Hsla, stick: Hsla) {
    let mut sp = PathBuilder::stroke(px(3.2));
    sp.move_to(base);
    sp.line_to(point(head.x, head.y + px(r * 0.85)));
    if let Ok(path) = sp.build() {
        w.paint_path(path, stick);
    }
    dot(w, head, r, vgrad(Hsla { l: (body.l * 1.12).min(0.94), ..body }, body));
    let mut pb = PathBuilder::stroke(px((r * 0.14).clamp(1.6, 3.2)));
    let steps = 42;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let a = t * TAU * 2.6;
        let rad = r * 0.84 * t;
        let q = point(head.x + px(a.cos() * rad), head.y + px(a.sin() * rad));
        if s == 0 {
            pb.move_to(q);
        } else {
            pb.line_to(q);
        }
    }
    if let Ok(path) = pb.build() {
        w.paint_path(path, swirl);
    }
    rot_ellipse(w, point(head.x - px(r * 0.3), head.y - px(r * 0.34)), r * 0.24, r * 0.11, -0.55, hsla(0.0, 0.0, 1.0, body.a * 0.45));
}

/// Roda gigi kuningan steampunk bergerigi dengan cincin, jari-jari berputar, dan poros tengah.
fn paint_gear(w: &mut Window, pt: Point<Pixels>, r_out: f32, teeth: u32, rot: f32, brass: Hsla, rim: Hsla, hole: Hsla) {
    star_poly(w, pt, r_out, r_out * 0.82, teeth, rot, brass);
    dot(w, pt, r_out * 0.78, rim);
    dot(w, pt, r_out * 0.56, hole);
    let mut pb = PathBuilder::stroke(px((r_out * 0.11).clamp(1.8, 4.0)));
    for i in 0..4 {
        let a = rot + i as f32 * PI * 0.5;
        pb.move_to(point(pt.x + px(a.cos() * r_out * 0.18), pt.y + px(a.sin() * r_out * 0.18)));
        pb.line_to(point(pt.x + px(a.cos() * r_out * 0.62), pt.y + px(a.sin() * r_out * 0.62)));
    }
    if let Ok(path) = pb.build() {
        w.paint_path(path, brass);
    }
    dot(w, pt, r_out * 0.22, brass);
    dot(w, pt, r_out * 0.09, hole);
}

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::SpongeBikini => {
            // 1. Dasar Laut Nanas (SpongeBob)
            let top = hsla(0.51, 0.76, if dark { 0.28 } else { 0.62 }, if dark { 0.26 } else { 0.2 } * k);
            let deep = hsla(0.55, 0.68, if dark { 0.16 } else { 0.5 }, if dark { 0.28 } else { 0.18 } * k);
            w.paint_quad(fill(c.b, vgrad(top, deep)));
            c.rays(w, 0.08, 4, 0.23, hsla(0.49, 0.65, 0.88, 0.08 * k));
            // 6 awan bunga khas Bikini Bottom (5 kelopak pastel + pusat bundar) di sepertiga atas
            let flowers: [(f32, f32, f32, f32, f32); 6] = [
                (0.08, 0.11, 17.0, 0.92, 0.008),
                (0.24, 0.08, 13.0, 0.77, 0.006),
                (0.47, 0.07, 12.0, 0.42, 0.005),
                (0.68, 0.09, 14.0, 0.15, 0.007),
                (0.84, 0.13, 18.0, 0.84, 0.006),
                (0.94, 0.22, 13.0, 0.96, 0.005),
            ];
            for (idx, (bx, fy, rad, hue, spd)) in flowers.into_iter().enumerate() {
                let fx = (bx + secs * spd + 0.006 * (secs * 0.4 + idx as f32).sin()).rem_euclid(1.12) - 0.06;
                let fc = c.p(fx, fy);
                let col = hsla(hue, 0.68, if dark { 0.68 } else { 0.72 }, if dark { 0.28 } else { 0.22 } * k);
                for j in 0..5 {
                    let a = j as f32 * TAU / 5.0 - PI * 0.5 + 0.06 * (secs * 0.3 + idx as f32).sin();
                    dot(w, point(fc.x + px(a.cos() * rad * 0.72), fc.y + px(a.sin() * rad * 0.72)), rad * 0.52, col);
                }
                dot(w, fc, rad * 0.34, hsla((hue + 0.08) % 1.0, 0.5, if dark { 0.82 } else { 0.88 }, col.a * 1.15));
            }
            // Pasir kuning bergelombang
            c.wave(w, 0.89, 0.015, 7.0, 0.12, 0.0, hsla(0.13, 0.62, if dark { 0.52 } else { 0.68 }, if dark { 0.28 } else { 0.22 } * k));
            c.wave(w, 0.93, 0.012, 5.0, -0.08, 1.5, hsla(0.12, 0.58, if dark { 0.44 } else { 0.62 }, if dark { 0.32 } else { 0.2 } * k));
            // Kiri bawah: Rumah Batu Bulat cokelat berantena + Rumah Kepala Batu Tiki
            let rock_c = c.p(0.045, 0.93);
            let rock_col = hsla(0.06, 0.45, if dark { 0.28 } else { 0.4 }, 0.5 * k);
            ellipse(w, rock_c, m * 0.068, m * 0.056, vgrad(Hsla { l: (rock_col.l * 1.15).min(0.8), ..rock_col }, rock_col));
            let mut ant = PathBuilder::stroke(px(1.8));
            ant.move_to(point(rock_c.x, rock_c.y - px(m * 0.052)));
            ant.line_to(point(rock_c.x, rock_c.y - px(m * 0.088)));
            ant.move_to(point(rock_c.x - px(9.0), rock_c.y - px(m * 0.082)));
            ant.line_to(point(rock_c.x + px(11.0), rock_c.y - px(m * 0.082)));
            if let Ok(path) = ant.build() {
                w.paint_path(path, hsla(0.13, 0.72, 0.62, 0.58 * k));
            }
            let tiki = hsla(0.56, 0.28, if dark { 0.32 } else { 0.44 }, 0.52 * k);
            let tiki_hi = hsla(0.56, 0.24, if dark { 0.42 } else { 0.54 }, 0.55 * k);
            poly(w, &[c.p(0.115, 0.69), c.p(0.175, 0.69), c.p(0.19, 0.95), c.p(0.1, 0.95)], vgrad(tiki_hi, tiki));
            w.paint_quad(fill(Bounds::new(c.p(0.11, 0.735), size(px(bw * 0.07), px(bh * 0.02))), tiki_hi).corner_radii(px(2.0)));
            poly(w, &[c.p(0.139, 0.755), c.p(0.151, 0.755), c.p(0.156, 0.855), c.p(0.134, 0.855)], tiki_hi);
            for ex in [0.126f32, 0.164] {
                dot(w, c.p(ex, 0.775), m * 0.014, hsla(0.54, 0.55, if dark { 0.62 } else { 0.55 }, 0.55 * k));
                arc_stroke(w, c.p(ex, 0.775), m * 0.014, m * 0.014, 0.0, TAU, 0.0, 1.8, tiki);
            }
            c.arch_window(w, 0.133, 0.875, 0.024, 0.068, hsla(0.08, 0.45, 0.32, 0.58 * k), hsla(0.08, 0.4, 0.22, 0.6 * k), tiki_hi);
            // Kanan bawah: Rumah Nanas ikonik (badan oval oranye + silang berlian + 7 daun + 2 porthole + pipa + pintu)
            let p_c = c.p(0.89, 0.81);
            let (prx, pry) = (m * 0.082, m * 0.118);
            // Cerobong pipa di samping kanan atas
            let mut pipe = PathBuilder::stroke(px(5.0));
            pipe.move_to(point(p_c.x + px(prx * 0.65), p_c.y - px(pry * 0.52)));
            pipe.line_to(point(p_c.x + px(prx * 1.05), p_c.y - px(pry * 0.52)));
            pipe.line_to(point(p_c.x + px(prx * 1.05), p_c.y - px(pry * 0.92)));
            if let Ok(path) = pipe.build() {
                w.paint_path(path, hsla(0.56, 0.24, if dark { 0.52 } else { 0.46 }, 0.56 * k));
            }
            // Mahkota 7 daun hijau runcing
            for j in -3..=3 {
                let jf = j as f32;
                let a = -PI * 0.5 + jf * 0.28 + 0.04 * (secs * 0.9 + jf).sin();
                let len = m * (0.1 - jf.abs() * 0.012);
                let base_pt = point(p_c.x + px(jf * 5.0), p_c.y - px(pry * 0.82));
                let tip = point(base_pt.x + px(a.cos() * len), base_pt.y + px(a.sin() * len));
                let nx = -a.sin() * 8.0;
                let ny = a.cos() * 8.0;
                let leaf = hsla(0.35, 0.62, if dark { 0.42 + ((j as i32) % 2).abs() as f32 * 0.08 } else { 0.44 }, 0.58 * k);
                poly(w, &[point(base_pt.x - px(nx), base_pt.y - px(ny)), tip, point(base_pt.x + px(nx), base_pt.y + px(ny))], leaf);
            }
            let pine_top = hsla(0.09, 0.88, if dark { 0.56 } else { 0.58 }, 0.58 * k);
            let pine_bot = hsla(0.06, 0.84, if dark { 0.42 } else { 0.46 }, 0.62 * k);
            ellipse(w, p_c, prx, pry, vgrad(pine_top, pine_bot));
            // Pola garis silang berlian tepat di dalam elips nanas ((x/rx)^2 + (y/ry)^2 <= 0.9025 < 0.96)
            let mut mesh = PathBuilder::stroke(px(1.2));
            let rad_lim = 0.95f32;
            let rad_sq2 = 2.0 * rad_lim * rad_lim;
            for s in -3..=3 {
                let d = s as f32 * 0.34;
                let disc = rad_sq2 - d * d;
                if disc > 0.01 {
                    let half = disc.sqrt() * 0.5;
                    for slope in [-1.0f32, 1.0] {
                        let u_mid = -slope * d * 0.5;
                        let (u0, u1) = (u_mid - half, u_mid + half);
                        let (v0, v1) = (slope * u0 + d, slope * u1 + d);
                        mesh.move_to(point(p_c.x + px(u0 * prx), p_c.y + px(v0 * pry)));
                        mesh.line_to(point(p_c.x + px(u1 * prx), p_c.y + px(v1 * pry)));
                    }
                }
            }
            if let Ok(path) = mesh.build() {
                w.paint_path(path, hsla(0.04, 0.72, if dark { 0.34 } else { 0.36 }, 0.42 * k));
            }
            // 2 jendela bulat kapal & pintu bundar
            let metal = hsla(0.56, 0.35, if dark { 0.58 } else { 0.48 }, 0.65 * k);
            let bolt = hsla(0.56, 0.3, if dark { 0.76 } else { 0.35 }, 0.65 * k);
            let gl1 = hsla(0.52, 0.75, 0.78, 0.58 * k);
            let gl2 = hsla(0.55, 0.65, 0.52, 0.55 * k);
            paint_porthole(w, point(p_c.x - px(prx * 0.38), p_c.y - px(pry * 0.26)), m * 0.017, gl1, gl2, metal, bolt);
            paint_porthole(w, point(p_c.x + px(prx * 0.36), p_c.y + px(pry * 0.04)), m * 0.016, gl1, gl2, metal, bolt);
            let door_c = point(p_c.x, p_c.y + px(pry * 0.56));
            ellipse(w, door_c, prx * 0.28, pry * 0.32, metal);
            ellipse(w, door_c, prx * 0.21, pry * 0.25, hsla(0.56, 0.3, if dark { 0.38 } else { 0.36 }, 0.6 * k));
            dot(w, point(door_c.x + px(prx * 0.12), door_c.y), 2.2, bolt);
            // 3 ubur-ubur merah muda melayang berdenyut & rumput laut tepi
            let jellies = [(0.16f32, 0.36f32, 13.0f32), (0.83, 0.42, 11.0), (0.07, 0.52, 10.0)];
            for (idx, (jx, jy, jr)) in jellies.into_iter().enumerate() {
                let pulse = (secs * 2.2 + idx as f32 * 1.9).sin();
                let jc = c.p(jx + 0.012 * (secs * 0.6 + idx as f32).sin(), jy + 0.018 * pulse);
                let jc_col = hsla(0.92, 0.76, if dark { 0.72 } else { 0.66 }, 0.52 * k);
                ellipse(w, jc, jr * (1.0 + 0.12 * pulse), jr * (0.72 - 0.08 * pulse), jc_col);
                let mut tent = PathBuilder::stroke(px(1.3));
                for t in -1..=1 {
                    let tx = jc.x + px(t as f32 * jr * 0.42);
                    tent.move_to(point(tx, jc.y + px(jr * 0.55)));
                    tent.curve_to(point(tx + px(4.0 * pulse), jc.y + px(jr * 1.8)), point(tx - px(4.0 * pulse), jc.y + px(jr * 1.15)));
                }
                if let Ok(path) = tent.build() {
                    w.paint_path(path, Hsla { a: jc_col.a * 0.85, ..jc_col });
                }
            }
            for (fx, dir) in [(0.21f32, -1.0f32), (0.78, 1.0)] {
                c.fern(w, fx, 0.96, dir, 0.09, hsla(0.36, 0.55, if dark { 0.42 } else { 0.4 }, 0.44 * k), fx * 9.0);
            }
            // Gelembung cincin naik di tepi
            let bub = hsla(0.51, 0.6, 0.92, 0.42 * k);
            for i in 0..18u32 {
                let raw = rnd(i, 3101);
                let fx = if raw < 0.5 { raw * 0.42 } else { 0.79 + (raw - 0.5) * 0.42 } + 0.008 * (secs * 1.8 + i as f32).sin();
                let fy = 1.02 - (rnd(i, 3102) + secs * (0.05 + rnd(i, 3103) * 0.05)) % 1.06;
                let r = 2.0 + rnd(i, 3104) * 3.8;
                arc_stroke(w, c.p(fx, fy), r, r, 0.0, TAU, 0.0, 1.1, bub);
            }
        }
        Scene::MinionLab => {
            // 2. Lab Pisang (Minions)
            let wall = hsla(0.58, 0.24, if dark { 0.22 } else { 0.62 }, if dark { 0.26 } else { 0.18 } * k);
            let floor = hsla(0.58, 0.2, if dark { 0.14 } else { 0.52 }, if dark { 0.3 } else { 0.18 } * k);
            w.paint_quad(fill(c.b, vgrad(wall, floor)));
            // Aksen garis kuning lab di tepi atas & bawah
            let yell = hsla(0.14, 0.92, if dark { 0.58 } else { 0.54 }, 0.42 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.02), size(px(bw * 0.22), px(4.0))), yell));
            w.paint_quad(fill(Bounds::new(c.p(0.78, 0.02), size(px(bw * 0.22), px(4.0))), yell));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.93), size(px(bw), px(bh * 0.07))), vgrad(clear(floor), floor)));
            // 2 jendela porthole kapal selam di kiri & kanan atas
            let metal = hsla(0.58, 0.16, if dark { 0.48 } else { 0.45 }, 0.56 * k);
            let bolt = hsla(0.58, 0.12, if dark { 0.72 } else { 0.32 }, 0.58 * k);
            let gl_t = hsla(0.55, 0.68, if dark { 0.46 } else { 0.74 }, 0.42 * k);
            let gl_b = hsla(0.58, 0.55, if dark { 0.28 } else { 0.58 }, 0.38 * k);
            paint_porthole(w, c.p(0.095, 0.16), m * 0.062, gl_t, gl_b, metal, bolt);
            paint_porthole(w, c.p(0.905, 0.16), m * 0.062, gl_t, gl_b, metal, bolt);
            // Pipa baja melengkung di kiri & kanan
            let mut pipes = PathBuilder::stroke(px(7.0));
            pipes.move_to(c.p(0.0, 0.34));
            pipes.line_to(c.p(0.07, 0.34));
            pipes.curve_to(c.p(0.07, 0.52), c.p(0.11, 0.43));
            pipes.move_to(c.p(1.0, 0.38));
            pipes.line_to(c.p(0.92, 0.38));
            pipes.curve_to(c.p(0.92, 0.56), c.p(0.88, 0.47));
            if let Ok(path) = pipes.build() {
                w.paint_path(path, Hsla { a: 0.44 * k, ..metal });
            }
            // 2 tabung gelas laboratorium besar (kiri kuning, kanan cyan) bergelembung
            let tubes = [(0.045f32, 0.54f32, 0.14f32), (0.915, 0.54, 0.51)];
            for (idx, (tx, ty, hue)) in tubes.into_iter().enumerate() {
                let tw = 0.044;
                let th = 0.36;
                let glass = hsla(0.55, 0.3, 0.88, 0.18 * k);
                let liq = hsla(hue, 0.9, if dark { 0.58 } else { 0.54 }, 0.46 * k);
                let cap = hsla(0.58, 0.18, if dark { 0.44 } else { 0.4 }, 0.62 * k);
                let tb = Bounds::new(c.p(tx, ty), size(px(bw * tw), px(bh * th)));
                w.paint_quad(fill(tb, hgrad(glass, clear(glass))).corner_radii(px(6.0)).border_widths(px(1.6)).border_color(metal));
                let level = 0.22 + 0.03 * (secs * 0.8 + idx as f32).sin();
                let lb = Bounds::new(c.p(tx + 0.003, ty + th * level), size(px(bw * (tw - 0.006)), px(bh * th * (1.0 - level))));
                w.paint_quad(fill(lb, vgrad(Hsla { l: (liq.l * 1.15).min(0.9), ..liq }, liq)).corner_radii(px(4.0)));
                c.glow_ellipse(w, c.p(tx + tw * 0.5, ty + th * 0.62), bw * 0.055, bh * 0.12, Hsla { a: 0.24 * k, ..liq });
                w.paint_quad(fill(Bounds::new(c.p(tx - 0.005, ty - 0.018), size(px(bw * (tw + 0.01)), px(bh * 0.022))), cap).corner_radii(px(3.0)));
                w.paint_quad(fill(Bounds::new(c.p(tx - 0.005, ty + th - 0.004), size(px(bw * (tw + 0.01)), px(bh * 0.024))), cap).corner_radii(px(3.0)));
                // Dudukan/pedestal tabung logam turun menapak mantap di lantai lab (y=0.935+)
                w.paint_quad(fill(Bounds::new(c.p(tx - 0.009, ty + th + 0.016), size(px(bw * (tw + 0.018)), px(bh * 0.044))), metal).corner_radii(px(2.0)));
                for b_i in 0..6u32 {
                    let ph = (rnd(b_i + idx as u32 * 10, 3201) + secs * (0.14 + rnd(b_i, 3202) * 0.12)) % 1.0;
                    let bx = tx + 0.01 + rnd(b_i, 3203) * (tw - 0.02);
                    let by = ty + th * (0.94 - ph * (0.92 - level));
                    dot(w, c.p(bx, by), 1.8 + rnd(b_i, 3204) * 2.2, hsla(hue, 0.7, 0.9, 0.6 * k));
                }
            }
            // Rak & gugusan pisang kuning melengkung + papan blueprint roket di kiri
            let shelf = hsla(0.58, 0.18, if dark { 0.42 } else { 0.38 }, 0.56 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.11, 0.74), size(px(bw * 0.095), px(4.5))), shelf).corner_radii(px(2.0)));
            for j in 0..4 {
                let jf = j as f32;
                let bc = c.p(0.132 + jf * 0.016, 0.708 - (jf - 1.5).abs() * 0.005);
                arc_stroke(w, bc, 13.0, 18.0, 0.35, 2.35, -0.3 + jf * 0.12, 5.2, hsla(0.14, 0.94, if dark { 0.62 } else { 0.56 }, 0.66 * k));
                dot(w, point(bc.x + px(8.0), bc.y + px(8.0)), 1.8, hsla(0.08, 0.55, 0.25, 0.6 * k));
            }
            let bp = Bounds::new(c.p(0.115, 0.46), size(px(bw * 0.088), px(bh * 0.17)));
            w.paint_quad(fill(bp, hsla(0.61, 0.72, if dark { 0.32 } else { 0.48 }, 0.34 * k)).corner_radii(px(3.0)).border_widths(px(1.5)).border_color(hsla(0.58, 0.6, 0.85, 0.42 * k)));
            let mut rkt = PathBuilder::stroke(px(1.2));
            rkt.move_to(c.p(0.159, 0.485));
            rkt.line_to(c.p(0.174, 0.53));
            rkt.line_to(c.p(0.174, 0.59));
            rkt.line_to(c.p(0.144, 0.59));
            rkt.line_to(c.p(0.144, 0.53));
            rkt.line_to(c.p(0.159, 0.485));
            if let Ok(path) = rkt.build() {
                w.paint_path(path, hsla(0.55, 0.5, 0.92, 0.55 * k));
            }
            // Kacamata goggle perak besar sebagai hiasan dinding di kanan atas
            let gx = 0.825;
            let gy = 0.33;
            let gr = m * 0.032;
            w.paint_quad(fill(Bounds::new(c.p(gx - 0.065, gy - 0.012), size(px(bw * 0.13), px(bh * 0.024))), hsla(0.0, 0.0, 0.14, 0.48 * k)).corner_radii(px(3.0)));
            for dx in [-gr * 0.95, gr * 0.95] {
                let g_pt = point(c.p(gx, gy).x + px(dx), c.p(gx, gy).y);
                dot(w, g_pt, gr, hsla(0.58, 0.12, if dark { 0.68 } else { 0.54 }, 0.62 * k));
                dot(w, g_pt, gr * 0.74, vgrad(hsla(0.56, 0.45, 0.84, 0.5 * k), hsla(0.58, 0.35, 0.55, 0.42 * k)));
                dot(w, point(g_pt.x - px(gr * 0.25), g_pt.y - px(gr * 0.25)), gr * 0.18, hsla(0.0, 0.0, 1.0, 0.55 * k));
            }
            // Panel konsol logam kecil di belakang 3 lampu indikator, menapak rapi di lantai lab
            let console_bg = hsla(0.58, 0.18, if dark { 0.26 } else { 0.36 }, 0.68 * k);
            for (cx, cw) in [(0.165f32, 0.050f32), (0.808, 0.074)] {
                w.paint_quad(
                    fill(Bounds::new(c.p(cx, 0.812), size(px(bw * cw), px(bh * 0.145))), console_bg)
                        .corner_radii(px(3.0))
                        .border_widths(px(1.4))
                        .border_color(metal),
                );
                w.paint_quad(fill(Bounds::new(c.p(cx + 0.008, 0.872), size(px(bw * (cw - 0.016)), px(3.0))), hsla(0.56, 0.25, 0.72, 0.36 * k)));
            }
            // Lampu indikator hangat & gelembung tawa ceria melayang
            for (i, (lx, ly, lh)) in [(0.19f32, 0.84f32, 0.02f32), (0.86, 0.84, 0.34), (0.83, 0.84, 0.14)].into_iter().enumerate() {
                let blink = 0.55 + 0.45 * (secs * 1.4 + i as f32 * 2.1).sin();
                let lc = hsla(lh, 0.92, 0.64, 0.65 * blink * k);
                c.glow(w, c.p(lx, ly), 12.0, Hsla { a: lc.a * 0.45, ..lc });
                dot(w, c.p(lx, ly), 3.0, lc);
            }
            c.rising(w, 16, 0.035, 0.04, 1.8, 2.8, hsla(0.14, 0.88, 0.72, 0.36 * k), 3220);
        }
        Scene::SpiderCity => {
            // 3. Kota Jaring (Spider-Man / Spider-Verse)
            let sky_top = hsla(0.75, 0.62, if dark { 0.2 } else { 0.5 }, if dark { 0.3 } else { 0.2 } * k);
            let sky_mid = hsla(0.96, 0.78, if dark { 0.34 } else { 0.6 }, if dark { 0.24 } else { 0.17 } * k);
            let sky_bot = hsla(0.07, 0.9, if dark { 0.48 } else { 0.62 }, if dark { 0.26 } else { 0.18 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.0), size(px(bw), px(bh * 0.45))), vgrad(sky_top, sky_mid)));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.45), size(px(bw), px(bh * 0.55))), vgrad(sky_mid, sky_bot)));
            // Awan senja kota melintas halus
            let dusk_cl = hsla(0.98, 0.58, if dark { 0.48 } else { 0.72 }, if dark { 0.22 } else { 0.18 } * k);
            c.cloud_drift(w, 0.26, 0.14, 0.0044, bw * 0.11, bh * 0.026, dusk_cl);
            c.cloud_drift(w, 0.68, 0.18, 0.0036, bw * 0.10, bh * 0.024, dusk_cl);
            // Pola titik halftone komik halus di sudut kiri atas & kanan atas
            let ht_col = hsla(0.96, 0.75, if dark { 0.72 } else { 0.45 }, 0.18 * k);
            for side in [0.0f32, 1.0] {
                for r in 0..5 {
                    for col_i in 0..6 {
                        let dist = (r as f32 + col_i as f32) / 9.0;
                        let rad = (3.4 * (1.0 - dist)).max(0.8);
                        let fx = if side < 0.5 { 0.015 + col_i as f32 * 0.028 } else { 0.985 - col_i as f32 * 0.028 };
                        let fy = 0.02 + r as f32 * 0.034;
                        dot(w, c.p(fx, fy), rad, Hsla { a: ht_col.a * (1.0 - dist * 0.75), ..ht_col });
                    }
                }
            }
            // Jaring laba-laba geometris raksasa berkilau di sudut kiri atas & sudut kanan atas
            let web_c = hsla(0.56, 0.25, if dark { 0.92 } else { 0.32 }, 0.46 * k);
            paint_web_corner(w, c.p(0.0, 0.0), 1.0, m * 0.34, web_c);
            paint_web_corner(w, c.p(1.0, 0.0), -1.0, m * 0.31, web_c);
            // Skyline gedung & menara tangki air khas New York berdiri mantap di atas gedung atap solid
            let bldg = hsla(0.68, 0.38, if dark { 0.18 } else { 0.42 }, if dark { 0.42 } else { 0.24 } * k);
            c.buildings(w, bldg, hsla(0.11, 0.9, 0.7, 0.95), 330, false);
            let roof_bldg = hsla(0.68, 0.36, if dark { 0.14 } else { 0.34 }, if dark { 0.78 } else { 0.32 } * k);
            let win_lit = hsla(0.11, 0.9, 0.72, 0.52 * k);
            for (tx, base_y) in [(0.11f32, 0.75f32), (0.89, 0.73)] {
                let roof_y = base_y + 0.062;
                // Gedung solid penopang tangki air sampai dasar (y=0.98+) agar tidak pernah melayang
                w.paint_quad(fill(Bounds::new(c.p(tx - 0.036, roof_y), size(px(bw * 0.072), px(bh * (1.0 - roof_y)))), roof_bldg));
                w.paint_quad(fill(Bounds::new(c.p(tx - 0.038, roof_y - 0.005), size(px(bw * 0.076), px(bh * 0.007))), Hsla { l: (roof_bldg.l * 1.25).min(0.8), ..roof_bldg }));
                for r in 0..3u32 {
                    for col_i in 0..3u32 {
                        if (r + col_i) % 2 == 0 {
                            w.paint_quad(fill(Bounds::new(c.p(tx - 0.025 + col_i as f32 * 0.022, roof_y + 0.022 + r as f32 * 0.036), size(px(4.5), px(6.5))), win_lit));
                        }
                    }
                }
                let tank = hsla(0.06, 0.36, if dark { 0.28 } else { 0.38 }, 0.58 * k);
                // Kaki penyangga tangki air menapak tepat di atap gedung
                let mut leg = PathBuilder::stroke(px(1.5));
                leg.move_to(c.p(tx - 0.014, base_y));
                leg.line_to(c.p(tx - 0.02, roof_y + 0.002));
                leg.move_to(c.p(tx + 0.014, base_y));
                leg.line_to(c.p(tx + 0.02, roof_y + 0.002));
                leg.move_to(c.p(tx - 0.017, base_y + 0.032));
                leg.line_to(c.p(tx + 0.017, base_y + 0.032));
                if let Ok(path) = leg.build() {
                    w.paint_path(path, tank);
                }
                w.paint_quad(fill(Bounds::new(c.p(tx - 0.018, base_y - 0.048), size(px(bw * 0.036), px(bh * 0.05))), tank).corner_radii(px(2.0)));
                poly(w, &[c.p(tx - 0.022, base_y - 0.046), c.p(tx, base_y - 0.072), c.p(tx + 0.022, base_y - 0.046)], tank);
            }
            // 2 utas benang jaring panjang tertambat rapi dari tepi layar ke puncak menara tangki air
            let sway = 0.008 * (secs * 0.9).sin();
            let mut strand = PathBuilder::stroke(px(1.4));
            strand.move_to(c.p(0.0, 0.44));
            strand.curve_to(c.p(0.11, 0.678), c.p(0.055, 0.61 + sway));
            strand.move_to(c.p(1.0, 0.40));
            strand.curve_to(c.p(0.89, 0.658), c.p(0.945, 0.57 - sway));
            if let Ok(path) = strand.build() {
                w.paint_path(path, Hsla { a: 0.52 * k, ..web_c });
            }
            // Kawanan burung senja, helikopter jauh berkedip & lampu lalu lintas jalanan bawah
            c.birds_flock(w, 3, 0.20, 0.015, 1.0, 5.6, hsla(0.74, 0.35, if dark { 0.16 } else { 0.26 }, 0.52 * k), 3320);
            let heli_x = c.wrap_x(0.65, -0.026, 0.06);
            let heli_y = 0.15 + 0.005 * (secs * 1.3).sin();
            let hc = c.p(heli_x, heli_y);
            let h_col = hsla(0.72, 0.3, if dark { 0.14 } else { 0.26 }, 0.62 * k);
            ellipse(w, hc, 6.0, 2.6, h_col);
            let mut h_pb = PathBuilder::stroke(px(1.2));
            h_pb.move_to(point(hc.x + px(4.0), hc.y));
            h_pb.line_to(point(hc.x + px(13.0), hc.y - px(1.5)));
            h_pb.move_to(point(hc.x - px(8.0), hc.y - px(4.0)));
            h_pb.line_to(point(hc.x + px(8.0), hc.y - px(4.0)));
            if let Ok(path) = h_pb.build() {
                w.paint_path(path, h_col);
            }
            let h_blink = if (secs * 3.0).sin() > 0.2 { 1.0 } else { 0.2 };
            dot(w, point(hc.x, hc.y + px(2.5)), 1.8, hsla(0.0, 0.96, 0.62, 0.85 * h_blink * k));
            for i in 0..4u32 {
                let tx_r = c.wrap_x(rnd(i, 3330), 0.055 + rnd(i, 3331) * 0.02, 0.04);
                let tx_l = c.wrap_x(rnd(i, 3332), -(0.05 + rnd(i, 3333) * 0.02), 0.04);
                dot(w, c.p(tx_r, 0.985), 1.8, hsla(0.12, 0.95, 0.80, 0.72 * k));
                dot(w, c.p(tx_l, 0.990), 1.7, hsla(0.0, 0.95, 0.56, 0.72 * k));
            }
            c.rising(w, 18, 0.025, 0.035, 1.0, 1.8, hsla(0.08, 0.92, 0.72, 0.4 * k), 3310);
        }
        Scene::GothamNight => {
            // 4. Malam Kota Gotik (Batman)
            c.sky(w, hsla(0.65, 0.34, if dark { 0.14 } else { 0.42 }, if dark { 0.32 } else { 0.2 } * k), 0.75);
            // Awan badai kelabu-indigo tebal melintas mulus di bagian atas
            let storm = hsla(0.64, 0.24, if dark { 0.24 } else { 0.46 }, if dark { 0.46 } else { 0.26 } * k);
            for (fx, fy, rx, ry, spd) in [(0.14f32, 0.11f32, 0.16f32, 0.07f32, 0.0052f32), (0.45, 0.08, 0.2, 0.065, 0.0040), (0.8, 0.12, 0.19, 0.075, 0.0046)] {
                c.cloud_drift(w, fx, fy, spd, bw * rx, bh * ry, storm);
            }
            // Sorotan lampu sinyal bundar terang (Bat-Signal) di kanan atas
            let sw_x = 0.014 * (secs * 0.45).sin();
            let sw_y = 0.008 * (secs * 0.32).cos();
            let sig_c = c.p(0.83 + sw_x, 0.18 + sw_y);
            let sr = m * 0.074;
            let beam = hsla(0.14, 0.68, if dark { 0.84 } else { 0.62 }, if dark { 0.17 } else { 0.14 } * k);
            poly(
                w,
                &[c.p(0.95, 0.84), c.p(0.985, 0.84), point(sig_c.x + px(sr * 0.92), sig_c.y + px(sr * 0.32)), point(sig_c.x - px(sr * 0.92), sig_c.y - px(sr * 0.32))],
                agrad(200.0, beam, clear(beam)),
            );
            c.glow(w, sig_c, sr * 2.2, hsla(0.14, 0.65, 0.86, 0.32 * k));
            ellipse(w, sig_c, sr * 1.12, sr * 0.88, hsla(0.14, 0.65, if dark { 0.86 } else { 0.72 }, 0.38 * k));
            // Siluet sayap kelelawar simetris di dalam lingkaran sinyal
            let bat = hsla(0.65, 0.3, if dark { 0.1 } else { 0.26 }, 0.74 * k);
            let bx = |dx: f32, dy: f32| point(sig_c.x + px(dx * sr), sig_c.y + px(dy * sr));
            poly(
                w,
                &[
                    bx(0.0, -0.18), bx(0.08, -0.34), bx(0.14, -0.14), bx(0.32, -0.26), bx(0.76, -0.38),
                    bx(0.62, 0.02), bx(0.46, 0.16), bx(0.34, 0.08), bx(0.2, 0.22), bx(0.0, 0.38),
                    bx(-0.2, 0.22), bx(-0.34, 0.08), bx(-0.46, 0.16), bx(-0.62, 0.02), bx(-0.76, -0.38),
                    bx(-0.32, -0.26), bx(-0.14, -0.14), bx(-0.08, -0.34),
                ],
                bat,
            );
            // Gedung Art Deco gotik gelap menjulang runcing di tepi kiri & kanan
            let goth = hsla(0.65, 0.28, if dark { 0.15 } else { 0.36 }, if dark { 0.56 } else { 0.26 } * k);
            let spire = hsla(0.65, 0.22, if dark { 0.22 } else { 0.42 }, if dark { 0.6 } else { 0.28 } * k);
            let towers: [(f32, f32, f32); 6] = [
                (0.0, 0.075, 0.52), (0.068, 0.068, 0.64), (0.13, 0.065, 0.42),
                (0.805, 0.062, 0.44), (0.86, 0.072, 0.6), (0.928, 0.074, 0.5),
            ];
            for (i, (tx, tw, th)) in towers.into_iter().enumerate() {
                let top_y = 1.0 - th;
                w.paint_quad(fill(Bounds::new(c.p(tx, top_y), size(px(bw * tw), px(bh * th))), vgrad(goth, Hsla { a: goth.a * 1.25, ..goth })));
                // Tingkat Art Deco & puncak jarum katedral
                w.paint_quad(fill(Bounds::new(c.p(tx + tw * 0.18, top_y - 0.045), size(px(bw * tw * 0.64), px(bh * 0.045))), spire));
                poly(w, &[c.p(tx + tw * 0.25, top_y - 0.045), c.p(tx + tw * 0.5, top_y - 0.115), c.p(tx + tw * 0.75, top_y - 0.045)], spire);
                // Ornamen gargoyle lancip kecil di bahu menara utama
                if i == 1 {
                    poly(w, &[c.p(tx + tw, top_y + 0.03), c.p(tx + tw + 0.022, top_y + 0.018), c.p(tx + tw + 0.012, top_y + 0.045), c.p(tx + tw, top_y + 0.045)], spire);
                } else if i == 4 {
                    poly(w, &[c.p(tx, top_y + 0.03), c.p(tx - 0.022, top_y + 0.018), c.p(tx - 0.012, top_y + 0.045), c.p(tx, top_y + 0.045)], spire);
                }
                // Jendela vertikal tipis bercahaya amber pucat
                let win_c = hsla(0.13, 0.7, 0.72, 0.36 * k);
                for r in 0..5 {
                    if (r + i) % 2 == 0 {
                        w.paint_quad(fill(Bounds::new(c.p(tx + tw * 0.36, top_y + 0.04 + r as f32 * 0.065), size(px(3.0), px(12.0))), win_c));
                    }
                }
            }
            c.rain(w, 8500.0, 0.032, 0.16, 0.58, hsla(0.6, 0.25, if dark { 0.82 } else { 0.42 }, 0.28 * k), 3400);
            c.birds_flock(w, 2, 0.21, 0.018, -1.0, 8.0, hsla(0.65, 0.30, if dark { 0.10 } else { 0.24 }, 0.64 * k), 3415);
            c.mist_band(w, 0.86, 0.012, 0.15, 0.22, hsla(0.62, 0.2, if dark { 0.55 } else { 0.72 }, 0.22 * k), 0.7);
        }
        Scene::HogwartsHall => {
            // 5. Kastil Sihir (Hogwarts)
            c.sky(w, hsla(0.69, 0.58, if dark { 0.16 } else { 0.46 }, if dark { 0.32 } else { 0.2 } * k), 0.82);
            c.stars_rich(w, 72, 0.62, 0.65, 3500);
            c.moon_detailed(
                w,
                0.88,
                0.13,
                m * 0.042,
                hsla(0.13, 0.38, if dark { 0.92 } else { 0.76 }, 0.72 * k),
                hsla(0.13, 0.25, if dark { 0.75 } else { 0.6 }, 0.32 * k),
            );
            // Siluet kastil sihir bermenara kerucut & arch_window hangat di kiri & kanan bawah
            let cast = hsla(0.7, 0.34, if dark { 0.16 } else { 0.36 }, if dark { 0.56 } else { 0.26 } * k);
            let roof = hsla(0.68, 0.38, if dark { 0.24 } else { 0.44 }, if dark { 0.62 } else { 0.3 } * k);
            let win_t = hsla(0.11, 0.92, 0.72, 0.56 * k);
            let win_b = hsla(0.08, 0.88, 0.54, 0.42 * k);
            let frame = hsla(0.7, 0.25, if dark { 0.12 } else { 0.3 }, 0.6 * k);
            c.mountain_ridge(w, &[(0.0, 0.82), (0.14, 0.85), (0.24, 1.0)], cast, clear(cast));
            c.mountain_ridge(w, &[(0.76, 1.0), (0.86, 0.84), (1.0, 0.8)], cast, clear(cast));
            let turrets: [(f32, f32, f32, f32); 6] = [
                (0.015, 0.055, 0.46, 0.11), (0.065, 0.068, 0.58, 0.13), (0.13, 0.052, 0.38, 0.09),
                (0.815, 0.052, 0.4, 0.09), (0.865, 0.072, 0.56, 0.14), (0.935, 0.055, 0.44, 0.1),
            ];
            for (tx, tw, th, rh) in turrets {
                let top_y = 1.0 - th;
                w.paint_quad(fill(Bounds::new(c.p(tx, top_y), size(px(bw * tw), px(bh * th))), cast));
                poly(w, &[c.p(tx - 0.008, top_y), c.p(tx + tw * 0.5, top_y - rh), c.p(tx + tw + 0.008, top_y)], roof);
                c.arch_window(w, tx + tw * 0.24, top_y + 0.05, tw * 0.52, 0.09, win_t, win_b, frame);
            }
            // 18 lilin melayang menyala hangat di sepertiga atas & kedua tepi
            let candle_pos: [(f32, f32); 18] = [
                (0.04, 0.12), (0.09, 0.24), (0.14, 0.14), (0.18, 0.32), (0.06, 0.42), (0.16, 0.48),
                (0.28, 0.09), (0.37, 0.15), (0.48, 0.08), (0.58, 0.14), (0.68, 0.1), (0.76, 0.16),
                (0.82, 0.26), (0.87, 0.38), (0.93, 0.28), (0.81, 0.46), (0.94, 0.44), (0.91, 0.54),
            ];
            let wax = hsla(0.11, 0.35, if dark { 0.9 } else { 0.82 }, 0.68 * k);
            for (i, (cx, cy)) in candle_pos.into_iter().enumerate() {
                let bob = 0.011 * (secs * (0.9 + rnd(i as u32, 3521) * 0.6) + i as f32 * 1.4).sin();
                let flk = 0.78 + 0.22 * (secs * 5.2 + i as f32 * 2.7).sin();
                let pt = c.p(cx, cy + bob);
                let ch = 13.0 + rnd(i as u32, 3522) * 8.0;
                w.paint_quad(fill(Bounds::new(point(pt.x - px(2.2), pt.y), size(px(4.4), px(ch))), wax).corner_radii(px(1.5)));
                let flame_pt = point(pt.x, pt.y - px(4.5));
                c.glow(w, flame_pt, 15.0 * flk, hsla(0.11, 0.95, 0.68, 0.34 * flk * k));
                ellipse(w, flame_pt, 2.2 * flk, 4.4 * flk, hsla(0.12, 0.96, 0.78, 0.85 * flk * k));
                dot(w, point(pt.x, pt.y - px(3.0)), 1.3, hsla(0.14, 0.9, 0.95, 0.9 * k));
            }
            // Burung hantu putih membawa surat kecil di sepertiga atas
            let owl_x = (0.12 + secs * 0.022) % 1.16 - 0.08;
            let owl_y = 0.17 + 0.018 * (secs * 1.1).sin();
            let owl_c = c.p(owl_x, owl_y);
            let flap = 0.35 + 0.45 * (secs * 4.2).sin();
            let owl_col = hsla(0.12, 0.15, if dark { 0.94 } else { 0.38 }, 0.72 * k);
            c.bird(w, owl_x, owl_y, 12.0, flap, owl_col);
            ellipse(w, point(owl_c.x, owl_c.y + px(2.0)), 4.5, 3.0, owl_col);
            w.paint_quad(fill(Bounds::new(point(owl_c.x - px(4.0), owl_c.y + px(5.5)), size(px(8.0), px(5.5))), hsla(0.12, 0.4, 0.92, 0.76 * k)).corner_radii(px(1.0)));
            dot(w, point(owl_c.x, owl_c.y + px(8.2)), 1.2, hsla(0.99, 0.85, 0.55, 0.85 * k));
            c.rising(w, 18, 0.025, 0.035, 1.0, 1.8, hsla(0.13, 0.92, 0.76, 0.48 * k), 3540);
        }
        Scene::StarWarsTatooine => {
            // 6. Gurun Dua Matahari (Tatooine)
            let top = hsla(0.08, 0.65, if dark { 0.24 } else { 0.66 }, if dark { 0.28 } else { 0.19 } * k);
            let horizon = hsla(0.06, 0.88, if dark { 0.46 } else { 0.68 }, if dark { 0.3 } else { 0.21 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.0), size(px(bw), px(bh * 0.76))), vgrad(top, horizon)));
            // DUA MATAHARI kembar ikonik di langit kanan atas
            let sun1 = hsla(0.11, 0.96, if dark { 0.7 } else { 0.62 }, 0.72 * k);
            let sun2 = hsla(0.03, 0.86, if dark { 0.64 } else { 0.58 }, 0.66 * k);
            c.sun_orb(w, 0.835, 0.175, m * 0.056, sun1);
            c.sun_orb(w, 0.915, 0.25, m * 0.035, sun2);
            // Siluet pesawat kecil melintas jauh di langit atas
            let ship_x = 1.08 - (secs * 0.018) % 1.16;
            let ship_y = 0.12 + 0.008 * (secs * 0.8).sin();
            let sc = c.p(ship_x, ship_y);
            let sc_col = hsla(0.05, 0.3, if dark { 0.2 } else { 0.36 }, 0.58 * k);
            poly(w, &[point(sc.x - px(9.0), sc.y), point(sc.x + px(7.0), sc.y - px(2.5)), point(sc.x + px(4.0), sc.y), point(sc.x + px(7.0), sc.y + px(2.5))], sc_col);
            let mut tr = PathBuilder::stroke(px(1.0));
            tr.move_to(point(sc.x + px(9.0), sc.y));
            tr.line_to(point(sc.x + px(38.0), sc.y));
            if let Ok(path) = tr.build() {
                w.paint_path(path, hsla(0.1, 0.6, 0.88, 0.25 * k));
            }
            // 3 lapis bukit pasir gurun bergelombang
            let d1 = hsla(0.07, 0.55, if dark { 0.36 } else { 0.62 }, if dark { 0.32 } else { 0.2 } * k);
            let d2 = hsla(0.08, 0.62, if dark { 0.3 } else { 0.56 }, if dark { 0.42 } else { 0.24 } * k);
            let d3 = hsla(0.07, 0.6, if dark { 0.22 } else { 0.48 }, if dark { 0.52 } else { 0.28 } * k);
            c.mountain_ridge(w, &[(0.0, 0.77), (0.18, 0.73), (0.38, 0.78), (0.62, 0.74), (0.82, 0.7), (1.0, 0.75)], d1, clear(d1));
            c.mountain_ridge(w, &[(0.0, 0.82), (0.14, 0.79), (0.35, 0.86), (0.66, 0.85), (0.88, 0.78), (1.0, 0.82)], d2, clear(d2));
            c.mountain_ridge(w, &[(0.0, 0.88), (0.22, 0.91), (0.5, 0.93), (0.78, 0.89), (1.0, 0.86)], d3, Hsla { a: d3.a * 0.7, ..d3 });
            // Kubah rumah gurun (iglo pasir) & 2 tiang moisture vaporator di kiri bawah
            let dome_c = c.p(0.115, 0.885);
            let sand_h = hsla(0.09, 0.48, if dark { 0.54 } else { 0.64 }, 0.62 * k);
            let sand_s = hsla(0.07, 0.45, if dark { 0.32 } else { 0.44 }, 0.64 * k);
            ellipse(w, dome_c, m * 0.068, m * 0.048, hgrad(sand_h, sand_s));
            w.paint_quad(fill(Bounds::new(point(dome_c.x - px(m * 0.068), dome_c.y), size(px(m * 0.136), px(m * 0.032))), sand_s));
            w.paint_quad(fill(Bounds::new(point(dome_c.x - px(m * 0.018), dome_c.y - px(m * 0.01)), size(px(m * 0.032), px(m * 0.036))), hsla(0.06, 0.4, 0.14, 0.68 * k)).corner_radii(px(3.0)));
            // Moisture vaporators
            for (vx, vh) in [(0.045f32, 0.2f32), (0.195, 0.15)] {
                let base_y = 0.92;
                let top_y = base_y - vh;
                let mut vp = PathBuilder::stroke(px(2.4));
                vp.move_to(c.p(vx, base_y));
                vp.line_to(c.p(vx, top_y));
                vp.move_to(c.p(vx - 0.012, top_y + 0.025));
                vp.line_to(c.p(vx + 0.012, top_y + 0.025));
                vp.move_to(c.p(vx - 0.009, top_y + 0.055));
                vp.line_to(c.p(vx + 0.009, top_y + 0.055));
                if let Ok(path) = vp.build() {
                    w.paint_path(path, sand_s);
                }
                dot(w, c.p(vx, top_y), 2.2, sun1);
            }
            // Debu pasir halus tertiup angin mendatar
            let dust = hsla(0.1, 0.62, 0.78, 0.3 * k);
            for i in 0..22u32 {
                let fx = (rnd(i, 3601) + secs * (0.045 + rnd(i, 3602) * 0.04)) % 1.04 - 0.02;
                let fy = 0.78 + rnd(i, 3603) * 0.2;
                ellipse(w, c.p(fx, fy), 5.0 + rnd(i, 3604) * 8.0, 1.1, dust);
            }
        }
        Scene::JurassicValley => {
            // 7. Lembah Dinosaurus (Jurassic)
            c.sky(w, hsla(0.46, 0.45, if dark { 0.22 } else { 0.62 }, if dark { 0.28 } else { 0.19 } * k), 0.72);
            c.rays(w, 0.18, 3, 0.26, hsla(0.14, 0.75, 0.85, 0.07 * k));
            let cld = hsla(0.42, 0.22, if dark { 0.62 } else { 0.92 }, if dark { 0.26 } else { 0.22 } * k);
            c.cloud_drift(w, 0.18, 0.12, 0.0038, bw * 0.13, bh * 0.055, cld);
            c.cloud_drift(w, 0.78, 0.14, 0.0032, bw * 0.15, bh * 0.06, cld);
            // Tebing batu di kanan berair terjun tipis
            let cliff = hsla(0.36, 0.24, if dark { 0.22 } else { 0.4 }, if dark { 0.52 } else { 0.25 } * k);
            c.mountain_ridge(w, &[(0.76, 1.0), (0.81, 0.62), (0.87, 0.46), (0.94, 0.43), (1.0, 0.42)], cliff, Hsla { a: cliff.a * 0.7, ..cliff });
            let wf = hsla(0.53, 0.55, if dark { 0.78 } else { 0.92 }, 0.38 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.915, 0.45), size(px(bw * 0.018), px(bh * 0.45))), vgrad(wf, clear(wf))));
            c.glow_ellipse(w, c.p(0.924, 0.9), bw * 0.045, bh * 0.03, hsla(0.52, 0.4, 0.92, 0.34 * k));
            // Siluet dinosaurus berleher panjang (Brachiosaurus) di tepi kanan bawah mengangguk pelan
            let nod = 0.012 * (secs * 0.85).sin();
            let dino = hsla(0.35, 0.28, if dark { 0.16 } else { 0.32 }, if dark { 0.64 } else { 0.34 } * k);
            poly(
                w,
                &[
                    c.p(0.84, 0.94), c.p(0.85, 0.82), c.p(0.89, 0.81), c.p(0.92, 0.86), c.p(0.97, 0.92),
                    c.p(0.92, 0.9), c.p(0.91, 0.97), c.p(0.895, 0.97), c.p(0.895, 0.89), c.p(0.865, 0.89),
                    c.p(0.865, 0.97), c.p(0.848, 0.97),
                ],
                dino,
            );
            let neck_top = c.p(0.805, 0.645 + nod);
            let mut neck = PathBuilder::stroke(px((m * 0.02).clamp(6.0, 12.0)));
            neck.move_to(c.p(0.856, 0.83));
            neck.curve_to(neck_top, c.p(0.835, 0.73));
            if let Ok(path) = neck.build() {
                w.paint_path(path, dino);
            }
            rot_ellipse(w, point(neck_top.x - px(7.0), neck_top.y + px(1.5)), 11.0, 5.5, 0.18 + nod * 3.0, dino);
            // Gerbang kayu purba besar dengan 2 obor menyala di tepi kiri bawah
            let gate = hsla(0.08, 0.35, if dark { 0.24 } else { 0.36 }, 0.6 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.035, 0.62), size(px(bw * 0.024), px(bh * 0.36))), gate).corner_radii(px(2.0)));
            w.paint_quad(fill(Bounds::new(c.p(0.155, 0.62), size(px(bw * 0.024), px(bh * 0.36))), gate).corner_radii(px(2.0)));
            poly(w, &[c.p(0.02, 0.63), c.p(0.06, 0.56), c.p(0.155, 0.56), c.p(0.195, 0.63), c.p(0.17, 0.65), c.p(0.045, 0.65)], gate);
            for (idx, tx) in [0.047f32, 0.167].into_iter().enumerate() {
                let flk = 0.8 + 0.2 * (secs * 6.0 + idx as f32 * 2.5).sin();
                let fp = c.p(tx, 0.605);
                c.glow(w, fp, 18.0 * flk, hsla(0.08, 0.95, 0.62, 0.42 * flk * k));
                ellipse(w, point(fp.x, fp.y - px(4.0)), 3.6 * flk, 7.0 * flk, hsla(0.11, 0.96, 0.74, 0.82 * k));
            }
            // Pohon palem purba & pakis raksasa di kiri & kanan
            let palm_t = hsla(0.08, 0.3, if dark { 0.28 } else { 0.34 }, 0.48 * k);
            let palm_f = hsla(0.35, 0.48, if dark { 0.34 } else { 0.36 }, 0.5 * k);
            c.palm(w, 0.02, 0.04, 0.46, palm_t, palm_f);
            c.fern(w, 0.0, 0.98, 1.0, 0.14, palm_f, 0.4);
            c.fern(w, 0.19, 0.99, 1.0, 0.11, hsla(0.37, 0.5, if dark { 0.38 } else { 0.38 }, 0.46 * k), 1.8);
            c.fern(w, 1.0, 0.98, -1.0, 0.15, palm_f, 2.7);
            // 2 siluet pterosaurus bersayap lebar melayang di sepertiga atas
            for (i, (bx, by, sz)) in [(0.26f32, 0.12f32, 14.0f32), (0.64, 0.17, 11.0)].into_iter().enumerate() {
                let px_f = (bx + secs * (0.015 + i as f32 * 0.005)) % 1.12 - 0.06;
                let py_f = by + 0.012 * (secs * 1.1 + i as f32 * 2.0).sin();
                let flap = 0.25 + 0.32 * (secs * 2.8 + i as f32).sin();
                c.bird(w, px_f, py_f, sz, flap, hsla(0.38, 0.25, if dark { 0.22 } else { 0.32 }, 0.58 * k));
            }
            c.mist_band(w, 0.82, 0.015, 0.15, 0.18, hsla(0.42, 0.25, if dark { 0.72 } else { 0.92 }, 0.2 * k), 1.1);
        }
        Scene::ToyBedroom => {
            // 8. Kamar Awan Mainan (Toy Story)
            let wp_t = hsla(0.56, 0.76, if dark { 0.28 } else { 0.64 }, if dark { 0.24 } else { 0.17 } * k);
            let wp_b = hsla(0.55, 0.7, if dark { 0.2 } else { 0.58 }, if dark { 0.22 } else { 0.15 } * k);
            w.paint_quad(fill(c.b, vgrad(wp_t, wp_b)));
            // Pola wallpaper awan putih empuk tersusun bergantian rapi (fokus atas & tepi, tengah sangat tenang!)
            let cld = hsla(0.56, 0.15, if dark { 0.9 } else { 0.99 }, if dark { 0.28 } else { 0.34 } * k);
            let rows: [(f32, &[f32]); 4] = [
                (0.09, &[0.08, 0.29, 0.5, 0.71, 0.92]),
                (0.24, &[0.17, 0.83]),
                (0.45, &[0.08, 0.92]),
                (0.66, &[0.16, 0.84]),
            ];
            for (fy, xs) in rows {
                for &fx in xs {
                    c.fluffy_cloud(w, fx, fy, bw * 0.068, bh * 0.036, cld);
                }
            }
            // Bintang glow-in-the-dark kuning-hijau di sudut kiri & kanan atas
            let glow_st = hsla(0.22, 0.92, if dark { 0.72 } else { 0.56 }, 0.58 * k);
            for (i, (sx, sy, sr)) in [(0.05f32, 0.17f32, 9.0f32), (0.14, 0.05, 7.0), (0.86, 0.06, 8.5), (0.95, 0.18, 6.5)].into_iter().enumerate() {
                let tw = 0.75 + 0.25 * (secs * 1.1 + i as f32 * 1.7).sin();
                let pt = c.p(sx, sy);
                c.glow(w, pt, sr * 2.2, Hsla { a: 0.26 * tw * k, ..glow_st });
                star_poly(w, pt, sr, sr * 0.44, 5, -PI * 0.5 + i as f32 * 0.3, Hsla { a: glow_st.a * tw, ..glow_st });
            }
            // Pesawat kertas meluncur pelan di sepertiga atas
            let pp_x = (0.1 + secs * 0.032) % 1.14 - 0.07;
            let pp_y = 0.16 + 0.022 * (secs * 1.2).sin();
            let pp = c.p(pp_x, pp_y);
            let paper = hsla(0.56, 0.12, if dark { 0.94 } else { 0.98 }, 0.72 * k);
            let paper_s = hsla(0.58, 0.2, if dark { 0.7 } else { 0.76 }, 0.65 * k);
            poly(w, &[point(pp.x - px(16.0), pp.y - px(5.0)), point(pp.x + px(14.0), pp.y + px(1.0)), point(pp.x - px(12.0), pp.y + px(3.0))], paper);
            poly(w, &[point(pp.x - px(12.0), pp.y + px(3.0)), point(pp.x + px(14.0), pp.y + px(1.0)), point(pp.x - px(9.0), pp.y + px(8.0))], paper_s);
            // Lis papan kayu lantai di bawah
            let wood = hsla(0.08, 0.42, if dark { 0.32 } else { 0.54 }, if dark { 0.46 } else { 0.26 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.935), size(px(bw), px(bh * 0.065))), vgrad(Hsla { l: (wood.l * 1.12).min(0.85), ..wood }, wood)));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.933), size(px(bw), px(2.0))), hsla(0.08, 0.35, if dark { 0.5 } else { 0.42 }, 0.4 * k)));
            // 3 balok kayu mainan warna-warni bertumpuk di kiri bawah
            let blocks: [(f32, f32, f32, f32); 3] = [
                (0.035, 0.855, 0.055, 0.99),
                (0.095, 0.855, 0.055, 0.58),
                (0.064, 0.778, 0.055, 0.13),
            ];
            for (bx, by, bs, hue) in blocks {
                let b_col = hsla(hue, 0.78, if dark { 0.54 } else { 0.56 }, 0.58 * k);
                let rim = hsla(0.09, 0.55, if dark { 0.74 } else { 0.78 }, 0.65 * k);
                let bb = Bounds::new(c.p(bx, by), size(px(bw * bs), px(bh * 0.078)));
                w.paint_quad(fill(bb, b_col).corner_radii(px(3.5)).border_widths(px(2.4)).border_color(rim));
                dot(w, c.p(bx + bs * 0.5, by + 0.039), m * 0.011, hsla(0.0, 0.0, 1.0, 0.45 * k));
            }
            // Roket mainan merah-putih di kanan bawah
            let rx = 0.895;
            let ry = 0.84;
            let r_red = hsla(0.99, 0.82, if dark { 0.54 } else { 0.54 }, 0.62 * k);
            let r_wht = hsla(0.56, 0.12, if dark { 0.88 } else { 0.94 }, 0.62 * k);
            poly(w, &[c.p(rx - 0.025, ry + 0.03), c.p(rx - 0.048, ry + 0.095), c.p(rx - 0.02, ry + 0.078)], r_red);
            poly(w, &[c.p(rx + 0.025, ry + 0.03), c.p(rx + 0.048, ry + 0.095), c.p(rx + 0.02, ry + 0.078)], r_red);
            ellipse(w, c.p(rx, ry), m * 0.034, m * 0.078, r_wht);
            poly(w, &[c.p(rx - 0.024, ry - 0.05), c.p(rx, ry - 0.115), c.p(rx + 0.024, ry - 0.05)], r_red);
            dot(w, c.p(rx, ry - 0.01), m * 0.015, hsla(0.55, 0.72, 0.66, 0.68 * k));
            arc_stroke(w, c.p(rx, ry - 0.01), m * 0.015, m * 0.015, 0.0, TAU, 0.0, 2.0, r_red);
        }
        Scene::UpBalloons => {
            // 9. Rumah Balon Terbang (Up)
            c.sky(w, hsla(0.56, 0.74, if dark { 0.28 } else { 0.62 }, if dark { 0.28 } else { 0.19 } * k), 0.78);
            // Awan putih empuk berlapis di bagian atas & bawah
            let cld = hsla(0.56, 0.14, if dark { 0.86 } else { 0.99 }, if dark { 0.3 } else { 0.34 } * k);
            for (fx, fy, rx, ry, spd) in [
                (0.14f32, 0.14f32, 0.13f32, 0.055f32, 0.005f32),
                (0.52, 0.09, 0.15, 0.05, 0.004),
                (0.12, 0.88, 0.18, 0.075, 0.006),
                (0.84, 0.9, 0.2, 0.08, 0.005),
            ] {
                let x = (fx + secs * spd).rem_euclid(1.24) - 0.12;
                c.fluffy_cloud(w, x, fy, bw * rx, bh * ry, cld);
            }
            // Sudut kanan atas: gugusan 22 balon ceria + tali tipis + siluet rumah kayu mungil mengayun!
            let bob = 0.016 * (secs * 0.75).sin();
            let sway = 0.006 * (secs * 0.55).cos();
            let cluster_x = 0.86 + sway;
            let cluster_y = 0.21 + bob;
            let house_x = cluster_x - sway * 0.4;
            let house_y = cluster_y + 0.22;
            let anchor = c.p(house_x, house_y - 0.025);
            let mut strings = PathBuilder::stroke(px(0.9));
            let b_positions: [(f32, f32, f32, f32); 22] = [
                (-0.048, -0.04, 10.5, 0.01), (-0.024, -0.068, 11.5, 0.12), (0.002, -0.078, 12.0, 0.55),
                (0.028, -0.066, 11.0, 0.85), (0.052, -0.038, 10.5, 0.36), (-0.062, -0.008, 10.0, 0.62),
                (-0.036, -0.025, 11.5, 0.94), (-0.01, -0.038, 12.0, 0.15), (0.016, -0.036, 11.5, 0.48),
                (0.042, -0.022, 11.0, 0.06), (0.064, -0.004, 9.5, 0.76), (-0.052, 0.022, 10.0, 0.28),
                (-0.026, 0.012, 11.0, 0.02), (0.0, 0.006, 12.0, 0.88), (0.026, 0.014, 11.0, 0.18),
                (0.05, 0.026, 9.5, 0.58), (-0.034, 0.046, 9.5, 0.72), (-0.012, 0.042, 10.5, 0.38),
                (0.014, 0.044, 10.0, 0.08), (0.034, 0.048, 9.0, 0.92), (-0.018, 0.068, 8.5, 0.52),
                (0.016, 0.07, 8.5, 0.14),
            ];
            for (dx, dy, _, _) in b_positions {
                strings.move_to(anchor);
                strings.line_to(c.p(cluster_x + dx, cluster_y + dy));
            }
            if let Ok(path) = strings.build() {
                w.paint_path(path, hsla(0.0, 0.0, if dark { 0.82 } else { 0.38 }, 0.34 * k));
            }
            for (idx, (dx, dy, rad, hue)) in b_positions.into_iter().enumerate() {
                let jitter = 0.0025 * (secs * 1.4 + idx as f32).sin();
                let bp = c.p(cluster_x + dx + jitter, cluster_y + dy);
                let col = hsla(hue, 0.84, if dark { 0.6 } else { 0.58 }, 0.66 * k);
                ellipse(w, bp, rad * 0.88, rad * 1.06, vgrad(Hsla { l: (col.l * 1.15).min(0.92), ..col }, col));
                dot(w, point(bp.x - px(rad * 0.28), bp.y - px(rad * 0.32)), rad * 0.22, hsla(0.0, 0.0, 1.0, 0.4 * k));
            }
            // Rumah kayu mungil beratap miring & cerobong asap
            let h_wall = hsla(0.13, 0.65, if dark { 0.56 } else { 0.58 }, 0.68 * k);
            let h_roof = hsla(0.98, 0.52, if dark { 0.42 } else { 0.44 }, 0.72 * k);
            w.paint_quad(fill(Bounds::new(c.p(house_x + 0.012, house_y - 0.048), size(px(bw * 0.009), px(bh * 0.03))), hsla(0.04, 0.45, 0.42, 0.7 * k)));
            w.paint_quad(fill(Bounds::new(c.p(house_x - 0.032, house_y), size(px(bw * 0.064), px(bh * 0.056))), h_wall).corner_radii(px(1.5)));
            poly(w, &[c.p(house_x - 0.04, house_y + 0.004), c.p(house_x - 0.006, house_y - 0.038), c.p(house_x + 0.04, house_y + 0.004)], h_roof);
            w.paint_quad(fill(Bounds::new(c.p(house_x - 0.02, house_y + 0.016), size(px(bw * 0.014), px(bh * 0.022))), hsla(0.12, 0.92, 0.76, 0.75 * k)));
            w.paint_quad(fill(Bounds::new(c.p(house_x + 0.006, house_y + 0.016), size(px(bw * 0.014), px(bh * 0.022))), hsla(0.12, 0.92, 0.76, 0.75 * k)));
            // 3 balon lepas di tepi kiri & 3 burung tropis melintas
            let str_c = hsla(0.0, 0.0, if dark { 0.75 } else { 0.4 }, 0.35 * k);
            for (i, (bx, by, hue)) in [(0.06f32, 0.55f32, 0.96f32), (0.12, 0.4, 0.14), (0.16, 0.68, 0.52)].into_iter().enumerate() {
                let y = (by + 0.18 - secs * (0.012 + i as f32 * 0.004)).rem_euclid(1.36) - 0.18;
                c.balloon(w, bx + 0.008 * (secs + i as f32).sin(), y, 9.0, 11.5, hsla(hue, 0.85, 0.62, 0.55 * k), str_c);
            }
            for i in 0..3u32 {
                let bx = (0.18 + i as f32 * 0.09 + secs * 0.025) % 1.1 - 0.05;
                let by = 0.15 + i as f32 * 0.03 + 0.01 * (secs * 1.4 + i as f32).sin();
                c.bird(w, bx, by, 8.0, 0.35 + 0.3 * (secs * 4.0 + i as f32).sin(), hsla(0.08 + i as f32 * 0.3, 0.72, if dark { 0.76 } else { 0.42 }, 0.58 * k));
            }
        }
        Scene::PirateCove => {
            // 10. Teluk Bajak Laut
            c.sky(w, hsla(0.62, 0.52, if dark { 0.14 } else { 0.44 }, if dark { 0.34 } else { 0.2 } * k), 0.76);
            c.stars_rich(w, 60, 0.52, 0.55, 3700);
            c.shooting_star(w, 12.5, hsla(0.14, 0.45, if dark { 0.94 } else { 0.62 }, 0.72 * k), 3705);
            c.moon_detailed(
                w,
                0.86,
                0.15,
                m * 0.048,
                hsla(0.14, 0.3, if dark { 0.92 } else { 0.78 }, 0.72 * k),
                hsla(0.14, 0.2, if dark { 0.74 } else { 0.62 }, 0.32 * k),
            );
            let p_cld = hsla(0.62, 0.28, if dark { 0.34 } else { 0.56 }, if dark { 0.26 } else { 0.18 } * k);
            c.cloud_drift(w, 0.22, 0.14, 0.0042, bw * 0.12, bh * 0.032, p_cld);
            c.cloud_drift(w, 0.68, 0.17, 0.0034, bw * 0.11, bh * 0.028, p_cld);
            c.birds_flock(w, 3, 0.19, 0.015, -1.0, 6.2, hsla(0.62, 0.25, if dark { 0.14 } else { 0.24 }, 0.55 * k), 3718);
            // Tebing karang curam kiri membentuk siluet gua tengkorak samar + kilau peti harta emas
            let rock = hsla(0.62, 0.24, if dark { 0.16 } else { 0.34 }, if dark { 0.6 } else { 0.28 } * k);
            let rock_d = hsla(0.62, 0.28, if dark { 0.09 } else { 0.22 }, if dark { 0.72 } else { 0.36 } * k);
            poly(
                w,
                &[c.p(0.0, 1.0), c.p(0.0, 0.42), c.p(0.06, 0.36), c.p(0.14, 0.38), c.p(0.2, 0.48), c.p(0.21, 0.64), c.p(0.17, 0.74), c.p(0.19, 0.88), c.p(0.23, 1.0)],
                vgrad(rock, rock_d),
            );
            // Rongga mata, hidung & mulut gua tengkorak
            ellipse(w, c.p(0.075, 0.54), m * 0.025, m * 0.022, rock_d);
            ellipse(w, c.p(0.145, 0.54), m * 0.024, m * 0.022, rock_d);
            poly(w, &[c.p(0.11, 0.58), c.p(0.098, 0.635), c.p(0.122, 0.635)], rock_d);
            ellipse(w, c.p(0.11, 0.79), m * 0.048, m * 0.068, rock_d);
            // Kilau peti harta emas di dasar gua
            let gold = hsla(0.12, 0.95, 0.64, (0.55 + 0.15 * (secs * 1.8).sin()) * k);
            c.glow(w, c.p(0.11, 0.84), m * 0.065, Hsla { a: 0.32 * k, ..gold });
            w.paint_quad(fill(Bounds::new(c.p(0.088, 0.835), size(px(bw * 0.044), px(bh * 0.03))), hsla(0.07, 0.52, 0.32, 0.72 * k)).corner_radii(px(2.0)));
            w.paint_quad(fill(Bounds::new(c.p(0.092, 0.832), size(px(bw * 0.036), px(4.0))), gold));
            for j in 0..4 {
                dot(w, c.p(0.096 + j as f32 * 0.009, 0.831), 2.0, gold);
            }
            // Kapal layar bajak laut bertiang 3 mengayun pelan di kanan bawah
            let rock_y = 0.009 * (secs * 1.25).sin();
            let sx = 0.855;
            let sy = 0.79 + rock_y;
            let hull = hsla(0.07, 0.38, if dark { 0.2 } else { 0.3 }, 0.68 * k);
            let sail = hsla(0.1, 0.24, if dark { 0.82 } else { 0.76 }, 0.44 * k);
            // 3 tiang layar + layar terkembang
            let masts: [(f32, f32, f32); 3] = [(sx - 0.048, 0.13, 0.026), (sx, 0.185, 0.036), (sx + 0.046, 0.145, 0.028)];
            let mut mast_pb = PathBuilder::stroke(px(2.0));
            for (mx, mh, sw) in masts {
                mast_pb.move_to(c.p(mx, sy));
                mast_pb.line_to(c.p(mx, sy - mh));
                let billow = 0.011 + 0.003 * (secs * 1.5 + mx * 12.0).sin();
                poly(
                    w,
                    &[c.p(mx - sw, sy - mh * 0.84), c.p(mx + sw, sy - mh * 0.84), c.p(mx + sw + billow, sy - mh * 0.48), c.p(mx + sw * 0.85, sy - mh * 0.2), c.p(mx - sw * 0.85, sy - mh * 0.2), c.p(mx - sw + billow * 0.6, sy - mh * 0.48)],
                    vgrad(sail, Hsla { a: sail.a * 0.65, ..sail }),
                );
            }
            if let Ok(path) = mast_pb.build() {
                w.paint_path(path, hull);
            }
            // Bendera bajak laut di puncak tiang tengah
            poly(w, &[c.p(sx, sy - 0.185), c.p(sx + 0.026, sy - 0.178 + 0.004 * (secs * 3.0).sin()), c.p(sx + 0.022, sy - 0.164), c.p(sx, sy - 0.166)], rock_d);
            // Lambung kapal + lentera emas di buritan
            poly(w, &[c.p(sx - 0.092, sy - 0.018), c.p(sx + 0.075, sy - 0.022), c.p(sx + 0.088, sy - 0.048), c.p(sx + 0.094, sy + 0.025), c.p(sx + 0.068, sy + 0.052), c.p(sx - 0.068, sy + 0.052)], hull);
            let lant = c.p(sx + 0.086, sy - 0.036);
            c.glow(w, lant, 14.0, hsla(0.11, 0.95, 0.68, 0.45 * k));
            dot(w, lant, 2.5, gold);
            // Ombak malam & kilau pantulan
            c.wave(w, 0.84, 0.012, 11.0, 0.7, 0.0, hsla(0.58, 0.45, if dark { 0.22 } else { 0.42 }, if dark { 0.42 } else { 0.24 } * k));
            c.wave(w, 0.89, 0.014, 9.0, -0.55, 2.0, hsla(0.6, 0.48, if dark { 0.16 } else { 0.36 }, if dark { 0.5 } else { 0.26 } * k));
            c.water_shimmer(w, 0.86, 0.85, 0.98, 0.055, 9, hsla(0.14, 0.45, 0.88, 0.36 * k), 3710);
            c.mist_band(w, 0.74, 0.014, 0.12, 0.2, hsla(0.58, 0.25, if dark { 0.65 } else { 0.85 }, 0.18 * k), 0.4);
        }
        Scene::CandyKingdom => {
            // 11. Kerajaan Permen
            let top = hsla(0.88, 0.68, if dark { 0.28 } else { 0.78 }, if dark { 0.26 } else { 0.2 } * k);
            let mid = hsla(0.76, 0.56, if dark { 0.26 } else { 0.8 }, if dark { 0.22 } else { 0.16 } * k);
            let bot = hsla(0.54, 0.62, if dark { 0.24 } else { 0.78 }, if dark { 0.2 } else { 0.15 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.0), size(px(bw), px(bh * 0.5))), vgrad(top, mid)));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.5), size(px(bw), px(bh * 0.5))), vgrad(mid, bot)));
            // Awan marshmallow pink & putih empuk melintas halus di atas
            c.cloud_drift(w, 0.16, 0.12, 0.0042, bw * 0.12, bh * 0.05, hsla(0.94, 0.65, if dark { 0.76 } else { 0.94 }, 0.34 * k));
            c.cloud_drift(w, 0.52, 0.08, 0.0034, bw * 0.14, bh * 0.048, hsla(0.0, 0.0, if dark { 0.88 } else { 0.99 }, 0.28 * k));
            c.cloud_drift(w, 0.84, 0.13, 0.0038, bw * 0.13, bh * 0.052, hsla(0.84, 0.58, if dark { 0.74 } else { 0.93 }, 0.32 * k));
            for (idx, (off, fy, spd, hue)) in [(0.14f32, 0.21f32, 0.018f32, 0.94f32), (0.76, 0.18, -0.016, 0.51)].into_iter().enumerate() {
                let bfx = c.wrap_x(off, spd, 0.06);
                let bfy = fy + 0.014 * (secs * 1.6 + idx as f32 * 2.3).sin();
                c.butterfly_small(w, bfx, bfy, 5.2, idx as f32 * 1.9, hsla(hue, 0.88, if dark { 0.74 } else { 0.58 }, 0.72 * k));
            }
            // Bukit krim pastel lembut di bawah
            c.hill(w, 0.12, 0.26, 0.16, hsla(0.93, 0.62, if dark { 0.46 } else { 0.78 }, if dark { 0.34 } else { 0.24 } * k));
            c.hill(w, 0.88, 0.28, 0.18, hsla(0.5, 0.55, if dark { 0.44 } else { 0.74 }, if dark { 0.32 } else { 0.22 } * k));
            // 4 permen lolipop raksasa dengan pusaran spiral
            let stick = hsla(0.0, 0.0, if dark { 0.88 } else { 0.96 }, 0.65 * k);
            let pops: [(f32, f32, f32, f32, f32); 4] = [
                (0.055, 0.62, m * 0.044, 0.94, 0.14),
                (0.145, 0.71, m * 0.036, 0.51, 0.88),
                (0.795, 0.74, m * 0.035, 0.14, 0.96),
                (0.095, 0.82, m * 0.026, 0.78, 0.46),
            ];
            for (px_f, py_f, r, h1, h2) in pops {
                paint_lollipop(w, c.p(px_f, 0.99), c.p(px_f, py_f), r, hsla(h1, 0.8, if dark { 0.62 } else { 0.68 }, 0.62 * k), hsla(h2, 0.88, if dark { 0.82 } else { 0.96 }, 0.68 * k), stick);
            }
            // 2 tongkat permen (candy cane belang merah-putih melengkung)
            for (cx, dir) in [(0.195f32, 1.0f32), (0.955, -1.0)] {
                let cane_w = hsla(0.0, 0.0, if dark { 0.92 } else { 0.98 }, 0.66 * k);
                let cane_r = hsla(0.99, 0.86, if dark { 0.58 } else { 0.56 }, 0.68 * k);
                let mut cp = PathBuilder::stroke(px(7.0));
                cp.move_to(c.p(cx, 0.97));
                cp.line_to(c.p(cx, 0.76));
                cp.curve_to(c.p(cx + dir * 0.032, 0.77), c.p(cx + dir * 0.018, 0.705));
                if let Ok(path) = cp.build() {
                    w.paint_path(path, cane_w);
                }
                let mut stripes = PathBuilder::stroke(px(3.2));
                for s in 0..5 {
                    let sy = 0.775 + s as f32 * 0.038;
                    stripes.move_to(c.p(cx - 0.005, sy));
                    stripes.line_to(c.p(cx + 0.005, sy + 0.014));
                }
                if let Ok(path) = stripes.build() {
                    w.paint_path(path, cane_r);
                }
            }
            // Menara kastil es krim cone bertoping ceri di sudut kanan
            let kx = 0.885;
            let cone = hsla(0.09, 0.62, if dark { 0.52 } else { 0.62 }, 0.6 * k);
            let cream = hsla(0.93, 0.72, if dark { 0.74 } else { 0.84 }, 0.65 * k);
            w.paint_quad(fill(Bounds::new(c.p(kx - 0.036, 0.68), size(px(bw * 0.072), px(bh * 0.28))), vgrad(cone, Hsla { l: (cone.l * 0.8).clamp(0.15, 0.85), ..cone })).corner_radii(px(3.0)));
            ellipse(w, c.p(kx, 0.67), m * 0.056, m * 0.044, cream);
            poly(w, &[c.p(kx - 0.028, 0.62), c.p(kx, 0.49), c.p(kx + 0.028, 0.62)], cone);
            dot(w, c.p(kx, 0.48), 6.5, hsla(0.99, 0.88, 0.54, 0.76 * k));
            dot(w, point(c.p(kx, 0.48).x - px(2.0), c.p(kx, 0.48).y - px(2.0)), 1.8, hsla(0.0, 0.0, 1.0, 0.65 * k));
            // 30 taburan sprinkle warna-warni jatuh berputar di tepi
            for i in 0..30u32 {
                let raw = rnd(i, 3801);
                let fx = if raw < 0.42 { raw * 0.5 } else if raw > 0.58 { 0.78 + (raw - 0.58) * 0.5 } else { raw };
                let fy = (rnd(i, 3802) + secs * (0.04 + rnd(i, 3803) * 0.04)) % 1.06 - 0.03;
                if fx > 0.22 && fx < 0.78 && fy > 0.24 {
                    continue;
                }
                let ang = secs * (1.2 + rnd(i, 3804)) + i as f32;
                let col = hsla(rnd(i, 3805), 0.88, if dark { 0.68 } else { 0.6 }, 0.55 * k);
                rot_ellipse(w, c.p(fx, fy), 4.2, 1.7, ang, col);
            }
        }
        Scene::RetroArcade => {
            // 12. Dunia Piksel Retro 8-Bit
            let top = hsla(0.67, 0.62, if dark { 0.16 } else { 0.46 }, if dark { 0.34 } else { 0.2 } * k);
            let bot = hsla(0.64, 0.55, if dark { 0.22 } else { 0.54 }, if dark { 0.26 } else { 0.16 } * k);
            w.paint_quad(fill(c.b, vgrad(top, bot)));
            // Bintang piksel (kotak persegi kecil + tanda plus 5-kotak)
            let p_sz = (m * 0.008).clamp(3.0, 5.5);
            for i in 0..32u32 {
                let fx = rnd(i, 3901);
                let fy = rnd(i, 3902) * 0.52;
                if fx > 0.22 && fx < 0.78 && fy > 0.24 {
                    continue;
                }
                let tw = 0.45 + 0.55 * ((secs * 2.2 + i as f32 * 1.7).sin() * 0.5 + 0.5);
                let col = hsla(if i % 4 == 0 { 0.14 } else { 0.55 }, 0.75, if dark { 0.86 } else { 0.45 }, 0.62 * tw * k);
                let pt = c.p(fx, fy);
                w.paint_quad(fill(Bounds::new(pt, size(px(p_sz), px(p_sz))), col));
                if i % 5 == 0 {
                    for (dx, dy) in [(-p_sz, 0.0), (p_sz, 0.0), (0.0, -p_sz), (0.0, p_sz)] {
                        w.paint_quad(fill(Bounds::new(point(pt.x + px(dx), pt.y + px(dy)), size(px(p_sz), px(p_sz))), Hsla { a: col.a * 0.7, ..col }));
                    }
                }
            }
            // Awan piksel bertingkat kotak-kotak di sepertiga atas
            let pcld = hsla(0.58, 0.3, if dark { 0.84 } else { 0.96 }, if dark { 0.34 } else { 0.3 } * k);
            for (bx, fy, sc) in [(0.11f32, 0.14f32, 1.0f32), (0.83, 0.12, 1.15)] {
                let fx = (bx + secs * 0.007).rem_euclid(1.16) - 0.08;
                let u = p_sz * 2.2 * sc;
                let pt = c.p(fx, fy);
                w.paint_quad(fill(Bounds::new(point(pt.x - px(u * 2.5), pt.y), size(px(u * 5.0), px(u))), pcld));
                w.paint_quad(fill(Bounds::new(point(pt.x - px(u * 1.7), pt.y - px(u)), size(px(u * 3.4), px(u))), pcld));
                w.paint_quad(fill(Bounds::new(point(pt.x - px(u * 0.8), pt.y - px(u * 1.8)), size(px(u * 1.6), px(u * 0.8))), pcld));
            }
            // Bukit kotak bertingkat piksel di kiri & kanan bawah
            let hill_c = hsla(0.36, 0.62, if dark { 0.34 } else { 0.44 }, if dark { 0.42 } else { 0.24 } * k);
            for (hx, hw) in [(0.0f32, 0.2f32), (0.8, 0.2)] {
                for step in 0..4 {
                    let sf = step as f32;
                    let inset = sf * 0.022;
                    w.paint_quad(fill(Bounds::new(c.p(hx + inset, 0.96 - sf * 0.036), size(px(bw * (hw - inset * 2.0)), px(bh * 0.038))), hill_c));
                }
            }
            // Deretan blok bata piksel & blok tanda tanya emas berkedip + koin emas berputar
            let brick = hsla(0.05, 0.65, if dark { 0.44 } else { 0.48 }, 0.62 * k);
            let qblk = hsla(0.13, 0.92, if dark { 0.58 } else { 0.54 }, (0.64 + 0.16 * (secs * 3.2).sin()) * k);
            let qdark = hsla(0.08, 0.6, 0.24, 0.68 * k);
            let bk_sz = (m * 0.044).clamp(18.0, 30.0);
            for (start_x, fy) in [(0.028f32, 0.64f32), (0.815, 0.61)] {
                let p0 = c.p(start_x, fy);
                for j in 0..4 {
                    let pt = point(p0.x + px(j as f32 * (bk_sz + 2.0)), p0.y);
                    let is_q = j == 1 || j == 2;
                    w.paint_quad(fill(Bounds::new(pt, size(px(bk_sz), px(bk_sz))), if is_q { qblk } else { brick }).border_widths(px(1.6)).border_color(qdark));
                    if is_q {
                        // Tanda tanya piksel mini
                        w.paint_quad(fill(Bounds::new(point(pt.x + px(bk_sz * 0.34), pt.y + px(bk_sz * 0.22)), size(px(bk_sz * 0.32), px(bk_sz * 0.14))), qdark));
                        w.paint_quad(fill(Bounds::new(point(pt.x + px(bk_sz * 0.44), pt.y + px(bk_sz * 0.36)), size(px(bk_sz * 0.16), px(bk_sz * 0.22))), qdark));
                        w.paint_quad(fill(Bounds::new(point(pt.x + px(bk_sz * 0.44), pt.y + px(bk_sz * 0.68)), size(px(bk_sz * 0.16), px(bk_sz * 0.14))), qdark));
                    }
                }
                // Koin piksel emas berputar (lebar mengecil-melebar periodik) di atas blok ?
                let spin = (secs * 3.6 + start_x * 10.0).cos().abs().max(0.2);
                let coin_c = point(p0.x + px(bk_sz * 1.55), p0.y - px(bk_sz * 0.8 + 4.0 * (secs * 2.4).sin()));
                let cw = bk_sz * 0.48 * spin;
                let ch = bk_sz * 0.66;
                w.paint_quad(fill(Bounds::new(point(coin_c.x - px(cw * 0.5), coin_c.y - px(ch * 0.5)), size(px(cw), px(ch))), hsla(0.13, 0.96, 0.64, 0.78 * k)));
            }
            // 2 pipa hijau klasik di tepi kiri & kanan bawah
            let pipe_g = hsla(0.35, 0.76, if dark { 0.42 } else { 0.44 }, 0.66 * k);
            let pipe_hi = hsla(0.34, 0.72, if dark { 0.62 } else { 0.6 }, 0.62 * k);
            for (px_f, ph) in [(0.065f32, 0.16f32), (0.895, 0.19)] {
                let py = 1.0 - ph;
                w.paint_quad(fill(Bounds::new(c.p(px_f, py + 0.03), size(px(bw * 0.044), px(bh * ph))), pipe_g));
                w.paint_quad(fill(Bounds::new(c.p(px_f + 0.008, py + 0.03), size(px(bw * 0.009), px(bh * ph))), pipe_hi));
                w.paint_quad(fill(Bounds::new(c.p(px_f - 0.006, py), size(px(bw * 0.056), px(bh * 0.034))), pipe_g).border_widths(px(1.5)).border_color(hsla(0.36, 0.7, 0.2, 0.6 * k)));
            }
            // Partikel piksel kotak kecil naik di tepi
            for i in 0..14u32 {
                let raw = rnd(i, 3950);
                let fx = if raw < 0.5 { raw * 0.42 } else { 0.79 + (raw - 0.5) * 0.42 };
                let fy = 1.02 - (rnd(i, 3951) + secs * (0.04 + rnd(i, 3952) * 0.04)) % 1.04;
                w.paint_quad(fill(Bounds::new(c.p(fx, fy), size(px(4.0), px(4.0))), hsla(0.5 + rnd(i, 3953) * 0.45, 0.85, 0.7, 0.46 * k)));
            }
        }
        Scene::SynthwaveGrid => {
            // 13. Horizon Synthwave 80-an
            let sky_t = hsla(0.75, 0.68, if dark { 0.14 } else { 0.42 }, if dark { 0.34 } else { 0.2 } * k);
            let sky_b = hsla(0.88, 0.78, if dark { 0.28 } else { 0.56 }, if dark { 0.3 } else { 0.18 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.0), size(px(bw), px(bh * 0.72))), vgrad(sky_t, sky_b)));
            c.stars(w, 42, 0.45, 0.48, 4000);
            c.shooting_star(w, 10.5, hsla(0.51, 0.95, 0.82, 0.78 * k), 4015);
            // Matahari retro bergaris-garis horizontal di kanan atas/tengah-kanan (6 irisan terpisah!)
            let sun_c = c.p(0.84, 0.3);
            let sr = m * 0.115;
            c.glow(w, sun_c, sr * 2.2, hsla(0.92, 0.92, 0.6, 0.34 * k));
            let bands: [(f32, f32, f32); 7] = [
                (-1.0, -0.05, 0.14), (0.01, 0.16, 0.1), (0.23, 0.36, 0.06),
                (0.44, 0.55, 0.01), (0.63, 0.72, 0.96), (0.8, 0.87, 0.91), (0.93, 0.98, 0.86),
            ];
            for (y0_n, y1_n, hue) in bands {
                let col = hsla(hue, 0.95, if dark { 0.62 } else { 0.58 }, 0.72 * k);
                let mut pts = Vec::with_capacity(18);
                for s in 0..=8 {
                    let yn = y0_n + (y1_n - y0_n) * s as f32 / 8.0;
                    let xn = (1.0 - yn * yn).max(0.0).sqrt();
                    pts.push(point(sun_c.x - px(xn * sr), sun_c.y + px(yn * sr)));
                }
                for s in (0..=8).rev() {
                    let yn = y0_n + (y1_n - y0_n) * s as f32 / 8.0;
                    let xn = (1.0 - yn * yn).max(0.0).sqrt();
                    pts.push(point(sun_c.x + px(xn * sr), sun_c.y + px(yn * sr)));
                }
                poly(w, &pts, col);
            }
            // Pegunungan wireframe neon di kiri & kanan cakrawala
            let hy = 0.72;
            let m_fill = hsla(0.76, 0.55, if dark { 0.12 } else { 0.32 }, if dark { 0.62 } else { 0.28 } * k);
            let m_cyan = hsla(0.51, 0.95, 0.64, 0.62 * k);
            let m_mag = hsla(0.88, 0.92, 0.64, 0.58 * k);
            let left_r = [(0.0f32, hy), (0.06, 0.58), (0.12, 0.64), (0.19, 0.54), (0.27, hy)];
            let right_r = [(0.73f32, hy), (0.81, 0.55), (0.88, 0.63), (0.94, 0.52), (1.0, hy)];
            for (ridge, wire) in [(&left_r[..], m_cyan), (&right_r[..], m_mag)] {
                let pts: Vec<Point<Pixels>> = ridge.iter().map(|&(x, y)| c.p(x, y)).collect();
                poly(w, &pts, m_fill);
                let mut wp = PathBuilder::stroke(px(1.5));
                wp.move_to(pts[0]);
                for q in &pts[1..] {
                    wp.line_to(*q);
                }
                for &(x, y) in &ridge[1..ridge.len() - 1] {
                    wp.move_to(c.p(x, y));
                    wp.line_to(c.p(x + 0.012, hy));
                }
                if let Ok(path) = wp.build() {
                    w.paint_path(path, wire);
                }
            }
            // Grid perspektif neon di bagian bawah (1 PathBuilder::stroke)
            w.paint_quad(fill(Bounds::new(c.p(0.0, hy), size(px(bw), px(bh * (1.0 - hy)))), vgrad(hsla(0.8, 0.65, if dark { 0.16 } else { 0.42 }, if dark { 0.42 } else { 0.2 } * k), hsla(0.75, 0.6, if dark { 0.08 } else { 0.34 }, if dark { 0.52 } else { 0.24 } * k))));
            let mut grid = PathBuilder::stroke(px(1.2));
            let scroll = (secs * 0.45) % 1.0;
            for i in 0..9 {
                let t = ((i as f32 + scroll) / 9.0).powf(2.0);
                let fy = hy + (1.0 - hy) * t;
                grid.move_to(c.p(0.0, fy));
                grid.line_to(c.p(1.0, fy));
            }
            for j in -8..=8 {
                let jf = j as f32;
                grid.move_to(c.p(0.5 + jf * 0.055, hy));
                grid.line_to(c.p(0.5 + jf * 0.24, 1.0));
            }
            if let Ok(path) = grid.build() {
                w.paint_path(path, hsla(0.88, 0.95, 0.64, 0.44 * k));
            }
            w.paint_quad(fill(Bounds::new(c.p(0.0, hy - 0.002), size(px(bw), px(2.2))), m_cyan));
            // Kilau synth halus melintas di sepanjang cakrawala
            for i in 0..14u32 {
                let spd = (if i % 2 == 0 { 1.0 } else { -1.0 }) * (0.012 + rnd(i, 4021) * 0.016);
                let fx = c.wrap_x(rnd(i, 4020), spd, 0.04);
                let fy = 0.67 + rnd(i, 4022) * 0.046 + 0.004 * (secs * 1.5 + i as f32).sin();
                let tw = 0.4 + 0.6 * ((secs * 2.0 + i as f32 * 1.3).sin() * 0.5 + 0.5);
                let sc = if i % 2 == 0 { m_cyan } else { m_mag };
                dot(w, c.p(fx, fy), 1.3 + rnd(i, 4023) * 1.1, Hsla { a: sc.a * 0.7 * tw, ..sc });
            }
            // 2 pohon palem siluet berpinggiran neon di sudut kiri & kanan
            let palm_s = hsla(0.76, 0.48, if dark { 0.1 } else { 0.24 }, 0.72 * k);
            c.glow(w, c.p(0.07, 0.65), m * 0.11, Hsla { a: 0.22 * k, ..m_cyan });
            c.glow(w, c.p(0.93, 0.65), m * 0.11, Hsla { a: 0.22 * k, ..m_mag });
            c.palm(w, 0.03, 0.05, 0.42, palm_s, palm_s);
            c.palm(w, 0.97, -0.05, 0.4, palm_s, palm_s);
        }
        Scene::GhibliMeadow => {
            // 14. Bukit Angin Dongeng (Ghibli)
            let sky_t = hsla(0.57, 0.78, if dark { 0.3 } else { 0.58 }, if dark { 0.28 } else { 0.2 } * k);
            let sky_b = hsla(0.54, 0.62, if dark { 0.42 } else { 0.84 }, if dark { 0.18 } else { 0.14 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.0), size(px(bw), px(bh * 0.78))), vgrad(sky_t, sky_b)));
            // Menara awan cumulonimbus raksasa & awan atas melintas satu arah mulus
            let c_shd = hsla(0.62, 0.32, if dark { 0.48 } else { 0.72 }, if dark { 0.26 } else { 0.24 } * k);
            let c_top = hsla(0.12, 0.25, if dark { 0.9 } else { 0.99 }, if dark { 0.34 } else { 0.38 } * k);
            c.cloud_drift(w, 0.36, 0.11, 0.0042, bw * 0.10, bh * 0.036, Hsla { a: c_top.a * 0.75, ..c_top });
            c.cloud_drift(w, 0.66, 0.15, 0.0034, bw * 0.09, bh * 0.032, Hsla { a: c_top.a * 0.7, ..c_top });
            for &(cx, base_y, sc, spd) in &[(0.11f32, 0.30f32, 1.0f32, 0.0030f32), (0.89, 0.28, 1.08, 0.0026)] {
                let bx = c.wrap_x(cx, spd, 0.24);
                c.fluffy_cloud(w, bx, base_y + 0.04, bw * 0.14 * sc, bh * 0.06 * sc, c_shd);
                for tier in 0..4 {
                    let tf = tier as f32;
                    let tx = bx + (if tier % 2 == 0 { -0.02 } else { 0.025 }) * sc;
                    let ty = base_y - tf * 0.056 * sc;
                    let rx = bw * (0.125 - tf * 0.02) * sc;
                    let ry = bh * (0.062 - tf * 0.008) * sc;
                    c.fluffy_cloud(w, tx, ty, rx, ry, c_top);
                }
            }
            // Perbukitan hijau zamrud bergelombang 3 lapis
            let h1 = hsla(0.36, 0.56, if dark { 0.3 } else { 0.56 }, if dark { 0.32 } else { 0.2 } * k);
            let h2 = hsla(0.34, 0.62, if dark { 0.36 } else { 0.52 }, if dark { 0.42 } else { 0.24 } * k);
            let h3 = hsla(0.32, 0.64, if dark { 0.28 } else { 0.46 }, if dark { 0.52 } else { 0.28 } * k);
            c.mountain_ridge(w, &[(0.0, 0.78), (0.16, 0.72), (0.36, 0.8), (0.64, 0.79), (0.84, 0.73), (1.0, 0.78)], h1, clear(h1));
            c.mountain_ridge(w, &[(0.0, 0.82), (0.12, 0.78), (0.3, 0.87), (0.72, 0.88), (0.9, 0.8), (1.0, 0.84)], h2, clear(h2));
            c.mountain_ridge(w, &[(0.0, 0.9), (0.24, 0.93), (0.55, 0.95), (0.82, 0.91), (1.0, 0.88)], h3, Hsla { a: h3.a * 0.75, ..h3 });
            // Kincir angin kayu kecil di bukit kiri (baling-baling berputar pelan)
            let mx = 0.145;
            let my = 0.74;
            let mill_c = hsla(0.08, 0.42, if dark { 0.48 } else { 0.46 }, 0.65 * k);
            poly(w, &[c.p(mx - 0.012, my), c.p(mx + 0.012, my), c.p(mx + 0.022, my + 0.1), c.p(mx - 0.022, my + 0.1)], mill_c);
            poly(w, &[c.p(mx - 0.016, my), c.p(mx, my - 0.026), c.p(mx + 0.016, my)], hsla(0.02, 0.65, 0.48, 0.68 * k));
            let hub = c.p(mx, my - 0.004);
            let blade_col = hsla(0.11, 0.35, if dark { 0.88 } else { 0.96 }, 0.68 * k);
            let mut bpb = PathBuilder::stroke(px(2.4));
            for b in 0..4 {
                let a = secs * 0.65 + b as f32 * PI * 0.5;
                let tip = point(hub.x + px(a.cos() * m * 0.056), hub.y + px(a.sin() * m * 0.056));
                bpb.move_to(hub);
                bpb.line_to(tip);
                let nx = -a.sin() * 6.0;
                let ny = a.cos() * 6.0;
                poly(w, &[point(hub.x + px(a.cos() * 8.0), hub.y + px(a.sin() * 8.0)), tip, point(tip.x + px(nx), tip.y + px(ny)), point(hub.x + px(a.cos() * 8.0 + nx), hub.y + px(a.sin() * 8.0 + ny))], Hsla { a: 0.42 * k, ..blade_col });
            }
            if let Ok(path) = bpb.build() {
                w.paint_path(path, blade_col);
            }
            // Tiang jemuran kain berkibar lembut di kiri bawah
            let mut cl = PathBuilder::stroke(px(1.5));
            cl.move_to(c.p(0.025, 0.87));
            cl.line_to(c.p(0.025, 0.785));
            cl.move_to(c.p(0.105, 0.87));
            cl.line_to(c.p(0.105, 0.79));
            cl.move_to(c.p(0.025, 0.79));
            cl.curve_to(c.p(0.105, 0.795), c.p(0.065, 0.818));
            if let Ok(path) = cl.build() {
                w.paint_path(path, mill_c);
            }
            for (j, hue) in [0.98f32, 0.14, 0.56, 0.0].into_iter().enumerate() {
                let cx = 0.036 + j as f32 * 0.018;
                let cy = 0.802 + (if j == 1 || j == 2 { 0.005 } else { 0.0 });
                let fl = 0.006 * (secs * 2.6 + j as f32).sin();
                poly(w, &[c.p(cx, cy), c.p(cx + 0.013, cy), c.p(cx + 0.015 + fl, cy + 0.028), c.p(cx + fl, cy + 0.026)], hsla(hue, if hue < 0.01 { 0.1 } else { 0.78 }, if hue < 0.01 { 0.94 } else { 0.68 }, 0.62 * k));
            }
            // Puluhan bilah rumput melambai di tepi bawah & 4 burung putih
            let mut grass = PathBuilder::stroke(px(1.5));
            for i in 0..34u32 {
                let raw = rnd(i, 4101);
                let gx = if raw < 0.5 { raw * 0.44 } else { 0.78 + (raw - 0.5) * 0.44 };
                let gh = 0.03 + rnd(i, 4102) * 0.035;
                let sw = 0.008 * (secs * 2.2 + gx * 18.0).sin();
                grass.move_to(c.p(gx, 1.0));
                grass.curve_to(c.p(gx + sw, 1.0 - gh), c.p(gx + sw * 0.3, 1.0 - gh * 0.5));
            }
            if let Ok(path) = grass.build() {
                w.paint_path(path, hsla(0.32, 0.62, if dark { 0.46 } else { 0.4 }, 0.52 * k));
            }
            for i in 0..4u32 {
                let bx = (0.2 + i as f32 * 0.08 + secs * 0.022) % 1.1 - 0.05;
                let by = 0.12 + (i % 2) as f32 * 0.04 + 0.008 * (secs * 1.4 + i as f32).sin();
                c.bird(w, bx, by, 7.5, 0.35 + 0.35 * (secs * 3.8 + i as f32).sin(), hsla(0.56, 0.15, if dark { 0.95 } else { 0.98 }, 0.72 * k));
            }
        }
        Scene::AnimeShrine => {
            // 15. Senja Kuil Anime (Makoto Shinkai — kataware-doki)
            let s1 = hsla(0.66, 0.62, if dark { 0.16 } else { 0.44 }, if dark { 0.34 } else { 0.2 } * k);
            let s2 = hsla(0.8, 0.56, if dark { 0.28 } else { 0.56 }, if dark { 0.26 } else { 0.17 } * k);
            let s3 = hsla(0.95, 0.78, if dark { 0.44 } else { 0.68 }, if dark { 0.24 } else { 0.17 } * k);
            let s4 = hsla(0.08, 0.92, if dark { 0.52 } else { 0.7 }, if dark { 0.26 } else { 0.18 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.0), size(px(bw), px(bh * 0.32))), vgrad(s1, s2)));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.32), size(px(bw), px(bh * 0.32))), vgrad(s2, s3)));
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.64), size(px(bw), px(bh * 0.36))), vgrad(s3, s4)));
            c.stars_rich(w, 55, 0.42, 0.58, 4200);
            // Komet bercabang dua bersinar magis meluncur satu arah mulus di sepertiga atas
            let hx = c.wrap_x(0.74, 0.011, 0.56);
            let hy = 0.08 + hx * 0.14;
            let head = c.p(hx, hy);
            let tail_b = hsla(0.56, 0.85, 0.82, 0.46 * k);
            let tail_p = hsla(0.93, 0.85, 0.76, 0.42 * k);
            poly(w, &[head, c.p(hx - 0.50, hy - 0.13), c.p(hx - 0.48, hy - 0.095)], agrad(285.0, tail_b, clear(tail_b)));
            poly(w, &[c.p(hx - 0.08, hy - 0.01), c.p(hx - 0.42, hy - 0.06), c.p(hx - 0.40, hy - 0.025)], agrad(280.0, tail_p, clear(tail_p)));
            c.glow(w, head, m * 0.065, hsla(0.56, 0.9, 0.85, 0.45 * k));
            c.star_sparkle(w, head, 12.0 + 2.5 * (secs * 1.8).sin(), hsla(0.55, 0.4, 0.98, 0.85 * k));
            let frag = c.p(hx - 0.055, hy + 0.025);
            c.glow(w, frag, m * 0.036, tail_p);
            dot(w, frag, 3.0, hsla(0.94, 0.75, 0.9, 0.82 * k));
            for i in 0..8u32 {
                let u = 0.06 + i as f32 * 0.052;
                let tw = 0.45 + 0.55 * ((secs * 2.6 + i as f32 * 1.4).sin() * 0.5 + 0.5);
                let sp_x = hx - u * 0.95;
                let sp_y = hy - u * 0.21 + (rnd(i, 4211) - 0.5) * 0.022;
                dot(w, c.p(sp_x, sp_y), 1.4 * tw.max(0.4), hsla(if i % 2 == 0 { 0.55 } else { 0.94 }, 0.85, 0.92, 0.58 * tw * (1.0 - u) * k));
            }
            // Bukit, tangga batu & gerbang torii merah di kiri bawah
            let hill = hsla(0.72, 0.34, if dark { 0.18 } else { 0.36 }, if dark { 0.52 } else { 0.26 } * k);
            c.mountain_ridge(w, &[(0.0, 0.8), (0.14, 0.78), (0.24, 0.92), (0.3, 1.0)], hill, Hsla { a: hill.a * 0.7, ..hill });
            // Tangga batu
            for st in 0..5 {
                let sf = st as f32;
                w.paint_quad(fill(Bounds::new(c.p(0.08 + sf * 0.008, 0.83 + sf * 0.032), size(px(bw * (0.065 + sf * 0.012)), px(bh * 0.018))), hsla(0.7, 0.18, if dark { 0.34 } else { 0.5 }, 0.5 * k)));
            }
            // Gerbang Torii merah
            let torii = hsla(0.01, 0.82, if dark { 0.48 } else { 0.46 }, 0.74 * k);
            let tx = 0.115;
            let ty = 0.66;
            w.paint_quad(fill(Bounds::new(c.p(tx - 0.032, ty), size(px(bw * 0.011), px(bh * 0.17))), torii));
            w.paint_quad(fill(Bounds::new(c.p(tx + 0.021, ty), size(px(bw * 0.011), px(bh * 0.17))), torii));
            poly(w, &[c.p(tx - 0.056, ty - 0.01), c.p(tx - 0.044, ty + 0.012), c.p(tx + 0.044, ty + 0.012), c.p(tx + 0.056, ty - 0.01), c.p(tx, ty + 0.002)], torii);
            w.paint_quad(fill(Bounds::new(c.p(tx - 0.044, ty + 0.032), size(px(bw * 0.088), px(bh * 0.014))), torii));
            // Siluet 2 tiang listrik Jepang & kabel melengkung tersambung rapi hingga tepi kanan (tanpa ujung melayang)
            let pole_c = hsla(0.74, 0.28, if dark { 0.14 } else { 0.28 }, if dark { 0.68 } else { 0.38 } * k);
            let px_r = 0.91;
            let px_r2 = 0.815;
            w.paint_quad(fill(Bounds::new(c.p(px_r, 0.34), size(px(5.0), px(bh * 0.66))), pole_c));
            w.paint_quad(fill(Bounds::new(c.p(px_r - 0.038, 0.39), size(px(bw * 0.078), px(3.5))), pole_c));
            w.paint_quad(fill(Bounds::new(c.p(px_r - 0.032, 0.45), size(px(bw * 0.066), px(3.0))), pole_c));
            w.paint_quad(fill(Bounds::new(c.p(px_r - 0.02, 0.51), size(px(bw * 0.022), px(bh * 0.045))), pole_c).corner_radii(px(2.0)));
            // Tiang kedua lebih jauh di lereng kanan untuk menambat kabel kiri
            w.paint_quad(fill(Bounds::new(c.p(px_r2, 0.50), size(px(3.5), px(bh * 0.50))), pole_c));
            w.paint_quad(fill(Bounds::new(c.p(px_r2 - 0.024, 0.538), size(px(bw * 0.048), px(2.5))), pole_c));
            w.paint_quad(fill(Bounds::new(c.p(px_r2 - 0.020, 0.588), size(px(bw * 0.040), px(2.2))), pole_c));
            let mut wires = PathBuilder::stroke(px(1.1));
            for (wy1, wy2) in [(0.393f32, 0.540f32), (0.453, 0.590)] {
                wires.move_to(c.p(px_r + 0.035, wy1));
                wires.curve_to(c.p(1.0, wy1 + 0.045), c.p(0.96, wy1 + 0.042));
                wires.move_to(c.p(px_r - 0.032, wy1));
                wires.curve_to(c.p(px_r2 + 0.018, wy2), c.p(0.86, (wy1 + wy2) * 0.5 + 0.035));
            }
            if let Ok(path) = wires.build() {
                w.paint_path(path, pole_c);
            }
            c.petals(w, 22, hsla(0.95, 0.78, if dark { 0.8 } else { 0.74 }, 0.46 * k), 4230);
        }
        Scene::MechaHangar => {
            // 16. Hanggar Robot Mecha
            let bg_t = hsla(0.59, 0.28, if dark { 0.13 } else { 0.42 }, if dark { 0.34 } else { 0.2 } * k);
            let bg_b = hsla(0.6, 0.22, if dark { 0.09 } else { 0.34 }, if dark { 0.38 } else { 0.2 } * k);
            w.paint_quad(fill(c.b, vgrad(bg_t, bg_b)));
            // Struktur rangka truss baja diagonal di kiri & kanan atas
            let steel = hsla(0.58, 0.16, if dark { 0.34 } else { 0.36 }, 0.52 * k);
            let mut truss = PathBuilder::stroke(px(2.2));
            for (x0, x1) in [(0.0f32, 0.24f32), (0.76, 1.0)] {
                truss.move_to(c.p(x0, 0.06));
                truss.line_to(c.p(x1, 0.06));
                truss.move_to(c.p(x0, 0.135));
                truss.line_to(c.p(x1, 0.135));
                for s in 0..4 {
                    let xa = x0 + (x1 - x0) * s as f32 / 4.0;
                    let xb = x0 + (x1 - x0) * (s + 1) as f32 / 4.0;
                    truss.move_to(c.p(xa, 0.06));
                    truss.line_to(c.p(xb, 0.135));
                    truss.move_to(c.p(xb, 0.06));
                    truss.line_to(c.p(xa, 0.135));
                }
            }
            if let Ok(path) = truss.build() {
                w.paint_path(path, steel);
            }
            // 3 lampu sorot industri menyorot berkas miring
            c.rays(w, 0.14, 3, 0.28, hsla(0.53, 0.6, 0.85, 0.075 * k));
            for lx in [0.16f32, 0.48, 0.8] {
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.015, 0.01), size(px(bw * 0.03), px(6.0))), hsla(0.54, 0.5, 0.9, 0.65 * k)));
            }
            // Panel HUD holografik tipis di kiri atas
            let cyan = hsla(0.51, 0.95, if dark { 0.64 } else { 0.44 }, 0.56 * k);
            let hud = Bounds::new(c.p(0.03, 0.22), size(px(bw * 0.155), px(bh * 0.22)));
            w.paint_quad(fill(hud, Hsla { a: 0.09 * k, ..cyan }).corner_radii(px(3.0)).border_widths(px(1.2)).border_color(Hsla { a: 0.42 * k, ..cyan }));
            let rad_c = c.p(0.075, 0.305);
            arc_stroke(w, rad_c, m * 0.034, m * 0.034, 0.0, TAU, 0.0, 1.2, Hsla { a: 0.45 * k, ..cyan });
            arc_stroke(w, rad_c, m * 0.022, m * 0.022, secs * 1.1, secs * 1.1 + PI * 1.1, 0.0, 1.8, cyan);
            for b in 0..4 {
                let len = 0.025 + 0.035 * ((secs * 0.9 + b as f32 * 1.3).sin() * 0.5 + 0.5);
                w.paint_quad(fill(Bounds::new(c.p(0.115, 0.255 + b as f32 * 0.034), size(px(bw * len), px(4.5))), Hsla { a: 0.55 * k, ..cyan }));
            }
            // Siluet bahu, tanduk antena V emas & kepala mecha raksasa bermata visor cyan di tepi kanan
            let armor = hsla(0.6, 0.22, if dark { 0.22 } else { 0.34 }, if dark { 0.66 } else { 0.32 } * k);
            let armor_hi = hsla(0.58, 0.24, if dark { 0.34 } else { 0.44 }, if dark { 0.68 } else { 0.34 } * k);
            // Bahu & dada lapis baja bersudut
            poly(w, &[c.p(0.79, 0.98), c.p(0.81, 0.68), c.p(0.88, 0.62), c.p(1.0, 0.64), c.p(1.0, 0.98)], vgrad(armor_hi, armor));
            poly(w, &[c.p(0.77, 0.78), c.p(0.81, 0.64), c.p(0.87, 0.62), c.p(0.84, 0.78)], armor_hi);
            // Kepala helm mecha
            poly(w, &[c.p(0.855, 0.45), c.p(0.905, 0.41), c.p(0.955, 0.45), c.p(0.95, 0.58), c.p(0.905, 0.62), c.p(0.86, 0.58)], armor_hi);
            // Tanduk antena V emas tajam di dahi
            let v_gold = hsla(0.12, 0.92, if dark { 0.62 } else { 0.52 }, 0.78 * k);
            poly(w, &[c.p(0.905, 0.47), c.p(0.815, 0.375), c.p(0.835, 0.365), c.p(0.905, 0.445), c.p(0.975, 0.365), c.p(0.995, 0.375)], v_gold);
            dot(w, c.p(0.905, 0.46), 4.0, hsla(0.99, 0.88, 0.58, 0.78 * k));
            // Mata visor cyan menyala terang
            let pulse = 0.8 + 0.2 * (secs * 1.6).sin();
            c.glow_ellipse(w, c.p(0.905, 0.525), bw * 0.048, bh * 0.025, Hsla { a: 0.45 * pulse * k, ..cyan });
            poly(w, &[c.p(0.872, 0.515), c.p(0.905, 0.532), c.p(0.938, 0.515), c.p(0.934, 0.535), c.p(0.905, 0.546), c.p(0.876, 0.535)], hsla(0.51, 0.98, 0.8, 0.88 * pulse * k));
            // Pita peringatan kuning-hitam di sudut bawah
            let haz_y = hsla(0.13, 0.92, 0.56, 0.58 * k);
            let haz_b = hsla(0.0, 0.0, 0.1, 0.62 * k);
            for (hx, hw) in [(0.0f32, 0.21f32), (0.79, 0.21)] {
                w.paint_quad(fill(Bounds::new(c.p(hx, 0.955), size(px(bw * hw), px(bh * 0.045))), haz_b));
                for s in 0..6 {
                    let sx = hx + s as f32 * 0.036;
                    poly(w, &[c.p(sx, 1.0), c.p(sx + 0.016, 0.955), c.p(sx + 0.03, 0.955), c.p(sx + 0.014, 1.0)], haz_y);
                }
            }
            c.smoke_plume(w, 0.09, 0.94, 0.05, 0.24, 6, hsla(0.56, 0.15, 0.82, 0.22 * k), 0.16, 4300);
            c.rising(w, 16, 0.06, 0.06, 1.0, 1.8, hsla(0.08, 0.96, 0.68, 0.55 * k), 4320);
        }
        Scene::CyberpunkAlley => {
            // 17. Gang Cyberpunk
            let bg_t = hsla(0.75, 0.58, if dark { 0.11 } else { 0.36 }, if dark { 0.36 } else { 0.2 } * k);
            let bg_b = hsla(0.84, 0.52, if dark { 0.16 } else { 0.44 }, if dark { 0.32 } else { 0.18 } * k);
            w.paint_quad(fill(c.b, vgrad(bg_t, bg_b)));
            // Bangunan gang vertikal padat di kiri & kanan
            let wall_l = hsla(0.7, 0.34, if dark { 0.14 } else { 0.32 }, if dark { 0.68 } else { 0.3 } * k);
            let wall_r = hsla(0.74, 0.34, if dark { 0.16 } else { 0.34 }, if dark { 0.68 } else { 0.3 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.0), size(px(bw * 0.165), px(bh))), hgrad(wall_l, Hsla { a: wall_l.a * 0.8, ..wall_l })));
            w.paint_quad(fill(Bounds::new(c.p(0.835, 0.0), size(px(bw * 0.165), px(bh))), hgrad(Hsla { a: wall_r.a * 0.8, ..wall_r }, wall_r)));
            // Puluhan kabel listrik & pipa melintang bersilangan di sepertiga atas
            let mut cables = PathBuilder::stroke(px(1.2));
            for i in 0..9 {
                let y0 = 0.03 + i as f32 * 0.022;
                let y1 = 0.04 + ((i * 3 + 2) % 9) as f32 * 0.02;
                let dip = 0.02 + (i % 3) as f32 * 0.018;
                cables.move_to(c.p(0.0, y0));
                cables.curve_to(c.p(1.0, y1), c.p(0.5, (y0 + y1) * 0.5 + dip));
            }
            if let Ok(path) = cables.build() {
                w.paint_path(path, hsla(0.7, 0.22, if dark { 0.2 } else { 0.3 }, 0.52 * k));
            }
            // 6 papan neon bercahaya terang (cyan, kuning, magenta, merah) di dinding kiri & kanan
            let signs: [(f32, f32, f32, f32, f32); 6] = [
                (0.085, 0.24, 0.095, 0.075, 0.51),
                (0.11, 0.42, 0.09, 0.065, 0.88),
                (0.095, 0.58, 0.088, 0.072, 0.14),
                (0.815, 0.22, 0.098, 0.078, 0.98),
                (0.8, 0.4, 0.095, 0.068, 0.51),
                (0.81, 0.58, 0.09, 0.07, 0.88),
            ];
            for (idx, (sx, sy, sw, sh, hue)) in signs.into_iter().enumerate() {
                let flk = 0.82 + 0.18 * (secs * (1.2 + idx as f32 * 0.5) + idx as f32 * 2.1).sin();
                let nc = hsla(hue, 0.96, if dark { 0.64 } else { 0.5 }, 0.76 * flk * k);
                let sb = Bounds::new(c.p(sx, sy), size(px(bw * sw), px(bh * sh)));
                c.glow_ellipse(w, c.p(sx + sw * 0.5, sy + sh * 0.5), bw * sw * 0.95, bh * sh * 1.15, Hsla { a: 0.34 * flk * k, ..nc });
                w.paint_quad(fill(sb, hsla(hue, 0.5, if dark { 0.12 } else { 0.24 }, 0.55 * k)).corner_radii(px(3.0)).border_widths(px(1.8)).border_color(nc));
                // Ikon/garis teks neon di dalam papan (mangkuk mie / panah / katana / garis)
                let mut glyph = PathBuilder::stroke(px(1.6));
                if idx == 0 {
                    // Mangkuk mie + sumpit
                    glyph.move_to(c.p(sx + sw * 0.22, sy + sh * 0.58));
                    glyph.curve_to(c.p(sx + sw * 0.78, sy + sh * 0.58), c.p(sx + sw * 0.5, sy + sh * 0.9));
                    glyph.move_to(c.p(sx + sw * 0.28, sy + sh * 0.38));
                    glyph.line_to(c.p(sx + sw * 0.78, sy + sh * 0.28));
                } else if idx == 3 {
                    // Bilah katana diagonal
                    glyph.move_to(c.p(sx + sw * 0.18, sy + sh * 0.72));
                    glyph.line_to(c.p(sx + sw * 0.82, sy + sh * 0.26));
                    glyph.move_to(c.p(sx + sw * 0.28, sy + sh * 0.54));
                    glyph.line_to(c.p(sx + sw * 0.42, sy + sh * 0.72));
                } else {
                    // Garis teks neon & panah
                    glyph.move_to(c.p(sx + sw * 0.18, sy + sh * 0.36));
                    glyph.line_to(c.p(sx + sw * 0.82, sy + sh * 0.36));
                    glyph.move_to(c.p(sx + sw * 0.24, sy + sh * 0.66));
                    glyph.line_to(c.p(sx + sw * 0.72, sy + sh * 0.66));
                }
                if let Ok(path) = glyph.build() {
                    w.paint_path(path, nc);
                }
            }
            // Kipas ventilasi bundar berputar & uap pipa di kiri bawah
            let fan_c = c.p(0.08, 0.78);
            let fr = m * 0.036;
            dot(w, fan_c, fr, hsla(0.68, 0.2, 0.1, 0.65 * k));
            let mut fpb = PathBuilder::stroke(px(3.2));
            for b in 0..4 {
                let a = secs * 2.8 + b as f32 * PI * 0.5;
                fpb.move_to(fan_c);
                fpb.line_to(point(fan_c.x + px(a.cos() * fr * 0.85), fan_c.y + px(a.sin() * fr * 0.85)));
            }
            if let Ok(path) = fpb.build() {
                w.paint_path(path, hsla(0.62, 0.22, 0.45, 0.62 * k));
            }
            arc_stroke(w, fan_c, fr, fr, 0.0, TAU, 0.0, 2.0, hsla(0.51, 0.6, 0.6, 0.5 * k));
            c.smoke_plume(w, 0.145, 0.88, 0.055, 0.22, 6, hsla(0.88, 0.42, 0.74, 0.2 * k), 0.18, 4400);
            // Hujan neon miring & refleksi warna-warni tajam di genangan bawah
            c.rain(w, 7200.0, 0.036, 0.18, 0.65, hsla(0.52, 0.78, if dark { 0.78 } else { 0.48 }, 0.34 * k), 4410);
            c.ground(w, hsla(0.76, 0.45, if dark { 0.1 } else { 0.36 }, if dark { 0.42 } else { 0.2 } * k), 0.14);
            c.water_shimmer(w, 0.14, 0.88, 0.99, 0.07, 8, hsla(0.51, 0.95, 0.66, 0.46 * k), 4420);
            c.water_shimmer(w, 0.86, 0.88, 0.99, 0.07, 8, hsla(0.88, 0.92, 0.66, 0.46 * k), 4430);
            c.water_shimmer(w, 0.09, 0.91, 0.99, 0.04, 5, hsla(0.14, 0.95, 0.66, 0.4 * k), 4440);
        }
        Scene::SteampunkClock => {
            // 18. Menara Jam Steampunk
            let top = hsla(0.09, 0.46, if dark { 0.18 } else { 0.56 }, if dark { 0.32 } else { 0.19 } * k);
            let bot = hsla(0.07, 0.42, if dark { 0.12 } else { 0.46 }, if dark { 0.36 } else { 0.19 } * k);
            w.paint_quad(fill(c.b, vgrad(top, bot)));
            let brass = hsla(0.11, 0.68, if dark { 0.54 } else { 0.48 }, 0.58 * k);
            let copper = hsla(0.06, 0.62, if dark { 0.44 } else { 0.42 }, 0.6 * k);
            let hole = hsla(0.08, 0.35, if dark { 0.12 } else { 0.78 }, 0.65 * k);
            // Bingkai jendela jam kaca raksasa lengkung di sepertiga atas + siluet zeppelin melintas pelan
            let clk_c = c.p(0.5, 0.19);
            let crx = bw * 0.36;
            let cry = bh * 0.21;
            arc_stroke(w, clk_c, crx, cry, PI, TAU, 0.0, 3.0, Hsla { a: 0.36 * k, ..brass });
            arc_stroke(w, clk_c, crx * 0.88, cry * 0.86, PI, TAU, 0.0, 1.4, Hsla { a: 0.28 * k, ..copper });
            let mut ticks = PathBuilder::stroke(px(1.6));
            for i in 0..=12 {
                let a = PI + PI * i as f32 / 12.0;
                ticks.move_to(point(clk_c.x + px(a.cos() * crx * 0.88), clk_c.y + px(a.sin() * cry * 0.86)));
                ticks.line_to(point(clk_c.x + px(a.cos() * crx), clk_c.y + px(a.sin() * cry)));
            }
            // Garis ambang dasar busur & jarum jam retrograde tetap rapi di dalam lengkungan atas (-PI..0)
            ticks.move_to(point(clk_c.x - px(crx), clk_c.y));
            ticks.line_to(point(clk_c.x + px(crx), clk_c.y));
            let ha = -PI * 0.5 + PI * 0.34 * (secs * 0.12).sin();
            let ma = -PI * 0.5 + PI * 0.38 * (secs * 0.28 + 0.9).sin();
            ticks.move_to(clk_c);
            ticks.line_to(point(clk_c.x + px(ha.cos() * crx * 0.46), clk_c.y + px(ha.sin() * cry * 0.58)));
            ticks.move_to(clk_c);
            ticks.line_to(point(clk_c.x + px(ma.cos() * crx * 0.68), clk_c.y + px(ma.sin() * cry * 0.78)));
            if let Ok(path) = ticks.build() {
                w.paint_path(path, Hsla { a: 0.34 * k, ..brass });
            }
            dot(w, clk_c, 4.5, Hsla { a: 0.48 * k, ..brass });
            // Siluet kapal udara (zeppelin) melintas sangat pelan di kaca atas
            let zx = (0.18 + secs * 0.011) % 1.18 - 0.09;
            let zy = 0.11 + 0.008 * (secs * 0.5).sin();
            let zp = c.p(zx, zy);
            let z_col = hsla(0.08, 0.36, if dark { 0.42 } else { 0.36 }, 0.46 * k);
            ellipse(w, zp, 28.0, 10.5, z_col);
            poly(w, &[point(zp.x - px(24.0), zp.y), point(zp.x - px(34.0), zp.y - px(9.0)), point(zp.x - px(30.0), zp.y + px(9.0))], z_col);
            w.paint_quad(fill(Bounds::new(point(zp.x - px(8.0), zp.y + px(11.0)), size(px(16.0), px(4.5))), z_col).corner_radii(px(1.5)));
            // 5 roda gigi kuningan bergerigi saling bertautan berputar berlawanan arah
            paint_gear(w, c.p(0.075, 0.84), m * 0.082, 12, secs * 0.25, brass, copper, hole);
            paint_gear(w, c.p(0.165, 0.72), m * 0.056, 9, -secs * 0.34 + 0.2, copper, brass, hole);
            paint_gear(w, c.p(0.055, 0.61), m * 0.044, 8, secs * 0.42, brass, copper, hole);
            paint_gear(w, c.p(0.92, 0.83), m * 0.086, 12, -secs * 0.24, brass, copper, hole);
            paint_gear(w, c.p(0.835, 0.71), m * 0.054, 9, secs * 0.35 + 0.4, copper, brass, hole);
            // Pipa uap tembaga melengkung + pengukur tekanan bundar di tepi kiri & kanan
            let mut sp = PathBuilder::stroke(px(6.5));
            sp.move_to(c.p(0.0, 0.32));
            sp.line_to(c.p(0.09, 0.32));
            sp.curve_to(c.p(0.09, 0.48), c.p(0.13, 0.4));
            sp.move_to(c.p(1.0, 0.34));
            sp.line_to(c.p(0.91, 0.34));
            sp.curve_to(c.p(0.91, 0.5), c.p(0.87, 0.42));
            if let Ok(path) = sp.build() {
                w.paint_path(path, copper);
            }
            for (gx, gy, ph) in [(0.115f32, 0.38f32, 0.0f32), (0.885, 0.4, 1.8)] {
                let gp = c.p(gx, gy);
                dot(w, gp, 13.0, brass);
                dot(w, gp, 10.0, hsla(0.11, 0.4, if dark { 0.86 } else { 0.94 }, 0.65 * k));
                let na = -PI * 0.7 + 0.9 * (secs * 1.3 + ph).sin().abs();
                let mut np = PathBuilder::stroke(px(1.5));
                np.move_to(gp);
                np.line_to(point(gp.x + px(na.cos() * 8.0), gp.y + px(na.sin() * 8.0)));
                if let Ok(path) = np.build() {
                    w.paint_path(path, hsla(0.01, 0.8, 0.42, 0.78 * k));
                }
            }
            c.smoke_plume(w, 0.09, 0.48, 0.045, 0.22, 6, hsla(0.1, 0.15, 0.88, 0.24 * k), 0.16, 4500);
            c.smoke_plume(w, 0.91, 0.5, -0.045, 0.2, 5, hsla(0.1, 0.15, 0.88, 0.22 * k), 0.14, 4520);
        }
        Scene::NoirDetective => {
            // 19. Malam Film Noir
            let top = hsla(0.6, 0.06, if dark { 0.11 } else { 0.38 }, if dark { 0.36 } else { 0.19 } * k);
            let bot = hsla(0.6, 0.05, if dark { 0.18 } else { 0.48 }, if dark { 0.3 } else { 0.16 } * k);
            w.paint_quad(fill(c.b, vgrad(top, bot)));
            // Bayangan garis kisi tirai Venetian diagonal lembut di sisi kiri atas
            let slat = hsla(0.0, 0.0, if dark { 0.9 } else { 0.2 }, if dark { 0.12 } else { 0.09 } * k);
            for i in 0..8 {
                let y0 = 0.03 + i as f32 * 0.038;
                poly(
                    w,
                    &[c.p(0.0, y0), c.p(0.22, y0 + 0.055), c.p(0.22, y0 + 0.074), c.p(0.0, y0 + 0.019)],
                    hgrad(slat, clear(slat)),
                );
            }
            // Lampu jalan klasik berpijar kabut putih-perak di tepi kiri bawah
            let pole_x = 0.11;
            let iron = hsla(0.0, 0.0, if dark { 0.22 } else { 0.26 }, 0.72 * k);
            let mut lp = PathBuilder::stroke(px(3.6));
            lp.move_to(c.p(pole_x, 0.99));
            lp.line_to(c.p(pole_x, 0.5));
            lp.curve_to(c.p(pole_x + 0.045, 0.49), c.p(pole_x + 0.012, 0.43));
            if let Ok(path) = lp.build() {
                w.paint_path(path, iron);
            }
            let bulb = c.p(pole_x + 0.045, 0.505);
            let silver = hsla(0.11, 0.16, if dark { 0.92 } else { 0.72 }, 0.46 * k);
            poly(w, &[bulb, c.p(pole_x + 0.14, 0.96), c.p(pole_x - 0.03, 0.96)], vgrad(Hsla { a: 0.24 * k, ..silver }, clear(silver)));
            c.glow(w, bulb, m * 0.13, Hsla { a: 0.34 * k, ..silver });
            dot(w, bulb, 4.5, hsla(0.11, 0.35, 0.96, 0.85 * k));
            // Siluet bangunan kota klasik & papan neon redup amber hangat di tepi kanan
            let b_dark = hsla(0.0, 0.0, if dark { 0.13 } else { 0.3 }, if dark { 0.66 } else { 0.28 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.82, 0.34), size(px(bw * 0.18), px(bh * 0.66))), b_dark));
            w.paint_quad(fill(Bounds::new(c.p(0.88, 0.22), size(px(bw * 0.12), px(bh * 0.12))), b_dark));
            // Papan neon redup berkedip tenang (aksen amber hangat samar)
            let calm_flk = 0.78 + 0.22 * (secs * 1.1).sin();
            let amber = hsla(0.09, 0.72, if dark { 0.62 } else { 0.48 }, 0.56 * calm_flk * k);
            let nb = Bounds::new(c.p(0.775, 0.46), size(px(bw * 0.07), px(bh * 0.16)));
            c.glow_ellipse(w, c.p(0.81, 0.54), bw * 0.06, bh * 0.12, Hsla { a: 0.22 * calm_flk * k, ..amber });
            w.paint_quad(fill(nb, hsla(0.0, 0.0, 0.1, 0.55 * k)).corner_radii(px(2.5)).border_widths(px(1.6)).border_color(amber));
            for row in 0..4 {
                w.paint_quad(fill(Bounds::new(c.p(0.79, 0.485 + row as f32 * 0.032), size(px(bw * 0.04), px(3.0))), amber));
            }
            // Hujan monokrom halus, awan kabut tipis, sorot lampu mobil klasik melintas & pantulan basah perak
            c.cloud_drift(w, 0.38, 0.16, 0.0038, bw * 0.14, bh * 0.032, hsla(0.0, 0.0, if dark { 0.55 } else { 0.78 }, if dark { 0.16 } else { 0.14 } * k));
            c.rain(w, 8000.0, 0.034, 0.15, 0.56, hsla(0.0, 0.0, if dark { 0.85 } else { 0.38 }, 0.28 * k), 4600);
            c.mist_band(w, 0.84, 0.012, 0.14, 0.16, hsla(0.0, 0.0, if dark { 0.7 } else { 0.85 }, 0.2 * k), 0.3);
            let car_x = c.wrap_x(0.15, 0.042, 0.22);
            let car_y = 0.955;
            let beam_c = hsla(0.11, 0.35, if dark { 0.94 } else { 0.78 }, 0.22 * k);
            poly(w, &[c.p(car_x, car_y), c.p(car_x + 0.18, car_y - 0.025), c.p(car_x + 0.18, car_y + 0.032)], hgrad(beam_c, clear(beam_c)));
            c.glow(w, c.p(car_x, car_y), 9.0, hsla(0.11, 0.45, 0.95, 0.36 * k));
            dot(w, c.p(car_x, car_y), 2.2, hsla(0.11, 0.35, 0.98, 0.80 * k));
            c.water_shimmer(w, 0.15, 0.89, 0.99, 0.075, 8, hsla(0.0, 0.0, if dark { 0.9 } else { 0.5 }, 0.32 * k), 4610);
            c.water_shimmer(w, 0.82, 0.9, 0.99, 0.055, 6, Hsla { a: 0.26 * k, ..amber }, 4620);
        }
        Scene::CinemaDriveIn => {
            // 20. Bioskop Malam Terbuka (Drive-In)
            c.sky(w, hsla(0.65, 0.54, if dark { 0.13 } else { 0.44 }, if dark { 0.34 } else { 0.2 } * k), 0.78);
            c.stars_rich(w, 64, 0.56, 0.62, 4700);
            c.shooting_star(w, 11.5, hsla(0.13, 0.45, if dark { 0.95 } else { 0.68 }, 0.76 * k), 4725);
            c.crescent(w, 0.88, 0.13, m * 0.038, hsla(0.13, 0.45, if dark { 0.92 } else { 0.72 }, 0.74 * k));
            // Bilik proyektor bioskop di tepi kiri menopang kotak proyektor & berkas cahaya
            let booth_c = hsla(0.64, 0.22, if dark { 0.15 } else { 0.28 }, if dark { 0.76 } else { 0.36 } * k);
            poly(w, &[c.p(0.0, 0.095), c.p(0.052, 0.095), c.p(0.052, 0.275), c.p(0.0, 0.295)], booth_c);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.090), size(px(bw * 0.056), px(4.0))), hsla(0.62, 0.18, 0.36, 0.72 * k)));
            // Berkas proyektor film menyala halus memancar dari jendela bilik proyektor kiri atas
            let proj = c.p(0.042, 0.13);
            let beam_c = hsla(0.12, 0.42, if dark { 0.92 } else { 0.74 }, (if dark { 0.17 } else { 0.13 } + 0.02 * (secs * 2.4).sin()) * k);
            poly(w, &[proj, c.p(0.74, 0.24), c.p(0.62, 0.72)], agrad(115.0, beam_c, clear(beam_c)));
            c.glow(w, proj, 22.0, hsla(0.12, 0.65, 0.94, 0.48 * k));
            w.paint_quad(fill(Bounds::new(c.p(0.015, 0.105), size(px(bw * 0.03), px(bh * 0.048))), hsla(0.62, 0.18, 0.24, 0.7 * k)).corner_radii(px(2.0)));
            // Debu cahaya menari di dalam kerucut proyektor
            for i in 0..22u32 {
                let u = 0.08 + rnd(i, 4710) * 0.55;
                let v = rnd(i, 4711);
                let fx = 0.042 + u * (0.68 - v * 0.12) + 0.008 * (secs * 0.9 + i as f32).sin();
                let fy = 0.13 + u * (0.11 + v * 0.48) + 0.008 * (secs * 0.7 + i as f32 * 1.4).cos();
                let tw = 0.45 + 0.55 * (secs * 1.8 + i as f32).sin().abs();
                dot(w, c.p(fx, fy), 1.0 + rnd(i, 4712) * 1.6, hsla(0.12, 0.55, 0.94, 0.42 * tw * (1.0 - u) * k));
            }
            // Bingkai pita film (filmstrip berlubang perforasi kotak) samar di tepi ekstrem kiri & kanan
            let strip_c = hsla(0.64, 0.18, if dark { 0.28 } else { 0.34 }, if dark { 0.34 } else { 0.18 } * k);
            let perf_c = hsla(0.12, 0.25, if dark { 0.78 } else { 0.92 }, if dark { 0.28 } else { 0.26 } * k);
            for sx in [0.0f32, 0.974] {
                w.paint_quad(fill(Bounds::new(c.p(sx, 0.0), size(px(bw * 0.026), px(bh))), strip_c));
                let rows = 16;
                for r in 0..rows {
                    let py = ((r as f32 / rows as f32) * 1.08 + secs * 0.015).rem_euclid(1.08) - 0.04;
                    w.paint_quad(fill(Bounds::new(c.p(sx + 0.006, py), size(px(bw * 0.014), px(bh * 0.032))), perf_c).corner_radii(px(1.5)));
                }
            }
            // Lampu gantung taman hangat di atas
            c.string_lights(w, 0.035, 0.045, 11, hsla(0.11, 0.92, 0.74, 0.72 * k), false);
            // Bukit rendah, pohon pinus & 2 mobil klasik di sudut kanan bawah
            let land = hsla(0.64, 0.3, if dark { 0.14 } else { 0.34 }, if dark { 0.58 } else { 0.26 } * k);
            c.hill(w, 0.16, 0.26, 0.15, land);
            c.hill(w, 0.84, 0.3, 0.16, land);
            c.pine(w, 0.065, 0.24, hsla(0.45, 0.3, if dark { 0.2 } else { 0.34 }, 0.56 * k));
            c.pine(w, 0.12, 0.19, hsla(0.45, 0.3, if dark { 0.22 } else { 0.36 }, 0.52 * k));
            c.pine(w, 0.94, 0.21, hsla(0.45, 0.3, if dark { 0.2 } else { 0.34 }, 0.54 * k));
            let car_col = hsla(0.66, 0.24, if dark { 0.18 } else { 0.28 }, 0.76 * k);
            let tail_l = hsla(0.99, 0.92, 0.56, 0.78 * k);
            for (cx, cy, sc) in [(0.785f32, 0.895f32, 0.86f32), (0.885, 0.915, 1.0)] {
                let cw = 0.095 * sc;
                let ch = 0.036 * sc;
                // Bodi bawah & atap kabin retro
                w.paint_quad(fill(Bounds::new(c.p(cx - cw * 0.5, cy), size(px(bw * cw), px(bh * ch))), car_col).corner_radii(px(5.0)));
                poly(w, &[c.p(cx - cw * 0.32, cy), c.p(cx - cw * 0.18, cy - ch * 0.82), c.p(cx + cw * 0.2, cy - ch * 0.82), c.p(cx + cw * 0.36, cy)], car_col);
                // Roda
                dot(w, c.p(cx - cw * 0.3, cy + ch), 5.5 * sc, hsla(0.0, 0.0, 0.08, 0.8 * k));
                dot(w, c.p(cx + cw * 0.3, cy + ch), 5.5 * sc, hsla(0.0, 0.0, 0.08, 0.8 * k));
                // Lampu belakang merah redup menyala
                let tl = c.p(cx + cw * 0.47, cy + ch * 0.35);
                c.glow(w, tl, 11.0 * sc, Hsla { a: 0.36 * k, ..tail_l });
                dot(w, tl, 2.4 * sc, tail_l);
            }
        }
        _ => return false,
    }
    true
}
