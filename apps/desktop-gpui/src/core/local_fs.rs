//! Baca folder project langsung dari disk (rencana B2), pengganti `GET /api/fs/list` dan `/api/fs/find` engine untuk
//! folder di komputer ini. Pohon berkas dan `@`-mention di composer tidak lagi menyalakan engine OpenCode.
//!
//! Aturan abaikan: `.git` selalu disembunyikan dari pencarian; pola di `.gitignore` akar project dipakai untuk
//! menandai berkas/folder `ignored` (tetap tampil di pohon, dilewati pencarian). Dukungan pola sengaja sederhana:
//! nama, `*`/`?`, awalan `/` (hanya akar), akhiran `/` (hanya folder), dan `!` (pengecualian).
use crate::core::engine::FileNode;
use std::path::Path;

/// Batas entri yang ditelusuri saat mencari, agar project raksasa tidak membuat composer macet.
const FIND_SCAN_LIMIT: usize = 50_000;

/// Folder dependensi/hasil build yang dilewati pencarian walau tidak tercantum di `.gitignore`.
const SKIP_FIND: &[&str] = &[".git", ".hg", ".svn", "node_modules", "target", ".next", ".nuxt", ".svelte-kit", ".turbo", ".venv", "__pycache__", ".pnpm-store", ".gradle", ".dart_tool"];

#[derive(Clone, Debug)]
struct Rule {
    neg: bool,
    anchored: bool,
    dir_only: bool,
    pat: String,
}

/// Pola `.gitignore` akar project.
#[derive(Clone, Debug, Default)]
pub struct Ignore(Vec<Rule>);

impl Ignore {
    pub fn load(root: &Path) -> Self {
        Self::parse(&std::fs::read_to_string(root.join(".gitignore")).unwrap_or_default())
    }

    pub fn parse(text: &str) -> Self {
        let rules = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter_map(|l| {
                let (neg, l) = match l.strip_prefix('!') {
                    Some(r) => (true, r),
                    None => (false, l),
                };
                let dir_only = l.ends_with('/');
                let l = l.trim_end_matches('/');
                let anchored = l.starts_with('/') || l.trim_start_matches('/').contains('/');
                let pat = l.trim_start_matches('/').trim_start_matches("**/").to_string();
                (!pat.is_empty()).then_some(Rule { neg, anchored, dir_only, pat })
            })
            .collect();
        Self(rules)
    }

    /// `rel` = jalur relatif akar dengan pemisah `/`.
    pub fn ignored(&self, rel: &str, is_dir: bool) -> bool {
        let name = rel.rsplit('/').next().unwrap_or(rel);
        let mut out = false;
        for r in &self.0 {
            if r.dir_only && !is_dir {
                continue;
            }
            let hit = if r.anchored { glob(&r.pat, rel) || rel.starts_with(&format!("{}/", r.pat)) } else { glob(&r.pat, name) };
            if hit {
                out = !r.neg;
            }
        }
        out
    }
}

/// Pencocokan `*` (apa saja kecuali `/`) dan `?` (satu karakter), tidak peka huruf besar/kecil.
fn glob(pat: &str, s: &str) -> bool {
    let (p, s): (Vec<char>, Vec<char>) = (pat.to_lowercase().chars().collect(), s.to_lowercase().chars().collect());
    let (mut pi, mut si, mut star, mut mark) = (0, 0, None, 0);
    while si < s.len() {
        if pi < p.len() && p[pi] != '*' && (p[pi] == s[si] || p[pi] == '?' && s[si] != '/') {
            pi += 1;
            si += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = si;
            pi += 1;
        } else if let Some(st) = star {
            if s[mark] == '/' {
                return false;
            }
            pi = st + 1;
            mark += 1;
            si = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

fn join_rel(base: &str, name: &str) -> String {
    if base.is_empty() { name.to_string() } else { format!("{}/{name}", base.trim_end_matches('/')) }
}

/// Isi satu folder `rel` (relatif `root`; kosong = akar).
pub fn list_dir(root: &str, rel: &str) -> Result<Vec<FileNode>, String> {
    let base = Path::new(root);
    let rel = rel.replace('\\', "/").trim_matches('/').to_string();
    let ign = Ignore::load(base);
    let rd = std::fs::read_dir(base.join(&rel)).map_err(|e| e.to_string())?;
    Ok(rd
        .flatten()
        .map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let path = join_rel(&rel, &name);
            FileNode { absolute: base.join(&path).to_string_lossy().into_owned(), ignored: name == ".git" || ign.ignored(&path, is_dir), is_dir, name, path }
        })
        .collect())
}

/// Cari berkas yang namanya/jalurnya cocok `query` (urutan: nama berawalan query, nama memuat query, jalur memuat
/// query, lalu huruf-huruf query berurutan di jalur). Hasil jalur relatif dengan pemisah `/`.
pub fn find_files(root: &str, query: &str, limit: usize) -> Vec<String> {
    let base = Path::new(root);
    let ign = Ignore::load(base);
    let q = query.trim().to_lowercase().replace('\\', "/");
    let mut hits: Vec<(u8, usize, String)> = Vec::new();
    let mut stack = vec![String::new()];
    let mut seen = 0usize;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(base.join(&dir)) else { continue };
        for e in rd.flatten() {
            seen += 1;
            if seen > FIND_SCAN_LIMIT {
                break;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let path = join_rel(&dir, &name);
            if ign.ignored(&path, is_dir) || is_dir && SKIP_FIND.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
                continue;
            }
            if is_dir {
                stack.push(path);
                continue;
            }
            if let Some(rank) = rank(&q, &name.to_lowercase(), &path.to_lowercase()) {
                hits.push((rank, path.len(), path));
            }
        }
    }
    hits.sort();
    hits.into_iter().take(limit).map(|h| h.2).collect()
}

fn rank(q: &str, name: &str, path: &str) -> Option<u8> {
    if q.is_empty() {
        return Some(3);
    }
    if name.starts_with(q) {
        return Some(0);
    }
    if name.contains(q) {
        return Some(1);
    }
    if path.contains(q) {
        return Some(2);
    }
    let mut it = path.chars();
    q.chars().all(|c| it.any(|p| p == c)).then_some(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pola_gitignore() {
        let i = Ignore::parse("# komentar\nnode_modules/\n*.log\n/build\n!keep.log\ndocs/gen\n");
        assert!(i.ignored("node_modules", true));
        assert!(i.ignored("app/node_modules", true));
        assert!(!i.ignored("node_modules", false), "pola berakhiran / hanya untuk folder");
        assert!(i.ignored("a/b/err.log", false));
        assert!(!i.ignored("keep.log", false), "pengecualian !");
        assert!(i.ignored("build", true));
        assert!(!i.ignored("src/build", true), "awalan / hanya di akar");
        assert!(i.ignored("docs/gen/x.md", false));
    }

    #[test]
    fn glob_sederhana() {
        assert!(glob("*.RS", "main.rs"));
        assert!(glob("a?c", "abc"));
        assert!(!glob("*.rs", "src/main.rs"), "* tidak melewati /");
    }

    #[test]
    fn daftar_dan_cari() {
        let d = std::env::temp_dir().join(format!("zandor-lfs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src/ui")).unwrap();
        std::fs::create_dir_all(d.join("node_modules/x")).unwrap();
        std::fs::write(d.join(".gitignore"), "*.log\n").unwrap();
        for f in ["src/main.rs", "src/ui/button.rs", "node_modules/x/button.js", "run.log", "README.md"] {
            std::fs::write(d.join(f), "").unwrap();
        }
        let root = d.to_string_lossy().into_owned();
        let top = list_dir(&root, "").unwrap();
        assert!(top.iter().any(|n| n.name == "src" && n.is_dir && !n.ignored));
        assert!(top.iter().any(|n| n.name == "run.log" && n.ignored));
        let ui = list_dir(&root, "src/ui").unwrap();
        assert_eq!(ui[0].path, "src/ui/button.rs");
        assert_eq!(find_files(&root, "button", 10), vec!["src/ui/button.rs"], "node_modules dilewati");
        assert_eq!(find_files(&root, "main", 10), vec!["src/main.rs"]);
        assert!(find_files(&root, "log", 10).is_empty(), "berkas .gitignore dilewati");
        assert_eq!(find_files(&root, "smr", 10), vec!["src/main.rs"], "huruf berurutan");
        let _ = std::fs::remove_dir_all(&d);
    }
}
