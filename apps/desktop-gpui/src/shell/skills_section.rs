//! Pengaturan → Skill: tab **Terpasang** (skill Zandor + sumber luar yang dinyalakan per sumber: Claude Code, Codex,
//! Antigravity/Gemini, Cursor, `.agents`) dan tab **Katalog** (cari lalu pasang dari Anthropic atau skills.sh, dengan
//! pratinjau SKILL.md sebelum memasang). Folder milik alat lain hanya dibaca; yang dipasang masuk ke skill global Zandor.
use crate::core::mem::{self, parse_settings, serialize_settings};
use crate::core::projects::ProjectStore;
use crate::core::services::app_data_dir;
use crate::core::skill_sources::{self as src, Found, SOURCES};
use crate::core::skills_catalog::{self as cat, Item, Package};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{badge, button, icon_button, switch, tabs, BadgeTone, ButtonVariant, ControlSize, TabItem, TextInput, ToastInput, ToastTone, Toasts, TypeExt};
use gpui::{div, prelude::*, Context, Entity, FontWeight, IntoElement, SharedString, Window};
use std::path::PathBuf;

const ROW: f32 = 3.0;
const VISIBLE: usize = 6;

pub struct SkillsSection {
    tab: &'static str,
    provider: &'static str,
    query: Entity<TextInput>,
    results: Option<Result<Vec<Item>, String>>,
    searching: bool,
    /// Item yang sedang diambil pratinjaunya / dipasang.
    busy: Option<String>,
    preview: Option<Result<Package, String>>,
    confirm_delete: Option<String>,
    /// Sumber luar yang daftarnya sedang dibuka.
    open_src: Vec<&'static str>,
    scroll: gpui::UniformListScrollHandle,
    drag: crate::ui::ScrollDrag,
}

fn global_root() -> PathBuf {
    crate::memory::skills_root("global", None, &app_data_dir().join("engine")).unwrap_or_default()
}

fn enabled_sources() -> Vec<String> {
    parse_settings(&super::memory_page::read(mem::FILE_SETTINGS)).skill_sources
}

fn key(it: &Item) -> String {
    format!("{}/{}", it.source, it.skill_id)
}

impl SkillsSection {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let ph = cx.global::<I18n>().t("skills.cat.search");
        let query = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.size = ControlSize::Sm;
            ti
        });
        cx.subscribe(&query, |s, _, _: &crate::ui::InputSubmit, cx| s.search(cx)).detach();
        Self { tab: "installed", provider: "anthropic", query, results: None, searching: false, busy: None, preview: None, confirm_delete: None, open_src: vec![], scroll: Default::default(), drag: Default::default() }
    }

    fn toast(title: String, tone: ToastTone, cx: &mut Context<Self>) {
        Toasts::show(ToastInput { title: title.into(), description: None, tone, timeout_ms: None, action: None }, cx);
    }

    /// Instance engine memuat skill saat dibuat: buang agar skill baru/terhapus terbaca di giliran berikutnya.
    fn reload_engine(cx: &mut Context<Self>) {
        let st = ProjectStore::global(cx).read(cx);
        let Some(api) = st.api() else { return };
        let dirs: Vec<String> = st.projects.iter().map(|p| p.path.clone()).chain(st.chat_dir.clone()).collect();
        cx.background_spawn(async move {
            for d in dirs {
                let _ = api.dispose_instance(&d);
            }
        })
        .detach();
    }

    fn set_source(&mut self, id: &str, on: bool, cx: &mut Context<Self>) {
        let mut cur = parse_settings(&super::memory_page::read(mem::FILE_SETTINGS));
        cur.skill_sources.retain(|s| s != id);
        if on {
            cur.skill_sources.push(id.to_string());
        }
        if let Err(e) = super::memory_page::write(mem::FILE_SETTINGS, &serialize_settings(&cur)) {
            Self::toast(e, ToastTone::Danger, cx);
        }
        cx.notify();
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        let q = self.query.read(cx).text().to_string();
        let provider = self.provider;
        self.searching = true;
        self.preview = None;
        cx.notify();
        let task = cx.background_spawn(async move { cat::search(provider, &q) });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.searching = false;
                s.results = Some(r);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn open_preview(&mut self, it: Item, cx: &mut Context<Self>) {
        self.busy = Some(key(&it));
        self.preview = None;
        cx.notify();
        let task = cx.background_spawn(async move { cat::resolve(&it) });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.busy = None;
                s.preview = Some(r);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn install(&mut self, pkg: Package, cx: &mut Context<Self>) {
        self.busy = Some(key(&pkg.item));
        cx.notify();
        let root = global_root();
        let task = cx.background_spawn(async move { cat::install(&pkg, &root) });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.busy = None;
                let i = cx.global::<I18n>().clone();
                match r {
                    Ok(name) => {
                        s.preview = None;
                        Self::toast(i.tp("skills.cat.ok", &[("name", &name)]), ToastTone::Success, cx);
                        Self::reload_engine(cx);
                    }
                    Err(e) => Self::toast(e, ToastTone::Danger, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn delete(&mut self, name: &str, cx: &mut Context<Self>) {
        self.confirm_delete = None;
        match std::fs::remove_dir_all(global_root().join(name)) {
            Ok(()) => Self::reload_engine(cx),
            Err(e) => Self::toast(e.to_string(), ToastTone::Danger, cx),
        }
        cx.notify();
    }

    /// Salin skill dari sumber luar ke skill global Zandor (asli tidak disentuh).
    fn copy_to_zandor(&mut self, f: &Found, cx: &mut Context<Self>) {
        let i = cx.global::<I18n>().clone();
        let name = cat::local_name(&f.name);
        let dest = global_root().join(&name);
        let Some(from) = f.file.parent() else { return };
        let r = if dest.exists() { Err(i.tp("skills.exists", &[("name", &name)])) } else { copy_dir(from, &dest, 0).map_err(|e| e.to_string()) };
        match r {
            Ok(()) => {
                Self::toast(i.tp("skills.copied", &[("name", &name)]), ToastTone::Success, cx);
                Self::reload_engine(cx);
            }
            Err(e) => Self::toast(e, ToastTone::Danger, cx),
        }
        cx.notify();
    }
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path, depth: u32) -> std::io::Result<()> {
    if depth > 8 {
        return Ok(());
    }
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)?.filter_map(|e| e.ok()) {
        let ft = e.file_type()?;
        if ft.is_symlink() {
            continue;
        }
        let dst = to.join(e.file_name());
        if ft.is_dir() {
            copy_dir(&e.path(), &dst, depth + 1)?;
        } else {
            std::fs::copy(e.path(), dst)?;
        }
    }
    Ok(())
}

impl Render for SkillsSection {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let me = cx.entity().downgrade();
        let items = vec![
            TabItem { value: "installed".into(), label: i.t("skills.tab.installed").into(), icon: Some("bookmark"), disabled: false },
            TabItem { value: "catalog".into(), label: i.t("skills.tab.catalog").into(), icon: Some("globe"), disabled: false },
        ];
        let head = div().child(tabs("skills-tabs", items, self.tab).on_change(move |v, _, cx| {
            me.update(cx, |s, cx| {
                s.tab = if v.as_ref() == "catalog" { "catalog" } else { "installed" };
                if s.tab == "catalog" && s.results.is_none() && !s.searching {
                    s.search(cx);
                }
                cx.notify();
            })
            .ok();
        }));
        let body = if self.tab == "catalog" { self.render_catalog(&t, &i, cx).into_any_element() } else { self.render_installed(&t, &i, cx).into_any_element() };
        div().flex().flex_col().gap(t.space(3)).child(head).child(body)
    }
}

impl SkillsSection {
    fn render_installed(&mut self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> impl IntoElement {
        let on = enabled_sources();
        let home = src::home_dir();
        let mut col = div().flex().flex_col().gap(t.space(3));

        // Skill Zandor (global)
        let zandor = crate::memory::list_skills(&global_root(), "global");
        // v2: daftar di dalam SATU kartu bergaris pemisah (judul di luar), ikon per skill, aksi muncul saat hover.
        let mut zrows: Vec<gpui::AnyElement> = vec![];
        if zandor.is_empty() {
            zrows.push(div().px(t.space(4)).py(t.space(3)).small(t).text_color(t.colors.fg_muted).child(i.t("mem.skills.empty")).into_any_element());
        }
        for s in zandor {
            let md = std::fs::read_to_string(&s.path).unwrap_or_default();
            let desc = src::frontmatter(&md).1.unwrap_or_default();
            let name = s.name.clone();
            let confirming = self.confirm_delete.as_deref() == Some(name.as_str());
            let n2 = name.clone();
            let action = if confirming {
                button(SharedString::from(format!("sk-delc-{name}")))
                    .label(i.t("skills.confirmDelete"))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Danger)
                    .on_click(cx.listener(move |s, _, _, cx| s.delete(&n2, cx)))
                    .into_any_element()
            } else {
                icon_button(SharedString::from(format!("sk-del-{name}")), "close", i.t("mem.skills.deleteTip"))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.confirm_delete = Some(n2.clone());
                        cx.notify();
                    }))
                    .into_any_element()
            };
            zrows.push(skill_row(t, &name, &desc, None, action, confirming).into_any_element());
        }
        col = col.child(crate::ui::settings_group(t, i.t("skills.zandor"), None, zrows));

        // Sumber luar: satu kartu, satu baris per sumber.
        let mut srows: Vec<gpui::AnyElement> = vec![];
        for sdef in SOURCES {
            let active = on.iter().any(|x| x == sdef.id);
            let found = src::scan(sdef, &home, None);
            let id = sdef.id;
            let tip: Vec<String> = sdef.home.iter().map(|r| format!("~/{r}")).chain(sdef.project.iter().map(|r| format!("<project>/{r}"))).collect();
            let expanded = self.open_src.contains(&id);
            let none = found.is_empty();
            let mut block = div().flex().flex_col().gap(t.space(1)).px(t.space(3)).py(t.space(2)).child(
                div()
                    .flex()
                    .items_center()
                    .min_h(t.rem(rem::CONTROL_LG))
                    .gap(t.space(2))
                    .child(
                        div()
                            .id(SharedString::from(format!("sk-src-{id}")))
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap(t.space(2))
                            .px(t.space(1))
                            .cursor_pointer()
                            .tooltip(crate::ui::tooltip::text_tooltip(tip.join("\n").into()))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if let Some(ix) = s.open_src.iter().position(|x| *x == id) {
                                    s.open_src.remove(ix);
                                } else {
                                    s.open_src.push(id);
                                }
                                cx.notify();
                            }))
                            .child(crate::ui::icon(if expanded { "chevron_down" } else { "chevron_right" }).size(crate::ui::IconSize::Sm).color(t.colors.fg_muted))
                            .child(div().flex_1().min_w_0().child(div().truncate().child(sdef.name)))
                            .child(div().small(t).text_color(t.colors.fg_muted).child(i.tp("skills.count", &[("n", &found.len().to_string())]))),
                    )
                    // Sumber tanpa skill: tidak ada gunanya dinyalakan (kecuali sudah menyala).
                    .child(switch(SharedString::from(format!("sk-sw-{id}")), "", active).disabled(none && !active).on_change({
                        let me = cx.entity().downgrade();
                        move |v, _, cx| {
                            me.update(cx, |s, cx| s.set_source(id, v, cx)).ok();
                        }
                    })),
            );
            if expanded && found.is_empty() {
                block = block.child(div().px(t.space(2)).small(t).text_color(t.colors.fg_muted).child(i.t("mem.skills.empty")));
            }
            if expanded {
                for f in found {
                    let f2 = f.clone();
                    let act = icon_button(SharedString::from(format!("sk-copy-{id}-{}", f.name)), "copy", i.t("skills.copyTip"))
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .on_click(cx.listener(move |s, _, _, cx| s.copy_to_zandor(&f2, cx)))
                        .into_any_element();
                    block = block.child(skill_row(t, &f.name, &f.description, None, act, false));
                }
            }
            srows.push(block.into_any_element());
        }
        col.child(crate::ui::settings_group(t, i.t("skills.sources"), Some(i.t("skills.sourcesDesc").into()), srows))
    }

    fn render_catalog(&mut self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity().downgrade();
        let prov = vec![
            TabItem { value: "anthropic".into(), label: "Anthropic".into(), icon: Some("sparkles"), disabled: false },
            TabItem { value: "skillssh".into(), label: "skills.sh".into(), icon: Some("globe"), disabled: false },
        ];
        let mut col = div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(tabs("skills-prov", prov, self.provider).on_change(move |v, _, cx| {
                me.update(cx, |s, cx| {
                    s.provider = if v.as_ref() == "skillssh" { "skillssh" } else { "anthropic" };
                    s.results = None;
                    s.preview = None;
                    s.search(cx);
                })
                .ok();
            }))
            .child(div().small(t).text_color(t.colors.fg_muted).child(i.t(if self.provider == "anthropic" { "skills.cat.anthropicDesc" } else { "skills.cat.skillsshDesc" })))
            .child(
                div().flex().gap(t.space(2)).child(div().flex_1().child(self.query.clone())).child(
                    button("sk-search")
                        .label(i.t("ap.editor2.searchBtn"))
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Solid)
                        .match_input()
                        .disabled(self.searching)
                        .on_click(cx.listener(|s, _, _, cx| s.search(cx))),
                ),
            );
        if self.searching {
            col = col.child(div().small(t).text_color(t.colors.fg_muted).child(i.t("skills.cat.loading")));
        }
        match &self.results {
            None => {}
            Some(Err(e)) => col = col.child(div().small(t).text_color(t.colors.danger).child(e.clone())),
            Some(Ok(v)) if v.is_empty() => col = col.child(div().small(t).text_color(t.colors.fg_muted).child(i.t("ap.editor2.noResults"))),
            Some(Ok(v)) => {
                let items = std::rc::Rc::new(v.clone());
                let row = t.rem(ROW + rem::SPACE[1]);
                col = col.child(crate::ui::capped_list(
                    "sk-results",
                    items.len(),
                    row,
                    VISIBLE,
                    &self.scroll,
                    &self.drag,
                    cx.processor(move |this: &mut Self, range: std::ops::Range<usize>, _w, cx| {
                        let t = cx.global::<Theme>().clone();
                        let i = cx.global::<I18n>().clone();
                        range.map(|ix| div().pb(t.space(1)).child(this.result_row(&t, &i, &items[ix], cx))).collect::<Vec<_>>()
                    }),
                ));
            }
        }
        match &self.preview {
            None => {}
            Some(Err(e)) => col = col.child(div().small(t).text_color(t.colors.danger).child(e.clone())),
            Some(Ok(p)) => col = col.child(self.preview_card(t, i, p.clone(), cx)),
        }
        col
    }

    fn result_row(&self, t: &Theme, i: &I18n, it: &Item, cx: &mut Context<Self>) -> impl IntoElement {
        let k = key(it);
        let installed = global_root().join(cat::local_name(&it.skill_id)).join("SKILL.md").is_file();
        let it2 = it.clone();
        let meta = match it.installs {
            Some(n) => format!("{} · {}", it.source, i.tp("skills.cat.installs", &[("n", &n.to_string())])),
            None => it.source.clone(),
        };
        div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .h(t.rem(ROW))
            .px(t.space(2))
            .rounded(t.rem(rem::RADIUS_MD))
            .hover(|d| d.bg(t.colors.hover))
            .child(div().flex_1().min_w_0().child(div().truncate().child(it.skill_id.clone())).child(div().truncate().small(t).text_color(t.colors.fg_subtle).child(meta)))
            .when(installed, |d| d.child(badge(i.t("skills.cat.installed")).tone(BadgeTone::Success)))
            .child(
                button(SharedString::from(format!("sk-view-{k}")))
                    .label(i.t("skills.cat.view"))
                    .size(ControlSize::Sm)
                    .disabled(self.busy.is_some())
                    .on_click(cx.listener(move |s, _, _, cx| s.open_preview(it2.clone(), cx))),
            )
    }

    fn preview_card(&self, t: &Theme, i: &I18n, p: Package, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.busy.as_deref() == Some(key(&p.item).as_str());
        let installed = global_root().join(cat::local_name(&p.item.skill_id)).exists();
        let p2 = p.clone();
        div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .p(t.space(3))
            .rounded(t.rem(rem::RADIUS_LG))
            .border_1()
            .border_color(t.colors.border_soft)
            .bg(t.colors.raised)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().flex_1().min_w_0().font_weight(FontWeight::MEDIUM).truncate().child(p.item.skill_id.clone()))
                    .child(badge(i.tp("skills.cat.files", &[("n", &p.files.len().to_string())])).tone(BadgeTone::Outline))
                    .when(p.has_scripts, |d| d.child(badge(i.t("skills.cat.scripts")).tone(BadgeTone::Warning))),
            )
            .child(div().small(t).text_color(t.colors.fg_muted).child(p.description.clone()))
            .when(p.has_scripts, |d| d.child(div().small(t).text_color(t.colors.fg_muted).child(i.t("skills.cat.scriptsWarn"))))
            .child(
                div()
                    .id("sk-preview-md")
                    .max_h(t.rem(16.))
                    .overflow_y_scroll()
                    .p(t.space(2))
                    .rounded(t.rem(rem::RADIUS_MD))
                    .bg(t.colors.surface)
                    .code(t)
                    .child(p.skill_md.clone()),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(t.space(2))
                    .child(button("sk-cancel").label(i.t("skills.cat.close")).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click(cx.listener(|s, _, _, cx| {
                        s.preview = None;
                        cx.notify();
                    })))
                    .child(
                        button("sk-install")
                            .label(i.t(if installed { "skills.cat.installed" } else { "ap.editor2.install" }))
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Solid)
                            .disabled(busy || installed)
                            .on_click(cx.listener(move |s, _, _, cx| s.install(p2.clone(), cx))),
                    ),
            )
    }
}

/// Baris daftar skill (v2 ListRow): ikon, nama, deskripsi satu baris, aksi hanya tampak saat hover (kecuali `pinned`).
fn skill_row(t: &Theme, name: &str, desc: &str, extra: Option<gpui::AnyElement>, action: gpui::AnyElement, pinned: bool) -> impl IntoElement {
    div()
        .group("skrow")
        .flex()
        .items_center()
        .gap(t.space(3))
        .px(t.space(4))
        .py(t.space(2))
        .min_h(t.rem(3.25))
        .hover(|d| d.bg(t.colors.hover))
        .child(crate::ui::icon("file_text").size(crate::ui::IconSize::Md).color(t.colors.fg_muted))
        .child(div().flex_1().min_w_0().child(div().truncate().child(name.to_string())).when(!desc.is_empty(), |d| d.child(div().truncate().small(t).text_color(t.colors.fg_muted).child(desc.to_string()))))
        .children(extra)
        .child(div().when(!pinned, |d| d.opacity(0.).group_hover("skrow", |s| s.opacity(1.))).child(action))
}
