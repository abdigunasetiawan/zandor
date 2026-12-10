//! Labs → Langganan: pratinjau langkah "Langganan" di tur pengenalan dengan agent sungguhan (mode terpandu
//! `AcpSection`): Pasang program resmi → Masuk dengan akun langganan → Aktifkan.
use crate::i18n::I18n;
use crate::theme::{Theme, H2};
use crate::ui::TypeExt;
use gpui::{div, prelude::*, AnyElement, Entity, IntoElement};

pub fn view(t: &Theme, i: &I18n, agents: Entity<super::acp_section::AcpSection>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(t.space(4))
        .max_w(t.rem(40.))
        .child(div().typo(t, H2).child(i.t("labs.page.subs")))
        .child(div().small(t).text_color(t.colors.fg_muted).child(i.t("labs.subs.desc")))
        .child(agents)
        .into_any_element()
}
