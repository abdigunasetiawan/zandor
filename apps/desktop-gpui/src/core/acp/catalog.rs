//! Katalog agent dari **ACP Registry** (P3): agent selain tiga agent bawaan (Copilot, Cursor, Kimi, Cline, Goose, …)
//! bisa dipasang dari Zandor tanpa entri manual per agent.
//!
//! - Distribusi biner (arsip zip atau program tunggal) diunduh ke `<tools>/reg-<id>-bin@<versi>`; sha256 dicek bila
//!   registry memberikannya.
//! - Distribusi npx dipasang dengan npm ke folder yang sama lalu dijalankan dengan Node.js (milik pengguna atau milik
//!   Zandor, dipasang bila perlu). Distribusi uvx (Python) belum didukung.
//! - Agent yang terpasang didaftarkan sebagai [`AgentDef`] dinamis (`reg-<id>`, provider `acp-reg-<id>`), jadi
//!   pemilih model, sesi, izin, dan login memakai jalur yang sama dengan agent bawaan. Login lewat ACP `authenticate`
//!   dengan metode yang diumumkan agent sendiri.
use super::agents::AgentDef;
use super::install::{self, ArchiveKind, BinaryDist};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, RwLock};

/// Awalan id agent katalog (membedakannya dari agent bawaan di konfigurasi dan nama folder).
pub const PREFIX: &str = "reg-";

/// Entri registry yang sudah tercakup agent bawaan, atau tidak masuk akal dipasang dari Zandor.
/// `opencode`: Zandor sendiri berjalan di atas engine OpenCode.
const SKIP: &[&str] = &["claude-acp", "codex-acp", "antigravity-acp", "opencode", "opencode-v2"];

/// Cara memasang satu entri katalog di platform ini.
#[derive(Clone, Debug, PartialEq)]
pub enum Dist {
    Binary(BinaryDist),
    /// Paket npm (`nama@versi`) beserta argumen dan env-nya.
    Npx { package: String, args: Vec<String>, env: Vec<(String, String)> },
    /// Tidak bisa dipasang di sini; isinya kode alasan (`format`, `python`, `platform`, `invalid`) untuk teks UI.
    Unsupported(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogEntry {
    /// Id registry (mis. `cursor`).
    pub reg_id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub website: Option<String>,
    /// Ikon SVG resmi dari registry (https).
    pub icon: Option<String>,
    pub dist: Dist,
}

impl CatalogEntry {
    /// Id agent Zandor untuk entri ini.
    pub fn agent_id(&self) -> String {
        agent_id(&self.reg_id)
    }
    pub fn installable(&self) -> bool {
        !matches!(self.dist, Dist::Unsupported(_))
    }
}

pub fn agent_id(reg_id: &str) -> String {
    format!("{PREFIX}{reg_id}")
}

/// Id registry yang aman dipakai sebagai nama folder/kunci konfigurasi.
fn valid_reg_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 60 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.') && !id.starts_with('.')
}

fn strs(v: Option<&serde_json::Value>) -> Vec<String> {
    v.and_then(|x| x.as_array()).map(|xs| xs.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn env_pairs(v: Option<&serde_json::Value>) -> Vec<(String, String)> {
    v.and_then(|x| x.as_object()).map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect()).unwrap_or_default()
}

/// Baca katalog untuk `platform` dari isi registry. Urut nama.
pub fn parse_catalog(text: &str, platform: &str) -> Vec<CatalogEntry> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else { return vec![] };
    let mut out: Vec<CatalogEntry> = v
        .get("agents")
        .and_then(|a| a.as_array())
        .into_iter()
        .flatten()
        .filter_map(|a| {
            let s = |k: &str| a.get(k).and_then(|x| x.as_str()).map(str::to_string);
            let reg_id = s("id")?;
            if !valid_reg_id(&reg_id) || SKIP.contains(&reg_id.as_str()) {
                return None;
            }
            let version = s("version").unwrap_or_default();
            let dist = a.get("distribution");
            let bin = dist.and_then(|d| d.get("binary")).and_then(|b| b.get(platform)).and_then(|b| {
                let archive = b.get("archive")?.as_str()?.to_string();
                let cmd = b.get("cmd")?.as_str()?.to_string();
                let sha = b.get("sha256").and_then(|x| x.as_str()).unwrap_or("").to_ascii_lowercase();
                let sha_ok = sha.is_empty() || (sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit()));
                let ok = archive.starts_with("https://") && sha_ok && install::safe_rel(&cmd).is_some();
                ok.then(|| BinaryDist { version: version.clone(), archive, cmd, args: strs(b.get("args")), sha256: sha, env: env_pairs(b.get("env")), ..Default::default() })
            });
            let npx = dist.and_then(|d| d.get("npx")).and_then(|n| {
                let package = n.get("package")?.as_str()?.to_string();
                // Nama paket npm biasa (`@scope/nama@versi`): bukan tautan, bukan jalur.
                let ok = !package.is_empty() && !package.contains(':') && !package.starts_with('.') && !package.contains('\\') && package.matches('/').count() <= 1;
                ok.then(|| Dist::Npx { package, args: strs(n.get("args")), env: env_pairs(n.get("env")) })
            });
            let has = |k: &str| dist.and_then(|d| d.get(k)).is_some();
            let dist = match (bin, npx) {
                (Some(b), _) if install::archive_kind(&b.archive) != ArchiveKind::Unsupported => Dist::Binary(b),
                (_, Some(n)) => n,
                (Some(_), None) => Dist::Unsupported("format"),
                // Ada entri untuk platform ini/npx, tetapi isinya ditolak (bukan https, sha rusak, paket aneh).
                (None, None) if has("npx") || dist.and_then(|d| d.get("binary")).and_then(|b| b.get(platform)).is_some() => Dist::Unsupported("invalid"),
                (None, None) if has("uvx") => Dist::Unsupported("python"),
                (None, None) => Dist::Unsupported("platform"),
            };
            Some(CatalogEntry { name: s("name").unwrap_or_else(|| reg_id.clone()), description: s("description").unwrap_or_default(), website: s("website").or_else(|| s("repository")), icon: s("icon").filter(|u| u.starts_with("https://")), reg_id, version, dist })
        })
        .collect();
    out.sort_by_key(|e| e.name.to_lowercase());
    out
}

fn cache_path(tools: &Path) -> std::path::PathBuf {
    tools.join("registry.json")
}

/// Katalog dari cadangan registry terakhir (tanpa jaringan).
pub fn cached(tools: &Path) -> Vec<CatalogEntry> {
    let Some(plat) = install::platform() else { return vec![] };
    std::fs::read_to_string(cache_path(tools)).map(|t| parse_catalog(&t, plat)).unwrap_or_default()
}

/// Ambil registry terbaru (lalu simpan sebagai cadangan). Gagal jaringan = cadangan. Memblokir.
pub fn refresh(tools: &Path) -> Result<Vec<CatalogEntry>, String> {
    let plat = install::platform().ok_or("platform ini belum didukung")?;
    match install::fetch_registry() {
        Ok(text) => {
            let list = parse_catalog(&text, plat);
            if !list.is_empty() {
                let _ = std::fs::create_dir_all(tools);
                let _ = std::fs::write(cache_path(tools), &text);
                return Ok(list);
            }
            Err("isi ACP Registry tidak bisa dibaca".into())
        }
        Err(e) => {
            let c = cached(tools);
            if c.is_empty() { Err(e) } else { Ok(c) }
        }
    }
}

// ---------------- ikon ----------------

/// Batas ukuran ikon SVG dari registry.
const ICON_MAX: u64 = 64 * 1024;

fn icon_dir() -> &'static OnceLock<PathBuf> {
    static D: OnceLock<PathBuf> = OnceLock::new();
    &D
}

/// Ikon yang sudah dibaca dari disk (None = tidak ada). Dikosongkan setelah ikon baru diunduh.
fn icon_cache() -> &'static Mutex<HashMap<String, Option<String>>> {
    static C: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    C.get_or_init(Default::default)
}

fn icon_file(dir: &Path, reg_id: &str) -> PathBuf {
    dir.join("icons").join(format!("{reg_id}.svg"))
}

/// Isi SVG yang layak dipakai sebagai ikon: diawali tag `<svg`, tanpa skrip/tautan luar, ukuran tetap besar agar tajam.
pub fn clean_svg(text: &str) -> Option<String> {
    let t = text.trim_start_matches('\u{feff}').trim();
    let start = t.find("<svg")?;
    let lower = t.to_ascii_lowercase();
    if lower.contains("<script") || lower.contains("href=\"http") || lower.contains("<foreignobject") {
        return None;
    }
    let body = &t[start..];
    let end = body.find('>')?;
    let tag = crate::core::re::re(r#"\s(width|height)="[^"]*""#).replace_all(&body[..end], "").to_string();
    Some(format!("{tag} width=\"64\" height=\"64\"{}", &body[end..]))
}

/// SVG ikon registry untuk `reg_id` (sudah diunduh), dari cache memori.
pub fn icon_svg(reg_id: &str) -> Option<String> {
    let dir = icon_dir().get()?;
    let mut c = icon_cache().lock().unwrap_or_else(|e| e.into_inner());
    c.entry(reg_id.to_string()).or_insert_with(|| std::fs::read_to_string(icon_file(dir, reg_id)).ok().and_then(|t| clean_svg(&t))).clone()
}

/// Ikon registry untuk provider (`acp-reg-<id>`).
pub fn provider_icon_svg(provider: &str) -> Option<String> {
    icon_svg(provider.strip_prefix("acp-reg-")?)
}

/// Unduh ikon yang belum ada untuk `entries` (8 sekaligus). Memblokir; panggil dari latar. Hasil: jumlah ikon baru.
pub fn fetch_icons(tools: &Path, entries: &[CatalogEntry]) -> usize {
    let todo: Vec<(String, PathBuf)> = entries.iter().filter_map(|e| Some((e.icon.clone()?, icon_file(tools, &e.reg_id)))).filter(|(_, p)| !p.is_file()).collect();
    let _ = std::fs::create_dir_all(tools.join("icons"));
    let done = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for chunk in todo.chunks(todo.len().div_ceil(8).max(1)) {
            let done = &done;
            sc.spawn(move || {
                for (url, path) in chunk {
                    let Ok(text) = install::get_small_text(url, ICON_MAX) else { continue };
                    if clean_svg(&text).is_some() && std::fs::write(path, text).is_ok() {
                        done.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                }
            });
        }
    });
    let n = done.into_inner();
    if n > 0 {
        icon_cache().lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
    n
}

// ---------------- agent dinamis ----------------

fn registered() -> &'static RwLock<Vec<&'static AgentDef>> {
    static R: OnceLock<RwLock<Vec<&'static AgentDef>>> = OnceLock::new();
    R.get_or_init(Default::default)
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Agent katalog yang terdaftar (sudah dipasang), urut nama.
pub fn agents() -> Vec<&'static AgentDef> {
    registered().read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Daftarkan agent katalog `id` (`reg-…`) bernama `name`. Sudah ada = nama diperbarui bila berubah.
/// Definisi dibocorkan sengaja (`&'static`): jumlahnya kecil dan hanya bertambah saat pengguna memasang agent.
pub fn register(id: &str, name: &str) -> &'static AgentDef {
    let mut list = registered().write().unwrap_or_else(|e| e.into_inner());
    if let Some(d) = list.iter().find(|d| d.id == id && d.name == name) {
        return d;
    }
    let reg = id.strip_prefix(PREFIX).unwrap_or(id);
    let def: &'static AgentDef = Box::leak(Box::new(AgentDef {
        id: leak(id.to_string()),
        provider_id: leak(format!("acp-{id}")),
        name: leak(if name.is_empty() { reg.to_string() } else { name.to_string() }),
        cli: "",
        login: "",
        adapter: None,
        native_args: &[],
        home_bins: &[],
        strip_env: &[],
        home_env: "",
        home_dir: "",
        login_args: &[],
        login_opens_browser: true,
        shared: &[],
        signed_in_files: &[],
        account_env: &[],
        profile_home: false,
        registry_id: Some(leak(reg.to_string())),
        // Kosong = metode login dipilih dari `authMethods` yang diumumkan agent saat `initialize`.
        acp_login: Some(""),
        bundled_cli: None,
    }));
    list.retain(|d| d.id != id);
    list.push(def);
    list.sort_by_key(|d| d.name.to_lowercase());
    def
}

pub fn unregister(id: &str) {
    registered().write().unwrap_or_else(|e| e.into_inner()).retain(|d| d.id != id);
}

/// Daftarkan semua agent katalog yang sudah terpasang di `tools` (dipanggil saat host dibuat).
pub fn scan(tools: &Path) {
    let _ = icon_dir().set(tools.to_path_buf());
    for (id, d) in install::installed_markers(tools, PREFIX) {
        register(&id, &d.name);
    }
}

pub fn is_catalog(id: &str) -> bool {
    id.starts_with(PREFIX)
}

/// Pasang entri katalog. Memblokir; panggil dari latar. Hasil: definisi agent yang terdaftar.
pub fn install(e: &CatalogEntry, tools: &Path) -> Result<&'static AgentDef, String> {
    let id = e.agent_id();
    let r = match &e.dist {
        Dist::Binary(b) => {
            install::note(&id, "Membaca ACP Registry…");
            let mut b = b.clone();
            b.name = e.name.clone();
            install::install_dist(&id, &b, tools).map(|_| ())
        }
        Dist::Npx { package, args, env } => install_npm(&id, e, package, args, env, tools),
        Dist::Unsupported(why) => Err(format!("{} belum bisa dipasang: {why}", e.name)),
    };
    install::done(&id);
    r.map(|()| register(&id, &e.name))
}

/// Nama paket tanpa versi (`@scope/nama@1.2` → `@scope/nama`).
pub fn package_name(spec: &str) -> &str {
    match spec.rfind('@') {
        Some(i) if i > 0 => &spec[..i],
        _ => spec,
    }
}

/// Skrip `bin` paket npm dari isi `package.json`: entri yang namanya sama dengan nama paket, atau satu-satunya.
pub fn bin_script(package_json: &str, package: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(package_json).ok()?;
    match v.get("bin")? {
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Object(m) => {
            let base = package.rsplit('/').next().unwrap_or(package);
            m.get(base).or_else(|| (m.len() == 1).then(|| m.values().next()).flatten()).or_else(|| m.values().next()).and_then(|x| x.as_str()).map(str::to_string)
        }
        _ => None,
    }
}

fn install_npm(id: &str, e: &CatalogEntry, package: &str, args: &[String], env: &[(String, String)], tools: &Path) -> Result<(), String> {
    let dir = install::binary_dir(tools, id, &e.version);
    let tmp = dir.with_extension("tmp");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let mut launch = super::agents::npm_launch(tools, id)?;
    launch.args.extend(["install".into(), "--no-audit".into(), "--no-fund".into(), "--omit=dev".into(), "--prefix".into(), tmp.display().to_string(), package.to_string()]);
    install::note(id, &format!("Memasang {} lewat npm…", e.name));
    let mut cmd = super::rpc::command(&launch);
    cmd.current_dir(&tmp);
    let out = cmd.output().map_err(|e| format!("gagal menjalankan npm: {e}"))?;
    if !out.status.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        let err = String::from_utf8_lossy(&out.stderr);
        let last: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).rev().take(4).collect();
        return Err(format!("npm gagal: {}", last.into_iter().rev().collect::<Vec<_>>().join(" | ")));
    }
    let name = package_name(package);
    let pkg_dir = tmp.join("node_modules").join(name);
    let script = std::fs::read_to_string(pkg_dir.join("package.json")).ok().and_then(|t| bin_script(&t, name)).ok_or("paket npm terpasang, tetapi programnya (bin) tidak ditemukan")?;
    let rel = install::safe_rel(&Path::new("node_modules").join(name).join(&script).to_string_lossy()).ok_or("jalur program paket tidak sah")?;
    if !tmp.join(&rel).is_file() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err("paket npm terpasang, tetapi berkas programnya tidak ada".into());
    }
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::rename(&tmp, &dir).map_err(|e| format!("gagal memindahkan paket: {e}"))?;
    let d = BinaryDist { version: e.version.clone(), archive: format!("npm:{package}"), cmd: rel.to_string_lossy().into_owned(), args: args.to_vec(), name: e.name.clone(), env: env.to_vec(), node: true, ..Default::default() };
    install::finish_install(id, &d, &dir, tools)?;
    // npm milik pengguna tanpa node di PATH (jarang): pasang Node.js Zandor agar program bisa jalan.
    if super::agents::find_node(tools).is_none() {
        install::ensure_node(tools, id)?;
    }
    Ok(())
}

/// Hapus agent katalog `id` (program dan pendaftarannya). Konfigurasi/akun tidak disentuh.
pub fn uninstall(id: &str, tools: &Path) -> Result<(), String> {
    if !is_catalog(id) {
        return Err("hanya agent dari katalog yang bisa dihapus".into());
    }
    install::uninstall(id, tools)?;
    unregister(id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const REG: &str = r#"{"version":"1","agents":[
        {"id":"cursor","name":"Cursor","version":"2026.12.04","description":"Agent Cursor","website":"https://cursor.com",
         "distribution":{"binary":{"windows-x86_64":{"archive":"https://downloads.cursor.com/x/agent.zip","cmd":"./dist-package\\cursor-agent.cmd","args":["acp"]}}}},
        {"id":"github-copilot-cli","name":"GitHub Copilot","version":"1.0.123","distribution":{"npx":{"package":"@github/copilot@1.0.123","args":["--acp"]}}},
        {"id":"poolside","name":"Poolside","version":"1","distribution":{"binary":{"windows-x86_64":{"archive":"https://x/p.tar.gz","cmd":"./p.exe","sha256":"5cbadd4f4df698572473d8890fc26ec2dc1724501f06e3a963941daec2bd21d6"}}}},
        {"id":"fast-agent","name":"fast-agent","version":"1","distribution":{"uvx":{"package":"fast-agent-acp==1"}}},
        {"id":"vt","name":"VT Code","version":"2","distribution":{"binary":{"windows-x86_64":{"archive":"https://x/vt.zip","cmd":"vtcode.exe","env":{"VT_ACP_ENABLED":"1"}}}}},
        {"id":"claude-acp","name":"Claude Agent","version":"1","distribution":{"npx":{"package":"@agentclientprotocol/claude-agent-acp@1"}}},
        {"id":"../jahat","name":"Jahat","version":"1","distribution":{"npx":{"package":"x@1"}}},
        {"id":"npm-jahat","name":"Npm","version":"1","distribution":{"npx":{"package":"git+https://evil/x"}}},
        {"id":"bin-jahat","name":"Bin","version":"1","distribution":{"binary":{"windows-x86_64":{"archive":"http://x/a.zip","cmd":"a.exe"}}}}
    ]}"#;

    #[test]
    fn katalog_dibaca_per_platform() {
        let c = parse_catalog(REG, "windows-x86_64");
        let by = |id: &str| c.iter().find(|e| e.reg_id == id).cloned();
        assert!(by("claude-acp").is_none(), "agent bawaan tidak ikut katalog");
        assert!(by("../jahat").is_none());
        let cur = by("cursor").unwrap();
        assert_eq!(cur.agent_id(), "reg-cursor");
        let Dist::Binary(b) = &cur.dist else { panic!("{:?}", cur.dist) };
        assert_eq!((b.cmd.as_str(), b.args.clone(), b.sha256.as_str()), ("./dist-package\\cursor-agent.cmd", vec!["acp".to_string()], ""));
        assert_eq!(by("github-copilot-cli").unwrap().dist, Dist::Npx { package: "@github/copilot@1.0.123".into(), args: vec!["--acp".into()], env: vec![] });
        assert!(matches!(by("poolside").unwrap().dist, Dist::Unsupported(_)));
        assert_eq!(by("fast-agent").unwrap().dist, Dist::Unsupported("python"));
        assert_eq!(by("poolside").unwrap().dist, Dist::Unsupported("format"));
        assert_eq!(by("npm-jahat").unwrap().dist, Dist::Unsupported("invalid"));
        let Dist::Binary(vt) = by("vt").unwrap().dist else { panic!() };
        assert_eq!(vt.env, vec![("VT_ACP_ENABLED".to_string(), "1".to_string())]);
        assert!(!by("npm-jahat").unwrap().installable());
        assert!(!by("bin-jahat").unwrap().installable());
        // Platform lain: Cursor tidak punya biner di sini.
        assert!(!parse_catalog(REG, "linux-aarch64").iter().find(|e| e.reg_id == "cursor").unwrap().installable());
        let names: Vec<_> = c.iter().map(|e| e.name.to_lowercase()).collect();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted);
    }

    #[test]
    fn ikon_svg_dibersihkan() {
        let s = clean_svg("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 40 40\"><path fill=\"currentColor\" d=\"M0 0h1\"/></svg>").unwrap();
        assert!(s.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 40 40\" width=\"64\" height=\"64\">"), "{s}");
        assert!(clean_svg("<svg><script>x</script></svg>").is_none());
        assert!(clean_svg("<html>bukan svg</html>").is_none());
        let c = parse_catalog(REG, "windows-x86_64");
        assert!(c.iter().all(|e| e.icon.as_deref().is_none_or(|u| u.starts_with("https://"))));
    }

    #[test]
    fn nama_paket_dan_bin() {
        assert_eq!(package_name("@github/copilot@1.0.123"), "@github/copilot");
        assert_eq!(package_name("cline@3.0.76"), "cline");
        assert_eq!(package_name("cline"), "cline");
        assert_eq!(bin_script(r#"{"bin":"./cli.js"}"#, "x").as_deref(), Some("./cli.js"));
        assert_eq!(bin_script(r#"{"bin":{"copilot":"npm-loader.js","lain":"b.js"}}"#, "@github/copilot").as_deref(), Some("npm-loader.js"));
        assert_eq!(bin_script(r#"{"bin":{"qodercli":"bin/q.js"}}"#, "@qoder-ai/qodercli").as_deref(), Some("bin/q.js"));
        assert!(bin_script(r#"{"name":"x"}"#, "x").is_none());
    }

    #[test]
    fn agent_terpasang_terdaftar_dari_penanda() {
        let tools = std::env::temp_dir().join(format!("zandor-cat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tools);
        let dir = install::binary_dir(&tools, "reg-ujicoba", "1.0");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ujicoba.exe"), b"x").unwrap();
        let d = BinaryDist { version: "1.0".into(), cmd: "./ujicoba.exe".into(), args: vec!["acp".into()], name: "Uji Coba".into(), env: vec![("A".into(), "1".into())], ..Default::default() };
        install::finish_install("reg-ujicoba", &d, &dir, &tools).unwrap();
        scan(&tools);
        let def = super::super::agents::by_id("reg-ujicoba").expect("terdaftar");
        assert_eq!((def.name, def.provider_id, def.registry_id), ("Uji Coba", "acp-reg-ujicoba", Some("ujicoba")));
        assert!(super::super::agents::by_provider("acp-reg-ujicoba").is_some());
        assert_eq!(install::installed_launch("reg-ujicoba", &tools).map(|(_, a, e)| (a, e)), Some((vec!["acp".to_string()], vec![("A".to_string(), "1".to_string())])));
        uninstall("reg-ujicoba", &tools).unwrap();
        assert!(super::super::agents::by_id("reg-ujicoba").is_none());
        assert!(!dir.exists());
        let _ = std::fs::remove_dir_all(tools);
    }
}
