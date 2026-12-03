//! Pasang alat dasar dari onboarding (Node.js, Git, Python, pnpm, …) lewat winget/pip/npm secara senyap, lalu muat ulang
//! PATH proses agar alat yang baru terpasang langsung terbaca Zandor (dan anak prosesnya) tanpa memulai ulang aplikasi.
//! Installer Windows menulis PATH baru ke registri; proses yang sudah berjalan tidak ikut melihatnya — itulah penyebab
//! "sudah dipasang tapi belum terbaca".
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

// Tanpa --disable-interactivity: opsi itu juga mematikan bilah progres winget yang kita baca.
const WINGET_FLAGS: [&str; 4] = ["--silent", "--accept-package-agreements", "--accept-source-agreements", "--exact"];

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Stage {
    #[default]
    Start,
    Download,
    Verify,
    Install,
}

/// Progres pemasangan yang dibaca UI (dibagi lewat `Arc<Mutex<_>>`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub stage: Stage,
    /// 0..1 bila diketahui (hanya unduhan winget / persen eksplisit).
    pub ratio: Option<f32>,
    /// Teks ukuran mis. "12.3 MB / 28.1 MB".
    pub size: Option<String>,
    pub last_line: String,
}

pub type Shared = Arc<Mutex<Progress>>;

/// "12.3 MB / 28.1 MB" → (12.3 MB dalam byte, total) — tidak bergantung bahasa Windows.
fn parse_size(line: &str) -> Option<(f64, f64, String)> {
    let unit = |u: &str| match u.to_ascii_uppercase().as_str() {
        "B" => Some(1.),
        "KB" => Some(1024.),
        "MB" => Some(1048576.),
        "GB" => Some(1073741824.),
        _ => None,
    };
    let (a, b) = line.split_once(" / ")?;
    let mut l = a.split_whitespace().rev();
    let (lu, ln) = (l.next()?, l.next()?);
    let mut r = b.split_whitespace();
    let (rn, ru) = (r.next()?, r.next()?);
    let done = ln.replace(',', ".").parse::<f64>().ok()? * unit(lu)?;
    let total = rn.replace(',', ".").parse::<f64>().ok()? * unit(ru)?;
    (total > 0.).then(|| (done, total, format!("{ln} {lu} / {rn} {ru}")))
}

/// "45%" di ujung baris (spinner/percent winget, npm, pip).
fn parse_pct(line: &str) -> Option<f32> {
    let w = line.split_whitespace().rev().find(|w| w.ends_with('%'))?;
    w.trim_end_matches('%').replace(',', ".").parse::<f32>().ok().map(|p| (p / 100.).clamp(0., 1.))
}

/// Perbarui progres dari satu baris keluaran.
pub fn feed(p: &mut Progress, raw: &str) {
    let line = raw.trim_matches(|c: char| c.is_whitespace() || c == '\u{8}' || "-\\|/".contains(c));
    if line.is_empty() {
        return;
    }
    let low = line.to_lowercase();
    if let Some((done, total, size)) = parse_size(line) {
        p.stage = Stage::Download;
        p.ratio = Some((done / total) as f32);
        p.size = Some(size);
        return;
    }
    if low.contains("hash") || low.contains("verified") || low.contains("diverifikasi") {
        p.stage = Stage::Verify;
        p.ratio = None;
    } else if low.contains("download") || low.contains("mengunduh") {
        // Didahulukan: URL unduhan bisa memuat kata "installer".
        p.stage = Stage::Download;
    } else if low.contains("install") || low.contains("memasang") || low.contains("collecting") || low.contains("added ") {
        if p.stage != Stage::Install {
            p.ratio = None;
        }
        p.stage = Stage::Install;
    }
    if let Some(r) = parse_pct(line).filter(|_| p.stage == Stage::Download) {
        p.ratio = Some(r);
    }
    p.last_line = line.chars().take(160).collect();
}

/// Paket winget per alat (None = bukan lewat winget).
fn winget_id(id: &str) -> Option<&'static str> {
    Some(match id {
        "python" => "Python.Python.3.12",
        "git" => "Git.Git",
        "node" | "npm" => "OpenJS.NodeJS.LTS",
        "uv" => "astral-sh.uv",
        "gh" => "GitHub.cli",
        "bun" => "Oven-sh.Bun",
        "pnpm" => "pnpm.pnpm",
        "libreoffice" => "TheDocumentFoundation.LibreOffice",
        _ => return None,
    })
}

/// Apakah tombol Pasang tersedia untuk alat ini.
pub fn supported(id: &str) -> bool {
    winget_id(id).is_some() || matches!(id, "pip" | "pythonOffice" | "opencode")
}

fn command(program: &str, args: &[&str]) -> Command {
    let mut c = Command::new(program);
    c.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// Jalankan sambil membaca stdout+stderr per potongan (winget memakai `\r` untuk bilah progres) ke `prog`.
fn run(mut c: Command, prog: &Shared) -> Result<String, String> {
    c.stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
    let mut child = c.spawn().map_err(|e| e.to_string())?;
    let all = Arc::new(Mutex::new(String::new()));
    let pump = |mut r: Box<dyn Read + Send>| {
        let (prog, all) = (prog.clone(), all.clone());
        std::thread::spawn(move || {
            let (mut buf, mut cur) = ([0u8; 4096], Vec::<u8>::new());
            while let Ok(n) = r.read(&mut buf) {
                if n == 0 {
                    break;
                }
                for &b in &buf[..n] {
                    if b == b'\r' || b == b'\n' {
                        let line = String::from_utf8_lossy(&cur).to_string();
                        cur.clear();
                        if let Ok(mut p) = prog.lock() {
                            feed(&mut p, &line);
                        }
                        if b == b'\n' && !line.trim().is_empty() {
                            all.lock().unwrap().push_str(&format!("{line}\n"));
                        }
                    } else {
                        cur.push(b);
                    }
                }
            }
            if !cur.is_empty() {
                let line = String::from_utf8_lossy(&cur).to_string();
                all.lock().unwrap().push_str(&line);
                if let Ok(mut p) = prog.lock() {
                    feed(&mut p, &line);
                }
            }
        })
    };
    let t1 = pump(Box::new(child.stdout.take().unwrap()));
    let t2 = pump(Box::new(child.stderr.take().unwrap()));
    let status = child.wait().map_err(|e| e.to_string())?;
    let _ = (t1.join(), t2.join());
    let text = all.lock().unwrap().clone();
    // winget: "sudah terpasang" (0x8A15002B) bukan kegagalan.
    // 0x8A15002B (-1978335189) = UPDATE_NOT_APPLICABLE: paket sudah terpasang (keluaran bisa berbahasa lain).
    if status.success() || status.code() == Some(-1978335189) || text.contains("already installed") || text.contains("No newer package") {
        Ok(text)
    } else {
        let tail: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let tail = tail[tail.len().saturating_sub(3)..].join(" · ");
        Err(format!("kode {}: {}", status.code().unwrap_or(-1), tail.chars().take(300).collect::<String>()))
    }
}

/// Pasang satu alat (memblokir; panggil di thread latar). `py` = perintah Python terdeteksi (mis. `py -3`).
pub fn install(id: &str, py: Option<&str>, prog: &Shared) -> Result<(), String> {
    let res = if let Some(pkg) = winget_id(id) {
        let mut args = vec!["install", "--id", pkg];
        args.extend(WINGET_FLAGS);
        run(command("winget", &args), prog).map_err(|e| if e.contains("program not found") || e.contains("cannot find") { "winget tidak tersedia di Windows ini".into() } else { e })
    } else {
        match id {
            "pip" | "pythonOffice" => {
                let py = py.ok_or("Python belum terpasang; pasang Python dulu")?;
                let mut parts: Vec<&str> = py.split_whitespace().collect();
                let program = parts.remove(0);
                if id == "pip" {
                    parts.extend(["-m", "ensurepip", "--upgrade"]);
                } else {
                    parts.extend(["-m", "pip", "install", "--user", "--disable-pip-version-check", "python-docx", "openpyxl", "python-pptx", "pypdf"]);
                }
                run(command(program, &parts), prog)
            }
            "opencode" => run(command("cmd", &["/C", "npm", "install", "-g", "opencode-ai"]), prog),
            _ => Err("alat ini tidak bisa dipasang otomatis".into()),
        }
    };
    refresh_path();
    res.map(|_| ())
}

/// Gabungkan PATH dari registri (Machine + User, sudah di-expand) dan folder pasang umum ke PATH proses ini.
pub fn refresh_path() {
    #[cfg(windows)]
    {
        let cur = std::env::var("PATH").unwrap_or_default();
        let mut parts: Vec<String> = cur.split(';').filter(|s| !s.is_empty()).map(str::to_string).collect();
        let reg = command("powershell", &["-NoProfile", "-NonInteractive", "-Command", "[Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [Environment]::GetEnvironmentVariable('Path','User')"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let known = [
            format!("{}\\nodejs", env("ProgramFiles")),
            format!("{}\\npm", env("APPDATA")),
            format!("{}\\Git\\cmd", env("ProgramFiles")),
            format!("{}\\Microsoft\\WinGet\\Links", env("LOCALAPPDATA")),
            format!("{}\\pnpm", env("LOCALAPPDATA")),
            format!("{}\\.bun\\bin", env("USERPROFILE")),
            format!("{}\\.local\\bin", env("USERPROFILE")),
            format!("{}\\Programs\\Python\\Python312", env("LOCALAPPDATA")),
            format!("{}\\Programs\\Python\\Python312\\Scripts", env("LOCALAPPDATA")),
            format!("{}\\GitHub CLI", env("ProgramFiles")),
        ];
        let extra = reg.split(';').map(str::to_string).chain(known.into_iter().filter(|p| std::path::Path::new(p).is_dir()));
        for p in extra {
            let p = p.trim().trim_end_matches('\\').to_string();
            if !p.is_empty() && !parts.iter().any(|x| x.trim_end_matches('\\').eq_ignore_ascii_case(&p)) {
                parts.push(p);
            }
        }
        let next = parts.join(";");
        if next != cur {
            // SAFETY: dipanggil dari thread latar onboarding; pembaca PATH lain hanya Command::spawn, yang menyalin env.
            unsafe { std::env::set_var("PATH", next) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_install_supported_ids() {
        assert!(supported("node") && supported("git") && supported("pip") && supported("pythonOffice"));
        assert!(!supported("winget") && !supported("engine"));
    }

    #[test]
    fn tool_install_feed_parses_winget_progress() {
        let mut p = Progress::default();
        feed(&mut p, "Downloading https://nodejs.org/node.msi");
        assert_eq!(p.stage, Stage::Download);
        feed(&mut p, "  ██████████          12.0 MB / 24.0 MB");
        assert_eq!(p.ratio, Some(0.5));
        assert_eq!(p.size.as_deref(), Some("12.0 MB / 24.0 MB"));
        feed(&mut p, "Successfully verified installer hash");
        assert_eq!((p.stage, p.ratio), (Stage::Verify, None));
        feed(&mut p, "Starting package install...");
        assert_eq!(p.stage, Stage::Install);
        feed(&mut p, "  -  ");
        assert_eq!(p.last_line, "Starting package install...");
    }
}
