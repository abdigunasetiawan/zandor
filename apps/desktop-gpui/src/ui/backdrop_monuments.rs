//! Adegan latar kategori Bangunan Bersejarah & Keajaiban Dunia (20 adegan baru).
use super::{agrad, arc_stroke, clear, dot, ellipse, hgrad, poly, rnd, rot_ellipse, star_poly, vgrad, Ctx, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};
use std::f32::consts::{PI, TAU};

/// Stupa lonceng Borobudur berlubang wajik kecil + puncak harmika & yasti.
fn paint_stupa(c: &Ctx, w: &mut Window, cx: f32, base_y: f32, wf: f32, hf: f32, stone: Hsla, hi: Hsla, hole: Hsla, with_chattra: bool) {
    // alas kotak teratai (padmasana)
    w.paint_quad(fill(
        Bounds::new(c.p(cx - wf * 0.56, base_y - hf * 0.16), size(px(c.bw * wf * 1.12), px(c.bh * hf * 0.16))),
        hgrad(hi, stone),
    ));
    // badan lonceng (anda)
    let bell_cy = base_y - hf * 0.34;
    ellipse(w, c.p(cx, bell_cy), c.bw * wf * 0.44, c.bh * hf * 0.32, hgrad(hi, stone));
    w.paint_quad(fill(
        Bounds::new(c.p(cx - wf * 0.44, bell_cy), size(px(c.bw * wf * 0.88), px(c.bh * hf * 0.18))),
        hgrad(hi, stone),
    ));
    // lubang-lubang wajik khas stupa berterawang
    let hole_r = (c.bw * wf * 0.055).max(1.1);
    for row in 0..2 {
        let fy = bell_cy - hf * 0.05 + row as f32 * hf * 0.13;
        let cols: i32 = if row == 0 { 3 } else { 4 };
        for j in 0..cols {
            let off = (j as f32 - (cols - 1) as f32 * 0.5) * wf * 0.17;
            let q = c.p(cx + off, fy);
            poly(
                w,
                &[
                    point(q.x, q.y - px(hole_r)),
                    point(q.x + px(hole_r * 0.78), q.y),
                    point(q.x, q.y + px(hole_r)),
                    point(q.x - px(hole_r * 0.78), q.y),
                ],
                hole,
            );
        }
    }
    // harmika kotak + tiang puncak yasti
    w.paint_quad(fill(
        Bounds::new(c.p(cx - wf * 0.16, base_y - hf * 0.73), size(px(c.bw * wf * 0.32), px(c.bh * hf * 0.11))),
        stone,
    ));
    poly(
        w,
        &[
            c.p(cx - wf * 0.08, base_y - hf * 0.73),
            c.p(cx, base_y - hf),
            c.p(cx + wf * 0.08, base_y - hf * 0.73),
        ],
        hgrad(hi, stone),
    );
    if with_chattra {
        // payung bertingkat chattra di stupa induk
        for r in 0..3 {
            let ry = base_y - hf * (0.82 + r as f32 * 0.055);
            let rw = wf * (0.19 - r as f32 * 0.04);
            w.paint_quad(fill(
                Bounds::new(c.p(cx - rw * 0.5, ry), size(px(c.bw * rw), px(2.0))),
                hi,
            ));
        }
    }
}

/// Menara candi Hindu Prambanan bertingkat-tingkat meruncing dengan puncak ratna & relung pintu.
fn paint_prambanan_tower(c: &Ctx, w: &mut Window, cx: f32, base_y: f32, wf: f32, hf: f32, tiers: u32, stone: Hsla, hi: Hsla, dark_niche: Hsla) {
    // kaki candi berundak 2 lapis
    w.paint_quad(fill(
        Bounds::new(c.p(cx - wf * 0.56, base_y - hf * 0.09), size(px(c.bw * wf * 1.12), px(c.bh * hf * 0.09))),
        hgrad(hi, stone),
    ));
    w.paint_quad(fill(
        Bounds::new(c.p(cx - wf * 0.48, base_y - hf * 0.18), size(px(c.bw * wf * 0.96), px(c.bh * hf * 0.09))),
        hgrad(hi, stone),
    ));
    // tubuh candi dengan relung pintu & kala di atasnya
    w.paint_quad(fill(
        Bounds::new(c.p(cx - wf * 0.42, base_y - hf * 0.36), size(px(c.bw * wf * 0.84), px(c.bh * hf * 0.18))),
        hgrad(hi, stone),
    ));
    w.paint_quad(fill(
        Bounds::new(c.p(cx - wf * 0.11, base_y - hf * 0.30), size(px(c.bw * wf * 0.22), px(c.bh * hf * 0.16))),
        dark_niche,
    ));
    // tingkatan atap bertangga meruncing dengan deretan ratna kecil di sudut setiap tingkat
    let mut detail = PathBuilder::stroke(px(1.1));
    for t in 0..tiers {
        let tf = t as f32 / tiers.max(1) as f32;
        let tw = wf * (0.40 * (1.0 - tf * 0.78) + 0.035);
        let th = hf * 0.52 / tiers.max(1) as f32;
        let ty = base_y - hf * 0.36 - (t as f32 + 1.0) * th;
        w.paint_quad(fill(
            Bounds::new(c.p(cx - tw, ty), size(px(c.bw * tw * 2.0), px(c.bh * th + 1.0))),
            hgrad(hi, stone),
        ));
        // ratna sudut kiri & kanan tiap tingkat
        for side in [-1.0f32, 1.0] {
            let rx = cx + side * tw * 0.92;
            poly(
                w,
                &[c.p(rx - wf * 0.025, ty), c.p(rx, ty - th * 0.72), c.p(rx + wf * 0.025, ty)],
                if side < 0.0 { hi } else { stone },
            );
        }
        detail.move_to(c.p(cx - tw, ty));
        detail.line_to(c.p(cx + tw, ty));
    }
    if let Ok(path) = detail.build() {
        w.paint_path(path, Hsla { a: hi.a * 0.55, ..hi });
    }
    // puncak ratna utama runcing
    let top_y = base_y - hf * 0.88;
    poly(
        w,
        &[c.p(cx - wf * 0.09, top_y), c.p(cx, base_y - hf), c.p(cx + wf * 0.09, top_y)],
        hgrad(hi, stone),
    );
    ellipse(w, c.p(cx, top_y - hf * 0.03), c.bw * wf * 0.06, c.bh * hf * 0.026, hi);
}

/// Piramida 3D Giza: sisi kiri diterpa cahaya emas, sisi kanan bayangan terakota + baris balok batu.
fn paint_pyramid_3d(c: &Ctx, w: &mut Window, apex_x: f32, apex_y: f32, left_w: f32, right_w: f32, base_y: f32, lit: Hsla, shade: Hsla, line_col: Hsla, courses: u32) {
    let apex = c.p(apex_x, apex_y);
    let bl = c.p(apex_x - left_w, base_y);
    let bm = c.p(apex_x + (right_w - left_w) * 0.14, base_y);
    let br = c.p(apex_x + right_w, base_y);
    poly(w, &[apex, bl, bm], vgrad(lit, Hsla { a: lit.a * 0.75, ..lit }));
    poly(w, &[apex, bm, br], vgrad(shade, Hsla { a: shade.a * 0.72, ..shade }));
    let mut pb = PathBuilder::stroke(px(0.9));
    for i in 1..courses {
        let t = i as f32 / courses as f32;
        let fy = apex_y + (base_y - apex_y) * t;
        let xl = apex_x - left_w * t;
        let xm = apex_x + (right_w - left_w) * 0.14 * t;
        let xr = apex_x + right_w * t;
        pb.move_to(c.p(xl, fy));
        pb.line_to(c.p(xm, fy));
        pb.line_to(c.p(xr, fy));
    }
    if let Ok(path) = pb.build() {
        w.paint_path(path, line_col);
    }
}

/// Pohon cemara cypress ramping khas taman Mughal / Mediterania.
fn paint_cypress(c: &Ctx, w: &mut Window, fx: f32, base_y: f32, wf: f32, hf: f32, col: Hsla) {
    let hi = Hsla { l: (col.l * 1.18).min(0.85), ..col };
    poly(
        w,
        &[
            c.p(fx, base_y - hf),
            c.p(fx - wf * 0.46, base_y - hf * 0.34),
            c.p(fx - wf * 0.34, base_y - hf * 0.06),
            c.p(fx + wf * 0.34, base_y - hf * 0.06),
            c.p(fx + wf * 0.46, base_y - hf * 0.34),
        ],
        hgrad(hi, col),
    );
    w.paint_quad(fill(
        Bounds::new(c.p(fx - wf * 0.1, base_y - hf * 0.08), size(px(c.bw * wf * 0.2), px(c.bh * hf * 0.08))),
        Hsla { l: (col.l * 0.65).clamp(0.08, 0.7), ..col },
    ));
}

/// Pohon pinus payung khas Roma (*stone pine*) bertajuk datar bulat berlapis.
fn paint_stone_pine(c: &Ctx, w: &mut Window, fx: f32, base_y: f32, hgt: f32, trunk: Hsla, canopy: Hsla) {
    let top_y = base_y - hgt;
    let mut pb = PathBuilder::stroke(px(4.2));
    pb.move_to(c.p(fx, base_y));
    pb.curve_to(c.p(fx + 0.008, top_y + hgt * 0.12), c.p(fx - 0.008, base_y - hgt * 0.45));
    // 3 cabang Y menopang tajuk payung
    pb.move_to(c.p(fx + 0.004, top_y + hgt * 0.26));
    pb.line_to(c.p(fx - 0.026, top_y + hgt * 0.1));
    pb.move_to(c.p(fx + 0.005, top_y + hgt * 0.24));
    pb.line_to(c.p(fx + 0.032, top_y + hgt * 0.1));
    if let Ok(path) = pb.build() {
        w.paint_path(path, trunk);
    }
    let shade = Hsla { l: (canopy.l * 0.76).clamp(0.1, 0.85), ..canopy };
    let hi = Hsla { l: (canopy.l * 1.18).min(0.88), ..canopy };
    ellipse(w, c.p(fx + 0.005, top_y + hgt * 0.11), c.bw * 0.056, c.bh * 0.028, shade);
    ellipse(w, c.p(fx - 0.024, top_y + hgt * 0.08), c.bw * 0.036, c.bh * 0.022, canopy);
    ellipse(w, c.p(fx + 0.034, top_y + hgt * 0.08), c.bw * 0.036, c.bh * 0.022, canopy);
    ellipse(w, c.p(fx + 0.005, top_y + hgt * 0.05), c.bw * 0.052, c.bh * 0.025, vgrad(hi, canopy));
}

/// Bunga teratai mekar dengan daun bundar & kelopak kipas (Angkor Wat).
fn paint_lotus_flower(c: &Ctx, w: &mut Window, fx: f32, fy: f32, sz: f32, petal: Hsla, leaf: Hsla) {
    let pt = c.p(fx, fy);
    ellipse(w, point(pt.x, pt.y + px(sz * 0.24)), sz * 1.45, sz * 0.34, leaf);
    for j in -2..=2 {
        let jf = j as f32;
        let col = Hsla { l: (petal.l + (2.0 - jf.abs()) * 0.04).min(0.95), ..petal };
        rot_ellipse(w, point(pt.x + px(jf * sz * 0.28), pt.y - px(sz * (0.24 - jf.abs() * 0.05))), sz * 0.26, sz * 0.52, jf * 0.42, col);
    }
    dot(w, point(pt.x, pt.y - px(sz * 0.16)), sz * 0.2, hsla(0.12, 0.9, 0.72, petal.a));
}

/// Patung Moai monolitik Pulau Paskah (profil pahatan tegas + opsional topi batu merah *pukao*).
fn paint_moai(c: &Ctx, w: &mut Window, fx: f32, base_y: f32, wf: f32, hf: f32, facing: f32, rock: Hsla, hi: Hsla, pukao: Option<Hsla>) {
    // facing: +1.0 menghadap kanan, -1.0 menghadap kiri
    let d = facing;
    let body = [
        c.p(fx - d * wf * 0.36, base_y),
        c.p(fx - d * wf * 0.42, base_y - hf * 0.26),
        c.p(fx - d * wf * 0.28, base_y - hf * 0.34),
        c.p(fx - d * wf * 0.34, base_y - hf * 0.94),
        c.p(fx + d * wf * 0.18, base_y - hf),
        c.p(fx + d * wf * 0.46, base_y - hf * 0.88), // alis menonjol
        c.p(fx + d * wf * 0.26, base_y - hf * 0.80), // cekungan mata
        c.p(fx + d * wf * 0.50, base_y - hf * 0.54), // ujung hidung panjang
        c.p(fx + d * wf * 0.28, base_y - hf * 0.52), // bawah hidung
        c.p(fx + d * wf * 0.36, base_y - hf * 0.46), // bibir tipis
        c.p(fx + d * wf * 0.38, base_y - hf * 0.34), // dagu kotak berat
        c.p(fx + d * wf * 0.22, base_y - hf * 0.30),
        c.p(fx + d * wf * 0.36, base_y),
    ];
    poly(w, &body, hgrad(if d > 0.0 { rock } else { hi }, if d > 0.0 { hi } else { rock }));
    // aksen telinga memanjang & bayangan alis
    w.paint_quad(fill(
        Bounds::new(c.p(fx - d * wf * 0.12 - wf * 0.04, base_y - hf * 0.78), size(px(c.bw * wf * 0.09), px(c.bh * hf * 0.26))),
        Hsla { l: (rock.l * 0.75).clamp(0.06, 0.7), ..rock },
    ));
    if let Some(hat) = pukao {
        let hx = fx - d * wf * 0.06;
        let hy = base_y - hf - hf * 0.13;
        w.paint_quad(
            fill(Bounds::new(c.p(hx - wf * 0.32, hy), size(px(c.bw * wf * 0.64), px(c.bh * hf * 0.15))), vgrad(hat, Hsla { l: (hat.l * 0.75).clamp(0.1, 0.8), ..hat }))
                .corner_radii(px(3.0)),
        );
        // simpul rambut atas pukao
        ellipse(w, c.p(hx, hy), c.bw * wf * 0.15, c.bh * hf * 0.05, hat);
    }
}

/// Menara organik meruncing khas Sagrada Família (Gaudí) dengan kisi-kisi, puncak mozaik & bintang.
fn paint_gaudi_tower(c: &Ctx, w: &mut Window, cx: f32, base_y: f32, wf: f32, hf: f32, stone: Hsla, hi: Hsla, slit: Hsla, mosaic: Hsla, with_star: bool) {
    let segs = 12;
    let mut left_pts = Vec::with_capacity(segs + 1);
    let mut right_pts = Vec::with_capacity(segs + 1);
    for s in 0..=segs {
        let t = s as f32 / segs as f32;
        let half = wf * 0.5 * (1.0 - 0.62 * t.powf(1.35));
        let fy = base_y - hf * 0.86 * t;
        left_pts.push(c.p(cx - half, fy));
        right_pts.push(c.p(cx + half, fy));
    }
    left_pts.extend(right_pts.into_iter().rev());
    poly(w, &left_pts, hgrad(hi, stone));
    // rusuk vertikal organik + lubang kisi-kisi gelap khas menara Gaudí
    let mut ribs = PathBuilder::stroke(px(1.0));
    for r in [-0.28f32, 0.0, 0.28] {
        ribs.move_to(c.p(cx + r * wf, base_y));
        ribs.line_to(c.p(cx + r * wf * 0.38, base_y - hf * 0.84));
    }
    if let Ok(path) = ribs.build() {
        w.paint_path(path, Hsla { a: hi.a * 0.45, ..hi });
    }
    for row in 1..10 {
        let t = row as f32 / 11.0;
        let fy = base_y - hf * 0.82 * t;
        let span = wf * 0.32 * (1.0 - 0.6 * t);
        for side in [-1.0f32, 0.0, 1.0] {
            w.paint_quad(fill(
                Bounds::new(c.p(cx + side * span - wf * 0.04, fy), size(px((c.bw * wf * 0.08).max(1.5)), px((c.bh * hf * 0.038).max(2.5)))),
                slit,
            ));
        }
    }
    // puncak mozaik trencadís berbentuk kelopak
    let tip_base = base_y - hf * 0.85;
    let tip_top = base_y - hf;
    poly(w, &[c.p(cx - wf * 0.22, tip_base), c.p(cx, tip_top), c.p(cx + wf * 0.22, tip_base)], vgrad(mosaic, stone));
    dot(w, c.p(cx, tip_base - hf * 0.04), (c.bw * wf * 0.14).max(2.2), mosaic);
    if with_star {
        let star_y = tip_top - hf * 0.032;
        let sc = c.p(cx, star_y);
        let star_gold = hsla(0.13, 0.95, if c.dark { 0.84 } else { 0.62 }, 0.85 * c.k);
        let mut stem = PathBuilder::stroke(px(1.6));
        stem.move_to(c.p(cx, tip_top + hf * 0.01));
        stem.line_to(sc);
        if let Ok(path) = stem.build() {
            w.paint_path(path, star_gold);
        }
        c.glow(w, sc, c.m * 0.045, Hsla { a: 0.45 * c.k, ..mosaic });
        star_poly(w, sc, (c.m * 0.017).max(4.5), (c.m * 0.007).max(2.0), 8, c.secs * 0.15, star_gold);
    }
}

pub(super) fn paint(scene: Scene, c: &Ctx, w: &mut Window) -> bool {
    let (dark, k, secs, bw, bh, m) = (c.dark, c.k, c.secs, c.bw, c.bh, c.m);
    let lm = if dark { 1.0 } else { 0.58 };
    match scene {
        Scene::Borobudur => {
            // Fajar berkabut Perbukitan Menoreh + Candi Borobudur rinci di kanan bawah
            c.sky(w, hsla(0.62, 0.42, if dark { 0.22 } else { 0.62 }, 0.22 * k * lm), 0.56);
            c.ground(w, hsla(0.08, 0.72, if dark { 0.36 } else { 0.68 }, 0.22 * k * lm), 0.45);
            let sun_col = hsla(0.09, 0.92, if dark { 0.68 } else { 0.64 }, if dark { 0.52 } else { 0.36 } * k);
            c.sun_orb(w, 0.13, 0.21, m * 0.042, sun_col);
            c.rays(w, 0.04, 4, 0.065, hsla(0.10, 0.88, 0.74, if dark { 0.065 } else { 0.055 } * k));
            // Perbukitan Menoreh 2 lapis (tengah rendah agar ruang teks tenang)
            let far_hill = hsla(0.64, 0.28, if dark { 0.26 } else { 0.50 }, if dark { 0.28 } else { 0.14 } * k);
            c.mountain_ridge(w, &[(0.0, 0.72), (0.14, 0.62), (0.28, 0.76), (0.50, 0.84), (0.72, 0.75), (0.86, 0.60), (1.0, 0.68)], far_hill, clear(far_hill));
            let near_hill = hsla(0.42, 0.25, if dark { 0.20 } else { 0.42 }, if dark { 0.32 } else { 0.15 } * k);
            c.mountain_ridge(w, &[(0.0, 0.80), (0.18, 0.74), (0.34, 0.87), (0.68, 0.86), (0.82, 0.72), (1.0, 0.76)], near_hill, clear(near_hill));
            // Kabut fajar melayang di lembah
            c.mist_band(w, 0.73, 0.012, 0.07, 0.18, hsla(0.10, 0.42, if dark { 0.86 } else { 0.96 }, if dark { 0.14 } else { 0.18 } * k), 0.3);
            c.mist_band(w, 0.82, 0.010, 0.08, -0.14, hsla(0.09, 0.35, if dark { 0.80 } else { 0.94 }, if dark { 0.12 } else { 0.16 } * k), 2.1);
            // Candi Borobudur rinci di kanan bawah: 6 undakan persegi + 3 teras bundar + deretan stupa + stupa induk
            let stone = hsla(0.08, 0.16, if dark { 0.24 } else { 0.36 }, if dark { 0.68 } else { 0.22 } * k);
            let hi = hsla(0.09, 0.48, if dark { 0.44 } else { 0.52 }, if dark { 0.62 } else { 0.22 } * k);
            let hole = hsla(0.07, 0.20, if dark { 0.10 } else { 0.22 }, if dark { 0.72 } else { 0.22 } * k);
            let cx = 0.875;
            let mut carvings = PathBuilder::stroke(px(1.0));
            for i in 0..6 {
                let f = i as f32;
                let wf = 0.245 - f * 0.022;
                let th = 0.026;
                let ty = 0.985 - (f + 1.0) * th;
                w.paint_quad(fill(Bounds::new(c.p(cx - wf * 0.5, ty), size(px(bw * wf), px(bh * th + 1.0))), hgrad(hi, stone)));
                // lis ukiran atas & relung kecil pada tiap undakan
                carvings.move_to(c.p(cx - wf * 0.5, ty + 0.004));
                carvings.line_to(c.p(cx + wf * 0.5, ty + 0.004));
                // tangga tengah & pagar batu
                w.paint_quad(fill(Bounds::new(c.p(cx - 0.009, ty), size(px(bw * 0.018), px(bh * th))), hole));
            }
            if let Ok(path) = carvings.build() {
                w.paint_path(path, Hsla { a: hi.a * 0.75, ..hi });
            }
            // 3 teras bundar (Arupadhatu) + deretan stupa lonceng berterawang
            for t in 0..3 {
                let tf = t as f32;
                let tw = 0.118 - tf * 0.022;
                let ty = 0.829 - tf * 0.024;
                ellipse(w, c.p(cx, ty), bw * tw * 0.5, bh * 0.011, hgrad(hi, stone));
                w.paint_quad(fill(Bounds::new(c.p(cx - tw * 0.5, ty), size(px(bw * tw), px(bh * 0.015))), hgrad(hi, stone)));
                let n_stupa = 5 - t;
                for s in 0..n_stupa {
                    let off = (s as f32 - (n_stupa - 1) as f32 * 0.5) * (tw * 0.82 / (n_stupa - 1).max(1) as f32);
                    paint_stupa(c, w, cx + off, ty, 0.016, 0.032, stone, hi, hole, false);
                }
            }
            // Stupa induk agung berpuncak chattra + kilau fajar lembut
            c.glow(w, c.p(cx - 0.01, 0.71), m * 0.075, hsla(0.10, 0.85, 0.72, if dark { 0.18 } else { 0.14 } * k));
            paint_stupa(c, w, cx, 0.768, 0.056, 0.115, stone, hi, hole, true);
            // Stupa kecil & dinding batu berundak di sudut kiri bawah
            w.paint_quad(fill(Bounds::new(c.p(0.01, 0.92), size(px(bw * 0.15), px(bh * 0.08))), hgrad(stone, clear(stone))));
            paint_stupa(c, w, 0.075, 0.925, 0.036, 0.074, stone, hi, hole, false);
            paint_stupa(c, w, 0.132, 0.945, 0.024, 0.048, stone, hi, hole, false);
            // 4 burung merpati pagi melintas mulus & serbuk cahaya hangat di tepi
            let bird_col = hsla(0.09, 0.25, if dark { 0.84 } else { 0.32 }, 0.48 * k);
            c.birds_flock(w, 4, 0.16, 0.013, 1.0, 6.2, bird_col, 105);
            c.rising(w, 16, 0.015, 0.02, 1.0, 1.4, hsla(0.11, 0.92, 0.78, 0.42 * k), 101);
        }

        Scene::Prambanan => {
            // Langit senja lembayung-oranye-emas dramatis + 3 menara candi Hindu Prambanan di kanan
            c.sky(w, hsla(0.76, 0.48, if dark { 0.22 } else { 0.56 }, 0.24 * k * lm), 0.54);
            c.ground(w, hsla(0.06, 0.85, if dark { 0.42 } else { 0.62 }, 0.26 * k * lm), 0.52);
            c.stars_rich(w, 34, 0.34, if dark { 0.48 } else { 0.25 }, 201);
            // Halo senja hangat di tepi kiri rendah & awan pipih persik-emas
            c.glow_ellipse(w, c.p(0.12, 0.72), bw * 0.22, bh * 0.18, hsla(0.07, 0.92, 0.64, if dark { 0.28 } else { 0.18 } * k));
            let cloud_col = hsla(0.07, 0.78, if dark { 0.62 } else { 0.72 }, if dark { 0.26 } else { 0.18 } * k);
            c.cloud_drift(w, 0.18, 0.14, 0.0044, bw * 0.11, bh * 0.022, cloud_col);
            c.cloud_drift(w, 0.52, 0.10, 0.0036, bw * 0.13, bh * 0.020, cloud_col);
            c.cloud_drift(w, 0.82, 0.16, 0.0040, bw * 0.11, bh * 0.022, cloud_col);
            // Dataran & siluet pepohonan jauh
            let land = hsla(0.78, 0.22, if dark { 0.14 } else { 0.34 }, if dark { 0.45 } else { 0.16 } * k);
            c.mountain_ridge(w, &[(0.0, 0.90), (0.20, 0.86), (0.45, 0.93), (0.76, 0.89), (1.0, 0.86)], land, land);
            // 3 Menara utama Prambanan (Siwa di tengah paling tinggi, Brahma & Wisnu di samping)
            let stone = hsla(0.76, 0.18, if dark { 0.18 } else { 0.30 }, if dark { 0.78 } else { 0.22 } * k);
            let rim = hsla(0.08, 0.78, if dark { 0.56 } else { 0.54 }, if dark { 0.65 } else { 0.22 } * k);
            let niche = hsla(0.74, 0.25, if dark { 0.08 } else { 0.18 }, if dark { 0.82 } else { 0.24 } * k);
            // Halaman panggung candi di kanan
            w.paint_quad(fill(Bounds::new(c.p(0.765, 0.94), size(px(bw * 0.235), px(bh * 0.06))), hgrad(rim, stone)));
            paint_prambanan_tower(c, w, 0.815, 0.945, 0.072, 0.38, 8, stone, rim, niche); // Brahma
            paint_prambanan_tower(c, w, 0.955, 0.945, 0.070, 0.36, 8, stone, rim, niche); // Wisnu
            paint_prambanan_tower(c, w, 0.885, 0.945, 0.092, 0.52, 11, stone, rim, niche); // Siwa (tertinggi)
            // Candi perwara kecil di sudut kiri bawah
            w.paint_quad(fill(Bounds::new(c.p(0.01, 0.95), size(px(bw * 0.16), px(bh * 0.05))), hgrad(stone, clear(stone))));
            paint_prambanan_tower(c, w, 0.085, 0.955, 0.056, 0.24, 6, stone, rim, niche);
            paint_prambanan_tower(c, w, 0.145, 0.96, 0.036, 0.15, 5, stone, rim, niche);
            // 4 burung walet sore melintas mulus & kunang-kunang senja di tepi
            let swift = hsla(0.78, 0.25, if dark { 0.12 } else { 0.26 }, 0.55 * k);
            c.birds_flock(w, 4, 0.18, 0.016, -1.0, 6.2, swift, 211);
            c.fireflies(w, 12, 0.66, 0.94, hsla(0.11, 0.95, 0.72, 0.58 * k), 215);
        }

        Scene::GizaPyramids => {
            // Langit senja gurun berbintang + 3 Piramida Giza 3D + Sphinx + karavan unta
            c.sky(w, hsla(0.64, 0.52, if dark { 0.18 } else { 0.54 }, 0.24 * k * lm), 0.55);
            c.ground(w, hsla(0.08, 0.76, if dark { 0.34 } else { 0.66 }, 0.26 * k * lm), 0.48);
            c.stars_rich(w, 52, 0.46, if dark { 0.58 } else { 0.26 }, 301);
            c.shooting_star(w, 12.0, hsla(0.12, 0.45, if dark { 0.94 } else { 0.62 }, 0.72 * k), 305);
            let orb = hsla(0.10, 0.88, if dark { 0.72 } else { 0.62 }, if dark { 0.55 } else { 0.38 } * k);
            c.sun_orb(w, 0.14, 0.20, m * 0.042, orb);
            // 3 Piramida Giza 3D: Khufu & Khafre di kanan, Menkaure di kiri
            let pyr_lit = hsla(0.10, 0.62, if dark { 0.52 } else { 0.58 }, if dark { 0.72 } else { 0.22 } * k);
            let pyr_shd = hsla(0.05, 0.52, if dark { 0.22 } else { 0.36 }, if dark { 0.78 } else { 0.22 } * k);
            let courses_col = hsla(0.07, 0.35, if dark { 0.15 } else { 0.28 }, if dark { 0.28 } else { 0.14 } * k);
            paint_pyramid_3d(c, w, 0.89, 0.54, 0.125, 0.105, 0.88, pyr_lit, pyr_shd, courses_col, 13); // Khufu
            paint_pyramid_3d(c, w, 0.79, 0.64, 0.088, 0.072, 0.89, pyr_lit, pyr_shd, courses_col, 10); // Khafre
            // Puncak batu kapur halus khas Khafre
            poly(w, &[c.p(0.79, 0.64), c.p(0.772, 0.69), c.p(0.805, 0.69)], hsla(0.11, 0.40, if dark { 0.72 } else { 0.78 }, if dark { 0.45 } else { 0.20 } * k));
            paint_pyramid_3d(c, w, 0.14, 0.69, 0.082, 0.070, 0.89, pyr_lit, pyr_shd, courses_col, 8); // Menkaure
            // Bukit pasir bergelombang 2 lapis
            let dune1 = hsla(0.09, 0.58, if dark { 0.32 } else { 0.58 }, if dark { 0.56 } else { 0.18 } * k);
            let dune2 = hsla(0.07, 0.52, if dark { 0.22 } else { 0.46 }, if dark { 0.68 } else { 0.20 } * k);
            c.mountain_ridge(w, &[(0.0, 0.86), (0.16, 0.83), (0.36, 0.90), (0.64, 0.91), (0.84, 0.84), (1.0, 0.87)], dune1, clear(dune1));
            c.mountain_ridge(w, &[(0.0, 0.92), (0.22, 0.88), (0.48, 0.95), (0.78, 0.90), (1.0, 0.93)], dune2, dune2);
            // Siluet Sphinx agung di sudut kiri bawah
            let sphinx = hsla(0.07, 0.44, if dark { 0.20 } else { 0.34 }, if dark { 0.82 } else { 0.22 } * k);
            let sphinx_hi = hsla(0.10, 0.64, if dark { 0.46 } else { 0.54 }, if dark { 0.65 } else { 0.20 } * k);
            poly(
                w,
                &[
                    c.p(0.03, 0.97),
                    c.p(0.035, 0.90),
                    c.p(0.055, 0.885), // punggung singa
                    c.p(0.115, 0.88),
                    c.p(0.118, 0.825), // hiasan kepala nemes belakang
                    c.p(0.132, 0.808), // puncak kepala
                    c.p(0.146, 0.824), // dahi/wajah firaun
                    c.p(0.144, 0.860), // dagu
                    c.p(0.154, 0.918), // dada
                    c.p(0.195, 0.945), // cakar depan menjulur
                    c.p(0.195, 0.97),
                ],
                hgrad(sphinx, sphinx_hi),
            );
            // 3 unta karavan kecil berjalan mulus melintasi cakrawala gurun
            let camel = hsla(0.06, 0.38, if dark { 0.14 } else { 0.26 }, if dark { 0.72 } else { 0.22 } * k);
            let caravan_lead = c.wrap_x(0.805, -0.009, 0.12);
            for j in 0..3 {
                let cx = (caravan_lead + j as f32 * 0.044 + 0.12).rem_euclid(1.24) - 0.12;
                let cy = 0.916 + (j % 2) as f32 * 0.006 + 0.003 * (cx * 7.0).sin();
                let stride = 0.0028 * (secs * 3.0 + j as f32 * 1.4).sin();
                ellipse(w, c.p(cx, cy), 6.2, 3.6, camel); // badan
                dot(w, c.p(cx, cy - 0.006), 3.0, camel); // punuk
                let mut cb = PathBuilder::stroke(px(1.5));
                cb.move_to(c.p(cx - 0.005, cy));
                cb.line_to(c.p(cx - 0.011, cy - 0.014)); // leher + kepala
                cb.line_to(c.p(cx - 0.015, cy - 0.013));
                cb.move_to(c.p(cx - 0.003, cy + 0.004));
                cb.line_to(c.p(cx - 0.005 + stride, cy + 0.022));
                cb.move_to(c.p(cx + 0.004, cy + 0.004));
                cb.line_to(c.p(cx + 0.006 - stride, cy + 0.022));
                if let Ok(path) = cb.build() {
                    w.paint_path(path, camel);
                }
            }
            // Butir pasir halus tertiup angin gurun, memudar lembut dekat kolom tengah
            let sand = hsla(0.10, 0.65, if dark { 0.74 } else { 0.48 }, 0.34 * k);
            for i in 0..24u32 {
                let fx = c.wrap_x(rnd(i, 311), 0.015 + rnd(i, 312) * 0.02, 0.03);
                let fy = 0.74 + rnd(i, 313) * 0.22 + 0.006 * (secs * 1.6 + i as f32).sin();
                let edge_fade = ((0.28 - fx) / 0.10).clamp(0.0, 1.0).max(((fx - 0.72) / 0.10).clamp(0.0, 1.0));
                if edge_fade > 0.02 {
                    dot(w, c.p(fx, fy), 0.9 + rnd(i, 314) * 1.1, Hsla { a: sand.a * edge_fade, ..sand });
                }
            }
        }

        Scene::TajMahal => {
            // Langit fajar merah muda-keemasan mutiara + Taj Mahal super rinci di kanan + kolam cermin
            c.sky(w, hsla(0.94, 0.45, if dark { 0.28 } else { 0.72 }, 0.22 * k * lm), 0.52);
            c.ground(w, hsla(0.09, 0.62, if dark { 0.36 } else { 0.76 }, 0.22 * k * lm), 0.46);
            c.sun_orb(w, 0.15, 0.21, m * 0.04, hsla(0.08, 0.88, if dark { 0.76 } else { 0.70 }, if dark { 0.48 } else { 0.34 } * k));
            c.cloud_drift(w, 0.34, 0.13, 0.0040, bw * 0.075, bh * 0.022, hsla(0.04, 0.55, if dark { 0.76 } else { 0.86 }, if dark { 0.18 } else { 0.18 } * k));
            c.cloud_drift(w, 0.74, 0.15, 0.0032, bw * 0.068, bh * 0.02, hsla(0.08, 0.52, if dark { 0.78 } else { 0.88 }, if dark { 0.16 } else { 0.16 } * k));
            // Taj Mahal super rinci di kanan (cx = 0.875)
            let cx = 0.875;
            let marble = hsla(0.09, 0.24, if dark { 0.84 } else { 0.52 }, if dark { 0.56 } else { 0.22 } * k);
            let m_shd = hsla(0.95, 0.22, if dark { 0.58 } else { 0.38 }, if dark { 0.58 } else { 0.22 } * k);
            let arch_dk = hsla(0.88, 0.24, if dark { 0.22 } else { 0.28 }, if dark { 0.65 } else { 0.22 } * k);
            let gold = hsla(0.12, 0.90, if dark { 0.74 } else { 0.50 }, if dark { 0.78 } else { 0.32 } * k);
            // Plinth marmer lebar
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.122, 0.825), size(px(bw * 0.244), px(bh * 0.048))), hgrad(marble, m_shd)));
            // Badan utama + iwan tengah lebih tinggi
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.074, 0.705), size(px(bw * 0.148), px(bh * 0.120))), hgrad(marble, m_shd)));
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.032, 0.678), size(px(bw * 0.064), px(bh * 0.147))), hgrad(marble, m_shd)));
            // Iwan gerbang lengkung runcing utama + 2 tingkat relung samping
            ellipse(w, c.p(cx, 0.742), bw * 0.021, bh * 0.032, arch_dk);
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.021, 0.742), size(px(bw * 0.042), px(bh * 0.083))), arch_dk));
            for side in [-1.0f32, 1.0] {
                let rx = cx + side * 0.052;
                for row in 0..2 {
                    let ry = 0.728 + row as f32 * 0.052;
                    ellipse(w, c.p(rx, ry), bw * 0.009, bh * 0.015, arch_dk);
                    w.paint_quad(fill(Bounds::new(c.p(rx - 0.009, ry), size(px(bw * 0.018), px(bh * 0.030))), arch_dk));
                }
            }
            // Kubah bawang utama + teratai terbalik + finial emas
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.034, 0.652), size(px(bw * 0.068), px(bh * 0.028))), hgrad(marble, m_shd)));
            ellipse(w, c.p(cx, 0.618), bw * 0.042, bh * 0.052, hgrad(marble, m_shd));
            poly(w, &[c.p(cx - 0.020, 0.576), c.p(cx, 0.542), c.p(cx + 0.020, 0.576)], hgrad(marble, m_shd));
            let mut fin = PathBuilder::stroke(px(1.5));
            fin.move_to(c.p(cx, 0.544));
            fin.line_to(c.p(cx, 0.506));
            if let Ok(path) = fin.build() {
                w.paint_path(path, gold);
            }
            dot(w, c.p(cx, 0.520), 2.0, gold);
            // 2 kubah chhatri samping
            for side in [-1.0f32, 1.0] {
                let kx = cx + side * 0.048;
                w.paint_quad(fill(Bounds::new(c.p(kx - 0.011, 0.680), size(px(bw * 0.022), px(bh * 0.026))), m_shd));
                ellipse(w, c.p(kx, 0.674), bw * 0.014, bh * 0.018, hgrad(marble, m_shd));
                dot(w, c.p(kx, 0.652), 1.4, gold);
            }
            // 4 menara (minaret) ramping bertingkat di kiri-kanan plinth
            for (mx, scale) in [(cx - 0.112, 1.0f32), (cx - 0.088, 0.86), (cx + 0.088, 0.86), (cx + 0.112, 1.0)] {
                let mh = 0.185 * scale;
                let mw = 0.011 * scale;
                let top_y = 0.825 - mh;
                poly(w, &[c.p(mx - mw * 0.6, top_y), c.p(mx + mw * 0.6, top_y), c.p(mx + mw, 0.825), c.p(mx - mw, 0.825)], hgrad(marble, m_shd));
                for b_i in 1..=3 {
                    let by = 0.825 - mh * (b_i as f32 * 0.28);
                    w.paint_quad(fill(Bounds::new(c.p(mx - mw * 1.15, by), size(px(bw * mw * 2.3), px(2.0))), m_shd));
                }
                ellipse(w, c.p(mx, top_y - 0.008), bw * mw * 0.85, bh * 0.012, hgrad(marble, m_shd));
            }
            // Gerbang lengkung Mughal merah di sudut kiri bawah
            let red_sand = hsla(0.03, 0.48, if dark { 0.34 } else { 0.42 }, if dark { 0.62 } else { 0.20 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.02, 0.74), size(px(bw * 0.115), px(bh * 0.133))), vgrad(red_sand, Hsla { a: red_sand.a * 0.7, ..red_sand })));
            ellipse(w, c.p(0.078, 0.798), bw * 0.028, bh * 0.036, arch_dk);
            w.paint_quad(fill(Bounds::new(c.p(0.050, 0.798), size(px(bw * 0.056), px(bh * 0.075))), arch_dk));
            for j in 0..3 {
                ellipse(w, c.p(0.044 + j as f32 * 0.034, 0.734), bw * 0.011, bh * 0.014, marble);
            }
            // Deretan pohon cemara cypress di tepi taman
            let cyp = hsla(0.38, 0.34, if dark { 0.20 } else { 0.34 }, if dark { 0.62 } else { 0.20 } * k);
            for (fx, hf) in [(0.155, 0.11), (0.185, 0.09), (0.742, 0.09), (0.768, 0.11)] {
                paint_cypress(c, w, fx, 0.875, 0.018, hf, cyp);
            }
            // Kolam cermin tenang & refleksi kubah Taj Mahal + water_shimmer
            let pool = hsla(0.56, 0.34, if dark { 0.22 } else { 0.56 }, if dark { 0.38 } else { 0.16 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.873), size(px(bw), px(bh * 0.127))), vgrad(pool, clear(pool))));
            ellipse(w, c.p(cx, 0.945), bw * 0.046, bh * 0.036, Hsla { a: marble.a * 0.32, ..marble });
            c.water_shimmer(w, cx, 0.885, 0.985, 0.068, 8, hsla(0.09, 0.72, 0.80, 0.34 * k), 401);
            c.water_shimmer(w, 0.15, 0.89, 0.98, 0.05, 6, hsla(0.08, 0.78, 0.76, 0.26 * k), 409);
            c.birds_flock(w, 3, 0.17, 0.012, 1.0, 5.8, hsla(0.95, 0.25, if dark { 0.86 } else { 0.34 }, 0.44 * k), 415);
            c.rising(w, 14, 0.014, 0.018, 0.9, 1.3, hsla(0.09, 0.86, 0.80, 0.36 * k), 421);
        }

        Scene::GreatWall => {
            // Langit pagi pegunungan utara berkabut + Tembok Besar Tiongkok berliku + 3 menara jaga
            c.sky(w, hsla(0.57, 0.42, if dark { 0.26 } else { 0.66 }, 0.22 * k * lm), 0.54);
            c.cloud_drift(w, 0.22, 0.14, 0.0042, bw * 0.08, bh * 0.026, hsla(0.56, 0.18, if dark { 0.80 } else { 0.92 }, if dark { 0.18 } else { 0.20 } * k));
            c.cloud_drift(w, 0.76, 0.12, 0.0034, bw * 0.09, bh * 0.028, hsla(0.56, 0.18, if dark { 0.78 } else { 0.92 }, if dark { 0.18 } else { 0.20 } * k));
            // Punggungan gunung berlapis 3
            let far_m = hsla(0.58, 0.26, if dark { 0.26 } else { 0.52 }, if dark { 0.34 } else { 0.15 } * k);
            let mid_m = hsla(0.44, 0.26, if dark { 0.22 } else { 0.42 }, if dark { 0.48 } else { 0.17 } * k);
            let near_m = hsla(0.39, 0.28, if dark { 0.16 } else { 0.34 }, if dark { 0.62 } else { 0.19 } * k);
            c.mountain_ridge(w, &[(0.0, 0.64), (0.14, 0.50), (0.30, 0.72), (0.52, 0.82), (0.72, 0.70), (0.88, 0.48), (1.0, 0.58)], far_m, clear(far_m));
            c.mist_band(w, 0.64, 0.012, 0.075, 0.16, hsla(0.56, 0.20, if dark { 0.82 } else { 0.96 }, if dark { 0.14 } else { 0.18 } * k), 0.7);
            c.mountain_ridge(w, &[(0.0, 0.70), (0.10, 0.60), (0.23, 0.78), (0.42, 0.90), (0.64, 0.90), (0.80, 0.72), (0.91, 0.56), (1.0, 0.66)], mid_m, clear(mid_m));
            c.mountain_ridge(w, &[(0.0, 0.80), (0.15, 0.73), (0.28, 0.92), (0.75, 0.91), (0.88, 0.72), (1.0, 0.76)], near_m, near_m);
            c.mist_band(w, 0.79, 0.010, 0.065, -0.14, hsla(0.56, 0.18, if dark { 0.84 } else { 0.96 }, if dark { 0.13 } else { 0.17 } * k), 2.5);
            // Dinding Tembok Besar berliku mengikuti punggungan kiri & kanan dengan gigi benteng (crenellations)
            let wall_col = hsla(0.09, 0.20, if dark { 0.54 } else { 0.42 }, if dark { 0.72 } else { 0.22 } * k);
            let wall_shd = hsla(0.08, 0.18, if dark { 0.30 } else { 0.28 }, if dark { 0.75 } else { 0.22 } * k);
            let slit = hsla(0.08, 0.20, if dark { 0.12 } else { 0.18 }, if dark { 0.80 } else { 0.24 } * k);
            let wall_paths: [&[(f32, f32)]; 2] = [
                &[(0.0, 0.71), (0.06, 0.66), (0.10, 0.61), (0.15, 0.66), (0.19, 0.73), (0.235, 0.82)],
                &[(0.77, 0.81), (0.82, 0.71), (0.88, 0.59), (0.93, 0.62), (1.0, 0.67)],
            ];
            let mut cren = PathBuilder::stroke(px(2.4));
            for ridge in wall_paths {
                let mut pts = Vec::with_capacity(ridge.len() * 2);
                for &(fx, fy) in ridge {
                    pts.push(c.p(fx, fy - 0.016));
                }
                for &(fx, fy) in ridge.iter().rev() {
                    pts.push(c.p(fx, fy + 0.014));
                }
                poly(w, &pts, vgrad(wall_col, wall_shd));
                // deretan gigi benteng di sepanjang puncak tembok
                for seg in ridge.windows(2) {
                    let (x0, y0) = seg[0];
                    let (x1, y1) = seg[1];
                    let steps = 6;
                    for s in 0..steps {
                        let t0 = s as f32 / steps as f32;
                        let t1 = (s as f32 + 0.55) / steps as f32;
                        cren.move_to(c.p(x0 + (x1 - x0) * t0, y0 + (y1 - y0) * t0 - 0.020));
                        cren.line_to(c.p(x0 + (x1 - x0) * t1, y0 + (y1 - y0) * t1 - 0.020));
                    }
                }
            }
            if let Ok(path) = cren.build() {
                w.paint_path(path, wall_col);
            }
            // 3 Menara jaga batu bertingkat di puncak bukit kiri & kanan
            for (tx, ty, tw, th) in [(0.095, 0.615, 0.044, 0.068), (0.185, 0.735, 0.034, 0.052), (0.885, 0.595, 0.050, 0.078)] {
                // badan menara trapesium + parapet atas
                poly(w, &[c.p(tx - tw * 0.44, ty - th), c.p(tx + tw * 0.44, ty - th), c.p(tx + tw * 0.55, ty + 0.01), c.p(tx - tw * 0.55, ty + 0.01)], hgrad(wall_col, wall_shd));
                w.paint_quad(fill(Bounds::new(c.p(tx - tw * 0.52, ty - th - 0.008), size(px(bw * tw * 1.04), px(bh * 0.012))), wall_col));
                // 3 gigi parapet & 2 jendela panah
                for g in -1..=1 {
                    w.paint_quad(fill(Bounds::new(c.p(tx + g as f32 * tw * 0.34 - tw * 0.09, ty - th - 0.016), size(px(bw * tw * 0.18), px(bh * 0.009))), wall_col));
                }
                for j in [-0.18f32, 0.18] {
                    ellipse(w, c.p(tx + j * tw, ty - th * 0.52), bw * tw * 0.09, bh * th * 0.14, slit);
                    w.paint_quad(fill(Bounds::new(c.p(tx + j * tw - tw * 0.09, ty - th * 0.52), size(px(bw * tw * 0.18), px(bh * th * 0.22))), slit));
                }
            }
            // Burung elang besar melayang mulus di langit atas
            let eagle = hsla(0.58, 0.20, if dark { 0.80 } else { 0.28 }, 0.48 * k);
            c.birds_flock(w, 3, 0.17, 0.014, 1.0, 8.6, eagle, 455);
        }

        Scene::Colosseum => {
            // Langit senja hangat keemasan Roma + Colosseum 3 tingkat di kanan + 2 pinus payung di kiri
            c.sky(w, hsla(0.08, 0.62, if dark { 0.28 } else { 0.66 }, 0.22 * k * lm), 0.54);
            c.ground(w, hsla(0.06, 0.72, if dark { 0.32 } else { 0.64 }, 0.22 * k * lm), 0.44);
            c.sun_orb(w, 0.14, 0.22, m * 0.042, hsla(0.09, 0.92, if dark { 0.70 } else { 0.62 }, if dark { 0.50 } else { 0.34 } * k));
            let peach = hsla(0.05, 0.78, if dark { 0.66 } else { 0.74 }, if dark { 0.22 } else { 0.18 } * k);
            c.cloud_drift(w, 0.36, 0.13, 0.0040, bw * 0.08, bh * 0.025, peach);
            c.cloud_drift(w, 0.72, 0.16, 0.0033, bw * 0.075, bh * 0.024, peach);
            // Amfiteater Colosseum 3 tingkat rinci + dinding luar runtuh bertangga ikonik di kanan
            let trav = hsla(0.09, 0.42, if dark { 0.56 } else { 0.46 }, if dark { 0.72 } else { 0.22 } * k);
            let trav_shd = hsla(0.07, 0.34, if dark { 0.34 } else { 0.32 }, if dark { 0.74 } else { 0.22 } * k);
            let inner = hsla(0.06, 0.32, if dark { 0.16 } else { 0.24 }, if dark { 0.78 } else { 0.22 } * k);
            let x_l = 0.775;
            let x_r = 0.995;
            let base_y = 0.96;
            // dinding dalam belakang (lebih rendah di kiri karena bagian luar runtuh)
            poly(
                w,
                &[
                    c.p(x_l, base_y),
                    c.p(x_l, 0.73),
                    c.p(0.84, 0.73),
                    c.p(0.855, 0.64), // undakan runtuhan ikonik
                    c.p(0.895, 0.64),
                    c.p(0.91, 0.57), // tingkat ke-4 utuh di kanan
                    c.p(x_r, 0.57),
                    c.p(x_r, base_y),
                ],
                hgrad(trav, trav_shd),
            );
            // 3 tingkat lengkungan batu setengah lingkaran + pilar & lis cornice
            let mut cornice = PathBuilder::stroke(px(1.5));
            let cols = 7;
            let col_w = (x_r - x_l) / cols as f32;
            for tier in 0..3 {
                let ty = base_y - (tier as f32 + 1.0) * 0.088;
                let start_c = if tier == 2 { 3 } else { 0 };
                let cornice_x0 = if tier == 2 { 0.855 } else { x_l };
                cornice.move_to(c.p(cornice_x0, ty));
                cornice.line_to(c.p(x_r, ty));
                for ci in start_c..cols {
                    let ax = x_l + (ci as f32 + 0.5) * col_w;
                    let aw = col_w * 0.32;
                    let ay = ty + 0.032;
                    ellipse(w, c.p(ax, ay), bw * aw, bh * 0.020, inner);
                    w.paint_quad(fill(Bounds::new(c.p(ax - aw, ay), size(px(bw * aw * 2.0), px(bh * 0.048))), inner));
                    // pilar klasik di antara lengkungan
                    cornice.move_to(c.p(x_l + ci as f32 * col_w + 0.002, ty + 0.006));
                    cornice.line_to(c.p(x_l + ci as f32 * col_w + 0.002, ty + 0.084));
                }
            }
            // tingkat atik ke-4 (jendela kotak kecil di kanan atas)
            cornice.move_to(c.p(0.91, 0.575));
            cornice.line_to(c.p(x_r, 0.575));
            for j in 0..3 {
                w.paint_quad(fill(Bounds::new(c.p(0.922 + j as f32 * 0.025, 0.60), size(px(bw * 0.011), px(bh * 0.022))), inner));
            }
            if let Ok(path) = cornice.build() {
                w.paint_path(path, Hsla { l: (trav.l * 1.18).min(0.88), ..trav });
            }
            // Jalan batu Roma & 2 pohon pinus payung di kiri
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.955), size(px(bw), px(bh * 0.045))), vgrad(trav_shd, clear(trav_shd))));
            let pine_tr = hsla(0.07, 0.34, if dark { 0.22 } else { 0.32 }, if dark { 0.72 } else { 0.22 } * k);
            let pine_lf = hsla(0.34, 0.38, if dark { 0.26 } else { 0.36 }, if dark { 0.68 } else { 0.20 } * k);
            paint_stone_pine(c, w, 0.068, 0.96, 0.28, pine_tr, pine_lf);
            paint_stone_pine(c, w, 0.155, 0.96, 0.22, pine_tr, pine_lf);
            // 2 lampu jalan klasik hangat di kiri & kanan bawah
            let lamp_post = hsla(0.08, 0.15, if dark { 0.18 } else { 0.26 }, if dark { 0.70 } else { 0.24 } * k);
            let lamp_glow = hsla(0.11, 0.95, 0.72, if dark { 0.58 } else { 0.32 } * k);
            for lx in [0.205f32, 0.758] {
                let mut lp = PathBuilder::stroke(px(2.0));
                lp.move_to(c.p(lx, 0.96));
                lp.line_to(c.p(lx, 0.84));
                if let Ok(path) = lp.build() {
                    w.paint_path(path, lamp_post);
                }
                c.glow(w, c.p(lx, 0.835), m * 0.042, lamp_glow);
                dot(w, c.p(lx, 0.835), 2.8, lamp_glow);
            }
            // 3 burung sore melintas mulus di langit atas
            let bcol = hsla(0.07, 0.25, if dark { 0.20 } else { 0.30 }, 0.45 * k);
            c.birds_flock(w, 3, 0.16, 0.013, 1.0, 6.0, bcol, 485);
        }

        Scene::MachuPicchu => {
            // Langit pagi berkabut Pegunungan Andes + Huayna Picchu di kanan + teras & reruntuhan kota Inca
            c.sky(w, hsla(0.55, 0.48, if dark { 0.26 } else { 0.64 }, 0.22 * k * lm), 0.56);
            let cloud_c = hsla(0.55, 0.18, if dark { 0.84 } else { 0.96 }, if dark { 0.20 } else { 0.22 } * k);
            c.cloud_drift(w, 0.24, 0.14, 0.0040, bw * 0.085, bh * 0.028, cloud_c);
            c.cloud_drift(w, 0.62, 0.12, 0.0032, bw * 0.095, bh * 0.026, cloud_c);
            c.cloud_drift(w, 0.88, 0.20, 0.0038, bw * 0.07, bh * 0.024, cloud_c);
            // Puncak Pegunungan Andes jauh
            let far_andes = hsla(0.56, 0.28, if dark { 0.24 } else { 0.48 }, if dark { 0.36 } else { 0.15 } * k);
            c.mountain_ridge(w, &[(0.0, 0.62), (0.12, 0.46), (0.26, 0.68), (0.48, 0.82), (0.70, 0.72), (0.82, 0.52), (1.0, 0.58)], far_andes, clear(far_andes));
            // Puncak tajam ikonik Huayna Picchu menjulang di kanan
            let hp_lit = hsla(0.38, 0.38, if dark { 0.28 } else { 0.40 }, if dark { 0.70 } else { 0.21 } * k);
            let hp_shd = hsla(0.42, 0.32, if dark { 0.16 } else { 0.30 }, if dark { 0.74 } else { 0.21 } * k);
            poly(w, &[c.p(0.76, 0.95), c.p(0.845, 0.48), c.p(0.892, 0.34), c.p(0.922, 0.37), c.p(0.99, 0.74), c.p(1.0, 0.95)], vgrad(hp_lit, hp_shd));
            poly(w, &[c.p(0.892, 0.34), c.p(0.915, 0.54), c.p(0.99, 0.74), c.p(0.89, 0.95)], vgrad(hp_shd, clear(hp_shd)));
            // Kabut Andes melayang lembut melewati lembah
            c.mist_band(w, 0.58, 0.015, 0.085, 0.15, hsla(0.55, 0.16, if dark { 0.86 } else { 0.98 }, if dark { 0.15 } else { 0.18 } * k), 0.4);
            c.mist_band(w, 0.72, 0.012, 0.075, -0.12, hsla(0.54, 0.14, if dark { 0.84 } else { 0.96 }, if dark { 0.14 } else { 0.17 } * k), 1.9);
            // Teras pertanian batu hijau (andenes) + dinding kuil trapesium Inca di kiri & kanan bawah
            let grass = hsla(0.33, 0.44, if dark { 0.30 } else { 0.42 }, if dark { 0.68 } else { 0.20 } * k);
            let stone = hsla(0.10, 0.12, if dark { 0.46 } else { 0.40 }, if dark { 0.74 } else { 0.22 } * k);
            let door_dk = hsla(0.10, 0.16, if dark { 0.14 } else { 0.22 }, if dark { 0.78 } else { 0.24 } * k);
            // 4 teras bertingkat di sisi kiri bawah
            for i in 0..4 {
                let f = i as f32;
                let tx = 0.215 - f * 0.032;
                let ty = 0.96 - f * 0.048;
                poly(w, &[c.p(0.0, ty - 0.012), c.p(tx, ty), c.p(tx - 0.008, ty + 0.044), c.p(0.0, ty + 0.044)], vgrad(grass, stone));
                w.paint_quad(fill(Bounds::new(c.p(0.0, ty + 0.006), size(px(bw * (tx - 0.004)), px(bh * 0.018))), stone));
            }
            // Kuil batu Inca beratap pelana terbuka & pintu trapesium duduk mantap di atas teras teratas
            poly(w, &[c.p(0.035, 0.816), c.p(0.035, 0.748), c.p(0.068, 0.703), c.p(0.102, 0.748), c.p(0.102, 0.816)], hgrad(stone, Hsla { l: (stone.l * 0.78).clamp(0.1, 0.8), ..stone }));
            poly(w, &[c.p(0.060, 0.814), c.p(0.063, 0.764), c.p(0.074, 0.764), c.p(0.077, 0.814)], door_dk);
            // Dinding teras & tangga batu Inca di kanan bawah
            for i in 0..4 {
                let f = i as f32;
                let rx = 0.78 + f * 0.028;
                let ry = 0.96 - f * 0.048;
                poly(w, &[c.p(rx, ry), c.p(1.0, ry - 0.010), c.p(1.0, ry + 0.046), c.p(rx + 0.008, ry + 0.046)], vgrad(grass, stone));
                w.paint_quad(fill(Bounds::new(c.p(rx + 0.005, ry + 0.008), size(px(bw * (1.0 - rx)), px(bh * 0.018))), stone));
            }
            // Tangga batu diagonal di kanan
            let mut stairs = PathBuilder::stroke(px(2.0));
            for s in 0..7 {
                let sx = 0.825 + s as f32 * 0.012;
                let sy = 0.955 - s as f32 * 0.020;
                stairs.move_to(c.p(sx, sy));
                stairs.line_to(c.p(sx + 0.024, sy));
            }
            if let Ok(path) = stairs.build() {
                w.paint_path(path, Hsla { l: (stone.l * 1.18).min(0.85), ..stone });
            }
            // 2 burung condor Andes bersayap lebar melayang mulus di atas
            let condor = hsla(0.58, 0.16, if dark { 0.14 } else { 0.24 }, 0.58 * k);
            c.birds_flock(w, 2, 0.15, 0.014, 1.0, 10.0, condor, 515);
        }

        Scene::Petra => {
            // Langit malam berbintang di celah ngarai Siq + fasad Al-Khazneh + 10 lentera lilin Petra by Night
            c.sky(w, hsla(0.65, 0.55, if dark { 0.14 } else { 0.44 }, 0.26 * k * lm), 0.48);
            c.stars_rich(w, 48, 0.38, if dark { 0.68 } else { 0.28 }, 501);
            c.shooting_star(w, 13.0, hsla(0.11, 0.45, if dark { 0.94 } else { 0.62 }, 0.72 * k), 509);
            // Dinding ngarai batu sempit Siq warna mawar-terakota berfaset tinggi di kiri & kanan
            let rose_lit = hsla(0.03, 0.56, if dark { 0.42 } else { 0.48 }, if dark { 0.72 } else { 0.21 } * k);
            let rose_mid = hsla(0.02, 0.50, if dark { 0.28 } else { 0.38 }, if dark { 0.78 } else { 0.22 } * k);
            let rose_dk = hsla(0.01, 0.44, if dark { 0.15 } else { 0.26 }, if dark { 0.84 } else { 0.22 } * k);
            // Ngarai kiri (lapis belakang + faset depan)
            poly(w, &[c.p(0.0, 0.0), c.p(0.24, 0.0), c.p(0.19, 0.32), c.p(0.23, 0.66), c.p(0.18, 1.0), c.p(0.0, 1.0)], hgrad(rose_dk, rose_mid));
            poly(w, &[c.p(0.0, 0.0), c.p(0.13, 0.0), c.p(0.09, 0.38), c.p(0.14, 0.74), c.p(0.08, 1.0), c.p(0.0, 1.0)], hgrad(rose_dk, clear(rose_dk)));
            // Ngarai kanan
            poly(w, &[c.p(1.0, 0.0), c.p(0.75, 0.0), c.p(0.80, 0.30), c.p(0.76, 0.64), c.p(0.81, 1.0), c.p(1.0, 1.0)], hgrad(rose_mid, rose_dk));
            // Fasad Al-Khazneh (The Treasury) terpahat megah di batu mawar kanan bawah
            let fx0 = 0.80;
            let fw = 0.175;
            let fc = fx0 + fw * 0.5;
            let base_y = 0.94;
            // ceruk pahatan dalam + panggung tangga batu dasar
            w.paint_quad(fill(Bounds::new(c.p(fx0, 0.46), size(px(bw * fw), px(bh * (base_y - 0.46)))), rose_dk));
            w.paint_quad(fill(Bounds::new(c.p(fx0 - 0.008, base_y - 0.012), size(px(bw * (fw + 0.016)), px(bh * 0.016))), rose_lit));
            // tingkat bawah: 4 kolom Korintus ramping, pintu agung & pedimen segitiga
            let col_c = hsla(0.04, 0.62, if dark { 0.56 } else { 0.56 }, if dark { 0.78 } else { 0.22 } * k);
            w.paint_quad(fill(Bounds::new(c.p(fc - 0.018, 0.79), size(px(bw * 0.036), px(bh * 0.15))), hsla(0.02, 0.30, 0.08, if dark { 0.85 } else { 0.24 } * k)));
            for ci in 0..4 {
                let cx = fx0 + 0.020 + ci as f32 * ((fw - 0.040) / 3.0);
                w.paint_quad(fill(Bounds::new(c.p(cx - 0.005, 0.72), size(px(bw * 0.010), px(bh * 0.22))), hgrad(col_c, rose_mid)));
                // kapital Korintus kecil
                w.paint_quad(fill(Bounds::new(c.p(cx - 0.008, 0.714), size(px(bw * 0.016), px(bh * 0.010))), col_c));
            }
            // entablatur + pedimen segitiga bawah
            w.paint_quad(fill(Bounds::new(c.p(fx0 + 0.006, 0.695), size(px(bw * (fw - 0.012)), px(bh * 0.022))), rose_lit));
            poly(w, &[c.p(fx0 + 0.018, 0.695), c.p(fc, 0.648), c.p(fx0 + fw - 0.018, 0.695)], vgrad(col_c, rose_lit));
            // tingkat atas: pedimen terbelah mengapit tholos bundar + guci puncak (urn)
            for side in [-1.0f32, 1.0] {
                let sx = fc + side * 0.056;
                w.paint_quad(fill(Bounds::new(c.p(sx - 0.016, 0.56), size(px(bw * 0.032), px(bh * 0.13))), rose_mid));
                poly(w, &[c.p(sx - 0.022, 0.56), c.p(sx + side * 0.018, 0.525), c.p(sx + 0.022, 0.56)], col_c);
            }
            // tholos tengah + atap kerucut + guci puncak
            w.paint_quad(fill(Bounds::new(c.p(fc - 0.020, 0.555), size(px(bw * 0.040), px(bh * 0.135))), hgrad(col_c, rose_lit)));
            poly(w, &[c.p(fc - 0.024, 0.555), c.p(fc, 0.502), c.p(fc + 0.024, 0.555)], col_c);
            dot(w, c.p(fc, 0.492), 3.6, col_c);
            // Relief kolom batu mawar pelengkap di dinding kiri bawah
            for ci in 0..2 {
                let lx = 0.065 + ci as f32 * 0.055;
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.006, 0.74), size(px(bw * 0.012), px(bh * 0.20))), hgrad(rose_mid, col_c)));
            }
            w.paint_quad(fill(Bounds::new(c.p(0.045, 0.72), size(px(bw * 0.105), px(bh * 0.020))), rose_lit));
            // Dasar pasir ngarai + 10 lentera lilin Petra by Night menyala hangat berkedip
            c.ground(w, hsla(0.04, 0.46, if dark { 0.18 } else { 0.36 }, if dark { 0.55 } else { 0.18 } * k), 0.12);
            let candle_pos = [
                (0.05, 0.94), (0.09, 0.96), (0.14, 0.93), (0.18, 0.96), (0.21, 0.92),
                (0.78, 0.93), (0.82, 0.96), (0.86, 0.94), (0.91, 0.96), (0.95, 0.94),
            ];
            for (i, (lx, ly)) in candle_pos.into_iter().enumerate() {
                let flk = 0.72 + 0.28 * (secs * (2.6 + (i % 3) as f32 * 0.7) + i as f32 * 1.7).sin();
                let glow_c = hsla(0.09, 0.96, 0.66, if dark { 0.52 } else { 0.34 } * flk * k);
                c.glow(w, c.p(lx, ly), m * 0.028, glow_c);
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.004, ly - 0.010), size(px(5.5), px(7.5))), hsla(0.11, 0.94, 0.78, 0.78 * flk * k)).corner_radii(px(1.5)));
            }
            c.rising(w, 18, 0.016, 0.024, 0.9, 1.4, hsla(0.09, 0.92, 0.74, 0.42 * k), 521);
        }

        Scene::AngkorWat => {
            // Langit fajar emas-merah muda Kamboja + 5 menara teratai Angkor Wat di kanan + kolam teratai
            c.sky(w, hsla(0.88, 0.46, if dark { 0.24 } else { 0.64 }, 0.22 * k * lm), 0.54);
            c.ground(w, hsla(0.08, 0.80, if dark { 0.36 } else { 0.66 }, 0.24 * k * lm), 0.48);
            c.sun_orb(w, 0.15, 0.23, m * 0.04, hsla(0.09, 0.92, if dark { 0.72 } else { 0.64 }, if dark { 0.50 } else { 0.34 } * k));
            c.rays(w, 0.05, 4, 0.06, hsla(0.10, 0.88, 0.75, if dark { 0.06 } else { 0.05 } * k));
            // 5 menara kuncup teratai (prang) khas Angkor Wat di kanan
            let stone = hsla(0.07, 0.20, if dark { 0.18 } else { 0.30 }, if dark { 0.78 } else { 0.22 } * k);
            let rim = hsla(0.09, 0.68, if dark { 0.52 } else { 0.52 }, if dark { 0.62 } else { 0.20 } * k);
            // galeri batu panjang dasar di kanan
            w.paint_quad(fill(Bounds::new(c.p(0.77, 0.805), size(px(bw * 0.23), px(bh * 0.068))), hgrad(rim, stone)));
            let towers = [(0.798, 0.19, 0.036), (0.842, 0.26, 0.044), (0.892, 0.35, 0.056), (0.942, 0.26, 0.044), (0.980, 0.18, 0.034)];
            for (tx, th, tw) in towers {
                // profil kuncup teratai melengkung bertingkat 7
                let tiers = 7;
                for t in 0..tiers {
                    let tf = t as f32 / tiers as f32;
                    let curve = (1.0 - tf * tf * 0.82).max(0.14);
                    let ww = tw * curve;
                    let ty = 0.805 - th * tf;
                    let seg_h = th / tiers as f32 + 0.004;
                    ellipse(w, c.p(tx, ty - seg_h * 0.5), bw * ww * 0.52, bh * seg_h * 0.65, hgrad(rim, stone));
                }
                poly(w, &[c.p(tx - tw * 0.14, 0.805 - th * 0.92), c.p(tx, 0.805 - th * 1.12), c.p(tx + tw * 0.14, 0.805 - th * 0.92)], hgrad(rim, stone));
            }
            // Galeri batu & pohon beringin/kapuk tua berakar di tanggul batu (di atas garis air kolam 0.873)
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.81), size(px(bw * 0.17), px(bh * 0.065))), hgrad(stone, rim)));
            let bark = hsla(0.08, 0.26, if dark { 0.20 } else { 0.30 }, if dark { 0.74 } else { 0.22 } * k);
            let foliage = hsla(0.35, 0.34, if dark { 0.22 } else { 0.34 }, if dark { 0.66 } else { 0.20 } * k);
            let tree_x = 0.075f32;
            let tree_base = 0.822f32;
            let tree_top = 0.655f32;
            poly(
                w,
                &[c.p(tree_x - 0.007, tree_base), c.p(tree_x - 0.003, tree_top), c.p(tree_x + 0.003, tree_top), c.p(tree_x + 0.007, tree_base)],
                bark,
            );
            let mut br_pb = PathBuilder::stroke(px(2.6));
            br_pb.move_to(c.p(tree_x, 0.715));
            br_pb.line_to(c.p(tree_x - 0.024, 0.665));
            br_pb.move_to(c.p(tree_x, 0.700));
            br_pb.line_to(c.p(tree_x + 0.026, 0.655));
            if let Ok(path) = br_pb.build() {
                w.paint_path(path, bark);
            }
            let f_shd = Hsla { l: (foliage.l * 0.82).clamp(0.1, 0.9), ..foliage };
            let f_hi = Hsla { l: (foliage.l * 1.18).min(0.92), a: foliage.a * 0.85, ..foliage };
            for i in 0..6u32 {
                let ox = (rnd(i, 602) - 0.5) * 0.068;
                let oy = (rnd(i, 603) - 0.5) * 0.056;
                let col = if oy > 0.008 { f_shd } else if oy < -0.012 { f_hi } else { foliage };
                c.cloud(w, tree_x + ox, 0.642 + oy, bw * (0.042 + rnd(i, 604) * 0.020), bh * (0.034 + rnd(i, 605) * 0.015), col);
            }
            // akar gantung beringin menjuntai ke dinding batu kiri (berhenti di atas air kolam)
            let mut roots = PathBuilder::stroke(px(1.6));
            for r in 0..5 {
                let rx = 0.035 + r as f32 * 0.022;
                roots.move_to(c.p(rx, 0.695));
                roots.curve_to(c.p(rx + 0.006, 0.868), c.p(rx - 0.008, 0.785));
            }
            if let Ok(path) = roots.build() {
                w.paint_path(path, bark);
            }
            // Kolam teratai tenang + refleksi menara + bunga teratai mekar + burung pagi
            let pond = hsla(0.07, 0.36, if dark { 0.22 } else { 0.56 }, if dark { 0.42 } else { 0.16 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.873), size(px(bw), px(bh * 0.127))), vgrad(pond, clear(pond))));
            for (tx, th, tw) in towers {
                poly(w, &[c.p(tx - tw * 0.4, 0.876), c.p(tx + tw * 0.4, 0.876), c.p(tx, 0.876 + th * 0.30)], Hsla { a: stone.a * 0.28, ..stone });
            }
            c.water_shimmer(w, 0.89, 0.885, 0.985, 0.08, 7, hsla(0.09, 0.84, 0.76, 0.34 * k), 611);
            let l_pet = hsla(0.93, 0.72, if dark { 0.74 } else { 0.62 }, if dark { 0.72 } else { 0.38 } * k);
            let l_leaf = hsla(0.36, 0.38, if dark { 0.28 } else { 0.40 }, if dark { 0.58 } else { 0.24 } * k);
            for (fx, fy, sz) in [(0.06, 0.94, 8.0f32), (0.145, 0.96, 6.8), (0.80, 0.955, 7.2), (0.93, 0.945, 8.2)] {
                paint_lotus_flower(c, w, fx, fy, sz, l_pet, l_leaf);
            }
            c.birds_flock(w, 3, 0.17, 0.012, 1.0, 5.8, hsla(0.08, 0.28, if dark { 0.82 } else { 0.30 }, 0.45 * k), 621);
        }

        Scene::Acropolis => {
            // Langit fajar biru-emas Mediterania + Bukit Acropolis & Kuil Parthenon di kanan + pohon zaitun di kiri
            c.sky(w, hsla(0.57, 0.62, if dark { 0.28 } else { 0.66 }, 0.22 * k * lm), 0.56);
            c.ground(w, hsla(0.10, 0.58, if dark { 0.32 } else { 0.72 }, 0.18 * k * lm), 0.38);
            c.sun_orb(w, 0.13, 0.19, m * 0.04, hsla(0.11, 0.92, if dark { 0.76 } else { 0.66 }, if dark { 0.52 } else { 0.36 } * k));
            c.rays(w, 0.04, 4, 0.062, hsla(0.11, 0.88, 0.78, if dark { 0.065 } else { 0.05 } * k));
            c.cloud_drift(w, 0.42, 0.13, 0.0038, bw * 0.085, bh * 0.025, hsla(0.10, 0.32, if dark { 0.86 } else { 0.96 }, if dark { 0.18 } else { 0.20 } * k));
            c.cloud_drift(w, 0.76, 0.14, 0.0032, bw * 0.072, bh * 0.022, hsla(0.10, 0.32, if dark { 0.84 } else { 0.96 }, if dark { 0.16 } else { 0.18 } * k));
            // Bukit batu kapur curam Acropolis di kanan
            let rock_lit = hsla(0.10, 0.24, if dark { 0.42 } else { 0.48 }, if dark { 0.68 } else { 0.20 } * k);
            let rock_shd = hsla(0.09, 0.22, if dark { 0.22 } else { 0.34 }, if dark { 0.74 } else { 0.21 } * k);
            poly(w, &[c.p(0.72, 1.0), c.p(0.77, 0.74), c.p(0.80, 0.685), c.p(0.985, 0.685), c.p(1.0, 0.72), c.p(1.0, 1.0)], vgrad(rock_lit, rock_shd));
            poly(w, &[c.p(0.84, 0.685), c.p(0.90, 0.82), c.p(0.86, 1.0), c.p(1.0, 1.0), c.p(1.0, 0.72)], vgrad(rock_shd, clear(rock_shd)));
            // Kuil Parthenon megah di puncak bukit kanan (stylobate + 6 kolom Dorik + architrave + pedimen)
            let marb = hsla(0.10, 0.34, if dark { 0.78 } else { 0.56 }, if dark { 0.72 } else { 0.22 } * k);
            let marb_s = hsla(0.09, 0.24, if dark { 0.52 } else { 0.40 }, if dark { 0.74 } else { 0.22 } * k);
            let px0 = 0.802;
            let pw = 0.172;
            let pc = px0 + pw * 0.5;
            // 3 tangga stylobate
            for s in 0..3 {
                let d = s as f32 * 0.004;
                w.paint_quad(fill(Bounds::new(c.p(px0 - d, 0.685 - (3 - s) as f32 * 0.007), size(px(bw * (pw + d * 2.0)), px(bh * 0.008))), hgrad(marb, marb_s)));
            }
            // 6 kolom Dorik beralur + kapital
            let mut flute = PathBuilder::stroke(px(0.8));
            for i in 0..6 {
                let cx = px0 + 0.012 + i as f32 * ((pw - 0.024) / 5.0);
                poly(w, &[c.p(cx - 0.0055, 0.565), c.p(cx + 0.0055, 0.565), c.p(cx + 0.0072, 0.664), c.p(cx - 0.0072, 0.664)], hgrad(marb, marb_s));
                w.paint_quad(fill(Bounds::new(c.p(cx - 0.008, 0.558), size(px(bw * 0.016), px(bh * 0.008))), marb));
                flute.move_to(c.p(cx, 0.568));
                flute.line_to(c.p(cx, 0.662));
            }
            // architrave, frieze bertriglif & pedimen segitiga klasik
            w.paint_quad(fill(Bounds::new(c.p(px0 - 0.004, 0.532), size(px(bw * (pw + 0.008)), px(bh * 0.027))), hgrad(marb, marb_s)));
            for t in 0..10 {
                let tx = px0 + 0.006 + t as f32 * ((pw - 0.012) / 9.0);
                flute.move_to(c.p(tx, 0.535));
                flute.line_to(c.p(tx, 0.546));
            }
            if let Ok(path) = flute.build() {
                w.paint_path(path, Hsla { a: marb_s.a * 0.7, ..marb_s });
            }
            poly(w, &[c.p(px0 - 0.008, 0.532), c.p(pc, 0.482), c.p(px0 + pw + 0.008, 0.532)], vgrad(marb, marb_s));
            poly(w, &[c.p(px0 + 0.010, 0.526), c.p(pc, 0.494), c.p(px0 + pw - 0.010, 0.526)], Hsla { l: (marb_s.l * 0.72).clamp(0.1, 0.8), ..marb_s });
            // Pohon zaitun berdaun perak-hijau + reruntuhan kolom patah di kiri bawah
            let olive_tr = hsla(0.09, 0.24, if dark { 0.26 } else { 0.34 }, if dark { 0.70 } else { 0.22 } * k);
            let olive_lf = hsla(0.30, 0.26, if dark { 0.44 } else { 0.48 }, if dark { 0.60 } else { 0.20 } * k);
            c.tree(w, 0.068, 0.24, olive_tr, olive_lf, 701);
            for j in 0..6 {
                let ox = 0.03 + j as f32 * 0.015;
                let oy = 0.78 + (j % 2) as f32 * 0.025;
                rot_ellipse(w, c.p(ox, oy), 5.0, 2.2, 0.4 * (j as f32 - 2.0), Hsla { l: (olive_lf.l * 1.25).min(0.85), ..olive_lf });
            }
            // 2 kolom patah & drum kolom jatuh
            w.paint_quad(fill(Bounds::new(c.p(0.132, 0.855), size(px(bw * 0.018), px(bh * 0.145))), hgrad(marb, marb_s)));
            poly(w, &[c.p(0.132, 0.855), c.p(0.142, 0.842), c.p(0.150, 0.855)], marb);
            w.paint_quad(fill(Bounds::new(c.p(0.162, 0.905), size(px(bw * 0.018), px(bh * 0.095))), hgrad(marb, marb_s)));
            rot_ellipse(w, c.p(0.194, 0.975), 9.0, 5.5, 0.28, hgrad(marb, marb_s));
            // Burung Mediterania melintas mulus di langit atas
            c.birds_flock(w, 3, 0.17, 0.013, 1.0, 6.2, hsla(0.58, 0.25, if dark { 0.86 } else { 0.32 }, 0.48 * k), 711);
        }

        Scene::Stonehenge => {
            // Langit fajar solstice Inggris berawan dramatis + sinar emas menembus sela batu + 4 pasang trilithon
            c.sky(w, hsla(0.60, 0.36, if dark { 0.22 } else { 0.56 }, 0.24 * k * lm), 0.56);
            c.ground(w, hsla(0.32, 0.34, if dark { 0.20 } else { 0.42 }, 0.24 * k * lm), 0.28);
            // Awan dramatis bertepi emas
            let cl_dk = hsla(0.62, 0.24, if dark { 0.32 } else { 0.58 }, if dark { 0.28 } else { 0.18 } * k);
            let cl_gd = hsla(0.10, 0.72, if dark { 0.62 } else { 0.74 }, if dark { 0.20 } else { 0.16 } * k);
            for (fx, fy, rx, ry, spd) in [(0.18f32, 0.14f32, 0.11f32, 0.03f32, 0.0042f32), (0.50, 0.11, 0.13, 0.028, 0.0034), (0.82, 0.15, 0.11, 0.03, 0.0038)] {
                c.cloud_drift(w, fx, fy + 0.008, spd, bw * rx, bh * ry, cl_gd);
                c.cloud_drift(w, fx, fy, spd, bw * rx, bh * ry, cl_dk);
            }
            // Matahari solstice fajar + berkas sinar emas dramatis
            c.sun_orb(w, 0.16, 0.24, m * 0.044, hsla(0.10, 0.94, if dark { 0.72 } else { 0.64 }, if dark { 0.55 } else { 0.38 } * k));
            c.rays(w, 0.04, 5, 0.068, hsla(0.10, 0.90, 0.74, if dark { 0.075 } else { 0.055 } * k));
            // Padang rumput Salisbury berbukit lembut
            c.hill(w, 0.14, 0.30, 0.13, hsla(0.32, 0.34, if dark { 0.22 } else { 0.42 }, if dark { 0.56 } else { 0.18 } * k));
            c.hill(w, 0.86, 0.32, 0.14, hsla(0.32, 0.34, if dark { 0.22 } else { 0.42 }, if dark { 0.56 } else { 0.18 } * k));
            // 4 pasang batu megalitik trilithon (2 di kiri, 2 di kanan — 1 miring & 1 lintel runtuh)
            let st_lit = hsla(0.10, 0.16, if dark { 0.46 } else { 0.42 }, if dark { 0.76 } else { 0.22 } * k);
            let st_shd = hsla(0.58, 0.12, if dark { 0.20 } else { 0.28 }, if dark { 0.82 } else { 0.22 } * k);
            let moss = hsla(0.31, 0.36, if dark { 0.30 } else { 0.38 }, if dark { 0.45 } else { 0.18 } * k);
            let paint_trilithon = |w: &mut Window, cx: f32, by: f32, span: f32, hgt: f32, lean: f32, fallen: bool| {
                let sw = span * 0.30;
                // batu tegak kiri & kanan kasar berfaset
                for (side, ln) in [(-1.0f32, 0.0f32), (1.0, lean)] {
                    let sx = cx + side * span * 0.5;
                    poly(
                        w,
                        &[
                            c.p(sx - sw * 0.52, by),
                            c.p(sx - sw * 0.44 + ln, by - hgt),
                            c.p(sx + sw * 0.42 + ln, by - hgt + 0.005),
                            c.p(sx + sw * 0.50, by),
                        ],
                        hgrad(st_lit, st_shd),
                    );
                    // aksen lumut tipis di sisi batu
                    w.paint_quad(fill(Bounds::new(c.p(sx - sw * 0.32, by - hgt * 0.35), size(px(bw * sw * 0.3), px(bh * hgt * 0.22))), moss));
                }
                if !fallen {
                    // batu lintel melintang di atas
                    let lw = span * 1.48;
                    let lh = hgt * 0.24;
                    poly(
                        w,
                        &[
                            c.p(cx - lw * 0.5, by - hgt - lh),
                            c.p(cx + lw * 0.5 + lean, by - hgt - lh + 0.005),
                            c.p(cx + lw * 0.48 + lean, by - hgt + 0.004),
                            c.p(cx - lw * 0.48, by - hgt + 0.002),
                        ],
                        vgrad(st_lit, st_shd),
                    );
                } else {
                    // batu lintel runtuh miring di tanah
                    poly(w, &[c.p(cx - span * 0.8, by + 0.005), c.p(cx + span * 0.4, by - 0.035), c.p(cx + span * 0.5, by - 0.005), c.p(cx - span * 0.7, by + 0.032)], vgrad(st_lit, st_shd));
                }
            };
            paint_trilithon(w, 0.072, 0.94, 0.052, 0.21, 0.0, false);
            paint_trilithon(w, 0.165, 0.96, 0.044, 0.16, 0.012, true);
            paint_trilithon(w, 0.832, 0.95, 0.056, 0.23, -0.006, false);
            paint_trilithon(w, 0.932, 0.94, 0.050, 0.19, 0.0, false);
            // Kabut rendah menyelimuti padang rumput & dasar batu
            c.mist_band(w, 0.85, 0.010, 0.075, 0.16, hsla(0.12, 0.26, if dark { 0.84 } else { 0.96 }, if dark { 0.16 } else { 0.20 } * k), 0.8);
            c.mist_band(w, 0.91, 0.008, 0.070, -0.13, hsla(0.56, 0.16, if dark { 0.80 } else { 0.95 }, if dark { 0.14 } else { 0.18 } * k), 2.3);
            // 3 burung pagi melintas mulus
            c.birds_flock(w, 3, 0.19, 0.014, 1.0, 6.0, hsla(0.60, 0.22, if dark { 0.84 } else { 0.28 }, 0.46 * k), 761);
        }

        Scene::HimejiCastle => {
            // Langit musim semi biru-merah muda + Kastil Himeji di kanan + cabang sakura & 38 kelopak jatuh
            c.sky(w, hsla(0.57, 0.56, if dark { 0.28 } else { 0.72 }, 0.20 * k * lm), 0.54);
            c.ground(w, hsla(0.95, 0.52, if dark { 0.30 } else { 0.80 }, 0.18 * k * lm), 0.36);
            c.cloud_drift(w, 0.38, 0.13, 0.0038, bw * 0.085, bh * 0.025, hsla(0.95, 0.30, if dark { 0.84 } else { 0.96 }, if dark { 0.16 } else { 0.20 } * k));
            // Kastil Himeji (White Heron Castle) megah di kanan di atas dinding batu miring (ishigaki)
            let cx = 0.885;
            let stone_w = hsla(0.58, 0.14, if dark { 0.34 } else { 0.42 }, if dark { 0.72 } else { 0.21 } * k);
            let stone_d = hsla(0.58, 0.16, if dark { 0.22 } else { 0.30 }, if dark { 0.76 } else { 0.22 } * k);
            let wall_wh = hsla(0.08, 0.14, if dark { 0.90 } else { 0.62 }, if dark { 0.68 } else { 0.22 } * k);
            let roof_gr = hsla(0.59, 0.16, if dark { 0.44 } else { 0.36 }, if dark { 0.74 } else { 0.22 } * k);
            let roof_hi = hsla(0.58, 0.14, if dark { 0.76 } else { 0.56 }, if dark { 0.65 } else { 0.22 } * k);
            // Dinding batu ishigaki melengkung (fan-slope) + tekstur blok batu
            poly(w, &[c.p(0.765, 1.0), c.p(0.798, 0.83), c.p(0.972, 0.83), c.p(1.0, 1.0)], vgrad(stone_w, stone_d));
            let mut ishi = PathBuilder::stroke(px(0.9));
            for r in 1..6 {
                let t = r as f32 / 6.0;
                let fy = 0.83 + t * 0.17;
                ishi.move_to(c.p(0.798 - t * 0.032, fy));
                ishi.line_to(c.p(0.972 + t * 0.028, fy));
            }
            if let Ok(path) = ishi.build() {
                w.paint_path(path, Hsla { a: stone_d.a * 0.65, ..stone_d });
            }
            // 4 tingkat tubuh putih + atap melengkung elegan (pagoda_roof) + chidori-hafu duduk rapat tanpa celah
            let tiers = [(0.165f32, 0.830f32, 0.044f32), (0.132, 0.772, 0.040), (0.100, 0.719, 0.036), (0.072, 0.672, 0.034)];
            for (i, (wf, fy, hf)) in tiers.into_iter().enumerate() {
                w.paint_quad(fill(Bounds::new(c.p(cx - wf * 0.35, fy - hf * 0.9), size(px(bw * wf * 0.70), px(bh * hf * 0.94))), wall_wh));
                // jendela berkisi gelap di dinding putih
                for j in -1..=1 {
                    w.paint_quad(fill(Bounds::new(c.p(cx + j as f32 * wf * 0.20 - wf * 0.045, fy - hf * 0.52), size(px(bw * wf * 0.09), px(bh * hf * 0.26))), stone_d));
                }
                c.pagoda_roof(w, cx, fy - hf * 0.52, wf, hf * 0.86, roof_gr);
                // gable segitiga putih (chidori-hafu) pada tingkat 2 & 3
                if i == 1 || i == 2 {
                    poly(w, &[c.p(cx - wf * 0.22, fy - hf * 0.52), c.p(cx, fy - hf * 1.15), c.p(cx + wf * 0.22, fy - hf * 0.52)], wall_wh);
                    let mut gb = PathBuilder::stroke(px(1.8));
                    gb.move_to(c.p(cx - wf * 0.24, fy - hf * 0.50));
                    gb.line_to(c.p(cx, fy - hf * 1.18));
                    gb.line_to(c.p(cx + wf * 0.24, fy - hf * 0.50));
                    if let Ok(path) = gb.build() {
                        w.paint_path(path, roof_hi);
                    }
                }
            }
            // Ornamen bubungan shachihoko (ikan-harimau melengkung) di puncak kiri & kanan atap atas
            let top_y = 0.626;
            let mut shachi = PathBuilder::stroke(px(2.0));
            for side in [-1.0f32, 1.0] {
                let sx = cx + side * 0.020;
                shachi.move_to(c.p(sx, top_y));
                shachi.curve_to(c.p(sx + side * 0.008, top_y - 0.024), c.p(sx - side * 0.004, top_y - 0.015));
            }
            if let Ok(path) = shachi.build() {
                w.paint_path(path, roof_hi);
            }
            // Cabang pohon sakura lebat mekar dari sudut kiri atas & kanan atas
            let branch = hsla(0.04, 0.26, if dark { 0.20 } else { 0.28 }, if dark { 0.72 } else { 0.28 } * k);
            let mut br = PathBuilder::stroke(px(3.2));
            br.move_to(c.p(0.0, 0.16));
            br.curve_to(c.p(0.21, 0.07), c.p(0.09, 0.15));
            br.move_to(c.p(0.08, 0.13));
            br.curve_to(c.p(0.17, 0.23), c.p(0.12, 0.18));
            br.move_to(c.p(1.0, 0.10));
            br.curve_to(c.p(0.84, 0.19), c.p(0.92, 0.12));
            if let Ok(path) = br.build() {
                w.paint_path(path, branch);
            }
            let blos1 = hsla(0.95, 0.76, if dark { 0.76 } else { 0.76 }, if dark { 0.56 } else { 0.34 } * k);
            let blos2 = hsla(0.97, 0.65, if dark { 0.88 } else { 0.84 }, if dark { 0.50 } else { 0.32 } * k);
            for (i, (bx, by, r)) in [
                (0.04, 0.12, 16.0f32), (0.10, 0.11, 18.0), (0.16, 0.08, 15.0), (0.21, 0.07, 12.0),
                (0.13, 0.18, 15.0), (0.17, 0.22, 12.0), (0.04, 0.21, 13.0),
                (0.96, 0.10, 16.0), (0.90, 0.13, 15.0), (0.85, 0.18, 12.0),
            ].into_iter().enumerate() {
                let sw = 0.003 * (secs * 0.9 + i as f32).sin();
                dot(w, c.p(bx + sw, by), r, if i % 2 == 0 { blos1 } else { blos2 });
                dot(w, c.p(bx + sw + 0.008, by - 0.006), r * 0.65, blos2);
            }
            // 38 kelopak sakura berputar jatuh lembut & kawanan burung bangau
            c.petals(w, 38, hsla(0.95, 0.78, if dark { 0.82 } else { 0.72 }, 0.56 * k), 801);
            c.birds_flock(w, 3, 0.18, 0.013, 1.0, 5.6, hsla(0.58, 0.22, if dark { 0.88 } else { 0.32 }, 0.45 * k), 809);
        }

        Scene::Neuschwanstein => {
            // Langit senja Alpen biru-keemasan + puncak salju + Kastil dongeng Neuschwanstein di tebing kanan
            c.sky(w, hsla(0.62, 0.54, if dark { 0.20 } else { 0.56 }, 0.24 * k * lm), 0.56);
            c.ground(w, hsla(0.09, 0.62, if dark { 0.30 } else { 0.62 }, 0.20 * k * lm), 0.42);
            c.stars(w, 32, 0.32, if dark { 0.50 } else { 0.22 }, 901);
            let n_cl = hsla(0.60, 0.24, if dark { 0.78 } else { 0.94 }, if dark { 0.15 } else { 0.18 } * k);
            c.cloud_drift(w, 0.28, 0.14, 0.0036, bw * 0.09, bh * 0.024, n_cl);
            c.cloud_drift(w, 0.70, 0.12, 0.0028, bw * 0.08, bh * 0.022, n_cl);
            // Puncak salju Alpen jauh
            let alp = hsla(0.60, 0.28, if dark { 0.28 } else { 0.52 }, if dark { 0.45 } else { 0.16 } * k);
            let sn = Some(hsla(0.58, 0.20, if dark { 0.88 } else { 0.96 }, if dark { 0.42 } else { 0.26 } * k));
            c.peak(w, 0.14, 0.20, 0.54, alp, sn);
            c.peak(w, 0.82, 0.22, 0.48, alp, sn);
            c.peak(w, 0.96, 0.18, 0.52, alp, sn);
            // Tebing kanan menyangga Kastil Neuschwanstein
            let cliff = hsla(0.60, 0.18, if dark { 0.18 } else { 0.32 }, if dark { 0.78 } else { 0.21 } * k);
            poly(w, &[c.p(0.75, 1.0), c.p(0.785, 0.77), c.p(0.83, 0.73), c.p(0.985, 0.72), c.p(1.0, 1.0)], vgrad(cliff, Hsla { a: cliff.a * 0.8, ..cliff }));
            // Kastil Neuschwanstein: dinding putih tinggi, atap biru tua curam, 3 menara silinder runcing, jendela menyala
            let wall = hsla(0.10, 0.16, if dark { 0.86 } else { 0.58 }, if dark { 0.70 } else { 0.22 } * k);
            let wall_s = hsla(0.60, 0.18, if dark { 0.60 } else { 0.42 }, if dark { 0.72 } else { 0.22 } * k);
            let roof = hsla(0.60, 0.52, if dark { 0.30 } else { 0.34 }, if dark { 0.82 } else { 0.24 } * k);
            let gate_r = hsla(0.02, 0.48, if dark { 0.38 } else { 0.42 }, if dark { 0.74 } else { 0.22 } * k);
            let win_lit = hsla(0.11, 0.94, 0.72, if dark { 0.78 } else { 0.46 } * k);
            // gerbang merah-bata kecil di sisi kiri kastil
            w.paint_quad(fill(Bounds::new(c.p(0.798, 0.695), size(px(bw * 0.044), px(bh * 0.055))), gate_r));
            poly(w, &[c.p(0.795, 0.695), c.p(0.820, 0.662), c.p(0.845, 0.695)], roof);
            // istana utama Palas bertingkat tinggi + atap pelana biru curam
            w.paint_quad(fill(Bounds::new(c.p(0.840, 0.575), size(px(bw * 0.118), px(bh * 0.160))), hgrad(wall, wall_s)));
            poly(w, &[c.p(0.836, 0.575), c.p(0.868, 0.520), c.p(0.954, 0.520), c.p(0.962, 0.575)], roof);
            // 3 menara silinder runcing khas dongeng
            for (tx, tw, top_y, spire_h) in [(0.846f32, 0.022f32, 0.505f32, 0.072f32), (0.905, 0.026, 0.442, 0.088), (0.960, 0.024, 0.478, 0.080)] {
                w.paint_quad(fill(Bounds::new(c.p(tx - tw * 0.5, top_y), size(px(bw * tw), px(bh * (0.735 - top_y)))), hgrad(wall, wall_s)));
                // atap kerucut biru curam + puncak jarum
                poly(w, &[c.p(tx - tw * 0.72, top_y + 0.004), c.p(tx, top_y - spire_h), c.p(tx + tw * 0.72, top_y + 0.004)], roof);
                dot(w, c.p(tx, top_y - spire_h), 1.5, win_lit);
            }
            // Puluhan jendela lengkung hangat menyala
            for row in 0..3 {
                let wy = 0.602 + row as f32 * 0.036;
                for col in 0..5 {
                    let wx = 0.852 + col as f32 * 0.020;
                    let tw = 0.78 + 0.22 * (secs * 0.7 + (row * 5 + col) as f32).sin();
                    let lc = Hsla { a: win_lit.a * tw, ..win_lit };
                    ellipse(w, c.p(wx, wy), 2.0, 2.2, lc);
                    w.paint_quad(fill(Bounds::new(c.p(wx - 0.0022, wy), size(px(4.0), px(5.5))), lc));
                }
            }
            // Hutan cemara & pepohonan musim gugur di kiri bawah + kabut lembah tipis
            let pine_c = hsla(0.42, 0.36, if dark { 0.20 } else { 0.34 }, if dark { 0.72 } else { 0.21 } * k);
            let pine_sn = Some(hsla(0.58, 0.20, 0.90, if dark { 0.26 } else { 0.16 } * k));
            for (fx, hg) in [(0.03, 0.21), (0.075, 0.25), (0.175, 0.18), (0.76, 0.14)] {
                c.pine_detailed(w, fx, hg, pine_c, pine_sn);
            }
            let aut_tr = hsla(0.06, 0.34, if dark { 0.20 } else { 0.30 }, if dark { 0.68 } else { 0.20 } * k);
            c.tree(w, 0.125, 0.22, aut_tr, hsla(0.07, 0.78, if dark { 0.48 } else { 0.52 }, if dark { 0.62 } else { 0.22 } * k), 911);
            c.tree(w, 0.205, 0.15, aut_tr, hsla(0.11, 0.82, if dark { 0.52 } else { 0.54 }, if dark { 0.56 } else { 0.20 } * k), 922);
            c.mist_band(w, 0.82, 0.010, 0.065, 0.14, hsla(0.58, 0.22, if dark { 0.82 } else { 0.96 }, if dark { 0.14 } else { 0.18 } * k), 1.2);
            c.birds_flock(w, 3, 0.19, 0.013, 1.0, 5.6, hsla(0.60, 0.22, if dark { 0.84 } else { 0.28 }, 0.45 * k), 931);
        }

        Scene::ChichenItza => {
            // Langit senja tropis Yucatán jingga-ungu + Piramida El Castillo 9 tingkat di kanan + rimba tropis di kiri
            c.sky(w, hsla(0.78, 0.52, if dark { 0.20 } else { 0.54 }, 0.24 * k * lm), 0.54);
            c.ground(w, hsla(0.06, 0.84, if dark { 0.38 } else { 0.62 }, 0.24 * k * lm), 0.46);
            c.stars_rich(w, 38, 0.36, if dark { 0.54 } else { 0.24 }, 1001);
            c.sun_orb(w, 0.14, 0.25, m * 0.04, hsla(0.07, 0.94, if dark { 0.66 } else { 0.60 }, if dark { 0.52 } else { 0.34 } * k));
            let yuc_cl = hsla(0.06, 0.65, if dark { 0.64 } else { 0.78 }, if dark { 0.18 } else { 0.18 } * k);
            c.cloud_drift(w, 0.32, 0.13, 0.0040, bw * 0.09, bh * 0.022, yuc_cl);
            c.cloud_drift(w, 0.74, 0.16, 0.0032, bw * 0.08, bh * 0.020, yuc_cl);
            // Piramida Maya El Castillo (Kuil Kukulkan) di kanan: 9 undakan tegas + tangga lebar + kuil puncak
            let cx = 0.878;
            let st_lit = hsla(0.09, 0.34, if dark { 0.50 } else { 0.48 }, if dark { 0.74 } else { 0.22 } * k);
            let st_shd = hsla(0.07, 0.28, if dark { 0.26 } else { 0.32 }, if dark { 0.78 } else { 0.22 } * k);
            let dark_p = hsla(0.75, 0.22, if dark { 0.10 } else { 0.20 }, if dark { 0.82 } else { 0.24 } * k);
            let base_y = 0.965;
            let tiers = 9;
            let tier_h = 0.036;
            for i in 0..tiers {
                let f = i as f32;
                let wf = 0.225 - f * 0.0175;
                let ty = base_y - (f + 1.0) * tier_h;
                poly(
                    w,
                    &[c.p(cx - wf * 0.52, ty + tier_h + 0.002), c.p(cx - wf * 0.49, ty), c.p(cx + wf * 0.49, ty), c.p(cx + wf * 0.52, ty + tier_h + 0.002)],
                    hgrad(st_lit, st_shd),
                );
                // garis bayangan bawah tiap teras
                w.paint_quad(fill(Bounds::new(c.p(cx - wf * 0.49, ty), size(px(bw * wf * 0.98), px(1.5))), Hsla { l: (st_lit.l * 1.15).min(0.85), ..st_lit }));
            }
            let top_y = base_y - tiers as f32 * tier_h;
            // Kuil batu beratap datar di puncak piramida
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.032, top_y - 0.056), size(px(bw * 0.064), px(bh * 0.058))), hgrad(st_lit, st_shd)));
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.036, top_y - 0.062), size(px(bw * 0.072), px(bh * 0.012))), st_lit));
            w.paint_quad(fill(Bounds::new(c.p(cx - 0.010, top_y - 0.042), size(px(bw * 0.020), px(bh * 0.042))), dark_p));
            // Tangga curam lebar di tengah naik dari dasar hingga kuil puncak + 2 langkan & garis anak tangga
            poly(w, &[c.p(cx - 0.034, base_y), c.p(cx - 0.016, top_y), c.p(cx + 0.016, top_y), c.p(cx + 0.034, base_y)], vgrad(st_lit, st_shd));
            let mut steps_pb = PathBuilder::stroke(px(1.0));
            for s in 1..18 {
                let t = s as f32 / 18.0;
                let sy = top_y + (base_y - top_y) * t;
                let sw = 0.015 + t * 0.017;
                steps_pb.move_to(c.p(cx - sw, sy));
                steps_pb.line_to(c.p(cx + sw, sy));
            }
            if let Ok(path) = steps_pb.build() {
                w.paint_path(path, dark_p);
            }
            // Kepala ular berbulu Kukulkan kecil di dasar kedua langkan
            for side in [-1.0f32, 1.0] {
                dot(w, c.p(cx + side * 0.036, base_y - 0.008), 3.4, st_lit);
            }
            // Kanopi hutan rimba tropis Yucatán + palm & fern di kiri bawah
            let jung_dk = hsla(0.36, 0.42, if dark { 0.16 } else { 0.30 }, if dark { 0.74 } else { 0.21 } * k);
            let jung_lt = hsla(0.34, 0.46, if dark { 0.24 } else { 0.38 }, if dark { 0.68 } else { 0.20 } * k);
            c.hill(w, 0.08, 0.22, 0.14, jung_dk);
            c.palm(w, 0.055, 0.032, 0.29, hsla(0.08, 0.30, if dark { 0.20 } else { 0.32 }, if dark { 0.70 } else { 0.22 } * k), jung_lt);
            c.palm(w, 0.145, -0.025, 0.21, hsla(0.08, 0.30, if dark { 0.20 } else { 0.32 }, if dark { 0.66 } else { 0.20 } * k), jung_dk);
            c.fern(w, 0.02, 0.99, 1.0, 0.11, jung_lt, 0.2);
            c.fern(w, 0.11, 0.99, 1.0, 0.095, jung_dk, 1.4);
            c.fern(w, 0.20, 0.99, -1.0, 0.085, jung_lt, 2.6);
            // Burung quetzal melintas mulus di atas & kunang-kunang senja di tepi rimba
            let quetz = hsla(0.42, 0.72, if dark { 0.56 } else { 0.38 }, 0.58 * k);
            c.birds_flock(w, 3, 0.16, 0.015, 1.0, 7.0, quetz, 1015);
            c.fireflies(w, 14, 0.62, 0.94, hsla(0.14, 0.96, 0.72, 0.60 * k), 1021);
        }

        Scene::Alhambra => {
            // Langit senja hangat Andalusia + Istana Alhambra (lengkungan tapal kuda Moor) + pohon jeruk + kolam cermin
            c.sky(w, hsla(0.74, 0.42, if dark { 0.22 } else { 0.58 }, 0.22 * k * lm), 0.52);
            c.ground(w, hsla(0.07, 0.72, if dark { 0.34 } else { 0.66 }, 0.22 * k * lm), 0.46);
            c.crescent(w, 0.14, 0.18, m * 0.028, hsla(0.12, 0.78, if dark { 0.86 } else { 0.60 }, if dark { 0.62 } else { 0.40 } * k));
            c.shooting_star(w, 13.0, hsla(0.12, 0.55, if dark { 0.94 } else { 0.62 }, 0.68 * k), 1109);
            // Menara benteng merah Torre de la Vela di belakang kanan
            let terra = hsla(0.03, 0.52, if dark { 0.36 } else { 0.44 }, if dark { 0.74 } else { 0.22 } * k);
            let terra_d = hsla(0.02, 0.46, if dark { 0.22 } else { 0.32 }, if dark { 0.78 } else { 0.22 } * k);
            let cream = hsla(0.10, 0.42, if dark { 0.74 } else { 0.54 }, if dark { 0.68 } else { 0.22 } * k);
            let dark_i = hsla(0.04, 0.32, if dark { 0.12 } else { 0.22 }, if dark { 0.82 } else { 0.24 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.885, 0.46), size(px(bw * 0.098), px(bh * 0.42))), hgrad(terra, terra_d)));
            for m_i in 0..5 {
                w.paint_quad(fill(Bounds::new(c.p(0.885 + m_i as f32 * 0.021, 0.446), size(px(bw * 0.012), px(bh * 0.016))), terra));
            }
            // jendela kembar di menara
            for j in [-0.012f32, 0.012] {
                ellipse(w, c.p(0.934 + j, 0.535), bw * 0.006, bh * 0.012, dark_i);
                w.paint_quad(fill(Bounds::new(c.p(0.934 + j - 0.006, 0.535), size(px(bw * 0.012), px(bh * 0.028))), dark_i));
            }
            // Arsitektur Istana Alhambra (lengkungan tapal kuda / horseshoe arches + pola wajik sebka) di kiri & kanan
            let mut sebka = PathBuilder::stroke(px(0.9));
            for (x0, count, arch_w) in [(0.01f32, 3u32, 0.062f32), (0.782, 3, 0.068)] {
                let total_w = count as f32 * arch_w;
                // atap genteng terakota miring + dinding atas sebka
                poly(w, &[c.p(x0 - 0.008, 0.675), c.p(x0 + total_w + 0.008, 0.675), c.p(x0 + total_w - 0.01, 0.642), c.p(x0 + 0.01, 0.642)], vgrad(terra, terra_d));
                w.paint_quad(fill(Bounds::new(c.p(x0, 0.675), size(px(bw * total_w), px(bh * 0.072))), hgrad(cream, terra)));
                // pola wajik geometris (sebka) di panel dinding atas
                for s in 0..(count * 3) {
                    let sx = x0 + (s as f32 + 0.5) * (arch_w / 3.0);
                    sebka.move_to(c.p(sx, 0.682));
                    sebka.line_to(c.p(sx + 0.009, 0.710));
                    sebka.line_to(c.p(sx, 0.738));
                    sebka.line_to(c.p(sx - 0.009, 0.710));
                    sebka.line_to(c.p(sx, 0.682));
                }
                // deretan lengkungan tapal kuda & pilar marmer ramping
                for i in 0..count {
                    let ax = x0 + (i as f32 + 0.5) * arch_w;
                    // ruang bayangan dalam lengkungan
                    w.paint_quad(fill(Bounds::new(c.p(ax - arch_w * 0.44, 0.745), size(px(bw * arch_w * 0.88), px(bh * 0.135))), dark_i));
                    // busur tapal kuda (lebih dari setengah lingkaran)
                    arc_stroke(w, c.p(ax, 0.768), bw * arch_w * 0.36, bh * 0.032, PI * 0.82, TAU + PI * 0.18, 0.0, 2.6, cream);
                }
                for i in 0..=count {
                    let px_col = x0 + i as f32 * arch_w;
                    w.paint_quad(fill(Bounds::new(c.p(px_col - 0.003, 0.745), size(px(bw * 0.006), px(bh * 0.135))), cream));
                    w.paint_quad(fill(Bounds::new(c.p(px_col - 0.006, 0.742), size(px(bw * 0.012), px(bh * 0.010))), cream));
                }
            }
            if let Ok(path) = sebka.build() {
                w.paint_path(path, Hsla { a: terra_d.a * 0.65, ..terra_d });
            }
            // Pohon jeruk Andalusia di dalam pot terakota di tepi teras (di atas tepi kolam 0.88)
            let or_tr = hsla(0.07, 0.30, if dark { 0.22 } else { 0.32 }, if dark { 0.70 } else { 0.22 } * k);
            let or_lf = hsla(0.35, 0.44, if dark { 0.24 } else { 0.36 }, if dark { 0.68 } else { 0.20 } * k);
            let pot_x = 0.175f32;
            poly(w, &[c.p(pot_x - 0.014, 0.880), c.p(pot_x - 0.019, 0.848), c.p(pot_x + 0.019, 0.848), c.p(pot_x + 0.014, 0.880)], hgrad(terra, terra_d));
            w.paint_quad(fill(Bounds::new(c.p(pot_x - 0.022, 0.843), size(px(bw * 0.044), px(bh * 0.008))), terra).corner_radii(px(1.5)));
            poly(w, &[c.p(pot_x - 0.004, 0.846), c.p(pot_x - 0.002, 0.770), c.p(pot_x + 0.002, 0.770), c.p(pot_x + 0.004, 0.846)], or_tr);
            let or_hi = Hsla { l: (or_lf.l * 1.18).min(0.88), ..or_lf };
            c.cloud(w, pot_x, 0.752, bw * 0.036, bh * 0.032, or_lf);
            c.cloud(w, pot_x - 0.014, 0.744, bw * 0.024, bh * 0.022, or_hi);
            c.cloud(w, pot_x + 0.015, 0.758, bw * 0.024, bh * 0.022, or_lf);
            let fruit = hsla(0.07, 0.94, if dark { 0.58 } else { 0.54 }, if dark { 0.85 } else { 0.52 } * k);
            for (fx, fy) in [(0.158, 0.748), (0.176, 0.736), (0.192, 0.756), (0.168, 0.766), (0.184, 0.768)] {
                dot(w, c.p(fx, fy), 2.4, fruit);
            }
            // Kolam halaman tenang memantulkan lengkungan & cahaya 2 lentera Moor hangat berantai dari lengkungan
            let pool = hsla(0.56, 0.34, if dark { 0.18 } else { 0.50 }, if dark { 0.48 } else { 0.16 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.88), size(px(bw), px(bh * 0.12))), vgrad(pool, clear(pool))));
            let lantern_g = hsla(0.10, 0.96, 0.68, if dark { 0.58 } else { 0.32 } * k);
            let chain_c = hsla(0.10, 0.45, if dark { 0.68 } else { 0.40 }, if dark { 0.72 } else { 0.38 } * k);
            let mut ch_pb = PathBuilder::stroke(px(1.2));
            for lx in [0.103f32, 0.884] {
                ch_pb.move_to(c.p(lx, 0.738));
                ch_pb.line_to(c.p(lx, 0.772));
                c.glow(w, c.p(lx, 0.775), m * 0.036, lantern_g);
                w.paint_quad(fill(Bounds::new(c.p(lx - 0.003, 0.769), size(px(bw * 0.006), px(2.2))), chain_c));
                dot(w, c.p(lx, 0.775), 2.4, lantern_g);
                c.water_shimmer(w, lx, 0.892, 0.982, 0.048, 7, hsla(0.10, 0.88, 0.74, 0.36 * k), 1120);
            }
            if let Ok(path) = ch_pb.build() {
                w.paint_path(path, chain_c);
            }
            c.fireflies(w, 10, 0.68, 0.88, hsla(0.11, 0.95, 0.74, 0.56 * k), 1130);
        }

        Scene::MoaiEaster => {
            // Langit matahari terbenam Pasifik dramatis + 3 Moai di kiri & 2 Moai di kanan + savana & laut jauh
            c.sky(w, hsla(0.68, 0.58, if dark { 0.18 } else { 0.50 }, 0.25 * k * lm), 0.50);
            c.ground(w, hsla(0.04, 0.88, if dark { 0.42 } else { 0.62 }, 0.28 * k * lm), 0.54);
            c.stars_rich(w, 46, 0.38, if dark { 0.60 } else { 0.24 }, 1201);
            c.sun_orb(w, 0.16, 0.30, m * 0.048, hsla(0.07, 0.95, if dark { 0.66 } else { 0.60 }, if dark { 0.58 } else { 0.38 } * k));
            let pac_cl = hsla(0.05, 0.72, if dark { 0.58 } else { 0.74 }, if dark { 0.20 } else { 0.18 } * k);
            c.cloud_drift(w, 0.26, 0.14, 0.0044, bw * 0.11, bh * 0.022, pac_cl);
            c.cloud_drift(w, 0.72, 0.17, 0.0036, bw * 0.10, bh * 0.020, pac_cl);
            c.birds_flock(w, 3, 0.19, 0.015, 1.0, 6.4, hsla(0.04, 0.35, if dark { 0.22 } else { 0.26 }, 0.52 * k), 1215);
            // Ombak Pasifik jauh tenang
            let sea = hsla(0.62, 0.42, if dark { 0.20 } else { 0.44 }, if dark { 0.42 } else { 0.16 } * k);
            c.wave(w, 0.84, 0.008, 12.0, 0.55, 0.0, sea);
            c.water_shimmer(w, 0.16, 0.85, 0.91, 0.065, 5, hsla(0.08, 0.90, 0.70, 0.32 * k), 1209);
            // Lereng berumput Rano Raraku di kiri & kanan
            let slope = hsla(0.24, 0.34, if dark { 0.18 } else { 0.34 }, if dark { 0.72 } else { 0.20 } * k);
            c.mountain_ridge(w, &[(0.0, 0.82), (0.14, 0.85), (0.26, 0.94), (0.74, 0.95), (0.86, 0.84), (1.0, 0.80)], slope, slope);
            // 3 siluet patung Moai monolitik di kiri & 2 di kanan (sebagian bertopi batu merah pukao!)
            let rock = hsla(0.04, 0.22, if dark { 0.14 } else { 0.26 }, if dark { 0.86 } else { 0.23 } * k);
            let hi = hsla(0.07, 0.68, if dark { 0.44 } else { 0.48 }, if dark { 0.70 } else { 0.22 } * k);
            let pukao = Some(hsla(0.02, 0.62, if dark { 0.34 } else { 0.40 }, if dark { 0.84 } else { 0.23 } * k));
            paint_moai(c, w, 0.052, 0.92, 0.068, 0.25, 1.0, rock, hi, pukao);
            paint_moai(c, w, 0.128, 0.94, 0.058, 0.21, 1.0, rock, hi, None);
            paint_moai(c, w, 0.192, 0.96, 0.046, 0.16, 1.0, rock, hi, pukao);
            paint_moai(c, w, 0.838, 0.95, 0.054, 0.19, -1.0, rock, hi, None);
            paint_moai(c, w, 0.924, 0.92, 0.072, 0.27, -1.0, rock, hi, pukao);
            // Helai rumput savana bergoyang angin laut di sudut kiri & kanan bawah
            let grass = hsla(0.14, 0.42, if dark { 0.24 } else { 0.34 }, if dark { 0.62 } else { 0.22 } * k);
            let mut gb = PathBuilder::stroke(px(1.5));
            for i in 0..22u32 {
                let fx = if i < 11 { 0.01 + i as f32 * 0.021 } else { 0.77 + (i - 11) as f32 * 0.021 };
                let gh = 0.032 + rnd(i, 1231) * 0.028;
                let sway = 0.012 * (secs * 1.6 + i as f32 * 0.6).sin();
                gb.move_to(c.p(fx, 1.0));
                gb.curve_to(c.p(fx + sway, 1.0 - gh), c.p(fx + sway * 0.4, 1.0 - gh * 0.55));
            }
            if let Ok(path) = gb.build() {
                w.paint_path(path, grass);
            }
            c.rising(w, 14, 0.016, 0.022, 0.8, 1.2, hsla(0.11, 0.82, 0.74, 0.34 * k), 1245);
        }

        Scene::PotalaPalace => {
            // Langit biru jernih Tibet + puncak salju Himalaya + Istana Potala di bukit kanan + bendera doa di kiri atas
            c.sky(w, hsla(0.58, 0.72, if dark { 0.28 } else { 0.62 }, 0.24 * k * lm), 0.56);
            let cl = hsla(0.58, 0.14, if dark { 0.88 } else { 0.98 }, if dark { 0.18 } else { 0.22 } * k);
            c.cloud_drift(w, 0.44, 0.13, 0.0038, bw * 0.085, bh * 0.022, cl);
            c.cloud_drift(w, 0.76, 0.11, 0.0030, bw * 0.070, bh * 0.020, cl);
            // Pegunungan Himalaya jauh bersalju
            let him_r = hsla(0.60, 0.28, if dark { 0.28 } else { 0.50 }, if dark { 0.46 } else { 0.16 } * k);
            let him_s = Some(hsla(0.58, 0.18, if dark { 0.92 } else { 0.98 }, if dark { 0.48 } else { 0.28 } * k));
            c.peak(w, 0.10, 0.20, 0.54, him_r, him_s);
            c.peak(w, 0.24, 0.16, 0.64, him_r, him_s);
            c.mountain_ridge(w, &[(0.0, 0.84), (0.18, 0.74), (0.42, 0.89), (0.68, 0.86), (0.86, 0.68), (1.0, 0.72)], him_r, clear(him_r));
            // Bukit Marpo Ri di kanan menyangga Istana Potala
            let hill_c = hsla(0.08, 0.28, if dark { 0.26 } else { 0.40 }, if dark { 0.72 } else { 0.21 } * k);
            poly(w, &[c.p(0.74, 1.0), c.p(0.79, 0.82), c.p(0.84, 0.77), c.p(0.99, 0.76), c.p(1.0, 1.0)], vgrad(hill_c, Hsla { a: hill_c.a * 0.8, ..hill_c }));
            // Istana Potala: Istana Putih (miring masif) + Istana Merah tengah atas + atap emas berkilau + jendela rapat
            let wh_p = hsla(0.10, 0.14, if dark { 0.88 } else { 0.60 }, if dark { 0.72 } else { 0.22 } * k);
            let wh_s = hsla(0.10, 0.14, if dark { 0.66 } else { 0.46 }, if dark { 0.74 } else { 0.22 } * k);
            let rd_p = hsla(0.01, 0.58, if dark { 0.36 } else { 0.40 }, if dark { 0.82 } else { 0.24 } * k);
            let gold = hsla(0.12, 0.94, if dark { 0.66 } else { 0.52 }, if dark { 0.86 } else { 0.40 } * k);
            let win_d = hsla(0.08, 0.20, if dark { 0.10 } else { 0.18 }, if dark { 0.80 } else { 0.24 } * k);
            // Dinding dasar Istana Putih bertingkat trapesium miring
            poly(w, &[c.p(0.780, 0.84), c.p(0.794, 0.69), c.p(0.978, 0.69), c.p(0.992, 0.84)], hgrad(wh_p, wh_s));
            poly(w, &[c.p(0.804, 0.71), c.p(0.816, 0.625), c.p(0.964, 0.625), c.p(0.976, 0.71)], hgrad(wh_p, wh_s));
            // Tangga zig-zag putih di dinding dasar
            let mut zig = PathBuilder::stroke(px(2.4));
            zig.move_to(c.p(0.792, 0.835));
            zig.line_to(c.p(0.875, 0.775));
            zig.line_to(c.p(0.820, 0.740));
            zig.line_to(c.p(0.905, 0.695));
            if let Ok(path) = zig.build() {
                w.paint_path(path, wh_p);
            }
            // Istana Merah di bagian tengah atas
            poly(w, &[c.p(0.846, 0.640), c.p(0.854, 0.538), c.p(0.934, 0.538), c.p(0.942, 0.640)], vgrad(rd_p, Hsla { l: (rd_p.l * 0.78).clamp(0.1, 0.8), ..rd_p }));
            // Lis merah gelap di puncak dinding putih & atap emas berkilau di atas Istana Merah
            w.paint_quad(fill(Bounds::new(c.p(0.816, 0.622), size(px(bw * 0.148), px(3.0))), rd_p));
            w.paint_quad(fill(Bounds::new(c.p(0.852, 0.534), size(px(bw * 0.084), px(3.5))), gold));
            for gx in [0.874f32, 0.902, 0.924] {
                c.pagoda_roof(w, gx, 0.536, 0.032, 0.024, gold);
            }
            c.glow(w, c.p(0.896, 0.515), m * 0.055, hsla(0.12, 0.95, 0.72, if dark { 0.22 } else { 0.16 } * k));
            // Deretan jendela gelap rapat khas Tibet (Istana Putih & Merah)
            for row in 0..3 {
                let wy = 0.642 + row as f32 * 0.026;
                for col in 0..8 {
                    w.paint_quad(fill(Bounds::new(c.p(0.820 + col as f32 * 0.0175, wy), size(px(3.2), px(4.4))), win_d));
                }
            }
            for row in 0..3 {
                let wy = 0.556 + row as f32 * 0.024;
                for col in 0..5 {
                    w.paint_quad(fill(Bounds::new(c.p(0.860 + col as f32 * 0.015, wy), size(px(3.0), px(4.2))), win_d));
                }
            }
            // Tiang doa kayu Tibet berakar di bukit kiri menambat 2 untaian bendera doa 5 warna
            let pole_c = hsla(0.07, 0.36, if dark { 0.32 } else { 0.34 }, if dark { 0.80 } else { 0.34 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.213, 0.052), size(px(3.2), px(bh * 0.84))), pole_c));
            dot(w, c.p(0.2145, 0.050), 3.0, gold);
            let flags = [
                hsla(0.58, 0.82, if dark { 0.58 } else { 0.48 }, 0.65 * k),
                hsla(0.0, 0.0, if dark { 0.92 } else { 0.88 }, 0.62 * k),
                hsla(0.0, 0.84, if dark { 0.56 } else { 0.48 }, 0.65 * k),
                hsla(0.36, 0.72, if dark { 0.48 } else { 0.40 }, 0.65 * k),
                hsla(0.13, 0.92, if dark { 0.62 } else { 0.50 }, 0.65 * k),
            ];
            c.bunting(w, 0.0, 0.214, 0.062, 0.042, 9, &flags);
            c.bunting(w, 0.0, 0.214, 0.132, 0.034, 8, &flags);
            // 3 burung gunung tinggi melintas mulus
            c.birds_flock(w, 3, 0.18, 0.013, 1.0, 5.8, hsla(0.58, 0.25, if dark { 0.88 } else { 0.28 }, 0.48 * k), 1315);
        }

        Scene::GoldenGate => {
            // Langit senja oranye-kabut San Francisco + 2 menara Art Deco International Orange + kabel parabolik + kabut teluk
            c.sky(w, hsla(0.60, 0.40, if dark { 0.24 } else { 0.60 }, 0.22 * k * lm), 0.52);
            c.ground(w, hsla(0.06, 0.80, if dark { 0.36 } else { 0.66 }, 0.22 * k * lm), 0.48);
            c.sun_orb(w, 0.15, 0.24, m * 0.044, hsla(0.08, 0.92, if dark { 0.68 } else { 0.62 }, if dark { 0.50 } else { 0.34 } * k));
            // Air Teluk San Francisco berkilau lembut
            let bay = hsla(0.58, 0.42, if dark { 0.18 } else { 0.46 }, if dark { 0.48 } else { 0.17 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.85), size(px(bw), px(bh * 0.15))), vgrad(bay, clear(bay))));
            c.water_shimmer(w, 0.15, 0.865, 0.98, 0.08, 7, hsla(0.08, 0.86, 0.72, 0.34 * k), 1401);
            c.water_shimmer(w, 0.87, 0.865, 0.98, 0.065, 6, hsla(0.08, 0.80, 0.68, 0.26 * k), 1409);
            // Dek jembatan horizontal tipis di ketinggian 0.785
            let orange = hsla(0.025, 0.78, if dark { 0.48 } else { 0.44 }, if dark { 0.80 } else { 0.26 } * k);
            let orange_d = hsla(0.02, 0.72, if dark { 0.30 } else { 0.32 }, if dark { 0.82 } else { 0.24 } * k);
            let cable_c = Hsla { a: orange.a * 0.85, ..orange };
            let deck_y = 0.788;
            w.paint_quad(fill(Bounds::new(c.p(0.0, deck_y), size(px(bw), px(bh * 0.015))), vgrad(orange, orange_d)));
            // Kabel suspensi utama melengkung parabolik + deretan kabel vertikal rapat dalam 1 PathBuilder::stroke
            let t1 = 0.125;
            let t2 = 0.875;
            let top_y = 0.355;
            let mut cables = PathBuilder::stroke(px(2.4));
            // bentang kiri (0..t1)
            cables.move_to(c.p(0.0, deck_y));
            cables.curve_to(c.p(t1, top_y), c.p(t1 * 0.55, deck_y - 0.05));
            // bentang tengah parabolik anggun (melengkung turun rendah di atas dek agar area teks tengah tenang!)
            cables.move_to(c.p(t1, top_y));
            cables.curve_to(c.p(t2, top_y), c.p(0.5, deck_y + 0.16));
            // bentang kanan (t2..1)
            cables.move_to(c.p(t2, top_y));
            cables.curve_to(c.p(1.0, deck_y), c.p(t2 + (1.0 - t2) * 0.45, deck_y - 0.05));
            if let Ok(path) = cables.build() {
                w.paint_path(path, cable_c);
            }
            // Deretan kabel vertikal tipis rapat di seluruh bentang (sangat halus di tengah agar tidak mengganggu teks)
            let mut susp = PathBuilder::stroke(px(0.9));
            let n_susp = 44;
            for i in 1..n_susp {
                let fx = i as f32 / n_susp as f32;
                let cy = if fx < t1 {
                    let u = fx / t1;
                    let omt = 1.0 - u;
                    omt * omt * deck_y + 2.0 * omt * u * (deck_y - 0.05) + u * u * top_y
                } else if fx <= t2 {
                    let u = (fx - t1) / (t2 - t1);
                    let omt = 1.0 - u;
                    omt * omt * top_y + 2.0 * omt * u * (deck_y + 0.16) + u * u * top_y
                } else {
                    let u = (fx - t2) / (1.0 - t2);
                    let omt = 1.0 - u;
                    omt * omt * top_y + 2.0 * omt * u * (deck_y - 0.05) + u * u * deck_y
                };
                if cy < deck_y - 0.012 {
                    susp.move_to(c.p(fx, cy));
                    susp.line_to(c.p(fx, deck_y));
                }
            }
            if let Ok(path) = susp.build() {
                w.paint_path(path, Hsla { a: orange.a * 0.42, ..orange });
            }
            // 2 Menara raksasa Art Deco di tepi kiri & kanan (2 kaki bertangga + 3 palang horizontal + pangkalan beton)
            let pier = hsla(0.08, 0.12, if dark { 0.34 } else { 0.42 }, if dark { 0.72 } else { 0.22 } * k);
            for tx in [t1, t2] {
                // pangkalan beton di air
                w.paint_quad(fill(Bounds::new(c.p(tx - 0.042, 0.855), size(px(bw * 0.084), px(bh * 0.042))), pier));
                // 2 kaki baja Art Deco bertangga
                for side in [-1.0f32, 1.0] {
                    let lx = tx + side * 0.022;
                    poly(w, &[c.p(lx - 0.006, top_y), c.p(lx + 0.006, top_y), c.p(lx + 0.011, 0.86), c.p(lx - 0.011, 0.86)], hgrad(orange, orange_d));
                }
                // 3 palang horizontal bertingkat di atas dek + 1 palang bawah dek
                for (py, ph) in [(0.42f32, 0.022f32), (0.54, 0.024), (0.66, 0.026), (0.818, 0.020)] {
                    w.paint_quad(fill(Bounds::new(c.p(tx - 0.024, py), size(px(bw * 0.048), px(bh * ph))), vgrad(orange, orange_d)));
                }
                // suar merah kecil berkedip lembut tepat di puncak kedua kaki menara
                let bk = 0.45 + 0.55 * ((secs * 1.6 + tx * 8.0).sin() * 0.5 + 0.5);
                let beacon = hsla(0.0, 0.96, 0.64, 0.72 * bk * k);
                for side in [-1.0f32, 1.0] {
                    let bx = tx + side * 0.022;
                    c.glow(w, c.p(bx, top_y - 0.003), 9.0, beacon);
                    dot(w, c.p(bx, top_y - 0.003), 2.0, beacon);
                }
            }
            // Lampu mobil hangat & merah melintas halus di sepanjang dek jembatan
            let head_c = hsla(0.12, 0.92, 0.84, 0.75 * k);
            let tail_c = hsla(0.0, 0.94, 0.58, 0.72 * k);
            for i in 0..4u32 {
                let hx = c.wrap_x(rnd(i, 1430), 0.042 + rnd(i, 1431) * 0.014, 0.04);
                let hy = deck_y - 0.003;
                c.glow(w, c.p(hx, hy), 6.0, Hsla { a: 0.28 * k, ..head_c });
                dot(w, c.p(hx, hy), 1.6, head_c);
                let rx = c.wrap_x(rnd(i, 1432), -(0.038 + rnd(i, 1433) * 0.014), 0.04);
                c.glow(w, c.p(rx, hy), 5.5, Hsla { a: 0.26 * k, ..tail_c });
                dot(w, c.p(rx, hy), 1.5, tail_c);
            }
            // Perahu layar meluncur tenang di teluk & kawanan camar teluk
            let sail_x = c.wrap_x(0.32, 0.0085, 0.08);
            c.sailboat(
                w,
                sail_x,
                0.915,
                8.5,
                1.0,
                hsla(0.04, 0.42, if dark { 0.24 } else { 0.30 }, 0.70 * k),
                hsla(0.10, 0.32, if dark { 0.90 } else { 0.96 }, 0.62 * k),
                0.6,
            );
            c.birds_flock(w, 4, 0.16, 0.015, 1.0, 5.8, hsla(0.08, 0.18, if dark { 0.88 } else { 0.32 }, 0.46 * k), 1415);
            // 2 lapis kabut teluk putih melayang rendah melewati dasar menara
            c.mist_band(w, 0.76, 0.013, 0.072, 0.16, hsla(0.08, 0.24, if dark { 0.86 } else { 0.98 }, if dark { 0.18 } else { 0.22 } * k), 0.5);
            c.mist_band(w, 0.83, 0.011, 0.078, -0.14, hsla(0.56, 0.16, if dark { 0.84 } else { 0.96 }, if dark { 0.16 } else { 0.20 } * k), 2.2);
        }

        Scene::SagradaFamilia => {
            // Langit senja hangat Barcelona emas-lavender + 4 menara Gaudí kiri & kanan + cahaya kaca patri
            c.sky(w, hsla(0.76, 0.46, if dark { 0.24 } else { 0.60 }, 0.22 * k * lm), 0.54);
            c.ground(w, hsla(0.09, 0.72, if dark { 0.34 } else { 0.68 }, 0.22 * k * lm), 0.44);
            c.stars(w, 28, 0.30, if dark { 0.46 } else { 0.20 }, 1501);
            c.cloud_drift(w, 0.46, 0.13, 0.0036, bw * 0.085, bh * 0.025, hsla(0.06, 0.62, if dark { 0.72 } else { 0.82 }, if dark { 0.18 } else { 0.18 } * k));
            // Pancaran cahaya kaca patri warna-warni lembut (merah, biru, hijau, emas) dari tepi kiri & kanan
            let stained = [
                (0.02f32, 0.0f32),
                (0.08, 0.58),
                (0.78, 0.38),
                (0.86, 0.12),
            ];
            for (i, (x0, hue)) in stained.into_iter().enumerate() {
                let sw = 0.015 * (secs * 0.25 + i as f32).sin();
                let rc = hsla(hue, 0.86, if dark { 0.62 } else { 0.56 }, if dark { 0.075 } else { 0.055 } * k);
                let dir = if x0 < 0.5 { 0.14 } else { -0.14 };
                poly(w, &[c.p(x0 + sw, 0.0), c.p(x0 + 0.07 + sw, 0.0), c.p(x0 + dir + 0.09, 0.76), c.p(x0 + dir, 0.76)], agrad(if dir > 0.0 { 160.0 } else { 200.0 }, rc, clear(rc)));
            }
            // 4 menara tinggi organik meruncing khas Gaudí di kiri & kanan
            let stone = hsla(0.08, 0.34, if dark { 0.44 } else { 0.44 }, if dark { 0.76 } else { 0.22 } * k);
            let hi = hsla(0.10, 0.54, if dark { 0.68 } else { 0.58 }, if dark { 0.72 } else { 0.22 } * k);
            let slit = hsla(0.06, 0.28, if dark { 0.14 } else { 0.22 }, if dark { 0.78 } else { 0.24 } * k);
            let m_gold = hsla(0.12, 0.92, if dark { 0.68 } else { 0.52 }, if dark { 0.82 } else { 0.36 } * k);
            let m_ruby = hsla(0.98, 0.82, if dark { 0.60 } else { 0.48 }, if dark { 0.80 } else { 0.34 } * k);
            // fasad gotik-organik dasar kiri & kanan
            w.paint_quad(fill(Bounds::new(c.p(0.01, 0.83), size(px(bw * 0.19), px(bh * 0.17))), hgrad(hi, stone)));
            w.paint_quad(fill(Bounds::new(c.p(0.80, 0.83), size(px(bw * 0.19), px(bh * 0.17))), hgrad(stone, hi)));
            // lengkungan pintu fasad
            for ax in [0.105f32, 0.895] {
                poly(w, &[c.p(ax - 0.032, 0.98), c.p(ax - 0.022, 0.88), c.p(ax, 0.842), c.p(ax + 0.022, 0.88), c.p(ax + 0.032, 0.98)], slit);
            }
            paint_gaudi_tower(c, w, 0.065, 0.96, 0.052, 0.48, stone, hi, slit, m_ruby, false);
            paint_gaudi_tower(c, w, 0.145, 0.96, 0.056, 0.56, stone, hi, slit, m_gold, true);
            paint_gaudi_tower(c, w, 0.855, 0.96, 0.058, 0.58, stone, hi, slit, m_gold, true);
            paint_gaudi_tower(c, w, 0.938, 0.96, 0.050, 0.46, stone, hi, slit, m_ruby, false);
            // 4 burung merpati melayang mulus di langit atas
            let dove = hsla(0.10, 0.24, if dark { 0.90 } else { 0.34 }, 0.52 * k);
            c.birds_flock(w, 4, 0.16, 0.013, 1.0, 6.2, dove, 1515);
        }

        Scene::ForbiddenCity => {
            // Langit senja kekaisaran Tiongkok merah-emas + gerbang vermilion & atap emas ganda + pagar marmer + 2 lampion
            c.sky(w, hsla(0.98, 0.56, if dark { 0.24 } else { 0.62 }, 0.24 * k * lm), 0.54);
            c.ground(w, hsla(0.10, 0.78, if dark { 0.36 } else { 0.66 }, 0.22 * k * lm), 0.44);
            // Awan emas kekaisaran melintas mulus di langit atas
            let g_cloud = hsla(0.11, 0.84, if dark { 0.72 } else { 0.54 }, if dark { 0.24 } else { 0.18 } * k);
            c.cloud_drift(w, 0.34, 0.13, 0.0036, bw * 0.078, bh * 0.020, g_cloud);
            c.cloud_drift(w, 0.66, 0.16, 0.0030, bw * 0.072, bh * 0.018, g_cloud);
            // Warna kekaisaran: merah vermilion, genteng kuning-emas, marmer putih, balok hijau-biru
            let verm = hsla(0.01, 0.72, if dark { 0.36 } else { 0.40 }, if dark { 0.80 } else { 0.23 } * k);
            let verm_d = hsla(0.0, 0.64, if dark { 0.22 } else { 0.28 }, if dark { 0.82 } else { 0.23 } * k);
            let gold_rf = hsla(0.12, 0.88, if dark { 0.58 } else { 0.48 }, if dark { 0.82 } else { 0.26 } * k);
            let marb = hsla(0.10, 0.18, if dark { 0.86 } else { 0.60 }, if dark { 0.68 } else { 0.22 } * k);
            let teal = hsla(0.49, 0.48, if dark { 0.32 } else { 0.38 }, if dark { 0.72 } else { 0.22 } * k);
            let gate_dk = hsla(0.0, 0.35, if dark { 0.09 } else { 0.18 }, if dark { 0.84 } else { 0.24 } * k);
            // Dinding gerbang kekaisaran kanan bawah dengan 3 pintu lengkung + atap genteng kuning-emas ganda
            w.paint_quad(fill(Bounds::new(c.p(0.765, 0.76), size(px(bw * 0.235), px(bh * 0.18))), hgrad(verm, verm_d)));
            for g in 0..3 {
                let gx = 0.812 + g as f32 * 0.068;
                let gw = if g == 1 { 0.020 } else { 0.015 };
                let gh = if g == 1 { 0.072 } else { 0.058 };
                ellipse(w, c.p(gx, 0.94 - gh), bw * gw, bh * 0.022, gate_dk);
                w.paint_quad(fill(Bounds::new(c.p(gx - gw, 0.94 - gh), size(px(bw * gw * 2.0), px(bh * gh))), gate_dk));
            }
            // Paviliun atas gerbang kanan dengan balok dougong hijau-biru + atap ganda kuning-emas
            w.paint_quad(fill(Bounds::new(c.p(0.81, 0.695), size(px(bw * 0.145), px(bh * 0.065))), verm));
            w.paint_quad(fill(Bounds::new(c.p(0.805, 0.692), size(px(bw * 0.155), px(bh * 0.012))), teal));
            c.pagoda_roof(w, 0.882, 0.692, 0.215, 0.054, gold_rf);
            c.pagoda_roof(w, 0.882, 0.635, 0.158, 0.052, gold_rf);
            // Paviliun sudut kekaisaran di kiri bawah
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.79), size(px(bw * 0.19), px(bh * 0.15))), hgrad(verm_d, verm)));
            ellipse(w, c.p(0.085, 0.885), bw * 0.018, bh * 0.022, gate_dk);
            w.paint_quad(fill(Bounds::new(c.p(0.067, 0.885), size(px(bw * 0.036), px(bh * 0.055))), gate_dk));
            w.paint_quad(fill(Bounds::new(c.p(0.025, 0.74), size(px(bw * 0.125), px(bh * 0.052))), verm));
            w.paint_quad(fill(Bounds::new(c.p(0.020, 0.738), size(px(bw * 0.135), px(bh * 0.010))), teal));
            c.pagoda_roof(w, 0.088, 0.738, 0.180, 0.048, gold_rf);
            c.pagoda_roof(w, 0.088, 0.688, 0.128, 0.044, gold_rf);
            // Pagar marmer putih bertiang ukir & jembatan lengkung kecil Sungai Air Emas di sudut bawah
            let river = hsla(0.56, 0.34, if dark { 0.18 } else { 0.48 }, if dark { 0.44 } else { 0.16 } * k);
            w.paint_quad(fill(Bounds::new(c.p(0.0, 0.94), size(px(bw), px(bh * 0.06))), vgrad(river, clear(river))));
            // Jembatan lengkung marmer putih kiri & kanan
            for bx in [0.165f32, 0.825] {
                arc_stroke(w, c.p(bx, 0.975), bw * 0.055, bh * 0.042, PI, TAU, 0.0, 4.2, marb);
                arc_stroke(w, c.p(bx, 0.962), bw * 0.055, bh * 0.042, PI * 1.06, TAU * 0.97, 0.0, 1.5, marb);
            }
            // Deretan tiang pagar marmer ukir di tepi kiri & kanan
            let mut bal = PathBuilder::stroke(px(1.6));
            for (x0, x1) in [(0.01f32, 0.21f32), (0.77, 0.99)] {
                bal.move_to(c.p(x0, 0.932));
                bal.line_to(c.p(x1, 0.932));
                let n = 8;
                for i in 0..=n {
                    let px_b = x0 + (x1 - x0) * i as f32 / n as f32;
                    bal.move_to(c.p(px_b, 0.922));
                    bal.line_to(c.p(px_b, 0.944));
                }
            }
            if let Ok(path) = bal.build() {
                w.paint_path(path, marb);
            }
            c.water_shimmer(w, 0.88, 0.948, 0.992, 0.075, 4, hsla(0.11, 0.88, 0.74, 0.34 * k), 1601);
            // 2 lampion merah kekaisaran bergoyang lembut di sudut kiri atas & kanan atas
            let l_body = hsla(0.0, 0.86, if dark { 0.48 } else { 0.46 }, if dark { 0.82 } else { 0.56 } * k);
            let l_glow = hsla(0.11, 0.96, 0.68, if dark { 0.48 } else { 0.30 } * k);
            c.lantern(w, 0.09, 0.20, m * 0.036, l_body, l_glow, 0.4);
            c.lantern(w, 0.91, 0.19, m * 0.036, l_body, l_glow, 2.2);
            c.birds_flock(w, 3, 0.18, 0.012, 1.0, 6.8, hsla(0.11, 0.45, if dark { 0.92 } else { 0.36 }, 0.50 * k), 1615);
            c.rising(w, 16, 0.014, 0.020, 0.9, 1.4, hsla(0.12, 0.94, 0.76, 0.42 * k), 1625);
        }

        _ => return false,
    }
    true
}
