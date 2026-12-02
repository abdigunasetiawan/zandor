//! Log aktivitas — port ActivityLog (core) untuk panel Log: event agent (tool, izin, galat) dan event aplikasi
//! (galat/peringatan, engine, git, terminal). Ring buffer di memori (maks 500) dan disalin ke
//! `<app_data>/logs/zandor.log` (diputar di 2 MB) agar galat tetap bisa dibaca setelah aplikasi ditutup (Dev Tools).
use gpui::{App, AppContext, Context, Entity, Global};
use std::collections::VecDeque;

pub const SOURCES: [&str; 7] = ["all", "app", "engine", "chat", "tool", "git", "terminal"];
const MAX: usize = 500;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: u64,
    pub at: f64,
    pub source: &'static str,
    /// "info" | "warn" | "error"
    pub level: &'static str,
    pub message: String,
}

#[derive(Default)]
pub struct Activity {
    pub entries: VecDeque<Entry>,
    next: u64,
}

struct Handle(Entity<Activity>);
impl Global for Handle {}

impl Activity {
    pub fn init(cx: &mut App) {
        append_file(&format!("===== Zandor {} dimulai =====", env!("ZANDOR_VERSION")));
        let e = cx.new(|_| Activity::default());
        cx.set_global(Handle(e));
    }
    pub fn global(cx: &App) -> Option<Entity<Activity>> {
        cx.try_global::<Handle>().map(|h| h.0.clone())
    }
    pub fn push(&mut self, source: &'static str, level: &'static str, message: String, cx: &mut Context<Self>) {
        self.next += 1;
        let message: String = message.chars().take(500).collect();
        append_file(&format!("{source} {level} {message}"));
        self.entries.push_back(Entry { id: self.next, at: super::projects::now_ms(), source, level, message });
        while self.entries.len() > MAX {
            self.entries.pop_front();
        }
        cx.notify();
    }
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.entries.clear();
        cx.notify();
    }
}

/// Catat satu entri (diabaikan bila log belum diinisialisasi, mis. di tes).
pub fn log(cx: &mut App, source: &'static str, level: &'static str, message: impl Into<String>) {
    if let Some(e) = Activity::global(cx) {
        let m = message.into();
        e.update(cx, |a, cx| a.push(source, level, m, cx));
    }
}

const FILE_MAX: u64 = 2 * 1024 * 1024;

/// Folder log aplikasi (`<app_data>/logs`).
pub fn log_dir() -> std::path::PathBuf {
    super::services::app_data_dir().join("logs")
}

pub fn log_file() -> std::path::PathBuf {
    log_dir().join("zandor.log")
}

/// Tambah satu baris bertanggal ke berkas log; bila > 2 MB, berkas lama jadi `zandor.log.1`. Galat I/O diabaikan.
fn append_file(line: &str) {
    if cfg!(test) {
        return;
    }
    use std::io::Write;
    let path = log_file();
    let _ = std::fs::create_dir_all(log_dir());
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > FILE_MAX) {
        let _ = std::fs::rename(&path, path.with_extension("log.1"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(f, "{ts} {}", line.replace('\n', " ⏎ "));
    }
}
