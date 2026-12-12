//! UI Mode Orkestrator di panel Chat (ADR-086, F2): dok kartu agent anak di atas composer sesi utama, banner sesi anak,
//! dan kartu hasil `<agent-result>` (pesan bangun induk) sebagai pengganti gelembung pesan pengguna.
use super::ChatPanel;
use crate::core::orchestrator::{DelegatedTask, OrchestratorStore, TaskStatus};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{button, icon, icon_button, surface, ButtonVariant, ControlSize, IconSize, SurfaceKind, ToastInput, ToastTone, Toasts, TypeExt};
use gpui::{div, prelude::*, AnyElement, App, Context, FontWeight, SharedString};
use std::collections::HashSet;

#[derive(Default)]
pub(super) struct OrchUiState {
    /// Pilihan buka/lipat dok agent per sesi induk; tanpa entri = terbuka hanya bila ada tugas yang perlu dilihat.
    dock_open: std::collections::HashMap<String, bool>,
    /// Sesi induk yang kelompok "tugas selesai"-nya dibuka.
    show_done: HashSet<String>,
    /// Kartu hasil agent yang dilipat (`<idPesan>:<n>`).
    results_closed: HashSet<String>,
    /// Tugas yang sedang digabung/dihapus worktree-nya (tombol menampilkan loading).
    busy: HashSet<String>,
}

impl OrchUiState {
    /// Jumlah kartu hasil yang dilipat (masuk kunci ukur ulang daftar pesan).
    pub(super) fn results_closed_len(&self) -> usize {
        self.results_closed.len()
    }
}

/// Satu blok `<agent-result …>…</agent-result>` di pesan bangun induk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AgentResultBlock {
    pub task: String,
    pub role: String,
    pub title: String,
    pub status: String,
    pub branch: Option<String>,
    pub body: String,
}

fn unescape_attr(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// Atribut `kunci="nilai"` dari isi tag pembuka.
fn parse_attrs(head: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut rest = head;
    while let Some(eq) = rest.find("=\"") {
        let key = rest[..eq].trim().rsplit(char::is_whitespace).next().unwrap_or("").to_string();
        let after = &rest[eq + 2..];
        let Some(end) = after.find('"') else { break };
        out.push((key, unescape_attr(&after[..end])));
        rest = &after[end + 1..];
    }
    out
}

/// Parse pesan bangun induk. Mengembalikan daftar kosong bila teks bukan (seluruhnya diawali) blok `<agent-result>`.
pub(crate) fn parse_agent_results(text: &str) -> Vec<AgentResultBlock> {
    const OPEN: &str = "<agent-result";
    const CLOSE: &str = "</agent-result>";
    if !text.trim_start().starts_with(OPEN) {
        return vec![];
    }
    let mut out = vec![];
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let Some(gt) = after.find('>') else { break };
        let attrs = parse_attrs(&after[..gt]);
        let body_all = &after[gt + 1..];
        let (body, next) = match body_all.find(CLOSE) {
            Some(e) => (&body_all[..e], &body_all[e + CLOSE.len()..]),
            None => (body_all, ""),
        };
        let get = |k: &str| attrs.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        out.push(AgentResultBlock {
            task: get("task").unwrap_or_default(),
            role: get("role").unwrap_or_default(),
            title: get("title").unwrap_or_default(),
            status: get("status").unwrap_or_else(|| "done".into()),
            branch: get("branch"),
            body: body.trim().to_string(),
        });
        rest = next;
    }
    out
}

/// Durasi ringkas `1j 2m` / `3m 4d` / `5d` (detik).
pub(crate) fn short_duration(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    if h > 0 {
        format!("{h}h {m}m")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    }
}

fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.)
}

fn task_secs(tk: &DelegatedTask) -> u64 {
    let end = tk.finished_at.unwrap_or_else(now_ms);
    ((end - tk.created_at).max(0.) / 1000.) as u64
}

fn status_chip(t: &Theme, i: &I18n, status: &str) -> AnyElement {
    let color = match status {
        "failed" => t.colors.danger,
        "done" => t.colors.success,
        "waiting" => t.colors.warning,
        _ => t.colors.fg_muted,
    };
    div()
        .flex_none()
        .px(t.space(2))
        .rounded_full()
        .bg(t.colors.hover)
        .small(t)
        .text_color(color)
        .child(i.t(&format!("orch.status.{status}")))
        .into_any_element()
}

/// Tugas yang tetap tampil di dok: masih berjalan/menunggu, atau worktree selesai yang belum digabung.
fn needs_attention(tk: &DelegatedTask) -> bool {
    tk.status.is_active() || (tk.status == TaskStatus::Done && tk.worktree.is_some() && !tk.merged)
}

/// Buka sesi `sid` milik project `key` di tab Chat.
fn open_session(key: String, sid: String, cx: &mut App) {
    let store = crate::core::projects::ProjectStore::global(cx);
    store.update(cx, |s, cx| s.select(Some(key), Some(sid), cx));
}

impl ChatPanel {
    /// Dok kartu agent anak milik sesi utama `sid` (sembunyi bila tak ada tugas).
    pub(super) fn render_agents_dock(&mut self, sid: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let tasks = OrchestratorStore::try_global(cx)?.read(cx).tasks_of_parent(sid);
        if tasks.is_empty() {
            return None;
        }
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let active = tasks.iter().filter(|x| x.status.is_active()).count();
        // Tugas yang masih perlu dilihat (aktif / worktree selesai belum digabung) selalu tampil; sisanya dikelompokkan.
        let (shown, done): (Vec<&DelegatedTask>, Vec<&DelegatedTask>) = tasks.iter().partition(|x| needs_attention(x));
        let closed = !self.orch.dock_open.get(sid).copied().unwrap_or(!shown.is_empty());
        let sid_s = sid.to_string();
        let head = div()
            .id("orch-dock-head")
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(3))
            .h(t.rem(rem::CONTROL_MD))
            .rounded_t(self.stack_top_radius(&t, rem::RADIUS_XL))
            .cursor_pointer()
            .hover(|s| s.bg(t.colors.hover))
            .on_click(cx.listener(move |s, _, _, cx| {
                s.orch.dock_open.insert(sid_s.clone(), closed);
                cx.notify();
            }))
            .child(icon("bot").size(IconSize::Sm).color(t.colors.fg_muted))
            .child(div().font_weight(FontWeight::MEDIUM).child(i.t("orch.dock.title")))
            .child(div().flex_1().small(&t).text_color(t.colors.fg_muted).child(i.tp("orch.dock.count", &[("active", &active.to_string()), ("total", &tasks.len().to_string())])))
            .child(icon(if closed { "chevron_up" } else { "chevron_down" }).size(IconSize::Sm).color(t.colors.fg_muted));
        let mut card = self.stack_card(&t).flex().flex_col().child(head);
        if !closed {
            let mut list = div().id("orch-dock-list").flex().flex_col().gap(t.space(1)).px(t.space(2)).pb(t.space(2)).max_h(t.rem(11.)).overflow_y_scroll();
            for tk in &shown {
                list = list.child(self.agent_row(&t, &i, tk, cx));
            }
            // Tanpa tugas yang perlu dilihat, daftar selesai langsung tampil (tidak perlu klik dua kali).
            let done_open = shown.is_empty() || self.orch.show_done.contains(sid);
            if !done.is_empty() && !shown.is_empty() {
                let sid_d = sid.to_string();
                list = list.child(
                    div()
                        .id("orch-dock-done")
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .px(t.space(2))
                        .h(t.rem(rem::CONTROL_SM))
                        .rounded(t.inner_radius(rem::RADIUS_XL, rem::SPACE[2]))
                        .cursor_pointer()
                        .small(&t)
                        .text_color(t.colors.fg_muted)
                        .hover(|s| s.bg(t.colors.hover).text_color(t.colors.fg))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if !s.orch.show_done.remove(&sid_d) {
                                s.orch.show_done.insert(sid_d.clone());
                            }
                            cx.notify();
                        }))
                        .child(icon(if done_open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm).color(t.colors.fg_subtle))
                        .child(i.tp("orch.dock.finished", &[("n", &done.len().to_string())])),
                );
            }
            if done_open {
                for tk in &done {
                    list = list.child(self.agent_row(&t, &i, tk, cx));
                }
            }
            card = card.child(list);
        }
        Some(card.into_any_element())
    }

    fn agent_row(&self, t: &Theme, i: &I18n, tk: &DelegatedTask, cx: &mut Context<Self>) -> AnyElement {
        let model = tk.model_ref();
        let mopt = model.as_ref().and_then(|m| self.models.iter().find(|x| x.provider_id == m.provider_id && x.model_id == m.model_id));
        let model_name = mopt.map(|m| m.name.clone()).or_else(|| model.as_ref().map(|m| m.model_id.clone())).unwrap_or_else(|| i.t("orch.model.inherit"));
        let logo = super::super::widgets::model_logo_sized(
            t,
            cx,
            model.as_ref().map(|m| m.provider_id.as_str()),
            model.as_ref().map(|m| m.model_id.as_str()),
            mopt.map(|m| m.provider_name.as_str()).unwrap_or(""),
            tk.status == TaskStatus::Running,
            &format!("orl-{}", tk.id),
            rem::ICON_SM,
        );
        let busy = self.orch.busy.contains(&tk.id);
        let gid = SharedString::from(format!("org-{}", tk.id));
        // Aksi sekunder (buka, hentikan, hapus worktree) muncul saat baris disorot; Gabungkan tetap terlihat.
        let mut actions = div().flex().flex_none().items_center().gap(t.space(1)).opacity(0.).group_hover(gid.clone(), |d| d.opacity(1.));
        let mut merge: Option<AnyElement> = None;
        {
            let (k, s) = (tk.project_id.clone(), tk.child_session_id.clone());
            actions = actions.child(
                icon_button(SharedString::from(format!("oro-{}", tk.id)), "external_link", i.t("orch.openChild"))
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(move |_, _, cx| open_session(k.clone(), s.clone(), cx)),
            );
        }
        if tk.status.is_active() {
            let id = tk.id.clone();
            actions = actions.child(
                icon_button(SharedString::from(format!("ors-{}", tk.id)), "stop", i.t("orch.stop"))
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(move |_, _, cx| {
                        let r = OrchestratorStore::global(cx).update(cx, |o, cx| o.cancel(&id, cx));
                        if let Err(e) = r {
                            Toasts::show(ToastInput { tone: ToastTone::Danger, ..ToastInput::new(e) }, cx);
                        }
                    }),
            );
        }
        if tk.worktree.is_some() && tk.status.is_terminal() {
            if tk.status == TaskStatus::Done && !tk.merged {
                let id = tk.id.clone();
                merge = Some(
                    button(SharedString::from(format!("orm-{}", tk.id)))
                        .label(i.t("orch.merge"))
                        .leading_icon("git")
                        .size(ControlSize::Sm)
                        .loading(busy)
                        .disabled(busy)
                        .on_click(cx.listener(move |s, _, _, cx| s.merge_task(id.clone(), cx)))
                        .into_any_element(),
                );
            }
            let id = tk.id.clone();
            actions = actions.child(
                icon_button(SharedString::from(format!("orw-{}", tk.id)), "close", i.t("orch.removeWorktree"))
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .disabled(busy)
                    .on_click(cx.listener(move |s, _, _, cx| s.remove_task_worktree(id.clone(), cx))),
            );
        }
        let tip = match (&tk.worktree, tk.merged) {
            (Some(w), true) => format!("{} · {}", w.branch, i.t("orch.merged")),
            (Some(w), false) => w.branch.clone(),
            _ => tk.title.clone(),
        };
        div()
            .id(SharedString::from(format!("orr-{}", tk.id)))
            .group(gid)
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(2))
            .min_h(t.rem(rem::CONTROL_MD))
            .rounded(t.inner_radius(rem::RADIUS_XL, rem::SPACE[2]))
            .hover(|s| s.bg(t.colors.hover))
            .tooltip(crate::ui::tooltip::text_tooltip(tip.into()))
            .child(super::super::sidebar::task_dot(t, i, tk.status, &tk.id))
            .child(div().flex_none().font_weight(FontWeight::MEDIUM).child(tk.display_role().to_string()))
            .child(div().flex_1().min_w_0().truncate().text_color(t.colors.fg_muted).child(tk.title.clone()))
            .child(div().flex().flex_none().items_center().gap(t.space(1)).max_w(t.rem(10.)).small(t).text_color(t.colors.fg_subtle).child(logo).child(div().min_w_0().truncate().font_family(t.font_code.clone()).child(model_name)))
            .child(div().flex_none().small(t).text_color(t.colors.fg_subtle).font_family(t.font_code.clone()).child(short_duration(task_secs(tk))))
            .child(actions)
            .children(merge)
            .into_any_element()
    }

    fn merge_task(&mut self, id: String, cx: &mut Context<Self>) {
        self.orch.busy.insert(id.clone());
        cx.notify();
        let task = OrchestratorStore::global(cx).update(cx, |o, cx| o.merge(&id, cx));
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.orch.busy.remove(&id);
                let i = cx.global::<I18n>().clone();
                let input = match r {
                    Ok(o) if o.merged => ToastInput { title: i.t("orch.mergeOk").into(), description: Some(o.message.into()), tone: ToastTone::Success, timeout_ms: None, action: None },
                    Ok(o) => {
                        let desc = if o.conflicts.is_empty() { o.message } else { format!("{}\n{}", o.message, o.conflicts.join("\n")) };
                        ToastInput { title: i.t("orch.mergeConflict").into(), description: Some(desc.into()), tone: ToastTone::Warning, timeout_ms: None, action: None }
                    }
                    Err(e) => ToastInput { title: i.t("orch.mergeFailed").into(), description: Some(e.into()), tone: ToastTone::Danger, timeout_ms: None, action: None },
                };
                Toasts::show(input, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn remove_task_worktree(&mut self, id: String, cx: &mut Context<Self>) {
        self.orch.busy.insert(id.clone());
        cx.notify();
        let task = OrchestratorStore::global(cx).update(cx, |o, cx| o.remove_worktree(&id, cx));
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.orch.busy.remove(&id);
                let i = cx.global::<I18n>().clone();
                let input = match r {
                    Ok(()) => ToastInput { title: i.t("orch.worktreeRemoved").into(), description: None, tone: ToastTone::Success, timeout_ms: None, action: None },
                    Err(e) => ToastInput { title: i.t("orch.worktreeRemoveFailed").into(), description: Some(e.into()), tone: ToastTone::Danger, timeout_ms: None, action: None },
                };
                Toasts::show(input, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Banner di sesi anak: "Agent anak · <peran> — dari <judul sesi utama>" + tombol ke sesi utama.
    pub(super) fn render_child_banner(&self, sid: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let tk = OrchestratorStore::try_global(cx)?.read(cx).task_of_child(sid)?;
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let parent_title = self
            .store
            .read(cx)
            .sessions
            .get(&tk.project_id)
            .and_then(|g| g.items.iter().find(|s| s.id == tk.parent_session_id))
            .and_then(|s| crate::core::projects::session_title(s).map(str::to_string))
            .unwrap_or_else(|| i.t("sb.untitled"));
        let (k, p) = (tk.project_id.clone(), tk.parent_session_id.clone());
        Some(
            self.stack_card(&t)
                .flex()
                .items_center()
                .gap(t.space(2))
                .px(t.space(3))
                .py(t.space(2))
                .child(super::super::sidebar::task_dot(&t, &i, tk.status, &format!("cb-{}", tk.id)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .small(&t)
                        .text_color(t.colors.fg_muted)
                        .child(if tk.arena_id.is_some() {
                            i.tp("arena.childBanner", &[("name", tk.display_role()), ("arena", &parent_title)])
                        } else {
                            i.tp("orch.childBanner", &[("role", tk.display_role()), ("parent", &parent_title)])
                        }),
                )
                .child(button("orch-to-main").label(i.t(if tk.arena_id.is_some() { "arena.backToGrid" } else { "orch.toMain" })).leading_icon("arrow_left").on_click(move |_, _, cx| open_session(k.clone(), p.clone(), cx)))
                .into_any_element(),
        )
    }

    /// Kartu hasil agent untuk pesan pengguna berisi blok `<agent-result>`; `None` bila bukan pesan semacam itu.
    pub(super) fn agent_result_msg(&self, t: &Theme, i: &I18n, msg_id: &str, text: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let blocks = parse_agent_results(text);
        if blocks.is_empty() {
            return None;
        }
        let orch = OrchestratorStore::try_global(cx);
        let mut col = div().w_full().flex().flex_col().gap(t.space(2));
        for (n, b) in blocks.into_iter().enumerate() {
            let key = format!("{msg_id}:{n}");
            let closed = self.orch.results_closed.contains(&key);
            let task = orch.as_ref().and_then(|o| o.read(cx).task_by_id(&b.task));
            let role = if b.role.is_empty() { i.t("orch.agent") } else { b.role.clone() };
            let k2 = key.clone();
            let head = div()
                .id(SharedString::from(format!("ar-h-{key}")))
                .flex()
                .items_center()
                .gap(t.space(2))
                .px(t.space(3))
                .h(t.rem(rem::CONTROL_MD))
                .cursor_pointer()
                .rounded_t(t.rem(rem::RADIUS_LG))
                .hover(|s| s.bg(t.colors.hover))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if !s.orch.results_closed.remove(&k2) {
                        s.orch.results_closed.insert(k2.clone());
                    }
                    cx.notify();
                }))
                .child(icon("bot").size(IconSize::Sm).color(t.colors.fg_muted))
                .child(div().flex_none().font_weight(FontWeight::MEDIUM).child(role))
                .child(div().flex_1().min_w_0().truncate().text_color(t.colors.fg_muted).child(b.title.clone()))
                .when_some(b.branch.clone(), |d, br| d.child(div().flex_none().max_w(t.rem(10.)).truncate().small(t).font_family(t.font_code.clone()).text_color(t.colors.fg_subtle).child(br)))
                .child(status_chip(t, i, &b.status))
                .child(icon(if closed { "chevron_right" } else { "chevron_down" }).size(IconSize::Sm).color(t.colors.fg_muted));
            let mut card = surface(t, SurfaceKind::Chrome).w_full().flex().flex_col().child(head);
            if !closed {
                let mut body = div().flex().flex_col().gap(t.space(2)).px(t.space(3)).pb(t.space(3)).child(crate::ui::markdown(&b.body, t, i));
                if let Some(tk) = task {
                    let (k, s) = (tk.project_id.clone(), tk.child_session_id.clone());
                    body = body.child(
                        div().flex().child(
                            button(SharedString::from(format!("ar-open-{key}")))
                                .label(i.t("orch.openChild"))
                                .leading_icon("external_link")
                                .size(ControlSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_, _, cx| open_session(k.clone(), s.clone(), cx)),
                        ),
                    );
                }
                card = card.child(body);
            }
            col = col.child(card);
        }
        Some(col.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_satu_blok_dengan_branch_dan_escape() {
        let s = "<agent-result task=\"dt-1\" role=\"Coder\" title=\"Ubah &quot;A&quot; &amp; B\" status=\"done\" branch=\"zandor/agent/dt-1\">\nSelesai **ok**.\n</agent-result>";
        let v = parse_agent_results(s);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].task, "dt-1");
        assert_eq!(v[0].role, "Coder");
        assert_eq!(v[0].title, "Ubah \"A\" & B");
        assert_eq!(v[0].status, "done");
        assert_eq!(v[0].branch.as_deref(), Some("zandor/agent/dt-1"));
        assert_eq!(v[0].body, "Selesai **ok**.");
    }

    #[test]
    fn parse_banyak_blok() {
        let s = "<agent-result task=\"a\" role=\"Planner\" title=\"x\" status=\"done\">\nsatu\n</agent-result>\n\n<agent-result task=\"b\" role=\"Tester\" title=\"y\" status=\"failed\">\nGalat: z\n</agent-result>";
        let v = parse_agent_results(s);
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].status, "failed");
        assert_eq!(v[1].body, "Galat: z");
        assert!(v[1].branch.is_none());
    }

    #[test]
    fn bukan_blok_hasil() {
        assert!(parse_agent_results("halo <agent-result task=\"a\">x</agent-result>").is_empty());
        assert!(parse_agent_results("pesan biasa").is_empty());
    }

    #[test]
    fn cocok_dengan_format_inti() {
        use crate::core::orchestrator::{format_agent_results, DelegatedTask};
        let t = DelegatedTask {
            id: "dt-9".into(),
            parent_session_id: "p".into(),
            child_session_id: "c".into(),
            project_id: "pr".into(),
            role_id: "coder".into(),
            role_name: "Coder".into(),
            title: "Judul <b>".into(),
            brief: "b".into(),
            provider_id: String::new(),
            model_id: String::new(),
            variant: None,
            isolation: Default::default(),
            worktree: None,
            status: TaskStatus::Done,
            result: Some("Hasil".into()),
            error: None,
            created_at: 0.,
            finished_at: None,
            delivered: false,
            merged: false,
            prompted_at: None,
            permission_mode: None,
            arena_id: None,
        };
        let v = parse_agent_results(&format_agent_results(&[&t]));
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].title, "Judul <b>");
        assert_eq!(v[0].body, "Hasil");
    }

    #[test]
    fn durasi() {
        assert_eq!(short_duration(5), "5s");
        assert_eq!(short_duration(65), "1m 5s");
        assert_eq!(short_duration(3720), "1h 2m");
    }
}
