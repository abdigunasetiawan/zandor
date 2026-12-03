//! Maskot kecil yang mengintip di tepi atas composer (burung hantu, kucing, penguin, kepiting, kura-kura, katak).
//! Hanya ±65% bagian atas yang tampak (sisanya di balik composer), jadi wajah selalu di bagian atas. Digambar prosedural seperti
//! `backdrop`, berkedip dan bergerak halus. Warna ilustrasi menyesuaikan tema terang/gelap.
use super::backdrop::{dot, ellipse, poly, Scene};
use gpui::{hsla, point, px, Bounds, Hsla, PathBuilder, Pixels, Window};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mascot {
    Owl,
    Cat,
    Penguin,
    Crab,
    Turtle,
    Frog,
}

impl Mascot {
    pub const ALL: [Mascot; 6] = [Mascot::Owl, Mascot::Cat, Mascot::Penguin, Mascot::Crab, Mascot::Turtle, Mascot::Frog];

    pub fn id(self) -> &'static str {
        match self {
            Mascot::Owl => "owl",
            Mascot::Cat => "cat",
            Mascot::Penguin => "penguin",
            Mascot::Crab => "crab",
            Mascot::Turtle => "turtle",
            Mascot::Frog => "frog",
        }
    }

    /// Pasangan bawaan tiap latar (paket "Ikuti latar"): hewan yang memang hidup di suasana itu.
    pub fn for_scene(s: Scene) -> Mascot {
        match s {
            Scene::Stars | Scene::Fireworks | Scene::City => Mascot::Owl,
            Scene::Fuji | Scene::Room | Scene::Sakura => Mascot::Cat,
            Scene::Aurora | Scene::Snow => Mascot::Penguin,
            Scene::Beach | Scene::Sunset => Mascot::Crab,
            Scene::Reef => Mascot::Turtle,
            Scene::Rain => Mascot::Frog,
        }
    }

    /// `chatMascot`: "auto" → pasangan latar; nama maskot → bebas dipilih; selain itu mati.
    pub fn resolve(setting: &str, scene: Option<Scene>) -> Option<Mascot> {
        match setting {
            "auto" => scene.map(Mascot::for_scene),
            s => Mascot::ALL.into_iter().find(|m| m.id() == s),
        }
    }
}

/// Kedipan: mata tertutup ±0,15 dtk tiap ~4 dtk (fase berbeda per maskot).
fn eye_open(secs: f32, phase: f32) -> f32 {
    let t = (secs + phase) % 4.2;
    if t < 0.15 { (t / 0.075 - 1.).abs().max(0.08) } else { 1. }
}

pub fn paint(kind: Mascot, b: Bounds<Pixels>, dark: bool, secs: f32, w: &mut Window) {
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
    // koordinat lokal 0..1 (alas = y 1.0, tepat di garis atas composer)
    let p = |fx: f32, fy: f32| point(px(x0 + fx * bw), px(y0 + fy * bh));
    let s = bh;
    match kind {
        Mascot::Owl => {
            let body = if dark { hsla(0.07, 0.35, 0.42, 1.) } else { hsla(0.07, 0.4, 0.38, 1.) };
            let belly = if dark { hsla(0.09, 0.35, 0.72, 1.) } else { hsla(0.09, 0.45, 0.78, 1.) };
            let face = if dark { hsla(0.09, 0.3, 0.62, 1.) } else { hsla(0.09, 0.4, 0.7, 1.) };
            // sedikit bergoyang
            let sway = 0.015 * (secs * 1.1).sin();
            let c = |fx: f32, fy: f32| p(fx + sway * (1. - fy), fy);
            // telinga
            poly(w, &[c(0.3, 0.3), c(0.34, 0.08), c(0.44, 0.24)], body);
            poly(w, &[c(0.7, 0.3), c(0.66, 0.08), c(0.56, 0.24)], body);
            // badan + perut
            ellipse(w, c(0.5, 0.62), bw * 0.24, s * 0.38, body);
            ellipse(w, c(0.5, 0.74), bw * 0.15, s * 0.22, belly);
            for i in 0..3 {
                let fy = 0.66 + i as f32 * 0.08;
                let mut pb = PathBuilder::stroke(px(1.));
                pb.move_to(c(0.44, fy));
                pb.curve_to(c(0.56, fy), c(0.5, fy + 0.04));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, Hsla { a: 0.5, ..body });
                }
            }
            // wajah: dua cakram, mata besar berkedip
            let er = s * 0.12;
            let open = eye_open(secs, 0.0);
            for fx in [0.4, 0.6] {
                ellipse(w, c(fx, 0.4), er * 1.25, er * 1.25, face);
                ellipse(w, c(fx, 0.4), er, er * open, hsla(0.14, 0.9, 0.62, 1.));
                if open > 0.5 {
                    // pupil mengikuti gerak pelan
                    let look = 0.012 * (secs * 0.5).sin();
                    dot(w, c(fx + look, 0.4), er * 0.5, hsla(0., 0., 0.08, 1.));
                    dot(w, c(fx + look - 0.015, 0.37), er * 0.16, hsla(0., 0., 1., 0.9));
                } else {
                    let mut pb = PathBuilder::stroke(px(1.5));
                    pb.move_to(c(fx - 0.06, 0.4));
                    pb.line_to(c(fx + 0.06, 0.4));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, hsla(0., 0., 0.1, 1.));
                    }
                }
            }
            poly(w, &[c(0.47, 0.47), c(0.53, 0.47), c(0.5, 0.56)], hsla(0.1, 0.85, 0.5, 1.));
            // kaki di garis composer
            for fx in [0.43, 0.57] {
                for d in [-0.025f32, 0., 0.025] {
                    dot(w, p(fx + d, 0.98), s * 0.03, hsla(0.1, 0.8, 0.5, 1.));
                }
            }
        }
        Mascot::Penguin => {
            let back = if dark { hsla(0.62, 0.2, 0.3, 1.) } else { hsla(0.62, 0.25, 0.18, 1.) };
            let white = hsla(0.6, 0.1, 0.96, 1.);
            let sway = 0.02 * (secs * 1.4).sin();
            let c = |fx: f32, fy: f32| p(fx + sway * (1. - fy), fy);
            ellipse(w, c(0.5, 0.62), bw * 0.24, s * 0.44, back);
            ellipse(w, c(0.5, 0.7), bw * 0.16, s * 0.34, white);
            ellipse(w, c(0.5, 0.36), bw * 0.15, s * 0.14, white);
            let open = eye_open(secs, 0.9);
            for fx in [0.43, 0.57] {
                ellipse(w, c(fx, 0.34), s * 0.04, s * 0.045 * open.max(0.15), hsla(0., 0., 0.08, 1.));
            }
            poly(w, &[c(0.46, 0.41), c(0.54, 0.41), c(0.5, 0.48)], hsla(0.09, 0.9, 0.55, 1.));
            // pipi merona
            for fx in [0.38, 0.62] {
                dot(w, c(fx, 0.44), s * 0.03, hsla(0.97, 0.7, 0.75, 0.6));
            }
            // sayap mengepak pelan
            let flap = 0.05 * (secs * 2.2).sin();
            poly(w, &[c(0.27, 0.5), c(0.2, 0.78 + flap), c(0.3, 0.75)], back);
            poly(w, &[c(0.73, 0.5), c(0.8, 0.78 - flap), c(0.7, 0.75)], back);
        }
        Mascot::Crab => {
            let shell = hsla(0.02, 0.75, if dark { 0.58 } else { 0.52 }, 1.);
            let side = 0.04 * (secs * 0.9).sin();
            let c = |fx: f32, fy: f32| p(fx + side, fy);
            // capit terangkat bergantian
            for (dir, ph) in [(-1.0f32, 0.0f32), (1.0, 1.6)] {
                let lift = 0.06 * (secs * 2. + ph).sin().max(0.);
                let base = c(0.5 + dir * 0.22, 0.55);
                let tip = c(0.5 + dir * 0.36, 0.22 - lift);
                let mut pb = PathBuilder::stroke(px((s * 0.06).max(2.)));
                pb.move_to(base);
                pb.line_to(tip);
                if let Ok(path) = pb.build() {
                    w.paint_path(path, shell);
                }
                ellipse(w, tip, s * 0.1, s * 0.08, shell);
                poly(w, &[tip, point(tip.x + px(dir * s * 0.12), tip.y - px(s * 0.1)), point(tip.x + px(dir * s * 0.04), tip.y - px(s * 0.02))], hsla(0., 0., 0., 0.));
            }
            ellipse(w, c(0.5, 0.65), bw * 0.24, s * 0.2, shell);
            // mata bertangkai
            let open = eye_open(secs, 2.3);
            for fx in [0.43, 0.57] {
                let mut pb = PathBuilder::stroke(px(2.));
                pb.move_to(c(fx, 0.52));
                pb.line_to(c(fx, 0.36));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, shell);
                }
                dot(w, c(fx, 0.34), s * 0.06, hsla(0., 0., 0.98, 1.));
                ellipse(w, c(fx, 0.34), s * 0.03, s * 0.03 * open.max(0.15), hsla(0., 0., 0.08, 1.));
            }
            let mut pb = PathBuilder::stroke(px(1.3));
            pb.move_to(c(0.45, 0.68));
            pb.curve_to(c(0.55, 0.68), c(0.5, 0.74));
            if let Ok(path) = pb.build() {
                w.paint_path(path, hsla(0., 0., 0.1, 0.8));
            }
        }
        Mascot::Turtle => {
            let skin = hsla(0.3, 0.45, if dark { 0.55 } else { 0.45 }, 1.);
            let shell = hsla(0.33, 0.5, if dark { 0.35 } else { 0.3 }, 1.);
            let bob = 0.02 * (secs * 1.3).sin();
            // kepala menyembul ke kanan atas, cangkang membulat di bawahnya
            let head = p(0.7, 0.36 + bob);
            ellipse(w, head, s * 0.15, s * 0.13, skin);
            ellipse(w, p(0.45, 0.68), bw * 0.3, s * 0.3, shell);
            for (fx, fy) in [(0.35, 0.6), (0.5, 0.55), (0.62, 0.65), (0.42, 0.75), (0.55, 0.78)] {
                dot(w, p(fx, fy), s * 0.06, hsla(0.3, 0.4, if dark { 0.45 } else { 0.4 }, 1.));
            }
            let open = eye_open(secs, 3.1);
            ellipse(w, point(head.x + px(s * 0.05), head.y - px(s * 0.03)), s * 0.03, s * 0.035 * open.max(0.15), hsla(0., 0., 0.08, 1.));
            let mut pb = PathBuilder::stroke(px(1.2));
            pb.move_to(point(head.x + px(s * 0.02), head.y + px(s * 0.05)));
            pb.curve_to(point(head.x + px(s * 0.11), head.y + px(s * 0.04)), point(head.x + px(s * 0.07), head.y + px(s * 0.08)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, hsla(0., 0., 0.1, 0.8));
            }
        }
        Mascot::Frog => {
            let green = hsla(0.3, 0.55, if dark { 0.5 } else { 0.42 }, 1.);
            let belly = hsla(0.18, 0.5, 0.78, 1.);
            let breathe = 1. + 0.03 * (secs * 2.5).sin();
            ellipse(w, p(0.5, 0.66), bw * 0.27 * breathe, s * 0.3, green);
            ellipse(w, p(0.5, 0.74), bw * 0.16, s * 0.18, belly);
            let open = eye_open(secs, 0.4);
            for fx in [0.36, 0.64] {
                dot(w, p(fx, 0.36), s * 0.11, green);
                dot(w, p(fx, 0.35), s * 0.075, hsla(0., 0., 0.98, 1.));
                ellipse(w, p(fx, 0.35), s * 0.04, s * 0.045 * open.max(0.15), hsla(0., 0., 0.08, 1.));
            }
            let mut pb = PathBuilder::stroke(px(1.4));
            pb.move_to(p(0.38, 0.52));
            pb.curve_to(p(0.62, 0.52), p(0.5, 0.6));
            if let Ok(path) = pb.build() {
                w.paint_path(path, hsla(0., 0., 0.1, 0.8));
            }
            for fx in [0.34, 0.66] {
                dot(w, p(fx, 0.5), s * 0.03, hsla(0.97, 0.7, 0.7, 0.6));
            }
        }
        Mascot::Cat => {
            let fur = if dark { hsla(0.07, 0.15, 0.62, 1.) } else { hsla(0.0, 0.0, 0.22, 1.) };
            let inner = hsla(0.97, 0.55, 0.72, 1.);
            // ekor bergoyang di kanan
            let wag = (secs * 1.6).sin();
            let mut pb = PathBuilder::stroke(px((s * 0.07).max(3.)));
            pb.move_to(p(0.66, 0.95));
            pb.curve_to(p(0.88 + 0.06 * wag, 0.45), p(0.95, 0.95));
            if let Ok(path) = pb.build() {
                w.paint_path(path, fur);
            }
            // badan duduk + kepala
            ellipse(w, p(0.47, 0.76), bw * 0.22, s * 0.25, fur);
            let tilt = 0.01 * (secs * 0.7).sin();
            let h = |fx: f32, fy: f32| p(fx + tilt, fy);
            ellipse(w, h(0.47, 0.42), bw * 0.19, s * 0.2, fur);
            // telinga
            poly(w, &[h(0.31, 0.36), h(0.33, 0.12), h(0.44, 0.27)], fur);
            poly(w, &[h(0.63, 0.36), h(0.61, 0.12), h(0.5, 0.27)], fur);
            poly(w, &[h(0.34, 0.31), h(0.35, 0.18), h(0.41, 0.27)], inner);
            poly(w, &[h(0.6, 0.31), h(0.59, 0.18), h(0.53, 0.27)], inner);
            // mata berkedip
            let open = eye_open(secs, 1.7);
            let eye = hsla(0.3, 0.75, 0.55, 1.);
            for fx in [0.4, 0.54] {
                if open > 0.5 {
                    ellipse(w, h(fx, 0.41), s * 0.05, s * 0.06 * open, eye);
                    ellipse(w, h(fx, 0.41), s * 0.015, s * 0.05 * open, hsla(0., 0., 0.05, 1.));
                } else {
                    let mut pb = PathBuilder::stroke(px(1.5));
                    pb.move_to(h(fx - 0.04, 0.41));
                    pb.curve_to(h(fx + 0.04, 0.41), h(fx, 0.44));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, hsla(0., 0., if dark { 0.15 } else { 0.85 }, 1.));
                    }
                }
            }
            poly(w, &[h(0.45, 0.48), h(0.49, 0.48), h(0.47, 0.51)], inner);
            // kumis
            let whisk = Hsla { a: 0.7, ..hsla(0., 0., if dark { 0.9 } else { 0.75 }, 1.) };
            for (dx, dy) in [(-1.0f32, -0.02f32), (-1.0, 0.02), (1.0, -0.02), (1.0, 0.02)] {
                let mut pb = PathBuilder::stroke(px(0.8));
                pb.move_to(h(0.47 + dx * 0.05, 0.5));
                pb.line_to(h(0.47 + dx * 0.2, 0.5 + dy * 2.));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, whisk);
                }
            }
            // kaki depan
            for fx in [0.41, 0.53] {
                ellipse(w, p(fx, 0.97), bw * 0.05, s * 0.04, fur);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maskot_otomatis() {
        assert_eq!(Mascot::resolve("auto", Some(Scene::Stars)), Some(Mascot::Owl));
        assert_eq!(Mascot::resolve("auto", Some(Scene::Beach)), Some(Mascot::Crab));
        assert_eq!(Mascot::resolve("auto", Some(Scene::Reef)), Some(Mascot::Turtle));
        assert_eq!(Mascot::resolve("auto", Some(Scene::Rain)), Some(Mascot::Frog));
        assert_eq!(Mascot::resolve("auto", Some(Scene::Snow)), Some(Mascot::Penguin));
        // setiap latar punya pasangan & setiap id maskot bisa dipilih bebas
        for sc in Scene::ALL {
            let _ = Mascot::for_scene(sc);
        }
        assert!(Mascot::ALL.iter().all(|m| Mascot::resolve(m.id(), None) == Some(*m)));
        assert_eq!(Mascot::resolve("auto", None), None);
        assert_eq!(Mascot::resolve("off", Some(Scene::Stars)), None);
        assert_eq!(Mascot::resolve("cat", None), Some(Mascot::Cat));
    }
    #[test]
    fn kedip_singkat() {
        assert!(eye_open(1.0, 0.) == 1.);
        assert!(eye_open(4.2 + 0.075, 0.) < 0.2);
    }
}
