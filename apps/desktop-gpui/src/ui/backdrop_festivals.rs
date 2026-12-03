//! Adegan latar kategori Hari Perayaan & Festival (20 adegan baru).
use super::{clear, dot, ellipse, poly, rnd, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::NewYear => {
            c.sky(w, hsla(0.68, 0.55, if dark { 0.2 } else { 0.55 }, 0.22 * k), 0.72);
            c.stars(w, 60, 0.55, 0.5, 200);
            // jam tengah malam di kanan atas
            let clk = c.p(0.87, 0.16);
            let cr = m * 0.06;
            let gold = hsla(0.12, 0.85, if dark { 0.68 } else { 0.5 }, 1.);
            c.glow(w, clk, cr * 2.4, Hsla { a: 0.28 * k, ..gold });
            let cb = Bounds::new(point(clk.x - px(cr), clk.y - px(cr)), size(px(cr * 2.), px(cr * 2.)));
            w.paint_quad(fill(cb, Hsla { a: 0.14 * k, ..gold }).corner_radii(px(cr)).border_widths(px(2.)).border_color(Hsla { a: 0.5 * k, ..gold }));
            let mut pb = PathBuilder::stroke(px(2.));
            pb.move_to(clk);
            pb.line_to(point(clk.x, clk.y - px(cr * 0.65)));
            let ang = -std::f32::consts::FRAC_PI_2 + 0.08 * (secs * 0.5).sin();
            pb.move_to(clk);
            pb.line_to(point(clk.x + px(ang.cos() * cr * 0.45), clk.y + px(ang.sin() * cr * 0.45)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, Hsla { a: 0.65 * k, ..gold });
            }
            c.string_lights(w, 0.02, 0.05, 16, gold, false);
            c.confetti(w, 42, 205);
            c.ground(w, hsla(0.12, 0.6, if dark { 0.35 } else { 0.65 }, 0.16 * k), 0.1);
        }
        Scene::Eid => {
            c.sky(w, hsla(0.45, 0.55, if dark { 0.2 } else { 0.55 }, 0.22 * k), 0.68);
            c.stars(w, 55, 0.55, 0.48, 210);
            let gold = hsla(0.12, 0.82, if dark { 0.7 } else { 0.52 }, 1.);
            c.crescent(w, 0.86, 0.15, m * 0.048, Hsla { a: 0.72 * k, ..gold });
            // ketupat gantung di kiri atas & kanan atas
            let green1 = hsla(0.36, 0.55, if dark { 0.5 } else { 0.42 }, 0.55 * k);
            let green2 = hsla(0.14, 0.7, if dark { 0.65 } else { 0.52 }, 0.55 * k);
            c.ketupat(w, 0.09, 0.16, m * 0.04, green1, green2, 0.0);
            c.ketupat(w, 0.16, 0.22, m * 0.03, green2, green1, 1.3);
            c.ketupat(w, 0.93, 0.25, m * 0.032, green1, green2, 2.1);
            // siluet kubah masjid & menara di tepi kiri dan kanan bawah
            let mosq = hsla(0.46, 0.35, if dark { 0.3 } else { 0.48 }, 0.32 * k);
            c.dome_sil(w, 0.08, 1.0, 0.14, 0.16, mosq);
            c.dome_sil(w, 0.91, 1.0, 0.15, 0.18, mosq);
            // menara tipis
            w.paint_quad(fill(Bounds::new(c.p(0.17, 0.78), size(px(bw * 0.016), px(bh * 0.22))), vgrad(mosq, clear(mosq))));
            poly(w, &[c.p(0.165, 0.78), c.p(0.178, 0.72), c.p(0.191, 0.78)], mosq);
            c.ground(w, hsla(0.45, 0.4, if dark { 0.2 } else { 0.55 }, 0.16 * k), 0.1);
        }
        Scene::Ramadan => {
            c.sky(w, hsla(0.66, 0.58, if dark { 0.18 } else { 0.52 }, 0.24 * k), 0.75);
            c.stars(w, 70, 0.6, 0.5, 220);
            let gold = hsla(0.11, 0.88, if dark { 0.7 } else { 0.55 }, 1.);
            c.crescent(w, 0.14, 0.15, m * 0.045, Hsla { a: 0.75 * k, ..gold });
            // lentera fanoos gantung di kiri & kanan atas
            let body = hsla(0.09, 0.7, if dark { 0.55 } else { 0.48 }, 0.55 * k);
            let gl = Hsla { a: 0.38 * k, ..gold };
            c.lantern(w, 0.84, 0.17, m * 0.042, body, gl, 0.2);
            c.lantern(w, 0.92, 0.24, m * 0.034, body, gl, 1.5);
            c.lantern(w, 0.06, 0.26, m * 0.032, body, gl, 2.6);
            c.fireflies(w, 18, 0.5, 0.9, Hsla { a: 0.5 * k, ..gold }, 225);
            c.ground(w, hsla(0.66, 0.4, if dark { 0.18 } else { 0.5 }, 0.18 * k), 0.1);
        }
        Scene::LunarNewYear => {
            c.sky(w, hsla(0.99, 0.6, if dark { 0.22 } else { 0.62 }, 0.22 * k), 0.65);
            let red = hsla(0.0, 0.82, if dark { 0.5 } else { 0.48 }, 0.55 * k);
            let gold = hsla(0.12, 0.9, if dark { 0.65 } else { 0.52 }, 0.45 * k);
            // lampion merah bergoyang di kedua sudut atas
            c.lantern(w, 0.08, 0.16, m * 0.05, red, gold, 0.0);
            c.lantern(w, 0.17, 0.22, m * 0.038, red, gold, 1.1);
            c.lantern(w, 0.92, 0.16, m * 0.05, red, gold, 2.0);
            c.lantern(w, 0.83, 0.22, m * 0.038, red, gold, 3.1);
            // atap pagoda kecil di tepi bawah
            let roof = hsla(0.01, 0.45, if dark { 0.32 } else { 0.45 }, 0.32 * k);
            c.pagoda_roof(w, 0.1, 0.9, 0.18, 0.05, roof);
            c.pagoda_roof(w, 0.9, 0.9, 0.18, 0.05, roof);
            // percik emas halus naik
            c.rising(w, 26, 0.03, 0.05, 1.2, 1.8, Hsla { a: 0.5 * k, ..gold }, 230);
            c.ground(w, hsla(0.02, 0.55, if dark { 0.25 } else { 0.6 }, 0.16 * k), 0.09);
        }
        Scene::Christmas => {
            c.sky(w, hsla(0.62, 0.5, if dark { 0.2 } else { 0.58 }, 0.22 * k), 0.7);
            c.stars(w, 45, 0.45, 0.42, 240);
            // bintang utara berkilau di kanan atas
            let star = hsla(0.13, 0.9, 0.78, 0.75 * k);
            c.glow(w, c.p(0.86, 0.14), m * 0.1, Hsla { a: 0.3 * k, ..star });
            c.star_sparkle(w, c.p(0.86, 0.14), m * 0.045, star);
            // pohon natal berhias lampu di tepi kiri & kanan
            let pine = hsla(0.38, 0.45, if dark { 0.34 } else { 0.38 }, 0.4 * k);
            for (fx, hgt, off) in [(0.08f32, 0.28f32, 0u32), (0.92, 0.26, 20)] {
                c.pine(w, fx, hgt, pine);
                c.star_sparkle(w, c.p(fx, 1. - hgt - 0.01), m * 0.018, star);
                for i in 0..7u32 {
                    let t = (i as f32 + 0.5) / 7.;
                    let ox = fx + (rnd(i + off, 241) - 0.5) * 0.06 * t;
                    let oy = 1. - hgt + t * hgt * 0.85;
                    let tw = 0.6 + 0.4 * (secs * 1.5 + i as f32).sin();
                    let col = hsla([0.0, 0.12, 0.55, 0.33][i as usize % 4], 0.85, 0.65, 0.65 * tw * k);
                    dot(w, c.p(ox, oy), 2.5, col);
                }
            }
            let flake = if dark { hsla(0.6, 0.2, 0.96, 0.5 * k) } else { hsla(0.6, 0.3, 0.55, 0.45 * k) };
            c.falling(w, ((bw * bh) / 10000.).clamp(28., 110.) as u32, 0.035, 0.05, 1.0, 1.8, 0.014, flake, 245);
            c.ground(w, hsla(0.6, 0.2, if dark { 0.85 } else { 0.96 }, 0.2 * k), 0.08);
        }
        Scene::Independence => {
            c.sky(w, hsla(0.56, 0.6, if dark { 0.28 } else { 0.68 }, 0.2 * k), 0.6);
            let red = hsla(0.0, 0.85, if dark { 0.52 } else { 0.48 }, 0.52 * k);
            let white = hsla(0.0, 0.0, if dark { 0.94 } else { 0.98 }, if dark { 0.48 * k } else { 0.72 });
            let pole = hsla(0.08, 0.25, if dark { 0.6 } else { 0.45 }, 0.45 * k);
            // bendera merah putih berkibar di tepi kiri & kanan
            c.flag_wave(w, 0.05, 0.14, 0.13, 0.09, red, white, pole);
            c.flag_wave(w, 0.82, 0.18, 0.12, 0.08, red, white, pole);
            // konfeti merah & putih melayang di tepi dan atas
            for i in 0..32u32 {
                let speed = 0.03 + rnd(i, 251) * 0.04;
                let fy = (rnd(i, 252) + secs * speed) % 1.06 - 0.03;
                let raw = rnd(i, 253);
                let fx = if raw < 0.4 { raw * 0.55 } else if raw > 0.6 { 0.78 + (raw - 0.6) * 0.55 } else { raw };
                if fx > 0.22 && fx < 0.78 && fy > 0.24 {
                    continue;
                }
                let col = if i % 2 == 0 { red } else { white };
                let spin = (secs * 1.6 + i as f32).sin().abs().max(0.3);
                ellipse(w, c.p(fx, fy), 3.5 * spin, 2.2, col);
            }
            c.ground(w, hsla(0.0, 0.5, if dark { 0.3 } else { 0.65 }, 0.14 * k), 0.08);
        }
        Scene::Vesak => {
            c.sky(w, hsla(0.68, 0.5, if dark { 0.18 } else { 0.54 }, 0.24 * k), 0.72);
            c.stars(w, 55, 0.5, 0.45, 260);
            let moon = hsla(0.13, 0.45, if dark { 0.9 } else { 0.72 }, 0.7 * k);
            c.sun_orb(w, 0.86, 0.14, m * 0.044, moon);
            // lampion terbang naik perlahan di tepi kiri & kanan
            let warm = hsla(0.09, 0.9, 0.65, 1.);
            for i in 0..18u32 {
                let side = if i % 2 == 0 { 0.04 + rnd(i, 261) * 0.18 } else { 0.78 + rnd(i, 261) * 0.18 };
                let speed = 0.02 + rnd(i, 262) * 0.025;
                let fy = 1.05 - (rnd(i, 263) + secs * speed) % 1.15;
                let fx = side + 0.012 * (secs * 0.6 + i as f32).sin();
                let sz = 5. + rnd(i, 264) * 5.;
                let pt = c.p(fx, fy);
                c.glow(w, pt, sz * 2.2, Hsla { a: 0.22 * k, ..warm });
                ellipse(w, pt, sz * 0.7, sz, Hsla { a: 0.55 * k, ..warm });
            }
            // siluet stupa di tepi bawah kanan
            let stupa = hsla(0.65, 0.25, if dark { 0.3 } else { 0.45 }, 0.34 * k);
            c.dome_sil(w, 0.9, 1.0, 0.14, 0.15, stupa);
            poly(w, &[c.p(0.892, 0.85), c.p(0.9, 0.77), c.p(0.908, 0.85)], stupa);
            c.ground(w, hsla(0.09, 0.45, if dark { 0.25 } else { 0.6 }, 0.14 * k), 0.08);
        }
        Scene::Nyepi => {
            c.sky(w, hsla(0.66, 0.6, if dark { 0.12 } else { 0.48 }, 0.24 * k), 0.8);
            // pita galaksi Bima Sakti diagonal samar
            let band = hsla(0.65, 0.55, if dark { 0.55 } else { 0.62 }, 0.09 * k);
            for i in 0..14u32 {
                let t = i as f32 / 13.;
                ellipse(w, c.p(0.05 + t * 0.9, 0.36 - t * 0.26), bw * 0.1, bh * 0.05, band);
            }
            c.stars(w, ((bw * bh) / 7500.).clamp(50., 160.) as u32, 0.68, 0.65, 270);
            // siluet gapura pura Bali di tepi kiri & kanan
            let temple = hsla(0.66, 0.25, if dark { 0.26 } else { 0.42 }, 0.35 * k);
            for fx in [0.07f32, 0.93] {
                for tier in 0..4 {
                    let tf = tier as f32;
                    let wf = 0.09 - tf * 0.015;
                    let fy = 0.96 - tf * 0.042;
                    poly(w, &[c.p(fx - wf * 0.5, fy), c.p(fx, fy - 0.036), c.p(fx + wf * 0.5, fy)], temple);
                }
            }
            c.fireflies(w, 16, 0.6, 0.92, hsla(0.15, 0.85, 0.72, 0.55 * k), 275);
            c.ground(w, hsla(0.65, 0.3, if dark { 0.15 } else { 0.45 }, 0.16 * k), 0.09);
        }
        Scene::Diwali => {
            c.sky(w, hsla(0.76, 0.55, if dark { 0.2 } else { 0.55 }, 0.22 * k), 0.7);
            c.stars(w, 40, 0.45, 0.4, 280);
            let gold = hsla(0.1, 0.92, 0.62, 1.);
            let mag = hsla(0.9, 0.7, if dark { 0.58 } else { 0.52 }, 0.28 * k);
            // ornamen rangoli lembut di sudut kiri atas & kanan atas
            for (fx, fy) in [(0.08f32, 0.16f32), (0.92, 0.16)] {
                let pt = c.p(fx, fy);
                c.glow(w, pt, m * 0.09, Hsla { a: 0.22 * k, ..gold });
                for a_i in 0..8 {
                    let a = a_i as f32 * std::f32::consts::TAU / 8. + secs * 0.08;
                    ellipse(w, point(pt.x + px(a.cos() * m * 0.03), pt.y + px(a.sin() * m * 0.03)), m * 0.016, m * 0.01, mag);
                }
            }
            // deretan lampu diya di tepi kiri & kanan bawah
            for fx in [0.05f32, 0.11, 0.17, 0.83, 0.89, 0.95] {
                let pt = c.p(fx, 0.93);
                let flick = 0.85 + 0.15 * (secs * 3. + fx * 20.).sin();
                c.glow(w, point(pt.x, pt.y - px(8.)), m * 0.055 * flick, Hsla { a: 0.32 * k, ..gold });
                ellipse(w, pt, 10., 4.5, hsla(0.05, 0.6, 0.45, 0.55 * k));
                ellipse(w, point(pt.x, pt.y - px(7.)), 3.5, 6.5 * flick, Hsla { a: 0.72 * k, ..gold });
            }
            c.rising(w, 22, 0.025, 0.04, 1.0, 1.6, Hsla { a: 0.48 * k, ..gold }, 285);
            c.ground(w, hsla(0.08, 0.6, if dark { 0.28 } else { 0.62 }, 0.16 * k), 0.1);
        }
        Scene::Halloween => {
            c.sky(w, hsla(0.75, 0.55, if dark { 0.18 } else { 0.52 }, 0.24 * k), 0.72);
            // bulan purnama oranye di kanan atas
            let moon = hsla(0.08, 0.85, if dark { 0.64 } else { 0.56 }, 0.58 * k);
            c.sun_orb(w, 0.86, 0.16, m * 0.055, moon);
            // kelelawar terbang pelan di sepertiga atas
            let bat = hsla(0.76, 0.3, if dark { 0.16 } else { 0.25 }, 0.48 * k);
            for i in 0..4u32 {
                let fx = (0.06 + i as f32 * 0.24 + secs * 0.025) % 1.05 - 0.02;
                let fy = 0.1 + rnd(i, 291) * 0.14 + 0.015 * (secs * 2. + i as f32).sin();
                c.bird(w, fx, fy, 7. + rnd(i, 292) * 3., 0.35 + 0.35 * (secs * 5. + i as f32).sin(), bat);
            }
            // labu menyala di kiri & kanan bawah
            let pump = hsla(0.07, 0.82, if dark { 0.52 } else { 0.48 }, 0.52 * k);
            let glow_c = hsla(0.11, 0.95, 0.65, 0.32 * k);
            for (fx, r) in [(0.09f32, m * 0.036), (0.91, m * 0.032)] {
                let pt = c.p(fx, 0.92);
                c.glow(w, pt, r * 2.6, glow_c);
                ellipse(w, pt, r * 1.15, r * 0.85, pump);
                dot(w, point(pt.x - px(r * 0.35), pt.y - px(r * 0.12)), r * 0.16, hsla(0.13, 0.95, 0.72, 0.75 * k));
                dot(w, point(pt.x + px(r * 0.35), pt.y - px(r * 0.12)), r * 0.16, hsla(0.13, 0.95, 0.72, 0.75 * k));
            }
            c.ground(w, hsla(0.76, 0.4, if dark { 0.18 } else { 0.48 }, 0.18 * k), 0.1);
        }
        Scene::Valentine => {
            c.sky(w, hsla(0.95, 0.65, if dark { 0.3 } else { 0.82 }, 0.22 * k), 0.65);
            let pink = hsla(0.95, 0.75, if dark { 0.72 } else { 0.68 }, 0.45 * k);
            c.cloud(w, 0.14, 0.12, bw * 0.11, bh * 0.05, Hsla { a: 0.22 * k, ..pink });
            c.cloud(w, 0.86, 0.15, bw * 0.12, bh * 0.055, Hsla { a: 0.22 * k, ..pink });
            // hati kecil naik perlahan di tepi kiri & kanan
            for i in 0..22u32 {
                let side = if i % 2 == 0 { 0.03 + rnd(i, 301) * 0.18 } else { 0.79 + rnd(i, 301) * 0.18 };
                let fy = 1.05 - (rnd(i, 302) + secs * (0.025 + rnd(i, 303) * 0.03)) % 1.1;
                let fx = side + 0.012 * (secs * 0.9 + i as f32).sin();
                let r = 2.8 + rnd(i, 304) * 2.4;
                let pt = c.p(fx, fy);
                let col = hsla(0.94 + rnd(i, 305) * 0.05, 0.78, if dark { 0.68 } else { 0.58 }, 0.48 * k);
                dot(w, point(pt.x - px(r * 0.45), pt.y), r * 0.6, col);
                dot(w, point(pt.x + px(r * 0.45), pt.y), r * 0.6, col);
                poly(w, &[point(pt.x - px(r), pt.y + px(r * 0.15)), point(pt.x + px(r), pt.y + px(r * 0.15)), point(pt.x, pt.y + px(r * 1.25))], col);
            }
            c.ground(w, hsla(0.95, 0.55, if dark { 0.4 } else { 0.82 }, 0.16 * k), 0.09);
        }
        Scene::Easter => {
            c.sky(w, hsla(0.55, 0.65, if dark { 0.32 } else { 0.75 }, 0.2 * k), 0.58);
            c.cloud(w, 0.16, 0.12, bw * 0.1, bh * 0.045, hsla(0.55, 0.2, 0.95, 0.22 * k));
            c.cloud(w, 0.84, 0.14, bw * 0.11, bh * 0.05, hsla(0.55, 0.2, 0.95, 0.22 * k));
            let hill = hsla(0.34, 0.48, if dark { 0.34 } else { 0.55 }, 0.26 * k);
            c.hill(w, 0.08, 0.24, 0.14, hill);
            c.hill(w, 0.92, 0.24, 0.15, hill);
            // tulip warna pastel di tepi kiri & kanan
            for (i, fx) in [0.04f32, 0.09, 0.14, 0.86, 0.91, 0.96].into_iter().enumerate() {
                let stem = hsla(0.34, 0.5, if dark { 0.45 } else { 0.4 }, 0.45 * k);
                let top = c.p(fx + 0.005 * (secs + i as f32).sin(), 0.86 - rnd(i as u32, 311) * 0.04);
                let mut pb = PathBuilder::stroke(px(2.));
                pb.move_to(c.p(fx, 0.99));
                pb.line_to(top);
                if let Ok(path) = pb.build() {
                    w.paint_path(path, stem);
                }
                let fl = hsla([0.95, 0.13, 0.78, 0.05, 0.52, 0.88][i], 0.72, if dark { 0.68 } else { 0.62 }, 0.55 * k);
                ellipse(w, top, 5., 7., fl);
            }
            c.butterfly_small(w, 0.14 + 0.03 * (secs * 0.5).sin(), 0.72 + 0.02 * (secs * 0.9).cos(), 6., 0.0, hsla(0.14, 0.85, 0.65, 0.55 * k));
            c.butterfly_small(w, 0.85 + 0.03 * (secs * 0.45).cos(), 0.68 + 0.02 * (secs * 0.8).sin(), 5.5, 2.0, hsla(0.82, 0.75, 0.72, 0.55 * k));
            c.ground(w, hill, 0.09);
        }
        Scene::Tanabata => {
            c.sky(w, hsla(0.64, 0.58, if dark { 0.18 } else { 0.52 }, 0.24 * k), 0.75);
            c.stars(w, 90, 0.6, 0.55, 320);
            // batang bambu & kertas tanzaku warna-warni di kedua tepi
            let bam = hsla(0.35, 0.45, if dark { 0.42 } else { 0.38 }, 0.42 * k);
            for (fx, lean) in [(0.06f32, 0.05f32), (0.94, -0.05)] {
                let mut pb = PathBuilder::stroke(px(5.));
                pb.move_to(c.p(fx, 1.0));
                pb.curve_to(c.p(fx + lean, 0.18), c.p(fx + lean * 0.3, 0.55));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, bam);
                }
                for t in 0..4u32 {
                    let ty = 0.24 + t as f32 * 0.14;
                    let tx = fx + lean * (1. - ty) + (if lean > 0. { 0.02 } else { -0.03 });
                    let sway = 0.006 * (secs * 1.1 + t as f32).sin();
                    let col = hsla([0.0, 0.13, 0.55, 0.82][t as usize], 0.75, if dark { 0.65 } else { 0.58 }, 0.5 * k);
                    w.paint_quad(fill(Bounds::new(c.p(tx + sway, ty), size(px(8.), px(22.))), col).corner_radii(px(1.5)));
                }
            }
            c.ground(w, hsla(0.64, 0.4, if dark { 0.18 } else { 0.48 }, 0.16 * k), 0.08);
        }
        Scene::MidAutumn => {
            c.sky(w, hsla(0.64, 0.52, if dark { 0.2 } else { 0.54 }, 0.22 * k), 0.7);
            c.stars(w, 45, 0.5, 0.42, 330);
            // bulan purnama besar berkilau di kanan atas
            let moon = hsla(0.12, 0.75, if dark { 0.82 } else { 0.68 }, 0.68 * k);
            c.sun_orb(w, 0.84, 0.17, m * 0.065, moon);
            // awan tipis melintas pelan di dekat bulan
            let cl = hsla(0.12, 0.35, if dark { 0.78 } else { 0.92 }, 0.2 * k);
            c.cloud(w, 0.78 + 0.03 * (secs * 0.2).sin(), 0.21, bw * 0.08, bh * 0.025, cl);
            // lampion air hangat di kiri/kanan bawah
            let warm = hsla(0.08, 0.88, 0.62, 0.55 * k);
            for (fx, ph) in [(0.08f32, 0.0f32), (0.16, 1.4), (0.84, 2.2), (0.92, 3.3)] {
                let pt = c.p(fx + 0.008 * (secs * 0.5 + ph).sin(), 0.91);
                c.glow(w, pt, m * 0.05, Hsla { a: 0.25 * k, ..warm });
                ellipse(w, pt, 8., 5., warm);
            }
            c.wave(w, 0.88, 0.008, 12., 0.4, 0., hsla(0.6, 0.45, if dark { 0.32 } else { 0.52 }, 0.22 * k));
        }
        Scene::Thanksgiving => {
            c.sky(w, hsla(0.08, 0.65, if dark { 0.28 } else { 0.72 }, 0.2 * k), 0.58);
            let sun = hsla(0.09, 0.85, if dark { 0.65 } else { 0.58 }, 0.48 * k);
            c.sun_orb(w, 0.14, 0.18, m * 0.048, sun);
            // pohon maple di tepi + lumbung kecil di kanan bawah
            let trunk = hsla(0.06, 0.35, if dark { 0.36 } else { 0.38 }, 0.42 * k);
            let maple = hsla(0.05, 0.75, if dark { 0.52 } else { 0.5 }, 0.36 * k);
            c.tree(w, 0.07, 0.34, trunk, maple, 340);
            let barn = hsla(0.01, 0.55, if dark { 0.38 } else { 0.45 }, 0.34 * k);
            w.paint_quad(fill(Bounds::new(c.p(0.85, 0.87), size(px(bw * 0.11), px(bh * 0.13))), vgrad(barn, clear(barn))));
            poly(w, &[c.p(0.835, 0.87), c.p(0.905, 0.8), c.p(0.975, 0.87)], barn);
            c.petals(w, 30, hsla(0.06, 0.78, if dark { 0.6 } else { 0.52 }, 0.5 * k), 345);
            c.ground(w, hsla(0.08, 0.5, if dark { 0.3 } else { 0.6 }, 0.18 * k), 0.1);
        }
        Scene::EarthDay => {
            c.sky(w, hsla(0.52, 0.65, if dark { 0.3 } else { 0.72 }, 0.2 * k), 0.58);
            c.rays(w, 0.08, 3, 0.12, hsla(0.14, 0.75, 0.8, 0.07 * k));
            let leaf = hsla(0.35, 0.58, if dark { 0.48 } else { 0.42 }, 0.45 * k);
            let stem = hsla(0.33, 0.45, if dark { 0.38 } else { 0.35 }, 0.45 * k);
            // tunas daun besar di tepi kiri & kanan bawah
            for (fx, dir) in [(0.08f32, 1.0f32), (0.92, -1.0)] {
                let sway = 0.008 * (secs * 0.9 + dir).sin();
                let top = c.p(fx + sway, 0.78);
                let mut pb = PathBuilder::stroke(px(4.));
                pb.move_to(c.p(fx, 1.0));
                pb.curve_to(top, c.p(fx + dir * 0.01, 0.9));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, stem);
                }
                ellipse(w, point(top.x + px(dir * 14.), top.y - px(4.)), 16., 8., leaf);
                ellipse(w, point(top.x - px(dir * 12.), top.y + px(2.)), 13., 7., leaf);
            }
            c.rising(w, 24, 0.02, 0.03, 1.2, 1.6, hsla(0.25, 0.7, 0.75, 0.45 * k), 350);
            c.ground(w, hsla(0.35, 0.5, if dark { 0.28 } else { 0.55 }, 0.18 * k), 0.1);
        }
        Scene::Birthday => {
            c.sky(w, hsla(0.84, 0.5, if dark { 0.28 } else { 0.8 }, 0.18 * k), 0.58);
            let str_c = hsla(0.0, 0.0, if dark { 0.75 } else { 0.45 }, 0.35 * k);
            // balon melayang pelan di tepi kiri & kanan
            let specs = [
                (0.07f32, 0.28f32, 0.96f32, 0.0f32),
                (0.14, 0.36, 0.54, 1.2),
                (0.86, 0.34, 0.12, 2.1),
                (0.93, 0.25, 0.78, 3.0),
            ];
            for (fx, fy, hue, ph) in specs {
                let by = fy + 0.018 * (secs * 0.9 + ph).sin();
                let col = hsla(hue, 0.72, if dark { 0.62 } else { 0.62 }, 0.45 * k);
                c.balloon(w, fx, by, m * 0.032, m * 0.04, col, str_c);
            }
            c.confetti(w, 36, 360);
            c.ground(w, hsla(0.12, 0.45, if dark { 0.32 } else { 0.75 }, 0.14 * k), 0.08);
        }
        Scene::Carnival => {
            c.sky(w, hsla(0.72, 0.52, if dark { 0.22 } else { 0.58 }, 0.22 * k), 0.68);
            c.string_lights(w, 0.02, 0.06, 18, hsla(0.12, 0.9, 0.68, 1.), true);
            // bianglala berputar pelan di kanan bawah
            let fc = c.p(0.88, 0.78);
            let fr = m * 0.14;
            let wheel_c = hsla(0.1, 0.75, if dark { 0.65 } else { 0.5 }, 0.38 * k);
            let wb = Bounds::new(point(fc.x - px(fr), fc.y - px(fr)), size(px(fr * 2.), px(fr * 2.)));
            w.paint_quad(fill(wb, gpui::transparent_black()).corner_radii(px(fr)).border_widths(px(2.)).border_color(wheel_c));
            let mut pb = PathBuilder::stroke(px(1.2));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8. + secs * 0.22;
                let tip = point(fc.x + px(a.cos() * fr), fc.y + px(a.sin() * fr));
                pb.move_to(fc);
                pb.line_to(tip);
                dot(w, tip, 4., hsla(i as f32 / 8., 0.8, 0.65, 0.55 * k));
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, wheel_c);
            }
            // tenda sirkus di kiri bawah
            poly(w, &[c.p(0.02, 0.98), c.p(0.1, 0.8), c.p(0.18, 0.98)], hsla(0.0, 0.7, if dark { 0.48 } else { 0.52 }, 0.34 * k));
            c.ground(w, hsla(0.72, 0.4, if dark { 0.2 } else { 0.55 }, 0.16 * k), 0.09);
        }
        Scene::LanternFest => {
            c.sky(w, hsla(0.65, 0.55, if dark { 0.17 } else { 0.5 }, 0.24 * k), 0.75);
            c.stars(w, 50, 0.5, 0.45, 370);
            let warm = hsla(0.08, 0.92, 0.64, 1.);
            // banyak lampion langit melayang di tepi kiri, kanan, dan sepertiga atas
            for i in 0..26u32 {
                let raw = rnd(i, 371);
                let fx = if raw < 0.42 { 0.03 + raw * 0.45 } else if raw > 0.58 { 0.78 + (raw - 0.58) * 0.45 } else { raw };
                let speed = 0.018 + rnd(i, 372) * 0.028;
                let mut fy = 1.06 - (rnd(i, 373) + secs * speed) % 1.15;
                if fx > 0.22 && fx < 0.78 {
                    fy = (fy * 0.28).min(0.24);
                }
                let drift = 0.012 * (secs * 0.5 + i as f32).sin();
                let sz = 4. + rnd(i, 374) * 6.;
                let pt = c.p(fx + drift, fy);
                c.glow(w, pt, sz * 2.4, Hsla { a: 0.2 * k, ..warm });
                ellipse(w, pt, sz * 0.72, sz, Hsla { a: 0.55 * k, ..warm });
            }
            c.ground(w, hsla(0.08, 0.55, if dark { 0.22 } else { 0.55 }, 0.16 * k), 0.09);
        }
        Scene::Graduation => {
            c.sky(w, hsla(0.62, 0.55, if dark { 0.24 } else { 0.62 }, 0.2 * k), 0.64);
            let navy = hsla(0.64, 0.45, if dark { 0.35 } else { 0.38 }, 0.45 * k);
            let gold = hsla(0.12, 0.85, if dark { 0.68 } else { 0.52 }, 0.6 * k);
            // topi wisuda melayang pelan di sudut kiri atas & kanan atas
            for (i, (bx, by)) in [(0.1f32, 0.18f32), (0.89, 0.16), (0.16, 0.28)].into_iter().enumerate() {
                let fy = by + 0.018 * (secs * 0.9 + i as f32 * 1.4).sin();
                let pt = c.p(bx, fy);
                let sz = m * 0.032;
                poly(w, &[point(pt.x, pt.y - px(sz * 0.45)), point(pt.x + px(sz), pt.y), point(pt.x, pt.y + px(sz * 0.45)), point(pt.x - px(sz), pt.y)], navy);
                w.paint_quad(fill(Bounds::new(point(pt.x - px(sz * 0.45), pt.y + px(sz * 0.2)), size(px(sz * 0.9), px(sz * 0.45))), navy).corner_radii(px(2.)));
                let mut pb = PathBuilder::stroke(px(1.6));
                pb.move_to(pt);
                pb.line_to(point(pt.x + px(sz * 0.85), pt.y + px(sz * 0.75)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, gold);
                }
            }
            c.confetti(w, 30, 380);
            c.ground(w, hsla(0.12, 0.5, if dark { 0.28 } else { 0.65 }, 0.14 * k), 0.08);
        }
        _ => return false,
    }
    true
}
