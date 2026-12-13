//! Background job untuk agent ACP (ADR-072) — port `packages/plugin/src/jobs.ts` ke Rust, dijalankan di dalam server
//! MCP Zandor (`mcp.rs`). Format berkas sama dengan plugin: `<jobs>/<id>.json` (meta) + `<id>.log`, aksi UI datang
//! sebagai `<jobs>/control/<id>.<aksi>`. Panel Jobs membaca keduanya tanpa membedakan asal job.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const LOG_LIMIT: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobMeta {
    pub id: String,
    pub name: String,
    pub command: String,
    pub cwd: String,
    #[serde(rename = "sessionID")]
    pub session_id: String,
    pub directory: String,
    pub pid: Option<u32>,
    pub owner: u32,
    pub status: String,
    pub exit_code: Option<i32>,
    pub ports: Vec<u16>,
    pub started_at: u64,
    pub ended_at: Option<u64>,
    pub restarts: u32,
}

struct Live {
    meta: JobMeta,
    child: Option<Arc<Mutex<Child>>>,
    log: String,
    dirty: bool,
    stopping: bool,
    /// Generasi proses (naik tiap spawn): thread pembaca/penunggu proses lama tidak menimpa status proses baru.
    epoch: u64,
}

#[derive(Clone)]
pub struct Jobs {
    dir: PathBuf,
    inner: Arc<Mutex<BTreeMap<String, Live>>>,
}

fn now() -> u64 {
    super::zandor::now_ms()
}

fn strip_ansi(s: &str) -> String {
    let re = { static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07").expect("regex")); &*RE };
    re.replace_all(s, "").to_string()
}

/// Port yang disebut di output (mis. `http://localhost:5173`).
pub fn detect_ports(text: &str) -> Vec<u16> {
    let re = { static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)(?:https?://)?(?:localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1?\]|::):(\d{2,5})").expect("regex")); &*RE };
    let mut out = vec![];
    for c in re.captures_iter(&strip_ansi(text)) {
        if let Ok(n) = c[1].parse::<u32>() {
            if n > 0 && n < 65536 && !out.contains(&(n as u16)) {
                out.push(n as u16);
            }
        }
    }
    out
}

/// cwd job: relatif terhadap `base`, tidak boleh keluar dari `base`.
pub fn resolve_cwd(base: &str, cwd: Option<&str>) -> Option<PathBuf> {
    let b = PathBuf::from(base);
    let target = match cwd.filter(|c| !c.trim().is_empty()) {
        Some(c) if Path::new(c).is_absolute() => PathBuf::from(c),
        Some(c) => b.join(c),
        None => b.clone(),
    };
    // normalisasi leksikal (tanpa menyentuh disk)
    let mut parts: Vec<std::path::Component> = vec![];
    for c in target.components() {
        match c {
            std::path::Component::ParentDir => {
                if !matches!(parts.last(), Some(std::path::Component::Normal(_))) {
                    return None;
                }
                parts.pop();
            }
            std::path::Component::CurDir => {}
            c => parts.push(c),
        }
    }
    let t: PathBuf = parts.iter().collect();
    let (tl, bl) = (t.to_string_lossy().replace('\\', "/").to_lowercase(), b.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_lowercase());
    (tl == bl || tl.starts_with(&format!("{bl}/"))).then_some(t)
}

fn sensitive(key: &str) -> bool {
    key.starts_with("ZANDOR_SECRET_") || ["ZANDOR_PROXY_TOKEN", "OPENCODE_SERVER_PASSWORD", "OPENCODE_CONFIG_CONTENT", "OPENCODE_AUTH_CONTENT"].contains(&key)
}

fn write_atomic(file: &Path, text: &str) {
    let tmp = file.with_extension(format!("{}.tmp", file.extension().and_then(|e| e.to_str()).unwrap_or("")));
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, file);
    }
}

pub(crate) fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).creation_flags(0x0800_0000).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    #[cfg(not(windows))]
    {
        // TODO(port): grup proses agar pohon proses ikut berhenti.
        let _ = Command::new("kill").arg(pid.to_string()).status();
    }
}

impl Jobs {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(dir.join("control"));
        let me = Self { dir, inner: Arc::new(Mutex::new(BTreeMap::new())) };
        let bg = me.clone();
        std::thread::Builder::new()
            .name("zandor-mcp-jobs".into())
            .spawn(move || loop {
                std::thread::sleep(Duration::from_millis(700));
                bg.tick();
            })
            .ok();
        me
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Live>> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn start(&self, command: &str, name: Option<&str>, cwd: &Path, session: &str, directory: &str) -> JobMeta {
        let id = loop {
            let raw = format!("{:x}{:04x}", now(), super::zandor::rand_u16());
            let tail: String = raw.chars().rev().take(8).collect();
            let id = format!("job-{tail}");
            if !self.lock().contains_key(&id) {
                break id;
            }
        };
        let label = name.filter(|n| !n.trim().is_empty()).unwrap_or(command);
        let meta = JobMeta {
            id: id.clone(),
            name: label.chars().take(80).collect(),
            command: command.to_string(),
            cwd: cwd.to_string_lossy().to_string(),
            session_id: session.to_string(),
            directory: directory.to_string(),
            pid: None,
            owner: std::process::id(),
            status: "starting".into(),
            exit_code: None,
            ports: vec![],
            started_at: now(),
            ended_at: None,
            restarts: 0,
        };
        self.lock().insert(id.clone(), Live { meta, child: None, log: String::new(), dirty: true, stopping: false, epoch: 0 });
        self.spawn(&id);
        self.get(&id).expect("job baru")
    }

    fn spawn(&self, id: &str) {
        let (command, cwd, epoch) = {
            let mut jobs = self.lock();
            let Some(j) = jobs.get_mut(id) else { return };
            j.stopping = false;
            j.epoch += 1;
            j.meta.status = "starting".into();
            j.meta.exit_code = None;
            j.meta.ended_at = None;
            j.meta.ports.clear();
            (j.meta.command.clone(), j.meta.cwd.clone(), j.epoch)
        };
        let mut cmd;
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd = Command::new(std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".into()));
            // /s membuang kutip luar sehingga perintah apa adanya (sama dengan plugin).
            cmd.raw_arg(format!("/d /s /c \"{command}\"")).creation_flags(0x0800_0000);
        }
        #[cfg(not(windows))]
        {
            cmd = Command::new("/bin/sh");
            cmd.arg("-c").arg(&command);
        }
        for (k, _) in std::env::vars_os().filter_map(|(k, v)| k.into_string().ok().map(|k| (k, v))) {
            if sensitive(&k) {
                cmd.env_remove(&k);
            }
        }
        cmd.current_dir(&cwd).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                self.append(id, epoch, &format!("\n[zandor] gagal menjalankan: {e}\n"));
                self.finish(id, epoch, None, "failed");
                return;
            }
        };
        let (out, err) = (child.stdout.take(), child.stderr.take());
        let pid = child.id();
        let child = Arc::new(Mutex::new(child));
        {
            let mut jobs = self.lock();
            if let Some(j) = jobs.get_mut(id) {
                j.child = Some(child.clone());
                j.meta.pid = Some(pid);
                j.meta.status = "running".into();
                j.dirty = true;
            }
        }
        self.flush();
        for stream in [out.map(|o| Box::new(o) as Box<dyn Read + Send>), err.map(|e| Box::new(e) as Box<dyn Read + Send>)].into_iter().flatten() {
            let (me, id) = (self.clone(), id.to_string());
            std::thread::spawn(move || {
                let mut stream = stream;
                let mut buf = [0u8; 4096];
                while let Ok(n) = stream.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    me.append(&id, epoch, &String::from_utf8_lossy(&buf[..n]));
                }
            });
        }
        let (me, id) = (self.clone(), id.to_string());
        std::thread::spawn(move || loop {
            let st = child.lock().unwrap_or_else(|e| e.into_inner()).try_wait();
            match st {
                Ok(Some(s)) => {
                    let stopping = me.lock().get(&id).is_some_and(|j| j.stopping);
                    let code = s.code();
                    me.finish(&id, epoch, code, if stopping { "stopped" } else if code == Some(0) { "exited" } else { "failed" });
                    break;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(150)),
                Err(_) => {
                    me.finish(&id, epoch, None, "failed");
                    break;
                }
            }
        });
    }

    fn finish(&self, id: &str, epoch: u64, code: Option<i32>, status: &str) {
        {
            let mut jobs = self.lock();
            let Some(j) = jobs.get_mut(id).filter(|j| j.epoch == epoch) else { return };
            j.child = None;
            j.meta.exit_code = code;
            j.meta.status = status.into();
            j.meta.ended_at = Some(now());
            j.dirty = true;
        }
        self.flush();
    }

    fn append(&self, id: &str, epoch: u64, text: &str) {
        let clean = strip_ansi(text).replace("\r\n", "\n").replace('\r', "\n");
        let mut jobs = self.lock();
        let Some(j) = jobs.get_mut(id).filter(|j| j.epoch == epoch) else { return };
        j.log.push_str(&clean);
        if j.log.len() > LOG_LIMIT {
            let mut cut = j.log.len() - LOG_LIMIT;
            while !j.log.is_char_boundary(cut) {
                cut += 1;
            }
            j.log.drain(..cut);
        }
        for p in detect_ports(&clean) {
            if !j.meta.ports.contains(&p) {
                j.meta.ports.push(p);
            }
        }
        j.dirty = true;
    }

    fn kill(j: &mut Live) {
        if let (Some(pid), Some(_)) = (j.meta.pid, &j.child) {
            j.stopping = true;
            kill_tree(pid);
        }
    }

    pub fn stop(&self, id: &str) -> Option<JobMeta> {
        let mut jobs = self.lock();
        let j = jobs.get_mut(id)?;
        Self::kill(j);
        Some(j.meta.clone())
    }

    pub fn restart(&self, id: &str) -> Option<JobMeta> {
        let running = {
            let mut jobs = self.lock();
            let j = jobs.get_mut(id)?;
            let r = j.child.is_some();
            Self::kill(j);
            r
        };
        if running {
            let _ = self.wait(id, Duration::from_secs(5), |_, _| false);
        }
        let epoch = {
            let mut jobs = self.lock();
            let j = jobs.get_mut(id)?;
            j.meta.restarts += 1;
            j.epoch
        };
        let n = self.get(id)?.restarts;
        self.append(id, epoch, &format!("\n[zandor] dijalankan ulang ({n})\n"));
        self.spawn(id);
        self.get(id)
    }

    pub fn remove(&self, id: &str) -> bool {
        let mut jobs = self.lock();
        if jobs.get(id).is_some_and(|j| j.child.is_some()) {
            return false;
        }
        jobs.remove(id);
        let _ = std::fs::remove_file(self.dir.join(format!("{id}.json")));
        let _ = std::fs::remove_file(self.dir.join(format!("{id}.log")));
        true
    }

    pub fn get(&self, id: &str) -> Option<JobMeta> {
        self.lock().get(id).map(|j| j.meta.clone())
    }

    pub fn list(&self, session: &str) -> Vec<JobMeta> {
        let mut v: Vec<JobMeta> = self.lock().values().map(|j| j.meta.clone()).filter(|m| session.is_empty() || m.session_id == session).collect();
        v.sort_by_key(|m| m.started_at);
        v
    }

    pub fn log_len(&self, id: &str) -> usize {
        self.lock().get(id).map(|j| j.log.len()).unwrap_or(0)
    }

    /// `lines` baris terakhir output.
    pub fn output(&self, id: &str, lines: usize) -> Option<String> {
        let jobs = self.lock();
        let j = jobs.get(id)?;
        let mut all: Vec<&str> = j.log.split('\n').collect();
        if all.last() == Some(&"") {
            all.pop();
        }
        let n = lines.max(1);
        Some(all[all.len().saturating_sub(n)..].join("\n"))
    }

    /// Tunggu sampai `until` terpenuhi, proses berhenti, atau waktu habis.
    pub fn wait(&self, id: &str, timeout: Duration, until: impl Fn(&JobMeta, &str) -> bool) -> Option<JobMeta> {
        let deadline = Instant::now() + timeout;
        loop {
            let done = {
                let jobs = self.lock();
                let j = jobs.get(id)?;
                (j.meta.status != "running" && j.meta.status != "starting") || until(&j.meta, &j.log) || Instant::now() >= deadline
            };
            if done {
                self.flush();
                return self.get(id);
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    }

    /// Proses berkas kontrol dari UI lalu tulis status yang berubah. Status yang ditimpa instance plugin lain
    /// (`lost` saat engine OpenCode mulai) dipulihkan selama job ini masih hidup.
    pub fn tick(&self) {
        let ctl = self.dir.join("control");
        if let Ok(rd) = std::fs::read_dir(&ctl) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                let Some((id, action)) = name.rsplit_once('.') else { continue };
                if !self.lock().contains_key(id) {
                    continue; // milik instance lain
                }
                let _ = std::fs::remove_file(e.path());
                match action {
                    "stop" => {
                        self.stop(id);
                    }
                    "restart" => {
                        let (me, id) = (self.clone(), id.to_string());
                        std::thread::spawn(move || {
                            me.restart(&id);
                        });
                    }
                    "remove" => {
                        self.remove(id);
                    }
                    _ => {}
                }
            }
        }
        {
            let mut jobs = self.lock();
            for j in jobs.values_mut() {
                let f = self.dir.join(format!("{}.json", j.meta.id));
                let on_disk: Option<JobMeta> = std::fs::read_to_string(&f).ok().and_then(|t| serde_json::from_str(&t).ok());
                if on_disk.is_none_or(|m| m.status != j.meta.status) {
                    j.dirty = true;
                }
            }
        }
        self.flush();
    }

    pub fn flush(&self) {
        let mut jobs = self.lock();
        for j in jobs.values_mut().filter(|j| j.dirty) {
            j.dirty = false;
            write_atomic(&self.dir.join(format!("{}.json", j.meta.id)), &serde_json::to_string(&j.meta).unwrap_or_default());
            write_atomic(&self.dir.join(format!("{}.log", j.meta.id)), &j.log);
        }
    }

    /// Hentikan semua job (server MCP ditutup: agent berhenti). Job tidak dibiarkan menjadi yatim.
    pub fn dispose(&self) {
        {
            let mut jobs = self.lock();
            for j in jobs.values_mut() {
                Self::kill(j);
            }
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline && self.lock().values().any(|j| j.child.is_some()) {
            std::thread::sleep(Duration::from_millis(100));
        }
        self.flush();
    }

    pub fn describe(m: &JobMeta, tail: Option<&str>) -> String {
        let code = m.exit_code.map(|c| format!(" (kode {c})")).unwrap_or_default();
        let port = if m.ports.is_empty() { "port: (belum terdeteksi)".to_string() } else { format!("port: {}", m.ports.iter().map(|p| format!("http://localhost:{p}")).collect::<Vec<_>>().join(", ")) };
        let head = format!("id: {}\nstatus: {}{code}\nperintah: {}\ncwd: {}\n{port}", m.id, m.status, m.command, m.cwd);
        match tail {
            Some(t) => format!("{head}\n--- output terakhir ---\n{t}"),
            None => head,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_dan_cwd() {
        assert_eq!(detect_ports("\x1b[32mLocal: http://localhost:5173/\x1b[0m dan 127.0.0.1:8080"), vec![5173, 8080]);
        assert!(resolve_cwd("C:\\p", Some("..\\x")).is_none());
        assert!(resolve_cwd("C:\\p", Some("C:\\lain")).is_none());
        assert_eq!(resolve_cwd("C:\\p", Some("web")).unwrap(), PathBuf::from("C:\\p\\web"));
        assert_eq!(resolve_cwd("C:\\p", None).unwrap(), PathBuf::from("C:\\p"));
    }

    #[test]
    fn job_berjalan_menulis_berkas_dan_berhenti() {
        let dir = std::env::temp_dir().join(format!("zandor-acp-jobsrt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let jobs = Jobs::new(dir.clone());
        let cwd = std::env::temp_dir();
        let m = jobs.start("echo siap di http://localhost:4321", Some("uji"), &cwd, "ses_1", &cwd.to_string_lossy());
        let done = jobs.wait(&m.id, Duration::from_secs(20), |_, _| false).unwrap();
        assert_eq!(done.status, "exited", "{:?}", jobs.output(&m.id, 10));
        assert_eq!(done.ports, vec![4321]);
        assert!(jobs.output(&m.id, 5).unwrap().contains("siap"));
        let on_disk: JobMeta = serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{}.json", m.id))).unwrap()).unwrap();
        assert_eq!(on_disk.status, "exited");
        assert_eq!(jobs.list("ses_1").len(), 1);
        assert!(jobs.list("lain").is_empty());
        assert!(jobs.remove(&m.id));
        assert!(!dir.join(format!("{}.json", m.id)).exists());
    }
}
