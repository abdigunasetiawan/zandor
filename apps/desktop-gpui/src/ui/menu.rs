//! Menu popup (Menu/ContextMenu base-ui) — daftar entri .z-item di .z-popup, ditambatkan ke pemicu.
use super::molecules::{menu_item, popup, separator};
use crate::theme::{rem, Theme};
use gpui::{anchored, deferred, div, AnimationExt, prelude::*, px, AnyElement, Anchor, App, IntoElement, SharedString, Window};
use std::rc::Rc;

pub type Action = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
pub enum MenuEntry {
    Item {
        label: SharedString,
        icon: Option<&'static str>,
        /// Pembuat elemen pembuka (ikon gambar); AnyElement tidak bisa di-clone, jadi disimpan sebagai fungsi.
        lead: Option<Rc<dyn Fn() -> AnyElement>>,
        shortcut: Option<SharedString>,
        description: Option<SharedString>,
        tag: Option<SharedString>,
        danger: bool,
        disabled: bool,
        checked: bool,
        action: Action,
    },
    Separator,
}

pub fn entry(label: impl Into<SharedString>, action: impl Fn(&mut Window, &mut App) + 'static) -> MenuEntry {
    MenuEntry::Item {
        label: label.into(),
        icon: None,
        lead: None,
        shortcut: None,
        description: None,
        tag: None,
        danger: false,
        disabled: false,
        checked: false,
        action: Rc::new(action),
    }
}

impl MenuEntry {
    pub fn icon(mut self, name: &'static str) -> Self {
        if let MenuEntry::Item { icon, .. } = &mut self {
            *icon = Some(name);
        }
        self
    }
    pub fn danger(mut self) -> Self {
        if let MenuEntry::Item { danger, .. } = &mut self {
            *danger = true;
        }
        self
    }
    pub fn disabled(mut self, v: bool) -> Self {
        if let MenuEntry::Item { disabled, .. } = &mut self {
            *disabled = v;
        }
        self
    }
    pub fn checked(mut self, v: bool) -> Self {
        if let MenuEntry::Item { checked, .. } = &mut self {
            *checked = v;
        }
        self
    }
    pub fn lead(mut self, f: impl Fn() -> AnyElement + 'static) -> Self {
        if let MenuEntry::Item { lead, .. } = &mut self {
            *lead = Some(Rc::new(f));
        }
        self
    }
    /// Teks penjelas di bawah label (item Select dengan `description`).
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        if let MenuEntry::Item { description, .. } = &mut self {
            *description = Some(d.into());
        }
        self
    }
    pub fn tag(mut self, s: impl Into<SharedString>) -> Self {
        if let MenuEntry::Item { tag, .. } = &mut self {
            *tag = Some(s.into());
        }
        self
    }
    pub fn shortcut(mut self, s: impl Into<SharedString>) -> Self {
        if let MenuEntry::Item { shortcut, .. } = &mut self {
            *shortcut = Some(s.into());
        }
        self
    }
}

/// Rapikan pemisah di ujung/ganda.
fn tidy(entries: Vec<MenuEntry>) -> Vec<MenuEntry> {
    let mut out: Vec<MenuEntry> = Vec::new();
    for e in entries {
        let sep = matches!(e, MenuEntry::Separator);
        if sep && (out.is_empty() || matches!(out.last(), Some(MenuEntry::Separator))) {
            continue;
        }
        out.push(e);
    }
    if matches!(out.last(), Some(MenuEntry::Separator)) {
        out.pop();
    }
    out
}

/// Popup menu terbuka. `on_close` dipanggil setelah memilih atau klik di luar.
pub fn menu_popup(
    id: impl Into<SharedString>,
    t: &Theme,
    entries: Vec<MenuEntry>,
    anchor: Anchor,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let id: SharedString = id.into();
    let on_close: Action = Rc::new(on_close);
    let mut list = popup(t).min_w(t.rem(rem::SPACE[7] * 4.));
    for (n, e) in tidy(entries).into_iter().enumerate() {
        match e {
            MenuEntry::Separator => list = list.child(separator(t)),
            MenuEntry::Item { label, icon, lead, shortcut, description, tag, danger, disabled, checked, action } => {
                let close = on_close.clone();
                let mut it = menu_item(SharedString::from(format!("{id}-{n}")), label)
                    .danger(danger)
                    .disabled(disabled)
                    .checked(checked)
                    .on_click(move |_, w, cx| {
                        close(w, cx);
                        action(w, cx);
                    });
                if let Some(i) = icon {
                    it = it.icon(i);
                }
                if let Some(l) = lead {
                    it = it.lead(l());
                }
                if let Some(d) = description {
                    it = it.description(d);
                }
                if let Some(s) = tag {
                    it = it.tag(s);
                }
                if let Some(s) = shortcut {
                    it = it.shortcut(s);
                }
                list = list.child(it);
            }
        }
    }
    let close = on_close.clone();
    let top = matches!(anchor, Anchor::TopLeft | Anchor::TopRight);
    crate::ui::overlay_deferred(
        anchored().anchor(anchor).snap_to_window_with_margin(px(8.)).child(
            div()
                .when(top, |d| d.mt(t.space(1)))
                .when(!top, |d| d.mb(t.space(1)))
                .child(
                    list.occlude()
                        .on_mouse_down_out(move |_, w, cx| close(w, cx))
                        // .z-popup[data-starting-style]: opacity 0 → 1 (durasi cepat)
                        .with_animation(
                            SharedString::from(format!("{id}-anim")),
                            gpui::Animation::new(crate::theme::dur_ms(crate::theme::DURATION_FAST_MS)).with_easing(gpui::ease_out_quint()),
                            |el, d| el.opacity(d),
                        ),
                ),
        ),
    )
    .with_priority(65)
    .into_any_element()
}
