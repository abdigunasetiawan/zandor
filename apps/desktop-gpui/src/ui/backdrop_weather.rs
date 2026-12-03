//! Adegan latar kategori Situasi, Waktu & Cuaca (20 adegan baru).
use super::{clear, dot, ellipse, poly, rnd, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    match scene {
        Scene::Sunrise => {
            c.sky(w, hsla(0.6, 0.45, if dark { 0.26 } else { 0.7 }, 0.18 * k), 0.52);
            c.ground(w, hsla(0.08, 0.85, if dark { 0.52 } else { 0.66 }, 0.28 * k), 0.55);
            let sun = hsla(0.1, 0.95, 0.66, 0.52 * k);
            let sy = 0.84 - 0.02 * (secs * 0.3).sin();
            c.sun_orb(w, 0.86, sy, m * 0.065, sun);
            c.hill(w, 0.1, 0.28, 0.12, hsla(0.75, 0.3, if dark { 0.26 } else { 0.5 }, 0.22 * k));
            for i in 0..3u32 {
                c.bird(w, 0.14 + i as f32 * 0.035 + 0.015 * (secs * 0.4).sin(), 0.22 + i as f32 * 0.03, 6., 0.3 + 0.3 * (secs * 3.5 + i as f32).sin(), hsla(0.08, 0.35, if dark { 0.82 } else { 0.35 }, 0.45 * k));
            }
        }
        Scene::Morning => {
            c.sky(w, hsla(0.54, 0.72, if dark { 0.3 } else { 0.74 }, 0.22 * k), 0.6);
            c.sun_orb(w, 0.14, 0.15, m * 0.048, hsla(0.13, 0.95, 0.68, 0.48 * k));
            c.rays(w, 0.08, 3, 0.1, hsla(0.14, 0.8, 0.86, 0.06 * k));
            let cl = hsla(0.55, 0.18, if dark { 0.85 } else { 0.98 }, 0.22 * k);
            c.cloud(w, (0.2 + secs * 0.008) % 1.15 - 0.08, 0.16, bw * 0.1, bh * 0.04, cl);
            c.cloud(w, (0.78 + secs * 0.006) % 1.15 - 0.08, 0.12, bw * 0.11, bh * 0.045, cl);
            c.ground(w, hsla(0.35, 0.45, if dark { 0.26 } else { 0.58 }, 0.16 * k), 0.09);
        }
        Scene::Sunny => {
            c.sky(w, hsla(0.56, 0.78, if dark { 0.32 } else { 0.72 }, 0.22 * k), 0.62);
            c.sun_orb(w, 0.86, 0.14, m * 0.056, hsla(0.13, 0.96, 0.64, 0.54 * k));
            let cl = hsla(0.56, 0.15, if dark { 0.88 } else { 0.99 }, 0.24 * k);
            for (i, (bx, by, spd)) in [(0.14f32, 0.14f32, 0.007f32), (0.48, 0.09, 0.005), (0.76, 0.18, 0.009)].into_iter().enumerate() {
                c.cloud(w, (bx + secs * spd) % 1.2 - 0.1, by, bw * (0.09 + i as f32 * 0.015), bh * 0.045, cl);
            }
            c.ground(w, hsla(0.32, 0.48, if dark { 0.28 } else { 0.6 }, 0.16 * k), 0.08);
        }
        Scene::Afternoon => {
            c.sky(w, hsla(0.1, 0.65, if dark { 0.28 } else { 0.74 }, 0.22 * k), 0.62);
            c.sun_orb(w, 0.14, 0.22, m * 0.052, hsla(0.1, 0.9, 0.64, 0.5 * k));
            c.rays(w, 0.1, 4, 0.16, hsla(0.11, 0.85, 0.78, 0.06 * k));
            c.cloud(w, 0.82 - 0.02 * (secs * 0.2).sin(), 0.15, bw * 0.12, bh * 0.05, hsla(0.09, 0.55, if dark { 0.72 } else { 0.9 }, 0.22 * k));
            c.rising(w, 20, 0.015, 0.025, 1.0, 1.5, hsla(0.12, 0.8, 0.78, 0.42 * k), 805);
            c.ground(w, hsla(0.09, 0.55, if dark { 0.28 } else { 0.64 }, 0.18 * k), 0.1);
        }
        Scene::Twilight => {
            c.sky(w, hsla(0.75, 0.55, if dark { 0.22 } else { 0.58 }, 0.24 * k), 0.66);
            c.ground(w, hsla(0.95, 0.65, if dark { 0.44 } else { 0.68 }, 0.24 * k), 0.42);
            c.stars(w, 40, 0.42, 0.45, 810);
            c.crescent(w, 0.86, 0.15, m * 0.036, hsla(0.13, 0.55, 0.9, 0.72 * k));
            c.cloud(w, 0.16 + 0.02 * (secs * 0.15).sin(), 0.2, bw * 0.12, bh * 0.04, hsla(0.88, 0.55, if dark { 0.55 } else { 0.75 }, 0.22 * k));
        }
        Scene::MidnightAurora => {
            c.sky(w, hsla(0.64, 0.65, if dark { 0.12 } else { 0.46 }, 0.26 * k), 0.85);
            c.stars(w, 85, 0.62, 0.55, 815);
            let bands = [(0.44f32, 0.02f32), (0.5, 0.08), (0.76, 0.05), (0.85, 0.12)];
            for (j, (hue, base)) in bands.into_iter().enumerate() {
                let jf = j as f32;
                let mut pb = PathBuilder::fill();
                let steps = 56;
                let top = |s: f32| base + 0.045 * (s * 5.5 + secs * 0.3 + jf * 1.6).sin() + 0.02 * (s * 11. - secs * 0.4 + jf).sin();
                pb.move_to(c.p(0., top(0.)));
                for s in 1..=steps {
                    let fx = s as f32 / steps as f32;
                    pb.line_to(c.p(fx, top(fx)));
                }
                for s in (0..=steps).rev() {
                    let fx = s as f32 / steps as f32;
                    pb.line_to(c.p(fx, top(fx) + 0.18 + 0.04 * (fx * 3.5 + secs * 0.25 + jf).sin()));
                }
                pb.close();
                if let Ok(path) = pb.build() {
                    let col = hsla(hue, 0.8, if dark { 0.52 } else { 0.58 }, if dark { 0.18 } else { 0.14 });
                    w.paint_path(path, vgrad(col, clear(col)));
                }
            }
            c.pine(w, 0.06, 0.22, hsla(0.55, 0.35, if dark { 0.2 } else { 0.38 }, 0.36 * k));
            c.pine(w, 0.94, 0.24, hsla(0.55, 0.35, if dark { 0.2 } else { 0.38 }, 0.36 * k));
            c.ground(w, hsla(0.58, 0.4, if dark { 0.16 } else { 0.48 }, 0.18 * k), 0.1);
        }
        Scene::Cloudy => {
            c.sky(w, hsla(0.6, 0.18, if dark { 0.32 } else { 0.58 }, 0.22 * k), 0.65);
            let cl1 = hsla(0.6, 0.12, if dark { 0.52 } else { 0.68 }, 0.24 * k);
            let cl2 = hsla(0.6, 0.15, if dark { 0.42 } else { 0.58 }, 0.22 * k);
            for i in 0..8u32 {
                let spd = 0.005 + rnd(i, 821) * 0.006;
                let fx = (rnd(i, 822) + secs * spd) % 1.25 - 0.12;
                let fy = 0.06 + rnd(i, 823) * 0.14;
                c.cloud(w, fx, fy, bw * (0.1 + rnd(i, 824) * 0.06), bh * 0.05, if i % 2 == 0 { cl1 } else { cl2 });
            }
            c.ground(w, hsla(0.6, 0.14, if dark { 0.26 } else { 0.55 }, 0.14 * k), 0.08);
        }
        Scene::Thunderstorm => {
            c.sky(w, hsla(0.63, 0.28, if dark { 0.22 } else { 0.45 }, 0.26 * k), 0.68);
            let cl = hsla(0.63, 0.2, if dark { 0.32 } else { 0.46 }, 0.26 * k);
            for i in 0..10u32 {
                c.cloud(w, rnd(i, 831) * 1.1 - 0.05, rnd(i, 832) * 0.08 + 0.02, bw * 0.11, bh * 0.055, cl);
            }
            // kilat sangat lembut & jarang (periode 6.5 dtk, bukan strobo!)
            let cyc = 6.5;
            let ph = (secs % cyc) / cyc;
            if ph < 0.05 {
                let a = (1. - ph / 0.05) * 0.45 * k;
                let bx = if ((secs / cyc) as u32) % 2 == 0 { 0.12 } else { 0.88 };
                let bolt = hsla(0.58, 0.6, 0.92, a);
                c.glow(w, c.p(bx, 0.18), m * 0.16, Hsla { a: a * 0.4, ..bolt });
                let mut pb = PathBuilder::stroke(px(2.));
                pb.move_to(c.p(bx, 0.08));
                pb.line_to(c.p(bx - 0.025, 0.18));
                pb.line_to(c.p(bx + 0.015, 0.22));
                pb.line_to(c.p(bx - 0.015, 0.34));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, bolt);
                }
            }
            let drop = if dark { hsla(0.58, 0.35, 0.82, 0.38 * k) } else { hsla(0.6, 0.35, 0.4, 0.34 * k) };
            c.rain(w, 6000., 0.042, 0.24, 0.72, drop, 835);
            c.ground(w, hsla(0.62, 0.25, 0.42, 0.16 * k), 0.08);
        }
        Scene::Drizzle => {
            c.sky(w, hsla(0.57, 0.25, if dark { 0.3 } else { 0.62 }, 0.18 * k), 0.58);
            let drop = if dark { hsla(0.56, 0.3, 0.84, 0.28 * k) } else { hsla(0.58, 0.35, 0.44, 0.26 * k) };
            c.rain(w, 13000., 0.022, 0.08, 0.38, drop, 840);
            // riak genangan kecil di bawah tepi kiri & kanan
            for i in 0..8u32 {
                let side = if i % 2 == 0 { 0.04 + rnd(i, 841) * 0.18 } else { 0.78 + rnd(i, 841) * 0.18 };
                let ph = (secs * 0.6 + rnd(i, 842) * 3.) % 1.0;
                let rx = 4. + ph * 18.;
                let ry = rx * 0.32;
                let pt = c.p(side, 0.9 + rnd(i, 843) * 0.07);
                let bb = Bounds::new(point(pt.x - px(rx), pt.y - px(ry)), size(px(rx * 2.), px(ry * 2.)));
                w.paint_quad(fill(bb, gpui::transparent_black()).corner_radii(px(rx)).border_widths(px(1.)).border_color(Hsla { a: 0.38 * (1. - ph) * k, ..drop }));
            }
            c.ground(w, hsla(0.58, 0.25, if dark { 0.3 } else { 0.58 }, 0.14 * k), 0.08);
        }
        Scene::Rainbow => {
            c.sky(w, hsla(0.55, 0.65, if dark { 0.3 } else { 0.74 }, 0.2 * k), 0.58);
            // busur pelangi 6 warna tipis lembut melengkung di sepertiga atas
            let hues = [0.0f32, 0.08, 0.15, 0.34, 0.56, 0.78];
            for (j, hue) in hues.into_iter().enumerate() {
                let col = hsla(hue, 0.78, if dark { 0.64 } else { 0.6 }, if dark { 0.16 } else { 0.14 });
                let mut pb = PathBuilder::stroke(px(5.));
                let y_edge = 0.34 + j as f32 * 0.012;
                let y_top = 0.02 + j as f32 * 0.012;
                pb.move_to(c.p(0.06, y_edge));
                pb.curve_to(c.p(0.94, y_edge), c.p(0.5, y_top));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, col);
                }
            }
            let cl = hsla(0.55, 0.15, 0.98, 0.26 * k);
            c.cloud(w, 0.08, 0.34, bw * 0.09, bh * 0.04, cl);
            c.cloud(w, 0.92, 0.34, bw * 0.09, bh * 0.04, cl);
            c.ground(w, hsla(0.34, 0.48, if dark { 0.28 } else { 0.58 }, 0.16 * k), 0.09);
        }
        Scene::Foggy => {
            c.sky(w, hsla(0.58, 0.15, if dark { 0.38 } else { 0.68 }, 0.22 * k), 0.65);
            let fog = hsla(0.58, 0.12, if dark { 0.78 } else { 0.95 }, 0.18 * k);
            for i in 0..8u32 {
                let spd = 0.004 + rnd(i, 851) * 0.005;
                let fx = (rnd(i, 852) + secs * spd) % 1.3 - 0.15;
                let fy = if i < 4 { 0.1 + rnd(i, 853) * 0.12 } else { 0.8 + rnd(i, 853) * 0.14 };
                c.cloud(w, fx, fy, bw * 0.18, bh * 0.055, fog);
            }
            c.ground(w, hsla(0.58, 0.15, if dark { 0.45 } else { 0.8 }, 0.18 * k), 0.14);
        }
        Scene::Windy => {
            c.sky(w, hsla(0.54, 0.52, if dark { 0.28 } else { 0.72 }, 0.2 * k), 0.58);
            // garis embusan angin melengkung di atas & tepi
            let gust = hsla(0.54, 0.25, if dark { 0.85 } else { 0.48 }, 0.26 * k);
            for i in 0..5u32 {
                let ph = (secs * (0.14 + rnd(i, 861) * 0.08) + rnd(i, 862)) % 1.3 - 0.15;
                let fy = if i < 3 { 0.08 + i as f32 * 0.07 } else { 0.72 + (i - 3) as f32 * 0.1 };
                let mut pb = PathBuilder::stroke(px(1.5));
                pb.move_to(c.p(ph, fy));
                pb.curve_to(c.p(ph + 0.16, fy - 0.015), c.p(ph + 0.08, fy + 0.02));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, gust);
                }
            }
            c.petals(w, 28, hsla(0.32, 0.52, if dark { 0.55 } else { 0.44 }, 0.48 * k), 865);
            c.ground(w, hsla(0.34, 0.42, if dark { 0.26 } else { 0.54 }, 0.14 * k), 0.08);
        }
        Scene::Snowstorm => {
            c.sky(w, hsla(0.59, 0.35, if dark { 0.26 } else { 0.68 }, 0.24 * k), 0.68);
            let pine = hsla(0.54, 0.25, if dark { 0.34 } else { 0.45 }, 0.32 * k);
            c.pine(w, 0.05, 0.22, pine);
            c.pine(w, 0.95, 0.24, pine);
            let flake = if dark { hsla(0.58, 0.2, 0.96, 0.58 * k) } else { hsla(0.58, 0.3, 0.52, 0.48 * k) };
            let n = ((bw * bh) / 7500.).clamp(45., 180.) as u32;
            for i in 0..n {
                let spd = 0.14 + rnd(i, 871) * 0.12;
                let fy = (rnd(i, 872) + secs * spd) % 1.08 - 0.04;
                let fx = (rnd(i, 873) + secs * spd * 0.9) % 1.08 - 0.04;
                dot(w, c.p(fx, fy), 1.0 + rnd(i, 874) * 2.0, flake);
            }
            c.ground(w, hsla(0.58, 0.2, if dark { 0.85 } else { 0.97 }, 0.24 * k), 0.1);
        }
        Scene::SolarEclipse => {
            c.sky(w, hsla(0.66, 0.52, if dark { 0.14 } else { 0.44 }, 0.26 * k), 0.76);
            c.stars(w, 55, 0.6, 0.48, 880);
            let ec = c.p(0.85, 0.17);
            let r = m * 0.052;
            let corona = hsla(0.11, 0.92, if dark { 0.72 } else { 0.62 }, (0.55 + 0.08 * (secs * 0.8).sin()) * k);
            c.glow(w, ec, r * 3.0, Hsla { a: 0.42 * k, ..corona });
            dot(w, ec, r * 1.08, corona);
            dot(w, ec, r, hsla(0.66, 0.25, if dark { 0.06 } else { 0.18 }, 0.92));
            c.ground(w, hsla(0.66, 0.35, if dark { 0.16 } else { 0.44 }, 0.16 * k), 0.09);
        }
        Scene::LunarEclipse => {
            c.sky(w, hsla(0.68, 0.45, if dark { 0.14 } else { 0.46 }, 0.24 * k), 0.76);
            c.stars(w, 65, 0.62, 0.5, 885);
            let mc = c.p(0.85, 0.17);
            let r = m * 0.054;
            let blood = hsla(0.02, 0.78, if dark { 0.46 } else { 0.44 }, 0.72 * k);
            c.glow(w, mc, r * 2.8, hsla(0.02, 0.82, 0.52, 0.3 * k));
            dot(w, mc, r, blood);
            c.cloud(w, 0.8 + 0.025 * (secs * 0.2).sin(), 0.22, bw * 0.1, bh * 0.03, hsla(0.02, 0.35, if dark { 0.4 } else { 0.62 }, 0.2 * k));
            c.ground(w, hsla(0.02, 0.4, if dark { 0.18 } else { 0.45 }, 0.16 * k), 0.09);
        }
        Scene::Heatwave => {
            c.sky(w, hsla(0.11, 0.82, if dark { 0.3 } else { 0.74 }, 0.22 * k), 0.6);
            let sun = hsla(0.12, 0.96, 0.62, 0.56 * k);
            c.sun_orb(w, 0.85, 0.15, m * 0.062, sun);
            // garis fatamorgana bergelombang tipis di bagian bawah
            let shimmer = hsla(0.11, 0.75, if dark { 0.72 } else { 0.58 }, 0.24 * k);
            for l in 0..3 {
                let mut pb = PathBuilder::stroke(px(1.5));
                let by = 0.84 + l as f32 * 0.04;
                for s in 0..=36 {
                    let fx = s as f32 / 36.;
                    let pt = c.p(fx, by + 0.006 * (fx * 18. + secs * 1.4 + l as f32 * 2.).sin());
                    if s == 0 {
                        pb.move_to(pt);
                    } else {
                        pb.line_to(pt);
                    }
                }
                if let Ok(path) = pb.build() {
                    w.paint_path(path, shimmer);
                }
            }
            c.ground(w, hsla(0.09, 0.7, if dark { 0.34 } else { 0.68 }, 0.22 * k), 0.14);
        }
        Scene::SpringDew => {
            c.sky(w, hsla(0.42, 0.55, if dark { 0.26 } else { 0.74 }, 0.2 * k), 0.58);
            c.rays(w, 0.08, 3, 0.14, hsla(0.24, 0.75, 0.82, 0.06 * k));
            let leaf = hsla(0.34, 0.58, if dark { 0.44 } else { 0.42 }, 0.42 * k);
            let dew = hsla(0.52, 0.75, 0.9, 1.);
            // daun melengkung berembun di kiri & kanan bawah
            for (fx, dir) in [(0.02f32, 1.0f32), (0.98, -1.0)] {
                for j in 0..3 {
                    let mut pb = PathBuilder::stroke(px(6.));
                    let tip = c.p(fx + dir * (0.12 + j as f32 * 0.02), 0.78 + j as f32 * 0.06);
                    pb.move_to(c.p(fx, 0.96));
                    pb.curve_to(tip, c.p(fx + dir * 0.05, 0.82 + j as f32 * 0.04));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, leaf);
                    }
                    let tw = 0.65 + 0.35 * (secs * 1.4 + j as f32 + dir).sin();
                    c.glow(w, tip, 10., Hsla { a: 0.24 * tw * k, ..dew });
                    dot(w, tip, 3.2, Hsla { a: 0.72 * tw * k, ..dew });
                }
            }
            c.rising(w, 20, 0.018, 0.028, 1.0, 1.5, Hsla { a: 0.45 * k, ..dew }, 890);
            c.ground(w, hsla(0.35, 0.5, if dark { 0.26 } else { 0.58 }, 0.18 * k), 0.09);
        }
        Scene::FullMoon => {
            c.sky(w, hsla(0.64, 0.52, if dark { 0.16 } else { 0.5 }, 0.24 * k), 0.76);
            c.stars(w, 60, 0.55, 0.48, 895);
            let mc = c.p(0.15, 0.17);
            let mr = m * 0.064;
            let moon = hsla(0.13, 0.35, if dark { 0.92 } else { 0.76 }, 0.78 * k);
            c.sun_orb(w, 0.15, 0.17, mr, moon);
            // kawah halus di permukaan bulan
            dot(w, point(mc.x - px(mr * 0.28), mc.y - px(mr * 0.15)), mr * 0.2, hsla(0.13, 0.2, if dark { 0.74 } else { 0.62 }, 0.35 * k));
            dot(w, point(mc.x + px(mr * 0.22), mc.y + px(mr * 0.2)), mr * 0.15, hsla(0.13, 0.2, if dark { 0.74 } else { 0.62 }, 0.35 * k));
            c.cloud(w, (0.1 + secs * 0.008) % 1.2 - 0.1, 0.21, bw * 0.11, bh * 0.032, hsla(0.62, 0.25, if dark { 0.65 } else { 0.82 }, 0.2 * k));
            c.ground(w, hsla(0.64, 0.35, if dark { 0.18 } else { 0.48 }, 0.16 * k), 0.09);
        }
        Scene::StarryRain => {
            c.sky(w, hsla(0.68, 0.56, if dark { 0.16 } else { 0.5 }, 0.24 * k), 0.76);
            c.stars(w, 55, 0.65, 0.45, 900);
            let gold = hsla(0.13, 0.88, if dark { 0.78 } else { 0.56 }, 1.);
            let n = ((bw * bh) / 10000.).clamp(28., 110.) as u32;
            for i in 0..n {
                let spd = 0.05 + rnd(i, 901) * 0.06;
                let fy = (rnd(i, 902) + secs * spd) % 1.08 - 0.04;
                let fx = rnd(i, 903) + 0.01 * (secs * 0.7 + i as f32).sin();
                let pt = c.p(fx, fy);
                let tw = 0.6 + 0.4 * (secs * 1.8 + i as f32).sin();
                dot(w, pt, 1.1 + rnd(i, 904) * 1.4, Hsla { a: 0.58 * tw * k, ..gold });
            }
            c.ground(w, hsla(0.68, 0.4, if dark { 0.18 } else { 0.5 }, 0.15 * k), 0.08);
        }
        Scene::ZenGarden => {
            c.sky(w, hsla(0.11, 0.25, if dark { 0.22 } else { 0.78 }, 0.18 * k), 0.55);
            // pola riak pasir zen melengkung tenang (diam, tanpa animasi)
            let rake = hsla(0.1, 0.25, if dark { 0.52 } else { 0.58 }, 0.22 * k);
            let mut pb = PathBuilder::stroke(px(1.5));
            for l in 0..5 {
                let by = 0.82 + l as f32 * 0.036;
                pb.move_to(c.p(0., by));
                pb.curve_to(c.p(0.5, by), c.p(0.25, by - 0.02));
                pb.curve_to(c.p(1., by), c.p(0.75, by + 0.02));
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, rake);
            }
            // batu zen bertumpuk di tepi kiri & kanan
            let rock = hsla(0.6, 0.08, if dark { 0.42 } else { 0.45 }, 0.42 * k);
            ellipse(w, c.p(0.09, 0.91), 22., 13., rock);
            ellipse(w, c.p(0.09, 0.85), 14., 9., rock);
            ellipse(w, c.p(0.09, 0.81), 8., 5., rock);
            ellipse(w, c.p(0.91, 0.9), 26., 15., rock);
            // ranting maple kecil di sudut kanan atas
            let red = hsla(0.02, 0.72, if dark { 0.58 } else { 0.52 }, 0.46 * k);
            for i in 0..6u32 {
                dot(w, c.p(0.88 + rnd(i, 911) * 0.1, 0.05 + rnd(i, 912) * 0.09), 5. + rnd(i, 913) * 3., red);
            }
            c.ground(w, hsla(0.1, 0.28, if dark { 0.34 } else { 0.72 }, 0.16 * k), 0.12);
        }
        _ => return false,
    }
    true
}
