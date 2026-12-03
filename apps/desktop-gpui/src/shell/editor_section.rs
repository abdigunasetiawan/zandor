//! Tab "Editor" di Tampilan — port EditorTab (AppearancePage.tsx): pilih tema editor (otomatis, bawaan Monaco, atau
//! terpasang), impor tema VS Code (.json/.vsix), daftar tema terpasang dengan tombol hapus.
//! Pencarian Open VSX: klien bersama `openvsx.rs` (hanya https://open-vsx.org, ukuran dibatasi), unduh .vsix lalu ekstrak tema.
use crate::core::appearance::AppearanceStore;
use crate::core::editor_theme::{convert_vscode_theme, themes_from_vsix, BUILTIN_EDITOR_THEMES, MAX_THEME_BYTES};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{button, select, ButtonVariant, ControlSize, ToastInput, ToastTone, Toasts, TypeExt};
use crate::openvsx::OvsxItem;
use crate::ui::{InputSubmit, TextInput};
use gpui::{div, prelude::*, Context, Entity, IntoElement, SharedString, Window};

pub struct EditorSection {
    store: Entity<AppearanceStore>,
    errors: Vec<String>,
    query: Entity<TextInput>,
    results: Option<Result<Vec<OvsxItem>, String>>,
    searching: bool,
    busy: Option<String>,
    res_scroll: gpui::UniformListScrollHandle,
    res_drag: crate::ui::ScrollDrag,
    inst_scroll: gpui::UniformListScrollHandle,
    inst_drag: crate::ui::ScrollDrag,
}

/// Tinggi baris daftar (rem), jarak antarbaris, dan jumlah baris terlihat sebelum menggulir.
const ROW: f32 = 3.5;
const VISIBLE: usize = 5;

impl EditorSection {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let store = AppearanceStore::global(cx);
        cx.observe(&store, |_, _, cx| cx.notify()).detach();
        let ph = cx.global::<I18n>().t("ap.editor2.search");
        let query = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.size = ControlSize::Sm;
            ti
        });
        cx.subscribe(&query, |s, _, _: &InputSubmit, cx| s.search(cx)).detach();
        Self { store, errors: vec![], query, results: None, searching: false, busy: None, res_scroll: Default::default(), res_drag: Default::default(), inst_scroll: Default::default(), inst_drag: Default::default() }
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        let q = self.query.read(cx).text().to_string();
        self.searching = true;
        cx.notify();
        let task = cx.background_spawn(async move { crate::openvsx::search_themes(&q) });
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

    fn install(&mut self, item: OvsxItem, cx: &mut Context<Self>) {
        self.busy = Some(item.download.clone());
        cx.notify();
        let url = item.download.clone();
        let task = cx.background_spawn(async move { crate::openvsx::download_vsix(&url) });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.busy = None;
                match r {
                    Ok(bytes) => {
                        let src = format!("openvsx:{}.{}@{}", item.namespace, item.name, item.version);
                        let (themes, errs) = themes_from_vsix(&bytes, &src);
                        s.add(themes, errs, cx);
                    }
                    Err(e) => s.errors = vec![e],
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn add(&mut self, themes: Vec<crate::core::editor_theme::EditorTheme>, errs: Vec<String>, cx: &mut Context<Self>) {
        let i = cx.global::<I18n>().clone();
        self.errors = errs;
        let mut last = None;
        for t in themes {
            let (id, name) = (t.id.clone(), t.name.clone());
            match self.store.update(cx, |st, cx| st.install_editor_theme(t, cx)) {
                Ok(()) => {
                    Toasts::show(ToastInput { title: i.tp("ap.editor2.imported", &[("name", &name)]).into(), description: None, tone: ToastTone::Success, timeout_ms: None, action: None }, cx);
                    last = Some(id);
                }
                Err(e) => self.errors.push(e),
            }
        }
        if let Some(id) = last {
            self.store.update(cx, |st, cx| st.set_editor_theme(&id, cx));
        }
    }

    fn import(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(p) = paths.into_iter().next() else { return };
            this.update(cx, |s, cx| {
                let i = cx.global::<I18n>().clone();
                s.errors.clear();
                let vsix = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("vsix"));
                let (themes, errs) = if vsix {
                    match std::fs::read(&p) {
                        Ok(b) => themes_from_vsix(&b, "berkas"),
                        Err(e) => (vec![], vec![e.to_string()]),
                    }
                } else if std::fs::metadata(&p).map(|m| m.len() > MAX_THEME_BYTES).unwrap_or(false) {
                    (vec![], vec![i.t("ap.import.tooBig")])
                } else {
                    let text = std::fs::read_to_string(&p).unwrap_or_default();
                    let dir = p.parent().map(|d| d.to_path_buf());
                    let resolve = move |inc: &str| dir.as_ref().and_then(|d| std::fs::read_to_string(d.join(inc)).ok());
                    let (t, e) = convert_vscode_theme(&text, None, None, "berkas", &resolve);
                    (t.into_iter().collect(), e)
                };
                s.add(themes, errs, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Render for EditorSection {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let (cur, installed) = {
            let s = self.store.read(cx);
            (s.editor_theme.clone(), s.editor_themes.iter().map(|t| (t.id.clone(), t.name.clone(), t.source.clone())).collect::<Vec<_>>())
        };
        let mut items: Vec<(SharedString, SharedString)> = vec![("auto".into(), i.t("ap.editor2.auto").into())];
        if !installed.iter().any(|(id, _, _)| id == crate::core::editor_theme::DEFAULT_EDITOR_THEME) {
            items.push((crate::core::editor_theme::DEFAULT_EDITOR_THEME.into(), i.tp("ap.editor2.bundled", &[("name", &crate::core::editor_theme::bundled_theme().name)]).into()));
        }
        items.extend(BUILTIN_EDITOR_THEMES.iter().map(|b| (SharedString::from(*b), SharedString::from(i.tp("ap.editor2.builtin", &[("name", b)])))));
        items.extend(installed.iter().map(|(id, n, _)| (SharedString::from(id.clone()), SharedString::from(n.clone()))));
        let store = self.store.clone();
        let list = if installed.is_empty() {
            div().small(&t).text_color(t.colors.fg_muted).child(i.t("ap.editor2.none")).into_any_element()
        } else {
            let rows = std::rc::Rc::new(installed);
            crate::ui::capped_list(
                "ed-installed",
                rows.len(),
                t.rem(ROW + rem::SPACE[1]),
                VISIBLE,
                &self.inst_scroll,
                &self.inst_drag,
                cx.processor(move |this: &mut Self, range: std::ops::Range<usize>, _w, cx| {
                    let t = cx.global::<Theme>().clone();
                    let i = cx.global::<I18n>().clone();
                    let cur = this.store.read(cx).editor_theme.clone();
                    range
                        .map(|ix| {
                            let (id, name, src) = rows[ix].clone();
                            let st = this.store.clone();
                            div().pb(t.space(1)).child(
                                row(&t, id == cur)
                                    .child(div().flex_1().min_w_0().child(div().truncate().child(name)).child(div().truncate().small(&t).text_color(t.colors.fg_subtle).child(src)))
                                    .child(
                                        button(SharedString::from(format!("ed-rm-{id}")))
                                            .label(i.t("ap.editor2.remove"))
                                            .size(ControlSize::Sm)
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move |_, _, cx| st.update(cx, |s, cx| s.remove_editor_theme(&id, cx))),
                                    ),
                            )
                        })
                        .collect::<Vec<_>>()
                }),
            )
            .into_any_element()
        };
        // v2: seragam dengan Pengaturan lain — tiga grup berjudul H3 di luar, isi di dalam kartu.
        let pad = |el: gpui::AnyElement| div().p(t.space(3)).child(el).into_any_element();
        let theme_rows = vec![
            crate::ui::settings_row(&t, i.t("ap.editor2.select"), None, select("ed-theme", items, cur).on_change(move |v, _, cx| store.update(cx, |s, cx| s.set_editor_theme(&v, cx))), None),
            crate::ui::settings_row(&t, i.t("ap.editor2.importFile"), None, button("ed-import").label(i.t("ap.editor2.importFile")).leading_icon("upload").variant(ButtonVariant::Outline).on_click(cx.listener(|s, _, _, cx| s.import(cx))), None),
        ];
        let mut search_col = div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .child(
                div()
                    .flex()
                    .gap(t.space(2))
                    .child(div().flex_1().child(self.query.clone()))
                    .child(button("ovsx-search").label(i.t("ap.editor2.searchBtn")).variant(ButtonVariant::Solid).match_input().disabled(self.searching).on_click(cx.listener(|s, _, _, cx| s.search(cx)))),
            );
        if let Some(r) = self.render_results(&t, &i, cx) {
            search_col = search_col.child(r);
        }
        div()
            .flex()
            .flex_col()
            .child(crate::ui::settings_group(&t, i.t("ap.editor2.title"), Some(i.t("ap.editor2.intro").into()), theme_rows))
            .children(self.errors.iter().map(|e| div().mb(t.space(4)).small(&t).text_color(t.colors.danger).child(e.clone())))
            .child(crate::ui::settings_group(&t, i.t("ap.editor2.installed"), None, vec![pad(list)]))
            .child(crate::ui::settings_group(&t, i.t("ap.editor2.search"), Some(i.t("ap.editor2.license").into()), vec![pad(search_col.into_any_element())]))
    }
}

impl EditorSection {
    fn render_results(&self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let r = self.results.as_ref()?;
        let items = match r {
            Err(e) => return Some(div().small(t).text_color(t.colors.danger).child(e.clone()).into_any_element()),
            Ok(v) => v.clone(),
        };
        if items.is_empty() {
            return Some(div().small(t).text_color(t.colors.fg_muted).child(i.t("ap.editor2.noResults")).into_any_element());
        }
        // tervirtualisasi: hanya baris terlihat yang dirender; maks 5 terlihat, sisanya digulir
        let items = std::rc::Rc::new(items);
        let list = crate::ui::capped_list(
            "ovsx-results",
            items.len(),
            t.rem(ROW + rem::SPACE[1]),
            VISIBLE,
            &self.res_scroll,
            &self.res_drag,
            cx.processor(move |this: &mut Self, range: std::ops::Range<usize>, _w, cx| {
                let t = cx.global::<Theme>().clone();
                let i = cx.global::<I18n>().clone();
                range.map(|ix| div().pb(t.space(1)).child(this.result_row(&t, &i, &items[ix], cx))).collect::<Vec<_>>()
            }),
        );
        Some(list.into_any_element())
    }

    fn result_row(&self, t: &Theme, i: &I18n, it: &OvsxItem, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.busy.as_deref() == Some(it.download.as_str());
        let it2 = it.clone();
        row(t, false)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(it.display_name.clone()))
                    .child(div().truncate().small(t).text_color(t.colors.fg_subtle).child(format!("{}.{}@{} · {}", it.namespace, it.name, it.version, i.tp("ap.editor2.downloads", &[("n", &it.downloads.to_string())])))),
            )
            .child(
                button(SharedString::from(format!("ovsx-{}", it.download)))
                    .label(i.t("ap.editor2.install"))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .disabled(busy || self.busy.is_some())
                    .on_click(cx.listener(move |s, _, _, cx| s.install(it2.clone(), cx))),
            )
    }
}

/// Baris daftar bertinggi tetap (wajib untuk `uniform_list`); hover di seluruh baris.
fn row(t: &Theme, active: bool) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(t.space(2))
        .h(t.rem(ROW))
        .px(t.space(3))
        .rounded(t.rem(rem::RADIUS_MD))
        .bg(if active { t.colors.active } else { gpui::transparent_black() })
        .hover(|d| d.bg(t.colors.hover))
}
