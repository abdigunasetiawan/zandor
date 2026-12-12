//! Molekul: Popup, MenuItem, Separator, Tabs, Field, Dialog — port molecules.css + atoms.css (.z-popup/.z-item).
use super::icon::{icon, IconSize};
use super::typo::TypeExt;
use crate::theme::{rem, Theme, BUTTON, H3, H4, LABEL};
use gpui::{
    deferred, div, prelude::*, AnimationExt, AnyElement, App, ClickEvent, Div, ElementId, FontWeight,
    IntoElement, SharedString, Window,
};

type Handler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Permukaan .z-popup (menu, select, popover).
pub fn popup(t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .min_w(t.space(7))
        .p(t.space(1))
        .border_1()
        .border_color(t.colors.border)
        .rounded(t.rem(rem::RADIUS_LG))
        .bg(gpui::Hsla { a: 1., ..t.colors.raised }) // popup selalu buram, juga di gaya Kaca
        .text_color(t.colors.fg)
        .shadow(t.elev_popover())
}

/// .z-separator
pub fn separator(t: &Theme) -> Div {
    div().h(gpui::px(1.)).my(t.space(1)).bg(t.colors.border)
}

// ---------- MenuItem (.z-item) ----------
#[derive(IntoElement)]
pub struct MenuItem {
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<&'static str>,
    lead: Option<AnyElement>,
    checked: bool,
    danger: bool,
    disabled: bool,
    highlighted: bool,
    shortcut: Option<SharedString>,
    tag: Option<SharedString>,
    submenu: bool,
    on_click: Option<Handler>,
}
pub fn menu_item(id: impl Into<ElementId>, label: impl Into<SharedString>) -> MenuItem {
    MenuItem {
        id: id.into(),
        label: label.into(),
        description: None,
        icon: None,
        lead: None,
        checked: false,
        danger: false,
        disabled: false,
        highlighted: false,
        shortcut: None,
        tag: None,
        submenu: false,
        on_click: None,
    }
}
impl MenuItem {
    /// Badge kecil di samping label (mis. "Bawaan").
    pub fn tag(mut self, s: impl Into<SharedString>) -> Self {
        self.tag = Some(s.into());
        self
    }
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }
    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }
    /// Elemen pembuka bebas (mis. ikon gambar aplikasi) menggantikan ikon nama.
    pub fn lead(mut self, el: AnyElement) -> Self {
        self.lead = Some(el);
        self
    }
    pub fn checked(mut self, v: bool) -> Self {
        self.checked = v;
        self
    }
    pub fn danger(mut self, v: bool) -> Self {
        self.danger = v;
        self
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }
    pub fn highlighted(mut self, v: bool) -> Self {
        self.highlighted = v;
        self
    }
    pub fn shortcut(mut self, s: impl Into<SharedString>) -> Self {
        self.shortcut = Some(s.into());
        self
    }
    /// Item yang membuka submenu: chevron kanan di ujung baris.
    pub fn submenu(mut self, v: bool) -> Self {
        self.submenu = v;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}
impl RenderOnce for MenuItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let c = &t.colors;
        let fg = if self.danger { c.danger } else { c.fg };
        let icon_fg = if self.danger { c.danger } else { c.fg_muted };
        let hover = c.hover;
        let described = self.description.is_some();
        let mut el = div()
            .id(self.id)
            .flex()
            .gap(t.space(2))
            .min_h(t.rem(rem::CONTROL_MD))
            .px(t.space(2))
            .rounded(t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]))
            // v2: teks menu = UI 14/400 (bukan bobot tombol), deskripsi SMALL abu; tanpa bobot 600 di menu.
            .text_size(t.rem(t.ty(crate::theme::P).size))
            .font_weight(FontWeight(t.ty(crate::theme::P).weight))
            .text_color(fg)
            .when(described, |d| d.items_start().py(t.space(2)))
            .when(!described, |d| d.items_center())
            .when(self.highlighted, |d| d.bg(hover));
        if let Some(l) = self.lead {
            el = el.child(l);
        } else if let Some(name) = self.icon {
            el = el.child(icon(name).color(icon_fg));
        }
        let label_el = div().flex().items_center().gap(t.space(2)).child(self.label).children(self.tag.map(|s| super::feedback::badge(s)));
        el = match self.description {
            Some(desc) => el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(gpui::px(2.))
                    .min_w_0()
                    .child(label_el)
                    .child(div().max_w(t.rem(rem::SPACE[7] * 6.)).text_size(t.rem(t.ty(crate::theme::SMALL).size)).text_color(c.fg_muted).child(desc)),
            ),
            None => el.child(label_el),
        };
        if let Some(s) = self.shortcut {
            el = el.child(div().ml_auto().child(super::feedback::kbd(s)));
        }
        if self.submenu {
            el = el.child(div().ml_auto().pl(t.space(4)).child(icon("chevron_right").size(IconSize::Sm).color(c.fg_muted)));
        }
        if self.checked {
            el = el.child(div().ml_auto().child(icon("check").size(IconSize::Sm).color(c.focus)));
        }
        if self.disabled {
            el.opacity(0.5)
        } else {
            el = el.hover(move |s| s.bg(hover));
            if let Some(f) = self.on_click {
                el = el.on_click(f);
            }
            el
        }
    }
}

// ---------- Tabs ----------
pub struct TabItem {
    pub value: SharedString,
    pub label: SharedString,
    pub icon: Option<&'static str>,
    pub disabled: bool,
}

#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    items: Vec<TabItem>,
    value: SharedString,
    vertical: bool,
    stretch: bool,
    nav: bool,
    compact: bool,
    leads: Option<Box<dyn Fn(&str) -> Option<AnyElement>>>,
    /// Elemen penutup di dalam tab tertentu (mis. panah pilihan metode pada tab Plan).
    trails: Vec<(SharedString, AnyElement)>,
    panel: Option<AnyElement>,
    on_change: Option<Box<dyn Fn(SharedString, &mut Window, &mut App) + 'static>>,
}
pub fn tabs(id: impl Into<ElementId>, items: Vec<TabItem>, value: impl Into<SharedString>) -> Tabs {
    Tabs { id: id.into(), items, value: value.into(), vertical: false, stretch: false, nav: false, compact: false, leads: None, trails: Vec::new(), panel: None, on_change: None }
}
impl Tabs {
    pub fn vertical(mut self, v: bool) -> Self {
        self.vertical = v;
        self
    }
    /// Tab membagi lebar sama rata (`.sidebar .z-tabs__tab { flex: 1 }`).
    pub fn stretch(mut self, v: bool) -> Self {
        self.stretch = v;
        self
    }
    /// Gaya navigasi (`.mpicker .z-tabs__list`): tanpa wadah segmen, garis kanan, tab aktif latar `active`.
    pub fn nav(mut self, v: bool) -> Self {
        self.nav = v;
        self
    }
    /// Ukuran ringkas untuk bilah alat (setinggi `CONTROL_SM`).
    pub fn compact(mut self, v: bool) -> Self {
        self.compact = v;
        self
    }
    /// Elemen pembuka per nilai tab (mis. logo provider) menggantikan ikon nama.
    pub fn leads(mut self, f: impl Fn(&str) -> Option<AnyElement> + 'static) -> Self {
        self.leads = Some(Box::new(f));
        self
    }
    /// Tambahkan elemen di ujung kanan tab bernilai `value` (klik elemen ini tidak ikut memilih tab).
    pub fn trailing(mut self, value: impl Into<SharedString>, el: impl IntoElement) -> Self {
        self.trails.push((value.into(), el.into_any_element()));
        self
    }
    /// Isi panel tab aktif.
    pub fn panel(mut self, el: impl IntoElement) -> Self {
        self.panel = Some(el.into_any_element());
        self
    }
    pub fn on_change(mut self, f: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }
}
impl RenderOnce for Tabs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let c = &t.colors;
        let on_change = self.on_change.map(std::rc::Rc::new);
        let mut list = div()
            .flex()
            .flex_none()
            .gap(if self.compact { t.space(1) * 0.5 } else { t.space(1) })
            .when(!self.nav, |d| {
                d.p(if self.compact { t.space(1) * 0.5 } else { t.space(1) })
                    .rounded(t.rem(if self.compact { rem::RADIUS_MD } else { rem::RADIUS_LG }))
                    .bg(c.segment)
                    // Obsidian Pro: track terukir ke dalam panel.
                    .border_1()
                    .border_color(if t.dark { gpui::Hsla { a: 0.06, ..gpui::white() } } else { gpui::Hsla { a: 0.08, ..gpui::black() } })
                    .shadow(t.track_shadow())
            })
            .when(self.nav, |d| d.gap(t.space(1) * 0.5).pr(t.space(2)).min_h_full().w_full().border_r_1().border_color(c.border_soft))
            .when(self.vertical, |d| d.flex_col());
        let tab_radius = if self.nav {
            t.rem(rem::RADIUS_MD)
        } else if self.compact {
            t.inner_radius(rem::RADIUS_MD, rem::SPACE[1] * 0.5)
        } else {
            t.inner_radius(rem::RADIUS_LG, rem::SPACE[1])
        };
        let mut trails = self.trails;
        for (i, it) in self.items.into_iter().enumerate() {
            let active = it.value == self.value;
            let trail = trails.iter().position(|(v, _)| *v == it.value).map(|k| trails.remove(k).1);
            let fg = c.fg;
            let mut tab = div()
                .id(("tab", i))
                .flex()
                .when(self.stretch, |d| d.flex_1())
                .when(!self.stretch, |d| d.flex_none())
                .items_center()
                .when(!self.vertical, |d| d.justify_center())
                .gap(if self.compact { t.space(1) } else { t.space(2) })
                .whitespace_nowrap()
                .when(!self.nav && !self.compact, |d| d.h(t.rem(rem::CONTROL_MD)).px(t.space(3)))
                .when(!self.nav && self.compact, |d| d.h(t.rem(rem::CONTROL_SM) - t.space(1)).px(t.space(2)))
                .when(self.nav, |d| d.h(t.rem(rem::CONTROL_SM)).px(t.space(2)).overflow_hidden())
                .rounded(tab_radius)
                .text_size(t.rem(t.ty(if self.compact { crate::theme::SMALL } else { crate::theme::BUTTON }).size))
                .font_weight(FontWeight(t.ty(crate::theme::BUTTON).weight))
                .text_color(if active { c.fg } else { c.fg_muted })
                .when(active && !self.nav, |d| {
                    let (g, sh) = t.tab_plate();
                    d.bg(g).shadow(sh)
                })
                .when(active && self.nav, |d| d.bg(c.active).font_weight(FontWeight::MEDIUM));
            if let Some(l) = self.leads.as_ref().and_then(|f| f(&it.value)) {
                tab = tab.child(l);
            } else if let Some(name) = it.icon {
                tab = tab.child(icon(name).size(IconSize::Sm).color(if active { c.fg } else { c.fg_muted }));
            }
            tab = tab.child(div().min_w_0().truncate().child(it.label));
            if let Some(el) = trail {
                // Klik di area penutup tidak memilih tab (penutup punya aksinya sendiri).
                tab = tab.pr(t.space(1) * 0.5).child(div().flex().items_center().ml(-(t.space(1) * 0.5)).on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(el));
            }
            if it.disabled {
                tab = tab.opacity(0.5).cursor_not_allowed();
            } else {
                let hover_bg = (!active && self.nav).then_some(c.hover);
                tab = tab.cursor_pointer().hover(move |s| {
                    let s = s.text_color(fg);
                    match hover_bg {
                        Some(bg) => s.bg(bg),
                        None => s,
                    }
                });
                if let Some(f) = on_change.clone() {
                    let v = it.value.clone();
                    tab = tab.on_click(move |_, w, cx| f(v.clone(), w, cx));
                }
            }
            list = list.child(tab);
        }
        div()
            .id(self.id)
            .flex()
            .gap(t.space(3))
            .when(self.nav, |d| d.min_h_full().w_full())
            .when(self.vertical, |d| d.flex_row())
            .when(!self.vertical, |d| d.flex_col())
            .child(list)
            .children(self.panel.map(|p| div().flex_1().min_w_0().child(p)))
    }
}

// ---------- Field ----------
/// Label + kontrol + deskripsi + galat (.z-field).
pub fn field(
    t: &Theme,
    label: impl Into<SharedString>,
    control: impl IntoElement,
    description: Option<SharedString>,
    error: Option<SharedString>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(t.space(1))
        .child(div().typo(t, LABEL).text_color(t.colors.fg).child(label.into()))
        .child(control)
        .children(description.map(|d| div().small(t).child(d)))
        .children(error.map(|e| div().small(t).text_color(t.colors.danger).child(e)))
}

// ---------- Dialog ----------
/// Dialog modal di tengah dengan backdrop (.z-backdrop + .z-dialog).
#[derive(IntoElement)]
pub struct Dialog {
    title: SharedString,
    description: Option<SharedString>,
    body: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    width_rem: f32,
    on_dismiss: Option<Handler>,
}
pub fn dialog(title: impl Into<SharedString>) -> Dialog {
    Dialog { title: title.into(), description: None, body: vec![], footer: vec![], width_rem: rem::SPACE[7] * 9., on_dismiss: None }
}
impl Dialog {
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }
    pub fn width_rem(mut self, w: f32) -> Self {
        self.width_rem = w;
        self
    }
    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.body.push(el.into_any_element());
        self
    }
    pub fn footer(mut self, el: impl IntoElement) -> Self {
        self.footer.push(el.into_any_element());
        self
    }
    pub fn on_dismiss(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Box::new(f));
        self
    }
}
impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let c = &t.colors;
        let vp = window.viewport_size();
        let mut backdrop = div()
            .id("z-backdrop")
            .absolute()
            .inset_0()
            .bg(c.backdrop)
            .occlude();
        if let Some(f) = self.on_dismiss {
            backdrop = backdrop.on_click(f);
        }
        let panel = div()
            .id("z-dialog")
            .occlude()
            .on_click(|_, _, cx| cx.stop_propagation())
            .flex()
            .flex_col()
            .gap(t.space(3))
            .w(t.rem(self.width_rem))
            .max_w(vp.width - t.space(6))
            .max_h(vp.height - t.space(6))
            .p(t.space(5))
            .border_1()
            .border_color(c.border)
            .rounded(t.rem(rem::RADIUS_XL))
            .bg(c.raised)
            .text_color(c.fg)
            .shadow(t.elev_modal())
            .child(div().typo(&t, crate::theme::H2).child(self.title))
            .children(self.description.map(|d| div().text_color(c.fg_muted).child(d)))
            .child(div().id("z-dialog-body").min_h_0().overflow_y_scroll().flex().flex_col().gap(t.space(3)).children(self.body))
            .when(!self.footer.is_empty(), |d| {
                d.child(div().flex().justify_end().gap(t.space(2)).mt(t.space(2)).children(self.footer))
            });
        // Dialog selalu menutupi jendela penuh, juga saat dibuat di dalam panel (mis. sidebar): `anchored` di (0,0)
        // melepaskannya dari kotak induk, ukuran = viewport.
        crate::ui::overlay_deferred(gpui::anchored().position(gpui::point(gpui::px(0.), gpui::px(0.))).anchor(gpui::Anchor::TopLeft).child(
            div()
                .relative()
                .w(vp.width)
                .h(vp.height)
                .flex()
                .items_center()
                .justify_center()
                .child(backdrop.with_animation(
                    "z-backdrop-anim",
                    gpui::Animation::new(crate::theme::dur_ms(crate::theme::DURATION_BASE_MS)),
                    |el, d| el.opacity(d),
                ))
                .child(panel.with_animation(
                    "z-dialog-anim",
                    gpui::Animation::new(crate::theme::dur_ms(crate::theme::DURATION_BASE_MS)).with_easing(gpui::ease_out_quint()),
                    |el, d| el.opacity(d),
                )),
        ))
        .with_priority(60)
    }
}
