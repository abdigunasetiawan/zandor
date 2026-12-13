//! Akar aplikasi — port App.tsx: top bar + isi sesuai rute + toast.
use super::layout::{PanelContent, ShellLayout};
use super::state::{AppState, PanelId};
use super::titlebar::{is_settings_modal, TitleBar};
use crate::i18n::{I18n, Locale};
use crate::theme::{rem, step_scale, Theme, ThemeMode};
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
    usage_page: Entity<super::usage_page::UsagePage>,
    onboarding_page: Entity<super::onboarding_page::OnboardingPage>,
    palette: Option<Entity<super::command_center::CommandCenter>>,
    gsearch: Option<Entity<super::global_search::GlobalSearch>>,
    imagegen: Option<Entity<super::image_dialog::ImageDialog>>,
    devtools: Option<Entity<super::dev_tools::DevTools>>,
    capturing_screens: bool,
    /// Dialog konfirmasi Dev Tools → hapus semua sesi Chat.
    confirm_chats: bool,
    /// Fokus keyboard modal Pengaturan: saat dibuka (mis. Ctrl+,) fokus dipindah ke sini agar Esc ditangani modal itu,
    /// bukan tertahan di composer di belakangnya.
    settings_focus: gpui::FocusHandle,
    /// Fokus cadangan di akar jendela: menerima pintasan saat elemen yang fokus hilang (panel ditutup) atau
    /// setelah klik di luar kolom teks.
    root_focus: gpui::FocusHandle,
    settings_was_open: bool,
}

impl Root {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let app = AppState::global(cx);
        let toasts = Toasts::init(cx);
        // Kartu versi baru di dasar tumpukan toast (pojok kanan bawah).
        let notice = super::update_notice::init(cx);
        toasts.update(cx, |t, cx| t.set_footer(notice.into(), cx));
        let me_sb = cx.entity().downgrade();
        let sidebar = cx.new(|cx| {
            let mut sb = super::sidebar::Sidebar::new(app.clone(), cx);
            sb.on_command = Some(Rc::new(move |id: &str, w: &mut Window, cx: &mut App| {
                let id = id.to_string();
                me_sb.update(cx, |r, cx| r.run_user_command(&id, w, cx)).ok();
            }));
            sb
        });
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
            // mengetik hampir selalu berujung ke engine (composer, perintah) → bangunkan sekarang agar siap saat dikirim
            crate::core::services::wake(cx);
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
            if f {
                // kembali ke jendela Zandor = hampir pasti akan memakai engine → bangunkan sekarang agar siap
                crate::core::services::touch(cx);
                crate::core::services::wake(cx);
            }
            attention.update(cx, |a, cx| a.set_focused(f, cx));
        })
        .detach();
        let settings = crate::core::settings::SettingsStore::global(cx);
        cx.observe_in(&settings, window, |_, _, w, cx| apply_settings(w, cx)).detach();
        cx.observe_window_appearance(window, |_, w, cx| apply_settings(w, cx)).detach();
        cx.observe_in(&crate::core::appearance::AppearanceStore::global(cx), window, |_, _, w, cx| apply_settings(w, cx)).detach();
        apply_settings(window, cx);
        // Acrylic yang dipasang sebelum jendela tampil diabaikan DWM (tampil polos): pasang ulang setelah jendela
        // benar-benar tampil (saat pertama kali aktif), dengan cadangan waktu bila aktivasi tidak terjadi.
        // Aktivasi pertama bisa terjadi sebelum jendela selesai tampil, jadi tetap diberi jeda.
        // DWM menjatuhkan acrylic ke warna polos setelah jendela digeser/diubah ukurannya (dilaporkan pemilik
        // 01-12-2026: Solid → Kaca memulihkannya). Jadi setelah gerakan berhenti 400 ms, pasang ulang dari Solid.
        let moves = std::rc::Rc::new(std::cell::Cell::new(0u64));
        cx.observe_window_bounds(window, move |_, w, cx| {
            if !cfg!(windows) || !is_glass(&crate::core::settings::SettingsStore::global(cx).read(cx).str("surface")) {
                return; // mode Solid: tidak perlu apa-apa
            }
            let n = moves.get() + 1;
            moves.set(n);
            let moves = moves.clone();
            cx.spawn_in(w, async move |this, cx| {
                cx.background_executor().timer(std::time::Duration::from_millis(400)).await;
                let _ = this.update_in(cx, |_, w, cx| {
                    if moves.get() == n {
                        moves.set(0);
                        reset_backdrop_state();
                        apply_settings(w, cx);
                    }
                });
            })
            .detach();
        })
        .detach();
        let reapplied = std::rc::Rc::new(std::cell::Cell::new(false));
        let once = reapplied.clone();
        cx.observe_window_activation(window, move |_, w, cx| {
            if w.is_window_active() && !once.replace(true) {
                cx.spawn_in(w, async move |this, cx| {
                    cx.background_executor().timer(std::time::Duration::from_millis(1200)).await;
                    let _ = this.update_in(cx, |_, w, cx| {
                        reset_backdrop_state();
                        apply_settings(w, cx);
                    });
                })
                .detach();
            }
        })
        .detach();
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(3000)).await;
            let _ = this.update_in(cx, |_, w, cx| {
                if !reapplied.replace(true) {
                    reset_backdrop_state();
                    apply_settings(w, cx);
                }
            });
        })
        .detach();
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
        let usage_page = cx.new(|cx| super::usage_page::UsagePage::new(app.clone(), cx));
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
        Self { app, titlebar, sidebar, layout, toasts, palette: None, gsearch: None, imagegen: None, devtools: None, capturing_screens: false, confirm_chats: false, settings_focus: cx.focus_handle(), root_focus: cx.focus_handle(), settings_was_open: false, settings_page, design_page, screens_page, labs_page, usage_page, onboarding_page }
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
            "dev.tools" => {
                if self.devtools.take().is_none() {
                    let d = cx.new(super::dev_tools::DevTools::new);
                    cx.subscribe(&d, |r, _, _: &super::dev_tools::DevToolsEvent, cx| {
                        r.devtools = None;
                        cx.notify();
                    })
                    .detach();
                    self.devtools = Some(d);
                }
                cx.notify();
            }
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
                // Draf saja: sesi engine (dan folder Chat-nya) baru dibuat saat pesan pertama dikirim, agar spam Ctrl+N
                // tidak membuat instance opencode baru per folder.
                store.update(cx, |s, cx| s.select(Some(crate::core::projects::CHAT_KEY.to_string()), None, cx));
                app.update(cx, |a, cx| a.push("/", cx));
            }
            "app.openSettings" => app.update(cx, |a, cx| a.push("/settings", cx)),
            "app.providers" => app.update(cx, |a, cx| a.push("/settings/models", cx)),
            "app.memory" => app.update(cx, |a, cx| a.push("/memory", cx)),
            "app.automation" => app.update(cx, |a, cx| a.push("/automation", cx)),
            "app.usage" => app.update(cx, |a, cx| a.push("/usage", cx)),
            "arena.new" => {
                // Arena butuh project (worktree git): pakai project yang sedang dipilih di Sidebar.
                let store = crate::core::projects::ProjectStore::global(cx);
                let proj = {
                    let st = store.read(cx);
                    st.selection.key.clone().filter(|k| k != crate::core::projects::CHAT_KEY).and_then(|k| st.projects.iter().find(|p| p.id == k).map(|p| (p.id.clone(), p.name.clone())))
                };
                match proj {
                    Some((id, name)) => self.sidebar.update(cx, |s, cx| s.open_arena(id, name, cx)),
                    None => {
                        let title = cx.global::<crate::i18n::I18n>().t("arena.needProject");
                        crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Warning, ..crate::ui::ToastInput::new(title) }, cx);
                    }
                }
            }
            "app.appearance" => app.update(cx, |a, cx| a.push("/appearance", cx)),
            "app.restart" => {
                // Jalankan salinan baru (menunggu mutex satu-instance lepas), lalu keluar dengan alur tutup normal.
                let spawned = std::env::current_exe().and_then(|exe| {
                    std::process::Command::new(exe).env(crate::single_instance::RESTART_ENV, "1").spawn()
                });
                match spawned {
                    Ok(_) => cx.quit(),
                    Err(e) => {
                        let title = cx.global::<I18n>().tp("cmd.restart.failed", &[("error", &e.to_string())]);
                        Toasts::show(crate::ui::ToastInput::new(title), cx);
                    }
                }
            }
            "app.goHome" => app.update(cx, |a, cx| a.push("/", cx)),
            "help.tour" => app.update(cx, |a, cx| a.push("/welcome", cx)),
            "help.showUpdate" => {
                if let Some(u) = crate::core::update::Updater::global(cx) {
                    if let Some(key) = u.update(cx, |u, cx| u.reveal(cx)) {
                        let title = cx.global::<I18n>().t(key);
                        Toasts::show(crate::ui::ToastInput::new(title), cx);
                    }
                }
            }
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
            "view.toggleTerminal" => {
                use super::layout::ToolId;
                let shown = !app.read(cx).is_collapsed(PanelId::Tools) && self.layout.read(cx).active_tool == ToolId::Terminal;
                if shown {
                    toggle(PanelId::Tools, cx);
                } else {
                    self.layout.update(cx, |l, cx| l.open_tool(ToolId::Terminal, cx));
                }
            }
            "tab.close" | "tab.reopen" | "tab.next" | "tab.prev" | "tab.go1" | "tab.go2" | "tab.go3" | "tab.go4" | "tab.go5" | "tab.go6" | "tab.go7" | "tab.go8" | "tab.goLast" => {
                let store = crate::core::projects::ProjectStore::global(cx);
                store.update(cx, |s, cx| match id {
                    "tab.close" => s.close_active_tab(cx),
                    "tab.reopen" => s.reopen_closed_tab(cx),
                    "tab.next" => s.go_tab(Some(1), None, cx),
                    "tab.prev" => s.go_tab(Some(-1), None, cx),
                    "tab.goLast" => s.go_tab(None, Some(usize::MAX), cx),
                    _ => s.go_tab(None, id.strip_prefix("tab.go").and_then(|n| n.parse::<usize>().ok()).map(|n| n - 1), cx),
                });
                if id != "tab.close" {
                    app.update(cx, |a, cx| a.push("/", cx));
                }
            }
            "help.shortcuts" => app.update(cx, |a, cx| a.push("/shortcuts", cx)),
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
            "greet.shuffle" => {
                let n = cx.try_global::<super::chat_panel::GreetShuffle>().map_or(0, |g| g.0) + 1;
                cx.set_global(super::chat_panel::GreetShuffle(n));
            }
            "mood.random" => {
                let (sc, mc) = super::chat_panel::chat_backdrop::randomize_mood(cx);
                let i = cx.global::<I18n>();
                let msg = i.tp(
                    "toast.mood.randomized",
                    &[("backdrop", &i.t(&format!("backdrop.{}", sc.id()))), ("mascot", &i.t(&format!("mascot.{}", mc.id())))],
                );
                Toasts::show(crate::ui::ToastInput { timeout_ms: Some(2600), ..crate::ui::ToastInput::new(msg) }, cx);
            }
            "mood.off" => {
                super::chat_panel::chat_backdrop::turn_off_mood(cx);
                let msg = cx.global::<I18n>().t("toast.mood.off");
                Toasts::show(crate::ui::ToastInput { timeout_ms: Some(2200), ..crate::ui::ToastInput::new(msg) }, cx);
            }
            "mood.auto" => {
                super::chat_panel::chat_backdrop::turn_auto_mood(cx);
                let msg = cx.global::<I18n>().t("toast.mood.auto");
                Toasts::show(crate::ui::ToastInput { timeout_ms: Some(2200), ..crate::ui::ToastInput::new(msg) }, cx);
            }
            "backdrop.random" => {
                let sc = super::chat_panel::chat_backdrop::randomize_backdrop(cx);
                let i = cx.global::<I18n>();
                let msg = i.tp("toast.backdrop.randomized", &[("backdrop", &i.t(&format!("backdrop.{}", sc.id())))]);
                Toasts::show(crate::ui::ToastInput { timeout_ms: Some(2600), ..crate::ui::ToastInput::new(msg) }, cx);
            }
            "mascot.random" => {
                let mc = super::chat_panel::chat_backdrop::randomize_mascot(cx);
                let i = cx.global::<I18n>();
                let msg = i.tp("toast.mascot.randomized", &[("mascot", &i.t(&format!("mascot.{}", mc.id())))]);
                Toasts::show(crate::ui::ToastInput { timeout_ms: Some(2600), ..crate::ui::ToastInput::new(msg) }, cx);
            }
            "mascot.invite" => {
                let invited = super::chat_panel::chat_backdrop::invite_mascot_friend(cx);
                let i = cx.global::<I18n>();
                let msg = match invited {
                    Some(mc) => i.tp("toast.mascot.invited", &[("mascot", &i.t(&format!("mascot.{}", mc.id())))]),
                    None => i.t("toast.mascot.full"),
                };
                Toasts::show(crate::ui::ToastInput { timeout_ms: Some(2400), ..crate::ui::ToastInput::new(msg) }, cx);
            }
            "mascot.party" => {
                let _ = super::chat_panel::chat_backdrop::start_mascot_party(cx);
                let msg = cx.global::<I18n>().t("toast.mascot.party");
                Toasts::show(crate::ui::ToastInput { timeout_ms: Some(2400), ..crate::ui::ToastInput::new(msg) }, cx);
            }
            "mascot.toss" => {
                super::chat_panel::chat_backdrop::toss_mascot_prop(cx);
                let msg = cx.global::<I18n>().t("toast.mascot.tossed");
                Toasts::show(crate::ui::ToastInput { timeout_ms: Some(2200), ..crate::ui::ToastInput::new(msg) }, cx);
            }
            m if m.starts_with("mascot.crowd.") => {
                let mode = &m["mascot.crowd.".len()..];
                super::chat_panel::chat_backdrop::set_mascot_crowd(mode, cx);
                let i = cx.global::<I18n>();
                let msg = i.tp("toast.mascot.crowd", &[("mode", &i.t(&format!("mascot.crowd.{mode}")))]);
                Toasts::show(crate::ui::ToastInput { timeout_ms: Some(2400), ..crate::ui::ToastInput::new(msg) }, cx);
            }
            m if m.starts_with("mascot.") => set_setting("chatMascot", serde_json::json!(&m["mascot.".len()..]), cx),
            b if b.starts_with("backdrop.") => {
                let val = &b["backdrop.".len()..];
                set_setting("chatBackdrop", serde_json::json!(val), cx);
                if let Some(sc) = crate::ui::backdrop::Scene::from_id(val) {
                    super::chat_panel::chat_backdrop::sync_scene(sc, cx);
                }
            }
            "window.close" => window.remove_window(),
            // Layar penuh sungguhan (menutupi taskbar); tekan F11 lagi untuk keluar.
            "view.fullscreen" => window.toggle_fullscreen(),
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
                    "37-settings-appearance-keys" => ("keys", None, None),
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let route = self.app.read(cx).current().to_string();
        let settings_open = is_settings_modal(&route);
        let merged = super::titlebar::is_merged(&route);
        if settings_open && !self.settings_was_open && !self.settings_focus.contains_focused(window, cx) {
            window.focus(&self.settings_focus, cx);
        }
        self.settings_was_open = settings_open;
        // Modal Pengaturan menutupi workspace: webview Browser (native, di atas UI) harus disembunyikan.
        crate::ui::set_cover(is_settings_modal(&route));
        if !(route == "/" || route.is_empty()) {
            super::layout::set_panel_shown(super::layout::PanelShown::default(), cx);
        }
        let content: gpui::AnyElement = if route == "/" || route.is_empty() {
            self.layout.clone().into_any_element()
        } else if is_settings_modal(&route) {
            // v2: Pengaturan = modal melayang di atas ruang kerja (backdrop pudar, Esc/klik luar menutup).
            settings_modal(&t, self.layout.clone().into_any_element(), self.settings_page.clone().into_any_element(), self.app.clone(), &self.settings_focus)
        } else if route == "/design-system" {
            self.design_page.clone().into_any_element()
        } else if route == "/screens" {
            self.screens_page.clone().into_any_element()
        } else if route == "/usage" {
            self.usage_page.clone().into_any_element()
        } else if route == "/labs" {
            self.labs_page.clone().into_any_element()
        } else if route == "/welcome" {
            self.onboarding_page.clone().into_any_element()
        } else {
            // Halaman lain (Pengaturan, Memori, Otomasi, Tampilan, Onboarding) — diport bertahap.
            div().size_full().into_any_element()
        };
        div()
            .track_focus(&self.root_focus)
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            // aktivitas pengguna: catat & bangunkan engine yang tertidur (lihat services::touch)
            .capture_any_mouse_down(cx.listener(|r, e: &gpui::MouseDownEvent, window, cx| {
                crate::core::services::touch(cx);
                // Klik di luar composer/kolom teks memindahkan fokus ke akar, agar pintasan angka (toggle panel) bisa
                // dipakai. Elemen yang diklik tetap bisa mengambil fokus sesudahnya.
                if crate::ui::input_focused_outside(e.position, window) {
                    window.focus(&r.root_focus, cx);
                }
            }))
            .on_scroll_wheel(|_, _, cx| crate::core::services::touch(cx))
            // Esc saat konfirmasi aksi browser agent tampil = tolak (pilihan aman).
            .capture_key_down(cx.listener(|r, e: &gpui::KeyDownEvent, window, cx| {
                // Angka 1–5 = buka/tutup Sidebar, Chat, Dokumen, Alat, Rel (saat tidak mengetik di kolom teks).
                if let Some(p) = numpad_panel(&e.keystroke, window) {
                    r.app.update(cx, |a, cx| a.toggle(p, cx));
                    // Elemen fokus bisa ikut hilang bersama panel yang ditutup; fokus akar agar tombol berikutnya
                    // (membuka lagi) tetap sampai.
                    window.focus(&r.root_focus, cx);
                    cx.stop_propagation();
                    return;
                }
                if e.keystroke.key == "escape" && r.devtools.is_some() {
                    r.devtools = None;
                    cx.notify();
                    cx.stop_propagation();
                } else if e.keystroke.key == "escape" && super::browser_agent_ui::action_pending(cx) {
                    super::browser_agent_ui::answer_action(false, cx);
                    cx.stop_propagation();
                } else if e.keystroke.key == "escape" && super::browser_agent::deny_permission_ask(cx) {
                    // Esc saat dialog izin domain tampil = Tolak (pilihan aman). Enter sengaja tidak mengizinkan.
                    cx.stop_propagation();
                } else if e.keystroke.key == "escape" && r.palette.is_none() && r.gsearch.is_none() && !crate::ui::modal_open() {
                    // Esc menutup modal Pengaturan (v2) bila tidak ada overlay lain di atasnya.
                    let route = r.app.read(cx).current().to_string();
                    if is_settings_modal(&route) {
                        r.app.update(cx, |a, cx| a.push("/", cx));
                        cx.stop_propagation();
                    }
                }
            }))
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
            // Titlebar menyatu: klaster melayang digambar setelah isi agar berada di atas kepala panel.
            .relative()
            .when(!merged, |d| d.child(self.titlebar.clone()))
            .child(div().flex().flex_1().min_h_0().child(content))
            .when(merged, |d| d.child(self.titlebar.clone()))
            .children(self.palette.clone())
            .children(self.gsearch.clone())
            .children(self.imagegen.clone())
            .children(self.devtools.clone())
            .children(self.confirm_chats.then(|| self.delete_chats_dialog(&t, cx)))
            .children(super::browser_agent::permission_dialog(&t, cx))
            .children(super::browser_agent_ui::action_dialog(&t, cx))
            .children(link_menu(&t, cx))
            .children(crate::ui::rich::rich_menu(&t, cx))
            .child(self.toasts.clone())
    }
}

/// Bingkai modal Pengaturan: ruang kerja tetap terlihat di belakang backdrop, kartu besar ber-elevasi modal.
fn settings_modal(t: &Theme, workspace: gpui::AnyElement, page: gpui::AnyElement, app: Entity<AppState>, focus: &gpui::FocusHandle) -> gpui::AnyElement {
    let (a1, a2) = (app.clone(), app);
    div()
        .relative()
        .size_full()
        .child(workspace)
        .child(
            div()
                .id("settings-modal")
                .track_focus(focus)
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .p(t.space(6))
                .bg(t.colors.backdrop)
                .occlude()
                .on_click(move |_, _, cx| a1.update(cx, |a, cx| a.push("/", cx)))
                .on_key_down(move |e: &gpui::KeyDownEvent, _, cx| {
                    if e.keystroke.key == "escape" {
                        a2.update(cx, |a, cx| a.push("/", cx));
                        cx.stop_propagation();
                    }
                })
                .child(
                    div()
                        .id("settings-card")
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .size_full()
                        .max_w(t.rem(72.))
                        .max_h(t.rem(52.))
                        .overflow_hidden()
                        .rounded(t.rem(rem::RADIUS_XL))
                        .border_1()
                        .border_color(t.colors.border)
                        .bg(gpui::Hsla { a: 1., ..t.colors.bg })
                        .shadow(t.elev_modal())
                        .child(page),
                ),
        )
        .into_any_element()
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
    let (glass, strength) = {
        let st = crate::core::settings::SettingsStore::global(cx).read(cx);
        (cfg!(windows) && is_glass(&st.str("surface")), transparency_strength(st.num("surfaceTransparency")))
    };
    apply_backdrop(window, cx, glass, theme.dark);
    // Panel baru tembus setelah acrylic benar-benar aktif (dipasang tertunda), agar tidak ada kilatan.
    if glass && backdrop_ready() {
        theme.colors.glassify(theme.dark, strength);
    }
    cx.set_global(theme);
    cx.set_global(I18n::new(locale));
    window.refresh();
}

/// Gaya permukaan tembus pandang. Nilai lama `mica`/`clear` (sebelum 30-11-2026) diperlakukan sebagai Kaca.
fn is_glass(surface: &str) -> bool {
    matches!(surface, "glass" | "mica" | "clear")
}

/// Pengaturan `surfaceTransparency` (persen 0–100) → kekuatan 0..=1 untuk `Colors::glassify`.
fn transparency_strength(pct: f64) -> f32 {
    (pct / 100.).clamp(0., 1.) as f32
}

#[cfg(windows)]
thread_local! {
    /// (hwnd, kaca, gelap) terakhir yang dipasang ke DWM. Menyetel ulang atribut DWM saat acrylic sudah aktif
    /// membuatnya jatuh ke warna cadangan polos, jadi DWM hanya disentuh bila mode/tema benar-benar berubah
    /// (bukan tiap pengaturan lain berubah, mis. saat slider kekuatan transparansi digeser).
    static BACKDROP_STATE: std::cell::Cell<Option<(isize, bool, bool)>> = const { std::cell::Cell::new(None) };
    /// Nomor pemasangan; langkah acrylic yang tertunda dibatalkan bila mode berganti lagi sebelum jedanya habis.
    static BACKDROP_GEN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// Acrylic sudah benar-benar terpasang (panel baru dibuat tembus setelah ini, agar tidak ada kilatan).
    static BACKDROP_READY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Paksa `apply_backdrop` berikutnya memasang ulang latar DWM.
fn reset_backdrop_state() {
    #[cfg(windows)]
    {
        BACKDROP_STATE.set(None);
        BACKDROP_READY.set(false);
    }
}

/// Apakah latar Kaca sudah aktif di DWM (selain Windows: tidak pernah).
fn backdrop_ready() -> bool {
    #[cfg(windows)]
    return BACKDROP_READY.get();
    #[cfg(not(windows))]
    false
}

/// Jeda antara keadaan Solid dan pemasangan acrylic. Diukur 30-11-2026: < ~300 ms acrylic tetap polos.
#[cfg(windows)]
const GLASS_DELAY_MS: u64 = 500;

/// Windows: pasang latar jendela. Solid = buram, tanpa bahan latar DWM. Kaca = acrylic sistem
/// (`DWMSBT_TRANSIENTWINDOW`) yang mengaburkan jendela apa pun di belakang Zandor.
///
/// Acrylic sistem pada jendela GPUI (DirectComposition, tanpa bingkai bawaan) hanya benar-benar mengaburkan isi
/// di belakang bila dipasang dengan urutan yang ditemukan lewat uji tangkapan layar (30-11-2026); tanpa urutan ini
/// DWM menampilkan warna cadangan polos (abu-abu) walau semua panggilan sukses:
/// 1. keadaan Solid (accent policy mati, tanpa bahan latar, bingkai tidak diperluas) yang **sempat tampil**
///    (`GLASS_DELAY_MS`; tanpa jeda acrylic tetap polos — juga sebabnya acrylic yang dipasang saat aplikasi dibuka,
///    sebelum jendela tampil, diabaikan);
/// 2. GPUI diberi `MicaBackdrop` (agar kanvas dibersihkan dengan alpha 0), mode gelap, acrylic, bingkai diperluas;
/// 3. blur-behind DWM aktif → accent policy "blur" sesaat dengan bingkai tidak diperluas → bingkai diperluas lagi,
///    accent dimatikan, acrylic dipasang ulang.
///
/// Panel baru dibuat tembus (`backdrop_ready`) setelah langkah 3, lewat `apply_settings` ulang.
/// Catatan: `Blurred`/`Transparent` GPUI memakai accent policy lama yang menutupi acrylic; bingkai diperluas tanpa
/// bahan latar tampil HITAM. Windows < 11 22H2 (tanpa `DWMWA_SYSTEMBACKDROP_TYPE`) jatuh ke `Blurred` GPUI.
fn apply_backdrop(window: &mut Window, cx: &mut App, glass: bool, dark: bool) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let hwnd = match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(w)) => w.hwnd.get(),
            _ => return,
        };
        if BACKDROP_STATE.get() == Some((hwnd, glass, dark)) {
            return;
        }
        BACKDROP_STATE.set(Some((hwnd, glass, dark)));
        BACKDROP_READY.set(false);
        let generation = BACKDROP_GEN.get() + 1;
        BACKDROP_GEN.set(generation);
        dwm_solid(window, hwnd, dark);
        if !glass {
            return;
        }
        window
            .spawn(cx, async move |cx| {
                cx.background_executor().timer(std::time::Duration::from_millis(GLASS_DELAY_MS)).await;
                let _ = cx.update(|w, cx| {
                    if BACKDROP_GEN.get() != generation {
                        return; // mode sudah berganti lagi
                    }
                    dwm_glass(w, hwnd);
                    BACKDROP_READY.set(true);
                    apply_settings(w, cx); // kini panel dibuat tembus
                });
            })
            .detach();
    }
    #[cfg(not(windows))]
    let _ = (window, cx, glass, dark);
}

#[cfg(windows)]
fn dwm_set(hwnd: isize, attr: i32, v: u32) -> i32 {
    unsafe { windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(hwnd as _, attr as u32, (&v as *const u32).cast(), 4) }
}

#[cfg(windows)]
fn dwm_extend(hwnd: isize, n: i32) {
    let m = windows_sys::Win32::UI::Controls::MARGINS { cxLeftWidth: n, cxRightWidth: n, cyTopHeight: n, cyBottomHeight: n };
    unsafe { windows_sys::Win32::Graphics::Dwm::DwmExtendFrameIntoClientArea(hwnd as _, &m) };
}

#[cfg(windows)]
fn dwm_blur_behind(hwnd: isize, on: bool) {
    use windows_sys::Win32::Graphics::Dwm::{DwmEnableBlurBehindWindow, DWM_BB_ENABLE, DWM_BLURBEHIND};
    let bb = DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE, fEnable: on as i32, hRgnBlur: std::ptr::null_mut(), fTransitionOnMaximized: 0 };
    unsafe { DwmEnableBlurBehindWindow(hwnd as _, &bb) };
}

/// Langkah 1: keadaan Solid (GPUI `Opaque` juga mematikan accent policy).
#[cfg(windows)]
fn dwm_solid(window: &Window, hwnd: isize, dark: bool) {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE};
    window.set_background_appearance(gpui::WindowBackgroundAppearance::Opaque);
    dwm_blur_behind(hwnd, false);
    dwm_set(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, 1); // DWMSBT_NONE
    dwm_extend(hwnd, 0);
    set_sysmenu(hwnd, true);
    dwm_set(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, dark as u32); // acrylic gelap/terang mengikuti tema Zandor
}

/// Bingkai yang diperluas membuat DWM ikut menggambar tombol min/maks/tutup bawaannya di bawah tombol Zandor
/// (ikon ganda). DWM hanya menggambarnya bila jendela punya `WS_SYSMENU`, jadi gaya itu dilepas selama mode Kaca.
/// Diuji 01-12-2026: tombol ganda hilang, Alt+F4 tetap menutup jendela.
#[cfg(windows)]
fn set_sysmenu(hwnd: isize, on: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongW, SetWindowLongW, SetWindowPos, GWL_STYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SWP_NOZORDER, WS_SYSMENU,
    };
    unsafe {
        let style = GetWindowLongW(hwnd as _, GWL_STYLE) as u32;
        let next = if on { style | WS_SYSMENU } else { style & !WS_SYSMENU };
        if next == style {
            return;
        }
        SetWindowLongW(hwnd as _, GWL_STYLE, next as i32);
        let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        SetWindowPos(hwnd as _, std::ptr::null_mut(), 0, 0, 0, 0, flags);
    }
}

/// Langkah 2–3: acrylic sistem yang benar-benar mengaburkan isi di belakang.
#[cfg(windows)]
fn dwm_glass(window: &Window, hwnd: isize) {
    use gpui::WindowBackgroundAppearance as Bg;
    use windows_sys::Win32::Graphics::Dwm::DWMWA_SYSTEMBACKDROP_TYPE;
    window.set_background_appearance(Bg::MicaBackdrop);
    if dwm_set(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, 3) < 0 {
        window.set_background_appearance(Bg::Blurred); // Windows 10
        return;
    }
    set_sysmenu(hwnd, false);
    dwm_extend(hwnd, -1);
    dwm_blur_behind(hwnd, true);
    dwm_extend(hwnd, 0);
    set_accent(hwnd, 3); // ACCENT_ENABLE_BLURBEHIND
    dwm_extend(hwnd, -1);
    set_accent(hwnd, 0); // ACCENT_DISABLED
    dwm_set(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, 3); // DWMSBT_TRANSIENTWINDOW
}

/// `SetWindowCompositionAttribute(WCA_ACCENT_POLICY)` — API user32 tak terdokumentasi (tidak ada di pustaka impor),
/// jadi dimuat lewat `GetProcAddress`.
#[cfg(windows)]
fn set_accent(hwnd: isize, state: u32) {
    #[repr(C)]
    struct AccentPolicy {
        state: u32,
        flags: u32,
        color: u32,
        anim: u32,
    }
    #[repr(C)]
    struct Data {
        attrib: u32,
        data: *mut std::ffi::c_void,
        size: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleA(name: *const u8) -> isize;
        fn GetProcAddress(module: isize, name: *const u8) -> Option<unsafe extern "system" fn(isize, *mut Data) -> i32>;
    }
    unsafe {
        let user32 = GetModuleHandleA(c"user32.dll".as_ptr().cast());
        if user32 == 0 {
            return;
        }
        let Some(f) = GetProcAddress(user32, c"SetWindowCompositionAttribute".as_ptr().cast()) else { return };
        let mut accent = AccentPolicy { state, flags: 0, color: 0, anim: 0 };
        let mut data = Data { attrib: 0x13, data: (&mut accent as *mut AccentPolicy).cast(), size: std::mem::size_of::<AccentPolicy>() };
        f(hwnd, &mut data);
    }
}

#[cfg(test)]
mod tests {
    use super::{is_glass, transparency_strength};

    #[test]
    fn surface_glass_and_strength() {
        assert!(is_glass("glass") && is_glass("mica") && is_glass("clear"));
        assert!(!is_glass("solid") && !is_glass(""));
        assert_eq!(transparency_strength(70.), 0.7);
        assert_eq!(transparency_strength(-5.), 0.);
        assert_eq!(transparency_strength(250.), 1.);
    }

    /// Makin kuat transparansi, makin tembus kanvas; composer tetap lebih padat dari kanvas.
    #[test]
    fn glassify_follows_strength() {
        let mut lo = crate::theme::Theme::new(crate::theme::ThemeMode::Dark, true, 1.).colors;
        let mut hi = lo.clone();
        lo.glassify(true, 0.2);
        hi.glassify(true, 0.9);
        assert!(hi.bg.a < lo.bg.a);
        assert!(hi.composer.a > hi.bg.a);
        assert_eq!(hi.frame.a, 0.);
    }
}

/// Tombol angka 1–5 (baris atas maupun numpad) tanpa modifier → panel yang dibuka/ditutup, hanya saat tidak mengetik.
fn numpad_panel(k: &gpui::Keystroke, window: &Window) -> Option<PanelId> {
    let n: u16 = k.key.parse().ok().filter(|n| (1..=5).contains(n))?;
    if k.modifiers.modified() || crate::ui::text_input_focused(window) {
        return None;
    }
    Some(match n {
        1 => PanelId::Sidebar,
        2 => PanelId::Chat,
        3 => PanelId::Docs,
        4 => PanelId::Tools,
        _ => PanelId::Rail,
    })
}
