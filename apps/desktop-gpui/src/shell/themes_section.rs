//! Tab "Tema" di Tampilan — port ThemesTab + ThemeEditor (AppearancePage.tsx): kartu preset/kustom dengan swatch,
//! pakai, ekspor, impor (JSON), buat/ubah tema (warna per token gelap/terang, kontras WCAG), hapus.
use crate::core::appearance::{contrast_ratio, is_color, parse_color, resolved_colors, AppearanceStore, ThemeDef, COLOR_KEYS};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{badge, button, select, BadgeTone, ButtonVariant, ControlSize, TextInput, ToastInput, ToastTone, Toasts, TypeExt};
use gpui::{div, prelude::*, px, Context, Entity, FontWeight, IntoElement, SharedString, Window};

struct Editor {
    existing: Option<String>,
    name: Entity<TextInput>,
    from: String,
    dark: Vec<Entity<TextInput>>,
    light: Vec<Entity<TextInput>>,
    errors: Vec<String>,
    picker: Entity<crate::ui::color_picker::ColorPicker>,
    picker_target: Option<(bool, usize)>,
}

pub struct ThemesSection {
    store: Entity<AppearanceStore>,
    editor: Option<Editor>,
    import_errors: Vec<String>,
    confirm_reset: bool,
    mp_query: Entity<TextInput>,
    mp_results: Option<Result<Vec<crate::openvsx::OvsxItem>, String>>,
    mp_searching: bool,
    mp_busy: Option<String>,
    mp_scroll: gpui::ScrollHandle,
    mp_drag: crate::ui::ScrollDrag,
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for ch in s.to_lowercase().chars() {
        let c = match ch {
            'à'..='å' => 'a',
            'è'..='ë' => 'e',
            'ì'..='ï' => 'i',
            'ò'..='ö' => 'o',
            'ù'..='ü' => 'u',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').chars().take(40).collect::<String>().trim_end_matches('-').to_string()
}

impl ThemesSection {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let store = AppearanceStore::global(cx);
        cx.observe(&store, |_, _, cx| cx.notify()).detach();
        let ph = cx.global::<I18n>().t("ap.market.search");
        let mp_query = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.size = ControlSize::Sm;
            ti
        });
        cx.subscribe(&mp_query, |s, _, _: &crate::ui::InputSubmit, cx| s.mp_search(cx)).detach();
        Self { store, editor: None, import_errors: vec![], confirm_reset: false, mp_query, mp_results: None, mp_searching: false, mp_busy: None, mp_scroll: gpui::ScrollHandle::new(), mp_drag: Default::default() }
    }

    fn mp_search(&mut self, cx: &mut Context<Self>) {
        let q = self.mp_query.read(cx).text().to_string();
        self.mp_searching = true;
        cx.notify();
        let task = cx.background_spawn(async move { crate::openvsx::search_themes(&q) });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.mp_searching = false;
                s.mp_results = Some(r);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Unduh paket .vsix dari Open VSX, konversi setiap tema VS Code di dalamnya menjadi tema aplikasi kustom.
    fn mp_install(&mut self, item: crate::openvsx::OvsxItem, cx: &mut Context<Self>) {
        self.mp_busy = Some(item.download.clone());
        self.import_errors.clear();
        cx.notify();
        let url = item.download.clone();
        let task = cx.background_spawn(async move { crate::openvsx::download_vsix(&url) });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.mp_busy = None;
                let i = cx.global::<I18n>().clone();
                let bytes = match r {
                    Ok(b) => b,
                    Err(e) => {
                        s.import_errors = vec![e];
                        cx.notify();
                        return;
                    }
                };
                let src = format!("openvsx:{}.{}@{}", item.namespace, item.name, item.version);
                let (themes, mut errs) = crate::core::editor_theme::themes_from_vsix(&bytes, &src);
                let mut last = None;
                for et in &themes {
                    let Some(th) = crate::core::appearance::theme_from_editor(et) else { continue };
                    let (id, name) = (th.id.clone(), th.name.clone());
                    match s.store.update(cx, |st, cx| st.save_custom(th, cx)) {
                        Ok(()) => {
                            Toasts::show(ToastInput { title: i.tp("ap.market.ok", &[("name", &name)]).into(), description: None, tone: ToastTone::Success, timeout_ms: None, action: None }, cx);
                            last = Some(id);
                        }
                        Err(e) => errs.extend(e),
                    }
                }
                match last {
                    Some(id) => s.store.update(cx, |st, cx| st.set_preset(&id, cx)),
                    None if errs.is_empty() => errs.push(i.t("ap.market.none")),
                    None => {}
                }
                s.import_errors = errs;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn open_editor(&mut self, existing: Option<ThemeDef>, cx: &mut Context<Self>) {
        let ph = cx.global::<I18n>().t("ap.editor.default");
        let mk = |cx: &mut Context<Self>, v: String, ph: &str| {
            let e = cx.new(|cx| {
                let mut ti = TextInput::new(cx, ph.to_string());
                ti.size = ControlSize::Sm;
                ti.set_text(v, cx);
                ti
            });
            cx.observe(&e, |_, _, cx| cx.notify()).detach();
            let is_col = !ph.is_empty(); // kolom nama memakai placeholder kosong
            cx.subscribe(&e, move |_, ent, ev: &crate::ui::InputChanged, cx| {
                if !is_col {
                    return;
                }
                let v = ev.0.trim().to_string();
                ent.update(cx, |ti, cx| {
                    ti.invalid = !v.is_empty() && !is_color(&v);
                    cx.notify();
                });
            })
            .detach();
            e
        };
        let name = mk(cx, existing.as_ref().map(|t| t.name.clone()).unwrap_or_default(), "");
        let col = |cx: &mut Context<Self>, dark: bool| -> Vec<Entity<TextInput>> {
            COLOR_KEYS
                .iter()
                .map(|k| mk(cx, existing.as_ref().and_then(|t| t.get(dark, k)).unwrap_or("").to_string(), &ph))
                .collect()
        };
        let (dark, light) = (col(cx, true), col(cx, false));
        let picker = cx.new(|cx| crate::ui::color_picker::ColorPicker::new("#111111", cx));
        cx.subscribe(&picker, |this, _, ev: &crate::ui::color_picker::ColorPicked, cx| {
            let Some(ed) = this.editor.as_ref() else { return };
            let Some((is_dark, idx)) = ed.picker_target else { return };
            let list = if is_dark { &ed.dark } else { &ed.light };
            if let Some(ent) = list.get(idx) {
                let hex = ev.0.clone();
                ent.update(cx, |ti, cx| {
                    ti.invalid = false;
                    ti.set_text(hex, cx);
                });
                cx.notify();
            }
        })
        .detach();
        self.editor = Some(Editor { existing: existing.map(|t| t.id), name, from: String::new(), dark, light, errors: vec![], picker, picker_target: None });
        cx.notify();
    }

    fn toggle_token_picker(&mut self, is_dark: bool, idx: usize, cur: &str, cx: &mut Context<Self>) {
        let Some(ed) = self.editor.as_mut() else { return };
        if ed.picker_target == Some((is_dark, idx)) {
            ed.picker_target = None;
        } else {
            let seed = if parse_color(cur.trim()).is_some() {
                cur.trim()
            } else if is_dark {
                "#111111"
            } else {
                "#ffffff"
            };
            ed.picker.update(cx, |p, cx| p.set_hex(seed, cx));
            ed.picker_target = Some((is_dark, idx));
        }
        cx.notify();
    }

    fn copy_from(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(src) = self.store.read(cx).find(id) else { return };
        let Some(ed) = self.editor.as_mut() else { return };
        ed.from = id.to_string();
        let (dark, light) = (ed.dark.clone(), ed.light.clone());
        for (n, k) in COLOR_KEYS.iter().enumerate() {
            let (d, l) = (src.get(true, k).unwrap_or("").to_string(), src.get(false, k).unwrap_or("").to_string());
            dark[n].update(cx, |ti, cx| ti.set_text(d, cx));
            light[n].update(cx, |ti, cx| ti.set_text(l, cx));
        }
        cx.notify();
    }

    fn save_editor(&mut self, cx: &mut Context<Self>) {
        let Some(ed) = self.editor.as_ref() else { return };
        let name = ed.name.read(cx).text().to_string();
        let id = ed.existing.clone().unwrap_or_else(|| slug(&name));
        let read = |v: &Vec<Entity<TextInput>>| -> Vec<(String, String)> {
            COLOR_KEYS
                .iter()
                .zip(v)
                .filter_map(|(k, e)| {
                    let s = e.read(cx).text().trim().to_string();
                    (!s.is_empty()).then(|| (k.to_string(), s))
                })
                .collect()
        };
        let theme = ThemeDef { id: id.clone(), name, dark: Some(read(&ed.dark)), light: Some(read(&ed.light)), builtin: false };
        match self.store.update(cx, |s, cx| s.save_custom(theme, cx)) {
            Ok(()) => {
                self.store.update(cx, |s, cx| s.set_preset(&id, cx));
                self.editor = None;
            }
            Err(e) => {
                if let Some(ed) = self.editor.as_mut() {
                    ed.errors = e;
                }
            }
        }
        cx.notify();
    }

    fn import(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(p) = paths.into_iter().next() else { return };
            this.update(cx, |s, cx| {
                s.import_errors.clear();
                let i = cx.global::<I18n>().clone();
                if std::fs::metadata(&p).map(|m| m.len() > 100_000).unwrap_or(false) {
                    s.import_errors = vec![i.t("ap.import.tooBig")];
                } else {
                    let text = std::fs::read_to_string(&p).unwrap_or_default();
                    match s.store.update(cx, |st, cx| st.import_theme(&text, cx)) {
                        Ok(id) => {
                            Toasts::show(ToastInput { title: i.tp("ap.import.ok", &[("id", &id)]).into(), description: None, tone: ToastTone::Success, timeout_ms: None, action: None }, cx);
                        }
                        Err(e) => s.import_errors = e,
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn export(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(text) = self.store.read(cx).export_theme(&id) else { return };
        let dir = dirs_home();
        let rx = cx.prompt_for_new_path(&dir, Some(&format!("zandor-tema-{id}.json")));
        cx.spawn(async move |_, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                if let Err(e) = std::fs::write(&path, text) {
                    let msg = e.to_string();
                    cx.update(|cx| Toasts::show(ToastInput { title: msg.into(), description: None, tone: ToastTone::Danger, timeout_ms: None, action: None }, cx));
                }
            }
        })
        .detach();
    }
}

fn dirs_home() -> std::path::PathBuf {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(Into::into).unwrap_or_else(|| ".".into())
}

impl Render for ThemesSection {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let dark = t.dark;
        let store = self.store.read(cx);
        let (active, themes) = (store.preset.clone(), store.themes());

        let actions = div()
            .flex()
            .gap(t.space(2))
            .child(button("ap-import").label(i.t("ap.import")).on_click(cx.listener(|s, _, _, cx| s.import(cx))))
            .child(button("ap-new").label(i.t("ap.new")).on_click(cx.listener(|s, _, _, cx| s.open_editor(None, cx))))
            .child(div().flex_1())
            .child(button("ap-reset").label(i.t("ap.reset")).variant(ButtonVariant::Danger).on_click(cx.listener(|s, _, _, cx| {
                s.confirm_reset = true;
                cx.notify();
            })));
        // konfirmasi reset (useConfirm di TS): dialog modal
        let confirm = self.confirm_reset.then(|| {
            crate::ui::dialog(i.t("ap.resetTitle"))
                .description(i.t("ap.resetBody"))
                .on_dismiss(cx.listener(|s, _, _, cx| {
                    s.confirm_reset = false;
                    cx.notify();
                }))
                .footer(
                    div()
                        .flex()
                        .justify_end()
                        .gap(t.space(2))
                        .child(button("ap-reset-no").label(i.t("ui.cancel")).variant(ButtonVariant::Ghost).on_click(cx.listener(|s, _, _, cx| {
                            s.confirm_reset = false;
                            cx.notify();
                        })))
                        .child(button("ap-reset-ok").label(i.t("ap.reset")).variant(ButtonVariant::Danger).on_click(cx.listener(|s, _, _, cx| {
                            s.confirm_reset = false;
                            s.store.update(cx, |st, cx| st.reset_all(cx));
                        }))),
                )
        });

        let mut grid = div().grid().grid_cols(2).gap(t.space(3)).w_full();
        let card_pad = rem::SPACE[2];
        let preview_r = t.inner_radius(rem::RADIUS_LG, card_pad);
        let pane_r = t.inner_radius(rem::inner_radius_rem(rem::RADIUS_LG, card_pad), 0.25);
        for th in &themes {
            let on = th.id == active;
            let tc = resolved_colors(th, dark);
            let id_card = th.id.clone();
            let preview = div()
                .id(SharedString::from(format!("ap-card-{}", th.id)))
                .flex()
                .gap(t.rem(0.25))
                .h(t.rem(4.75))
                .p(t.rem(0.25))
                .rounded(preview_r)
                .border_1()
                .border_color(tc.border_soft)
                .bg(tc.frame)
                .cursor_pointer()
                .on_click(cx.listener(move |s, _, _, cx| s.store.update(cx, |st, cx| st.set_preset(&id_card, cx))))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .w(t.rem(3.25))
                        .h_full()
                        .p(t.rem(0.25))
                        .rounded(pane_r)
                        .border_1()
                        .border_color(tc.border_soft)
                        .bg(tc.surface)
                        .child(div().h(px(4.)).w(t.rem(1.6)).rounded_full().bg(tc.fg_muted).opacity(0.65))
                        .child(div().h(px(6.)).w_full().rounded(px(2.)).bg(tc.active))
                        .child(div().h(px(4.)).w(t.rem(2.0)).rounded_full().bg(tc.fg_subtle).opacity(0.5)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .justify_between()
                        .flex_1()
                        .h_full()
                        .p(t.rem(0.25))
                        .rounded(pane_r)
                        .border_1()
                        .border_color(tc.border_soft)
                        .bg(tc.bg)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .self_end()
                                        .h(px(7.))
                                        .w(t.rem(3.5))
                                        .rounded(px(3.))
                                        .bg(tc.bubble),
                                )
                                .child(div().h(px(4.)).w(t.rem(5.0)).rounded_full().bg(tc.fg).opacity(0.8))
                                .child(div().h(px(4.)).w(t.rem(3.6)).rounded_full().bg(tc.fg_muted).opacity(0.5)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .h(t.rem(1.0))
                                .px(px(4.))
                                .rounded(t.rem(rem::RADIUS_XS))
                                .border_1()
                                .border_color(tc.border)
                                .bg(tc.composer)
                                .child(div().h(px(3.)).w(t.rem(3.2)).rounded_full().bg(tc.fg_subtle).opacity(0.6))
                                .child(div().size(px(7.)).rounded_full().bg(tc.accent)),
                        ),
                );
            let (id1, id2, id3, id4) = (th.id.clone(), th.id.clone(), th.clone(), th.id.clone());
            let mut btns = div()
                .flex()
                .flex_wrap()
                .gap(t.space(1))
                .when(!on, |d| {
                    d.child(
                        button(SharedString::from(format!("ap-use-{}", th.id)))
                            .label(i.t("ap.use"))
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Solid)
                            .on_click(cx.listener(move |s, _, _, cx| s.store.update(cx, |st, cx| st.set_preset(&id1, cx)))),
                    )
                })
                .child(
                    button(SharedString::from(format!("ap-exp-{}", th.id)))
                        .label(i.t("ap.export"))
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .on_click(cx.listener(move |s, _, _, cx| s.export(id2.clone(), cx))),
                );
            if !th.builtin {
                btns = btns
                    .child(
                        button(SharedString::from(format!("ap-edit-{}", th.id)))
                            .label(i.t("ap.edit"))
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_click(cx.listener(move |s, _, _, cx| s.open_editor(Some(id3.clone()), cx))),
                    )
                    .child(
                        button(SharedString::from(format!("ap-del-{}", th.id)))
                            .label(i.t("ap.delete"))
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Danger)
                            .on_click(cx.listener(move |s, _, _, cx| s.store.update(cx, |st, cx| st.remove_custom(&id4, cx)))),
                    );
            }
            grid = grid.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .w_full()
                    .min_w_0()
                    .p(t.space(2))
                    .rounded(t.rem(rem::RADIUS_LG))
                    .border_1()
                    .border_color(t.colors.border_soft)
                    .bg(if on { t.colors.hover } else { t.colors.raised })
                    .child(preview)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(1))
                            .px(t.space(1))
                            .child(div().flex_1().truncate().font_weight(FontWeight::MEDIUM).child(th.name.clone()))
                            .when(on, |d| d.child(badge(i.t("ap.active")).tone(BadgeTone::Success)))
                            .when(!th.builtin, |d| d.child(badge(i.t("ap.custom")).tone(BadgeTone::Outline))),
                    )
                    .child(div().px(t.space(1)).child(btns)),
            );
        }

        let errors = |errs: &[String]| {
            div().flex().flex_col().small(&t).text_color(t.colors.danger).children(errs.iter().map(|e| div().child(format!("• {e}"))))
        };

        let editor = self.editor.as_ref().map(|ed| {
            let column = |title: String, is_dark: bool, inputs: &Vec<Entity<TextInput>>, cx: &Context<Self>| {
                let vals: Vec<String> = inputs.iter().map(|e| e.read(cx).text().trim().to_string()).collect();
                let mut col = div().flex().flex_col().gap(t.space(1)).flex_1().min_w(t.rem(16.)).child(div().font_weight(FontWeight::SEMIBOLD).child(title));
                for (n, k) in COLOR_KEYS.iter().enumerate() {
                    let v = &vals[n];
                    let swc = parse_color(v).unwrap_or(gpui::transparent_black());
                    let is_open = ed.picker_target == Some((is_dark, n));
                    let cur_v = v.clone();
                    let me = cx.entity().downgrade();
                    col = col
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(t.space(2))
                                .child(div().w(t.rem(7.)).flex_none().small(&t).code(&t).child(k.to_string()))
                                .child(
                                    div()
                                        .id(SharedString::from(format!("th-sw-{}-{n}", if is_dark { "d" } else { "l" })))
                                        .size(t.rem(1.25))
                                        .flex_none()
                                        .rounded(px(4.))
                                        .border_1()
                                        .border_color(t.colors.border)
                                        .bg(swc)
                                        .cursor_pointer()
                                        .on_click(move |_, _, cx| {
                                            me.update(cx, |s, cx| s.toggle_token_picker(is_dark, n, &cur_v, cx)).ok();
                                        }),
                                )
                                .child(div().flex_1().child(inputs[n].clone())),
                        )
                        .when(is_open, |d| d.child(div().py(t.space(1)).child(ed.picker.clone())));
                }
                let get = |k: &str| COLOR_KEYS.iter().position(|x| *x == k).map(|p| vals[p].clone()).unwrap_or_default();
                if let Some(r) = contrast_ratio(&get("fg"), &get("bg")) {
                    let low = r < 4.5;
                    col = col.child(
                        div()
                            .small(&t)
                            .text_color(if low { t.colors.warning } else { t.colors.fg_muted })
                            .child(format!("{} {}", i.tp("ap.editor.contrast", &[("ratio", &format!("{r:.2}"))]), if low { i.t("ap.editor.contrastLow") } else { String::new() })),
                    );
                }
                col
            };
            let from_sel = ed.existing.is_none().then(|| {
                let me = cx.entity().downgrade();
                let items = themes.iter().map(|th| (SharedString::from(th.id.clone()), SharedString::from(th.name.clone()))).collect();
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .child(div().font_weight(FontWeight::MEDIUM).child(i.t("ap.editor.from")))
                    .child(select("ap-from", items, ed.from.clone()).on_change(move |v, _, cx| {
                        me.update(cx, |s, cx| s.copy_from(&v, cx)).ok();
                    }))
            });
            div()
                .flex()
                .flex_col()
                .gap(t.space(3))
                .p(t.space(4))
                .rounded(t.rem(rem::RADIUS_LG))
                .border_1()
                .border_color(t.colors.border)
                .bg(t.colors.surface)
                .child(div().font_weight(FontWeight::SEMIBOLD).child(i.t("ap.editor.title")))
                .child(div().flex().flex_col().gap(t.space(1)).child(div().font_weight(FontWeight::MEDIUM).child(i.t("ap.editor.name"))).child(ed.name.clone()))
                .children(from_sel)
                .child(div().flex().flex_wrap().gap(t.space(4)).child(column(i.t("ap.editor.dark"), true, &ed.dark, cx)).child(column(i.t("ap.editor.light"), false, &ed.light, cx)))
                .when(!ed.errors.is_empty(), |d| d.child(errors(&ed.errors)))
                .child(
                    div()
                        .flex()
                        .gap(t.space(2))
                        .child(button("ap-ed-save").label(i.t("ap.editor.save")).variant(ButtonVariant::Solid).on_click(cx.listener(|s, _, _, cx| s.save_editor(cx))))
                        .child(button("ap-ed-cancel").label(i.t("ap.editor.cancel")).variant(ButtonVariant::Ghost).on_click(cx.listener(|s, _, _, cx| {
                            s.editor = None;
                            cx.notify();
                        }))),
                )
        });

        div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("ap.themes.intro")))
            .child(actions)
            .children(confirm)
            .child(self.render_market(&t, &i, cx))
            .when(!self.import_errors.is_empty(), |d| d.child(errors(&self.import_errors)))
            .child(grid)
            .children(editor)
    }
}

/// Tinggi satu baris hasil marketplace (rem) dan jumlah baris yang terlihat sebelum menggulir.
const MP_ROW: f32 = 3.0;
const MP_VISIBLE: f32 = 5.;

impl ThemesSection {
    /// Marketplace: cari tema VS Code di Open VSX lalu pasang sebagai tema aplikasi.
    fn render_market(&self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .p(t.space(3))
            .rounded(t.rem(rem::RADIUS_LG))
            .border_1()
            .border_color(t.colors.border_soft)
            .bg(t.colors.raised)
            .child(div().font_weight(FontWeight::MEDIUM).child(i.t("ap.market.title")))
            .child(div().small(t).text_color(t.colors.fg_muted).child(format!("{} {}", i.t("ap.market.desc"), i.t("ap.editor2.license"))))
            .child(
                div()
                    .flex()
                    .gap(t.space(2))
                    .child(div().flex_1().child(self.mp_query.clone()))
                    .child(
                        button("mp-search")
                            .label(i.t("ap.editor2.searchBtn"))
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Solid)
                            .match_input()
                            .disabled(self.mp_searching)
                            .on_click(cx.listener(|s, _, _, cx| s.mp_search(cx))),
                    ),
            );
        match &self.mp_results {
            None => {}
            Some(Err(e)) => col = col.child(div().small(t).text_color(t.colors.danger).child(e.clone())),
            Some(Ok(items)) if items.is_empty() => col = col.child(div().small(t).text_color(t.colors.fg_muted).child(i.t("ap.editor2.noResults"))),
            Some(Ok(items)) => {
                let mut list = div().flex().flex_col().gap(t.space(1)).pr(t.space(3));
                for it in items.clone() {
                    let busy = self.mp_busy.as_deref() == Some(it.download.as_str());
                    let it2 = it.clone();
                    list = list.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(t.space(2))
                            .h(t.rem(MP_ROW))
                            .px(t.space(2))
                            .rounded(t.rem(rem::RADIUS_MD))
                            .hover(|d| d.bg(t.colors.hover))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(div().truncate().child(it.display_name.clone()))
                                    .child(div().truncate().small(t).text_color(t.colors.fg_subtle).child(format!("{}.{} · {}", it.namespace, it.name, i.tp("ap.editor2.downloads", &[("n", &it.downloads.to_string())])))),
                            )
                            .child(
                                button(SharedString::from(format!("mp-{}", it.download)))
                                    .label(i.t("ap.editor2.install"))
                                    .size(ControlSize::Sm)
                                    .disabled(busy || self.mp_busy.is_some())
                                    .on_click(cx.listener(move |s, _, _, cx| s.mp_install(it2.clone(), cx))),
                            ),
                    );
                }
                // maks 5 hasil terlihat; sisanya digulir (scrollbar tipis bawaan)
                let max_h = t.rem(MP_ROW * MP_VISIBLE + rem::SPACE[1] * (MP_VISIBLE - 1.));
                col = col.child(
                    div()
                        .relative()
                        .max_h(max_h)
                        .child(div().id("mp-results").max_h(max_h).overflow_y_scroll().track_scroll(&self.mp_scroll).child(list))
                        .child(crate::ui::vscrollbar(&self.mp_scroll, &self.mp_drag)),
                );
            }
        }
        col
    }
}

