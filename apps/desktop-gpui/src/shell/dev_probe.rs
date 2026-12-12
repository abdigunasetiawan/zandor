//! Kait uji khusus build debug (bukan fitur): mengendalikan Zandor Dev lewat kanal kontrol berkas (ADR-077) tanpa
//! mouse/keyboard, untuk menguji alur seperti Arena dan memotret jendela. Hanya aktif bila build debug **dan**
//! `ZANDOR_DEV_PROBE=1`; build rilis tidak pernah menjalankan cabang ini.
use super::agent_control::{finish, ControlRequest, Outcome};
use crate::core::arena::{ArenaOutcome, ArenaStore, NewParticipant};
use crate::core::engine::ModelRef;
use gpui::{App, AppContext, Window};
use serde_json::{json, Value};

pub fn enabled() -> bool {
    cfg!(debug_assertions) && std::env::var("ZANDOR_DEV_PROBE").as_deref() == Ok("1")
}

fn s(a: &serde_json::Map<String, Value>, k: &str) -> String {
    a.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn done(v: Result<Value, String>) -> Option<Outcome> {
    Some(Outcome::Done(v))
}

/// `None` = bukan aksi probe (lanjut ke penanganan biasa).
pub fn execute(req: &ControlRequest, window: &mut Window, cx: &mut App, run: &mut dyn FnMut(&str, &mut Window, &mut App)) -> Option<Outcome> {
    if !enabled() || !req.action.starts_with("dev_") {
        return None;
    }
    let a = &req.args;
    match req.action.as_str() {
        "dev_shot" => {
            let name = s(a, "name");
            let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
            let dir = crate::core::services::app_data_dir().join("devprobe");
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join(format!("{}.png", if name.is_empty() { "shot" } else { &name }));
            done(super::screens_page::capture_window_png(window, &path).map(|_| json!(path.to_string_lossy())))
        }
        "dev_command" => {
            let id = s(a, "id");
            run(&id, window, cx);
            done(Ok(json!("ok")))
        }
        "dev_add_project" => {
            let path = s(a, "path");
            let ps = crate::core::projects::ProjectStore::global(cx);
            done(ps.update(cx, |p, cx| p.add_project(&path, cx)).map(|p| json!({ "id": p.id, "name": p.name })))
        }
        "dev_select" => {
            let key = Some(s(a, "project")).filter(|x| !x.is_empty());
            let sid = Some(s(a, "session")).filter(|x| !x.is_empty());
            crate::core::projects::ProjectStore::global(cx).update(cx, |p, cx| p.select(key, sid, cx));
            done(Ok(json!("ok")))
        }
        "dev_models" => {
            let api = crate::core::projects::ProjectStore::global(cx).read(cx).api();
            let req = req.clone();
            let task = cx.background_spawn(async move {
                let mut list = api.and_then(|a| a.list_models().ok()).unwrap_or_default();
                list.extend(crate::core::acp::host().models());
                list.iter().map(|m| json!({ "p": m.provider_id, "m": m.model_id, "name": m.name, "pn": m.provider_name })).collect::<Vec<_>>()
            });
            cx.spawn(async move |cx| {
                let list = task.await;
                cx.update(|cx| finish(&req, Ok(Value::Array(list)), cx));
            })
            .detach();
            Some(Outcome::Deferred)
        }
        "dev_arena_create" => {
            let parts: Vec<NewParticipant> = a
                .get("models")
                .and_then(Value::as_array)
                .map(|v| {
                    v.iter()
                        .filter_map(|m| {
                            let spec = m.as_str()?;
                            let (p, id) = spec.split_once('/')?;
                            Some(NewParticipant { model: ModelRef { provider_id: p.into(), model_id: id.into() }, variant: None, name: id.into(), provider_name: p.into() })
                        })
                        .collect()
                })
                .unwrap_or_default();
            let budget = a.get("budget").and_then(Value::as_f64);
            let task = ArenaStore::global(cx).update(cx, |st, cx| st.create(s(a, "project"), s(a, "title"), parts, s(a, "check"), budget, cx));
            let req = req.clone();
            cx.spawn(async move |cx| {
                let res = task.await.map(|id| json!(id));
                cx.update(|cx| finish(&req, res, cx));
            })
            .detach();
            Some(Outcome::Deferred)
        }
        "dev_arena_send" => {
            let (arena, text, pid) = (s(a, "arena"), s(a, "text"), s(a, "participant"));
            let st = ArenaStore::global(cx);
            if !pid.is_empty() {
                return done(st.update(cx, |st, cx| st.send_one(&arena, &pid, text, vec![], None, cx)).map(|_| json!("ok")));
            }
            let task = st.update(cx, |st, cx| st.broadcast(&arena, text, vec![], None, cx));
            let req = req.clone();
            cx.spawn(async move |cx| {
                let errs = task.await;
                cx.update(|cx| finish(&req, Ok(json!({ "errors": errs })), cx));
            })
            .detach();
            Some(Outcome::Deferred)
        }
        "dev_arena_status" => {
            let st = ArenaStore::global(cx);
            let arenas = st.read(cx).arenas().to_vec();
            let out: Vec<Value> = arenas
                .iter()
                .map(|ar| {
                    let rank: Vec<Value> = st
                        .read(cx)
                        .ranking(&ar.id, cx)
                        .iter()
                        .map(|r| json!({ "p": r.participant_id, "name": r.name, "status": format!("{:?}", r.status), "check": r.check_ok, "green": r.green_secs, "work": r.work_secs, "turns": r.turns, "cost": r.cost, "assisted": r.assisted }))
                        .collect();
                    json!({ "arena": ar, "ranking": rank })
                })
                .collect();
            done(Ok(Value::Array(out)))
        }
        "dev_arena_finish" => {
            let outcome = match s(a, "action").as_str() {
                "merge" => ArenaOutcome::Merged { participant: s(a, "winner") },
                "discard" => ArenaOutcome::Discarded,
                _ => ArenaOutcome::Kept,
            };
            let task = ArenaStore::global(cx).update(cx, |st, cx| st.finish(&s(a, "arena"), outcome, cx));
            let req = req.clone();
            cx.spawn(async move |cx| {
                let res = task.await.map(|m| json!(m));
                cx.update(|cx| finish(&req, res, cx));
            })
            .detach();
            Some(Outcome::Deferred)
        }
        "dev_arena_ui" => {
            let Some(v) = cx.try_global::<super::arena_view::DevArenaView>().and_then(|v| v.0.upgrade()) else {
                return done(Err("tampilan Arena belum dibuka".into()));
            };
            done(v.update(cx, |v, cx| v.dev_op(&s(a, "op"), &s(a, "a1"), &s(a, "a2"), cx)).map(|_| json!("ok")))
        }
        "dev_reply" => {
            // Jawab satu izin peserta (padanan tombol Izinkan/Tolak di sel).
            let sid = s(a, "session");
            let chat = crate::core::chat_store::ChatStore::global(cx);
            let rid = chat.read(cx).sessions.get(&sid).and_then(|st| st.permissions.first().map(|r| r.id.clone()));
            let Some(rid) = rid else { return done(Err("tidak ada izin menunggu".into())) };
            let reply = if s(a, "allow") == "1" { crate::core::types::PermissionReply::Once } else { crate::core::types::PermissionReply::Reject };
            chat.update(cx, |c, cx| c.reply_permission(&sid, &rid, reply, cx));
            done(Ok(json!("ok")))
        }
        "dev_size" => {
            let w = a.get("w").and_then(Value::as_f64).unwrap_or(1280.);
            let h = a.get("h").and_then(Value::as_f64).unwrap_or(800.);
            window.resize(gpui::size(gpui::px(w as f32), gpui::px(h as f32)));
            done(Ok(json!("ok")))
        }
        "dev_theme" => {
            let st = crate::core::settings::SettingsStore::global(cx);
            done(st.update(cx, |s2, cx| s2.set("theme", json!(s(a, "theme")), cx)).map(|_| json!("ok")))
        }
        "dev_dialog_picker" => {
            let Some(d) = cx.try_global::<super::arena_dialog::DevArenaDialog>().and_then(|v| v.0.upgrade()) else {
                return done(Err("dialog Arena belum dibuka".into()));
            };
            let ix = a.get("slot").and_then(Value::as_u64).unwrap_or(1) as usize;
            let (engine, acp) = d.update(cx, |d, cx| d.dev_open_picker(ix, window, cx));
            done(Ok(json!({ "engine": engine, "acp": acp })))
        }
        "dev_arena_cleanup" => {
            let task = ArenaStore::global(cx).update(cx, |st, cx| st.retry_cleanup(&s(a, "arena"), cx));
            let req = req.clone();
            cx.spawn(async move |cx| {
                let res = task.await.map(|_| json!("ok"));
                cx.update(|cx| finish(&req, res, cx));
            })
            .detach();
            Some(Outcome::Deferred)
        }
        "dev_terminal" => {
            let cmd = Some(s(a, "cmd")).filter(|c| !c.is_empty());
            done(if super::terminal_panel::dev_spawn(cmd, cx) { Ok(json!("ok")) } else { Err("panel Terminal belum dibuka".into()) })
        }
        "dev_browser_tab" => {
            done(if super::browser::dev_open_tab(s(a, "url"), cx) { Ok(json!("ok")) } else { Err("panel Browser belum dibuka".into()) })
        }
        "dev_allow_domain" => {
            super::browser_agent::dev_allow_session(&s(a, "host"));
            done(Ok(json!("ok")))
        }
        "dev_job" => {
            static JOBS: std::sync::OnceLock<crate::core::acp::jobs_rt::Jobs> = std::sync::OnceLock::new();
            let jobs = JOBS.get_or_init(|| crate::core::acp::jobs_rt::Jobs::new(crate::core::services::app_data_dir().join("jobs")));
            let cwd = std::env::temp_dir();
            let m = jobs.start(&s(a, "cmd"), Some(&s(a, "name")), &cwd, "", &cwd.to_string_lossy());
            done(Ok(json!(m.id)))
        }
        "dev_pressure" => {
            use crate::core::memguard::{force, Pressure};
            force(match s(a, "level").as_str() {
                "normal" => Some(Pressure::Normal),
                "elevated" => Some(Pressure::Elevated),
                "severe" => Some(Pressure::Severe),
                _ => None,
            });
            done(Ok(json!("ok")))
        }
        "dev_mem" => done(Ok(crate::core::stress::snapshot_json(cx))),
        _ => done(Err(format!("aksi probe tidak dikenal: {}", req.action))),
    }
}
