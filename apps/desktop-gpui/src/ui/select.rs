//! Select — port @zandor/ui Select (base-ui): pemicu .z-select + popup daftar opsi dengan centang pada nilai terpilih.
use super::menu::{entry, menu_popup};
use super::{icon, ControlSize, IconSize};
use crate::theme::{rem, Theme, BUTTON};
use gpui::{div, prelude::*, Anchor, App, ElementId, IntoElement, SharedString, Window};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    items: Vec<(SharedString, SharedString)>,
    value: SharedString,
    size: ControlSize,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(SharedString, &mut Window, &mut App)>>,
    /// Ikon per nilai opsi (dipakai di pemicu dan daftar).
    icons: Option<Rc<dyn Fn(&str) -> gpui::AnyElement>>,
    /// Pil ringan selebar label (port `.composer__mode`): bulat penuh, border soft, transparan.
    pill: bool,
    /// Ikon tetap di depan label pemicu (prop `icon` Select React).
    lead: Option<&'static str>,
    /// Warna opsional untuk ikon depan (`None` = `fg_muted`).
    lead_color: Option<gpui::Hsla>,
    /// Deskripsi per nilai opsi (item Select React dengan `description`).
    descs: Option<Rc<dyn Fn(&str) -> Option<SharedString>>>,
    tags: Option<Rc<dyn Fn(&str) -> Option<SharedString>>>,
    /// Popup dibuka ke atas (pemicu di dekat tepi bawah, mis. composer).
    up: bool,
    /// Menyatu dengan elemen di kirinya: sudut kiri atas/bawah lurus (hover tidak membulat di sisi sambungan).
    flat_left: bool,
    /// Hanya ikon depan (label + chevron disembunyikan) — untuk ruang sempit; wajib ada `lead_icon`.
    icon_only: bool,
    /// Samakan tinggi pemicu dengan `TextInput` (`input_height_rem()`), cocok untuk form yang sejajar input teks.
    match_input: bool,
}

/// `items`: (nilai, label).
pub fn select(id: impl Into<ElementId>, items: Vec<(SharedString, SharedString)>, value: impl Into<SharedString>) -> Select {
    Select { id: id.into(), items, value: value.into(), size: ControlSize::Md, disabled: false, on_change: None, icons: None, pill: false, lead: None, lead_color: None, descs: None, tags: None, up: false, flat_left: false, icon_only: false, match_input: false }
}

impl Select {
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = s;
        self
    }
    /// Samakan tinggi dengan `TextInput` default (`ControlSize::Md`, 36px) agar sejajar di dalam form.
    pub fn match_input(mut self) -> Self {
        self.size = ControlSize::Md;
        self.match_input = true;
        self
    }
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
    pub fn icons(mut self, f: impl Fn(&str) -> gpui::AnyElement + 'static) -> Self {
        self.icons = Some(Rc::new(f));
        self
    }
    pub fn pill(mut self, v: bool) -> Self {
        self.pill = v;
        self
    }
    /// Badge kecil di samping label item (mis. "Bawaan").
    pub fn tags(mut self, f: impl Fn(&str) -> Option<SharedString> + 'static) -> Self {
        self.tags = Some(Rc::new(f));
        self
    }
    pub fn descriptions(mut self, f: impl Fn(&str) -> Option<SharedString> + 'static) -> Self {
        self.descs = Some(Rc::new(f));
        self
    }
    pub fn flat_left(mut self, v: bool) -> Self {
        self.flat_left = v;
        self
    }
    pub fn up(mut self, v: bool) -> Self {
        self.up = v;
        self
    }
    pub fn icon_only(mut self, v: bool) -> Self {
        self.icon_only = v && self.lead.is_some();
        self
    }
    pub fn lead_icon(mut self, name: &'static str) -> Self {
        self.lead = Some(name);
        self
    }
    pub fn lead_color(mut self, color: Option<gpui::Hsla>) -> Self {
        self.lead_color = color;
        self
    }
    pub fn on_change(mut self, f: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let open = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let is_open = *open.read(cx);
        let label = self.items.iter().find(|(v, _)| *v == self.value).map(|(_, l)| l.clone()).unwrap_or_else(|| self.value.clone());
        let o2 = open.clone();
        let mut el = div()
            .relative()
            .child(
                div()
                    .id(self.id.clone())
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .h(t.rem(if self.match_input && !self.pill { self.size.input_height_rem() } else { self.size.height_rem() }))
                    // v2 (gaya OpenBot): latar transparan, border kontrol bersih, lebar minimum seragam agar kolom kontrol rata.
                    .when(!self.pill, |d| d.min_w(t.rem(rem::SPACE[7] * 3.75)).pl(t.space(3)).pr(t.space(2)).border_color(t.control_border()).rounded(t.rem(rem::RADIUS_MD)).bg(if is_open { t.colors.hover } else { gpui::transparent_black() }))
                    .when(self.pill, |d| d.flex_none().gap(t.space(1)).px(t.space(2)).border_color(t.colors.border_soft).rounded_full().when(is_open, |d| d.bg(t.colors.hover)))
                    // Obsidian Pro: pemicu Select = pelat timbul dengan sorot atas (kecuali menyambung ke pil lain).
                    .when(!self.flat_left, |d| {
                        let (bg, sh) = t.raised_plate();
                        d.when(!is_open, |d| d.bg(bg)).shadow(sh)
                    })
                    .when(self.flat_left, |d| d.rounded_tl_none().rounded_bl_none().rounded_tr_full().rounded_br_full().border_color(gpui::transparent_black()))
                    .border_1()
                    .text_size(t.rem(t.ty(crate::theme::BUTTON).size))
                    .when(self.disabled, |d| d.opacity(0.5).cursor_not_allowed())
                    .when(!self.disabled, |d| {
                        d.cursor_pointer().hover(|s| s.bg(t.colors.hover)).on_click(move |_, _, cx| {
                            o2.update(cx, |v, cx| {
                                *v = !*v;
                                cx.notify();
                            })
                        })
                    })
                    .children(self.lead.map(|n| icon(n).size(IconSize::Sm).color(self.lead_color.unwrap_or(t.colors.fg_muted))))
                    .children(self.icons.as_ref().map(|f| f(&self.value)))
                    .when(!self.icon_only, |d| d.child(if self.pill { div().whitespace_nowrap().child(label) } else { div().flex_1().min_w_0().truncate().child(label) }))
                    .child(icon(if self.pill { "chevron_down" } else { "chevrons_up_down" }).size(IconSize::Sm).color(t.colors.fg_muted)),
            );
        if is_open {
            let entries = self
                .items
                .iter()
                .map(|(v, l)| {
                    let (v2, cb) = (v.clone(), self.on_change.clone());
                    let e = entry(l.clone(), move |w, cx| {
                        if let Some(f) = &cb {
                            f(v2.clone(), w, cx);
                        }
                    })
                    .checked(*v == self.value);
                    let e = match self.descs.as_ref().and_then(|f| f(v)) {
                        Some(d) => e.description(d),
                        None => e,
                    };
                    let e = match self.tags.as_ref().and_then(|f| f(v)) {
                        Some(s) => e.tag(s),
                        None => e,
                    };
                    match self.icons.clone() {
                        Some(f) => {
                            let v3 = v.clone();
                            e.lead(move || f(&v3))
                        }
                        None => e,
                    }
                })
                .collect();
            let o3 = open.clone();
            el = el.child(menu_popup(SharedString::from(format!("{:?}-pop", self.id)), &t, entries, if self.up { Anchor::BottomLeft } else { Anchor::TopLeft }, move |_, cx| {
                o3.update(cx, |v, cx| {
                    *v = false;
                    cx.notify();
                })
            }));
        }
        el
    }
}
