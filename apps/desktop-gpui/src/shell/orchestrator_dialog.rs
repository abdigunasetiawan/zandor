//! Dialog "Orkestrator" per project (ADR-086, F2): sakelar Aktifkan Orkestrator, batas paralel, izinkan model di luar
//! roster, dan editor roster (nama, kapan dipanggil, model + penalaran lewat pemilih model composer — termasuk "Sama
//! dengan sesi utama", pesan untuk agent, mode izin, tempat kerja, aktif). Disimpan lewat `OrchestratorStore::set_config` (tervalidasi di inti).
use crate::core::engine::ModelOption;
use crate::core::orchestrator::{default_roster, AgentRole, Isolation, OrchestratorConfig, OrchestratorStore, ProjectMode};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{
    button, icon, icon_button, select, switch, ButtonVariant, IconSize,
    InputChanged, TextInput, ToastInput, Toasts, TypeExt,
};
use super::model_picker::{ModelPicker, ModelPickerEvent};
use gpui::{div, prelude::*, AnyElement, Context, Entity, EventEmitter, IntoElement, SharedString, Window};

pub struct OrchClosed;
impl EventEmitter<OrchClosed> for OrchestratorDialog {}

struct RoleEdit {
    role: AgentRole,
    name: Entity<TextInput>,
    desc: Entity<TextInput>,
    instr: Entity<TextInput>,
}

pub struct OrchestratorDialog {
    _modal: crate::ui::ModalGuard,
    project: String,
    name: String,
    cfg: OrchestratorConfig,
    roles: Vec<RoleEdit>,
    open_role: Option<usize>,
    models: Vec<ModelOption>,
    /// Peran dengan nama kosong (error ditampilkan di kolom Nama, bukan toast).
    name_err: Option<usize>,
    /// Peran yang baru dihapus (posisi, data) untuk Urungkan.
    removed: Option<(usize, RoleEdit)>,
    /// Roster sebelum "Pulihkan preset" (untuk Urungkan).
    before_preset: Option<Vec<RoleEdit>>,
    /// Pemilih model (komponen yang sama dengan composer) + peran yang sedang dipilihkan modelnya.
    mp: Entity<ModelPicker>,
    mp_role: Option<usize>,
    /// Tinggi jendela (batas tinggi popover model).
    vh: gpui::Pixels,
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
        let inherit = cx.global::<I18n>().t("orch.model.inherit");
        let mp = cx.new(|cx| {
            let mut p = ModelPicker::new(cx);
            p.inherit = Some(inherit);
            p
        });
        cx.observe(&mp, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&mp, |s, _, e: &ModelPickerEvent, cx| s.on_model_picked(e, cx)).detach();
        let mut me = Self { _modal: crate::ui::ModalGuard::new(), project, name, cfg: cfg.clone(), roles: vec![], open_role: None, models: vec![], name_err: None, removed: None, before_preset: None, mp, mp_role: None, vh: gpui::Pixels::ZERO };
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
                role: r,
            })
            .collect();
        self.open_role = None;
        self.close_picker(cx);
        cx.notify();
    }

    /// "Pulihkan preset" dengan Urungkan (perubahan peran yang panjang tidak hilang karena salah klik).
    fn restore_preset(&mut self, cx: &mut Context<Self>) {
        let prev = std::mem::take(&mut self.roles);
        self.set_roles(default_roster(), cx);
        self.before_preset = Some(prev);
        let i = cx.global::<I18n>().clone();
        let me = cx.entity().downgrade();
        Toasts::show(
            ToastInput {
                action: Some(crate::ui::ToastAction {
                    label: i.t("ui.undo").into(),
                    on_click: std::rc::Rc::new(move |_, cx| {
                        me.update(cx, |s, cx| {
                            if let Some(prev) = s.before_preset.take() {
                                s.roles = prev;
                                s.open_role = None;
                                cx.notify();
                            }
                        })
                        .ok();
                    }),
                }),
                ..ToastInput::new(i.t("orch.presetRestored"))
            },
            cx,
        );
    }

    fn close_picker(&mut self, cx: &mut Context<Self>) {
        self.mp_role = None;
        self.mp.update(cx, |p, cx| p.close(cx));
    }

    /// Buka pemilih model untuk peran `ix` (atau tutup bila sudah terbuka untuk peran itu).
    fn toggle_picker(&mut self, ix: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.mp_role == Some(ix) && self.mp.read(cx).open {
            self.close_picker(cx);
            return;
        }
        let Some(r) = self.roles.get(ix) else { return };
        let (cur, var, models) = (r.role.model_ref(), r.role.variant.clone(), self.models.clone());
        self.mp_role = Some(ix);
        self.mp.update(cx, |p, cx| {
            p.models = models;
            p.current = cur;
            p.variant = var;
            p.show(w, cx);
        });
    }

    fn on_model_picked(&mut self, e: &ModelPickerEvent, cx: &mut Context<Self>) {
        let Some(ix) = self.mp_role else { return };
        match e {
            ModelPickerEvent::Model(m) => {
                let vars = m.as_ref().and_then(|m| self.models.iter().find(|x| x.provider_id == m.provider_id && x.model_id == m.model_id)).map(|x| x.variants.clone()).unwrap_or_default();
                if let Some(r) = self.roles.get_mut(ix) {
                    let (p, id) = m.as_ref().map(|m| (m.provider_id.clone(), m.model_id.clone())).unwrap_or_default();
                    r.role.provider_id = p;
                    r.role.model_id = id;
                    // Penalaran yang tidak dikenal model baru (atau model warisan) dikembalikan ke bawaan.
                    if m.is_none() || r.role.variant.as_ref().is_some_and(|v| !vars.contains(v)) {
                        r.role.variant = None;
                    }
                }
            }
            ModelPickerEvent::Variant(v) => {
                if let Some(r) = self.roles.get_mut(ix) {
                    r.role.variant = v.clone();
                }
            }
            ModelPickerEvent::Closed => self.mp_role = None,
        }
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
            role,
        });
        self.open_role = Some(self.roles.len() - 1);
        cx.notify();
    }

    fn remove_role(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix >= self.roles.len() {
            return;
        }
        self.close_picker(cx);
        let r = self.roles.remove(ix);
        let name = r.name.read(cx).text().to_string();
        self.removed = Some((ix, r));
        self.open_role = None;
        self.name_err = None;
        let i = cx.global::<I18n>().clone();
        let me = cx.entity().downgrade();
        Toasts::show(
            ToastInput {
                action: Some(crate::ui::ToastAction {
                    label: i.t("ui.undo").into(),
                    on_click: std::rc::Rc::new(move |_, cx| {
                        me.update(cx, |s, cx| {
                            if let Some((ix, r)) = s.removed.take() {
                                let ix = ix.min(s.roles.len());
                                s.roles.insert(ix, r);
                                cx.notify();
                            }
                        })
                        .ok();
                    }),
                }),
                ..ToastInput::new(i.tp("orch.role.removed", &[("name", &name)]))
            },
            cx,
        );
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let mut roster = Vec::with_capacity(self.roles.len());
        for r in &self.roles {
            let mut role = r.role.clone();
            role.name = r.name.read(cx).text().trim().to_string();
            if role.name.is_empty() {
                let ix = roster.len();
                self.name_err = Some(ix);
                self.open_role = Some(ix);
                cx.notify();
                return;
            }
            role.description = r.desc.read(cx).text().trim().to_string();
            role.instructions = r.instr.read(cx).text().trim().to_string();
            roster.push(role);
        }
        let mut cfg = self.cfg.clone();
        cfg.roster = roster;
        let pid = self.project.clone();
        OrchestratorStore::global(cx).update(cx, |o, cx| o.set_config(&pid, cfg, cx));
        cx.emit(OrchClosed);
    }

    /// Satu baris peran di kartu "Tim agent": nama · model · sakelar aktif · × saat hover; klik baris = buka form.
    fn role_row(&self, t: &Theme, i: &I18n, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let r = &self.roles[ix];
        let open = self.open_role == Some(ix);
        let name = r.name.read(cx).text().to_string();
        let model_opt = r.role.model_ref().and_then(|m| self.models.iter().find(|x| x.provider_id == m.provider_id && x.model_id == m.model_id).cloned());
        let model_label = match (r.role.model_ref(), &model_opt) {
            (Some(_), Some(x)) => x.name.clone(),
            (Some(m), None) => m.model_id,
            (None, _) => i.t("orch.model.inherit"),
        };
        let model_label = match r.role.variant.as_deref().filter(|v| !v.is_empty()) {
            Some(v) => format!("{model_label} · {v}"),
            None => model_label,
        };
        // Subjudul = fungsi peran (kapan dipanggil); model tampil kecil di samping nama.
        let desc = r.desc.read(cx).text().split_whitespace().collect::<Vec<_>>().join(" ");
        let gid = SharedString::from(format!("orr-g-{ix}"));
        let me = cx.entity().downgrade();
        let head = div()
            .id(SharedString::from(format!("orr-h-{ix}")))
            .group(gid.clone())
            .flex()
            .items_center()
            .gap(t.space(3))
            .px(t.space(4))
            .min_h(t.rem(3.25))
            .cursor_pointer()
            .on_click(cx.listener(move |s, _, _, cx| {
                s.open_role = if s.open_role == Some(ix) { None } else { Some(ix) };
                cx.notify();
            }))
            .child(icon(if open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm).color(t.colors.fg_muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(t.space(2))
                            .min_w_0()
                            .child(div().flex_none().text_color(if r.role.enabled { t.colors.fg } else { t.colors.fg_muted }).child(if name.trim().is_empty() { i.t("orch.role.unnamed") } else { name.clone() }))
                            .child(div().min_w_0().truncate().small(t).text_color(t.colors.fg_subtle).child(model_label.clone())),
                    )
                    .when(!desc.is_empty(), |d| d.child(div().truncate().small(t).text_color(t.colors.fg_muted).child(desc))),
            )
            .child(div().opacity(0.).group_hover(gid, |d| d.opacity(1.)).child(icon_button(SharedString::from(format!("orr-del-{ix}")), "close", i.tp("orch.role.remove", &[("name", &name)])).variant(ButtonVariant::Ghost).on_click(cx.listener(move |s, _, _, cx| {
                cx.stop_propagation();
                s.remove_role(ix, cx);
            }))))
            .child(div().on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(switch(SharedString::from(format!("orr-en-{ix}")), "", r.role.enabled).on_change({
                let me = me.clone();
                move |v, _, cx| {
                    me.update(cx, |s, cx| {
                        if let Some(r) = s.roles.get_mut(ix) {
                            r.role.enabled = v;
                        }
                        cx.notify();
                    })
                    .ok();
                }
            })));
        let mut col = div().flex().flex_col().child(head);
        if open {
            let mp_open = self.mp_role == Some(ix) && self.mp.read(cx).open;
            let vh = self.vh;
            let model_btn = div()
                .relative()
                .w_full()
                .child(
                    button(SharedString::from(format!("orr-model-{ix}")))
                        .variant(ButtonVariant::Outline)
                        .full_width(true)
                        .pressed(mp_open)
                        .child(match &model_opt {
                            Some(m) => crate::shell::widgets::model_logo(t, cx, Some(&m.provider_id), Some(&m.model_id), &m.provider_name, false, &format!("orr-ml-{ix}")).into_any_element(),
                            None => icon("link").size(IconSize::Sm).color(t.colors.fg_muted).into_any_element(),
                        })
                        .child(div().flex_1().min_w_0().truncate().text_left().child(model_label.clone()))
                        .child(icon("chevrons_up_down").size(IconSize::Sm).color(t.colors.fg_muted))
                        .on_click(cx.listener(move |s, _, w, cx| s.toggle_picker(ix, w, cx))),
                )
                .children(if self.mp_role == Some(ix) { self.mp.update(cx, |p, cx| p.overlay(false, vh, cx)) } else { None });
            let mut perm_items: Vec<(SharedString, SharedString)> = vec![("".into(), i.t("orch.perm.default").into())];
            for m in crate::core::composer::PERMISSION_MODES {
                perm_items.push((m.into(), i.t(&format!("chat.mode.{m}")).into()));
            }
            let perm_sel = select(SharedString::from(format!("orr-perm-{ix}")), perm_items, r.role.permission_mode.clone().unwrap_or_default()).on_change({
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
            let me = cx.entity().downgrade();
            let iso_sel = select(SharedString::from(format!("orr-iso-{ix}")), iso_items, r.role.isolation.as_str()).on_change(move |v, _, cx| {
                me.update(cx, |s, cx| {
                    if let Some(r) = s.roles.get_mut(ix) {
                        r.role.isolation = Isolation::parse_str(&v).unwrap_or_default();
                    }
                    cx.notify();
                })
                .ok();
            });
            // Form: baris label kiri + kontrol kanan; teks panjang (deskripsi, instruksi) selebar penuh di bawah labelnya.
            let fld = |label: String, hint: Option<String>, ctl: AnyElement| {
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(4))
                    .child(div().flex_1().min_w_0().flex().flex_col().child(label).children(hint.map(|h| div().small(t).text_color(t.colors.fg_muted).child(h))))
                    .child(div().w(t.rem(15.)).flex_none().child(ctl))
            };
            let full = |label: String, hint: String, ctl: AnyElement| div().flex().flex_col().gap(t.space(1)).child(label).child(div().small(t).text_color(t.colors.fg_muted).child(hint)).child(ctl);
            let err = self.name_err == Some(ix) && name.trim().is_empty();
            col = col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(4))
                    .pl(t.rem(2.75))
                    .pr(t.space(4))
                    .pt(t.space(1))
                    .pb(t.space(4))
                    .child(div().flex().flex_col().gap(t.space(1)).child(fld(i.t("orch.role.name"), None, r.name.clone().into_any_element())).when(err, |d| d.child(div().small(t).text_color(t.colors.danger).text_right().child(i.t("orch.err.emptyName")))))
                    .child(fld(i.t("orch.role.model"), Some(i.t("orch.role.modelHint")), model_btn.into_any_element()))
                    .child(fld(i.t("orch.role.perm"), Some(i.t("orch.role.permHint")), perm_sel.into_any_element()))
                    .child(fld(i.t("orch.role.iso"), Some(i.t("orch.role.isoHint")), iso_sel.into_any_element()))
                    .child(full(i.t("orch.role.desc"), i.t("orch.role.descHint"), div().max_h(t.rem(6.)).child(r.desc.clone()).into_any_element()))
                    .child(full(i.t("orch.role.instr"), i.t("orch.role.instrHint"), div().max_h(t.rem(12.)).child(r.instr.clone()).into_any_element())),
            );
        }
        col.into_any_element()
    }
}

impl Render for OrchestratorDialog {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.vh = w.viewport_size().height;
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let orch = self.cfg.mode == ProjectMode::Orchestrator;
        let me = cx.entity().downgrade();
        let mode = switch("orch-mode", "", orch).on_change({
            let me = me.clone();
            move |v, _, cx| {
                me.update(cx, |s, cx| {
                    s.cfg.mode = if v { ProjectMode::Orchestrator } else { ProjectMode::Single };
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
        let any = switch("orch-any", "", self.cfg.allow_any_model).on_change(move |v, _, cx| {
            me.update(cx, |s, cx| {
                s.cfg.allow_any_model = v;
                cx.notify();
            })
            .ok();
        });
        // v2: grup "Mode" (baris kartu) lalu grup "Tim agent" (kartu daftar dengan aksi di judul).
        // Saat mati, pengaturan lain tidak berpengaruh apa-apa: disembunyikan agar tidak terkesan sudah berlaku.
        let mut mode_rows = vec![crate::ui::settings_row(&t, i.t("orch.enable"), Some(i.t("orch.enableDesc").into()), mode, None)];
        if orch {
            mode_rows.push(crate::ui::settings_row(&t, i.t("orch.maxParallel"), Some(i.t("orch.maxParallelDesc").into()), par, None));
            mode_rows.push(crate::ui::settings_row(&t, i.t("orch.anyModelTitle"), Some(i.t("orch.anyModelDesc").into()), any, None));
        }
        let active = self.roles.iter().filter(|r| r.role.enabled).count();
        let team_head = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(1))
            .mb(t.space(2))
            .child(div().flex_1().flex().flex_col().gap(t.rem(0.125)).child(div().typo(&t, crate::theme::H3).child(i.tp("orch.rosterActive", &[("on", &active.to_string()), ("n", &self.roles.len().to_string())]))).child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("orch.rosterDesc"))))
            .child(button("orch-preset").label(i.t("orch.restorePreset")).variant(ButtonVariant::Ghost).leading_icon("undo").on_click(cx.listener(|s, _, _, cx| s.restore_preset(cx))))
            .child(button("orch-add").label(i.t("orch.addRole")).variant(ButtonVariant::Outline).leading_icon("plus").on_click(cx.listener(|s, _, _, cx| s.add_role(cx))));
        let mut team: Vec<AnyElement> = vec![];
        if self.roles.is_empty() {
            team.push(div().px(t.space(4)).py(t.space(3)).text_color(t.colors.fg_muted).child(i.t("orch.rosterEmpty")).into_any_element());
        }
        for ix in 0..self.roles.len() {
            team.push(self.role_row(&t, &i, ix, cx));
        }
        let body = div()
            .flex()
            .flex_col()
            .child(crate::ui::settings_group(&t, i.t("orch.mode.group"), None, mode_rows))
            .when(orch, |d| d.child(team_head).child(crate::ui::settings_group(&t, "", None, team)));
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
