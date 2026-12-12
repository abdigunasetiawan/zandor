//! Draf composer per sesi dan rujukan lampiran di teks.
//!
//! - Setiap sesi punya draf sendiri (teks + lampiran). Pindah sesi menyimpan draf lama dan memuat draf sesi tujuan;
//!   draf disimpan ke prefs (tertunda) sehingga tetap ada setelah Zandor dibuka ulang. Lampiran `data:` (gambar/teks
//!   tempelan) hanya disimpan di memori agar berkas prefs tetap kecil.
//! - Lampiran yang ditambahkan menyisipkan rujukan `[nama]` di posisi kursor; rujukan dirender sebagai chip oleh
//!   `TextInput::chips`, satu Backspace menghapusnya sekaligus melepas lampirannya, dan menghapus kartu lampiran juga
//!   menghapus rujukannya dari teks.
use super::ChatPanel;
use crate::core::attachments::FileAttachment;
use crate::core::chat_store::{read_pref, write_pref};
use gpui::{Context, SharedString};
use std::collections::HashMap;
use std::time::Duration;

/// Kunci draf halaman sesi baru (belum ada sesi).
pub const NEW: &str = "__new__";
const PREF: &str = "zandor.composerDrafts";
const MAX_DRAFTS: usize = 200;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub text: String,
    pub files: Vec<FileAttachment>,
}

impl Draft {
    fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.files.is_empty()
    }
}

/// Nama tampilan lampiran (nama berkas, atau bagian akhir path/URL).
pub fn att_name(f: &FileAttachment) -> String {
    f.filename.clone().unwrap_or_else(|| {
        let p = crate::core::attachments::path_from_file_url(&f.url).unwrap_or_else(|| f.url.clone());
        p.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or("").to_string()
    })
}

/// Rujukan lampiran di teks prompt.
/// Badge lampiran di composer: `@` (digambar sebagai ikon) + nama berkas, dipendekkan bila panjang.
pub fn is_image(f: &FileAttachment) -> bool {
    f.mime.starts_with("image/")
}

/// Gambar lampiran (data: atau file:) untuk thumbnail badge.
fn image_thumb(f: &FileAttachment) -> Option<std::sync::Arc<gpui::Image>> {
    let bytes = if let Some(rest) = f.url.strip_prefix("data:") {
        rest.split_once(',').and_then(|(_, b)| crate::core::gradient::b64_decode(b))?
    } else {
        let p = crate::core::attachments::path_from_file_url(&f.url)?;
        crate::files::read_limited(std::path::Path::new(&p), 20 * 1024 * 1024).ok()?
    };
    // Ikon badge hanya ±1rem: perkecil ke 64 px dulu (dulu bitmap resolusi penuh tertahan di cache aset GPUI).
    if f.mime != "image/svg+xml" {
        let img = image::load_from_memory(&bytes).ok()?.thumbnail(64, 64);
        let mut png = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
        return Some(std::sync::Arc::new(gpui::Image::from_bytes(gpui::ImageFormat::Png, png)));
    }
    let fmt = match f.mime.as_str() {
        "image/png" => gpui::ImageFormat::Png,
        "image/jpeg" | "image/jpg" => gpui::ImageFormat::Jpeg,
        "image/gif" => gpui::ImageFormat::Gif,
        "image/webp" => gpui::ImageFormat::Webp,
        "image/svg+xml" => gpui::ImageFormat::Svg,
        "image/bmp" => gpui::ImageFormat::Bmp,
        _ => return None,
    };
    Some(std::sync::Arc::new(gpui::Image::from_bytes(fmt, bytes)))
}

pub fn citation(f: &FileAttachment) -> String {
    format!("@{}", short_name(&att_name(f)))
}

/// Pendekkan nama panjang: awal nama + `…` + akhir (ekstensi tetap terlihat).
fn short_name(n: &str) -> String {
    let ch: Vec<char> = n.chars().collect();
    if ch.len() <= 28 {
        return n.to_string();
    }
    let head: String = ch[..18].iter().collect();
    let tail: String = ch[ch.len() - 8..].iter().collect();
    format!("{head}…{tail}")
}

/// Sisipkan `cite` di `caret` dengan spasi pemisah seperlunya; hasil (teks baru, kursor baru).
pub fn insert_citation(text: &str, caret: usize, cite: &str) -> (String, usize) {
    let mut c = caret.min(text.len());
    while !text.is_char_boundary(c) {
        c -= 1;
    }
    let (a, b) = text.split_at(c);
    let lead = if a.is_empty() || a.ends_with(char::is_whitespace) { "" } else { " " };
    let tail = if b.starts_with(char::is_whitespace) { "" } else { " " };
    let ins = format!("{lead}{cite}{tail}");
    (format!("{a}{ins}{b}"), c + ins.len())
}

/// Hapus kemunculan pertama `cite` beserta satu spasi pengikutnya; None bila tidak ada.
pub fn remove_citation(text: &str, cite: &str) -> Option<String> {
    let i = text.find(cite)?;
    let mut end = i + cite.len();
    if text[end..].starts_with(' ') {
        end += 1;
    } else if i > 0 && text[..i].ends_with(' ') {
        return Some(format!("{}{}", &text[..i - 1], &text[end..]));
    }
    Some(format!("{}{}", &text[..i], &text[end..]))
}

fn to_json(drafts: &HashMap<String, Draft>) -> String {
    let mut m = serde_json::Map::new();
    for (k, d) in drafts.iter().take(MAX_DRAFTS) {
        let files: Vec<_> = d
            .files
            .iter()
            .filter(|f| !f.url.starts_with("data:"))
            .map(|f| serde_json::json!({ "mime": f.mime, "url": f.url, "filename": f.filename }))
            .collect();
        if d.text.trim().is_empty() && files.is_empty() {
            continue;
        }
        m.insert(k.clone(), serde_json::json!({ "text": d.text, "files": files }));
    }
    serde_json::Value::Object(m).to_string()
}

fn from_json(raw: &str) -> HashMap<String, Draft> {
    let Ok(serde_json::Value::Object(m)) = serde_json::from_str::<serde_json::Value>(raw) else { return HashMap::new() };
    m.into_iter()
        .map(|(k, v)| {
            let text = v.get("text").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let files = v
                .get("files")
                .and_then(|x| x.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|f| {
                            Some(FileAttachment {
                                mime: f.get("mime")?.as_str()?.to_string(),
                                url: f.get("url")?.as_str()?.to_string(),
                                filename: f.get("filename").and_then(|x| x.as_str()).map(str::to_string),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            (k, Draft { text, files })
        })
        .collect()
}

pub fn load() -> HashMap<String, Draft> {
    read_pref(PREF).map(|r| from_json(&r)).unwrap_or_default()
}

impl ChatPanel {
    fn draft_key_now(&self, cx: &gpui::App) -> String {
        self.current(cx).map(|c| c.1).unwrap_or_else(|| NEW.to_string())
    }

    /// Dipanggil tiap render: bila sesi aktif berganti, simpan draf lama lalu muat draf sesi tujuan.
    pub(super) fn swap_draft(&mut self, cx: &mut Context<Self>) {
        let key = self.draft_key_now(cx);
        if self.draft_key.as_deref() == Some(key.as_str()) {
            return;
        }
        let first = self.draft_key.is_none();
        if !first {
            self.store_draft(cx);
        }
        self.draft_key = Some(key.clone());
        let d = self.drafts.get(&key).cloned().unwrap_or_default();
        let cur_text = self.input.read(cx).text().to_string();
        // Saat pertama dibuka composer mungkin sudah berisi (mis. diisi sebelum render pertama): jangan ditimpa draf kosong.
        if first && d.is_empty() && !cur_text.is_empty() {
            return;
        }
        self.assist.files = d.files;
        self.assist.picked.clear();
        self.assist.mentions.clear();
        self.hist = None;
        if cur_text != d.text {
            self.input.update(cx, |i, cx| i.set_text(d.text, cx));
        }
    }

    /// Salin isi composer saat ini ke draf sesi aktif (memori), lalu jadwalkan simpan ke prefs.
    fn store_draft(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.draft_key.clone() else { return };
        let d = Draft { text: self.input.read(cx).text().to_string(), files: self.assist.files.clone() };
        if d.is_empty() {
            self.drafts.remove(&key);
        } else {
            self.drafts.insert(key, d);
        }
        self.persist_drafts(cx);
    }

    pub(super) fn draft_changed(&mut self, cx: &mut Context<Self>) {
        if self.draft_key.is_some() {
            self.store_draft(cx);
        }
    }

    /// Simpan ke prefs setelah 800 ms tanpa perubahan (tidak menulis berkas di setiap ketukan).
    fn persist_drafts(&mut self, cx: &mut Context<Self>) {
        self.draft_gen += 1;
        let g = self.draft_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(800)).await;
            this.update(cx, |s, _| {
                if s.draft_gen == g {
                    write_pref(PREF, &to_json(&s.drafts));
                }
            })
            .ok();
        })
        .detach();
    }

    /// Tambah lampiran (tanpa duplikat). `cite` = sisipkan rujukan `[nama]` di posisi kursor.
    pub(super) fn add_attachment(&mut self, a: FileAttachment, cite: bool, cx: &mut Context<Self>) {
        if self.assist.files.iter().any(|f| f.url == a.url) {
            return;
        }
        let c = citation(&a);
        // gambar (pola T3 Code): kartu thumbnail selalu tampil; badge sebaris hanya bila composer sudah berisi teks
        let cite = cite && (!is_image(&a) || !self.input.read(cx).text().trim().is_empty());
        self.assist.files.push(a);
        if cite {
            let (text, caret) = {
                let inp = self.input.read(cx);
                insert_citation(&inp.text(), inp.caret(), &c)
            };
            self.input.update(cx, |i, cx| i.set_text_at(text, caret, cx));
        }
        self.sync_chips(cx);
        self.draft_changed(cx);
        cx.notify();
    }

    /// Lepas lampiran ke-`n` dan hapus rujukannya dari teks.
    pub(super) fn remove_attachment(&mut self, n: usize, cx: &mut Context<Self>) {
        if n >= self.assist.files.len() {
            return;
        }
        let f = self.assist.files.remove(n);
        let text = self.input.read(cx).text().to_string();
        if let Some(next) = remove_citation(&text, &citation(&f)) {
            let caret = self.input.read(cx).caret().min(next.len());
            self.input.update(cx, |i, cx| i.set_text_at(next, caret, cx));
        }
        self.sync_chips(cx);
        self.draft_changed(cx);
        cx.notify();
    }

    /// Chip dihapus dari teks dengan Backspace/Delete: lepas lampiran yang dirujuknya.
    pub(super) fn chip_removed(&mut self, chip: &SharedString, cx: &mut Context<Self>) {
        let text = self.input.read(cx).text().to_string();
        // lampiran yang sama masih dirujuk di tempat lain: biarkan
        if text.contains(chip.as_ref()) {
            return;
        }
        if let Some(n) = self.assist.files.iter().position(|f| citation(f) == chip.as_ref()) {
            self.assist.files.remove(n);
        }
        self.sync_chips(cx);
        self.draft_changed(cx);
        cx.notify();
    }

    /// Samakan daftar chip `TextInput` dengan lampiran saat ini.
    pub(super) fn sync_chips(&mut self, cx: &mut Context<Self>) {
        let text = self.input.read(cx).text().to_string();
        // token pilihan yang sudah dihapus dari teks tidak lagi disorot
        self.assist.picked.retain(|(t, _)| text.contains(t.as_str()));
        // badge berkas dihapus dari teks: lampirannya ikut dilepas
        let gone: Vec<String> = self.assist.mentions.iter().filter(|(t, _, _)| !text.contains(t.as_str())).map(|(_, u, _)| u.clone()).collect();
        if !gone.is_empty() {
            self.assist.mentions.retain(|(t, _, _)| text.contains(t.as_str()));
            self.assist.files.retain(|f| !gone.contains(&f.url));
        }
        // badge lampiran hilang dari teks (mis. Ctrl+A lalu hapus): lampirannya ikut dilepas
        let mentioned: Vec<String> = self.assist.mentions.iter().map(|(_, u, _)| u.clone()).collect();
        self.assist.files.retain(|f| is_image(f) || mentioned.contains(&f.url) || text.contains(&citation(f)));
        let c = cx.global::<crate::theme::Theme>().colors.clone();
        let mut chips: Vec<SharedString> = self.assist.files.iter().map(|f| citation(f).into()).collect();
        let mut tint = std::collections::HashMap::new();
        let mut icons = std::collections::HashMap::new();
        // lampiran: badge biru berikon tipe berkas
        // Thumbnail lampiran yang sudah dilepas dari composer tidak ditahan lagi.
        let urls: std::collections::HashSet<String> = self.assist.files.iter().map(|f| f.url.clone()).collect();
        self.assist.thumbs.retain(|u, _| urls.contains(u));
        for f in self.assist.files.clone().iter() {
            let c_ = SharedString::from(citation(f));
            // gambar: thumbnail gambar itu sendiri sebagai ikon badge (seperti T3 Code)
            let thumb = if is_image(f) { self.assist.thumbs.entry(f.url.clone()).or_insert_with(|| image_thumb(f)).clone() } else { None };
            let ic = thumb.map(crate::ui::text_input::ChipIcon::Image).or_else(|| crate::shell::file_icons::file_icon_image(&att_name(f)).map(crate::ui::text_input::ChipIcon::Image)).unwrap_or_else(|| crate::ui::text_input::ChipIcon::Svg("icons/file.svg".into()));
            tint.insert(c_.clone(), c.focus);
            icons.insert(c_, ic);
        }
        for (tok, kind) in &self.assist.picked {
            chips.push(tok.clone().into());
            use crate::ui::text_input::ChipIcon;
            let ic = match kind {
                super::composer_assist::PickKind::File => {
                    let base = tok.trim_start_matches('@').rsplit('/').next().unwrap_or(tok);
                    crate::shell::file_icons::file_icon_image(base).map(ChipIcon::Image).unwrap_or_else(|| ChipIcon::Svg("icons/file.svg".into()))
                }
                super::composer_assist::PickKind::Command => ChipIcon::Svg("icons/wrench.svg".into()),
                super::composer_assist::PickKind::Skill => ChipIcon::Svg("icons/brain.svg".into()),
            };
            icons.insert(SharedString::from(tok.clone()), ic);
            tint.insert(SharedString::from(tok.clone()), match kind {
                super::composer_assist::PickKind::File => c.accent,
                super::composer_assist::PickKind::Command => c.success,
                super::composer_assist::PickKind::Skill => c.warning,
            });
        }
        let same = {
            let inp = self.input.read(cx);
            inp.chips == chips && inp.chip_tint == tint && inp.chip_icons.len() == icons.len()
        };
        if !same {
            self.input.update(cx, |i, cx| {
                i.chips = chips;
                i.chip_tint = tint;
                i.chip_icons = icons;
                cx.notify();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn att(name: &str) -> FileAttachment {
        FileAttachment { mime: "image/png".into(), url: format!("file:///C:/x/{name}"), filename: None }
    }

    #[test]
    fn sisip_dan_hapus_rujukan() {
        assert_eq!(insert_citation("", 0, "[a.png]"), ("[a.png] ".into(), 8));
        assert_eq!(insert_citation("lihat", 5, "[a.png]"), ("lihat [a.png] ".into(), 14));
        assert_eq!(insert_citation("lihat ini", 6, "[a.png]"), ("lihat [a.png] ini".into(), 14));
        assert_eq!(remove_citation("lihat [a.png] ini", "[a.png]"), Some("lihat ini".into()));
        assert_eq!(remove_citation("lihat [a.png]", "[a.png]"), Some("lihat".into()));
        assert_eq!(remove_citation("tanpa", "[a.png]"), None);
        assert_eq!(citation(&att("a.png")), "@a.png");
        assert_eq!(citation(&att("Soal_dan_Jawaban_Model_dan_Simulasi.pdf")), "@Soal_dan_Jawaban_M…lasi.pdf");
    }

    #[test]
    fn draf_tersimpan_tanpa_data_url() {
        let mut m = HashMap::new();
        let mut img = att("b.png");
        img.url = "data:image/png;base64,AAAA".into();
        m.insert("s1".to_string(), Draft { text: "halo".into(), files: vec![att("a.png"), img] });
        m.insert("s2".to_string(), Draft::default());
        let back = from_json(&to_json(&m));
        assert_eq!(back.len(), 1);
        assert_eq!(back["s1"].text, "halo");
        assert_eq!(back["s1"].files, vec![att("a.png")]);
    }
}
