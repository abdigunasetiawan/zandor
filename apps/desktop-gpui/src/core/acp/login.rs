//! Login agent dari dalam Zandor: menjalankan perintah login CLI resmi (mis. `claude auth login`, `codex login`,
//! `agy acp --login`) untuk satu akun, menangkap tautan login dari keluarannya, dan meneruskan kode yang ditempel
//! pengguna ke stdin CLI. Kredensial ditulis oleh CLI itu sendiri ke folder home akunnya; Zandor tidak membacanya.
use super::rpc::{self, Launch};
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const TAIL: usize = 6;

/// Status login untuk UI.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoginView {
    /// Akun yang sedang login (None = login sistem).
    pub account: Option<String>,
    /// Tautan login pertama yang dicetak CLI.
    pub url: Option<String>,
    /// Baris keluaran terakhir (petunjuk CLI, mis. "Paste code here").
    pub tail: Vec<String>,
    /// None = masih berjalan.
    pub done: Option<Result<(), String>>,
}

struct Job {
    view: Mutex<LoginView>,
    tail: Mutex<VecDeque<String>>,
    stdin: Mutex<Option<ChildStdin>>,
    child: Mutex<Child>,
    cancelled: AtomicBool,
}

fn jobs() -> &'static Mutex<HashMap<&'static str, Arc<Job>>> {
    static J: OnceLock<Mutex<HashMap<&'static str, Arc<Job>>>> = OnceLock::new();
    J.get_or_init(Default::default)
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Tautan https pertama di satu baris (tanda baca penutup dibuang).
pub fn find_url(line: &str) -> Option<String> {
    let start = line.find("https://")?;
    let rest = &line[start..];
    let end = rest.find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == '<' || c == '>').unwrap_or(rest.len());
    let url = rest[..end].trim_end_matches(['.', ',', ')', ']', ';']);
    (url.len() > "https://".len()).then(|| url.to_string())
}

/// Mulai login untuk agent `agent`. Login lama yang masih berjalan untuk agent yang sama dibatalkan.
pub fn start(agent: &'static str, account: Option<String>, launch: &Launch, cwd: &Path) -> Result<(), String> {
    cancel(agent);
    let mut c = rpc::command(launch);
    c.current_dir(cwd).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // CLI berbasis Node/Python: warna dan animasi terminal tidak berguna di sini.
    c.env("NO_COLOR", "1").env("CI", "1");
    let mut child = c.spawn().map_err(|e| format!("gagal menjalankan {}: {e}", launch.display()))?;
    let stdin = child.stdin.take();
    let out = child.stdout.take();
    let err = child.stderr.take();
    let job = Arc::new(Job {
        view: Mutex::new(LoginView { account, ..Default::default() }),
        tail: Mutex::new(VecDeque::new()),
        stdin: Mutex::new(stdin),
        child: Mutex::new(child),
        cancelled: AtomicBool::new(false),
    });
    for r in [out.map(|o| Box::new(o) as Box<dyn Read + Send>), err.map(|e| Box::new(e) as Box<dyn Read + Send>)].into_iter().flatten() {
        let j = job.clone();
        std::thread::spawn(move || read_lines(r, &j));
    }
    let j = job.clone();
    std::thread::spawn(move || wait(&j));
    lock(jobs()).insert(agent, job);
    Ok(())
}

fn read_lines(mut r: Box<dyn Read + Send>, job: &Job) {
    let mut buf = [0u8; 4096];
    let mut line = Vec::new();
    loop {
        let n = match r.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        for &b in &buf[..n] {
            if b == b'\n' || b == b'\r' {
                push_line(job, &line);
                line.clear();
            } else {
                line.push(b);
            }
        }
        // Prompt tanpa baris baru (mis. "Paste code here: ") tetap terlihat.
        let prompt = line.trim_ascii_end().last().is_some_and(|b| matches!(b, b':' | b'?' | b'>'));
        if prompt && line.len() < 400 && !line.windows(8).any(|w| w == b"https://") {
            push_line(job, &line);
            line.clear();
        }
    }
    push_line(job, &line);
}

fn push_line(job: &Job, raw: &[u8]) {
    let s = rpc::strip_ansi(&String::from_utf8_lossy(raw));
    let s = s.trim();
    if s.is_empty() {
        return;
    }
    {
        let mut v = lock(&job.view);
        if v.url.is_none() {
            v.url = find_url(s);
        }
    }
    let mut t = lock(&job.tail);
    t.push_back(s.chars().take(300).collect());
    while t.len() > TAIL {
        t.pop_front();
    }
}

fn wait(job: &Job) {
    let status = loop {
        match lock(&job.child).try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) => {}
            Err(_) => break None,
        }
        std::thread::sleep(Duration::from_millis(200));
    };
    // Beri waktu pembaca menghabiskan sisa keluaran.
    std::thread::sleep(Duration::from_millis(150));
    let tail: Vec<String> = lock(&job.tail).iter().cloned().collect();
    let r = if job.cancelled.load(Ordering::Relaxed) {
        Err("dibatalkan".to_string())
    } else if status.is_some_and(|s| s.success()) {
        Ok(())
    } else {
        let last: Vec<&String> = tail.iter().rev().take(2).collect();
        Err(if last.is_empty() { "login gagal".to_string() } else { last.into_iter().rev().cloned().collect::<Vec<_>>().join(" | ") })
    };
    lock(&job.view).done = Some(r);
}

/// Status login agent (None = tidak ada login).
pub fn view(agent: &str) -> Option<LoginView> {
    let job = lock(jobs()).get(agent).cloned()?;
    let mut v = lock(&job.view).clone();
    v.tail = lock(&job.tail).iter().cloned().collect();
    Some(v)
}

/// Kirim kode/URL yang ditempel pengguna ke CLI (satu baris).
pub fn submit(agent: &str, code: &str) -> Result<(), String> {
    let code = code.trim();
    if code.is_empty() || code.contains(['\n', '\r']) || code.len() > 4096 {
        return Err("kode tidak sah".into());
    }
    let job = lock(jobs()).get(agent).cloned().ok_or("tidak ada login yang berjalan")?;
    let mut g = lock(&job.stdin);
    let w = g.as_mut().ok_or("CLI tidak menerima masukan")?;
    w.write_all(format!("{code}\n").as_bytes()).and_then(|_| w.flush()).map_err(|e| format!("gagal mengirim kode: {e}"))
}

/// Batalkan login yang berjalan (proses dan anak-anaknya dihentikan).
pub fn cancel(agent: &str) {
    let Some(job) = lock(jobs()).remove(agent) else { return };
    if lock(&job.view).done.is_some() {
        return;
    }
    job.cancelled.store(true, Ordering::Relaxed);
    *lock(&job.stdin) = None;
    let mut child = lock(&job.child);
    kill_tree(child.id());
    let _ = child.kill();
}

/// Lupakan login yang sudah selesai (setelah hasilnya ditampilkan).
pub fn clear(agent: &str) {
    let mut j = lock(jobs());
    if j.get(agent).is_some_and(|job| lock(&job.view).done.is_some()) {
        j.remove(agent);
    }
}

#[cfg(windows)]
fn kill_tree(pid: u32) {
    // Shim npm (`.cmd`) menjalankan node sebagai anak; kill() saja hanya menghentikan cmd.
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000)
        .status();
}

#[cfg(not(windows))]
fn kill_tree(_: u32) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_ditemukan_dari_keluaran_cli() {
        assert_eq!(find_url("Open: https://claude.ai/oauth/authorize?code=true&x=1 ."), Some("https://claude.ai/oauth/authorize?code=true&x=1".into()));
        assert_eq!(find_url("(https://auth.openai.com/a)"), Some("https://auth.openai.com/a".into()));
        assert_eq!(find_url("tanpa tautan http://x"), None);
        assert_eq!(find_url("https://"), None);
    }

    #[test]
    fn kode_multi_baris_ditolak() {
        assert!(submit("tidak-ada", "a\nb").is_err());
        assert!(submit("tidak-ada", "  ").is_err());
    }
}
