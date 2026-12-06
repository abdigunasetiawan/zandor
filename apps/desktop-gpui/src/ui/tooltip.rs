//! Tooltip — port .z-tooltip (latar accent, teks on-accent, small, radius md, shadow-2).
use crate::theme::{Theme, SMALL};
use gpui::{div, prelude::*, AnyView, App, Context, IntoElement, SharedString, Window};

pub struct TextTooltip {
    text: SharedString,
}

impl Render for TextTooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>();
        div()
            .px(t.space(2))
            .py(t.space(1))
            .rounded(t.rem(crate::theme::rem::RADIUS_MD))
            .bg(t.colors.accent)
            .text_color(t.colors.on_accent)
            .text_size(t.rem(t.ty(crate::theme::SMALL).size))
            .line_height(gpui::relative(t.ty(crate::theme::SMALL).lh))
            .shadow(t.shadow_2())
            .child(self.text.clone())
    }
}

pub fn text_tooltip(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| cx.new(|_| TextTooltip { text: text.clone() }).into()
}

/// Satu baris info tooltip: ikon (dari `assets/icons`) atau logo model, lalu nilai. Tanpa kolom label agar ringkas.
#[derive(Clone)]
pub struct InfoRow {
    pub icon: SharedString,
    /// Bila ada (provider, model): tampilkan logo model alih-alih ikon.
    pub logo: Option<(String, String)>,
    pub value: SharedString,
}

/// Tooltip kartu berisi judul + baris info (mis. rincian sesi di sidebar). Isi dihitung saat tooltip dibuka.
pub struct InfoTooltip {
    title: SharedString,
    rows: Vec<InfoRow>,
}

impl Render for InfoTooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let c = &t.colors;
        let small = t.ty(SMALL);
        let title_ty = t.ty(crate::theme::H4);
        let rows: Vec<_> = self
            .rows
            .iter()
            .enumerate()
            .map(|(n, r)| {
                let lead = match &r.logo {
                    Some((p, m)) => crate::shell::widgets::model_logo_sized(&t, cx, Some(p), Some(m), m, false, &format!("itl-{n}"), crate::theme::rem::ICON_SM),
                    None => crate::ui::icon::icon(r.icon.clone()).size(crate::ui::icon::IconSize::Sm).color(c.fg_muted).into_any_element(),
                };
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .text_size(t.rem(small.size))
                    .line_height(gpui::relative(small.lh))
                    .child(div().flex_none().child(lead))
                    .child(div().min_w_0().truncate().child(r.value.clone()))
            })
            .collect();
        div()
            .max_w(t.rem(16.))
            .flex()
            .flex_col()
            .gap(t.space(1))
            .px(t.space(3))
            .py(t.space(2))
            .rounded(t.rem(crate::theme::rem::RADIUS_MD))
            .bg(c.surface)
            .border_1()
            .border_color(c.border)
            .shadow(t.elev_popover())
            .text_color(c.fg)
            .child(
                div()
                    .truncate()
                    .text_size(t.rem(title_ty.size))
                    .font_weight(gpui::FontWeight(title_ty.weight))
                    .line_height(gpui::relative(title_ty.lh))
                    .child(self.title.clone()),
            )
            .children(rows)
    }
}

/// Tooltip info yang isinya dibangun saat ditampilkan (data selalu terkini).
pub fn info_tooltip(build: impl Fn(&mut App) -> (SharedString, Vec<InfoRow>) + 'static) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| {
        let (title, rows) = build(cx);
        cx.new(|_| InfoTooltip { title, rows }).into()
    }
}
