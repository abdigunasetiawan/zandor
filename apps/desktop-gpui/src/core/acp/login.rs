//! Login agent dari dalam Zandor: menjalankan perintah login CLI resmi (mis. `claude auth login`, `codex login`,
//! `agy acp --login`) untuk satu akun, menangkap tautan login dari keluarannya, dan meneruskan kode yang ditempel
//! pengguna ke stdin CLI. Kredensial ditulis oleh CLI itu sendiri ke folder home akunnya; Zandor tidak membacanya.
//!
//! Agent yang dipasang dari ACP Registry tanpa CLI (server ACP Antigravity) login lewat protokolnya sendiri: Zandor
//! mengirim `initialize` lalu `authenticate`; server mencetak tautan login Google (balasan lewat loopback, tanpa kode)
//! dan menjawab `authenticate` setelah pengguna selesai di browser.
use super::rpc::{self, Launch};
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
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
    /// Login lewat ACP `authenticate`: hasil jawaban server (None = belum dijawab).
    acp: bool,
    /// Metode login dipilih dari jawaban `initialize` (agent katalog); true = `authenticate` belum dikirim.
    auto_method: AtomicBool,
    acp_result: Mutex<Option<Result<(), String>>>,
    /// Program yang dijalankan (untuk menulis perintah login terminal dengan jalur lengkap).
    program: PathBuf,
    /// Dijalankan sekali setelah login sukses (mis. menandai login biner ACP).
    on_ok: Mutex<Option<Box<dyn FnOnce() -> Result<(), String> + Send>>>,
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

/// Id permintaan `authenticate` pada login ACP.
const AUTH_ID: u64 = 2;

fn init_line() -> String {
    let init = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": 1,
        "clientCapabilities": { "fs": { "readTextFile": false, "writeTextFile": false }, "terminal": false },
        "clientInfo": { "name": "zandor", "title": "Zandor", "version": env!("CARGO_PKG_VERSION") }
    }});
    format!("{init}\n")
}

fn auth_line(method: &str) -> String {
    format!("{}\n", serde_json::json!({ "jsonrpc": "2.0", "id": AUTH_ID, "method": "authenticate", "params": { "methodId": method } }))
}

/// Baris JSON-RPC yang dikirim ke server ACP untuk login dengan metode `method`.
pub fn acp_login_lines(method: &str) -> String {
    format!("{}{}", init_line(), auth_line(method))
}

/// Jawaban `initialize` (id 1) dari satu baris keluaran server: metode login yang dipilih Zandor dari `authMethods`.
/// None = bukan jawabannya. Metode yang dijalankan agent sendiri (tanpa `type`, atau `agent`) didahulukan; metode
/// kunci API (`env_var`) dan login terminal tidak bisa dijalankan lewat sini.
pub fn pick_auth_method(line: &str, program: &Path) -> Option<Result<String, String>> {
    let v: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    if v.get("id").and_then(|x| x.as_u64()) != Some(1) {
        return None;
    }
    if let Some(e) = v.get("error") {
        return Some(Err(e.get("message").and_then(|m| m.as_str()).unwrap_or("agent menolak initialize").chars().take(300).collect()));
    }
    let methods = v.pointer("/result/authMethods").and_then(|m| m.as_array()).cloned().unwrap_or_default();
    let id = |m: &serde_json::Value| m.get("id").and_then(|x| x.as_str()).map(str::to_string);
    let ty = |m: &serde_json::Value| m.get("type").and_then(|x| x.as_str()).unwrap_or("agent").to_string();
    // Metode "agent" yang deskripsinya menyuruh menjalankan perintah di terminal (mis. Kilo: "Run `kilo auth login`
    // in the terminal") tidak melakukan apa pun lewat `authenticate`; tampilkan perintahnya saja.
    let desc = |m: &serde_json::Value| m.get("description").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let terminal = |m: &serde_json::Value| desc(m).to_ascii_lowercase().contains("terminal");
    if let Some(m) = methods.iter().find(|m| ty(m) == "agent" && !terminal(m)).and_then(id) {
        return Some(Ok(m));
    }
    if let Some(cmd) = methods.iter().filter(|m| ty(m) == "agent").find_map(|m| terminal_command(&desc(m), program)) {
        return Some(Err(format!("agent ini login lewat terminal. Jalankan perintah ini sekali di terminal, lalu tekan Uji koneksi: {cmd}")));
    }
    Some(Err(match methods.iter().map(ty).next() {
        None => "agent ini tidak meminta login; langsung aktifkan".into(),
        Some(t) if t == "env_var" => "agent ini memakai kunci API (variabel lingkungan), belum bisa login dari Zandor".into(),
        Some(_) => "agent ini login lewat terminalnya sendiri; jalankan perintah login agent itu sekali di terminal".into(),
    }))
}

/// Perintah di antara backtick pertama pada deskripsi metode login. Kata pertama yang sama dengan nama program agent
/// diganti jalur lengkapnya (biner katalog tidak ada di PATH).
fn terminal_command(desc: &str, program: &Path) -> Option<String> {
    let cmd = desc.split('`').nth(1).map(str::trim).filter(|c| !c.is_empty() && desc.matches('`').count() >= 2)?;
    let (first, rest) = cmd.split_once(' ').unwrap_or((cmd, ""));
    let stem = program.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if !stem.is_empty() && first.eq_ignore_ascii_case(stem) {
        let full = format!("\"{}\"", program.display());
        return Some(if rest.is_empty() { full } else { format!("{full} {rest}") });
    }
    Some(cmd.to_string())
}

/// Hasil `authenticate` dari satu baris keluaran server (None = bukan jawabannya).
pub fn acp_auth_result(line: &str) -> Option<Result<(), String>> {
    let v: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    if v.get("id").and_then(|x| x.as_u64()) != Some(AUTH_ID) {
        return None;
    }
    if v.get("result").is_some() {
        return Some(Ok(()));
    }
    let e = v.get("error")?;
    let msg = e.get("data").and_then(|d| d.get("message")).or_else(|| e.get("message")).and_then(|m| m.as_str()).unwrap_or("login ditolak");
    Some(Err(msg.chars().take(300).collect()))
}

/// Baris log server (format glog `I1210 11:52:45.649 …`) yang tidak berguna bagi pengguna.
fn is_server_log(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() > 6 && matches!(b[0], b'I' | b'W' | b'E') && b[1..5].iter().all(u8::is_ascii_digit) && b[5] == b' '
}

/// Mulai login untuk agent `agent`. Login lama yang masih berjalan untuk agent yang sama dibatalkan.
/// `acp_method` = login lewat ACP `authenticate` (bukan CLI); `on_ok` dijalankan setelah login sukses.
pub fn start(
    agent: &'static str,
    account: Option<String>,
    launch: &Launch,
    cwd: &Path,
    acp_method: Option<&str>,
    on_ok: Option<Box<dyn FnOnce() -> Result<(), String> + Send>>,
) -> Result<(), String> {
    cancel(agent);
    let mut c = rpc::command(launch);
    c.current_dir(cwd).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // CLI berbasis Node/Python: warna dan animasi terminal tidak berguna di sini.
    c.env("NO_COLOR", "1").env("CI", "1");
    let mut child = c.spawn().map_err(|e| format!("gagal menjalankan {}: {e}", launch.display()))?;
    let mut stdin = child.stdin.take();
    if let (Some(m), Some(w)) = (acp_method, stdin.as_mut()) {
        // Stdin tetap terbuka: server ACP berhenti bila stdin ditutup. Metode kosong: `authenticate` menyusul
        // setelah jawaban `initialize`.
        let lines = if m.is_empty() { init_line() } else { acp_login_lines(m) };
        if let Err(e) = w.write_all(lines.as_bytes()).and_then(|_| w.flush()) {
            kill_tree(child.id());
            let _ = child.kill();
            return Err(format!("gagal memulai login: {e}"));
        }
    }
    let out = child.stdout.take();
    let err = child.stderr.take();
    let job = Arc::new(Job {
        view: Mutex::new(LoginView { account, ..Default::default() }),
        tail: Mutex::new(VecDeque::new()),
        stdin: Mutex::new(stdin),
        child: Mutex::new(child),
        cancelled: AtomicBool::new(false),
        acp: acp_method.is_some(),
        auto_method: AtomicBool::new(acp_method == Some("")),
        acp_result: Mutex::new(None),
        program: launch.program.clone(),
        on_ok: Mutex::new(on_ok),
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
    if job.acp {
        if job.auto_method.load(Ordering::Relaxed) && let Some(m) = pick_auth_method(s, &job.program) {
            job.auto_method.store(false, Ordering::Relaxed);
            let sent = m.and_then(|m| {
                let mut w = lock(&job.stdin);
                let w = w.as_mut().ok_or("stdin agent tertutup")?;
                w.write_all(auth_line(&m).as_bytes()).and_then(|_| w.flush()).map_err(|e| e.to_string())
            });
            if let Err(e) = sent {
                *lock(&job.acp_result) = Some(Err(e));
                *lock(&job.stdin) = None;
                let mut child = lock(&job.child);
                kill_tree(child.id());
                let _ = child.kill();
            }
            return;
        }
        if let Some(r) = acp_auth_result(s) {
            *lock(&job.acp_result) = Some(r);
            // Login selesai: server tidak dibutuhkan lagi (stdin ditutup, proses dihentikan).
            *lock(&job.stdin) = None;
            let mut child = lock(&job.child);
            kill_tree(child.id());
            let _ = child.kill();
            return;
        }
        if s.starts_with('{') || is_server_log(s) {
            return;
        }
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
    let acp = lock(&job.acp_result).take();
    let r = if job.cancelled.load(Ordering::Relaxed) {
        Err("dibatalkan".to_string())
    } else if let Some(r) = acp {
        r
    } else if job.acp {
        Err(tail.last().cloned().unwrap_or_else(|| "server agent berhenti sebelum login selesai".into()))
    } else if status.is_some_and(|s| s.success()) {
        Ok(())
    } else {
        let last: Vec<&String> = tail.iter().rev().take(2).collect();
        Err(if last.is_empty() { "login gagal".to_string() } else { last.into_iter().rev().cloned().collect::<Vec<_>>().join(" | ") })
    };
    let r = match r {
        Ok(()) => match lock(&job.on_ok).take() {
            Some(f) => f(),
            None => Ok(()),
        },
        e => e,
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
    fn login_acp_dikenali() {
        let lines = acp_login_lines("oauth-personal");
        let v: Vec<serde_json::Value> = lines.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(v[0]["method"], "initialize");
        assert_eq!(v[1]["method"], "authenticate");
        assert_eq!(v[1]["params"]["methodId"], "oauth-personal");
        assert_eq!(acp_auth_result(r#"{"jsonrpc":"2.0","id":2,"result":{}}"#), Some(Ok(())));
        assert_eq!(acp_auth_result(r#"{"jsonrpc":"2.0","id":2,"error":{"code":-32000,"message":"x","data":{"message":"dibatalkan pengguna"}}}"#), Some(Err("dibatalkan pengguna".into())));
        assert_eq!(acp_auth_result(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#), None);
        assert_eq!(acp_auth_result("Open the following link: https://accounts.google.com/x"), None);
        assert_eq!(pick_auth_method(r#"{"jsonrpc":"2.0","id":1,"result":{"authMethods":[{"id":"api","type":"env_var"},{"id":"browser","name":"Masuk"}]}}"#, Path::new("C:/t/agent.exe")), Some(Ok("browser".into())));
        assert!(pick_auth_method(r#"{"jsonrpc":"2.0","id":1,"result":{"authMethods":[{"id":"api","type":"env_var"}]}}"#, Path::new("C:/t/agent.exe")).unwrap().unwrap_err().contains("kunci API"));
        assert!(pick_auth_method(r#"{"jsonrpc":"2.0","id":1,"result":{"authMethods":[]}}"#, Path::new("C:/t/agent.exe")).unwrap().is_err());
        assert_eq!(pick_auth_method(r#"{"jsonrpc":"2.0","id":2,"result":{}}"#, Path::new("C:/t/agent.exe")), None);
        // Kilo: metode tanpa tipe yang menyuruh ke terminal tidak dikirim sebagai authenticate.
        let kilo = r#"{"jsonrpc":"2.0","id":1,"result":{"authMethods":[{"description":"Run `kilo auth login` in the terminal","name":"Login with Kilo","id":"kilo-login"}]}}"#;
        let e = pick_auth_method(kilo, Path::new("C:/tools/kilo.exe")).unwrap().unwrap_err();
        assert!(e.ends_with("\"C:/tools/kilo.exe\" auth login"), "{e}");
        assert_eq!(terminal_command("Run `foo login` in the terminal", Path::new("C:/x/node.exe")), Some("foo login".into()));
        assert_eq!(terminal_command("Login in the terminal", Path::new("C:/x/kilo.exe")), None);
        assert!(is_server_log("I1210 11:52:45.649203 30268 main.py:124] Starting"));
        assert!(!is_server_log("Open the following link to authenticate"));
    }

    #[test]
    fn kode_multi_baris_ditolak() {
        assert!(submit("tidak-ada", "a\nb").is_err());
        assert!(submit("tidak-ada", "  ").is_err());
    }
}
