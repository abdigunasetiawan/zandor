//! Baki di bawah composer (desain Labs → Composer, variasi 05): konteks kerja (folder, branch/repo) di kiri dan tab
//! mode kerja Plan / Build di kanan (Plan punya panah pilihan metode). Plus kartu tindak lanjut (Jalankan rencana).
use super::ChatPanel;
use crate::core::work_mode::{WorkMode, ALL, RUN_PLAN_PROMPT};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{button, icon, tabs, ButtonVariant, ControlSize, IconSize, TabItem, TypeExt};
use gpui::{div, prelude::*, AnyElement, Context, SharedString};

impl ChatPanel {
    /// Baki menempel di bawah kartu composer: lebih sempit (menjorok 1rem), latar = warna composer + sedikit fg (sedikit beda dari composer, tidak gelap), garis soft tanpa sisi atas.
    pub(super) fn composer_tray(&mut self, t: &Theme, i: &I18n, sid: Option<String>, cx: &mut Context<Self>) -> AnyElement {
        let mode = match &sid {
            Some(id) => self.chat.read(cx).work_mode(Some(id)),
            None => self.chat.read(cx).draft_work_mode(cx),
        };
        let scope = self.session_scope(t, i, true, cx);
        let worktree = self.worktree_chip(t, i, cx);
        let plugins = self.plugins_chip(t, i, cx);
        let chat = self.chat.clone();
        let items = ALL.iter().map(|m| TabItem { value: m.id().into(), label: i.t(m.label_key()).into(), icon: Some(m.icon()), disabled: false }).collect();
        let picker = self.plan_method_picker(t, i, sid.clone(), cx);
        let tabs_el = div()
            .flex_none()
            .id("workmode-tabs")
            .tooltip(crate::ui::tooltip::text_tooltip(i.t("workmode.tip").into()))
            .child(tabs("workmode", items, SharedString::from(mode.id())).compact(true).trailing("plan", picker).on_change({
                let chat = chat.clone();
                let sid = sid.clone();
                move |v, _, cx| {
                    let sid = sid.clone();
                    chat.update(cx, |c, cx| c.set_work_mode(sid.as_deref(), WorkMode::parse(&v), cx));
                }
            }));
        let mode_tabs = tabs_el;
        div()
            .mx(t.rem(1.))
            .mt(-t.space(2))
            .flex()
            .items_center()
            .gap(t.space(2))
            .pl(t.space(2))
            .pr(t.space(3))
            .py(t.space(2))
            .bg(t.colors.composer.blend(gpui::Hsla { a: if t.dark { 0.045 } else { 0.025 }, ..t.colors.fg }))
            .border_1()
            .border_t_0()
            .border_color(t.colors.border_soft)
            .rounded_b(t.rem(rem::RADIUS_LG))
            // Panel sempit: isi membungkus ke baris berikutnya (tab mode pindah ke bawah), tidak ada chip yang hilang.
            .flex_wrap()
            .child(div().flex().flex_wrap().items_center().gap(t.space(1)).flex_1().min_w(t.rem(14.)).child(div().min_w_0().max_w_full().child(scope)).children(worktree).children(plugins))
            .child(div().ml_auto().child(mode_tabs))
            .into_any_element()
    }

    /// Panah di sebelah tab mode: pilih metode Plan (Zandor, Matt Pocock, skill tambahan dari Pengaturan → Chat).
    /// Memilih metode juga memindahkan mode ke Plan.
    fn plan_method_picker(&mut self, t: &Theme, i: &I18n, sid: Option<String>, cx: &mut Context<Self>) -> AnyElement {
        use crate::core::work_mode::{plan_method, plan_methods, METHOD_SETTING};
        let me = cx.entity().downgrade();
        let cur = plan_method(cx);
        let methods = plan_methods(cx, &i.t("workmode.methodZandor"));
        let label = methods.iter().find(|(id, _)| *id == cur).map_or_else(|| i.t("workmode.methodZandor"), |(_, l)| l.clone());
        let mut entries: Vec<_> = methods
            .into_iter()
            .map(|(id, l)| {
                let me = me.clone();
                let sid = sid.clone();
                let checked = id == cur;
                crate::ui::entry(i.tp("workmode.methodItem", &[("name", &l)]), move |_, cx| {
                    let id = id.clone();
                    if let Some(st) = crate::core::settings::SettingsStore::try_global(cx) {
                        st.update(cx, |s, cx| s.set(METHOD_SETTING, serde_json::Value::String(id), cx)).ok();
                    }
                    me.update(cx, |s, cx| {
                        s.plan_menu = false;
                        let sid = sid.clone();
                        s.chat.update(cx, |c, cx| c.set_work_mode(sid.as_deref(), WorkMode::Plan, cx));
                        cx.notify();
                    })
                    .ok();
                })
                .checked(checked)
            })
            .collect();
        entries.push(crate::ui::entry(i.t("workmode.manageMethods"), |_, cx| super::super::state::AppState::global(cx).update(cx, |a, cx| a.push("/settings/chat", cx))));
        div()
            .relative()
            .child(
                // Panah kecil di dalam tab Plan (bukan tombol terpisah): seukuran ikon, latar hanya saat hover.
                div()
                    .id("wm-plan-method")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(t.rem(1.125))
                    .rounded(t.rem(rem::RADIUS_SM))
                    .cursor_pointer()
                    .text_color(t.colors.fg_muted)
                    .hover(|s| s.bg(t.colors.hover).text_color(t.colors.fg))
                    .when(self.plan_menu, |d| d.bg(t.colors.hover))
                    .tooltip(crate::ui::tooltip::text_tooltip(i.tp("workmode.methodTip", &[("name", &label)]).into()))
                    .child(icon("chevron_down").size(IconSize::Sm))
                    .on_click(cx.listener(|s, _, _, cx| {
                        cx.stop_propagation();
                        s.plan_menu = !s.plan_menu;
                        cx.notify();
                    })),
            )
            .when(self.plan_menu, |d| {
                d.child(crate::ui::menu_popup("m-plan-method", t, entries, gpui::Anchor::BottomRight, move |_, cx| {
                    me.update(cx, |s, cx| {
                        s.plan_menu = false;
                        cx.notify();
                    })
                    .ok();
                }))
            })
            .into_any_element()
    }

    /// Chip Worktree (hanya untuk project yang repo git): menu daftar worktree + buat worktree baru. Worktree dibuka
    /// sebagai project sendiri; chip menampilkan nama worktree bila project aktif adalah worktree.
    fn worktree_chip(&mut self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (_, root) = self.welcome_root(cx)?;
        if !self.welcome_ctx(cx).is_some_and(|w| w.is_repo) {
            return None;
        }
        let me = cx.entity().downgrade();
        let open = self.scope_menu == Some(3);
        let same = |a: &str, b: &str| a.trim_end_matches(['/', '\\']).eq_ignore_ascii_case(b.trim_end_matches(['/', '\\']));
        // Checkout worktree tambahan punya `.git` berupa berkas (bukan folder).
        let is_wt = std::path::Path::new(&root).join(".git").is_file();
        let label = if is_wt { std::path::Path::new(&root).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default() } else { i.t("worktree.label") };
        let close = {
            let me = me.clone();
            move |_: &mut gpui::Window, cx: &mut gpui::App| {
                me.update(cx, |s, cx| {
                    s.scope_menu = None;
                    cx.notify();
                })
                .ok();
            }
        };
        let mut entries = Vec::new();
        if open {
            let store = self.store.clone();
            let open_path = move |path: String| {
                let store = store.clone();
                move |_: &mut gpui::Window, cx: &mut gpui::App| {
                    store.update(cx, |s, cx| {
                        let id = s.projects.iter().find(|p| p.path.eq_ignore_ascii_case(&path)).map(|p| p.id.clone());
                        let id = match id {
                            Some(id) => Some(id),
                            None => match s.add_project(&path, cx) {
                                Ok(p) => Some(p.id),
                                Err(e) => {
                                    crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Danger, ..crate::ui::ToastInput::new(e) }, cx);
                                    None
                                }
                            },
                        };
                        if let Some(id) = id {
                            s.select(Some(id), None, cx);
                        }
                    });
                }
            };
            let (new_root, me2) = (root.clone(), me.clone());
            entries.push(
                crate::ui::entry(i.t("worktree.new") + "…", move |w, cx| {
                    let root = new_root.clone();
                    me2.update(cx, |s, cx| {
                        let input = cx.new(|cx| crate::ui::TextInput::new(cx, cx.global::<I18n>().t("worktree.namePlaceholder")));
                        input.update(cx, |ti, cx| ti.set_text(format!("sesi-{}", chrono::Local::now().format("%m%d-%H%M")), cx));
                        cx.subscribe(&input, |s, _, _: &crate::ui::InputSubmit, cx| s.create_worktree(cx)).detach();
                        gpui::Focusable::focus_handle(input.read(cx), cx).focus(w, cx);
                        s.wt_dialog = Some((root, input));
                        s.scope_menu = None;
                        cx.notify();
                    })
                    .ok();
                })
                .icon("plus")
                .description(i.t("worktree.newDesc")),
            );
            if !self.wt_list.is_empty() {
                entries.push(crate::ui::MenuEntry::Separator);
            }
            for w in &self.wt_list {
                let name = std::path::Path::new(&w.path).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                let label = if w.main { format!("{name} · {}", i.t("worktree.main")) } else { name };
                entries.push(
                    crate::ui::entry(label, open_path(w.path.clone()))
                        .icon("folder")
                        .description(w.branch.clone().unwrap_or_else(|| i.t("scope.detached")))
                        .checked(same(&w.path, &root)),
                );
            }
        }
        let load_root = root.clone();
        Some(
            div()
                .id("tray-worktree")
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .gap(t.space(1))
                .h(t.rem(rem::CONTROL_SM))
                .px(t.space(2))
                .rounded_full()
                .cursor_pointer()
                .small(t)
                .text_color(t.colors.fg_muted)
                .bg(t.colors.hover).hover(|s| s.bg(t.colors.active))
                .when(!open, |d| d.tooltip(crate::ui::tooltip::text_tooltip(i.t("worktree.tip").into())))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if s.scope_menu == Some(3) {
                        s.scope_menu = None;
                    } else {
                        s.wt_list = crate::core::worktree::list(std::path::Path::new(&load_root)).unwrap_or_default();
                        s.scope_menu = Some(3);
                    }
                    cx.notify();
                }))
                .child(icon("trajectory").size(IconSize::Sm))
                .child(div().text_color(t.colors.fg).child(label))
                .child(icon("chevron_down").size(IconSize::Sm))
                .when(open, |d| d.relative().child(div().absolute().top_0().left_0().child(crate::ui::menu_popup("m-worktree", t, entries, gpui::Anchor::BottomLeft, close))))
                .into_any_element(),
        )
    }

    /// Chip Plugins: server MCP. Zandor (bawaan, selalu aktif) + server milik pengguna yang bisa dinyalakan/dimatikan.
    /// Perubahan berlaku setelah engine dimulai ulang (tombol "Terapkan sekarang").
    fn plugins_chip(&mut self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> Option<AnyElement> {
        use crate::core::mcp_user;
        let data = crate::core::services::app_data_dir();
        let open = self.scope_menu == Some(4);
        let servers = if open { mcp_user::load(&data) } else { Vec::new() };
        let me = cx.entity().downgrade();
        let mut entries = vec![crate::ui::entry("Zandor", |_, _| {}).icon("app_logo").description(i.t("plugins.zandorDesc")).checked(true).disabled(true)];
        for (ix, sv) in servers.iter().enumerate() {
            let valid = mcp_user::valid(sv);
            let desc = if !valid { i.t("plugins.invalid") } else { sv.url.clone().unwrap_or_else(|| sv.command.join(" ")) };
            let (data, me) = (data.clone(), me.clone());
            entries.push(
                crate::ui::entry(sv.name.clone(), move |_, cx| {
                    let mut all = mcp_user::load(&data);
                    if let Some(x) = all.get_mut(ix) {
                        x.enabled = !x.enabled;
                    }
                    if let Err(e) = mcp_user::save(&data, &all) {
                        crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Danger, ..crate::ui::ToastInput::new(e) }, cx);
                    }
                    me.update(cx, |s, cx| {
                        s.plugins_dirty = true;
                        s.scope_menu = Some(4);
                        cx.notify();
                    })
                    .ok();
                })
                .icon("server")
                .description(desc)
                .checked(sv.enabled && valid)
                .disabled(!valid),
            );
        }
        if servers.is_empty() && open {
            entries.push(crate::ui::entry(i.t("plugins.empty"), |_, _| {}).disabled(true));
        }
        // Skill per sesi: dimatikan lewat `session_skills` (berlaku langsung di giliran berikutnya).
        let mut skills: Vec<crate::ui::MenuEntry> = Vec::new();
        if open {
            // (grup Skill)
            match self.current(cx) {
                Some((_, sid, dir, _)) => {
                    let paths = crate::core::acp::zandor::Paths::new(data.clone());
                    let off = crate::core::session_skills::disabled(&data, &sid);
                    let list = crate::core::acp::zandor::skills(&paths, &dir);
                    if list.is_empty() {
                        skills.push(crate::ui::entry(i.t("plugins.noSkills"), |_, _| {}).icon("bookmark").disabled(true));
                    }
                    for sk in list {
                        let on = !off.contains(&sk.name);
                        let (data, sid, name, me) = (data.clone(), sid.clone(), sk.name.clone(), me.clone());
                        skills.push(
                            crate::ui::entry(sk.name.clone(), move |_, cx| {
                                if let Err(e) = crate::core::session_skills::set(&data, &sid, &name, on) {
                                    crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Danger, ..crate::ui::ToastInput::new(e) }, cx);
                                }
                                let _ = me.update(cx, |s, cx| {
                                    s.scope_menu = Some(4);
                                    cx.notify();
                                });
                            })
                            .icon("bookmark")
                            .description(if sk.description.is_empty() { i.t("plugins.skill") } else { sk.description.chars().take(90).collect::<String>() })
                            .checked(on),
                        );
                    }
                }
                None => skills.push(crate::ui::entry(i.t("plugins.skillsNeedSession"), |_, _| {}).icon("bookmark").disabled(true)),
            }
        }
        let mut footer: Vec<crate::ui::MenuEntry> = Vec::new();
        if self.plugins_dirty {
            let me = me.clone();
            footer.push(
                crate::ui::entry(i.t("plugins.apply"), move |_, cx| {
                    crate::core::services::EngineStatus::global(cx).read(cx).restart();
                    me.update(cx, |s, cx| {
                        s.plugins_dirty = false;
                        cx.notify();
                    })
                    .ok();
                })
                .icon("refresh")
                .description(i.t("plugins.applyDesc")),
            );
        }
        {
            let me = me.clone();
            footer.push(
                crate::ui::entry(i.t("plugins.manage"), move |_, cx| {
                    super::super::state::AppState::global(cx).update(cx, |a, cx| a.push("/settings/plugins", cx));
                    let _ = me.update(cx, |s, cx| {
                        s.scope_menu = None;
                        cx.notify();
                    });
                })
                .icon("settings")
                .description(i.t("plugins.manageDesc")),
            );
        }
        let popup = open.then(|| {
            // angka grup = isi nyata (Zandor + server; skill sungguhan), bukan baris petunjuk/kosong
            let n_skills = skills.iter().filter(|e| matches!(e, crate::ui::MenuEntry::Item { disabled: false, .. })).count();
            let groups = vec![
                crate::ui::PickGroup::new("servers", i.t("plugins.groupServers"), entries).icon("server").count(servers.len() + 1),
                crate::ui::PickGroup::new("skills", i.t("plugins.groupSkills"), skills).icon("bookmark").count(n_skills),
            ];
            self.pick_popup("m-plugins", t, i, groups, footer, cx)
        });
        Some(
            div()
                .id("tray-plugins")
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .gap(t.space(1))
                .h(t.rem(rem::CONTROL_SM))
                .px(t.space(2))
                .rounded_full()
                .cursor_pointer()
                .small(t)
                .text_color(t.colors.fg_muted)
                .bg(t.colors.hover).hover(|s| s.bg(t.colors.active))
                .when(!open, |d| d.tooltip(crate::ui::tooltip::text_tooltip(i.t("plugins.tip").into())))
                .on_click(cx.listener(|s, _, w, cx| s.open_pick(4, w, cx)))
                .child(icon("wrench").size(IconSize::Sm))
                .child(div().text_color(t.colors.fg).child(i.t("plugins.label")))
                .when(self.plugins_dirty, |d| d.child(div().size(t.rem(0.375)).rounded_full().bg(t.colors.warning)))
                .child(icon("chevron_down").size(IconSize::Sm))
                .children(popup.map(|p| div().absolute().top_0().left_0().child(p)))
                .into_any_element(),
        )
    }

    /// Buat worktree dari dialog nama, lalu buka sebagai project.
    pub(super) fn create_worktree(&mut self, cx: &mut Context<Self>) {
        let Some((root, input)) = self.wt_dialog.clone() else { return };
        let name = input.read(cx).text().to_string();
        match crate::core::worktree::create(std::path::Path::new(&root), &name) {
            Ok(p) => {
                self.wt_dialog = None;
                let path = p.to_string_lossy().into_owned();
                self.store.update(cx, |s, cx| match s.add_project(&path, cx) {
                    Ok(pr) => s.select(Some(pr.id), None, cx),
                    Err(e) => {
                        crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Danger, ..crate::ui::ToastInput::new(e) }, cx);
                    }
                });
            }
            Err(e) => {
                let msg = cx.global::<I18n>().tp("worktree.error", &[("error", &e)]);
                crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Danger, ..crate::ui::ToastInput::new(msg) }, cx);
            }
        }
        cx.notify();
    }

    /// Dialog nama worktree baru.
    pub(super) fn worktree_dialog(&mut self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (_, input) = self.wt_dialog.clone()?;
        let preview = crate::core::worktree::slug(&input.read(cx).text());
        Some(
            crate::ui::dialog(i.t("worktree.new"))
                .width_rem(rem::SPACE[7] * 14.)
                .on_dismiss(cx.listener(|s, _, _, cx| {
                    s.wt_dialog = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(t.space(2))
                        .child(div().small(t).text_color(t.colors.fg_muted).child(i.t("worktree.newDesc")))
                        .child(input)
                        .child(div().small(t).text_color(t.colors.fg_muted).child(if preview.is_empty() { i.t("worktree.nameEmpty") } else { i.tp("worktree.branchPreview", &[("branch", &format!("zandor/{preview}"))]) })),
                )
                .footer(
                    div()
                        .flex()
                        .w_full()
                        .justify_end()
                        .gap(t.space(2))
                        .child(button("wt-cancel").size(ControlSize::Sm).label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| {
                            s.wt_dialog = None;
                            cx.notify();
                        })))
                        .child(button("wt-create").size(ControlSize::Sm).variant(ButtonVariant::Solid).label(i.t("worktree.create")).disabled(preview.is_empty()).on_click(cx.listener(|s, _, _, cx| s.create_worktree(cx)))),
                )
                .into_any_element(),
        )
    }

    /// Shift+Tab di composer: putar mode Grill me → Plan → Build.
    pub(super) fn cycle_work_mode(&mut self, cx: &mut Context<Self>) {
        let sid = self.current(cx).map(|c| c.1);
        self.chat.update(cx, |c, cx| {
            let m = match &sid {
                Some(id) => c.work_mode(Some(id)),
                None => c.draft_work_mode(cx),
            }
            .next();
            c.set_work_mode(sid.as_deref(), m, cx);
        });
    }

    /// Judul dokumen: judul sesi aktif, atau teks bawaan.
    fn doc_title(&self, i: &I18n, sid: &str, fallback: &str, cx: &gpui::App) -> String {
        self.current(cx).filter(|c| c.1 == sid).map(|c| c.3).filter(|t| !t.trim().is_empty()).unwrap_or_else(|| i.t(fallback))
    }

    /// Simpan giliran asisten terakhir sebagai dokumen sesi; `None` bila kosong atau gagal.
    fn save_turn_doc(&self, i: &I18n, sid: &str, file: &str, fallback: &str, cx: &gpui::App) -> Option<String> {
        let body = {
            let chat = self.chat.read(cx);
            let st = chat.sessions.get(sid)?;
            crate::core::work_mode::last_turn_text(&st.visible().collect::<Vec<_>>())
        };
        if body.trim().is_empty() {
            return None;
        }
        match crate::core::work_mode::save_doc(sid, file, &self.doc_title(i, sid, fallback, cx), &body) {
            Ok(p) => Some(p.to_string_lossy().into_owned()),
            Err(e) => {
                eprintln!("[zandor] simpan {file} gagal: {e}");
                None
            }
        }
    }

    /// Simpan otomatis rencana giliran terakhir sebagai `plan.md` (sekali per pesan) dan kembalikan jalurnya.
    fn ensure_plan_doc(&mut self, i: &I18n, sid: &str, last_id: &str, cx: &mut Context<Self>) -> Option<String> {
        if let Some((id, path)) = self.plan_docs.get(sid) {
            if id == last_id {
                return Some(path.clone()).filter(|p| !p.is_empty());
            }
        }
        // Kosong/gagal tetap dicatat agar tidak dicoba ulang di setiap render.
        let path = self.save_turn_doc(i, sid, crate::core::work_mode::PLAN_FILE, "workmode.planDocTitle", cx).unwrap_or_default();
        self.plan_docs.insert(sid.to_string(), (last_id.to_string(), path.clone()));
        Some(path).filter(|p| !p.is_empty())
    }

    /// Kartu tindak lanjut setelah giliran Plan selesai. Kartu mengikuti mode yang menghasilkan giliran
    /// terakhir (bukan tab yang sedang dipilih), dan disembunyikan bila pengguna sudah memilih Build.
    pub(super) fn work_mode_followup(&mut self, t: &Theme, i: &I18n, sid: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        use crate::core::work_mode::{doc_path, PLAN_FILE, PRD_FILE};
        let chat = self.chat.read(cx);
        if chat.work_mode(Some(sid)) == WorkMode::Build {
            return None;
        }
        let mode = chat.turn_mode(sid);
        if mode == WorkMode::Build {
            return None;
        }
        let st = chat.sessions.get(sid)?;
        if st.busy() || st.error.is_some() {
            return None;
        }
        let last = st.visible().last()?;
        if last.info.role != crate::core::types::Role::Assistant || last.info.completed.is_none() {
            return None;
        }
        let last_id = last.info.id.clone();
        // Masih wawancara (belum ada rencana jadi): jangan tampilkan "Rencana siap".
        if mode == WorkMode::Plan && !crate::core::work_mode::looks_like_plan(&crate::core::work_mode::last_turn_text(&st.visible().collect::<Vec<_>>())) {
            return None;
        }
        let plan = (mode == WorkMode::Plan).then(|| self.ensure_plan_doc(i, sid, &last_id, cx)).flatten();
        let prd = Some(doc_path(sid, PRD_FILE)).filter(|p| mode == WorkMode::Plan && p.exists()).map(|p| p.to_string_lossy().into_owned());
        let (title, desc) = (i.t("workmode.followPlan"), i.t(if plan.is_some() { "workmode.followPlanDescSaved" } else { "workmode.followPlanDesc" }));
        let doc_btn = |id: &'static str, file: &'static str, tip: String, path: String| {
            button(id)
                .size(ControlSize::Sm)
                .variant(ButtonVariant::Outline)
                .leading_icon("file_text")
                .label(file)
                .tooltip_text(tip)
                .on_click(move |_, _, cx| crate::shell::agent_control::open_documents(vec![path.clone()], cx))
        };
        let prd_btn = prd.map(|p| doc_btn("wm-prd-doc", PRD_FILE, i.t("workmode.prdDoc"), p));
        let plan_btn = plan.map(|p| doc_btn("wm-plan-doc", PLAN_FILE, i.t("workmode.planDoc"), p));
        let go = |id: &'static str, label: String, ic: &'static str, solid: bool, next: WorkMode, prompt: Option<&'static str>| {
            let sid = sid.to_string();
            button(id)
                .size(ControlSize::Sm)
                .variant(if solid { ButtonVariant::Solid } else { ButtonVariant::Outline })
                .leading_icon(ic)
                .label(label)
                .on_click(cx.listener(move |me, _, _, cx| {
                    let sid = sid.clone();
                    me.chat.update(cx, |c, cx| {
                        c.set_work_mode(Some(&sid), next, cx);
                        if let Some(p) = prompt {
                            c.send_with(&sid, p.to_string(), Vec::new(), cx);
                        }
                    });
                }))
        };
        // prd.md hanya ada pada sesi lama (dari mode Grill me yang sudah dilebur ke Plan).
        let actions = div().flex().gap(t.space(2)).children(prd_btn).children(plan_btn).child(go("wm-run", i.t("workmode.runPlan"), "play", true, WorkMode::Build, Some(RUN_PLAN_PROMPT)));
        Some(
            crate::ui::surface(t, crate::ui::SurfaceKind::Composer)
                .rounded_b_none().border_b_0()
                .flex()
                .items_center()
                .gap(t.space(3))
                .px(t.space(3))
                .py(t.space(2))
                .child(icon(mode.icon()).size(IconSize::Sm).color(t.colors.fg_muted))
                .child(div().flex().flex_col().flex_1().min_w_0().child(div().text_color(t.colors.fg).child(title)).child(div().small(t).text_color(t.colors.fg_muted).child(desc)))
                .child(actions)
                .into_any_element(),
        )
    }
}
