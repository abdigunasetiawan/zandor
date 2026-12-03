//! Tab "Tipografi" di Tampilan — port TypeTab (AppearancePage.tsx): font antarmuka/kode/terminal dan nilai per
//! variabel tipografi (ukuran/ketebalan/tinggi baris/jarak huruf). Kosong = bawaan; diterapkan saat Enter.
//! Font dipilih lewat FontPicker (preset + bawaan + font terinstal). Nilai tipografi disimpan saat Enter atau blur.
use crate::core::appearance::{AppearanceStore, FONT_SLOTS, TYPE_PROPS};
use crate::i18n::I18n;
use crate::theme::{Theme, TYPE_VARS};
use crate::ui::{InputChanged, InputSubmit, TextInput, TypeExt};
use gpui::{div, prelude::*, AnyElement, Context, Entity, IntoElement, Window};

struct Field {
    /// ("font", slot, "") atau ("type", var, prop)
    kind: &'static str,
    a: &'static str,
    b: &'static str,
    input: Entity<TextInput>,
    error: Option<String>,
}

pub struct TypeSection {
    store: Entity<AppearanceStore>,
    fields: Vec<Field>,
    /// Pemilih font per slot (port FontPicker), preset = pilihan bawaan chat.
    pickers: Vec<(&'static str, Entity<super::font_picker::FontPicker>)>,
}

impl TypeSection {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let store = AppearanceStore::global(cx);
        let ph = cx.global::<I18n>().t("ap.editor.default");
        let mut specs: Vec<(&'static str, &'static str, &'static str, String)> = vec![];
        {
            let st = store.read(cx);
            for v in TYPE_VARS {
                for p in TYPE_PROPS {
                    let cur = st.typography.get(v).and_then(|m| m.get(p)).cloned().unwrap_or_default();
                    specs.push(("type", v, p, cur));
                }
            }
        }
        let mut fields = vec![];
        for (n, (kind, a, b, cur)) in specs.into_iter().enumerate() {
            let input = cx.new(|cx| {
                let mut ti = TextInput::new(cx, ph.clone());
                ti.set_text(cur, cx);
                ti
            });
            cx.subscribe(&input, move |this, _, e: &InputSubmit, cx| this.commit(n, e.0.to_string(), cx)).detach();
            cx.subscribe(&input, move |this, _, e: &crate::ui::InputBlur, cx| this.commit(n, e.0.to_string(), cx)).detach();
            cx.subscribe(&input, move |this, _, _: &InputChanged, cx| {
                if this.fields[n].error.take().is_some() {
                    this.fields[n].input.update(cx, |ti, _| ti.invalid = false);
                    cx.notify();
                }
            })
            .detach();
            fields.push(Field { kind, a, b, input, error: None });
        }
        let mut pickers = vec![];
        for slot in FONT_SLOTS {
            let cur = store.read(cx).fonts.get(slot).cloned();
            let label = cx.global::<I18n>().t(&format!("ap.font.{slot}"));
            let mut presets = super::chat_style_section::FONTS.to_vec();
            if slot == "code" {
                presets[0] = ("", "docStyle.font.codeDefault");
            } else if slot == "terminal" {
                presets[0] = ("", "ap.font.terminalDefault");
            }
            let p = cx.new(|cx| super::font_picker::FontPicker::new(format!("fp-{slot}"), cur, presets, label, cx));
            cx.subscribe(&p, move |this, _, e: &super::font_picker::FontPicked, cx| {
                let v = e.0.clone();
                this.store.update(cx, |s, cx| s.set_font(slot, v.as_deref(), cx));
                cx.notify();
            })
            .detach();
            pickers.push((slot, p));
        }
        cx.observe(&store, |this, st, cx| {
            for (slot, p) in this.pickers.clone() {
                let v = st.read(cx).fonts.get(slot).cloned();
                p.update(cx, |p, cx| p.set_value(v, cx));
            }
        })
        .detach();
        Self { store, fields, pickers }
    }

    fn commit(&mut self, n: usize, raw: String, cx: &mut Context<Self>) {
        let v = raw.trim().to_string();
        let val = (!v.is_empty()).then_some(v.as_str());
        let (kind, a, b) = (self.fields[n].kind, self.fields[n].a, self.fields[n].b);
        let err = self.store.update(cx, |s, cx| if kind == "font" { s.set_font(a, val, cx) } else { s.set_typography(a, b, val, cx) });
        self.fields[n].error = err.map(String::from);
        let bad = err.is_some();
        self.fields[n].input.update(cx, |ti, _| ti.invalid = bad);
        cx.notify();
    }
}

impl Render for TypeSection {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        // v2: seragam dengan Pengaturan lain — judul H3 di luar, isi di satu kartu (settings_group).
        let font_rows: Vec<AnyElement> = self
            .pickers
            .iter()
            .map(|(slot, p)| crate::ui::settings_row(&t, i.t(&format!("ap.font.{slot}")), None, p.clone(), None))
            .collect();
        // Variabel tipografi sebagai tabel: satu baris per variabel, kolom = properti.
        let col_w = t.rem(6.5);
        let mut var_rows: Vec<AnyElement> = vec![div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .px(t.space(4))
            .py(t.space(2))
            .small(&t)
            .text_color(t.colors.fg_muted)
            .child(div().flex_1().child(i.t("ap.type.colVar")))
            .children(TYPE_PROPS.iter().map(|p| div().w(col_w).child(i.t(&format!("ap.prop.{p}")))))
            .into_any_element()];
        for v in TYPE_VARS {
            let fs: Vec<&Field> = self.fields.iter().filter(|f| f.kind == "type" && f.a == v).collect();
            let errs: Vec<String> = fs.iter().filter_map(|f| f.error.clone()).collect();
            var_rows.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(t.space(1))
                    .px(t.space(4))
                    .py(t.space(2))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.space(2))
                            .child(div().flex_1().min_w_0().child(i.t(&format!("ap.var.{v}"))))
                            .children(fs.iter().map(|f| div().w(col_w).child(f.input.clone()))),
                    )
                    .children(errs.into_iter().map(|e| div().small(&t).text_color(t.colors.danger).child(e)))
                    .into_any_element(),
            );
        }
        div()
            .flex()
            .flex_col()
            .child(crate::ui::settings_group(&t, i.t("ap.type.fonts"), Some(i.t("ap.type.fontHint").into()), font_rows))
            .child(crate::ui::settings_group(&t, i.t("ap.type.vars"), Some(format!("{} {}", i.t("ap.type.varsHint"), i.t("ap.type.intro")).into()), var_rows))
    }
}
