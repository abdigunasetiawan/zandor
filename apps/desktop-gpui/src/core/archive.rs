//! Arsip sesi dan folder (project): item yang diarsipkan disembunyikan dari sidebar tanpa dihapus, dan bisa
//! dipulihkan dari Pengaturan → Sesi dan folder. Disimpan Zandor sendiri di `<app_data>/archive.json` (bukan engine),
//! jadi berlaku sama untuk sesi engine, sesi agent ACP, dan project.
use gpui::{App, AppContext, Context, Entity, Global};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Archive {
    #[serde(default)]
    pub sessions: HashSet<String>,
    #[serde(default)]
    pub projects: HashSet<String>,
}

pub struct ArchiveStore {
    pub data: Archive,
    path: PathBuf,
}

struct Handle(Entity<ArchiveStore>);
impl Global for Handle {}

fn read(path: &PathBuf) -> Archive {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

impl ArchiveStore {
    pub fn init(cx: &mut App) -> Entity<Self> {
        let path = super::services::app_data_dir().join("archive.json");
        let e = cx.new(|_| Self { data: read(&path), path });
        cx.set_global(Handle(e.clone()));
        e
    }
    pub fn global(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<Handle>().map(|h| h.0.clone())
    }
    /// Arsipkan (`on = true`) atau pulihkan sejumlah sesi sekaligus; satu kali tulis berkas.
    pub fn set_sessions(&mut self, ids: &[String], on: bool, cx: &mut Context<Self>) {
        apply(&mut self.data.sessions, ids, on);
        self.save(cx);
    }
    pub fn set_projects(&mut self, ids: &[String], on: bool, cx: &mut Context<Self>) {
        apply(&mut self.data.projects, ids, on);
        self.save(cx);
    }
    /// Lupakan id yang sudah dihapus (agar berkas arsip tidak menumpuk id basi).
    pub fn forget(&mut self, sessions: &[String], projects: &[String], cx: &mut Context<Self>) {
        let before = (self.data.sessions.len(), self.data.projects.len());
        apply(&mut self.data.sessions, sessions, false);
        apply(&mut self.data.projects, projects, false);
        if before != (self.data.sessions.len(), self.data.projects.len()) {
            self.save(cx);
        }
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&self.path, serde_json::to_vec_pretty(&self.data).unwrap_or_default());
        cx.notify();
    }
}

fn apply(set: &mut HashSet<String>, ids: &[String], on: bool) {
    for id in ids {
        if on {
            set.insert(id.clone());
        } else {
            set.remove(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arsip_tambah_dan_pulihkan() {
        let mut s = HashSet::new();
        apply(&mut s, &["a".into(), "b".into()], true);
        assert_eq!(s.len(), 2);
        apply(&mut s, &["a".into()], false);
        assert!(s.contains("b") && !s.contains("a"));
        let a = Archive { sessions: s, projects: HashSet::new() };
        let back: Archive = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
        assert_eq!(back, a);
        let empty: Archive = serde_json::from_str("{}").unwrap();
        assert!(empty.sessions.is_empty() && empty.projects.is_empty());
    }
}
