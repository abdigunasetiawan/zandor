//! Skill yang dimatikan pengguna per sesi (popover Plugins di baki composer), disimpan di
//! `<app_data>/session-skills.json` sebagai `{ "<id sesi>": ["nama-skill", ...] }`.
//! Dipakai blok konteks Zandor (daftar skill + larangan memuat) dan tool MCP `skill_list`/`skill_load`.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const FILE: &str = "session-skills.json";

fn path(data: &Path) -> PathBuf {
    data.join(FILE)
}

fn load_all(data: &Path) -> BTreeMap<String, Vec<String>> {
    std::fs::read_to_string(path(data)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Nama skill yang dimatikan untuk sesi `sid`.
pub fn disabled(data: &Path, sid: &str) -> Vec<String> {
    load_all(data).remove(sid).unwrap_or_default()
}

/// Nyalakan (`off = false`) atau matikan skill `name` untuk sesi `sid`.
pub fn set(data: &Path, sid: &str, name: &str, off: bool) -> Result<(), String> {
    let mut all = load_all(data);
    let list = all.entry(sid.to_string()).or_default();
    list.retain(|n| n != name);
    if off {
        list.push(name.to_string());
        list.sort();
    }
    if list.is_empty() {
        all.remove(sid);
    }
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    std::fs::write(path(data), serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matikan_dan_nyalakan() {
        let d = std::env::temp_dir().join(format!("zss-{}", std::process::id()));
        set(&d, "s1", "b", true).unwrap();
        set(&d, "s1", "a", true).unwrap();
        assert_eq!(disabled(&d, "s1"), vec!["a", "b"]);
        assert!(disabled(&d, "s2").is_empty());
        set(&d, "s1", "a", false).unwrap();
        set(&d, "s1", "b", false).unwrap();
        assert!(disabled(&d, "s1").is_empty());
        assert!(!std::fs::read_to_string(path(&d)).unwrap().contains("s1"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
