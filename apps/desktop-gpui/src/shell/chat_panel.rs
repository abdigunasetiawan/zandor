//! ChatPanel — port shell/ChatPanel.tsx + AssistantMessage, ToolStep, QuestionCard, kartu izin, composer.
use super::state::AppState;
use crate::core::chat::{message_text, ChatState};
use crate::core::chat_store::ChatStore;
use crate::core::projects::{session_title, ProjectStore, CHAT_KEY};
use crate::core::services::EngineStatus;
use crate::core::types::*;
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{
    card, icon, icon_button, surface, working, ButtonVariant, ControlSize, IconSize,
    InputSubmit, SurfaceKind, TextInput, TypeExt,
};
use gpui::{
    div, prelude::*, AnyElement, App, ClipboardItem, Context, Entity, FontWeight, IntoElement, ScrollHandle, SharedString,
    WeakEntity, Window,
};
use std::collections::HashSet;

#[path = "composer_assist.rs"]
mod composer_assist;
#[path = "composer_draft.rs"]
mod composer_draft;
#[path = "rewind_dialog.rs"]
mod rewind_dialog;
#[path = "chat_clear.rs"]
mod chat_clear;
#[path = "queue_dock.rs"]
mod queue_dock;
#[path = "orch_dock.rs"]
pub(crate) mod orch_dock;
#[path = "project_suggest.rs"]
mod project_suggest;
#[path = "next_steps_card.rs"]
mod next_steps_card;
#[path = "chat_parts.rs"]
pub(crate) mod chat_parts;
#[path = "prompt_dock.rs"]
mod prompt_dock;
#[path = "composer_info.rs"]
mod composer_info;
#[path = "chat_tabs.rs"]
mod chat_tabs;
#[path = "chat_scrollbar.rs"]
mod chat_scrollbar;
#[path = "chat_welcome.rs"]
mod chat_welcome;
#[path = "composer_tray.rs"]
mod composer_tray;
#[path = "chat_backdrop.rs"]
pub mod chat_backdrop;
use chat_welcome::greeting;

/// Dinaikkan perintah palet "Ganti sapaan" (`greet.shuffle`); ChatPanel mengamatinya lalu mengacak sapaan.
#[derive(Default)]
pub struct GreetShuffle(pub u64);
impl gpui::Global for GreetShuffle {}

fn greet_seed_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64 / 1000).unwrap_or(0)
}

gpui::actions!(chat_select, [CopyChatSelection, ClearChatScreen]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        gpui::KeyBinding::new("ctrl-c", CopyChatSelection, Some("ChatMsgs")),
        gpui::KeyBinding::new("ctrl-l", ClearChatScreen, Some("ChatMsgs")),
    ]);
}

#[derive(Clone, Copy, PartialEq)]
enum VoicePhase {
    Loading,
    Listening,
}

/// Sesi dikte yang sedang berjalan: jangkar teks composer + hasil final/sementara.
struct VoiceRun {
    session: crate::voice_session::VoiceSession,
    phase: VoicePhase,
    prefix: String,
    suffix: String,
    finals: Vec<String>,
    tentative: String,
    /// Teks terakhir yang ditulis sesi ke composer; bila berbeda, pengguna sudah mengedit → jangkar diperbarui.
    last: String,
    level: f32,
}

pub struct ChatPanel {
    app: Entity<AppState>,
    store: Entity<ProjectStore>,
    chat: Entity<ChatStore>,
    engine: Entity<EngineStatus>,
    input: Entity<TextInput>,
    scroll: ScrollHandle,
    focused_msg: Option<String>,
    expanded: HashSet<String>,
    last_count: usize,
    measure_key: u64,
    turns_cache: Option<((String, u64, Option<String>, usize), std::rc::Rc<Vec<crate::core::chat::Turn>>)>,
    /// `/clear-screen`: jumlah giliran yang disembunyikan per sesi (hanya di memori, hilang saat restart).
    screen_cleared: std::collections::HashMap<String, usize>,
    /// `/clear` menunggu konfirmasi: (kunci project, id sesi, judul).
    clear_confirm: Option<(String, String, String)>,
    msg_list: gpui::ListState,
    msg_list_sid: Option<String>,
    pending_new: bool,
    /// Sesi terakhir yang composernya sudah difokuskan.
    focused_sid: Option<String>,
    /// Pesan yang menunggu engine bangun dari tidur (hemat RAM) sebelum dikirim.
    waking_send: bool,
    /// Lebar komposer terukur (px) untuk mode ringkas tombol.
    composer_w: f32,
    composer_compact: bool,
    /// Sesi yang dibuat oleh pesan pertama dari halaman bawaan (tidak lagi menampilkan sambutan) — port sentFromDraft.
    sent_from_draft: HashSet<String>,
    /// Riwayat prompt (↑/↓ di tepi composer): posisi dari yang terbaru, draf yang ditinggalkan, prompt terkirim sesi ini.
    hist: Option<usize>,
    hist_draft: String,
    hist_text: Option<String>,
    sent_history: Vec<String>,
    /// Draf composer per sesi (kunci = id sesi, atau `composer_draft::NEW` untuk halaman sesi baru).
    drafts: std::collections::HashMap<String, composer_draft::Draft>,
    draft_key: Option<String>,
    draft_gen: u64,
    /// Fokus awal composer sudah diberikan (autofokus saat Zandor dibuka).
    booted: bool,
    /// Kartu tumpukan berikutnya di atas composer adalah yang teratas (bersudut bulat); lihat `stack_card`.
    pub(super) stack_top: std::cell::Cell<bool>,
    /// Konteks saran prompt per folder project (dibaca di latar: berkas akar + status git).
    sugg_ctx: Option<(String, chat_welcome::WelcomeCtx)>,
    sugg_loading: Option<String>,
    /// Menu pil lingkup terbuka: 1 = folder, 2 = cabang git.
    scope_menu: Option<u8>,
    /// Status popup picker (cari/lipat/gulir) untuk folder, branch, plugins.
    scope_pick: Option<crate::ui::PickerState>,
    /// Dokumen rencana per sesi (id pesan terakhir yang disimpan, jalur `.md`), dibuat otomatis saat rencana selesai.
    pub(super) plan_docs: std::collections::HashMap<String, (String, String)>,
    /// Daftar worktree repo project (dimuat saat menu Worktree dibuka).
    wt_list: Vec<crate::core::worktree::Worktree>,
    /// Daftar server MCP diubah tetapi engine belum dimulai ulang.
    plugins_dirty: bool,
    /// Benih variasi sapaan halaman sesi baru (diacak ulang setiap kali pesan pertama dikirim).
    greet_seed: u64,
    /// Tampilan non-sapaan terakhir adalah sesi berisi pesan (bukan sekadar sesi yang sedang dimuat saat startup).
    left_real_session: bool,
    /// Render sebelumnya menampilkan halaman sesi baru (untuk mengacak sapaan saat halaman itu dibuka lagi).
    was_welcome: bool,
    /// Dialog nama worktree baru: (folder repo, kolom nama).
    wt_dialog: Option<(String, Entity<crate::ui::TextInput>)>,
    /// Pilihan memori/skill tertunda di halaman sesi-baru Chat: (memori, skill) — diterapkan saat sesi dibuat (ADR-060).
    pending_memory: (Option<bool>, Option<bool>),
    /// Cache pengaturan memori (memory/settings.json) untuk sakelar composer.
    mem_settings: crate::core::mem::MemorySettings,
    models: Vec<crate::core::engine::ModelOption>,
    models_loaded: bool,
    /// Nomor muat daftar model; muat ulang susulan dibatalkan bila ada muat yang lebih baru.
    models_gen: u64,
    assist: composer_assist::AssistState,
    attach_menu: bool,
    voice_menu: bool,
    /// Menu metode Plan (panah di sebelah tab mode) sedang terbuka.
    pub(super) plan_menu: bool,
    ticking: bool,
    /// Fokus area pesan: dipegang saat memblok teks jawaban agar Ctrl+C menyalin seleksi (ui::text_select).
    sel_focus: gpui::FocusHandle,
    /// Sesi yang sibuk pada render sebelumnya (mendeteksi peralihan sibuk → selesai).
    busy_sid: Option<String>,
    /// Panjang ketikan composer sebelumnya (untuk mendeteksi pengguna sedang mengetik → reaksi maskot).
    last_input_len: usize,
    msg_menu: Option<(String, u8)>,
    /// Dialog Rewind yang terbuka.
    rewind: Option<rewind_dialog::RewindDialog>,
    pins_open: bool,
    mp: Entity<super::model_picker::ModelPicker>,
    info_open: bool,
    info_other_quotas: bool,
    info_session_detail: bool,
    /// Pratinjau lampiran composer: (judul, penampil; None = data tidak terbaca).
    att_preview: Option<(String, Option<Entity<super::docs_panel::DocsPanel>>)>,
    /// Galeri gambar giliran asisten (path absolut) + indeks yang sedang ditampilkan di popup pratinjau.
    gallery: Vec<String>,
    gallery_idx: usize,
    voice_devices: Vec<crate::voice::AudioInput>,
    voice_device: String,
    voice_run: Option<VoiceRun>,
    queue: queue_dock::QueueState,
    dock: prompt_dock::DockState,
    tabs_ui: chat_tabs::TabsState,
    suggest: project_suggest::SuggestState,
    nav: chat_scrollbar::NavState,
    orch: orch_dock::OrchUiState,
    /// Tampilan grid Arena (ADR-090) untuk sesi Arena yang sedang dibuka.
    arena_view: Option<Entity<super::arena_view::ArenaView>>,
}

impl ChatPanel {
    /// Kartu tumpukan di atas composer. Hanya kartu teratas yang bersudut atas bulat; kartu di bawahnya bersudut siku
    /// dan garis atasnya menjadi pemisah, jadi berapa pun kartunya menyambung rapi tanpa memotong/menimpa isi.
    /// Dipanggil berurutan dari atas ke bawah setelah `stack_top` disetel di `render`.
    pub(super) fn stack_card(&self, t: &Theme) -> gpui::Div {
        let first = self.stack_top.replace(false);
        let s = surface(t, SurfaceKind::Composer).rounded_b_none().border_b_0();
        if first { s } else { s.rounded_none() }
    }

    /// Radius sudut atas elemen di dalam kartu tumpukan yang akan dibuat (mis. latar hover kepala); panggil sebelum
    /// `stack_card` untuk kartu itu.
    pub(super) fn stack_top_radius(&self, t: &Theme, r: f32) -> gpui::Pixels {
        if self.stack_top.get() { t.rem(r) } else { gpui::px(0.) }
    }

    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.set_global(MessageFocus(None));
        cx.set_global(GreetShuffle::default());
        cx.observe_global::<GreetShuffle>(|this, cx| {
            this.greet_seed = this.greet_seed.wrapping_add(1);
            cx.notify();
        })
        .detach();
        cx.set_global(super::agent_control::SuggestProjectRequest(None));
        cx.observe_global::<super::agent_control::SuggestProjectRequest>(|this, cx| {
            if let Some(r) = cx.global::<super::agent_control::SuggestProjectRequest>().0.clone() {
                cx.set_global(super::agent_control::SuggestProjectRequest(None));
                this.suggest_from_agent(r, cx);
            }
        })
        .detach();
        cx.observe_global::<MessageFocus>(|_, cx| cx.notify()).detach();
        let store = ProjectStore::global(cx);
        let chat = ChatStore::global(cx);
        let engine = EngineStatus::global(cx);
        let ph = cx.global::<I18n>().t("chat.placeholder");
        let input = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.multiline = true; // Enter kirim, Shift+Enter baris baru
            ti.wrap = true;
            ti.bare = true;
            ti.smooth_caret = true;
            ti.history_nav = true;
            ti.list_continue = true;
            ti
        });
        cx.observe(&store, |this, _, cx| {
            this.sync(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&chat, |_, _, cx| cx.notify()).detach();
        if let Some(o) = crate::core::orchestrator::OrchestratorStore::try_global(cx) {
            cx.observe(&o, |_, _, cx| cx.notify()).detach();
        }
        if let Some(a) = crate::core::arena::ArenaStore::try_global(cx) {
            // Hanya ganti tampilan saat sesi aktif menjadi/berhenti menjadi sesi Arena (grid mengamati sendiri).
            cx.observe(&a, |s, a, cx| {
                let is_arena = s.current(cx).is_some_and(|c| a.read(cx).is_arena_session(&c.1));
                if is_arena != s.arena_view.is_some() {
                    cx.notify();
                }
            })
            .detach();
        }
        if let Some(q) = crate::core::quota::QuotaStore::try_global(cx) {
            cx.observe(&q, |_, _, cx| cx.notify()).detach();
        }
        cx.observe_global::<crate::theme::Theme>(|_, cx| cx.notify()).detach();
        cx.observe_global::<crate::i18n::I18n>(|_, cx| cx.notify()).detach();
        cx.observe(&crate::core::appearance::AppearanceStore::global(cx), |_, _, cx| cx.notify()).detach();
        // Engine dimulai ulang atau daftar model agent CLI berubah: ambil ulang daftar model pemilih.
        cx.observe(&engine, |s, _, cx| {
            s.models_loaded = false;
            s.load_models(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&crate::core::profile::Profile::global(cx), |_, _, cx| cx.notify()).detach();
        cx.subscribe(&input, |this, _, e: &InputSubmit, cx| this.submit(e.0.to_string(), cx)).detach();
        // pasteLongText = "attach": teks panjang → lampiran teks (port pastedAttachment)
        cx.subscribe(&input, |this, _, e: &crate::ui::InputLongPaste, cx| {
            let mut n = 1;
            while this.assist.files.iter().any(|f| f.filename.as_deref() == Some(format!("teks-ditempel-{n}.txt").as_str())) {
                n += 1;
            }
            this.add_attachment(
                crate::core::attachments::FileAttachment {
                    mime: "text/plain".into(),
                    url: format!("data:text/plain;charset=utf-8;base64,{}", crate::core::gradient::b64_encode(e.0.as_bytes())),
                    filename: Some(format!("teks-ditempel-{n}.txt")),
                },
                true,
                cx,
            );
            let msg = cx.global::<I18n>().t("chat.pastedNotice");
            crate::ui::Toasts::show(crate::ui::ToastInput::new(msg), cx);
            cx.notify();
        })
        .detach();
        // Berkas/gambar yang disalin (Ctrl+C di File Explorer, tangkapan layar) → lampiran, bukan teks path
        input.update(cx, |i, _| i.files_paste = true);
        cx.subscribe(&input, |this, _, e: &crate::ui::InputPasteFiles, cx| {
            this.attach_dropped(&e.paths, cx);
            for (mime, bytes) in &e.images {
                let ext = mime.strip_prefix("image/").unwrap_or("png");
                let mut n = 1;
                while this.assist.files.iter().any(|f| f.filename.as_deref() == Some(format!("gambar-{n}.{ext}").as_str())) {
                    n += 1;
                }
                this.add_attachment(
                    crate::core::attachments::FileAttachment {
                        mime: mime.clone(),
                        url: format!("data:{mime};base64,{}", crate::core::gradient::b64_encode(bytes)),
                        filename: Some(format!("gambar-{n}.{ext}")),
                    },
                    true,
                    cx,
                );
            }
            cx.notify();
        })
        .detach();
        // sendKey / pasteLongText diterapkan ke input composer saat pengaturan berubah
        let apply = |input: &Entity<TextInput>, cx: &mut Context<Self>| {
            let st = crate::core::settings::SettingsStore::global(cx).read(cx);
            let (ctrl, attach) = (st.str("sendKey") == "ctrl-enter", st.str("pasteLongText") == "attach");
            // Placeholder menyebut tombol kirim yang berlaku; ikut berubah bersama sendKey dan bahasa.
            let ph = cx.global::<I18n>().t(if ctrl { "chat.placeholder.ctrl" } else { "chat.placeholder" });
            input.update(cx, |i, _| {
                i.ctrl_enter_sends = ctrl;
                i.long_paste_attach = attach;
                i.set_placeholder(ph);
            });
        };
        apply(&input, cx);
        cx.observe_global::<I18n>(move |this, cx| {
            let input = this.input.clone();
            apply(&input, cx);
        })
        .detach();
        cx.observe(&crate::core::settings::SettingsStore::global(cx), move |this, _, cx| {
            let input = this.input.clone();
            apply(&input, cx);
            cx.notify();
        })
        .detach();
        let mp = cx.new(|cx| {
            let mut p = super::model_picker::ModelPicker::new(cx);
            p.chat_options = true;
            p
        });
        cx.observe(&mp, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&mp, |this, _, e: &super::model_picker::ModelPickerEvent, cx| this.on_model_picked(e, cx)).detach();
        cx.observe(&crate::core::pings::PingStore::global(cx), |_, _, cx| cx.notify()).detach();
        cx.subscribe(&input, |this, _, e: &crate::ui::InputNav, cx| this.on_nav(*e, cx)).detach();
        cx.subscribe(&input, |this, _, e: &crate::ui::InputHistory, cx| this.recall_history(e.0, cx)).detach();
        cx.subscribe(&input, |this, _, e: &crate::ui::InputChipRemoved, cx| this.chip_removed(&e.0, cx)).detach();
        cx.subscribe(&input, |this, _, e: &crate::ui::InputChipClicked, cx| {
            if let Some((_, _, abs)) = this.assist.mentions.iter().find(|(t, _, _)| t.as_str() == e.0.as_ref()) {
                let p = abs.clone();
                crate::shell::docs_panel::DocsState::global(cx).update(cx, |d, cx| d.open_file(p, cx));
            } else if let Some(f) = this.assist.files.iter().find(|f| composer_draft::citation(f) == e.0.as_ref()).cloned() {
                // lampiran: pratinjau lightbox
                this.open_preview(&f, cx);
            }
        })
        .detach();
        cx.subscribe(&input, |this, _, e: &crate::ui::InputChanged, cx| {
            // event dikirim setelah update selesai: bandingkan dengan teks riwayat yang baru dipasang
            if this.hist_text.as_deref() != Some(e.0.as_ref()) {
                this.hist = None;
                this.hist_text = None;
            }
            this.draft_changed(cx);
            this.assist.active = 0;
            cx.notify();
        })
        .detach();
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        let mut me = Self {
            app,
            store,
            chat,
            engine,
            input,
            scroll: ScrollHandle::new(),
            focused_msg: None,
            expanded: HashSet::new(),
            last_count: 0,
            measure_key: 0,
            turns_cache: None,
            screen_cleared: Default::default(),
            clear_confirm: None,
            busy_sid: None,
            last_input_len: 0,
            msg_list: {
                let l = gpui::ListState::new(0, gpui::ListAlignment::Top, gpui::px(600.));
                l.set_follow_mode(gpui::FollowMode::Tail);
                let weak = cx.entity().downgrade();
                let last_range = std::rc::Rc::new(std::cell::RefCell::new(0usize..0usize));
                let last_tail = std::rc::Rc::new(std::cell::Cell::new(true));
                l.set_scroll_handler(move |ev, _, cx| {
                    if *last_range.borrow() == ev.visible_range && last_tail.get() == ev.is_following_tail {
                        return;
                    }
                    *last_range.borrow_mut() = ev.visible_range.clone();
                    last_tail.set(ev.is_following_tail);
                    let range = ev.visible_range.clone();
                    let tail = ev.is_following_tail;
                    let weak = weak.clone();
                    cx.defer(move |cx| {
                        let _ = weak.update(cx, |s, cx| {
                            s.nav.visible_range = range;
                            s.nav.following_tail = tail;
                            if !s.nav.scroll_animating {
                                s.nav.active_override = None;
                            }
                            cx.notify();
                        });
                    });
                });
                l
            },
            msg_list_sid: None,
            pending_new: false,
            focused_sid: None,
            waking_send: false,
            composer_w: 0.,
            composer_compact: false,
            sent_from_draft: HashSet::new(),
            hist: None,
            hist_draft: String::new(),
            hist_text: None,
            sent_history: Vec::new(),
            drafts: composer_draft::load(),
            draft_key: None,
            draft_gen: 0,
            booted: false,
            stack_top: std::cell::Cell::new(true),
            sugg_ctx: None,
            sugg_loading: None,
            scope_menu: None,
            scope_pick: None,
            plan_docs: Default::default(),
            wt_list: Vec::new(),
            plugins_dirty: false,
            greet_seed: greet_seed_now(),
            left_real_session: false,
            was_welcome: false,
            wt_dialog: None,
            pending_memory: (None, None),
            mem_settings: crate::core::mem::parse_settings(&super::memory_page::read(crate::core::mem::FILE_SETTINGS)),
            models: vec![],
            models_loaded: false,
            models_gen: 0,
            assist: Default::default(),
            attach_menu: false,
            voice_menu: false,
            plan_menu: false,
            ticking: false,
            sel_focus: cx.focus_handle(),
            msg_menu: None,
            rewind: None,
            pins_open: false,
            mp,
            info_open: false,
            info_other_quotas: false,
            info_session_detail: false,
            att_preview: None,
            gallery: Vec::new(),
            gallery_idx: 0,
            voice_devices: vec![],
            voice_device: crate::core::chat_store::read_pref(crate::voice::DEVICE_KEY).unwrap_or_default(),
            voice_run: None,
            queue: Default::default(),
            dock: Default::default(),
            tabs_ui: Default::default(),
            suggest: Default::default(),
            nav: Default::default(),
            orch: Default::default(),
            arena_view: None,
        };
        me.sync(cx);
        me
    }

    /// Sesi terpilih: (kunci, id, direktori).
    fn patch_mem(&mut self, f: impl FnOnce(&mut crate::core::mem::MemorySettings), cx: &mut Context<Self>) {
        use crate::core::mem;
        let mut cur = mem::parse_settings(&super::memory_page::read(mem::FILE_SETTINGS));
        f(&mut cur);
        match super::memory_page::write(mem::FILE_SETTINGS, &mem::serialize_settings(&cur)) {
            Ok(()) => self.mem_settings = cur,
            Err(e) => {
                crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Danger, ..crate::ui::ToastInput::new(e) }, cx);
            }
        }
        cx.notify();
    }

    /// Sakelar Memori + Skill creator di composer (port ComposerMemory.tsx). Sesi project berbagi pengaturan project;
    /// sesi Chat diatur per sesi; halaman sesi-baru menahan pilihan sampai sesi dibuat.
    fn memory_toggles(&self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> gpui::Div {
        use crate::core::mem;
        let cur = self.current(cx);
        let sid = cur.as_ref().map(|c| c.1.clone());
        let key = cur.as_ref().map(|c| c.0.clone()).filter(|k| k != CHAT_KEY);
        let pkey = key.and_then(|k| self.store.read(cx).projects.iter().find(|p| p.id == k).map(|p| mem::project_key(&p.path)));
        let in_project = pkey.is_some();
        let s = &self.mem_settings;
        let value = |skill: bool| -> bool {
            if sid.is_none() && !in_project {
                if let Some(v) = if skill { self.pending_memory.1 } else { self.pending_memory.0 } {
                    return v;
                }
            }
            if skill { mem::skill_creator_enabled(s, pkey.as_deref(), sid.as_deref()) } else { mem::memory_enabled(s, pkey.as_deref(), sid.as_deref()) }
        };
        let scope = i.t(if in_project { "memtoggle.scopeProject" } else { "memtoggle.scopeSession" });
        let mut row = div().flex().items_center().gap(t.space(1));
        for skill in [false, true] {
            let on = value(skill);
            let label = i.t(if skill { "memtoggle.skill" } else { "memtoggle.memory" });
            let tip = format!("{label} — {}. {scope}", i.t(if on { "memtoggle.on" } else { "memtoggle.off" }));
            let (sid, pkey) = (sid.clone(), pkey.clone());
            row = row.child(
                icon_button(if skill { "mt-skill" } else { "mt-mem" }, if skill { "bookmark" } else { "brain" }, label)
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .soft(true)
                    .success_on(on)
                    .tooltip_text(tip)
                    .on_click(cx.listener(move |me, _, _, cx| {
                        let on = !on;
                        match (&sid, &pkey) {
                            (None, None) => {
                                if skill {
                                    me.pending_memory.1 = Some(on);
                                } else {
                                    me.pending_memory.0 = Some(on);
                                }
                                cx.notify();
                            }
                            _ => {
                                let (sid, pkey) = (sid.clone().unwrap_or_default(), pkey.clone());
                                me.patch_mem(move |st| {
                                    let (sessions, projects) = if skill { (&mut st.skill_creator_sessions, &mut st.skill_creator_projects) } else { (&mut st.sessions, &mut st.projects) };
                                    match pkey {
                                        Some(k) => {
                                            projects.insert(k, on);
                                            sessions.remove(&sid);
                                        }
                                        None => {
                                            sessions.insert(sid, on);
                                        }
                                    }
                                }, cx);
                            }
                        }
                    })),
            );
        }
        row
    }

    /// Sesi aktif bila sesi anak orkestrator: pemilih model menampilkan & mengubah override sesi itu (ADR-086).
    fn child_sid(&self, cx: &App) -> Option<String> {
        let sid = self.current(cx).map(|c| c.1).filter(|s| !s.is_empty())?;
        crate::core::orchestrator::OrchestratorStore::try_global(cx)?.read(cx).is_child(&sid).then_some(sid)
    }

    /// Model & varian yang ditampilkan pemilih: override sesi anak, atau pilihan global.
    fn picker_model(&self, cx: &App) -> (Option<crate::core::engine::ModelRef>, Option<String>) {
        let c = self.chat.read(cx);
        match self.child_sid(cx) {
            Some(sid) => c.effective_model(&sid),
            None => (c.model.clone(), c.variant.clone()),
        }
    }

    fn on_model_picked(&mut self, e: &super::model_picker::ModelPickerEvent, cx: &mut Context<Self>) {
        use super::model_picker::ModelPickerEvent as E;
        match e {
            E::Model(Some(r)) => {
                let r = r.clone();
                if let Some(sid) = self.child_sid(cx) {
                    self.chat.update(cx, |c, cx| c.set_session_model(&sid, Some((r, None)), cx));
                } else {
                    let sid = self.current(cx).map(|c| c.1).filter(|s| !s.is_empty());
                    let vars = self.models.iter().find(|m| m.provider_id == r.provider_id && m.model_id == r.model_id).map(|m| m.variants.clone()).unwrap_or_default();
                    self.chat.update(cx, |c, cx| {
                        c.switch_model(sid.as_deref(), r, cx);
                        // Varian penalaran bersifat global: yang tidak dikenal model baru ditolak engine ("Variant
                        // unavailable"), jadi kembalikan ke bawaan provider.
                        if c.variant.as_ref().is_some_and(|v| !vars.contains(v)) {
                            c.set_variant(None, cx);
                        }
                    });
                }
            }
            E::Variant(v) => {
                let v = v.clone();
                match (self.child_sid(cx), self.picker_model(cx).0) {
                    (Some(sid), Some(m)) => self.chat.update(cx, |c, cx| c.set_session_model(&sid, Some((m, v)), cx)),
                    _ => self.chat.update(cx, |c, cx| c.set_variant(v, cx)),
                }
            }
            _ => {}
        }
        cx.notify();
    }

    /// Pemicu pemilih model di composer + popover-nya (komponen `ModelPicker`).
    fn model_picker(&mut self, t: &Theme, i: &I18n, compact: bool, max_w_rem: f32, viewport_h: gpui::Pixels, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (cur_ref, cur_var) = self.picker_model(cx);
        let models = self.models.clone();
        self.mp.update(cx, |p, _| {
            p.models = models;
            p.current = cur_ref;
            p.variant = cur_var.clone();
        });
        // Engine mati/daftar belum termuat: pemicu tetap tampil (nonaktif) agar tidak hilang dari composer.
        let no_models = self.models.is_empty();
        let current = self.mp.read(cx).current_option().cloned();
        let cur_name = current.as_ref().map(|m| m.name.clone()).unwrap_or_else(|| i.t("chat.model"));
        // Varian penalaran efektif: pilihan pengguna, atau bawaan provider.
        let reasoning = cur_var.filter(|v| !v.is_empty()).or_else(|| current.as_ref().and_then(|m| m.default_variant.clone()));
        let mp = self.mp.clone();
        let trigger = crate::ui::button("chat-model")
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Ghost)
            .round(true)
            .tooltip_text(i.tp("mp.open", &[("name", &cur_name)]))
            .disabled(no_models)
            .child(crate::shell::widgets::model_logo(t, cx, current.as_ref().map(|m| m.provider_id.as_str()), current.as_ref().map(|m| m.model_id.as_str()), current.as_ref().map(|m| m.provider_name.as_str()).unwrap_or(""), false, "mp-trigger"))
            .when(!compact, |b| b.child(div().max_w(t.rem(max_w_rem)).truncate().font_family(t.font_code.clone()).child(cur_name)))
            .when_some(reasoning.filter(|_| !compact), |b, v| b.child(div().flex_none().text_color(t.colors.fg_subtle).child(v)))
            .on_click(move |_, w, cx| mp.update(cx, |p, cx| p.toggle(w, cx)));
        let pop = self.mp.update(cx, |p, cx| p.overlay(true, viewport_h, cx));
        Some(div().relative().child(trigger).children(pop).into_any_element())
    }

    fn current(&self, cx: &App) -> Option<(String, String, String, String)> {
        let (key, s, p) = self.store.read(cx).selected()?;
        let dir = if !s.directory.is_empty() { s.directory.clone() } else { p.map(|p| p.path).unwrap_or_default() };
        let title = session_title(&s).map(str::to_string).unwrap_or_default();
        Some((key, s.id, dir, title))
    }

    fn load_models(&mut self, cx: &mut Context<Self>) {
        if self.models_loaded {
            return;
        }
        // Engine belum menyala: daftar model tersimpan + model agent ACP (klien offline), engine tidak dibangunkan.
        let api = self.store.read(cx).api().unwrap_or_else(crate::core::engine::EngineApi::offline);
        let offline = api.is_offline();
        self.models_loaded = true;
        self.models_gen += 1;
        let load_no = self.models_gen;
        let api2 = api.clone();
        let task = cx.background_spawn(async move { api.list_models().unwrap_or_default() });
        cx.spawn(async move |this, cx| {
            let mut list = task.await;
            // Provider hasil login (sign in) dan kustom dimuat engine bertahap, kadang beberapa detik setelah engine siap:
            // muat ulang sekali lagi agar daftar (dan cache untuk saat engine tidur) tidak tertinggal.
            if !offline && !list.is_empty() {
                let follow = this.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(std::time::Duration::from_secs(8)).await;
                    if follow.update(cx, |s, _| s.models_gen != load_no).unwrap_or(true) {
                        return;
                    }
                    let again = cx.background_spawn(async move { api2.list_models().unwrap_or_default() }).await;
                    follow
                        .update(cx, |s, cx| {
                            if s.models_gen == load_no && !again.is_empty() {
                                let limits = again.iter().filter_map(|m| Some((format!("{}/{}", m.provider_id, m.model_id), m.context_limit?))).collect();
                                s.chat.update(cx, |c, _| c.set_context_limits(limits));
                                s.models = again;
                                cx.notify();
                            }
                        })
                        .ok();
                })
                .detach();
            }
            this.update(cx, |s, cx| {
                // Engine baru saja tidur: model engine yang sudah dimuat di sesi ini lebih lengkap daripada cache —
                // pertahankan, dan ambil hanya model agent ACP dari daftar offline.
                if offline && s.models.iter().any(|m| !crate::core::acp::is_acp_provider(&m.provider_id)) {
                    let mut kept: Vec<_> = s.models.iter().filter(|m| !crate::core::acp::is_acp_provider(&m.provider_id)).cloned().collect();
                    kept.extend(list.into_iter().filter(|m| crate::core::acp::is_acp_provider(&m.provider_id)));
                    list = kept;
                }
                if s.chat.read(cx).model.is_none() {
                    let saved = crate::core::chat_store::read_pref("zandor.model");
                    // tersimpan → model chat bawaan (Pengaturan) → pertama kali: DeepSeek dari opencode → model pertama
                    let by_key = |k: String| list.iter().find(|m| format!("{}/{}", m.provider_id, m.model_id) == k);
                    let default_chat = crate::core::model_prefs::ModelPrefsStore::global(cx).and_then(|p| p.read(cx).prefs.default_chat.as_ref().map(|r| r.key()));
                    let pick = saved
                        .and_then(by_key)
                        .or_else(|| default_chat.and_then(by_key))
                        .or_else(|| crate::core::model_prefs::first_run_model(&list))
                        .or(list.first());
                    if let Some(m) = pick {
                        let r = crate::core::engine::ModelRef { provider_id: m.provider_id.clone(), model_id: m.model_id.clone() };
                        s.chat.update(cx, |c, _| c.model = Some(r));
                    }
                }
                // daftar dari klien offline dimuat ulang begitu engine menyala (pengamat `engine`)
                s.models_loaded = !list.is_empty() && !offline;
                // Engine mati → daftar kosong; pertahankan daftar terakhir agar picker tidak hilang.
                if list.is_empty() && !s.models.is_empty() {
                    cx.notify();
                    return;
                }
                let limits = list.iter().filter_map(|m| Some((format!("{}/{}", m.provider_id, m.model_id), m.context_limit?))).collect();
                s.chat.update(cx, |c, _| c.set_context_limits(limits));
                s.models = list;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        self.load_models(cx);
        // pengaturan memori bisa berubah dari halaman Memori: muat ulang saat sesi/terpilih berubah
        self.mem_settings = crate::core::mem::parse_settings(&super::memory_page::read(crate::core::mem::FILE_SETTINGS));
        if let Some((_, id, dir, _)) = self.current(cx) {
            if !dir.is_empty() {
                self.chat.update(cx, |c, cx| c.open(&dir, &id, cx));
            }
        }
    }

    fn pick_voice_device(&mut self, id: String, cx: &mut Context<Self>) {
        crate::core::chat_store::write_pref(crate::voice::DEVICE_KEY, &id);
        self.voice_device = id;
        self.voice_menu = false;
        cx.notify();
    }

    /// Tombol mic: mulai dikte, atau minta berhenti (hasil terakhir tetap datang sebelum sesi berakhir).
    fn toggle_voice(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        use crate::core::chat_store::read_pref;
        use crate::voice_stt::{model_ready, parse_corrections, VoiceConfig, VoiceEvent};
        if let Some(r) = &self.voice_run {
            r.session.stop();
            return;
        }
        let (language, model) = {
            let st = crate::core::settings::SettingsStore::global(cx).read(cx);
            (st.str("voiceLanguage"), st.str("voiceModel"))
        };
        if !model_ready(&model) {
            let title = cx.global::<I18n>().tp("voice.modelMissing", &[("model", &model)]);
            let desc = Some(SharedString::from(cx.global::<I18n>().t("voice.modelMissingHint")));
            crate::ui::Toasts::show(crate::ui::ToastInput { title: title.into(), description: desc, tone: crate::ui::ToastTone::Warning, timeout_ms: None, action: None }, cx);
            return;
        }
        let cfg = VoiceConfig {
            device: self.voice_device.clone(),
            language,
            model,
            vocabulary: read_pref(crate::voice::VOCAB_KEY).unwrap_or_default(),
            corrections: parse_corrections(&read_pref(crate::voice::CORRECTIONS_KEY).unwrap_or_default()),
        };
        gpui::Focusable::focus_handle(self.input.read(cx), cx).focus(window, cx);
        let (text, caret) = {
            let i = self.input.read(cx);
            (i.text().to_string(), i.caret())
        };
        let caret = (0..=caret.min(text.len())).rev().find(|&c| text.is_char_boundary(c)).unwrap_or(0);
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<VoiceEvent>();
        let session = crate::voice_session::VoiceSession::start(cfg, tx);
        self.voice_run = Some(VoiceRun {
            session,
            phase: VoicePhase::Loading,
            prefix: text[..caret].to_string(),
            suffix: text[caret..].to_string(),
            finals: vec![],
            tentative: String::new(),
            last: text,
            level: 0.0,
        });
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some(ev) = rx.next().await {
                let stopped = matches!(ev, VoiceEvent::Stopped);
                if this.update(cx, |s, cx| s.on_voice(ev, cx)).is_err() || stopped {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn on_voice(&mut self, ev: crate::voice_stt::VoiceEvent, cx: &mut Context<Self>) {
        use crate::voice_stt::VoiceEvent as E;
        match ev {
            E::Loading => {}
            E::Listening => {
                if let Some(r) = &mut self.voice_run {
                    r.phase = VoicePhase::Listening;
                }
            }
            E::Level(l) => {
                if let Some(r) = &mut self.voice_run {
                    r.level = l;
                }
            }
            E::Partial(t) => {
                if let Some(r) = &mut self.voice_run {
                    r.tentative = t;
                }
                self.voice_apply(cx);
            }
            E::Final(t) => {
                if let Some(r) = &mut self.voice_run {
                    r.tentative.clear();
                    if !t.trim().is_empty() {
                        r.finals.push(t);
                    }
                }
                self.voice_apply(cx);
            }
            E::Refined(t) => {
                // Ganti semua ujaran final dengan hasil utuh, tetapi hanya bila pengguna tidak mengedit selama dikte
                // (selain itu ujaran lama sudah menjadi bagian teks pengguna dan akan terduplikasi).
                let cur = self.input.read(cx).text().to_string();
                if let Some(r) = &mut self.voice_run {
                    if cur == r.last {
                        r.tentative.clear();
                        r.finals = vec![t];
                    }
                }
                self.voice_apply(cx);
            }
            E::Error(e) => {
                let msg = cx.global::<I18n>().tp("voice.error", &[("error", &e)]);
                crate::ui::Toasts::show(crate::ui::ToastInput { title: msg.into(), description: None, tone: crate::ui::ToastTone::Danger, timeout_ms: None, action: None }, cx);
            }
            E::Stopped => self.voice_run = None,
        }
        cx.notify();
    }

    /// Tulis hasil dikte ke composer di jangkar kursor. Bila pengguna mengedit saat dikte (teks beda dari yang
    /// terakhir ditulis), teks sekarang menjadi jangkar baru supaya ketikannya tidak tertimpa. Keterbatasan: teks
    /// sementara yang sedang tampil ikut menjadi bagian jangkar itu.
    fn voice_apply(&mut self, cx: &mut Context<Self>) {
        let (cur, caret) = {
            let i = self.input.read(cx);
            (i.text().to_string(), i.caret())
        };
        let Some(r) = &mut self.voice_run else { return };
        if cur != r.last {
            let c = (0..=caret.min(cur.len())).rev().find(|&c| cur.is_char_boundary(c)).unwrap_or(0);
            r.prefix = cur[..c].to_string();
            r.suffix = cur[c..].to_string();
            r.finals.clear();
        }
        let (text, caret) = crate::voice_session::compose_text(&r.prefix, &r.finals, &r.tentative, &r.suffix);
        r.last = text.clone();
        self.input.update(cx, |i, cx| i.set_text_at(text, caret, cx));
    }

    /// Prompt yang bisa dipanggil ulang, terbaru dulu: pesan pengguna sesi aktif lalu prompt terkirim di panel ini.
    fn history_entries(&self, cx: &App) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        if let Some((_, id, _, _)) = self.current(cx) {
            if let Some(st) = self.chat.read(cx).sessions.get(&id) {
                out = st.visible().filter(|m| m.info.role == Role::User).map(crate::core::chat::message_text).collect();
                out.reverse();
            }
        }
        for t in &self.sent_history {
            out.push(t.clone());
        }
        let mut seen = HashSet::new();
        out.into_iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty() && seen.insert(t.clone())).collect()
    }

    fn recall_history(&mut self, dir: i32, cx: &mut Context<Self>) {
        let entries = self.history_entries(cx);
        let Some(next) = crate::core::composer::step_history(entries.len(), self.hist, dir) else { return };
        if self.hist.is_none() {
            self.hist_draft = self.input.read(cx).text().to_string();
        }
        let text = match next {
            Some(i) => entries[i].clone(),
            None => std::mem::take(&mut self.hist_draft),
        };
        self.hist = next;
        self.hist_text = Some(text.clone());
        // ↑ menaruh kursor di awal (↑ lagi = lebih lama), ↓ di akhir (↓ lagi = lebih baru)
        let caret = if dir < 0 { 0 } else { text.len() };
        self.input.update(cx, |i, cx| i.set_text_at(text, caret, cx));
        cx.notify();
    }

    fn submit(&mut self, text: String, cx: &mut Context<Self>) {
        let mut text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        // Engine tidur (hemat RAM): bangunkan, tunggu siap (maks 60 dtk), lalu kirim. Teks tetap di composer selama menunggu.
        let cur_id = self.current(cx).map(|c| c.1);
        let needs_engine = self.chat.read(cx).send_needs_engine(cur_id.as_deref(), cx);
        if needs_engine && (self.engine.read(cx).state.status == "sleeping" || self.waking_send) {
            if !self.waking_send {
                self.waking_send = true;
                crate::core::services::wake_engine(cx);
                cx.spawn(async move |this, cx| {
                    for _ in 0..240 {
                        cx.background_executor().timer(std::time::Duration::from_millis(250)).await;
                        let ready = this.update(cx, |s, cx| s.engine.read(cx).state.info.is_some()).unwrap_or(true);
                        if ready {
                            break;
                        }
                    }
                    this.update(cx, |s, cx| {
                        s.waking_send = false;
                        if s.engine.read(cx).state.info.is_some() {
                            s.submit(text, cx);
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
                cx.notify();
            }
            return;
        }
        self.sent_history.retain(|x| x != &text);
        self.sent_history.insert(0, text.clone());
        self.sent_history.truncate(100);
        self.hist = None;
        if let Some(ps) = crate::core::composer::parse_slash(&text) {
            return self.run_slash(ps, cx);
        }
        if text.starts_with("//") {
            text.remove(0); // `//` = garis miring apa adanya
        }
        if let Some((_, id, _, _)) = self.current(cx) {
            if self.chat.read(cx).sessions.get(&id).is_some_and(|s| s.busy()) {
                // agent sedang bekerja: pesan masuk antrean (dok di atas composer)
                let files = self.assist.files.clone();
                match self.chat.update(cx, |c, cx| c.enqueue(&id, &text, files, cx)) {
                    Ok(_) => {
                        self.input.update(cx, |i, cx| i.set_text("", cx));
                        self.assist.files.clear();
                    }
                    Err(e) => {
                        let msg = cx.global::<I18n>().tp("chat.sendError", &[("error", &e)]);
                        composer_assist::note(cx, msg, crate::ui::ToastTone::Danger);
                    }
                }
                return;
            }
        }
        // Batas memori: RAM komputer hampir penuh → pesan baru ditahan, teks tetap di composer.
        if !crate::core::memguard::allow_new_work(cx) {
            return;
        }
        if self.maybe_suggest_project(&text, cx) {
            return;
        }
        self.input.update(cx, |i, cx| i.set_text("", cx));
        let files = std::mem::take(&mut self.assist.files);
        if let Some((_, id, _, _)) = self.current(cx) {
            self.chat.update(cx, |c, cx| c.send_with(&id, text, files, cx));
            return;
        }
        // Tanpa sesi: buat sesi Chat lalu kirim.
        if self.pending_new {
            return;
        }
        self.pending_new = true;
        self.greet_seed = greet_seed_now();
        // draf dibuat di project terpilih (atau Chat), seperti DraftChat versi React
        let key = self.store.read(cx).selection.key.clone().unwrap_or_else(|| CHAT_KEY.to_string());
        let task = self.store.update(cx, |s, cx| {
            // folder sesi Chat dinamai dari pesan pertama (judul akhir dibuat engine belakangan)
            s.next_folder_title = Some(text.chars().take(60).collect());
            s.create_session(&key, None, true, cx)
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |me, cx| {
                me.pending_new = false;
                match r {
                    Ok(s) => {
                        me.sent_from_draft.insert(s.id.clone());
                        // terapkan pilihan memori/skill tertunda ke sesi Chat baru
                        let (m, k) = std::mem::take(&mut me.pending_memory);
                        if m.is_some() || k.is_some() {
                            me.patch_mem(|st| {
                                if let Some(on) = m {
                                    st.sessions.insert(s.id.clone(), on);
                                }
                                if let Some(on) = k {
                                    st.skill_creator_sessions.insert(s.id.clone(), on);
                                }
                            }, cx);
                        }
                        me.sync(cx);
                        me.chat.update(cx, |c, cx| {
                            c.adopt_draft_mode(&s.id, cx);
                            c.send_with(&s.id, text, files, cx)
                        });
                    }
                    Err(e) => {
                        crate::ui::Toasts::show(
                        crate::ui::ToastInput {
                            title: e.into(),
                            description: None,
                            tone: crate::ui::ToastTone::Danger,
                            timeout_ms: None,
                            action: None,
                        },
                        cx,
                    );
                    }
                }
            })
            .ok();
        })
        .detach();
    }
}

/// .msg__text / .msg .md: gaya teks pesan dari Tampilan → Panel chat.
fn chat_text(d: gpui::Div, t: &Theme) -> gpui::Div {
    let c = &t.chat;
    let p = t.ty(crate::theme::P);
    d.text_size(t.rem(c.size.unwrap_or(p.size)))
        .font_weight(FontWeight(c.weight.unwrap_or(p.weight)))
        .line_height(gpui::relative(c.line.unwrap_or(p.lh)))
        .opacity(c.opacity.unwrap_or(1.))
}

/// Tema untuk isi pesan: ukuran kode mengikuti --z-chat-code-size.
fn msg_theme(t: &Theme) -> Theme {
    let mut m = t.clone();
    if let Some(s) = t.chat.code_size {
        m.types[crate::theme::CODE.id].size = s;
    }
    m
}

/// Warna gelembung (pengguna, AI) dari pengaturan: `chatBubbleUser`/`chatBubbleAi` + `chatBubbleTransparency`
/// (0 = buram, 100 = paling tembus; dibatasi 90% agar gelembung tetap terbaca bila diaktifkan).
fn bubble_colors(t: &Theme, cx: &App) -> (gpui::Hsla, Option<gpui::Hsla>) {
    let st = crate::core::settings::SettingsStore::global(cx).read(cx);
    let tr = (st.num("chatBubbleTransparency") / 100.).clamp(0., 1.) as f32;
    let bg = gpui::Hsla { a: t.colors.bubble.a * (1. - 0.9 * tr), ..t.colors.bubble };
    let user = if st.bool("chatBubbleUser") { bg } else { gpui::transparent_black() };
    (user, st.bool("chatBubbleAi").then_some(bg))
}

/// Lebar kolom isi chat (rem): gaya Tampilan, atau pengaturan chatWidth.
fn chat_width(t: &Theme, cx: &App) -> f32 {
    t.chat.width.unwrap_or_else(|| match crate::core::settings::SettingsStore::global(cx).read(cx).str("chatWidth").as_str() {
        "narrow" => 38.,
        "wide" => 56.,
        _ => rem::CHAT_WIDTH,
    })
}

/// Pesan pengguna: chip lampiran, gelembung teks, dan baris bawah (waktu + aksi) yang muncul saat hover.
/// Data satu render untuk daftar pesan virtual.
struct ChatItems {
    turns: std::rc::Rc<Vec<crate::core::chat::Turn>>,
    sid: String,
    key: String,
    has_pinned: bool,
    /// Jumlah giliran yang disembunyikan `/clear-screen` (0 = tidak ada penanda).
    cleared: usize,
    has_turn_nav: bool,
    has_project: bool,
    /// Folder kerja sesi (untuk kartu dokumen sesi Chat).
    dir: String,
    busy: bool,
    last_assistant: Option<usize>,
    active_ix: Option<usize>,
    loaded: bool,
    retry: Option<(f64, String)>,
    error: Option<String>,
    /// Galat = kuota agent ACP habis: (agent, nama akun aktif, akun lain yang bisa dipakai: (id, nama)).
    limit_switch: Option<LimitSwitch>,
}

impl ChatPanel {
    /// Satu item daftar pesan: [bar pin] + giliran + trailer (memuat/kosong/retry/bekerja/galat).
    fn chat_item(&mut self, ix: usize, c: &ChatItems, cx: &mut Context<Self>) -> AnyElement {
        let _perf = crate::perf::Scope::with_budget("chat.item", std::time::Duration::from_millis(4));
        let t = cx.global::<Theme>().clone();
        let i_owned = cx.global::<I18n>().clone();
        let i = &i_owned;
        let cw = chat_width(&t, cx);
        let gap = t.rem(t.chat.gap.unwrap_or(1.25));
        let wrap = |el: AnyElement| {
            div()
                .w_full()
                .pl(t.space(3))
                .pr(if c.has_turn_nav { t.rem(2.5) } else { t.space(3) })
                .when(ix == 0, |d| d.pt(t.space(3)))
                .child(div().w_full().max_w(t.rem(cw)).mx_auto().when_some(t.chat.font.clone(), |d, f| d.font_family(f)).child(el))
                .into_any_element()
        };
        let off = usize::from(c.has_pinned || c.cleared > 0);
        if off == 1 && ix == 0 {
            let marker = (c.cleared > 0).then(|| self.screen_cleared_marker(&t, i, &c.sid, c.cleared, cx));
            let pins = if c.has_pinned { self.pinned_bar(&t, i, &c.sid, &c.turns, cx) } else { None };
            return wrap(div().flex().flex_col().children(marker).children(pins).into_any_element());
        }
        let k = ix - off;
        if k >= c.turns.len() {
            // Saat maskot tampil, daftar chat memanjang ke bawah pita maskot (lihat `body`): beri ruang ekstra agar pesan
            // terakhir tidak tertutup maskot saat digulir ke dasar.
            let peek = if chat_backdrop::mascot_visible(cx) { t.rem(chat_backdrop::MASCOT_PEEK_REM) } else { gpui::px(0.) };
            let mut inner = div().flex().flex_col().gap(gap).pb(t.space(3) + peek);
            // Saat memuat, indikator tampil di tengah kanvas (lapisan di `body`), bukan di pojok daftar.
            if c.loaded && c.turns.is_empty() {
                inner = inner.child(div().text_color(t.colors.fg_muted).child(i.t("chat.empty")));
            }
            if let Some((attempt, message)) = &c.retry {
                inner = inner.child(div().text_color(t.colors.warning).child(i.tp("chat.retry", &[("attempt", &attempt.to_string()), ("message", message)])));
            } else if c.busy && c.active_ix.is_none() {
                inner = inner.child(div().flex().items_center().gap(t.space(2)).text_color(t.colors.fg_muted).child(working("chat-working")).child(i.t("chat.working")));
            }
            if let Some(qcard) = self.inline_question(&c.sid, cx) {
                inner = inner.child(qcard);
            }
            if let Some(e) = &c.error {
                // Galat yang sama sudah tampil di bawah jawaban asisten terakhir → jangan diulang.
                let dup = c.last_assistant.and_then(|k| c.turns[k].message.info.error.as_ref()).is_some_and(|me| me.message.trim() == e.trim());
                if !dup {
                    inner = inner.child(div().text_color(t.colors.danger).child(chat_parts::friendly_error(i, e)));
                }
                if let Some(ls) = &c.limit_switch {
                    inner = inner.child(limit_card(&t, i, ls, cx));
                }
            }
            return wrap(inner.into_any_element());
        }
        let turn = &c.turns[k];
        let m = &turn.message;
        let streaming = c.active_ix == Some(k);
        let me = cx.entity().downgrade();
        let mut extra: Option<AnyElement> = None;
        let (bub_user, bub_ai) = bubble_colors(&t, cx);
        let el = match m.info.role {
            Role::User => {
                // Penanda ringkasan (compaction): tampil di jawaban ringkasannya; selama dibuat, penanda berkilau di sini.
                if let Some(auto) = crate::core::model_switch::compaction(m) {
                    if c.turns.get(k + 1).is_some_and(|n| crate::core::model_switch::is_summary(&n.message)) {
                        return wrap(div().into_any_element());
                    }
                    // Masih dibuat hanya bila ini perintah terakhir dan sesi sibuk.
                    let pending = c.busy && c.turns[k + 1..].iter().all(|n| n.message.info.role != Role::User);
                    // Agent ACP (/compact bawaan): jawaban kosongnya dilewati, ukuran sesudah dari jawaban berikutnya.
                    let rest = c.turns[k + 1..].iter().skip_while(|n| n.message.info.role == Role::Assistant && crate::core::model_switch::is_silent(&n.message));
                    let size = (!pending).then(|| crate::core::model_switch::compaction_sizes(c.turns[..k].iter().map(|n| &n.message.info), None, rest.map(|n| &n.message.info))).flatten();
                    return wrap(div().w_full().child(chat_parts::compaction_row(&t, i, auto, size, None, pending, &m.info.id, |_, _, _| {})).into_any_element());
                }
                if let Some(card) = self.agent_result_msg(&t, i, &m.info.id, &crate::core::chat::message_text(m), cx) {
                    return wrap(div().w_full().mb(t.rem(t.chat.gap.unwrap_or(1.25))).child(card).into_any_element());
                }
                let tb = self.message_toolbar(&t, i, turn, &c.sid, &c.key, false, cx);
                let body = user_msg(&t, i, m, &c.dir, SharedString::from(format!("m-{}", m.info.id)), tb, bub_user).unwrap_or_else(|| div().into_any_element());
                // Penanda ganti model/penalaran dibanding pesan pengguna sebelumnya.
                let models = &self.models;
                let default_variant = |p: &str, mid: &str| models.iter().find(|x| x.provider_id == p && x.model_id == mid).and_then(|x| x.default_variant.clone());
                let switch = crate::core::model_switch::around(c.turns[..k].iter().map(|tn| &tn.message.info), c.turns[k + 1..].iter().map(|tn| &tn.message.info))
                    .and_then(|(prev, next)| crate::core::model_switch::between(prev, next, &default_variant));
                match switch {
                    Some(sw) => {
                        let name_of = |p: &str, mid: &str| models.iter().find(|x| x.provider_id == p && x.model_id == mid).map(|x| x.name.clone()).unwrap_or_else(|| crate::core::model_switch::title_case(mid));
                        div().flex().flex_col().w_full().child(chat_parts::model_switch_row(&t, i, cx, &sw, &name_of, &m.info.id)).child(body).into_any_element()
                    }
                    None => body,
                }
            }
            Role::Assistant => {
                // Jawaban kosong agent setelah /compact bawaannya: penanda ringkasan di atasnya sudah cukup.
                if k.checked_sub(1).is_some_and(|p| crate::core::model_switch::compaction(&c.turns[p].message).is_some()) && crate::core::model_switch::is_silent(m) {
                    return wrap(div().into_any_element());
                }
                let pid = m.info.provider_id.clone();
                let provider_name = self.models.iter().find(|x| Some(&x.provider_id) == pid.as_ref()).map(|x| x.provider_name.clone())
                    // Model tak ada di daftar (agent dinonaktifkan/daftar belum dimuat): jangan tampilkan id mentah "acp-claude".
                    .or_else(|| pid.map(|p| crate::core::acp::agents::by_provider(&p).map_or(p, |a| a.name.to_string())))
                    .unwrap_or_default();
                let is_last = c.last_assistant == Some(k) && !c.busy;
                let tb = (m.info.completed.is_some() && !streaming).then(|| self.message_toolbar(&t, i, turn, &c.sid, &c.key, is_last, cx));
                let interrupted = !streaming && c.loaded && crate::core::resume::is_interrupted(&m.info, c.busy);
                let resume_note = k.checked_sub(1).and_then(|p| crate::core::resume::resume_note(&c.turns[p].message)).map(String::from);
                let model_name = self.models.iter().find(|x| Some(&x.provider_id) == m.info.provider_id.as_ref() && Some(&x.model_id) == m.info.model_id.as_ref()).map(|x| x.name.clone());
                let menu_open = self.msg_menu.as_ref().is_some_and(|(id, _)| *id == m.info.id);
                let footer = chat_parts::ReplyFooter::from_setting(&crate::core::settings::SettingsStore::global(cx).read(cx).str("chatReplyFooter"), menu_open);
                let ctx = chat_parts::TurnCtx { interrupted, can_resume: interrupted && is_last, resume_note, sid: c.sid.clone(), model_name, footer };
                // kartu kesimpulan menetap di bawah jawaban terakhir tiap pertukaran; tombol aktif hanya di jawaban terakhir
                if c.loaded && c.turns.get(k + 1).is_none_or(|n| n.message.info.role == Role::User) {
                    let owner = c.turns[..k].iter().rev().find(|x| x.message.info.role == Role::User).map(|x| x.message.info.id.clone());
                    let found = owner.and_then(|uid| self.chat.read(cx).next_steps.get(&c.sid).and_then(|v| v.iter().find(|n| n.for_msg == uid)).cloned());
                    // Grill me/Plan punya kartu lanjutan sendiri di atas composer; kartu saran di jawaban terakhir disembunyikan.
                    let mode_card = is_last && { let ch = self.chat.read(cx); ch.work_mode(Some(&c.sid)) != crate::core::work_mode::WorkMode::Build && ch.turn_mode(&c.sid) != crate::core::work_mode::WorkMode::Build };
                    if let Some(ns) = found.filter(|_| !mode_card) {
                        let active = is_last && ns.chosen.is_none();
                        extra = Some(self.render_next_steps(&t, i, &c.sid, &ns, active, cx));
                    }
                }
                // Ringkasan percakapan: cukup penanda di tengah; isinya dibuka lewat klik.
                let summary_head = crate::core::model_switch::is_summary(m).then(|| {
                    let auto = k.checked_sub(1).and_then(|p| crate::core::model_switch::compaction(&c.turns[p].message)).unwrap_or(false);
                    let key = format!("sum-{}", m.info.id);
                    let open = self.expanded.contains(&key);
                    let before = c.turns[..k.saturating_sub(1)].iter().map(|n| &n.message.info);
                    let size = crate::core::model_switch::compaction_sizes(before, Some(&m.info), c.turns[k + 1..].iter().map(|n| &n.message.info));
                    (open, chat_parts::compaction_row(&t, i, auto, size, Some(open), streaming, &m.info.id, chat_parts::toggle_key(&me, key)))
                });
                if let Some((false, head)) = summary_head {
                    return wrap(div().w_full().child(head).into_any_element());
                }
                let msg = chat_parts::assistant_msg(&t, i, cx, &me, turn, &self.expanded, streaming, c.has_project, &c.dir, &provider_name, tb, &ctx);
                let msg = match bub_ai {
                    // Gelembung AI (opsional): kartu lembut di belakang jawaban, berguna di atas dekorasi latar.
                    Some(bg) => div().w_full().px(t.space(3)).py(t.space(2)).rounded(t.rem(rem::RADIUS_LG)).bg(bg).child(msg).into_any_element(),
                    None => msg,
                };
                match summary_head {
                    Some((_, head)) => div().flex().flex_col().w_full().child(head).child(msg).into_any_element(),
                    None => msg,
                }
            }
        };
        let hl = self.focused_msg.as_deref() == Some(m.info.id.as_str());
        // Pesan pengguna membawa footer setinggi CONTROL_SM di bawah bubble. Jarak ke pesan AI atas/bawah disamakan:
        // S = max(gap, tinggi footer); bawah = footer + (S − footer), atas = gap + (S − gap).
        let g = t.chat.gap.unwrap_or(1.25);
        let (mt, mb) = if m.info.role == Role::User {
            let s = g.max(crate::theme::rem::CONTROL_SM);
            (if k > 0 { s - g } else { 0. }, s - crate::theme::rem::CONTROL_SM)
        } else {
            (0., g)
        };
        wrap(div().w_full().flex().flex_col().mt(t.rem(mt)).mb(t.rem(mb)).rounded(t.rem(crate::theme::rem::RADIUS_LG)).when(hl, |d| d.border_1().border_color(t.colors.focus)).child(el).children(extra).into_any_element())
    }
}

/// Info lampiran untuk kartu: ukuran, apakah teks, jumlah baris, dan cuplikan awal. Di-cache per path+mtime.
struct AttMeta {
    size: u64,
    text: bool,
    lines: Option<usize>,
    snippet: String,
}

fn att_meta(path: &str) -> std::sync::Arc<AttMeta> {
    use std::sync::{Arc, Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<std::collections::HashMap<String, (Option<std::time::SystemTime>, Arc<AttMeta>)>>> = OnceLock::new();
    let md = std::fs::metadata(path).ok();
    let mtime = md.as_ref().and_then(|m| m.modified().ok());
    let cache = CACHE.get_or_init(Default::default);
    if let Some((mt, v)) = cache.lock().ok().and_then(|c| c.get(path).cloned()) {
        if mt == mtime {
            return v;
        }
    }
    let size = md.map(|m| m.len()).unwrap_or(0);
    let (mut text, mut lines, mut snippet) = (false, None, String::new());
    if size <= 2 * 1024 * 1024 {
        if let Ok(bytes) = std::fs::read(path) {
            if !bytes.iter().take(8192).any(|b| *b == 0) {
                if let Ok(s) = std::str::from_utf8(&bytes) {
                    text = true;
                    lines = Some(s.lines().count().max(1));
                    snippet = s.lines().take(4).map(|l| l.chars().take(80).collect::<String>()).collect::<Vec<_>>().join("
");
                }
            }
        }
    }
    let v = Arc::new(AttMeta { size, text, lines, snippet });
    if let Ok(mut c) = cache.lock() {
        c.insert(path.to_string(), (mtime, v.clone()));
    }
    v
}

/// Ukuran berkas ringkas mengikuti bahasa UI (koma desimal di ID): `512 B`, `2,4 KB`, `1,1 MB`.
fn fmt_size(b: u64) -> String {
    let (v, u) = if b < 1024 { return format!("{b} B") } else if b < 1024 * 1024 { (b as f64 / 1024., "KB") } else { (b as f64 / 1048576., "MB") };
    let s = if v < 10. { format!("{v:.1}") } else { format!("{v:.0}") };
    let s = crate::i18n::localize_decimal(s);
    format!("{s} {u}")
}

fn user_msg(t: &Theme, i: &I18n, m: &ChatMessage, dir: &str, id: SharedString, toolbar: AnyElement, bubble_bg: gpui::Hsla) -> Option<AnyElement> {
    let text = message_text(m);
    let mut attachments: Vec<(String, Option<String>)> = Vec::new();
    for p in &m.parts {
        match &p.kind {
            PartKind::File { filename, url, .. } => {
                let path = crate::core::attachments::path_from_file_url(url).or_else(|| {
                    (!url.is_empty() && !url.starts_with("data:") && !url.starts_with("http://") && !url.starts_with("https://"))
                        .then(|| crate::core::acp::convert::absolute_path(url, dir))
                });
                let name = filename
                    .clone()
                    .or_else(|| path.as_deref().and_then(|x| x.rsplit(['\\', '/']).next()).map(str::to_string))
                    .unwrap_or_else(|| url.rsplit(['\\', '/']).next().unwrap_or("").to_string());
                attachments.push((name, path));
            }
            PartKind::Text { text, synthetic: true } => {
                for (name, path) in crate::core::attachments::attachments_from_note(text) {
                    let abs = path.map(|x| crate::core::acp::convert::absolute_path(&x, dir));
                    attachments.push((name, abs));
                }
            }
            _ => {}
        }
    }
    if text.is_empty() && attachments.is_empty() {
        return None;
    }
    // Lampiran tanpa path (mis. dikirim sebagai data: URI) atau path yang sudah tak ada: cari berkas bernama sama
    // di folder kerja sesi (lampiran disalin ke sana saat dikirim).
    for (name, path) in attachments.iter_mut() {
        if path.as_deref().is_some_and(|p| std::path::Path::new(p).is_file()) || name.is_empty() || dir.is_empty() {
            continue;
        }
        let cand = std::path::Path::new(dir).join(&*name);
        if cand.is_file() {
            *path = Some(cand.to_string_lossy().into_owned());
        }
    }
    use chrono::TimeZone;
    let created = chrono::Local.timestamp_millis_opt(m.info.created as i64).single();
    let short = created.map(|d| d.format("%-d %b %H.%M").to_string()).unwrap_or_default();
    let full = created.map(|d| d.format("%A, %-d %B %Y %H.%M.%S %Z").to_string()).unwrap_or_default();
    let mut bubble = div()
        .max_w_full()
        .px(t.space(3))
        .py(t.space(2))
        .rounded(t.rem(rem::RADIUS_LG))
        .bg(bubble_bg);
    // Gambar tampil langsung di atas gelembung; berkas lain = tautan teks berikon di dalam gelembung (bisa diklik).
    let mut images = div().flex().flex_wrap().justify_end().gap(t.space(2)).max_w_full();
    let mut has_images = false;
    let mut links = div().flex().flex_wrap().items_center().gap_x(t.space(3)).gap_y(t.space(1)).max_w_full().min_w_0().when(!text.is_empty(), |d| d.mb(t.space(2)));
    let mut has_links = false;
    for (idx, (name, target)) in attachments.into_iter().enumerate() {
        let tip = if target.is_some() { i.tp("doc.open", &[("name", &name)]) } else { name.clone() };
        let lower = name.to_lowercase();
        let ext = lower.rsplit_once('.').map(|(_, e)| e.to_string()).unwrap_or_default();
        let local = target.clone().filter(|p| std::path::Path::new(p).is_file());
        let is_img = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "ico");
        let size = local.as_deref().map(|p| fmt_size(att_meta(p).size));
        let on_click = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| match &target {
            Some(p) if std::path::Path::new(p).is_file() => {
                crate::shell::docs_panel::DocsState::global(cx).update(cx, |d, cx| d.open_file(p.clone(), cx));
            }
            Some(_) => {
                let title = cx.global::<I18n>().t("doc.outside");
                crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Warning, ..crate::ui::ToastInput::new(title) }, cx);
            }
            None => {
                let title = cx.global::<I18n>().t("file.noPath");
                crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Warning, ..crate::ui::ToastInput::new(title) }, cx);
            }
        };
        let el = div().id(SharedString::from(format!("{id}-att-{idx}"))).cursor_pointer().tooltip(crate::ui::tooltip::text_tooltip(tip.into())).on_click(on_click);
        if let (true, Some(p)) = (is_img, local.as_ref()) {
            // Ukuran elemen = ukuran gambar yang sudah diskalakan (maks 20×12rem), agar radius jatuh tepat di sudut gambar
            // (dengan `Contain` radius dipasang di batas elemen yang lebih besar, sehingga sudut gambar tetap siku).
            let (w, h) = fit_size(p, t.rem(20.), t.rem(12.));
            images = images.child(
                el.w(w)
                    .h(h)
                    .hover(|s| s.opacity(0.9))
                    .child(gpui::img(crate::ui::thumb::source(p.as_str(), crate::ui::thumb::LARGE)).size_full().rounded(t.rem(rem::RADIUS_LG)).object_fit(gpui::ObjectFit::Cover)),
            );
            has_images = true;
            continue;
        }
        links = links.child(
            el.flex()
                .items_center()
                .gap(t.space(1))
                .min_w_0()
                .max_w(t.rem(18.))
                .small(t)
                .child(crate::shell::file_icons::file_type_icon(t, &name, false, false, rem::ICON_SM))
                .child(div().min_w_0().truncate().text_color(t.colors.fg).hover(|s| s.underline()).child(name))
                .when_some(size, |d, s| d.child(div().flex_none().text_color(t.colors.fg_subtle).child(s))),
        );
        has_links = true;
    }
    if has_links {
        bubble = bubble.child(links);
    }
    let show_bubble = has_links || !text.is_empty();
    if !text.is_empty() {
        bubble = bubble.child(chat_text(div(), t).child(text));
    }
    Some(
        div()
            .id(id.clone())
            .group("umsg")
            .flex()
            .flex_col()
            .items_end()
            .self_end()
            .max_w(gpui::relative(0.85))
            .when(has_images, |d| d.child(images.when(show_bubble, |d| d.mb(t.space(2)))))
            .when(show_bubble, |d| d.child(div().min_w_0().max_w_full().child(bubble)))
            // footer di bawah bubble: tinggi tetap (CONTROL_SM) selalu dicadangkan agar layout tidak melompat saat hover
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_end()
                    .h(t.rem(rem::CONTROL_SM))
                    .gap(t.space(2))
                    .invisible()
                    .group_hover("umsg", |s| s.visible())
                    .child(
                        div()
                            .id(SharedString::from(format!("{id}-time")))
                            .small(t)
                            .text_color(t.colors.fg_subtle)
                            .whitespace_nowrap()
                            .tooltip(crate::ui::tooltip::text_tooltip(full.into()))
                            .child(short),
                    )
                    .child(toolbar),
            )
            .into_any_element(),
    )
}

impl Render for ChatPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _perf = crate::perf::Scope::new("chat.render");
        self.swap_draft(cx);
        self.sync_chips(cx);
        let t = cx.global::<Theme>().clone();
        let i_owned = cx.global::<I18n>().clone();
        let i = &i_owned;
        let me = cx.entity().downgrade();
        let tabs_bar = self.tabs_bar(&t, i, cx);
        let cur = self.current(cx);
        // Sesi Arena (ADR-090): area chat diganti grid peserta dengan composer siarnya sendiri.
        let arena_id = cur.as_ref().and_then(|c| crate::core::arena::ArenaStore::try_global(cx).and_then(|a| a.read(cx).arena_of_session(&c.1).map(|x| x.id.clone())));
        if let Some(aid) = arena_id {
            let view = match &self.arena_view {
                Some(v) if v.read(cx).arena_id() == aid => v.clone(),
                _ => {
                    let v = cx.new(|cx| super::arena_view::ArenaView::new(aid.clone(), cx));
                    self.arena_view = Some(v.clone());
                    v
                }
            };
            let sid = cur.as_ref().map(|c| c.1.clone());
            chat_backdrop::on_session(sid.clone(), cx);
            if self.focused_sid != sid {
                let fh = view.read(cx).focus_handle(cx);
                fh.focus(window, cx);
                super::browser::release_webview_focus();
                self.focused_sid = sid;
            }
            return div().flex().flex_col().size_full().relative().child(tabs_bar).child(div().flex_1().min_h_0().child(view)).into_any_element();
        }
        self.arena_view = None;
        // fokus otomatis ke composer saat sesi aktif berganti (mis. sesi baru)
        let cur_id = cur.as_ref().map(|c| c.1.clone());
        chat_backdrop::on_session(cur_id.clone(), cx);
        if cur_id != self.focused_sid || !self.booted {
            self.booted = true;
            // Dipilih lewat klik sidebar: fokus tetap di daftar sesi (Delete = hapus sesi), composer tidak merebutnya.
            if !super::sidebar::KEEP_FOCUS.swap(false, std::sync::atomic::Ordering::Relaxed) {
                let fh = gpui::Focusable::focus_handle(self.input.read(cx), cx);
                fh.focus(window, cx);
                super::browser::release_webview_focus();
            }
            self.focused_sid = cur_id;
        }
        let engine_ready = self.engine.read(cx).state.info.is_some();
        let engine_sleeping = self.engine.read(cx).state.status == "sleeping";
        // Sesi yang tampil tidak boleh dilepas dari memori; bila sudah dilepas (lama tak dilihat), muat ulang riwayatnya.
        if let Some((_, id, dir, _)) = cur.as_ref() {
            let (id, dir) = (id.clone(), dir.clone());
            self.chat.update(cx, |c, cx| {
                if c.is_evicted(&id) && !dir.is_empty() {
                    c.open(&dir, &id, cx);
                } else {
                    c.touch(&id);
                }
            });
        }
        // Salinan ringan (tanpa riwayat pesan) + giliran yang sudah digabung: satu kali clone pesan per frame, bukan dua.
        // Giliran tergabung di-cache per (sesi, rev, revert): ketikan di composer dan notify lain tidak lagi meng-clone riwayat.
        let (state, turns): (Option<ChatState>, std::rc::Rc<Vec<crate::core::chat::Turn>>) = {
            let src = cur.as_ref().and_then(|(_, id, _, _)| self.chat.read(cx).sessions.get(id));
            match src {
                Some(s) => {
                    let cut = self.screen_cleared.get(&s.session_id).copied().unwrap_or(0);
                    let key = (s.session_id.clone(), s.rev, s.revert.clone(), cut);
                    let hit = self.turns_cache.as_ref().filter(|(k, _)| *k == key).map(|(_, t)| t.clone());
                    let turns = hit.unwrap_or_else(|| {
                        let mut all = s.turns();
                        all.drain(..crate::core::composer::visible_from(cut, all.len()));
                        let t = std::rc::Rc::new(all);
                        self.turns_cache = Some((key, t.clone()));
                        t
                    });
                    (Some(s.render_view()), turns)
                }
                None => (None, std::rc::Rc::new(vec![])),
            }
        };

        let busy = state.as_ref().is_some_and(|s| s.busy());
        let needs_attention = state.as_ref().is_some_and(|s| !s.permissions.is_empty() || !s.questions.is_empty());
        let has_error = state.as_ref().is_some_and(|s| s.error.is_some());
        let input_len = self.input.read(cx).text().len();
        let typing_changed = input_len != self.last_input_len && input_len > 0;
        self.last_input_len = input_len;
        chat_backdrop::report_chat_activity(busy, typing_changed, needs_attention, has_error, false, cx);
        // "Bekerja selama …" diperbarui tiap detik hanya saat sesi berjalan (useNow).
        if busy && !self.ticking {
            self.ticking = true;
            cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(std::time::Duration::from_secs(1)).await;
                let go = this.update(cx, |s, cx| {
                    let busy = s.current(cx).and_then(|c| s.chat.read(cx).sessions.get(&c.1).map(|x| x.busy())).unwrap_or(false);
                    if !busy {
                        s.ticking = false;
                    }
                    cx.notify();
                    busy
                });
                if !matches!(go, Ok(true)) {
                    break;
                }
            })
            .detach();
        }
        let voice_btn = {
            let ok = crate::voice::supported();
            let (glyph, tip, variant, loading) = match self.voice_run.as_ref().map(|r| r.phase) {
                None => ("mic", if ok { i.t("voice.start") } else { i.t("voice.unsupported") }, ButtonVariant::Ghost, false),
                Some(VoicePhase::Loading) => ("mic", i.t("voice.loading"), ButtonVariant::Ghost, true),
                Some(VoicePhase::Listening) => ("stop", i.t("voice.stop"), ButtonVariant::Danger, false),
            };
            icon_button("chat-voice", glyph, tip)
                .size(ControlSize::Sm)
                .variant(variant)
                .disabled(!ok || !(engine_ready || engine_sleeping) || loading)
                .on_click(cx.listener(|s, _, w, cx| s.toggle_voice(w, cx)))
        };
        // Titik level mikrofon (hanya saat merekam): memudar saat hening, menyala saat ada suara.
        let voice_level = self.voice_run.as_ref().filter(|r| r.phase == VoicePhase::Listening).map(|r| {
            div().flex_none().w(t.rem(0.5)).h(t.rem(0.5)).rounded_full().bg(t.colors.success).opacity(0.25 + 0.75 * r.level)
        });
        let voice_dev = {
            let me = cx.entity().downgrade();
            let cur = self.voice_device.clone();
            let mut entries = vec![{
                let me = me.clone();
                crate::ui::entry(i.t("voice.defaultDevice"), move |_, cx| {
                    me.update(cx, |s, cx| s.pick_voice_device(String::new(), cx)).ok();
                })
                .checked(cur.is_empty())
            }];
            if self.voice_devices.is_empty() {
                entries.push(crate::ui::entry(i.t("voice.noDevice"), |_, _| {}).disabled(true));
            }
            for (n, d) in self.voice_devices.iter().enumerate() {
                let me = me.clone();
                let id = d.id.clone();
                let label = if d.label.is_empty() { i.tp("voice.deviceN", &[("n", &(n + 1).to_string())]) } else { d.label.clone() };
                entries.push(crate::ui::entry(label, move |_, cx| {
                    me.update(cx, |s, cx| s.pick_voice_device(id.clone(), cx)).ok();
                })
                .checked(cur == d.id));
            }
            let ok = crate::voice::supported();
            div()
                .relative()
                .child(
                    icon_button("chat-voice-dev", "chevron_down", i.t("voice.device"))
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .disabled(!ok || self.voice_run.is_some())
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.voice_menu = !s.voice_menu;
                            if s.voice_menu {
                                s.voice_devices = crate::voice::audio_inputs();
                            }
                            cx.notify();
                        })),
                )
                .when(self.voice_menu, |d| {
                    d.child(crate::ui::menu_popup("m-voice", &t, entries, gpui::Anchor::BottomRight, move |_, cx| {
                        me.update(cx, |s, cx| {
                            s.voice_menu = false;
                            cx.notify();
                        })
                        .ok();
                    }))
                })
        };
        let send_btn = if busy {
            let id = cur.as_ref().map(|c| c.1.clone()).unwrap_or_default();
            icon_button("chat-stop", "stop_filled", i.t("chat.stop"))
                // Fill (solid) seperti tombol kirim, bukan latar merah tipis.
                .variant(ButtonVariant::Solid)
                .round(true)
                .on_click(cx.listener(move |s, _, _, cx| s.chat.update(cx, |c, cx| c.abort(&id, cx))))
        } else {
            icon_button("chat-send", "arrow_up", i.t("chat.send"))
                .variant(ButtonVariant::Solid)
                .round(true)
                // Engine tidur tetap boleh dikirim: `submit` membangunkannya lalu mengirim setelah siap.
                .disabled((!engine_ready && !engine_sleeping) || self.waking_send)
                .on_click(cx.listener(|s, _, _, cx| {
                    let text = s.input.read(cx).text().to_string();
                    s.submit(text, cx);
                }))
        };
        let model_icon_only = self.composer_w > 0. && self.composer_w < 390.;
        let hide_secondary = self.composer_w > 0. && self.composer_w < 430.;
        let hide_info = self.composer_w > 0. && self.composer_w < 360.;
        let model_max_w = if self.composer_compact { 8.0 } else { rem::SPACE[7] * 3. };
        let can_queue = busy && !self.input.read(cx).text().trim().is_empty();
        let add_btn = can_queue.then(|| {
            icon_button("chat-queue", "arrow_up", i.t("queue.add")).variant(ButtonVariant::Solid).round(true).on_click(cx.listener(|s, _, _, cx| {
                let text = s.input.read(cx).text().to_string();
                s.submit(text, cx);
            }))
        });
        let model_sel = self.model_picker(&t, i, model_icon_only, model_max_w, window.viewport_size().height, cx);
        let info_sid = cur.as_ref().map(|c| c.1.clone()).unwrap_or_default();
        let info_el = if hide_info { None } else { self.composer_info(&t, i, &info_sid, cx) };
        let cw = chat_width(&t, cx);
        let ratio = t.chat.composer_ratio.unwrap_or(rem::CHAT_COMPOSER_RATIO);
        let sug = self.suggest(cx);
        let intercept = sug.as_ref().is_some_and(|s| !s.entries.is_empty() || s.status.is_some());
        if self.input.read(cx).intercept != intercept {
            self.input.update(cx, |inp, _| inp.intercept = intercept);
        }
        let sug_el = sug.as_ref().map(|s| self.render_suggest(s, cx));
        // berkas yang disebut lewat `@` tampil sebagai badge di input, bukan kartu
        let ctext = self.input.read(cx).text().to_string();
        let card_files: Vec<usize> = self.assist.files.iter().enumerate().filter(|(_, f)| composer_draft::is_image(f) || !self.assist.mentions.iter().any(|(_, u, _)| *u == f.url) && !ctext.contains(&composer_draft::citation(f))).map(|(n, _)| n).collect();
        let chips = (!card_files.is_empty()).then(|| {
            // Kartu lampiran: 3 kolom, maksimal 2 baris terlihat; selebihnya digulir.
            let thumb_side = rem::SPACE[6];
            let card_h = thumb_side + rem::SPACE[2];
            let gap = rem::SPACE[1];
            let card_r = t.inner_radius(rem::RADIUS_XL, rem::SPACE[2]);
            let thumb_r = t.inner_radius(rem::RADIUS_MD, rem::SPACE[1]);
            let mut row = div().id("chips-grid").flex().flex_wrap().flex_1().min_w_0().gap(t.rem(gap)).max_h(t.rem(4. * 2. + gap)).overflow_y_scroll();
            for (n, f) in self.assist.files.iter().enumerate().filter(|(n, _)| card_files.contains(n)) {
                let name = f.filename.clone().unwrap_or_else(|| f.url.clone());
                // gambar: cukup thumbnail persegi dengan tombol hapus melayang (tanpa nama & ekstensi)
                if composer_draft::is_image(f) {
                    let img = if f.url.starts_with("data:") {
                        crate::ui::thumb::data_source(&f.url, crate::ui::thumb::SMALL).map(gpui::img)
                    } else {
                        crate::core::attachments::path_from_file_url(&f.url).map(|p| gpui::img(crate::ui::thumb::source(p, crate::ui::thumb::SMALL)))
                    };
                    let fc = f.clone();
                    let side = t.rem(4.);
                    row = row.child(
                        div()
                            .id(SharedString::from(format!("chip-img-{n}")))
                            .relative()
                            .flex_none()
                            .size(side)
                            .rounded(card_r)
                            .overflow_hidden()
                            .border_1()
                            .border_color(t.colors.border)
                            .bg(t.colors.hover)
                            .cursor_pointer()
                            .tooltip(crate::ui::tooltip::text_tooltip(i.tp("chat.previewFile", &[("name", &name)]).into()))
                            .on_click(cx.listener(move |s, _, _, cx| s.open_preview(&fc, cx)))
                            // overflow_hidden GPUI memotong persegi, jadi gambar sendiri diberi radius
                            .children(img.map(|im| im.size_full().rounded(card_r - gpui::px(1.)).object_fit(gpui::ObjectFit::Cover)))
                            .child(
                                div().absolute().top(t.space(1)).right(t.space(1)).child(
                                    icon_button(SharedString::from(format!("chip-x-{n}")), "close", i.tp("chat.removeAttachment", &[("name", &name)]))
                                        .size(ControlSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .on_click(cx.listener(move |s, _, _, cx| {
                                            cx.stop_propagation();
                                            s.remove_attachment(n, cx);
                                            cx.notify();
                                        })),
                                ),
                            ),
                    );
                    continue;
                }
                let ext = if f.mime == crate::core::attachments::DIRECTORY_MIME { i.t("chat.attachFolderKind") } else { name.rsplit_once('.').map(|(_, e)| e.to_uppercase()).unwrap_or_default() };
                row = row.child(
                    card(&t, SurfaceKind::Inset)
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .w(t.rem(14.))
                        .min_w_0()
                        .h(t.rem(card_h))
                        .px(t.space(1))
                        .rounded(card_r)
                        .small(&t)
                        .child({
                            let fc = f.clone();
                            let label = i.tp("chat.previewFile", &[("name", &name)]);
                            let side = t.rem(thumb_side);
                            let is_dir = f.mime == crate::core::attachments::DIRECTORY_MIME;
                            let thumb: gpui::AnyElement = if f.mime.starts_with("image/") {
                                let img = if f.url.starts_with("data:") {
                                    crate::ui::thumb::data_source(&f.url, crate::ui::thumb::SMALL).map(gpui::img)
                                } else {
                                    crate::core::attachments::path_from_file_url(&f.url).map(|p| gpui::img(crate::ui::thumb::source(p, crate::ui::thumb::SMALL)))
                                };
                                match img {
                                    Some(im) => im.size_full().rounded(thumb_r).object_fit(gpui::ObjectFit::Cover).into_any_element(),
                                    None => super::file_icons::file_type_icon(&t, &name, false, false, rem::ICON_LG),
                                }
                            } else {
                                super::file_icons::file_type_icon(&t, &name, is_dir, false, rem::ICON_LG)
                            };
                            div()
                                .id(SharedString::from(format!("chip-pv-{n}")))
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(side)
                                .rounded(thumb_r)
                                .overflow_hidden()
                                .bg(t.colors.hover)
                                .cursor_pointer()
                                .tooltip(crate::ui::tooltip::text_tooltip(label.into()))
                                .on_click(cx.listener(move |s, _, _, cx| s.open_preview(&fc, cx)))
                                .child(thumb)
                        })
                        .child(div().flex().flex_col().flex_1().min_w_0().child(div().truncate().child(name.clone())).child(div().truncate().text_color(t.colors.fg_subtle).child(ext)))
                        .child(
                            icon_button(SharedString::from(format!("chip-x-{n}")), "close", i.tp("chat.removeAttachment", &[("name", &name)]))
                                .size(ControlSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.remove_attachment(n, cx);
                                    cx.notify();
                                })),
                        ),
                );
            }
            let total = self.assist.files.len().to_string();
            div().flex().items_start().gap(t.space(1)).child(row).child(
                icon_button("chip-clear", "close",i.tp("chat.removeAllAttachments", &[("n", &total)]))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|s, _, _, cx| {
                        while !s.assist.files.is_empty() {
                            s.remove_attachment(0, cx);
                        }
                        cx.notify();
                    })),
            )
        });
        let attach_btn = {
            let me2 = me.clone();
            let entries = vec![
                crate::ui::entry(i.t("chat.attach"), {
                    let me = me.clone();
                    move |_, cx| {
                        me.update(cx, |s, cx| s.attach(false, cx)).ok();
                    }
                })
                .icon("paperclip"),
                crate::ui::entry(i.t("chat.attachFolder"), {
                    let me = me.clone();
                    move |_, cx| {
                        me.update(cx, |s, cx| s.attach(true, cx)).ok();
                    }
                })
                .icon("folder"),
            ];
            div()
                .relative()
                .child(
                    icon_button("chat-attach", "plus", i.t("chat.attach"))
                        .size(ControlSize::Sm)
                        .round(true)
                        .soft(true)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.attach_menu = !s.attach_menu;
                            cx.notify();
                        })),
                )
                .when(self.attach_menu, |d| {
                    d.child(crate::ui::menu_popup("m-attach", &t, entries, gpui::Anchor::BottomLeft, move |_, cx| {
                        me2.update(cx, |s, cx| {
                            s.attach_menu = false;
                            cx.notify();
                        })
                        .ok();
                    }))
                })
        };
        let mode_sel = {
            let chat = self.chat.clone();
            let items = crate::core::composer::PERMISSION_MODES
                .iter()
                .map(|m| (SharedString::from(*m), SharedString::from(i.t(&format!("chat.mode.{m}")))))
                .collect();
            // Sesi dengan override mode izin (agent anak orkestrator) menampilkan & mengubah override-nya sendiri.
            let perm_sid = info_sid.clone();
            let perm_override = self.chat.read(cx).session_permission.contains_key(&perm_sid);
            let perm_mode = self.chat.read(cx).effective_permission_mode(&perm_sid).to_string();
            let full_access = perm_mode == "auto-all";
            crate::ui::select("chat-mode", items, perm_mode)
                .pill(true)
                .lead_icon(if full_access { "triangle_alert" } else { "shield" })
                .lead_color(full_access.then_some(t.colors.warning))
                .icon_only(self.composer_compact)
                .up(true)
                .tags({
                    let def = SharedString::from(i.t("chat.mode.default"));
                    move |v| (v == "auto-safe").then(|| def.clone())
                })
                .descriptions({
                let d: std::collections::HashMap<String, String> = crate::core::composer::PERMISSION_MODES.iter().map(|m| (m.to_string(), i.t(&format!("chat.modeDesc.{m}")))).collect();
                move |v| d.get(v).map(|s| SharedString::from(s.clone()))
            })
                .on_change(move |v, _, cx| {
                    chat.update(cx, |c, cx| if perm_override { c.set_session_permission(&perm_sid, Some(v.to_string()), cx) } else { c.set_permission_mode(&v, cx) })
                })
        };
        let mem_toggles = self.memory_toggles(&t, i, cx);
        let welcome_layout = match (&state, &cur) {
            (None, _) => true,
            // Sesi kosong yang riwayatnya belum termuat langsung memakai tata letak sesi baru agar composer tak melompat.
            (Some(st), Some(c)) => (st.loaded || self.store.read(cx).is_empty_session(&c.0, &c.1)) && st.n_messages == 0 && st.error.is_none() && !self.sent_from_draft.contains(&c.1),
            _ => false,
        };
        // Tumpukan kartu di atas composer dibangun berurutan atas → bawah (lihat `stack_card`): popup saran, bila
        // tampil, menjadi kartu teratas sehingga kartu pertama di bawahnya bersudut siku.
        self.stack_top.set(sug_el.is_none());
        let mode_follow = cur.as_ref().and_then(|c| self.work_mode_followup(&t, i, &c.1.clone(), cx));
        let psuggest = self.render_project_suggest(&t, i, cx);
        let child_banner = cur.as_ref().and_then(|c| self.render_child_banner(&c.1.clone(), cx));
        let agents_dock = cur.as_ref().and_then(|c| self.render_agents_dock(&c.1.clone(), cx));
        let dock = match (&state, &cur) {
            (Some(st), Some(c)) => self.render_dock(st, &c.1.clone(), cx),
            _ => vec![],
        };
        let qdock = cur.as_ref().and_then(|c| self.render_queue(&c.1.clone(), cx));
        // lampiran paling dekat ke input
        let chips_card = chips.map(|ch| self.stack_card(&t).p(t.space(3)).child(ch).into_any_element());
        let tray = self.composer_tray(&t, i, cur.as_ref().map(|c| c.1.clone()), cx);
        let stack_items: Vec<AnyElement> = [mode_follow, psuggest, child_banner, agents_dock].into_iter().flatten().chain(dock).chain([qdock, chips_card].into_iter().flatten()).collect();
        let has_stack = !stack_items.is_empty();
        let composer = div().relative().w_full().when(!welcome_layout, |d| d.px(t.space(3)).pb(t.space(3))).flex().flex_col().gap(t.space(2)).capture_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
            if e.keystroke.key == "tab" && e.keystroke.modifiers.shift && !e.keystroke.modifiers.control && !e.keystroke.modifiers.alt {
                s.cycle_work_mode(cx);
                cx.stop_propagation();
            }
        }))
        // Semua kartu di atas composer (mode kerja, saran project, sub-agent, izin/pertanyaan/tugas/antrean) satu
        // tumpukan: selebar bilah bawah composer (inset 1rem), di tengah, menempel ke composer (`mb` negatif
        // membatalkan jarak kolom), tanpa jarak antarkartu; tiap kartu bersudut bawah siku tanpa garis bawah.
        .when(has_stack, |d| {
            let mut col = div().id("composer-stack").flex().flex_col().mx(t.rem(1.)).mb(-t.space(2)).max_h(t.rem(32.)).overflow_y_scroll();
            for el in stack_items {
                col = col.child(el);
            }
            d.child(col)
        })
        .when_some(sug_el, |d, s| {
            // melayang di atas composer (menimpa sapaan/pesan), tidak mendorong composer turun
            let inset = if welcome_layout { t.rem(1.) } else { t.space(3) + t.rem(1.) };
            d.child(div().absolute().bottom_full().left(inset).right(inset).child(div().occlude().child(s)))
        })
        .child(
            surface(&t, SurfaceKind::Composer)
                .relative()
                .flex()
                .flex_col()
                .gap(t.space(2))
                .p(t.space(3))
                .shadow(t.shadow_1())
                .drag_over::<gpui::ExternalPaths>({
                    let hover = t.colors.hover;
                    move |s, _, _, _| s.bg(hover)
                })
                .child({
                    let me = me.clone();
                    gpui::canvas(
                        move |b, _, cx| {
                            let w: f32 = b.size.width.into();
                            // Notify saat prepaint tidak memicu render ulang → mode ringkas telat berganti dan tombol
                            // meloncat. Ditunda lewat defer (pola yang sama dengan layout.rs).
                            let stale = me.read_with(cx, |s, _| (s.composer_w - w).abs() > 1.).unwrap_or(false);
                            if stale {
                                let me = me.clone();
                                cx.defer(move |cx| {
                                    me.update(cx, |s, cx| {
                                        s.composer_w = w;
                                        // histeresis: masuk ringkas < 560, keluar > 580
                                        s.composer_compact = w > 0. && if s.composer_compact { w < 580. } else { w < 560. };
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
                })
                // Esc di composer saat agent bekerja = Stop (gaya Claude Code/Cursor). Saat popup saran terbuka, Esc
                // sudah ditangkap input (`intercept`), jadi tidak sampai ke sini.
                .on_action(cx.listener(|s, _: &crate::ui::InputEscape, _, cx| {
                    let busy = s.current(cx).filter(|c| s.chat.read(cx).is_busy(&c.1)).map(|c| c.1.clone());
                    match busy {
                        Some(id) => s.chat.update(cx, |c, cx| c.abort(&id, cx)),
                        None => cx.propagate(),
                    }
                }))
                .child(self.input.clone())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .min_w_0()
                        .gap(if self.composer_compact { t.space(1) } else { t.space(2) })
                        .child(attach_btn)
                        .child(mode_sel)
                        .when(!hide_secondary, |d| d.child(mem_toggles))
                        .child(div().flex_1().min_w_0())
                        .children(info_el)
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .min_w_0()
                                .items_center()
                                .border_1()
                                .border_color(t.colors.border_soft)
                                .rounded_full()
                                .children(model_sel),
                        )
                        .children(voice_level)
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .border_1()
                                .border_color(t.colors.border_soft)
                                .rounded_full()
                                .child(voice_btn)
                                .when(!hide_secondary, |d| d.child(div().h(t.rem(rem::CONTROL_SM)).border_l_1().border_color(t.colors.border_soft).child(voice_dev))),
                        )
                        .children(add_btn)
                        .child(div().flex_none().child(send_btn)),
                ),
        ).child(tray);
        let welcome = match (&state, &cur) {
            (None, _) => true,
            // Sesi kosong yang riwayatnya belum termuat langsung memakai tata letak sesi baru agar composer tak melompat.
            (Some(st), Some(c)) => (st.loaded || self.store.read(cx).is_empty_session(&c.0, &c.1)) && st.n_messages == 0 && st.error.is_none() && !self.sent_from_draft.contains(&c.1),
            _ => false,
        };
        // Popup pratinjau lampiran (dipakai di halaman sesi baru maupun sesi berjalan)
        let pv_h = window.viewport_size().height * 0.62;
        let revert_dialog = self.rewind_dialog(&t, i, cx);
        let clear_dialog = self.clear_dialog(i, cx);
        let wt_dialog = self.worktree_dialog(&t, i, cx);
        let att_dialog = self.att_preview.clone().map(|(title, view)| {
            crate::ui::dialog(title)
                .width_rem(rem::SPACE[7] * 20.)
                .on_dismiss(cx.listener(|s, _, _, cx| s.close_preview(cx)))
                .child(match view {
                    Some(v) => div().id("att-pv").w_full().h(pv_h).overflow_scroll().rounded(t.rem(rem::RADIUS_MD)).child(v).into_any_element(),
                    None => div().small(&t).text_color(t.colors.danger).child(i.t("chat.attachmentPreviewError")).into_any_element(),
                })
                .footer({
                    let n = self.gallery.len();
                    let mut row = div().flex().w_full().items_center().gap(t.space(1));
                    if n > 1 {
                        row = row
                            .child(crate::ui::icon_button("gal-prev", "arrow_left", i.t("chat.gallery.prev")).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click(cx.listener(|s, _, _, cx| s.step_gallery(-1, cx))))
                            .child(crate::ui::icon_button("gal-next", "arrow_right", i.t("chat.gallery.next")).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click(cx.listener(|s, _, _, cx| s.step_gallery(1, cx))))
                            .child(div().small(&t).text_color(t.colors.fg_muted).child(i.tp("chat.gallery.count", &[("n", &(self.gallery_idx + 1).to_string()), ("total", &n.to_string())])));
                    }
                    row = row.child(div().flex_1());
                    if let Some(path) = self.gallery.get(self.gallery_idx).cloned() {
                        row = row.child(crate::ui::button("gal-doc").size(ControlSize::Sm).variant(ButtonVariant::Ghost).leading_icon("panel_doc").label(i.t("chat.gallery.openDoc")).on_click(cx.listener(move |s, _, _, cx| {
                            let p = path.clone();
                            crate::shell::docs_panel::DocsState::global(cx).update(cx, |d, cx| d.open_file(p, cx));
                            s.close_preview(cx);
                        })));
                    }
                    row.child(crate::ui::button("att-pv-close").size(ControlSize::Sm).label(i.t("ui.close")).on_click(cx.listener(|s, _, _, cx| s.close_preview(cx))))
                })
        });
        // Sapaan baru hanya saat kembali ke tampilan sesi baru dari sesi yang berisi pesan; transisi saat memuat
        // (startup) tidak mengacak ulang.
        if welcome && !self.was_welcome && self.left_real_session {
            self.greet_seed = greet_seed_now();
        }
        if !welcome {
            self.left_real_session = state.as_ref().is_some_and(|st| st.n_messages > 0);
        }
        self.was_welcome = welcome;
        if welcome {
            // ---- halaman sesi baru (port DraftChat/Greeting/SessionScope + saran) ----
            let chips = self.suggestion_chips(&t, i, cx);
            return div()
                .flex()
                .flex_col()
                .size_full()
                .relative()
                .child(tabs_bar)
                .child(
                    div()
                        .id("chat-welcome")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .items_center()
                        .justify_center()
                        .gap(t.space(4))
                        .p(t.space(4))
                        .child(greeting(&t, i, engine_ready || engine_sleeping, self.greet_seed, cx))
                        .child(div().relative().w_full().max_w(t.rem(cw * ratio)).child(chat_backdrop::anchor_probe(cx)).child(composer))
                        .children(chips),
                )
                .children(att_dialog)
                .children(wt_dialog)
                .children(revert_dialog)
                .into_any_element();
        }
        let Some(st) = state else { return div().into_any_element() };
        let sid = st.session_id.clone();
        let has_project = cur.as_ref().is_some_and(|c| c.0 != CHAT_KEY);

        // ---- isi ----
        // Daftar virtual (gpui::list): hanya pesan yang terlihat yang dirender/di-parse. Mode Tail mengikuti
        // streaming selama pengguna berada di bawah.
        let last_assistant = turns.iter().rposition(|x| x.message.info.role == Role::Assistant);
        // Sesi Chat (tanpa project): begitu jawaban selesai, dokumen yang dihasilkan dibuka di Panel Dokumen.
        let finished = self.busy_sid.as_deref() == Some(sid.as_str()) && !busy;
        self.busy_sid = busy.then(|| sid.clone());
        if finished {
            chat_backdrop::report_chat_activity(false, false, needs_attention, has_error, true, cx);
            if let Some(pid) = self.chat.read(cx).model.as_ref().map(|m| m.provider_id.clone()) {
                cx.defer(move |cx| {
                    if let Some(q) = crate::core::quota::QuotaStore::try_global(cx) {
                        q.update(cx, |s, cx| s.refresh(&pid, cx));
                    }
                });
            }
        }
        if finished && !has_project {
            if let Some(m) = last_assistant.map(|k| &turns[k]) {
                let parts: Vec<&MessagePart> = m.message.parts.iter().filter(|p| !matches!(p.kind, PartKind::Other { .. } | PartKind::StepFinish { .. })).collect();
                let (process, _) = crate::core::tool_view::split_turn(&parts);
                let turn_id = m.source_ids.first().cloned().unwrap_or_else(|| m.message.info.id.clone());
                let dir = cur.as_ref().map(|c| c.2.clone()).unwrap_or_default();
                let docs = chat_parts::chat_turn_documents(&process, &dir, &m.message.info, &turn_id, true);
                if !docs.is_empty() {
                    cx.defer(move |cx| super::agent_control::open_documents(docs, cx));
                }
            }
        }
        let active_ix = if busy && last_assistant.is_some() && last_assistant == Some(turns.len().saturating_sub(1)) { last_assistant } else { None };
        let ns_count = self.chat.read(cx).next_steps.get(&sid).map_or(0, |v| v.len());
        let count: usize = turns.iter().map(|x| x.message.parts.len() + 1).sum::<usize>() + ns_count;
        let has_pinned = self.has_pinned(&sid, &turns, cx);
        let cleared = self.screen_cleared.get(&sid).copied().unwrap_or(0);
        let off = usize::from(has_pinned || cleared > 0);
        let n = off + turns.len() + 1;
        let focus = cx.try_global::<MessageFocus>().and_then(|f| f.0.clone());
        let ml = self.msg_list.clone();
        if self.msg_list_sid.as_deref() != Some(sid.as_str()) {
            self.msg_list_sid = Some(sid.clone());
            self.nav = Default::default();
            ml.reset(n);
            ml.scroll_to_end();
            self.last_count = count;
        } else if ml.item_count() != n {
            let old = ml.item_count();
            if n > old && old > 0 {
                // pertahankan tinggi yang sudah diukur; ukur ulang ekor lama (trailer) + tambah item baru
                ml.splice(old - 1..old, n - old + 1);
            } else {
                ml.reset(n);
            }
        }
        // Ukur ulang hanya saat ada yang bisa mengubah tinggi item (streaming, lebar, tema, jumlah part, pin);
        // memanggilnya tiap frame membuang tinggi terukur → scroll melompat dan kerja layout ganda.
        let measure_key = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (count, n, cw.to_bits(), t.scale.to_bits(), t.dark, self.pins_open, format!("{:?}", i.locale)).hash(&mut h);
            self.orch.results_closed_len().hash(&mut h);
            (t.font_ui.as_ref(), t.chat.size.map(f32::to_bits), t.chat.line.map(f32::to_bits), t.chat.gap.map(f32::to_bits), t.chat.font.as_ref().map(|f| f.to_string())).hash(&mut h);
            h.finish()
        };
        if busy || measure_key != self.measure_key {
            self.measure_key = measure_key;
            ml.remeasure();
        }
        if let Some(f) = &focus {
            if let Some(ix) = turns.iter().position(|x| x.source_ids.contains(f)) {
                ml.scroll_to(gpui::ListOffset { item_ix: ix + off, offset_in_item: gpui::px(0.) });
                self.focused_msg = Some(turns[ix].message.info.id.clone());
                cx.set_global(MessageFocus(None));
            }
        } else if count != self.last_count {
            self.last_count = count;
            self.focused_msg = None;
            ml.scroll_to_end();
        }
        let turn_nav = self.render_turn_navigator(&turns, off, &t, i, cx);
        let has_turn_nav = turn_nav.is_some();
        let failed_model = last_assistant.and_then(|k| {
            let m = &turns[k].message.info;
            Some(crate::core::engine::ModelRef { provider_id: m.provider_id.clone()?, model_id: m.model_id.clone()? })
        });
        let ictx = std::rc::Rc::new(ChatItems {
            turns,
            sid: sid.clone(),
            key: cur.as_ref().map(|c| c.0.clone()).unwrap_or_default(),
            has_pinned,
            cleared,
            has_turn_nav,
            has_project,
            dir: cur.as_ref().map(|c| c.2.clone()).unwrap_or_default(),
            busy,
            last_assistant,
            active_ix,
            loaded: st.loaded,
            retry: if let SessionRunStatus::Retry { attempt, message } = &st.status { Some((*attempt, message.clone())) } else { None },
            error: st.error.clone(),
            limit_switch: st.error.as_deref().and_then(|e| {
                // Pakai model giliran yang gagal (pesan asisten terakhir), bukan pilihan composer: sesi bisa sudah
                // dipindah ke model lain sehingga galat OpenCode keliru ditempelkan ke agent ACP yang sehat.
                let model = match failed_model.clone() {
                    Some(m) => m,
                    None => self.chat.read(cx).model.clone()?,
                };
                crate::core::acp::agents::by_provider(&model.provider_id)?;
                // Kuota akun aktif tercatat habis → kartu tampil walau teks galat CLI tidak dikenali.
                let now = crate::core::quota::now_ms();
                let reset = crate::core::quota::QuotaStore::try_global(cx)
                    .and_then(|q| q.read(cx).get(&model.provider_id).and_then(|e| e.snapshot.clone()))
                    .and_then(|snap| crate::core::quota::exhausted_window(&snap.windows, Some(&model.model_id), now).map(|w| w.resets_at_ms));
                if reset.is_none() && !crate::core::acp::agents::is_limit_error(e) {
                    return None;
                }
                let id_loc = i.locale == crate::i18n::Locale::Id;
                let reset = reset.flatten().map(|ms| crate::core::quota::format_reset(ms, now, id_loc));
                limit_switch_for(&model.provider_id, i, reset)
            }),
        });
        let me_list = cx.entity();
        // Pita maskot di atas composer bukan latar solid: daftar chat diteruskan ke bawahnya (margin negatif) sehingga
        // teks tetap terlihat di belakang maskot saat digulir.
        let mascot_peek = chat_backdrop::mascot_visible(cx).then(|| t.rem(chat_backdrop::MASCOT_PEEK_REM));
        let loading = (!st.loaded).then(|| {
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(t.space(2))
                .text_color(t.colors.fg_muted)
                .child(crate::ui::spinner(crate::ui::IconSize::Md))
                .child(i.t("chat.loading"))
        });
        let body = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .when_some(mascot_peek, |d, p| d.mb(-p))
            .child(
                gpui::list(ml, move |ix, _w, cx| {
                    let ictx = ictx.clone();
                    me_list.update(cx, |this, cx| this.chat_item(ix, &ictx, cx))
                })
                .flex_1()
                .min_h_0(),
            )
            .children(turn_nav)
            .children(loading);
        let _ = &self.app;

        crate::ui::text_select::set_focus(self.sel_focus.clone());
        div()
            .flex()
            .flex_col()
            .size_full()
            .key_context("ChatMsgs")
            .track_focus(&self.sel_focus)
            // Berkas boleh dijatuhkan di mana saja di panel chat, tidak harus tepat di atas composer.
            .drag_over::<gpui::ExternalPaths>({
                let hover = t.colors.hover.opacity(0.5);
                move |s, _, _, _| s.bg(hover)
            })
            .on_drop(cx.listener(|s, d: &gpui::ExternalPaths, _, cx| s.attach_dropped(d.paths(), cx)))
            .on_action(cx.listener(|s, _: &ClearChatScreen, _, cx| {
                if let Some((_, sid, _, _)) = s.current(cx) {
                    s.clear_screen(&sid, cx);
                }
            }))
            .on_action(cx.listener(|s, _: &CopyChatSelection, window, cx| {
                if let Some(text) = crate::ui::text_select::selected_text() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
                // kembalikan fokus ke composer agar pengguna bisa langsung mengetik
                gpui::Focusable::focus_handle(s.input.read(cx), cx).focus(window, cx);
            }))
            .on_mouse_down(gpui::MouseButton::Left, |e, window, _| {
                if crate::ui::text_select::clear_on_outside_click(e.position) {
                    window.refresh();
                }
            })
            .relative()
            .child(tabs_bar)
            .child(body)
            .child(div().relative().w_full().max_w(t.rem(cw * ratio)).mx_auto().when(chat_backdrop::mascot_visible(cx), |d| d.mt(t.rem(chat_backdrop::MASCOT_PEEK_REM))).child(chat_backdrop::anchor_probe(cx)).child(composer))
            .children(att_dialog)
            .children(wt_dialog)
            .children(revert_dialog)
            .children(clear_dialog)
            .into_any_element()
    }
}


impl ChatPanel {
    /// Port AttachmentPreview: data URL didekode; path lokal dibaca langsung (GPUI punya akses berkas).
    fn open_preview(&mut self, f: &crate::core::attachments::FileAttachment, cx: &mut Context<Self>) {
        let name = f.filename.clone().unwrap_or_else(|| cx.global::<I18n>().t("chat.attachmentPreview"));
        let bytes = if let Some(rest) = f.url.strip_prefix("data:") {
            rest.split_once(',').and_then(|(_, b)| crate::core::gradient::b64_decode(b))
        } else {
            let p = f.url.strip_prefix("file:///").or_else(|| f.url.strip_prefix("file://")).unwrap_or(&f.url);
            let p = p.replace("%20", " ");
            crate::files::read_limited(std::path::Path::new(&p), 40 * 1024 * 1024).ok()
        };
        let view = bytes.map(|b| {
            let n = name.clone();
            cx.new(|cx| super::docs_panel::DocsPanel::preview(n, b, cx))
        });
        self.att_preview = Some((name, view));
        cx.notify();
    }

    /// Buka galeri gambar yang dilihat agent (path absolut) mulai dari `idx`.
    pub(super) fn open_gallery(&mut self, paths: Vec<String>, idx: usize, cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        self.gallery_idx = idx.min(paths.len() - 1);
        self.gallery = paths;
        self.show_gallery_item(cx);
    }

    fn show_gallery_item(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.gallery.get(self.gallery_idx).cloned() else { return };
        let f = crate::core::attachments::attachment_from_path(&path, false);
        let f = crate::core::attachments::FileAttachment { url: path, ..f };
        self.open_preview(&f, cx);
    }

    fn step_gallery(&mut self, d: isize, cx: &mut Context<Self>) {
        let n = self.gallery.len() as isize;
        if n > 1 {
            self.gallery_idx = ((self.gallery_idx as isize + d).rem_euclid(n)) as usize;
            self.show_gallery_item(cx);
        }
    }

    fn close_preview(&mut self, cx: &mut Context<Self>) {
        self.att_preview = None;
        self.gallery.clear();
        cx.notify();
    }
}

/// Permintaan fokus ke satu pesan (id) — diisi panel Trajectory "Ke pesan", dibaca ChatPanel.
pub struct MessageFocus(pub Option<String>);
impl gpui::Global for MessageFocus {}

/// Akun lain untuk agent ACP `provider_id` saat kuota akun aktif habis (yang diketahui belum masuk tidak ditawarkan).
struct LimitSwitch {
    agent: &'static str,
    /// "Claude Code · Kerja"
    current: String,
    /// Akun lain yang bisa dipakai: (id, nama).
    others: Vec<(Option<String>, String)>,
    /// Sisa waktu sampai kuota akun aktif pulih (bila diketahui dari data kuota).
    reset: Option<String>,
}

fn limit_switch_for(provider_id: &str, i: &I18n, reset: Option<String>) -> Option<LimitSwitch> {
    let def = crate::core::acp::agents::by_provider(provider_id)?;
    let st = crate::core::acp::host().status(def.id)?;
    let name_of = |acc: &Option<String>| match acc {
        None => i.t("acp.acc.system"),
        Some(a) => st.accounts.iter().find(|x| &x.id == a).map(|x| x.label.clone()).unwrap_or_else(|| a.clone()),
    };
    let current = format!("{} · {}", def.name, name_of(&st.active_account));
    let others = st
        .signed_in
        .iter()
        .filter(|(acc, signed)| *acc != st.active_account && *signed != Some(false))
        .map(|(acc, _)| (acc.clone(), name_of(acc)))
        .collect();
    Some(LimitSwitch { agent: def.id, current, others, reset })
}

/// Kartu "kuota habis": satu klik untuk memakai akun lain. Pesan tidak dikirim ulang otomatis (giliran bisa sudah
/// mengubah berkas); pengguna yang memutuskan.
fn limit_card(t: &Theme, i: &I18n, ls: &LimitSwitch, cx: &mut Context<ChatPanel>) -> AnyElement {
    let (agent, current, others) = (ls.agent, ls.current.as_str(), ls.others.as_slice());
    let mut row = div().flex().flex_wrap().items_center().gap(t.space(2));
    for (acc, name) in others {
        let (acc, name) = (acc.clone(), name.clone());
        let key = acc.clone().unwrap_or_else(|| "sys".into());
        row = row.child(
            crate::ui::button(SharedString::from(format!("limit-use-{agent}-{key}")))
                .size(crate::ui::ControlSize::Sm)
                .variant(crate::ui::ButtonVariant::Solid)
                .label(i.tp("acp.limit.use", &[("name", &name)]))
                .on_click(move |_, _, cx| {
                    let (acc, name) = (acc.clone(), name.clone());
                    let task = cx.background_spawn(async move { crate::core::acp::host().set_active_account(agent, acc.as_deref()) });
                    cx.spawn(async move |cx| {
                        let r = task.await;
                        cx.update(|cx| {
                            let i = cx.global::<I18n>().clone();
                            let (title, tone) = match r {
                                Ok(()) => (i.tp("acp.limit.switched", &[("name", &name)]), crate::ui::ToastTone::Success),
                                Err(e) => (i.tp("sb.error", &[("error", &e)]), crate::ui::ToastTone::Danger),
                            };
                            crate::ui::Toasts::show(crate::ui::ToastInput { tone, ..crate::ui::ToastInput::new(title) }, cx);
                            if let (Some(q), Some(def)) = (crate::core::quota::QuotaStore::try_global(cx), crate::core::acp::agents::by_id(agent)) {
                                q.update(cx, |s, cx| s.refresh(def.provider_id, cx));
                            }
                        });
                    })
                    .detach();
                }),
        );
    }
    let hint = if others.is_empty() { i.t("acp.limit.none") } else { i.t("acp.limit.hint") };
    div()
        .flex()
        .flex_col()
        .gap(t.space(2))
        .mt(t.space(2))
        .p(t.space(3))
        .rounded(t.rem(crate::theme::rem::RADIUS_LG))
        .bg(t.colors.composer)
        .border_1()
        .border_color(t.colors.border_soft)
        .child(div().font_weight(gpui::FontWeight::MEDIUM).child(i.tp("acp.limit.title", &[("name", current)])))
        .when_some(ls.reset.clone(), |d, r| d.child(div().small(t).text_color(t.colors.fg_muted).child(i.tp("acp.limit.reset", &[("time", &r)]))))
        .child(div().small(t).text_color(t.colors.fg_muted).child(hint))
        .when(!others.is_empty(), |d| d.child(row))
        .into_any_element()
}

/// Pratinjau halaman pertama PDF (dirender di latar, di-cache oleh sistem aset GPUI).
enum PdfThumb {}

impl gpui::Asset for PdfThumb {
    type Source = String;
    type Output = Result<std::sync::Arc<gpui::RenderImage>, gpui::ImageCacheError>;

    fn load(source: Self::Source, cx: &mut App) -> impl std::future::Future<Output = Self::Output> + Send + 'static {
        let renderer = cx.svg_renderer();
        let exec = cx.background_executor().clone();
        async move {
            let png = exec.spawn(async move { crate::core::pdf::render_page(&source, 0, 320) }).await.map_err(std::io::Error::other)?;
            gpui::Image::from_bytes(gpui::ImageFormat::Png, png).to_image_data(renderer).map_err(Into::into)
        }
    }
}

/// Ukuran tampil gambar lokal yang muat dalam `max_w × max_h` dengan rasio aslinya (header dibaca sekali, di-cache).
fn fit_size(path: &str, max_w: gpui::Pixels, max_h: gpui::Pixels) -> (gpui::Pixels, gpui::Pixels) {
    thread_local! {
        static DIMS: std::cell::RefCell<std::collections::HashMap<String, Option<(u32, u32)>>> = Default::default();
    }
    let dims = DIMS.with(|d| *d.borrow_mut().entry(path.to_string()).or_insert_with(|| image::image_dimensions(path).ok()));
    match dims {
        Some((w, h)) if w > 0 && h > 0 => {
            let scale = (f32::from(max_w) / w as f32).min(f32::from(max_h) / h as f32).min(1.);
            (gpui::px(w as f32 * scale), gpui::px(h as f32 * scale))
        }
        _ => (max_w, max_h),
    }
}
