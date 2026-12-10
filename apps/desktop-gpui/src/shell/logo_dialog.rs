//! Dialog logo kustom provider/model (port LogoDialog.tsx), dipakai bersama oleh "Kelola provider" dan baris agent
//! di Pengaturan > Provider dan model. Menampilkan logo deteksi otomatis berdampingan dengan logo kustom; unggah
//! gambar (SVG/PNG/JPEG/WebP/GIF) atau kembali ke otomatis. Ditutup = `DismissEvent`.
use crate::core::model_logo::auto_logo;
use crate::core::model_prefs::{ModelPrefsStore, Ref};
use crate::i18n::I18n;
use crate::theme::{rem, Theme};
use crate::ui::{button, icon, ButtonVariant, IconSize, ToastInput, ToastTone, Toasts, TypeExt};
use gpui::{div, prelude::*, AnyElement, Context, DismissEvent, EventEmitter, Window};

pub struct LogoDialog {
    provider: String,
    model: Option<String>,
    /// Nama yang dipakai deteksi otomatis (nama provider atau model).
    name: String,
    title: String,
    custom: Option<String>,
    draft: Option<String>,
    error: Option<String>,
}

impl EventEmitter<DismissEvent> for LogoDialog {}

impl LogoDialog {
    /// Logo provider `provider` (model None) atau logo model `model` milik provider itu.
    pub fn new(provider: &str, model: Option<&str>, name: &str, title: String, cx: &mut Context<Self>) -> Self {
        let custom = ModelPrefsStore::global(cx).and_then(|p| {
            let p = &p.read(cx).prefs;
            match model {
                Some(m) => p.model_logos.get(&format!("{provider}/{m}")).cloned(),
                None => p.provider_logos.get(provider).cloned(),
            }
        });
        Self { provider: provider.to_string(), model: model.map(str::to_string), name: name.to_string(), title, draft: custom.clone(), custom, error: None }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        cx.emit(DismissEvent);
    }

    fn pick(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            let r = super::models_section::file_to_logo(&path);
            this.update(cx, |s, cx| {
                let i = cx.global::<I18n>().clone();
                match r {
                    Ok(u) => {
                        s.draft = Some(u);
                        s.error = None;
                    }
                    Err(k) => s.error = Some(i.t(&format!("logo.err.{k}"))),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        let (pid, mid, draft) = (self.provider.clone(), self.model.clone(), self.draft.clone());
        let ok = ModelPrefsStore::global(cx)
            .map(|p| {
                p.update(cx, |p, cx| match &mid {
                    Some(m) => p.set_model_logo(&Ref { provider_id: pid.clone(), model_id: m.clone() }, draft.clone(), cx),
                    None => p.set_provider_logo(&pid, draft.clone(), cx),
                })
            })
            .unwrap_or(false);
        let i = cx.global::<I18n>().clone();
        if ok {
            Toasts::show(ToastInput { tone: ToastTone::Success, timeout_ms: Some(2000), ..ToastInput::new(i.t("logo.saved")) }, cx);
            self.close(cx);
        } else {
            self.error = Some(i.t("logo.err.decode"));
            cx.notify();
        }
    }
}

impl Render for LogoDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let tile = |el: AnyElement, cap: String| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(t.space(1))
                .child(div().flex().items_center().justify_center().size(t.rem(rem::SPACE[7] * 2.)).border_1().border_color(t.colors.border).rounded(t.rem(rem::RADIUS_LG)).child(el))
                .child(div().small(&t).text_color(t.colors.fg_muted).child(cap))
        };
        let img = |i: Option<std::sync::Arc<gpui::Image>>| i.map(|img| gpui::img(img).size(t.rem(rem::SPACE[6])).into_any_element()).unwrap_or_else(|| div().into_any_element());
        let auto = img(auto_logo(Some(&self.provider), self.model.as_deref(), Some(&self.name), t.colors.fg));
        let draft = img(self.draft.as_deref().and_then(crate::core::gradient::image_of));
        let changed = self.draft != self.custom;
        crate::ui::dialog(self.title.clone())
            .on_dismiss(cx.listener(|s, _, _, cx| s.close(cx)))
            .child(div().flex().gap(t.space(5)).justify_center().child(tile(auto, i.t("logo.auto"))).child(tile(draft, i.t(if self.draft.is_some() { "logo.custom" } else { "logo.noCustom" }))))
            .child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("logo.help")))
            .child(
                div()
                    .flex()
                    .gap(t.space(2))
                    .child(button("logo-up").child(icon("upload").size(IconSize::Sm)).label(i.t("logo.upload")).on_click(cx.listener(|s, _, _, cx| s.pick(cx))))
                    .child(button("logo-auto").variant(ButtonVariant::Ghost).disabled(self.draft.is_none()).child(icon("undo").size(IconSize::Sm)).label(i.t("logo.useAuto")).on_click(cx.listener(|s, _, _, cx| {
                        s.draft = None;
                        cx.notify();
                    }))),
            )
            .child(div().children(self.error.clone().map(|e| div().small(&t).text_color(t.colors.danger).child(e))))
            .footer(button("logo-cancel").label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| s.close(cx))))
            .footer(button("logo-apply").variant(ButtonVariant::Solid).disabled(!changed).label(i.t("logo.apply")).on_click(cx.listener(|s, _, _, cx| s.apply(cx))))
    }
}
