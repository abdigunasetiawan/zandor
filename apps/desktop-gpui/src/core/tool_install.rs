//! Pasang alat dasar dari onboarding (Node.js, Git, Python, pnpm, …) lewat winget/pip/npm secara senyap, lalu muat ulang
//! PATH proses agar alat yang baru terpasang langsung terbaca Zandor (dan anak prosesnya) tanpa memulai ulang aplikasi.
//! Installer Windows menulis PATH baru ke registri; proses yang sudah berjalan tidak ikut melihatnya — itulah penyebab
//! "sudah dipasang tapi belum terbaca".
use std::process::Command;

const WINGET_FLAGS: [&str; 5] = ["--silent", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity", "--exact"];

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

fn run(mut c: Command) -> Result<String, String> {
    let out = c.output().map_err(|e| e.to_string())?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    // winget: "sudah terpasang" (0x8A15002B) bukan kegagalan.
    if out.status.success() || text.contains("already installed") || text.contains("No newer package") {
        Ok(text)
    } else {
        let tail: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let tail = tail[tail.len().saturating_sub(3)..].join(" · ");
        Err(format!("kode {}: {}", out.status.code().unwrap_or(-1), tail.chars().take(300).collect::<String>()))
    }
}

/// Pasang satu alat (memblokir; panggil di thread latar). `py` = perintah Python terdeteksi (mis. `py -3`).
pub fn install(id: &str, py: Option<&str>) -> Result<(), String> {
    let res = if let Some(pkg) = winget_id(id) {
        let mut args = vec!["install", "--id", pkg];
        args.extend(WINGET_FLAGS);
        run(command("winget", &args)).map_err(|e| if e.contains("program not found") || e.contains("cannot find") { "winget tidak tersedia di Windows ini".into() } else { e })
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
                run(command(program, &parts))
            }
            "opencode" => run(command("cmd", &["/C", "npm", "install", "-g", "opencode-ai"])),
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
}
