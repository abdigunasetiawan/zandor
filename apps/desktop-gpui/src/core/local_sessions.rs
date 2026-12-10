//! Sesi milik Zandor sendiri (rencana B1): sesi yang dibuat dengan model agent ACP tidak lagi dicatat di engine
//! OpenCode. Metadata (judul, folder, waktu, induk) disimpan di `<data>/sessions/local.json`; isi percakapan tetap di
//! transkrip ACP (`<data>/acp/sessions/<id>.json`).
//!
//! Bila sesi lokal kemudian dipakai dengan model engine (OpenCode), engine diberi satu sesi "pendamping" (`backing`)
//! yang dibuat sekali saat itu. Id sesi yang dilihat aplikasi tetap id lokal; `EngineApi` menerjemahkan id lokal ↔
//! pendamping di setiap panggilan dan event engine, dan sesi pendamping disembunyikan dari daftar sesi engine.
use crate::core::engine::SessionInfo;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Awalan id sesi lokal. Berbeda dari id engine (`ses_…`) sehingga asal sesi selalu jelas dari id-nya.
pub const PREFIX: &str = "zses_";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LocalSession {
    pub id: String,
    pub title: String,
    pub directory: String,
    pub created: f64,
    pub updated: f64,
    pub parent_id: Option<String>,
    /// Sesi engine pendamping (dibuat saat sesi ini pertama kali dipakai dengan model engine).
    pub backing: Option<String>,
}

impl LocalSession {
    pub fn info(&self) -> SessionInfo {
        SessionInfo {
            id: self.id.clone(),
            title: self.title.clone(),
            directory: self.directory.clone(),
            created: self.created,
            updated: self.updated,
            parent_id: self.parent_id.clone(),
        }
    }
}

pub fn is_local(id: &str) -> bool {
    id.starts_with(PREFIX)
}

fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.)
}

/// Judul bawaan berformat sama dengan engine ("New session - 2026-…Z") agar penamaan otomatis memperlakukannya sama.
pub fn default_title(ms: f64) -> String {
    let t = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ms as i64).unwrap_or_default();
    format!("New session - {}", t.format("%Y-%m-%dT%H:%M:%S%.3fZ"))
}

fn new_id(ms: f64) -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    // waktu (hex, urut) + nomor urut proses + acak kecil: unik walau dibuat beruntun dalam satu milidetik
    let r = std::process::id() ^ (now_ms() as u64 as u32).rotate_left(13);
    format!("{PREFIX}{:011x}{:04x}{:04x}", ms as u64, SEQ.fetch_add(1, Ordering::Relaxed) & 0xffff, r & 0xffff)
}

fn same_dir(a: &str, b: &str) -> bool {
    crate::core::projects::path_key(a) == crate::core::projects::path_key(b)
}

/// Indeks sesi lokal di satu berkas JSON.
pub struct Index {
    path: PathBuf,
    items: Vec<LocalSession>,
}

impl Index {
    pub fn load(path: &Path) -> Self {
        let items = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Self { path: path.to_path_buf(), items }
    }

    fn save(&self) {
        if let Some(p) = self.path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        // tulis ke berkas sementara lalu ganti: indeks tidak rusak bila aplikasi tertutup di tengah penulisan
        let tmp = self.path.with_extension("json.tmp");
        if std::fs::write(&tmp, serde_json::to_string_pretty(&self.items).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(&tmp, &self.path);
        }
    }

    pub fn create(&mut self, dir: &str, title: Option<&str>, parent: Option<&str>) -> SessionInfo {
        let now = now_ms();
        let s = LocalSession {
            id: new_id(now),
            title: title.filter(|t| !t.trim().is_empty()).map(String::from).unwrap_or_else(|| default_title(now)),
            directory: dir.to_string(),
            created: now,
            updated: now,
            parent_id: parent.filter(|p| !p.is_empty()).map(String::from),
            backing: None,
        };
        self.items.push(s.clone());
        self.save();
        s.info()
    }

    pub fn get(&self, id: &str) -> Option<LocalSession> {
        self.items.iter().find(|s| s.id == id).cloned()
    }

    /// Sesi di folder `dir` (None = semua).
    pub fn list(&self, dir: Option<&str>) -> Vec<SessionInfo> {
        self.items.iter().filter(|s| dir.is_none_or(|d| same_dir(&s.directory, d))).map(LocalSession::info).collect()
    }

    pub fn rename(&mut self, id: &str, title: &str) -> Option<SessionInfo> {
        let s = self.items.iter_mut().find(|s| s.id == id)?;
        s.title = title.to_string();
        s.updated = now_ms();
        let info = s.info();
        self.save();
        Some(info)
    }

    pub fn touch(&mut self, id: &str) {
        if let Some(s) = self.items.iter_mut().find(|s| s.id == id) {
            s.updated = now_ms();
            self.save();
        }
    }

    pub fn remove(&mut self, id: &str) -> Option<LocalSession> {
        let i = self.items.iter().position(|s| s.id == id)?;
        let s = self.items.remove(i);
        self.save();
        Some(s)
    }

    pub fn set_backing(&mut self, id: &str, engine_id: &str) {
        if let Some(s) = self.items.iter_mut().find(|s| s.id == id) {
            s.backing = Some(engine_id.to_string());
            self.save();
        }
    }

    /// Peta id engine pendamping → id lokal.
    pub fn backing_map(&self) -> HashMap<String, String> {
        self.items.iter().filter_map(|s| Some((s.backing.clone()?, s.id.clone()))).collect()
    }

    pub fn backing_ids(&self) -> HashSet<String> {
        self.items.iter().filter_map(|s| s.backing.clone()).collect()
    }
}

static GLOBAL: OnceLock<Mutex<Index>> = OnceLock::new();

fn global() -> &'static Mutex<Index> {
    GLOBAL.get_or_init(|| Mutex::new(Index::load(&crate::core::services::app_data_dir().join("sessions").join("local.json"))))
}

/// Jalankan `f` pada indeks global (dimuat sekali dari folder data aplikasi).
pub fn with<R>(f: impl FnOnce(&mut Index) -> R) -> R {
    let mut g = global().lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Folder uji unik; dihapus saat `Tmp` dilepas.
    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn tmp() -> (Tmp, PathBuf) {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!("zandor-lsess-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let p = d.join("sessions").join("local.json");
        (Tmp(d), p)
    }

    #[test]
    fn buat_ganti_nama_hapus_dan_muat_ulang() {
        let (_d, p) = tmp();
        let mut ix = Index::load(&p);
        let a = ix.create("C:\\Proj", None, None);
        let b = ix.create("C:\\Lain", Some("Rapat"), Some("ses_induk"));
        assert!(is_local(&a.id) && is_local(&b.id) && a.id != b.id);
        assert!(crate::core::engine::is_default_session_title(&a.title), "judul bawaan dikenali penamaan otomatis: {}", a.title);
        assert_eq!(b.parent_id.as_deref(), Some("ses_induk"));
        assert_eq!(ix.list(Some("c:/proj/")).len(), 1, "folder dibandingkan tanpa beda huruf/garis miring");
        assert_eq!(ix.rename(&a.id, "Baru").unwrap().title, "Baru");
        ix.set_backing(&a.id, "ses_eng");
        let ix2 = Index::load(&p);
        assert_eq!(ix2.list(None).len(), 2);
        assert_eq!(ix2.backing_map().get("ses_eng"), Some(&a.id));
        let mut ix2 = ix2;
        assert_eq!(ix2.remove(&b.id).unwrap().title, "Rapat");
        assert!(Index::load(&p).get(&b.id).is_none());
    }

    #[test]
    fn berkas_rusak_dianggap_kosong() {
        let (_d, p) = tmp();
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "{rusak").unwrap();
        assert!(Index::load(&p).list(None).is_empty());
    }
}
