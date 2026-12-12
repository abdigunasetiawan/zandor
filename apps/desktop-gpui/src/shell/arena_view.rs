//! Tampilan Arena (ADR-090) di panel Chat: riwayat prompt, grid sel peserta (status, langkah terakhir, metrik, diff,
//! hasil cek, server yang berjalan, izin/pertanyaan), peringkat (perintah cek, biaya, Selesaikan…), composer
//! "Kirim ke: Semua / peserta" dengan lampiran, dan dialog Selesaikan (gabungkan pemenang / simpan semua / buang semua).
//! Judul Arena sudah tampil di tab sesi, jadi tidak diulang di sini.
use crate::core::arena::{fmt_cost_ui, fmt_secs, ranking_markdown, reconstruct_prompts, Arena, ArenaOutcome, ArenaStatus, ArenaStore, Participant, RankRow};
use crate::core::attachments::{attachment_from_path, FileAttachment};
use crate::core::chat_store::ChatStore;
use crate::core::orchestrator::{DelegatedTask, OrchestratorStore, TaskStatus};
use crate::core::types::PermissionReply;
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{
    banner, button, icon, icon_button, select, surface, BannerTone, ButtonVariant, ControlSize, IconSize, InputSubmit, SurfaceKind, TextInput, ToastInput,
    ToastTone, Toasts, TypeExt,
};
use gpui::{div, prelude::*, AnyElement, App, ClipboardItem, Context, Entity, FontWeight, IntoElement, SharedString, Window};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// Sisa memori fisik (byte) yang dianggap kritis: server + browser headless peserta bisa menghabiskannya dan Windows
/// lalu menutup aplikasi secara paksa.
const LOW_MEMORY: u64 = 1_536 * 1024 * 1024;
/// Selang pembaruan daftar server peserta & sisa memori.
const POLL: Duration = Duration::from_secs(3);

/// Server (background job) yang berjalan di worktree peserta: `(id job, nama, port)`.
type Servers = Vec<(String, String, Vec<u16>)>;

struct FinishState {
    _modal: crate::ui::ModalGuard,
    choice: SharedString,
    winner: SharedString,
    busy: bool,
    err: Option<String>,
}

/// Tampilan Arena terakhir yang dibuat (hanya untuk kait uji `dev_probe`).
pub(crate) struct DevArenaView(pub gpui::WeakEntity<ArenaView>);
impl gpui::Global for DevArenaView {}

pub struct ArenaView {
    arena_id: String,
    input: Entity<TextInput>,
    /// Sasaran composer: kosong = semua peserta, atau id peserta.
    target: SharedString,
    width: f32,
    finish: Option<FinishState>,
    /// Peserta yang keluaran ceknya dibuka.
    open_output: HashSet<String>,
    ticking: bool,
    sending: bool,
    /// Sedang mengulang pembersihan worktree yang tertinggal.
    cleaning: bool,
    /// Kolom ubah perintah cek (terbuka dari bagian Peringkat atau banner draft).
    check_edit: Option<Entity<TextInput>>,
    /// Lampiran composer (gambar/berkas) untuk prompt berikutnya.
    files: Vec<FileAttachment>,
    /// Riwayat prompt dibuka penuh.
    show_history: bool,
    /// Server yang berjalan per peserta (diperbarui berkala).
    servers: HashMap<String, Servers>,
    /// Sisa memori fisik (byte) bila di bawah ambang kritis.
    low_memory: Option<u64>,
    scroll: gpui::ScrollHandle,
    /// Skill yang tersedia untuk project Arena: (nama, deskripsi).
    skills: Vec<(String, String)>,
    /// Folder project Arena (untuk saran `@berkas`).
    project_dir: String,
    /// Saran `/skill` & `@berkas` (sama dengan composer chat).
    sug: SugState,
}

/// Butir saran composer Arena.
#[derive(Clone)]
struct SugEntry {
    label: String,
    hint: Option<String>,
    desc: Option<String>,
    icon: &'static str,
    /// Teks pengganti token (`/nama` atau `@path`).
    insert: String,
    skill: bool,
}

#[derive(Default)]
struct SugState {
    active: usize,
    /// Token yang ditutup dengan Esc (`jenis:posisi`).
    dismissed: Option<String>,
    /// Token pilihan yang disorot sebagai badge: (teks, skill?).
    picked: Vec<(String, bool)>,
    /// Hasil pencarian berkas terakhir: (kueri, hasil).
    found: Option<(String, Result<Vec<String>, String>)>,
    find_req: Option<String>,
    scroll: gpui::ScrollHandle,
    reveal: bool,
}

/// Batas butir saran yang dirender.
const MAX_SUG: usize = 60;

fn now_ms() -> f64 {
    crate::core::projects::now_ms()
}

fn fmt_tokens(n: f64) -> String {
    if n >= 1_000_000. {
        format!("{:.1}M", n / 1_000_000.)
    } else if n >= 1_000. {
        format!("{:.1}k", n / 1_000.)
    } else {
        format!("{}", n as u64)
    }
}

fn open_session(key: String, sid: String, cx: &mut App) {
    crate::core::projects::ProjectStore::global(cx).update(cx, |s, cx| s.select(Some(key), Some(sid), cx));
}

fn toast(tone: ToastTone, title: String, desc: Option<String>, cx: &mut App) {
    Toasts::show(ToastInput { title: title.into(), description: desc.filter(|d| !d.trim().is_empty()).map(Into::into), tone, timeout_ms: None, action: None }, cx);
}

/// Kunci teks ramah untuk error teknis yang dikenal (koneksi ke engine, batas pemakaian), atau `None`.
fn error_summary(e: &str) -> Option<&'static str> {
    let l = e.to_lowercase();
    if ["forcibly closed", "connection refused", "connection reset", "os error 10054", "os error 10061", "engine belum siap", "engine tidak kunjung siap"].iter().any(|k| l.contains(k)) {
        Some("arena.err.connection")
    } else if l.contains("rate limit") || l.contains("429") || l.contains("quota") {
        Some("arena.err.limit")
    } else {
        None
    }
}

/// Status tampilan peserta (gabungan status tugas dan keadaan pendaftaran).
fn cell_status(p: &Participant, task: Option<&DelegatedTask>) -> TaskStatus {
    match task {
        Some(t) => t.status,
        None if p.error.is_some() => TaskStatus::Failed,
        None => TaskStatus::Pending,
    }
}

impl ArenaView {
    pub fn new(arena_id: String, cx: &mut Context<Self>) -> Self {
        let i = cx.global::<I18n>().clone();
        let input = cx.new(|cx| {
            let mut ti = TextInput::new(cx, i.t("arena.composer.ph"));
            ti.multiline = true;
            ti.wrap = true;
            ti
        });
        cx.subscribe(&input, |s, _, e: &InputSubmit, cx| s.send(e.0.to_string(), cx)).detach();
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&input, |s, _, e: &crate::ui::InputNav, cx| s.on_nav(*e, cx)).detach();
        // Berkas/gambar yang ditempel (Ctrl+V dari File Explorer, tangkapan layar) menjadi lampiran.
        input.update(cx, |i, _| i.files_paste = true);
        cx.subscribe(&input, |s, _, e: &crate::ui::InputPasteFiles, cx| {
            s.attach_paths(&e.paths, cx);
            for (mime, bytes) in &e.images {
                let ext = mime.strip_prefix("image/").unwrap_or("png");
                let mut n = 1;
                while s.files.iter().any(|f| f.filename.as_deref() == Some(format!("gambar-{n}.{ext}").as_str())) {
                    n += 1;
                }
                s.add_file(FileAttachment { mime: mime.clone(), url: format!("data:{mime};base64,{}", crate::core::gradient::b64_encode(bytes)), filename: Some(format!("gambar-{n}.{ext}")) }, cx);
            }
        })
        .detach();
        cx.observe(&ArenaStore::global(cx), |_, _, cx| cx.notify()).detach();
        if let Some(o) = OrchestratorStore::try_global(cx) {
            cx.observe(&o, |_, _, cx| cx.notify()).detach();
        }
        cx.observe(&ChatStore::global(cx), |_, _, cx| cx.notify()).detach();
        if super::dev_probe::enabled() {
            cx.set_global(DevArenaView(cx.entity().downgrade()));
        }
        let me = Self {
            arena_id,
            input,
            target: "".into(),
            width: 0.,
            finish: None,
            open_output: HashSet::new(),
            ticking: false,
            sending: false,
            cleaning: false,
            check_edit: None,
            files: vec![],
            show_history: false,
            servers: HashMap::new(),
            low_memory: None,
            scroll: gpui::ScrollHandle::new(),
            skills: vec![],
            project_dir: String::new(),
            sug: SugState::default(),
        };
        me.start_poll(cx);
        me.load_skills(cx);
        me
    }

    /// Perbarui berkala daftar server peserta (dibaca dari berkas job) dan sisa memori, di thread latar.
    fn start_poll(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            let Ok(wts) = this.update(cx, |s, cx| {
                ArenaStore::global(cx).read(cx).arena(&s.arena_id).cloned().map(|a| ArenaStore::worktrees(&a, None, cx)).unwrap_or_default()
            }) else {
                break;
            };
            let (servers, low) = cx
                .background_spawn(async move {
                    let servers: HashMap<String, Servers> =
                        wts.into_iter().map(|(pid, w)| (pid, super::jobs_panel::running_under(&w))).filter(|(_, v)| !v.is_empty()).collect();
                    let low = crate::core::sysmon::snapshot().map(|s| s.mem_total.saturating_sub(s.system.mem)).filter(|&free| free > 0 && free < LOW_MEMORY);
                    (servers, low)
                })
                .await;
            let alive = this.update(cx, |s, cx| {
                if s.servers != servers || s.low_memory.is_some() != low.is_some() {
                    s.servers = servers;
                    s.low_memory = low;
                    cx.notify();
                }
            });
            if alive.is_err() {
                break;
            }
            cx.background_executor().timer(POLL).await;
        })
        .detach();
    }

    /// Muat daftar skill (skill Zandor project + global) di thread latar.
    fn load_skills(&self, cx: &mut Context<Self>) {
        let pid = ArenaStore::global(cx).read(cx).arena(&self.arena_id).map(|a| a.project_id.clone()).unwrap_or_default();
        let dir = crate::core::projects::ProjectStore::global(cx).read(cx).projects.iter().find(|p| p.id == pid).map(|p| p.path.clone()).unwrap_or_default();
        cx.spawn(async move |this, cx| {
            let list = cx.background_spawn(async move { crate::core::arena::arena_skills(&dir).into_iter().map(|s| (s.name, s.description)).collect::<Vec<_>>() }).await;
            this.update(cx, |s, cx| {
                s.skills = list;
                cx.notify();
            })
            .ok();
        })
        .detach();
        self.project_dir_set(cx);
    }

    fn project_dir_set(&self, cx: &mut Context<Self>) {
        let pid = ArenaStore::global(cx).read(cx).arena(&self.arena_id).map(|a| a.project_id.clone()).unwrap_or_default();
        let dir = crate::core::projects::ProjectStore::global(cx).read(cx).projects.iter().find(|p| p.id == pid).map(|p| p.path.clone()).unwrap_or_default();
        cx.spawn(async move |this, cx| {
            this.update(cx, |s, _| s.project_dir = dir).ok();
        })
        .detach();
    }

    // ---------- saran `/skill` & `@berkas` ----------

    /// Saran untuk token di kursor: `(token, butir, status)`. `/` hanya di awal prompt (skill), `@` berkas project.
    fn suggest(&mut self, cx: &mut Context<Self>) -> Option<(crate::core::composer::ComposerToken, Vec<SugEntry>, Option<String>)> {
        use crate::core::composer::{active_token, rank_by_query, TokenKind};
        let (text, caret) = {
            let inp = self.input.read(cx);
            (inp.text().to_string(), inp.caret())
        };
        let Some(token) = active_token(&text, caret) else {
            self.sug.dismissed = None;
            return None;
        };
        if self.sug.picked.iter().any(|(p, _)| text.get(token.start..token.end) == Some(p.as_str())) {
            return None;
        }
        if self.sug.dismissed.as_deref() == Some(&format!("{:?}:{}", token.kind, token.start)) {
            return None;
        }
        let i = cx.global::<I18n>().clone();
        match token.kind {
            TokenKind::Slash if token.start == 0 => {
                let all: Vec<SugEntry> = self
                    .skills
                    .iter()
                    .map(|(n, d)| SugEntry { label: format!("/{n}"), hint: None, desc: (!d.is_empty()).then(|| d.clone()), icon: "brain", insert: format!("/{n}"), skill: true })
                    .collect();
                let entries = rank_by_query(&all, &token.query, |e| e.label.trim_start_matches('/').to_string());
                let status = entries.is_empty().then(|| i.t("arena.skill.empty"));
                Some((token, entries, status))
            }
            TokenKind::Slash => None,
            TokenKind::Mention => {
                if self.project_dir.is_empty() {
                    return Some((token, vec![], Some(i.t("mention.noRoot"))));
                }
                let q = token.query.clone();
                match self.sug.found.as_ref().filter(|(fq, _)| *fq == q).map(|(_, r)| r.clone()) {
                    None => {
                        if self.sug.find_req.as_deref() != Some(q.as_str()) {
                            self.sug.find_req = Some(q.clone());
                            let root = self.project_dir.clone();
                            cx.spawn(async move |this, cx| {
                                cx.background_executor().timer(Duration::from_millis(120)).await;
                                let still = this.update(cx, |s, _| s.sug.find_req.as_deref() == Some(q.as_str())).unwrap_or(false);
                                if !still {
                                    return;
                                }
                                let q2 = q.clone();
                                let res = cx.background_spawn(async move { crate::core::local_fs::find_files(&root, &q2, 30) }).await;
                                this.update(cx, |s, cx| {
                                    s.sug.found = Some((q, Ok(res)));
                                    cx.notify();
                                })
                                .ok();
                            })
                            .detach();
                        }
                        Some((token, vec![], Some(i.t("mention.loading"))))
                    }
                    Some(Err(e)) => Some((token, vec![], Some(i.tp("mention.error", &[("error", &e)])))),
                    Some(Ok(paths)) => {
                        let entries: Vec<SugEntry> = paths
                            .iter()
                            .map(|p| {
                                let clean = p.replace('\\', "/").trim_end_matches('/').to_string();
                                let (dir, base) = match clean.rfind('/') {
                                    Some(c) => (Some(clean[..c].to_string()), clean[c + 1..].to_string()),
                                    None => (None, clean.clone()),
                                };
                                SugEntry { label: base, hint: dir, desc: None, icon: "file", insert: format!("@{clean}"), skill: false }
                            })
                            .collect();
                        let status = entries.is_empty().then(|| i.t("mention.empty"));
                        Some((token, entries, status))
                    }
                }
            }
        }
    }

    fn pick_sug(&mut self, idx: usize, cx: &mut Context<Self>) {
        let Some((token, entries, _)) = self.suggest(cx) else { return };
        let Some(e) = entries.get(idx).cloned() else { return };
        let text = self.input.read(cx).text().to_string();
        let (next, caret) = crate::core::composer::replace_token(&text, &token, &e.insert);
        self.input.update(cx, |inp, cx| inp.set_text_at(next, caret, cx));
        if !self.sug.picked.iter().any(|(t, _)| *t == e.insert) {
            self.sug.picked.push((e.insert.clone(), e.skill));
        }
        self.sug.active = 0;
        cx.notify();
    }

    fn on_nav(&mut self, nav: crate::ui::InputNav, cx: &mut Context<Self>) {
        use crate::ui::InputNav;
        let Some((token, entries, _)) = self.suggest(cx) else { return };
        let n = entries.len().min(MAX_SUG);
        match nav {
            InputNav::Escape => self.sug.dismissed = Some(format!("{:?}:{}", token.kind, token.start)),
            InputNav::Up | InputNav::Down if n > 0 => {
                let cur = self.sug.active.min(n - 1);
                self.sug.active = if nav == InputNav::Down { (cur + 1) % n } else { (cur + n - 1) % n };
                self.sug.reveal = true;
            }
            InputNav::Enter | InputNav::Tab if n > 0 => {
                let idx = self.sug.active.min(n - 1);
                self.pick_sug(idx, cx);
            }
            _ => {}
        }
        cx.notify();
    }

    /// Sorot token pilihan (`/skill`, `@berkas`) sebagai badge di input, seperti composer chat.
    fn sync_chips(&mut self, cx: &mut Context<Self>) {
        use crate::ui::text_input::ChipIcon;
        let text = self.input.read(cx).text().to_string();
        self.sug.picked.retain(|(t, _)| text.contains(t.as_str()));
        let c = cx.global::<Theme>().colors.clone();
        let mut chips: Vec<SharedString> = vec![];
        let mut tint = std::collections::HashMap::new();
        let mut icons = std::collections::HashMap::new();
        for (tok, skill) in &self.sug.picked {
            let k = SharedString::from(tok.clone());
            chips.push(k.clone());
            let ic = if *skill {
                ChipIcon::Svg("icons/brain.svg".into())
            } else {
                let base = tok.trim_start_matches('@').rsplit('/').next().unwrap_or(tok);
                super::file_icons::file_icon_image(base).map(ChipIcon::Image).unwrap_or_else(|| ChipIcon::Svg("icons/file.svg".into()))
            };
            icons.insert(k.clone(), ic);
            tint.insert(k, if *skill { c.warning } else { c.accent });
        }
        let same = {
            let inp = self.input.read(cx);
            inp.chips == chips && inp.chip_tint == tint && inp.chip_icons.len() == icons.len()
        };
        if !same {
            self.input.update(cx, |i, cx| {
                i.chips = chips;
                i.chip_tint = tint;
                i.chip_icons = icons;
                cx.notify();
            });
        }
    }

    fn render_sug(&mut self, entries: &[SugEntry], status: Option<String>, cx: &mut Context<Self>) -> AnyElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let active = if entries.is_empty() { 0 } else { self.sug.active.min(entries.len().min(MAX_SUG) - 1) };
        let mut list = div().id("asug-list").flex().flex_col().max_h(t.rem(18.)).overflow_y_scroll().track_scroll(&self.sug.scroll).p(t.space(1));
        for (n, e) in entries.iter().enumerate().take(MAX_SUG) {
            let cur = n == active;
            if cur && std::mem::take(&mut self.sug.reveal) {
                self.sug.scroll.scroll_to_item(n);
            }
            list = list.child(
                div()
                    .id(SharedString::from(format!("asug-{n}")))
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .px(t.space(2))
                    .py(t.space(1))
                    .rounded(t.rem(rem::RADIUS_MD))
                    .cursor_pointer()
                    .when(cur, |d| d.bg(t.colors.active))
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if s.sug.active != n {
                            s.sug.active = n;
                            cx.notify();
                        }
                    }))
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |s, _, w, cx| {
                        s.pick_sug(n, cx);
                        s.focus(w, cx);
                    }))
                    .child(div().flex_none().text_color(t.colors.fg_muted).child(icon(e.icon).size(IconSize::Sm)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(div().flex().gap(t.space(2)).min_w_0().child(div().flex_none().child(e.label.clone())).children(e.hint.clone().map(|h| div().truncate().text_color(t.colors.fg_subtle).child(h))))
                            .children(e.desc.clone().map(|d| div().truncate().small(&t).text_color(t.colors.fg_muted).child(d))),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .w_full()
            .border_t_1()
            .border_l_1()
            .border_r_1()
            .border_color(t.colors.border)
            .rounded_t(t.rem(rem::RADIUS_LG))
            .bg(t.colors.raised)
            .overflow_hidden()
            .when(!entries.is_empty(), |d| d.child(list))
            .when(entries.is_empty(), |d| d.children(status.map(|s| div().px(t.space(3)).py(t.space(2)).small(&t).text_color(t.colors.fg_muted).child(s))))
            .child(div().px(t.space(3)).py(t.space(1)).border_t_1().border_color(t.colors.border_soft).small(&t).text_color(t.colors.fg_subtle).child(i.t("composer.suggestHint")))
            .into_any_element()
    }

    /// Tombol skill: sisipkan `/` di awal prompt agar daftar skill terbuka.
    fn start_skill(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).text().to_string();
        if !text.starts_with('/') {
            self.input.update(cx, |inp, cx| inp.set_text_at(format!("/{text}"), 1, cx));
        }
        self.sug.dismissed = None;
        self.focus(w, cx);
        cx.notify();
    }

    fn add_file(&mut self, f: FileAttachment, cx: &mut Context<Self>) {
        if !self.files.iter().any(|x| x.url == f.url) {
            self.files.push(f);
        }
        cx.notify();
    }

    fn attach_paths(&mut self, paths: &[std::path::PathBuf], cx: &mut Context<Self>) {
        for p in paths.iter().filter(|p| p.is_file()) {
            self.add_file(attachment_from_path(&p.to_string_lossy(), false), cx);
        }
    }

    fn pick_files(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions { files: true, directories: false, multiple: true, prompt: None });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                this.update(cx, |s, cx| s.attach_paths(&paths, cx)).ok();
            }
        })
        .detach();
    }

    fn stop_servers(&mut self, pid: Option<&str>, cx: &mut Context<Self>) {
        let Some(arena) = ArenaStore::global(cx).read(cx).arena(&self.arena_id).cloned() else { return };
        let n = ArenaStore::stop_servers(&arena, pid, cx);
        match pid {
            Some(p) => {
                self.servers.remove(p);
            }
            None => self.servers.clear(),
        }
        let i = cx.global::<I18n>().clone();
        toast(ToastTone::Success, i.tp("arena.server.stopped", &[("n", &n.to_string())]), None, cx);
        cx.notify();
    }

    /// Kait uji build debug (`dev_probe`): menjalankan aksi yang sama dengan tombol tampilan tanpa klik.
    pub(crate) fn dev_op(&mut self, op: &str, a1: &str, a2: &str, cx: &mut Context<Self>) -> Result<(), String> {
        let arena = ArenaStore::global(cx).read(cx).arena(&self.arena_id).cloned().ok_or("arena tidak ada")?;
        match op {
            "finish_open" => self.open_finish(&arena, cx),
            "finish_choice" => {
                let f = self.finish.as_mut().ok_or("dialog tertutup")?;
                f.choice = a1.to_string().into();
                if !a2.is_empty() {
                    f.winner = a2.to_string().into();
                }
            }
            "finish_run" => self.run_finish(cx),
            "finish_close" => self.close_finish(cx),
            "output" => {
                if !self.open_output.remove(a1) {
                    self.open_output.insert(a1.to_string());
                }
            }
            "target" => self.target = a1.to_string().into(),
            "text" => self.input.update(cx, |inp, cx| inp.set_text(a1, cx)),
            "allow_all" => self.reply_all(&arena, PermissionReply::Once, cx),
            "history" => self.show_history = !self.show_history,
            "scroll_end" => self.scroll.scroll_to_bottom(),
            "skill" => self.input.update(cx, |inp, cx| inp.set_text_at(a1.to_string(), a1.len(), cx)),
            "send" => {
                let text = self.input.read(cx).text().to_string();
                self.send(text, cx);
            }
            "scroll_top" => self.scroll.set_offset(gpui::point(gpui::px(0.), gpui::px(0.))),
            "attach" => self.attach_paths(&[std::path::PathBuf::from(a1)], cx),
            "edit_check" => {
                let cmd = arena.check_command.clone();
                self.check_edit_open(&cmd, cx);
            }
            _ => return Err(format!("op tidak dikenal: {op}")),
        }
        cx.notify();
        Ok(())
    }

    pub fn arena_id(&self) -> &str {
        &self.arena_id
    }

    /// Fokus kolom composer Arena.
    pub fn focus_handle(&self, cx: &App) -> gpui::FocusHandle {
        gpui::Focusable::focus_handle(self.input.read(cx), cx)
    }

    pub fn focus(&self, w: &mut Window, cx: &mut App) {
        let fh = self.focus_handle(cx);
        fh.focus(w, cx);
    }

    fn send(&mut self, text: String, cx: &mut Context<Self>) {
        let text = text.trim().to_string();
        // Skill dipilih lewat `/nama` di awal prompt (diurai ArenaStore).
        let skill: Option<String> = None;
        if text.is_empty() || self.sending {
            return;
        }
        let files = std::mem::take(&mut self.files);
        let i = cx.global::<I18n>().clone();
        let store = ArenaStore::global(cx);
        let aid = self.arena_id.clone();
        if self.target.is_empty() {
            self.sending = true;
            let orig = text.clone();
            let orig_files = files.clone();
            let task = store.update(cx, |a, cx| a.broadcast(&aid, text, files, skill, cx));
            self.input.update(cx, |inp, cx| inp.set_text("", cx));
            cx.spawn(async move |this, cx| {
                let errs = task.await;
                this.update(cx, |s, cx| {
                    s.sending = false;
                    if !errs.is_empty() {
                        toast(ToastTone::Danger, i.t("arena.err.send"), Some(errs.join("\n")), cx);
                        // Siaran pertama gagal total (Arena kembali ke draft): prompt dikembalikan agar bisa dikirim ulang.
                        let draft = ArenaStore::global(cx).read(cx).arena(&s.arena_id).is_some_and(|a| a.status == crate::core::arena::ArenaStatus::Draft);
                        if draft && s.input.read(cx).text().trim().is_empty() {
                            s.input.update(cx, |inp, cx| inp.set_text(orig, cx));
                            s.files = orig_files;
                        }
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        } else {
            let pid = self.target.to_string();
            let keep = files.clone();
            match store.update(cx, |a, cx| a.send_one(&aid, &pid, text, files, skill, cx)) {
                Ok(()) => self.input.update(cx, |inp, cx| inp.set_text("", cx)),
                Err(e) => {
                    self.files = keep;
                    toast(ToastTone::Danger, i.t("arena.err.send"), Some(e), cx)
                }
            }
        }
        cx.notify();
    }

    fn check_edit_open(&mut self, current: &str, cx: &mut Context<Self>) -> Entity<TextInput> {
        let ph = cx.global::<I18n>().t("arena.new.checkPh");
        let v = current.to_string();
        let e = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.set_text(v, cx);
            ti
        });
        cx.subscribe(&e, |s, _, _: &InputSubmit, cx| s.save_check(cx)).detach();
        self.check_edit = Some(e.clone());
        cx.notify();
        e
    }

    fn edit_check(&mut self, current: &str, w: &mut Window, cx: &mut Context<Self>) {
        let e = self.check_edit_open(current, cx);
        let fh = gpui::Focusable::focus_handle(e.read(cx), cx);
        fh.focus(w, cx);
    }

    fn save_check(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.check_edit.take() else { return };
        let cmd = e.read(cx).text().to_string();
        let aid = self.arena_id.clone();
        ArenaStore::global(cx).update(cx, |a, cx| a.set_check_command(&aid, cmd, cx));
        cx.notify();
    }

    fn ensure_tick(&mut self, active: bool, cx: &mut Context<Self>) {
        if !active || self.ticking {
            return;
        }
        self.ticking = true;
        let aid = self.arena_id.clone();
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_secs(1)).await;
            let go = this.update(cx, |s, cx| {
                let active = ArenaStore::global(cx).read(cx).any_active(&aid, cx);
                if !active {
                    s.ticking = false;
                }
                cx.notify();
                active
            });
            if !matches!(go, Ok(true)) {
                break;
            }
        })
        .detach();
    }

    fn open_finish(&mut self, arena: &Arena, cx: &mut Context<Self>) {
        let rows = ArenaStore::global(cx).read(cx).ranking(&arena.id, cx);
        let winner = rows.iter().find(|r| r.status == TaskStatus::Done).or(rows.first()).map(|r| r.participant_id.clone()).unwrap_or_default();
        self.finish = Some(FinishState { _modal: crate::ui::ModalGuard::new(), choice: "merge".into(), winner: winner.into(), busy: false, err: None });
        cx.notify();
        super::browser::refresh(cx);
    }

    fn close_finish(&mut self, cx: &mut Context<Self>) {
        self.finish = None;
        cx.notify();
        super::browser::refresh(cx);
    }

    fn run_finish(&mut self, cx: &mut Context<Self>) {
        let Some(f) = self.finish.as_mut() else { return };
        if f.busy {
            return;
        }
        let outcome = match f.choice.as_ref() {
            "merge" => ArenaOutcome::Merged { participant: f.winner.to_string() },
            "discard" => ArenaOutcome::Discarded,
            _ => ArenaOutcome::Kept,
        };
        f.busy = true;
        f.err = None;
        let aid = self.arena_id.clone();
        let task = ArenaStore::global(cx).update(cx, |a, cx| a.finish(&aid, outcome, cx));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                let i = cx.global::<I18n>().clone();
                match r {
                    Ok(note) => {
                        s.close_finish(cx);
                        toast(ToastTone::Success, i.t("arena.finish.done"), Some(note), cx);
                    }
                    Err(e) => {
                        // Arena sudah diselesaikan tetapi ada worktree yang belum terhapus: tutup dialog, beri peringatan
                        // (banner di atas grid menyediakan "Coba bersihkan lagi").
                        let finished = ArenaStore::global(cx).read(cx).arena(&s.arena_id).is_some_and(|a| a.status == crate::core::arena::ArenaStatus::Finished);
                        if finished {
                            s.close_finish(cx);
                            toast(ToastTone::Warning, i.t("arena.cleanup.title"), Some(e), cx);
                        } else if let Some(f) = s.finish.as_mut() {
                            f.busy = false;
                            f.err = Some(e);
                        }
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    fn retry_cleanup(&mut self, cx: &mut Context<Self>) {
        if self.cleaning {
            return;
        }
        self.cleaning = true;
        let aid = self.arena_id.clone();
        let task = ArenaStore::global(cx).update(cx, |a, cx| a.retry_cleanup(&aid, cx));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.cleaning = false;
                let i = cx.global::<I18n>().clone();
                match r {
                    Ok(()) => toast(ToastTone::Success, i.t("arena.cleanup.done"), None, cx),
                    Err(e) => toast(ToastTone::Warning, i.t("arena.cleanup.title"), Some(e), cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Setujui (atau tolak) semua izin yang menunggu di seluruh peserta.
    fn reply_all(&mut self, arena: &Arena, reply: PermissionReply, cx: &mut Context<Self>) {
        let chat = ChatStore::global(cx);
        let mut items = vec![];
        for p in &arena.participants {
            let Some(sid) = &p.child_session_id else { continue };
            if let Some(st) = chat.read(cx).sessions.get(sid) {
                for r in &st.permissions {
                    items.push((sid.clone(), r.id.clone()));
                }
            }
        }
        chat.update(cx, |c, cx| {
            for (sid, rid) in items {
                c.reply_permission(&sid, &rid, reply, cx);
            }
        });
    }

    fn status_text(i: &I18n, p: &Participant, task: Option<&DelegatedTask>, arena: &Arena, starting: bool) -> String {
        if let Some(e) = &p.error {
            return e.clone();
        }
        match task {
            None if starting => i.t("arena.cell.registering"),
            None if arena.status == ArenaStatus::Draft => i.t("arena.cell.waitingPrompt"),
            None => i.t("arena.cell.notRegistered"),
            Some(t) if p.budget_stopped && t.status == TaskStatus::Cancelled => i.t("arena.cell.budgetStopped"),
            Some(t) => i.t(&format!("orch.status.{}", t.status.as_str())),
        }
    }

    fn cell(&self, t: &Theme, i: &I18n, arena: &Arena, p: &Participant, cx: &mut Context<Self>) -> AnyElement {
        let store = ArenaStore::global(cx);
        let orch = OrchestratorStore::try_global(cx);
        let task = p.task_id.as_ref().and_then(|tid| orch.as_ref().and_then(|o| o.read(cx).task_by_id(tid)));
        let status = cell_status(p, task.as_ref());
        let starting = store.read(cx).is_starting(&arena.id);
        let evaluating = store.read(cx).is_evaluating(&arena.id, &p.id);
        let metrics = ArenaStore::metrics(p, cx).unwrap_or_default();
        let (perms, questions) = p
            .child_session_id
            .as_ref()
            .and_then(|sid| ChatStore::global(cx).read(cx).sessions.get(sid).map(|st| (st.permissions.clone(), st.questions.clone())))
            .unwrap_or_default();
        let running = status == TaskStatus::Running;
        let logo = super::widgets::model_logo_sized(t, cx, Some(&p.provider_id), Some(&p.model_id), &p.provider_name, running, &format!("arl-{}", p.id), rem::ICON_MD);
        let engine = super::arena_dialog::engine_label(i, &p.provider_id, &p.provider_name);
        let head = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .min_w_0()
            .child(logo)
            .child(div().flex_1().min_w_0().flex().items_baseline().gap(t.space(2)).child(div().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(p.display_name())).child(div().flex_none().small(t).text_color(t.colors.fg_muted).child(engine)))
            .when(p.assisted, |d| {
                d.child(
                    div()
                        .id(SharedString::from(format!("arc-as-{}", p.id)))
                        .flex_none()
                        .px(t.space(2))
                        .rounded_full()
                        .bg(t.colors.hover)
                        .small(t)
                        .text_color(t.colors.fg_muted)
                        .tooltip(crate::ui::tooltip::text_tooltip(i.t("arena.cell.assistedTip").into()))
                        .child(i.t("arena.cell.assisted")),
                )
            })
            // Draft (belum ada tugas, belum didaftarkan): tanpa indikator kerja agar tidak tampak sedang berjalan.
            .when(task.is_some() || p.error.is_some() || (starting && p.task_id.is_none()), |d| d.child(super::sidebar::task_dot(t, i, status, &format!("arc-{}-{}", arena.id, p.id))));
        // Langkah terakhir (atau status bila belum ada aktivitas).
        let (step_icon, step_text) = match (&metrics.last_step, status.is_active()) {
            (Some(s), _) => (metrics.last_step_icon, task.as_ref().and_then(|t| t.worktree.as_ref()).map(|w| crate::core::arena::relative_to_worktree(s, &w.path)).unwrap_or_else(|| s.clone())),
            (None, true) if metrics.last_step_icon == "brain" => ("brain", i.t("arena.cell.thinking")),
            _ => ("info", Self::status_text(i, p, task.as_ref(), arena, starting)),
        };
        let step_color = if p.error.is_some() || task.as_ref().is_some_and(|t| t.status == TaskStatus::Failed) { t.colors.danger } else { t.colors.fg_muted };
        let err_text = task.as_ref().and_then(|t| t.error.clone());
        let step = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .min_w_0()
            .small(t)
            .text_color(step_color)
            .child(icon(step_icon).size(IconSize::Sm).color(step_color))
            .child(div().flex_1().min_w_0().truncate().child(step_text));
        // Metrik: waktu · giliran · token · biaya.
        let secs = task.as_ref().map(|t| ((t.finished_at.unwrap_or_else(now_ms) - t.created_at).max(0.) / 1000.) as u64);
        let mut metric_parts: Vec<String> = vec![];
        if let Some(s) = secs {
            metric_parts.push(fmt_secs(s));
        }
        if metrics.turns > 0 {
            metric_parts.push(i.tp("arena.cell.turns", &[("n", &metrics.turns.to_string())]));
        }
        if metrics.tokens > 0. {
            metric_parts.push(i.tp("arena.cell.tokens", &[("n", &fmt_tokens(metrics.tokens))]));
        }
        if let Some(c) = metrics.cost {
            metric_parts.push(fmt_cost_ui(c));
        }
        let metrics_row = (!metric_parts.is_empty()).then(|| div().small(t).font_family(t.font_code.clone()).text_color(t.colors.fg_subtle).truncate().child(metric_parts.join(" · ")));
        // Diff + hasil cek.
        let diff = p.diff.as_ref().map(|d| {
            if d.files == 0 {
                // Tidak ada berkas yang berubah: tanda jelas, bukan "+0 −0 0 berkas".
                return div()
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .small(t)
                    .text_color(t.colors.warning)
                    .child(icon("diff").size(IconSize::Sm).color(t.colors.warning))
                    .child(i.t("arena.cell.noChanges"));
            }
            div()
                .flex()
                .items_center()
                .gap(t.space(1))
                .small(t)
                .font_family(t.font_code.clone())
                .child(icon("diff").size(IconSize::Sm).color(t.colors.fg_muted))
                .child(div().text_color(t.colors.success).child(format!("+{}", d.added)))
                .child(div().text_color(t.colors.danger).child(format!("−{}", d.removed)))
                .child(div().text_color(t.colors.fg_muted).child(i.tp("arena.cell.files", &[("n", &d.files.to_string())])))
        });
        let output_open = self.open_output.contains(&p.id);
        let check_chip = if evaluating {
            Some(div().flex().items_center().gap(t.space(1)).small(t).text_color(t.colors.fg_muted).child(crate::ui::spinner(IconSize::Sm)).child(i.t(if arena.check_command.is_empty() { "arena.cell.measuring" } else { "arena.cell.checking" })).into_any_element())
        } else {
            p.check.as_ref().map(|c| {
                let (label, color) = if c.ok { (i.t("arena.cell.checkOk"), t.colors.success) } else if c.timed_out { (i.t("arena.cell.checkTimeout"), t.colors.warning) } else { (i.t("arena.cell.checkFail"), t.colors.danger) };
                let pid = p.id.clone();
                div()
                    .id(SharedString::from(format!("arc-ck-{}", p.id)))
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .px(t.space(2))
                    .rounded_full()
                    .bg(t.colors.hover)
                    .cursor_pointer()
                    .small(t)
                    .text_color(color)
                    .tooltip(crate::ui::tooltip::text_tooltip(format!("{} · {}", arena.check_command, c.summary).into()))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if !s.open_output.remove(&pid) {
                            s.open_output.insert(pid.clone());
                        }
                        cx.notify();
                    }))
                    .child(icon(if c.ok { "check" } else { "triangle_alert" }).size(IconSize::Sm).color(color))
                    .child(label)
                    .child(icon(if output_open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm).color(t.colors.fg_muted))
                    .into_any_element()
            })
        };
        let evidence = (diff.is_some() || check_chip.is_some()).then(|| div().flex().flex_wrap().items_center().gap(t.space(3)).children(diff).children(check_chip));
        let output = (output_open).then(|| p.check.as_ref()).flatten().map(|c| {
            surface(t, SurfaceKind::Inset)
                .id(SharedString::from(format!("arc-out-{}", p.id)))
                .max_h(t.rem(12.))
                .overflow_y_scroll()
                .p(t.space(2))
                .small(t)
                .font_family(t.font_code.clone())
                .text_color(t.colors.fg_muted)
                .child(if c.output.trim().is_empty() { c.summary.clone() } else { c.output.clone() })
        });
        // Izin & pertanyaan yang menunggu.
        let perm_card = perms.first().cloned().map(|r| {
            let sid = r.session_id.clone();
            let (s1, s2, rid1, rid2) = (sid.clone(), sid, r.id.clone(), r.id.clone());
            // Alasan ramah (sama dengan dok izin) + target ringkas; nama izin teknis hanya di tooltip.
            let reason = crate::core::composer::permission_risk(&r).map(|k| i.t(&format!("chat.risk.{k}")));
            let target = if r.patterns.is_empty() { r.permission.clone() } else { r.patterns.join(", ") };
            let tech = format!("{} · {}", r.permission, r.patterns.join(", "));
            surface(t, SurfaceKind::Inset)
                .flex()
                .flex_col()
                .gap(t.space(2))
                .p(t.space(2))
                .child(div().flex().items_center().gap(t.space(2)).small(t).child(icon("shield").size(IconSize::Sm).color(t.colors.warning)).child(div().flex_1().min_w_0().font_weight(FontWeight::MEDIUM).child(i.tp("arena.cell.permission", &[("n", &perms.len().to_string())]))))
                .children(reason.map(|x| div().small(t).text_color(t.colors.fg).child(x)))
                .child(
                    div()
                        .id(SharedString::from(format!("arc-pt-{}", p.id)))
                        .small(t)
                        .font_family(t.font_code.clone())
                        .text_color(t.colors.fg_muted)
                        .truncate()
                        .tooltip(crate::ui::tooltip::text_tooltip(tech.into()))
                        .child(target),
                )
                .child(
                    div()
                        .flex()
                        .gap(t.space(2))
                        .child(button(SharedString::from(format!("arc-allow-{}", p.id))).label(i.t("arena.cell.allow")).size(ControlSize::Sm).variant(ButtonVariant::Solid).on_click(move |_, _, cx| {
                            ChatStore::global(cx).update(cx, |c, cx| c.reply_permission(&s1, &rid1, PermissionReply::Once, cx));
                        }))
                        .child(button(SharedString::from(format!("arc-deny-{}", p.id))).label(i.t("arena.cell.deny")).size(ControlSize::Sm).on_click(move |_, _, cx| {
                            ChatStore::global(cx).update(cx, |c, cx| c.reply_permission(&s2, &rid2, PermissionReply::Reject, cx));
                        })),
                )
        });
        let q_card = (perms.is_empty()).then(|| questions.first().cloned()).flatten().map(|q| {
            let text = q.questions.first().map(|x| x.question.clone()).unwrap_or_default();
            let (k, s) = (arena.project_id.clone(), q.session_id.clone());
            surface(t, SurfaceKind::Inset)
                .flex()
                .items_center()
                .gap(t.space(2))
                .p(t.space(2))
                .child(icon("chat").size(IconSize::Sm).color(t.colors.warning))
                .child(div().flex_1().min_w_0().small(t).truncate().child(i.tp("arena.cell.question", &[("q", &text)])))
                .child(button(SharedString::from(format!("arc-ans-{}", p.id))).label(i.t("arena.cell.answer")).size(ControlSize::Sm).on_click(move |_, _, cx| open_session(k.clone(), s.clone(), cx)))
        });
        // Error ringkas satu baris (tanpa URL/kode teknis); teks lengkap di tooltip.
        let err_line = err_text.filter(|_| status == TaskStatus::Failed).map(|e| {
            let summary = error_summary(&e).map(|k| i.t(k)).unwrap_or_else(|| e.lines().next().unwrap_or("").to_string());
            div()
                .id(SharedString::from(format!("arc-err-{}", p.id)))
                .flex()
                .items_center()
                .gap(t.space(2))
                .min_w_0()
                .small(t)
                .text_color(t.colors.danger)
                .tooltip(crate::ui::tooltip::text_tooltip(e.into()))
                .child(icon("triangle_alert").size(IconSize::Sm).color(t.colors.danger))
                .child(div().flex_1().min_w_0().truncate().child(summary))
        });
        // Server (dev server/preview) yang dijalankan peserta: buka di Browser atau hentikan.
        let server_row = self.servers.get(&p.id).filter(|v| !v.is_empty()).map(|v| {
            let ports: Vec<u16> = v.iter().flat_map(|(_, _, ps)| ps.iter().copied()).collect();
            let names = v.iter().map(|(_, n, _)| n.clone()).collect::<Vec<_>>().join(", ");
            let label = match ports.first() {
                Some(_) => i.tp("arena.server.running", &[("ports", &ports.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", "))]),
                None => i.t("arena.server.runningNoPort"),
            };
            let pid = p.id.clone();
            let me = cx.entity().downgrade();
            div()
                .id(SharedString::from(format!("arc-srv-{}", p.id)))
                .flex()
                .items_center()
                .gap(t.space(2))
                .min_w_0()
                .small(t)
                .text_color(t.colors.fg_muted)
                .tooltip(crate::ui::tooltip::text_tooltip(names.into()))
                .child(icon("server").size(IconSize::Sm).color(t.colors.success))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .children(ports.first().copied().map(|port| {
                    button(SharedString::from(format!("arc-srv-open-{}", p.id)))
                        .label(i.t("arena.server.openShort"))
                        .leading_icon("globe")
                        .size(ControlSize::Sm)
                        .tooltip_text(i.tp("arena.server.open", &[("port", &port.to_string())]))
                        .on_click(move |_, _, cx| super::layout::open_in_zandor_browser(format!("http://localhost:{port}"), cx))
                }))
                .child(button(SharedString::from(format!("arc-srv-stop-{}", p.id))).label(i.t("arena.server.stopShort")).size(ControlSize::Sm).tooltip_text(i.t("arena.server.stop")).on_click(move |_, _, cx| {
                    me.update(cx, |s, cx| s.stop_servers(Some(&pid), cx)).ok();
                }))
        });
        // Aksi.
        let mut actions = div().flex().flex_wrap().items_center().gap(t.space(1));
        if let Some(sid) = p.child_session_id.clone() {
            let k = arena.project_id.clone();
            actions = actions.child(button(SharedString::from(format!("arc-open-{}", p.id))).label(i.t("arena.cell.open")).leading_icon("external_link").size(ControlSize::Sm).on_click(move |_, _, cx| open_session(k.clone(), sid.clone(), cx)));
        }
        if p.task_id.is_some() && arena.status != ArenaStatus::Finished {
            let pid: SharedString = p.id.clone().into();
            let me = cx.entity().downgrade();
            actions = actions.child(
                button(SharedString::from(format!("arc-to-{}", p.id)))
                    .label(i.t("arena.cell.sendHere"))
                    .leading_icon("arrow_up")
                    .size(ControlSize::Sm)
                    .pressed(self.target == pid)
                    .on_click(move |_, w, cx| {
                        let pid = pid.clone();
                        me.update(cx, |s, cx| {
                            s.target = if s.target == pid { "".into() } else { pid };
                            s.focus(w, cx);
                            cx.notify();
                        })
                        .ok();
                    }),
            );
        }
        if task.as_ref().is_some_and(|t| t.status.is_active()) {
            let (aid, pid) = (arena.id.clone(), p.id.clone());
            // Berlabel + ikon terisi: ikon kotak garis saja mirip checkbox.
            actions = actions.child(button(SharedString::from(format!("arc-stop-{}", p.id))).label(i.t("arena.cell.stop")).leading_icon("stop_filled").size(ControlSize::Sm).on_click(move |_, _, cx| {
                ArenaStore::global(cx).update(cx, |a, cx| a.stop(&aid, Some(&pid), cx));
            }));
        }
        if task.as_ref().is_some_and(|t| t.status.is_terminal() && t.worktree.is_some()) && !evaluating && arena.status != ArenaStatus::Finished {
            let (aid, pid) = (arena.id.clone(), p.id.clone());
            actions = actions.child(icon_button(SharedString::from(format!("arc-re-{}", p.id)), "refresh", i.t("arena.cell.recheck")).size(ControlSize::Sm).variant(ButtonVariant::Outline).on_click(move |_, _, cx| {
                ArenaStore::global(cx).update(cx, |a, cx| a.rerun_check(&aid, &pid, cx));
            }));
        }
        surface(t, SurfaceKind::Chrome)
            .id(SharedString::from(format!("arc-cell-{}", p.id)))
            .flex()
            .flex_col()
            .gap(t.space(2))
            .p(t.space(3))
            .min_w_0()
            .min_h(t.rem(9.))
            .when(self.target.as_ref() == p.id, |d| d.bg(t.colors.active))
            .child(head)
            .child(step)
            .children(metrics_row)
            .children(evidence)
            .children(server_row)
            .children(output)
            .children(perm_card)
            .children(q_card)
            .children(err_line)
            .child(div().flex_1())
            .child(actions)
            .into_any_element()
    }

    /// Baris perintah cek: teks + tombol ubah, atau kolom ubah bila sedang diedit.
    fn check_line(&self, t: &Theme, i: &I18n, arena: &Arena, cx: &mut Context<Self>) -> AnyElement {
        if let Some(e) = self.check_edit.clone() {
            return div()
                .flex()
                .items_center()
                .gap(t.space(2))
                .child(div().w(t.rem(18.)).child(e))
                .child(button("arena-check-cancel").label(i.t("ui.cancel")).match_input().on_click(cx.listener(|s, _, _, cx| {
                    s.check_edit = None;
                    cx.notify();
                })))
                .child(button("arena-check-save").label(i.t("sb.save")).variant(ButtonVariant::Solid).match_input().on_click(cx.listener(|s, _, _, cx| s.save_check(cx))))
                .into_any_element();
        }
        let text = if arena.check_command.is_empty() { i.t("arena.head.noCheck") } else { i.tp("arena.head.check", &[("cmd", &arena.check_command)]) };
        let finished = arena.status == ArenaStatus::Finished;
        let cmd = arena.check_command.clone();
        div()
            .flex()
            .items_center()
            .gap(t.space(1))
            .min_w_0()
            .small(t)
            .text_color(t.colors.fg_muted)
            .child(div().min_w_0().truncate().child(text))
            .when(!finished, |d| {
                d.child(
                    icon_button("arena-edit-check", "edit", i.t("arena.head.editCheck"))
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .tooltip_text(i.t("arena.head.editCheckDesc"))
                        .on_click(cx.listener(move |s, _, w, cx| s.edit_check(&cmd, w, cx))),
                )
            })
            .into_any_element()
    }

    fn ranking_table(&self, t: &Theme, i: &I18n, arena: &Arena, rows: &[RankRow], active: bool, cx: &mut Context<Self>) -> AnyElement {
        let md = ranking_markdown(&arena.title, rows);
        let store = ArenaStore::global(cx);
        let (cost, cost_unknown) = store.read(cx).total_cost(&arena.id, cx);
        let cost_text = match arena.budget_usd {
            Some(b) => i.tp("arena.head.costBudget", &[("cost", &fmt_cost_ui(cost)), ("budget", &fmt_cost_ui(b))]),
            None => i.tp("arena.head.cost", &[("cost", &fmt_cost_ui(cost))]),
        };
        let cost_el = div()
            .id("arena-cost")
            .flex_none()
            .small(t)
            .text_color(if arena.budget_hit { t.colors.warning } else { t.colors.fg_muted })
            .when(cost_unknown, |d| d.tooltip(crate::ui::tooltip::text_tooltip(i.t("arena.head.costUnknown").into())))
            .child(if cost_unknown { format!("{cost_text}*") } else { cost_text });
        let meta = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(t.space(3))
            .min_w_0()
            .child(self.check_line(t, i, arena, cx))
            .child(cost_el);
        let title = div()
            .id("arena-rank-title")
            .typo(t, crate::theme::H3)
            .tooltip(crate::ui::tooltip::text_tooltip(i.t("arena.rank.desc").into()))
            .child(i.t("arena.rank.title"));
        let a = arena.clone();
        let head = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(t.space(2))
            .mt(t.space(4))
            .mb(t.space(1))
            .px(t.space(1))
            .child(div().flex_1().min_w(t.rem(16.)).flex().flex_col().gap(t.rem(0.125)).child(title).child(meta))
            .child(div().flex().items_center().gap(t.space(2)).ml_auto().child(button("arena-copy-md").label(i.t("arena.rank.copy")).leading_icon("copy").on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(md.clone()));
                let i = cx.global::<I18n>().clone();
                toast(ToastTone::Success, i.t("arena.rank.copied"), None, cx);
            }))
            .when(arena.status == ArenaStatus::Running, |d| {
                d.child(
                    button("arena-finish")
                        .label(i.t("arena.head.finish"))
                        .leading_icon("check")
                        .variant(ButtonVariant::Solid)
                        .disabled(active)
                        .tooltip_text(i.t(if active { "arena.finish.waitTip" } else { "arena.finish.desc" }))
                        .on_click(cx.listener(move |s, _, _, cx| s.open_finish(&a, cx))),
                )
            }));
        let col = |w: f32, right: bool| div().flex_none().w(t.rem(w)).when(right, |d| d.text_right());
        // Lebar sempit: kolom sekunder disembunyikan agar nama model tetap terbaca.
        let wide = self.width <= 0. || self.width >= 720.;
        let mid = self.width <= 0. || self.width >= 480.;
        let header = div()
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .py(t.space(2))
            .typo(t, crate::theme::LABEL)
            .text_color(t.colors.fg_muted)
            .child(col(1.25, false).child("#"))
            .child(div().flex_1().min_w(t.rem(6.)).child(i.t("arena.rank.model")))
            .when(mid, |d| d.child(col(7.5, false).child(i.t("arena.rank.check"))))
            .when(wide, |d| d.child(col(4.5, true).child(i.t("arena.rank.green"))))
            .child(col(4.5, true).child(i.t("arena.rank.work")))
            .when(wide, |d| d.child(col(3.5, true).child(i.t("arena.rank.turns"))).child(col(4.5, true).child(i.t("arena.rank.cost"))))
            .when(mid, |d| d.child(col(6.5, true).child(i.t("arena.rank.diff"))));
        let mut list: Vec<AnyElement> = vec![header.into_any_element()];
        for (n, r) in rows.iter().enumerate() {
            let (check, color) = match r.check_ok {
                Some(true) => (i.t("arena.cell.checkOk"), t.colors.success),
                Some(false) => (i.t("arena.cell.checkFail"), t.colors.danger),
                None => (i.t(&format!("orch.status.{}", r.status.as_str())), t.colors.fg_muted),
            };
            let name = if r.assisted { format!("{} · {}", r.name, i.t("arena.cell.assisted")) } else { r.name.clone() };
            let diff = r.diff.as_ref().map(|d| if d.files == 0 { i.t("arena.cell.noChanges") } else { format!("+{} −{}", d.added, d.removed) }).unwrap_or_else(|| "—".into());
            list.push(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(3))
                    .px(t.space(4))
                    .py(t.space(2))
                    .child(col(1.25, false).font_family(t.font_code.clone()).text_color(t.colors.fg_muted).child((n + 1).to_string()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(t.rem(6.))
                            .flex()
                            .items_baseline()
                            .gap(t.space(2))
                            .child(div().min_w_0().truncate().child(name))
                            .when(wide, |d| d.child(div().flex_none().small(t).text_color(t.colors.fg_muted).child(r.provider.clone()))),
                    )
                    .when(mid, |d| d.child(col(7.5, false).truncate().text_color(color).child(check)))
                    .when(wide, |d| d.child(col(4.5, true).font_family(t.font_code.clone()).child(r.green_secs.map(fmt_secs).unwrap_or_else(|| "—".into()))))
                    .child(col(4.5, true).font_family(t.font_code.clone()).child(fmt_secs(r.work_secs)))
                    .when(wide, |d| {
                        d.child(col(3.5, true).font_family(t.font_code.clone()).child(r.turns.to_string()))
                            .child(col(4.5, true).font_family(t.font_code.clone()).child(r.cost.map(fmt_cost_ui).unwrap_or_else(|| "—".into())))
                    })
                    .when(mid, |d| d.child(col(6.5, true).font_family(t.font_code.clone()).child(diff)))
                    .into_any_element(),
            );
        }
        div().flex().flex_col().gap(t.space(2)).child(head).child(crate::ui::settings_group_flush(t, "", None, list)).into_any_element()
    }

    fn finish_dialog(&self, t: &Theme, i: &I18n, arena: &Arena, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.finish.as_ref()?;
        let me = cx.entity().downgrade();
        let candidates: Vec<(SharedString, SharedString)> = arena
            .participants
            .iter()
            .filter(|p| p.task_id.is_some())
            .map(|p| (SharedString::from(p.id.clone()), SharedString::from(p.display_name())))
            .collect();
        let choices: Vec<(SharedString, SharedString)> = vec![
            ("merge".into(), i.t("arena.finish.merge").into()),
            ("keep".into(), i.t("arena.finish.keep").into()),
            ("discard".into(), i.t("arena.finish.discard").into()),
        ];
        let descs: std::collections::HashMap<String, String> =
            ["merge", "keep", "discard"].iter().map(|k| (k.to_string(), i.t(&format!("arena.finish.{k}Desc")))).collect();
        let choice_sel = select("arena-fin-choice", choices, f.choice.clone())
            .descriptions(move |v| descs.get(v).map(|s| SharedString::from(s.clone())))
            .on_change({
                let me = me.clone();
                move |v, _, cx| {
                    me.update(cx, |s, cx| {
                        if let Some(f) = s.finish.as_mut() {
                            f.choice = v;
                            f.err = None;
                        }
                        cx.notify();
                    })
                    .ok();
                }
            });
        let mut rows = vec![crate::ui::settings_row(t, i.t("arena.finish.action"), Some(i.t(&format!("arena.finish.{}Desc", f.choice)).into()), div().w(t.rem(13.)).child(choice_sel), None)];
        if f.choice.as_ref() == "merge" {
            let me = me.clone();
            let win = select("arena-fin-winner", candidates, f.winner.clone()).on_change(move |v, _, cx| {
                me.update(cx, |s, cx| {
                    if let Some(f) = s.finish.as_mut() {
                        f.winner = v;
                    }
                    cx.notify();
                })
                .ok();
            });
            rows.push(crate::ui::settings_row(t, i.t("arena.finish.winner"), Some(i.t("arena.finish.winnerDesc").into()), div().w(t.rem(13.)).child(win), None));
        }
        let danger = f.choice.as_ref() != "keep";
        // Pemenang tanpa perubahan berkas: tidak ada yang bisa digabung.
        let empty_winner = f.choice.as_ref() == "merge"
            && arena.participants.iter().find(|p| p.id == f.winner.as_ref()).and_then(|p| p.diff.as_ref()).is_some_and(|d| d.files == 0);
        let body = div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(crate::ui::settings_group_flush(t, "", None, rows))
            .when(danger, |d| d.child(banner(BannerTone::Warning, i.t("arena.finish.warnTitle")).description(i.t(if f.choice.as_ref() == "merge" { "arena.finish.warnMerge" } else { "arena.finish.warnDiscard" })).icon("triangle_alert")))
            .when(empty_winner, |d| d.child(banner(BannerTone::Danger, i.t("arena.finish.emptyWinner")).description(i.t("arena.finish.emptyWinnerDesc")).icon("triangle_alert")))
            .children(f.err.clone().map(|e| div().small(t).text_color(t.colors.danger).child(e)));
        Some(
            crate::ui::dialog(i.t("arena.finish.title"))
                .description(i.t("arena.finish.desc"))
                .width_rem(rem::SPACE[7] * 11.)
                .on_dismiss(cx.listener(|s, _, _, cx| s.close_finish(cx)))
                .child(body)
                .footer(
                    div()
                        .flex()
                        .justify_end()
                        .gap(t.space(2))
                        .child(button("arena-fin-cancel").label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| s.close_finish(cx))))
                        .child(
                            button("arena-fin-go")
                                .variant(if f.choice.as_ref() == "discard" { ButtonVariant::Danger } else { ButtonVariant::Solid })
                                .label(i.t(&format!("arena.finish.go.{}", f.choice)))
                                .loading(f.busy)
                                .disabled(f.busy || empty_winner || (f.choice.as_ref() == "merge" && f.winner.is_empty()))
                                .on_click(cx.listener(|s, _, _, cx| s.run_finish(cx))),
                        ),
                )
                .into_any_element(),
        )
    }
}

impl ArenaView {
    /// Riwayat prompt: prompt terakhir selalu tampil; tombol Riwayat membuka semua prompt (urut waktu).
    fn prompts_card(&self, t: &Theme, i: &I18n, arena: &Arena, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Arena lama tidak menyimpan riwayat: disusun dari pesan pengguna di sesi peserta (tanpa brief pertama).
        let sessions: Vec<(String, Vec<(f64, String)>)> = if arena.prompts.is_empty() {
            let chat = ChatStore::global(cx).read(cx);
            arena
                .participants
                .iter()
                .filter_map(|p| p.child_session_id.as_ref().and_then(|sid| chat.sessions.get(sid)).map(|st| (p.id.clone(), st)))
                .map(|(pid, st)| {
                    let msgs = st
                        .messages
                        .iter()
                        .filter(|m| m.info.role == crate::core::types::Role::User)
                        .skip(1)
                        .map(|m| (m.info.created, crate::core::chat::message_text(m)))
                        .collect();
                    (pid, msgs)
                })
                .collect()
        } else {
            vec![]
        };
        let list = reconstruct_prompts(arena, &sessions);
        let last = list.last()?.clone();
        let name_of = |pid: &str| arena.participants.iter().find(|p| p.id == pid).map(|p| p.display_name()).unwrap_or_default();
        let meta = |n: usize, pr: &crate::core::arena::ArenaPrompt| {
            let mut parts = vec![];
            if list.len() > 1 {
                parts.push(format!("#{n}"));
            }
            parts.push(match &pr.to {
                None => i.t("arena.prompt.toAll"),
                Some(pid) => i.tp("arena.prompt.toOne", &[("name", &name_of(pid))]),
            });
            if let Some(d) = chrono::TimeZone::timestamp_millis_opt(&chrono::Local, pr.at as i64).single() {
                parts.push(d.format("%H:%M").to_string());
            }
            if let Some(sk) = &pr.skill {
                parts.push(i.tp("arena.prompt.skill", &[("name", sk)]));
            }
            if !pr.files.is_empty() {
                parts.push(i.tp("arena.prompt.files", &[("n", &pr.files.len().to_string())]));
            }
            div()
                .id(SharedString::from(format!("arena-pm-{n}")))
                .small(t)
                .text_color(t.colors.fg_muted)
                .when(!pr.files.is_empty(), |d| d.tooltip(crate::ui::tooltip::text_tooltip(pr.files.join("\n").into())))
                .child(parts.join(" · "))
        };
        let entry = |n: usize, pr: &crate::core::arena::ArenaPrompt, clamp: bool| {
            div()
                .flex()
                .flex_col()
                .gap(t.rem(0.125))
                .min_w_0()
                .child(meta(n, pr))
                .child(div().min_w_0().text_color(t.colors.fg).when(clamp, |d| d.max_h(t.rem(4.5)).overflow_hidden()).child(pr.text.clone()))
        };
        let body: AnyElement = if self.show_history && list.len() > 1 {
            div()
                .id("arena-prompts")
                .flex()
                .flex_col()
                .gap(t.space(3))
                .max_h(t.rem(16.))
                .overflow_y_scroll()
                .children(list.iter().enumerate().map(|(n, pr)| entry(n + 1, pr, false)))
                .into_any_element()
        } else {
            entry(list.len(), &last, true).into_any_element()
        };
        let toggle = (list.len() > 1).then(|| {
            let label = if self.show_history { i.t("arena.prompt.hide") } else { i.tp("arena.prompt.history", &[("n", &list.len().to_string())]) };
            button("arena-history")
                .label(label)
                .leading_icon("clock")
                .size(ControlSize::Sm)
                .on_click(cx.listener(|s, _, _, cx| {
                    s.show_history = !s.show_history;
                    cx.notify();
                }))
        });
        Some(
            surface(t, SurfaceKind::Inset)
                .flex()
                .items_start()
                .gap(t.space(3))
                .p(t.space(3))
                .child(div().pt(t.rem(0.125)).child(icon("chat").size(IconSize::Sm).color(t.colors.fg_muted)))
                .child(div().flex_1().min_w_0().child(body))
                .children(toggle)
                .into_any_element(),
        )
    }

    /// Lampiran composer: thumbnail gambar / nama berkas, masing-masing dengan tombol hapus.
    fn files_row(&self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.files.is_empty() {
            return None;
        }
        let mut row = div().flex().flex_wrap().gap(t.space(1));
        for (n, f) in self.files.iter().enumerate() {
            let name = f.filename.clone().unwrap_or_else(|| crate::core::attachments::base_name_of(&f.url).to_string());
            let thumb: AnyElement = if f.mime.starts_with("image/") {
                let img = if f.url.starts_with("data:") {
                    crate::ui::thumb::data_source(&f.url, crate::ui::thumb::SMALL).map(gpui::img)
                } else {
                    crate::core::attachments::path_from_file_url(&f.url).map(|p| gpui::img(crate::ui::thumb::source(p, crate::ui::thumb::SMALL)))
                };
                match img {
                    Some(im) => im.size(t.rem(rem::ICON_LG)).rounded(t.rem(rem::RADIUS_SM)).object_fit(gpui::ObjectFit::Cover).into_any_element(),
                    None => super::file_icons::file_type_icon(t, &name, false, false, rem::ICON_LG),
                }
            } else {
                super::file_icons::file_type_icon(t, &name, false, false, rem::ICON_LG)
            };
            row = row.child(
                surface(t, SurfaceKind::Inset)
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .max_w(t.rem(16.))
                    .min_w_0()
                    .pl(t.space(1))
                    .py(t.space(1))
                    .small(t)
                    .child(thumb)
                    .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                    .child(
                        icon_button(SharedString::from(format!("arena-file-x-{n}")), "close", i.tp("arena.composer.removeFile", &[("name", &name)]))
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if n < s.files.len() {
                                    s.files.remove(n);
                                }
                                cx.notify();
                            })),
                    ),
            );
        }
        Some(row.into_any_element())
    }
}

impl Render for ArenaView {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let store = ArenaStore::global(cx);
        let Some(arena) = store.read(cx).arena(&self.arena_id).cloned() else {
            return div().size_full().child(crate::ui::empty_state("trophy", i.t("arena.missing.title"), i.t("arena.missing.body"))).into_any_element();
        };
        // Riwayat sesi peserta dimuat (di luar render) agar metrik & langkah terakhir tersedia.
        let need_open = {
            let chat = ChatStore::global(cx);
            let c = chat.read(cx);
            arena.participants.iter().any(|p| p.child_session_id.as_ref().is_some_and(|s| !c.sessions.contains_key(s) || c.is_evicted(s)))
        };
        if need_open {
            let aid = arena.id.clone();
            cx.defer(move |cx| ArenaStore::global(cx).update(cx, |a, cx| a.ensure_open(&aid, cx)));
        } else {
            // Peserta yang tampil tidak boleh dilepas oleh batas LRU riwayat (`ChatStore::evict_idle`).
            let ids: Vec<String> = arena.participants.iter().filter_map(|p| p.child_session_id.clone()).collect();
            ChatStore::global(cx).update(cx, |c, _| ids.iter().for_each(|s| c.touch(s)));
        }
        let active = store.read(cx).any_active(&arena.id, cx);
        self.ensure_tick(active, cx);
        let starting = store.read(cx).is_starting(&arena.id);
        let finished = arena.status == ArenaStatus::Finished;
        let pending_perms: usize = {
            let chat = ChatStore::global(cx);
            let c = chat.read(cx);
            arena.participants.iter().filter_map(|p| p.child_session_id.as_ref()).filter_map(|s| c.sessions.get(s)).map(|s| s.permissions.len()).sum()
        };
        // ---- Banner (hanya bila ada yang perlu diperhatikan) ----
        let mut banners: Vec<AnyElement> = vec![];
        if let Some(free) = self.low_memory.filter(|_| !finished) {
            let gb = format!("{:.1}", free as f64 / 1_073_741_824.);
            let mut b = banner(BannerTone::Warning, i.t("arena.mem.title")).description(i.tp("arena.mem.body", &[("gb", &crate::i18n::localize_decimal(gb))])).icon("triangle_alert");
            if !self.servers.is_empty() {
                b = b.action(button("arena-mem-stop").label(i.t("arena.mem.stopServers")).size(ControlSize::Sm).on_click(cx.listener(|s, _, _, cx| s.stop_servers(None, cx))));
            }
            banners.push(b.into_any_element());
        }
        if pending_perms > 1 {
            let a = arena.clone();
            banners.push(
                banner(BannerTone::Warning, i.tp("arena.perm.title", &[("n", &pending_perms.to_string())]))
                    .description(i.t("arena.perm.body"))
                    .icon("shield")
                    .action(button("arena-allow-all").label(i.tp("arena.head.allowAll", &[("n", &pending_perms.to_string())])).size(ControlSize::Sm).on_click(cx.listener(move |s, _, _, cx| s.reply_all(&a, PermissionReply::Once, cx))))
                    .into_any_element(),
            );
        }
        if arena.status == ArenaStatus::Draft {
            let cmd = arena.check_command.clone();
            let check = if cmd.is_empty() { i.t("arena.head.noCheck") } else { i.tp("arena.head.check", &[("cmd", &cmd)]) };
            let mut b = banner(BannerTone::Info, i.t("arena.draft.title")).description(format!("{} {}.", i.t("arena.draft.body"), check)).icon("info");
            if self.check_edit.is_none() {
                b = b.action(button("arena-draft-check").label(i.t("arena.head.editCheck")).size(ControlSize::Sm).on_click(cx.listener(move |s, _, w, cx| s.edit_check(&cmd, w, cx))));
            }
            banners.push(b.into_any_element());
            if self.check_edit.is_some() {
                banners.push(self.check_line(&t, &i, &arena, cx));
            }
        }
        if arena.budget_hit {
            banners.push(banner(BannerTone::Warning, i.t("arena.budget.title")).description(i.t("arena.budget.body")).icon("triangle_alert").into_any_element());
        }
        if let Some(o) = &arena.outcome {
            let text = match o {
                ArenaOutcome::Merged { participant } => {
                    let name = arena.participants.iter().find(|p| &p.id == participant).map(|p| p.display_name()).unwrap_or_default();
                    i.tp("arena.outcome.merged", &[("name", &name)])
                }
                ArenaOutcome::Kept => i.t("arena.outcome.kept"),
                ArenaOutcome::Discarded => i.t("arena.outcome.discarded"),
            };
            if arena.cleanup_errors.is_empty() {
                banners.push(banner(BannerTone::Success, i.t("arena.outcome.title")).description(text).icon("check").into_any_element());
            } else {
                let n = arena.cleanup_errors.len().to_string();
                let desc = format!("{text} {}", i.tp("arena.cleanup.body", &[("n", &n)]));
                let me = cx.entity().downgrade();
                let retry = button("arena-cleanup-retry")
                    .label(i.t("arena.cleanup.retry"))
                    .size(ControlSize::Sm)
                    .disabled(self.cleaning)
                    .tooltip_text(arena.cleanup_errors.join("\n"))
                    .on_click(move |_, _, cx| {
                        me.update(cx, |s, cx| s.retry_cleanup(cx)).ok();
                    });
                banners.push(banner(BannerTone::Warning, i.t("arena.cleanup.title")).description(desc).icon("triangle_alert").action(retry).into_any_element());
            }
        }
        let prompts = self.prompts_card(&t, &i, &arena, cx);
        // ---- Grid ----
        let n = arena.participants.len();
        let cols = if self.width > 0. && self.width < 560. {
            1
        } else if n <= 4 || (self.width > 0. && self.width < 900.) {
            2
        } else {
            3
        };
        let mut grid = div().relative().grid().grid_cols(cols as u16).gap(t.space(3)).w_full().child({
            let me = cx.entity().downgrade();
            gpui::canvas(
                move |b, _, cx| {
                    let w: f32 = b.size.width.into();
                    let stale = me.read_with(cx, |s, _| (s.width - w).abs() > 1.).unwrap_or(false);
                    if stale {
                        let me = me.clone();
                        cx.defer(move |cx| {
                            me.update(cx, |s, cx| {
                                s.width = w;
                                cx.notify();
                            })
                            .ok();
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full()
        });
        for p in &arena.participants {
            grid = grid.child(self.cell(&t, &i, &arena, p, cx));
        }
        let ranking = (arena.status != ArenaStatus::Draft).then(|| {
            let rows = store.read(cx).ranking(&arena.id, cx);
            self.ranking_table(&t, &i, &arena, &rows, active, cx)
        });
        let content = div()
            .id("arena-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(div().flex().flex_col().gap(t.space(3)).p(t.space(4)).children(banners).children(prompts).child(grid).children(ranking));
        // ---- Composer ----
        let mut targets: Vec<(SharedString, SharedString)> = vec![("".into(), i.t("arena.composer.all").into())];
        for p in arena.participants.iter().filter(|p| p.task_id.is_some()) {
            targets.push((p.id.clone().into(), p.display_name().into()));
        }
        if !targets.iter().any(|(k, _)| *k == self.target) {
            self.target = "".into();
        }
        let me = cx.entity().downgrade();
        let target_sel = select("arena-target", targets, self.target.clone())
            .pill(true)
            .up(true)
            .lead_icon(if self.target.is_empty() { "list" } else { "user" })
            .disabled(finished || arena.status == ArenaStatus::Draft)
            .on_change(move |v, _, cx| {
                me.update(cx, |s, cx| {
                    s.target = v;
                    cx.notify();
                })
                .ok();
            });
        let has_text = !self.input.read(cx).text().trim().is_empty();
        let send_disabled = finished || starting || self.sending || !has_text;
        let note = if finished {
            Some(i.t("arena.composer.finished"))
        } else if !self.target.is_empty() {
            Some(i.t("arena.composer.assistedNote"))
        } else if arena.status == ArenaStatus::Draft {
            Some(i.t("arena.composer.firstNote"))
        } else if active {
            Some(i.t("arena.status.running"))
        } else {
            Some(i.t("arena.composer.idleNote"))
        };
        let skill_btn = (!self.skills.is_empty()).then(|| {
            icon_button("arena-skill", "brain", i.t("arena.skill.pick")).round(true).disabled(finished).on_click(cx.listener(|s, _, w, cx| s.start_skill(w, cx)))
        });
        self.sync_chips(cx);
        let sug = if finished { None } else { self.suggest(cx) };
        let intercept = sug.as_ref().is_some_and(|(_, e, st)| !e.is_empty() || st.is_some());
        if self.input.read(cx).intercept != intercept {
            self.input.update(cx, |inp, _| inp.intercept = intercept);
        }
        let sug_el = sug.map(|(_, e, st)| self.render_sug(&e, st, cx));
        let attach = icon_button("arena-attach", "paperclip", i.t("arena.composer.attach")).round(true).disabled(finished).on_click(cx.listener(|s, _, _, cx| s.pick_files(cx)));
        let stop_all = (active && !starting).then(|| {
            let aid = arena.id.clone();
            button("arena-stop-all").label(i.t("arena.head.stopAll")).leading_icon("stop_filled").size(ControlSize::Sm).on_click(move |_, _, cx| {
                ArenaStore::global(cx).update(cx, |a, cx| a.stop(&aid, None, cx));
            })
        });
        let drop_bg = t.colors.active;
        let files_row = self.files_row(&t, &i, cx);
        let composer = div().w_full().px(t.space(3)).pb(t.space(3)).children(sug_el).child(
            surface(&t, SurfaceKind::Composer)
                .id("arena-composer")
                .flex()
                .flex_col()
                .gap(t.space(2))
                .p(t.space(3))
                .drag_over::<gpui::ExternalPaths>(move |st, _, _, _| st.bg(drop_bg))
                .on_drop(cx.listener(|s, d: &gpui::ExternalPaths, _, cx| s.attach_paths(d.paths(), cx)))
                .children(files_row)
                .child(self.input.clone())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .min_w_0()
                        .child(attach)
                        .children(skill_btn)
                        .child(target_sel)
                        .child(div().flex_1().min_w_0().truncate().small(&t).text_color(t.colors.fg_muted).children(note))
                        .children(stop_all)
                        .child(
                            icon_button("arena-send", "arrow_up", i.t("arena.composer.send"))
                                .variant(ButtonVariant::Solid)
                                .round(true)
                                .disabled(send_disabled)
                                .on_click(cx.listener(|s, _, _, cx| {
                                    let text = s.input.read(cx).text().to_string();
                                    s.send(text, cx);
                                })),
                        ),
                ),
        );
        let dlg = self.finish_dialog(&t, &i, &arena, cx);
        let _ = w;
        div().flex().flex_col().size_full().relative().child(content).child(composer).children(dlg).into_any_element()
    }
}
