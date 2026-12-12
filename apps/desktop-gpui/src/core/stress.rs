//! Uji beban memori otomatis (khusus build debug). `ZANDOR_STRESS=sessions` membuka sesi satu per satu seperti
//! pengguna mengklik daftar di Sidebar, lalu mencatat RAM tiap langkah ke `ZANDOR_STRESS_LOG` (TSV).
//!
//! Variabel: `ZANDOR_STRESS_N` (jumlah sesi, bawaan 40), `ZANDOR_STRESS_STEP_MS` (jeda per sesi, bawaan 1500),
//! `ZANDOR_STRESS_ROUNDS` (putaran, bawaan 2: putaran kedua memeriksa apakah RAM tetap atau terus naik).
//! Tidak pernah aktif di build rilis.
use gpui::App;
use std::io::Write;
use std::time::Duration;

pub fn init(cx: &mut App) {
    if !cfg!(debug_assertions) || std::env::var("ZANDOR_STRESS").as_deref() != Ok("sessions") {
        return;
    }
    let env = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (n, step, rounds) = (env("ZANDOR_STRESS_N", 40) as usize, env("ZANDOR_STRESS_STEP_MS", 1500), env("ZANDOR_STRESS_ROUNDS", 2));
    let path = std::env::var("ZANDOR_STRESS_LOG").unwrap_or_else(|_| "zandor-stress.tsv".into());
    cx.spawn(async move |cx| {
        let mut log = std::fs::File::create(&path).ok();
        let mut line = |s: String| {
            if let Some(f) = log.as_mut() {
                let _ = writeln!(f, "{s}");
                let _ = f.flush();
            }
        };
        line("t_s\tlangkah\tsesi\tprivat_mb\tws_mb\tpohon_mb\tengine_mb\tproses\tsesi_termuat\tpesan".into());
        let t0 = std::time::Instant::now();
        let bg = cx.background_executor().clone();
        let wait = |ms: u64| bg.timer(Duration::from_millis(ms));
        wait(15_000).await;
        let Some(store) = cx.update(|cx| super::projects::ProjectStore::try_global(cx)) else { return };
        store.update(cx, |s, cx| s.refresh_all(cx));
        wait(10_000).await;
        let list: Vec<(String, String)> = store
            .read_with(cx, |s, _| {
                let mut v: Vec<(String, String, f64)> = s.sessions.iter().flat_map(|(k, g)| g.items.iter().map(move |i| (k.clone(), i.id.clone(), i.updated))).collect();
                v.sort_by(|a, b| b.2.total_cmp(&a.2));
                v.into_iter().take(n).map(|(k, id, _)| (k, id)).collect()
            });
        let sample = |cx: &mut gpui::AsyncApp, label: &str, sid: &str| -> String {
            let (loaded, msgs) = cx
                .update(|cx| {
                    let c = super::chat_store::ChatStore::global(cx);
                    let c = c.read(cx);
                    (c.sessions.values().filter(|s| s.loaded).count(), c.sessions.values().map(|s| s.messages.len()).sum::<usize>())
                });
            let (priv_mb, ws_mb) = own_memory();
            let snap = super::sysmon::snapshot().unwrap_or_default();
            let tree = snap.tree.mem >> 20;
            let engine: u64 = snap.procs.iter().filter(|p| p.kind == super::sysmon::Kind::Engine).map(|p| p.mem).sum::<u64>() >> 20;
            let procs = snap.procs.len();
            let api = cx.update(|cx| super::projects::ProjectStore::try_global(cx).and_then(|p| p.read(cx).api()));
            let locs = api.and_then(|a| a.loaded_locations(None)).map(|l| l.iter().map(|d| d.rsplit(['\\', '/']).next().unwrap_or(d).to_string()).collect::<Vec<_>>().join(",")).unwrap_or_default();
            format!("{:.0}\t{label}\t{sid}\t{priv_mb}\t{ws_mb}\t{tree}\t{engine}\t{procs}\t{loaded}\t{msgs}\t{locs}", t0.elapsed().as_secs_f64())
        };
        line(sample(cx, "awal", "-"));
        for r in 0..rounds {
            for (i, (key, sid)) in list.iter().enumerate() {
                store.update(cx, |s, cx| s.select(Some(key.clone()), Some(sid.clone()), cx));
                wait(step).await;
                line(sample(cx, &format!("r{r}-{i}"), sid));
            }
        }
        for k in 0..6 {
            wait(10_000).await;
            line(sample(cx, &format!("diam-{k}"), "-"));
        }
        line("selesai".into());
    })
    .detach();
}

/// Ringkasan memori untuk kait uji `dev_mem` (build debug): MB per jenis proses + isi cache utama.
pub fn snapshot_json(cx: &App) -> serde_json::Value {
    use super::sysmon::Kind;
    let (loaded, msgs) = super::chat_store::ChatStore::try_global(cx)
        .map(|c| {
            let c = c.read(cx);
            (c.sessions.values().filter(|s| s.loaded).count(), c.sessions.values().map(|s| s.messages.len()).sum::<usize>())
        })
        .unwrap_or_default();
    let (priv_mb, ws_mb) = own_memory();
    let snap = super::sysmon::snapshot().unwrap_or_default();
    let kind = |k: Kind| (snap.procs.iter().filter(|p| p.kind == k).map(|p| p.mem).sum::<u64>() >> 20, snap.procs.iter().filter(|p| p.kind == k).count());
    let (tabs, views) = crate::shell::browser::dev_counts(cx).unwrap_or_default();
    serde_json::json!({
        "private_mb": priv_mb, "ws_mb": ws_mb, "tree_mb": snap.tree.mem >> 20, "procs": snap.procs.len(),
        "system_pct": if snap.mem_total > 0 { snap.system.mem * 100 / snap.mem_total } else { 0 },
        "engine": kind(Kind::Engine), "browser": kind(Kind::Browser), "agent": kind(Kind::Agent),
        "terminal": kind(Kind::Terminal), "other": kind(Kind::Other),
        "sessions_loaded": loaded, "messages": msgs,
        "terminals": crate::shell::terminal_panel::list_terminals(cx).len(),
        "browser_tabs": tabs, "browser_views": views,
        "pressure": super::memguard::level() as u8,
    })
}

/// (private bytes, working set) proses ini dalam MB.
fn own_memory() -> (u64, u64) {
    let private = super::sysmon::own_private_bytes().unwrap_or(0) >> 20;
    let Ok(pid) = sysinfo::get_current_pid() else { return (private, 0) };
    let mut sys = sysinfo::System::new();
    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::Some(&[pid]), sysinfo::ProcessRefreshKind::new().with_memory());
    (private, sys.process(pid).map(|p| p.memory() >> 20).unwrap_or(0))
}
