//! Panel alat — Catatan: lihat dan sunting catatan memori yang dipakai agent untuk konteks terpilih. Tiga lingkup
//! (berkas yang sama dengan menu "Simpan ke catatan" di pesan dan halaman Memori):
//! - Sesi   → `memory/pins/<id>.md`    (disuntik sebagai `<zandor-pinned>` hanya untuk sesi ini)
//! - Project → `memory/projects/<key>.md` (`<zandor-memory>`)
//! - Global → `memory/global.md`        (`<zandor-memory>`)
//! Semuanya hanya dibaca agent bila memori aktif untuk sesi/project ini, jadi panel memperingatkan bila mati.
use super::memory_page::{read, write};
use crate::core::mem;
use crate::core::projects::ProjectStore;
use crate::i18n::I18n;
use crate::theme::Theme;
use crate::ui::{button, icon, icon_button, tabs, ButtonVariant, ControlSize, IconSize, InputChanged, TabItem, TextInput, Toasts, ToastInput, ToastTone, TypeExt};
use gpui::{div, prelude::*, Context, Entity, IntoElement, Window};

/// Naik setiap kali catatan ditulis dari luar panel (mis. menu pesan) agar panel memuat ulang.
#[derive(Default, Clone, Copy)]
pub struct NotesRevision(pub u64);
impl gpui::Global for NotesRevision {}

pub fn bump_revision(cx: &mut gpui::App) {
    let n = cx.try_global::<NotesRevision>().map(|r| r.0).unwrap_or(0);
    cx.set_global(NotesRevision(n + 1));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Session,
    Project,
    Global,
}
impl Scope {
    fn key(self) -> &'static str {
        match self {
            Scope::Session => "session",
            Scope::Project => "project",
            Scope::Global => "global",
        }
    }
}

/// Target konteks terpilih: (id sesi, path project).
#[derive(Clone, PartialEq, Default)]
struct Target {
    session: Option<String>,
    project: Option<String>,
}

pub struct NotesPanel {
    scope: Scope,
    target: Target,
    editor: Entity<TextInput>,
    base: String,
    dirty: bool,
    error: Option<String>,
}

impl NotesPanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let editor = cx.new(|cx| {
            let mut ti = TextInput::new(cx, "");
            ti.multiline = true;
            ti.wrap = true;
            ti.enter_newline = true;
            ti
        });
        cx.subscribe(&editor, |s, _, _: &InputChanged, cx| {
            s.dirty = s.editor.read(cx).text() != s.base.as_str();
            cx.notify();
        })
        .detach();
        cx.observe(&ProjectStore::global(cx), |s, _, cx| s.retarget(cx)).detach();
        if !cx.has_global::<NotesRevision>() {
            cx.set_global(NotesRevision(0));
        }
        cx.observe_global::<NotesRevision>(|s, cx| {
            if !s.dirty {
                s.load(cx);
            }
        })
        .detach();
        let mut me = Self { scope: Scope::Session, target: Target::default(), editor, base: String::new(), dirty: false, error: None };
        me.target = Self::current_target(cx);
        if me.target.session.is_none() {
            me.scope = if me.target.project.is_some() { Scope::Project } else { Scope::Global };
        }
        me.load(cx);
        me
    }

    fn current_target(cx: &gpui::App) -> Target {
        let st = ProjectStore::global(cx).read(cx);
        if let Some((_, s, p)) = st.selected() {
            return Target { session: Some(s.id), project: p.map(|p| p.path) };
        }
        let project = st.selection.key.as_ref().and_then(|k| st.projects.iter().find(|p| &p.id == k)).map(|p| p.path.clone());
        Target { session: None, project }
    }

    fn retarget(&mut self, cx: &mut Context<Self>) {
        let t = Self::current_target(cx);
        if t != self.target && !self.dirty {
            self.target = t;
            self.load(cx);
        }
    }

    /// Berkas relatif (di `memory/`) untuk lingkup aktif; `None` bila konteksnya tidak ada.
    fn rel(&self) -> Option<String> {
        match self.scope {
            Scope::Session => self.target.session.as_deref().map(mem::pin_file),
            Scope::Project => self.target.project.as_deref().map(|p| mem::project_file(&mem::project_key(p))),
            Scope::Global => Some(mem::FILE_GLOBAL.to_string()),
        }
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let text = self.rel().map(|r| read(&r)).unwrap_or_default();
        self.base = text.clone();
        self.editor.update(cx, |e, cx| e.set_text(text, cx));
        self.dirty = false;
        self.error = None;
        cx.notify();
    }

    fn set_scope(&mut self, scope: Scope, cx: &mut Context<Self>) {
        if self.scope == scope {
            return;
        }
        if self.dirty {
            self.save(cx);
            if self.dirty {
                return;
            }
        }
        self.scope = scope;
        self.load(cx);
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(rel) = self.rel() else { return };
        let text = self.editor.read(cx).text().to_string();
        let found = mem::scan_secrets(&text);
        let i = cx.global::<I18n>().clone();
        if !found.is_empty() {
            self.error = Some(i.tp("mem.notes.secret", &[("kinds", &found.join(", "))]));
            cx.notify();
            return;
        }
        match write(&rel, &text) {
            Ok(()) => {
                self.base = text;
                self.dirty = false;
                self.error = None;
                Toasts::show(ToastInput { tone: ToastTone::Success, ..ToastInput::new(i.t("mem.notes.saved")) }, cx);
            }
            Err(e) => self.error = Some(e),
        }
        cx.notify();
    }

    /// Memori aktif untuk konteks terpilih? (Sesi → project → bawaan, sama dengan yang dibaca agent.)
    fn memory_on(&self) -> bool {
        let s = mem::parse_settings(&read(mem::FILE_SETTINGS));
        let key = self.target.project.as_deref().map(mem::project_key);
        mem::memory_enabled(&s, key.as_deref(), self.target.session.as_deref())
    }
}

impl Render for NotesPanel {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let me = cx.entity().downgrade();
        let items: Vec<TabItem> = [(Scope::Session, "pin"), (Scope::Project, "folder"), (Scope::Global, "globe")]
            .into_iter()
            .map(|(s, ic)| TabItem {
                value: s.key().into(),
                label: i.t(&format!("notes.tab.{}", s.key())).into(),
                icon: Some(ic),
                disabled: match s {
                    Scope::Session => self.target.session.is_none(),
                    Scope::Project => self.target.project.is_none(),
                    Scope::Global => false,
                },
            })
            .collect();
        let bar = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(3))
            .py(t.space(2))
            .border_b_1()
            .border_color(t.colors.border_soft)
            .child(
                div().flex_1().min_w_0().child(tabs("notes-scope", items, self.scope.key()).compact(true).on_change(move |v, _, cx| {
                    let sc = match v.as_ref() {
                        "session" => Scope::Session,
                        "project" => Scope::Project,
                        _ => Scope::Global,
                    };
                    me.update(cx, |s, cx| s.set_scope(sc, cx)).ok();
                })),
            )
            .child(icon_button("notes-reload", "refresh", i.t("notes.reload")).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click(cx.listener(|s, _, _, cx| s.load(cx))));

        let Some(_) = self.rel() else {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(bar)
                .child(super::widgets::tool_notice(&t, "bookmark", i.t(if self.scope == Scope::Session { "notes.noSession" } else { "notes.noProject" })))
                .into_any_element();
        };

        let hint_key = format!("notes.hint.{}", self.scope.key());
        let mut col = div().flex().flex_col().flex_1().min_h_0().gap(t.space(2)).p(t.space(3));
        col = col.child(div().small(&t).text_color(t.colors.fg_muted).child(i.t(&hint_key)));
        if !self.memory_on() {
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .px(t.space(2))
                    .py(t.space(1))
                    .rounded(t.rem(crate::theme::rem::RADIUS_MD))
                    .bg(t.colors.hover)
                    .small(&t)
                    .child(icon("triangle_alert").size(IconSize::Sm).color(t.colors.warning))
                    .child(div().flex_1().min_w_0().text_color(t.colors.fg_muted).child(i.t("notes.memoryOff"))),
            );
        }
        let empty = self.editor.read(cx).text().is_empty();
        col = col.child(
            div()
                .id("notes-editor")
                .relative()
                .flex_1()
                .min_h(t.rem(10.))
                .overflow_y_scroll()
                .px(t.space(2))
                .py(t.space(2))
                .rounded(t.rem(crate::theme::rem::RADIUS_MD))
                .bg(t.colors.surface)
                .border_1()
                .border_color(if self.error.is_some() { t.colors.danger } else { t.colors.border_soft })
                .code(&t)
                .child(self.editor.clone())
                .when(empty, |d| d.child(div().absolute().top(t.space(2)).left(t.space(2)).text_color(t.colors.fg_subtle).child(i.t("notes.empty")))),
        );
        if let Some(e) = self.error.clone() {
            col = col.child(div().small(&t).text_color(t.colors.danger).child(e));
        }
        let chars = self.editor.read(cx).text().chars().count();
        col = col.child(
            div()
                .flex()
                .items_center()
                .gap(t.space(2))
                .child(div().flex_1().small(&t).text_color(t.colors.fg_muted).child(if self.dirty { i.t("mem.notes.unsaved") } else { i.tp("mem.notes.count", &[("n", &chars.to_string())]) }))
                .child(button("notes-revert").size(ControlSize::Sm).variant(ButtonVariant::Ghost).disabled(!self.dirty).label(i.t("notes.revert")).on_click(cx.listener(|s, _, _, cx| s.load(cx))))
                .child(button("notes-save").size(ControlSize::Sm).variant(ButtonVariant::Solid).disabled(!self.dirty).label(i.t("mem.notes.save")).on_click(cx.listener(|s, _, _, cx| s.save(cx)))),
        );
        div().size_full().flex().flex_col().child(bar).child(col).into_any_element()
    }
}
