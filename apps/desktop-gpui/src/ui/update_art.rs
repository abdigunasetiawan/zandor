//! Ilustrasi prosedural bertema pembaruan ("versi baru") untuk kartu & modal pemberitahuan update. Digambar langsung
//! (tanpa berkas gambar) sehingga tajam di semua zoom dan menyesuaikan tema terang/gelap. Komposisi diukur dari tinggi
//! bingkai dan dipusatkan, jadi tetap proporsional di kartu lebar maupun panel hampir persegi.
use super::backdrop::{arc_stroke, dot, ellipse, poly, rnd, rot_ellipse};
use gpui::{fill, hsla, linear_color_stop, linear_gradient, point, px, size, Bounds, Hsla, Pixels, Point, Window};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateArt {
    Rocket,
    Gift,
    Sprout,
    Butterfly,
    Sunrise,
    Stairs,
    Refresh,
    Parcel,
    Badge,
    Layers,
}

impl UpdateArt {
    pub const ALL: [UpdateArt; 10] = [
        UpdateArt::Rocket,
        UpdateArt::Gift,
        UpdateArt::Sprout,
        UpdateArt::Butterfly,
        UpdateArt::Sunrise,
        UpdateArt::Stairs,
        UpdateArt::Refresh,
        UpdateArt::Parcel,
        UpdateArt::Badge,
        UpdateArt::Layers,
    ];

    pub fn id(self) -> &'static str {
        match self {
            UpdateArt::Rocket => "rocket",
            UpdateArt::Gift => "gift",
            UpdateArt::Sprout => "sprout",
            UpdateArt::Butterfly => "butterfly",
            UpdateArt::Sunrise => "sunrise",
            UpdateArt::Stairs => "stairs",
            UpdateArt::Refresh => "refresh",
            UpdateArt::Parcel => "parcel",
            UpdateArt::Badge => "badge",
            UpdateArt::Layers => "layers",
        }
    }
}

fn c(h: f32, s: f32, l: f32, a: f32) -> Hsla {
    hsla(h / 360., s, l, a)
}

/// Pena: koordinat dalam satuan tinggi bingkai (`u`), `dx` dari tengah horizontal, `dy` dari atas (0..1).
struct Pen {
    b: Bounds<Pixels>,
    x0: f32,
    y0: f32,
    bw: f32,
    cx: f32,
    u: f32,
    dark: bool,
}

impl Pen {
    fn at(&self, dx: f32, dy: f32) -> Point<Pixels> {
        point(px(self.cx + dx * self.u), px(self.y0 + dy * self.u))
    }
    fn r(&self, f: f32) -> f32 {
        f * self.u
    }
    /// Separuh lebar bingkai dalam satuan tinggi (batas `dx`).
    fn half(&self) -> f32 {
        self.bw / self.u / 2.
    }
    /// Pilih warna sesuai tema.
    fn pick(&self, dark: Hsla, light: Hsla) -> Hsla {
        if self.dark { dark } else { light }
    }
    fn bg(&self, w: &mut Window, top: Hsla, bottom: Hsla) {
        w.paint_quad(fill(self.b, linear_gradient(180., linear_color_stop(top, 0.), linear_color_stop(bottom, 1.))));
    }
    fn line(&self, w: &mut Window, a: (f32, f32), b: (f32, f32), width: f32, col: Hsla) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt().max(1e-4);
        let (nx, ny) = (-dy / len * width / 2., dx / len * width / 2.);
        poly(w, &[self.at(a.0 + nx, a.1 + ny), self.at(b.0 + nx, b.1 + ny), self.at(b.0 - nx, b.1 - ny), self.at(a.0 - nx, a.1 - ny)], col);
        dot(w, self.at(a.0, a.1), self.r(width / 2.), col);
        dot(w, self.at(b.0, b.1), self.r(width / 2.), col);
    }
    fn rect(&self, w: &mut Window, dx: f32, dy: f32, fw: f32, fh: f32, radius: f32, bg: impl Into<gpui::Background>) {
        let o = self.at(dx, dy);
        w.paint_quad(fill(Bounds::new(o, size(px(self.r(fw)), px(self.r(fh)))), bg).corner_radii(px(self.r(radius))));
    }
    fn tri(&self, w: &mut Window, a: (f32, f32), b: (f32, f32), c2: (f32, f32), col: Hsla) {
        poly(w, &[self.at(a.0, a.1), self.at(b.0, b.1), self.at(c2.0, c2.1)], col);
    }
    fn glow(&self, w: &mut Window, dx: f32, dy: f32, rad: f32, col: Hsla) {
        let n = 22;
        for s in 0..n {
            let f = 1. - s as f32 / n as f32;
            dot(w, self.at(dx, dy), self.r(rad) * f * f.sqrt(), Hsla { a: col.a * 0.05, ..col });
        }
    }
    /// Kilau bintang empat sudut.
    fn sparkle(&self, w: &mut Window, dx: f32, dy: f32, rad: f32, col: Hsla) {
        let (r, k) = (rad, rad * 0.22);
        poly(
            w,
            &[
                self.at(dx, dy - r),
                self.at(dx + k, dy - k),
                self.at(dx + r, dy),
                self.at(dx + k, dy + k),
                self.at(dx, dy + r),
                self.at(dx - k, dy + k),
                self.at(dx - r, dy),
                self.at(dx - k, dy - k),
            ],
            col,
        );
    }
    /// Bintang kecil tersebar di seluruh bingkai (`maxy` = batas bawah).
    fn stars(&self, w: &mut Window, n: u32, maxy: f32, a: f32, col: Hsla, salt: u32) {
        let h = self.half();
        for i in 0..n {
            let (fx, fy) = ((rnd(i, salt) * 2. - 1.) * h, rnd(i, salt + 1) * maxy);
            dot(w, self.at(fx, fy), 0.5 + rnd(i, salt + 2) * 1.1, Hsla { a: a * (0.4 + 0.6 * rnd(i, salt + 3)), ..col });
        }
    }
    /// Awan lembut dari beberapa elips.
    fn cloud(&self, w: &mut Window, dx: f32, dy: f32, s: f32, col: Hsla) {
        ellipse(w, self.at(dx, dy), self.r(0.16 * s), self.r(0.055 * s), col);
        dot(w, self.at(dx - 0.05 * s, dy - 0.03 * s), self.r(0.06 * s), col);
        dot(w, self.at(dx + 0.04 * s, dy - 0.045 * s), self.r(0.075 * s), col);
    }
    /// Konfeti persegi kecil berotasi.
    fn confetti(&self, w: &mut Window, n: u32, cols: &[Hsla], salt: u32) {
        let h = self.half();
        for i in 0..n {
            let (fx, fy) = ((rnd(i, salt) * 2. - 1.) * h * 0.95, 0.05 + rnd(i, salt + 1) * 0.9);
            let col = cols[(rnd(i, salt + 2) * cols.len() as f32) as usize % cols.len()];
            rot_ellipse(w, self.at(fx, fy), self.r(0.018), self.r(0.008), rnd(i, salt + 3) * PI, col);
        }
    }
}

/// Gambar ilustrasi `art` memenuhi `b`.
pub fn paint(art: UpdateArt, b: Bounds<Pixels>, dark: bool, w: &mut Window) {
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
    if bw < 1. || bh < 1. {
        return;
    }
    let p = Pen { b, x0, y0, bw, cx: x0 + bw / 2., u: bh, dark };
    // Komposisi boleh melewati tepi (bukit, tanah, asap): dipotong tepat di bingkai.
    w.with_content_mask(Some(gpui::ContentMask { bounds: b }), |w| paint_in(&p, art, w));
}

fn paint_in(p: &Pen, art: UpdateArt, w: &mut Window) {
    match art {
        UpdateArt::Rocket => rocket(p, w),
        UpdateArt::Gift => gift(p, w),
        UpdateArt::Sprout => sprout(p, w),
        UpdateArt::Butterfly => butterfly(p, w),
        UpdateArt::Sunrise => sunrise(p, w),
        UpdateArt::Stairs => stairs(p, w),
        UpdateArt::Refresh => refresh(p, w),
        UpdateArt::Parcel => parcel(p, w),
        UpdateArt::Badge => badge(p, w),
        UpdateArt::Layers => layers(p, w),
    }
}

/// 1. Roket meluncur: versi baru lepas landas.
fn rocket(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(235., 0.45, 0.12, 1.), c(212., 0.85, 0.84, 1.)), p.pick(c(260., 0.4, 0.24, 1.), c(228., 0.8, 0.95, 1.)));
    p.stars(w, 40, 0.8, if p.dark { 0.9 } else { 0.0 }, c(0., 0., 1., 1.), 11);
    let h = p.half();
    // garis kecepatan
    for i in 0..6 {
        let dx = (rnd(i, 3) * 2. - 1.) * h * 0.8;
        let dy = 0.1 + rnd(i, 4) * 0.6;
        if dx.abs() > 0.16 {
            p.line(w, (dx, dy), (dx, dy + 0.12 + rnd(i, 5) * 0.1), 0.008, p.pick(c(0., 0., 1., 0.25), c(225., 0.6, 0.45, 0.25)));
        }
    }
    // asap di dasar
    let smoke = p.pick(c(230., 0.2, 0.75, 0.55), c(0., 0., 1., 0.9));
    for i in 0..9 {
        let dx = (i as f32 - 4.) * 0.075;
        let s = 1. - (i as f32 - 4.).abs() * 0.12;
        dot(w, p.at(dx, 1.0 - 0.02 * s), p.r(0.085 * s), smoke);
    }
    // api
    p.glow(w, 0., 0.8, 0.22, c(30., 1., 0.6, 1.));
    ellipse(w, p.at(0., 0.8), p.r(0.05), p.r(0.12), c(25., 1., 0.55, 1.));
    ellipse(w, p.at(0., 0.78), p.r(0.03), p.r(0.08), c(48., 1., 0.68, 1.));
    // sirip
    let fin = c(352., 0.75, 0.56, 1.);
    p.tri(w, (-0.07, 0.52), (-0.14, 0.72), (-0.05, 0.68), fin);
    p.tri(w, (0.07, 0.52), (0.14, 0.72), (0.05, 0.68), fin);
    // badan + hidung
    ellipse(w, p.at(0., 0.42), p.r(0.075), p.r(0.26), c(220., 0.2, 0.97, 1.));
    poly(w, &[p.at(-0.055, 0.25), p.at(0., 0.15), p.at(0.055, 0.25)], fin);
    ellipse(w, p.at(0., 0.255), p.r(0.055), p.r(0.04), fin);
    p.rect(w, -0.075, 0.6, 0.15, 0.04, 0.01, c(220., 0.15, 0.82, 1.));
    // jendela
    dot(w, p.at(0., 0.4), p.r(0.042), c(220., 0.2, 0.78, 1.));
    dot(w, p.at(0., 0.4), p.r(0.031), c(205., 0.85, 0.55, 1.));
    dot(w, p.at(-0.01, 0.39), p.r(0.009), c(0., 0., 1., 0.8));
    p.sparkle(w, 0.3, 0.22, 0.03, c(48., 1., 0.75, 0.95));
    p.sparkle(w, -0.32, 0.35, 0.022, c(0., 0., 1., 0.8));
}

/// 2. Kado terbuka: ada hadiah di versi baru.
fn gift(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(325., 0.35, 0.14, 1.), c(340., 0.75, 0.94, 1.)), p.pick(c(15., 0.4, 0.2, 1.), c(28., 0.85, 0.9, 1.)));
    // sinar dari dalam kotak
    for i in 0..7 {
        let a = -PI / 2. + (i as f32 - 3.) * 0.26;
        let (l, s) = (0.5, 0.06);
        poly(
            w,
            &[p.at(0., 0.47), p.at(a.cos() * l - s, 0.47 + a.sin() * l), p.at(a.cos() * l + s, 0.47 + a.sin() * l)],
            c(48., 1., 0.7, if p.dark { 0.16 } else { 0.35 }),
        );
    }
    p.glow(w, 0., 0.45, 0.3, c(45., 1., 0.65, 1.));
    let (bx, lid) = (c(352., 0.7, 0.58, 1.), c(352., 0.72, 0.64, 1.));
    let gold = c(43., 0.95, 0.58, 1.);
    // kotak
    p.rect(w, -0.2, 0.5, 0.4, 0.38, 0.03, bx);
    p.rect(w, -0.03, 0.5, 0.06, 0.38, 0., gold);
    // tutup terangkat & miring
    poly(w, &[p.at(-0.25, 0.33), p.at(0.2, 0.25), p.at(0.215, 0.33), p.at(-0.235, 0.41)], lid);
    poly(w, &[p.at(-0.05, 0.3), p.at(0.01, 0.29), p.at(0.025, 0.37), p.at(-0.035, 0.38)], gold);
    // pita
    rot_ellipse(w, p.at(-0.06, 0.24), p.r(0.065), p.r(0.035), -0.5, gold);
    rot_ellipse(w, p.at(0.06, 0.22), p.r(0.065), p.r(0.035), 0.3, gold);
    dot(w, p.at(0., 0.25), p.r(0.025), c(38., 0.9, 0.5, 1.));
    p.sparkle(w, -0.22, 0.12, 0.03, c(48., 1., 0.8, 1.));
    p.sparkle(w, 0.26, 0.1, 0.022, c(0., 0., 1., 0.9));
    p.sparkle(w, 0.1, 0.06, 0.016, c(48., 1., 0.8, 0.9));
    p.confetti(w, 26, &[c(200., 0.8, 0.6, 0.9), c(150., 0.6, 0.5, 0.9), c(48., 1., 0.6, 0.9), c(330., 0.8, 0.65, 0.9)], 21);
}

/// 3. Tunas baru: tumbuh dari versi sebelumnya.
fn sprout(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(170., 0.3, 0.12, 1.), c(165., 0.55, 0.93, 1.)), p.pick(c(140., 0.3, 0.2, 1.), c(95., 0.55, 0.88, 1.)));
    p.glow(w, 0.45, 0.2, 0.35, c(48., 1., 0.65, 1.));
    dot(w, p.at(0.45, 0.2), p.r(0.07), c(46., 1., if p.dark { 0.62 } else { 0.68 }, 1.));
    // tanah
    ellipse(w, p.at(0., 1.0), p.r(0.55), p.r(0.18), p.pick(c(28., 0.35, 0.22, 1.), c(28., 0.45, 0.45, 1.)));
    ellipse(w, p.at(0., 0.96), p.r(0.42), p.r(0.09), p.pick(c(28., 0.35, 0.28, 1.), c(28., 0.45, 0.52, 1.)));
    let green = c(135., 0.55, 0.45, 1.);
    p.line(w, (0., 0.9), (0., 0.47), 0.024, green);
    rot_ellipse(w, p.at(-0.1, 0.5), p.r(0.11), p.r(0.05), 0.45, c(120., 0.5, 0.5, 1.));
    rot_ellipse(w, p.at(0.1, 0.42), p.r(0.12), p.r(0.055), -0.45, c(110., 0.6, 0.55, 1.));
    // daun baru yang berkilau
    p.glow(w, 0.01, 0.33, 0.12, c(90., 0.9, 0.7, 1.));
    rot_ellipse(w, p.at(0.01, 0.33), p.r(0.035), p.r(0.065), 0.15, c(95., 0.75, 0.62, 1.));
    p.sparkle(w, 0.12, 0.25, 0.025, c(55., 1., 0.8, 1.));
    p.sparkle(w, -0.14, 0.3, 0.017, c(0., 0., 1., 0.85));
    for i in 0..10 {
        let dx = (rnd(i, 31) * 2. - 1.) * p.half() * 0.9;
        dot(w, p.at(dx, 0.15 + rnd(i, 32) * 0.55), p.r(0.006), c(80., 0.8, 0.85, 0.6));
    }
}

/// 4. Kupu-kupu keluar dari kepompong: perubahan menjadi lebih baik.
fn butterfly(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(268., 0.35, 0.14, 1.), c(275., 0.65, 0.94, 1.)), p.pick(c(305., 0.35, 0.22, 1.), c(320., 0.6, 0.92, 1.)));
    let brown = p.pick(c(25., 0.3, 0.35, 1.), c(25., 0.35, 0.4, 1.));
    p.line(w, (-0.8, 0.14), (-0.22, 0.2), 0.02, brown);
    p.line(w, (-0.5, 0.165), (-0.42, 0.26), 0.006, brown);
    rot_ellipse(w, p.at(-0.42, 0.37), p.r(0.05), p.r(0.11), 0.08, c(40., 0.4, 0.62, 1.));
    p.line(w, (-0.44, 0.3), (-0.4, 0.44), 0.006, c(30., 0.4, 0.35, 0.8));
    // jejak terbang
    for i in 0..9 {
        let t = i as f32 / 8.;
        let dx = -0.36 + t * 0.5;
        let dy = 0.5 - (t * PI).sin() * 0.14 + t * 0.04;
        dot(w, p.at(dx, dy), p.r(0.008), c(0., 0., 1., if p.dark { 0.5 } else { 0.85 }));
    }
    // kupu-kupu
    let (bx, by) = (0.3, 0.48);
    let (up, low) = (c(320., 0.8, 0.62, 1.), c(28., 0.95, 0.62, 1.));
    rot_ellipse(w, p.at(bx - 0.13, by - 0.1), p.r(0.16), p.r(0.12), -0.5, up);
    rot_ellipse(w, p.at(bx + 0.13, by - 0.1), p.r(0.16), p.r(0.12), 0.5, up);
    rot_ellipse(w, p.at(bx - 0.1, by + 0.1), p.r(0.1), p.r(0.08), 0.5, low);
    rot_ellipse(w, p.at(bx + 0.1, by + 0.1), p.r(0.1), p.r(0.08), -0.5, low);
    dot(w, p.at(bx - 0.15, by - 0.12), p.r(0.035), c(0., 0., 1., 0.6));
    dot(w, p.at(bx + 0.15, by - 0.12), p.r(0.035), c(0., 0., 1., 0.6));
    dot(w, p.at(bx - 0.1, by + 0.11), p.r(0.02), c(48., 1., 0.8, 0.8));
    dot(w, p.at(bx + 0.1, by + 0.11), p.r(0.02), c(48., 1., 0.8, 0.8));
    ellipse(w, p.at(bx, by), p.r(0.022), p.r(0.13), c(270., 0.3, 0.2, 1.));
    p.line(w, (bx, by - 0.12), (bx - 0.06, by - 0.25), 0.009, c(270., 0.3, 0.2, 1.));
    p.line(w, (bx, by - 0.12), (bx + 0.06, by - 0.25), 0.009, c(270., 0.3, 0.2, 1.));
    p.sparkle(w, bx + 0.2, by - 0.2, 0.025, c(48., 1., 0.8, 1.));
    p.sparkle(w, bx - 0.18, by - 0.25, 0.018, c(0., 0., 1., 0.9));
}

/// 5. Matahari terbit: hari baru, versi baru.
fn sunrise(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(240., 0.4, 0.15, 1.), c(205., 0.75, 0.86, 1.)), p.pick(c(18., 0.6, 0.38, 1.), c(35., 0.95, 0.84, 1.)));
    p.stars(w, 24, 0.35, if p.dark { 0.7 } else { 0. }, c(0., 0., 1., 1.), 41);
    let (sx, sy) = (0., 0.78);
    for i in 0..12 {
        let a = PI + (i as f32 + 0.5) * PI / 12.;
        let (l0, l1) = (0.24, 0.42);
        p.line(w, (sx + a.cos() * l0, sy + a.sin() * l0), (sx + a.cos() * l1, sy + a.sin() * l1), 0.014, c(42., 1., 0.66, 0.7));
    }
    p.glow(w, sx, sy, 0.5, c(35., 1., 0.6, 1.));
    dot(w, p.at(sx, sy), p.r(0.2), c(40., 1., 0.62, 1.));
    dot(w, p.at(sx, sy), p.r(0.16), c(48., 1., 0.7, 1.));
    let h = p.half();
    ellipse(w, p.at(-h * 0.55, 0.98), p.r(h * 0.75), p.r(0.2), p.pick(c(250., 0.3, 0.18, 1.), c(150., 0.35, 0.55, 1.)));
    ellipse(w, p.at(h * 0.6, 1.0), p.r(h * 0.7), p.r(0.18), p.pick(c(255., 0.3, 0.14, 1.), c(150., 0.4, 0.45, 1.)));
    p.rect(w, -h - 0.1, 0.92, h * 2. + 0.2, 0.1, 0., p.pick(c(255., 0.3, 0.12, 1.), c(150., 0.4, 0.42, 1.)));
    p.cloud(w, -0.4, 0.3, 1., c(0., 0., 1., if p.dark { 0.18 } else { 0.85 }));
    p.cloud(w, 0.45, 0.42, 0.75, c(0., 0., 1., if p.dark { 0.14 } else { 0.75 }));
}

/// 6. Tangga versi: tiap rilis naik satu anak tangga.
fn stairs(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(198., 0.35, 0.12, 1.), c(195., 0.6, 0.94, 1.)), p.pick(c(220., 0.35, 0.21, 1.), c(212., 0.6, 0.88, 1.)));
    let h = p.half();
    let grid = p.pick(c(0., 0., 1., 0.06), c(215., 0.5, 0.4, 0.08));
    let mut gx = -h;
    while gx < h {
        let mut gy = 0.08;
        while gy < 1. {
            dot(w, p.at(gx, gy), 1.0, grid);
            gy += 0.08;
        }
        gx += 0.08;
    }
    let n = 5;
    for i in 0..n {
        let dx = -0.4 + i as f32 * 0.17;
        let hgt = 0.16 + i as f32 * 0.13;
        let last = i == n - 1;
        let col = if last { c(150., 0.65, 0.48, 1.) } else { p.pick(c(205., 0.35, 0.4 + i as f32 * 0.06, 1.), c(210., 0.55, 0.72 - i as f32 * 0.05, 1.)) };
        if last {
            p.glow(w, dx + 0.06, 0.88 - hgt, 0.25, c(150., 0.8, 0.55, 1.));
        }
        p.rect(w, dx, 0.88 - hgt, 0.12, hgt, 0.02, col);
    }
    // panah naik di atas anak tangga terakhir
    let ax = -0.4 + 4. * 0.17 + 0.06;
    p.line(w, (ax, 0.2), (ax, 0.08), 0.022, c(150., 0.7, 0.5, 1.));
    p.tri(w, (ax - 0.05, 0.1), (ax, 0.02), (ax + 0.05, 0.1), c(150., 0.7, 0.5, 1.));
    p.sparkle(w, ax + 0.12, 0.1, 0.022, c(48., 1., 0.75, 1.));
    p.rect(w, -h - 0.1, 0.88, h * 2. + 0.2, 0.004, 0., p.pick(c(0., 0., 1., 0.2), c(215., 0.4, 0.4, 0.3)));
}

/// 7. Panah putar: memperbarui.
fn refresh(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(228., 0.42, 0.13, 1.), c(226., 0.75, 0.94, 1.)), p.pick(c(255., 0.4, 0.24, 1.), c(255., 0.7, 0.9, 1.)));
    p.stars(w, 30, 1., if p.dark { 0.6 } else { 0.25 }, p.pick(c(0., 0., 1., 1.), c(240., 0.6, 0.5, 1.)), 51);
    let (cx, cy, r) = (0., 0.5, 0.27);
    p.glow(w, cx, cy, 0.45, c(195., 0.9, 0.6, 1.));
    let col = c(190., 0.85, if p.dark { 0.62 } else { 0.48 }, 1.);
    let width = p.r(0.055);
    for k in 0..2 {
        let a0 = -PI / 2. + 0.35 + k as f32 * PI;
        let a1 = a0 + PI - 0.7;
        arc_stroke(w, p.at(cx, cy), p.r(r), p.r(r), a0, a1, 0., width, col);
        // kepala panah di ujung a1, menghadap searah putaran
        let (ex, ey) = (cx + a1.cos() * r, cy + a1.sin() * r);
        let (tx, ty) = (-a1.sin(), a1.cos());
        let (nx, ny) = (a1.cos(), a1.sin());
        let s = 0.075;
        p.tri(w, (ex + nx * s, ey + ny * s), (ex - nx * s, ey - ny * s), (ex + tx * s * 1.2, ey + ty * s * 1.2), col);
    }
    p.sparkle(w, cx, cy, 0.09, c(48., 1., 0.75, 1.));
    for i in 0..3 {
        let a = i as f32 * TAU / 3. + 0.6;
        dot(w, p.at(cx + a.cos() * 0.4, cy + a.sin() * 0.4), p.r(0.015), c(0., 0., 1., 0.7));
    }
}

/// 8. Paket berparasut: versi baru diantar ke perangkat.
fn parcel(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(208., 0.42, 0.15, 1.), c(200., 0.8, 0.88, 1.)), p.pick(c(222., 0.4, 0.26, 1.), c(195., 0.65, 0.96, 1.)));
    p.stars(w, 20, 0.5, if p.dark { 0.6 } else { 0. }, c(0., 0., 1., 1.), 61);
    p.cloud(w, -0.45, 0.62, 1., c(0., 0., 1., if p.dark { 0.15 } else { 0.9 }));
    p.cloud(w, 0.5, 0.3, 0.8, c(0., 0., 1., if p.dark { 0.12 } else { 0.8 }));
    // kanopi parasut: irisan berwarna berselang
    let (cx, cy, rx, ry) = (0., 0.3, 0.27, 0.19);
    let n = 6;
    for i in 0..n {
        let (a0, a1) = (PI + i as f32 * PI / n as f32, PI + (i + 1) as f32 * PI / n as f32);
        let mut pts = vec![p.at(cx, cy)];
        for s in 0..=6 {
            let a = a0 + (a1 - a0) * s as f32 / 6.;
            pts.push(p.at(cx + a.cos() * rx, cy + a.sin() * ry));
        }
        poly(w, &pts, if i % 2 == 0 { c(352., 0.75, 0.6, 1.) } else { c(0., 0., 0.97, 1.) });
    }
    ellipse(w, p.at(cx, cy), p.r(rx), p.r(0.025), p.pick(c(352., 0.5, 0.4, 1.), c(352., 0.5, 0.5, 1.)));
    // tali
    let line = p.pick(c(0., 0., 0.85, 0.7), c(220., 0.2, 0.35, 0.7));
    let (bx, by, bw2, bh2) = (0., 0.66, 0.11, 0.16);
    for (x0, x1) in [(-rx, -bw2), (-0.09, -0.05), (0.09, 0.05), (rx, bw2)] {
        p.line(w, (cx + x0, cy), (bx + x1, by - bh2 / 2.), 0.005, line);
    }
    // kotak
    p.rect(w, bx - bw2, by - bh2 / 2., bw2 * 2., bh2, 0.02, c(32., 0.5, 0.55, 1.));
    p.rect(w, bx - 0.02, by - bh2 / 2., 0.04, bh2, 0., c(32., 0.45, 0.42, 1.));
    // panah unduh di sisi kotak
    p.line(w, (bx + 0.065, by - 0.04), (bx + 0.065, by + 0.03), 0.012, c(0., 0., 1., 0.9));
    p.tri(w, (bx + 0.04, by + 0.02), (bx + 0.09, by + 0.02), (bx + 0.065, by + 0.055), c(0., 0., 1., 0.9));
}

/// 9. Lencana "baru": bintang bergerigi dengan konfeti.
fn badge(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(285., 0.38, 0.14, 1.), c(45., 0.95, 0.92, 1.)), p.pick(c(230., 0.42, 0.22, 1.), c(330., 0.75, 0.93, 1.)));
    p.confetti(w, 34, &[c(200., 0.85, 0.6, 1.), c(150., 0.6, 0.5, 1.), c(48., 1., 0.6, 1.), c(330., 0.8, 0.62, 1.), c(270., 0.7, 0.65, 1.)], 71);
    let (cx, cy) = (0., 0.47);
    // ekor pita
    let ribbon = c(352., 0.72, 0.55, 1.);
    poly(w, &[p.at(-0.13, 0.55), p.at(-0.2, 0.92), p.at(-0.13, 0.85), p.at(-0.07, 0.93), p.at(-0.02, 0.6)], ribbon);
    poly(w, &[p.at(0.13, 0.55), p.at(0.2, 0.92), p.at(0.13, 0.85), p.at(0.07, 0.93), p.at(0.02, 0.6)], ribbon);
    p.glow(w, cx, cy, 0.42, c(45., 1., 0.6, 1.));
    // bintang bergerigi
    let n = 20;
    let mut pts = vec![];
    for i in 0..n * 2 {
        let a = i as f32 * PI / n as f32 - PI / 2.;
        let r = if i % 2 == 0 { 0.27 } else { 0.225 };
        pts.push(p.at(cx + a.cos() * r, cy + a.sin() * r));
    }
    poly(w, &pts, c(44., 0.95, 0.56, 1.));
    dot(w, p.at(cx, cy), p.r(0.19), c(40., 0.95, 0.5, 1.));
    dot(w, p.at(cx, cy), p.r(0.17), c(46., 1., 0.62, 1.));
    // bintang lima sudut di tengah
    let mut star = vec![];
    for i in 0..10 {
        let a = i as f32 * PI / 5. - PI / 2.;
        let r = if i % 2 == 0 { 0.1 } else { 0.042 };
        star.push(p.at(cx + a.cos() * r, cy + a.sin() * r));
    }
    poly(w, &star, c(0., 0., 1., 1.));
    p.sparkle(w, 0.32, 0.18, 0.03, c(0., 0., 1., 0.95));
    p.sparkle(w, -0.33, 0.25, 0.022, c(48., 1., 0.8, 1.));
}

/// 10. Lapisan bertumpuk: lapisan teratas (versi baru) mendarat di atas yang lama.
fn layers(p: &Pen, w: &mut Window) {
    p.bg(w, p.pick(c(212., 0.28, 0.12, 1.), c(222., 0.45, 0.95, 1.)), p.pick(c(232., 0.32, 0.2, 1.), c(232., 0.55, 0.9, 1.)));
    let rh = |p: &Pen, cy: f32, hw: f32, hh: f32| [p.at(0., cy - hh), p.at(hw, cy), p.at(0., cy + hh), p.at(-hw, cy)];
    for (k, cy) in [0.8_f32, 0.68, 0.56].into_iter().enumerate() {
        let side = p.pick(c(220., 0.25, 0.2 + k as f32 * 0.05, 1.), c(225., 0.35, 0.62 + k as f32 * 0.05, 1.));
        let top = p.pick(c(220., 0.28, 0.3 + k as f32 * 0.06, 1.), c(225., 0.45, 0.76 + k as f32 * 0.05, 1.));
        // tebal lapisan
        poly(w, &[p.at(-0.3, cy), p.at(0., cy + 0.12), p.at(0.3, cy), p.at(0.3, cy + 0.035), p.at(0., cy + 0.155), p.at(-0.3, cy + 0.035)], side);
        poly(w, &rh(p, cy, 0.3, 0.12), top);
    }
    // lapisan baru melayang + cahaya
    let cy = 0.3;
    p.glow(w, 0., cy, 0.38, c(265., 0.9, 0.65, 1.));
    poly(w, &[p.at(-0.3, cy), p.at(0., cy + 0.12), p.at(0.3, cy), p.at(0.3, cy + 0.035), p.at(0., cy + 0.155), p.at(-0.3, cy + 0.035)], c(262., 0.6, 0.45, 1.));
    poly(w, &rh(p, cy, 0.3, 0.12), c(258., 0.75, 0.66, 1.));
    poly(w, &rh(p, cy, 0.12, 0.048), c(0., 0., 1., 0.35));
    for i in 0..3 {
        dot(w, p.at(0., 0.45 + i as f32 * 0.035), p.r(0.009), c(258., 0.8, if p.dark { 0.75 } else { 0.55 }, 0.9 - i as f32 * 0.25));
    }
    p.sparkle(w, 0.36, 0.18, 0.028, c(48., 1., 0.78, 1.));
    p.sparkle(w, -0.36, 0.26, 0.02, c(0., 0., 1., 0.9));
}
