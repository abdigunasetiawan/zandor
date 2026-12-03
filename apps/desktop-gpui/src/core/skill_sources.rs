//! Sumber skill di luar Zandor (Claude Code, Codex, Antigravity/Gemini, Cursor, `.agents`). Hanya DIBACA: folder milik
//! alat lain tidak pernah diubah. Tiap sumber mati sampai pengguna menyalakannya (`MemorySettings.skill_sources`).
use std::path::{Path, PathBuf};

pub struct Source {
    pub id: &'static str,
    /// Nama tampilan (merek, tidak diterjemahkan).
    pub name: &'static str,
    /// Folder relatif terhadap folder home pengguna.
    pub home: &'static [&'static str],
    /// Folder relatif terhadap folder kerja/project.
    pub project: &'static [&'static str],
}

pub const SOURCES: &[Source] = &[
    Source { id: "claude", name: "Claude Code", home: &[".claude/skills"], project: &[".claude/skills"] },
    Source { id: "codex", name: "Codex", home: &[".codex/skills"], project: &[".codex/skills"] },
    Source {
        id: "antigravity",
        name: "Antigravity / Gemini",
        home: &[".gemini/skills", ".gemini/config/skills", ".gemini/antigravity-cli/skills"],
        project: &[".gemini/skills", ".agent/skills"],
    },
    Source { id: "cursor", name: "Cursor", home: &[".cursor/skills"], project: &[".cursor/skills"] },
    Source { id: "agents", name: "Agents (skills.sh)", home: &[".agents/skills"], project: &[".agents/skills"] },
];

pub fn by_id(id: &str) -> Option<&'static Source> {
    SOURCES.iter().find(|s| s.id == id)
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub name: String,
    pub description: String,
    pub file: PathBuf,
    /// "home" atau "project".
    pub level: &'static str,
}

/// Ambil `name`/`description` dari frontmatter YAML sederhana (`key: nilai`, boleh dikutip).
pub fn frontmatter(md: &str) -> (Option<String>, Option<String>) {
    let md = md.trim_start_matches('\u{feff}');
    let Some(rest) = md.strip_prefix("---") else { return (None, None) };
    let end = rest.find("\n---").unwrap_or(rest.len());
    let (mut name, mut desc) = (None, None);
    for line in rest[..end].lines() {
        let Some((k, v)) = line.split_once(':') else { continue };
        let v = v.trim().trim_matches('"').trim_matches('\'').trim().to_string();
        if v.is_empty() {
            continue;
        }
        match k.trim() {
            "name" => name = Some(v),
            "description" => desc = Some(v),
            _ => {}
        }
    }
    (name, desc)
}

/// Folder `<root>/<nama>/SKILL.md` di satu akar.
pub fn scan_root(root: &Path, level: &'static str) -> Vec<Found> {
    let mut out = vec![];
    let Ok(rd) = std::fs::read_dir(root) else { return out };
    for e in rd.filter_map(|e| e.ok()) {
        let f = e.path().join("SKILL.md");
        if !f.is_file() {
            continue;
        }
        let folder = e.file_name().to_string_lossy().into_owned();
        let md = std::fs::read_to_string(&f).unwrap_or_default();
        let (name, desc) = frontmatter(&md);
        out.push(Found { name: name.unwrap_or(folder), description: desc.unwrap_or_default(), file: f, level });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Semua skill satu sumber: project dulu (bila `dir` ada), lalu home. Nama ganda dilewati.
pub fn scan(src: &Source, home: &Path, dir: Option<&str>) -> Vec<Found> {
    let mut out: Vec<Found> = vec![];
    let mut push = |v: Vec<Found>| {
        for f in v {
            if !out.iter().any(|o| o.name == f.name) {
                out.push(f);
            }
        }
    };
    if let Some(d) = dir.filter(|d| !d.is_empty()) {
        for rel in src.project {
            push(scan_root(&Path::new(d).join(rel), "project"));
        }
    }
    if !home.as_os_str().is_empty() {
        for rel in src.home {
            push(scan_root(&home.join(rel), "home"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_dibaca() {
        let (n, d) = frontmatter("---\nname: pdf\ndescription: \"Olah PDF: gabung\"\n---\n# x");
        assert_eq!(n.as_deref(), Some("pdf"));
        assert_eq!(d.as_deref(), Some("Olah PDF: gabung"));
        assert_eq!(frontmatter("# tanpa"), (None, None));
    }

    #[test]
    fn pindai_project_dan_home() {
        let tmp = std::env::temp_dir().join(format!("zskill-src-{}", std::process::id()));
        let home = tmp.join("home");
        let proj = tmp.join("proj");
        for (base, n) in [(&home, "a"), (&home, "b"), (&proj, "a")] {
            let d = base.join(".claude/skills").join(n);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("SKILL.md"), format!("---\nname: {n}\ndescription: dari {}\n---\n", base.display())).unwrap();
        }
        let src = by_id("claude").unwrap();
        let v = scan(src, &home, Some(&proj.to_string_lossy()));
        assert_eq!(v.len(), 2);
        assert_eq!(v.iter().find(|f| f.name == "a").unwrap().level, "project");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
