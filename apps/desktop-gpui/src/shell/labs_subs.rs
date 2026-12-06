//! Labs → Langganan: desain alur langkah "Langganan" di tur pengenalan bila CLI agent belum terpasang.
//! Simulasi (berlabel jujur): semua agent dianggap belum terpasang; tombol Pasang/Masuk hanya memajukan keadaan,
//! tanpa menjalankan perintah sungguhan. Alur per agent: Pasang CLI → Masuk dengan akun langganan → Siap.
use crate::i18n::I18n;
use crate::theme::{Theme, H2};
use crate::ui::{badge, button, icon, settings_group, spinner, BadgeTone, ButtonVariant, ControlSize, IconSize, TypeExt};
use gpui::{div, prelude::*, AnyElement, App, IntoElement, SharedString, Window};
use std::rc::Rc;

/// Keadaan simulasi satu agent.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Sim {
    #[default]
    NoCli,
    Installing,
    NeedLogin,
    LoggingIn,
    Ready,
}

/// (id agent, nama, kunci i18n langganan, perintah pasang Windows, perintah login).
pub const AGENTS: [(&str, &str, &str, &str, &str); 3] = [
    ("claude", "Claude Code", "labs.subs.plan.claude", "irm https://claude.ai/install.ps1 | iex", "claude auth login"),
    ("codex", "Codex", "labs.subs.plan.codex", "npm install -g @openai/codex", "codex login"),
    ("antigravity", "Gemini (Antigravity)", "labs.subs.plan.antigravity", "antigravity.google/download", "agy acp --login"),
];

pub type OnAct = Rc<dyn Fn(&'static str, &mut Window, &mut App)>;

fn step(t: &Theme, n: usize, label: String, done: bool, now: bool) -> AnyElement {
    let mark = if done {
        icon("check").size(IconSize::Sm).color(t.colors.success).into_any_element()
    } else {
        div().small(t).text_color(if now { t.colors.fg } else { t.colors.fg_muted }).child(format!("{n}.")).into_any_element()
    };
    div()
        .flex()
        .items_center()
        .gap(t.space(1))
        .small(t)
        .text_color(if now { t.colors.fg } else { t.colors.fg_muted })
        .child(mark)
        .child(label)
        .into_any_element()
}

fn row(t: &Theme, i: &I18n, cx: &App, n: usize, sim: Sim, on: &OnAct) -> AnyElement {
    let (id, name, plan, install_cmd, login_cmd) = AGENTS[n];
    let (tone, label) = match sim {
        Sim::NoCli => (BadgeTone::Outline, i.t("labs.subs.status.noCli")),
        Sim::Installing => (BadgeTone::Neutral, i.t("labs.subs.status.installing")),
        Sim::NeedLogin => (BadgeTone::Warning, i.t("acp.status.login")),
        Sim::LoggingIn => (BadgeTone::Neutral, i.t("acp.acc.waiting")),
        Sim::Ready => (BadgeTone::Success, i.t("labs.subs.status.ready")),
    };
    let busy = matches!(sim, Sim::Installing | Sim::LoggingIn);
    let act = |key: &str, tip: String, solid: bool| {
        let on = on.clone();
        button(SharedString::from(format!("subs-act-{id}")))
            .size(ControlSize::Sm)
            .variant(if solid { ButtonVariant::Solid } else { ButtonVariant::Outline })
            .label(i.t(key))
            .tooltip_text(tip)
            .on_click(move |_, w, cx| on(id, w, cx))
            .into_any_element()
    };
    let action: AnyElement = match sim {
        Sim::NoCli => act("labs.subs.install", i.tp("labs.subs.installTip", &[("cmd", install_cmd)]), true),
        Sim::NeedLogin => act("acp.acc.login", i.tp("acp.copyLogin", &[("cmd", login_cmd)]), true),
        Sim::Ready => act("labs.subs.reset", i.t("labs.subs.resetTip"), false),
        _ => spinner(IconSize::Sm).into_any_element(),
    };
    let after_install = !matches!(sim, Sim::NoCli | Sim::Installing);
    let steps = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(t.space(3))
        .child(step(t, 1, i.t("labs.subs.step.install"), after_install, !after_install))
        .child(step(t, 2, i.t("labs.subs.step.login"), sim == Sim::Ready, after_install && sim != Sim::Ready))
        .child(step(t, 3, i.t("labs.subs.step.ready"), sim == Sim::Ready, false));
    div()
        .flex()
        .flex_col()
        .gap(t.space(2))
        .px(t.space(4))
        .py(t.space(3))
        .child(
            div()
                .flex()
                .items_center()
                .gap(t.space(2))
                .child(super::widgets::model_logo(t, cx, Some(&format!("acp-{id}")), None, name, busy, &format!("subs-logo-{id}")))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().truncate().child(name))
                        .child(div().small(t).text_color(t.colors.fg_muted).truncate().child(i.t(plan))),
                )
                .child(badge(label).tone(tone))
                .child(action),
        )
        .child(steps)
        .into_any_element()
}

pub fn view(t: &Theme, i: &I18n, cx: &App, sims: &[Sim; 3], on: OnAct) -> AnyElement {
    let rows = (0..AGENTS.len()).map(|n| row(t, i, cx, n, sims[n], &on)).collect();
    div()
        .flex()
        .flex_col()
        .gap(t.space(4))
        .max_w(t.rem(40.))
        .child(div().flex().items_center().gap(t.space(2)).child(div().typo(t, H2).child(i.t("labs.page.subs"))).child(badge(i.t("labs.subs.sim")).tone(BadgeTone::Outline)))
        .child(div().small(t).text_color(t.colors.fg_muted).child(i.t("labs.subs.desc")))
        .child(settings_group(t, i.t("onb.provider.agents"), Some(i.t("labs.subs.groupDesc").into()), rows))
        .child(div().small(t).text_color(t.colors.fg_muted).child(i.t("labs.subs.note")))
        .into_any_element()
}
