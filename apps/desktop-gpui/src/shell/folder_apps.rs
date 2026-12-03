//! Aplikasi pihak ketiga yang bisa membuka sebuah FOLDER (tab Berkas → "Buka di…"):
//! editor kode (VS Code, Antigravity, Cursor, …) dan AI CLI (Claude Code, Codex, Gemini CLI) di terminal.
//! Hanya aplikasi yang benar-benar terpasang yang didaftar; ikon diambil dari exe aslinya (editor) atau logo merek (CLI).
//! Aplikasi desktop Claude/ChatGPT tidak didaftar karena tidak menerima folder sebagai argumen.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// GUI: `exe <folder>`.
    Editor,
    /// CLI interaktif dijalankan di terminal baru dengan folder sebagai direktori kerja.
    Cli,
    /// Windows Terminal: `wt -d <folder>`.
    Wt,
    /// Git Bash: `git-bash --cd=<folder>`.
    GitBash,
}

#[derive(Clone)]
pub struct FolderApp {
    pub name: String,
    pub exe: PathBuf,
    pub kind: Kind,
    /// Provider untuk logo merek (CLI); editor memakai ikon exe.
    pub logo: Option<&'static str>,
    pub icon: Option<Arc<gpui::Image>>,
}

/// (nama, jalur relatif terhadap %LOCALAPPDATA%\Programs, %LOCALAPPDATA%, %ProgramFiles%, %ProgramFiles(x86)%)
const EDITORS: &[(&str, &[&str])] = &[
    ("VS Code", &[r"Microsoft VS Code\Code.exe"]),
    ("VS Code Insiders", &[r"Microsoft VS Code Insiders\Code - Insiders.exe"]),
    ("Antigravity", &[r"Antigravity\Antigravity.exe"]),
    ("Antigravity IDE", &[r"Antigravity IDE\Antigravity IDE.exe"]),
    ("Cursor", &[r"cursor\Cursor.exe"]),
    ("Windsurf", &[r"Windsurf\Windsurf.exe"]),
    ("Windsurf Next", &[r"Windsurf - Next\Windsurf - Next.exe"]),
    ("Kiro", &[r"Kiro\Kiro.exe"]),
    ("Trae", &[r"Trae\Trae.exe"]),
    ("Trae CN", &[r"Trae CN\Trae CN.exe"]),
    ("Qoder", &[r"Qoder\Qoder.exe"]),
    ("CodeBuddy", &[r"CodeBuddy\CodeBuddy.exe"]),
    ("Void", &[r"Void\Void.exe"]),
    ("PearAI", &[r"PearAI\PearAI.exe"]),
    ("Positron", &[r"Positron\Positron.exe"]),
    ("VSCodium", &[r"VSCodium\VSCodium.exe"]),
    ("Zed", &[r"Zed\Zed.exe"]),
    ("Lapce", &[r"Lapce\lapce.exe"]),
    ("Fleet", &[r"Fleet\Fleet.exe"]),
    ("Sublime Text", &[r"Sublime Text\sublime_text.exe", r"Sublime Text 3\sublime_text.exe"]),
    ("Sublime Merge", &[r"Sublime Merge\sublime_merge.exe"]),
    ("Android Studio", &[r"Android\Android Studio\bin\studio64.exe"]),
    ("Visual Studio 2022", &[
        r"Microsoft Visual Studio\2022\Community\Common7\IDE\devenv.exe",
        r"Microsoft Visual Studio\2022\Professional\Common7\IDE\devenv.exe",
        r"Microsoft Visual Studio\2022\Enterprise\Common7\IDE\devenv.exe",
    ]),
    ("Visual Studio", &[
        r"Microsoft Visual Studio\18\Community\Common7\IDE\devenv.exe",
        r"Microsoft Visual Studio\18\Professional\Common7\IDE\devenv.exe",
        r"Microsoft Visual Studio\18\Enterprise\Common7\IDE\devenv.exe",
    ]),
    ("GitHub Desktop", &[r"GitHubDesktop\GitHubDesktop.exe"]),
];

/// Launcher JetBrains (`bin\<nama>64.exe`) di folder JetBrains / Toolbox.
const JETBRAINS: &[(&str, &str)] = &[
    ("IntelliJ IDEA", "idea64.exe"),
    ("PyCharm", "pycharm64.exe"),
    ("WebStorm", "webstorm64.exe"),
    ("Rider", "rider64.exe"),
    ("CLion", "clion64.exe"),
    ("GoLand", "goland64.exe"),
    ("PhpStorm", "phpstorm64.exe"),
    ("RubyMine", "rubymine64.exe"),
    ("RustRover", "rustrover64.exe"),
    ("DataGrip", "datagrip64.exe"),
    ("DataSpell", "dataspell64.exe"),
];

/// (nama, perintah di PATH, kunci logo)
const CLIS: &[(&str, &str, &str)] = &[
    ("Claude Code", "claude", "claudecode"),
    ("Codex", "codex", "openai"),
    ("Gemini CLI", "gemini", "geminicli"),
    ("OpenCode", "opencode", "opencode"),
    ("Qwen Code", "qwen", "qwen"),
    ("Copilot CLI", "copilot", "githubcopilot"),
    ("Cursor Agent", "cursor-agent", "cursor"),
    ("Kimi CLI", "kimi", "kimi"),
    ("Kilo Code", "kilocode", "kilocode"),
    ("Cline", "cline", "cline"),
    ("Goose", "goose", "goose"),
    ("Aider", "aider", ""),
    ("Amp", "amp", ""),
    ("Crush", "crush", ""),
    ("Droid", "droid", ""),
    ("Neovim", "nvim", ""),
    ("Helix", "hx", ""),
];

static APPS: OnceLock<Vec<FolderApp>> = OnceLock::new();

/// Daftar tersimpan (None = belum dideteksi; panggil [`detect`] di latar).
pub fn cached() -> Option<&'static Vec<FolderApp>> {
    APPS.get()
}

/// Deteksi sekali (berat: PowerShell untuk ikon). Aman dipanggil dari thread latar.
pub fn detect() -> &'static Vec<FolderApp> {
    APPS.get_or_init(|| {
        let mut out: Vec<FolderApp> = Vec::new();
        let mut bases: Vec<PathBuf> = Vec::new();
        if let Some(l) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
            bases.push(l.join("Programs"));
            bases.push(l);
        }
        bases.extend(["ProgramFiles", "ProgramFiles(x86)"].iter().filter_map(|v| std::env::var_os(v).map(PathBuf::from)));
        let gui = |name: String, exe: PathBuf, kind: Kind| FolderApp { name, exe, kind, logo: None, icon: None };
        for (name, rels) in EDITORS {
            if let Some(exe) = rels.iter().flat_map(|r| bases.iter().map(move |b| b.join(r))).find(|p| p.is_file()) {
                out.push(gui(name.to_string(), exe, Kind::Editor));
            }
        }
        // JetBrains: <base>\JetBrains\<Produk versi>\bin\<launcher> dan Toolbox (<LOCALAPPDATA>\Programs\<Produk>\bin\...).
        for (name, launcher) in JETBRAINS {
            let found = bases
                .iter()
                .flat_map(|b| [b.join("JetBrains"), b.clone()])
                .filter_map(|d| std::fs::read_dir(d).ok())
                .flat_map(|rd| rd.flatten().map(|e| e.path().join("bin").join(launcher)))
                .filter(|p| p.is_file())
                .max();
            if let Some(exe) = found {
                out.push(gui(name.to_string(), exe, Kind::Editor));
            }
        }
        for (name, cmd, logo) in CLIS {
            if let Some(exe) = which(cmd) {
                out.push(FolderApp { name: name.to_string(), exe, kind: Kind::Cli, logo: (!logo.is_empty()).then_some(*logo), icon: None });
            }
        }
        if let Some(wt) = which("wt") {
            out.push(gui("Windows Terminal".into(), wt, Kind::Wt));
        }
        if let Some(gb) = bases.iter().map(|b| b.join(r"Git\git-bash.exe")).find(|p| p.is_file()) {
            out.push(gui("Git Bash".into(), gb, Kind::GitBash));
        }
        let exes: Vec<PathBuf> = std::iter::once(explorer_exe()).chain(out.iter().filter(|a| a.kind != Kind::Cli).map(|a| a.exe.clone())).collect();
        let mut icons = exe_icons(&exes).into_iter();
        EXPLORER.get_or_init(|| icons.next().flatten());
        for a in out.iter_mut().filter(|a| a.kind != Kind::Cli) {
            a.icon = icons.next().flatten();
        }
        out
    })
}

static EXPLORER: OnceLock<Option<Arc<gpui::Image>>> = OnceLock::new();

/// Ikon asli File Explorer (tersedia setelah [`detect`]).
pub fn explorer_icon() -> Option<Arc<gpui::Image>> {
    EXPLORER.get().cloned().flatten()
}

fn explorer_exe() -> PathBuf {
    std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows")).join("explorer.exe")
}

fn which(cmd: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|d| ["exe", "cmd", "bat"].iter().map(|e| d.join(format!("{cmd}.{e}"))).find(|p| p.is_file()))
}

/// Ikon (PNG) tiap exe dalam satu panggilan PowerShell; urutan sama dengan masukan.
#[cfg(windows)]
fn exe_icons(exes: &[PathBuf]) -> Vec<Option<Arc<gpui::Image>>> {
    use std::os::windows::process::CommandExt;
    let list = exes.iter().map(|p| format!("'{}'", p.to_string_lossy().replace('\'', "''"))).collect::<Vec<_>>().join(",");
    let script = format!(
        "Add-Type -AssemblyName System.Drawing; foreach($p in @({list})){{ try {{ $i=[System.Drawing.Icon]::ExtractAssociatedIcon($p); $ms=New-Object IO.MemoryStream; $i.ToBitmap().Save($ms,[System.Drawing.Imaging.ImageFormat]::Png); [Convert]::ToBase64String($ms.ToArray()) }} catch {{ '-' }} }}"
    );
    let lines = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(0x0800_0000)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect::<Vec<_>>())
        .unwrap_or_default();
    (0..exes.len())
        .map(|n| lines.get(n).filter(|l| l.as_str() != "-").and_then(|b| crate::core::gradient::image_of(&format!("data:image/png;base64,{b}"))))
        .collect()
}

#[cfg(not(windows))]
fn exe_icons(exes: &[PathBuf]) -> Vec<Option<Arc<gpui::Image>>> {
    vec![None; exes.len()]
}

/// Buka `dir` dengan `app` (argumen terpisah, tanpa shell untuk editor).
pub fn launch(app: &FolderApp, dir: &Path) -> Result<(), String> {
    if !dir.is_dir() {
        return Err("folder tidak ditemukan".into());
    }
    let r = match app.kind {
        Kind::Editor => std::process::Command::new(&app.exe).arg(dir).current_dir(dir).spawn().map(|_| ()),
        Kind::Cli => launch_cli(&app.exe, dir),
        Kind::Wt => std::process::Command::new(&app.exe).arg("-d").arg(dir).spawn().map(|_| ()),
        Kind::GitBash => std::process::Command::new(&app.exe).arg(format!("--cd={}", dir.display())).spawn().map(|_| ()),
    };
    r.map_err(|e| format!("gagal membuka {}: {e}", app.name))
}

#[cfg(windows)]
fn launch_cli(exe: &Path, dir: &Path) -> std::io::Result<()> {
    // Windows Terminal bila ada; selain itu konsol baru lewat `cmd /k` (CREATE_NEW_CONSOLE).
    if let Some(wt) = which("wt") {
        return std::process::Command::new(wt).arg("-d").arg(dir).arg(exe).spawn().map(|_| ());
    }
    use std::os::windows::process::CommandExt;
    std::process::Command::new("cmd").arg("/k").arg(exe).current_dir(dir).creation_flags(0x0000_0010).spawn().map(|_| ())
}

#[cfg(not(windows))]
fn launch_cli(exe: &Path, dir: &Path) -> std::io::Result<()> {
    std::process::Command::new(exe).current_dir(dir).spawn().map(|_| ())
}
