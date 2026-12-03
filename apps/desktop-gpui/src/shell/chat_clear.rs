//! `/clear` (sesi baru + hapus permanen sesi lama, dengan konfirmasi) dan `/clear-screen` / Ctrl+L (sembunyikan
//! giliran lama di tampilan saja; konteks model tetap utuh, hilang saat restart).
use super::chat_parts::fail;
use super::ChatPanel;
use crate::i18n::I18n;
use crate::theme::Theme;
use crate::ui::{button, icon, ButtonVariant, ControlSize, IconSize, TypeExt};
use gpui::{div, prelude::*, AnyElement, Context};

impl ChatPanel {
    /// Sembunyikan semua giliran yang ada sekarang; giliran asisten yang sedang berjalan tetap tampil.
    pub(super) fn clear_screen(&mut self, sid: &str, cx: &mut Context<Self>) {
        let Some(s) = self.chat.read(cx).sessions.get(sid) else { return };
        let turns = s.turns();
        let tail = s.busy() && turns.last().is_some_and(|x| x.message.info.role == crate::core::types::Role::Assistant);
        let cut = crate::core::composer::screen_cut(turns.len(), tail);
        if cut == 0 {
            return;
        }
        self.screen_cleared.insert(sid.to_string(), cut);
        cx.notify();
    }

    /// Konfirmasi `/clear`: hentikan run, buat sesi baru (terpilih), lalu hapus sesi lama dari engine dan sidebar.
    fn run_clear(&mut self, cx: &mut Context<Self>) {
        let Some((key, sid, _)) = self.clear_confirm.take() else { return };
        if self.chat.read(cx).sessions.get(&sid).is_some_and(|s| s.busy()) {
            self.chat.update(cx, |c, cx| c.abort(&sid, cx));
        }
        self.screen_cleared.remove(&sid);
        let task = self.store.update(cx, |s, cx| s.create_session(&key, None, true, cx));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |me, cx| match r {
                // Sesi lama baru dihapus setelah sesi baru ada: bila pembuatan gagal, riwayat tidak hilang.
                Ok(_) => me.store.update(cx, |s, cx| s.delete_session(&key, &sid, cx)),
                Err(e) => fail(cx, e),
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn clear_dialog(&mut self, i: &I18n, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let (_, _, title) = self.clear_confirm.as_ref()?;
        let name = if title.is_empty() { i.t("chat.clear.untitled") } else { title.clone() };
        let cancel = cx.listener(|s, _, _, cx| {
            s.clear_confirm = None;
            cx.notify();
        });
        Some(
            crate::ui::dialog(i.t("chat.clear.title"))
                .description(i.tp("chat.clear.body", &[("name", &name)]))
                .on_dismiss(cx.listener(|s, _, _, cx| {
                    s.clear_confirm = None;
                    cx.notify();
                }))
                .footer(
                    div()
                        .flex()
                        .justify_end()
                        .gap(cx.global::<Theme>().space(2))
                        .child(button("clear-cancel").label(i.t("ui.cancel")).variant(ButtonVariant::Ghost).on_click(cancel))
                        .child(button("clear-ok").label(i.t("chat.clear.ok")).variant(ButtonVariant::Danger).on_click(cx.listener(|s, _, _, cx| s.run_clear(cx)))),
                ),
        )
    }

    /// Penanda di atas daftar pesan setelah `/clear-screen`: jumlah giliran tersembunyi + "Tampilkan lagi".
    pub(super) fn screen_cleared_marker(&self, t: &Theme, i: &I18n, sid: &str, n: usize, cx: &mut Context<Self>) -> AnyElement {
        let sid = sid.to_string();
        div()
            .flex()
            .items_center()
            .justify_center()
            .gap(t.space(2))
            .mb(t.space(2))
            .small(t)
            .text_color(t.colors.fg_muted)
            .child(icon("eye_off").size(IconSize::Sm))
            .child(i.tp("chat.screenCleared", &[("n", &n.to_string())]))
            .child(button("screen-show").label(i.t("chat.screenShow")).variant(ButtonVariant::Ghost).size(ControlSize::Sm).on_click(cx.listener(move |s, _, _, cx| {
                s.screen_cleared.remove(&sid);
                cx.notify();
            })))
            .into_any_element()
    }
}
