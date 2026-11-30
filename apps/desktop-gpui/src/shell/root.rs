//! Akar aplikasi — port App.tsx: top bar + isi sesuai rute + toast.
use super::layout::{PanelContent, ShellLayout};
use super::state::{AppState, PanelId};
use super::titlebar::TitleBar;
use crate::i18n::{I18n, Locale};
use crate::theme::{step_scale, Theme, ThemeMode};
use crate::ui::Toasts;
use gpui::{div, prelude::*, App, Context, Entity, IntoElement, Window};
use std::rc::Rc;

pub struct Root {
    app: Entity<AppState>,
    titlebar: Entity<TitleBar>,
    sidebar: Entity<super::sidebar::Sidebar>,
    layout: Entity<ShellLayout>,
    toasts: Entity<Toasts>,
    settings_page: Entity<super::settings_page::SettingsPage>,
    design_page: Entity<super::design_system_page::DesignSystemPage>,
    screens_page: Entity<super::screens_page::ScreensPage>,
    labs_page: Entity<super::labs_page::LabsPage>,
    onboarding_page: Entity<super::onboarding_page::OnboardingPage>,
    palette: Option<Entity<super::command_center::CommandCenter>>,
    gsearch: Option<Entity<super::global_search::GlobalSearch>>,
    imagegen: Option<Entity<super::image_dialog::ImageDialog>>,
    capturing_screens: bool,
    /// Dialog konfirmasi Dev Tools → hapus semua sesi Chat.
    confirm_chats: bool,
}

impl Root {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let app = AppState::global(cx);
        let toasts = Toasts::init(cx);
        let sidebar = cx.new(|cx| super::sidebar::Sidebar::new(app.clone(), cx));
        let layout = cx.new(|cx| {
            ShellLayout::new(app.clone(), PanelContent { sidebar: Some(sidebar.clone().into()), chat: Some(cx.new(|cx| super::chat_panel::ChatPanel::new(app.clone(), cx)).into()), docs: {
                super::docs_panel::DocsState::init(cx);
                Some(cx.new(|cx| super::docs_panel::DocsPanel::new(cx)).into())
            }, tool: {
                let host = cx.new(|cx| super::tools::ToolsHost::new(cx));
                Some(Box::new(move |id, _w: &mut Window, cx: &mut App| {
                    host.update(cx, |h, _| h.tool = id);
                    Some(host.clone().into())
                }))
            } }, cx)
        });
        let me = cx.entity().downgrade();
        let titlebar = cx.new(|cx| {
            let mut tb = TitleBar::new(app.clone(), cx);
            tb.on_command = Some(Rc::new(move |id: &str, w: &mut Window, cx: &mut App| {
                let id = id.to_string();
                me.update(cx, |r, cx| r.run_user_command(&id, w, cx)).ok();
            }));
            tb
        });
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        cx.observe_keystrokes(move |r, ev, w, cx| {
            let combo = super::command_center::combo(&ev.keystroke);
            if cx.try_global::<super::keys_section::KeyCapture>().is_some_and(|k| k.0) {
                return; // sedang merekam pintasan baru di Tampilan → Shortcut
            }
            if let Some(c) = super::commands::command_for_combo(&combo, cx) {
                let id = c.id;
                r.run_user_command(id, w, cx);
            }
        })
        .detach();
        let attention = super::notification_driver::Attention::init(cx);
        cx.observe(&attention, |_, _, cx| cx.notify()).detach();
        cx.observe_window_activation(window, move |_, w, cx| {
            let f = w.is_window_active();
            attention.update(cx, |a, cx| a.set_focused(f, cx));
        })
        .detach();
        let settings = crate::core::settings::SettingsStore::global(cx);
        cx.observe_in(&settings, window, |_, _, w, cx| apply_settings(w, cx)).detach();
        cx.observe_window_appearance(window, |_, w, cx| apply_settings(w, cx)).detach();
        cx.observe_in(&crate::core::appearance::AppearanceStore::global(cx), window, |_, _, w, cx| apply_settings(w, cx)).detach();
        apply_settings(window, cx);
        let lay = layout.clone();
        let app2 = app.clone();
        let settings_page = cx.new(|cx| {
            let mut p = super::settings_page::SettingsPage::new(app.clone(), cx);
            p.on_reset_layout = Some(Rc::new(move |_, cx: &mut App| {
                app2.update(cx, |a, cx| a.reset_layout(cx));
                lay.update(cx, |l, cx| l.reset(cx));
            }));
            p
        });
        let design_page = cx.new(|cx| super::design_system_page::DesignSystemPage::new(app.clone(), cx));
        let screens_page = cx.new(|cx| super::screens_page::ScreensPage::new(app.clone(), cx));
        let labs_page = cx.new(|cx| super::labs_page::LabsPage::new(app.clone(), cx));
        let onboarding_page = cx.new(|cx| super::onboarding_page::OnboardingPage::new(app.clone(), cx));
        let me_cap = cx.entity().downgrade();
        screens_page.update(cx, |p, _| {
            p.on_capture = Some(Rc::new(move |w, cx| {
                me_cap.update(cx, |r, cx| r.start_screen_capture(w, false, cx)).ok();
            }));
        });
        if std::env::var("ZANDOR_CAPTURE_SCREENS").as_deref() == Ok("1") {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(std::time::Duration::from_millis(1200)).await;
                let _ = this.update_in(cx, |r, w, cx| r.start_screen_capture(w, true, cx));
            })
            .detach();
        } else if crate::core::settings::SettingsStore::global(cx).read(cx).bool("onboarding") {
            app.update(cx, |a, cx| a.push("/welcome", cx));
        }
        { let t = cx.global::<crate::theme::Theme>().clone(); crate::ui::mermaid::selftest(&t); }
        // Kartu izin domain & konfirmasi aksi browser agent: render ulang saat ada permintaan/jawaban.
        cx.set_global(super::browser_agent::PermAsk(None));
        cx.observe_global::<super::browser_agent::PermAsk>(|_, cx| cx.notify()).detach();
        cx.set_global(super::browser_agent::ActionAsk(None));
        cx.observe_global::<super::browser_agent::ActionAsk>(|_, cx| cx.notify()).detach();
        // Diagram Mermaid: webview tersembunyi dipompa berkala (detak cepat hanya saat ada pekerjaan).
        cx.spawn_in(window, async move |this, cx| loop {
            let fast = crate::ui::mermaid::busy();
            cx.background_executor().timer(std::time::Duration::from_millis(if fast { 120 } else { 500 })).await;
            if this.update_in(cx, |_, w, cx| crate::ui::mermaid::pump(w, cx)).is_err() {
                return;
            }
        })
        .detach();
        // Kontrol aplikasi oleh agent (ADR-077): ambil antrean tiap POLL_MS, jalankan, jawab.
        let mut snap_ms: u64 = 0;
        cx.spawn_in(window, async move |this, cx| loop {
            // polling cepat hanya saat agent sedang mengendalikan browser (loop snapshot → aksi)
            let poll = if super::browser_agent::session_active() { 100 } else { super::agent_control::POLL_MS };
            cx.background_executor().timer(std::time::Duration::from_millis(poll)).await;
            // tangkapan halaman Browser (pengganti webview saat disembunyikan menu/dialog): tiap ~2 dtk
            snap_ms += poll;
            if snap_ms >= 2000 {
                snap_ms = 0;
                let _ = this.update_in(cx, |_, _, cx| {
                    if let Some(p) = super::browser_agent::panel(cx) {
                        p.update(cx, |b, cx| b.capture_snapshot(cx));
                    }
                });
            }
            let dir = super::agent_control::control_dir();
            let raw = cx.background_spawn(async move { crate::control::take(&dir) }).await;
            let reqs: Vec<_> = raw.iter().filter_map(super::agent_control::to_request).collect();
            for req in reqs {
                let alive = this.update_in(cx, |r, w, cx| {
                    // perintah palet ditunda: Root sedang di-update, jadi dijalankan langsung setelah execute
                    let mut cmds: Vec<String> = vec![];
                    let mut run = |id: &str, _: &mut Window, _: &mut App| cmds.push(id.to_string());
                    let out = super::agent_control::execute(&req, w, cx, &mut run);
                    for id in cmds {
                        r.run_command(&id, w, cx);
                    }
                    match out {
                        super::agent_control::Outcome::Done(res) => super::agent_control::finish(&req, res, cx),
                        super::agent_control::Outcome::Deferred => {}
                        super::agent_control::Outcome::Browser(job) => {
                            let req = req.clone();
                            cx.spawn_in(w, async move |_, cx| {
                                let res = super::browser_agent::run(job, cx).await;
                                // jawaban harus selalu terkirim: coba lagi bila App sedang dipinjam (WebView2 memompa pesan)
                                let res = std::cell::RefCell::new(Some(res));
                                for _ in 0..60 {
                                    if cx.update(|_, cx| super::agent_control::finish(&req, res.borrow_mut().take().unwrap_or(Ok(serde_json::Value::Null)), cx)).is_ok() {
                                        break;
                                    }
                                    cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
                                }
                            })
                            .detach();
                        }
                        super::agent_control::Outcome::Image { provider, model, prompt, size, root, rel } => {
                            // tidak ditunggu: generate gambar bisa lama dan tidak boleh menahan permintaan lain
                            let task = cx.background_spawn(async move { super::image_dialog::generate(&provider, &model, &prompt, &size, &root, &rel).map(|w| (w, root)) });
                            let req = req.clone();
                            cx.spawn_in(w, async move |_, cx| {
                                let r = task.await;
                                cx.update(|_, cx| {
                                    let res = r.map(|(written, root)| {
                                        let full = std::path::Path::new(&root).join(written.replace('/', "\\")).to_string_lossy().into_owned();
                                        super::docs_panel::DocsState::global(cx).update(cx, |d, cx| d.open_file(full, cx));
                                        serde_json::Value::String(format!("Gambar disimpan: {written} (dibuka di panel Dokumen)."))
                                    });
                                    super::agent_control::finish(&req, res, cx);
                                })
                                .ok();
                            })
                            .detach();
                        }
                    }
                });
                if alive.is_err() {
                    return;
                }
            }
        })
        .detach();
        Self { app, titlebar, sidebar, layout, toasts, palette: None, gsearch: None, imagegen: None, capturing_screens: false, confirm_chats: false, settings_page, design_page, screens_page, labs_page, onboarding_page }
    }

    /// Perintah yang dipicu pengguna (menu, palet, pintasan): dicatat ke "Terakhir digunakan" lalu dijalankan.
    /// Perintah dari agent (`agent_control`) memakai `run_command` langsung sehingga tidak tercatat.
    pub fn run_user_command(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if id != "app.palette" {
            self.app.update(cx, |a, cx| a.record_command(id, cx));
        }
        self.run_command(id, window, cx);
    }

    /// Jalankan perintah dari registry (menu, palet, pintasan).
    pub fn run_command(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let app = self.app.clone();
        let toggle = |p: PanelId, cx: &mut Context<Self>| app.update(cx, |a, cx| a.toggle(p, cx));
        match id {
            "image.generate" => {
                if self.imagegen.is_none() {
                    let g = cx.new(|cx| super::image_dialog::ImageDialog::new(window, cx));
                    cx.subscribe(&g, |r, _, _: &super::image_dialog::ImageEvent, cx| {
                        r.imagegen = None;
                        cx.notify();
                    })
                    .detach();
                    self.imagegen = Some(g);
                }
                cx.notify();
            }
            "app.searchSessions" => {
                if self.gsearch.take().is_none() {
                    let g = cx.new(|cx| super::global_search::GlobalSearch::new(window, cx));
                    cx.subscribe(&g, |r, _, _: &super::global_search::SearchEvent, cx| {
                        r.gsearch = None;
                        cx.notify();
                    })
                    .detach();
                    self.gsearch = Some(g);
                }
                cx.notify();
            }
            "app.palette" => {
                if self.palette.take().is_none() {
                    let p = cx.new(|cx| super::command_center::CommandCenter::new(window, cx));
                    cx.subscribe_in(&p, window, |r, _, e: &super::command_center::PaletteEvent, w, cx| {
                        use super::command_center::{PaletteAction, PaletteEvent};
                        r.palette = None;
                        match e {
                            PaletteEvent::Close => {}
                            PaletteEvent::Run(PaletteAction::Command(id)) => r.run_user_command(id, w, cx),
                            PaletteEvent::Run(PaletteAction::Session(k, s)) => {
                                let (k, s) = (k.clone(), s.clone());
                                crate::core::projects::ProjectStore::global(cx).update(cx, |st, cx| st.select(Some(k), Some(s), cx));
                                r.app.update(cx, |a, cx| a.push("/", cx));
                            }
                            PaletteEvent::Run(PaletteAction::MessageLink(k, s, m)) => {
                                let store = crate::core::projects::ProjectStore::global(cx);
                                let missing = store.read(cx).sessions.get(k).is_some_and(|g| g.status == crate::core::projects::LoadStatus::Ready && !g.items.iter().any(|x| &x.id == s));
                                if missing {
                                    let title = cx.global::<crate::i18n::I18n>().t("msg.linkMissing");
                                    crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Warning, ..crate::ui::ToastInput::new(title) }, cx);
                                } else {
                                    let (k, s) = (k.clone(), s.clone());
                                    store.update(cx, |st, cx| st.select(Some(k), Some(s), cx));
                                    r.app.update(cx, |a, cx| a.push("/", cx));
                                    cx.set_global(super::chat_panel::MessageFocus(Some(m.clone())));
                                }
                            }
                        }
                        cx.notify();
                    })
                    .detach();
                    self.palette = Some(p);
                }
            }
            "chat.new" => {
                let store = crate::core::projects::ProjectStore::global(cx);
                store.update(cx, |s, cx| s.create_session(crate::core::projects::CHAT_KEY, None, true, cx)).detach();
                app.update(cx, |a, cx| a.push("/", cx));
            }
            "app.openSettings" => app.update(cx, |a, cx| a.push("/settings", cx)),
            "app.providers" => app.update(cx, |a, cx| a.push("/settings/models", cx)),
            "app.memory" => app.update(cx, |a, cx| a.push("/memory", cx)),
            "app.automation" => app.update(cx, |a, cx| a.push("/automation", cx)),
            "app.appearance" => app.update(cx, |a, cx| a.push("/appearance", cx)),
            "app.goHome" => app.update(cx, |a, cx| a.push("/", cx)),
            "help.tour" => app.update(cx, |a, cx| a.push("/welcome", cx)),
            "dev.designSystem" => app.update(cx, |a, cx| a.push("/design-system", cx)),
            "dev.screens" => app.update(cx, |a, cx| a.push("/screens", cx)),
            "dev.labs" => app.update(cx, |a, cx| a.push("/labs", cx)),
            "dev.deleteChats" => {
                if crate::core::projects::ProjectStore::global(cx).read(cx).chat_count() == 0 {
                    let title = cx.global::<I18n>().t("dev.deleteChats.none");
                    Toasts::show(crate::ui::ToastInput::new(title), cx);
                } else {
                    self.confirm_chats = true;
                    cx.notify();
                }
            }
            "nav.back" => app.update(cx, |a, cx| a.back(cx)),
            "nav.forward" => app.update(cx, |a, cx| a.forward(cx)),
            "view.toggleSidebar" => toggle(PanelId::Sidebar, cx),
            "view.toggleChat" => toggle(PanelId::Chat, cx),
            "view.toggleDocs" => toggle(PanelId::Docs, cx),
            "view.toggleTools" => toggle(PanelId::Tools, cx),
            "view.toggleRail" => toggle(PanelId::Rail, cx),
            "view.smartResize" => self.layout.update(cx, |l, cx| l.smart_resize(cx)),
            "view.resetLayout" => {
                app.update(cx, |a, cx| a.reset_layout(cx));
                self.layout.update(cx, |l, cx| l.reset(cx));
            }
            "view.zoomIn" | "view.zoomOut" | "view.zoomReset" => {
                let t = cx.global::<Theme>();
                let scale = match id {
                    "view.zoomIn" => step_scale(t.scale, 1),
                    "view.zoomOut" => step_scale(t.scale, -1),
                    _ => 1.0,
                };
                set_setting("uiScale", serde_json::json!(scale), cx);
            }
            "view.toggleTheme" => {
                let dark = cx.global::<Theme>().dark;
                set_setting("theme", serde_json::json!(if dark { "light" } else { "dark" }), cx);
            }
            "view.langId" | "view.langEn" => set_setting("language", serde_json::json!(if id == "view.langEn" { "en" } else { "id" }), cx),
            "window.close" => window.remove_window(),
            _ => {}
        }
        cx.notify();
    }
}

impl Root {
    /// Konfirmasi hapus semua sesi Chat (aksi destruktif: selalu lewat dialog komponen, bukan dialog OS).
    fn delete_chats_dialog(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::AnyElement {
        use crate::ui::{button, dialog, ButtonVariant};
        let i = cx.global::<I18n>().clone();
        let n = crate::core::projects::ProjectStore::global(cx).read(cx).chat_count();
        dialog(i.t("dev.deleteChats.title"))
            .description(i.tp("dev.deleteChats.body", &[("n", &n.to_string())]))
            .on_dismiss(cx.listener(|r, _, _, cx| {
                r.confirm_chats = false;
                cx.notify();
            }))
            .footer(
                div()
                    .flex()
                    .justify_end()
                    .gap(t.space(2))
                    .child(button("dch-cancel").label(i.t("ui.cancel")).variant(ButtonVariant::Ghost).on_click(cx.listener(|r, _, _, cx| {
                        r.confirm_chats = false;
                        cx.notify();
                    })))
                    .child(button("dch-ok").label(i.t("dev.deleteChats.confirm")).variant(ButtonVariant::Danger).on_click(cx.listener(|r, _, _, cx| {
                        r.confirm_chats = false;
                        crate::core::projects::ProjectStore::global(cx).update(cx, |s, cx| {
                            s.delete_all_chats(cx);
                        });
                        cx.notify();
                    }))),
            )
            .into_any_element()
    }

    fn apply_screen_state(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        use super::layout::ToolId;
        self.palette = None;
        self.gsearch = None;
        self.imagegen = None;
        self.confirm_chats = false;
        self.titlebar.update(cx, |tb, cx| tb.set_open_menu(None, cx));
        let docs_state = super::docs_panel::DocsState::global(cx);
        let sample_doc = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/design.md");
        let sample_doc = std::fs::canonicalize(&sample_doc).unwrap_or(sample_doc).to_string_lossy().into_owned();
        let set_panels = |cols: &[PanelId], cx: &mut Context<Self>| {
            let set: std::collections::HashSet<PanelId> = cols.iter().copied().collect();
            self.app.update(cx, |a, cx| a.set_collapsed(set, cx));
        };
        let open_tool = |tid: ToolId, cx: &mut Context<Self>| {
            self.app.update(cx, |a, cx| {
                a.push("/", cx);
                a.set_collapsed(std::collections::HashSet::from([PanelId::Docs]), cx);
            });
            cx.set_global(super::layout::OpenToolRequest(Some(tid)));
        };

        match id {
            "01-onboarding-welcome" | "02-onboarding-profile" | "03-onboarding-provider" | "04-onboarding-system" | "05-onboarding-memory" | "06-onboarding-import" | "07-onboarding-thanks" => {
                let step = match id {
                    "01-onboarding-welcome" => 0,
                    "02-onboarding-profile" => 1,
                    "03-onboarding-provider" => 2,
                    "04-onboarding-system" => 3,
                    "05-onboarding-memory" => 4,
                    "06-onboarding-import" => 5,
                    _ => 6,
                };
                self.app.update(cx, |a, cx| a.push("/welcome", cx));
                self.onboarding_page.update(cx, |o, cx| o.set_step(step, cx));
            }
            "08-workspace-default" => {
                docs_state.update(cx, |d, cx| d.replace_all(vec![], None, cx));
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
                self.sidebar.update(cx, |s, cx| s.set_capture_state("sessions", false, cx));
            }
            "09-workspace-sidebar-search" => {
                docs_state.update(cx, |d, cx| d.replace_all(vec![], None, cx));
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
                self.sidebar.update(cx, |s, cx| s.set_capture_state("sessions", true, cx));
            }
            "10-workspace-sidebar-files" => {
                docs_state.update(cx, |d, cx| d.replace_all(vec![], None, cx));
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
                self.sidebar.update(cx, |s, cx| s.set_capture_state("files", false, cx));
            }
            "11-workspace-chat-only" => {
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Sidebar, PanelId::Docs, PanelId::Tools, PanelId::Rail], cx);
            }
            "12-workspace-docs-empty" => {
                docs_state.update(cx, |d, cx| d.replace_all(vec![], None, cx));
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
            }
            "13-workspace-docs-markdown" => {
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
                docs_state.update(cx, |d, cx| d.open_file(sample_doc, cx));
            }
            "14-workspace-all-panels" => {
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[], cx);
                self.sidebar.update(cx, |s, cx| s.set_capture_state("sessions", false, cx));
                docs_state.update(cx, |d, cx| d.open_file(sample_doc, cx));
                cx.set_global(super::layout::OpenToolRequest(Some(ToolId::Info)));
            }
            "15-tool-terminal" => open_tool(ToolId::Terminal, cx),
            "16-tool-jobs" => open_tool(ToolId::Jobs, cx),
            "17-tool-git" => open_tool(ToolId::Git, cx),
            "18-tool-changes" => open_tool(ToolId::Changes, cx),
            "19-tool-files" => open_tool(ToolId::Files, cx),
            "20-tool-browser" => open_tool(ToolId::Browser, cx),
            "21-tool-overview" => open_tool(ToolId::Info, cx),
            "22-tool-activity" => open_tool(ToolId::Session, cx),
            "23-tool-trajectory" => open_tool(ToolId::Trajectory, cx),
            "24-tool-log" => open_tool(ToolId::Log, cx),
            "25-overlay-command-palette" => {
                docs_state.update(cx, |d, cx| d.replace_all(vec![], None, cx));
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
                self.run_command("app.palette", window, cx);
            }
            "26-overlay-global-search" => {
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
                self.run_command("app.searchSessions", window, cx);
            }
            "27-overlay-image-generate" => {
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
                self.run_command("image.generate", window, cx);
            }
            "28-overlay-confirm-delete" => {
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
                self.confirm_chats = true;
            }
            "29-overlay-titlebar-menu" => {
                self.app.update(cx, |a, cx| a.push("/", cx));
                set_panels(&[PanelId::Tools], cx);
                self.titlebar.update(cx, |tb, cx| tb.set_open_menu(Some(3), cx));
            }
            "30-settings-profile" | "31-settings-general" | "32-settings-appearance-themes" | "33-settings-appearance-type"
            | "34-settings-appearance-chat" | "35-settings-appearance-projects" | "36-settings-appearance-editor"
            | "37-settings-appearance-keys" | "38-settings-chat" | "39-settings-notifications" | "40-settings-tools"
            | "41-settings-layout" | "42-settings-documents" | "43-settings-models" | "44-settings-engines"
            | "45-settings-memory-settings" | "46-settings-memory-notes" | "47-settings-memory-queue"
            | "48-settings-memory-skills" | "49-settings-automation" | "50-settings-data" => {
                self.app.update(cx, |a, cx| a.push("/settings", cx));
                let (sec, ap, mem): (&'static str, Option<&'static str>, Option<&'static str>) = match id {
                    "30-settings-profile" => ("profile", None, None),
                    "31-settings-general" => ("general", None, None),
                    "32-settings-appearance-themes" => ("appearance", Some("themes"), None),
                    "33-settings-appearance-type" => ("appearance", Some("type"), None),
                    "34-settings-appearance-chat" => ("appearance", Some("chat"), None),
                    "35-settings-appearance-projects" => ("appearance", Some("projects"), None),
                    "36-settings-appearance-editor" => ("appearance", Some("editor"), None),
                    "37-settings-appearance-keys" => ("appearance", Some("keys"), None),
                    "38-settings-chat" => ("chat", None, None),
                    "39-settings-notifications" => ("notifications", None, None),
                    "40-settings-tools" => ("tools", None, None),
                    "41-settings-layout" => ("layout", None, None),
                    "42-settings-documents" => ("documents", None, None),
                    "43-settings-models" => ("models", None, None),
                    "44-settings-engines" => ("engines", None, None),
                    "45-settings-memory-settings" => ("memory", None, Some("settings")),
                    "46-settings-memory-notes" => ("memory", None, Some("notes")),
                    "47-settings-memory-queue" => ("memory", None, Some("queue")),
                    "48-settings-memory-skills" => ("memory", None, Some("skills")),
                    "49-settings-automation" => ("automation", None, None),
                    _ => ("data", None, None),
                };
                self.settings_page.update(cx, |s, cx| s.set_view(sec, ap, mem, cx));
            }
            "51-devtools-design-system-tokens" => {
                self.app.update(cx, |a, cx| a.push("/design-system", cx));
                self.design_page.update(cx, |d, cx| d.jump_section(0, cx));
            }
            "52-devtools-design-system-organisms" => {
                self.app.update(cx, |a, cx| a.push("/design-system", cx));
                self.design_page.update(cx, |d, cx| d.jump_section(3, cx));
            }
            "53-devtools-labs-inline-code" => {
                self.app.update(cx, |a, cx| a.push("/labs", cx));
                self.labs_page.update(cx, |l, cx| l.set_page("inline-code", cx));
            }
            _ => {
                self.app.update(cx, |a, cx| a.push("/labs", cx));
                self.labs_page.update(cx, |l, cx| l.set_page("notification", cx));
            }
        }
        window.refresh();
        cx.notify();
    }

    pub fn start_screen_capture(&mut self, window: &mut Window, quit_after: bool, cx: &mut Context<Self>) {
        if self.capturing_screens {
            return;
        }
        self.capturing_screens = true;
        let orig_theme = crate::core::settings::SettingsStore::global(cx).read(cx).str("theme");
        let orig_route = self.app.read(cx).current().to_string();
        let orig_collapsed = self.app.read(cx).collapsed.clone();
        let (orig_docs_open, orig_docs_active) = {
            let d = super::docs_panel::DocsState::global(cx).read(cx);
            (d.open.clone(), d.active.clone())
        };
        let specs = super::screens_page::ALL_SCREENS;
        let total = specs.len() * 2;
        super::screens_page::set_window_topmost(window, true);
        cx.spawn_in(window, async move |this, cx| {
            let mut done = 0usize;
            for (theme_name, dark) in [("light", false), ("dark", true)] {
                let _ = this.update_in(cx, |_, w, cx| {
                    set_setting("theme", serde_json::json!(theme_name), cx);
                    apply_settings(w, cx);
                });
                cx.background_executor().timer(std::time::Duration::from_millis(320)).await;
                for spec in specs {
                    let _ = this.update_in(cx, |r, w, cx| {
                        r.screens_page.update(cx, |p, cx| p.set_progress(Some((done, total, format!("{} ({theme_name})", spec.id))), cx));
                        r.apply_screen_state(spec.id, w, cx);
                    });
                    let wait_ms = if spec.id.starts_with("13-") || spec.id.starts_with("14-") || spec.id.starts_with("20-") {
                        420
                    } else {
                        260
                    };
                    cx.background_executor().timer(std::time::Duration::from_millis(wait_ms)).await;
                    let _ = this.update_in(cx, |_, w, _| {
                        let path = super::screens_page::shot_path(spec.id, dark);
                        if let Err(e) = super::screens_page::capture_window_png(w, &path) {
                            eprintln!("[screens] gagal {} ({theme_name}): {e}", spec.id);
                        }
                    });
                    done += 1;
                }
            }
            let _ = this.update_in(cx, |r, w, cx| {
                r.palette = None;
                r.gsearch = None;
                r.imagegen = None;
                r.confirm_chats = false;
                r.titlebar.update(cx, |tb, cx| tb.set_open_menu(None, cx));
                super::docs_panel::DocsState::global(cx).update(cx, |d, cx| d.replace_all(orig_docs_open, orig_docs_active, cx));
                r.app.update(cx, |a, cx| {
                    a.set_collapsed(orig_collapsed, cx);
                    a.push(orig_route, cx);
                });
                set_setting("theme", serde_json::json!(orig_theme), cx);
                apply_settings(w, cx);
                super::screens_page::set_window_topmost(w, false);
                r.screens_page.update(cx, |p, cx| {
                    p.set_progress(None, cx);
                    p.reload_images(cx);
                });
                r.capturing_screens = false;
                if quit_after {
                    cx.quit();
                } else {
                    Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Success, ..crate::ui::ToastInput::new(format!("{total} screenshot berhasil ditangkap")) }, cx);
                }
            });
        })
        .detach();
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let route = self.app.read(cx).current().to_string();
        if !(route == "/" || route.is_empty()) {
            super::layout::set_panel_shown(super::layout::PanelShown::default(), cx);
        }
        let content: gpui::AnyElement = if route == "/" || route.is_empty() {
            self.layout.clone().into_any_element()
        } else if route == "/settings" || route == "/appearance" || route == "/memory" || route == "/automation" || route.starts_with("/settings/") {
            self.settings_page.clone().into_any_element()
        } else if route == "/design-system" {
            self.design_page.clone().into_any_element()
        } else if route == "/screens" {
            self.screens_page.clone().into_any_element()
        } else if route == "/labs" {
            self.labs_page.clone().into_any_element()
        } else if route == "/welcome" {
            self.onboarding_page.clone().into_any_element()
        } else {
            // Halaman lain (Pengaturan, Memori, Otomasi, Tampilan, Onboarding) — diport bertahap.
            div().size_full().into_any_element()
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            // Esc saat konfirmasi aksi browser agent tampil = tolak (pilihan aman).
            .capture_key_down(|e: &gpui::KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" && super::browser_agent_ui::action_pending(cx) {
                    super::browser_agent_ui::answer_action(false, cx);
                    cx.stop_propagation();
                } else if e.keystroke.key == "escape" && super::browser_agent::deny_permission_ask(cx) {
                    // Esc saat dialog izin domain tampil = Tolak (pilihan aman). Enter sengaja tidak mengizinkan.
                    cx.stop_propagation();
                }
            })
            // Klik di area GPUI (klik di webview tidak sampai ke sini) → kembalikan fokus keyboard dari webview ke GPUI.
            .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                if super::browser::release_webview_focus() {
                    window.refresh();
                }
            })
            .bg(if t.colors.frame.a == 0. { t.colors.frame } else { t.colors.bg }) // Kaca: latar jendela buram menembus
            .text_color(t.colors.fg)
            .font_family(t.font_ui.clone())
            .text_size(t.rem(t.ty(crate::theme::P).size))
            .child(self.titlebar.clone())
            .child(div().flex().flex_1().min_h_0().child(content))
            .children(self.palette.clone())
            .children(self.gsearch.clone())
            .children(self.imagegen.clone())
            .children(self.confirm_chats.then(|| self.delete_chats_dialog(&t, cx)))
            .children(super::browser_agent::permission_dialog(&t, cx))
            .children(super::browser_agent_ui::action_dialog(&t, cx))
            .children(link_menu(&t, cx))
            .children(crate::ui::rich::rich_menu(&t, cx))
            .child(self.toasts.clone())
    }
}

/// Menu tautan respons model (port ChatLink): buka di Browser Zandor, buka di browser eksternal, salin.
fn link_menu(t: &Theme, cx: &mut App) -> Option<gpui::AnyElement> {
    use crate::ui::markdown::LinkMenu;
    let (url, pos) = cx.try_global::<LinkMenu>()?.0.clone()?;
    let i = cx.global::<I18n>().clone();
    let (u1, u2, u3) = (url.clone(), url.clone(), url);
    let entries = vec![
        crate::ui::entry(i.t("link.openZandor"), move |_, cx| super::layout::open_in_zandor_browser(u1.clone(), cx)).icon("globe"),
        crate::ui::entry(i.t("link.openExternal"), move |_, cx| cx.open_url(&u2)).icon("external_link"),
        crate::ui::MenuEntry::Separator,
        crate::ui::entry(i.t("link.copy"), move |_, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(u3.clone()));
            let title = cx.global::<I18n>().t("link.copied");
            Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Success, timeout_ms: Some(1500), ..crate::ui::ToastInput::new(title) }, cx);
        })
        .icon("copy"),
    ];
    Some(
        crate::ui::overlay_deferred(gpui::anchored().position(pos).snap_to_window().child(crate::ui::menu_popup("link-menu", t, entries, gpui::Anchor::TopLeft, |_, cx| {
            cx.set_global(LinkMenu(None));
            cx.refresh_windows();
        })))
        .with_priority(3)
        .into_any_element(),
    )
}

fn set_setting(key: &str, v: serde_json::Value, cx: &mut App) {
    let st = crate::core::settings::SettingsStore::global(cx);
    if let Err(e) = st.update(cx, |s, cx| s.set(key, v, cx)) {
        eprintln!("[zandor] {e}");
    }
}

/// Terapkan tema, skala, dan bahasa dari pengaturan.
pub fn apply_settings(window: &mut Window, cx: &mut App) {
    let st = crate::core::settings::SettingsStore::global(cx).read(cx);
    let mode = match st.str("theme").as_str() {
        "dark" => ThemeMode::Dark,
        "light" => ThemeMode::Light,
        _ => ThemeMode::System,
    };
    let scale = st.num("uiScale") as f32;
    let locale = if st.str("language") == "en" { Locale::En } else { Locale::Id };
    let system_dark = matches!(window.appearance(), gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark);
    let mut theme = Theme::new(mode, system_dark, if scale > 0. { scale } else { 1.0 });
    theme.distinct_chrome = st.bool("distinctChrome");
    {
        let ap = crate::core::appearance::AppearanceStore::global(cx).read(cx);
        ap.apply(&mut theme.colors, theme.dark);
        ap.apply_type(&mut theme);
        ap.apply_editor(&mut theme.colors);
    }
    let surface = if cfg!(windows) { crate::core::settings::SettingsStore::global(cx).read(cx).str("surface") } else { String::new() };
    let glass = matches!(surface.as_str(), "glass" | "mica" | "clear");
    if glass {
        theme.colors.glassify(theme.dark, surface == "clear");
    }
    eprintln!("[zandor] permukaan={surface} alpha_bg={}", theme.colors.bg.a);
    extend_frame(window, glass);
    window.set_background_appearance(match surface.as_str() {
        "glass" => gpui::WindowBackgroundAppearance::Blurred,
        "mica" => gpui::WindowBackgroundAppearance::MicaAltBackdrop,
        "clear" => gpui::WindowBackgroundAppearance::Transparent,
        _ => gpui::WindowBackgroundAppearance::Opaque,
    });
    blur_behind(window, surface == "glass");
    cx.set_global(theme);
    cx.set_global(I18n::new(locale));
    window.refresh();
}

/// Windows: bahan latar DWM (Mica/Acrylic) hanya tampil bila bingkai diperluas ke area klien;
/// tanpa ini jendela tanpa-bingkai-bawaan tampak hitam di balik panel transparan.
fn extend_frame(window: &Window, on: bool) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::Graphics::Dwm::{DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE};
        use windows_sys::Win32::UI::Controls::MARGINS;
        let Ok(h) = HasWindowHandle::window_handle(window) else { return };
        if let RawWindowHandle::Win32(w) = h.as_raw() {
            // Lepas bahan latar sisa (mis. Mica) sebelum mode baru dipasang; GPUI tidak menghapusnya.
            let none: u32 = 1; // DWMSBT_NONE
            let r1 = unsafe { DwmSetWindowAttribute(w.hwnd.get() as _, DWMWA_SYSTEMBACKDROP_TYPE as u32, (&none as *const u32).cast(), 4) };
            let n = if on { -1 } else { 0 };
            let m = MARGINS { cxLeftWidth: n, cxRightWidth: n, cyTopHeight: n, cyBottomHeight: n };
            let r2 = unsafe { DwmExtendFrameIntoClientArea(w.hwnd.get() as _, &m) };
            let msg = format!("kaca: aktif={on} backdrop_none=0x{r1:x} extend=0x{r2:x} hwnd={:?}", w.hwnd);
            eprintln!("[zandor] {msg}");
            if let Ok(d) = std::env::var("TEMP") {
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{d}/zandor-kaca.log")) {
                    let _ = writeln!(f, "{msg}");
                }
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (window, on);
}

/// Windows: blur-behind klasik DWM (tanpa tint). Cadangan bila acrylic dari GPUI tidak tampil.
fn blur_behind(window: &Window, on: bool) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::Graphics::Dwm::{DwmEnableBlurBehindWindow, DWM_BB_ENABLE, DWM_BLURBEHIND};
        let Ok(h) = HasWindowHandle::window_handle(window) else { return };
        if let RawWindowHandle::Win32(w) = h.as_raw() {
            let bb = DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE, fEnable: on as i32, hRgnBlur: std::ptr::null_mut(), fTransitionOnMaximized: 0 };
            let r = unsafe { DwmEnableBlurBehindWindow(w.hwnd.get() as _, &bb) };
            eprintln!("[zandor] blur_behind={on} hr=0x{r:x}");
        }
    }
    #[cfg(not(windows))]
    let _ = (window, on);
}
