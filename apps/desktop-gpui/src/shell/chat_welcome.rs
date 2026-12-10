//! Halaman sesi baru Panel 2 — port DraftChat + Greeting + SessionScope + saran prompt (ChatPanel.tsx): sapaan menurut
//! bagian hari, pil lingkup [Chat/project ▾ · meta redup / cabang git ▾], composer di tengah, chip saran di bawahnya.
use super::ChatPanel;
use crate::core::projects::CHAT_KEY;
use crate::core::suggestions::{suggest_prompts, SuggestionContext};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{chip, entry, icon, ChipTone, IconSize, TypeExt};
use gpui::{div, prelude::*, AnyElement, App, Context, Focusable, SharedString};

/// Konteks halaman sambutan per folder project: saran + status git (dibaca di thread latar).
#[derive(Clone, Debug, Default)]
pub struct WelcomeCtx {
    pub ctx: SuggestionContext,
    pub is_repo: bool,
    pub branch: Option<String>,
    pub detached: bool,
    pub branches: Vec<(String, bool)>,
    /// Folder induk (monorepo/multi-repo) yang bukan repo git sendiri: sub-repo di dalamnya (nama folder, cabang).
    pub sub_repos: Vec<(String, Option<String>)>,
    /// Semua repo yang bisa diganti branch-nya: repo akar (bila ada) lalu sub-repo, masing-masing dengan branch lokalnya.
    pub repos: Vec<RepoBranches>,
}

#[derive(Clone, Debug, Default)]
pub struct RepoBranches {
    pub name: String,
    pub path: String,
    pub root: bool,
    pub branches: Vec<(String, bool)>,
}

/// Branch bawaan repo (label "Bawaan").
pub fn is_default_branch(name: &str) -> bool {
    matches!(name, "main" | "master")
}

/// Urutan branch: bawaan, aktif, lalu abjad.
pub fn sort_branches(v: &mut [(String, bool)]) {
    v.sort_by(|a, b| (!is_default_branch(&a.0), !a.1, a.0.to_lowercase()).cmp(&(!is_default_branch(&b.0), !b.1, b.0.to_lowercase())));
}

/// Kelompokkan branch satu repo menurut awalan (`fitur/x` → `fitur`); branch tanpa awalan masuk grup kosong.
pub fn branch_prefix_groups(v: &[(String, bool)]) -> Vec<(String, Vec<(String, bool)>)> {
    let mut out: Vec<(String, Vec<(String, bool)>)> = Vec::new();
    for b in v {
        let p = b.0.split_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
        match out.iter_mut().find(|(k, _)| *k == p) {
            Some((_, l)) => l.push(b.clone()),
            None => out.push((p, vec![b.clone()])),
        }
    }
    out.sort_by(|a, b| (!a.0.is_empty(), a.0.to_lowercase()).cmp(&(!b.0.is_empty(), b.0.to_lowercase())));
    out
}

#[cfg(test)]
mod branch_tests {
    use super::*;
    #[test]
    fn urut_dan_grup() {
        let mut v = vec![("zeta".into(), false), ("fitur/b".into(), true), ("main".into(), false), ("fitur/a".into(), false)];
        sort_branches(&mut v);
        assert_eq!(v[0].0, "main");
        assert_eq!(v[1].0, "fitur/b");
        let g = branch_prefix_groups(&v);
        assert_eq!(g[0].0, "");
        assert_eq!(g[1].0, "fitur");
        assert_eq!(g[1].1.len(), 2);
    }
}

/// Port dayPart (use-os-user.ts).
pub fn day_part(hour: u32) -> &'static str {
    match hour {
        4..=10 => "morning",
        11..=14 => "afternoon",
        15..=18 => "evening",
        _ => "night",
    }
}

/// Grup sapaan untuk jam dan hari ini: bagian hari (dini hari 0–3 terpisah dari malam), hari khusus, lalu umum.
pub fn greet_groups(hour: u32, weekday: chrono::Weekday) -> Vec<&'static str> {
    use chrono::Weekday::*;
    let part = if hour <= 3 { "latenight" } else { day_part(hour) };
    let mut g = vec![part, part];
    match weekday {
        Mon => g.push("mon"),
        Fri => g.push("fri"),
        Sat | Sun => g.push("weekend"),
        _ => {}
    }
    g.push("any");
    g
}

/// Pilih satu variasi `greet.v.<grup>.<n>` ("judul|sub judul"). Grup bagian hari didaftar dua kali agar sapaan yang
/// sesuai jam lebih sering muncul. `seed` tetap selama halaman sesi baru yang sama terbuka.
pub fn pick_greeting(i: &I18n, hour: u32, weekday: chrono::Weekday, seed: u64) -> (String, String) {
    pick_greeting_mood(i, hour, weekday, &[], seed)
}

/// Suasana dari data limit provider nyata (tanpa dugaan): limit habis, menipis, baru reset/penuh, atau paket langganan.
/// Grup penting didaftar berulang agar lebih sering terpilih daripada sapaan jam/umum.
pub fn quota_moods(windows: &[(Option<f64>, Option<i64>)], has_plan: bool, now_ms: i64) -> Vec<&'static str> {
    let mut m = Vec::new();
    let live = |r: &Option<i64>| r.is_none_or(|t| t > now_ms);
    if windows.iter().any(|(rem, rs)| rem.is_some_and(|p| p <= 0.5) && live(rs)) {
        m.extend(["quota_out"; 6]);
    } else if windows.iter().any(|(rem, rs)| rem.is_some_and(|p| p < 20.) && live(rs)) {
        m.extend(["quota_low"; 4]);
    }
    if !windows.is_empty() && windows.iter().all(|(rem, _)| rem.is_some_and(|p| p >= 99.)) {
        m.extend(["quota_fresh"; 3]);
    }
    if has_plan {
        m.push("paid");
    }
    m
}

fn pick_greeting_mood(i: &I18n, hour: u32, weekday: chrono::Weekday, moods: &[&'static str], seed: u64) -> (String, String) {
    let mut keys: Vec<String> = Vec::new();
    let mut groups = greet_groups(hour, weekday);
    groups.extend_from_slice(moods);
    for g in groups {
        let mut n = 0;
        while !i.t_or(&format!("greet.v.{g}.{n}"), "").is_empty() {
            keys.push(format!("greet.v.{g}.{n}"));
            n += 1;
        }
    }
    let raw = keys.get((seed % keys.len().max(1) as u64) as usize).map(|k| i.t(k)).unwrap_or_default();
    match raw.split_once('|') {
        Some((a, b)) => (a.to_string(), b.to_string()),
        None => (i.t(&format!("chat.greet.{}", day_part(hour))), i.t("chat.greet.sub")),
    }
}

/// Kumpulkan suasana dari `QuotaStore` (provider yang sudah dicek). Mengembalikan juga nama paket untuk `{plan}`.
fn current_moods(cx: &App) -> (Vec<&'static str>, String) {
    use crate::core::quota::{QuotaStatus, QuotaStore};
    let Some(store) = QuotaStore::try_global(cx) else { return (Vec::new(), String::new()) };
    let mut windows = Vec::new();
    let mut plan = String::new();
    for e in store.read(cx).entries().values() {
        if e.status != QuotaStatus::Available {
            continue;
        }
        if let Some(snap) = &e.snapshot {
            windows.extend(snap.windows.iter().map(|w| (w.remaining_percent, w.resets_at_ms)));
            if plan.is_empty() {
                plan = snap.plan.clone().filter(|p| !p.trim().is_empty()).unwrap_or_default();
            }
        }
    }
    (quota_moods(&windows, !plan.is_empty(), crate::core::quota::now_ms()), plan)
}

/// Sapaan: variasi acak sesuai jam/hari + nama profil. Diberi jarak bawah agar tidak menutupi maskot di atas composer.
pub(super) fn greeting(t: &Theme, i: &I18n, engine_ready: bool, seed: u64, cx: &App) -> AnyElement {
    use chrono::{Datelike, Timelike};
    let now = chrono::Local::now();
    let name = crate::core::profile::Profile::global(cx).read(cx).display_name();
    let name = if name.trim().is_empty() { String::new() } else { format!(", {name}") };
    let (moods, plan) = current_moods(cx);
    let (title, sub) = pick_greeting_mood(i, now.hour(), now.weekday(), &moods, seed);
    let title = title.replace("{name}", &name).replace("{plan}", &plan);
    let sub = sub.replace("{plan}", &plan);
    div()
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .gap(t.space(2))
        .pb(t.rem(super::chat_backdrop::MASCOT_PEEK_REM + 1.5))
        .child(div().typo(t, crate::theme::H1).child(title))
        .child(div().text_size(t.rem(1.0625)).text_color(t.colors.fg_muted).child(if engine_ready { sub } else { i.t("chat.engineDown") }))
        .into_any_element()
}

#[cfg(test)]
mod greet_tests {
    use super::*;
    #[test]
    fn grup_sesuai_jam_dan_hari() {
        assert_eq!(greet_groups(2, chrono::Weekday::Tue), vec!["latenight", "latenight", "any"]);
        assert_eq!(greet_groups(8, chrono::Weekday::Mon), vec!["morning", "morning", "mon", "any"]);
        assert_eq!(greet_groups(21, chrono::Weekday::Sat), vec!["night", "night", "weekend", "any"]);
    }
    #[test]
    fn suasana_dari_limit() {
        assert_eq!(quota_moods(&[(Some(0.), Some(i64::MAX))], false, 0)[0], "quota_out");
        assert!(quota_moods(&[(Some(0.), Some(10))], false, 100).is_empty(), "sudah lewat reset");
        assert_eq!(quota_moods(&[(Some(10.), None)], false, 0)[0], "quota_low");
        assert_eq!(quota_moods(&[(Some(100.), None)], true, 0), vec!["quota_fresh", "quota_fresh", "quota_fresh", "paid"]);
        assert!(quota_moods(&[], false, 0).is_empty());
        for loc in [crate::i18n::Locale::Id, crate::i18n::Locale::En] {
            let i = I18n::new(loc);
            for g in ["quota_out", "quota_low", "quota_fresh", "paid"] {
                assert!(i.t_or(&format!("greet.v.{g}.0"), "").contains('|'), "{g}");
            }
        }
    }
    #[test]
    fn variasi_lengkap_di_kedua_bahasa() {
        for loc in [crate::i18n::Locale::Id, crate::i18n::Locale::En] {
            let i = I18n::new(loc);
            for g in ["morning", "afternoon", "evening", "night", "latenight", "mon", "fri", "weekend", "any"] {
                let v = i.t_or(&format!("greet.v.{g}.0"), "");
                assert!(v.contains('|'), "{g}: {v}");
            }
            for seed in 0..200 {
                let (a, b) = pick_greeting(&i, (seed % 24) as u32, chrono::Weekday::Fri, seed);
                assert!(!a.is_empty() && !b.is_empty() && !a.contains('|'));
            }
        }
    }
}

fn load_ctx(root: &str) -> WelcomeCtx {
    let path = std::path::Path::new(root);
    let root_files = std::fs::read_dir(path).ok().map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect::<Vec<_>>());
    let st = crate::git::status(path).ok();
    let is_repo = st.as_ref().is_some_and(|s| s.is_repo);
    let changed: Vec<String> = st.as_ref().map(|s| s.files.iter().map(|f| f.path.clone()).collect()).unwrap_or_default();
    let staged = st.as_ref().map(|s| s.files.iter().filter(|f| f.index != ' ' && f.index != '?').count()).unwrap_or(0);
    let branches = if is_repo { crate::git::branches(path).unwrap_or_default().into_iter().map(|b| (b.name, b.current)).collect() } else { vec![] };
    // Monorepo/multi-repo: repo git di anak folder (dibatasi agar tetap cepat).
    let found: Vec<String> = crate::git::find_repos(path).into_iter().take(40).collect();
    let mut repos: Vec<RepoBranches> = Vec::new();
    if is_repo {
        let mut b = branches.clone();
        sort_branches(&mut b);
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| root.to_string());
        repos.push(RepoBranches { name, path: root.to_string(), root: true, branches: b });
    }
    for r in &found {
        let p = std::path::Path::new(r);
        let mut b: Vec<(String, bool)> = crate::git::branches(p).unwrap_or_default().into_iter().map(|b| (b.name, b.current)).collect();
        sort_branches(&mut b);
        let name = p.strip_prefix(path).ok().map(|x| x.to_string_lossy().replace('\\', "/")).filter(|s| !s.is_empty()).unwrap_or_else(|| r.clone());
        repos.push(RepoBranches { name, path: r.clone(), root: false, branches: b });
    }
    let sub_repos = if is_repo {
        vec![]
    } else {
        repos.iter().map(|r| (r.name.clone(), r.branches.iter().find(|b| b.1).map(|b| b.0.clone()))).collect()
    };
    WelcomeCtx {
        ctx: SuggestionContext { has_project: true, root_files, changed, staged, active_doc: None },
        is_repo,
        branch: st.as_ref().and_then(|s| s.branch.clone()),
        detached: st.as_ref().is_some_and(|s| s.detached),
        branches,
        sub_repos,
        repos,
    }
}

impl ChatPanel {
    /// Path project terpilih (None = Chat tanpa project).
    pub(super) fn welcome_root(&self, cx: &App) -> Option<(String, String)> {
        let s = self.store.read(cx);
        let key = s.selection.key.clone().unwrap_or_else(|| CHAT_KEY.to_string());
        if key == CHAT_KEY {
            return None;
        }
        s.projects.iter().find(|p| p.id == key).map(|p| (p.name.clone(), p.path.clone()))
    }

    /// Konteks project (dimuat sekali per folder; dimuat ulang saat folder berganti).
    pub(super) fn welcome_ctx(&mut self, cx: &mut Context<Self>) -> Option<WelcomeCtx> {
        let (_, root) = self.welcome_root(cx)?;
        if let Some((r, c)) = &self.sugg_ctx {
            if *r == root {
                return Some(c.clone());
            }
        }
        if self.sugg_loading.as_deref() != Some(root.as_str()) {
            self.sugg_loading = Some(root.clone());
            let r2 = root.clone();
            let task = cx.background_spawn(async move { load_ctx(&r2) });
            cx.spawn(async move |this, cx| {
                let c = task.await;
                this.update(cx, |s, cx| {
                    s.sugg_ctx = Some((root, c));
                    s.sugg_loading = None;
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        None
    }

    /// Pil lingkup sesi baru (port SessionScope).
    /// `bare`: tanpa bingkai pil (dipakai di baki bawah composer).
    pub(super) fn session_scope(&mut self, t: &Theme, i: &I18n, bare: bool, cx: &mut Context<Self>) -> AnyElement {
        let project = self.welcome_root(cx);
        let wctx = self.welcome_ctx(cx);
        let me = cx.entity().downgrade();
        let projects: Vec<(String, String)> = self.store.read(cx).projects.iter().map(|p| (p.id.clone(), p.name.clone())).collect();
        let sel_key = self.store.read(cx).selection.key.clone().unwrap_or_else(|| CHAT_KEY.into());
        let pick = |key: String| {
            let store = self.store.clone();
            move |_: &mut gpui::Window, cx: &mut App| store.update(cx, |s, cx| s.select(Some(key.clone()), None, cx))
        };
        let pill_btn = |id: &'static str, which: u8| {
            let me = me.clone();
            div()
                .id(id)
                .relative()
                .flex()
                .items_center()
                .gap(t.space(1))
                .min_w_0()
                .h(t.rem(rem::CONTROL_SM))
                .px(t.space(2))
                .rounded_full()
                .cursor_pointer()
                .bg(t.colors.hover)
                .hover(|s| s.bg(t.colors.active))
                .on_click(move |_, w, cx| {
                    me.update(cx, |s, cx| s.open_pick(which, w, cx)).ok();
                })
        };
        // Folder: Chat biasa + project (bisa dicari) + tambah project.
        let folder_popup = (self.scope_menu == Some(1)).then(|| {
            let mut items = vec![entry(i.t("scope.chat"), pick(CHAT_KEY.into())).icon("chat").checked(project.is_none())];
            for (id, name) in &projects {
                items.push(entry(name.clone(), pick(id.clone())).icon("folder").checked(*id == sel_key));
            }
            let groups = vec![crate::ui::PickGroup::new("", "", items)];
            let add = {
                let me = me.clone();
                entry(i.t("scope.addProject"), move |_, cx| {
                    me.update(cx, |s, cx| s.add_project_folder(cx)).ok();
                })
                .icon("plus")
                .description(i.t("scope.addProjectDesc"))
            };
            self.pick_popup("m-scope-folder", t, i, groups, vec![add], cx)
        });
        let folder_open = self.scope_menu == Some(1);
        // Chip folder tidak ikut menyusut: di panel sempit teks keterangan/branch yang terpotong lebih dulu.
        let folder = pill_btn("scope-folder", 1)
            .flex_shrink_0()
            .max_w(t.rem(12.))
            .when(!folder_open, |d| d.tooltip(crate::ui::tooltip::text_tooltip(project.as_ref().map(|p| p.1.clone()).unwrap_or_else(|| i.t("scope.chatHint")).into())))
            .child(icon(if project.is_some() { "folder" } else { "chat" }).size(IconSize::Sm))
            .child(div().min_w_0().truncate().text_color(t.colors.fg).child(project.as_ref().map(|p| p.0.clone()).unwrap_or_else(|| i.t("scope.chat"))))
            .child(icon("chevron_down").size(IconSize::Sm))
            .children(folder_popup.map(|p| div().absolute().top_0().left_0().child(p)));
        let meta = |_: String| div().flex().items_center().gap(t.space(1)).min_w_0().truncate().text_color(t.colors.fg_subtle).font_family(t.font_code.clone());
        let mut pill = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .max_w_full()
            .min_w_0()
            .when(!bare, |d| d.p(t.space(1)).border_1().border_color(t.colors.border_soft).rounded_full().bg(t.colors.surface))
            .text_color(t.colors.fg_muted)
            .small(t)
            .child(folder);
        match (&project, &wctx) {
            // Chat tanpa project: cukup chip "Chat biasa" (penjelasannya di tooltip), tanpa teks keterangan.
            (None, _) => {}
            (Some(_), None) => pill = pill.child(meta(String::new()).pr(t.space(2)).child(icon("git").size(IconSize::Sm)).child(i.t("scope.gitLoading"))),
            (Some(_), Some(w)) => {
                let text = if !w.is_repo && !w.sub_repos.is_empty() {
                    i.tp("scope.subRepos", &[("n", &w.sub_repos.len().to_string())])
                } else if !w.is_repo {
                    i.t("scope.noGit")
                } else if w.detached {
                    i.t("scope.detached")
                } else {
                    w.branch.clone().unwrap_or_else(|| i.t("scope.detached"))
                };
                if w.repos.iter().any(|r| !r.branches.is_empty()) {
                    let popup = (self.scope_menu == Some(2)).then(|| {
                        let groups = self.branch_groups(&w.repos, i, cx);
                        self.pick_popup("m-scope-branch", t, i, groups, vec![], cx)
                    });
                    pill = pill.child(
                        pill_btn("scope-branch", 2)
                            .child(icon("git").size(IconSize::Sm))
                            .child(meta(String::new()).child(text))
                            .child(icon("chevron_down").size(IconSize::Sm))
                            .children(popup.map(|p| div().absolute().top_0().left_0().child(p))),
                    );
                } else {
                    pill = pill.child(meta(String::new()).pr(t.space(2)).child(icon("git").size(IconSize::Sm)).child(text));
                }
            }
        }
        pill.into_any_element()
    }

    /// Grup popup branch. Satu repo: dikelompokkan menurut awalan branch (`fitur/…`). Banyak repo (monorepo): satu
    /// grup per repo; repo akar dan repo yang branch-nya bukan bawaan terbuka, sisanya terlipat.
    fn branch_groups(&self, repos: &[RepoBranches], i: &I18n, cx: &mut Context<Self>) -> Vec<crate::ui::PickGroup> {
        let me = cx.entity().downgrade();
        let item = |path: &str, name: &str, cur: bool| {
            let (root, name2, me) = (path.to_string(), name.to_string(), me.clone());
            let mut e = entry(name.to_string(), move |_, cx| {
                if cur {
                    return;
                }
                if let Err(e) = crate::git::switch(std::path::Path::new(&root), &name2) {
                    let msg = cx.global::<I18n>().tp("sb.error", &[("error", &e)]);
                    crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Danger, ..crate::ui::ToastInput::new(msg) }, cx);
                }
                me.update(cx, |s, cx| {
                    s.sugg_ctx = None;
                    cx.notify();
                })
                .ok();
            })
            .icon("git")
            .checked(cur);
            if is_default_branch(name) {
                e = e.tag(i.t("scope.default"));
            }
            e
        };
        let repos: Vec<&RepoBranches> = repos.iter().filter(|r| !r.branches.is_empty()).collect();
        if repos.len() == 1 {
            let r = repos[0];
            return branch_prefix_groups(&r.branches)
                .into_iter()
                .map(|(p, list)| {
                    let has_cur = list.iter().any(|b| b.1);
                    let items = list.iter().map(|(n, c)| item(&r.path, n, *c)).collect();
                    let g = crate::ui::PickGroup::new(format!("p:{p}"), p.clone(), items);
                    if p.is_empty() { g } else { g.icon("folder").open(has_cur || list.len() <= 3) }
                })
                .collect();
        }
        repos
            .into_iter()
            .map(|r| {
                let cur = r.branches.iter().find(|b| b.1).map(|b| b.0.clone()).unwrap_or_default();
                let label = if cur.is_empty() { r.name.clone() } else { format!("{} · {cur}", r.name) };
                let items = r.branches.iter().map(|(n, c)| item(&r.path, n, *c)).collect();
                crate::ui::PickGroup::new(format!("r:{}", r.path), label, items).icon(if r.root { "folder" } else { "git" }).open(r.root)
            })
            .collect()
    }

    /// Buka/tutup popup picker `which` (1 folder, 2 branch, 4 plugins); kolom cari baru dan langsung terfokus.
    pub(super) fn open_pick(&mut self, which: u8, w: &mut gpui::Window, cx: &mut Context<Self>) {
        if self.scope_menu == Some(which) {
            self.scope_menu = None;
            self.scope_pick = None;
            cx.notify();
            return;
        }
        let ph = cx.global::<I18n>().t("scope.search");
        let input = cx.new(|cx| {
            let mut ti = crate::ui::TextInput::new(cx, ph);
            ti.bare = true;
            ti.size = crate::ui::ControlSize::Sm;
            ti
        });
        cx.subscribe(&input, |_, _, _: &crate::ui::InputChanged, cx| cx.notify()).detach();
        let fh = input.read(cx).focus_handle(cx);
        w.focus(&fh, cx);
        self.scope_pick = Some(crate::ui::PickerState::new(input));
        self.scope_menu = Some(which);
        cx.notify();
    }

    /// Popup picker untuk `scope_menu` yang terbuka (status cari/lipat dari `scope_pick`).
    pub(super) fn pick_popup(&self, id: &'static str, t: &Theme, i: &I18n, groups: Vec<crate::ui::PickGroup>, footer: Vec<crate::ui::MenuEntry>, cx: &mut Context<Self>) -> AnyElement {
        let Some(st) = &self.scope_pick else { return div().into_any_element() };
        let q = st.query.read(cx).text().to_string();
        let me = cx.entity().downgrade();
        let me2 = me.clone();
        crate::ui::picker_popup(
            id,
            t,
            st,
            &q,
            groups,
            footer,
            i.t("scope.noMatch").into(),
            move |key, _, cx| {
                me.update(cx, |s, cx| {
                    if let Some(p) = &mut s.scope_pick {
                        p.toggle(key);
                    }
                    cx.notify();
                })
                .ok();
            },
            move |_, cx| {
                me2.update(cx, |s, cx| {
                    s.scope_menu = None;
                    cx.notify();
                })
                .ok();
            },
        )
    }

    /// Tambah project dari folder (pemilih folder bawaan bisa membuat folder baru), lalu pilih project itu.
    pub(super) fn add_project_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions { files: false, directories: true, multiple: false, prompt: None });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(p) = paths.first() {
                    let p = p.to_string_lossy().to_string();
                    this.update(cx, |s, cx| {
                        s.store.update(cx, |st, cx| match st.add_project(&p, cx) {
                            Ok(pr) => st.select(Some(pr.id), None, cx),
                            Err(e) => {
                                crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Danger, ..crate::ui::ToastInput::new(e) }, cx);
                            }
                        });
                    })
                    .ok();
                }
            }
        })
        .detach();
    }

    /// Chip saran di bawah composer: marquee yang bergulir pelan ke kiri, memudar di kedua tepi. Fade dibuat lewat
    /// opasitas per chip menurut posisinya (bukan gradien warna) agar cocok di atas latar kustom chat. Disembunyikan
    /// tanpa melepas ruang saat mengetik; animasi berhenti selama itu.
    pub(super) fn suggestion_chips(&mut self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> Option<AnyElement> {
        let ctx = match self.welcome_root(cx) {
            None => SuggestionContext::default(),
            Some(_) => self.welcome_ctx(cx)?.ctx,
        };
        let marquee_on = crate::core::settings::SettingsStore::global(cx).read(cx).bool("chatSuggestMarquee");
        let list = suggest_prompts(&ctx, if marquee_on { 16 } else { 4 });
        if list.is_empty() {
            return None;
        }
        let hidden = !self.input.read(cx).text().is_empty();
        if !marquee_on {
            // Bawaan: beberapa saran paling relevan, diam dan dibungkus ke tengah.
            let mut row = div().flex().flex_wrap().justify_center().gap(t.space(1)).when(hidden, |d| d.invisible());
            for s in list {
                let params: Vec<(&str, &str)> = s.params.iter().map(|(k, v)| (*k, v.as_str())).collect();
                let label = i.tp(&format!("sugg.{}.label", s.id), &params);
                let prompt = i.tp(&format!("sugg.{}.prompt", s.id), &params).replace("\\n", "\n");
                let p2 = prompt.clone();
                row = row.child(
                    chip(SharedString::from(format!("sugg-{}", s.id)), label)
                        .tone(ChipTone::Neutral)
                        .tooltip_text(prompt)
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.input.update(cx, |inp, cx| inp.set_text(&p2, cx));
                            let fh = gpui::Focusable::focus_handle(s.input.read(cx), cx);
                            fh.focus(w, cx);
                            cx.notify();
                        })),
                );
            }
            return Some(row.into_any_element());
        }
        let gap = 8.0_f32;
        let fade = 56.0_f32;
        let speed = 28.0_f32; // px per detik
        let cont_w = marquee::get("cont").unwrap_or(600.);
        let chip_h = marquee::get("h").unwrap_or(28.);
        // Posisi awal tiap chip dari lebar terukur (frame pertama memakai perkiraan dari panjang label).
        let mut items = vec![];
        let mut x = 0.0_f32;
        let mut max_w = 0.0_f32;
        for s in list {
            let params: Vec<(&str, &str)> = s.params.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let label = i.tp(&format!("sugg.{}.label", s.id), &params);
            let prompt = i.tp(&format!("sugg.{}.prompt", s.id), &params).replace("\\n", "\n");
            let key = format!("w:{}", s.id);
            let w = marquee::get(&key).unwrap_or(label.chars().count() as f32 * 7.5 + 26.);
            items.push((s.id, label, prompt, key, x, w));
            x += w + gap;
            max_w = max_w.max(w);
        }
        // Panjang satu putaran; minimal selebar wadah + chip terlebar agar chip tak pernah muncul tiba-tiba.
        let period = x.max(cont_w + max_w + gap);
        let dur = std::time::Duration::from_secs_f32((period / speed).max(4.));
        let mut track = div()
            .id("sugg-marquee")
            .relative()
            .w_full()
            .h(gpui::px(chip_h))
            .overflow_hidden()
            .when(hidden, |d| d.invisible())
            .child(gpui::canvas(|b, _, _| marquee::set("cont", f32::from(b.size.width)), |_, _, _, _| {}).absolute().size_full());
        for (n, (id, label, prompt, key, x0, w)) in items.into_iter().enumerate() {
            let p2 = prompt.clone();
            let k2 = key.clone();
            let measured = div()
                .relative()
                .child(
                    chip(SharedString::from(format!("sugg-{id}")), label)
                        .tone(ChipTone::Neutral)
                        .tooltip_text(prompt)
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.input.update(cx, |inp, cx| inp.set_text(&p2, cx));
                            let fh = gpui::Focusable::focus_handle(s.input.read(cx), cx);
                            fh.focus(w, cx);
                            cx.notify();
                        })),
                )
                .child(
                    gpui::canvas(
                        move |b, _, _| {
                            marquee::set(&k2, f32::from(b.size.width));
                            if n == 0 {
                                marquee::set("h", f32::from(b.size.height));
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                );
            let place = move |d: gpui::Div, delta: f32| {
                let pos = (x0 - delta * period + w).rem_euclid(period) - w;
                let c = pos + w / 2.;
                let o = ((c.min(cont_w - c)) / fade).clamp(0., 1.);
                d.left(gpui::px(pos)).opacity(o * o * (3. - 2. * o))
            };
            let el = div().absolute().top_0().flex_none().child(measured);
            if hidden {
                track = track.child(place(el, 0.));
            } else {
                track = track.child(gpui::AnimationExt::with_animation(el, SharedString::from(format!("sugg-anim-{id}")), gpui::Animation::new(dur).repeat(), place));
            }
        }
        Some(div().w_full().max_w(t.rem(48.)).child(track).into_any_element())
    }
}

/// Ukuran terukur chip marquee (diisi saat prepaint, dipakai frame berikutnya).
mod marquee {
    use std::cell::RefCell;
    use std::collections::HashMap;
    thread_local! { static SIZES: RefCell<HashMap<String, f32>> = RefCell::new(HashMap::new()); }
    pub fn get(k: &str) -> Option<f32> {
        SIZES.with(|m| m.borrow().get(k).copied())
    }
    pub fn set(k: &str, v: f32) {
        SIZES.with(|m| {
            m.borrow_mut().insert(k.to_string(), v);
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bagian_hari() {
        assert_eq!(super::day_part(3), "night");
        assert_eq!(super::day_part(4), "morning");
        assert_eq!(super::day_part(11), "afternoon");
        assert_eq!(super::day_part(18), "evening");
        assert_eq!(super::day_part(19), "night");
    }
}
