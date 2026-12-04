//! Uji ujung-ke-ujung klien engine v2 terhadap binari opencode asli + server model tiruan (OpenAI streaming).
//! Tidak jalan di `cargo test` biasa. Jalankan manual:
//!
//! ```text
//! python -I scripts/e2e/mockllm.py 47900 <folder-log>/mock.log   # server model tiruan
//! set ZANDOR_E2E_OPENCODE=<path opencode.exe>
//! set ZANDOR_E2E_MOCK=47900
//! set ZANDOR_E2E_EXE=<path zandor-gpui.exe>             # opsional: aktifkan server MCP Zandor (todo, memori, ...)
//! cargo test --offline e2e_engine_v2 -- --ignored --nocapture
//! ```
use super::engine::*;
use super::types::*;
use serde_json::json;
use std::io::BufRead;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Kill(std::process::Child);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

#[test]
#[ignore]
fn e2e_engine_v2() {
    let (Ok(bin), Ok(port)) = (std::env::var("ZANDOR_E2E_OPENCODE"), std::env::var("ZANDOR_E2E_MOCK")) else {
        eprintln!("lewati: ZANDOR_E2E_OPENCODE/ZANDOR_E2E_MOCK belum diisi");
        return;
    };
    let root = std::env::temp_dir().join(format!("zandor-e2e-v2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let work = root.join("work");
    std::fs::create_dir_all(&work).unwrap();
    if std::env::var("ZANDOR_E2E_GIT").is_ok() {
        let _ = std::process::Command::new("git").args(["init", "-q"]).current_dir(&work).status();
    }
    // Data aplikasi Zandor (konteks, rekaman system prompt) ke folder uji, bukan %APPDATA%.
    unsafe { std::env::set_var("APPDATA", root.join("appdata")) };
    let mut cfg = json!({
        "autoupdate": false,
        "permission": { "edit": "ask", "bash": "ask", "webfetch": "ask", "external_directory": "ask" },
        "provider": { "mock": { "npm": "@ai-sdk/openai-compatible", "name": "Mock", "options": { "baseURL": format!("http://127.0.0.1:{port}/v1"), "apiKey": "x" },
            "models": { "m": { "name": "Model Tiruan", "tool_call": true, "reasoning": true } } } },
    });
    if let Ok(exe) = std::env::var("ZANDOR_E2E_EXE") {
        cfg["mcp"] = json!({ "zandor": { "type": "local", "command": [exe, "--zandor-mcp", "--data", root.join("appdata").to_string_lossy(), "--dir", "."], "enabled": true, "codemode": false } });
    }
    let mut cmd = std::process::Command::new(&bin);
    cmd.args(["serve", "--hostname", "127.0.0.1", "--port", "0"])
        .current_dir(&root)
        .env("OPENCODE_SERVER_PASSWORD", "uji123")
        .env("OPENCODE_CONFIG_CONTENT", cfg.to_string())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .stdin(std::process::Stdio::null());
    for k in ["DATA", "CONFIG", "CACHE", "STATE"] {
        cmd.env(format!("XDG_{k}_HOME"), root.join(k.to_lowercase()));
    }
    let mut child = Kill(cmd.spawn().expect("jalankan opencode"));
    let mut out = std::io::BufReader::new(child.0.stdout.take().unwrap());
    let mut url = String::new();
    let mut line = String::new();
    while url.is_empty() {
        line.clear();
        assert!(out.read_line(&mut line).unwrap() > 0, "engine berhenti sebelum siap");
        if let Some(i) = line.find("listening on ") {
            url = line[i + 13..].trim().to_string();
        }
    }
    std::thread::spawn(move || for _ in out.lines() {});
    let api = EngineApi::new(ConnectionInfo { url, username: "opencode".into(), password: "uji123".into() });
    let dir = work.to_string_lossy().into_owned();

    let version = api.health().unwrap();
    eprintln!("engine {version}");
    let models = api.list_models().unwrap();
    assert!(models.iter().any(|m| m.provider_id == "mock" && m.model_id == "m"), "model tiruan tidak ada: {:?}", models.iter().map(|m| format!("{}/{}", m.provider_id, m.model_id)).collect::<Vec<_>>());

    let events: Arc<Mutex<Vec<EngineEvent>>> = Default::default();
    let ev2 = events.clone();
    let stop = api.subscribe(&dir, move |e| ev2.lock().unwrap().push(e), |_| {});
    std::thread::sleep(Duration::from_millis(800));

    let s = api.create_session(&dir, Some("uji e2e")).unwrap();
    assert_eq!(super::projects::path_key(&s.directory), super::projects::path_key(&dir));
    assert!(api.list_sessions(&dir).unwrap().iter().any(|x| x.id == s.id));
    let model = ModelRef { provider_id: "mock".into(), model_id: "m".into() };
    api.send_prompt_with(&dir, &s.id, "Langkah: jalankan `echo halo-zandor` lalu jawab selesai.", Some(&model), None, &[], &["catatan sintetis uji".into()]).unwrap();

    let t0 = Instant::now();
    let mut replied = std::collections::HashSet::new();
    let mut done = false;
    while t0.elapsed() < Duration::from_secs(90) {
        std::thread::sleep(Duration::from_millis(700));
        for p in api.list_permissions(&dir).unwrap() {
            if replied.insert(p.id.clone()) {
                eprintln!("izin {} {:?}", p.permission, p.patterns);
                api.reply_permission(&dir, &p.id, PermissionReply::Once).unwrap();
            }
        }
        let msgs = api.list_messages(&dir, &s.id).unwrap();
        let finished = msgs.iter().any(|m| m.info.role == Role::Assistant && m.info.finish.as_deref() == Some("stop"));
        if finished && api.session_status(&dir, &s.id).unwrap() == SessionRunStatus::Idle {
            done = true;
            break;
        }
    }
    assert!(done, "giliran tidak selesai");
    let msgs = api.list_messages(&dir, &s.id).unwrap();
    for m in &msgs {
        eprintln!("{:?} {} parts={:?}", m.info.role, m.info.id, m.parts.iter().map(|p| match &p.kind {
            PartKind::Tool { tool, state, .. } => format!("tool:{tool}:{:?}:{}", state.status, state.error.clone().unwrap_or_default().chars().take(200).collect::<String>()),
            PartKind::Text { text, .. } => format!("text:{}", text.chars().take(30).collect::<String>()),
            k => format!("{k:?}").chars().take(20).collect(),
        }).collect::<Vec<_>>());
    }
    let user = msgs.iter().find(|m| m.info.role == Role::User).expect("pesan pengguna");
    assert!(matches!(&user.parts[0].kind, PartKind::Text { text, .. } if text.contains("halo-zandor")));
    let bash = msgs.iter().flat_map(|m| &m.parts).find_map(|p| match &p.kind {
        PartKind::Tool { tool, state, .. } if tool == "bash" => Some(state.clone()),
        _ => None,
    });
    let bash = bash.expect("tool bash");
    assert_eq!(bash.status, ToolStatus::Completed);
    assert!(bash.output.unwrap_or_default().contains("halo-zandor"));
    assert!(!replied.is_empty(), "izin bash harus ditanyakan");

    // Event v1 hasil terjemahan.
    std::thread::sleep(Duration::from_millis(500));
    let evs = events.lock().unwrap().clone();
    let names: std::collections::BTreeSet<&str> = evs.iter().map(EngineEvent::name).collect();
    eprintln!("event: {names:?}");
    for n in ["MessageUpdated", "PartUpdated", "PermissionAsked", "PermissionReplied", "SessionStatus"] {
        assert!(names.contains(n), "event {n} tidak ada");
    }
    // Part dari event harus sama id-nya dengan part dari daftar pesan (tidak dobel setelah sinkron ulang).
    let listed: std::collections::HashSet<String> = msgs.iter().flat_map(|m| m.parts.iter().map(|p| p.id.clone())).collect();
    for e in &evs {
        if let EngineEvent::PartUpdated(p) = e
            && p.session_id == s.id
        {
            assert!(listed.contains(&p.id), "part event {} tidak ada di daftar pesan", p.id);
        }
    }
    // Konteks Zandor terpasang sebagai instruksi sesi + direkam untuk panel Trajectory.
    let trace = root.join("appdata").join("ZandorDev").join(super::system_prompts::DIR_NAME).join(format!("{}.jsonl", s.id));
    let trace_any = std::fs::read_dir(root.join("appdata")).ok().map(|d| d.count()).unwrap_or(0);
    eprintln!("trace {} ada={} (isi appdata: {trace_any})", trace.display(), trace.exists());

    if std::env::var("ZANDOR_E2E_EXE").is_ok() {
        let todos = api.list_todos(&dir, &s.id).unwrap();
        eprintln!("todo: {todos:?}");
        assert!(!todos.is_empty(), "todo dari zandor_todowrite");
    }

    // Judul, sesi tunggal, diff, berkas, perintah.
    api.rename_session(&dir, &s.id, "Judul baru").unwrap();
    assert_eq!(api.get_session(&dir, &s.id).unwrap().title, "Judul baru");
    let all = api.session_diff(&dir, &s.id).unwrap();
    let turn = api.session_diff_for(&dir, &s.id, Some(&user.info.id)).unwrap();
    eprintln!("diff sesi: {:?}\ndiff giliran: {:?}", all.iter().map(|d| (&d.file, d.additions, d.deletions, &d.status)).collect::<Vec<_>>(), turn.iter().map(|d| (&d.file, d.additions)).collect::<Vec<_>>());
    // Diff berasal dari snapshot git engine: hanya ada di folder git (sama seperti v1).
    if std::env::var("ZANDOR_E2E_GIT").is_ok() {
        assert!(turn.iter().any(|d| d.file.ends_with("catatan.txt")), "diff giliran memuat berkas yang ditulis");
        assert!(all.iter().any(|d| d.file.ends_with("catatan.txt")), "diff seluruh sesi memuat berkas yang ditulis");
    }
    std::fs::write(work.join("contoh.txt"), "x").unwrap();
    assert!(api.list_files(&dir, "").unwrap().iter().any(|f| f.name == "contoh.txt"));
    assert!(api.find_files(&dir, "contoh", 10).unwrap().iter().any(|f| f.ends_with("contoh.txt")));
    let _ = api.list_commands(&dir).unwrap();

    // Revert / unrevert / fork.
    api.revert(&dir, &s.id, &user.info.id).unwrap();
    assert_eq!(api.get_revert(&dir, &s.id).unwrap().as_deref(), Some(user.info.id.as_str()));
    api.unrevert(&dir, &s.id).unwrap();
    assert_eq!(api.get_revert(&dir, &s.id).unwrap(), None);
    let last_asst = msgs.iter().rev().find(|m| m.info.role == Role::Assistant).unwrap().info.id.clone();
    let f = api.fork(&dir, &s.id, Some(&last_asst)).unwrap();
    assert_ne!(f.id, s.id);

    // Panggilan sekali jalan (judul otomatis dsb).
    let txt = api.complete_once(&dir, "Beri judul", Some(&model)).unwrap();
    assert!(!txt.is_empty());
    // Sesi sementaranya tidak tertinggal/tampil.
    assert!(!api.list_sessions(&dir).unwrap().iter().any(|x| x.title == super::engine::HELPER_SESSION_TITLE));

    // Lampiran berkas sampai ke model (isi berkas teks ikut dalam permintaan).
    let lamp = root.join("lampiran-uji.txt");
    std::fs::write(&lamp, "ISI-LAMPIRAN-7731").unwrap();
    let s2 = api.create_session(&dir, Some("uji lampiran")).unwrap();
    let att = super::attachments::FileAttachment {
        mime: "text/plain".into(),
        url: super::attachments::file_url_from_path(&lamp.to_string_lossy()),
        filename: Some("lampiran-uji.txt".into()),
    };
    api.send_prompt_with(&dir, &s2.id, "Beri judul untuk lampiran ini", Some(&model), None, &[att], &[]).unwrap();
    let t1 = Instant::now();
    while t1.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(500));
        let done = api.list_messages(&dir, &s2.id).unwrap().iter().any(|m| m.info.role == Role::Assistant && m.info.finish.as_deref() == Some("stop"));
        if done && api.session_status(&dir, &s2.id).unwrap() == SessionRunStatus::Idle {
            break;
        }
    }
    // Isi permintaan yang diterima model tiruan (lihat scripts/e2e/mockllm.py: `<log>.bodyN.json`).
    if let Ok(log) = std::env::var("ZANDOR_E2E_MOCKLOG") {
        let log = std::path::PathBuf::from(log);
        let base = log.file_name().unwrap().to_string_lossy().into_owned() + ".body";
        let bodies: String = std::fs::read_dir(log.parent().unwrap())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with(&base))
            .map(|e| std::fs::read_to_string(e.path()).unwrap_or_default())
            .collect();
        assert!(bodies.contains("catatan sintetis uji"), "teks sintetis (memori/skill) tidak sampai ke model");
        assert!(bodies.contains("ISI-LAMPIRAN-7731"), "isi lampiran tidak sampai ke model");
    }

    // Terminal PTY tanpa rahasia engine.
    let pty = api.pty_create(&dir, "cmd.exe", &[], Some("uji")).unwrap();
    assert!(api.pty_list(&dir).unwrap().iter().any(|p| p.id == pty.id));
    assert!(api.pty_connect_url(&dir, &pty.id, 0).unwrap().starts_with("ws://"));
    api.pty_remove(&dir, &pty.id).unwrap();

    // Hapus pesan (revert+commit) lalu hapus sesi.
    let before = api.list_messages(&dir, &f.id).unwrap().len();
    if let Some(m) = api.list_messages(&dir, &f.id).unwrap().last() {
        api.delete_message(&dir, &f.id, &m.info.id).unwrap();
        assert!(api.list_messages(&dir, &f.id).unwrap().len() < before);
        // UI harus ikut membuang pesan itu dan sesudahnya (revert.committed → MessagesTruncated dari pesan itu).
        let want = EngineEvent::MessagesTruncated { session_id: f.id.clone(), from: m.info.id.clone() };
        let mut seen = false;
        for _ in 0..30 {
            if events.lock().unwrap().contains(&want) {
                seen = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let got: Vec<_> = events.lock().unwrap().iter().filter(|e| e.name() == "MessagesTruncated").cloned().collect();
        assert!(seen, "event pemotongan pesan: {got:?}");
    }
    api.delete_session(&dir, &f.id).unwrap();
    api.delete_session(&dir, &s.id).unwrap();
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let _ = api.dispose_instance(&dir);
}
