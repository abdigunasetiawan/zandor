//! Panel 4 — Jobs (ADR-072): port JobsPanel.tsx. Background job yang dijalankan agent (dev server, watcher): cakupan
//! sesi ini / semua, status (+ kode keluar), perintah, port (buka di Browser Zandor), log yang diperbarui saat berjalan,
//! serta Stop / Jalankan ulang / Hapus. Data dibaca dari berkas plugin engine (jobs.rs bersama), dipoll tiap 1,5 detik.
use crate::core::projects::ProjectStore;
use crate::core::services::app_data_dir;
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{card, icon, icon_button, select, status_dot, ControlSize, IconSize, StatusKind, SurfaceKind, TypeExt};
use gpui::{div, prelude::*, AnyElement, Context, IntoElement, ScrollHandle, SharedString, Window};
use serde_json::Value;
use std::path::PathBuf;
use std::time::Duration;

const POLL: Duration = Duration::from_millis(1500);

fn jobs_dir() -> PathBuf {
    app_data_dir().join("jobs")
}

fn is_live(s: &str) -> bool {
    s == "running" || s == "starting"
}

/// Job yatim: proses engine/server MCP pemiliknya sudah mati (mis. Zandor ditutup paksa), sehingga berkas kontrol
/// tidak akan pernah diproses. Aksinya dikerjakan langsung oleh UI.
fn is_orphan(j: &Value) -> bool {
    // Job yang dijalankan ulang oleh UI dimiliki proses Zandor sendiri: dikelola langsung juga, bukan lewat berkas kontrol.
    j["owner"].as_u64().is_none_or(|o| o as u32 == std::process::id() || !crate::core::acp::host::pid_alive(o as u32))
}

/// Jalankan ulang job yatim dari UI: perintah yang sama di cwd yang sama, log ditambahkan ke berkas log job,
/// pemilik = proses Zandor (ikut dihentikan saat Zandor keluar). Status akhir ditulis saat proses selesai.
fn restart_orphan(dir: &std::path::Path, id: &str) -> Result<(), String> {
    use std::io::Write;
    if !crate::jobs::valid_id(id) {
        return Err("id job tidak valid".into());
    }
    let _ = stop_orphan(dir, id);
    let file = dir.join(format!("{id}.json"));
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let command = m["command"].as_str().unwrap_or("").to_string();
    let cwd = m["cwd"].as_str().unwrap_or("").to_string();
    if command.is_empty() {
        return Err("perintah job kosong".into());
    }
    let log_path = dir.join(format!("{id}.log"));
    let mut log = std::fs::OpenOptions::new().create(true).append(true).open(&log_path).map_err(|e| e.to_string())?;
    let restarts = m["restarts"].as_u64().unwrap_or(0) + 1;
    let _ = writeln!(log, "
[zandor] dijalankan ulang dari panel ({restarts})");
    let mut cmd = if cfg!(windows) {
        let mut c = std::process::Command::new(std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".into()));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000).raw_arg(format!("/d /s /c \"{command}\""));
        }
        c
    } else {
        let mut c = std::process::Command::new("/bin/sh");
        c.args(["-c", &command]);
        c
    };
    if !cwd.is_empty() {
        cmd.current_dir(&cwd);
    }
    let err = log.try_clone().map_err(|e| e.to_string())?;
    let mut child = cmd.stdin(std::process::Stdio::null()).stdout(log).stderr(err).spawn().map_err(|e| e.to_string())?;
    m["pid"] = child.id().into();
    m["owner"] = std::process::id().into();
    m["status"] = "running".into();
    m["exitCode"] = Value::Null;
    m["endedAt"] = Value::Null;
    m["restarts"] = restarts.into();
    std::fs::write(&file, m.to_string()).map_err(|e| e.to_string())?;
    let (file, pid) = (file.clone(), child.id());
    std::thread::spawn(move || {
        let code = child.wait().ok().and_then(|s| s.code());
        // Jangan menimpa status bila job sudah dijalankan ulang lagi (pid lain) atau dihentikan manual.
        let Ok(text) = std::fs::read_to_string(&file) else { return };
        let Ok(mut m) = serde_json::from_str::<Value>(&text) else { return };
        if m["pid"].as_u64() != Some(pid as u64) || m["status"] != "running" {
            return;
        }
        m["status"] = if code == Some(0) { "exited" } else { "failed" }.into();
        m["exitCode"] = code.map(Value::from).unwrap_or(Value::Null);
        m["endedAt"] = now_ms().into();
        let _ = std::fs::write(&file, m.to_string());
    });
    Ok(())
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Hentikan pohon proses job yatim lalu tandai berkas metanya `stopped`.
fn stop_orphan(dir: &std::path::Path, id: &str) -> Result<(), String> {
    if !crate::jobs::valid_id(id) {
        return Err("id job tidak valid".into());
    }
    let file = dir.join(format!("{id}.json"));
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    if let Some(pid) = m["pid"].as_u64().map(|p| p as u32).filter(|&p| crate::core::acp::host::pid_alive(p)) {
        crate::core::acp::jobs_rt::kill_tree(pid);
    }
    m["status"] = "stopped".into();
    if m["endedAt"].is_null() {
        m["endedAt"] = now_ms().into();
    }
    std::fs::write(&file, m.to_string()).map_err(|e| e.to_string())
}

/// Dipanggil saat Zandor keluar: matikan semua job yang masih berjalan agar server/watcher tidak tertinggal
/// sebagai proses yatim setelah aplikasi ditutup.
pub fn stop_all_running() {
    let dir = jobs_dir();
    for j in crate::jobs::list(&dir) {
        if is_live(j["status"].as_str().unwrap_or("")) {
            if let Some(id) = j["id"].as_str() {
                let _ = stop_orphan(&dir, id);
            }
        }
    }
}

/// `path` sama dengan atau berada di dalam folder `root` (tanpa peka huruf besar dan pemisah `/` vs `\`).
pub fn path_under(path: &str, root: &str) -> bool {
    let norm = |p: &str| p.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    let (p, r) = (norm(path), norm(root));
    !r.is_empty() && (p == r || p.starts_with(&format!("{r}\\")))
}

/// Job hidup yang folder kerjanya di dalam `root` (mis. worktree peserta Arena): `(id, nama, port)`.
pub fn running_under(root: &str) -> Vec<(String, String, Vec<u16>)> {
    crate::jobs::list(&jobs_dir())
        .into_iter()
        .filter(|j| is_live(j["status"].as_str().unwrap_or("")) && path_under(j["cwd"].as_str().unwrap_or(""), root))
        .map(|j| {
            let ports = j["ports"].as_array().map(|a| a.iter().filter_map(|p| p.as_u64().map(|p| p as u16)).collect()).unwrap_or_default();
            (j["id"].as_str().unwrap_or("").to_string(), j["name"].as_str().unwrap_or("").to_string(), ports)
        })
        .collect()
}

/// Hentikan semua job hidup di dalam `root`; kembalikan jumlah yang dihentikan.
pub fn stop_under(root: &str) -> usize {
    let dir = jobs_dir();
    let mut n = 0;
    for j in crate::jobs::list(&dir) {
        if !is_live(j["status"].as_str().unwrap_or("")) || !path_under(j["cwd"].as_str().unwrap_or(""), root) {
            continue;
        }
        let Some(id) = j["id"].as_str() else { continue };
        let r = if is_orphan(&j) { stop_orphan(&dir, id) } else { crate::jobs::control(&dir, id, "stop") };
        if r.is_ok() {
            n += 1;
        }
    }
    n
}

/// Job hidup milik sesi `sid` (dijalankan agent sesi itu): `(id, nama/perintah, port)`.
pub fn running_of_session(sid: &str) -> Vec<(String, String, Vec<u16>)> {
    crate::jobs::list(&jobs_dir())
        .into_iter()
        .filter(|j| is_live(j["status"].as_str().unwrap_or("")) && j["sessionID"].as_str() == Some(sid))
        .map(|j| {
            let ports = j["ports"].as_array().map(|a| a.iter().filter_map(|p| p.as_u64().map(|p| p as u16)).collect()).unwrap_or_default();
            let name = j["name"].as_str().filter(|n| !n.is_empty()).or_else(|| j["command"].as_str()).unwrap_or("").to_string();
            (j["id"].as_str().unwrap_or("").to_string(), name, ports)
        })
        .collect()
}

/// Hentikan satu job (yatim langsung, selain itu lewat berkas kontrol pemiliknya).
pub fn stop_job(id: &str) -> Result<(), String> {
    let dir = jobs_dir();
    let j = crate::jobs::list(&dir).into_iter().find(|j| j["id"].as_str() == Some(id)).ok_or_else(|| "job tidak ditemukan".to_string())?;
    if is_orphan(&j) { stop_orphan(&dir, id) } else { crate::jobs::control(&dir, id, "stop") }
}

pub struct JobsPanel {
    jobs: Vec<Value>,
    error: Option<String>,
    scope: SharedString,
    open: Option<String>,
    /// Log job yang dibuka (None = memuat).
    log: Option<String>,
    log_scroll: ScrollHandle,
    /// Daftar pertama sudah dibaca.
    loaded: bool,
    /// Panel sedang tampil (polling hanya saat tampil).
    pub shown: bool,
}

/// Minta tampilkan Browser dan buka URL (port openInZandorBrowser).
pub struct OpenInBrowser(pub String);
impl gpui::EventEmitter<OpenInBrowser> for JobsPanel {}

impl JobsPanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(POLL).await;
            let alive = this
                .update(cx, |s, cx| {
                    if s.shown {
                        s.refresh(cx);
                    }
                })
                .is_ok();
            if !alive {
                break;
            }
        })
        .detach();
        let mut me = Self { jobs: vec![], error: None, scope: "session".into(), open: None, log: None, log_scroll: ScrollHandle::new(), loaded: false, shown: true };
        me.refresh(cx);
        me
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let open = self.open.clone();
        let task = cx.background_spawn(async move {
            let jobs = crate::jobs::list(&jobs_dir());
            let log = open.map(|id| crate::jobs::log(&jobs_dir(), &id, 256 * 1024).unwrap_or_default());
            (jobs, log)
        });
        cx.spawn(async move |this, cx| {
            let (jobs, log) = task.await;
            this.update(cx, |s, cx| {
                let changed = s.jobs != jobs || !s.loaded;
                s.loaded = true;
                s.jobs = jobs;
                s.error = None;
                if let Some(l) = log {
                    if s.log.as_deref() != Some(l.as_str()) {
                        // ikuti ke bawah hanya bila pengguna sudah di dekat dasar
                        let h = &s.log_scroll;
                        let at_bottom = h.max_offset().y - h.offset().y.abs() < gpui::px(24.);
                        s.log = Some(l);
                        if at_bottom {
                            s.log_scroll.scroll_to_bottom();
                        }
                        cx.notify();
                    }
                }
                if changed {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn act(&mut self, id: String, action: &'static str, cx: &mut Context<Self>) {
        let dir = jobs_dir();
        let orphan = self.jobs.iter().find(|j| j["id"].as_str() == Some(id.as_str())).is_some_and(is_orphan);
        let r = match (orphan, action) {
            (true, "stop") => stop_orphan(&dir, &id),
            (true, "remove") => crate::jobs::forget(&dir, &id),
            (true, "restart") => restart_orphan(&dir, &id),
            (true, _) => Err(format!("aksi tidak dikenal: {action}")),
            _ => crate::jobs::control(&dir, &id, action),
        };
        if let Err(e) = r {
            self.error = Some(e);
        }
        if action == "remove" && self.open.as_deref() == Some(id.as_str()) {
            self.open = None;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(400)).await;
            this.update(cx, |s, cx| s.refresh(cx)).ok();
        })
        .detach();
        cx.notify();
    }

    fn toggle(&mut self, id: String, cx: &mut Context<Self>) {
        if self.open.as_deref() == Some(id.as_str()) {
            self.open = None;
        } else {
            self.open = Some(id);
            self.log = None;
            self.refresh(cx);
        }
        cx.notify();
    }
}

fn notice(t: &Theme, text: String, big: bool) -> AnyElement {
    if big {
        super::widgets::tool_notice(t, "server", text)
    } else {
        div().px(t.space(3)).py(t.space(2)).child(super::widgets::tool_notice_inline(t, text)).into_any_element()
    }
}

impl Render for JobsPanel {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let session = ProjectStore::global(cx).read(cx).selection.session_id.clone();
        let shown: Vec<Value> = if self.scope.as_ref() == "session" && session.is_some() {
            self.jobs.iter().filter(|j| j["sessionID"].as_str() == session.as_deref()).cloned().collect()
        } else {
            self.jobs.clone()
        };
        let running = self.jobs.iter().filter(|j| is_live(j["status"].as_str().unwrap_or(""))).count();
        let me = cx.entity().downgrade();
        let bar = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(3))
            .py(t.space(2))
            .border_b_1()
            .border_color(t.colors.border_soft)
            .child(select("jobs-scope", vec![("session".into(), i.t("jobs.scope.session").into()), ("all".into(), i.t("jobs.scope.all").into())], self.scope.clone()).on_change(move |v, _, cx| {
                me.update(cx, |s, cx| {
                    s.scope = v;
                    cx.notify();
                })
                .ok();
            }))
            .child(div().flex_1().small(&t).text_color(t.colors.fg_muted).child(i.tp("jobs.count", &[("count", &shown.len().to_string()), ("running", &running.to_string())])))
            .child(icon_button("jobs-refresh", "refresh", i.t("jobs.refresh")).size(ControlSize::Sm).on_click(cx.listener(|s, _, _, cx| s.refresh(cx))));
        let mut col = div().flex().flex_col().size_full().child(bar);
        if let Some(e) = &self.error {
            col = col.child(notice(&t, i.tp("jobs.error", &[("error", e)]), false));
        }
        if self.scope.as_ref() == "session" && session.is_none() {
            col = col.child(notice(&t, i.t("jobs.noSession"), false));
        }
        if !self.loaded {
            return col.child(notice(&t, i.t("jobs.loading"), false));
        }
        if shown.is_empty() {
            return col.child(notice(&t, i.t("jobs.empty"), true));
        }
        let mut list = div().id("jobs-list").flex().flex_col().flex_1().min_h_0().overflow_y_scroll();
        for j in shown {
            let s = |k: &str| j[k].as_str().unwrap_or("").to_string();
            let (id, name, command, cwd, status) = (s("id"), s("name"), s("command"), s("cwd"), s("status"));
            let live = is_live(&status);
            let st_label = i.t(&format!("jobs.status.{status}"));
            let status_text = match j["exitCode"].as_i64() {
                Some(code) if status != "stopped" => i.tp("jobs.statusCode", &[("status", &st_label), ("code", &code.to_string())]),
                _ => st_label,
            };
            let expanded = self.open.as_deref() == Some(id.as_str());
            let id1 = id.clone();
            let mut actions = div().flex().flex_none().items_center().gap(t.space(1));
            for p in j["ports"].as_array().into_iter().flatten().filter_map(Value::as_u64) {
                actions = actions.child(icon_button(SharedString::from(format!("job-port-{id}-{p}")), "globe", i.tp("jobs.openPort", &[("port", &p.to_string())])).size(ControlSize::Sm).disabled(!live).on_click(cx.listener(move |_, _, _, cx| cx.emit(OpenInBrowser(format!("http://localhost:{p}"))))));
            }
            let (id2, id3) = (id.clone(), id.clone());
            actions = if live {
                actions.child(icon_button(SharedString::from(format!("job-stop-{id}")), "stop", i.t("jobs.stop")).size(ControlSize::Sm).on_click(cx.listener(move |s, _, _, cx| s.act(id2.clone(), "stop", cx))))
            } else {
                actions.child(icon_button(SharedString::from(format!("job-rm-{id}")), "close", i.t("jobs.remove")).size(ControlSize::Sm).on_click(cx.listener(move |s, _, _, cx| s.act(id2.clone(), "remove", cx))))
            };
            {
                actions = actions.child(icon_button(SharedString::from(format!("job-re-{id}")), "refresh", i.t("jobs.restart")).size(ControlSize::Sm).on_click(cx.listener(move |s, _, _, cx| s.act(id3.clone(), "restart", cx))));
            }
            // Latar hover dipasang pada SELURUH baris (termasuk ikon aksi), lembut (alpha), bukan hanya sisi kiri.
            let hover_bg = t.colors.hover.opacity(0.55);
            let head = div()
                .id(SharedString::from(format!("job-row-{id}")))
                .flex()
                .items_center()
                .gap(t.space(1))
                .pr(t.space(1))
                .rounded(t.rem(rem::RADIUS_MD))
                .hover(move |s| s.bg(hover_bg))
                .child(
                    div()
                        .id(SharedString::from(format!("job-{id}")))
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap(t.space(2))
                        .px(t.space(2))
                        .py(t.space(1))
                        .cursor_pointer()
                        .tooltip(crate::ui::tooltip::text_tooltip(command.clone().into()))
                        .on_click(cx.listener(move |s, _, _, cx| s.toggle(id1.clone(), cx)))
                        .child(icon(if expanded { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm).color(t.colors.fg_subtle))
                        .child(status_dot(
                            &t,
                            if live {
                                StatusKind::Working
                            } else {
                                match status.as_str() {
                                    "failed" | "lost" => StatusKind::Danger,
                                    "exited" => StatusKind::Success,
                                    _ => StatusKind::Idle,
                                }
                            },
                            format!("job-st-{id}"),
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w_0()
                                .child(div().truncate().font_weight(gpui::FontWeight::MEDIUM).child(name.clone()))
                                .child(div().flex().gap(t.space(2)).small(&t).text_color(t.colors.fg_muted).child(div().flex_none().child(status_text)).child(div().min_w_0().truncate().code(&t).child(command.clone()))),
                        ),
                )
                .child(actions);
            let mut row = div().flex().flex_col().gap(t.space(1)).px(t.space(2)).py(t.space(1)).border_b_1().border_color(t.colors.border_soft).child(head);
            if expanded {
                let text = match &self.log {
                    None => i.t("jobs.loadingLog"),
                    Some(l) if l.is_empty() => i.t("jobs.noOutput"),
                    Some(l) => l.clone(),
                };
                row = row
                    .child(div().px(t.space(2)).small(&t).text_color(t.colors.fg_muted).truncate().child(cwd))
                    .child(
                        card(&t, SurfaceKind::Inset)
                            .id(SharedString::from(format!("job-log-{id}")))
                            .track_scroll(&self.log_scroll)
                            .max_h(t.rem(18.))
                            .overflow_y_scroll()
                            .p(t.space(2))
                            .mx(t.space(1))
                            .code(&t)
                            .child(text),
                    );
            }
            list = list.child(row);
        }
        col.child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::path_under;

    #[test]
    fn job_di_dalam_worktree() {
        assert!(path_under("C:\\a\\wt-1", "C:/a/wt-1"));
        assert!(path_under("c:/A/wt-1/web", "C:\\a\\wt-1\\"));
        assert!(!path_under("C:\\a\\wt-10", "C:\\a\\wt-1"));
        assert!(!path_under("C:\\a", ""));
    }
}
