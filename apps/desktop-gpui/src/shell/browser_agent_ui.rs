//! Tampilan browser agent (logika di `browser_agent.rs`): dialog konfirmasi aksi berisiko (`ActionAsk`) dan bagian
//! Pengaturan "Domain browser agent" + "Rahasia browser agent". Nilai rahasia tidak pernah dibaca/ditampilkan di sini.
use super::browser_agent as ba;
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{button, dialog, icon_button, settings_group, ButtonVariant, ControlSize, InputChanged, InputSubmit, TextInput, TypeExt};
use gpui::{div, prelude::*, AnyElement, Context, Entity, IntoElement, SharedString, Window};

/// Jawab permintaan aksi yang sedang tampil lalu tutup dialognya.
pub fn answer_action(ok: bool, cx: &mut gpui::App) {
    if let Some(p) = cx.try_global::<ba::ActionAsk>().and_then(|a| a.0.clone()) {
        p.answer(ok);
    }
    cx.set_global(ba::ActionAsk(None));
}

/// Ada dialog konfirmasi aksi yang menunggu? (dipakai Root untuk Esc = tolak).
pub fn action_pending(cx: &gpui::App) -> bool {
    cx.try_global::<ba::ActionAsk>().is_some_and(|a| a.0.is_some())
}

/// Dialog konfirmasi aksi berisiko / mode "tiap aksi". `None` bila tidak ada permintaan.
/// "Tolak" adalah aksi utama yang aman (tombol solid); klik latar & Esc juga menolak.
pub fn action_dialog(t: &Theme, cx: &mut Context<super::root::Root>) -> Option<AnyElement> {
    let p = cx.try_global::<ba::ActionAsk>()?.0.clone()?;
    let i = cx.global::<I18n>().clone();
    let fact = |label: String, value: String| {
        div()
            .flex()
            .gap(t.space(2))
            .child(div().w(t.rem(6.)).flex_none().small(t).text_color(t.colors.fg_muted).child(label))
            .child(div().flex_1().min_w_0().child(value))
    };
    let mut facts = div()
        .flex()
        .flex_col()
        .gap(t.space(1))
        .p(t.space(3))
        .rounded(t.rem(rem::RADIUS_LG))
        .bg(t.colors.hover)
        .child(fact(i.t("bact.host"), p.host.clone()))
        .child(fact(i.t("bact.action"), p.action.clone()));
    if !p.summary.is_empty() {
        facts = facts.child(fact(i.t("bact.summary"), p.summary.clone()));
    }
    let reason = (!p.reason.is_empty()).then(|| {
        div().flex().flex_col().gap(t.space(1)).child(div().typo(t, crate::theme::LABEL).child(i.t("bact.reason"))).child(div().text_color(t.colors.fg_muted).child(p.reason.clone()))
    });
    let mut d = dialog(i.tp("bact.title", &[("host", &p.host)])).description(i.t("bact.body")).child(facts);
    if let Some(r) = reason {
        d = d.child(r);
    }
    Some(
        d.child(div().small(t).text_color(t.colors.fg_subtle).child(i.t("bact.escHint")))
            .on_dismiss(|_, _, cx| answer_action(false, cx))
            .footer(
                div()
                    .flex()
                    .justify_end()
                    .gap(t.space(2))
                    .child(button("bact-allow").label(i.t("bact.allow")).variant(ButtonVariant::Ghost).on_click(|_, _, cx| answer_action(true, cx)))
                    .child(button("bact-deny").label(i.t("bact.deny")).variant(ButtonVariant::Solid).on_click(|_, _, cx| answer_action(false, cx))),
            )
            .into_any_element(),
    )
}

// ---------- Pengaturan: domain & rahasia ----------

pub struct BrowserAgentSection {
    domain: Entity<TextInput>,
    domain_err: Option<String>,
    secret_name: Entity<TextInput>,
    secret_value: Entity<TextInput>,
    secret_err: Option<String>,
}

fn input(cx: &mut Context<BrowserAgentSection>, ph: String, masked: bool) -> Entity<TextInput> {
    cx.new(|cx| {
        let mut ti = TextInput::new(cx, ph);
        ti.size = ControlSize::Sm;
        ti.masked = masked;
        ti
    })
}

impl BrowserAgentSection {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let i = cx.global::<I18n>().clone();
        let domain = input(cx, i.t("bset.domainPlaceholder"), false);
        let secret_name = input(cx, i.t("bset.secretNamePlaceholder"), false);
        let secret_value = input(cx, i.t("bset.secretValuePlaceholder"), true);
        cx.subscribe(&domain, |s, _, _: &InputSubmit, cx| s.add_domain(cx)).detach();
        cx.subscribe(&secret_value, |s, _, _: &InputSubmit, cx| s.add_secret(cx)).detach();
        // Daftar domain sesi/selalu berubah saat kartu izin dijawab (PermAsk di-set None) → render ulang.
        cx.observe_global::<ba::PermAsk>(|_, cx| cx.notify()).detach();
        // Pesan error lama hilang begitu isian diubah.
        cx.subscribe(&domain, |s, _, _: &InputChanged, cx| {
            if s.domain_err.take().is_some() {
                cx.notify();
            }
        })
        .detach();
        for e in [&secret_name, &secret_value] {
            cx.subscribe(e, |s, _, _: &InputChanged, cx| {
                if s.secret_err.take().is_some() {
                    cx.notify();
                }
            })
            .detach();
        }
        Self { domain, domain_err: None, secret_name, secret_value, secret_err: None }
    }

    fn add_domain(&mut self, cx: &mut Context<Self>) {
        let v = self.domain.read(cx).text().trim().to_string();
        match ba::add_always(&v) {
            Ok(()) => {
                self.domain_err = None;
                self.domain.update(cx, |d, cx| d.set_text("", cx));
            }
            Err(e) => self.domain_err = Some(e),
        }
        cx.notify();
    }

    fn add_secret(&mut self, cx: &mut Context<Self>) {
        let n = self.secret_name.read(cx).text().trim().to_string();
        let v = self.secret_value.read(cx).text().to_string();
        match ba::set_secret(&n, &v) {
            Ok(()) => {
                self.secret_err = None;
                self.secret_name.update(cx, |d, cx| d.set_text("", cx));
                self.secret_value.update(cx, |d, cx| d.set_text("", cx));
            }
            Err(e) => self.secret_err = Some(e),
        }
        cx.notify();
    }
}

/// Baris daftar sederhana: teks mono + tombol hapus (ikon) di kanan; hover berlatar seluruh baris.
fn item_row(t: &Theme, id: SharedString, text: String, remove_label: String, on_remove: impl Fn(&mut gpui::App) + 'static) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(format!("{id}-row")))
        .flex()
        .items_center()
        .group("bset-item")
        .gap(t.space(2))
        .h(t.rem(rem::CONTROL_MD))
        .pl(t.space(2))
        .rounded(t.rem(rem::RADIUS_MD))
        .hover(|s| s.bg(t.colors.hover))
        .child(div().flex_1().min_w_0().truncate().font_family(t.font_code.clone()).code(t).child(text))
        // K9: hapus = ikon × yang hanya tampak saat baris di-hover.
        .child(div().opacity(0.).group_hover("bset-item", |s| s.opacity(1.)).child(icon_button(id, "close", remove_label).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click(move |_, _, cx| on_remove(cx))))
}

impl Render for BrowserAgentSection {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let me = cx.entity().downgrade();
        let heading = |s: String| div().typo(&t, crate::theme::H4).child(s);
        let muted = |s: String| div().small(&t).text_color(t.colors.fg_muted).child(s);
        let label = |s: String| div().typo(&t, crate::theme::LABEL).mt(t.space(1)).child(s);
        let err = |e: Option<String>| e.map(|e| div().small(&t).text_color(t.colors.danger).child(e));

        // ---- domain ----
        let always = ba::always_domains();
        let mut always_list = div().flex().flex_col();
        if always.is_empty() {
            always_list = always_list.child(muted(i.t("bset.alwaysEmpty")));
        }
        for (n, h) in always.into_iter().enumerate() {
            let (h2, me2) = (h.clone(), me.clone());
            always_list = always_list.child(item_row(&t, SharedString::from(format!("bset-ad-{n}")), h.clone(), i.tp("bset.remove", &[("name", &h)]), move |cx| {
                ba::remove_always(&h2);
                me2.update(cx, |_, cx| cx.notify()).ok();
            }));
        }
        let session = ba::session_domains();
        let session_list = if session.is_empty() {
            muted(i.t("bset.sessionEmpty")).into_any_element()
        } else {
            div().flex().flex_col().gap(t.space(1)).children(session.iter().map(|h| div().pl(t.space(2)).truncate().font_family(t.font_code.clone()).code(&t).child(h.clone()))).into_any_element()
        };
        let has_session = !session.is_empty();

        // ---- rahasia ----
        let names = ba::secret_names();
        let mut secret_list = div().flex().flex_col();
        if names.is_empty() {
            secret_list = secret_list.child(muted(i.t("bset.secretsEmpty")));
        }
        for (n, name) in names.into_iter().enumerate() {
            let (n2, me2) = (name.clone(), me.clone());
            secret_list = secret_list.child(item_row(&t, SharedString::from(format!("bset-sc-{n}")), format!("{{{{{name}}}}}"), i.tp("bset.remove", &[("name", &name)]), move |cx| {
                ba::remove_secret(&n2);
                me2.update(cx, |_, cx| cx.notify()).ok();
            }));
        }

        // v2: dua grup pengaturan (judul di luar kartu), setiap baris berpadding seragam, tombol setinggi input.
        let row = |el: gpui::Div| el.px(t.space(4)).py(t.space(3)).into_any_element();
        let domains = settings_group(
            &t,
            i.t("bset.domains"),
            Some(i.t("bset.domainsBody").into()),
            vec![
                row(div()
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .child(label(i.t("bset.always")))
                    .child(always_list)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(2))
                            .child(div().flex_1().min_w_0().child(self.domain.clone()))
                            .child(button("bset-add-domain").label(i.t("bset.add")).match_input().on_click(cx.listener(|s, _, _, cx| s.add_domain(cx)))),
                    )
                    .children(err(self.domain_err.clone()))),
                row(div()
                    .flex()
                    .flex_col()
                    .gap(t.space(2))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(2))
                            .child(div().flex_1().child(label(i.t("bset.session"))))
                            .child(
                                button("bset-clear-session")
                                    .label(i.t("bset.clearSession"))
                                    .variant(ButtonVariant::Ghost)
                                    .disabled(!has_session)
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        ba::clear_session_domains();
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(session_list)),
            ],
        );
        let secrets = settings_group(
            &t,
            i.t("bset.secrets"),
            Some(i.t("bset.secretsBody").into()),
            vec![row(div()
                .flex()
                .flex_col()
                .gap(t.space(2))
                .child(secret_list)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .child(div().w(t.rem(10.)).flex_none().child(self.secret_name.clone()))
                        .child(div().flex_1().min_w_0().child(self.secret_value.clone()))
                        .child(button("bset-add-secret").label(i.t("bset.save")).match_input().on_click(cx.listener(|s, _, _, cx| s.add_secret(cx)))),
                )
                .children(err(self.secret_err.clone()))
                .child(muted(i.t("bset.secretsPlain"))))],
        );
        let _ = heading;
        div().flex().flex_col().child(domains).child(secrets)
    }
}
