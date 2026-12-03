//! Dekorasi latar panel chat: adegan prosedural (vektor + partikel) yang digambar di belakang isi chat.
//! Tanpa aset gambar — semua bentuk dihitung dari waktu `secs` sehingga tajam di semua resolusi dan ringan.
//! Warna adegan bersifat ilustrasi (bukan token peran UI); intensitas diturunkan dari kecerahan latar tema
//! agar tetap lembut di tema terang maupun gelap dan tidak mengganggu keterbacaan teks.
use gpui::{fill, hsla, linear_color_stop, linear_gradient, point, px, size, Bounds, Hsla, PathBuilder, Pixels, Window};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Fuji,
    Aurora,
    Stars,
    Sunset,
    Rain,
    Snow,
    Fireworks,
}

impl Scene {
    pub const ALL: [Scene; 7] = [Scene::Fuji, Scene::Aurora, Scene::Stars, Scene::Sunset, Scene::Rain, Scene::Snow, Scene::Fireworks];

    pub fn id(self) -> &'static str {
        match self {
            Scene::Fuji => "fuji",
            Scene::Aurora => "aurora",
            Scene::Stars => "stars",
            Scene::Sunset => "sunset",
            Scene::Rain => "rain",
            Scene::Snow => "snow",
            Scene::Fireworks => "fireworks",
        }
    }

    pub fn from_id(s: &str) -> Option<Scene> {
        Scene::ALL.into_iter().find(|x| x.id() == s)
    }

    /// Adegan diam tidak perlu digambar ulang per frame (biaya 0 saat diam).
    pub fn animated(self) -> bool {
        !matches!(self, Scene::Fuji | Scene::Sunset)
    }
}

/// Adegan otomatis dari tanggal & jam lokal. Hujan sengaja tidak otomatis (butuh data cuaca; hanya manual).
pub fn auto_scene(month: u32, day: u32, hour: u32) -> Scene {
    if (month == 12 && day == 31 && hour >= 18) || (month == 1 && day == 1) {
        return Scene::Fireworks;
    }
    if month == 12 && (20..=30).contains(&day) && !(6..17).contains(&hour) {
        return Scene::Snow;
    }
    match hour {
        5..=6 | 17..=18 => Scene::Sunset,
        7..=16 => Scene::Fuji,
        19..=21 => Scene::Aurora,
        _ => Scene::Stars,
    }
}

/// Pilihan pengaturan `chatBackdrop` → adegan efektif (None = mati).
pub fn resolve(setting: &str, month: u32, day: u32, hour: u32) -> Option<Scene> {
    match setting {
        "off" => None,
        "auto" => Some(auto_scene(month, day, hour)),
        s => Scene::from_id(s),
    }
}

/// Bilangan semu-acak deterministik 0..1 dari indeks (tanpa state, stabil antar frame).
fn rnd(i: u32, salt: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFF_FFFF) as f32 / 0xFF_FFFF as f32
}

fn dot(w: &mut Window, c: gpui::Point<Pixels>, r: f32, color: Hsla) {
    let b = Bounds::new(point(c.x - px(r), c.y - px(r)), size(px(r * 2.), px(r * 2.)));
    w.paint_quad(fill(b, color).corner_radii(px(r)));
}

/// Gambar adegan di `b`. `dark` = tema gelap; `secs` = waktu animasi (detik).
pub fn paint(scene: Scene, b: Bounds<Pixels>, dark: bool, secs: f32, w: &mut Window) {
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
    if bw < 1. || bh < 1. {
        return;
    }
    // Kekuatan dasar: lebih lembut di tema terang agar teks gelap tetap kontras.
    let k = if dark { 1.0 } else { 0.7 };
    let p = |fx: f32, fy: f32| point(px(x0 + fx * bw), px(y0 + fy * bh));
    let clear = |c: Hsla| Hsla { a: 0., ..c };
    let sky = |w: &mut Window, top: Hsla, frac: f32| {
        let r = Bounds::new(b.origin, size(b.size.width, px(bh * frac)));
        w.paint_quad(fill(r, linear_gradient(180., linear_color_stop(top, 0.), linear_color_stop(clear(top), 1.))));
    };
    let ground = |w: &mut Window, bottom: Hsla, frac: f32| {
        let r = Bounds::new(point(b.origin.x, px(y0 + bh * (1. - frac))), size(b.size.width, px(bh * frac)));
        w.paint_quad(fill(r, linear_gradient(0., linear_color_stop(bottom, 0.), linear_color_stop(clear(bottom), 1.))));
    };

    match scene {
        Scene::Stars => {
            sky(w, hsla(0.64, 0.5, if dark { 0.25 } else { 0.55 }, 0.22 * k), 0.6);
            let star = if dark { hsla(0.6, 0.3, 0.92, 1.) } else { hsla(0.64, 0.45, 0.4, 1.) };
            let n = ((bw * bh) / 9000.).clamp(30., 160.) as u32;
            for i in 0..n {
                let (fx, fy) = (rnd(i, 1), rnd(i, 2).powf(1.6) * 0.75);
                let tw = 0.55 + 0.45 * ((secs * (0.6 + rnd(i, 3) * 1.6) + rnd(i, 4) * 6.28).sin());
                dot(w, p(fx, fy), 0.6 + rnd(i, 5) * 1.1, Hsla { a: 0.55 * tw * k, ..star });
            }
            // bintang jatuh sesekali
            let cyc = 7.0;
            let ph = (secs % cyc) / cyc;
            if ph < 0.12 {
                let s = ph / 0.12;
                let seed = (secs / cyc) as u32;
                let (sx, sy) = (0.2 + rnd(seed, 9) * 0.6, 0.05 + rnd(seed, 10) * 0.25);
                let head = p(sx + s * 0.18, sy + s * 0.1);
                let tail = p(sx + s * 0.18 - 0.06, sy + s * 0.1 - 0.033);
                let mut pb = PathBuilder::stroke(px(1.2));
                pb.move_to(tail);
                pb.line_to(head);
                if let Ok(path) = pb.build() {
                    w.paint_path(path, Hsla { a: 0.6 * (1. - s) * k, ..star });
                }
            }
        }
        Scene::Aurora => {
            sky(w, hsla(0.6, 0.55, if dark { 0.18 } else { 0.6 }, 0.2 * k), 0.7);
            let bands = [(0.42, 0.18), (0.47, 0.30), (0.78, 0.22)];
            for (j, (hue, base)) in bands.into_iter().enumerate() {
                let jf = j as f32;
                let mut pb = PathBuilder::fill();
                let steps = 48;
                let top = |s: f32| base + 0.06 * ((s * 6.0 + secs * 0.35 + jf * 1.7).sin()) + 0.03 * ((s * 13.0 - secs * 0.5 + jf).sin());
                pb.move_to(p(0., top(0.)));
                for s in 1..=steps {
                    let fx = s as f32 / steps as f32;
                    pb.line_to(p(fx, top(fx)));
                }
                for s in (0..=steps).rev() {
                    let fx = s as f32 / steps as f32;
                    pb.line_to(p(fx, top(fx) + 0.16 + 0.05 * ((fx * 4.0 + secs * 0.25 + jf).sin())));
                }
                pb.close();
                if let Ok(path) = pb.build() {
                    let c = hsla(hue, 0.75, if dark { 0.55 } else { 0.5 }, 0.16 * k);
                    w.paint_path(path, linear_gradient(180., linear_color_stop(c, 0.), linear_color_stop(clear(c), 1.)));
                }
            }
            let star = if dark { hsla(0.5, 0.3, 0.9, 1.) } else { hsla(0.55, 0.4, 0.4, 1.) };
            for i in 0..40 {
                dot(w, p(rnd(i, 21), rnd(i, 22) * 0.5), 0.7, Hsla { a: 0.35 * k, ..star });
            }
        }
        Scene::Fuji => {
            sky(w, hsla(0.56, 0.6, if dark { 0.3 } else { 0.7 }, 0.18 * k), 0.55);
            // matahari / bulan
            let orb = if dark { hsla(0.12, 0.3, 0.85, 0.22 * k) } else { hsla(0.02, 0.8, 0.62, 0.22 * k) };
            dot(w, p(0.72, 0.6), (bh * 0.09).min(bw * 0.07), orb);
            // gunung: lereng cekung dengan puncak datar
            let foot = 1.0;
            let (l, r, top, pk) = (0.18, 0.82, 0.55, 0.035);
            let slope = |w: &mut Window, color: Hsla, fy0: f32, fy1: f32| {
                let mut pb = PathBuilder::fill();
                let xl = |fy: f32| 0.5 - pk - (0.5 - pk - l) * ((fy - top) / (foot - top)).powf(0.7);
                let xr = |fy: f32| 0.5 + pk + (r - 0.5 - pk) * ((fy - top) / (foot - top)).powf(0.7);
                pb.move_to(p(xl(fy0), fy0));
                for s in 1..=24 {
                    let fy = fy0 + (fy1 - fy0) * s as f32 / 24.;
                    pb.line_to(p(xl(fy), fy));
                }
                for s in (0..=24).rev() {
                    let fy = fy0 + (fy1 - fy0) * s as f32 / 24.;
                    pb.line_to(p(xr(fy), fy));
                }
                pb.close();
                if let Ok(path) = pb.build() {
                    w.paint_path(path, color);
                }
            };
            let rock = if dark { hsla(0.62, 0.25, 0.42, 0.28 * k) } else { hsla(0.62, 0.3, 0.45, 0.2 * k) };
            slope(w, rock, top, foot);
            let snow = if dark { hsla(0.6, 0.2, 0.95, 0.32 * k) } else { hsla(0.6, 0.3, 0.98, 0.9 * k) };
            slope(w, snow, top, top + 0.1);
            // tepi salju bergerigi
            let mut pb = PathBuilder::fill();
            let xl = |fy: f32| 0.5 - pk - (0.5 - pk - l) * ((fy - top) / (foot - top)).powf(0.7);
            let xr = |fy: f32| 0.5 + pk + (r - 0.5 - pk) * ((fy - top) / (foot - top)).powf(0.7);
            let yb = top + 0.1;
            pb.move_to(p(xl(yb), yb));
            let teeth = 7;
            for s in 1..=teeth * 2 {
                let fx = xl(yb) + (xr(yb) - xl(yb)) * s as f32 / (teeth * 2) as f32;
                pb.line_to(p(fx, if s % 2 == 1 { yb + 0.035 + 0.02 * rnd(s, 31) } else { yb }));
            }
            pb.close();
            if let Ok(path) = pb.build() {
                w.paint_path(path, snow);
            }
            ground(w, hsla(0.38, 0.25, if dark { 0.25 } else { 0.55 }, 0.2 * k), 0.12);
        }
        Scene::Sunset => {
            ground(w, hsla(0.05, 0.85, 0.6, 0.26 * k), 0.55);
            sky(w, hsla(0.75, 0.45, if dark { 0.3 } else { 0.7 }, 0.16 * k), 0.45);
            let sun = hsla(0.08, 0.9, 0.62, 0.3 * k);
            dot(w, p(0.5, 0.86), (bw * 0.08).min(bh * 0.12), sun);
            let sea = hsla(0.6, 0.4, if dark { 0.2 } else { 0.5 }, 0.22 * k);
            w.paint_quad(fill(Bounds::new(p(0., 0.88), size(b.size.width, px(bh * 0.12))), sea));
            for i in 0..5 {
                let fy = 0.9 + i as f32 * 0.018;
                let half = 0.08 - i as f32 * 0.012;
                w.paint_quad(fill(Bounds::new(p(0.5 - half, fy), size(px(bw * half * 2.), px(1.5))), Hsla { a: 0.22 * k, ..sun }));
            }
        }
        Scene::Rain => {
            sky(w, hsla(0.6, 0.15, if dark { 0.35 } else { 0.5 }, 0.18 * k), 0.5);
            let drop = if dark { hsla(0.58, 0.35, 0.8, 1.) } else { hsla(0.6, 0.35, 0.4, 1.) };
            let n = ((bw * bh) / 7000.).clamp(40., 220.) as u32;
            let (len, slant) = (bh * 0.035, 0.18);
            let mut pb = PathBuilder::stroke(px(1.));
            for i in 0..n {
                let speed = 0.55 + rnd(i, 41) * 0.5;
                let fy = (rnd(i, 42) + secs * speed) % 1.15 - 0.1;
                let fx = (rnd(i, 43) * 1.2 - 0.1 + fy * slant * bh / bw) % 1.1;
                let a = p(fx, fy);
                pb.move_to(a);
                pb.line_to(point(a.x + px(len * slant), a.y + px(len)));
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, Hsla { a: 0.35 * k, ..drop });
            }
            ground(w, hsla(0.6, 0.2, 0.5, 0.12 * k), 0.06);
        }
        Scene::Snow => {
            sky(w, hsla(0.6, 0.35, if dark { 0.3 } else { 0.75 }, 0.18 * k), 0.5);
            let flake = if dark { hsla(0.6, 0.2, 0.96, 1.) } else { hsla(0.6, 0.3, 0.55, 1.) };
            let n = ((bw * bh) / 9000.).clamp(30., 150.) as u32;
            for i in 0..n {
                let speed = 0.04 + rnd(i, 51) * 0.06;
                let fy = (rnd(i, 52) + secs * speed) % 1.05 - 0.03;
                let fx = rnd(i, 53) + 0.015 * ((secs * (0.5 + rnd(i, 54)) + i as f32).sin());
                dot(w, p(fx, fy), 1.0 + rnd(i, 55) * 1.8, Hsla { a: 0.55 * k, ..flake });
            }
            ground(w, hsla(0.6, 0.2, if dark { 0.85 } else { 0.97 }, 0.18 * k), 0.07);
        }
        Scene::Fireworks => {
            sky(w, hsla(0.68, 0.5, if dark { 0.2 } else { 0.55 }, 0.2 * k), 0.6);
            let period = 2.6;
            for slot in 0..4u32 {
                let tt = secs + slot as f32 * period / 4.;
                let cycle = (tt / period) as u32;
                let ph = (tt % period) / period;
                let seed = cycle * 7 + slot;
                let (cx, cy) = (0.12 + rnd(seed, 61) * 0.76, 0.1 + rnd(seed, 62) * 0.35);
                let hue = rnd(seed, 63);
                let base = hsla(hue, 0.85, if dark { 0.65 } else { 0.5 }, 1.);
                if ph < 0.22 {
                    // roket naik
                    let s = ph / 0.22;
                    dot(w, p(cx, 1. - (1. - cy) * s), 1.6, Hsla { a: 0.6 * k, ..base });
                } else {
                    let s = (ph - 0.22) / 0.78;
                    let rad = (bh.min(bw) * 0.16) * (1. - (1. - s).powi(3));
                    let fade = (1. - s).powf(1.4);
                    let c0 = p(cx, cy);
                    for j in 0..28 {
                        let ang = j as f32 / 28. * std::f32::consts::TAU + rnd(seed, 64) ;
                        let fall = s * s * bh * 0.05;
                        let pt = point(c0.x + px(ang.cos() * rad), c0.y + px(ang.sin() * rad + fall));
                        dot(w, pt, 1.5, Hsla { a: 0.75 * fade * k, ..base });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_tahun_baru_dan_jam() {
        assert_eq!(auto_scene(12, 31, 20), Scene::Fireworks);
        assert_eq!(auto_scene(1, 1, 10), Scene::Fireworks);
        assert_eq!(auto_scene(12, 24, 21), Scene::Snow);
        assert_eq!(auto_scene(6, 10, 10), Scene::Fuji);
        assert_eq!(auto_scene(6, 10, 18), Scene::Sunset);
        assert_eq!(auto_scene(6, 10, 20), Scene::Aurora);
        assert_eq!(auto_scene(6, 10, 2), Scene::Stars);
    }

    #[test]
    fn resolve_pengaturan() {
        assert_eq!(resolve("off", 1, 1, 1), None);
        assert_eq!(resolve("rain", 1, 1, 1), Some(Scene::Rain));
        assert_eq!(resolve("tidak-ada", 1, 1, 1), None);
        assert!(Scene::ALL.iter().all(|s| Scene::from_id(s.id()) == Some(*s)));
        assert!(!Scene::Fuji.animated() && Scene::Aurora.animated());
    }

    #[test]
    fn rnd_dalam_rentang() {
        assert!((0..500).all(|i| (0. ..=1.).contains(&rnd(i, 7))));
    }
}
