//! Pembaruan otomatis (ADR-084): cek `latest.json` di GitHub Releases, unduh installer di latar, verifikasi
//! tanda tangan Ed25519 + SHA-256, lalu pasang senyap saat Zandor ditutup (atau saat pengguna memilih
//! "Mulai ulang sekarang"). Hanya aktif pada build rilis resmi (`ZANDOR_RELEASE_VERSION` di-set saat build)
//! yang dipasang lewat installer; build pengembangan tidak pernah memperbarui dirinya.
use gpui::{App, AppContext, Context, Entity, Global};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Manifes saluran publik: aset `latest.json` pada rilis GitHub terbaru (prerelease tidak dihitung "latest").
/// Saluran insider memakai rilis prerelease bertag tetap `insider` yang manifesnya ditimpa tiap rilis insider.
pub const MANIFEST_URL: &str = if cfg!(feature = "insider") {
    "https://github.com/abdigunasetiawan/zandor/releases/download/insider/latest.json"
} else {
    "https://github.com/abdigunasetiawan/zandor/releases/latest/download/latest.json"
};
/// Kunci publik Ed25519 (hex, 32 bita) pasangan kunci privat penanda tangan rilis (di luar repo).
const PUBLIC_KEY_HEX: &str = include_str!("update_key.pub");
/// Nama uninstaller yang ditulis installer; keberadaannya menandai Zandor yang dipasang.
pub const UNINSTALLER: &str = "uninstall.exe";

/// Alamat manifes. `ZANDOR_UPDATE_URL` hanya untuk menguji alur pembaruan terhadap server lokal; manifes tetap
/// harus bertanda tangan kunci yang tertanam, jadi override ini tidak melemahkan verifikasi.
fn manifest_url() -> String {
    std::env::var("ZANDOR_UPDATE_URL").ok().filter(|u| !u.is_empty()).unwrap_or_else(|| MANIFEST_URL.to_string())
}

const FIRST_CHECK: Duration = Duration::from_secs(5);
const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// Versi build rilis ini, atau `None` untuk build pengembangan.
pub fn release_version() -> Option<&'static str> {
    option_env!("ZANDOR_RELEASE_VERSION").filter(|v| !v.is_empty())
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Manifest {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub pub_date: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
    /// Tanda tangan Ed25519 (hex) atas `signed_message`.
    pub signature: String,
    /// Catatan rilis versi-versi sebelumnya (terbaru dulu), untuk popup riwayat update. Hanya teks tampilan.
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    /// Pembaruan delta: seluruh berkas terpasang versi ini (jalur relatif folder instalasi). Hanya yang berbeda dari
    /// berkas lokal yang diunduh. Kosong = hanya installer penuh.
    #[serde(default)]
    pub files: Vec<FileEntry>,
    /// Tanda tangan Ed25519 (hex) atas `files_message`.
    #[serde(default)]
    pub files_signature: String,
    /// Ukuran unduhan delta untuk instalasi ini (dihitung lokal saat cek), bila delta bisa dipakai.
    #[serde(skip)]
    pub delta_size: Option<u64>,
}

/// Satu berkas aplikasi pada manifes delta: isi asli (SHA-256, ukuran) dan aset gzip-nya.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct FileEntry {
    pub path: String,
    pub sha256: String,
    pub size: u64,
    pub url: String,
    pub gz_size: u64,
}

/// Pesan bertanda tangan untuk daftar berkas delta (urut jalur). Isi asli yang diikat; aset gzip diverifikasi lewat
/// isi hasil dekompresinya.
pub fn files_message(version: &str, files: &[FileEntry]) -> String {
    let mut v: Vec<&FileEntry> = files.iter().collect();
    v.sort_by(|a, b| a.path.cmp(&b.path));
    let mut s = format!("zandor-files\n{version}\n");
    for f in v {
        s.push_str(&format!("{}\n{}\n{}\n", f.path, f.sha256.to_ascii_lowercase(), f.size));
    }
    s
}

/// Jalur relatif aman: tanpa `..`, tanpa jalur absolut/drive, pemisah `/`.
fn safe_rel(path: &str) -> bool {
    !path.is_empty() && !path.contains(':') && !path.starts_with('/') && !path.starts_with('\\') && path.split(['/', '\\']).all(|c| !c.is_empty() && c != "." && c != "..")
}

pub fn verify_files(m: &Manifest, public_key: &[u8]) -> Result<(), String> {
    if m.files.is_empty() {
        return Err("manifes tanpa daftar berkas".into());
    }
    if m.files.iter().any(|f| !safe_rel(&f.path) || hex_decode(&f.sha256).is_none_or(|h| h.len() != 32)) {
        return Err("daftar berkas manifes tidak valid".into());
    }
    let sig = hex_decode(&m.files_signature).ok_or("tanda tangan daftar berkas tidak valid")?;
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, public_key)
        .verify(files_message(&m.version, &m.files).as_bytes(), &sig)
        .map_err(|_| "tanda tangan daftar berkas tidak cocok".to_string())
}

/// Berkas yang perlu diunduh untuk memperbarui folder `install`: yang belum ada atau isinya berbeda.
pub fn delta_plan(m: &Manifest, install: &Path) -> Vec<FileEntry> {
    m.files.iter().filter(|f| !sha256_file(&install.join(&f.path)).is_ok_and(|h| h.eq_ignore_ascii_case(&f.sha256))).cloned().collect()
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct HistoryEntry {
    pub version: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub notes: String,
}

/// Pesan yang ditandatangani skrip rilis. Versi, isi berkas (SHA-256), dan ukuran terikat bersama sehingga
/// manifes atau aset yang ditukar tidak lolos verifikasi.
pub fn signed_message(version: &str, sha256: &str, size: u64) -> String {
    format!("zandor-update\n{version}\n{}\n{size}", sha256.to_ascii_lowercase())
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn verify_manifest(m: &Manifest, public_key: &[u8]) -> Result<(), String> {
    if hex_decode(&m.sha256).is_none_or(|h| h.len() != 32) {
        return Err("sha256 manifes tidak valid".into());
    }
    let sig = hex_decode(&m.signature).ok_or("tanda tangan manifes tidak valid")?;
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, public_key)
        .verify(signed_message(&m.version, &m.sha256, m.size).as_bytes(), &sig)
        .map_err(|_| "tanda tangan manifes tidak cocok".to_string())
}

/// `candidate` lebih baru dari `current` (semver; pra-rilis lebih lama dari rilis bernomor sama).
pub fn is_newer(candidate: &str, current: &str) -> bool {
    let p = |v: &str| semver::Version::parse(v.trim().trim_start_matches('v')).ok();
    matches!((p(candidate), p(current)), (Some(a), Some(b)) if a > b)
}

/// Folder unduhan: `%LOCALAPPDATA%\Zandor\updates` (cache mesin, bukan data pengguna yang dijelajah).
pub fn updates_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Zandor").join("updates")
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
struct Pending {
    version: String,
    /// Installer penuh (kosong bila pembaruan delta).
    #[serde(default)]
    sha256: String,
    #[serde(default)]
    installer: PathBuf,
    /// Pembaruan delta: berkas siap pasang (jalur relatif instalasi → berkas di folder staging).
    #[serde(default)]
    files: Vec<StagedFile>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
struct StagedFile {
    path: String,
    sha256: String,
    staged: PathBuf,
}

/// Folder staging pembaruan delta versi `version`.
fn stage_dir(dir: &Path, version: &str) -> PathBuf {
    dir.join(format!("delta-{version}"))
}

fn remove_pending_payload(dir: &Path, p: &Pending) {
    if p.files.is_empty() {
        let _ = std::fs::remove_file(&p.installer);
    } else {
        let _ = std::fs::remove_dir_all(stage_dir(dir, &p.version));
    }
}

fn pending_file(dir: &Path) -> PathBuf {
    dir.join("pending.json")
}

fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex_encode(&h.finalize()))
}

/// Pembaruan tertunda yang masih sah: versinya lebih baru dan isi installer belum berubah.
fn valid_pending(dir: &Path, current: &str) -> Option<Pending> {
    let p: Pending = serde_json::from_str(&std::fs::read_to_string(pending_file(dir)).ok()?).ok()?;
    let intact = if p.files.is_empty() {
        sha256_file(&p.installer).is_ok_and(|h| h.eq_ignore_ascii_case(&p.sha256))
    } else {
        p.files.iter().all(|f| safe_rel(&f.path) && f.staged.starts_with(stage_dir(dir, &p.version)) && sha256_file(&f.staged).is_ok_and(|h| h.eq_ignore_ascii_case(&f.sha256)))
    };
    let ok = is_newer(&p.version, current) && intact;
    if !ok {
        let _ = std::fs::remove_file(pending_file(dir));
        remove_pending_payload(dir, &p);
    }
    ok.then_some(p)
}

/// Jalur exe dalam bentuk panjang (tanpa nama pendek 8.3 dan tanpa awalan `\\?\`), supaya cocok dengan jalur
/// proses yang dilaporkan Windows saat penerap mencari proses di folder instalasi.
fn current_exe() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let full = std::fs::canonicalize(&exe).unwrap_or(exe);
    let s = full.to_string_lossy();
    Some(PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s)))
}

fn exe_dir() -> Option<PathBuf> {
    current_exe()?.parent().map(Path::to_path_buf)
}

/// Mengapa pembaruan otomatis tidak aktif, atau `None` bila aktif.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disabled {
    /// Build pengembangan (tanpa versi rilis).
    DevBuild,
    /// Build rilis yang tidak dijalankan dari folder instalasi (mis. `target/release`).
    NotInstalled,
    /// Dipasang dari Microsoft Store (paket MSIX): pembaruan diurus Store, bukan Zandor.
    Store,
}

/// `true` bila Zandor berjalan dari paket MSIX (Microsoft Store). Paket terpasang selalu berada di
/// `...\WindowsApps\<nama paket>\`, jadi cukup periksa jalur exe tanpa API paket.
pub fn is_store_package() -> bool {
    exe_dir().is_some_and(|d| d.components().any(|c| c.as_os_str().eq_ignore_ascii_case("WindowsApps")))
}

fn disabled_reason() -> Option<Disabled> {
    if release_version().is_none() {
        return Some(Disabled::DevBuild);
    }
    if is_store_package() {
        return Some(Disabled::Store);
    }
    if !exe_dir().is_some_and(|d| d.join(UNINSTALLER).exists()) {
        return Some(Disabled::NotInstalled);
    }
    None
}

/// Jalankan skrip penerap terlepas: tunggu proses ini keluar, pasang installer senyap ke folder instalasi,
/// lalu (opsional) jalankan ulang Zandor. Berkas `pending.json` dihapus lebih dulu supaya kegagalan tidak
/// membuat percobaan berulang tiap start.
fn launch_apply(p: &Pending, relaunch: bool) -> Result<(), String> {
    let dir = updates_dir();
    let (Some(install), Some(exe)) = (exe_dir(), current_exe()) else { return Err("folder instalasi tidak diketahui".into()) };
    let delta = !p.files.is_empty();
    let script = dir.join(if delta { "apply-files.ps1" } else { "apply.ps1" });
    std::fs::write(&script, if delta { APPLY_FILES_PS1 } else { APPLY_PS1 }).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(pending_file(&dir));
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"]).arg(&script).arg("-AppPid").arg(std::process::id().to_string());
    if delta {
        let list = stage_dir(&dir, &p.version).join("files.json");
        let items: Vec<serde_json::Value> = p.files.iter().map(|f| serde_json::json!({ "path": f.path.replace('/', "\\"), "staged": f.staged })).collect();
        std::fs::write(&list, serde_json::to_vec(&items).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        cmd.arg("-List").arg(&list).arg("-Version").arg(&p.version);
    } else {
        cmd.arg("-Installer").arg(&p.installer);
    }
    cmd.arg("-InstallDir")
        .arg(&install)
        .arg("-Exe")
        .arg(&exe)
        .arg("-Relaunch")
        .arg(if relaunch { "1" } else { "0" })
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
        cmd.creation_flags(CREATE_NO_WINDOW | CREATE_BREAKAWAY_FROM_JOB);
        if cmd.spawn().is_ok() {
            return Ok(());
        }
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

const APPLY_PS1: &str = r#"param([int]$AppPid, [string]$Installer, [string]$InstallDir, [string]$Exe, [int]$Relaunch)
$log = Join-Path (Split-Path $Installer) 'apply.log'
function Log($m) { "$(Get-Date -Format o) $m" | Out-File -FilePath $log -Append -Encoding utf8 }
Log "menunggu Zandor (pid $AppPid) keluar"
try { Wait-Process -Id $AppPid -Timeout 120 -ErrorAction Stop } catch {}
$engine = Join-Path $InstallDir 'opencode.exe'
Get-Process -Name opencode -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $engine } | Stop-Process -Force -ErrorAction SilentlyContinue
# Berkas exe bisa masih terkunci sesaat setelah proses keluar (pemindai antivirus, pemetaan image); installer senyap
# NSIS akan melewati berkas terkunci, jadi tunggu sampai semua berkas bisa ditulis.
$targets = @((Join-Path $InstallDir 'Zandor.exe'), $engine)
for ($i = 0; $i -lt 120; $i++) {
  $locked = $false
  foreach ($t in $targets) {
    if (Test-Path -LiteralPath $t) {
      try { $f = [System.IO.File]::Open($t, 'Open', 'ReadWrite', 'None'); $f.Close() } catch { $locked = $true }
    }
  }
  if (-not $locked) { break }
  Start-Sleep -Milliseconds 500
}
if ($locked) { Log "berkas masih terkunci setelah 60 dtk; installer tetap dijalankan" }
for ($try = 1; $try -le 5; $try++) {
  $p = Start-Process -FilePath $Installer -ArgumentList @('/S', '/UPDATE', "/D=$InstallDir") -Wait -PassThru
  Log "installer selesai: kode $($p.ExitCode) (percobaan $try)"
  if ($p.ExitCode -eq 0) { break }
  $busy = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($InstallDir, 'OrdinalIgnoreCase') } | ForEach-Object { "$($_.Name)#$($_.Id)" }
  Log "masih berjalan dari folder instalasi: $($busy -join ', ')"
  Start-Sleep -Seconds 3
}
Remove-Item -LiteralPath $Installer -Force -ErrorAction SilentlyContinue
if ($Relaunch -eq 1) { Start-Process -FilePath $Exe }
"#;

/// Penerap pembaruan delta: tunggu Zandor keluar, ganti berkas yang berubah (cadangan `.zandor-old`, dikembalikan bila
/// ada yang gagal), perbarui versi di daftar aplikasi Windows, lalu (opsional) jalankan ulang Zandor.
const APPLY_FILES_PS1: &str = r#"param([int]$AppPid, [string]$List, [string]$Version, [string]$InstallDir, [string]$Exe, [int]$Relaunch)
$stage = Split-Path $List
$log = Join-Path (Split-Path $stage) 'apply.log'
function Log($m) { "$(Get-Date -Format o) $m" | Out-File -FilePath $log -Append -Encoding utf8 }
Log "delta ${Version}: menunggu Zandor (pid $AppPid) keluar"
try { Wait-Process -Id $AppPid -Timeout 120 -ErrorAction Stop } catch {}
$engine = Join-Path $InstallDir 'opencode.exe'
Get-Process -Name opencode -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $engine } | Stop-Process -Force -ErrorAction SilentlyContinue
# PowerShell 5.1: `@(... | ConvertFrom-Json)` membungkus seluruh array JSON menjadi SATU elemen (delta >1 berkas gagal
# dengan "Path is null"); pernyataan foreach menguraikannya per butir.
$raw = Get-Content -Raw -LiteralPath $List | ConvertFrom-Json
$items = @(foreach ($x in $raw) { $x })
$targets = @($items | ForEach-Object { Join-Path $InstallDir $_.path })
for ($i = 0; $i -lt 120; $i++) {
  $locked = $false
  foreach ($t in $targets) {
    if (Test-Path -LiteralPath $t) {
      try { $f = [System.IO.File]::Open($t, 'Open', 'ReadWrite', 'None'); $f.Close() } catch { $locked = $true }
    }
  }
  if (-not $locked) { break }
  Start-Sleep -Milliseconds 500
}
$done = @(); $ok = $true
foreach ($it in $items) {
  $dest = Join-Path $InstallDir $it.path
  $bak = "$dest.zandor-old"
  try {
    New-Item -ItemType Directory -Force -Path (Split-Path $dest) -ErrorAction Stop | Out-Null
    if (Test-Path -LiteralPath $bak) { Remove-Item -LiteralPath $bak -Force -ErrorAction Stop }
    if (Test-Path -LiteralPath $dest) { Move-Item -LiteralPath $dest -Destination $bak -Force -ErrorAction Stop }
    $done += $dest
    Copy-Item -LiteralPath $it.staged -Destination $dest -Force -ErrorAction Stop
  } catch { Log "gagal menulis $($it.path): $_"; $ok = $false; break }
}
if ($ok) {
  foreach ($d in $done) { Remove-Item -LiteralPath "$d.zandor-old" -Force -ErrorAction SilentlyContinue }
  Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Zandor' -Name DisplayVersion -Value $Version -ErrorAction SilentlyContinue
  Log "delta $Version terpasang ($($items.Count) berkas)"
} else {
  foreach ($d in $done) {
    if (Test-Path -LiteralPath "$d.zandor-old") {
      Remove-Item -LiteralPath $d -Force -ErrorAction SilentlyContinue
      Move-Item -LiteralPath "$d.zandor-old" -Destination $d -Force -ErrorAction SilentlyContinue
    }
  }
  Log "delta $Version dibatalkan; berkas lama dikembalikan"
}
Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue
if ($Relaunch -eq 1) { Start-Process -FilePath $Exe }
"#;

/// Dipanggil sebelum jendela dibuka: bila ada pembaruan terunduh yang belum terpasang (mis. Zandor sempat
/// dihentikan paksa), pasang sekarang lalu jalankan ulang. `true` = proses ini harus langsung keluar.
pub fn apply_pending_at_start() -> bool {
    let (None, Some(current)) = (disabled_reason(), release_version()) else { return false };
    let Some(p) = valid_pending(&updates_dir(), current) else { return false };
    // Job agent yang hidup terlepas dari jendela (berjalan dari folder instalasi) tidak boleh terputus: tunda.
    if !crate::core::acp::host::live_job_dirs(&crate::core::services::app_data_dir().join("jobs")).is_empty() {
        eprintln!("[zandor] update: pemasangan tertunda ditunda karena masih ada job agent berjalan");
        return false;
    }
    match launch_apply(&p, true) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("[zandor] update: gagal memasang pembaruan tertunda: {e}");
            false
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Disabled(Disabled),
    Idle,
    Checking,
    UpToDate,
    /// Versi baru ada di server; belum diunduh (unduh/pasang hanya atas pilihan pengguna).
    Available { version: String, notes: String, size: u64 },
    Downloading { version: String, done: u64, total: u64 },
    Ready { version: String, notes: String },
    Error(String),
}

pub struct Updater {
    pub phase: Phase,
    /// Waktu cek terakhir yang selesai (lokal).
    pub last_check: Option<chrono::DateTime<chrono::Local>>,
    /// Versi yang kartunya ditutup pengguna ("Nanti"): kartu tidak muncul lagi sampai ada versi lebih baru.
    pub dismissed: Option<String>,
    /// Pratinjau di build pengembangan (`ZANDOR_UPDATE_PREVIEW=1`): manifes rilis sungguhan diambil agar kartu dan
    /// catatan rilis bisa dilihat, tetapi unduh/pasang tidak tersedia.
    pub preview: bool,
    manifest: Option<Manifest>,
    pending: Option<Pending>,
    applied: bool,
    /// Pasang begitu unduhan selesai (tombol "Update sekarang" saat installer belum terunduh).
    install_after: bool,
    /// Cek dipicu perintah palet: beri tahu hasilnya lewat toast bila tidak ada versi baru / gagal.
    announce: bool,
}

struct UpdaterHandle(Entity<Updater>);
impl Global for UpdaterHandle {}

enum Event {
    Checked(Result<Option<Manifest>, String>),
    Progress(String, u64, u64),
    Downloaded(Result<Pending, String>),
}

impl Updater {
    pub fn init(cx: &mut App) {
        let preview = release_version().is_none() && std::env::var("ZANDOR_UPDATE_PREVIEW").is_ok_and(|v| v == "1" || v == "modal");
        let reason = disabled_reason().filter(|_| !preview);
        let pending = match (reason, release_version()) {
            (None, Some(v)) => valid_pending(&updates_dir(), v),
            _ => None,
        };
        let phase = match (&reason, &pending) {
            (Some(r), _) => Phase::Disabled(*r),
            (None, Some(p)) => Phase::Ready { version: p.version.clone(), notes: String::new() },
            _ => Phase::Idle,
        };
        let e = cx.new(|_| Updater { phase, last_check: None, dismissed: None, preview, manifest: None, pending, applied: false, install_after: false, announce: false });
        cx.set_global(UpdaterHandle(e.clone()));
        if reason.is_some() {
            return;
        }
        // Cek sesaat setelah Zandor dibuka (beri waktu jendela & engine menyala dulu), lalu tiap 6 jam.
        cx.spawn(async move |cx| {
            cx.background_executor().timer(FIRST_CHECK).await;
            loop {
                cx.update(|cx| e.update(cx, |u, cx| u.check(cx)));
                cx.background_executor().timer(CHECK_EVERY).await;
            }
        })
        .detach();
    }

    pub fn global(cx: &App) -> Option<Entity<Updater>> {
        cx.try_global::<UpdaterHandle>().map(|h| h.0.clone())
    }

    pub fn busy(&self) -> bool {
        matches!(self.phase, Phase::Checking | Phase::Downloading { .. })
    }

    /// Versi baru yang layak ditawarkan di kartu pojok kanan bawah (tersedia, sedang diunduh, atau siap dipasang).
    pub fn offered_version(&self) -> Option<&str> {
        match &self.phase {
            Phase::Available { version, .. } | Phase::Downloading { version, .. } | Phase::Ready { version, .. } => Some(version),
            _ => None,
        }
    }

    /// Catatan rilis versi yang ditawarkan (Markdown dari skrip rilis).
    pub fn notes(&self) -> String {
        match &self.phase {
            Phase::Available { notes, .. } | Phase::Ready { notes, .. } if !notes.trim().is_empty() => notes.clone(),
            _ => self.manifest.as_ref().map(|m| m.notes.clone()).unwrap_or_default(),
        }
    }

    /// Catatan rilis versi sebelumnya dari manifes (tanpa versi yang sedang ditawarkan).
    pub fn history(&self) -> Vec<HistoryEntry> {
        let Some(m) = self.manifest.as_ref() else { return vec![] };
        m.history.iter().filter(|h| h.version.trim_start_matches('v') != m.version.trim_start_matches('v')).cloned().collect()
    }

    /// Ukuran unduhan versi yang ditawarkan (bita): delta bila bisa dipakai, selain itu installer penuh.
    pub fn size(&self) -> Option<u64> {
        self.manifest.as_ref().map(|m| m.delta_size.filter(|d| *d > 0).unwrap_or(m.size)).filter(|s| *s > 0)
    }

    /// Perintah palet "Tampilkan kartu pembaruan": munculkan lagi kartu yang sudah ditutup, atau cek dulu bila belum ada
    /// versi yang ditawarkan. Di build pengembangan menyalakan pratinjau (manifes rilis sungguhan, unduh/pasang tidak
    /// tersedia) agar kartunya bisa dilihat. Hasil = kunci i18n pesan untuk pengguna (None = kartu langsung tampil).
    pub fn reveal(&mut self, cx: &mut Context<Self>) -> Option<&'static str> {
        self.dismissed = None;
        if self.offered_version().is_some() {
            cx.notify();
            return None;
        }
        if release_version().is_none() && !self.preview {
            self.preview = true;
            self.phase = Phase::Idle;
        }
        if let Phase::Disabled(r) = &self.phase {
            return Some(match r {
                Disabled::DevBuild => "update.disabled.dev",
                Disabled::NotInstalled => "update.disabled.notInstalled",
                Disabled::Store => "update.disabled.store",
            });
        }
        self.announce = true;
        self.check(cx);
        Some("update.checking")
    }

    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.dismissed = self.offered_version().map(String::from);
        cx.notify();
    }

    /// Cek manifes saja; mengunduh menunggu pilihan pengguna.
    pub fn check(&mut self, cx: &mut Context<Self>) {
        let current = match (release_version(), self.preview) {
            (Some(v), _) => v.to_string(),
            // Pratinjau: versi "0.0.0" agar rilis terbaru selalu tampil sebagai versi baru.
            (None, true) => "0.0.0".to_string(),
            (None, false) => return,
        };
        if self.busy() || matches!(self.phase, Phase::Disabled(_)) {
            return;
        }
        self.phase = Phase::Checking;
        cx.notify();
        let baseline = self.pending.as_ref().map(|p| p.version.clone()).unwrap_or(current);
        self.spawn_worker(cx, move |tx| {
            let res = fetch_manifest().map(|m| {
                is_newer(&m.version, &baseline).then(|| {
                    let mut m = m;
                    // Ukuran delta untuk instalasi ini (hash berkas lokal), bila manifes punya daftar berkas sah.
                    if let Some(install) = exe_dir().filter(|_| public_key().is_ok_and(|k| verify_files(&m, &k).is_ok())) {
                        m.delta_size = Some(delta_plan(&m, &install).iter().map(|f| f.gz_size).sum());
                    }
                    m
                })
            });
            let _ = tx.unbounded_send(Event::Checked(res));
        });
    }

    /// Unduh & verifikasi installer versi yang ditawarkan. `then_install` = langsung pasang setelah selesai (bila tidak
    /// ada proses berjalan saat itu).
    pub fn download(&mut self, then_install: bool, cx: &mut Context<Self>) {
        if self.preview || self.busy() {
            return;
        }
        let Some(m) = self.manifest.clone() else { return };
        self.install_after = then_install;
        self.phase = Phase::Downloading { version: m.version.clone(), done: 0, total: m.delta_size.filter(|d| *d > 0).unwrap_or(m.size) };
        cx.notify();
        let have = self.pending.clone();
        self.spawn_worker(cx, move |tx| {
            let tx2 = tx.clone();
            let res = fetch_installer(&m, have.as_ref(), &|v, d, t| {
                let _ = tx2.unbounded_send(Event::Progress(v.to_string(), d, t));
            });
            let _ = tx.unbounded_send(Event::Downloaded(res));
        });
    }

    fn spawn_worker(&mut self, cx: &mut Context<Self>, work: impl FnOnce(futures::channel::mpsc::UnboundedSender<Event>) + Send + 'static) {
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<Event>();
        std::thread::spawn(move || work(tx));
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some(ev) = rx.next().await {
                let done = !matches!(ev, Event::Progress(..));
                let ok = this.update(cx, |u, cx| u.on_event(ev, cx));
                if done || ok.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn on_event(&mut self, ev: Event, cx: &mut Context<Self>) {
        match ev {
            Event::Checked(res) => {
                self.last_check = Some(chrono::Local::now());
                if std::mem::take(&mut self.announce) {
                    let i = cx.global::<crate::i18n::I18n>().clone();
                    let msg = match &res {
                        Ok(None) if self.pending.is_none() => Some(i.t("update.upToDate")),
                        Err(e) => Some(i.tp("update.error", &[("error", e)])),
                        _ => None,
                    };
                    if let Some(m) = msg {
                        crate::ui::Toasts::show(crate::ui::ToastInput::new(m), cx);
                    }
                }
                match res {
                    Ok(Some(m)) => {
                        self.phase = Phase::Available { version: m.version.clone(), notes: m.notes.clone(), size: m.size };
                        self.manifest = Some(m);
                    }
                    Ok(None) => {
                        self.phase = match &self.pending {
                            Some(p) => Phase::Ready { version: p.version.clone(), notes: self.manifest.as_ref().map(|m| m.notes.clone()).unwrap_or_default() },
                            None => Phase::UpToDate,
                        }
                    }
                    Err(e) => self.fail(e, cx),
                }
            }
            Event::Progress(version, done, total) => self.phase = Phase::Downloading { version, done, total },
            Event::Downloaded(res) => match res {
                Ok(p) => {
                    let notes = self.manifest.as_ref().map(|m| m.notes.clone()).unwrap_or_default();
                    self.phase = Phase::Ready { version: p.version.clone(), notes };
                    self.pending = Some(p);
                    if std::mem::take(&mut self.install_after) {
                        self.restart_now(cx);
                        return;
                    }
                }
                Err(e) => {
                    self.install_after = false;
                    self.fail(e, cx);
                }
            },
        }
        cx.notify();
    }

    fn fail(&mut self, e: String, cx: &mut Context<Self>) {
        crate::core::activity::log(cx, "update", "error", format!("pembaruan: {e}"));
        self.phase = Phase::Error(e);
    }

    /// Pasang sekarang: jalankan penerap lalu keluar; Zandor terbuka lagi setelah terpasang. Ditolak selama masih
    /// ada proses berjalan (sesi chat, job agent, terminal, otomasi) — pembaruan tidak boleh memutus pekerjaan.
    pub fn restart_now(&mut self, cx: &mut Context<Self>) {
        if self.preview || crate::core::services::busy_work(cx).any() {
            cx.notify();
            return;
        }
        let Some(p) = self.pending.clone() else { return };
        match launch_apply(&p, true) {
            Ok(()) => {
                self.applied = true;
                cx.quit();
            }
            Err(e) => {
                self.phase = Phase::Error(e);
                cx.notify();
            }
        }
    }

    /// Dipanggil saat aplikasi keluar: pembaruan yang sudah diunduh pengguna dipasang senyap tanpa membuka ulang
    /// Zandor — kecuali masih ada proses berjalan (`busy`, dihitung sebelum layanan dimatikan).
    pub fn apply_on_quit(cx: &mut App, busy: bool) {
        let Some(e) = Self::global(cx) else { return };
        let (pending, applied) = {
            let u = e.read(cx);
            (u.pending.clone(), u.applied)
        };
        if busy {
            if pending.is_some() && !applied {
                eprintln!("[zandor] update: pemasangan ditunda karena masih ada proses berjalan");
            }
            return;
        }
        if let (Some(p), false) = (pending, applied) {
            if let Err(err) = launch_apply(&p, false) {
                eprintln!("[zandor] update: gagal menjadwalkan pemasangan: {err}");
            }
        }
    }
}

fn http() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        // Catatan ureq 3: batas ini untuk SELURUH isi respons, bukan per bacaan. Unduhan besar karena itu diambil
        // per potongan (`fetch_ranged`) agar koneksi lambat tidak gagal hanya karena total waktunya lama.
        .timeout_recv_body(Some(Duration::from_secs(120)))
        .http_status_as_error(true)
        .user_agent(format!("Zandor/{}", release_version().unwrap_or("dev")))
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::NativeTls)
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
}

fn public_key() -> Result<Vec<u8>, String> {
    hex_decode(PUBLIC_KEY_HEX).filter(|k| k.len() == 32).ok_or_else(|| "kunci publik pembaruan tidak valid".into())
}

/// Ambil dan verifikasi manifes rilis.
fn fetch_manifest() -> Result<Manifest, String> {
    let m: Manifest = http()
        .get(&manifest_url())
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(404) => "belum ada rilis yang diterbitkan".to_string(),
            e => format!("gagal mengambil manifes: {e}"),
        })?
        .body_mut()
        .read_json()
        .map_err(|e| format!("manifes tidak terbaca: {e}"))?;
    verify_manifest(&m, &public_key()?)?;
    Ok(m)
}

/// Unduh pembaruan: delta (hanya berkas yang berubah) bila manifes mendukung dan berhasil, selain itu installer penuh.
fn fetch_installer(m: &Manifest, have: Option<&Pending>, progress: &dyn Fn(&str, u64, u64)) -> Result<Pending, String> {
    let dir = updates_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if m.delta_size.is_some() {
        match fetch_delta(m, &dir, progress) {
            Ok(p) => {
                if let Some(old) = have.filter(|o| *o != &p) {
                    remove_pending_payload(&dir, old);
                }
                std::fs::write(pending_file(&dir), serde_json::to_vec(&p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
                return Ok(p);
            }
            Err(e) => eprintln!("[zandor] update: delta gagal ({e}); memakai installer penuh"),
        }
    }
    fetch_full(m, have, progress)
}

/// Unduh berkas yang berubah (gzip), dekompres ke folder staging, dan verifikasi isi tiap berkas.
fn fetch_delta(m: &Manifest, dir: &Path, progress: &dyn Fn(&str, u64, u64)) -> Result<Pending, String> {
    verify_files(m, &public_key()?)?;
    let install = exe_dir().ok_or("folder instalasi tidak diketahui")?;
    let plan = delta_plan(m, &install);
    if plan.is_empty() {
        return Err("tidak ada berkas yang berubah".into());
    }
    let stage = stage_dir(dir, &m.version);
    // Potongan unduhan (`dl/*.gz.part`) dipertahankan agar "Coba lagi" melanjutkan, bukan mengulang dari nol.
    let _ = std::fs::remove_dir_all(stage.join("files"));
    let total: u64 = plan.iter().map(|f| f.gz_size).sum();
    let agent = http();
    let mut base = 0u64;
    let mut files = vec![];
    progress(&m.version, 0, total);
    for f in &plan {
        let dest = stage.join("files").join(&f.path);
        std::fs::create_dir_all(dest.parent().ok_or("jalur berkas tidak valid")?).map_err(|e| e.to_string())?;
        let part = stage.join("dl").join(format!("{}.gz.part", f.path));
        std::fs::create_dir_all(part.parent().ok_or("jalur berkas tidak valid")?).map_err(|e| e.to_string())?;
        fetch_ranged(&agent, &f.url, &part, f.gz_size, &|d| progress(&m.version, base + d, total)).map_err(|e| format!("{}: {e}", f.path))?;
        let mut gz = flate2::read::GzDecoder::new(std::fs::File::open(&part).map_err(|e| e.to_string())?);
        let mut out = std::fs::File::create(&dest).map_err(|e| e.to_string())?;
        let mut h = Sha256::new();
        let mut buf = vec![0u8; 1 << 16];
        let mut size = 0u64;
        loop {
            let n = gz.read(&mut buf).map_err(|e| format!("unduhan {} rusak: {e}", f.path))?;
            if n == 0 {
                break;
            }
            size += n as u64;
            if size > f.size {
                return Err(format!("{} lebih besar dari manifes", f.path));
            }
            h.update(&buf[..n]);
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        }
        drop(out);
        drop(gz);
        let _ = std::fs::remove_file(&part);
        if size != f.size || !hex_encode(&h.finalize()).eq_ignore_ascii_case(&f.sha256) {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(format!("{} tidak cocok dengan manifes (SHA-256)", f.path));
        }
        base += f.gz_size;
        files.push(StagedFile { path: f.path.clone(), sha256: f.sha256.to_ascii_lowercase(), staged: dest });
    }
    let _ = std::fs::remove_dir_all(stage.join("dl"));
    progress(&m.version, total, total);
    Ok(Pending { version: m.version.clone(), sha256: String::new(), installer: PathBuf::new(), files })
}

/// Unduh installer penuh (dilewati bila berkas yang cocok sudah ada), lalu catat sebagai pembaruan tertunda.
fn fetch_full(m: &Manifest, have: Option<&Pending>, progress: &dyn Fn(&str, u64, u64)) -> Result<Pending, String> {
    let dir = updates_dir();
    let file = dir.join(format!("Zandor-Setup-{}.exe", m.version));
    let pending = Pending { version: m.version.clone(), sha256: m.sha256.to_ascii_lowercase(), installer: file.clone(), files: vec![] };
    if !sha256_file(&file).is_ok_and(|h| h == pending.sha256) {
        download(&http(), m, &file, progress)?;
    }
    // Versi lama yang sempat siap tidak diperlukan lagi.
    if let Some(old) = have.filter(|o| o.installer != file) {
        remove_pending_payload(&dir, old);
    }
    std::fs::write(pending_file(&dir), serde_json::to_vec(&pending).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(pending)
}

fn download(agent: &ureq::Agent, m: &Manifest, dest: &Path, progress: &dyn Fn(&str, u64, u64)) -> Result<(), String> {
    let part = dest.with_extension("exe.part");
    fetch_ranged(agent, &m.url, &part, m.size, &|d| progress(&m.version, d, m.size))?;
    if !sha256_file(&part).map_err(|e| e.to_string())?.eq_ignore_ascii_case(&m.sha256) {
        let _ = std::fs::remove_file(&part);
        return Err("installer terunduh tidak cocok dengan manifes (SHA-256)".into());
    }
    let _ = std::fs::remove_file(dest);
    std::fs::rename(&part, dest).map_err(|e| e.to_string())
}

/// Besar satu potongan unduhan. Batas waktu isi respons (120 dtk) berlaku per potongan, jadi 4 MB tetap lolos di
/// koneksi ±35 KB/dtk; potongan kecil juga membuat unduhan bisa dilanjutkan setelah terputus.
const CHUNK: u64 = 4 << 20;
const CHUNK_TRIES: u32 = 5;

/// Unduh `url` (berukuran `total`) ke `part` per potongan (HTTP Range), lanjutkan dari isi `part` yang sudah ada,
/// dan coba ulang potongan yang gagal. `on` menerima jumlah bita yang sudah ada di `part`.
fn fetch_ranged(agent: &ureq::Agent, url: &str, part: &Path, total: u64, on: &dyn Fn(u64)) -> Result<(), String> {
    let mut done = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if done > total {
        let _ = std::fs::remove_file(part);
        done = 0;
    }
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(part).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 1 << 16];
    let mut fails = 0u32;
    on(done);
    while done < total {
        let end = (done + CHUNK).min(total) - 1;
        let (got, res) = read_range(agent, url, done, end, &mut out, &mut buf, on);
        done += got;
        match res {
            Ok(()) => fails = 0,
            Err(e) => {
                fails += 1;
                if fails >= CHUNK_TRIES {
                    return Err(format!("unduhan terputus: {e}"));
                }
                std::thread::sleep(Duration::from_secs(2 * fails as u64));
            }
        }
    }
    out.flush().map_err(|e| e.to_string())
}

/// Ambil bita `start..=end` dan tambahkan ke `out`. Mengembalikan bita yang sempat ditulis walau gagal di tengah,
/// karena isinya tetap berurutan dan sah untuk dilanjutkan.
fn read_range(agent: &ureq::Agent, url: &str, start: u64, end: u64, out: &mut std::fs::File, buf: &mut [u8], on: &dyn Fn(u64)) -> (u64, Result<(), String>) {
    let want = end - start + 1;
    let mut got = 0u64;
    let res = (|| {
        let mut resp = agent.get(url).header("Range", format!("bytes={start}-{end}")).call().map_err(|e| e.to_string())?;
        if resp.status().as_u16() != 206 {
            return Err(format!("server tidak mendukung unduhan bertahap (HTTP {})", resp.status().as_u16()));
        }
        let mut rd = resp.body_mut().as_reader();
        loop {
            let n = rd.read(buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            if got + n as u64 > want {
                return Err("server mengirim lebih dari yang diminta".to_string());
            }
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            let before = start + got;
            got += n as u64;
            if (start + got) / (1 << 20) != before / (1 << 20) {
                on(start + got);
            }
        }
        if got != want {
            return Err("potongan terputus sebelum lengkap".to_string());
        }
        Ok(())
    })();
    (got, res)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::KeyPair;

    fn keypair() -> ring::signature::Ed25519KeyPair {
        ring::signature::Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap()
    }

    fn manifest(kp: &ring::signature::Ed25519KeyPair, version: &str, sha: &str, size: u64) -> Manifest {
        let sig = kp.sign(signed_message(version, sha, size).as_bytes());
        Manifest {
            version: version.into(),
            notes: String::new(),
            pub_date: String::new(),
            url: "https://example.invalid/x.exe".into(),
            sha256: sha.into(),
            size,
            signature: hex_encode(sig.as_ref()),
            history: vec![],
            files: vec![],
            files_signature: String::new(),
            delta_size: None,
        }
    }

    #[test]
    fn versi_dibandingkan_dengan_semver() {
        assert!(is_newer("0.2.0", "0.1.9"));
        assert!(is_newer("v0.10.0", "0.9.0"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0-beta.1", "0.1.0"));
        assert!(!is_newer("bukan-versi", "0.1.0"));
    }

    #[test]
    fn manifes_bertanda_tangan_lolos() {
        let kp = keypair();
        let m = manifest(&kp, "0.2.0", &"ab".repeat(32), 123);
        assert_eq!(verify_manifest(&m, kp.public_key().as_ref()), Ok(()));
    }

    #[test]
    fn manifes_diubah_ditolak() {
        let kp = keypair();
        let mut m = manifest(&kp, "0.2.0", &"ab".repeat(32), 123);
        m.sha256 = "cd".repeat(32);
        assert!(verify_manifest(&m, kp.public_key().as_ref()).is_err());
        let mut m = manifest(&kp, "0.2.0", &"ab".repeat(32), 123);
        m.version = "9.9.9".into();
        assert!(verify_manifest(&m, kp.public_key().as_ref()).is_err());
        let other = ring::signature::Ed25519KeyPair::from_seed_unchecked(&[9u8; 32]).unwrap();
        let m = manifest(&kp, "0.2.0", &"ab".repeat(32), 123);
        assert!(verify_manifest(&m, other.public_key().as_ref()).is_err());
    }

    #[test]
    fn kunci_publik_tertanam_valid() {
        assert_eq!(public_key().map(|k| k.len()), Ok(32));
    }

    #[test]
    fn tertunda_dibuang_bila_berkas_berubah() {
        let dir = std::env::temp_dir().join(format!("zandor-upd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let inst = dir.join("Zandor-Setup-0.2.0.exe");
        std::fs::write(&inst, b"isi").unwrap();
        let p = Pending { version: "0.2.0".into(), sha256: sha256_file(&inst).unwrap(), installer: inst.clone(), files: vec![] };
        std::fs::write(pending_file(&dir), serde_json::to_vec(&p).unwrap()).unwrap();
        assert_eq!(valid_pending(&dir, "0.1.0"), Some(p.clone()));
        assert_eq!(valid_pending(&dir, "0.2.0"), None, "versi sama bukan pembaruan");
        std::fs::write(pending_file(&dir), serde_json::to_vec(&p).unwrap()).unwrap();
        std::fs::write(&inst, b"diubah").unwrap();
        assert_eq!(valid_pending(&dir, "0.1.0"), None);
        assert!(!pending_file(&dir).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn entry(path: &str, data: &[u8]) -> FileEntry {
        FileEntry { path: path.into(), sha256: hex_encode(&Sha256::digest(data)), size: data.len() as u64, url: format!("https://example.invalid/{path}.gz"), gz_size: 1 }
    }

    #[test]
    fn daftar_berkas_delta_ditandatangani() {
        let kp = keypair();
        let mut m = manifest(&kp, "0.3.0", &"ab".repeat(32), 1);
        m.files = vec![entry("Zandor.exe", b"baru"), entry("resources/zandor-plugin/server.js", b"js")];
        m.files_signature = hex_encode(kp.sign(files_message("0.3.0", &m.files).as_bytes()).as_ref());
        assert_eq!(verify_files(&m, kp.public_key().as_ref()), Ok(()));
        // Urutan daftar tidak memengaruhi tanda tangan.
        m.files.reverse();
        assert_eq!(verify_files(&m, kp.public_key().as_ref()), Ok(()));
        let mut bad = m.clone();
        bad.files[0].sha256 = "cd".repeat(32);
        assert!(verify_files(&bad, kp.public_key().as_ref()).is_err());
        let mut evil = m.clone();
        evil.files[0].path = "../../Windows/x.exe".into();
        evil.files_signature = hex_encode(kp.sign(files_message("0.3.0", &evil.files).as_bytes()).as_ref());
        assert!(verify_files(&evil, kp.public_key().as_ref()).is_err(), "jalur keluar folder instalasi ditolak");
    }

    #[test]
    fn pesan_berkas_sama_dengan_skrip_rilis() {
        // Keluaran `filesMessage` di scripts/rilis.ts untuk masukan yang sama (urut jalur, sha huruf kecil).
        let mut a = entry("resources/zandor-plugin/server.js", b"x");
        a.sha256 = "AB".into();
        a.size = 2;
        let mut b = entry("Zandor.exe", b"y");
        b.sha256 = "cd".into();
        b.size = 4;
        assert_eq!(files_message("0.3.0", &[a, b]), "zandor-files\n0.3.0\nZandor.exe\ncd\n4\nresources/zandor-plugin/server.js\nab\n2\n");
    }

    #[test]
    fn delta_hanya_berkas_yang_berubah() {
        let dir = std::env::temp_dir().join(format!("zandor-delta-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("resources")).unwrap();
        std::fs::write(dir.join("Zandor.exe"), b"lama").unwrap();
        std::fs::write(dir.join("opencode.exe"), b"engine").unwrap();
        let kp = keypair();
        let mut m = manifest(&kp, "0.3.0", &"ab".repeat(32), 1);
        m.files = vec![entry("Zandor.exe", b"baru"), entry("opencode.exe", b"engine"), entry("resources/a.js", b"a")];
        let plan: Vec<String> = delta_plan(&m, &dir).into_iter().map(|f| f.path).collect();
        assert_eq!(plan, ["Zandor.exe", "resources/a.js"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Server HTTP tiruan yang melayani Range; permintaan pertama sengaja diputus di tengah potongan.
    fn range_server(data: Vec<u8>) -> String {
        use std::io::{BufRead, BufReader};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        std::thread::spawn(move || {
            for (i, conn) in l.incoming().enumerate() {
                let Ok(mut c) = conn else { continue };
                let mut r = BufReader::new(c.try_clone().unwrap());
                let mut range = None;
                loop {
                    let mut line = String::new();
                    if r.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("range: bytes=") {
                        let (a, b) = v.trim().split_once('-').unwrap();
                        range = Some((a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()));
                    }
                }
                let (a, b) = range.unwrap();
                let body = &data[a..=b];
                let head = format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {a}-{b}/{}\r\n\r\n", body.len(), data.len());
                let _ = c.write_all(head.as_bytes());
                let send = if i == 0 { &body[..body.len() / 2] } else { body };
                let _ = c.write_all(send);
            }
        });
        format!("http://{addr}/f")
    }

    #[test]
    fn unduh_bertahap_tahan_putus_dan_lanjut() {
        let data: Vec<u8> = (0..(CHUNK as usize * 2 + 12345)).map(|i| (i * 31 % 251) as u8).collect();
        let url = range_server(data.clone());
        let dir = std::env::temp_dir().join(format!("zandor-range-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let part = dir.join("x.part");
        // Sebagian sudah ada dari percobaan sebelumnya: harus dilanjutkan, bukan diulang.
        std::fs::write(&part, &data[..1000]).unwrap();
        let agent = ureq::Agent::config_builder().timeout_recv_body(Some(Duration::from_secs(10))).http_status_as_error(true).build().into();
        fetch_ranged(&agent, &url, &part, data.len() as u64, &|_| {}).unwrap();
        assert_eq!(std::fs::read(&part).unwrap(), data);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Jaringan sungguhan (GitHub, redirect ke CDN): `cargo test --offline unduh_github -- --ignored`.
    #[test]
    #[ignore]
    fn unduh_github_bertahap() {
        let part = std::env::temp_dir().join(format!("zandor-gh-{}.part", std::process::id()));
        let _ = std::fs::remove_file(&part);
        let url = "https://github.com/abdigunasetiawan/zandor/releases/download/v0.2.4/Zandor-Setup-0.2.4.exe";
        fetch_ranged(&http(), url, &part, CHUNK * 2, &|_| {}).unwrap();
        let head = std::fs::read(&part).unwrap();
        assert_eq!(head.len() as u64, CHUNK * 2);
        assert_eq!(&head[..2], b"MZ");
        let _ = std::fs::remove_file(&part);
    }
}
