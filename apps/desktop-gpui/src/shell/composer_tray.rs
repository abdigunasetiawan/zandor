//! Baki di bawah composer (desain Labs → Composer, variasi 05): konteks kerja (folder, branch/repo) di kiri dan tab
//! mode kerja Grill me / Plan / Build di kanan. Plus kartu tindak lanjut mode (Lanjut ke Plan / Jalankan rencana).
use super::ChatPanel;
use crate::core::work_mode::{WorkMode, ALL, RUN_PLAN_PROMPT, TO_PLAN_PROMPT};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{button, icon, tabs, ButtonVariant, ControlSize, IconSize, TabItem, TypeExt};
use gpui::{div, prelude::*, AnyElement, Context, SharedString};

impl ChatPanel {
    /// Baki menempel di bawah kartu composer: lebih sempit (menjorok 1rem), latar chrome, garis soft tanpa sisi atas.
    pub(super) fn composer_tray(&mut self, t: &Theme, i: &I18n, sid: Option<String>, cx: &mut Context<Self>) -> AnyElement {
        let mode = self.chat.read(cx).work_mode(sid.as_deref());
        let scope = self.session_scope(t, i, true, cx);
        let chat = self.chat.clone();
        let items = ALL.iter().map(|m| TabItem { value: m.id().into(), label: i.t(m.label_key()).into(), icon: Some(m.icon()), disabled: false }).collect();
        let mode_tabs = div()
            .flex_none()
            .id("workmode-tabs")
            .tooltip(crate::ui::tooltip::text_tooltip(i.t("workmode.tip").into()))
            .child(tabs("workmode", items, SharedString::from(mode.id())).compact(true).on_change(move |v, _, cx| {
                let sid = sid.clone();
                chat.update(cx, |c, cx| c.set_work_mode(sid.as_deref(), WorkMode::parse(&v), cx));
            }));
        div()
            .mx(t.rem(1.))
            .mt(-t.space(2))
            .flex()
            .items_center()
            .gap(t.space(2))
            .pl(t.space(2))
            .pr(t.space(3))
            .py(t.space(2))
            .bg(t.colors.chrome)
            .border_1()
            .border_t_0()
            .border_color(t.colors.border_soft)
            .rounded_b(t.rem(rem::RADIUS_LG))
            .child(div().flex_1().min_w_0().overflow_hidden().child(scope))
            .child(mode_tabs)
            .into_any_element()
    }

    /// Shift+Tab di composer: putar mode Grill me → Plan → Build.
    pub(super) fn cycle_work_mode(&mut self, cx: &mut Context<Self>) {
        let sid = self.current(cx).map(|c| c.1);
        self.chat.update(cx, |c, cx| {
            let m = c.work_mode(sid.as_deref()).next();
            c.set_work_mode(sid.as_deref(), m, cx);
        });
    }

    /// Kartu tindak lanjut setelah giliran selesai dalam mode Grill me / Plan.
    pub(super) fn work_mode_followup(&mut self, t: &Theme, i: &I18n, sid: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let chat = self.chat.read(cx);
        let mode = chat.work_mode(Some(sid));
        if mode == WorkMode::Build {
            return None;
        }
        let st = chat.sessions.get(sid)?;
        if st.busy() || st.error.is_some() {
            return None;
        }
        let last = st.visible().last()?;
        if last.info.role != crate::core::types::Role::Assistant || last.info.completed.is_none() {
            return None;
        }
        let (title, desc) = match mode {
            WorkMode::Grill => (i.t("workmode.followGrill"), i.t("workmode.followGrillDesc")),
            _ => (i.t("workmode.followPlan"), i.t("workmode.followPlanDesc")),
        };
        let go = |id: &'static str, label: String, ic: &'static str, solid: bool, next: WorkMode, prompt: Option<&'static str>| {
            let sid = sid.to_string();
            button(id)
                .size(ControlSize::Sm)
                .variant(if solid { ButtonVariant::Solid } else { ButtonVariant::Outline })
                .leading_icon(ic)
                .label(label)
                .on_click(cx.listener(move |me, _, _, cx| {
                    let sid = sid.clone();
                    me.chat.update(cx, |c, cx| {
                        c.set_work_mode(Some(&sid), next, cx);
                        if let Some(p) = prompt {
                            c.send_with(&sid, p.to_string(), Vec::new(), cx);
                        }
                    });
                }))
        };
        let actions = match mode {
            WorkMode::Grill => div().flex().gap(t.space(2)).child(go("wm-to-build", i.t("workmode.skipToBuild"), "hammer", false, WorkMode::Build, None)).child(go("wm-to-plan", i.t("workmode.toPlan"), "list_checks", true, WorkMode::Plan, Some(TO_PLAN_PROMPT))),
            _ => div().flex().gap(t.space(2)).child(go("wm-ask", i.t("workmode.askMore"), "chat", false, WorkMode::Grill, None)).child(go("wm-run", i.t("workmode.runPlan"), "play", true, WorkMode::Build, Some(RUN_PLAN_PROMPT))),
        };
        Some(
            crate::ui::surface(t, crate::ui::SurfaceKind::Composer)
                .flex()
                .items_center()
                .gap(t.space(3))
                .px(t.space(3))
                .py(t.space(2))
                .child(icon(mode.icon()).size(IconSize::Sm).color(t.colors.fg_muted))
                .child(div().flex().flex_col().flex_1().min_w_0().child(div().text_color(t.colors.fg).child(title)).child(div().small(t).text_color(t.colors.fg_muted).child(desc)))
                .child(actions)
                .into_any_element(),
        )
    }
}
