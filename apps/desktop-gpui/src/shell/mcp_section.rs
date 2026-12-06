//! Pengaturan → Plugins: kelola server MCP milik pengguna (`core::mcp_user`). Tambah/ubah lewat formulir inline,
//! nyalakan/matikan dengan sakelar, hapus dengan konfirmasi. Perubahan berlaku setelah engine dimulai ulang.
use crate::core::mcp_user::{self, McpServer};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{button, icon_button, switch, ButtonVariant, ControlSize, TextInput, ToastInput, ToastTone, Toasts, TypeExt};
use gpui::{div, prelude::*, Context, Entity, IntoElement, SharedString, Window};

struct Form {
    /// Indeks server yang diubah; `None` = tambah baru.
    ix: Option<usize>,
    name: Entity<TextInput>,
    target: Entity<TextInput>,
    error: Option<String>,
}

pub struct McpSection {
    servers: Vec<McpServer>,
    form: Option<Form>,
    confirm_remove: Option<usize>,
    dirty: bool,
}

fn input(cx: &mut Context<McpSection>, ph: String, val: &str) -> Entity<TextInput> {
    let v = val.to_string();
    cx.new(|cx| {
        let mut ti = TextInput::new(cx, ph);
        ti.size = ControlSize::Sm;
        ti.set_text(v, cx);
        ti
    })
}

/// "Perintah atau URL" → (perintah, url). Argumen dipisah spasi; tanda kutip ganda menyatukan argumen berspasi.
pub fn parse_target(s: &str) -> (Vec<String>, Option<String>) {
    let s = s.trim();
    if s.starts_with("http://") || s.starts_with("https://") {
        return (Vec::new(), Some(s.to_string()));
    }
    let (mut out, mut cur, mut quoted) = (Vec::new(), String::new(), false);
    for c in s.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    (out, None)
}

fn target_text(s: &McpServer) -> String {
    s.url.clone().unwrap_or_else(|| s.command.iter().map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a.clone() }).collect::<Vec<_>>().join(" "))
}

impl McpSection {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { servers: mcp_user::load(&crate::core::services::app_data_dir()), form: None, confirm_remove: None, dirty: false }
    }

    fn persist(&mut self, cx: &mut Context<Self>) {
        match mcp_user::save(&crate::core::services::app_data_dir(), &self.servers) {
            Ok(()) => self.dirty = true,
            Err(e) => {
                Toasts::show(ToastInput { title: e.into(), description: None, tone: ToastTone::Danger, timeout_ms: None, action: None }, cx);
            }
        }
        cx.notify();
    }

    fn open_form(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        let i = cx.global::<I18n>().clone();
        let cur = ix.and_then(|k| self.servers.get(k)).cloned().unwrap_or_default();
        let target = target_text(&cur);
        self.form = Some(Form { ix, name: input(cx, i.t("mcp.namePlaceholder"), &cur.name), target: input(cx, i.t("mcp.targetPlaceholder"), &target), error: None });
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(f) = &self.form else { return };
        let i = cx.global::<I18n>().clone();
        let name = f.name.read(cx).text().trim().to_string();
        let (command, url) = parse_target(&f.target.read(cx).text());
        let enabled = f.ix.and_then(|k| self.servers.get(k)).is_none_or(|s| s.enabled);
        let sv = McpServer { name: name.clone(), command, url, enabled };
        let dup = self.servers.iter().enumerate().any(|(k, s)| Some(k) != f.ix && s.name.eq_ignore_ascii_case(&name));
        let err = if !mcp_user::valid(&sv) { Some(i.t("mcp.invalid")) } else if dup { Some(i.t("mcp.duplicate")) } else { None };
        if let Some(e) = err {
            if let Some(f) = &mut self.form {
                f.error = Some(e);
            }
            cx.notify();
            return;
        }
        match f.ix {
            Some(k) if k < self.servers.len() => self.servers[k] = sv,
            _ => self.servers.push(sv),
        }
        self.form = None;
        self.persist(cx);
    }

    fn render_form(&self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let f = self.form.as_ref()?;
        let field = |label: String, hint: String, el: Entity<TextInput>| div().flex().flex_col().gap(t.space(1)).child(div().small(t).child(label)).child(el).child(div().small(t).text_color(t.colors.fg_muted).child(hint));
        Some(
            crate::ui::surface(t, crate::ui::SurfaceKind::Card)
                .flex()
                .flex_col()
                .gap(t.space(3))
                .p(t.space(4))
                .child(div().typo(t, crate::theme::H3).child(i.t(if f.ix.is_some() { "mcp.editTitle" } else { "mcp.addTitle" })))
                .child(field(i.t("mcp.name"), i.t("mcp.nameHint"), f.name.clone()))
                .child(field(i.t("mcp.target"), i.t("mcp.targetHint"), f.target.clone()))
                .children(f.error.clone().map(|e| div().small(t).text_color(t.colors.danger).child(e)))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(t.space(2))
                        .child(button("mcp-cancel").label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| {
                            s.form = None;
                            cx.notify();
                        })))
                        .child(button("mcp-save").label(i.t("mcp.save")).variant(ButtonVariant::Solid).on_click(cx.listener(|s, _, _, cx| s.save(cx)))),
                )
                .into_any_element(),
        )
    }
}

impl Render for McpSection {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let mut rows: Vec<gpui::AnyElement> = vec![crate::ui::settings_row(&t, "Zandor", Some(i.t("plugins.zandorDesc").into()), switch("mcp-zandor", "Zandor", true).disabled(true), None)];
        let me = cx.entity().downgrade();
        for (k, s) in self.servers.iter().enumerate() {
            let valid = mcp_user::valid(s);
            let desc = if valid { target_text(s) } else { i.t("plugins.invalid") };
            let confirming = self.confirm_remove == Some(k);
            let control = if confirming {
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("mcp.removeConfirm")))
                    .child(button(SharedString::from(format!("mcp-rn-{k}"))).size(ControlSize::Sm).label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| {
                        s.confirm_remove = None;
                        cx.notify();
                    })))
                    .child(button(SharedString::from(format!("mcp-ry-{k}"))).size(ControlSize::Sm).variant(ButtonVariant::Danger).label(i.t("mcp.remove")).on_click(cx.listener(move |s, _, _, cx| {
                        s.confirm_remove = None;
                        if k < s.servers.len() {
                            s.servers.remove(k);
                        }
                        s.persist(cx);
                    })))
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .child(icon_button(SharedString::from(format!("mcp-e-{k}")), "edit", i.t("mcp.edit")).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click(cx.listener(move |s, _, _, cx| s.open_form(Some(k), cx))))
                    .child(icon_button(SharedString::from(format!("mcp-x-{k}")), "close", i.t("mcp.remove")).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click(cx.listener(move |s, _, _, cx| {
                        s.confirm_remove = Some(k);
                        cx.notify();
                    })))
                    .child(switch(SharedString::from(format!("mcp-s-{k}")), s.name.clone(), s.enabled && valid).disabled(!valid).on_change({
                        let me = me.clone();
                        move |on, _, cx| {
                            me.update(cx, |s, cx| {
                                if let Some(x) = s.servers.get_mut(k) {
                                    x.enabled = on;
                                }
                                s.persist(cx);
                            })
                            .ok();
                        }
                    }))
                    .into_any_element()
            };
            rows.push(crate::ui::settings_row(&t, s.name.clone(), Some(desc.into()), control, None));
        }
        let head = div()
            .flex()
            .items_start()
            .gap(t.space(2))
            .mb(t.space(2))
            .child(div().flex_1().min_w_0().flex().flex_col().gap(t.rem(0.125)).child(div().typo(&t, crate::theme::H3).child(i.t("settings.plugins"))).child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("mcp.intro"))))
            .when(self.dirty, |d| {
                d.child(button("mcp-apply").leading_icon("refresh").label(i.t("plugins.apply")).on_click(cx.listener(|s, _, _, cx| {
                    crate::core::services::EngineStatus::global(cx).read(cx).restart();
                    s.dirty = false;
                    cx.notify();
                })))
            })
            .when(self.form.is_none(), |d| d.child(button("mcp-add").leading_icon("plus").label(i.t("mcp.add")).variant(ButtonVariant::Solid).on_click(cx.listener(|s, _, _, cx| s.open_form(None, cx)))));
        div()
            .flex()
            .flex_col()
            .child(head)
            .children(self.render_form(&t, &i, cx).map(|f| div().mb(t.space(4)).child(f)))
            .child(crate::ui::settings_group(&t, "", None, rows))
            .child(div().mt(t.space(2)).px(t.space(1)).small(&t).text_color(t.colors.fg_muted).child(i.t("mcp.applyNote")))
            .pb(t.rem(rem::SPACE[2]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn urai_target() {
        assert_eq!(parse_target(" https://a.b/mcp "), (vec![], Some("https://a.b/mcp".into())));
        assert_eq!(parse_target("npx -y \"C:\\Program Files\\x\" ."), (vec!["npx".into(), "-y".into(), "C:\\Program Files\\x".into(), ".".into()], None));
        let s = McpServer { name: "a".into(), command: vec!["npx".into(), "a b".into()], url: None, enabled: true };
        assert_eq!(parse_target(&target_text(&s)).0, s.command);
    }
}
