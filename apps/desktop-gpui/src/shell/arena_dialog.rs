//! Dialog "Arena baru" (ADR-090): judul, 2–6 peserta (model + penalaran lewat pemilih model composer), perintah cek,
//! dan anggaran opsional. Membuat Arena lewat `ArenaStore::create`, lalu sesi Arena terpilih dan grid tampil di Chat.
use crate::core::arena::{parse_budget, ArenaStore, NewParticipant, MAX_PARTICIPANTS, MIN_PARTICIPANTS};
use crate::core::engine::{ModelOption, ModelRef};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{button, icon, icon_button, ButtonVariant, IconSize, InputChanged, TextInput, TypeExt};
use super::model_picker::{ModelPicker, ModelPickerEvent};
use gpui::{div, prelude::*, AnyElement, Context, Entity, EventEmitter, IntoElement, SharedString, Window};

pub struct ArenaClosed;

/// Dialog Arena terakhir yang dibuka (hanya untuk kait uji `dev_probe`).
pub(crate) struct DevArenaDialog(pub gpui::WeakEntity<ArenaDialog>);
impl gpui::Global for DevArenaDialog {}
impl EventEmitter<ArenaClosed> for ArenaDialog {}

#[derive(Clone, Default)]
struct Slot {
    model: Option<ModelRef>,
    variant: Option<String>,
}

pub struct ArenaDialog {
    _modal: crate::ui::ModalGuard,
    project: String,
    name: String,
    title: Entity<TextInput>,
    check: Entity<TextInput>,
    budget: Entity<TextInput>,
    slots: Vec<Slot>,
    models: Vec<ModelOption>,
    mp: Entity<ModelPicker>,
    mp_slot: Option<usize>,
    vh: gpui::Pixels,
    err: Option<String>,
    creating: bool,
    /// Kesiapan Git project (None = sedang diperiksa). Tanpa Git/commit: disiapkan otomatis saat Arena dibuat.
    git: Option<crate::core::arena::GitState>,
}

fn input(cx: &mut Context<ArenaDialog>, v: &str, ph: String) -> Entity<TextInput> {
    let v = v.to_string();
    let e = cx.new(|cx| {
        let mut ti = TextInput::new(cx, ph);
        ti.set_text(v, cx);
        ti
    });
    cx.subscribe(&e, |s, _, _: &InputChanged, cx| {
        s.err = None;
        cx.notify();
    })
    .detach();
    e
}

impl ArenaDialog {
    pub fn new(project: String, name: String, cx: &mut Context<Self>) -> Self {
        let i = cx.global::<I18n>().clone();
        let mp = cx.new(ModelPicker::new);
        cx.observe(&mp, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&mp, |s, _, e: &ModelPickerEvent, cx| s.on_model_picked(e, cx)).detach();
        let check_cmd = ArenaStore::suggested_check(&project, cx);
        // Peserta pertama = model composer saat ini (titik awal yang wajar), peserta kedua dipilih pengguna.
        let (cur, var) = {
            let c = crate::core::chat_store::ChatStore::global(cx).read(cx);
            (c.model.clone(), c.variant.clone())
        };
        let me = Self {
            _modal: crate::ui::ModalGuard::new(),
            title: input(cx, "", i.t("arena.new.titlePh")),
            check: input(cx, &check_cmd, i.t("arena.new.checkPh")),
            budget: input(cx, "", i.t("arena.new.budgetPh")),
            project,
            name,
            slots: vec![Slot { model: cur, variant: var }, Slot::default()],
            models: vec![],
            mp,
            mp_slot: None,
            vh: gpui::Pixels::ZERO,
            err: None,
            creating: false,
            git: None,
        };
        let mut me = me;
        me.load_models(cx);
        me.check_git(cx);
        if super::dev_probe::enabled() {
            cx.set_global(DevArenaDialog(cx.entity().downgrade()));
        }
        me
    }

    /// Kait uji: buka pemilih model untuk slot `ix`; kembalikan jumlah model per jenis (engine, ACP).
    pub(crate) fn dev_open_picker(&mut self, ix: usize, w: &mut Window, cx: &mut Context<Self>) -> (usize, usize) {
        self.toggle_picker(ix, w, cx);
        let acp = self.models.iter().filter(|m| crate::core::acp::is_acp_provider(&m.provider_id)).count();
        (self.models.len() - acp, acp)
    }

    fn check_git(&mut self, cx: &mut Context<Self>) {
        let dir = crate::core::projects::ProjectStore::global(cx).read(cx).projects.iter().find(|p| p.id == self.project).map(|p| p.path.clone());
        let Some(dir) = dir else { return };
        let task = cx.background_spawn(async move { crate::core::arena::git_state(std::path::Path::new(&dir)) });
        cx.spawn(async move |this, cx| {
            let st = task.await;
            this.update(cx, |s, cx| {
                s.git = Some(st);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn load_models(&mut self, cx: &mut Context<Self>) {
        // Engine tidur (model composer agent ACP): klien offline memberi daftar model engine tersimpan + model agent
        // ACP, jadi provider OpenCode tetap bisa dipilih tanpa membangunkan engine.
        let api = crate::core::projects::ProjectStore::global(cx).read(cx).api().unwrap_or_else(crate::core::engine::EngineApi::offline);
        let task = cx.background_spawn(async move {
            let mut list = api.list_models().unwrap_or_default();
            for m in crate::core::acp::host().models() {
                if !list.iter().any(|x| x.provider_id == m.provider_id && x.model_id == m.model_id) {
                    list.push(m);
                }
            }
            list
        });
        cx.spawn(async move |this, cx| {
            let list = task.await;
            this.update(cx, |s, cx| {
                s.models = list;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn option_of(&self, m: &ModelRef) -> Option<&ModelOption> {
        self.models.iter().find(|x| x.provider_id == m.provider_id && x.model_id == m.model_id)
    }

    fn close_picker(&mut self, cx: &mut Context<Self>) {
        self.mp_slot = None;
        self.mp.update(cx, |p, cx| p.close(cx));
    }

    fn toggle_picker(&mut self, ix: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.mp_slot == Some(ix) && self.mp.read(cx).open {
            self.close_picker(cx);
            return;
        }
        let Some(s) = self.slots.get(ix) else { return };
        let (cur, var, models) = (s.model.clone(), s.variant.clone(), self.models.clone());
        self.mp_slot = Some(ix);
        self.mp.update(cx, |p, cx| {
            p.models = models;
            p.current = cur;
            p.variant = var;
            p.show(w, cx);
        });
    }

    fn on_model_picked(&mut self, e: &ModelPickerEvent, cx: &mut Context<Self>) {
        let Some(ix) = self.mp_slot else { return };
        match e {
            ModelPickerEvent::Model(m) => {
                let vars = m.as_ref().and_then(|m| self.option_of(m)).map(|x| x.variants.clone()).unwrap_or_default();
                if let Some(s) = self.slots.get_mut(ix) {
                    s.model = m.clone();
                    if s.variant.as_ref().is_some_and(|v| !vars.contains(v)) {
                        s.variant = None;
                    }
                }
                self.err = None;
            }
            ModelPickerEvent::Variant(v) => {
                if let Some(s) = self.slots.get_mut(ix) {
                    s.variant = v.clone();
                }
            }
            ModelPickerEvent::Closed => self.mp_slot = None,
        }
        cx.notify();
    }

    fn add_slot(&mut self, cx: &mut Context<Self>) {
        if self.slots.len() < MAX_PARTICIPANTS {
            self.slots.push(Slot::default());
            self.err = None;
            cx.notify();
        }
    }

    fn remove_slot(&mut self, ix: usize, cx: &mut Context<Self>) {
        if self.slots.len() > MIN_PARTICIPANTS && ix < self.slots.len() {
            self.close_picker(cx);
            self.slots.remove(ix);
            cx.notify();
        }
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        if self.creating {
            return;
        }
        let i = cx.global::<I18n>().clone();
        if self.slots.iter().any(|s| s.model.is_none()) {
            self.err = Some(i.t("arena.new.errModel"));
            cx.notify();
            return;
        }
        let budget = match parse_budget(&self.budget.read(cx).text()) {
            Ok(b) => b,
            Err(_) => {
                self.err = Some(i.t("arena.new.errBudget"));
                cx.notify();
                return;
            }
        };
        let participants: Vec<NewParticipant> = self
            .slots
            .iter()
            .filter_map(|s| {
                let m = s.model.clone()?;
                let opt = self.option_of(&m);
                Some(NewParticipant {
                    name: opt.map(|o| o.name.clone()).unwrap_or_else(|| m.model_id.clone()),
                    provider_name: opt.map(|o| o.provider_name.clone()).unwrap_or_else(|| m.provider_id.clone()),
                    model: m,
                    variant: s.variant.clone(),
                })
            })
            .collect();
        let title = self.title.read(cx).text().to_string();
        let check = self.check.read(cx).text().to_string();
        self.creating = true;
        self.err = None;
        cx.notify();
        let task = ArenaStore::global(cx).update(cx, |a, cx| a.create(self.project.clone(), title, participants, check, budget, cx));
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.creating = false;
                match r {
                    Ok(_) => {
                        crate::shell::state::AppState::global(cx).update(cx, |a, cx| a.push("/", cx));
                        cx.emit(ArenaClosed);
                    }
                    Err(e) => {
                        s.err = Some(e);
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    fn slot_row(&self, t: &Theme, i: &I18n, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.slots[ix];
        let opt = s.model.as_ref().and_then(|m| self.option_of(m)).cloned();
        let label = match (&s.model, &opt) {
            (Some(_), Some(o)) => o.name.clone(),
            (Some(m), None) => m.model_id.clone(),
            (None, _) => i.t("arena.new.pickModel"),
        };
        let label = match s.variant.as_deref().filter(|v| !v.is_empty()) {
            Some(v) => format!("{label} · {v}"),
            None => label,
        };
        let engine = opt.as_ref().map(|o| engine_label(i, &o.provider_id, &o.provider_name));
        let open = self.mp_slot == Some(ix) && self.mp.read(cx).open;
        let vh = self.vh;
        let model_btn = div()
            .relative()
            .flex_1()
            .min_w_0()
            .child(
                button(SharedString::from(format!("arn-model-{ix}")))
                    .variant(ButtonVariant::Outline)
                    .full_width(true)
                    .pressed(open)
                    .child(match &opt {
                        Some(m) => crate::shell::widgets::model_logo(t, cx, Some(&m.provider_id), Some(&m.model_id), &m.provider_name, false, &format!("arn-ml-{ix}")).into_any_element(),
                        None => icon("bot").size(IconSize::Sm).color(t.colors.fg_muted).into_any_element(),
                    })
                    .child(div().flex_1().min_w_0().truncate().text_left().text_color(if s.model.is_some() { t.colors.fg } else { t.colors.fg_muted }).child(label))
                    .child(div().flex_none().small(t).text_color(t.colors.fg_muted).child(engine.unwrap_or_default()))
                    .child(icon("chevrons_up_down").size(IconSize::Sm).color(t.colors.fg_muted))
                    .on_click(cx.listener(move |s, _, w, cx| s.toggle_picker(ix, w, cx))),
            )
            .children(if self.mp_slot == Some(ix) { self.mp.update(cx, |p, cx| p.overlay(false, vh, cx)) } else { None });
        let gid = SharedString::from(format!("arn-g-{ix}"));
        let can_remove = self.slots.len() > MIN_PARTICIPANTS;
        div()
            .id(SharedString::from(format!("arn-row-{ix}")))
            .group(gid.clone())
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .py(t.space(2))
            .child(div().flex_none().w(t.rem(1.25)).small(t).text_color(t.colors.fg_muted).font_family(t.font_code.clone()).child((ix + 1).to_string()))
            .child(model_btn)
            .child(
                div().flex_none().w(t.rem(rem::CONTROL_MD)).when(can_remove, |d| {
                    d.opacity(0.).group_hover(gid, |d| d.opacity(1.)).child(
                        icon_button(SharedString::from(format!("arn-del-{ix}")), "close", i.tp("arena.new.removeSlot", &[("n", &(ix + 1).to_string())]))
                            .variant(ButtonVariant::Ghost)
                            .on_click(cx.listener(move |s, _, _, cx| s.remove_slot(ix, cx))),
                    )
                }),
            )
            .into_any_element()
    }
}

/// Label mesin peserta: nama agent ACP (mis. "Claude Code") atau "OpenCode".
pub(crate) fn engine_label(i: &I18n, provider_id: &str, provider_name: &str) -> String {
    if crate::core::acp::is_acp_provider(provider_id) {
        if provider_name.trim().is_empty() { "ACP".into() } else { provider_name.to_string() }
    } else {
        i.t("arena.engine.opencode")
    }
}

impl Render for ArenaDialog {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.vh = w.viewport_size().height;
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let fld = |el: Entity<TextInput>| div().w(t.rem(15.)).child(el).into_any_element();
        let rows = vec![
            crate::ui::settings_row(&t, i.t("arena.new.title"), Some(i.t("arena.new.titleDesc").into()), fld(self.title.clone()), None),
            crate::ui::settings_row(&t, i.t("arena.new.check"), Some(i.t("arena.new.checkDesc").into()), fld(self.check.clone()), None),
            crate::ui::settings_row(&t, i.t("arena.new.budget"), Some(i.t("arena.new.budgetDesc").into()), fld(self.budget.clone()), None),
        ];
        let team_head = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(1))
            .mt(t.space(4))
            .mb(t.space(2))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(t.rem(0.125))
                    .child(div().typo(&t, crate::theme::H3).child(i.tp("arena.new.players", &[("n", &self.slots.len().to_string()), ("max", &MAX_PARTICIPANTS.to_string())])))
                    .child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("arena.new.playersDesc"))),
            )
            .child(
                button("arn-add")
                    .label(i.t("arena.new.addSlot"))
                    .variant(ButtonVariant::Outline)
                    .leading_icon("plus")
                    .disabled(self.slots.len() >= MAX_PARTICIPANTS)
                    .on_click(cx.listener(|s, _, _, cx| s.add_slot(cx))),
            );
        let slots: Vec<AnyElement> = (0..self.slots.len()).map(|ix| self.slot_row(&t, &i, ix, cx)).collect();
        let git_note = match self.git {
            Some(crate::core::arena::GitState::NoRepo) => Some(("arena.new.gitNoRepo", "arena.new.gitNoRepoDesc")),
            Some(crate::core::arena::GitState::NoCommit) => Some(("arena.new.gitNoCommit", "arena.new.gitNoCommitDesc")),
            _ => None,
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(t.space(3))
            .children(git_note.map(|(title, desc)| crate::ui::banner(crate::ui::BannerTone::Info, i.t(title)).description(i.t(desc)).icon("git")))
            .child(crate::ui::settings_group_flush(&t, "", None, rows))
            .child(div().pt(t.space(3)).child(team_head))
            .child(crate::ui::settings_group_flush(&t, "", None, slots))
            .children(self.err.clone().map(|e| div().pt(t.space(3)).small(&t).text_color(t.colors.danger).child(e)));
        crate::ui::dialog(i.tp("arena.new.dialogTitle", &[("name", &self.name)]))
            .description(i.t("arena.new.dialogDesc"))
            .width_rem(rem::SPACE[7] * 13.)
            .on_dismiss(cx.listener(|_, _, _, cx| cx.emit(ArenaClosed)))
            .child(div().id("arn-body").max_h(t.rem(34.)).overflow_y_scroll().pr(t.space(1)).child(body))
            .footer(
                div()
                    .flex()
                    .justify_end()
                    .gap(t.space(2))
                    .child(button("arn-cancel").label(i.t("ui.cancel")).on_click(cx.listener(|_, _, _, cx| cx.emit(ArenaClosed))))
                    .child(
                        button("arn-create")
                            .variant(ButtonVariant::Solid)
                            .leading_icon("trophy")
                            .label(i.t("arena.new.create"))
                            .loading(self.creating)
                            .disabled(self.creating)
                            .on_click(cx.listener(|s, _, _, cx| s.create(cx))),
                    ),
            )
    }
}
