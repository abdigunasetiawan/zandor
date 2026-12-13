//! Dok di atas composer — port PromptDock (ChatPanel.tsx), QuestionCard + TodoList (QuestionCard.tsx), PermissionCard:
//! pertanyaan agent (bertahap, pilihan tunggal/ganda + jawaban sendiri), izin (alasan risiko, pola, diff), rencana agent,
//! lalu antrean pesan. Berada di luar isi respons agar selalu terlihat sampai dijawab.
use super::ChatPanel;
use crate::core::chat::ChatState;
use crate::core::types::*;
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::feedback::{WorkingSize, WorkingVariant};
use crate::ui::{
    button, icon, progress_bar, surface, working, ButtonVariant, ControlSize, IconSize, InputChanged, SurfaceKind,
    TextInput, TypeExt,
};
use gpui::{div, prelude::*, px, AnyElement, Context, Entity, FontWeight, SharedString};
use std::collections::HashMap;

#[derive(Default)]
struct QState {
    picks: HashMap<usize, Vec<String>>,
    custom: HashMap<usize, Entity<TextInput>>,
    step: usize,
}

/// Permintaan izin/pertanyaan sesi anak yang ditampilkan di sesi induk.
struct ChildPending {
    sid: String,
    role: String,
    title: String,
    question: Option<QuestionRequest>,
    permission: Option<PermissionRequest>,
}

#[derive(Default)]
pub(super) struct DockState {
    q: HashMap<String, QState>,
    todos_closed: bool,
    /// Status "semua tugas selesai" pada render sebelumnya; perubahannya memicu lipat/buka otomatis.
    todos_all_done: Option<bool>,
    /// Rincian (keluaran terakhir) perintah yang sedang berjalan terbuka.
    run_open: bool,
    /// Cache job latar per sesi (dibaca dari berkas paling sering tiap 1,5 dtk): (waktu baca, sid, job).
    jobs: Option<(std::time::Instant, String, Vec<(String, String, Vec<u16>)>)>,
}

/// Perubahan lipatan otomatis: `Some(terlipat)` bila status "semua selesai" berubah dari render sebelumnya (atau pertama kali
/// terlihat), selain itu `None` (biarkan pilihan pengguna).
fn auto_closed(prev: Option<bool>, all_done: bool) -> Option<bool> {
    (prev != Some(all_done)).then_some(all_done)
}

/// Jawaban per pertanyaan (port `answers` QuestionCard).
fn answers(req: &QuestionRequest, qs: &QState, text_of: impl Fn(usize) -> String) -> Vec<Vec<String>> {
    req.questions
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let typed = if q.custom || q.options.is_empty() { text_of(i).trim().to_string() } else { String::new() };
            let chosen = qs.picks.get(&i).cloned().unwrap_or_default();
            if q.multiple {
                let mut v = chosen;
                if !typed.is_empty() {
                    v.push(typed);
                }
                v
            } else if !typed.is_empty() {
                vec![typed]
            } else {
                chosen
            }
        })
        .collect()
}

/// Kartu dok menempel di atas composer (cermin bilah bawah composer): sudut bawah siku, tanpa garis bawah.
fn dock_card(t: &Theme, base: gpui::Div) -> gpui::Div {
    base
        .flex()
        .flex_col()
        .gap(t.space(3))
        .p(t.space(3))
}

impl ChatPanel {
    pub(super) fn render_dock(&mut self, st: &ChatState, sid: &str, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Pertanyaan agent tampil di dalam alur chat (`inline_question`), bukan di dok; dok untuk izin/tugas/antrean.
        let pending = st.permissions.len() + st.questions.len();
        // Izin milik sesi anak (orkestrator) ikut tampil di sesi induk, dijawab memakai id sesi anak.
        let child = if pending == 0 { self.child_pending(sid, cx).filter(|c| c.question.is_none()) } else { None };
        let mut dock: Vec<AnyElement> = Vec::new();
        let running = self.running_command(sid, cx);
        let jobs = self.session_jobs(sid);
        let retry = match &st.status {
            SessionRunStatus::Retry { attempt, message } => Some((*attempt, message.clone())),
            _ => None,
        };
        if st.permissions.is_empty() && child.is_none() && st.todos.is_empty() && running.is_none() && jobs.is_empty() && retry.is_none() {
            return dock;
        }
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        if let Some((attempt, message)) = retry {
            dock.push(self.retry_card(&t, &i, sid, attempt, &message, cx));
        }
        if !jobs.is_empty() {
            dock.push(self.jobs_card(&t, &i, jobs, cx));
        }
        if let Some(r) = running {
            dock.push(self.running_card(&t, &i, sid, r, cx));
        }
        // Selebar bilah bawah composer (inset 1rem), menempel ke composer: `mb` negatif membatalkan jarak kolom composer.
        // Kartu-kartu bertumpuk tanpa jarak; garis atas tiap kartu menjadi pemisah.
        let mut live: Vec<String> = st.questions.iter().map(|q| q.id.clone()).collect();
        if let Some(ChildPending { question: Some(q), .. }) = &child {
            live.push(q.id.clone());
        }
        self.dock.q.retain(|k, _| live.contains(k));
        // Satu permintaan saja yang tampil (tidak ditumpuk); berikutnya muncul setelah yang ini dijawab.
        if !st.questions.is_empty() {
            // pertanyaan sedang ditampilkan di chat; izin berikutnya menunggu giliran
        } else if let Some(p) = st.permissions.first() {
            dock.push(self.permission_card(&t, &i, p, sid, pending > 0, None, cx));
        } else if let Some(ch) = child {
            let who = i.tp("orch.childAsks", &[("role", &ch.role), ("title", &ch.title)]);
            match (&ch.question, &ch.permission) {
                (Some(q), _) => {
                    let label = div()
                        .flex()
                        .items_center()
                        .gap(t.space(1))
                        .px(t.space(1))
                        .small(&t)
                        .text_color(t.colors.fg_muted)
                        .child(icon("bot").size(IconSize::Sm).color(t.colors.fg_muted))
                        .child(div().min_w_0().truncate().child(who));
                    let card = self.question_card(&t, &i, q, &ch.sid, cx);
                    dock.push(div().flex().flex_col().gap(t.space(1)).child(label).child(card).into_any_element());
                }
                (None, Some(p)) => dock.push(self.permission_card(&t, &i, p, &ch.sid, true, Some(who), cx)),
                _ => {}
            }
        }
        if !st.todos.is_empty() {
            // Giliran sudah berhenti (selesai/gagal) tetapi agent tak sempat menutup tugasnya → tampilkan "terhenti", bukan berputar.
            let halted = matches!(st.status, SessionRunStatus::Idle);
            dock.push(self.todo_list(&t, &i, &st.todos, halted, cx));
        }
        dock
    }

    /// Job latar (dev server, watcher) yang dijalankan agent sesi ini dan masih hidup; dibaca dari berkas job dengan jeda.
    fn session_jobs(&mut self, sid: &str) -> Vec<(String, String, Vec<u16>)> {
        let fresh = self.dock.jobs.as_ref().is_some_and(|(at, s, _)| s == sid && at.elapsed() < std::time::Duration::from_millis(1500));
        if !fresh {
            self.dock.jobs = Some((std::time::Instant::now(), sid.to_string(), crate::shell::jobs_panel::running_of_session(sid)));
        }
        self.dock.jobs.as_ref().map(|(_, _, j)| j.clone()).unwrap_or_default()
    }

    /// Kartu baris seragam (ikon · judul · keterangan · aksi) untuk dok "sedang terjadi".
    fn now_row(&self, t: &Theme, ic: &'static str, title: AnyElement, desc: Option<String>) -> gpui::Div {
        div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .w_full()
            .px(t.space(3))
            .py(t.space(2))
            .small(t)
            .text_color(t.colors.fg_muted)
            .child(icon(ic).size(IconSize::Sm).color(t.colors.fg_muted))
            .child(div().flex_none().child(title))
            .when_some(desc, |d, s| d.child(div().flex_none().child("·")).child(div().flex_1().min_w_0().truncate().font_family(t.font_code.clone()).child(s)))
    }

    /// Provider sedang dicoba ulang (batas/galat sementara): percobaan ke-n + alasan, dengan tombol Hentikan.
    fn retry_card(&mut self, t: &Theme, i: &I18n, sid: &str, attempt: f64, message: &str, cx: &mut Context<Self>) -> AnyElement {
        let top_r = self.stack_top_radius(t, rem::RADIUS_LG);
        let id = sid.to_string();
        let title = super::chat_parts::shimmer(t, "retry-label", i.tp("run.retry", &[("n", &(attempt as u64).max(1).to_string())]));
        let msg = message.trim();
        let row = self
            .now_row(t, "refresh", title, (!msg.is_empty()).then(|| msg.replace('\n', " ")))
            .when(msg.is_empty(), |d| d.child(div().flex_1()))
            .child(button("retry-stop").size(ControlSize::Sm).variant(ButtonVariant::Ghost).label(i.t("run.stop")).on_click(cx.listener(move |s, _, _, cx| s.chat.update(cx, |c, cx| c.abort(&id, cx)))));
        self.stack_card(t).flex().flex_col().overflow_hidden().rounded_t(top_r).child(row).into_any_element()
    }

    /// Job latar milik sesi: satu baris per job (maks 3) — nama/perintah, port (Buka di Browser Zandor), Hentikan.
    fn jobs_card(&mut self, t: &Theme, i: &I18n, jobs: Vec<(String, String, Vec<u16>)>, cx: &mut Context<Self>) -> AnyElement {
        let top_r = self.stack_top_radius(t, rem::RADIUS_LG);
        let mut card = self.stack_card(t).flex().flex_col().overflow_hidden().rounded_t(top_r);
        let n = jobs.len();
        for (k, (id, name, ports)) in jobs.into_iter().take(3).enumerate() {
            let title = div().text_color(t.colors.fg_muted).child(i.t("run.background")).into_any_element();
            let mut row = self.now_row(t, "server", title, Some(name.replace('\n', " ")));
            if let Some(p) = ports.first().copied() {
                let url = format!("http://localhost:{p}");
                row = row.child(
                    button(SharedString::from(format!("job-open-{k}")))
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .label(format!(":{p}"))
                        .tooltip_text(i.t("run.openBrowser"))
                        .on_click(move |_, _, cx| crate::shell::layout::open_in_zandor_browser(url.clone(), cx)),
                );
            }
            row = row.child(
                button(SharedString::from(format!("job-stop-{k}")))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .label(i.t("run.stop"))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if let Err(e) = crate::shell::jobs_panel::stop_job(&id) {
                            crate::core::activity::log(cx, "app", "error", format!("job {id}: {e}"));
                        }
                        s.dock.jobs = None;
                        cx.notify();
                    })),
            );
            card = card.child(row);
        }
        if n > 3 {
            card = card.child(
                div()
                    .id("jobs-more")
                    .px(t.space(3))
                    .pb(t.space(2))
                    .small(t)
                    .text_color(t.colors.fg_muted)
                    .cursor_pointer()
                    .hover(|s| s.text_color(t.colors.fg))
                    .child(i.tp("run.moreJobs", &[("n", &(n - 3).to_string())]))
                    .on_click(|_, _, cx| cx.set_global(crate::shell::layout::OpenToolRequest(Some(crate::shell::layout::ToolId::Jobs)))),
            );
        }
        card.into_any_element()
    }

    /// Perintah terminal (tool `bash`) yang sedang berjalan di sesi ini: (perintah, mulai ms, keluaran sejauh ini).
    /// Diambil dari pesan asli di `ChatStore` (salinan `render_view` tidak membawa pesan).
    fn running_command(&self, sid: &str, cx: &Context<Self>) -> Option<(String, Option<f64>, String)> {
        use crate::core::types::{PartKind, ToolStatus};
        let chat = self.chat.read(cx);
        let st = chat.sessions.get(sid)?;
        let last = st.messages.last()?;
        last.parts.iter().rev().find_map(|p| match &p.kind {
            PartKind::Tool { tool, state, .. } if matches!(tool.as_str(), "bash" | "shell" | "terminal") && matches!(state.status, ToolStatus::Running | ToolStatus::Pending) => {
                let cmd = state.input.get("command").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                let out = state
                    .metadata
                    .as_ref()
                    .and_then(|m| m.get("output"))
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| state.output.clone())
                    .unwrap_or_default();
                (!cmd.is_empty()).then(|| (cmd, state.time.map(|(a, _)| a), out))
            }
            _ => None,
        })
    }

    /// Kartu "perintah berjalan" ala agent harness: ikon terminal · Berjalan · perintah (1 baris) · durasi · Rincian · Hentikan.
    /// Rincian membuka keluaran terakhir; Hentikan menghentikan giliran agent (engine tidak bisa menghentikan satu tool saja).
    fn running_card(&mut self, t: &Theme, i: &I18n, sid: &str, r: (String, Option<f64>, String), cx: &mut Context<Self>) -> AnyElement {
        let (cmd, start, out) = r;
        let secs = start.map(|a| ((chrono::Utc::now().timestamp_millis() as f64 - a).max(0.) / 1000.) as u64).unwrap_or(0);
        let open = self.dock.run_open;
        let top_r = self.stack_top_radius(t, rem::RADIUS_LG);
        let id = sid.to_string();
        let row = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .w_full()
            .px(t.space(3))
            .py(t.space(2))
            .small(t)
            .text_color(t.colors.fg_muted)
            .child(icon("terminal").size(IconSize::Sm).color(t.colors.fg_muted))
            .child(div().flex_none().child(super::chat_parts::shimmer(t, "run-cmd-label", i.t("run.running"))))
            .child(div().flex_none().child("·"))
            .child(div().flex_1().min_w_0().truncate().font_family(t.font_code.clone()).child(cmd.replace('\n', " ")))
            .child(div().flex_none().font_family(t.font_code.clone()).child(super::chat_parts::fmt_secs(i, secs)))
            .child(
                button("run-details")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .label(i.t(if open { "run.hide" } else { "run.details" }))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.dock.run_open = !s.dock.run_open;
                        cx.notify();
                    })),
            )
            .child(
                button("run-stop")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .label(i.t("run.stop"))
                    .tooltip_text(i.t("run.stopHint"))
                    .on_click(cx.listener(move |s, _, _, cx| s.chat.update(cx, |c, cx| c.abort(&id, cx)))),
            );
        let mut card = self.stack_card(t).flex().flex_col().overflow_hidden().rounded_t(top_r).child(row);
        if open {
            let tail: Vec<&str> = out.lines().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect();
            let text = if tail.is_empty() { i.t("run.noOutput").to_string() } else { tail.join("\n") };
            card = card.child(
                div()
                    .id("run-out")
                    .max_h(t.rem(10.))
                    .overflow_y_scroll()
                    .mx(t.space(3))
                    .mb(t.space(2))
                    .px(t.space(2))
                    .py(t.space(1))
                    .rounded(t.rem(rem::RADIUS_MD))
                    .bg(t.colors.hover)
                    .font_family(t.font_code.clone())
                    .small(t)
                    .text_color(t.colors.fg_muted)
                    .child(text),
            );
        }
        card.into_any_element()
    }

    /// Permintaan pertama (pertanyaan didahulukan) dari sesi anak aktif milik sesi induk `sid`.
    fn child_pending(&self, sid: &str, cx: &Context<Self>) -> Option<ChildPending> {
        let tasks = crate::core::orchestrator::OrchestratorStore::try_global(cx)?.read(cx).tasks_of_parent(sid);
        let chat = self.chat.read(cx);
        tasks.iter().filter(|tk| tk.status.is_active() && tk.child_session_id != sid).find_map(|tk| {
            let st = chat.sessions.get(&tk.child_session_id)?;
            let question = st.questions.first().cloned();
            let permission = st.permissions.first().cloned();
            (question.is_some() || permission.is_some()).then(|| ChildPending {
                sid: tk.child_session_id.clone(),
                role: tk.display_role().to_string(),
                title: tk.title.clone(),
                question,
                permission,
            })
        })
    }

    /// Kartu pertanyaan agent di akhir transkrip (di bawah jawaban AI): pertanyaan sesi ini, atau milik sesi anak
    /// (orkestrator) dengan label asalnya. Tinggi mengikuti isi, jadi semua opsi terlihat tanpa tergulir.
    pub(super) fn inline_question(&mut self, sid: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        if let Some(q) = self.chat.read(cx).sessions.get(sid).and_then(|st| st.questions.first().cloned()) {
            return Some(self.question_card(&t, &i, &q, sid, cx));
        }
        let ch = self.child_pending(sid, cx)?;
        let q = ch.question?;
        let who = i.tp("orch.childAsks", &[("role", &ch.role), ("title", &ch.title)]);
        let label = div()
            .flex()
            .items_center()
            .gap(t.space(1))
            .px(t.space(1))
            .small(&t)
            .text_color(t.colors.fg_muted)
            .child(icon("bot").size(IconSize::Sm).color(t.colors.fg_muted))
            .child(div().min_w_0().truncate().child(who));
        let card = self.question_card(&t, &i, &q, &ch.sid, cx);
        Some(div().flex().flex_col().gap(t.space(1)).child(label).child(card).into_any_element())
    }

    fn question_card(&mut self, t: &Theme, i: &I18n, req: &QuestionRequest, sid: &str, cx: &mut Context<Self>) -> AnyElement {
        let rid = req.id.clone();
        let total = req.questions.len();
        // kolom jawaban sendiri dibuat sekali per pertanyaan yang membolehkannya
        for (qi, q) in req.questions.iter().enumerate() {
            let need = q.custom || q.options.is_empty();
            let has = self.dock.q.get(&rid).is_some_and(|s| s.custom.contains_key(&qi));
            if need && !has {
                let ph = i.t(if q.options.is_empty() { "q.freePlaceholder" } else { "q.customPlaceholder" });
                let ti = cx.new(|cx| {
                    let mut ti = TextInput::new(cx, ph);
                    ti.multiline = true;
                    ti.wrap = true;
                    ti.bare = true; // satu permukaan saja (dibungkus di kartu pertanyaan), tanpa kartu di dalam kartu
                    ti
                });
                let (r2, multiple) = (rid.clone(), q.multiple);
                cx.subscribe(&ti, move |s, _, e: &InputChanged, cx| {
                    // pilihan tunggal: teks bebas menggantikan pilihan
                    if !multiple && !e.0.trim().is_empty() {
                        if let Some(qs) = s.dock.q.get_mut(&r2) {
                            qs.picks.insert(qi, vec![]);
                        }
                    }
                    cx.notify();
                })
                .detach();
                self.dock.q.entry(rid.clone()).or_default().custom.insert(qi, ti);
            }
        }
        let qs = self.dock.q.entry(rid.clone()).or_default();
        let step = qs.step.min(total.saturating_sub(1));
        let ans = answers(req, qs, |n| qs.custom.get(&n).map(|e| e.read(cx).text().to_string()).unwrap_or_default());
        let complete = ans.iter().all(|a| !a.is_empty());
        let last = step + 1 >= total;
        // Header (tetap) · body (menggulir) · footer (tetap)
        // Di dalam chat: kartu utuh (semua sudut membulat), tinggi mengikuti isi.
        let topic: Option<SharedString> = req.questions.get(step).map(|q| q.header.trim().to_string()).filter(|h| !h.is_empty()).map(Into::into);
        let progress = (total > 1).then(|| (step + 1, total));
        let meta: Option<String> = match (&topic, progress) {
            (Some(_), Some((n, tot))) => Some(i.tp("q.agentProgress", &[("n", &n.to_string()), ("total", &tot.to_string())])),
            (Some(_), None) => Some(i.t("q.agent").to_string()),
            (None, Some((n, tot))) => Some(i.tp("q.progress", &[("n", &n.to_string()), ("total", &tot.to_string())])),
            (None, None) => None,
        };
        let mut card = surface(t, SurfaceKind::Composer).flex().flex_col().p_0().gap_0().child(
            div()
                .flex()
                .flex_none()
                .items_baseline()
                .px(t.space(3))
                .pt(t.space(3))
                .pb(t.space(2))
                .justify_between()
                .gap(t.space(2))
                .typo(t, crate::theme::P)
                .font_weight(FontWeight(t.ty(crate::theme::H4).weight))
                // Topik pertanyaan (header dari agent) jadi judul kartu, huruf biasa; tanpa header → "Pertanyaan dari agent".
                .child(div().min_w_0().truncate().child(topic.clone().unwrap_or_else(|| i.t("q.title").into())))
                .when_some(meta, |d, m| d.child(div().flex_none().small(t).font_weight(FontWeight::NORMAL).text_color(t.colors.fg_muted).child(m))),
        );
        if let Some(q) = req.questions.get(step) {
            let qi = step;
            let mut fs = div().id(SharedString::from(format!("qbody-{rid}-{qi}"))).flex().flex_col().flex_1().min_h_0().overflow_y_scroll().px(t.space(3)).pb(t.space(2)).gap(t.space(2)).child(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .child(div().typo(t, crate::theme::P).child(if q.question.is_empty() { i.t("q.malformed") } else { q.question.clone() })),
            );
            // Pilihan tunggal sudah jelas dari bentuknya; petunjuk hanya untuk pilihan banyak.
            if !q.options.is_empty() && q.multiple {
                fs = fs.child(div().small(t).text_color(t.colors.fg_muted).child(i.t("q.multiHint")));
            }
            let picked = qs.picks.get(&qi).cloned().unwrap_or_default();
            let mut opts = div().flex().flex_col().gap(t.space(2));
            for (oi, o) in q.options.iter().enumerate() {
                let checked = picked.contains(&o.label);
                let (r2, label, multiple) = (rid.clone(), o.label.clone(), q.multiple);
                // Indikator terpilih ada di kartu opsi: latar `active` + centang di kanan (tanpa radio/checkbox)
                let mark = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(t.rem(rem::ICON_MD))
                    .text_color(t.colors.fg)
                    .when(checked, |d| d.child(icon("check").size(IconSize::Md).color(t.colors.fg)));
                let inner_r = t.inner_radius(rem::RADIUS_XL, rem::SPACE[2]);
                opts = opts.child(
                    div()
                        .id(SharedString::from(format!("qo-{rid}-{qi}-{oi}")))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(t.space(3))
                        .px(t.space(3))
                        .py(t.space(2))
                        .rounded(inner_r)
                        .bg(if checked { t.colors.fg.opacity(0.16) } else { t.colors.fg.opacity(0.08) })
                        .hover(|s| s.bg(t.colors.fg.opacity(0.16)))
                        .cursor_pointer()
                        .on_click(cx.listener(move |s, _, _, cx| {
                            let qs = s.dock.q.entry(r2.clone()).or_default();
                            let cur = qs.picks.entry(qi).or_default();
                            if multiple {
                                if let Some(p) = cur.iter().position(|x| *x == label) {
                                    cur.remove(p);
                                } else {
                                    cur.push(label.clone());
                                }
                            } else {
                                *cur = vec![label.clone()];
                                if let Some(ti) = qs.custom.get(&qi).cloned() {
                                    ti.update(cx, |ti, cx| ti.set_text("", cx));
                                }
                            }
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(div().font_weight(FontWeight(t.ty(crate::theme::LABEL).weight)).child(o.label.clone()))
                                .when(!o.description.is_empty(), |d| d.child(div().small(t).text_color(t.colors.fg_muted).child(o.description.clone()))),
                        )
                        .child(mark),
                );
            }
            fs = fs.child(opts);
            if let Some(ti) = qs.custom.get(&qi) {
                let rows = if q.options.is_empty() { 3. } else { 1. };
                fs = fs.child(
                    div()
                        .min_h(t.rem(rows * 1.5 + 1.))
                        .px(t.space(3))
                        .py(t.space(2))
                        .rounded(t.rem(rem::RADIUS_MD))
                        .bg(t.colors.hover)
                        .child(ti.clone()),
                );
            }
            card = card.child(fs);
        }
        let step_ok = ans.get(step).is_some_and(|a| !a.is_empty());
        let mut actions = div().flex().flex_none().items_center().justify_end().gap(t.space(2)).px(t.space(3)).pt(t.space(2)).pb(t.space(3));
        {
            let (r2, sid2) = (rid.clone(), sid.to_string());
            actions = actions.child(
                button(SharedString::from(format!("qs-{rid}")))
                    .label(i.t("q.skip"))
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.chat.update(cx, |c, cx| c.reply_question(&sid2, &r2, None, cx))
                    })),
            );
        }
        if step > 0 {
            let r2 = rid.clone();
            actions = actions.child(button(SharedString::from(format!("qb-{rid}"))).label(i.t("q.back")).size(ControlSize::Sm).on_click(cx.listener(move |s, _, _, cx| {
                if let Some(qs) = s.dock.q.get_mut(&r2) {
                    qs.step = qs.step.saturating_sub(1);
                }
                cx.notify();
            })));
        }
        if last {
            let (r2, sid2, req2) = (rid.clone(), sid.to_string(), req.clone());
            actions = actions.child(
                button(SharedString::from(format!("qsend-{rid}")))
                    .label(i.t("q.send"))
                    .variant(ButtonVariant::Solid)
                    .size(ControlSize::Sm)
                    .disabled(!complete)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        let Some(qs) = s.dock.q.get(&r2) else { return };
                        let a = answers(&req2, qs, |n| qs.custom.get(&n).map(|e| e.read(cx).text().to_string()).unwrap_or_default());
                        if a.iter().all(|x| !x.is_empty()) {
                            s.chat.update(cx, |c, cx| c.reply_question(&sid2, &r2, Some(a), cx));
                        }
                    })),
            );
        } else {
            let r2 = rid.clone();
            actions = actions.child(
                button(SharedString::from(format!("qn-{rid}")))
                    .label(i.t("q.next"))
                    .variant(ButtonVariant::Solid)
                    .size(ControlSize::Sm)
                    .disabled(!step_ok)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if let Some(qs) = s.dock.q.get_mut(&r2) {
                            qs.step += 1;
                        }
                        cx.notify();
                    })),
            );
        }
        card.child(actions).into_any_element()
    }

    /// Kartu izin ringkas: judul (+ asal agent anak `who`) dan tombol dalam satu baris; isi perintah/diff dibatasi tinggi.
    #[allow(clippy::too_many_arguments)]
    fn permission_card(&mut self, t: &Theme, i: &I18n, p: &PermissionRequest, sid: &str, pending: bool, who: Option<String>, cx: &mut Context<Self>) -> AnyElement {
        let mode = self.chat.read(cx).permission_mode.clone();
        let risk = if mode == "auto-safe" { crate::core::composer::permission_risk(p) } else { None };
        let mk = |r: PermissionReply, label: &str, v: ButtonVariant, cx: &mut Context<Self>| {
            let (sid, rid) = (sid.to_string(), p.id.clone());
            button(SharedString::from(format!("pm-{}-{}", p.id, r.as_str())))
                .label(i.t(label))
                .variant(v)
                .size(ControlSize::Sm)
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.chat.update(cx, |c, cx| c.reply_permission(&sid, &rid, r, cx))
                }))
        };
        let title = i.tp("chat.permission.title", &[("permission", &p.permission)]);
        let mut actions = div().flex().flex_none().flex_wrap().gap(t.space(2)).child(mk(PermissionReply::Once, "chat.permission.once", ButtonVariant::Solid, cx));
        if !p.always.is_empty() {
            actions = actions.child(mk(PermissionReply::Always, "chat.permission.always", ButtonVariant::Outline, cx));
        }
        actions = actions.child(mk(PermissionReply::Reject, "chat.permission.reject", ButtonVariant::Danger, cx));
        let mut heading = div().flex().flex_col().flex_1().min_w_0().child(div().typo(t, crate::theme::LABEL).child(title));
        if let Some(w) = who {
            heading = heading.child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .min_w_0()
                    .small(t)
                    .text_color(t.colors.fg_muted)
                    .child(icon("bot").size(IconSize::Sm).color(t.colors.fg_muted))
                    .child(div().min_w_0().truncate().child(w)),
            );
        }
        let mut card = dock_card(t, self.stack_card(t))
            .gap(t.space(2))
            .py(t.space(2))
            .px(t.space(3))
            .when(pending, |d| d.border_color(t.colors.border))
            .child(div().flex().flex_wrap().items_center().justify_between().gap(t.space(2)).child(heading).child(actions));
        if let Some(r) = risk {
            card = card.child(div().small(t).text_color(t.colors.fg_muted).child(i.t(&format!("chat.risk.{r}"))));
        }
        if !p.patterns.is_empty() {
            card = card.child(
                div()
                    .id(SharedString::from(format!("pp-{}", p.id)))
                    .max_h(t.rem(7.))
                    .overflow_y_scroll()
                    .px(t.space(3))
                    .py(t.space(2))
                    .rounded(t.inner_radius(rem::RADIUS_XL, rem::SPACE[2]))
                    .bg(t.colors.hover)
                    .code(t)
                    .child(p.patterns.join("\n")),
            );
        }
        if let Some(d) = p.metadata.get("diff").and_then(|v| v.as_str()) {
            card = card.child(
                div()
                    .id(SharedString::from(format!("pdw-{}", p.id)))
                    .max_h(t.rem(12.))
                    .overflow_y_scroll()
                    .child(super::chat_parts::diff_block(t, i, format!("pd-{}", p.id), &crate::core::tool_view::parse_diff(d))),
            );
        }
        card.into_any_element()
    }

    fn todo_list(&mut self, t: &Theme, i: &I18n, todos: &[Todo], halted: bool, cx: &mut Context<Self>) -> AnyElement {
        let done = todos.iter().filter(|x| matches!(x.status, TodoStatus::Completed | TodoStatus::Cancelled)).count();
        // Selesai semua → daftar terlipat sendiri; tugas baru (ada yang belum selesai) → terbuka lagi. Di antaranya pilihan
        // pengguna (klik kepala) dihormati.
        let all_done = done == todos.len();
        if let Some(closed) = auto_closed(self.dock.todos_all_done, all_done) {
            self.dock.todos_closed = closed;
        }
        self.dock.todos_all_done = Some(all_done);
        let open = !self.dock.todos_closed;
        let active = todos.iter().position(|x| x.status == TodoStatus::InProgress);
        let current = active.map(|a| if halted { i.tp("todo.halted", &[("task", &todos[a].content)]) } else { todos[a].content.clone() }).unwrap_or_else(|| if done == todos.len() { i.t("todo.allDone") } else { String::new() });
        let row = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .w_full()
            .min_h(t.rem(rem::CONTROL_MD))
            .child(div().flex_none().text_color(t.colors.fg_muted).child(icon("list_checks").size(IconSize::Sm)))
            .child(div().flex_none().font_weight(FontWeight(t.ty(crate::theme::H4).weight)).child(i.t("todo.heading")))
            .child(div().flex_none().font_family(t.font_code.clone()).text_size(t.rem(t.ty(crate::theme::SMALL).size)).text_color(t.colors.fg_muted).child(format!("{done}/{}", todos.len())))
            .child(div().flex_1().min_w_0().truncate().small(t).text_color(t.colors.fg_muted).when(open, |d| d.invisible()).child(current))
            .child(div().flex_none().text_color(t.colors.fg_muted).child(icon(if open { "chevron_up" } else { "chevron_down" }).size(IconSize::Sm)));
        let frac = if todos.is_empty() { 0. } else { done as f32 / todos.len() as f32 };
        // Bilah progres di bawah judul, di dalam pembungkus yang bisa diklik (buka/tutup): latar kepala ikut membungkusnya.
        let head = div()
            .id("todos-head")
            .flex()
            .flex_col()
            .gap(t.space(1))
            .w_full()
            .px(t.space(3))
            .py(t.space(2))
            .cursor_pointer()
            .rounded_t(self.stack_top_radius(t, rem::RADIUS_LG))
            .hover(|s| s.bg(t.colors.hover))
            .on_click(cx.listener(|s, _, _, cx| {
                s.dock.todos_closed = !s.dock.todos_closed;
                cx.notify();
            }))
            .child(row)
            .child(progress_bar(t, frac));
        let top_r = self.stack_top_radius(t, rem::RADIUS_LG);
        let mut card = self.stack_card(t)
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded_t(top_r)
            .child(head);
        if open {
            let item_r = t.inner_radius(rem::RADIUS_LG, rem::SPACE[1]);
            let mut list = div().id("todos-list").flex().flex_col().max_h(t.rem(14.)).overflow_y_scroll().p(t.space(1));
            for (n, x) in todos.iter().enumerate() {
                let st = x.status;
                let ip = st == TodoStatus::InProgress;
                let paused = ip && halted;
                let mark = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(t.rem(rem::ICON_MD))
                    .mt(px(2.))
                    .rounded_full()
                    .border_1()
                    .border_color(match st {
                        TodoStatus::Completed | TodoStatus::Cancelled => gpui::transparent_black(),
                        TodoStatus::InProgress => t.colors.fg_muted,
                        TodoStatus::Pending => t.colors.border_strong,
                    })
                    .when(st == TodoStatus::Completed, |d| d.bg(t.colors.active))
                    .text_color(if st == TodoStatus::Pending { t.colors.fg_muted } else { t.colors.fg })
                    .child(match st {
                        TodoStatus::Completed => icon("check").size(IconSize::Sm).into_any_element(),
                        TodoStatus::Cancelled => icon("x").size(IconSize::Sm).into_any_element(),
                        TodoStatus::InProgress if paused => icon("stop").size(IconSize::Sm).color(t.colors.fg_muted).into_any_element(),
                        TodoStatus::InProgress => working(SharedString::from(format!("todo-w-{n}"))).variant(WorkingVariant::Ripple).size(WorkingSize::Dot).into_any_element(),
                        TodoStatus::Pending => div().into_any_element(),
                    });
                let struck = matches!(st, TodoStatus::Completed | TodoStatus::Cancelled);
                list = list.child(
                    div()
                        .flex()
                        .items_start()
                        .gap(t.space(2))
                        .px(t.space(2))
                        .py(t.space(1))
                        .rounded(item_r)
                        .when(ip, |d| d.bg(t.colors.fg.opacity(0.09)))
                        .text_size(t.rem(t.ty(crate::theme::SMALL).size))
                        .text_color(if ip { t.colors.fg } else { t.colors.fg_muted })
                        .child(mark)
                        .child(div().min_w_0().when(struck, |d| d.text_color(t.colors.fg_subtle).line_through()).child(x.content.clone())),
                );
            }
            card = card.child(list);
        }
        card.into_any_element()
    }
}

/// Letter-spacing: GPUI tidak punya properti jarak huruf; untuk label pendek (mis. .qcard__topic 0.04em) setiap huruf
/// diletakkan sebagai elemen sendiri dengan jarak `em` × ukuran font — hasilnya setara letter-spacing CSS.
pub(super) fn tracked(t: &Theme, text: &str, em: f32) -> AnyElement {
    let size = t.ty(crate::theme::SMALL).size;
    let gap = t.rem(size * em);
    let mut row = div().flex().flex_wrap().small(t).text_color(t.colors.fg_muted);
    for w in text.split(' ') {
        let mut word = div().flex().mr(t.rem(size * 0.3));
        for ch in w.chars() {
            word = word.child(div().mr(gap).child(ch.to_string()));
        }
        row = row.child(word);
    }
    row.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn q(multiple: bool, custom: bool, opts: &[&str]) -> QuestionItem {
        QuestionItem { question: "?".into(), header: String::new(), options: opts.iter().map(|o| QuestionOption { label: o.to_string(), description: String::new() }).collect(), multiple, custom }
    }
    #[test]
    fn lipat_otomatis_saat_selesai_dan_buka_saat_tugas_baru() {
        // pertama kali terlihat: daftar yang sudah selesai langsung terlipat, yang berjalan terbuka
        assert_eq!(auto_closed(None, true), Some(true));
        assert_eq!(auto_closed(None, false), Some(false));
        // selesai di tengah sesi → lipat; tugas baru sesudahnya → buka lagi
        assert_eq!(auto_closed(Some(false), true), Some(true));
        assert_eq!(auto_closed(Some(true), false), Some(false));
        // tanpa perubahan status: pilihan pengguna dibiarkan
        assert_eq!(auto_closed(Some(true), true), None);
        assert_eq!(auto_closed(Some(false), false), None);
    }

    #[test]
    fn jawaban() {
        let req = QuestionRequest { id: "r".into(), session_id: "s".into(), questions: vec![q(false, true, &["a", "b"]), q(true, true, &["x", "y"]), q(false, false, &[])], tool: None };
        let mut qs = QState::default();
        qs.picks.insert(0, vec!["a".into()]);
        qs.picks.insert(1, vec!["x".into(), "y".into()]);
        let a = answers(&req, &qs, |n| if n == 1 { " z ".into() } else if n == 2 { "bebas".into() } else { String::new() });
        assert_eq!(a, vec![vec!["a".to_string()], vec!["x".into(), "y".into(), "z".into()], vec!["bebas".to_string()]]);
        let a = answers(&req, &qs, |n| if n == 0 { "ketik".into() } else { String::new() });
        assert_eq!(a[0], vec!["ketik".to_string()]);
        assert!(a[2].is_empty());
    }
}
