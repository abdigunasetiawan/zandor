//! Komponen grafik kecil tanpa dependensi tambahan: grafik area (berlapis/bertumpuk), batang tersegmentasi, dan peta
//! aktivitas (heatmap). Warna seri diberikan pemanggil (lihat `Theme::chart_series`); chrome (grid, label, latar) memakai
//! token monokrom. Hover per bucket memakai kolom transparan ber-tooltip di atas kanvas.
use super::tooltip::text_tooltip;
use crate::theme::{Theme, SMALL};
use gpui::{canvas, div, point, prelude::*, px, relative, App, Div, ElementId, Hsla, IntoElement, PathBuilder, SharedString, Window};
use std::rc::Rc;

/// Satu seri data; panjang `values` = jumlah bucket.
#[derive(Clone)]
pub struct ChartSeries {
    pub color: Hsla,
    pub values: Vec<f64>,
}

/// Pembulatan ke atas ke angka "rapi" (1, 2, 2.5, 5 × 10^n) untuk batas sumbu Y.
pub fn nice_max(v: f64) -> f64 {
    if !v.is_finite() || v <= 0. {
        return 1.;
    }
    let exp = 10f64.powf(v.log10().floor());
    let f = v / exp;
    let nf = if f <= 1. {
        1.
    } else if f <= 2. {
        2.
    } else if f <= 2.5 {
        2.5
    } else if f <= 5. {
        5.
    } else {
        10.
    };
    nf * exp
}

/// Titik kontrol kurva Hermite monotone (Fritsch–Carlson) untuk data berjarak seragam (jarak x = 1).
/// Hasil per ruas `k` (antara titik k dan k+1): nilai Y kontrol pertama (di x = k + 1/3) dan kedua (di x = k + 2/3).
/// Kurva tidak pernah melampaui rentang dua titik ujung ruasnya, sehingga tidak turun di bawah 0 atau di atas puncak.
pub fn monotone_controls(ys: &[f64]) -> Vec<(f64, f64)> {
    let n = ys.len();
    if n < 2 {
        return Vec::new();
    }
    let d: Vec<f64> = (0..n - 1).map(|k| ys[k + 1] - ys[k]).collect();
    let mut m = vec![0f64; n];
    m[0] = d[0];
    m[n - 1] = d[n - 2];
    for k in 1..n - 1 {
        m[k] = if d[k - 1] * d[k] <= 0. { 0. } else { (d[k - 1] + d[k]) / 2. };
    }
    for k in 0..n - 1 {
        if d[k] == 0. {
            m[k] = 0.;
            m[k + 1] = 0.;
            continue;
        }
        let (a, b) = (m[k] / d[k], m[k + 1] / d[k]);
        // Kemiringan berlawanan arah dengan ruas → datarkan agar tidak overshoot.
        if a < 0. {
            m[k] = 0.;
        }
        if b < 0. {
            m[k + 1] = 0.;
        }
        let (a, b) = (m[k] / d[k], m[k + 1] / d[k]);
        let s = a * a + b * b;
        if s > 9. {
            let tau = 3. / s.sqrt();
            m[k] = tau * a * d[k];
            m[k + 1] = tau * b * d[k];
        }
    }
    (0..n - 1).map(|k| (ys[k] + m[k] / 3., ys[k + 1] - m[k + 1] / 3.)).collect()
}

/// Grafik area: tiap seri digambar sebagai area berisi tipis + garis atas. `stacked` = seri ditumpuk (total = jumlah).
#[derive(IntoElement)]
pub struct AreaChart {
    id: ElementId,
    series: Vec<ChartSeries>,
    stacked: bool,
    x_labels: Vec<SharedString>,
    tooltips: Vec<SharedString>,
    y_format: Rc<dyn Fn(f64) -> String>,
    height_rem: f32,
}

pub fn area_chart(id: impl Into<ElementId>, series: Vec<ChartSeries>) -> AreaChart {
    AreaChart { id: id.into(), series, stacked: true, x_labels: Vec::new(), tooltips: Vec::new(), y_format: Rc::new(|v| format!("{v}")), height_rem: 12. }
}

impl AreaChart {
    pub fn stacked(mut self, v: bool) -> Self {
        self.stacked = v;
        self
    }
    /// Label sumbu X yang disebar rata dari kiri ke kanan (mis. awal, tengah, akhir).
    pub fn x_labels(mut self, labels: Vec<SharedString>) -> Self {
        self.x_labels = labels;
        self
    }
    /// Teks tooltip per bucket (indeks sama dengan `values`).
    pub fn tooltips(mut self, tips: Vec<SharedString>) -> Self {
        self.tooltips = tips;
        self
    }
    pub fn y_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.y_format = Rc::new(f);
        self
    }
    pub fn height_rem(mut self, h: f32) -> Self {
        self.height_rem = h;
        self
    }
}

impl RenderOnce for AreaChart {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let n = self.series.iter().map(|s| s.values.len()).max().unwrap_or(0);
        // Lapisan: (warna, batas bawah, batas atas) per bucket.
        let mut layers: Vec<(Hsla, Vec<f64>, Vec<f64>)> = Vec::new();
        let mut cum = vec![0f64; n];
        for s in &self.series {
            let bottom = if self.stacked { cum.clone() } else { vec![0.; n] };
            let top: Vec<f64> = (0..n).map(|i| bottom[i] + s.values.get(i).copied().unwrap_or(0.).max(0.)).collect();
            if self.stacked {
                cum = top.clone();
            }
            layers.push((s.color, bottom, top));
        }
        let peak = layers.iter().flat_map(|(_, _, top)| top.iter().copied()).fold(0f64, f64::max);
        let ymax = nice_max(peak);
        let grid = t.colors.border_soft;
        let base = t.colors.border;
        let axis_w = t.rem(3.5);
        let small = t.rem(t.ty(SMALL).size);

        let plot = canvas(
            |_, _, _| {},
            move |b, _, w, _| {
                let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
                let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
                let hline = |frac: f32, color: Hsla, w: &mut Window| {
                    let y = y0 + bh * frac;
                    let mut pb = PathBuilder::stroke(px(1.));
                    pb.move_to(point(px(x0), px(y)));
                    pb.line_to(point(px(x0 + bw), px(y)));
                    if let Ok(p) = pb.build() {
                        w.paint_path(p, color);
                    }
                };
                hline(0., grid, w);
                hline(0.5, grid, w);
                if n == 0 {
                    hline(1., base, w);
                    return;
                }
                let xs = |i: usize| x0 + bw * (i as f32 + 0.5) / n as f32;
                let ys = |v: f64| y0 + bh * (1. - (v / ymax) as f32).clamp(0., 1.);
                for (color, bottom, top) in &layers {
                    if top.iter().zip(bottom.iter()).all(|(a, b)| (a - b).abs() < f64::EPSILON) {
                        continue;
                    }
                    // Kurva monotone (Fritsch–Carlson): tidak melampaui data, isi area mengikuti kurva yang sama.
                    let tc = monotone_controls(top);
                    let bc = monotone_controls(bottom);
                    let pt = |x: f64, v: f64| point(px(x0 + bw * (x as f32 + 0.5) / n as f32), px(ys(v)));
                    let mut fill = PathBuilder::fill();
                    fill.move_to(point(px(xs(0)), px(ys(top[0]))));
                    for (k, (c1, c2)) in tc.iter().enumerate() {
                        fill.cubic_bezier_to(pt((k + 1) as f64, top[k + 1]), pt(k as f64 + 1. / 3., *c1), pt(k as f64 + 2. / 3., *c2));
                    }
                    fill.line_to(point(px(xs(n - 1)), px(ys(bottom[n - 1]))));
                    for k in (0..bc.len()).rev() {
                        let (c1, c2) = bc[k];
                        fill.cubic_bezier_to(pt(k as f64, bottom[k]), pt(k as f64 + 2. / 3., c2), pt(k as f64 + 1. / 3., c1));
                    }
                    fill.close();
                    if let Ok(p) = fill.build() {
                        w.paint_path(p, color.opacity(0.22));
                    }
                    let mut line = PathBuilder::stroke(px(1.5));
                    line.move_to(point(px(xs(0)), px(ys(top[0]))));
                    for (k, (c1, c2)) in tc.iter().enumerate() {
                        line.cubic_bezier_to(pt((k + 1) as f64, top[k + 1]), pt(k as f64 + 1. / 3., *c1), pt(k as f64 + 2. / 3., *c2));
                    }
                    if let Ok(p) = line.build() {
                        w.paint_path(p, *color);
                    }
                }
                hline(1., base, w);
            },
        )
        .absolute()
        .size_full();

        let hover_bg = t.colors.fg.opacity(0.06);
        let columns = (0..n).map(|i| {
            let tip = self.tooltips.get(i).cloned();
            div()
                .id(("chart-col", i))
                .flex_1()
                .h_full()
                .hover(move |s| s.bg(hover_bg))
                .when_some(tip, |d, tip| d.tooltip(text_tooltip(tip)))
        });
        let y_labels = [ymax, ymax / 2., 0.].map(|v| div().child((self.y_format)(v)));
        let x_count = self.x_labels.len();
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap(t.space(1))
            .w_full()
            .text_size(small)
            .text_color(t.colors.fg_subtle)
            .child(
                div()
                    .flex()
                    .h(t.rem(self.height_rem))
                    .child(div().flex_none().w(axis_w).pr(t.space(2)).h_full().flex().flex_col().justify_between().items_end().whitespace_nowrap().children(y_labels))
                    .child(div().relative().flex_1().min_w_0().h_full().child(plot).child(div().absolute().inset_0().flex().children(columns))),
            )
            .child(
                div().flex().pl(axis_w).justify_between().children(self.x_labels.into_iter().enumerate().map(move |(k, l)| {
                    let d = div().whitespace_nowrap().child(l);
                    if k == 0 || x_count < 2 {
                        d
                    } else {
                        d.text_right()
                    }
                })),
            )
    }
}

/// Batang tersegmentasi horizontal: `segs` = (nilai, warna); lebar tiap segmen proporsional terhadap total.
pub fn segment_bar(t: &Theme, segs: &[(f64, Hsla)]) -> Div {
    let total: f64 = segs.iter().map(|(v, _)| v.max(0.)).sum();
    let mut bar = div().flex().w_full().h(t.rem(0.5)).gap(t.rem(0.125)).rounded_full().overflow_hidden().bg(t.colors.hover);
    if total > 0. {
        for (v, color) in segs.iter().filter(|(v, _)| *v > 0.) {
            bar = bar.child(div().h_full().w(relative((*v / total) as f32)).bg(*color));
        }
    }
    bar
}

/// Satu sel peta aktivitas: tingkat intensitas 0..=4 dan teks tooltip.
#[derive(Clone)]
pub struct HeatCell {
    pub level: u8,
    pub tip: SharedString,
}

/// Warna sel menurut tingkat (0 = kosong memakai latar `hover`).
pub fn heat_color(t: &Theme, color: Hsla, level: u8) -> Hsla {
    match level {
        0 => t.colors.hover,
        1 => color.opacity(0.3),
        2 => color.opacity(0.5),
        3 => color.opacity(0.75),
        _ => color,
    }
}

/// Peta aktivitas: kolom = minggu, baris = hari (Senin..Minggu). `None` = sel di luar rentang (tidak digambar).
#[derive(IntoElement)]
pub struct Heatmap {
    id: ElementId,
    columns: Vec<[Option<HeatCell>; 7]>,
    month_labels: Vec<Option<SharedString>>,
    color: Hsla,
}

pub fn heatmap(id: impl Into<ElementId>, columns: Vec<[Option<HeatCell>; 7]>, color: Hsla) -> Heatmap {
    Heatmap { id: id.into(), columns, month_labels: Vec::new(), color }
}

impl Heatmap {
    /// Label di atas kolom (mis. nama bulan pada minggu pertama bulan itu).
    pub fn month_labels(mut self, labels: Vec<Option<SharedString>>) -> Self {
        self.month_labels = labels;
        self
    }
}

impl RenderOnce for Heatmap {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let cell = t.rem(0.75);
        let gap = t.rem(0.1875);
        let radius = t.rem(0.1875);
        let labels = div().flex().gap(gap).h(t.rem(1.)).children(
            (0..self.columns.len()).map(|k| div().flex_none().w(cell).whitespace_nowrap().children(self.month_labels.get(k).cloned().flatten())),
        );
        let grid = div().flex().gap(gap).children(self.columns.into_iter().enumerate().map(|(k, col)| {
            div().flex().flex_col().gap(gap).children(col.into_iter().enumerate().map(|(d, c)| {
                let base = div().flex_none().size(cell).rounded(radius);
                match c {
                    Some(c) => base.id(("heat", k * 7 + d)).bg(heat_color(&t, self.color, c.level)).tooltip(text_tooltip(c.tip)).into_any_element(),
                    None => base.into_any_element(),
                }
            }))
        }));
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap(t.space(1))
            .text_size(t.rem(t.ty(SMALL).size))
            .text_color(t.colors.fg_subtle)
            .child(labels)
            .child(grid)
    }
}

/// Legenda intensitas peta aktivitas ("Sedikit ▢▢▢▢▢ Banyak").
pub fn heat_legend(t: &Theme, color: Hsla, less: impl Into<SharedString>, more: impl Into<SharedString>) -> Div {
    let cell = t.rem(0.75);
    div()
        .flex()
        .items_center()
        .gap(t.rem(0.1875))
        .text_size(t.rem(t.ty(SMALL).size))
        .text_color(t.colors.fg_subtle)
        .child(div().mr(t.space(1)).child(less.into()))
        .children((0..=4u8).map(|l| div().size(cell).rounded(t.rem(0.1875)).bg(heat_color(t, color, l))))
        .child(div().ml(t.space(1)).child(more.into()))
}

#[cfg(test)]
mod tests {
    use super::{monotone_controls, nice_max};

    fn within(c: f64, a: f64, b: f64) -> bool {
        c >= a.min(b) - 1e-9 && c <= a.max(b) + 1e-9
    }

    #[test]
    fn chart_monotone_no_overshoot() {
        let ys = [0., 0., 10., 0.5, 0., 40., 41., 0.];
        let cs = monotone_controls(&ys);
        assert_eq!(cs.len(), ys.len() - 1);
        for (k, (c1, c2)) in cs.iter().enumerate() {
            // Kontrol di dalam rentang ruas → kurva Bézier tidak keluar dari [min, max] ruas.
            assert!(within(*c1, ys[k], ys[k + 1]) && within(*c2, ys[k], ys[k + 1]), "ruas {k}: {c1} {c2}");
        }
        // Data monoton naik → kontrol di dalam ruas (kurva tidak keluar dari [y_k, y_k+1]).
        let up = [0., 1., 5., 6., 20.];
        let cu = monotone_controls(&up);
        for (k, (c1, c2)) in cu.iter().enumerate() {
            assert!(up[k] <= *c1 && *c1 <= up[k + 1] && up[k] <= *c2 && *c2 <= up[k + 1]);
        }
    }

    #[test]
    fn chart_monotone_flat_and_short() {
        assert!(monotone_controls(&[]).is_empty());
        assert!(monotone_controls(&[3.]).is_empty());
        for (c1, c2) in monotone_controls(&[2., 2., 2.]) {
            assert_eq!((c1, c2), (2., 2.));
        }
    }

    #[test]
    fn nice_max_rounds_up() {
        assert_eq!(nice_max(0.), 1.);
        assert_eq!(nice_max(7.), 10.);
        assert_eq!(nice_max(1.3), 2.);
        assert_eq!(nice_max(240.), 250.);
        assert_eq!(nice_max(4100.), 5000.);
    }
}
