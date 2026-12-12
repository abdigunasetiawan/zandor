//! Pemantau sumber daya (CPU/RAM): proses Zandor, seluruh pohon proses Zandor (browser WebView2,
//! engine opencode, agent ACP, terminal, …), dan seluruh sistem. Disampel di thread latar setiap
//! [`INTERVAL`]; UI hanya membaca [`snapshot`] (tanpa blokir).
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const INTERVAL: Duration = Duration::from_secs(2);

/// Golongan proses anak Zandor (untuk label dan ringkasan per jenis).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    App,
    Browser,
    Engine,
    Agent,
    Terminal,
    Other,
}

impl Kind {
    pub fn label_key(self) -> &'static str {
        match self {
            Kind::App => "sysmon.kind.app",
            Kind::Browser => "sysmon.kind.browser",
            Kind::Engine => "sysmon.kind.engine",
            Kind::Agent => "sysmon.kind.agent",
            Kind::Terminal => "sysmon.kind.terminal",
            Kind::Other => "sysmon.kind.other",
        }
    }
}

/// Tebak jenis dari nama berkas proses (huruf kecil, tanpa `.exe`).
pub fn classify(name: &str, is_self: bool) -> Kind {
    if is_self {
        return Kind::App;
    }
    let n = name.to_ascii_lowercase();
    let n = n.trim_end_matches(".exe");
    match n {
        _ if n.starts_with("msedgewebview2") => Kind::Browser,
        _ if n.starts_with("opencode") => Kind::Engine,
        "node" | "bun" | "deno" | "claude" | "codex" | "gemini" | "agy" | "qwen" | "uv" | "uvx" | "python" | "npx" => Kind::Agent,
        "cmd" | "powershell" | "pwsh" | "bash" | "sh" | "wsl" | "conhost" | "openconsole" => Kind::Terminal,
        _ => Kind::Other,
    }
}

/// Jenis proses di dalam pohon: proses yang tidak dikenali (server MCP, `figcraft-cli`, `conhost`, salinan
/// `zandor-gpui --zandor-mcp`) ikut jenis induknya, supaya memori agent tidak tercecer ke "Lainnya"/"Terminal".
/// Runtime yang dijalankan dari shell (`python -m http.server` di Terminal) dihitung Terminal.
pub fn classify_in_tree(name: &str, is_self: bool, parent: Option<Kind>) -> Kind {
    let own = classify(name, is_self);
    match (own, parent) {
        (Kind::Other, Some(p)) if p != Kind::App => p,
        // Server `node`/`python`/`bun` yang dijalankan dari shell (panel Terminal, job) adalah Terminal, bukan agent.
        (Kind::Agent, Some(Kind::Terminal)) => Kind::Terminal,
        (Kind::Terminal, Some(p)) if name.to_ascii_lowercase().trim_end_matches(".exe") == "conhost" && p != Kind::App => p,
        _ => own,
    }
}

#[derive(Clone, Debug)]
pub struct Proc {
    pub pid: u32,
    pub name: String,
    pub kind: Kind,
    /// Persen dari seluruh CPU (0–100, sudah dibagi jumlah inti).
    pub cpu: f32,
    pub mem: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Usage {
    pub cpu: f32,
    pub mem: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    /// Proses utama Zandor saja.
    pub app: Usage,
    /// Zandor + semua proses turunannya.
    pub tree: Usage,
    pub system: Usage,
    pub mem_total: u64,
    pub cores: usize,
    /// Proses dalam pohon Zandor, terurut CPU lalu memori menurun.
    pub procs: Vec<Proc>,
}

impl Snapshot {
    /// Ringkasan per jenis (urut memori menurun).
    pub fn by_kind(&self) -> Vec<(Kind, Usage, usize)> {
        let mut m: HashMap<Kind, (Usage, usize)> = HashMap::new();
        for p in &self.procs {
            let e = m.entry(p.kind).or_default();
            e.0.cpu += p.cpu;
            e.0.mem += p.mem;
            e.1 += 1;
        }
        let mut v: Vec<_> = m.into_iter().map(|(k, (u, n))| (k, u, n)).collect();
        v.sort_by(|a, b| b.1.mem.cmp(&a.1.mem));
        v
    }
}

fn slot() -> &'static Mutex<Option<Snapshot>> {
    static S: OnceLock<Mutex<Option<Snapshot>>> = OnceLock::new();
    S.get_or_init(|| {
        std::thread::Builder::new()
            .name("zandor-sysmon".into())
            .spawn(run)
            .ok();
        Mutex::new(None)
    })
}

/// Sampel terakhir (None sampai sampel pertama selesai, ±1 interval). Memulai pemantau bila belum.
pub fn snapshot() -> Option<Snapshot> {
    slot().lock().ok().and_then(|g| g.clone())
}

fn run() {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
    let me = sysinfo::get_current_pid().ok();
    let mut sys = System::new();
    loop {
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        // Hanya CPU + memori (bawaan juga membaca I/O disk & path exe setiap proses tiap 2 detik — tidak dipakai di sini).
        sys.refresh_processes_specifics(ProcessesToUpdate::All, ProcessRefreshKind::new().with_cpu().with_memory());
        let cores = sys.cpus().len().max(1);
        // Pohon proses: BFS dari proses sendiri lewat peta induk → anak.
        let mut children: HashMap<sysinfo::Pid, Vec<sysinfo::Pid>> = HashMap::new();
        for (pid, p) in sys.processes() {
            if let Some(pp) = p.parent() {
                children.entry(pp).or_default().push(*pid);
            }
        }
        let mut procs = Vec::new();
        if let Some(root) = me {
            let mut q = VecDeque::from([(root, None)]);
            let mut seen = std::collections::HashSet::new();
            while let Some((pid, parent)) = q.pop_front() {
                if !seen.insert(pid) {
                    continue;
                }
                let mut kind = parent;
                if let Some(p) = sys.process(pid) {
                    let name = p.name().to_string_lossy().into_owned();
                    let k = classify_in_tree(&name, pid == root, parent);
                    kind = Some(k);
                    procs.push(Proc { pid: pid.as_u32(), kind: k, name, cpu: p.cpu_usage() / cores as f32, mem: p.memory() });
                }
                if let Some(c) = children.get(&pid) {
                    q.extend(c.iter().map(|c| (*c, kind)));
                }
            }
        }
        procs.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.mem.cmp(&a.mem)));
        let app = procs.iter().find(|p| p.kind == Kind::App).map(|p| Usage { cpu: p.cpu, mem: p.mem }).unwrap_or_default();
        let tree = Usage { cpu: procs.iter().map(|p| p.cpu).sum(), mem: procs.iter().map(|p| p.mem).sum() };
        let snap = Snapshot {
            app,
            tree,
            system: Usage { cpu: sys.global_cpu_usage(), mem: sys.used_memory() },
            mem_total: sys.total_memory(),
            cores,
            procs,
        };
        if let Ok(mut g) = slot().lock() {
            *g = Some(snap);
        }
        std::thread::sleep(INTERVAL);
    }
}

/// Private bytes (commit) proses ini — angka "Memori" di Task Manager. `sysinfo` hanya memberi working set.
#[cfg(windows)]
pub fn own_private_bytes() -> Option<u64> {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set: usize,
        working_set: usize,
        quota_peak_paged: usize,
        quota_paged: usize,
        quota_peak_nonpaged: usize,
        quota_nonpaged: usize,
        pagefile: usize,
        peak_pagefile: usize,
        private: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(process: isize, counters: *mut Counters, cb: u32) -> i32;
    }
    let mut c = Counters { cb: std::mem::size_of::<Counters>() as u32, ..Default::default() };
    // SAFETY: struktur PROCESS_MEMORY_COUNTERS_EX berukuran `cb`; handle semu proses sendiri tidak perlu ditutup.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    (ok != 0).then_some(c.private as u64)
}
#[cfg(not(windows))]
pub fn own_private_bytes() -> Option<u64> {
    None
}

/// Format byte ringkas: `512 MB`, `1.4 GB`.
pub fn fmt_bytes(b: u64) -> String {
    let mb = b as f64 / (1024. * 1024.);
    if mb >= 1024. {
        format!("{:.1} GB", mb / 1024.)
    } else {
        format!("{:.0} MB", mb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klasifikasi_proses() {
        assert_eq!(classify("msedgewebview2.exe", false), Kind::Browser);
        assert_eq!(classify("opencode.exe", false), Kind::Engine);
        assert_eq!(classify("node.exe", false), Kind::Agent);
        assert_eq!(classify("pwsh.exe", false), Kind::Terminal);
        assert_eq!(classify("zandor-gpui.exe", true), Kind::App);
        assert_eq!(classify("foo.exe", false), Kind::Other);
        assert_eq!(classify("agy.exe", false), Kind::Agent);
    }

    #[test]
    fn turunan_agent_ikut_jenis_induk() {
        // figcraft & server MCP Zandor di bawah agy dihitung sebagai Agent ACP, bukan "Lainnya".
        assert_eq!(classify_in_tree("figcraft-cli.exe", false, Some(Kind::Agent)), Kind::Agent);
        assert_eq!(classify_in_tree("zandor-gpui.exe", false, Some(Kind::Agent)), Kind::Agent);
        assert_eq!(classify_in_tree("conhost.exe", false, Some(Kind::Engine)), Kind::Engine);
        // Shell yang dijalankan agent tetap Terminal; anak langsung aplikasi tidak mewarisi "Aplikasi".
        assert_eq!(classify_in_tree("cmd.exe", false, Some(Kind::Agent)), Kind::Terminal);
        assert_eq!(classify_in_tree("conhost.exe", false, Some(Kind::App)), Kind::Terminal);
        assert_eq!(classify_in_tree("foo.exe", false, Some(Kind::App)), Kind::Other);
        // Server di Terminal/job bukan agent ACP.
        assert_eq!(classify_in_tree("python.exe", false, Some(Kind::Terminal)), Kind::Terminal);
        assert_eq!(classify_in_tree("node.exe", false, Some(Kind::Terminal)), Kind::Terminal);
        assert_eq!(classify_in_tree("node.exe", false, Some(Kind::App)), Kind::Agent);
    }

    #[test]
    fn format_byte() {
        assert_eq!(fmt_bytes(512 * 1024 * 1024), "512 MB");
        assert_eq!(fmt_bytes(1536 * 1024 * 1024), "1.5 GB");
    }
}
