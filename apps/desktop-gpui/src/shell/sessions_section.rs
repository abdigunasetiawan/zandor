//! Pengaturan → Sesi dan folder: kelola sesi chat dan folder project dalam jumlah banyak — cari, pilih satu-satu
//! (Shift+klik untuk rentang) atau semua, lalu arsipkan, pulihkan, atau hapus sekaligus. Daftar virtual
//! (`uniform_list`): hanya baris yang terlihat yang dirender, jadi tetap ringan dengan ribuan sesi.
use crate::core::archive::ArchiveStore;
use crate::core::projects::{session_title, ProjectStore, CHAT_KEY};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{button, checkbox, icon_button, search_box, tabs, ButtonVariant, ControlSize, InputChanged, TabItem, TextInput, ToastInput, Toasts, TypeExt};
use gpui::{div, prelude::*, AnyElement, Context, Entity, IntoElement, SharedString, Window};
use std::collections::HashSet;
use std::rc::Rc;

/// Satu baris daftar: sesi (`key` = kelompok project/Chat) atau folder project.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    /// Kunci unik pilihan: `s:<id sesi>` atau `p:<id project>`.
    sel: String,
    id: String,
    key: String,
    title: String,
    sub: String,
    updated: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Sessions,
    Folders,
}

pub struct SessionsSection {
    kind: Kind,
    archived_view: bool,
    query: Entity<TextInput>,
    selected: HashSet<String>,
    /// Jangkar Shift+klik (kunci pilihan baris terakhir yang diklik).
    anchor: Option<String>,
    hovered: Option<String>,
    confirm: Option<Vec<Row>>,
    requested: bool,
    scroll: gpui::UniformListScrollHandle,
    /// Baris tampil + jumlah (aktif, arsip). Dibangun ulang hanya saat data/cari/tab/tampilan berubah,
    /// bukan saat hover atau centang — penting untuk ribuan sesi.
    cache: Option<(Rc<Vec<Row>>, usize, usize)>,
}

fn when(ms: f64) -> String {
    chrono::DateTime::from_timestamp_millis(ms as i64).map(|d| d.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default()
}

/// Saring + urutkan (terbaru dulu) baris sesuai tampilan; murni agar mudah diuji.
fn visible(rows: Vec<Row>, archived: &HashSet<String>, archived_view: bool, q: &str) -> Vec<Row> {
    let q = q.trim().to_lowercase();
    let mut out: Vec<Row> = rows
        .into_iter()
        .filter(|r| archived.contains(&r.id) == archived_view)
        .filter(|r| q.is_empty() || r.title.to_lowercase().contains(&q) || r.sub.to_lowercase().contains(&q))
        .collect();
    out.sort_by(|a, b| b.updated.partial_cmp(&a.updated).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// Pilihan rentang Shift+klik: semua baris di antara `anchor` dan `target` (inklusif) menurut urutan tampil.
fn range(rows: &[Row], anchor: &str, target: &str) -> Vec<String> {
    let (Some(a), Some(b)) = (rows.iter().position(|r| r.sel == anchor), rows.iter().position(|r| r.sel == target)) else { return vec![target.to_string()] };
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    rows[lo..=hi].iter().map(|r| r.sel.clone()).collect()
}

impl SessionsSection {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let ph = cx.global::<I18n>().t("sess.search");
        let query = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.bare = true;
            ti
        });
        cx.subscribe(&query, |s, _, _: &InputChanged, cx| s.invalidate(cx)).detach();
        cx.observe(&ProjectStore::global(cx), |s, _, cx| s.invalidate(cx)).detach();
        if let Some(a) = ArchiveStore::global(cx) {
            cx.observe(&a, |s, _, cx| s.invalidate(cx)).detach();
        }
        Self { kind: Kind::Sessions, archived_view: false, query, selected: HashSet::new(), anchor: None, hovered: None, confirm: None, requested: false, scroll: gpui::UniformListScrollHandle::new(), cache: None }
    }

    fn invalidate(&mut self, cx: &mut Context<Self>) {
        self.cache = None;
        cx.notify();
    }

    fn view_rows(&mut self, cx: &gpui::App) -> (Rc<Vec<Row>>, usize, usize) {
        if let Some(c) = &self.cache {
            return c.clone();
        }
        let q = self.query.read(cx).text().to_string();
        let archived = self.archived_set(cx);
        let all = self.rows(cx);
        let n_active = all.iter().filter(|r| !archived.contains(&r.id)).count();
        let n_archived = all.len() - n_active;
        let c = (Rc::new(visible(all, &archived, self.archived_view, &q)), n_active, n_archived);
        self.cache = Some(c.clone());
        c
    }

    fn rows(&self, cx: &gpui::App) -> Vec<Row> {
        let st = ProjectStore::global(cx).read(cx);
        let i = cx.global::<I18n>();
        let names: std::collections::HashMap<&str, &str> = st.projects.iter().map(|p| (p.id.as_str(), p.name.as_str())).collect();
        match self.kind {
            Kind::Sessions => st
                .sessions
                .iter()
                .flat_map(|(key, g)| g.items.iter().filter(|s| s.parent_id.is_none()).map(move |s| (key, s)))
                .map(|(key, s)| {
                    let group = if key == CHAT_KEY { i.t("sess.chat") } else { names.get(key.as_str()).map(|n| n.to_string()).unwrap_or_else(|| key.clone()) };
                    Row {
                        sel: format!("s:{}", s.id),
                        id: s.id.clone(),
                        key: key.clone(),
                        title: session_title(s).map(str::to_string).unwrap_or_else(|| i.t("sess.untitled")),
                        sub: format!("{group} · {}", when(s.updated)),
                        updated: s.updated,
                    }
                })
                .collect(),
            Kind::Folders => st
                .projects
                .iter()
                .map(|p| {
                    let n = st.sessions.get(&p.id).map_or(0, |g| g.items.len());
                    let last = st.sessions.get(&p.id).and_then(|g| g.items.iter().map(|s| s.updated).reduce(f64::max)).unwrap_or(p.added_at);
                    Row { sel: format!("p:{}", p.id), id: p.id.clone(), key: p.id.clone(), title: p.name.clone(), sub: format!("{} · {}", p.path, i.tp("sess.count", &[("n", &n.to_string())])), updated: last }
                })
                .collect(),
        }
    }

    fn archived_set(&self, cx: &gpui::App) -> HashSet<String> {
        let Some(a) = ArchiveStore::global(cx) else { return HashSet::new() };
        let d = &a.read(cx).data;
        match self.kind {
            Kind::Sessions => d.sessions.clone(),
            Kind::Folders => d.projects.clone(),
        }
    }

    /// Muat daftar sesi semua kelompok sekali saat halaman pertama dibuka (project terlipat di sidebar belum dimuat).
    fn ensure_loaded(&mut self, cx: &mut Context<Self>) {
        if self.requested {
            return;
        }
        self.requested = true;
        let store = ProjectStore::global(cx);
        let st = store.read(cx);
        let missing: Vec<String> = std::iter::once(CHAT_KEY.to_string()).chain(st.projects.iter().map(|p| p.id.clone())).filter(|k| !st.sessions.contains_key(k)).collect();
        if !missing.is_empty() {
            cx.defer(move |cx| {
                store.update(cx, |s, cx| {
                    for k in &missing {
                        s.refresh(k, cx);
                    }
                })
            });
        }
    }

    fn set_kind(&mut self, kind: Kind, cx: &mut Context<Self>) {
        if self.kind != kind {
            self.kind = kind;
            self.selected.clear();
            self.anchor = None;
            self.invalidate(cx);
        }
    }

    fn click_row(&mut self, rows: &[Row], sel: &str, shift: bool, cx: &mut Context<Self>) {
        match (&self.anchor, shift) {
            (Some(a), true) => {
                let r = range(rows, a, sel);
                self.selected.extend(r);
            }
            _ => {
                if !self.selected.remove(sel) {
                    self.selected.insert(sel.to_string());
                }
                self.anchor = Some(sel.to_string());
            }
        }
        cx.notify();
    }

    /// Arsipkan / pulihkan baris (`on` = arsipkan).
    fn archive(&mut self, rows: Vec<Row>, on: bool, cx: &mut Context<Self>) {
        let Some(a) = ArchiveStore::global(cx) else { return };
        let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
        let kind = self.kind;
        a.update(cx, |a, cx| match kind {
            Kind::Sessions => a.set_sessions(&ids, on, cx),
            Kind::Folders => a.set_projects(&ids, on, cx),
        });
        // Sesi yang sedang terbuka ikut diarsipkan: tutup tab-nya agar tidak tetap tampil.
        if on && kind == Kind::Sessions {
            ProjectStore::global(cx).update(cx, |s, cx| {
                for id in &ids {
                    s.close_tab(id, cx);
                }
            });
        }
        for r in &rows {
            self.selected.remove(&r.sel);
        }
        let i = cx.global::<I18n>();
        let key = match (kind, on) {
            (Kind::Sessions, true) => "sess.toast.archivedSessions",
            (Kind::Sessions, false) => "sess.toast.restoredSessions",
            (Kind::Folders, true) => "sess.toast.archivedFolders",
            (Kind::Folders, false) => "sess.toast.restoredFolders",
        };
        let msg = i.tp(key, &[("n", &ids.len().to_string())]);
        Toasts::show(ToastInput { timeout_ms: Some(2600), ..ToastInput::new(msg) }, cx);
        cx.notify();
    }

    /// Hapus baris terkonfirmasi. Sesi yang sedang berjalan dilewati agar pekerjaan tidak terputus.
    fn delete(&mut self, rows: Vec<Row>, cx: &mut Context<Self>) {
        let store = ProjectStore::global(cx);
        let chat = crate::core::chat_store::ChatStore::global(cx);
        let kind = self.kind;
        let mut skipped = 0usize;
        let mut done: Vec<String> = vec![];
        store.update(cx, |s, cx| {
            for r in &rows {
                match kind {
                    Kind::Sessions => {
                        if chat.read(cx).sessions.get(&r.id).is_some_and(|c| c.busy()) {
                            skipped += 1;
                            continue;
                        }
                        s.delete_session(&r.key, &r.id, cx);
                    }
                    Kind::Folders => s.remove_project(&r.id, cx),
                }
                done.push(r.id.clone());
            }
        });
        if let Some(a) = ArchiveStore::global(cx) {
            let (ss, ps) = if kind == Kind::Sessions { (done.clone(), vec![]) } else { (vec![], done.clone()) };
            a.update(cx, |a, cx| a.forget(&ss, &ps, cx));
        }
        for r in &rows {
            self.selected.remove(&r.sel);
        }
        self.confirm = None;
        let i = cx.global::<I18n>();
        let mut msg = i.tp(if kind == Kind::Sessions { "sess.toast.deletedSessions" } else { "sess.toast.deletedFolders" }, &[("n", &done.len().to_string())]);
        if skipped > 0 {
            msg = format!("{msg} {}", i.tp("sess.toast.skippedBusy", &[("n", &skipped.to_string())]));
        }
        Toasts::show(ToastInput { timeout_ms: Some(3200), ..ToastInput::new(msg) }, cx);
        cx.notify();
    }

    fn row_el(&self, t: &Theme, i: &I18n, r: &Row, rows: &Rc<Vec<Row>>, cx: &mut Context<Self>) -> AnyElement {
        let checked = self.selected.contains(&r.sel);
        let show_actions = checked || self.hovered.as_deref() == Some(r.sel.as_str());
        let (sel1, sel2, rows1) = (r.sel.clone(), r.sel.clone(), rows.clone());
        let (one_a, one_d) = (r.clone(), r.clone());
        let archived_view = self.archived_view;
        let me = cx.entity().downgrade();
        let actions = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(t.space(1))
            .when(show_actions, |d| {
                d.child(
                    icon_button(SharedString::from(format!("sess-a-{}", r.sel)), if archived_view { "restore" } else { "archive" }, i.t(if archived_view { "sess.restore" } else { "sess.archive" }))
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            cx.stop_propagation();
                            s.archive(vec![one_a.clone()], !archived_view, cx);
                        })),
                )
                .child(
                    icon_button(SharedString::from(format!("sess-d-{}", r.sel)), "close", i.t("sess.delete"))
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            cx.stop_propagation();
                            s.confirm = Some(vec![one_d.clone()]);
                            cx.notify();
                        })),
                )
            });
        div()
            .id(SharedString::from(format!("sess-r-{}", r.sel)))
            .flex()
            .w_full()
            .items_center()
            .gap(t.space(3))
            .h(t.rem(3.25))
            .px(t.space(3))
            .rounded(t.rem(rem::RADIUS_MD))
            .cursor_pointer()
            .hover(|s| s.bg(t.colors.hover))
            .when(checked, |d| d.bg(t.colors.active))
            .on_hover(cx.listener(move |s, on: &bool, _, cx| {
                let next = if *on { Some(sel1.clone()) } else { s.hovered.clone().filter(|h| *h != sel1) };
                if next != s.hovered {
                    s.hovered = next;
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |s, e: &gpui::ClickEvent, _, cx| s.click_row(&rows1, &sel2, e.modifiers().shift, cx)))
            .child(checkbox(SharedString::from(format!("sess-c-{}", r.sel)), "", checked).on_change({
                let sel = r.sel.clone();
                move |on, _, cx| {
                    me.update(cx, |s, cx| {
                        if on {
                            s.selected.insert(sel.clone());
                        } else {
                            s.selected.remove(&sel);
                        }
                        s.anchor = Some(sel.clone());
                        cx.notify();
                    })
                    .ok();
                }
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(r.title.clone()))
                    .child(div().small(t).text_color(t.colors.fg_muted).truncate().child(r.sub.clone())),
            )
            .child(actions)
            .into_any_element()
    }
}

impl Render for SessionsSection {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ensure_loaded(cx);
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let q = self.query.read(cx).text().to_string();
        let (rows, n_active, n_archived) = self.view_rows(cx);
        // Pilihan hanya berlaku untuk baris yang sedang tampil (filter/cari/tab lain tidak ikut tersentuh).
        let picked: Vec<Row> = rows.iter().filter(|r| self.selected.contains(&r.sel)).cloned().collect();
        let n_sel = picked.len();
        let all_on = n_sel > 0 && n_sel == rows.len();
        let me = cx.entity().downgrade();

        let kind_tabs = tabs(
            "sess-kind",
            vec![
                TabItem { value: "sessions".into(), label: i.t("sess.tab.sessions").into(), icon: Some("chat"), disabled: false },
                TabItem { value: "folders".into(), label: i.t("sess.tab.folders").into(), icon: Some("folder"), disabled: false },
            ],
            if self.kind == Kind::Sessions { "sessions" } else { "folders" },
        )
        .on_change({
            let me = me.clone();
            move |v, _, cx| {
                me.update(cx, |s, cx| s.set_kind(if v.as_ref() == "folders" { Kind::Folders } else { Kind::Sessions }, cx)).ok();
            }
        });
        let view_select = tabs(
            "sess-view",
            vec![
                TabItem { value: "active".into(), label: i.tp("sess.view.active", &[("n", &n_active.to_string())]).into(), icon: Some("chat"), disabled: false },
                TabItem { value: "archived".into(), label: i.tp("sess.view.archived", &[("n", &n_archived.to_string())]).into(), icon: Some("archive"), disabled: false },
            ],
            if self.archived_view { "archived" } else { "active" },
        )
        .on_change({
            let me = me.clone();
            move |v, _, cx| {
                me.update(cx, |s, cx| {
                    s.archived_view = v.as_ref() == "archived";
                    s.selected.clear();
                    s.anchor = None;
                    s.invalidate(cx);
                })
                .ok();
            }
        });

        let all_rows = rows.clone();
        let toolbar = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .h(t.rem(rem::CONTROL_MD))
            .child(
                checkbox("sess-all", "", all_on).indeterminate(n_sel > 0 && !all_on).disabled(rows.is_empty()).on_change({
                    let me = me.clone();
                    move |on, _, cx| {
                        let ids = all_rows.iter().map(|r| r.sel.clone());
                        me.update(cx, |s, cx| {
                            if on {
                                s.selected.extend(ids);
                            } else {
                                s.selected.clear();
                            }
                            cx.notify();
                        })
                        .ok();
                    }
                }),
            )
            .child(div().flex_1().small(&t).text_color(t.colors.fg_muted).child(if n_sel > 0 {
                i.tp("sess.selected", &[("n", &n_sel.to_string())])
            } else {
                i.tp("sess.selectAll", &[("n", &rows.len().to_string())])
            }))
            .when(n_sel > 0, |d| {
                let (pa, pd) = (picked.clone(), picked.clone());
                let on = !self.archived_view;
                d.child(
                    button("sess-bulk-archive")
                        .size(ControlSize::Sm)
                        .leading_icon(if on { "archive" } else { "restore" })
                        .label(i.t(if on { "sess.archive" } else { "sess.restore" }))
                        .on_click(cx.listener(move |s, _, _, cx| s.archive(pa.clone(), on, cx))),
                )
                .child(
                    button("sess-bulk-delete").size(ControlSize::Sm).variant(ButtonVariant::Danger).leading_icon("trash").label(i.t("sess.delete")).on_click(cx.listener(move |s, _, _, cx| {
                        s.confirm = Some(pd.clone());
                        cx.notify();
                    })),
                )
            });

        let empty = rows.is_empty();
        let list_rows = rows.clone();
        let list = gpui::uniform_list(
            "sess-list",
            rows.len(),
            cx.processor(move |this: &mut Self, range: std::ops::Range<usize>, _w, cx| {
                let t = cx.global::<Theme>().clone();
                let i = cx.global::<I18n>().clone();
                range.map(|ix| this.row_el(&t, &i, &list_rows[ix], &list_rows, cx)).collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();
        let body: AnyElement = if empty {
            let (title, text) = match (self.kind, self.archived_view, q.trim().is_empty()) {
                (_, _, false) => (i.t("sess.empty.noMatch"), String::new()),
                (Kind::Sessions, false, _) => (i.t("sess.empty.sessions"), i.t("sess.empty.sessionsBody")),
                (Kind::Folders, false, _) => (i.t("sess.empty.folders"), i.t("sess.empty.foldersBody")),
                (_, true, _) => (i.t("sess.empty.archived"), i.t("sess.empty.archivedBody")),
            };
            crate::ui::empty_state(if self.archived_view { "archive" } else { "chat" }, title, text).compact(true).into_any_element()
        } else {
            list.into_any_element()
        };
        let card = crate::ui::card(&t, crate::ui::SurfaceKind::Card).h(t.rem(26.)).p(t.space(1)).child(body);

        let mut root = div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .child(div().flex().items_center().gap(t.space(2)).child(div().flex_1().min_w_0().child(kind_tabs)).child(div().flex_none().child(view_select)))
            .child(div().small(&t).text_color(t.colors.fg_muted).child(i.t(if self.kind == Kind::Sessions { "sess.intro.sessions" } else { "sess.intro.folders" })))
            .child(search_box(self.query.clone()))
            .child(toolbar)
            .child(card)
            .child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("sess.hint")));

        if let Some(rows) = self.confirm.clone() {
            let n = rows.len().to_string();
            let folders = self.kind == Kind::Folders;
            let title = i.tp(if folders { "sess.confirm.folders" } else { "sess.confirm.sessions" }, &[("n", &n)]);
            root = root.child(
                crate::ui::dialog(title)
                    .description(i.t(if folders { "sess.confirm.foldersBody" } else { "sess.confirm.sessionsBody" }))
                    .on_dismiss(cx.listener(|s, _, _, cx| {
                        s.confirm = None;
                        cx.notify();
                    }))
                    .footer(button("sess-confirm-cancel").variant(ButtonVariant::Ghost).label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| {
                        s.confirm = None;
                        cx.notify();
                    })))
                    .footer(button("sess-confirm-ok").variant(ButtonVariant::Danger).label(i.t("sess.delete")).on_click(cx.listener(move |s, _, _, cx| s.delete(rows.clone(), cx)))),
            );
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, title: &str, updated: f64) -> Row {
        Row { sel: format!("s:{id}"), id: id.into(), key: "chat".into(), title: title.into(), sub: "Chat".into(), updated }
    }

    #[test]
    fn saring_arsip_cari_dan_urut_terbaru() {
        let rows = vec![row("a", "Halo", 1.), row("b", "Laporan", 3.), row("c", "Halo lagi", 2.)];
        let archived: HashSet<String> = ["c".to_string()].into();
        let v = visible(rows.clone(), &archived, false, "");
        assert_eq!(v.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["b", "a"]);
        let v = visible(rows.clone(), &archived, true, "");
        assert_eq!(v.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["c"]);
        let v = visible(rows, &HashSet::new(), false, "HALO");
        assert_eq!(v.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["c", "a"]);
    }

    #[test]
    fn shift_klik_memilih_rentang() {
        let rows = vec![row("a", "", 3.), row("b", "", 2.), row("c", "", 1.)];
        assert_eq!(range(&rows, "s:c", "s:a"), ["s:a", "s:b", "s:c"]);
        assert_eq!(range(&rows, "s:x", "s:b"), ["s:b"]);
    }
}
