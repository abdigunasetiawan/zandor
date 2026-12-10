//! Pemasang program agent resmi ke folder Zandor (P1), tanpa perlu CLI atau Node.js milik pengguna.
//!
//! - Biner agent dari **ACP Registry** (`cdn.agentclientprotocol.com`): arsip resmi per platform beserta sha256-nya.
//!   Registry diambil langsung, lalu disimpan sebagai cadangan; bila keduanya gagal dipakai entri bawaan yang dikunci.
//! - **Node.js portabel** dari `nodejs.org` (diverifikasi dengan `SHASUMS256.txt` rilis itu) untuk adaptor npm
//!   (Claude, Codex) bila Node.js tidak terpasang. Adaptor itu membawa CLI resminya sendiri (`claude.exe`, `codex.exe`).
//!
//! Setiap unduhan diverifikasi sha256 sebelum diekstrak; ekstraksi ke folder sementara lalu dipindah utuh, jadi
//! pemasangan yang gagal di tengah jalan tidak meninggalkan program setengah jadi.
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const REGISTRY_URL: &str = "https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json";
/// Versi Node.js portabel yang dipasang Zandor (LTS). Hash diambil dari `SHASUMS256.txt` rilis yang sama.
pub const NODE_VERSION: &str = "26.14.0";
/// Berkas penanda pemasangan biner agent (versi, perintah, argumen).
const MARKER: &str = "zandor-install.json";

/// Satu distribusi biner agent untuk platform ini.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BinaryDist {
    pub version: String,
    pub archive: String,
    /// Jalur program di dalam arsip (mis. `./agy_acp_server.exe`). Untuk paket npm: skrip `bin` di dalam folder.
    pub cmd: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// Kosong = registry tidak memberi sha256 untuk arsip ini (unduhan tetap lewat https dari penerbitnya).
    #[serde(default)]
    pub sha256: String,
    /// Nama agent untuk tampilan (agent katalog).
    #[serde(default)]
    pub name: String,
    /// Variabel lingkungan wajib dari registry (mis. penanda mode ACP).
    #[serde(default)]
    pub env: Vec<(String, String)>,
    /// Program dijalankan lewat Node.js (paket npm dari katalog).
    #[serde(default)]
    pub node: bool,
}

/// Entri bawaan (registry 2026-12-10) dipakai bila registry dan cadangannya tidak bisa dibaca.
fn pinned(registry_id: &str, platform: &str) -> Option<BinaryDist> {
    let (archive, cmd, sha) = match (registry_id, platform) {
        ("antigravity-acp", "windows-x86_64") => (
            "https://dl.google.com/agy-extensions/releases/windows/agy-acp-server-1.5.2-windows-x86_64.zip",
            "./agy_acp_server.exe",
            "5cbadd4f4df698572473d8890fc26ec2dc1724501f06e3a963941daec2bd21d6",
        ),
        ("antigravity-acp", "windows-aarch64") => (
            "https://dl.google.com/agy-extensions/releases/windows/agy-acp-server-1.5.2-windows-arm64.zip",
            "./agy_acp_server.exe",
            "8a4b2ea8df2ffefae33309348752e9119d21a6d36090c0eb48631c2e8f5781ab",
        ),
        _ => return None,
    };
    Some(BinaryDist { version: "1.5.2".into(), archive: archive.into(), cmd: cmd.into(), sha256: sha.into(), ..Default::default() })
}

/// Kunci platform gaya ACP Registry (`windows-x86_64`, `darwin-aarch64`, ...).
pub fn platform() -> Option<&'static str> {
    Some(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "windows-x86_64",
        ("windows", "aarch64") => "windows-aarch64",
        ("macos", "x86_64") => "darwin-x86_64",
        ("macos", "aarch64") => "darwin-aarch64",
        ("linux", "x86_64") => "linux-x86_64",
        ("linux", "aarch64") => "linux-aarch64",
        _ => return None,
    })
}

/// Ambil distribusi biner `registry_id` untuk `platform` dari isi registry.
pub fn parse_registry(text: &str, registry_id: &str, platform: &str) -> Option<BinaryDist> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let a = v.get("agents")?.as_array()?.iter().find(|a| a.get("id").and_then(|x| x.as_str()) == Some(registry_id))?;
    let b = a.get("distribution")?.get("binary")?.get(platform)?;
    let s = |k: &str| b.get(k).and_then(|x| x.as_str()).map(str::to_string);
    let sha = s("sha256")?;
    if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let archive = s("archive")?;
    if !archive.starts_with("https://") {
        return None;
    }
    Some(BinaryDist {
        version: a.get("version")?.as_str()?.to_string(),
        archive,
        cmd: s("cmd")?,
        args: b.get("args").and_then(|x| x.as_array()).map(|xs| xs.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default(),
        sha256: sha.to_ascii_lowercase(),
        ..Default::default()
    })
}

fn http(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .tls_config(ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
        .build()
        .into()
}

fn get_text(url: &str) -> Result<String, String> {
    let mut r = http(Duration::from_secs(30)).get(url).call().map_err(|e| format!("gagal membuka {url}: {e}"))?;
    r.body_mut().with_config().limit(8 << 20).read_to_string().map_err(|e| format!("gagal membaca {url}: {e}"))
}

/// Teks kecil dari `url` (mis. ikon SVG), maksimal `limit` byte. Memblokir.
pub fn get_small_text(url: &str, limit: u64) -> Result<String, String> {
    let mut r = http(Duration::from_secs(15)).get(url).call().map_err(|e| format!("gagal membuka {url}: {e}"))?;
    r.body_mut().with_config().limit(limit).read_to_string().map_err(|e| format!("gagal membaca {url}: {e}"))
}

/// Isi ACP Registry terbaru dari jaringan.
pub fn fetch_registry() -> Result<String, String> {
    get_text(REGISTRY_URL)
}

/// Distribusi biner agent: registry langsung → cadangan registry di `cache` → entri bawaan.
pub fn registry_binary(registry_id: &str, cache: &Path) -> Result<BinaryDist, String> {
    let plat = platform().ok_or("platform ini belum didukung")?;
    if let Ok(text) = get_text(REGISTRY_URL) {
        if let Some(d) = parse_registry(&text, registry_id, plat) {
            let _ = std::fs::create_dir_all(cache.parent().unwrap_or(Path::new(".")));
            let _ = std::fs::write(cache, &text);
            return Ok(d);
        }
    }
    std::fs::read_to_string(cache)
        .ok()
        .and_then(|t| parse_registry(&t, registry_id, plat))
        .or_else(|| pinned(registry_id, plat))
        .ok_or_else(|| format!("tidak ada program {registry_id} untuk {plat} di ACP Registry"))
}

// ---------------- kemajuan (dibaca UI) ----------------

fn progress_map() -> &'static Mutex<HashMap<String, String>> {
    static P: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    P.get_or_init(Default::default)
}

fn set_progress(key: &str, text: Option<String>) {
    let mut m = progress_map().lock().unwrap_or_else(|e| e.into_inner());
    match text {
        Some(t) => m.insert(key.to_string(), t),
        None => m.remove(key),
    };
}

/// Teks kemajuan pemasangan agent `key` (None = tidak sedang memasang).
pub fn progress(key: &str) -> Option<String> {
    progress_map().lock().unwrap_or_else(|e| e.into_inner()).get(key).cloned()
}

fn mb(n: u64) -> String {
    format!("{:.0} MB", n as f64 / 1_048_576.)
}

// ---------------- unduh + verifikasi + ekstrak ----------------

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Unduh `url` ke `dest`, tolak bila sha256-nya bukan `sha256` (kosong = registry tidak memberi hash; tidak dicek).
/// `label` untuk teks kemajuan agent `key`.
pub fn download_verified(url: &str, sha256: &str, dest: &Path, key: &str, label: &str) -> Result<(), String> {
    let part = dest.with_extension("part");
    let mut resp = http(Duration::from_secs(1800)).get(url).call().map_err(|e| format!("gagal mengunduh {label}: {e}"))?;
    let total = resp.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
    let mut reader = resp.body_mut().as_reader();
    let mut out = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    let (mut done, mut last) = (0u64, 0u64);
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("unduhan {label} terputus: {e}"))?;
        if n == 0 {
            break;
        }
        done += n as u64;
        h.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        if done - last >= 1 << 20 || last == 0 {
            last = done;
            let of = total.map(|t| format!(" / {}", mb(t))).unwrap_or_default();
            set_progress(key, Some(format!("Mengunduh {label}: {}{of}", mb(done))));
        }
    }
    drop(out);
    let sum = hex(&h.finalize());
    if !sha256.is_empty() && !sum.eq_ignore_ascii_case(sha256) {
        let _ = std::fs::remove_file(&part);
        return Err(format!("{label} terunduh tidak cocok dengan sha256 resmi; dibatalkan demi keamanan"));
    }
    let _ = std::fs::remove_file(dest);
    std::fs::rename(&part, dest).map_err(|e| e.to_string())
}

/// Jalur entri arsip yang aman (relatif, tanpa `..`, tanpa akar). None = ditolak.
pub fn safe_rel(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(x) => out.push(x),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

/// Ekstrak zip ke `dir` (entri berbahaya seperti `../x` ditolak).
pub fn extract_zip(zip_path: &Path, dir: &Path) -> Result<(), String> {
    let f = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(std::io::BufReader::new(f)).map_err(|e| format!("arsip rusak: {e}"))?;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| format!("arsip rusak: {e}"))?;
        let rel = safe_rel(e.name()).ok_or_else(|| format!("entri arsip tidak aman: {}", e.name()))?;
        let out = dir.join(rel);
        if e.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(p) = out.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut w = std::fs::File::create(&out).map_err(|e| e.to_string())?;
        std::io::copy(&mut e, &mut w).map_err(|e| format!("gagal mengekstrak: {e}"))?;
        #[cfg(unix)]
        if let Some(mode) = e.unix_mode() {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&out, std::fs::Permissions::from_mode(mode));
        }
    }
    Ok(())
}

/// Bentuk unduhan menurut tautannya.
#[derive(Debug, PartialEq)]
pub enum ArchiveKind {
    Zip,
    /// Program tunggal (mis. `.exe`) tanpa arsip.
    Raw,
    Unsupported,
}

pub fn archive_kind(url: &str) -> ArchiveKind {
    let path = url.split(['?', '#']).next().unwrap_or(url).to_ascii_lowercase();
    if path.ends_with(".zip") {
        ArchiveKind::Zip
    } else if [".tar.gz", ".tgz", ".tar.xz", ".tar.bz2", ".tar", ".7z", ".gz", ".dmg", ".pkg", ".msi"].iter().any(|e| path.ends_with(e)) {
        ArchiveKind::Unsupported
    } else {
        ArchiveKind::Raw
    }
}

/// Unduh, verifikasi, dan ekstrak arsip ke `final_dir` secara utuh (folder sementara lalu dipindah). Unduhan
/// program tunggal disimpan sebagai `cmd` (jalur program dari registry).
fn install_archive(url: &str, sha256: &str, final_dir: &Path, key: &str, label: &str, cmd: &str) -> Result<(), String> {
    let kind = archive_kind(url);
    if kind == ArchiveKind::Unsupported {
        return Err(format!("format arsip {label} belum didukung"));
    }
    let parent = final_dir.parent().ok_or("folder tujuan tidak sah")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let name = final_dir.file_name().and_then(|n| n.to_str()).unwrap_or("agent");
    let zip_path = parent.join(format!("{name}.zip"));
    let tmp = parent.join(format!("{name}.tmp"));
    let _ = std::fs::remove_dir_all(&tmp);
    download_verified(url, sha256, &zip_path, key, label)?;
    set_progress(key, Some(format!("Memasang {label}…")));
    let unpack = || match kind {
        ArchiveKind::Raw => {
            let rel = safe_rel(cmd).ok_or("perintah registry tidak sah")?;
            let out = tmp.join(rel);
            std::fs::create_dir_all(out.parent().unwrap_or(&tmp)).map_err(|e| e.to_string())?;
            std::fs::copy(&zip_path, &out).map(|_| ()).map_err(|e| e.to_string())
        }
        _ => extract_zip(&zip_path, &tmp),
    };
    let r = unpack().and_then(|_| {
        let _ = std::fs::remove_dir_all(final_dir);
        std::fs::rename(&tmp, final_dir).map_err(|e| format!("gagal memindahkan hasil ekstrak: {e}"))
    });
    let _ = std::fs::remove_file(&zip_path);
    if r.is_err() {
        let _ = std::fs::remove_dir_all(&tmp);
    }
    r
}

// ---------------- biner agent ----------------

/// Folder biner agent: `<tools>/<id>-bin@<versi>`.
pub(crate) fn binary_dir(tools: &Path, id: &str, version: &str) -> PathBuf {
    tools.join(format!("{id}-bin@{version}"))
}

/// Pasang biner agent `id` dari registry. Memblokir; panggil dari latar.
pub fn install_binary(id: &str, registry_id: &str, tools: &Path) -> Result<PathBuf, String> {
    set_progress(id, Some("Membaca ACP Registry…".into()));
    let r = registry_binary(registry_id, &tools.join("registry.json")).and_then(|d| install_dist(id, &d, tools));
    set_progress(id, None);
    r
}

/// Pasang distribusi biner `d` sebagai agent `id` (arsip/program tunggal). Memblokir; panggil dari latar.
pub fn install_dist(id: &str, d: &BinaryDist, tools: &Path) -> Result<PathBuf, String> {
    let dir = binary_dir(tools, id, &d.version);
    install_archive(&d.archive, &d.sha256, &dir, id, &format!("program agent {}", d.version), &d.cmd)?;
    let program = dir.join(safe_rel(&d.cmd).ok_or("perintah registry tidak sah")?);
    if !program.is_file() {
        let _ = std::fs::remove_dir_all(&dir);
        return Err("arsip terpasang, tetapi program agent tidak ditemukan di dalamnya".into());
    }
    finish_install(id, d, &dir, tools)?;
    Ok(program)
}

/// Tulis penanda pemasangan di `dir` lalu buang versi lama agent `id`.
pub(crate) fn finish_install(id: &str, d: &BinaryDist, dir: &Path, tools: &Path) -> Result<(), String> {
    std::fs::write(dir.join(MARKER), serde_json::to_vec(d).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    for old in list_binary_dirs(tools, id).into_iter().filter(|p| p != dir) {
        let _ = std::fs::remove_dir_all(old);
    }
    Ok(())
}

/// Hapus semua program agent `id` yang dipasang Zandor.
pub fn uninstall(id: &str, tools: &Path) -> Result<(), String> {
    for d in list_binary_dirs(tools, id) {
        std::fs::remove_dir_all(&d).map_err(|e| format!("gagal menghapus {}: {e}", d.display()))?;
    }
    Ok(())
}

/// Penanda semua agent terpasang yang namanya berawalan `prefix` (agent katalog): (id, penanda).
pub fn installed_markers(tools: &Path, prefix: &str) -> Vec<(String, BinaryDist)> {
    let Ok(rd) = std::fs::read_dir(tools) else { return vec![] };
    rd.flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            let (id, _) = name.split_once("-bin@")?;
            if !id.starts_with(prefix) || name.ends_with(".tmp") || name.ends_with(".zip") {
                return None;
            }
            let d: BinaryDist = serde_json::from_str(&std::fs::read_to_string(e.path().join(MARKER)).ok()?).ok()?;
            Some((id.to_string(), d))
        })
        .collect()
}

fn list_binary_dirs(tools: &Path, id: &str) -> Vec<PathBuf> {
    let prefix = format!("{id}-bin@");
    std::fs::read_dir(tools)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_name().to_str().is_some_and(|n| n.starts_with(&prefix) && !n.ends_with(".tmp") && !n.ends_with(".zip")))
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default()
}

/// Biner agent `id` yang sudah dipasang Zandor: (program, argumen). None = belum.
pub fn installed_binary(id: &str, tools: &Path) -> Option<(PathBuf, Vec<String>)> {
    installed_launch(id, tools).map(|(p, a, _)| (p, a))
}

/// Cara menjalankan agent `id` yang dipasang Zandor: (program, argumen, env). Paket npm dijalankan dengan `node`
/// (milik pengguna atau milik Zandor); tanpa node = None.
pub fn installed_launch(id: &str, tools: &Path) -> Option<(PathBuf, Vec<String>, Vec<(String, String)>)> {
    list_binary_dirs(tools, id).into_iter().find_map(|dir| {
        let d: BinaryDist = serde_json::from_str(&std::fs::read_to_string(dir.join(MARKER)).ok()?).ok()?;
        let program = dir.join(safe_rel(&d.cmd)?);
        if !program.is_file() {
            return None;
        }
        if d.node {
            let node = super::agents::which("node").or_else(|| zandor_node(tools))?;
            let mut args = vec![program.display().to_string()];
            args.extend(d.args);
            return Some((node, args, d.env));
        }
        Some((program, d.args, d.env))
    })
}

// ---------------- Node.js portabel ----------------

fn node_platform() -> Option<&'static str> {
    Some(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "win-x64",
        ("windows", "aarch64") => "win-arm64",
        _ => return None,
    })
}

/// Zandor bisa memasang Node.js sendiri di platform ini.
pub fn node_installable() -> bool {
    node_platform().is_some()
}

fn node_dir(tools: &Path) -> Option<PathBuf> {
    Some(tools.join(format!("node-v{NODE_VERSION}-{}", node_platform()?)))
}

/// `node` milik Zandor (None = belum dipasang).
pub fn zandor_node(tools: &Path) -> Option<PathBuf> {
    let p = node_dir(tools)?.join(if cfg!(windows) { "node.exe" } else { "bin/node" });
    p.is_file().then_some(p)
}

/// Skrip npm di dalam Node.js milik Zandor.
pub fn zandor_npm_cli(tools: &Path) -> Option<PathBuf> {
    let p = node_dir(tools)?.join("node_modules").join("npm").join("bin").join("npm-cli.js");
    p.is_file().then_some(p)
}

/// sha256 berkas `file` dari isi `SHASUMS256.txt`.
pub fn shasum_for(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let (h, f) = (it.next()?, it.next()?);
        (f == file && h.len() == 64).then(|| h.to_ascii_lowercase())
    })
}

/// Pastikan Node.js milik Zandor ada (unduh dari nodejs.org bila belum). `key` = agent untuk teks kemajuan.
pub fn ensure_node(tools: &Path, key: &str) -> Result<PathBuf, String> {
    if let Some(n) = zandor_node(tools) {
        return Ok(n);
    }
    let plat = node_platform().ok_or("Node.js portabel belum didukung di platform ini; pasang Node.js sendiri")?;
    let base = format!("https://nodejs.org/dist/v{NODE_VERSION}");
    let name = format!("node-v{NODE_VERSION}-{plat}");
    set_progress(key, Some("Memeriksa Node.js resmi…".into()));
    let sums = get_text(&format!("{base}/SHASUMS256.txt"))?;
    let sha = shasum_for(&sums, &format!("{name}.zip")).ok_or("hash Node.js tidak ditemukan di SHASUMS256.txt")?;
    // Arsip berisi satu folder `node-v…-win-x64`; diekstrak ke folder sementara lalu folder dalamnya dipindah.
    let stage = tools.join(format!("{name}.stage"));
    let _ = std::fs::remove_dir_all(&stage);
    install_archive(&format!("{base}/{name}.zip"), &sha, &stage, key, &format!("Node.js {NODE_VERSION}"), "")?;
    let dir = node_dir(tools).ok_or("platform tidak didukung")?;
    let _ = std::fs::remove_dir_all(&dir);
    let moved = std::fs::rename(stage.join(&name), &dir).map_err(|e| format!("gagal memasang Node.js: {e}"));
    let _ = std::fs::remove_dir_all(&stage);
    moved?;
    zandor_node(tools).ok_or_else(|| "Node.js terpasang, tetapi node.exe tidak ditemukan".into())
}

/// Tulis teks kemajuan agent `key`.
pub fn note(key: &str, text: &str) {
    set_progress(key, Some(text.to_string()));
}

/// Akhiri teks kemajuan agent (dipakai pemanggil yang memakai `ensure_node`).
pub fn done(key: &str) {
    set_progress(key, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    const REG: &str = r#"{"version":"1.0.0","agents":[
        {"id":"antigravity-acp","version":"1.5.2","distribution":{"binary":{
            "windows-x86_64":{"archive":"https://dl.google.com/a.zip","cmd":"./agy_acp_server.exe","sha256":"5CBADD4F4DF698572473D8890FC26EC2DC1724501F06E3A963941DAEC2BD21D6"},
            "linux-x86_64":{"archive":"https://dl.google.com/b.zip","cmd":"./agy","args":["--uid="],"sha256":"99dd8612450805011619d7b8447ce374c289e00549d8557f36790e1dd6256852"}}}},
        {"id":"codex-acp","version":"2.13.0","distribution":{"npx":{"package":"@agentclientprotocol/codex-acp@2.13.0"}}},
        {"id":"jahat","version":"1","distribution":{"binary":{"windows-x86_64":{"archive":"http://x/a.zip","cmd":"a","sha256":"5cbadd4f4df698572473d8890fc26ec2dc1724501f06e3a963941daec2bd21d6"}}}}
    ]}"#;

    #[test]
    fn registry_dibaca_per_platform() {
        let d = parse_registry(REG, "antigravity-acp", "windows-x86_64").unwrap();
        assert_eq!(d.version, "1.5.2");
        assert_eq!(d.cmd, "./agy_acp_server.exe");
        assert_eq!(d.sha256, "5cbadd4f4df698572473d8890fc26ec2dc1724501f06e3a963941daec2bd21d6");
        assert_eq!(parse_registry(REG, "antigravity-acp", "linux-x86_64").unwrap().args, vec!["--uid=".to_string()]);
        // Tanpa biner, platform tak ada, atau tautan bukan https: ditolak.
        assert!(parse_registry(REG, "codex-acp", "windows-x86_64").is_none());
        assert!(parse_registry(REG, "antigravity-acp", "darwin-aarch64").is_none());
        assert!(parse_registry(REG, "jahat", "windows-x86_64").is_none());
        assert!(parse_registry("bukan json", "antigravity-acp", "windows-x86_64").is_none());
    }

    #[test]
    fn entri_bawaan_tersedia_di_windows() {
        let d = pinned("antigravity-acp", "windows-x86_64").unwrap();
        assert!(d.archive.starts_with("https://dl.google.com/"));
        assert_eq!(d.sha256.len(), 64);
        assert!(pinned("claude-acp", "windows-x86_64").is_none());
    }

    #[test]
    fn jalur_arsip_berbahaya_ditolak() {
        assert_eq!(safe_rel("./agy_acp_server.exe"), Some(PathBuf::from("agy_acp_server.exe")));
        assert_eq!(safe_rel("a/b/c.txt"), Some(PathBuf::from("a/b/c.txt")));
        assert!(safe_rel("../x").is_none());
        assert!(safe_rel("a/../../x").is_none());
        assert!(safe_rel("/etc/passwd").is_none());
        assert!(safe_rel("").is_none());
        #[cfg(windows)]
        assert!(safe_rel("C:\\Windows\\x").is_none());
    }

    #[test]
    fn hash_node_dari_shasums() {
        let sums = "aaaa  node-v1-win-x64.7z\n5cbadd4f4df698572473d8890fc26ec2dc1724501f06e3a963941daec2bd21d6  node-v26.14.0-win-x64.zip\n";
        assert_eq!(shasum_for(sums, "node-v26.14.0-win-x64.zip").as_deref(), Some("5cbadd4f4df698572473d8890fc26ec2dc1724501f06e3a963941daec2bd21d6"));
        assert!(shasum_for(sums, "node-v26.14.0-win-arm64.zip").is_none());
        assert!(shasum_for(sums, "node-v1-win-x64.7z").is_none());
    }

    #[test]
    fn zip_diekstrak_dan_biner_terdeteksi() {
        let root = std::env::temp_dir().join(format!("zandor-acp-inst-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let zp = root.join("a.zip");
        {
            let mut w = zip::ZipWriter::new(std::fs::File::create(&zp).unwrap());
            w.start_file("sub/prog.exe", zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(b"hai").unwrap();
            w.finish().unwrap();
        }
        let tools = root.join("tools");
        let dir = binary_dir(&tools, "antigravity", "1.5.2");
        extract_zip(&zp, &dir).unwrap();
        assert_eq!(std::fs::read(dir.join("sub/prog.exe")).unwrap(), b"hai");
        assert!(installed_binary("antigravity", &tools).is_none());
        let d = BinaryDist { version: "1.5.2".into(), archive: "https://x/a.zip".into(), cmd: "./sub/prog.exe".into(), args: vec!["acp".into()], sha256: "0".repeat(64), ..Default::default() };
        std::fs::write(dir.join(MARKER), serde_json::to_vec(&d).unwrap()).unwrap();
        assert_eq!(installed_binary("antigravity", &tools), Some((dir.join("sub/prog.exe"), vec!["acp".to_string()])));
        let _ = std::fs::remove_dir_all(root);
    }

    /// Unduhan sungguhan (±105 MB): `cargo test --offline pasang_antigravity_sungguhan -- --ignored`.
    #[test]
    #[ignore]
    fn pasang_antigravity_sungguhan() {
        let tools = std::env::temp_dir().join(format!("zandor-acp-real-agy-{}", std::process::id()));
        let p = install_binary("antigravity", "antigravity-acp", &tools).unwrap();
        assert!(p.is_file());
        assert_eq!(installed_binary("antigravity", &tools).map(|(p, _)| p.is_file()), Some(true));
        assert!(progress("antigravity").is_none());
        let _ = std::fs::remove_dir_all(tools);
    }

    /// Unduhan sungguhan (±35 MB): `cargo test --offline pasang_node_sungguhan -- --ignored`.
    #[test]
    #[ignore]
    fn pasang_node_sungguhan() {
        let tools = std::env::temp_dir().join(format!("zandor-acp-real-node-{}", std::process::id()));
        let node = ensure_node(&tools, "uji").unwrap();
        let out = std::process::Command::new(&node).arg("--version").output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), format!("v{NODE_VERSION}"));
        assert!(zandor_npm_cli(&tools).is_some());
        let _ = std::fs::remove_dir_all(tools);
    }

    #[test]
    fn jenis_unduhan_dari_tautan() {
        assert_eq!(archive_kind("https://x/a-windows.zip"), ArchiveKind::Zip);
        assert_eq!(archive_kind("https://x/duo-windows-x64.exe"), ArchiveKind::Raw);
        assert_eq!(archive_kind("https://x/dl?file=muse-x86-windows.exe"), ArchiveKind::Raw);
        assert_eq!(archive_kind("https://x/pool-windows-amd64.tar.gz"), ArchiveKind::Unsupported);
    }

    #[test]
    fn zip_jahat_ditolak() {
        let root = std::env::temp_dir().join(format!("zandor-acp-evil-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let zp = root.join("e.zip");
        {
            let mut w = zip::ZipWriter::new(std::fs::File::create(&zp).unwrap());
            w.start_file("../keluar.txt", zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(b"x").unwrap();
            w.finish().unwrap();
        }
        assert!(extract_zip(&zp, &root.join("out")).is_err());
        assert!(!root.join("keluar.txt").exists());
        let _ = std::fs::remove_dir_all(root);
    }
}
