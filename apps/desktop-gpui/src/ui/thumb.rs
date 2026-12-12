//! Thumbnail gambar berkas lokal dengan cache LRU berbatas.
//!
//! `gpui::img(PathBuf)` mendekode gambar dalam resolusi penuh lalu menyimpannya di sistem aset GPUI **selamanya**
//! (tidak ada penggusuran). Satu tangkapan layar 4K = ±33 MB RGBA, jadi setiap lampiran yang pernah tampil di chat
//! menambah RAM permanen. Di sini gambar didekode di latar, diperkecil ke `max_px` sisi terpanjang, dan disimpan di
//! cache berbatas `BUDGET` byte; yang paling lama tidak dipakai dibuang beserta teksturnya di atlas GPU.
use gpui::{App, AppContext, ImageCacheError, ImageSource, RenderImage, Window};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

/// Sisi terpanjang thumbnail besar (gambar di gelembung pesan / galeri lampiran, ±20rem pada skala 2×).
pub const LARGE: u32 = 800;
/// Sisi terpanjang thumbnail kecil (kartu lampiran di composer).
pub const SMALL: u32 = 192;
/// Total byte piksel hasil dekode yang boleh tertahan.
const BUDGET: usize = 48 * 1024 * 1024;
const RETRY: std::time::Duration = std::time::Duration::from_secs(3);

enum Slot {
    Loading,
    Ready(Arc<RenderImage>, usize),
    /// Gagal + waktunya: dicoba lagi setelah `RETRY` (berkas lampiran bisa baru disalin sesudah render pertama).
    Failed(Arc<std::io::Error>, std::time::Instant),
}

#[derive(Default)]
struct Cache {
    slots: HashMap<(String, u32), (Slot, u64)>,
    tick: u64,
    bytes: usize,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

/// Sumber gambar untuk `gpui::img(...)`: thumbnail `path` dengan sisi terpanjang ≤ `max_px`.
pub fn source(path: impl Into<String>, max_px: u32) -> ImageSource {
    let path = path.into();
    ImageSource::Custom(Arc::new(move |window, cx| load(&path, max_px, window, cx)))
}

fn load(path: &str, max_px: u32, _window: &mut Window, cx: &mut App) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
    let key = (path.to_string(), max_px);
    // `Some(r)` = jawab dari cache (r = None berarti masih dimuat); `None` = perlu (ulang) dekode.
    let hit: Option<Option<Result<Arc<RenderImage>, ImageCacheError>>> = CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.tick += 1;
        let tick = c.tick;
        let (slot, used) = c.slots.get_mut(&key)?;
        *used = tick;
        match slot {
            Slot::Loading => Some(None),
            Slot::Ready(img, _) => Some(Some(Ok(img.clone()))),
            Slot::Failed(_, at) if at.elapsed() >= RETRY => None,
            Slot::Failed(e, _) => Some(Some(Err(ImageCacheError::Io(e.clone())))),
        }
    });
    if let Some(r) = hit {
        return r;
    }
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        let tick = c.tick;
        c.slots.insert(key.clone(), (Slot::Loading, tick));
    });
    let task = cx.background_spawn({
        let path = key.0.clone();
        async move { decode(&path, max_px) }
    });
    cx.spawn(async move |cx| {
        let r = task.await;
        cx.update(|cx| {
            let evicted = CACHE.with(|c| {
                let mut c = c.borrow_mut();
                let slot = match r {
                    Ok(img) => {
                        let n = image_bytes(&img);
                        c.bytes += n;
                        Slot::Ready(img, n)
                    }
                    Err(e) => Slot::Failed(Arc::new(e), std::time::Instant::now()),
                };
                // Slot bisa sudah dibuang saat dekode berjalan: tetap simpan, hasilnya segera dipakai render berikutnya.
                let tick = c.tick;
                c.slots.insert(key, (slot, tick));
                evict(&mut c, BUDGET)
            });
            for img in evicted {
                cx.drop_image(img, None);
            }
            cx.refresh_windows();
        });
    })
    .detach();
    None
}

fn image_bytes(img: &RenderImage) -> usize {
    (0..img.frame_count()).map(|i| img.as_bytes(i).map_or(0, <[u8]>::len)).sum()
}

/// Buang entri siap yang paling lama tidak dipakai sampai total ≤ `budget` (entri terbaru selalu dipertahankan).
fn evict(c: &mut Cache, budget: usize) -> Vec<Arc<RenderImage>> {
    let mut out = vec![];
    while c.bytes > budget {
        let ready = c.slots.iter().filter(|(_, (s, _))| matches!(s, Slot::Ready(..))).count();
        if ready <= 1 {
            break;
        }
        let Some(oldest) = c.slots.iter().filter(|(_, (s, _))| matches!(s, Slot::Ready(..))).min_by_key(|(_, (_, used))| *used).map(|(k, _)| k.clone()) else {
            break;
        };
        if let Some((Slot::Ready(img, n), _)) = c.slots.remove(&oldest) {
            c.bytes = c.bytes.saturating_sub(n);
            out.push(img);
        }
    }
    out
}

/// Dekode + perkecil (mengikuti orientasi EXIF), keluaran BGRA seperti dekoder bawaan GPUI.
fn decode(path: &str, max_px: u32) -> std::io::Result<Arc<RenderImage>> {
    use image::ImageDecoder;
    let other = |e: image::ImageError| std::io::Error::other(e.to_string());
    let mut decoder = image::ImageReader::open(path)?.with_guessed_format()?.into_decoder().map_err(other)?;
    let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = image::DynamicImage::from_decoder(decoder).map_err(other)?;
    img.apply_orientation(orientation);
    let (w, h) = (img.width(), img.height());
    if w.max(h) > max_px {
        let s = max_px as f32 / w.max(h) as f32;
        img = img.thumbnail(((w as f32 * s).round() as u32).max(1), ((h as f32 * s).round() as u32).max(1));
    }
    let mut data = img.into_rgba8();
    for px in data.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    Ok(Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(data)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready(c: &mut Cache, name: &str, n: usize, used: u64) {
        let img = Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(image::RgbaImage::new(1, 1))]));
        c.slots.insert((name.into(), LARGE), (Slot::Ready(img, n), used));
        c.bytes += n;
    }

    #[test]
    fn lru_membuang_yang_paling_lama_tidak_dipakai() {
        let mut c = Cache::default();
        ready(&mut c, "a", 40, 1);
        ready(&mut c, "b", 40, 3);
        ready(&mut c, "c", 40, 2);
        c.slots.insert(("loading".into(), LARGE), (Slot::Loading, 0));
        assert_eq!(evict(&mut c, 80).len(), 1);
        assert!(!c.slots.contains_key(&("a".to_string(), LARGE)));
        assert!(c.slots.contains_key(&("loading".to_string(), LARGE)), "slot yang sedang dimuat tidak dibuang");
        assert_eq!(c.bytes, 80);
    }

    #[test]
    fn satu_gambar_besar_tetap_dipertahankan() {
        let mut c = Cache::default();
        ready(&mut c, "besar", 500, 1);
        assert!(evict(&mut c, 100).is_empty());
    }

    #[test]
    fn dekode_memperkecil_ke_sisi_terpanjang() {
        let dir = std::env::temp_dir().join(format!("zandor-thumb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("x.png");
        image::RgbaImage::from_pixel(1000, 500, image::Rgba([10, 20, 30, 255])).save(&p).unwrap();
        let img = decode(&p.to_string_lossy(), 200).unwrap();
        let s = img.size(0);
        assert_eq!((s.width.0, s.height.0), (200, 100));
        let px = img.as_bytes(0).unwrap();
        assert_eq!(&px[..4], &[30, 20, 10, 255], "BGRA");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
