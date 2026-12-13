//! Navigator giliran (minimap scrollbar) di tepi kanan panel Chat.
//! Menampilkan satu garis tipis per giliran percakapan (pengguna + asisten), tombol giliran
//! sebelumnya/berikutnya, efek gelombang halus (60fps) saat hover, smooth scroll saat melompat
//! ke pesan, serta kartu pratinjau pesan saat disorot.
use super::ChatPanel;
use crate::core::chat::{message_text, Turn};
use crate::core::types::{PartKind, Role};
use crate::i18n::I18n;
use crate::theme::{mix, rem, Theme, SMALL};
use crate::ui::{icon, tooltip, IconSize};
use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, Hsla, ListOffset, SharedString};
use std::ops::Range;
use std::time::Duration;

/// State UI navigator giliran pada `ChatPanel`.
#[derive(Default)]
pub(super) struct NavState {
    /// Rentang indeks item `gpui::list` yang sedang terlihat di viewport.
    pub visible_range: Range<usize>,
    /// Apakah daftar sedang mengikuti ekor (di paling bawah).
    pub following_tail: bool,
    /// Indeks giliran yang sedang di-hover di rel navigator.
    pub hovered_ix: Option<usize>,
    /// Giliran aktif terakhir dari klik tombol/tick (di-reset saat pengguna menggulir manual).
    pub active_override: Option<usize>,
    /// Lebar animasi tiap batang (rem) untuk transisi gelombang halus saat hover.
    pub tick_widths: Vec<f32>,
    /// Apakah loop animasi hover sedang berjalan.
    pub hover_animating: bool,
    /// Generasi animasi smooth scroll (naik tiap lompatan baru agar animasi lama batal).
    pub scroll_gen: u64,
    /// Menandai sedang dalam animasi smooth scroll agar `scroll_handler` tidak mereset `active_override`.
    pub scroll_animating: bool,
}

/// Satu entri giliran percakapan (pesan pengguna + ringkasan jawaban asisten pasangannya).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TurnNavEntry {
    /// Indeks item awal (pesan pengguna) di `gpui::list`.
    pub list_ix: usize,
    /// Indeks item akhir (jawaban asisten bila ada, selain itu sama dengan `list_ix`).
    pub end_list_ix: usize,
    /// Judul ringkas 1 baris dari pesan pengguna.
    pub title: String,
    /// Cuplikan ringkas jawaban asisten (bila sudah ada teks jawaban).
    pub preview: Option<String>,
}

/// Ringkas whitespace (newline/tab/spasi beruntun → 1 spasi) dan potong aman pada batas karakter UTF-8.
fn compact_clip(raw: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut prev_ws = true;
    let mut count = 0usize;
    let mut truncated = false;
    for ch in raw.chars() {
        if ch.is_whitespace() {
            if !prev_ws {
                if count >= max_chars {
                    truncated = true;
                    break;
                }
                out.push(' ');
                count += 1;
                prev_ws = true;
            }
        } else {
            if count >= max_chars {
                truncated = true;
                break;
            }
            out.push(ch);
            count += 1;
            prev_ws = false;
        }
    }
    let trimmed = out.trim_end();
    if truncated {
        format!("{trimmed}…")
    } else {
        trimmed.to_string()
    }
}

/// Bersihkan penanda markdown ringan (`#`, `**`, `__`, `` ` ``) agar pratinjau terbaca rapi.
fn strip_md_inline(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for line in raw.lines() {
        let mut s = line.trim();
        if s.starts_with("```") {
            continue;
        }
        s = s.trim_start_matches('#').trim_start();
        if let Some(rest) = s.strip_prefix("> ") {
            s = rest.trim_start();
        }
        if let Some(rest) = s.strip_prefix("- ").or_else(|| s.strip_prefix("* ")) {
            s = rest.trim_start();
        }
        if s.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        for ch in s.chars() {
            if matches!(ch, '*' | '`' | '_') {
                continue;
            }
            out.push(ch);
        }
    }
    out
}

/// Ambil teks jawaban asisten dari sebuah `Turn` (prioritaskan bagian jawaban akhir setelah proses tool).
fn assistant_preview_text(turn: &Turn) -> Option<String> {
    let parts: Vec<&_> = turn
        .message
        .parts
        .iter()
        .filter(|p| !matches!(p.kind, PartKind::Other { .. } | PartKind::StepFinish { .. }))
        .collect();
    let (_, answer) = crate::core::tool_view::split_turn(&parts);
    let mut raw = String::new();
    for p in answer {
        if let PartKind::Text { text, synthetic: false } = &p.kind {
            if !text.trim().is_empty() {
                if !raw.is_empty() {
                    raw.push('\n');
                }
                raw.push_str(text);
            }
        }
    }
    if raw.trim().is_empty() {
        raw = message_text(&turn.message);
    }
    let cleaned = compact_clip(&strip_md_inline(&raw), 145);
    (!cleaned.is_empty()).then_some(cleaned)
}

/// Kelompokkan `turns` menjadi daftar giliran percakapan untuk navigator.
/// `build_entries` menyalin & membersihkan teks seluruh riwayat; navigator dirender ulang tiap kali rentang terlihat
/// berubah saat digulir, jadi hasilnya dicache per isi riwayat (alamat Vec giliran + jumlah + id/jumlah part terakhir).
fn cached_entries(turns: &[Turn], off: usize, i: &I18n) -> std::rc::Rc<Vec<TurnNavEntry>> {
    use std::hash::{Hash, Hasher};
    thread_local! { static CACHE: std::cell::RefCell<Option<(u64, std::rc::Rc<Vec<TurnNavEntry>>)>> = const { std::cell::RefCell::new(None) }; }
    let att = i.t("chat.turnAttachment");
    let asst = i.t("chat.assistant");
    let key = {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (turns.as_ptr() as usize, turns.len(), off, &att, &asst).hash(&mut h);
        if let Some(l) = turns.last() {
            (&l.message.info.id, l.message.parts.len(), l.message.info.completed.is_some()).hash(&mut h);
            for p in &l.message.parts {
                if let PartKind::Text { text, .. } = &p.kind {
                    text.len().hash(&mut h);
                }
            }
        }
        h.finish()
    };
    if let Some(v) = CACHE.with(|c| c.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, v)| v.clone())) {
        return v;
    }
    let v = std::rc::Rc::new(build_entries(turns, off, &att, &asst));
    CACHE.with(|c| *c.borrow_mut() = Some((key, v.clone())));
    v
}

pub(super) fn build_entries(
    turns: &[Turn],
    off: usize,
    attachment_fallback: &str,
    assistant_fallback: &str,
) -> Vec<TurnNavEntry> {
    let mut entries: Vec<TurnNavEntry> = Vec::new();
    for (k, turn) in turns.iter().enumerate() {
        let list_ix = off + k;
        match turn.message.info.role {
            Role::User => {
                let text = message_text(&turn.message);
                let mut title = compact_clip(&text, 96);
                if title.is_empty() {
                    let fname = turn.message.parts.iter().find_map(|p| match &p.kind {
                        PartKind::File { filename, url, .. } => {
                            Some(filename.clone().unwrap_or_else(|| url.rsplit('/').next().unwrap_or("").to_string()))
                        }
                        _ => None,
                    });
                    title = fname
                        .filter(|s| !s.trim().is_empty())
                        .map(|s| compact_clip(&s, 96))
                        .unwrap_or_else(|| attachment_fallback.to_string());
                }
                entries.push(TurnNavEntry { list_ix, end_list_ix: list_ix, title, preview: None });
            }
            Role::Assistant => {
                let preview = assistant_preview_text(turn);
                if let Some(last) = entries.last_mut() {
                    last.end_list_ix = list_ix;
                    if preview.is_some() {
                        last.preview = preview;
                    }
                } else {
                    entries.push(TurnNavEntry {
                        list_ix,
                        end_list_ix: list_ix,
                        title: assistant_fallback.to_string(),
                        preview,
                    });
                }
            }
        }
    }
    entries
}

/// Hitung giliran mana saja yang sedang terlihat serta target tombol sebelumnya/berikutnya.
pub(super) fn active_and_targets(
    entries: &[TurnNavEntry],
    visible: &Range<usize>,
    scroll_top_ix: usize,
    at_end: bool,
    active_override: Option<usize>,
) -> (Vec<bool>, Option<usize>, Option<usize>) {
    let n = entries.len();
    if n == 0 {
        return (vec![], None, None);
    }
    let mut vis = vec![false; n];
    if visible.is_empty() {
        vis[n - 1] = true;
    } else {
        for (i, e) in entries.iter().enumerate() {
            if e.list_ix < visible.end && e.end_list_ix + 1 > visible.start {
                vis[i] = true;
            }
        }
        if !vis.iter().any(|&v| v) {
            let idx = if visible.start <= entries[0].list_ix { 0 } else { n - 1 };
            vis[idx] = true;
        }
    }

    let active_ix = if let Some(ov) = active_override {
        ov.min(n - 1)
    } else if visible.is_empty() || at_end {
        n - 1
    } else {
        entries
            .iter()
            .position(|e| scroll_top_ix >= e.list_ix && scroll_top_ix <= e.end_list_ix)
            .or_else(|| vis.iter().position(|&v| v))
            .unwrap_or(n - 1)
    };

    let prev = active_ix.checked_sub(1);
    let next = (active_ix + 1 < n).then_some(active_ix + 1);
    (vis, prev, next)
}

/// Lebar target satu batang tick (dalam `rem`).
pub(super) fn tick_target_width(ix: usize, hovered: Option<usize>) -> f32 {
    match hovered {
        None => 0.75,
        Some(h) => match ix.abs_diff(h) {
            0 => 1.5,
            1 => 1.125,
            2 => 0.8125,
            _ => 0.5625,
        },
    }
}

/// Gaya satu batang tick `(lebar_rem, tinggi_px, warna)` dengan efek gelombang saat hover.
pub(super) fn tick_style(ix: usize, is_visible: bool, hovered: Option<usize>, t: &Theme) -> (f32, f32, Hsla) {
    let w = tick_target_width(ix, hovered);
    match hovered {
        None => {
            let color = if is_visible {
                mix(t.colors.fg, 0.72, t.colors.bg)
            } else {
                Hsla { a: if t.dark { 0.24 } else { 0.20 }, ..t.colors.fg }
            };
            (w, 2.0, color)
        }
        Some(h) => match ix.abs_diff(h) {
            0 => (w, 2.5, t.colors.fg),
            1 => (w, 2.0, mix(t.colors.fg, 0.62, t.colors.bg)),
            2 => (w, 2.0, mix(t.colors.fg, 0.38, t.colors.bg)),
            _ => {
                let color = if is_visible {
                    mix(t.colors.fg, 0.45, t.colors.bg)
                } else {
                    Hsla { a: if t.dark { 0.20 } else { 0.16 }, ..t.colors.fg }
                };
                (w, 2.0, color)
            }
        },
    }
}

impl ChatPanel {
    /// Mulai loop animasi halus (60fps) untuk lebar batang tick saat hover berubah.
    fn start_hover_anim(&mut self, n: usize, cx: &mut Context<Self>) {
        if self.nav.tick_widths.len() != n {
            self.nav.tick_widths.resize(n, 0.75);
        }
        if crate::core::settings::SettingsStore::global(cx).read(cx).bool("reducedMotion") {
            for (k, w) in self.nav.tick_widths.iter_mut().enumerate() {
                *w = tick_target_width(k, self.nav.hovered_ix);
            }
            self.nav.hover_animating = false;
            return;
        }
        if self.nav.hover_animating {
            return;
        }
        self.nav.hover_animating = true;
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(16)).await;
            let keep_going = this.update(cx, |s, cx| {
                let mut moving = false;
                let hovered = s.nav.hovered_ix;
                for (k, w) in s.nav.tick_widths.iter_mut().enumerate() {
                    let target = tick_target_width(k, hovered);
                    let diff = target - *w;
                    if diff.abs() < 0.008 {
                        *w = target;
                    } else {
                        *w += diff * 0.28;
                        moving = true;
                    }
                }
                if !moving {
                    s.nav.hover_animating = false;
                }
                cx.notify();
                moving
            });
            if !matches!(keep_going, Ok(true)) {
                break;
            }
        })
        .detach();
    }

    /// Gulir halus ke giliran `turn_ix` (item list `list_ix`).
    fn smooth_jump_to_turn(&mut self, turn_ix: usize, list_ix: usize, cx: &mut Context<Self>) {
        self.focused_msg = None;
        self.nav.active_override = Some(turn_ix);
        self.msg_list.pause_following_tail();
        self.nav.scroll_gen = self.nav.scroll_gen.wrapping_add(1);
        let seq = self.nav.scroll_gen;

        if crate::core::settings::SettingsStore::global(cx).read(cx).bool("reducedMotion") {
            self.nav.scroll_animating = false;
            self.msg_list.scroll_to(ListOffset { item_ix: list_ix, offset_in_item: px(0.) });
            cx.notify();
            return;
        }

        self.nav.scroll_animating = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            const MAX_STEPS: usize = 20;
            for step in 0..MAX_STEPS {
                let cont = this.update(cx, |s, cx| {
                    if s.nav.scroll_gen != seq {
                        return false;
                    }
                    let vp = s.msg_list.viewport_bounds();
                    let vp_h: f32 = vp.size.height.into();
                    let last_step = step + 1 >= MAX_STEPS;

                    if let Some(b) = s.msg_list.bounds_for_item(list_ix) {
                        let dy: f32 = (b.origin.y - vp.origin.y).into();
                        if dy.abs() < 2.0 || last_step {
                            s.msg_list.scroll_to(ListOffset { item_ix: list_ix, offset_in_item: px(0.) });
                            s.nav.scroll_animating = false;
                            cx.notify();
                            return false;
                        }
                        let delta = dy * 0.30;
                        let delta = if delta.abs() < 2.0 { delta.signum() * 2.0 } else { delta };
                        s.msg_list.scroll_by(px(delta));
                        cx.notify();
                        return true;
                    }

                    // Item masih di luar overdraw: geser bertahap ke arah tujuan sampai terukur.
                    if last_step {
                        s.msg_list.scroll_to(ListOffset { item_ix: list_ix, offset_in_item: px(0.) });
                        s.nav.scroll_animating = false;
                        cx.notify();
                        return false;
                    }
                    let top_ix = s.msg_list.logical_scroll_top().item_ix;
                    let dir = if list_ix >= top_ix { 1.0_f32 } else { -1.0_f32 };
                    let jump = (vp_h.max(300.0) * 0.75) * dir;
                    s.msg_list.scroll_by(px(jump));
                    cx.notify();
                    true
                });
                if !matches!(cont, Ok(true)) {
                    break;
                }
                cx.background_executor().timer(Duration::from_millis(16)).await;
            }
        })
        .detach();
    }

    /// Render navigator giliran (scrollbar minimap) di tepi kanan area pesan panel Chat.
    pub(super) fn render_turn_navigator(
        &self,
        turns: &[Turn],
        off: usize,
        t: &Theme,
        i: &I18n,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let entries = cached_entries(turns, off, i);
        let total = entries.len();
        if total < 2 {
            return None;
        }
        let scroll_top_ix = self.msg_list.logical_scroll_top().item_ix;
        let at_end = self.msg_list.is_scrolled_to_end().unwrap_or(self.nav.following_tail);
        let (vis_flags, prev_ix, next_ix) = active_and_targets(
            &entries,
            &self.nav.visible_range,
            scroll_top_ix,
            at_end,
            self.nav.active_override,
        );
        let hovered = self.nav.hovered_ix.filter(|&h| h < total);

        let dense = total > 28;
        let row_h = if dense { 0.4375 } else { 0.5625 };
        let mut ticks_col = div().flex().flex_col().items_end();
        for (k, entry) in entries.iter().enumerate() {
            let (target_w, h_px, color) = tick_style(k, vis_flags[k], hovered, t);
            let w_rem = self.nav.tick_widths.get(k).copied().unwrap_or(target_w);
            let target_list_ix = entry.list_ix;
            ticks_col = ticks_col.child(
                div()
                    .id(SharedString::from(format!("turn-nav-tick-{k}")))
                    .flex()
                    .items_center()
                    .justify_end()
                    .w(t.rem(1.75))
                    .h(t.rem(row_h))
                    .pr(px(1.))
                    .cursor_pointer()
                    .on_hover(cx.listener(move |s, on: &bool, _, cx| {
                        let next_h = if *on {
                            Some(k)
                        } else if s.nav.hovered_ix == Some(k) {
                            None
                        } else {
                            return;
                        };
                        if s.nav.hovered_ix != next_h {
                            s.nav.hovered_ix = next_h;
                            s.start_hover_anim(total, cx);
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.smooth_jump_to_turn(k, target_list_ix, cx);
                    }))
                    .child(div().w(t.rem(w_rem)).h(px(h_px)).rounded_full().bg(color)),
            );
        }

        let ticks_wrap: AnyElement = if total > 36 {
            div()
                .id("turn-nav-ticks-scroll")
                .max_h(t.rem(18.0))
                .overflow_y_scroll()
                .child(ticks_col)
                .into_any_element()
        } else {
            ticks_col.into_any_element()
        };

        let nav_btn = |id: &'static str, glyph: &'static str, tip: String, target: Option<usize>, cx: &mut Context<Self>| {
            let slot_h = t.rem(1.375);
            let btn_w = t.rem(rem::ICON_SM);
            let hover_bg = t.colors.hover;
            match target {
                Some(turn_ix) => {
                    let list_ix = entries[turn_ix].list_ix;
                    div()
                        .id(id)
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(btn_w)
                        .h(slot_h)
                        .rounded(t.rem(rem::RADIUS_SM))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .tooltip(tooltip::text_tooltip(tip.into()))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.smooth_jump_to_turn(turn_ix, list_ix, cx);
                        }))
                        .child(icon(glyph).size(IconSize::Sm).color(t.colors.fg_muted))
                        .into_any_element()
                }
                None => div()
                    .id(id)
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(btn_w)
                    .h(slot_h)
                    .opacity(0.28)
                    .tooltip(tooltip::text_tooltip(tip.into()))
                    .child(icon(glyph).size(IconSize::Sm).color(t.colors.fg_subtle))
                    .into_any_element(),
            }
        };

        let up_btn = nav_btn("turn-nav-prev", "chevron_up", i.t("chat.prevTurn"), prev_ix, cx);
        let down_btn = nav_btn("turn-nav-next", "chevron_down", i.t("chat.nextTurn"), next_ix, cx);

        let preview_card = hovered.map(|h| {
            let entry = &entries[h];
            let sm = t.ty(SMALL);
            div()
                .absolute()
                .right(t.rem(2.35))
                .w(t.rem(18.5))
                .px(t.space(3))
                .py(t.space(2))
                .rounded(t.rem(rem::RADIUS_LG))
                .bg(t.colors.raised)
                .border_1()
                .border_color(t.colors.border)
                .shadow(t.shadow_2())
                .flex()
                .flex_col()
                .gap(t.space(1))
                .child(
                    div()
                        .w_full()
                        .truncate()
                        .text_size(t.rem(sm.size))
                        .line_height(gpui::relative(sm.lh))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.colors.fg)
                        .child(entry.title.clone()),
                )
                .children(entry.preview.clone().map(|p| {
                    div()
                        .w_full()
                        .text_size(t.rem(sm.size))
                        .line_height(gpui::relative(1.42))
                        .text_color(t.colors.fg_muted)
                        .child(p)
                }))
        });

        Some(
            div()
                .absolute()
                .right(t.space(2))
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .child(
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .children(preview_card)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_end()
                                .gap(t.space(1))
                                // Panah atas/bawah hanya terlihat saat tombol itu sendiri di-hover.
                                .child(div().id("turn-nav-up-wrap").opacity(0.).hover(|s| s.opacity(1.)).child(up_btn))
                                .child(ticks_wrap)
                                .child(div().id("turn-nav-down-wrap").opacity(0.).hover(|s| s.opacity(1.)).child(down_btn)),
                        ),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{ChatMessage, MessageInfo, MessagePart};

    fn mk_turn(id: &str, role: Role, text: &str) -> Turn {
        Turn {
            message: ChatMessage {
                info: MessageInfo {
                    id: id.into(),
                    session_id: "s".into(),
                    role,
                    created: 0.,
                    completed: Some(1.),
                    parent_id: None,
                    agent: None,
                    provider_id: None,
                    variant: None,
                    model_id: None,
                    finish: None,
                    error: None,
                    tokens: None,
                    cost: None,
                },
                parts: vec![MessagePart {
                    id: format!("p-{id}"),
                    message_id: id.into(),
                    session_id: "s".into(),
                    kind: PartKind::Text { text: text.into(), synthetic: false },
                }],
            },
            source_ids: vec![id.into()],
            usage: None,
        }
    }

    #[test]
    fn kelompokkan_giliran_dan_bersihkan_pratinjau() {
        let turns = vec![
            mk_turn("u1", Role::User, "  Halo\n  dunia  "),
            mk_turn("a1", Role::Assistant, "## Ringkasan\n- **Perubahan** sudah `selesai`."),
            mk_turn("u2", Role::User, "Lanjut tes"),
        ];
        let entries = build_entries(&turns, 1, "Lampiran", "Asisten");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].list_ix, 1);
        assert_eq!(entries[0].end_list_ix, 2);
        assert_eq!(entries[0].title, "Halo dunia");
        assert_eq!(entries[0].preview.as_deref(), Some("Ringkasan Perubahan sudah selesai."));
        assert_eq!(entries[1].list_ix, 3);
        assert_eq!(entries[1].end_list_ix, 3);
        assert_eq!(entries[1].title, "Lanjut tes");
        assert_eq!(entries[1].preview, None);
    }

    #[test]
    fn target_sebelumnya_dan_berikutnya() {
        let turns = vec![
            mk_turn("u1", Role::User, "Satu"),
            mk_turn("a1", Role::Assistant, "Jawab 1"),
            mk_turn("u2", Role::User, "Dua"),
            mk_turn("a2", Role::Assistant, "Jawab 2"),
            mk_turn("u3", Role::User, "Tiga"),
            mk_turn("a3", Role::Assistant, "Jawab 3"),
        ];
        let entries = build_entries(&turns, 0, "Lampiran", "Asisten");
        // Sedang melihat giliran 2 dan 3 (indeks list 2..6), belum mentok bawah
        let (vis, prev, next) = active_and_targets(&entries, &(2..6), 2, false, None);
        assert_eq!(vis, vec![false, true, true]);
        assert_eq!(prev, Some(0));
        assert_eq!(next, Some(2));

        // Mentok bawah: aktif = terakhir (2), prev = 1, next = None
        let (_, prev_end, next_end) = active_and_targets(&entries, &(4..6), 4, true, None);
        assert_eq!(prev_end, Some(1));
        assert_eq!(next_end, None);

        // Di paling atas: prev = None, next = 1
        let (vis_top, prev_top, next_top) = active_and_targets(&entries, &(0..2), 0, false, None);
        assert_eq!(vis_top, vec![true, false, false]);
        assert_eq!(prev_top, None);
        assert_eq!(next_top, Some(1));

        // Override aktif dari klik: bisa maju/mundur konsisten walau viewport pendek
        let (_, prev_ov, next_ov) = active_and_targets(&entries, &(0..6), 0, true, Some(1));
        assert_eq!(prev_ov, Some(0));
        assert_eq!(next_ov, Some(2));
    }

    #[test]
    fn efek_gelombang_saat_hover() {
        let t = Theme::new(crate::theme::ThemeMode::Dark, true, 1.0);
        let (w0, _, _) = tick_style(2, false, Some(2), &t);
        let (w1, _, _) = tick_style(1, false, Some(2), &t);
        let (w2, _, _) = tick_style(0, false, Some(2), &t);
        assert!(w0 > w1 && w1 > w2);
    }
}
