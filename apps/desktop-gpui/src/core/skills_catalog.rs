//! Katalog skill dari penyedia terpercaya: **Anthropic** (`github.com/anthropics/skills`) dan **skills.sh** (direktori
//! skill terbuka; isinya diambil dari repo GitHub sumbernya). Hanya host berikut yang dihubungi lewat HTTPS:
//! `skills.sh`, `api.github.com`, `raw.githubusercontent.com`. Ukuran respons, jumlah, dan ukuran berkas dibatasi;
//! jalur berkas divalidasi agar tidak keluar dari folder skill.
use std::path::{Component, Path};
use std::time::Duration;

pub const ANTHROPIC_REPO: &str = "anthropics/skills";
const MAX_JSON: u64 = 4 * 1024 * 1024;
const MAX_FILE: u64 = 2 * 1024 * 1024;
const MAX_TOTAL: u64 = 10 * 1024 * 1024;
const MAX_FILES: usize = 150;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// `owner/repo` di GitHub.
    pub source: String,
    pub skill_id: String,
    pub installs: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct Package {
    pub item: Item,
    /// Folder skill di dalam repo (tanpa garis miring di akhir; kosong = akar repo).
    pub dir: String,
    /// Jalur relatif terhadap `dir` + ukuran.
    pub files: Vec<(String, u64)>,
    pub skill_md: String,
    pub description: String,
    /// Membawa skrip yang bisa dijalankan (.py/.sh/.js/...).
    pub has_scripts: bool,
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .user_agent("Zandor")
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::NativeTls)
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
}

fn allowed(url: &str) -> bool {
    ["https://skills.sh/", "https://api.github.com/", "https://raw.githubusercontent.com/"].iter().any(|p| url.starts_with(p))
        && !url.contains('@')
        && !url.contains("..")
        && url.len() < 1024
}

fn get(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    if !allowed(url) {
        return Err("URL tidak diizinkan".into());
    }
    let mut res = agent(Duration::from_secs(30)).get(url).call().map_err(|e| format!("tidak terjangkau: {e}"))?;
    let code = res.status().as_u16();
    if code == 403 || code == 429 {
        return Err("batas permintaan GitHub/skills.sh tercapai, coba lagi beberapa menit lagi".into());
    }
    if code != 200 {
        return Err(format!("HTTP {code}"));
    }
    res.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| format!("gagal membaca respons: {e}"))
}

fn json(url: &str) -> Result<serde_json::Value, String> {
    serde_json::from_slice(&get(url, MAX_JSON)?).map_err(|e| format!("respons bukan JSON: {e}"))
}

pub fn valid_source(s: &str) -> bool {
    let mut it = s.split('/');
    let ok = |p: Option<&str>| p.is_some_and(|p| !p.is_empty() && p != "." && p != ".." && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)));
    ok(it.next()) && ok(it.next()) && it.next().is_none()
}

pub fn encode(q: &str) -> String {
    let mut out = String::new();
    for b in q.trim().bytes().take(80) {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn parse_skills_sh(v: &serde_json::Value) -> Vec<Item> {
    v["skills"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| {
                    let source = s["source"].as_str()?.to_string();
                    let skill_id = s["skillId"].as_str().or(s["name"].as_str())?.to_string();
                    (valid_source(&source) && !skill_id.is_empty()).then(|| Item { source, skill_id, installs: s["installs"].as_u64() })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `provider`: "anthropic" atau "skillssh".
pub fn search(provider: &str, query: &str) -> Result<Vec<Item>, String> {
    let q = query.trim();
    if provider == "anthropic" {
        if q.len() < 2 {
            // daftar lengkap repo resmi
            let v = json(&format!("https://api.github.com/repos/{ANTHROPIC_REPO}/contents/skills"))?;
            let mut out: Vec<Item> = v
                .as_array()
                .map(|a| a.iter().filter(|e| e["type"] == "dir").filter_map(|e| e["name"].as_str()).map(|n| Item { source: ANTHROPIC_REPO.into(), skill_id: n.into(), installs: None }).collect())
                .unwrap_or_default();
            out.sort_by(|a, b| a.skill_id.cmp(&b.skill_id));
            return Ok(out);
        }
        let v = json(&format!("https://skills.sh/api/search?q={}&limit=50", encode(q)))?;
        return Ok(parse_skills_sh(&v).into_iter().filter(|i| i.source == ANTHROPIC_REPO).collect());
    }
    if q.len() < 2 {
        return top_skills_sh();
    }
    let v = json(&format!("https://skills.sh/api/search?q={}&limit=50", encode(q)))?;
    Ok(parse_skills_sh(&v))
}

/// Papan peringkat skills.sh (tidak ada API publiknya): diurai dari data awal yang disisipkan di halaman utama.
pub fn top_skills_sh() -> Result<Vec<Item>, String> {
    let html = String::from_utf8_lossy(&get("https://skills.sh/", 6 * 1024 * 1024)?).into_owned();
    let v = parse_leaderboard(&html);
    if v.is_empty() {
        return Err("daftar skills.sh tidak terbaca; gunakan pencarian".into());
    }
    Ok(v)
}

pub fn parse_leaderboard(html: &str) -> Vec<Item> {
    let re = regex::Regex::new(r#"\\?"source\\?":\\?"([^"\\]+)\\?",\\?"skillId\\?":\\?"([^"\\]+)\\?",\\?"name\\?":\\?"[^"\\]*\\?",\\?"installs\\?":(\d+)"#).expect("regex");
    let mut out: Vec<Item> = vec![];
    for c in re.captures_iter(html) {
        let (source, skill_id) = (c[1].to_string(), c[2].to_string());
        if valid_source(&source) && !out.iter().any(|o| o.source == source && o.skill_id == skill_id) {
            out.push(Item { source, skill_id, installs: c[3].parse().ok() });
        }
        if out.len() >= 200 {
            break;
        }
    }
    out
}

/// Pilih folder skill dari daftar jalur `SKILL.md` di repo: folder bernama `skill_id`, atau satu-satunya SKILL.md.
pub fn pick_dir(skill_md_paths: &[String], skill_id: &str) -> Option<String> {
    let parent = |p: &str| p.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
    let named: Vec<&String> = skill_md_paths.iter().filter(|p| parent(p).rsplit('/').next() == Some(skill_id)).collect();
    if let Some(p) = named.iter().min_by_key(|p| p.len()) {
        return Some(parent(p));
    }
    (skill_md_paths.len() == 1).then(|| parent(&skill_md_paths[0]))
}

fn safe_rel(rel: &str) -> bool {
    !rel.is_empty() && Path::new(rel).components().all(|c| matches!(c, Component::Normal(_)))
}

fn raw_url(source: &str, path: &str) -> String {
    let enc: Vec<String> = path.split('/').map(encode).collect();
    format!("https://raw.githubusercontent.com/{source}/HEAD/{}", enc.join("/"))
}

/// Cari folder skill di repo sumber dan ambil SKILL.md untuk pratinjau (belum menulis apa pun).
pub fn resolve(item: &Item) -> Result<Package, String> {
    if !valid_source(&item.source) {
        return Err("sumber tidak valid".into());
    }
    let v = json(&format!("https://api.github.com/repos/{}/git/trees/HEAD?recursive=1", item.source))?;
    let tree = v["tree"].as_array().ok_or("pohon repo tidak terbaca")?;
    let blobs: Vec<(String, u64)> = tree.iter().filter(|e| e["type"] == "blob").filter_map(|e| Some((e["path"].as_str()?.to_string(), e["size"].as_u64().unwrap_or(0)))).collect();
    let mds: Vec<String> = blobs.iter().filter(|(p, _)| p == "SKILL.md" || p.ends_with("/SKILL.md")).map(|(p, _)| p.clone()).collect();
    let dir = pick_dir(&mds, &item.skill_id).ok_or_else(|| format!("folder skill \"{}\" tidak ditemukan di {}", item.skill_id, item.source))?;
    let prefix = if dir.is_empty() { String::new() } else { format!("{dir}/") };
    let files: Vec<(String, u64)> = blobs.iter().filter_map(|(p, s)| p.strip_prefix(&prefix).map(|r| (r.to_string(), *s))).filter(|(r, _)| safe_rel(r)).collect();
    if files.len() > MAX_FILES {
        return Err(format!("skill berisi {} berkas (maks {MAX_FILES})", files.len()));
    }
    if files.iter().map(|(_, s)| s).sum::<u64>() > MAX_TOTAL {
        return Err("ukuran skill melebihi 10 MB".into());
    }
    let md_path = format!("{prefix}SKILL.md");
    let skill_md = String::from_utf8_lossy(&get(&raw_url(&item.source, &md_path), MAX_FILE)?).into_owned();
    let description = crate::core::skill_sources::frontmatter(&skill_md).1.unwrap_or_default();
    let has_scripts = files.iter().any(|(r, _)| [".py", ".sh", ".js", ".ts", ".ps1", ".bat", ".cmd", ".exe", ".rb"].iter().any(|x| r.to_lowercase().ends_with(x)));
    Ok(Package { item: item.clone(), dir, files, skill_md, description, has_scripts })
}

/// Nama folder lokal: kebab-case huruf kecil.
pub fn local_name(skill_id: &str) -> String {
    let mut out = String::new();
    for c in skill_id.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').chars().take(64).collect()
}

/// Unduh semua berkas paket ke `<root>/<nama>/`. Ditulis ke folder sementara dulu lalu dipindah (tidak setengah jadi).
pub fn install(pkg: &Package, root: &Path) -> Result<String, String> {
    let name = local_name(&pkg.item.skill_id);
    if name.is_empty() {
        return Err("nama skill tidak valid".into());
    }
    let dest = root.join(&name);
    if dest.exists() {
        return Err(format!("skill \"{name}\" sudah terpasang"));
    }
    let tmp = root.join(format!(".unduh-{name}"));
    let _ = std::fs::remove_dir_all(&tmp);
    let prefix = if pkg.dir.is_empty() { String::new() } else { format!("{}/", pkg.dir) };
    let run = || -> Result<(), String> {
        for (rel, _) in &pkg.files {
            if !safe_rel(rel) {
                continue;
            }
            let bytes = if rel == "SKILL.md" { pkg.skill_md.clone().into_bytes() } else { get(&raw_url(&pkg.item.source, &format!("{prefix}{rel}")), MAX_FILE)? };
            let f = tmp.join(rel);
            std::fs::create_dir_all(f.parent().expect("punya induk")).map_err(|e| e.to_string())?;
            std::fs::write(&f, bytes).map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())
    };
    if let Err(e) = run() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!("gagal memasang: {e}"));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sumber_dan_url_divalidasi() {
        assert!(valid_source("anthropics/skills"));
        for bad in ["a", "a/b/c", "../b", "a/..", "a b/c", ""] {
            assert!(!valid_source(bad), "{bad}");
        }
        assert!(allowed("https://skills.sh/api/search?q=x"));
        assert!(!allowed("https://evil.com/https://skills.sh/"));
        assert!(!allowed("https://raw.githubusercontent.com/a/b/HEAD/../x"));
        assert!(!safe_rel("../x") && !safe_rel("/x") && safe_rel("scripts/a.py"));
    }

    #[test]
    fn hasil_skills_sh_diurai() {
        let v = serde_json::json!({"skills":[{"source":"anthropics/skills","skillId":"pdf","installs":5},{"source":"bad","skillId":"x"}]});
        assert_eq!(parse_skills_sh(&v), vec![Item { source: "anthropics/skills".into(), skill_id: "pdf".into(), installs: Some(5) }]);
    }

    #[test]
    fn papan_peringkat_diurai() {
        let html = r#"x{\"initialSkills\":[{\"source\":\"vercel-labs/skills\",\"skillId\":\"find-skills\",\"name\":\"find-skills\",\"installs\":46,\"x\":1},{"source":"a/b","skillId":"c","name":"c","installs":2}"#;
        let v = parse_leaderboard(html);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], Item { source: "vercel-labs/skills".into(), skill_id: "find-skills".into(), installs: Some(46) });
    }

    #[test]
    fn folder_skill_dipilih() {
        let p = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(pick_dir(&p(&["skills/pdf/SKILL.md", "skills/docx/SKILL.md"]), "pdf").as_deref(), Some("skills/pdf"));
        assert_eq!(pick_dir(&p(&["SKILL.md"]), "apa-saja").as_deref(), Some(""));
        assert_eq!(pick_dir(&p(&["a/SKILL.md", "b/SKILL.md"]), "c"), None);
        assert_eq!(local_name("My Skill_v2"), "my-skill-v2");
    }

    #[test]
    #[ignore = "butuh internet"]
    fn live_cari_dan_resolve() {
        let v = search("anthropic", "pdf").unwrap();
        let pkg = resolve(&v[0]).unwrap();
        assert!(pkg.skill_md.contains("name:"));
        assert!(search("skillssh", "").unwrap().len() > 20);
    }
}
