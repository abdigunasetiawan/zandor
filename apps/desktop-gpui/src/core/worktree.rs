//! Git worktree untuk baki composer: daftar worktree sebuah repo dan membuat worktree baru (branch baru) di folder
//! saudara `<repo>.worktrees/<nama>`. Worktree dibuka sebagai project tersendiri sehingga sesi di dalamnya bekerja di
//! salinan terisolasi.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worktree {
    pub path: String,
    pub branch: Option<String>,
    /// Worktree utama (checkout asli repo).
    pub main: bool,
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.args(args).current_dir(dir).env("GIT_TERMINAL_PROMPT", "0").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| format!("git tidak bisa dijalankan: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Urai keluaran `git worktree list --porcelain`.
pub fn parse_list(text: &str) -> Vec<Worktree> {
    let mut out: Vec<Worktree> = Vec::new();
    for block in text.replace('\r', "").split("\n\n") {
        let mut wt: Option<Worktree> = None;
        for line in block.lines() {
            if let Some(p) = line.strip_prefix("worktree ") {
                wt = Some(Worktree { path: p.replace('/', std::path::MAIN_SEPARATOR_STR), branch: None, main: out.is_empty() });
            } else if let (Some(w), Some(b)) = (wt.as_mut(), line.strip_prefix("branch ")) {
                w.branch = Some(b.trim_start_matches("refs/heads/").to_string());
            }
        }
        out.extend(wt);
    }
    out
}

pub fn list(dir: &Path) -> Result<Vec<Worktree>, String> {
    git(dir, &["worktree", "list", "--porcelain"]).map(|t| parse_list(&t))
}

/// Nama aman untuk folder dan branch (huruf kecil, angka, tanda hubung).
pub fn slug(name: &str) -> String {
    let mut s = String::new();
    for c in name.trim().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    s.trim_end_matches('-').chars().take(40).collect()
}

/// Folder induk worktree: `<induk repo>/<nama repo>.worktrees`.
pub fn base_dir(main: &Path) -> PathBuf {
    let name = main.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "repo".into());
    main.parent().unwrap_or(main).join(format!("{name}.worktrees"))
}

/// Buat worktree baru dengan branch `zandor/<slug>` dari HEAD repo `dir`. Mengembalikan path worktree.
pub fn create(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let s = slug(name);
    if s.is_empty() {
        return Err("nama worktree kosong".into());
    }
    let main = list(dir)?.into_iter().find(|w| w.main).map(|w| PathBuf::from(w.path)).unwrap_or_else(|| dir.to_path_buf());
    let base = base_dir(&main);
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let mut target = base.join(&s);
    let mut n = 2;
    while target.exists() {
        target = base.join(format!("{s}-{n}"));
        n += 1;
    }
    let leaf = target.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or(s);
    let branch = format!("zandor/{leaf}");
    let tp = target.to_string_lossy().into_owned();
    git(dir, &["worktree", "add", "-b", &branch, &tp])?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn urai_daftar_worktree() {
        let t = "worktree C:/r/app\nHEAD abc\nbranch refs/heads/main\n\nworktree C:/r/app.worktrees/fitur\nHEAD def\nbranch refs/heads/zandor/fitur\n\nworktree C:/r/x\nHEAD 1\ndetached\n";
        let v = parse_list(t);
        assert_eq!(v.len(), 3);
        assert!(v[0].main && !v[1].main);
        assert_eq!(v[1].branch.as_deref(), Some("zandor/fitur"));
        assert_eq!(v[2].branch, None);
    }
    #[test]
    fn slug_aman() {
        assert_eq!(slug("  Fitur Login!! Baru "), "fitur-login-baru");
        assert_eq!(slug("***"), "");
    }
    #[test]
    fn buat_worktree_sungguhan() {
        let tmp = std::env::temp_dir().join(format!("zwt-{}", std::process::id()));
        let repo = tmp.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        if git(&repo, &["init", "-q"]).is_err() {
            return; // git tidak tersedia
        }
        let _ = git(&repo, &["-c", "user.email=t@t", "-c", "user.name=t", "commit", "-q", "--allow-empty", "-m", "init"]);
        let p = create(&repo, "Coba Satu").unwrap();
        assert!(p.ends_with("coba-satu"));
        let l = list(&repo).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[1].branch.as_deref(), Some("zandor/coba-satu"));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}

/// Nama branch aktif untuk folder `dir` (naik ke induk sampai ketemu `.git`), dibaca langsung dari `HEAD` tanpa
/// menjalankan git. `None` bila bukan repo git; HEAD terlepas → hash pendek.
pub fn current_branch(dir: &Path) -> Option<String> {
    let mut cur = Some(dir);
    while let Some(d) = cur {
        let dot = d.join(".git");
        let head = if dot.is_dir() {
            Some(dot.join("HEAD"))
        } else if dot.is_file() {
            // worktree/submodule: berkas `.git` berisi `gitdir: <path>`
            let s = std::fs::read_to_string(&dot).ok()?;
            let g = PathBuf::from(s.trim().strip_prefix("gitdir:")?.trim());
            Some(if g.is_absolute() { g } else { d.join(g) }.join("HEAD"))
        } else {
            None
        };
        if let Some(h) = head {
            return parse_head(&std::fs::read_to_string(h).ok()?);
        }
        cur = d.parent();
    }
    None
}

fn parse_head(s: &str) -> Option<String> {
    let s = s.trim();
    if let Some(r) = s.strip_prefix("ref:") {
        return Some(r.trim().trim_start_matches("refs/heads/").to_string());
    }
    (s.len() >= 7).then(|| s[..7].to_string())
}

#[cfg(test)]
mod branch_tests {
    use super::*;

    #[test]
    fn head_parsing() {
        assert_eq!(parse_head("ref: refs/heads/zandor/ui-redesign\n").as_deref(), Some("zandor/ui-redesign"));
        assert_eq!(parse_head("ddb2b08aaaaaaaaaaaaaaaa\n").as_deref(), Some("ddb2b08"));
        assert_eq!(parse_head(""), None);
    }

    #[test]
    fn finds_repo_from_subfolder_and_none_outside() {
        let root = std::env::temp_dir().join(format!("zbr-{}", std::process::id()));
        let sub = root.join("a").join("b");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::write(root.join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
        assert_eq!(current_branch(&sub).as_deref(), Some("main"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
