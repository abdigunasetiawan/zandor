//! Aset tertanam (ikon SVG, font) — dibundel ke dalam binary.
use gpui::{AssetSource, Result, SharedString};
use rust_embed::RustEmbed;
use std::borrow::Cow;

#[derive(RustEmbed)]
#[folder = "assets"]
#[include = "icons/**/*"]
#[include = "fonts/**/*"]
pub struct Assets;

/// Daftarkan font bundel (Inter, IBM Plex Mono, JetBrainsMono Nerd Font Mono, Fira Code, Plus Jakarta Sans, JetBrains Mono; OFL) ke sistem teks GPUI.
pub fn load_fonts(cx: &mut gpui::App) {
    let fonts: Vec<Cow<'static, [u8]>> = Assets::iter()
        .filter(|p| p.starts_with("fonts/") && p.ends_with(".ttf"))
        .filter_map(|p| Assets::get(&p).map(|f| f.data))
        .collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        eprintln!("gagal memuat font bundel: {e}");
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(Self::get(path).map(|f| f.data))
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Self::iter()
            .filter(|p| p.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::Assets;

    #[test]
    fn bundled_fonts_tertanam_dan_valid() {
        let expected_ttfs = [
            "fonts/IBMPlexMono-Regular.ttf",
            "fonts/IBMPlexMono-Medium.ttf",
            "fonts/IBMPlexMono-SemiBold.ttf",
            "fonts/IBMPlexMono-Bold.ttf",
            "fonts/IBMPlexMono-Italic.ttf",
            "fonts/IBMPlexMono-BoldItalic.ttf",
            "fonts/JetBrainsMonoNerdFontMono-Regular.ttf",
            "fonts/JetBrainsMonoNerdFontMono-Bold.ttf",
        ];
        for path in expected_ttfs {
            let file = Assets::get(path).unwrap_or_else(|| panic!("aset font hilang: {path}"));
            assert!(file.data.len() > 100_000, "ukuran font terlalu kecil: {path}");
            let magic = &file.data[..4];
            assert!(magic == b"\x00\x01\x00\x00" || magic == b"OTTO", "header TTF/OTF tidak valid: {path}");
        }
        assert!(Assets::get("fonts/OFL-IBMPlexMono.txt").is_some());
        assert!(Assets::get("fonts/OFL-JetBrainsMonoNerdFont.txt").is_some());
    }
}
