//! Markdown — port shell/Markdown.tsx (subset GFM): judul, paragraf, tebal/miring/kode/tautan inline, blok kode,
//! daftar (berurut/tidak, tugas), kutipan, garis, tabel sederhana.
use crate::theme::{rem, Theme, FONT_CODE, H1, H2, H3, H4};
use crate::ui::TypeExt;
use gpui::{div, prelude::*, AnyElement, FontStyle, FontWeight, HighlightStyle, IntoElement, StyledText, UnderlineStyle};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::ops::Range;

#[derive(Default)]
struct Inline {
    text: String,
    hl: Vec<(Range<usize>, HighlightStyle)>,
    bold: usize,
    italic: usize,
    strike: usize,
    link: usize,
    /// URL tautan yang sedang terbuka (hanya http/https yang bisa diklik).
    href: Option<String>,
    links: Vec<(Range<usize>, String)>,
    /// Penghitung blok untuk id elemen yang stabil antar frame.
    seq: usize,
    /// Potongan paragraf bila ada rumus sebaris bertumpuk: teks (+gaya, tautan) dan rumus bergantian.
    segs: Vec<Seg>,
    /// Tema untuk merender rumus sebaris di `take`.
    theme: Option<Theme>,
    /// Seleksi teks (hanya chat): hash isi pesan; `None` = tidak bisa diblok.
    sel_scope: Option<u64>,
}

enum Seg {
    Text(String, Vec<(Range<usize>, HighlightStyle)>, Vec<(Range<usize>, String)>),
    Math(String),
}

/// Potong gaya/tautan ke rentang [a, b) dan geser ke awal potongan.
fn clip<T: Clone>(v: &[(Range<usize>, T)], a: usize, b: usize) -> Vec<(Range<usize>, T)> {
    v.iter().filter(|(r, _)| r.start < b && r.end > a).map(|(r, x)| (r.start.max(a) - a..r.end.min(b) - a, x.clone())).collect()
}

/// Pecah teks menjadi rentang kata (tanpa spasi penutup) + apakah diikuti spasi; `None` = baris baru paksa.
fn words(text: &str) -> Vec<Option<(Range<usize>, bool)>> {
    let mut out = vec![];
    let mut start: Option<usize> = None;
    let mut it = text.char_indices().peekable();
    while let Some((k, c)) = it.next() {
        if c == '\n' {
            if let Some(s) = start.take() {
                out.push(Some((s..k, false)));
            }
            out.push(None);
        } else if c.is_whitespace() {
            if let Some(s) = start.take() {
                out.push(Some((s..k, true)));
            }
        } else if start.is_none() {
            start = Some(k);
        }
    }
    if let Some(s) = start {
        out.push(Some((s..text.len(), false)));
    }
    out
}

fn link_text(id: gpui::ElementId, text: String, hl: Vec<(Range<usize>, HighlightStyle)>, links: Vec<(Range<usize>, String)>) -> AnyElement {
    if links.is_empty() {
        return StyledText::new(text).with_highlights(hl).into_any_element();
    }
    let (ranges, urls): (Vec<_>, Vec<_>) = links.into_iter().unzip();
    gpui::InteractiveText::new(id, StyledText::new(text).with_highlights(hl))
        .on_click(ranges, move |ix, window, cx| {
            if let Some(u) = urls.get(ix) {
                on_link(u, window, cx);
            }
        })
        .into_any_element()
}

/// Klik tautan: berkas lokal langsung dibuka di panel Dokumen; tautan web memunculkan menu tautan.
fn on_link(u: &str, window: &mut gpui::Window, cx: &mut gpui::App) {
    if is_file_link(u) {
        crate::shell::widgets::open_local_file(u, cx);
        return;
    }
    cx.set_global(LinkMenu(Some((u.to_string(), window.mouse_position()))));
    cx.refresh_windows();
}

/// Tautan ke berkas lokal yang ditulis agent (`file:///C:/...` atau `C:\...`), mis. hasil kerja Claude Code/Antigravity.
pub fn is_file_link(href: &str) -> bool {
    let h = href.trim();
    h.get(..7).is_some_and(|p| p.eq_ignore_ascii_case("file://")) || { static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"^[\\/]?[A-Za-z]:[\\/]").expect("regex")); &*RE }.is_match(h)
}

/// Tautan yang diklik di respons model: menu kecil (buka di Browser Zandor / eksternal / salin) di posisi mouse.
/// Port ChatLink.tsx; digambar oleh Root.
#[derive(Clone, Default)]
pub struct LinkMenu(pub Option<(String, gpui::Point<gpui::Pixels>)>);
impl gpui::Global for LinkMenu {}

thread_local! {
    static BASE_DIR: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    static EXISTS: std::cell::RefCell<std::collections::HashMap<String, bool>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Folder kerja untuk menyelesaikan nama berkas relatif (mis. `index.html`) di teks yang dirender sesudahnya.
pub fn set_base_dir(dir: &str) {
    BASE_DIR.with(|b| {
        let mut b = b.borrow_mut();
        if *b != dir {
            *b = dir.to_string();
        }
    });
}

/// Berkas/folder ada di disk (dicache per path agar render per frame tidak menyentuh disk berulang).
fn exists_cached(p: &str) -> bool {
    EXISTS.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 4096 {
            m.clear();
        }
        *m.entry(p.to_string()).or_insert_with(|| std::path::Path::new(p).is_file())
    })
}

const TRAIL: &[char] = &['.', ',', ')', ';', ':', '!', '?', '"', '\'', '`', '*'];

/// Path teks (absolut `C:\...`/`C:/...`, atau relatif terhadap folder kerja) → path absolut bila benar-benar ada.
pub fn resolve_path(s: &str) -> Option<String> {
    let s = s.trim().trim_end_matches(TRAIL);
    if s.is_empty() || s.len() > 400 || s.contains("://") || s.contains('\n') {
        return None;
    }
    let abs = { static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"^[A-Za-z]:[\\/]").expect("regex")); &*RE }.is_match(s);
    let full = if abs {
        s.to_string()
    } else {
        // Relatif: harus tampak seperti nama berkas/jalur (ada ekstensi atau pemisah), bukan kata biasa.
        let plausible = !s.contains(' ') && (s.contains(['/', '\\']) || s.rsplit_once('.').is_some_and(|(a, e)| !a.is_empty() && (1..=6).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphanumeric())));
        let base = BASE_DIR.with(|b| b.borrow().clone());
        if !plausible || base.is_empty() {
            return None;
        }
        std::path::Path::new(&base).join(s.trim_start_matches("./")).to_string_lossy().into_owned()
    };
    exists_cached(&full).then_some(full)
}

/// Pecah teks biasa menjadi potongan (teks, path absolut yang ada di disk). Path boleh berspasi: diambil kandidat
/// terpanjang dari huruf drive lalu dipendekkan per spasi sampai cocok dengan berkas/folder yang ada.
pub fn split_paths(s: &str) -> Vec<(&str, Option<String>)> {
    let re = { static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?:^|[^A-Za-z0-9])([A-Za-z]:[\\/])").expect("regex")); &*RE };
    let mut out = vec![];
    let mut pos = 0;
    while let Some(c) = re.captures(&s[pos..]) {
        let m = c.get(1).expect("grup");
        let start = pos + m.start();
        let tail = &s[start..];
        let mut end = tail.find(['\n', '<', '>', '"', '|', '*', '?', '`']).unwrap_or(tail.len());
        let mut hit = None;
        loop {
            let cand = tail[..end].trim_end_matches(TRAIL);
            if let Some(full) = resolve_path(cand) {
                hit = Some((cand.len(), full));
                break;
            }
            match tail[..end].rfind(' ') {
                Some(k) if k > 3 => end = k,
                _ => break,
            }
        }
        match hit {
            Some((len, full)) => {
                if start > pos {
                    out.push((&s[pos..start], None));
                }
                out.push((&s[start..start + len], Some(full)));
                pos = start + len;
            }
            None => {
                let next = start + 3;
                out.push((&s[pos..next], None));
                pos = next;
            }
        }
    }
    if pos < s.len() {
        out.push((&s[pos..], None));
    }
    out
}

/// Port isWebLink / SAFE_LINK: hanya http(s).
/// Pecah teks menjadi potongan (teks, apakah URL http/https polos).
pub fn split_autolinks(s: &str) -> Vec<(&str, bool)> {
    let mut out = vec![];
    let mut rest = s;
    while let Some(k) = rest.find("http").filter(|_| !rest.is_empty()) {
        let cand = &rest[k..];
        let lower = cand.get(..8).unwrap_or(cand).to_lowercase();
        let ok_start = k == 0 || !rest[..k].chars().last().is_some_and(|c| c.is_alphanumeric());
        if ok_start && (lower.starts_with("https://") || lower.starts_with("http://")) {
            let end = cand.find(|c: char| c.is_whitespace() || c == '<' || c == '>' || c == '"').unwrap_or(cand.len());
            if k > 0 {
                out.push((&rest[..k], false));
            }
            out.push((&cand[..end], true));
            rest = &cand[end..];
        } else {
            let step = k + 4;
            out.push((&rest[..step], false));
            rest = &rest[step..];
        }
    }
    if !rest.is_empty() {
        out.push((rest, false));
    }
    out
}

pub fn is_web_link(href: &str) -> bool {
    let h = href.trim().to_lowercase();
    h.starts_with("http://") || h.starts_with("https://")
}

impl Inline {
    /// Teks yang (bila `path` ada) menjadi tautan berkas: diklik membuka berkas di panel Dokumen.
    fn push_path(&mut self, s: &str, path: Option<String>, t: &Theme, code: bool) {
        match path {
            Some(p) => {
                self.link += 1;
                self.href = Some(p);
                self.push(s, t, code);
                self.link -= 1;
                self.href = None;
            }
            None => self.push(s, t, code),
        }
    }
    fn push_math(&mut self, latex: &str) {
        let text = std::mem::take(&mut self.text);
        let hl = std::mem::take(&mut self.hl);
        let links = std::mem::take(&mut self.links);
        if !text.is_empty() {
            self.segs.push(Seg::Text(text, hl, links));
        }
        self.segs.push(Seg::Math(latex.to_string()));
    }
    /// Paragraf campuran: baris flex-wrap per kata + rumus bertumpuk (pengganti KaTeX inline).
    fn take_mixed(&mut self) -> AnyElement {
        let text = std::mem::take(&mut self.text);
        let hl = std::mem::take(&mut self.hl);
        let links = std::mem::take(&mut self.links);
        if !text.is_empty() {
            self.segs.push(Seg::Text(text, hl, links));
        }
        self.seq += 1;
        if let Some(sc) = self.sel_scope {
            let joined: String = self.segs.iter().filter_map(|g| if let Seg::Text(x, ..) = g { Some(x.as_str()) } else { None }).collect();
            super::text_select::register(sc, self.seq, &joined);
        }
        let Some(t) = self.theme.clone() else {
            self.segs.clear();
            return div().into_any_element();
        };
        let gap = gpui::px(f32::from(t.rem(0.28)));
        let mut row = div().flex().flex_row().flex_wrap().items_center().w_full();
        let mut n = 0usize;
        for seg in std::mem::take(&mut self.segs) {
            match seg {
                Seg::Math(l) => row = row.child(div().flex_none().pr(gap).child(super::math::render_inline(&l, &t))),
                Seg::Text(text, hl, links) => {
                    for w in words(&text) {
                        let Some((r, space)) = w else {
                            row = row.child(div().w_full().h(gpui::px(0.)));
                            continue;
                        };
                        n += 1;
                        let id = gpui::ElementId::Name(format!("md-w-{}-{n}", self.seq).into());
                        let el = link_text(id, text[r.clone()].to_string(), clip(&hl, r.start, r.end), clip(&links, r.start, r.end));
                        row = row.child(div().flex_none().when(space, |d| d.pr(gap)).child(el));
                    }
                }
            }
        }
        row.into_any_element()
    }
    fn push(&mut self, s: &str, t: &Theme, code: bool) {
        let start = self.text.len();
        self.text.push_str(s);
        let r = start..self.text.len();
        if r.is_empty() {
            return;
        }
        let mut h = HighlightStyle::default();
        let mut any = false;
        if self.bold > 0 {
            h.font_weight = Some(FontWeight::SEMIBOLD);
            any = true;
        }
        if self.italic > 0 {
            h.font_style = Some(FontStyle::Italic);
            any = true;
        }
        if self.strike > 0 {
            h.strikethrough = Some(gpui::StrikethroughStyle { thickness: gpui::px(1.), color: None });
            any = true;
        }
        if let Some(u) = self.href.clone().filter(|_| self.link > 0) {
            self.links.push((r.clone(), u));
        }
        if self.link > 0 {
            h.color = Some(t.colors.accent);
            h.underline = Some(UnderlineStyle { thickness: gpui::px(1.), color: Some(t.colors.accent), wavy: false });
            any = true;
        }
        if code {
            h.font_weight = Some(FontWeight::MEDIUM);
            h.color = Some(t.colors.fg);
            any = true;
        }
        if any {
            self.hl.push((r, h));
        }
    }
    fn take(&mut self) -> Option<AnyElement> {
        if !self.segs.is_empty() {
            return Some(self.take_mixed());
        }
        if self.text.trim().is_empty() {
            self.text.clear();
            self.hl.clear();
            self.links.clear();
            return None;
        }
        let text = std::mem::take(&mut self.text);
        let mut hl = std::mem::take(&mut self.hl);
        let links = std::mem::take(&mut self.links);
        self.seq += 1;
        let sel = self.sel_scope.map(|sc| (sc, self.seq));
        if let (Some((sc, seq)), Some(t)) = (sel, self.theme.as_ref()) {
            if let Some(r) = super::text_select::range_for(sc, seq, text.len()) {
                let bg = HighlightStyle { background_color: Some(super::text_select::highlight_color(t.colors.accent)), ..HighlightStyle::default() };
                hl = gpui::combine_highlights(hl, [(r, bg)]).collect();
            }
        }
        let wrap = |layout: gpui::TextLayout, el: AnyElement| match sel {
            Some((sc, seq)) => super::text_select::selectable(sc, seq, &text, layout, el),
            None => el,
        };
        if links.is_empty() {
            let st = StyledText::new(text.clone()).with_highlights(hl);
            let layout = st.layout().clone();
            return Some(wrap(layout, st.into_any_element()));
        }
        use std::hash::{Hash, Hasher};
        let mut hs = std::collections::hash_map::DefaultHasher::new();
        (self.seq, &text).hash(&mut hs);
        let id = gpui::ElementId::Name(format!("md-link-{:x}", hs.finish()).into());
        let (ranges, urls): (Vec<_>, Vec<_>) = links.into_iter().unzip();
        let st = StyledText::new(text.clone()).with_highlights(hl);
        let layout = st.layout().clone();
        let el = gpui::InteractiveText::new(id, st)
            .on_click(ranges, move |ix, window, cx| {
                if let Some(u) = urls.get(ix) {
                    on_link(u, window, cx);
                }
            })
            .into_any_element();
        Some(wrap(layout, el))
    }
}

enum Block {
    Container { kind: Container, children: Vec<AnyElement> },
}
enum Container {
    Root,
    Quote,
    List(Option<u64>),
    Item(String),
}

pub fn markdown(src: &str, t: &Theme, i: &crate::i18n::I18n) -> AnyElement {
    markdown_impl(src, t, i, false)
}

/// Seperti `markdown`, tetapi teksnya bisa diblok dengan mouse dan disalin (jawaban chat).
pub fn markdown_selectable(src: &str, t: &Theme, i: &crate::i18n::I18n) -> AnyElement {
    markdown_impl(src, t, i, true)
}

fn markdown_impl(src: &str, t: &Theme, i: &crate::i18n::I18n, selectable: bool) -> AnyElement {
    let opts = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES | Options::ENABLE_MATH;
    let mut stack: Vec<Block> = vec![Block::Container { kind: Container::Root, children: vec![] }];
    let mut inl = Inline { theme: Some(t.clone()), sel_scope: selectable.then(|| super::text_select::scope_of(src)), ..Inline::default() };
    let mut heading: Option<HeadingLevel> = None;
    let mut code: Option<(String, String)> = None;
    let mut table_row: Vec<AnyElement> = vec![];
    let mut table_rows: Vec<(bool, Vec<AnyElement>)> = vec![];
    // teks polos sel untuk salin/simpan tabel
    let mut text_row: Vec<String> = vec![];
    let mut text_rows: Vec<Vec<String>> = vec![];
    let mut in_head = false;

    fn push_child(stack: &mut [Block], el: AnyElement) {
        if let Some(Block::Container { children, .. }) = stack.last_mut() {
            children.push(el);
        }
    }
    let flush = |inl: &mut Inline, stack: &mut Vec<Block>, heading: Option<HeadingLevel>| {
        if let Some(st) = inl.take() {
            let mut d = div().w_full();
            d = match heading {
                Some(HeadingLevel::H1) => d.typo(t, H1),
                Some(HeadingLevel::H2) => d.typo(t, H2),
                Some(HeadingLevel::H3) => d.typo(t, H3),
                Some(_) => d.typo(t, H4),
                None => d,
            };
            push_child(stack, d.child(st).into_any_element());
        }
    };

    for ev in Parser::new_ext(src, opts) {
        match ev {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    flush(&mut inl, &mut stack, None);
                    heading = Some(level);
                }
                Tag::Paragraph => flush(&mut inl, &mut stack, None),
                Tag::Strong => inl.bold += 1,
                Tag::Emphasis => inl.italic += 1,
                Tag::Strikethrough => inl.strike += 1,
                Tag::Link { dest_url, .. } => {
                    inl.link += 1;
                    inl.href = (is_web_link(&dest_url) || is_file_link(&dest_url)).then(|| dest_url.to_string());
                }
                Tag::CodeBlock(k) => {
                    flush(&mut inl, &mut stack, None);
                    let lang = match k {
                        CodeBlockKind::Fenced(l) => l.to_string(),
                        CodeBlockKind::Indented => String::new(),
                    };
                    code = Some((lang, String::new()));
                }
                Tag::BlockQuote(_) => {
                    flush(&mut inl, &mut stack, None);
                    stack.push(Block::Container { kind: Container::Quote, children: vec![] });
                }
                Tag::List(start) => {
                    flush(&mut inl, &mut stack, None);
                    stack.push(Block::Container { kind: Container::List(start), children: vec![] });
                }
                Tag::Item => {
                    flush(&mut inl, &mut stack, None);
                    let n = match stack.last() {
                        Some(Block::Container { kind: Container::List(Some(s)), children }) => format!("{}.", s + children.len() as u64),
                        _ => "•".into(),
                    };
                    stack.push(Block::Container { kind: Container::Item(n), children: vec![] });
                }
                Tag::TableHead => in_head = true,
                Tag::TableRow | Tag::Table(_) => {}
                Tag::TableCell => {}
                _ => {}
            },
            Event::End(end) => match end {
                TagEnd::Heading(_) => {
                    flush(&mut inl, &mut stack, heading);
                    heading = None;
                }
                TagEnd::Paragraph => flush(&mut inl, &mut stack, None),
                TagEnd::Strong => inl.bold = inl.bold.saturating_sub(1),
                TagEnd::Emphasis => inl.italic = inl.italic.saturating_sub(1),
                TagEnd::Strikethrough => inl.strike = inl.strike.saturating_sub(1),
                TagEnd::Link => {
                    inl.link = inl.link.saturating_sub(1);
                    inl.href = None;
                }
                TagEnd::CodeBlock => {
                    if let Some((lang, body)) = code.take() {
                        let raw = body.trim_end_matches('\n').to_string();
                        let el = if lang.trim().eq_ignore_ascii_case("mermaid") { super::mermaid::block(t, i, &raw) } else { super::rich::code_block(t, i, &lang, &raw) };
                        push_child(&mut stack, el);
                    }
                }
                TagEnd::BlockQuote(_) | TagEnd::List(_) | TagEnd::Item => {
                    flush(&mut inl, &mut stack, None);
                    if let Some(Block::Container { kind, children }) = stack.pop() {
                        let body = div().flex().flex_col().gap(t.space(2)).min_w_0().flex_1().children(children);
                        let el = match kind {
                            Container::Quote => div()
                                .pl(t.space(3))
                                .border_l_2()
                                .border_color(t.colors.border_strong)
                                .text_color(t.colors.fg_muted)
                                .child(body)
                                .into_any_element(),
                            Container::List(_) => div().flex().flex_col().gap(t.space(1)).pl(t.space(1)).child(body).into_any_element(),
                            Container::Item(n) => div()
                                .flex()
                                .gap(t.space(2))
                                .child(div().flex_none().min_w(t.rem(1.)).text_color(t.colors.fg_subtle).child(n))
                                .child(body)
                                .into_any_element(),
                            Container::Root => body.into_any_element(),
                        };
                        push_child(&mut stack, el);
                    }
                }
                TagEnd::TableCell => {
                    text_row.push(inl.text.trim().to_string());
                    table_row.push(inl.take().unwrap_or_else(|| div().into_any_element()));
                }
                TagEnd::TableHead => {
                    table_rows.push((true, std::mem::take(&mut table_row)));
                    text_rows.push(std::mem::take(&mut text_row));
                    in_head = false;
                }
                TagEnd::TableRow => {
                    table_rows.push((in_head, std::mem::take(&mut table_row)));
                    text_rows.push(std::mem::take(&mut text_row));
                }
                TagEnd::Table => {
                    let mut tbl = div().flex().flex_col().w_full().border_1().border_color(t.colors.border_soft).rounded(t.rem(rem::RADIUS_MD));
                    for (head, cells) in table_rows.drain(..) {
                        let row = div()
                            .flex()
                            .border_b_1()
                            .border_color(t.colors.border_soft)
                            .when(head, |d| d.bg(t.colors.raised).font_weight(FontWeight::SEMIBOLD))
                            .children(cells.into_iter().map(|c| div().flex_1().min_w_0().px(t.space(2)).py(t.space(1)).child(c)));
                        tbl = tbl.child(row);
                    }
                    let bar = super::rich::table_bar(t, i, std::mem::take(&mut text_rows));
                    push_child(&mut stack, div().flex().flex_col().gap(t.space(1)).w_full().child(bar).child(tbl).into_any_element());
                }
                _ => {}
            },
            Event::Text(s) => {
                if let Some((_, body)) = code.as_mut() {
                    body.push_str(&s);
                } else if inl.link > 0 {
                    inl.push(&s, t, false);
                } else {
                    // tautan polos (autolink GFM) di teks biasa
                    for (piece, url) in split_autolinks(&s) {
                        if url {
                            inl.link += 1;
                            inl.href = Some(piece.trim_end_matches(['.', ',', ')', ';', ':', '!', '?']).to_string());
                            let core = inl.href.clone().unwrap_or_default();
                            inl.push(&core, t, false);
                            inl.link -= 1;
                            inl.href = None;
                            inl.push(&piece[core.len()..], t, false);
                        } else {
                            for (seg, path) in split_paths(piece) {
                                inl.push_path(seg, path, t, false);
                            }
                        }
                    }
                }
            }
            Event::Code(s) if inl.link == 0 => {
                let path = resolve_path(&s);
                inl.push_path(&s, path, t, true);
            }
            Event::Code(s) => inl.push(&s, t, true),
            Event::InlineMath(s) if super::math::is_structural(&s) => inl.push_math(&s),
            Event::InlineMath(s) => {
                inl.italic += 1;
                inl.push(&super::math::inline_text(&s), t, false);
                inl.italic -= 1;
            }
            Event::DisplayMath(s) => {
                flush(&mut inl, &mut stack, None);
                let bar = super::rich::math_bar(t, i, &s);
                push_child(&mut stack, div().flex().flex_col().w_full().child(bar).child(super::math::render_block(&s, t)).into_any_element());
            }
            Event::SoftBreak => inl.push(" ", t, false),
            Event::HardBreak => inl.push("\n", t, false),
            Event::Rule => {
                flush(&mut inl, &mut stack, None);
                push_child(&mut stack, div().h(gpui::px(1.)).w_full().bg(t.colors.border).into_any_element());
            }
            Event::TaskListMarker(done) => inl.push(if done { "☑ " } else { "☐ " }, t, false),
            Event::Html(s) | Event::InlineHtml(s) => inl.push(&s, t, false),
            _ => {}
        }
    }
    flush(&mut inl, &mut stack, None);
    while stack.len() > 1 {
        if let Some(Block::Container { children, .. }) = stack.pop() {
            for c in children {
                push_child(&mut stack, c);
            }
        }
    }
    let Some(Block::Container { children, .. }) = stack.pop() else { return div().into_any_element() };
    div().flex().flex_col().gap(t.space(2)).w_full().min_w_0().children(children).into_any_element()
}

#[cfg(test)]
mod link_tests {
    #[test]
    fn tautan_berkas_lokal() {
        assert!(super::is_file_link("file:///C:/a%20b/x.md") && super::is_file_link(r"C:\x\y.md") && super::is_file_link("D:/y.md") && super::is_file_link("/C:/Users/u/a.md"));
        assert!(!super::is_file_link("https://a.b") && !super::is_file_link("docs/a.md") && !super::is_file_link("javascript:x"));
    }

    #[test]
    fn autolink_dan_web_link() {
        let v = super::split_autolinks("lihat https://a.id/x. dan httpx lalu http://b.c");
        assert_eq!(v, vec![("lihat ", false), ("https://a.id/x.", true), (" dan http", false), ("x lalu ", false), ("http://b.c", true)]);
        assert!(super::is_web_link("HTTPS://x") && !super::is_web_link("javascript:alert(1)") && !super::is_web_link("file:///c"));
    }
}

#[cfg(test)]
mod word_tests {
    #[test]
    fn pecah_kata() {
        let v = super::words("a bc\nd ");
        assert_eq!(v, vec![Some((0..1, true)), Some((2..4, false)), None, Some((5..6, true))]);
        let hl = vec![(1..5, 7u8)];
        assert_eq!(super::clip(&hl, 2, 4), vec![(0..2, 7u8)]);
        assert_eq!(super::clip(&hl, 5, 6), vec![]);
    }
}

#[cfg(test)]
mod path_link_tests {
    use super::*;

    #[test]
    fn path_berspasi_dan_nama_relatif_jadi_tautan() {
        let dir = std::env::temp_dir().join("zandor md path test");
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("index.html");
        std::fs::write(&f, "x").unwrap();
        let full = f.to_string_lossy().into_owned();
        let text = format!("Berkas {full} — 1 berkas.");
        let parts = split_paths(&text);
        assert!(parts.iter().any(|(s, p)| *s == full && p.as_deref() == Some(full.as_str())), "{parts:?}");
        assert!(split_paths(r"C:\tidak\ada.txt").iter().all(|(_, p)| p.is_none()));
        set_base_dir(&dir.to_string_lossy());
        assert_eq!(resolve_path("index.html").as_deref(), Some(full.as_str()));
        assert_eq!(resolve_path("halo"), None);
        set_base_dir("");
    }
}
