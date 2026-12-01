//! Dialog "Orkestrator" per project (ADR-086, F2): mode Sesi biasa/Orkestrator (segmented), batas paralel, izinkan model
//! di luar roster, dan editor roster (nama, deskripsi, model — termasuk "Warisi model sesi utama", varian, instruksi,
//! mode izin, isolasi bawaan, aktif). Disimpan lewat `OrchestratorStore::set_config` (tervalidasi di inti).
use crate::core::engine::ModelOption;
use crate::core::orchestrator::{default_roster, AgentRole, Isolation, OrchestratorConfig, OrchestratorStore, ProjectMode};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{
    button, icon, icon_button, section_header, select, surface, switch, tabs, ButtonVariant, ControlSize, IconSize,
    InputChanged, SurfaceKind, TabItem, TextInput, ToastInput, ToastTone, Toasts, TypeExt,
};
use gpui::{div, prelude::*, AnyElement, Context, Entity, EventEmitter, FontWeight, IntoElement, SharedString, Window};

pub struct OrchClosed;
impl EventEmitter<OrchClosed> for OrchestratorDialog {}

struct RoleEdit {
    role: AgentRole,
    name: Entity<TextInput>,
    desc: Entity<TextInput>,
    instr: Entity<TextInput>,
    variant: Entity<TextInput>,
}

pub struct OrchestratorDialog {
    _modal: crate::ui::ModalGuard,
    project: String,
    name: String,
    cfg: OrchestratorConfig,
    roles: Vec<RoleEdit>,
    open_role: Option<usize>,
    models: Vec<ModelOption>,
}

/// Id peran unik dari nama (huruf kecil, alfanumerik + `-`), dengan akhiran angka bila sudah dipakai.
pub(crate) fn role_id_from(name: &str, taken: &[String]) -> String {
    let mut base: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if base.is_empty() {
        base = "role".into();
    }
    if !taken.iter().any(|t| t == &base) {
        return base;
    }
    (2..).map(|n| format!("{base}-{n}")).find(|c| !taken.iter().any(|t| t == c)).unwrap_or(base)
}

fn input(cx: &mut Context<OrchestratorDialog>, v: &str, ph: String, multiline: bool) -> Entity<TextInput> {
    let v = v.to_string();
    let e = cx.new(|cx| {
        let mut ti = TextInput::new(cx, ph);
        if multiline {
            ti.multiline = true;
            ti.wrap = true;
        }
        ti.set_text(v, cx);
        ti
    });
    cx.subscribe(&e, |_, _, _: &InputChanged, cx| cx.notify()).detach();
    e
}

impl OrchestratorDialog {
    pub fn new(project: String, name: String, cx: &mut Context<Self>) -> Self {
        let cfg = OrchestratorStore::global(cx).read(cx).config(&project);
        let mut me = Self { _modal: crate::ui::ModalGuard::new(), project, name, cfg: cfg.clone(), roles: vec![], open_role: None, models: vec![] };
        me.set_roles(cfg.roster, cx);
        me.load_models(cx);
        me
    }

    fn set_roles(&mut self, roster: Vec<AgentRole>, cx: &mut Context<Self>) {
        let i = cx.global::<I18n>().clone();
        self.roles = roster
            .into_iter()
            .map(|r| RoleEdit {
                name: input(cx, &r.name, i.t("orch.role.namePh"), false),
                desc: input(cx, &r.description, i.t("orch.role.descPh"), true),
                instr: input(cx, &r.instructions, i.t("orch.role.instrPh"), true),
                variant: input(cx, r.variant.as_deref().unwrap_or(""), i.t("orch.role.variantPh"), false),
                role: r,
            })
            .collect();
        self.open_role = None;
        cx.notify();
    }

    fn load_models(&mut self, cx: &mut Context<Self>) {
        let api = crate::core::projects::ProjectStore::global(cx).read(cx).api();
        let task = cx.background_spawn(async move {
            let mut list = api.and_then(|a| a.list_models().ok()).unwrap_or_default();
            list.extend(crate::core::acp::host().models());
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

    fn add_role(&mut self, cx: &mut Context<Self>) {
        let i = cx.global::<I18n>().clone();
        let taken: Vec<String> = self.roles.iter().map(|r| r.role.id.clone()).collect();
        let name = i.t("orch.role.newName");
        let role = AgentRole {
            id: role_id_from(&name, &taken),
            name: name.clone(),
            description: String::new(),
            provider_id: String::new(),
            model_id: String::new(),
            variant: None,
            instructions: String::new(),
            permission_mode: None,
            isolation: Isolation::Shared,
            enabled: true,
        };
        self.roles.push(RoleEdit {
            name: input(cx, &role.name, i.t("orch.role.namePh"), false),
            desc: input(cx, "", i.t("orch.role.descPh"), true),
            instr: input(cx, "", i.t("orch.role.instrPh"), true),
            variant: input(cx, "", i.t("orch.role.variantPh"), false),
            role,
        });
        self.open_role = Some(self.roles.len() - 1);
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let i = cx.global::<I18n>().clone();
        let mut roster = Vec::with_capacity(self.roles.len());
        for r in &self.roles {
            let mut role = r.role.clone();
            role.name = r.name.read(cx).text().trim().to_string();
            if role.name.is_empty() {
                Toasts::show(ToastInput { title: i.t("orch.err.emptyName").into(), description: None, tone: ToastTone::Danger, timeout_ms: None, action: None }, cx);
                return;
            }
            role.description = r.desc.read(cx).text().trim().to_string();
            role.instructions = r.instr.read(cx).text().trim().to_string();
            role.variant = Some(r.variant.read(cx).text().trim().to_string()).filter(|v| !v.is_empty());
            roster.push(role);
        }
        let mut cfg = self.cfg.clone();
        cfg.roster = roster;
        let pid = self.project.clone();
        OrchestratorStore::global(cx).update(cx, |o, cx| o.set_config(&pid, cfg, cx));
        cx.emit(OrchClosed);
    }

    fn role_card(&self, t: &Theme, i: &I18n, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let r = &self.roles[ix];
        let open = self.open_role == Some(ix);
        let name = r.name.read(cx).text().to_string();
        let model_label = match r.role.model_ref() {
            Some(m) => self.models.iter().find(|x| x.provider_id == m.provider_id && x.model_id == m.model_id).map(|x| x.name.clone()).unwrap_or(m.model_id),
            None => i.t("orch.model.inherit"),
        };
        let head = div()
            .id(SharedString::from(format!("orr-h-{ix}")))
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(3))
            .h(t.rem(rem::CONTROL_MD))
            .rounded(t.inner_radius(rem::RADIUS_LG, 0.))
            .when(open, |d| d.rounded_b_none())
            .cursor_pointer()
            .hover(|s| s.bg(t.colors.hover))
            .on_click(cx.listener(move |s, _, _, cx| {
                s.open_role = if s.open_role == Some(ix) { None } else { Some(ix) };
                cx.notify();
            }))
            .child(icon(if open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm).color(t.colors.fg_muted))
            .child(div().flex_none().font_weight(FontWeight::MEDIUM).text_color(if r.role.enabled { t.colors.fg } else { t.colors.fg_subtle }).child(if name.trim().is_empty() { i.t("orch.role.unnamed") } else { name.clone() }))
            .child(div().flex_1().min_w_0().truncate().small(t).text_color(t.colors.fg_subtle).child(model_label))
            .when(!r.role.enabled, |d| d.child(div().flex_none().small(t).text_color(t.colors.fg_subtle).child(i.t("orch.role.disabled"))))
            .child(
                icon_button(SharedString::from(format!("orr-del-{ix}")), "trash", i.tp("orch.role.remove", &[("name", &name)]))
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        cx.stop_propagation();
                        if ix < s.roles.len() {
                            s.roles.remove(ix);
                            s.open_role = None;
                            cx.notify();
                        }
                    })),
            );
        let mut card = surface(t, SurfaceKind::Chrome).flex().flex_col().child(head);
        if open {
            let lbl = |s: String| div().typo(t, crate::theme::LABEL).text_color(t.colors.fg_muted).child(s);
            // model: "" = warisi; nilai lain = provider/model
            let cur_key = r.role.model_ref().map(|m| format!("{}/{}", m.provider_id, m.model_id)).unwrap_or_default();
            let mut items: Vec<(SharedString, SharedString)> = vec![("".into(), i.t("orch.model.inherit").into())];
            for m in &self.models {
                items.push((format!("{}/{}", m.provider_id, m.model_id).into(), format!("{} · {}", m.provider_name, m.name).into()));
            }
            if !cur_key.is_empty() && !items.iter().any(|x| x.0.as_ref() == cur_key) {
                items.push((cur_key.clone().into(), cur_key.clone().into()));
            }
            let me = cx.entity().downgrade();
            let model_sel = select(SharedString::from(format!("orr-model-{ix}")), items, cur_key).match_input().on_change({
                let me = me.clone();
                move |v, _, cx| {
                    me.update(cx, |s, cx| {
                        if let Some(r) = s.roles.get_mut(ix) {
                            let (p, m) = v.split_once('/').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or_default();
                            r.role.provider_id = p;
                            r.role.model_id = m;
                        }
                        cx.notify();
                    })
                    .ok();
                }
            });
            let mut perm_items: Vec<(SharedString, SharedString)> = vec![("".into(), i.t("orch.perm.default").into())];
            for m in crate::core::composer::PERMISSION_MODES {
                perm_items.push((m.into(), i.t(&format!("chat.mode.{m}")).into()));
            }
            let perm_sel = select(SharedString::from(format!("orr-perm-{ix}")), perm_items, r.role.permission_mode.clone().unwrap_or_default()).match_input().on_change({
                let me = me.clone();
                move |v, _, cx| {
                    me.update(cx, |s, cx| {
                        if let Some(r) = s.roles.get_mut(ix) {
                            r.role.permission_mode = (!v.is_empty()).then(|| v.to_string());
                        }
                        cx.notify();
                    })
                    .ok();
                }
            });
            let iso_items: Vec<(SharedString, SharedString)> = vec![("shared".into(), i.t("orch.iso.shared").into()), ("worktree".into(), i.t("orch.iso.worktree").into())];
            let iso_sel = select(SharedString::from(format!("orr-iso-{ix}")), iso_items, r.role.isolation.as_str()).match_input().on_change({
                let me = me.clone();
                move |v, _, cx| {
                    me.update(cx, |s, cx| {
                        if let Some(r) = s.roles.get_mut(ix) {
                            r.role.isolation = Isolation::parse_str(&v).unwrap_or_default();
                        }
                        cx.notify();
                    })
                    .ok();
                }
            });
            let en = switch(SharedString::from(format!("orr-en-{ix}")), i.t("orch.role.enabled"), r.role.enabled).on_change(move |v, _, cx| {
                me.update(cx, |s, cx| {
                    if let Some(r) = s.roles.get_mut(ix) {
                        r.role.enabled = v;
                    }
                    cx.notify();
                })
                .ok();
            });
            let col = |a: AnyElement, b: AnyElement| div().flex().flex_col().flex_1().min_w_0().gap(t.space(1)).child(a).child(b);
            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(3))
                    .px(t.space(3))
                    .pt(t.space(1))
                    .pb(t.space(3))
                    .child(div().flex().gap(t.space(3)).child(col(lbl(i.t("orch.role.name")).into_any_element(), r.name.clone().into_any_element())).child(col(lbl(i.t("orch.role.model")).into_any_element(), model_sel.into_any_element())))
                    .child(col(lbl(i.t("orch.role.desc")).into_any_element(), div().max_h(t.rem(6.)).child(r.desc.clone()).into_any_element()))
                    .child(
                        div()
                            .flex()
                            .gap(t.space(3))
                            .child(col(lbl(i.t("orch.role.variant")).into_any_element(), r.variant.clone().into_any_element()))
                            .child(col(lbl(i.t("orch.role.perm")).into_any_element(), perm_sel.into_any_element()))
                            .child(col(lbl(i.t("orch.role.iso")).into_any_element(), iso_sel.into_any_element())),
                    )
                    .child(col(lbl(i.t("orch.role.instr")).into_any_element(), div().max_h(t.rem(12.)).child(r.instr.clone()).into_any_element()))
                    .child(en),
            );
        }
        card.into_any_element()
    }
}

impl Render for OrchestratorDialog {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let orch = self.cfg.mode == ProjectMode::Orchestrator;
        let me = cx.entity().downgrade();
        let mode = tabs(
            "orch-mode",
            vec![
                TabItem { value: "single".into(), label: i.t("orch.mode.single").into(), icon: Some("chat"), disabled: false },
                TabItem { value: "orchestrator".into(), label: i.t("orch.mode.orchestrator").into(), icon: Some("bot"), disabled: false },
            ],
            if orch { "orchestrator" } else { "single" },
        )
        .on_change({
            let me = me.clone();
            move |v, _, cx| {
                me.update(cx, |s, cx| {
                    s.cfg.mode = if v.as_ref() == "orchestrator" { ProjectMode::Orchestrator } else { ProjectMode::Single };
                    cx.notify();
                })
                .ok();
            }
        });
        let par_items: Vec<(SharedString, SharedString)> = (1..=16).map(|n| (SharedString::from(n.to_string()), SharedString::from(n.to_string()))).collect();
        let par = select("orch-par", par_items, self.cfg.max_parallel.to_string()).on_change({
            let me = me.clone();
            move |v, _, cx| {
                me.update(cx, |s, cx| {
                    s.cfg.max_parallel = v.parse().unwrap_or(s.cfg.max_parallel);
                    cx.notify();
                })
                .ok();
            }
        });
        let any = switch("orch-any", i.t("orch.anyModel"), self.cfg.allow_any_model).on_change(move |v, _, cx| {
            me.update(cx, |s, cx| {
                s.cfg.allow_any_model = v;
                cx.notify();
            })
            .ok();
        });
        let row = |label: String, desc: String, ctl: AnyElement| {
            div()
                .flex()
                .items_center()
                .gap(t.space(4))
                .child(div().flex().flex_col().flex_1().min_w_0().child(div().font_weight(FontWeight::MEDIUM).child(label)).child(div().small(&t).text_color(t.colors.fg_muted).child(desc)))
                .child(div().flex_none().child(ctl))
        };
        let mut body = div()
            .flex()
            .flex_col()
            .gap(t.space(4))
            .child(div().flex().flex_col().gap(t.space(1)).child(mode).child(div().small(&t).text_color(t.colors.fg_muted).child(i.t(if orch { "orch.mode.orchestratorDesc" } else { "orch.mode.singleDesc" }))))
            .child(row(i.t("orch.maxParallel"), i.t("orch.maxParallelDesc"), par.into_any_element()))
            .child(row(i.t("orch.anyModelTitle"), i.t("orch.anyModelDesc"), any.into_any_element()))
            .child(section_header(
                &t,
                i.t("orch.roster"),
                Some(self.roles.len()),
                vec![
                    button("orch-preset").label(i.t("orch.restorePreset")).variant(ButtonVariant::Ghost).size(ControlSize::Sm).leading_icon("restore").on_click(cx.listener(|s, _, _, cx| s.set_roles(default_roster(), cx))).into_any_element(),
                    button("orch-add").label(i.t("orch.addRole")).size(ControlSize::Sm).leading_icon("plus").on_click(cx.listener(|s, _, _, cx| s.add_role(cx))).into_any_element(),
                ],
            ));
        let mut list = div().flex().flex_col().gap(t.space(2));
        if self.roles.is_empty() {
            list = list.child(div().small(&t).text_color(t.colors.fg_subtle).child(i.t("orch.rosterEmpty")));
        }
        for ix in 0..self.roles.len() {
            list = list.child(self.role_card(&t, &i, ix, cx));
        }
        body = body.child(list);
        crate::ui::dialog(i.tp("orch.title", &[("name", &self.name)]))
            .description(i.t("orch.desc"))
            .width_rem(rem::SPACE[7] * 13.)
            .on_dismiss(cx.listener(|_, _, _, cx| cx.emit(OrchClosed)))
            .child(div().id("orch-body").max_h(t.rem(34.)).overflow_y_scroll().pr(t.space(1)).child(body))
            .footer(
                div()
                    .flex()
                    .justify_end()
                    .gap(t.space(2))
                    .child(button("orch-cancel").label(i.t("ui.cancel")).on_click(cx.listener(|_, _, _, cx| cx.emit(OrchClosed))))
                    .child(button("orch-save").variant(ButtonVariant::Solid).label(i.t("sb.save")).on_click(cx.listener(|s, _, _, cx| s.save(cx)))),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::role_id_from;

    #[test]
    fn id_peran_unik_dari_nama() {
        assert_eq!(role_id_from("Security Reviewer", &[]), "security-reviewer");
        assert_eq!(role_id_from("Coder", &["coder".into()]), "coder-2");
        assert_eq!(role_id_from("  ", &[]), "role");
        assert_eq!(role_id_from("Coder", &["coder".into(), "coder-2".into()]), "coder-3");
    }
}
