//! Input teks satu baris — diadaptasi dari gpui/examples/input.rs (Zed Industries, Apache-2.0),
//! gaya disesuaikan dengan .z-input di atoms.css.
use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, FocusHandle, Focusable, GlobalElementId, KeyBinding, Keystroke, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point,
    ShapedLine, SharedString, Style, TextRun, WrappedLine, AvailableSpace, UTF16Selection, UnderlineStyle, Window, WindowBounds,
    WindowOptions, actions, black, div, fill, hsla, opaque_grey, point, prelude::*, px, relative,
    rgb, rgba, size, white, yellow,
};
use crate::theme::Theme;
use unicode_segmentation::*;

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
        Quit,
        Submit,
        CtrlSubmit,
        PastePlain,
        Newline,
        Tab,
        Escape,
        Up,
        Down,
        Undo,
        Redo,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        DeleteWordLeft,
        DeleteWordRight,
        SelectHome,
        SelectEnd,
        DocStart,
        DocEnd,
        SelectDocStart,
        SelectDocEnd,
        SelectUp,
        SelectDown,
        Outdent,
    ]
);

pub struct TextInput {
    focus_handle: FocusHandle,
    blur_sub: Option<gpui::Subscription>,
    content: SharedString,
    placeholder: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    /// Tinggi baris saat lukis terakhir (gaya teks warisan bisa beda dari gaya jendela saat event mouse).
    last_lh: Option<Pixels>,
    is_selecting: bool,
    pub size: super::ControlSize,
    pub invalid: bool,
    pub disabled: bool,
    /// Tampilkan isi sebagai bintang (kunci API, sandi).
    pub masked: bool,
    /// Banyak baris (baris keras `\n`, tanpa bungkus lunak). Shift+Enter = baris baru.
    pub multiline: bool,
    /// Bila multiline: Enter juga menyisipkan baris baru (editor), bukan mengirim.
    pub enter_newline: bool,
    /// Pengaturan sendKey = "ctrl-enter": Ctrl/Cmd+Enter mengirim, Enter menyisipkan baris baru.
    pub ctrl_enter_sends: bool,
    /// Pengaturan pasteLongText = "attach": teks panjang yang ditempel dipancarkan sebagai `InputLongPaste`
    /// (dijadikan lampiran oleh pemilik) alih-alih disisipkan. Ctrl+Shift+V = tempel apa adanya.
    pub long_paste_attach: bool,
    /// Berkas/gambar di papan klip dipancarkan sebagai `InputPasteFiles` (composer), bukan disisipkan sebagai teks path.
    pub files_paste: bool,
    last_lines: Vec<(usize, ShapedLine)>,
    /// Bungkus lunak: kata turun baris saat melebihi lebar kolom. Hanya berlaku bila `multiline` dan tanpa `lang`
    /// (editor kode tetap tanpa bungkus). Isi: (offset awal baris keras, baris terbungkus) hasil lukis terakhir.
    pub wrap: bool,
    /// (offset awal, baris terbungkus, indentasi visual butir daftar)
    last_wrapped: Vec<(usize, WrappedLine, Pixels)>,
    /// Bila true, ↑ ↓ Enter Tab Esc dipancarkan sebagai `InputNav` (mis. popup saran terbuka).
    pub intercept: bool,
    /// Tanpa border/latar/padding/ring fokus (port `.composer__input`): dipakai di dalam kartu composer.
    pub bare: bool,
    /// Tinggi minimal opsional (dalam `rem`) untuk input multibaris (mis. textarea di dialog).
    pub min_height_rem: Option<f32>,
    /// Bahasa untuk pewarnaan sintaks (mode multiline); None = tanpa warna.
    pub lang: Option<String>,
    /// Warisi ukuran huruf dan tinggi baris dari induk (dipakai editor kode agar selaras dengan gutter nomor baris).
    pub inherit_text_style: bool,
    /// Kueri pencarian aktif untuk sorotan hasil cari di mode multiline.
    pub find_query: SharedString,
    /// Indeks temuan aktif yang disorot lebih tegas.
    pub find_current: usize,
    undo: Vec<(SharedString, Range<usize>)>,
    redo: Vec<(SharedString, Range<usize>)>,
    last_edit: Option<std::time::Instant>,
    /// Kursor halus ala Monkeytype (port `.composer__caret`): batang meluncur ke posisi baru, berkedip saat diam,
    /// menyala terus saat mengetik.
    pub smooth_caret: bool,
    caret: CaretAnim,
    /// Menu klik kanan terbuka di posisi jendela ini.
    ctx_menu: Option<Point<Pixels>>,
    /// ↑ di awal isi / ↓ di akhir isi dipancarkan sebagai `InputHistory` (riwayat prompt composer).
    pub history_nav: bool,
    /// Daftar Markdown otomatis: Enter melanjutkan butir (`- `, `1. `, `- [ ] `), Enter di butir kosong mengakhiri
    /// daftar, Tab/Shift+Tab mengatur indentasi butir.
    pub list_continue: bool,
    /// Rujukan lampiran (mis. `[gambar-1.png]`) yang dirender sebagai chip dan dihapus utuh dengan satu Backspace/Delete.
    pub chips: Vec<SharedString>,
    /// Warna teks khusus per chip (token `@berkas`/`/skill`); chip tanpa entri memakai warna teks biasa.
    pub chip_tint: std::collections::HashMap<SharedString, gpui::Hsla>,
    /// Ikon sebaris per chip token: digambar menggantikan karakter pertamanya (`@`/`/`), tanpa latar chip.
    pub chip_icons: std::collections::HashMap<SharedString, ChipIcon>,
    /// Badge yang sedang ditekan (diklik saat mouse-up).
    chip_press: Option<SharedString>,
}

/// Status animasi kursor halus.
#[derive(Default)]
struct CaretAnim {
    /// Posisi asal & tujuan (relatif terhadap bounds elemen) dan awal luncuran.
    from: Option<Point<Pixels>>,
    to: Option<Point<Pixels>>,
    start: Option<std::time::Instant>,
    /// Waktu isi terakhir berubah (mengetik → tidak berkedip).
    typed: Option<std::time::Instant>,
    last_content: SharedString,
    /// Bangun tertunda yang sudah dijadwalkan (fase kedip berikutnya) — hindari frame terus-menerus saat diam.
    wake_at: Option<std::time::Instant>,
}

/// `.composer__caret`: transform calc(--z-duration-fast * 1.1) var(--z-ease).
const CARET_SLIDE_MS: f32 = crate::theme::DURATION_FAST_MS as f32 * 1.1 + 70.;
/// Setelah berhenti mengetik selama ini, kursor mulai berkedip (siklus 1 s: 0–40% nyala, 60–100% padam).
const CARET_TYPING_MS: u128 = 500;

/// Tombol navigasi yang disalurkan ke pemilik input saat `intercept` aktif.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputNav {
    Up,
    Down,
    Enter,
    Tab,
    Escape,
}
impl gpui::EventEmitter<InputNav> for TextInput {}

impl TextInput {
    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx)
    }

    /// Awal kata (segmen berisi huruf/angka) menurut batas kata Unicode.
    fn word_starts(&self) -> Vec<usize> {
        self.content.split_word_bound_indices().filter(|(_, w)| w.chars().any(|c| c.is_alphanumeric())).map(|(i, _)| i).collect()
    }
    fn prev_word(&self, o: usize) -> usize {
        self.word_starts().into_iter().rev().find(|i| *i < o).unwrap_or(0)
    }
    fn next_word(&self, o: usize) -> usize {
        self.word_starts().into_iter().find(|i| *i > o).unwrap_or(self.content.len())
    }
    fn line_start(&self, o: usize) -> usize {
        self.content[..o.min(self.content.len())].rfind('\n').map(|i| i + 1).unwrap_or(0)
    }
    fn line_end(&self, o: usize) -> usize {
        let o = o.min(self.content.len());
        self.content[o..].find('\n').map(|i| o + i).unwrap_or(self.content.len())
    }

    fn word_left(&mut self, _: &WordLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.prev_word(self.cursor_offset()), window, cx);
    }
    fn word_right(&mut self, _: &WordRight, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.next_word(self.cursor_offset()), window, cx);
    }
    fn select_word_left(&mut self, _: &SelectWordLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.prev_word(self.cursor_offset()), window, cx);
    }
    fn select_word_right(&mut self, _: &SelectWordRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_word(self.cursor_offset()), window, cx);
    }
    fn delete_word_left(&mut self, _: &DeleteWordLeft, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let prev = self.prev_word(self.cursor_offset());
            if prev == self.cursor_offset() {
                return;
            }
            self.select_to(prev, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx)
    }
    fn delete_word_right(&mut self, _: &DeleteWordRight, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = self.next_word(self.cursor_offset());
            if next == self.cursor_offset() {
                return;
            }
            self.select_to(next, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    // Home/End bekerja per baris (pada input satu baris = seluruh isi); Ctrl+Home/End = awal/akhir isi.
    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.line_start(self.cursor_offset()), window, cx);
    }
    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.line_end(self.cursor_offset()), window, cx);
    }
    fn select_home(&mut self, _: &SelectHome, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.line_start(self.cursor_offset()), window, cx);
    }
    fn select_end(&mut self, _: &SelectEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.line_end(self.cursor_offset()), window, cx);
    }
    fn doc_start(&mut self, _: &DocStart, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
    }
    fn doc_end(&mut self, _: &DocEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), window, cx);
    }
    fn select_doc_start(&mut self, _: &SelectDocStart, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(0, window, cx);
    }
    fn select_doc_end(&mut self, _: &SelectDocEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.content.len(), window, cx);
    }
    fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        if !self.multiline {
            return self.select_to(0, window, cx);
        }
        if self.wrapping() {
            let o = self.wrapped_vertical(-1, window);
            return self.select_to(o, window, cx);
        }
        let (r, c) = self.row_col(self.cursor_offset());
        let o = if r == 0 { 0 } else { self.offset_of(r - 1, c) };
        self.select_to(o, window, cx);
    }
    fn select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        if !self.multiline {
            return self.select_to(self.content.len(), window, cx);
        }
        if self.wrapping() {
            let o = self.wrapped_vertical(1, window);
            return self.select_to(o, window, cx);
        }
        let (r, c) = self.row_col(self.cursor_offset());
        let o = self.offset_of(r + 1, c);
        self.select_to(o, window, cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() && self.delete_chip(false, window, cx) {
            return;
        }
        if self.selected_range.is_empty() {
            let prev = self.previous_boundary(self.cursor_offset());
            if self.cursor_offset() == prev {
                window.play_system_bell();
                return;
            }
            self.select_to(prev, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    /// Kursor tepat setelah (Backspace) / sebelum (Delete) chip: hapus chip utuh dan beri tahu pemilik.
    fn delete_chip(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let c = self.cursor_offset();
        let hit = chip_spans(&self.content, &self.chips).into_iter().find(|r| if forward { r.start == c } else { r.end == c });
        let Some(r) = hit else { return false };
        let chip: SharedString = self.content[r.clone()].to_string().into();
        self.selected_range = r;
        self.replace_text_in_range(None, "", window, cx);
        cx.emit(InputChipRemoved(chip));
        true
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() && self.delete_chip(true, window, cx) {
            return;
        }
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            if self.cursor_offset() == next {
                window.play_system_bell();
                return;
            }
            self.select_to(next, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_selecting = true;
        window.request_virtual_keyboard();

        if event.click_count >= 2 {
            // klik ganda = pilih kata, klik tiga kali = pilih baris
            let idx = if self.multiline { self.line_index_at(event.position, window) } else { self.index_for_mouse_position(event.position) };
            let range = if event.click_count >= 3 {
                self.line_start(idx)..self.line_end(idx)
            } else {
                self.content.split_word_bound_indices().find(|(i, w)| idx >= *i && idx <= i + w.len() && !w.trim().is_empty()).map(|(i, w)| i..i + w.len()).unwrap_or(idx..idx)
            };
            self.selected_range = range;
            self.selection_reversed = false;
            window.notify_text_selection_changed(&self.focus_handle);
            cx.notify();
            return;
        }
        if !event.modifiers.shift {
            // klik pada badge berikon (`@berkas`/`/skill`): beri tahu pemilik (mis. buka berkas di panel 3)
            let idx = if self.multiline { self.line_index_at(event.position, window) } else { self.index_for_mouse_position(event.position) };
            let hit = chip_spans(&self.content, &self.chips).into_iter().find(|r| idx > r.start && idx < r.end && self.chip_icons.contains_key(&self.content[r.clone()]));
            if let Some(r) = hit {
                let chip: SharedString = self.content[r.clone()].to_string().into();
                self.is_selecting = false;
                self.move_to(r.end, window, cx);
                // dikirim saat mouse-up: dialog yang dibuka saat mouse-down langsung tertutup oleh klik yang sama
                self.chip_press = Some(chip);
                return;
            }
        }
        if event.modifiers.shift {
            self.select_to(if self.multiline { self.line_index_at(event.position, window) } else { self.index_for_mouse_position(event.position) }, window, cx);
        } else {
            self.move_to(if self.multiline { self.line_index_at(event.position, window) } else { self.index_for_mouse_position(event.position) }, window, cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.is_selecting = false;
        if let Some(chip) = self.chip_press.take() {
            cx.emit(InputChipClicked(chip));
        }
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            self.select_to(if self.multiline { self.line_index_at(event.position, window) } else { self.index_for_mouse_position(event.position) }, window, cx);
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    /// Simpan keadaan sebelum perubahan; ketikan beruntun cepat digabung jadi satu langkah undo.
    fn push_history(&mut self, typing: bool) {
        let now = std::time::Instant::now();
        let merge = typing && self.last_edit.is_some_and(|t| now.duration_since(t) < std::time::Duration::from_millis(900)) && !self.undo.is_empty();
        self.last_edit = typing.then_some(now);
        self.redo.clear();
        if merge {
            return;
        }
        self.undo.push((self.content.clone(), self.selected_range.clone()));
        if self.undo.len() > 300 {
            self.undo.remove(0);
        }
    }

    fn restore(&mut self, snap: (SharedString, Range<usize>), window: &mut Window, cx: &mut Context<Self>) {
        self.content = snap.0;
        let e = self.content.len();
        self.selected_range = snap.1.start.min(e)..snap.1.end.min(e);
        self.selection_reversed = false;
        self.marked_range = None;
        self.last_edit = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputChanged(self.content.clone()));
        cx.notify();
    }

    fn undo_action(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(prev) = self.undo.pop() {
            self.redo.push((self.content.clone(), self.selected_range.clone()));
            self.restore(prev, window, cx);
        }
    }

    fn redo_action(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(next) = self.redo.pop() {
            self.undo.push((self.content.clone(), self.selected_range.clone()));
            self.restore(next, window, cx);
        }
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        self.paste_text(false, window, cx);
    }
    fn paste_plain(&mut self, _: &PastePlain, window: &mut Window, cx: &mut Context<Self>) {
        self.paste_text(true, window, cx);
    }
    fn paste_text(&mut self, plain: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else { return };
        if self.files_paste {
            // Berkas yang disalin dari File Explorer (CF_HDROP) → lampiran, bukan teks path.
            let mut paths = Vec::new();
            let mut images = Vec::new();
            for e in item.entries() {
                match e {
                    gpui::ClipboardEntry::ExternalPaths(p) => paths.extend(p.paths().iter().cloned()),
                    gpui::ClipboardEntry::Image(im) if matches!(im.format, gpui::ImageFormat::Png | gpui::ImageFormat::Jpeg | gpui::ImageFormat::Webp | gpui::ImageFormat::Gif) => {
                        images.push((im.format.mime_type().to_string(), im.bytes.clone()));
                    }
                    _ => {}
                }
            }
            if !paths.is_empty() || !images.is_empty() {
                cx.emit(InputPasteFiles { paths, images });
                return;
            }
        }
        let Some(text) = item.text() else { return };
        if !plain && self.long_paste_attach && is_long_paste(&text) {
            cx.emit(InputLongPaste(text.into()));
            return;
        }
        // multiline mempertahankan baris baru (dinormalisasi); satu baris: baris baru jadi spasi
        let t = if self.multiline { text.replace("\r\n", "\n").replace('\r', "\n") } else { text.replace("\r\n", " ").replace(['\n', '\r'], " ") };
        self.replace_text_in_range(None, &t, window, cx);
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }
    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn wrapping(&self) -> bool {
        self.wrap && self.multiline && !self.last_wrapped.is_empty()
    }

    /// Offset terdekat untuk titik lokal (relatif sudut kiri atas kolom) pada tata letak terbungkus.
    fn wrapped_index_at(&self, local: Point<Pixels>, lh: Pixels) -> usize {
        let mut y = px(0.);
        let n = self.last_wrapped.len();
        for (i, (start, wl, ind)) in self.last_wrapped.iter().enumerate() {
            let h = wl.size(lh).height.max(lh);
            if local.y < y + h || i + 1 == n {
                let idx = match wl.closest_index_for_position(point((local.x - *ind).max(px(0.)), (local.y - y).max(px(0.))), lh) {
                    Ok(i) | Err(i) => i,
                };
                return start + idx.min(wl.len());
            }
            y += h;
        }
        0
    }

    /// Posisi kursor (relatif kolom) pada tata letak terbungkus.
    fn wrapped_cursor(&self, offset: usize, lh: Pixels) -> Option<Point<Pixels>> {
        let mut y = px(0.);
        for (start, wl, ind) in &self.last_wrapped {
            let h = wl.size(lh).height.max(lh);
            if offset >= *start && offset <= start + wl.len() {
                let p = wl.position_for_index(offset - start, lh)?;
                return Some(point(p.x + *ind, y + p.y));
            }
            y += h;
        }
        None
    }

    /// Offset satu baris visual di atas/bawah kursor (`dir` = -1/+1); di baris pertama/terakhir ke awal/akhir isi.
    fn wrapped_vertical(&self, dir: i32, window: &Window) -> usize {
        let lh = self.last_lh.unwrap_or_else(|| window.line_height());
        let Some(p) = self.wrapped_cursor(self.cursor_offset(), lh) else {
            return self.cursor_offset();
        };
        let ty = p.y + lh * dir as f32 + lh * 0.5;
        let total: Pixels = self.last_wrapped.iter().map(|(_, w, _)| w.size(lh).height.max(lh)).fold(px(0.), |a, b| a + b);
        if ty < px(0.) {
            return 0;
        }
        if ty >= total {
            return self.content.len();
        }
        self.wrapped_index_at(point(p.x, ty), lh)
    }

    fn line_index_at(&self, position: Point<Pixels>, window: &Window) -> usize {
        let Some(bounds) = self.last_bounds.as_ref() else { return 0 };
        if self.wrapping() {
            return self.wrapped_index_at(point(position.x - bounds.left(), position.y - bounds.top()), self.last_lh.unwrap_or_else(|| window.line_height()));
        }
        if self.last_lines.is_empty() {
            return 0;
        }
        let lh = self.last_lh.unwrap_or_else(|| window.line_height());
        let row = ((position.y - bounds.top()) / lh).floor().max(0.) as usize;
        let (start, line) = &self.last_lines[row.min(self.last_lines.len() - 1)];
        start + line.closest_index_for_x(position.x - bounds.left())
    }

    /// (baris, kolom-byte) untuk offset.
    fn row_col(&self, offset: usize) -> (usize, usize) {
        let before = &self.content[..offset.min(self.content.len())];
        let row = before.matches('\n').count();
        let col = before.rfind('\n').map(|i| offset - i - 1).unwrap_or(offset);
        (row, col)
    }

    fn offset_of(&self, row: usize, col: usize) -> usize {
        let mut start = 0;
        for (n, l) in self.content.split('\n').enumerate() {
            if n == row {
                let mut c = col.min(l.len());
                while !l.is_char_boundary(c) {
                    c -= 1;
                }
                return start + c;
            }
            start += l.len() + 1;
        }
        self.content.len()
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        if self.intercept {
            return cx.emit(InputNav::Up);
        }
        if self.history_nav && self.selected_range.is_empty() && self.cursor_offset() == 0 {
            return cx.emit(InputHistory(-1));
        }
        if !self.multiline {
            return cx.propagate();
        }
        if self.wrapping() {
            let o = self.wrapped_vertical(-1, window);
            return self.move_to(o, window, cx);
        }
        let (r, c) = self.row_col(self.cursor_offset());
        let o = if r == 0 { 0 } else { self.offset_of(r - 1, c) };
        self.move_to(o, window, cx);
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        if self.intercept {
            return cx.emit(InputNav::Down);
        }
        if self.history_nav && self.selected_range.is_empty() && self.cursor_offset() == self.content.len() {
            return cx.emit(InputHistory(1));
        }
        if !self.multiline {
            return cx.propagate();
        }
        if self.wrapping() {
            let o = self.wrapped_vertical(1, window);
            return self.move_to(o, window, cx);
        }
        let (r, c) = self.row_col(self.cursor_offset());
        let o = self.offset_of(r + 1, c);
        self.move_to(o, window, cx);
    }

    fn newline(&mut self, _: &Newline, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.insert_newline(window, cx);
        }
    }

    /// Sisipkan baris baru; bila `list_continue` dan kursor di butir daftar, lanjutkan/akhiri daftar.
    fn insert_newline(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.list_continue && self.selected_range.is_empty() {
            let c = self.cursor_offset();
            let (ls, le) = (self.line_start(c), self.line_end(c));
            match list_edit(&self.content[ls..le], c - ls) {
                Some(ListEdit::Continue(prefix)) => return self.replace_text_in_range(None, &format!("\n{prefix}"), window, cx),
                Some(ListEdit::End) => {
                    // butir kosong: hapus penandanya (keluar dari daftar), tanpa baris baru
                    self.selected_range = ls..le;
                    return self.replace_text_in_range(None, "", window, cx);
                }
                None => {}
            }
        }
        self.replace_text_in_range(None, "\n", window, cx);
    }

    /// Tab/Shift+Tab di butir daftar: tambah/kurangi indentasi 2 spasi. false = bukan butir daftar.
    fn indent_list(&mut self, outdent: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.list_continue || !self.multiline {
            return false;
        }
        let c = self.cursor_offset();
        let ls = self.line_start(c);
        let line = self.content[ls..self.line_end(c)].to_string();
        if list_marker(&line).is_none() {
            return false;
        }
        let sel = self.selected_range.clone();
        if outdent {
            let n = line.chars().take(2).take_while(|ch| *ch == ' ').count();
            if n == 0 {
                return true;
            }
            self.selected_range = ls..ls + n;
            self.replace_text_in_range(None, "", window, cx);
            self.selected_range = sel.start.saturating_sub(n).max(ls)..sel.end.saturating_sub(n).max(ls);
        } else {
            self.selected_range = ls..ls;
            self.replace_text_in_range(None, "  ", window, cx);
            self.selected_range = sel.start + 2..sel.end + 2;
        }
        cx.notify();
        true
    }

    fn on_right_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        let idx = if self.multiline { self.line_index_at(event.position, window) } else { self.index_for_mouse_position(event.position) };
        // klik kanan di luar seleksi memindahkan kursor; di dalam seleksi mempertahankannya (agar bisa Salin/Potong)
        if !(self.selected_range.start <= idx && idx <= self.selected_range.end && !self.selected_range.is_empty()) {
            self.move_to(idx, window, cx);
        }
        self.ctx_menu = Some(event.position);
        cx.notify();
    }

    fn context_menu(&self, t: &Theme, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        use super::menu::{entry, menu_popup, MenuEntry};
        let pos = self.ctx_menu?;
        let i = cx.global::<crate::i18n::I18n>().clone();
        let me = cx.entity().downgrade();
        let mac = cfg!(target_os = "macos");
        let key = |k: &str| SharedString::from(if mac { format!("⌘{k}") } else { format!("Ctrl+{k}") });
        let act = |f: fn(&mut TextInput, &mut Window, &mut Context<TextInput>)| {
            let me = me.clone();
            move |w: &mut Window, cx: &mut App| {
                me.update(cx, |s, cx| {
                    window_focus(s, w, cx);
                    f(s, w, cx);
                })
                .ok();
            }
        };
        let has_sel = !self.selected_range.is_empty() && !self.masked;
        let can_paste = cx.read_from_clipboard().is_some();
        let mut entries = vec![
            entry(i.t("input.undo"), act(|s, w, cx| s.undo_action(&Undo, w, cx))).icon("undo").shortcut(key("Z")).disabled(self.undo.is_empty()),
            entry(i.t("input.redo"), act(|s, w, cx| s.redo_action(&Redo, w, cx))).shortcut(key("Y")).disabled(self.redo.is_empty()),
            MenuEntry::Separator,
            entry(i.t("input.cut"), act(|s, w, cx| s.cut(&Cut, w, cx))).icon("scissors").shortcut(key("X")).disabled(!has_sel),
            entry(i.t("input.copy"), act(|s, w, cx| s.copy(&Copy, w, cx))).icon("copy").shortcut(key("C")).disabled(!has_sel),
            entry(i.t("input.paste"), act(|s, w, cx| s.paste(&Paste, w, cx))).icon("clipboard_paste").shortcut(key("V")).disabled(!can_paste),
        ];
        if self.multiline {
            entries.push(entry(i.t("input.pastePlain"), act(|s, w, cx| s.paste_plain(&PastePlain, w, cx))).shortcut(key("Shift+V")).disabled(!can_paste));
        }
        entries.push(MenuEntry::Separator);
        entries.push(entry(i.t("input.selectAll"), act(|s, w, cx| s.select_all(&SelectAll, w, cx))).shortcut(key("A")).disabled(self.content.is_empty()));
        let me2 = me.clone();
        Some(
            div()
                .absolute()
                .child(gpui::anchored().position(pos).child(menu_popup("tinput-ctx", t, entries, gpui::Anchor::TopLeft, move |_, cx| {
                    me2.update(cx, |s, cx| {
                        s.ctx_menu = None;
                        cx.notify();
                    })
                    .ok();
                })))
                .into_any_element(),
        )
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }

        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        line.closest_index_for_x(position.x - bounds.left())
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;

        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }

        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;

        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }

        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    pub fn reset(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.content = "".into();
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        self.last_layout = None;
        self.last_bounds = None;
        self.is_selecting = false;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        let range = self.clamp_range(range);
        self.push_history(range.is_empty() && new_text.chars().count() == 1 && new_text != "
" && new_text != " ");

        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.selection_reversed = false;
        self.marked_range.take();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputChanged(self.content.clone()));
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        let range = self.clamp_range(range);
        if self.marked_range.is_none() {
            self.push_history(false);
        }

        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_length_utf16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|selected| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + selected.start.min(inserted_length_utf16)
                        ..insertion_start_utf16 + selected.end.min(inserted_length_utf16)),
                )
            })
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());
        self.selection_reversed = false;

        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let last_layout = self.last_layout.as_ref()?;
        if last_layout.text != self.content {
            return None;
        }
        let range = self.range_from_utf16(&range_utf16);
        Some(Bounds::from_corners(
            point(
                bounds.left() + last_layout.x_for_index(range.start),
                bounds.top(),
            ),
            point(
                bounds.left() + last_layout.x_for_index(range.end),
                bounds.bottom(),
            ),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line_point = self.last_bounds?.localize(&point)?;
        let last_layout = self.last_layout.as_ref()?;

        if last_layout.text != self.content {
            return None;
        }
        let utf8_index = last_layout.closest_index_for_x(line_point.x);
        Some(self.offset_to_utf16(utf8_index))
    }
}

struct TextElement {
    input: Entity<TextInput>,
}

/// Ikon sebaris untuk chip token composer.
#[derive(Clone, PartialEq)]
pub enum ChipIcon {
    /// Gambar berwarna (mis. ikon tipe berkas).
    Image(std::sync::Arc<gpui::Image>),
    /// SVG monokrom dari aset (`icons/x.svg`), diwarnai warna chip.
    Svg(SharedString),
}

enum IconPaint {
    Image(Bounds<Pixels>, std::sync::Arc<gpui::Image>),
    Svg(Bounds<Pixels>, SharedString, gpui::Hsla),
}

struct PrepaintState {
    icons: Vec<IconPaint>,
    /// Area badge berikon (kursor tangan saat dihover).
    badges: Vec<gpui::Hitbox>,
    lines: Vec<(usize, ShapedLine)>,
    wlines: Vec<(usize, WrappedLine, Pixels)>,
    quads: Vec<PaintQuad>,
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

impl TextElement {
    /// Lukis kursor; bila `smooth_caret`, meluncur dari posisi sebelumnya (ease-out) dan berkedip saat diam.
    fn paint_caret(&self, mut q: PaintQuad, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let (smooth, content) = {
            let i = self.input.read(cx);
            (i.smooth_caret, i.content.clone())
        };
        let reduce = crate::theme::reduced_motion();
        if !smooth || reduce {
            window.paint_quad(q);
            return;
        }
        let now = std::time::Instant::now();
        let target = q.bounds.origin - bounds.origin;
        let (pos, opacity, animating) = self.input.update(cx, |input, _| {
            let a = &mut input.caret;
            if a.last_content != content {
                a.last_content = content.clone();
                a.typed = Some(now);
            }
            let cur = match (a.from, a.to, a.start) {
                (Some(f), Some(t), Some(s)) => {
                    let k = (s.elapsed().as_secs_f32() * 1000. / CARET_SLIDE_MS).min(1.);
                    let e = 1. - (1. - k).powi(3);
                    gpui::point(f.x + (t.x - f.x) * e, f.y + (t.y - f.y) * e)
                }
                _ => target,
            };
            if a.to != Some(target) {
                a.from = Some(if a.to.is_some() { cur } else { target });
                a.to = Some(target);
                a.start = Some(now);
            }
            let sliding = a.start.is_some_and(|s| s.elapsed().as_secs_f32() * 1000. < CARET_SLIDE_MS);
            let typing = a.typed.is_some_and(|t| t.elapsed().as_millis() < CARET_TYPING_MS);
            let base = a.typed.unwrap_or(now);
            let since = base.elapsed().as_millis();
            let ph = (since % 1000) as f32 / 1000.;
            let (op, wake_ms) = if sliding {
                (1., None)
            } else if typing {
                (1., Some(CARET_TYPING_MS - since))
            } else if ph < 0.4 {
                // composer-caret-blink: 0–40% nyala, 40–60% memudar, 60–100% padam (siklus 1 s)
                (1., Some(((0.4 - ph) * 1000.) as u128))
            } else if ph < 0.6 {
                (1. - (ph - 0.4) / 0.2, None)
            } else {
                (0., Some(((1. - ph) * 1000.) as u128 + 1))
            };
            let frame = sliding || (!typing && (0.4..0.6).contains(&ph));
            let wake = wake_ms.map(|ms| now + std::time::Duration::from_millis(ms as u64 + 1));
            let schedule = match (wake, a.wake_at) {
                (Some(w), Some(old)) if old > now && old <= w => None,
                (Some(w), _) => {
                    a.wake_at = Some(w);
                    Some(w)
                }
                _ => None,
            };
            (if sliding { cur } else { target }, op, (frame, schedule))
        });
        q.bounds.origin = bounds.origin + pos;
        q.background = q.background.opacity(opacity);
        window.paint_quad(q);
        let (frame, schedule) = animating;
        if frame {
            window.request_animation_frame();
        } else if let Some(w) = schedule {
            let input = self.input.clone();
            let dur = w.saturating_duration_since(now);
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor().timer(dur).await;
                    cx.update(|_, cx| input.update(cx, |_, cx| cx.notify())).ok();
                })
                .detach();
        }
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let input = self.input.read(cx);
        if input.multiline && input.wrap && input.lang.is_none() && !input.masked && !input.content.is_empty() {
            // Tinggi mengikuti jumlah baris visual pada lebar yang tersedia (bungkus lunak).
            let text = input.content.clone();
            let ts = window.text_style();
            let (font, fsize, lh) = (ts.font(), ts.font_size.to_pixels(window.rem_size()), window.line_height());
            let layout = window.request_measured_layout(style, move |known, avail, window, _cx| {
                let w = known.width.or(match avail.width {
                    AvailableSpace::Definite(w) => Some(w),
                    _ => None,
                });
                let mut h = px(0.);
                for l in text.split('\n') {
                    let run = TextRun { len: l.len(), font: font.clone(), color: black(), background_color: None, underline: None, strikethrough: None };
                    let rows = window
                        .text_system()
                        .shape_text(SharedString::from(l.to_string()), fsize, &[run], w, None)
                        .ok()
                        .and_then(|v| v.into_iter().next())
                        .map(|wl| wl.size(lh).height)
                        .unwrap_or(lh);
                    h += rows.max(lh);
                }
                gpui::size(w.unwrap_or(px(0.)), h)
            });
            return (layout, ());
        }
        let rows = if input.multiline { input.content.split('\n').count().max(1) } else { 1 };
        style.size.height = (window.line_height() * rows as f32).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let content = input.content.clone();
        let selected_range = input.selected_range.clone();
        // Isi kosong: kursor selalu di awal (offset lama bisa basi dan terukur terhadap teks placeholder).
        let cursor = if content.is_empty() { 0 } else { input.cursor_offset() };
        let selected_range = if content.is_empty() { 0..0 } else { selected_range };
        let style = window.text_style();

        let (display_text, text_color) = if content.is_empty() {
            (input.placeholder.clone(), cx.global::<Theme>().colors.fg_subtle)
        } else if input.masked {
            // Topeng sepanjang byte agar offset kursor/seleksi tetap cocok.
            (SharedString::from("*".repeat(content.len())), style.color)
        } else {
            (content, style.color)
        };

        let run = TextRun {
            len: display_text.len(),
            font: style.font(),
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = if let Some(marked_range) = input.marked_range.as_ref() {
            vec![
                TextRun {
                    len: marked_range.start,
                    ..run.clone()
                },
                TextRun {
                    len: marked_range.end - marked_range.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: display_text.len() - marked_range.end,
                    ..run
                },
            ]
            .into_iter()
            .filter(|run| run.len > 0)
            .collect()
        } else {
            vec![run]
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        if input.multiline && input.wrap && input.lang.is_none() && !input.masked && !input.content.is_empty() {
            let lh = window.line_height();
            let width = bounds.size.width;
            let fg = cx.global::<Theme>().colors.fg;
            let mut sel_c = fg;
            sel_c.a = 0.25;
            let left = bounds.left();
            let (mut wlines, mut quads, mut start, mut y) = (vec![], vec![], 0usize, px(0.));
            let mut icons: Vec<IconPaint> = vec![];
            let mut badges: Vec<Bounds<Pixels>> = vec![];
            let mut badge_hb: Vec<gpui::Hitbox> = vec![];
            let icon_spans = |l: &str| -> Vec<(Range<usize>, ChipIcon, gpui::Hsla)> {
                chip_spans(l, &input.chips)
                    .into_iter()
                    .filter_map(|r| {
                        let ic = input.chip_icons.get(&l[r.clone()])?.clone();
                        Some((r.clone(), ic, input.chip_tint.get(&l[r]).copied().unwrap_or(text_color)))
                    })
                    .collect()
            };
            let mut mcursor: Option<PaintQuad> = None;
            let chip_bg = cx.global::<Theme>().colors.active;
            let fg_muted = cx.global::<Theme>().colors.fg_muted;
            // spasi di sisi badge ditampilkan sebagai `n` transparan (lebih lebar dari spasi) = jarak antarbadge
            let gap_spaces = |l: &str, spans: &[(Range<usize>, ChipIcon, gpui::Hsla)]| -> Vec<usize> {
                let mut v: Vec<usize> = vec![];
                for (r, _, _) in spans {
                    if r.start > 0 && l.as_bytes()[r.start - 1] == b' ' {
                        v.push(r.start - 1);
                    }
                    if l.as_bytes().get(r.end) == Some(&b' ') {
                        v.push(r.end);
                    }
                }
                v.sort();
                v.dedup();
                v
            };
            let with_gap = |runs: Vec<TextRun>, gaps: &[usize]| -> Vec<TextRun> {
                if gaps.is_empty() {
                    return runs;
                }
                let mut out = vec![];
                let mut at = 0usize;
                for r in runs {
                    let (a, b) = (at, at + r.len);
                    at = b;
                    let mut pts: Vec<usize> = vec![a, b];
                    for &g in gaps.iter().filter(|&&g| g >= a && g < b) {
                        pts.push(g);
                        pts.push(g + 1);
                    }
                    pts.sort();
                    pts.dedup();
                    for w in pts.windows(2) {
                        let gap = w[1] - w[0] == 1 && gaps.contains(&w[0]);
                        out.push(TextRun { len: w[1] - w[0], color: if gap { gpui::transparent_black() } else { r.color }, ..r.clone() });
                    }
                }
                out
            };
            // Badge yang akan terpotong baris dipindah utuh ke baris berikutnya: spasi sebelumnya diganti `\n` di teks
            // tampilan (panjang byte sama, jadi offset kursor tetap cocok).
            let mut disp = display_text.to_string();
            for _ in 0..16 {
                let mut cut: Option<usize> = None;
                let mut st = 0usize;
                for l in disp.split('\n') {
                    let spans = icon_spans(l);
                    if !spans.is_empty() {
                        let ind = if input.list_continue && list_marker(l).is_some() { font_size * 1.1 } else { px(0.) };
                        let mut shown = l.to_string();
                        for (r, _, _) in &spans {
                            if l.as_bytes()[r.start].is_ascii() {
                                shown.replace_range(r.start..r.start + 1, "W");
                            }
                        }
                        for g in gap_spaces(l, &spans) {
                            shown.replace_range(g..g + 1, "W");
                        }
                        let base = vec![TextRun { len: l.len(), font: style.font(), color: text_color, background_color: None, underline: None, strikethrough: None }];
                        let runs = with_gap(base, &gap_spaces(l, &spans));
                        let wl = window.text_system().shape_text(SharedString::from(shown), font_size, &runs, Some((bounds.size.width - ind).max(px(1.))), None).ok().and_then(|v| v.into_iter().next());
                        if let Some(wl) = wl {
                            for (r, _, _) in &spans {
                                if let (Some(a), Some(e)) = (wl.position_for_index(r.start, lh), wl.position_for_index(r.end, lh))
                                    && a.y != e.y
                                    && r.start > 0
                                    && l.as_bytes()[r.start - 1] == b' '
                                {
                                    cut = Some(st + r.start - 1);
                                    break;
                                }
                            }
                        }
                    }
                    if cut.is_some() {
                        break;
                    }
                    st += l.len() + 1;
                }
                match cut {
                    Some(c) => disp.replace_range(c..c + 1, "\n"),
                    None => break,
                }
            }
            let display_text = disp;
            for l in display_text.split('\n') {
                let end = start + l.len();
                // butir daftar: baris digeser ke dalam; penanda `-`/`*`/`+` digambar sebagai titik bulat (teksnya transparan
                // agar offset tetap cocok), penanda angka diredupkan
                let marker = if input.list_continue { list_marker(l) } else { None };
                let lead = l.len() - l.trim_start_matches(' ').len();
                let bullet = marker.as_ref().is_some_and(|(len, _)| *len == lead + 2 && matches!(l.as_bytes()[lead], b'-' | b'*' | b'+'));
                let ind = if marker.is_some() { font_size * 1.1 } else { px(0.) };
                let left = bounds.left() + ind;
                let width = (bounds.size.width - ind).max(px(1.));
                let run = TextRun { len: l.len(), font: style.font(), color: text_color, background_color: None, underline: None, strikethrough: None };
                // chip berikon: karakter pertama (`@`/`/`) diganti `M` transparan sebagai ruang ikon (panjang byte sama)
                let spans_ic = icon_spans(l);
                let mut shown = l.to_string();
                for (r, _, _) in &spans_ic {
                    if l.as_bytes()[r.start].is_ascii() {
                        shown.replace_range(r.start..r.start + 1, "W");
                    }
                }
                for g in gap_spaces(l, &spans_ic) {
                    shown.replace_range(g..g + 1, "W");
                }
                // chip lampiran: latar `active` pada rentang rujukan
                let mut runs = vec![];
                let mut pos = 0;
                for r in chip_spans(l, &input.chips) {
                    if r.start > pos {
                        runs.push(TextRun { len: r.start - pos, ..run.clone() });
                    }
                    let color = input.chip_tint.get(&l[r.clone()]).copied().unwrap_or(text_color);
                    if spans_ic.iter().any(|(s, _, _)| *s == r) {
                        runs.push(TextRun { len: 1, color: gpui::transparent_black(), ..run.clone() });
                        runs.push(TextRun { len: r.end - r.start - 1, color, ..run.clone() });
                    } else {
                        runs.push(TextRun { len: r.end - r.start, color, background_color: Some(chip_bg), ..run.clone() });
                    }
                    pos = r.end;
                }
                if pos < l.len() || runs.is_empty() {
                    runs.push(TextRun { len: l.len() - pos, ..run.clone() });
                }
                if let Some((mlen, _)) = &marker {
                    // ganti warna rentang penanda (lead..mlen) tanpa mengubah panjang run
                    let mut out = vec![];
                    let mut at = 0usize;
                    for r in runs {
                        let (a, b) = (at, at + r.len);
                        at = b;
                        let cuts = [a, b, lead.clamp(a, b), (*mlen).clamp(a, b)];
                        let mut pts: Vec<usize> = cuts.to_vec();
                        pts.sort();
                        pts.dedup();
                        for w in pts.windows(2) {
                            let in_mark = w[0] >= lead && w[1] <= *mlen;
                            let color = if !in_mark { r.color } else if bullet { gpui::transparent_black() } else { fg_muted };
                            out.push(TextRun { len: w[1] - w[0], color, ..r.clone() });
                        }
                    }
                    runs = out;
                }
                let runs = with_gap(runs, &gap_spaces(l, &spans_ic));
                let wl = window
                    .text_system()
                    .shape_text(SharedString::from(shown), font_size, &runs, Some(width), None)
                    .ok()
                    .and_then(|v| v.into_iter().next());
                let Some(wl) = wl else {
                    start = end + 1;
                    y += lh;
                    continue;
                };
                let h = wl.size(lh).height.max(lh);
                for (r, ic, col) in &spans_ic {
                    // latar badge membulat (bila badge tidak terpotong baris)
                    if let (Some(a), Some(e)) = (wl.position_for_index(r.start, lh), wl.position_for_index(r.end, lh))
                        && a.y == e.y
                    {
                        let pad = font_size * 0.3;
                        let top = bounds.top() + y + a.y + lh * 0.04;
                        // padding kiri ada di dalam ruang ikon `W`; hanya kanan yang memakan spasi (mono) agar jarak antarbadge tetap ada
                        // dijepit ke tepi area teks: di luar itu terpotong (sudut membulat hilang di awal/akhir baris)
                        let bb = Bounds::from_corners(point((left + a.x - pad).max(bounds.left()), top), point((left + e.x + pad).min(bounds.right()), top + lh * 0.92));
                        // latar = warna badge tipis, agar tetap terlihat di tema gelap
                        let mut bg = *col;
                        bg.a = 0.16;
                        quads.push(fill(bb, bg).corner_radii(px(6.)));
                        badges.push(bb);
                    }
                    if let Some(a) = wl.position_for_index(r.start, lh) {
                        // ikon di kiri ruang `W`; sisa lebarnya jadi jarak ke nama
                        let s = font_size * 0.72;
                        let x = left + a.x + font_size * 0.1;
                        let bb = Bounds::new(point(x, bounds.top() + y + a.y + (lh - s) / 2.), size(s, s));
                        match ic {
                            ChipIcon::Image(img) => {
                                icons.push(IconPaint::Image(bb, img.clone()));
                            }
                            ChipIcon::Svg(p) => icons.push(IconPaint::Svg(bb, p.clone(), *col)),
                        }
                    }
                }
                if bullet {
                    if let Some(p) = wl.position_for_index(lead, lh) {
                        let d = font_size * 0.32;
                        let cx0 = left + p.x + font_size * 0.18;
                        let cy0 = bounds.top() + y + p.y + lh / 2. - d / 2.;
                        quads.push(fill(Bounds::new(point(cx0, cy0), size(d, d)), fg).corner_radii(d / 2.));
                    }
                }
                if selected_range.is_empty() {
                    if cursor >= start && cursor <= end && mcursor.is_none() {
                        if let Some(p) = wl.position_for_index(cursor - start, lh) {
                            mcursor = Some(fill(Bounds::new(point(left + p.x, bounds.top() + y + p.y), size(px(2.), lh)), fg));
                        }
                    }
                } else if selected_range.start <= end && selected_range.end >= start {
                    let a = selected_range.start.max(start) - start;
                    let b = selected_range.end.min(end) - start;
                    if let (Some(pa), Some(pb)) = (wl.position_for_index(a, lh), wl.position_for_index(b, lh)) {
                        let extra = if selected_range.end > end { px(4.) } else { px(0.) };
                        let (ta, tb) = (bounds.top() + y + pa.y, bounds.top() + y + pb.y);
                        if pa.y == pb.y {
                            quads.push(fill(Bounds::from_corners(point(left + pa.x, ta), point(left + pb.x + extra, ta + lh)), sel_c));
                        } else {
                            quads.push(fill(Bounds::from_corners(point(left + pa.x, ta), point(left + width, ta + lh)), sel_c));
                            let mut ty = ta + lh;
                            while ty < tb {
                                quads.push(fill(Bounds::from_corners(point(left, ty), point(left + width, ty + lh)), sel_c));
                                ty += lh;
                            }
                            quads.push(fill(Bounds::from_corners(point(left, tb), point(left + pb.x + extra, tb + lh)), sel_c));
                        }
                    }
                }
                wlines.push((start, wl, ind));
                start = end + 1;
                y += h;
            }
            for b in badges {
                badge_hb.push(window.insert_hitbox(b, gpui::HitboxBehavior::Normal));
            }
            return PrepaintState { icons, badges: badge_hb, lines: vec![], wlines, quads, line: None, cursor: mcursor, selection: None };
        }
        if input.multiline && !input.content.is_empty() {
            let lh = window.line_height();
            // Editor kode punya tema sendiri: kursor & seleksi ikut warna teksnya, bukan fg tema UI.
            let fg = if input.lang.is_some() { text_color } else { cx.global::<Theme>().colors.fg };
            let mut sel_c = fg;
            sel_c.a = 0.25;
            let (mut lines, mut quads, mut start) = (vec![], vec![], 0usize);
            let mut mcursor: Option<PaintQuad> = None;
            let lang = input.lang.clone();
            let theme = cx.global::<Theme>().clone();
            let find_q = input.find_query.to_lowercase();
            let find_cur = input.find_current;
            let mut hit_idx = 0usize;
            let mut carry = crate::ui::highlight::Carry::None;
            for (row, l) in display_text.split('\n').enumerate() {
                let end = start + l.len();
                let mut spans = match &lang {
                    Some(lg) => crate::ui::highlight::highlight_line(lg, l, &mut carry, &theme),
                    None => vec![],
                };
                spans.sort_by_key(|s| s.0.start);
                let mk = |len: usize, color, font| TextRun { len, color, font, background_color: None, underline: None, strikethrough: None };
                let (mut lruns, mut pos) = (vec![], 0usize);
                for (r, st) in spans {
                    if r.start < pos || r.end > l.len() || r.start >= r.end {
                        continue;
                    }
                    if r.start > pos {
                        lruns.push(mk(r.start - pos, text_color, style.font()));
                    }
                    let mut f = style.font();
                    if let Some(w) = st.font_weight {
                        f.weight = w;
                    }
                    if let Some(fs) = st.font_style {
                        f.style = fs;
                    }
                    lruns.push(mk(r.end - r.start, st.color.unwrap_or(text_color), f));
                    pos = r.end;
                }
                if pos < l.len() || lruns.is_empty() {
                    lruns.push(mk(l.len() - pos, text_color, style.font()));
                }
                let shaped = window.text_system().shape_line(SharedString::from(l.to_string()), font_size, &lruns, None);
                let top = bounds.top() + lh * row as f32;
                if !find_q.is_empty() {
                    let low = l.to_lowercase();
                    if low.len() == l.len() {
                        let mut from = 0;
                        while let Some(k) = low[from..].find(&find_q) {
                            let a = from + k;
                            let b = a + find_q.len();
                            if l.is_char_boundary(a) && l.is_char_boundary(b) {
                                let bg = if hit_idx == find_cur { theme.colors.warning.opacity(0.6) } else { theme.colors.warning.opacity(0.25) };
                                quads.push(fill(
                                    Bounds::from_corners(
                                        point(bounds.left() + shaped.x_for_index(a), top),
                                        point(bounds.left() + shaped.x_for_index(b), top + lh),
                                    ),
                                    bg,
                                ));
                            }
                            hit_idx += 1;
                            from = a + find_q.len().max(1);
                        }
                    }
                }
                if selected_range.is_empty() {
                    if cursor >= start && cursor <= end && mcursor.is_none() {
                        mcursor = Some(fill(Bounds::new(point(bounds.left() + shaped.x_for_index(cursor - start), top), size(px(2.), lh)), fg));
                    }
                } else if selected_range.start <= end && selected_range.end >= start {
                    let a = selected_range.start.max(start);
                    let b = selected_range.end.min(end);
                    let extra = if selected_range.end > end { px(4.) } else { px(0.) };
                    quads.push(fill(
                        Bounds::from_corners(
                            point(bounds.left() + shaped.x_for_index(a - start), top),
                            point(bounds.left() + shaped.x_for_index(b - start) + extra, top + lh),
                        ),
                        sel_c,
                    ));
                }
                lines.push((start, shaped));
                start = end + 1;
            }
            return PrepaintState { icons: vec![], badges: vec![], lines, wlines: vec![], quads, line: None, cursor: mcursor, selection: None };
        }
        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        let cursor_pos = line.x_for_index(cursor);
        let (selection, cursor) = if selected_range.is_empty() {
            (
                None,
                Some(fill(
                    Bounds::new(
                        point(bounds.left() + cursor_pos, bounds.top()),
                        size(px(2.), bounds.bottom() - bounds.top()),
                    ),
                    cx.global::<Theme>().colors.fg,
                )),
            )
        } else {
            (
                Some(fill(
                    Bounds::from_corners(
                        point(
                            bounds.left() + line.x_for_index(selected_range.start),
                            bounds.top(),
                        ),
                        point(
                            bounds.left() + line.x_for_index(selected_range.end),
                            bounds.bottom(),
                        ),
                    ),
                    { let mut c = cx.global::<Theme>().colors.fg; c.a = 0.25; c },
                )),
                None,
            )
        };
        PrepaintState {
            lines: vec![],
            wlines: vec![],
            icons: vec![],
            badges: vec![],
            quads: vec![],
            line: Some(line),
            cursor,
            selection,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        if prepaint.line.is_none() {
            let lh = window.line_height();
            let focused = focus_handle.is_focused(window);
            for q in prepaint.quads.drain(..) {
                window.paint_quad(q);
            }
            if focused {
                if let Some(c) = prepaint.cursor.take() {
                    self.paint_caret(c, bounds, window, cx);
                }
            }
            for (row, (_, l)) in prepaint.lines.iter().enumerate() {
                let _ = l.paint(point(bounds.left(), bounds.top() + lh * row as f32), lh, gpui::TextAlign::Left, None, window, cx);
            }
            let mut wy = px(0.);
            for (_, wl, ind) in prepaint.wlines.iter() {
                let _ = wl.paint(point(bounds.left() + *ind, bounds.top() + wy), lh, gpui::TextAlign::Left, None, window, cx);
                wy += wl.size(lh).height.max(lh);
            }
            let lines = std::mem::take(&mut prepaint.lines);
            for hb in prepaint.badges.drain(..) {
                window.set_cursor_style(CursorStyle::PointingHand, &hb);
            }
            for ic in prepaint.icons.drain(..) {
                match ic {
                    IconPaint::Image(b, img) => {
                        if let Some(ri) = img.use_render_image(window, cx) {
                            let _ = window.paint_image(b, b, gpui::Corners::all(px(2.)), ri, 0, false);
                        }
                    }
                    IconPaint::Svg(b, p, c) => {
                        let _ = window.paint_svg(b, p, None, gpui::TransformationMatrix::unit(), c, cx);
                    }
                }
            }
            let wlines = std::mem::take(&mut prepaint.wlines);
            self.input.update(cx, |input, _cx| {
                input.last_wrapped = wlines;
                input.last_lines = lines;
                input.last_layout = None;
                input.last_bounds = Some(bounds);
                input.last_lh = Some(lh);
            });
            return;
        }
        if let Some(selection) = prepaint.selection.take() {
            window.paint_quad(selection)
        }
        let line = prepaint.line.take().unwrap();
        line.paint(
            bounds.origin,
            window.line_height(),
            gpui::TextAlign::Left,
            None,
            window,
            cx,
        )
        .unwrap();

        if focus_handle.is_focused(window) {
            LAST_FOCUSED_INPUT.with(|l| *l.borrow_mut() = Some((focus_handle.clone(), bounds)));
        }
        if focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            self.paint_caret(cursor, bounds, window, cx);
        }

        self.input.update(cx, |input, _cx| {
            input.last_wrapped = vec![];
            input.last_lines = vec![(0, line.clone())];
            input.last_layout = Some(line);
            input.last_bounds = Some(bounds);
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.blur_sub.is_none() {
            let fh = self.focus_handle.clone();
            self.blur_sub = Some(cx.on_focus_out(&fh, window, |this, _, _, cx| {
                let v: SharedString = this.text().to_string().into();
                cx.emit(InputBlur(v));
            }));
        }
        let t = cx.global::<Theme>().clone();
        // Tanpa border/ring fokus (kursor menandai fokus); hanya invalid yang memakai warna danger.
        let border = if self.invalid {
            t.colors.danger
        } else {
            t.colors.border_soft
        };
        let el = div()
            .flex()
            .items_center()
            .w_full()
            .when(!self.multiline, |d| {
                if self.bare {
                    d.h(t.rem(self.size.height_rem()))
                } else {
                    d.h(t.rem(self.size.input_height_rem()))
                }
            })
            .when(self.multiline, |d| d.min_h(t.rem(self.min_height_rem.unwrap_or_else(|| self.size.input_height_rem()))).py(t.space(2)).items_start())
            .when(!self.bare, |d| d.px(t.space(3)).border_1().border_color(border).rounded(t.rem(crate::theme::rem::RADIUS_MD)).bg(t.colors.surface))
            .when(self.bare && self.multiline, |d| d.py_0().min_h(t.rem(crate::theme::rem::CONTROL_LG * 1.2)))
            .text_color(if self.lang.is_some() { t.colors.code_fg.unwrap_or(t.colors.fg) } else { t.colors.fg })
            .when(!self.inherit_text_style, |d| {
                d.text_size(t.rem(t.ty(crate::theme::P).size))
                    .line_height(t.rem(t.ty(crate::theme::P).size * t.ty(crate::theme::P).lh))
            })
            .overflow_hidden();
        if self.disabled {
            return el.opacity(0.5).cursor_not_allowed().child(TextElement { input: cx.entity() });
        }
        el.key_context("TextInput")
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::undo_action))
            .on_action(cx.listener(Self::redo_action))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(|this, _: &Submit, w, cx| {
                if this.intercept {
                    cx.emit(InputNav::Enter);
                } else if this.multiline && (this.enter_newline || this.ctrl_enter_sends) {
                    this.insert_newline(w, cx);
                } else {
                    cx.emit(InputSubmit(this.content.clone()))
                }
            }))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::paste_plain))
            .on_action(cx.listener(|this, _: &CtrlSubmit, w, cx| {
                if this.intercept {
                    cx.emit(InputNav::Enter);
                } else if this.multiline && this.enter_newline && !this.ctrl_enter_sends {
                    this.insert_newline(w, cx);
                } else {
                    cx.emit(InputSubmit(this.content.clone()))
                }
            }))
            .on_action(cx.listener(|this, _: &Tab, w, cx| {
                if this.intercept {
                    cx.emit(InputNav::Tab)
                } else if !this.indent_list(false, w, cx) {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(|this, _: &Outdent, w, cx| {
                if !this.indent_list(true, w, cx) {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(|this, _: &Escape, _, cx| if this.intercept { cx.emit(InputNav::Escape) } else { cx.propagate() }))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::word_left))
            .on_action(cx.listener(Self::word_right))
            .on_action(cx.listener(Self::select_word_left))
            .on_action(cx.listener(Self::select_word_right))
            .on_action(cx.listener(Self::delete_word_left))
            .on_action(cx.listener(Self::delete_word_right))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(Self::doc_start))
            .on_action(cx.listener(Self::doc_end))
            .on_action(cx.listener(Self::select_doc_start))
            .on_action(cx.listener(Self::select_doc_end))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_right_down))
            .child(TextElement { input: cx.entity() })
            .children(self.context_menu(&t, cx))
    }
}

/// Dipancarkan setiap isi berubah.
pub struct InputChanged(pub SharedString);
impl gpui::EventEmitter<InputChanged> for TextInput {}

/// Dipancarkan saat Enter ditekan.
pub struct InputSubmit(pub SharedString);
/// Teks panjang ditempel saat `long_paste_attach` aktif.
pub struct InputLongPaste(pub SharedString);
impl gpui::EventEmitter<InputLongPaste> for TextInput {}
/// Berkas (path) dan/atau gambar (mime, byte) yang ditempel dari papan klip saat `files_paste` aktif.
pub struct InputPasteFiles {
    pub paths: Vec<std::path::PathBuf>,
    pub images: Vec<(String, Vec<u8>)>,
}
impl gpui::EventEmitter<InputPasteFiles> for TextInput {}

/// Ambang teks panjang (port pasted-text.ts): > 2000 karakter atau > 30 baris.
/// ↑ (-1) / ↓ (+1) di tepi isi saat `history_nav` aktif: minta pemilik memanggil prompt sebelumnya/berikutnya.
pub struct InputHistory(pub i32);
impl gpui::EventEmitter<InputHistory> for TextInput {}

fn window_focus(s: &TextInput, w: &mut Window, cx: &mut Context<TextInput>) {
    w.focus(&s.focus_handle, cx);
}

/// Chip rujukan lampiran dihapus dari teks (Backspace/Delete): pemilik melepas lampirannya.
pub struct InputChipRemoved(pub SharedString);
/// Badge berikon diklik (teks token lengkap, mis. `@src/main.rs`).
pub struct InputChipClicked(pub SharedString);
impl gpui::EventEmitter<InputChipClicked> for TextInput {}
impl gpui::EventEmitter<InputChipRemoved> for TextInput {}

/// Rentang byte setiap kemunculan chip di `text`, urut dan tidak bertumpuk.
pub fn chip_spans(text: &str, chips: &[SharedString]) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = vec![];
    for c in chips.iter().filter(|c| !c.is_empty()) {
        for (i, _) in text.match_indices(c.as_ref()) {
            out.push(i..i + c.len());
        }
    }
    out.sort_by_key(|r| r.start);
    let mut res: Vec<Range<usize>> = vec![];
    for r in out {
        if res.last().is_none_or(|l| r.start >= l.end) {
            res.push(r);
        }
    }
    res
}

/// Hasil Enter di butir daftar Markdown.
#[derive(Debug, PartialEq, Eq)]
pub enum ListEdit {
    /// Sisipkan baris baru diawali penanda ini (indentasi + `- ` / `2. ` / `- [ ] `).
    Continue(String),
    /// Butir kosong: hapus penanda (keluar dari daftar).
    End,
}

/// Penanda daftar di awal baris: (panjang byte indentasi+penanda, penanda berikutnya tanpa indentasi).
pub fn list_marker(line: &str) -> Option<(usize, String)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let rest = &line[indent..];
    for task in ["- [ ] ", "- [x] ", "- [X] ", "* [ ] ", "* [x] "] {
        if rest.starts_with(task) {
            return Some((indent + task.len(), format!("{}[ ] ", &task[..2])));
        }
    }
    for b in ["- ", "* ", "+ "] {
        if rest.starts_with(b) {
            return Some((indent + 2, b.to_string()));
        }
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits) {
        let sep = rest.as_bytes().get(digits).copied();
        if matches!(sep, Some(b'.') | Some(b')')) && rest.as_bytes().get(digits + 1) == Some(&b' ') {
            let n: u64 = rest[..digits].parse().ok()?;
            return Some((indent + digits + 2, format!("{}{} ", n + 1, sep? as char)));
        }
    }
    None
}

/// Apa yang dilakukan Enter pada `line` dengan kursor di kolom byte `col`; None = bukan butir daftar.
pub fn list_edit(line: &str, col: usize) -> Option<ListEdit> {
    let (len, next) = list_marker(line)?;
    if col < len {
        return None; // kursor di dalam penanda: perilaku biasa
    }
    if line[len..].trim().is_empty() {
        return Some(ListEdit::End);
    }
    let indent = &line[..line.len() - line.trim_start_matches(' ').len()];
    Some(ListEdit::Continue(format!("{indent}{next}")))
}

pub fn is_long_paste(text: &str) -> bool {
    let lines = if text.is_empty() { 0 } else { text.split("\r\n").flat_map(|l| l.split(['\n', '\r'])).count() };
    text.chars().count() > 2000 || lines > 30
}
impl gpui::EventEmitter<InputSubmit> for TextInput {}
/// Fokus keluar dari kolom (nilai saat ini).
pub struct InputBlur(pub SharedString);
impl gpui::EventEmitter<InputBlur> for TextInput {}

impl TextInput {
    pub fn new(cx: &mut Context<Self>, placeholder: impl Into<SharedString>) -> Self {
        let focus_handle = cx.focus_handle();
        INPUT_HANDLES.with(|l| {
            let mut l = l.borrow_mut();
            l.retain(|w| w.upgrade().is_some());
            l.push(focus_handle.downgrade());
        });
        Self {
            focus_handle,
            blur_sub: None,
            content: "".into(),
            placeholder: placeholder.into(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            last_lh: None,
            is_selecting: false,
            size: super::ControlSize::Md,
            invalid: false,
            disabled: false,
            masked: false,
            multiline: false,
            enter_newline: false,
            ctrl_enter_sends: false,
            long_paste_attach: false,
            files_paste: false,
            last_lines: vec![],
            wrap: false,
            last_wrapped: vec![],
            intercept: false,
            bare: false,
            min_height_rem: None,
            lang: None,
            inherit_text_style: false,
            find_query: SharedString::default(),
            find_current: 0,
            undo: vec![],
            redo: vec![],
            last_edit: None,
            smooth_caret: false,
            caret: CaretAnim::default(),
            ctx_menu: None,
            history_nav: false,
            list_continue: false,
            chips: vec![],
            chip_tint: Default::default(),
            chip_icons: Default::default(),
            chip_press: None,
        }
    }
    /// Rentang byte yang aman: dibatasi panjang isi dan batas karakter (rentang IME/seleksi bisa basi setelah set_text).
    fn clamp_range(&self, r: Range<usize>) -> Range<usize> {
        let fix = |mut i: usize| {
            i = i.min(self.content.len());
            while i > 0 && !self.content.is_char_boundary(i) {
                i -= 1;
            }
            i
        };
        let (a, b) = (fix(r.start), fix(r.end));
        a.min(b)..a.max(b)
    }
    pub fn set_placeholder(&mut self, p: impl Into<SharedString>) {
        self.placeholder = p.into();
    }
    /// Posisi kursor (offset byte).
    pub fn caret(&self) -> usize {
        self.cursor_offset()
    }
    /// Ganti isi dan taruh kursor di `caret`.
    pub fn set_text_at(&mut self, text: impl Into<SharedString>, caret: usize, cx: &mut Context<Self>) {
        self.content = text.into();
        let c = caret.min(self.content.len());
        self.selected_range = c..c;
        cx.emit(InputChanged(self.content.clone()));
        cx.notify();
    }
    pub fn text(&self) -> SharedString {
        self.content.clone()
    }
    pub fn set_text(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.content = text.into();
        self.undo.clear();
        self.redo.clear();
        self.last_edit = None;
        let end = self.content.len();
        self.selected_range = end..end;
        self.marked_range = None;
        cx.emit(InputChanged(self.content.clone()));
        cx.notify();
    }
}

/// Pintasan papan ketik input (Ctrl di Windows/Linux, Cmd di macOS).
pub fn bind_keys(cx: &mut App) {
    let mac = cfg!(target_os = "macos");
    let k = |a: &'static str, b: &'static str| if mac { a } else { b };
    let ctx = Some("TextInput");
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, ctx),
        KeyBinding::new("delete", Delete, ctx),
        KeyBinding::new("left", Left, ctx),
        KeyBinding::new("right", Right, ctx),
        KeyBinding::new("shift-left", SelectLeft, ctx),
        KeyBinding::new("shift-right", SelectRight, ctx),
        KeyBinding::new(k("cmd-a", "ctrl-a"), SelectAll, ctx),
        KeyBinding::new(k("cmd-v", "ctrl-v"), Paste, ctx),
        KeyBinding::new(k("cmd-c", "ctrl-c"), Copy, ctx),
        KeyBinding::new(k("cmd-x", "ctrl-x"), Cut, ctx),
        KeyBinding::new(k("cmd-z", "ctrl-z"), Undo, ctx),
        KeyBinding::new(k("cmd-shift-z", "ctrl-shift-z"), Redo, ctx),
        KeyBinding::new("ctrl-y", Redo, ctx),
        KeyBinding::new("home", Home, ctx),
        KeyBinding::new("end", End, ctx),
        KeyBinding::new("enter", Submit, ctx),
        KeyBinding::new("shift-enter", Newline, ctx),
        KeyBinding::new(k("cmd-enter", "ctrl-enter"), CtrlSubmit, ctx),
        KeyBinding::new(k("cmd-shift-v", "ctrl-shift-v"), PastePlain, ctx),
        KeyBinding::new("tab", Tab, ctx),
        KeyBinding::new("shift-tab", Outdent, ctx),
        KeyBinding::new("escape", Escape, ctx),
        KeyBinding::new("up", Up, ctx),
        KeyBinding::new("down", Down, ctx),
        // navigasi/seleksi kata, baris, dan seluruh isi (macOS: Option = kata, Cmd = baris/isi)
        KeyBinding::new(k("alt-left", "ctrl-left"), WordLeft, ctx),
        KeyBinding::new(k("alt-right", "ctrl-right"), WordRight, ctx),
        KeyBinding::new(k("alt-shift-left", "ctrl-shift-left"), SelectWordLeft, ctx),
        KeyBinding::new(k("alt-shift-right", "ctrl-shift-right"), SelectWordRight, ctx),
        KeyBinding::new(k("alt-backspace", "ctrl-backspace"), DeleteWordLeft, ctx),
        KeyBinding::new(k("alt-delete", "ctrl-delete"), DeleteWordRight, ctx),
        KeyBinding::new("shift-home", SelectHome, ctx),
        KeyBinding::new("shift-end", SelectEnd, ctx),
        KeyBinding::new(k("cmd-left", "ctrl-home"), DocStart, ctx),
        KeyBinding::new(k("cmd-right", "ctrl-end"), DocEnd, ctx),
        KeyBinding::new(k("cmd-shift-left", "ctrl-shift-home"), SelectDocStart, ctx),
        KeyBinding::new(k("cmd-shift-right", "ctrl-shift-end"), SelectDocEnd, ctx),
        KeyBinding::new("shift-up", SelectUp, ctx),
        KeyBinding::new("shift-down", SelectDown, ctx),
    ]);
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

#[cfg(test)]
mod paste_tests {
    #[test]
    fn rentang_chip() {
        let chips = vec![super::SharedString::from("[a.png]"), super::SharedString::from("[b.txt]")];
        assert_eq!(super::chip_spans("lihat [a.png] dan [b.txt] [a.png]", &chips), vec![6..13, 18..25, 26..33]);
        assert!(super::chip_spans("tanpa", &chips).is_empty());
    }

    #[test]
    fn daftar_otomatis() {
        use super::{list_edit, ListEdit::*};
        assert_eq!(list_edit("- satu", 6), Some(Continue("- ".into())));
        assert_eq!(list_edit("  * dua", 7), Some(Continue("  * ".into())));
        assert_eq!(list_edit("9. sembilan", 11), Some(Continue("10. ".into())));
        assert_eq!(list_edit("1) a", 4), Some(Continue("2) ".into())));
        assert_eq!(list_edit("- [x] selesai", 13), Some(Continue("- [ ] ".into())));
        assert_eq!(list_edit("- ", 2), Some(End));
        assert_eq!(list_edit("  3. ", 5), Some(End));
        assert_eq!(list_edit("teks biasa", 4), None);
        assert_eq!(list_edit("-tanpa spasi", 5), None);
        assert_eq!(list_edit("2024. tahun", 11), Some(Continue("2025. ".into())));
        assert_eq!(list_edit("- satu", 1), None);
    }

    #[test]
    fn ambang_teks_panjang() {
        assert!(!super::is_long_paste("pendek"));
        assert!(super::is_long_paste(&"a".repeat(2001)));
        assert!(!super::is_long_paste(&"a\n".repeat(29)));
        assert!(super::is_long_paste(&"a\r\n".repeat(31)));
    }
}

thread_local! {
    /// Semua kolom teks yang pernah dibuat (lemah; dibersihkan saat kolom baru dibuat).
    static INPUT_HANDLES: std::cell::RefCell<Vec<gpui::WeakFocusHandle>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Kolom teks yang terakhir digambar dalam keadaan fokus (dipakai pintasan tanpa modifier, mis. numpad).
    static LAST_FOCUSED_INPUT: std::cell::RefCell<Option<(gpui::FocusHandle, gpui::Bounds<gpui::Pixels>)>> = const { std::cell::RefCell::new(None) };
}

/// Apakah fokus keyboard sedang berada di kolom teks (pintasan satu tombol tidak boleh menelan ketikan).
/// Memeriksa semua kolom teks yang hidup, bukan hanya yang terakhir digambar: view yang di-cache GPUI tidak memanggil
/// `paint` lagi sehingga composer yang baru difokuskan bisa belum tercatat (angka 1–5 lalu memicu toggle panel).
pub fn text_input_focused(window: &gpui::Window) -> bool {
    LAST_FOCUSED_INPUT.with(|l| l.borrow().as_ref().is_some_and(|(h, _)| h.is_focused(window)))
        || INPUT_HANDLES.with(|l| l.borrow().iter().any(|w| w.upgrade().is_some_and(|h| h.is_focused(window))))
}

/// Klik di luar kolom teks yang sedang fokus → lepaskan fokusnya (pintasan keyboard kembali aktif). Elemen yang
/// diklik tetap bisa mengambil fokus sendiri sesudahnya (dipanggil di fase capture).
pub fn input_focused_outside(pos: gpui::Point<gpui::Pixels>, window: &gpui::Window) -> bool {
    LAST_FOCUSED_INPUT.with(|l| l.borrow().as_ref().is_some_and(|(h, b)| h.is_focused(window) && !b.contains(&pos)))
}
