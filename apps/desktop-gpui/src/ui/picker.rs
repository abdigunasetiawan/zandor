//! Picker: popup menu yang bisa dicari, berisi grup yang bisa dibuka/ditutup, dengan daftar tervirtualisasi
//! (`capped_list`) agar tetap ringan walau isinya ratusan item. Status (kolom cari, grup yang ditoggle, gulir) disimpan
//! pemilik lewat [`PickerState`]; popup sendiri stateless seperti `menu_popup`.
use super::menu::{Action, MenuEntry};
use super::molecules::{popup, separator};
use super::{icon, IconSize, ScrollDrag, TextInput};
use crate::theme::{rem, Theme};
use gpui::{anchored, div, prelude::*, AnyElement, Anchor, App, Entity, IntoElement, SharedString, UniformListScrollHandle, Window};
use std::collections::HashSet;
use std::rc::Rc;

/// Jumlah baris yang terlihat sebelum daftar menggulir.
const VISIBLE: usize = 10;

pub struct PickerState {
    pub query: Entity<TextInput>,
    /// Grup yang statusnya dibalik dari bawaannya (`open_default`).
    pub toggled: HashSet<SharedString>,
    pub scroll: UniformListScrollHandle,
    pub drag: ScrollDrag,
}

impl PickerState {
    pub fn new(query: Entity<TextInput>) -> Self {
        Self { query, toggled: HashSet::new(), scroll: UniformListScrollHandle::new(), drag: ScrollDrag::default() }
    }
    pub fn toggle(&mut self, key: SharedString) {
        if !self.toggled.remove(&key) {
            self.toggled.insert(key);
        }
    }
}

/// Satu grup. `label` kosong = tanpa kepala (item tampil langsung).
pub struct PickGroup {
    pub key: SharedString,
    pub label: SharedString,
    pub icon: Option<&'static str>,
    pub open_default: bool,
    pub items: Vec<MenuEntry>,
    /// Angka di kepala grup; `None` = jumlah item yang tampil (baris petunjuk/kosong ikut terhitung).
    pub count: Option<usize>,
}

impl PickGroup {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>, items: Vec<MenuEntry>) -> Self {
        Self { key: key.into(), label: label.into(), icon: None, open_default: true, items, count: None }
    }
    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }
    pub fn open(mut self, v: bool) -> Self {
        self.open_default = v;
        self
    }
}

enum Row {
    Head { key: SharedString, label: SharedString, icon: Option<&'static str>, count: usize, open: bool },
    Item(MenuEntry),
}

fn matches(e: &MenuEntry, q: &str) -> bool {
    match e {
        MenuEntry::Item { label, .. } => q.is_empty() || label.to_lowercase().contains(q),
        MenuEntry::Separator => q.is_empty(),
    }
}

/// Ratakan grup jadi baris sesuai kueri dan status buka/tutup. Saat mencari, semua grup yang cocok terbuka.
fn flatten(groups: Vec<PickGroup>, q: &str, toggled: &HashSet<SharedString>) -> Vec<Row> {
    let mut rows = Vec::new();
    for g in groups {
        let items: Vec<MenuEntry> = g.items.into_iter().filter(|e| matches(e, q)).collect();
        if items.iter().all(|e| matches!(e, MenuEntry::Separator)) {
            continue;
        }
        if g.label.is_empty() {
            rows.extend(items.into_iter().map(Row::Item));
            continue;
        }
        let open = !q.is_empty() || (g.open_default != toggled.contains(&g.key));
        let count = if q.is_empty() { g.count.unwrap_or(items.len()) } else { items.len() };
        rows.push(Row::Head { key: g.key, label: g.label, icon: g.icon, count, open });
        if open {
            rows.extend(items.into_iter().map(Row::Item));
        }
    }
    rows
}

/// Popup picker terbuka. `on_toggle` dipanggil saat kepala grup diklik; `on_close` setelah memilih atau klik di luar.
#[allow(clippy::too_many_arguments)]
pub fn picker_popup(
    id: impl Into<SharedString>,
    t: &Theme,
    st: &PickerState,
    query: &str,
    groups: Vec<PickGroup>,
    footer: Vec<MenuEntry>,
    empty: SharedString,
    on_toggle: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let id: SharedString = id.into();
    let on_close: Action = Rc::new(on_close);
    let on_toggle: Rc<dyn Fn(SharedString, &mut Window, &mut App)> = Rc::new(on_toggle);
    let q = query.trim().to_lowercase();
    let rows = Rc::new(flatten(groups, &q, &st.toggled));
    let row_h = t.rem(rem::CONTROL_MD);
    let list: AnyElement = if rows.is_empty() {
        div().px(t.space(2)).h(row_h).flex().items_center().text_color(t.colors.fg_muted).child(empty).into_any_element()
    } else {
        let (rows2, close, toggle, lid) = (rows.clone(), on_close.clone(), on_toggle.clone(), id.clone());
        super::capped_list(SharedString::from(format!("{id}-list")), rows.len(), row_h, VISIBLE, &st.scroll, &st.drag, move |range, _w, cx: &mut App| {
            let t = cx.global::<Theme>().clone();
            range.map(|ix| render_row(&t, &lid, ix, &rows2[ix], row_h, &close, &toggle)).collect::<Vec<_>>()
        })
        .into_any_element()
    };
    let mut body = popup(t)
        .w(t.rem(rem::SPACE[7] * 7.))
        .gap(t.space(1))
        .child(super::search_box(st.query.clone()).compact(true).bg(t.colors.hover))
        .child(list);
    let footer: Vec<MenuEntry> = footer.into_iter().filter(|e| matches!(e, MenuEntry::Item { .. })).collect();
    if !footer.is_empty() {
        body = body.child(separator(t));
        for (n, e) in footer.iter().enumerate() {
            body = body.child(render_row(t, &SharedString::from(format!("{id}-f")), n, &Row::Item(e.clone()), row_h, &on_close, &on_toggle));
        }
    }
    let close = on_close.clone();
    crate::ui::overlay_deferred(
        anchored().anchor(Anchor::BottomLeft).snap_to_window_with_margin(gpui::px(8.)).child(
            div().mb(t.space(1)).child(body.occlude().on_mouse_down_out(move |_, w, cx| close(w, cx))),
        ),
    )
    .with_priority(65)
    .into_any_element()
}

fn render_row(t: &Theme, id: &SharedString, ix: usize, row: &Row, h: gpui::Pixels, close: &Action, toggle: &Rc<dyn Fn(SharedString, &mut Window, &mut App)>) -> AnyElement {
    let c = &t.colors;
    let base = div()
        .id(SharedString::from(format!("{id}-{ix}")))
        .flex()
        .items_center()
        .gap(t.space(2))
        .h(h)
        .w_full()
        .overflow_hidden()
        .px(t.space(2))
        .rounded(t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]))
        .min_w_0();
    match row {
        Row::Head { key, label, icon: ic, count, open } => {
            let (key, toggle) = (key.clone(), toggle.clone());
            base.cursor_pointer()
                .text_color(c.fg_muted)
                .typo(t, crate::theme::LABEL)
                .hover(|s| s.text_color(c.fg))
                .on_click(move |_, w, cx| toggle(key.clone(), w, cx))
                .child(icon(if *open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm))
                .children(ic.map(|n| icon(n).size(IconSize::Sm)))
                .child(div().flex_1().min_w_0().truncate().child(label.clone()))
                .child(div().child(count.to_string()))
                .into_any_element()
        }
        Row::Item(MenuEntry::Item { label, icon: ic, description, tag, danger, disabled, checked, action, .. }) => {
            let fg = if *danger { c.danger } else { c.fg };
            let (close, action) = (close.clone(), action.clone());
            let el = base
                .text_size(t.rem(t.ty(crate::theme::P).size))
                .text_color(fg)
                .children(ic.map(|n| icon(n).size(IconSize::Sm).color(if *danger { c.danger } else { c.fg_muted })))
                .child(div().flex_shrink_0().max_w(gpui::relative(if description.is_some() { 0.6 } else { 0.9 })).truncate().child(label.clone()))
                .children(tag.clone().map(|s| super::badge(s)))
                .child(div().flex_1().min_w_0().truncate().text_size(t.rem(t.ty(crate::theme::SMALL).size)).text_color(c.fg_muted).children(description.clone()))
                .when(*checked, |d| d.child(icon("check").size(IconSize::Sm).color(c.focus)));
            if *disabled {
                el.opacity(0.5).into_any_element()
            } else {
                el.cursor_pointer()
                    .hover(|s| s.bg(c.hover))
                    .on_click(move |_, w, cx| {
                        close(w, cx);
                        action(w, cx);
                    })
                    .into_any_element()
            }
        }
        Row::Item(MenuEntry::Separator) => div().h(h).flex().items_center().child(div().w_full().h(gpui::px(1.)).bg(c.border)).into_any_element(),
    }
}

use super::TypeExt;

#[cfg(test)]
mod tests {
    use super::*;
    fn e(s: &str) -> MenuEntry {
        super::super::entry(s.to_string(), |_, _| {})
    }
    #[test]
    fn ratakan_cari_dan_lipat() {
        let g = || vec![PickGroup::new("a", "A", vec![e("main"), e("dev")]), PickGroup::new("b", "B", vec![e("fitur")]).open(false), PickGroup::new("", "", vec![e("lepas")])];
        let none = HashSet::new();
        assert_eq!(flatten(g(), "", &none).len(), 3 + 1 + 1);
        let mut t = HashSet::new();
        t.insert(SharedString::from("a"));
        t.insert(SharedString::from("b"));
        assert_eq!(flatten(g(), "", &t).len(), 1 + 2 + 1);
        // saat mencari: grup tanpa hasil disembunyikan, grup tertutup ikut terbuka
        assert_eq!(flatten(g(), "fit", &none).len(), 2);
        assert_eq!(flatten(g(), "zzz", &none).len(), 0);
    }
}
