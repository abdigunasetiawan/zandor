//! Seleksi teks untuk jawaban chat (Panel 2): seret mouse untuk memblok teks lintas paragraf/daftar/sel tabel dalam
//! satu pesan, klik ganda memilih kata, klik tiga memilih satu blok, salin dengan Ctrl+C (aksi `CopyChatSelection`
//! di ChatPanel) — GPUI belum punya seleksi teks bawaan.
//!
//! Model: tiap blok teks markdown (paragraf, judul, butir daftar, sel tabel) punya nomor urut `seq` dalam satu pesan
//! (`scope` = hash isi pesan). Posisi seleksi = (seq, offset byte). Keadaan disimpan di thread_local karena
//! `markdown()` dibangun tanpa `cx`; blok membaca rentang terpilihnya saat dibangun dan menyorotnya lewat `HighlightStyle`.
use gpui::{div, prelude::*, AnyElement, FocusHandle, Hsla, MouseButton, Point, Pixels, TextLayout};
use std::cell::RefCell;
use std::hash::{Hash, Hasher};
use std::ops::Range;

type Pos = (usize, usize);

#[derive(Default)]
struct State {
    scope: u64,
    anchor: Pos,
    head: Pos,
    /// Ada seleksi pada `scope` (bisa kosong bila anchor == head).
    active: bool,
    /// Sedang menyeret (tombol kiri ditekan di dalam blok).
    dragging: bool,
    /// Teks tiap blok (indeks = seq) untuk menyalin; hanya diisi untuk `scope` aktif.
    blocks: Vec<String>,
    focus: Option<FocusHandle>,
    /// Posisi klik terakhir yang sudah ditangani sebuah blok (agar klik di luar blok bisa membersihkan seleksi).
    last_down: Option<Point<Pixels>>,
}

thread_local! {
    static ST: RefCell<State> = RefCell::new(State::default());
}

/// Pegangan fokus ChatPanel: ditekan di blok → fokus pindah ke sana supaya Ctrl+C sampai ke `CopyChatSelection`.
pub fn set_focus(h: FocusHandle) {
    ST.with(|s| s.borrow_mut().focus = Some(h));
}

pub fn scope_of(src: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    src.hash(&mut h);
    h.finish()
}

fn ordered(s: &State) -> (Pos, Pos) {
    if s.anchor <= s.head { (s.anchor, s.head) } else { (s.head, s.anchor) }
}

/// Rentang byte terpilih untuk blok `seq` yang panjang teksnya `len`; `None` bila blok di luar seleksi.
pub fn range_for(scope: u64, seq: usize, len: usize) -> Option<Range<usize>> {
    ST.with(|s| {
        let s = s.borrow();
        if !s.active || s.scope != scope {
            return None;
        }
        let ((s0, o0), (s1, o1)) = ordered(&s);
        if seq < s0 || seq > s1 {
            return None;
        }
        let a = if seq == s0 { o0.min(len) } else { 0 };
        let b = if seq == s1 { o1.min(len) } else { len };
        (a < b).then_some(a..b)
    })
}

/// Catat teks blok agar bisa disalin; hanya untuk pesan yang sedang punya seleksi.
pub fn register(scope: u64, seq: usize, text: &str) {
    ST.with(|s| {
        let mut s = s.borrow_mut();
        if !s.active || s.scope != scope {
            return;
        }
        if s.blocks.len() <= seq {
            s.blocks.resize(seq + 1, String::new());
        }
        s.blocks[seq] = text.to_string();
    });
}

fn floor_boundary(t: &str, mut i: usize) -> usize {
    i = i.min(t.len());
    while i > 0 && !t.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Teks terpilih (blok digabung dengan baris baru); `None` bila seleksi kosong.
pub fn selected_text() -> Option<String> {
    ST.with(|s| {
        let s = s.borrow();
        if !s.active || s.anchor == s.head {
            return None;
        }
        let ((s0, o0), (s1, o1)) = ordered(&s);
        let mut parts = vec![];
        for seq in s0..=s1 {
            let Some(t) = s.blocks.get(seq) else { continue };
            let a = if seq == s0 { floor_boundary(t, o0) } else { 0 };
            let b = if seq == s1 { floor_boundary(t, o1) } else { t.len() };
            if a < b {
                parts.push(t[a..b].to_string());
            }
        }
        let out = parts.join("\n");
        (!out.is_empty()).then_some(out)
    })
}

pub fn has_selection() -> bool {
    ST.with(|s| {
        let s = s.borrow();
        s.active && s.anchor != s.head
    })
}

pub fn clear() {
    ST.with(|s| {
        let mut s = s.borrow_mut();
        s.active = false;
        s.dragging = false;
        s.blocks.clear();
    });
}

/// Klik yang belum ditangani blok mana pun membersihkan seleksi; dipanggil dari penampung pesan.
/// Mengembalikan `true` bila ada seleksi yang dihapus (perlu digambar ulang).
pub fn clear_on_outside_click(pos: Point<Pixels>) -> bool {
    let handled = ST.with(|s| s.borrow().last_down == Some(pos));
    if handled || !has_selection() {
        return false;
    }
    clear();
    true
}

/// Batas kata (alfanumerik/`_`) di sekitar `idx`; bila `idx` bukan di kata, satu karakter pada `idx`.
fn word_at(text: &str, idx: usize) -> Pos {
    let idx = floor_boundary(text, idx);
    let is_w = |c: char| c.is_alphanumeric() || c == '_';
    let after = text[idx..].chars().next();
    let before = text[..idx].chars().next_back();
    if !after.is_some_and(is_w) && !before.is_some_and(is_w) {
        return (idx, idx + after.map_or(0, char::len_utf8));
    }
    let mut a = idx;
    for (k, c) in text[..idx].char_indices().rev() {
        if !is_w(c) {
            break;
        }
        a = k;
    }
    let mut b = idx;
    for (k, c) in text[idx..].char_indices() {
        if !is_w(c) {
            break;
        }
        b = idx + k + c.len_utf8();
    }
    (a, b)
}

/// Bungkus satu blok teks agar bisa diseret/diblok. `layout` = tata letak StyledText di dalam `child`.
pub fn selectable(scope: u64, seq: usize, text: &str, layout: TextLayout, child: AnyElement) -> AnyElement {
    register(scope, seq, text);
    let idx_of = |l: &TextLayout, p| l.index_for_position(p).unwrap_or_else(|e| e);
    let (l_down, t_down) = (layout.clone(), text.to_string());
    let l_move = layout;
    div()
        .id(gpui::ElementId::Name(format!("sel-{scope:x}-{seq}").into()))
        .w_full()
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |e, window, cx| {
            let idx = idx_of(&l_down, e.position);
            let (a, b) = match e.click_count {
                0 | 1 => (idx, idx),
                2 => word_at(&t_down, idx),
                _ => (0, t_down.len()),
            };
            let focus = ST.with(|s| {
                let mut s = s.borrow_mut();
                if s.scope != scope || !s.active {
                    s.blocks.clear();
                }
                s.scope = scope;
                s.anchor = (seq, a);
                s.head = (seq, b);
                s.active = true;
                s.dragging = true;
                s.last_down = Some(e.position);
                if s.blocks.len() <= seq {
                    s.blocks.resize(seq + 1, String::new());
                }
                s.blocks[seq] = t_down.clone();
                s.focus.clone()
            });
            if let Some(f) = focus {
                window.focus(&f, cx);
            }
            window.refresh();
        })
        .on_mouse_move(move |e, window, _| {
            let changed = ST.with(|s| {
                let mut s = s.borrow_mut();
                if e.pressed_button != Some(MouseButton::Left) {
                    s.dragging = false;
                    return false;
                }
                if !s.dragging || !s.active || s.scope != scope {
                    return false;
                }
                let head = (seq, idx_of(&l_move, e.position));
                if s.head == head {
                    return false;
                }
                s.head = head;
                true
            });
            if changed {
                window.refresh();
            }
        })
        .on_mouse_up(MouseButton::Left, |_, _, _| ST.with(|s| s.borrow_mut().dragging = false))
        .child(child)
        .into_any_element()
}

/// Warna sorotan seleksi.
pub fn highlight_color(accent: Hsla) -> Hsla {
    accent.opacity(0.35)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(scope: u64, a: Pos, b: Pos, blocks: &[&str]) {
        ST.with(|s| {
            let mut s = s.borrow_mut();
            s.scope = scope;
            s.anchor = a;
            s.head = b;
            s.active = true;
            s.blocks = blocks.iter().map(|x| x.to_string()).collect();
        });
    }

    #[test]
    fn kata_di_sekitar_indeks() {
        assert_eq!(word_at("halo dunia", 2), (0, 4));
        assert_eq!(word_at("halo dunia", 5), (5, 10));
        assert_eq!(word_at("halo dunia", 4), (0, 4));
        assert_eq!(word_at("a, b", 2), (2, 3));
    }

    #[test]
    fn rentang_lintas_blok_dan_salin() {
        set(7, (1, 2), (3, 3), &["", "abcdef", "tengah", "xyzw"]);
        assert_eq!(range_for(7, 1, 6), Some(2..6));
        assert_eq!(range_for(7, 2, 6), Some(0..6));
        assert_eq!(range_for(7, 3, 4), Some(0..3));
        assert_eq!(range_for(7, 0, 0), None);
        assert_eq!(range_for(8, 1, 6), None);
        assert_eq!(selected_text().as_deref(), Some("cdef\ntengah\nxyz"));
        clear();
        assert_eq!(selected_text(), None);
    }

    #[test]
    fn seleksi_terbalik_dan_kosong() {
        set(9, (2, 4), (1, 1), &["", "abc", "defghi"]);
        assert_eq!(selected_text().as_deref(), Some("bc\ndefg"));
        set(9, (1, 2), (1, 2), &["", "abc"]);
        assert_eq!(selected_text(), None);
        assert_eq!(range_for(9, 1, 3), None);
        clear();
    }
}
