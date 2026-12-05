//! Maskot baru kategori Negara, Wisata, Sejarah, Kartun, Fantasi & Relaksasi (25 maskot).
//! Semua wajah & mata diposisikan pada fy < 0.55 agar selalu tampak di atas composer.
use super::super::backdrop::{dot, ellipse, poly};
use super::{MCtx, Mascot};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Pixels, Point, Window};

fn stroke_line(w: &mut Window, a: Point<Pixels>, b: Point<Pixels>, width: f32, col: Hsla) {
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(a);
    pb.line_to(b);
    if let Ok(path) = pb.build() {
        w.paint_path(path, col);
    }
}

fn stroke_curve(w: &mut Window, from: Point<Pixels>, to: Point<Pixels>, ctrl: Point<Pixels>, width: f32, col: Hsla) {
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(from);
    pb.curve_to(to, ctrl);
    if let Ok(path) = pb.build() {
        w.paint_path(path, col);
    }
}

fn rect_centered(
    w: &mut Window,
    center: Point<Pixels>,
    rw: f32,
    rh: f32,
    radius: f32,
    col: Hsla,
) {
    let b = Bounds::new(
        point(center.x - px(rw * 0.5), center.y - px(rh * 0.5)),
        size(px(rw), px(rh)),
    );
    w.paint_quad(fill(b, col).corner_radii(px(radius)));
}

pub(super) fn paint(kind: Mascot, m: &MCtx, w: &mut Window) -> bool {
    let (dark, secs, bw, s) = (m.dark, m.secs, m.bw, m.s);
    let sway = 0.016 * (secs * 1.2).sin();
    let c = |fx: f32, fy: f32| m.p(fx + sway * (1.0 - fy), fy);

    match kind {
        // 1. Pudel Prancis keriting empuk + topi beret merah miring
        Mascot::Poodle => {
            let cream = if dark { hsla(0.10, 0.24, 0.94, 1.0) } else { hsla(0.10, 0.28, 0.87, 1.0) };
            let shade = if dark { hsla(0.09, 0.22, 0.84, 1.0) } else { hsla(0.09, 0.26, 0.76, 1.0) };
            let beret = hsla(0.99, 0.78, if dark { 0.50 } else { 0.44 }, 1.0);
            let ear_wag = 0.012 * (secs * 1.7).sin();

            // Badan empuk
            ellipse(w, c(0.50, 0.72), bw * 0.23, s * 0.30, cream);
            // Telinga keriting jatuh kiri & kanan
            for dir in [-1.0f32, 1.0] {
                let ey = ear_wag * dir;
                dot(w, c(0.50 + dir * 0.23, 0.38 + ey), s * 0.072, shade);
                dot(w, c(0.50 + dir * 0.25, 0.47 + ey), s * 0.068, cream);
                dot(w, c(0.50 + dir * 0.23, 0.55 + ey), s * 0.060, shade);
            }
            // Kepala & gugusan bulu keriting empuk di puncak
            ellipse(w, c(0.50, 0.44), bw * 0.20, s * 0.19, cream);
            for (fx, fy, r) in [
                (0.38f32, 0.28f32, 0.075f32),
                (0.46, 0.24, 0.085),
                (0.55, 0.25, 0.082),
                (0.62, 0.29, 0.072),
            ] {
                dot(w, c(fx, fy), s * r, cream);
            }
            // Topi beret merah miring + tangkai kecil
            poly(
                w,
                &[c(0.36, 0.25), c(0.44, 0.14), c(0.62, 0.17), c(0.68, 0.27), c(0.50, 0.27)],
                beret,
            );
            ellipse(w, c(0.53, 0.20), bw * 0.16, s * 0.065, beret);
            stroke_line(w, c(0.55, 0.14), c(0.57, 0.09), 2.0, beret);

            m.eyes(w, sway, 0.42, 0.58, 0.42, s * 0.036, 0.15, None);
            dot(w, c(0.50, 0.48), s * 0.030, hsla(0.0, 0.0, 0.10, 1.0));
            m.smile(w, sway, 0.50, 0.52, 0.065, 0.030);
            m.blush(w, sway, 0.35, 0.65, 0.48, s * 0.030);
        }

        // 2. Rubah roh Jepang putih bersih dengan aksen merah & mata amber/merah lembut
        Mascot::Kitsune => {
            let fur = if dark { hsla(0.08, 0.10, 0.96, 1.0) } else { hsla(0.08, 0.16, 0.90, 1.0) };
            let red = hsla(0.99, 0.84, if dark { 0.56 } else { 0.48 }, 1.0);
            let ear_in = hsla(0.98, 0.62, 0.78, 1.0);
            let iris = hsla(0.05, 0.90, 0.55, 1.0);

            m.tail_wag(w, fur, 1.5);
            // Ujung ekor merah kecil
            let wag = (secs * 1.5).sin();
            dot(w, m.p(0.88 + 0.06 * wag, 0.48), s * 0.045, red);

            // Telinga runcing dengan ujung merah
            m.pointy_ears(w, sway, 0.17, 0.10, 0.34, fur, ear_in);
            for dir in [-1.0f32, 1.0] {
                let xt = 0.50 + dir * 0.17;
                poly(
                    w,
                    &[c(xt - dir * 0.035, 0.19), c(xt, 0.10), c(xt + dir * 0.025, 0.19)],
                    red,
                );
            }

            ellipse(w, c(0.50, 0.72), bw * 0.22, s * 0.30, fur);
            ellipse(w, c(0.50, 0.44), bw * 0.21, s * 0.19, fur);
            // Tanda merah roh di dahi & pipi
            poly(w, &[c(0.50, 0.27), c(0.535, 0.32), c(0.50, 0.365), c(0.465, 0.32)], red);
            for dir in [-1.0f32, 1.0] {
                stroke_curve(
                    w,
                    c(0.50 + dir * 0.11, 0.47),
                    c(0.50 + dir * 0.17, 0.45),
                    c(0.50 + dir * 0.14, 0.48),
                    1.5,
                    red,
                );
            }

            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.038, 0.32, Some(iris));
            dot(w, c(0.50, 0.48), s * 0.024, hsla(0.0, 0.0, 0.12, 1.0));
            m.smile(w, sway, 0.50, 0.51, 0.065, 0.032);
        }

        // 3. Kanguru cokelat-karamel Australia bertelinga panjang tegak
        Mascot::Kangaroo => {
            let fur = hsla(0.07, 0.54, if dark { 0.54 } else { 0.44 }, 1.0);
            let cream = hsla(0.10, 0.42, if dark { 0.84 } else { 0.78 }, 1.0);
            let ear_in = hsla(0.06, 0.48, if dark { 0.74 } else { 0.68 }, 1.0);

            m.long_ears(w, sway, 0.13, 0.20, bw * 0.065, s * 0.145, fur, ear_in);
            ellipse(w, c(0.50, 0.72), bw * 0.23, s * 0.30, fur);
            ellipse(w, c(0.50, 0.74), bw * 0.14, s * 0.20, cream);
            ellipse(w, c(0.50, 0.44), bw * 0.20, s * 0.19, fur);
            // Moncong krem bulat ramah
            ellipse(w, c(0.50, 0.49), bw * 0.12, s * 0.085, cream);

            m.eyes(w, sway, 0.41, 0.59, 0.39, s * 0.042, 0.49, Some(hsla(0.07, 0.50, 0.32, 1.0)));
            ellipse(w, c(0.50, 0.47), bw * 0.042, s * 0.028, hsla(0.0, 0.0, 0.10, 1.0));
            m.smile(w, sway, 0.50, 0.515, 0.060, 0.028);
            m.blush(w, sway, 0.34, 0.66, 0.47, s * 0.030);
        }

        // 4. Burung Toucan hitam mengilap + dada kuning + paruh besar oranye-kuning-ujung hitam
        Mascot::Toucan => {
            let black = if dark { hsla(0.64, 0.18, 0.26, 1.0) } else { hsla(0.64, 0.20, 0.14, 1.0) };
            let chest = hsla(0.14, 0.94, if dark { 0.62 } else { 0.54 }, 1.0);
            let orange = hsla(0.07, 0.94, 0.54, 1.0);
            let ring = hsla(0.54, 0.85, 0.60, 1.0);
            let flap = 0.04 * (secs * 2.1).sin();

            // Sayap sejajar badan yang bergeser ke fx = 0.45
            poly(w, &[c(0.24, 0.58), c(0.14, 0.78 + flap), c(0.28, 0.76)], black);
            poly(w, &[c(0.66, 0.58), c(0.76, 0.78 + flap), c(0.62, 0.76)], black);
            ellipse(w, c(0.45, 0.70), bw * 0.22, s * 0.32, black);
            ellipse(w, c(0.46, 0.62), bw * 0.15, s * 0.18, chest);
            ellipse(w, c(0.44, 0.41), bw * 0.19, s * 0.18, black);
            ellipse(w, c(0.48, 0.47), bw * 0.12, s * 0.09, chest);

            // Paruh besar melengkung oranye-kuning + ujung hitam
            poly(
                w,
                &[
                    c(0.50, 0.35),
                    c(0.72, 0.34),
                    c(0.86, 0.41),
                    c(0.84, 0.50),
                    c(0.68, 0.49),
                    c(0.50, 0.49),
                ],
                orange,
            );
            // Garis pangkal kuning cerah & ujung hitam melengkung
            poly(w, &[c(0.50, 0.35), c(0.60, 0.35), c(0.58, 0.49), c(0.50, 0.49)], chest);
            poly(w, &[c(0.77, 0.36), c(0.86, 0.41), c(0.84, 0.50), c(0.76, 0.48)], black);
            stroke_line(w, c(0.51, 0.44), c(0.83, 0.46), 1.2, hsla(0.0, 0.0, 0.10, 0.65));

            // Mata berlingkar biru-cerah
            let open = m.eye_open(0.66);
            dot(w, c(0.43, 0.39), s * 0.065, ring);
            if open > 0.35 {
                ellipse(w, c(0.43, 0.39), s * 0.040, s * 0.044 * open, hsla(0.0, 0.0, 0.08, 1.0));
                dot(w, c(0.415, 0.375), s * 0.014, hsla(0.0, 0.0, 1.0, 0.92));
            } else {
                stroke_line(w, c(0.39, 0.39), c(0.47, 0.39), 1.6, hsla(0.0, 0.0, 0.08, 1.0));
            }
        }

        // 5. Burung Cendrawasih Papua berkepala emas, tenggorokan zamrud & 2 bulu mahkota melengkung
        Mascot::Cendrawasih => {
            let gold = hsla(0.13, 0.94, if dark { 0.64 } else { 0.54 }, 1.0);
            let emerald = hsla(0.42, 0.80, if dark { 0.46 } else { 0.38 }, 1.0);
            let body = hsla(0.03, 0.56, if dark { 0.46 } else { 0.36 }, 1.0);
            let plume = hsla(0.11, 0.95, 0.66, 1.0);
            let wave = 0.045 * (secs * 1.9).sin();

            // 2 helai bulu ekor/mahkota emas melengkung bergoyang
            for dir in [-1.0f32, 1.0] {
                let tip = c(0.50 + dir * 0.34, 0.14 + wave * dir);
                stroke_curve(
                    w,
                    c(0.50 + dir * 0.06, 0.28),
                    tip,
                    c(0.50 + dir * 0.24, 0.06 - wave * dir),
                    2.2,
                    plume,
                );
                dot(w, tip, s * 0.034, gold);
                dot(w, c(0.50 + dir * 0.26, 0.16 + wave * 0.5 * dir), s * 0.022, emerald);
            }

            m.wings(w, sway, 0.58, 0.04 * (secs * 2.0).sin(), body);
            ellipse(w, c(0.50, 0.70), bw * 0.23, s * 0.30, body);
            ellipse(w, c(0.50, 0.55), bw * 0.15, s * 0.10, emerald);
            ellipse(w, c(0.50, 0.40), bw * 0.19, s * 0.17, gold);

            m.eyes(w, sway, 0.42, 0.58, 0.39, s * 0.036, 0.83, None);
            m.beak(w, sway, 0.50, 0.45, 0.045, 0.065, hsla(0.57, 0.30, 0.68, 1.0));
            m.blush(w, sway, 0.35, 0.65, 0.45, s * 0.028);
        }

        // 6. Burung Kiwi Selandia Baru bundar cokelat hangat + paruh ramping panjang krem
        Mascot::Kiwi => {
            let brown = hsla(0.07, 0.44, if dark { 0.46 } else { 0.36 }, 1.0);
            let tuft = hsla(0.08, 0.42, if dark { 0.56 } else { 0.46 }, 1.0);
            let bill = hsla(0.11, 0.55, if dark { 0.84 } else { 0.74 }, 1.0);
            let bob = 0.015 * (secs * 1.8).sin();

            // Badan bundar empuk
            ellipse(w, c(0.45, 0.60 + bob), bw * 0.26, s * 0.32, brown);
            ellipse(w, c(0.46, 0.42 + bob), bw * 0.21, s * 0.20, brown);
            // Tekstur bulu hangat
            for (fx, fy) in [(0.34f32, 0.54f32), (0.38, 0.64), (0.48, 0.62), (0.37, 0.34)] {
                dot(w, c(fx, fy + bob), s * 0.028, tuft);
            }
            // Paruh ramping panjang krem ke samping-bawah
            poly(
                w,
                &[c(0.54, 0.43 + bob), c(0.86, 0.54 + bob), c(0.53, 0.49 + bob)],
                bill,
            );
            m.eyes(w, sway, 0.40, 0.54, 0.39 + bob, s * 0.038, 1.00, None);
            m.blush(w, sway, 0.34, 0.58, 0.45 + bob, s * 0.028);
        }

        // 7. Kucing Mesir Sphynx elegan + kalung emas usekh + permata toska di dahi
        Mascot::SphynxCat => {
            let skin = if dark { hsla(0.08, 0.36, 0.68, 1.0) } else { hsla(0.08, 0.38, 0.54, 1.0) };
            let ear_in = hsla(0.05, 0.48, if dark { 0.54 } else { 0.44 }, 1.0);
            let gold = hsla(0.12, 0.90, 0.58, 1.0);
            let teal = hsla(0.49, 0.82, 0.52, 1.0);
            let iris = hsla(0.28, 0.78, 0.54, 1.0);

            // Telinga besar runcing khas Sphynx
            m.pointy_ears(w, sway, 0.19, 0.09, 0.36, skin, ear_in);
            ellipse(w, c(0.50, 0.72), bw * 0.21, s * 0.30, skin);
            ellipse(w, c(0.50, 0.43), bw * 0.19, s * 0.19, skin);

            // Kalung emas Mesir (usekh) + permata toska
            stroke_curve(w, c(0.32, 0.57), c(0.68, 0.57), c(0.50, 0.70), 6.0, gold);
            stroke_curve(w, c(0.34, 0.58), c(0.66, 0.58), c(0.50, 0.69), 2.2, teal);
            dot(w, c(0.50, 0.64), s * 0.028, teal);

            // Permata toska berbingkai emas di dahi
            poly(w, &[c(0.50, 0.26), c(0.545, 0.31), c(0.50, 0.36), c(0.455, 0.31)], gold);
            poly(w, &[c(0.50, 0.28), c(0.53, 0.31), c(0.50, 0.34), c(0.47, 0.31)], teal);

            // Eyeliner Mesir tipis & mata hijau-emas
            for dir in [-1.0f32, 1.0] {
                stroke_line(
                    w,
                    c(0.50 + dir * 0.12, 0.41),
                    c(0.50 + dir * 0.17, 0.39),
                    1.4,
                    hsla(0.0, 0.0, 0.10, 0.85),
                );
            }
            m.eyes(w, sway, 0.41, 0.59, 0.41, s * 0.042, 1.17, Some(iris));
            m.nose_tri(w, sway, 0.50, 0.47, 0.028, 0.025, ear_in);
            m.smile(w, sway, 0.50, 0.51, 0.055, 0.024);
        }

        // 8. Llama Andes putih-krem berbulu empuk + telinga pisang + tali hias warna-warni
        Mascot::Llama => {
            let wool = if dark { hsla(0.11, 0.22, 0.94, 1.0) } else { hsla(0.11, 0.26, 0.87, 1.0) };
            let ear_in = hsla(0.05, 0.46, 0.78, 1.0);
            let tw = 0.015 * (secs * 1.4).sin();

            // Telinga pisang melengkung ke dalam khas llama
            for dir in [-1.0f32, 1.0] {
                stroke_curve(
                    w,
                    c(0.50 + dir * 0.13, 0.32),
                    c(0.50 + dir * 0.08 + tw * dir, 0.10),
                    c(0.50 + dir * 0.22, 0.17),
                    7.5,
                    wool,
                );
                stroke_curve(
                    w,
                    c(0.50 + dir * 0.12, 0.29),
                    c(0.50 + dir * 0.09 + tw * dir, 0.14),
                    c(0.50 + dir * 0.18, 0.19),
                    3.0,
                    ear_in,
                );
            }

            // Leher jenjang & kepala empuk
            ellipse(w, c(0.50, 0.70), bw * 0.20, s * 0.32, wool);
            ellipse(w, c(0.50, 0.42), bw * 0.19, s * 0.18, wool);
            // Poni fluff di puncak kepala
            for (fx, fy) in [(0.43f32, 0.26f32), (0.50, 0.24), (0.57, 0.26)] {
                dot(w, c(fx, fy), s * 0.062, wool);
            }

            m.eyes(w, sway, 0.42, 0.58, 0.40, s * 0.036, 1.34, None);
            m.nose_tri(w, sway, 0.50, 0.46, 0.030, 0.026, hsla(0.06, 0.28, 0.38, 1.0));
            m.smile(w, sway, 0.50, 0.50, 0.065, 0.028);
            m.blush(w, sway, 0.35, 0.65, 0.46, s * 0.028);

            // Tali hias Andes warna-warni di leher
            stroke_curve(w, c(0.32, 0.58), c(0.68, 0.58), c(0.50, 0.65), 3.0, hsla(0.98, 0.80, 0.52, 1.0));
            dot(w, c(0.40, 0.62), s * 0.032, hsla(0.49, 0.85, 0.52, 1.0));
            dot(w, c(0.50, 0.64), s * 0.034, hsla(0.13, 0.94, 0.58, 1.0));
            dot(w, c(0.60, 0.62), s * 0.032, hsla(0.86, 0.82, 0.62, 1.0));
        }

        // 9. Spons kotak kuning cerah ceria!
        Mascot::SpongeBuddy => {
            let yellow = hsla(0.14, 0.96, if dark { 0.60 } else { 0.54 }, 1.0);
            let edge = hsla(0.13, 0.88, if dark { 0.48 } else { 0.44 }, 1.0);
            let pore = hsla(0.19, 0.56, if dark { 0.44 } else { 0.38 }, 0.78);
            let white = hsla(0.0, 0.0, 0.98, 1.0);
            let sky = hsla(0.56, 0.86, 0.54, 1.0);
            let red = hsla(0.99, 0.88, 0.50, 1.0);
            let ink = hsla(0.0, 0.0, 0.10, 1.0);
            let bob = 0.015 * (secs * 2.0).sin();

            // Badan kotak spons dengan tepi bergelombang
            let body_c = c(0.50, 0.42 + bob);
            rect_centered(w, body_c, bw * 0.48, s * 0.46, 5.0, yellow);
            for i in 0..5 {
                let t = 0.28 + i as f32 * 0.11;
                dot(w, c(t, 0.19 + bob), s * 0.044, yellow);
            }
            for i in 0..4 {
                let fy = 0.24 + i as f32 * 0.11;
                dot(w, c(0.26, fy + bob), s * 0.040, yellow);
                dot(w, c(0.74, fy + bob), s * 0.040, yellow);
            }
            // Pori-pori bulat hijau-zaitun
            for (fx, fy, r) in [
                (0.32f32, 0.25f32, 0.032f32),
                (0.68, 0.26, 0.028),
                (0.31, 0.52, 0.026),
                (0.69, 0.50, 0.030),
                (0.63, 0.22, 0.020),
            ] {
                dot(w, c(fx, fy + bob), s * r, pore);
            }

            // Kerah putih + dasi merah + sedikit celana cokelat terlihat jelas di atas tepi composer
            rect_centered(w, c(0.50, 0.61 + bob), bw * 0.48, s * 0.08, 2.0, white);
            rect_centered(w, c(0.50, 0.68 + bob), bw * 0.48, s * 0.09, 2.0, hsla(0.08, 0.55, 0.34, 1.0));
            poly(w, &[c(0.36, 0.57 + bob), c(0.46, 0.57 + bob), c(0.42, 0.62 + bob)], white);
            poly(w, &[c(0.54, 0.57 + bob), c(0.64, 0.57 + bob), c(0.58, 0.62 + bob)], white);
            poly(w, &[c(0.47, 0.57 + bob), c(0.53, 0.57 + bob), c(0.50, 0.64 + bob)], red);
            dot(w, c(0.50, 0.58 + bob), s * 0.022, red);

            // 2 mata bundar biru besar + 3 bulu mata kecil di atas masing-masing mata
            let open = m.eye_open(1.51);
            for fx in [0.41f32, 0.59] {
                for l in [-0.032f32, 0.0, 0.032] {
                    stroke_line(w, c(fx + l, 0.30 + bob), c(fx + l * 1.35, 0.25 + bob), 1.3, ink);
                }
                let pt = c(fx, 0.37 + bob);
                if open > 0.35 {
                    dot(w, pt, s * 0.082, ink);
                    dot(w, pt, s * 0.072, white);
                    ellipse(w, pt, s * 0.044, s * 0.044 * open, sky);
                    ellipse(w, pt, s * 0.024, s * 0.024 * open, ink);
                    dot(w, point(pt.x - px(s * 0.015), pt.y - px(s * 0.015)), s * 0.013, white);
                } else {
                    dot(w, pt, s * 0.072, yellow);
                    stroke_line(w, c(fx - 0.06, 0.37 + bob), c(fx + 0.06, 0.37 + bob), 1.8, ink);
                }
            }
            // Hidung kecil, pipi merona, senyum lebar + 2 gigi depan putih imut
            dot(w, c(0.50, 0.43 + bob), s * 0.028, edge);
            dot(w, c(0.50, 0.425 + bob), s * 0.022, yellow);
            m.blush(w, sway, 0.33, 0.67, 0.45 + bob, s * 0.032);
            rect_centered(w, c(0.465, 0.525 + bob), bw * 0.055, s * 0.052, 1.0, white);
            rect_centered(w, c(0.535, 0.525 + bob), bw * 0.055, s * 0.052, 1.0, white);
            stroke_curve(w, c(0.36, 0.47 + bob), c(0.64, 0.47 + bob), c(0.50, 0.55 + bob), 1.6, ink);
        }

        // 10. Makhluk kapsul kuning ceria berkacamata goggle (Minion)
        Mascot::YellowMinion => {
            let yellow = hsla(0.13, 0.96, if dark { 0.58 } else { 0.54 }, 1.0);
            let silver = if dark { hsla(0.60, 0.08, 0.72, 1.0) } else { hsla(0.60, 0.08, 0.58, 1.0) };
            let silver_hi = hsla(0.60, 0.08, 0.86, 1.0);
            let denim = hsla(0.60, 0.68, if dark { 0.42 } else { 0.34 }, 1.0);
            let strap = hsla(0.0, 0.0, 0.12, 1.0);
            let white = hsla(0.0, 0.0, 0.98, 1.0);
            let brown = hsla(0.07, 0.65, 0.32, 1.0);

            // Helai rambut tipis mencuat di puncak kepala
            for (dx, tip_x, tip_y) in [
                (-0.06f32, -0.14f32, 0.09f32),
                (-0.02, -0.05, 0.06),
                (0.02, 0.06, 0.07),
                (0.06, 0.14, 0.10),
            ] {
                stroke_curve(
                    w,
                    c(0.50 + dx, 0.19),
                    c(0.50 + tip_x, tip_y),
                    c(0.50 + dx * 1.4, 0.12),
                    1.4,
                    strap,
                );
            }

            // Tubuh kapsul kuning
            ellipse(w, c(0.50, 0.38), bw * 0.22, s * 0.22, yellow);
            rect_centered(w, c(0.50, 0.58), bw * 0.44, s * 0.40, 8.0, yellow);

            // Ujung overall denim biru di bawah + tali bahu
            rect_centered(w, c(0.50, 0.70), bw * 0.44, s * 0.18, 4.0, denim);
            stroke_line(w, c(0.30, 0.58), c(0.38, 0.64), 4.0, denim);
            stroke_line(w, c(0.70, 0.58), c(0.62, 0.64), 4.0, denim);
            dot(w, c(0.38, 0.64), s * 0.020, strap);
            dot(w, c(0.62, 0.64), s * 0.020, strap);

            // Tali hitam goggle melintang kepala
            rect_centered(w, c(0.50, 0.38), bw * 0.46, s * 0.065, 1.0, strap);

            // 2 bingkai kacamata goggle bulat abu-perak besar + mata cokelat berkedip
            let open = m.eye_open(1.68);
            for fx in [0.405f32, 0.595] {
                let pt = c(fx, 0.38);
                dot(w, pt, s * 0.115, silver);
                dot(w, pt, s * 0.095, silver_hi);
                dot(w, pt, s * 0.080, white);
                if open > 0.35 {
                    ellipse(w, pt, s * 0.044, s * 0.044 * open, brown);
                    ellipse(w, pt, s * 0.022, s * 0.022 * open, strap);
                    dot(w, point(pt.x - px(s * 0.014), pt.y - px(s * 0.014)), s * 0.013, white);
                } else {
                    dot(w, pt, s * 0.080, yellow);
                    stroke_line(w, c(fx - 0.065, 0.38), c(fx + 0.065, 0.38), 1.8, strap);
                }
            }
            // Senyum lebar ceria
            stroke_curve(w, c(0.39, 0.51), c(0.61, 0.51), c(0.50, 0.58), 1.8, strap);
        }

        // 11. Pahlawan bertopeng jaring merah (SpiderHero)
        Mascot::SpiderHero => {
            let red = hsla(0.99, 0.88, if dark { 0.50 } else { 0.45 }, 1.0);
            let blue = hsla(0.62, 0.76, if dark { 0.38 } else { 0.30 }, 1.0);
            let ink = hsla(0.0, 0.0, 0.08, 1.0);
            let web = hsla(0.0, 0.0, 0.08, 0.55);
            let white = hsla(0.0, 0.0, 0.98, 1.0);

            // Bahu biru-merah di bawah
            ellipse(w, c(0.50, 0.72), bw * 0.27, s * 0.26, blue);
            poly(w, &[c(0.36, 0.58), c(0.64, 0.58), c(0.58, 0.82), c(0.42, 0.82)], red);
            dot(w, c(0.50, 0.67), s * 0.026, ink);

            // Kepala oval merah cerah
            ellipse(w, c(0.50, 0.40), bw * 0.21, s * 0.24, red);

            // Garis jaring hitam tipis simetris (radial + 2 lengkung)
            let hub = c(0.50, 0.41);
            for (tx, ty) in [
                (0.50f32, 0.16f32),
                (0.35, 0.21),
                (0.65, 0.21),
                (0.29, 0.36),
                (0.71, 0.36),
                (0.34, 0.55),
                (0.66, 0.55),
                (0.50, 0.63),
            ] {
                stroke_line(w, hub, c(tx, ty), 0.9, web);
            }
            for rad in [0.10f32, 0.18] {
                let mut pb = PathBuilder::stroke(px(0.85));
                for i in 0..=8 {
                    let a = i as f32 * std::f32::consts::TAU / 8.0;
                    let pt = c(0.50 + a.cos() * rad * 1.08, 0.40 + a.sin() * rad * 1.18);
                    if i == 0 {
                        pb.move_to(pt);
                    } else {
                        pb.line_to(pt);
                    }
                }
                if let Ok(path) = pb.build() {
                    w.paint_path(path, web);
                }
            }

            // 2 mata putih lancip besar berbingkai hitam tebal (menyipit halus saat berkedip)
            let open = m.eye_open(1.85);
            let h_scale = if open < 0.35 { 0.35 } else { 1.0 };
            for dir in [-1.0f32, 1.0] {
                let top_out = 0.38 - 0.08 * h_scale;
                let bot_mid = 0.40 + 0.075 * h_scale;
                poly(
                    w,
                    &[
                        c(0.50 + dir * 0.04, 0.42),
                        c(0.50 + dir * 0.18, top_out),
                        c(0.50 + dir * 0.17, bot_mid),
                        c(0.50 + dir * 0.07, bot_mid + 0.01),
                    ],
                    ink,
                );
                poly(
                    w,
                    &[
                        c(0.50 + dir * 0.065, 0.415),
                        c(0.50 + dir * 0.16, top_out + 0.025 * h_scale),
                        c(0.50 + dir * 0.15, bot_mid - 0.020 * h_scale),
                        c(0.50 + dir * 0.085, bot_mid - 0.015 * h_scale),
                    ],
                    white,
                );
            }
        }

        // 12. Dinosaurus T-Rex hijau segar imut + 3 duri kuning-oranye + perut krem
        Mascot::DinoRex => {
            let green = hsla(0.32, 0.62, if dark { 0.50 } else { 0.42 }, 1.0);
            let belly = hsla(0.14, 0.52, if dark { 0.84 } else { 0.78 }, 1.0);
            let spike = hsla(0.09, 0.92, 0.58, 1.0);
            let bob = 0.015 * (secs * 1.9).sin();

            // 3 duri punggung/kepala kuning-oranye di puncak
            for (fx, top_y) in [(0.42f32, 0.14f32), (0.50, 0.11), (0.58, 0.15)] {
                poly(
                    w,
                    &[c(fx - 0.04, 0.27 + bob), c(fx, top_y + bob), c(fx + 0.04, 0.27 + bob)],
                    spike,
                );
            }

            ellipse(w, c(0.50, 0.70 + bob), bw * 0.24, s * 0.30, green);
            ellipse(w, c(0.50, 0.73 + bob), bw * 0.15, s * 0.20, belly);
            // Kepala berpipi bulat ramah
            ellipse(w, c(0.50, 0.42 + bob), bw * 0.22, s * 0.19, green);
            dot(w, c(0.34, 0.46 + bob), s * 0.075, green);
            dot(w, c(0.66, 0.46 + bob), s * 0.075, green);

            m.eyes(w, sway, 0.41, 0.59, 0.38 + bob, s * 0.040, 2.02, None);
            // 2 titik hidung mungil
            dot(w, c(0.475, 0.45 + bob), s * 0.014, hsla(0.32, 0.55, 0.20, 1.0));
            dot(w, c(0.525, 0.45 + bob), s * 0.014, hsla(0.32, 0.55, 0.20, 1.0));
            m.smile(w, sway, 0.50, 0.49 + bob, 0.09, 0.035);
            m.blush(w, sway, 0.33, 0.67, 0.46 + bob, s * 0.032);
        }

        // 13. Burung beo bajak laut + topi segitiga hitam bertanda silang emas + eyepatch kiri
        Mascot::PirateParrot => {
            let red = hsla(0.99, 0.84, if dark { 0.52 } else { 0.46 }, 1.0);
            let blue = hsla(0.59, 0.80, if dark { 0.52 } else { 0.44 }, 1.0);
            let yellow = hsla(0.13, 0.94, 0.58, 1.0);
            let hat = if dark { hsla(0.62, 0.15, 0.22, 1.0) } else { hsla(0.62, 0.18, 0.14, 1.0) };
            let gold = hsla(0.12, 0.94, 0.62, 1.0);
            let flap = 0.045 * (secs * 2.2).sin();

            m.wings(w, sway, 0.58, flap, blue);
            ellipse(w, c(0.50, 0.69), bw * 0.22, s * 0.30, red);
            ellipse(w, c(0.50, 0.42), bw * 0.19, s * 0.18, red);
            // Aksen kuning kecil di bahu
            dot(w, c(0.31, 0.62), s * 0.042, yellow);
            dot(w, c(0.69, 0.62), s * 0.042, yellow);

            // Topi segitiga bajak laut hitam + tanda silang emas
            poly(
                w,
                &[c(0.24, 0.28), c(0.38, 0.16), c(0.50, 0.09), c(0.62, 0.16), c(0.76, 0.28)],
                hat,
            );
            stroke_line(w, c(0.24, 0.28), c(0.76, 0.28), 2.2, gold);
            stroke_line(w, c(0.46, 0.16), c(0.54, 0.23), 1.8, gold);
            stroke_line(w, c(0.54, 0.16), c(0.46, 0.23), 1.8, gold);

            // Tali & penutup mata (eyepatch) hitam di mata kiri
            stroke_line(w, c(0.32, 0.33), c(0.64, 0.44), 1.8, hat);
            dot(w, c(0.41, 0.39), s * 0.056, hat);

            // Mata kanan berkedip ceria!
            let open = m.eye_open(2.19);
            let rpt = c(0.59, 0.39);
            dot(w, rpt, s * 0.055, hsla(0.0, 0.0, 0.98, 1.0));
            if open > 0.35 {
                ellipse(w, rpt, s * 0.034, s * 0.038 * open, hsla(0.0, 0.0, 0.08, 1.0));
                dot(w, point(rpt.x - px(s * 0.011), rpt.y - px(s * 0.011)), s * 0.012, hsla(0.0, 0.0, 1.0, 0.92));
            } else {
                stroke_line(w, c(0.55, 0.39), c(0.63, 0.39), 1.6, hsla(0.0, 0.0, 0.08, 1.0));
            }

            // Paruh kuning melengkung
            poly(w, &[c(0.45, 0.45), c(0.55, 0.45), c(0.52, 0.54), c(0.48, 0.53)], yellow);
            poly(w, &[c(0.47, 0.49), c(0.53, 0.49), c(0.50, 0.54)], hsla(0.09, 0.85, 0.46, 1.0));
        }

        // 14. Robot piksel 8-bit kotak tegas + antena berkedip cyan + mata & senyum piksel
        Mascot::PixelBot => {
            let body = hsla(0.59, 0.32, if dark { 0.64 } else { 0.50 }, 1.0);
            let rim = hsla(0.60, 0.36, if dark { 0.46 } else { 0.34 }, 1.0);
            let screen = hsla(0.62, 0.38, 0.13, 1.0);
            let pulse = 0.55 + 0.45 * (secs * 3.6).sin();
            let cyan = hsla(0.51, 0.95, 0.64, 1.0);
            let cyan_blink = hsla(0.51, 0.95, 0.66, pulse);
            let white = hsla(0.0, 0.0, 0.98, 0.92);

            // Antena piksel kotak berkedip cyan
            rect_centered(w, c(0.50, 0.18), bw * 0.05, s * 0.10, 0.0, rim);
            rect_centered(w, c(0.50, 0.11), bw * 0.11, s * 0.075, 0.0, cyan_blink);

            // Badan kotak tegas & telinga piksel
            rect_centered(w, c(0.50, 0.72), bw * 0.38, s * 0.28, 0.0, body);
            rect_centered(w, c(0.50, 0.68), bw * 0.14, s * 0.06, 0.0, cyan);
            rect_centered(w, c(0.22, 0.40), bw * 0.07, s * 0.14, 0.0, rim);
            rect_centered(w, c(0.78, 0.40), bw * 0.07, s * 0.14, 0.0, rim);

            // Kepala kotak tegas + layar gelap
            rect_centered(w, c(0.50, 0.40), bw * 0.50, s * 0.35, 0.0, body);
            rect_centered(w, c(0.50, 0.41), bw * 0.38, s * 0.24, 0.0, screen);

            // 2 mata kotak cyan berkilau (berkedip pipih)
            let open = m.eye_open(2.36);
            let eh = if open > 0.35 { s * 0.080 } else { s * 0.022 };
            for fx in [0.41f32, 0.59] {
                rect_centered(w, c(fx, 0.38), bw * 0.085, eh, 0.0, cyan);
                if open > 0.35 {
                    rect_centered(w, c(fx - 0.02, 0.36), bw * 0.028, s * 0.024, 0.0, white);
                }
            }
            // Senyum piksel kotak 8-bit
            for (fx, fy) in [(0.42f32, 0.465f32), (0.46, 0.485), (0.50, 0.485), (0.54, 0.485), (0.58, 0.465)] {
                rect_centered(w, c(fx, fy), bw * 0.040, s * 0.026, 0.0, cyan);
            }
        }

        // 15. Roh hutan abu-abu bundar menggemaskan (gaya Totoro)
        Mascot::ForestSpirit => {
            let grey = hsla(0.58, 0.08, if dark { 0.56 } else { 0.46 }, 1.0);
            let belly = hsla(0.11, 0.26, if dark { 0.88 } else { 0.84 }, 1.0);
            let chev = hsla(0.58, 0.10, if dark { 0.36 } else { 0.30 }, 0.85);
            let white = hsla(0.0, 0.0, 0.98, 1.0);
            let ink = hsla(0.0, 0.0, 0.10, 1.0);

            // 2 telinga runcing tegak
            let tw = 0.012 * (secs * 1.4).sin();
            for dir in [-1.0f32, 1.0] {
                poly(
                    w,
                    &[
                        c(0.50 + dir * 0.10, 0.28),
                        c(0.50 + dir * 0.15 + tw * dir, 0.10),
                        c(0.50 + dir * 0.21, 0.29),
                    ],
                    grey,
                );
            }
            // Tubuh bulat besar menyatu
            ellipse(w, c(0.50, 0.62), bw * 0.30, s * 0.38, grey);
            ellipse(w, c(0.50, 0.42), bw * 0.24, s * 0.21, grey);
            // Perut krem + 3 chevron kecil
            ellipse(w, c(0.50, 0.70), bw * 0.21, s * 0.22, belly);
            for fx in [0.42f32, 0.50, 0.58] {
                stroke_curve(w, c(fx - 0.032, 0.60), c(fx + 0.032, 0.60), c(fx, 0.555), 1.8, chev);
            }

            // Mata bundar putih-hitam besar ramah
            let open = m.eye_open(2.53);
            for fx in [0.395f32, 0.605] {
                let pt = c(fx, 0.41);
                dot(w, pt, s * 0.062, white);
                if open > 0.35 {
                    ellipse(w, pt, s * 0.032, s * 0.034 * open, ink);
                    dot(w, point(pt.x - px(s * 0.011), pt.y - px(s * 0.011)), s * 0.011, white);
                } else {
                    stroke_line(w, c(fx - 0.045, 0.41), c(fx + 0.045, 0.41), 1.6, ink);
                }
            }
            // Hidung kecil + kumis 3 helai kiri-kanan
            m.nose_tri(w, sway, 0.50, 0.45, 0.030, 0.022, ink);
            m.smile(w, sway, 0.50, 0.50, 0.070, 0.022);
            for dir in [-1.0f32, 1.0] {
                for dy in [-0.030f32, 0.0, 0.030] {
                    stroke_line(
                        w,
                        c(0.50 + dir * 0.15, 0.47 + dy * 0.4),
                        c(0.50 + dir * 0.30, 0.47 + dy),
                        1.1,
                        ink,
                    );
                }
            }
        }

        // 16. Kucing anime menggemaskan + mata biru-ungu berkilau + mulut :3 + kalung pita merah berlonceng emas
        Mascot::AnimeCat => {
            let fur = if dark { hsla(0.10, 0.18, 0.95, 1.0) } else { hsla(0.10, 0.22, 0.89, 1.0) };
            let pink = hsla(0.96, 0.72, 0.76, 1.0);
            let iris_top = hsla(0.68, 0.74, 0.48, 1.0);
            let iris_bot = hsla(0.57, 0.84, 0.62, 1.0);
            let red = hsla(0.99, 0.84, 0.50, 1.0);
            let gold = hsla(0.13, 0.94, 0.60, 1.0);
            let white = hsla(0.0, 0.0, 0.99, 1.0);
            let ink = hsla(0.68, 0.30, 0.14, 1.0);

            m.pointy_ears(w, sway, 0.16, 0.12, 0.34, fur, pink);
            ellipse(w, c(0.50, 0.72), bw * 0.21, s * 0.28, fur);
            ellipse(w, c(0.50, 0.43), bw * 0.22, s * 0.19, fur);

            // Mata anime besar berkilau biru-ungu + 2 highlight putih
            let open = m.eye_open(2.70);
            for fx in [0.40f32, 0.60] {
                let pt = c(fx, 0.41);
                if open > 0.35 {
                    ellipse(w, pt, s * 0.068, s * 0.078 * open, white);
                    ellipse(w, pt, s * 0.056, s * 0.068 * open, iris_top);
                    ellipse(w, point(pt.x, pt.y + px(s * 0.015)), s * 0.046, s * 0.044 * open, iris_bot);
                    ellipse(w, pt, s * 0.026, s * 0.032 * open, ink);
                    dot(w, point(pt.x - px(s * 0.020), pt.y - px(s * 0.024)), s * 0.020, white);
                    dot(w, point(pt.x + px(s * 0.018), pt.y + px(s * 0.020)), s * 0.011, white);
                    stroke_curve(w, c(fx - 0.065, 0.37), c(fx + 0.065, 0.37), c(fx, 0.32), 1.8, ink);
                } else {
                    stroke_curve(w, c(fx - 0.055, 0.42), c(fx + 0.055, 0.42), c(fx, 0.37), 1.8, ink);
                }
            }
            // Mulut berbentuk :3 & pipi blush
            stroke_curve(w, c(0.455, 0.495), c(0.50, 0.49), c(0.478, 0.525), 1.4, ink);
            stroke_curve(w, c(0.50, 0.49), c(0.545, 0.495), c(0.522, 0.525), 1.4, ink);
            m.blush(w, sway, 0.33, 0.67, 0.48, s * 0.034);

            // Kalung pita merah berlonceng emas di leher
            stroke_line(w, c(0.36, 0.59), c(0.64, 0.59), 3.2, red);
            m.collar_bow(w, sway, 0.60, red);
            dot(w, c(0.50, 0.63), s * 0.034, gold);
            stroke_line(w, c(0.48, 0.64), c(0.52, 0.64), 1.0, hsla(0.08, 0.65, 0.30, 1.0));
        }

        // 17. Robot mecha mini putih-biru bergaya anime + antena tanduk V emas + visor cyan + dagu merah
        Mascot::MiniMecha => {
            let white = if dark { hsla(0.60, 0.14, 0.94, 1.0) } else { hsla(0.60, 0.16, 0.88, 1.0) };
            let blue = hsla(0.61, 0.76, if dark { 0.48 } else { 0.40 }, 1.0);
            let gold = hsla(0.13, 0.95, 0.60, 1.0);
            let red = hsla(0.99, 0.86, 0.52, 1.0);
            let visor_bg = hsla(0.62, 0.35, 0.14, 1.0);
            let cyan = hsla(0.51, 0.96, 0.64, 1.0);
            let glow = 0.72 + 0.28 * (secs * 3.0).sin();

            // Bahu bersudut biru-putih
            poly(w, &[c(0.24, 0.74), c(0.32, 0.56), c(0.68, 0.56), c(0.76, 0.74)], blue);
            poly(w, &[c(0.36, 0.58), c(0.64, 0.58), c(0.60, 0.74), c(0.40, 0.74)], white);

            // Helm bersudut tajam
            poly(
                w,
                &[
                    c(0.30, 0.46),
                    c(0.32, 0.26),
                    c(0.50, 0.20),
                    c(0.68, 0.26),
                    c(0.70, 0.46),
                    c(0.58, 0.56),
                    c(0.42, 0.56),
                ],
                white,
            );
            // Panel dahi biru & pelindung samping
            poly(w, &[c(0.44, 0.20), c(0.56, 0.20), c(0.54, 0.32), c(0.46, 0.32)], blue);
            poly(w, &[c(0.26, 0.34), c(0.31, 0.30), c(0.31, 0.46), c(0.27, 0.44)], blue);
            poly(w, &[c(0.74, 0.34), c(0.69, 0.30), c(0.69, 0.46), c(0.73, 0.44)], blue);

            // Antena tanduk V kuning-emas di dahi + permata merah pangkal
            poly(w, &[c(0.50, 0.30), c(0.23, 0.12), c(0.27, 0.10), c(0.50, 0.25)], gold);
            poly(w, &[c(0.50, 0.30), c(0.77, 0.12), c(0.73, 0.10), c(0.50, 0.25)], gold);
            poly(w, &[c(0.46, 0.26), c(0.54, 0.26), c(0.52, 0.33), c(0.48, 0.33)], red);

            // Mata visor cyan menyala (berkedip halus)
            poly(w, &[c(0.34, 0.37), c(0.66, 0.37), c(0.62, 0.45), c(0.38, 0.45)], visor_bg);
            let open = m.eye_open(2.87);
            let eye_col = Hsla { a: if open > 0.35 { glow } else { 0.25 }, ..cyan };
            poly(w, &[c(0.37, 0.39), c(0.48, 0.41), c(0.46, 0.44), c(0.38, 0.43)], eye_col);
            poly(w, &[c(0.63, 0.39), c(0.52, 0.41), c(0.54, 0.44), c(0.62, 0.43)], eye_col);

            // Pelat dagu merah kecil
            poly(w, &[c(0.46, 0.50), c(0.54, 0.50), c(0.52, 0.56), c(0.48, 0.56)], red);
        }

        // 18. Rubah cyberpunk indigo-gelap + telinga ujung cyan + visor neon magenta-cyan + kerah neon
        Mascot::CyberFox => {
            let fur = if dark { hsla(0.69, 0.48, 0.30, 1.0) } else { hsla(0.67, 0.54, 0.24, 1.0) };
            let cyan = hsla(0.51, 0.96, 0.62, 1.0);
            let magenta = hsla(0.89, 0.92, 0.62, 1.0);
            let collar = hsla(0.70, 0.36, 0.16, 1.0);
            let pulse = 0.70 + 0.30 * (secs * 2.8).sin();

            // Telinga runcing berpijar ujung cyan
            m.pointy_ears(w, sway, 0.17, 0.10, 0.34, fur, hsla(0.89, 0.72, 0.52, 0.85));
            for dir in [-1.0f32, 1.0] {
                let xt = 0.50 + dir * 0.17;
                poly(
                    w,
                    &[c(xt - dir * 0.032, 0.19), c(xt, 0.10), c(xt + dir * 0.025, 0.19)],
                    Hsla { a: pulse, ..cyan },
                );
            }

            // Badan & kerah jaket neon tinggi
            ellipse(w, c(0.50, 0.72), bw * 0.23, s * 0.28, collar);
            poly(w, &[c(0.28, 0.56), c(0.36, 0.54), c(0.50, 0.66), c(0.64, 0.54), c(0.72, 0.56), c(0.66, 0.72), c(0.34, 0.72)], collar);
            stroke_line(w, c(0.29, 0.56), c(0.50, 0.66), 1.8, cyan);
            stroke_line(w, c(0.71, 0.56), c(0.50, 0.66), 1.8, magenta);

            // Kepala rubah
            ellipse(w, c(0.50, 0.42), bw * 0.21, s * 0.19, fur);
            poly(w, &[c(0.34, 0.45), c(0.66, 0.45), c(0.50, 0.56)], fur);

            // Kacamata visor neon magenta-cyan berkilau
            let open = m.eye_open(3.04);
            let visor_a = if open > 0.35 { 0.92 } else { 0.45 };
            rect_centered(w, c(0.50, 0.40), bw * 0.38, s * 0.11, 5.0, hsla(0.72, 0.40, 0.12, 1.0));
            rect_centered(w, c(0.415, 0.40), bw * 0.17, s * 0.075, 3.0, Hsla { a: visor_a, ..cyan });
            rect_centered(w, c(0.585, 0.40), bw * 0.17, s * 0.075, 3.0, Hsla { a: visor_a, ..magenta });
            // Garis kilau miring di visor
            stroke_line(w, c(0.36, 0.43), c(0.42, 0.37), 1.6, hsla(0.0, 0.0, 1.0, 0.75));
            stroke_line(w, c(0.54, 0.43), c(0.60, 0.37), 1.6, hsla(0.0, 0.0, 1.0, 0.75));

            // Hidung & senyum tipis
            m.nose_tri(w, sway, 0.50, 0.49, 0.026, 0.022, cyan);
            stroke_curve(w, c(0.45, 0.53), c(0.55, 0.53), c(0.50, 0.555), 1.3, hsla(0.0, 0.0, 0.92, 0.85));
        }

        // 19. Burung hantu steampunk perunggu + goggle kuningan lensa toska + roda gigi mini di dada
        Mascot::ClockworkOwl => {
            let bronze = hsla(0.08, 0.44, if dark { 0.46 } else { 0.36 }, 1.0);
            let belly = hsla(0.10, 0.36, if dark { 0.72 } else { 0.64 }, 1.0);
            let brass = hsla(0.12, 0.76, if dark { 0.60 } else { 0.50 }, 1.0);
            let teal = hsla(0.49, 0.84, 0.56, 1.0);
            let strap = hsla(0.06, 0.45, 0.22, 1.0);

            // Jambul kecil & badan
            for dir in [-1.0f32, 1.0] {
                poly(
                    w,
                    &[c(0.50 + dir * 0.10, 0.27), c(0.50 + dir * 0.17, 0.14), c(0.50 + dir * 0.22, 0.29)],
                    bronze,
                );
            }
            ellipse(w, c(0.50, 0.68), bw * 0.24, s * 0.32, bronze);
            ellipse(w, c(0.50, 0.70), bw * 0.16, s * 0.20, belly);
            ellipse(w, c(0.50, 0.41), bw * 0.21, s * 0.19, bronze);

            // Tali & goggle kuningan berkilau lensa toska
            rect_centered(w, c(0.50, 0.39), bw * 0.44, s * 0.055, 1.0, strap);
            let open = m.eye_open(3.21);
            for fx in [0.405f32, 0.595] {
                let pt = c(fx, 0.39);
                dot(w, pt, s * 0.102, brass);
                dot(w, pt, s * 0.076, hsla(0.50, 0.70, 0.24, 1.0));
                if open > 0.35 {
                    ellipse(w, pt, s * 0.066, s * 0.066 * open, teal);
                    dot(w, point(pt.x - px(s * 0.020), pt.y - px(s * 0.020)), s * 0.018, hsla(0.0, 0.0, 1.0, 0.85));
                } else {
                    stroke_line(w, c(fx - 0.05, 0.39), c(fx + 0.05, 0.39), 1.8, brass);
                }
            }
            m.beak(w, sway, 0.50, 0.46, 0.042, 0.068, brass);

            // Roda gigi mini berputar perlahan di dada
            let gc = c(0.50, 0.63);
            let rot = secs * 0.9;
            for i in 0..6 {
                let a = rot + i as f32 * std::f32::consts::TAU / 6.0;
                dot(w, point(gc.x + px(a.cos() * s * 0.058), gc.y + px(a.sin() * s * 0.058)), s * 0.018, brass);
            }
            dot(w, gc, s * 0.052, brass);
            dot(w, gc, s * 0.022, strap);
        }

        // 20. Kuda poni Pegasus putih mutiara + surai pastel emas-lavender + 2 sayap mengepak + bintang dahi
        Mascot::Pegasus => {
            let pearl = if dark { hsla(0.62, 0.14, 0.96, 1.0) } else { hsla(0.62, 0.16, 0.90, 1.0) };
            let wing_c = if dark { hsla(0.58, 0.24, 0.92, 0.95) } else { hsla(0.58, 0.24, 0.84, 0.95) };
            let lav = hsla(0.77, 0.68, if dark { 0.78 } else { 0.70 }, 1.0);
            let gold = hsla(0.13, 0.92, 0.68, 1.0);
            let flap = 0.055 * (secs * 2.4).sin();

            // 2 sayap kecil putih mengepak pelan di kiri-kanan
            for dir in [-1.0f32, 1.0] {
                let fy = 0.54 + flap * dir;
                poly(
                    w,
                    &[
                        c(0.50 + dir * 0.18, 0.56),
                        c(0.50 + dir * 0.42, 0.36 + flap * dir),
                        c(0.50 + dir * 0.44, fy),
                        c(0.50 + dir * 0.24, 0.66),
                    ],
                    wing_c,
                );
                ellipse(w, c(0.50 + dir * 0.36, 0.44 + flap * dir), bw * 0.08, s * 0.055, pearl);
            }

            m.pointy_ears(w, sway, 0.15, 0.16, 0.34, pearl, lav);
            ellipse(w, c(0.50, 0.72), bw * 0.22, s * 0.28, pearl);
            ellipse(w, c(0.50, 0.44), bw * 0.20, s * 0.19, pearl);

            // Surai pastel emas-lavender
            ellipse(w, c(0.44, 0.27), bw * 0.09, s * 0.065, lav);
            ellipse(w, c(0.55, 0.26), bw * 0.08, s * 0.060, gold);
            ellipse(w, c(0.34, 0.36), bw * 0.065, s * 0.075, lav);

            // Bintang kecil emas di dahi
            let sc = c(0.50, 0.32);
            poly(
                w,
                &[
                    point(sc.x, sc.y - px(s * 0.036)),
                    point(sc.x + px(s * 0.024), sc.y),
                    point(sc.x, sc.y + px(s * 0.036)),
                    point(sc.x - px(s * 0.024), sc.y),
                ],
                gold,
            );

            m.eyes(w, sway, 0.42, 0.58, 0.42, s * 0.038, 3.38, Some(hsla(0.57, 0.80, 0.62, 1.0)));
            m.smile(w, sway, 0.50, 0.50, 0.060, 0.028);
            m.blush(w, sway, 0.35, 0.65, 0.48, s * 0.030);
        }

        // 21. Anjing Shiba memakai helm kabuto hitam-merah + bulan sabit emas di dahi
        Mascot::SamuraiShiba => {
            let fur = hsla(0.08, 0.76, if dark { 0.58 } else { 0.50 }, 1.0);
            let cream = hsla(0.11, 0.36, if dark { 0.93 } else { 0.88 }, 1.0);
            let helm = if dark { hsla(0.64, 0.16, 0.22, 1.0) } else { hsla(0.64, 0.18, 0.14, 1.0) };
            let crimson = hsla(0.99, 0.80, 0.46, 1.0);
            let gold = hsla(0.13, 0.95, 0.62, 1.0);

            // Badan & baju zirah merah-hitam
            ellipse(w, c(0.50, 0.72), bw * 0.24, s * 0.28, helm);
            stroke_line(w, c(0.34, 0.66), c(0.66, 0.66), 3.0, crimson);
            stroke_line(w, c(0.36, 0.74), c(0.64, 0.74), 3.0, crimson);

            // Pelindung samping kabuto (shikoro)
            poly(w, &[c(0.24, 0.42), c(0.33, 0.26), c(0.67, 0.26), c(0.76, 0.42), c(0.70, 0.52), c(0.30, 0.52)], helm);
            stroke_line(w, c(0.26, 0.44), c(0.74, 0.44), 2.2, crimson);

            // Wajah Shiba oranye-krem
            ellipse(w, c(0.50, 0.44), bw * 0.21, s * 0.18, fur);
            ellipse(w, c(0.50, 0.49), bw * 0.18, s * 0.12, cream);
            // Alis titik krem khas Shiba
            dot(w, c(0.42, 0.36), s * 0.022, cream);
            dot(w, c(0.58, 0.36), s * 0.022, cream);

            // Kubah helm kabuto hitam-merah + bulan sabit emas (kuwagata)
            ellipse(w, c(0.50, 0.27), bw * 0.22, s * 0.12, helm);
            stroke_curve(w, c(0.30, 0.32), c(0.70, 0.32), c(0.50, 0.26), 3.0, crimson);
            // Bulan sabit emas di dahi
            stroke_curve(w, c(0.35, 0.13), c(0.65, 0.13), c(0.50, 0.31), 4.0, gold);
            dot(w, c(0.50, 0.25), s * 0.028, crimson);

            m.eyes(w, sway, 0.41, 0.59, 0.42, s * 0.036, 3.55, None);
            dot(w, c(0.50, 0.48), s * 0.028, hsla(0.0, 0.0, 0.10, 1.0));
            m.smile(w, sway, 0.50, 0.515, 0.068, 0.030);
            m.blush(w, sway, 0.34, 0.66, 0.48, s * 0.028);
        }

        // 22. Sapi Alpen Swiss putih bertotol + tanduk krem + moncong pink + lonceng sapi emas
        Mascot::AlpineCow => {
            let white = if dark { hsla(0.12, 0.10, 0.95, 1.0) } else { hsla(0.12, 0.14, 0.90, 1.0) };
            let spot = hsla(0.07, 0.36, if dark { 0.26 } else { 0.20 }, 1.0);
            let horn = hsla(0.12, 0.42, if dark { 0.84 } else { 0.76 }, 1.0);
            let snout = hsla(0.97, 0.62, if dark { 0.82 } else { 0.78 }, 1.0);
            let red = hsla(0.99, 0.82, 0.50, 1.0);
            let gold = hsla(0.13, 0.92, 0.58, 1.0);
            let ear_w = 0.012 * (secs * 1.5).sin();

            // Telinga melebar ke samping
            ellipse(w, c(0.25, 0.34 + ear_w), bw * 0.10, s * 0.055, spot);
            ellipse(w, c(0.75, 0.34 - ear_w), bw * 0.10, s * 0.055, white);
            // 2 tanduk kecil krem
            m.horns(w, sway, horn);

            // Badan & kepala putih bertotol
            ellipse(w, c(0.50, 0.72), bw * 0.25, s * 0.28, white);
            ellipse(w, c(0.36, 0.68), bw * 0.08, s * 0.07, spot);
            ellipse(w, c(0.50, 0.42), bw * 0.21, s * 0.19, white);
            ellipse(w, c(0.39, 0.36), bw * 0.085, s * 0.075, spot);
            dot(w, c(0.61, 0.31), s * 0.045, spot);

            // Moncong pink lebar tersenyum
            ellipse(w, c(0.50, 0.49), bw * 0.17, s * 0.10, snout);
            dot(w, c(0.445, 0.475), s * 0.020, spot);
            dot(w, c(0.555, 0.475), s * 0.020, spot);
            m.smile(w, sway, 0.50, 0.515, 0.080, 0.032);
            m.eyes(w, sway, 0.41, 0.59, 0.38, s * 0.036, 3.72, None);

            // Tali merah & lonceng sapi emas berayun kecil di leher (terlihat utuh di atas composer)
            let swing = 0.015 * (secs * 2.2).sin();
            stroke_curve(w, c(0.32, 0.54), c(0.68, 0.54), c(0.50, 0.59), 3.4, red);
            poly(
                w,
                &[
                    c(0.465 + swing, 0.56),
                    c(0.535 + swing, 0.56),
                    c(0.56 + swing, 0.635),
                    c(0.44 + swing, 0.635),
                ],
                gold,
            );
            dot(w, c(0.50 + swing, 0.645), s * 0.02, hsla(0.10, 0.72, 0.38, 1.0));
        }

        // 23. Anjing St. Bernard cokelat-putih + topeng bulu ramah + tong kayu palang putih di leher
        Mascot::StBernard => {
            let white = if dark { hsla(0.10, 0.14, 0.94, 1.0) } else { hsla(0.10, 0.18, 0.88, 1.0) };
            let coat = hsla(0.06, 0.58, if dark { 0.46 } else { 0.38 }, 1.0);
            let mask = hsla(0.05, 0.46, if dark { 0.28 } else { 0.22 }, 1.0);
            let barrel = hsla(0.07, 0.52, if dark { 0.44 } else { 0.36 }, 1.0);
            let red = hsla(0.99, 0.78, 0.48, 1.0);

            // Telinga jatuh lembut
            m.floppy_ears(w, sway, 0.22, 0.45, bw * 0.085, s * 0.145, mask);
            ellipse(w, c(0.50, 0.72), bw * 0.25, s * 0.28, coat);
            ellipse(w, c(0.50, 0.72), bw * 0.14, s * 0.22, white);
            ellipse(w, c(0.50, 0.43), bw * 0.21, s * 0.19, white);

            // Topeng bulu gelap ramah di sekitar kedua mata
            ellipse(w, c(0.39, 0.38), bw * 0.10, s * 0.10, coat);
            ellipse(w, c(0.61, 0.38), bw * 0.10, s * 0.10, coat);
            ellipse(w, c(0.40, 0.39), bw * 0.075, s * 0.065, mask);
            ellipse(w, c(0.60, 0.39), bw * 0.075, s * 0.065, mask);
            // Jalur putih di tengah dahi
            ellipse(w, c(0.50, 0.36), bw * 0.045, s * 0.10, white);

            m.eyes(w, sway, 0.41, 0.59, 0.40, s * 0.036, 3.89, Some(hsla(0.07, 0.58, 0.42, 1.0)));
            ellipse(w, c(0.50, 0.47), bw * 0.055, s * 0.036, hsla(0.0, 0.0, 0.10, 1.0));
            m.smile(w, sway, 0.50, 0.515, 0.070, 0.030);
            m.blush(w, sway, 0.34, 0.66, 0.48, s * 0.028);

            // Kalung & tong kayu mini bertanda palang putih (utuh di atas tepi composer)
            stroke_curve(w, c(0.33, 0.55), c(0.67, 0.55), c(0.50, 0.60), 3.2, red);
            rect_centered(w, c(0.50, 0.60), bw * 0.18, s * 0.09, 4.0, barrel);
            stroke_line(w, c(0.44, 0.555), c(0.44, 0.645), 1.4, mask);
            stroke_line(w, c(0.56, 0.555), c(0.56, 0.645), 1.4, mask);
            // Palang putih jelas di tengah tong
            stroke_line(w, c(0.50, 0.572), c(0.50, 0.628), 2.2, white);
            stroke_line(w, c(0.47, 0.60), c(0.53, 0.60), 2.2, white);
        }

        // 24. Sapi Highland Skotlandia berbulu tembaga gondrong + poni tebal + tanduk melengkung krem
        Mascot::HighlandCow => {
            let copper = hsla(0.06, 0.58, if dark { 0.48 } else { 0.40 }, 1.0);
            let shaggy = hsla(0.07, 0.62, if dark { 0.56 } else { 0.46 }, 1.0);
            let cream = hsla(0.11, 0.44, if dark { 0.86 } else { 0.78 }, 1.0);
            let snout = hsla(0.10, 0.36, if dark { 0.80 } else { 0.72 }, 1.0);
            let dark_b = hsla(0.06, 0.42, 0.22, 1.0);

            // 2 tanduk melengkung krem di sisi kepala
            for dir in [-1.0f32, 1.0] {
                stroke_curve(
                    w,
                    c(0.50 + dir * 0.17, 0.33),
                    c(0.50 + dir * 0.36, 0.16),
                    c(0.50 + dir * 0.34, 0.33),
                    4.5,
                    cream,
                );
                // Telinga di bawah tanduk
                ellipse(w, c(0.50 + dir * 0.25, 0.40), bw * 0.08, s * 0.045, copper);
            }

            // Badan & kepala gondrong
            ellipse(w, c(0.50, 0.72), bw * 0.26, s * 0.28, copper);
            ellipse(w, c(0.50, 0.44), bw * 0.23, s * 0.20, copper);

            // Moncong krem ramah & mata mengintip di bawah poni
            ellipse(w, c(0.50, 0.51), bw * 0.15, s * 0.095, snout);
            dot(w, c(0.455, 0.495), s * 0.018, dark_b);
            dot(w, c(0.545, 0.495), s * 0.018, dark_b);
            m.smile(w, sway, 0.50, 0.53, 0.065, 0.025);
            m.blush(w, sway, 0.34, 0.66, 0.49, s * 0.030);
            m.eyes(w, sway, 0.41, 0.59, 0.43, s * 0.034, 4.05, None);

            // Poni rambut tebal gondrong menjuntai di atas mata
            let bang_sway = 0.012 * (secs * 1.5).sin();
            for (fx, fy, r) in [
                (0.36f32, 0.30f32, 0.080f32),
                (0.44, 0.27, 0.090),
                (0.55, 0.27, 0.090),
                (0.64, 0.30, 0.080),
            ] {
                dot(w, c(fx, fy), s * r, shaggy);
            }
            for fx in [0.35f32, 0.42, 0.50, 0.58, 0.65] {
                poly(
                    w,
                    &[c(fx - 0.055, 0.30), c(fx + bang_sway, 0.415), c(fx + 0.055, 0.30)],
                    shaggy,
                );
            }
        }

        // 25. Bintang laut merah muda-koral ceria 5 sudut membulat lembut
        Mascot::Starfish => {
            let coral = hsla(0.97, 0.84, if dark { 0.66 } else { 0.58 }, 1.0);
            let spot = hsla(0.97, 0.78, if dark { 0.52 } else { 0.45 }, 0.85);
            let ink = hsla(0.0, 0.0, 0.10, 1.0);
            let bob = 0.020 * (secs * 1.7).sin();
            let rot = 0.05 * (secs * 1.3).sin();
            let cc = c(0.50, 0.46 + bob);

            // Bintang 5 sudut dengan lengan membulat lembut
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + rot + i as f32 * std::f32::consts::TAU / 10.0;
                let rad = if i % 2 == 0 { s * 0.32 } else { s * 0.18 };
                pts.push(point(cc.x + px(a.cos() * rad), cc.y + px(a.sin() * rad)));
            }
            poly(w, &pts, coral);
            for i in 0..5 {
                let a = -std::f32::consts::FRAC_PI_2 + rot + i as f32 * std::f32::consts::TAU / 5.0;
                let tip = point(cc.x + px(a.cos() * s * 0.28), cc.y + px(a.sin() * s * 0.28));
                dot(w, tip, s * 0.072, coral);
                // Bintik lebih gelap di sepanjang lengan
                dot(
                    w,
                    point(cc.x + px(a.cos() * s * 0.22), cc.y + px(a.sin() * s * 0.22)),
                    s * 0.024,
                    spot,
                );
                dot(
                    w,
                    point(cc.x + px(a.cos() * s * 0.28), cc.y + px(a.sin() * s * 0.28)),
                    s * 0.016,
                    spot,
                );
            }

            // Alis mungil, 2 mata besar ceria berkedip, blush & senyum lebar menggemaskan
            stroke_curve(w, c(0.39, 0.35 + bob), c(0.45, 0.34 + bob), c(0.42, 0.325 + bob), 1.4, ink);
            stroke_curve(w, c(0.55, 0.34 + bob), c(0.61, 0.35 + bob), c(0.58, 0.325 + bob), 1.4, ink);
            m.eyes(w, sway, 0.42, 0.58, 0.42 + bob, s * 0.044, 0.58, None);
            m.blush(w, sway, 0.34, 0.66, 0.48 + bob, s * 0.034);
            stroke_curve(w, c(0.41, 0.49 + bob), c(0.59, 0.49 + bob), c(0.50, 0.56 + bob), 1.8, ink);
        }

        _ => return false,
    }
    true
}
