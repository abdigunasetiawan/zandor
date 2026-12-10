//! Halaman Pengaturan — port SettingsPage.tsx: navigasi kategori, cari, baris dari SETTINGS_SCHEMA (Switch/Select),
//! profil, model (dari engine), tata letak, dan Data (ekspor/impor/atur ulang + JSON saat ini).
use super::state::AppState;
use crate::core::engine::ModelOption;
use crate::core::projects::ProjectStore;
use crate::core::settings::{group_of, keys, properties, SettingsStore, GROUPS};
use crate::i18n::I18n;
use crate::theme::Theme;
use crate::ui::{
    button, card, icon, icon_button, list_row, search_box, select, settings_group, settings_row, switch, tabs, ButtonVariant,
    ControlSize, IconSize, InputChanged, Slider, SliderChanged, SurfaceKind, TabItem, TextInput, ToastInput, ToastTone, Toasts, TypeExt,
};
use gpui::{div, prelude::*, AnyElement, App, ClipboardItem, Context, Entity, FontWeight, IntoElement, ScrollHandle, SharedString, Window};
use serde_json::Value;

/// Navigasi Pengaturan v2 dikelompokkan: (kunci judul grup, id bagian pertama grup).
const NAV_GROUPS: [(&str, &str); 4] = [
    ("settings.nav.account", "profile"),
    ("settings.nav.app", "general"),
    ("settings.nav.agent", "chat"),
    ("settings.nav.automation", "automation"),
];

const SECTIONS: [(&str, &str, &str); 17] = [
    ("profile", "settings.profile", "user"),
    ("general", "settings.general", "settings"),
    ("appearance", "settings.appearance", "eye"),
    ("layout", "settings.layout", "layout"),
    ("notifications", "settings.notifications", "bell"),
    ("documents", "docStyle.section", "file"),
    // Pintasan: dulu tab di Tampilan, kini bagian sendiri agar mudah ditemukan.
    ("keys", "ap.tab.keys", "settings"),
    ("chat", "settings.chat", "chat"),
    ("models", "settings.models", "brain"),
    ("tools", "settings.tools", "wrench"),
    ("plugins", "settings.plugins", "server"),
    ("engines", "settings.engines", "globe"),
    ("memory", "settings.more.memory", "bookmark"),
    ("skills", "settings.skills", "hammer"),
    ("automation", "settings.more.automation", "clock"),
    ("sessions", "settings.sessions", "archive"),
    ("data", "settings.data", "database"),
];

/// Pengaturan teknis: disembunyikan di bagian "Lanjutan" yang bisa dibuka (tetap muncul saat mencari).
const ADVANCED: [&str; 6] = ["distinctChrome", "pasteLongText", "contextMax", "autoCompactAt", "voiceModel", "notifyOnlyAway"];

pub struct SettingsPage {
    adv_open: bool,
    /// Menu pilih-banyak (`options: skillsMulti`) yang sedang terbuka.
    multi_menu: Option<&'static str>,
    app: Entity<AppState>,
    settings: Entity<SettingsStore>,
    search: Entity<TextInput>,
    active: &'static str,
    ap_tab: &'static str,
    /// Tab halaman Provider dan model: agents | providers | defaults.
    models_tab: &'static str,
    scroll: ScrollHandle,
    scroll_drag: crate::ui::ScrollDrag,
    models: Option<Result<Vec<ModelOption>, String>>,
    providers: Entity<super::providers_section::ProvidersSection>,
    agents: Entity<super::acp_section::AcpSection>,
    update: Entity<super::update_section::UpdateSection>,
    models_sec: Entity<super::models_section::ModelsSection>,
    notif: Entity<super::notification_section::NotificationSection>,
    profile: Entity<super::profile_section::ProfileSection>,
    voice: Entity<super::voice_section::VoiceSection>,
    themes: Entity<super::themes_section::ThemesSection>,
    typography: Entity<super::type_section::TypeSection>,
    chat_style: Entity<super::chat_style_section::ChatStyleSection>,
    keys: Entity<super::keys_section::KeysSection>,
    pstyles: Entity<super::projects_style_section::ProjectsStyleSection>,
    editor: Entity<super::editor_section::EditorSection>,
    remote: Entity<super::remote_section::RemoteSection>,
    mcp: Entity<super::mcp_section::McpSection>,
    docs_style: Entity<super::doc_style_section::DocStyleControls>,
    browser_agent: Entity<super::browser_agent_ui::BrowserAgentSection>,
    memory: Entity<super::memory_page::MemoryPage>,
    skills: Entity<super::skills_section::SkillsSection>,
    sessions: Entity<super::sessions_section::SessionsSection>,
    automation: Entity<super::automation_page::AutomationPage>,
    show_json: bool,
    /// Slider untuk properti skema angka ber-`x-zandor.control = "slider"` (mis. kekuatan transparansi).
    sliders: Vec<(&'static str, Entity<Slider>)>,
    /// Isian angka untuk properti ber-`x-zandor.control = "number"` (mis. menit tidur engine kustom).
    num_inputs: Vec<(&'static str, Entity<TextInput>)>,
    pub on_reset_layout:Option<std::rc::Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl SettingsPage {
    /// Pilih-banyak skill terpasang (mis. metode Plan tambahan): tombol berisi jumlah terpilih + menu bercentang.
    fn multi_skill_control(t: &Theme, i: &I18n, key: &'static str, value: &Value, open: bool, me: gpui::WeakEntity<Self>) -> AnyElement {
        let picked: Vec<String> = value.as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
        let paths = crate::core::acp::zandor::Paths::new(crate::core::services::app_data_dir());
        let names: Vec<String> = crate::core::acp::zandor::skills(&paths, "").into_iter().map(|s| s.name).collect();
        let n = picked.iter().filter(|p| names.contains(p)).count();
        let label = if n == 0 { i.t("settings.planMethods.none") } else { i.tp("settings.planMethods.count", &[("n", &n.to_string())]) };
        let mut entries: Vec<_> = names
            .iter()
            .map(|name| {
                let me = me.clone();
                let name = name.clone();
                let on = picked.contains(&name);
                let picked = picked.clone();
                crate::ui::entry(name.clone(), move |_, cx| {
                    let mut next: Vec<Value> = picked.iter().filter(|p| **p != name).cloned().map(Value::String).collect();
                    if !on {
                        next.push(Value::String(name.clone()));
                    }
                    me.update(cx, |s, cx| s.set(key, Value::Array(next), cx)).ok();
                })
                .checked(on)
            })
            .collect();
        if entries.is_empty() {
            entries.push(crate::ui::entry(i.t("settings.planMethods.empty"), |_, _| {}).disabled(true));
        }
        let toggle = me.clone();
        div()
            .relative()
            .child(button(SharedString::from(format!("multi-{key}"))).size(ControlSize::Sm).variant(ButtonVariant::Outline).label(label).trailing_icon("chevron_down").on_click(
                move |_, _, cx| {
                    toggle
                        .update(cx, |s, cx| {
                            s.multi_menu = if s.multi_menu == Some(key) { None } else { Some(key) };
                            cx.notify();
                        })
                        .ok();
                },
            ))
            .when(open, |d| {
                d.child(crate::ui::menu_popup(SharedString::from(format!("m-multi-{key}")), t, entries, gpui::Anchor::TopRight, move |_, cx| {
                    me.update(cx, |s, cx| {
                        s.multi_menu = None;
                        cx.notify();
                    })
                    .ok();
                }))
            })
            .into_any_element()
    }

    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let settings = SettingsStore::global(cx);
        let ph = cx.global::<I18n>().t("settings.search");
        let search = cx.new(|cx| {
            let mut ti = TextInput::new(cx, ph);
            ti.bare = true;
            ti
        });
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&search, |_, _, _: &InputChanged, cx| cx.notify()).detach();
        cx.observe(&app, |s, a, cx| {
            let route = a.read(cx).current().to_string();
            // /memory dan /automation adalah alias bagian Pengaturan (seperti Tauri)
            let sec = match route.as_str() {
                "/appearance" => Some("appearance"),
                "/shortcuts" => {
                    s.ap_tab = "keys";
                    Some("appearance")
                }
                "/memory" => Some("memory"),
                "/automation" => Some("automation"),
                "/skills" => Some("skills"),
                _ => route.strip_prefix("/settings/"),
            };
            if let Some(sec) = sec {
                if let Some((id, ..)) = SECTIONS.iter().find(|(id, ..)| *id == sec) {
                    s.active = id;
                }
            }
            cx.notify();
        })
        .detach();
        let providers = cx.new(super::providers_section::ProvidersSection::new);
        let agents = cx.new(super::acp_section::AcpSection::new);
        let update = cx.new(super::update_section::UpdateSection::new);
        // Daftar model berubah (engine dimulai ulang atau agent CLI diaktifkan): muat ulang.
        cx.observe(&crate::core::services::EngineStatus::global(cx), |s, _, cx| s.load_models(cx)).detach();
        let profile = cx.new(super::profile_section::ProfileSection::new);
        let voice = cx.new(super::voice_section::VoiceSection::new);
        let themes = cx.new(super::themes_section::ThemesSection::new);
        let typography = cx.new(super::type_section::TypeSection::new);
        let chat_style = cx.new(super::chat_style_section::ChatStyleSection::new);
        let keys = cx.new(super::keys_section::KeysSection::new);
        let pstyles = cx.new(super::projects_style_section::ProjectsStyleSection::new);
        let editor = cx.new(super::editor_section::EditorSection::new);
        let remote = cx.new(super::remote_section::RemoteSection::new);
        let mcp = cx.new(super::mcp_section::McpSection::new);
        let docs_style = cx.new(|cx| super::doc_style_section::DocStyleControls::new(super::doc_style_section::GROUPS.to_vec(), cx));
        let models_sec = cx.new(super::models_section::ModelsSection::new);
        let notif = cx.new(super::notification_section::NotificationSection::new);
        let browser_agent = cx.new(super::browser_agent_ui::BrowserAgentSection::new);
        let memory = cx.new({
            let app = app.clone();
            move |cx| {
                let mut m = super::memory_page::MemoryPage::new(app, cx);
                m.embedded = true;
                m
            }
        });
        let automation = cx.new({
            let app = app.clone();
            move |cx| {
                let mut a = super::automation_page::AutomationPage::new(app, cx);
                a.embedded = true;
                a
            }
        });
        let skills = cx.new(super::skills_section::SkillsSection::new);
        let sessions = cx.new(super::sessions_section::SessionsSection::new);
        let mut sliders = vec![];
        for k in crate::core::settings::keys().into_iter().filter(|k| properties()[*k]["x-zandor"]["control"] == "slider") {
            let p = &properties()[k];
            let f = |n: &str, d: f64| p[n].as_f64().or_else(|| p["x-zandor"][n].as_f64()).unwrap_or(d) as f32;
            let cur = settings.read(cx).num(k) as f32;
            let label = cx.global::<I18n>().t(p["x-zandor"]["titleKey"].as_str().unwrap_or(k));
            let s = cx.new(|_| Slider::new(cur, f("minimum", 0.), f("maximum", 100.), f("step", 1.), label));
            let key: &'static str = k;
            cx.subscribe(&s, move |me, _, e: &SliderChanged, cx| me.set(key, Value::from(e.0 as f64), cx)).detach();
            sliders.push((key, s));
        }
        let mut num_inputs = vec![];
        for k in crate::core::settings::keys().into_iter().filter(|k| properties()[*k]["x-zandor"]["control"] == "number") {
            let p = &properties()[k];
            let (lo, hi) = (p["minimum"].as_f64().unwrap_or(f64::MIN), p["maximum"].as_f64().unwrap_or(f64::MAX));
            let cur = settings.read(cx).num(k);
            let ti = cx.new(|cx| {
                let mut ti = TextInput::new(cx, "");
                ti.set_text(format!("{cur}"), cx);
                ti
            });
            let key: &'static str = k;
            cx.subscribe(&ti, move |me, _, e: &InputChanged, cx| {
                // hanya angka valid dalam rentang yang disimpan; isian kosong/salah dibiarkan sampai diperbaiki
                if let Ok(v) = e.0.trim().parse::<f64>() {
                    if (lo..=hi).contains(&v) {
                        me.set(key, Value::from(v), cx);
                    }
                }
            })
            .detach();
            num_inputs.push((key, ti));
        }
        // Nilai berubah dari luar (reset, impor, agent): samakan posisi slider.
        cx.observe(&settings, |me, st, cx| {
            for (k, s) in me.sliders.clone() {
                let v = st.read(cx).num(k) as f32;
                s.update(cx, |s, cx| {
                    if (s.value - v).abs() > f32::EPSILON {
                        s.value = v;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
        let mut me = Self { adv_open: false, multi_menu: None, sliders, num_inputs, memory, skills, sessions, automation, app, settings, search, active: "general", ap_tab: "themes", models_tab: "agents", scroll: ScrollHandle::new(), scroll_drag: Default::default(), models: None, show_json: false, on_reset_layout: None, providers, agents, update, models_sec, notif, profile, voice, themes, typography, chat_style, keys, pstyles, editor, remote, mcp, docs_style, browser_agent };
        me.load_models(cx);
        me
    }

    fn load_models(&mut self, cx: &mut Context<Self>) {
        let Some(api) = ProjectStore::global(cx).read(cx).api() else { return };
        let task = cx.background_spawn(async move { api.list_models().map_err(|e| e.0) });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.models = Some(r);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn set_view(&mut self, sec: &'static str, ap_tab: Option<&'static str>, mem_tab: Option<&'static str>, cx: &mut Context<Self>) {
        self.active = sec;
        if let Some(tab) = ap_tab {
            self.ap_tab = subs_id(tab);
        }
        if let Some(mt) = mem_tab {
            self.memory.update(cx, |m, cx| m.set_tab(mt, cx));
        }
        self.search.update(cx, |i, cx| i.set_text("", cx));
        self.scroll.set_offset(gpui::point(gpui::px(0.), gpui::px(0.)));
        cx.notify();
    }

    fn set(&self, key: &str, v: Value, cx: &mut App) {
        if let Err(e) = self.settings.update(cx, |s, cx| s.set(key, v, cx)) {
            Toasts::show(ToastInput { title: e.into(), description: None, tone: ToastTone::Danger, timeout_ms: None, action: None }, cx);
        }
    }
}

fn row(t: &Theme, label: String, desc: Option<String>, control: impl IntoElement, extra: Option<AnyElement>) -> gpui::Div {
    div().group("srow").child(settings_row(t, label, desc.map(Into::into), control, extra))
}

fn group(t: &Theme, title: String, rows: Vec<AnyElement>) -> AnyElement {
    settings_group(t, title, None, rows)
}

/// Bagian besar (komponen halaman sendiri: model, memori, skill, dst.) TANPA dibungkus kartu — v2: satu tingkat kartu.
/// Judul hanya saat mencari (saat tidak mencari, breadcrumb header sudah menyebut bagiannya).
fn block(t: &Theme, title: Option<String>, el: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(t.space(3))
        .mb(t.space(6))
        .children(title.map(|x| div().typo(t, crate::theme::H3).px(t.space(1)).child(x)))
        .child(el)
        .into_any_element()
}

fn subs_id(v: &str) -> &'static str {
    ["themes", "type", "chat", "editor", "keys"].into_iter().find(|x| *x == v).unwrap_or("themes")
}

fn matches_q(q: &str, parts: &[&str]) -> bool {
    q.is_empty() || parts.iter().any(|p| p.to_lowercase().contains(q))
}

impl Render for SettingsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>();
        let q = self.search.read(cx).text().trim().to_lowercase();
        let st = self.settings.read(cx);
        let show = |sec: &str| !q.is_empty() || self.active == sec;

        let inner_r = t.rem(crate::theme::rem::RADIUS_XL) - gpui::px(1.);
        // ---- sisi ----
        let mut nav = div().flex().flex_col().gap(t.rem(0.125)).px(t.space(2)).pb(t.space(3));
        for (id, key, ic) in SECTIONS {
            let cur = q.is_empty() && self.active == id;
            if let Some((gk, _)) = NAV_GROUPS.iter().find(|(_, first)| *first == id) {
                nav = nav.child(
                    div()
                        .px(t.space(2))
                        .pt(t.space(3))
                        .pb(t.space(1))
                        .text_size(t.rem(t.ty(crate::theme::SMALL).size))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.colors.fg_muted)
                        .child(i.t(gk)),
                );
            }
            nav = nav.child(
                list_row(SharedString::from(format!("sn-{id}")))
                    .active(cur)
                    .icon(ic)
                    .title(i.t(key))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.active = id;
                        s.search.update(cx, |i, cx| i.set_text("", cx));
                        s.scroll.set_offset(gpui::point(gpui::px(0.), gpui::px(0.)));
                        cx.notify();
                    })),
            );
        }
        let side = div()
            .flex()
            .flex_none()
            .flex_col()
            .gap(t.space(3))
            .w(t.rem(15.))
            // Aturan radius bersarang: anak berlatar di tepi kartu modal ikut membulat (radius dalam = luar − border 1px).
            .rounded_l(inner_r)
            .bg(t.colors.surface)
            .border_r_1()
            .border_color(t.colors.border_soft)
            .child(div().mx(t.space(3)).mt(t.space(3)).child(search_box(self.search.clone()).bg(gpui::Hsla { a: 1., ..t.colors.raised })))
            .child(div().id("set-nav").flex_1().overflow_y_scroll().child(nav));

        // ---- header: breadcrumb + Kembalikan bawaan + tutup (v2, modal melayang) ----
        let sec_title = SECTIONS.iter().find(|(id, ..)| *id == self.active).map(|(_, k, _)| i.t(k)).unwrap_or_default();
        let group_keys: Vec<&'static str> = if GROUPS.contains(&self.active) { keys().into_iter().filter(|k| group_of(k) == self.active).collect() } else { vec![] };
        let any_explicit = group_keys.iter().any(|k| st.is_explicit(k));
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(t.space(2))
            .h(t.rem(3.25))
            .px(t.space(5))
            .border_b_1()
            .border_color(t.colors.border_soft)
            .child(div().text_color(t.colors.fg_muted).child(i.t("settings.title")))
            .child(div().text_color(t.colors.fg_muted).child("/"))
            .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(if q.is_empty() { sec_title } else { i.t("settings.search") }))
            .when(q.is_empty() && any_explicit, |d| {
                d.child(button("set-restore").variant(ButtonVariant::Ghost).leading_icon("undo").label(i.t("settings.restoreDefaults")).on_click(cx.listener(move |s, _, _, cx| {
                    let ks = group_keys.clone();
                    s.settings.update(cx, |st, cx| {
                        for k in ks {
                            st.reset(k, cx);
                        }
                    })
                })))
            })
            .child(icon_button("set-close", "close", i.t("settings.close")).on_click(cx.listener(|s, _, _, cx| s.app.update(cx, |a, cx| a.push("/", cx)))));

        // ---- isi ----
        let mut content = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(t.rem(48.))
            .mx_auto()
            .px(t.space(6))
            .py(t.space(5));

        if show("profile") && matches_q(&q, &[&i.t("settings.profile"), &i.t("profile.name")]) {
            content = content.child(block(&t, (!q.is_empty()).then(|| i.t("settings.profile")), self.profile.clone().into_any_element()));
        }

        for g in GROUPS {
            if !show(g) {
                continue;
            }
            let mut rows: Vec<AnyElement> = vec![];
            let mut adv_rows: Vec<AnyElement> = vec![];
            // Komponen besar milik grup ini dirender DI LUAR kartu (tidak bersarang).
            let mut extras: Vec<AnyElement> = vec![];
            for k in keys().into_iter().filter(|k| group_of(k) == g) {
                let p = &properties()[k];
                let meta = &p["x-zandor"];
                let title = i.t(meta["titleKey"].as_str().unwrap_or(k));
                let desc = meta["descriptionKey"].as_str().map(|d| i.t(d));
                if !matches_q(&q, &[&title, desc.as_deref().unwrap_or(""), k]) {
                    continue;
                }
                // Kekuatan transparansi hanya berarti pada gaya Kaca (dan hanya di Windows).
                if k == "surfaceTransparency" && (!cfg!(windows) || st.str("surface") == "solid") {
                    continue;
                }
                // Baris bersyarat (`showWhen`: {key, eq}) hanya tampil bila pengaturan induknya cocok.
                if let Some(w) = meta["showWhen"].as_object() {
                    if st.str(w["key"].as_str().unwrap_or("")) != w["eq"].as_str().unwrap_or("") {
                        continue;
                    }
                }
                let value = st.get(k);
                let key: &'static str = k;
                let num_input = self.num_inputs.iter().find(|(nk, _)| *nk == k).map(|(_, n)| n.clone());
                let slider = self.sliders.iter().find(|(sk, _)| *sk == k).map(|(_, s)| s.clone());
                let control: AnyElement = if let Some(n) = num_input {
                    let unit = meta["unitKey"].as_str().map(|u| i.t(u)).unwrap_or_default();
                    div()
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .child(div().w(t.rem(5.)).child(n))
                        .child(div().text_size(t.rem(crate::theme::SMALL.size)).text_color(t.colors.fg_muted).child(unit))
                        .into_any_element()
                } else if let Some(s) = slider {
                    div()
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .child(div().w(t.rem(12.)).child(s))
                        .child(
                            div()
                                .min_w(t.rem(2.5))
                                .text_right()
                                .text_size(t.rem(crate::theme::SMALL.size))
                                .text_color(t.colors.fg_muted)
                                .child(format!("{}%", value.as_f64().unwrap_or(0.).round())),
                        )
                        .into_any_element()
                } else if p["type"] == "boolean" {
                    let me = cx.entity().downgrade();
                    switch(SharedString::from(format!("sw-{k}")), "", value.as_bool().unwrap_or(false))
                        .on_change(move |v, _, cx| {
                            me.update(cx, |s, cx| s.set(key, Value::Bool(v), cx)).ok();
                        })
                        .into_any_element()
                } else if meta["options"].as_str() == Some("skillsMulti") {
                    Self::multi_skill_control(&t, &i, key, &value, self.multi_menu == Some(key), cx.entity().downgrade())
                } else {
                    let num = p["type"] == "number";
                    let items: Vec<(SharedString, SharedString)> = p["enum"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .map(|v| {
                                    let vs = match v {
                                        Value::String(s) => s.clone(),
                                        other => other.to_string(),
                                    };
                                    let label = meta["enumLabelKeys"][&vs]
                                        .as_str()
                                        .map(|lk| i.t(lk))
                                        .unwrap_or_else(|| {
                                            if num && (k == "uiScale" || k == "notifyVolume") {
                                                format!("{}%", (v.as_f64().unwrap_or(0.) * 100.).round())
                                            } else {
                                                vs.clone()
                                            }
                                        });
                                    (SharedString::from(vs), SharedString::from(label))
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    // Pilihan dinamis: skill terpasang (global + sumber luar), dengan "Bawaan Zandor" di atas.
                    let items = if meta["options"].as_str() == Some("planMethods") {
                        crate::core::work_mode::plan_methods(cx, &i.t("workmode.methodZandor")).into_iter().map(|(a, b)| (SharedString::from(a), SharedString::from(b))).collect()
                    } else if meta["options"].as_str() == Some("skills") {
                        let paths = crate::core::acp::zandor::Paths::new(crate::core::services::app_data_dir());
                        let mut v: Vec<(SharedString, SharedString)> = vec![("".into(), i.t("settings.skillBuiltin").into())];
                        v.extend(crate::core::acp::zandor::skills(&paths, "").into_iter().map(|s| (SharedString::from(s.name.clone()), SharedString::from(s.name))));
                        v
                    } else {
                        items
                    };
                    let cur = match &value {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    let me = cx.entity().downgrade();
                    select(SharedString::from(format!("sel-{k}")), items, cur)
                        .on_change(move |v, _, cx| {
                            let val = if num { v.parse::<f64>().map(Value::from).unwrap_or(Value::Null) } else { Value::String(v.to_string()) };
                            me.update(cx, |s, cx| s.set(key, val, cx)).ok();
                        })
                        .into_any_element()
                };
                let explicit = st.is_explicit(k);
                let ctl = if explicit {
                    // v2: tombol kembalikan hanya tampak saat baris di-hover (tidak memenuhi setiap baris).
                    let reset = icon_button(SharedString::from(format!("rs-{k}")), "undo", i.t("settings.reset"))
                        .size(ControlSize::Sm)
                        .on_click(cx.listener(move |s, _, _, cx| s.settings.update(cx, |st, cx| st.reset(key, cx))));
                    div().flex().items_center().gap(t.space(1)).child(div().opacity(0.).group_hover("srow", |s| s.opacity(1.)).child(reset)).child(control).into_any_element()
                } else {
                    control
                };
                let r = row(&t, title, desc, ctl, None).into_any_element();
                if q.is_empty() && ADVANCED.contains(&k) {
                    adv_rows.push(r);
                } else {
                    rows.push(r);
                }
            }
            if g == "chat" && matches_q(&q, &[&i.t("voice.vocabulary"), &i.t("voice.corrections"), &i.t("settings.voiceLanguage")]) {
                extras.push(self.voice.clone().into_any_element());
            }
            if g == "general" && matches_q(&q, &[&i.t("bset.domains"), &i.t("bset.secrets"), &i.t("settings.browserAgent")]) {
                extras.push(self.browser_agent.clone().into_any_element());
            }
            if g == "general" && matches_q(&q, &[&i.t("update.title"), &i.t("update.keywords")]) {
                extras.push(self.update.clone().into_any_element());
            }
            if g == "layout" && matches_q(&q, &[&i.t("settings.layout.reset"), &i.t("settings.layout.resetBody")]) {
                rows.push(
                    row(
                        &t,
                        i.t("settings.layout.reset"),
                        Some(i.t("settings.layout.resetBody")),
                        button("layout-reset").label(i.t("settings.layout.resetButton")).size(ControlSize::Sm).on_click(cx.listener(
                            |s, _, w, cx| {
                                if let Some(f) = s.on_reset_layout.clone() {
                                    f(w, cx);
                                }
                            },
                        )),
                        None,
                    )
                    .into_any_element(),
                );
            }
            if g == "appearance" {
                let subs: [(&'static str, &str, &str, &str, &'static str); 4] = [
                    ("themes", "ap.tab.themes", "ap.title", "eye", "themes"),
                    ("type", "ap.tab.type", "ap.type.fonts", "file", "type"),
                    ("chat", "ap.tab.chat", "chatStyle.title", "chat", "chat"),
                    ("editor", "ap.tab.editor", "ap.editor2.select", "wrench", "editor"),
                ];
                let searching = !q.is_empty();
                if !searching {
                    let me = cx.entity().downgrade();
                    let items = subs
                        .iter()
                        .map(|(id, k, _, ic, _)| TabItem { value: SharedString::from(*id), label: SharedString::from(i.t(k)), icon: Some(*ic), disabled: false })
                        .collect();
                    extras.push(
                        div()
                            .mb(t.space(4))
                            .child(
                                div()
                                    .id("ap-tabs-scroll")
                                    .w_full()
                                    .overflow_x_scroll()
                                    .flex()
                                    .items_start()
                                    .child(tabs("ap-tabs", items, self.ap_tab).on_change(move |v, _, cx| {
                                        me.update(cx, |s, cx| {
                                            s.ap_tab = subs_id(&v);
                                            cx.notify();
                                        })
                                        .ok();
                                    })),
                            )
                            .into_any_element(),
                    );
                }
                for (id, k, k2, _, _) in subs {
                    if !(searching || self.ap_tab == id) || !matches_q(&q, &[&i.t(k), &i.t(k2)]) {
                        continue;
                    }
                    let body = match id {
                        "themes" => self.themes.clone().into_any_element(),
                        "type" => self.typography.clone().into_any_element(),
                        "chat" => self.chat_style.clone().into_any_element(),
                        // tab Proyek disembunyikan sementara (bagian tetap ada)
                        "projects" => self.pstyles.clone().into_any_element(),
                        "editor" => self.editor.clone().into_any_element(),
                        _ => self.keys.clone().into_any_element(),
                    };
                    let mut d = div().mb(t.space(6));
                    if searching {
                        d = d.child(div().typo(&t, crate::theme::H3).mb(t.space(2)).child(i.t(k)));
                    }
                    extras.push(d.child(body).into_any_element());
                }
            }
            if g == "notifications" && matches_q(&q, &[&i.t("notif.permission.title"), &i.t("notif.testAll.title"), &i.t("notif.custom.title")]) {
                extras.push(self.notif.clone().into_any_element());
            }
            let searching = !q.is_empty();
            if !adv_rows.is_empty() {
                let open = self.adv_open;
                rows.push(
                    div()
                        .id(SharedString::from(format!("adv-{g}")))
                        .flex()
                        .items_center()
                        .gap(t.space(2))
                        .px(t.space(4))
                        .min_h(t.rem(3.))
                        .cursor_pointer()
                        .text_color(t.colors.fg_muted)
                        .hover(|d| d.text_color(t.colors.fg))
                        .child(crate::ui::icon(if open { "chevron_down" } else { "chevron_right" }).size(crate::ui::IconSize::Sm))
                        .child(i.t("settings.advanced"))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.adv_open = !s.adv_open;
                            cx.notify();
                        }))
                        .into_any_element(),
                );
                if open {
                    rows.extend(adv_rows);
                }
            }
            if !rows.is_empty() {
                content = content.child(group(&t, if searching { i.t(&format!("settings.{g}")) } else { String::new() }, rows));
            }
            content = content.children(extras);
        }

        if show("documents") && matches_q(&q, &[&i.t("docStyle.section"), &i.t("docStyle.body"), &i.t("docStyle.title")]) {
            content = content.child(block(
                &t,
                (!q.is_empty()).then(|| i.t("docStyle.section")),
                div().flex().flex_col().gap(t.space(3)).child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("docStyle.body"))).child(self.docs_style.clone()).into_any_element(),
            ));
        }
        if show("keys") && matches_q(&q, &[&i.t("ap.tab.keys"), &i.t("ap.keys.change")]) {
            content = content.child(block(&t, (!q.is_empty()).then(|| i.t("ap.tab.keys")), self.keys.clone().into_any_element()));
        }
        if show("models") && matches_q(&q, &[&i.t("settings.models"), &i.t("ms.defaults"), &i.t("ms.providers"), &i.t("acp.title"), &i.t("acp.keywords")]) {
            // Tiga tab agar halaman tidak memanjang: langganan (paling mudah untuk pemula), kunci API, model bawaan.
            let searching = !q.is_empty();
            let subs: [(&'static str, &str, &str); 3] = [("agents", "ms.tab.agents", "bot"), ("providers", "ms.tab.providers", "server"), ("defaults", "ms.tab.defaults", "settings")];
            let mut rows = vec![];
            if !searching {
                let me = cx.entity().downgrade();
                let items = subs.iter().map(|(id, k, ic)| TabItem { value: SharedString::from(*id), label: SharedString::from(i.t(k)), icon: Some(*ic), disabled: false }).collect();
                rows.push(
                    div()
                        .child(div().id("ms-tabs-scroll").w_full().overflow_x_scroll().flex().items_start().child(tabs("ms-tabs", items, self.models_tab).on_change(move |v, _, cx| {
                            me.update(cx, |s, cx| {
                                s.models_tab = match v.as_ref() {
                                    "providers" => "providers",
                                    "defaults" => "defaults",
                                    _ => "agents",
                                };
                                cx.notify();
                            })
                            .ok();
                        })))
                        .into_any_element(),
                );
            }
            let on = |id: &str| searching || self.models_tab == id;
            if on("agents") {
                rows.push(self.agents.clone().into_any_element());
            }
            if on("providers") {
                rows.push(self.providers.clone().into_any_element());
            }
            if on("defaults") {
                rows.push(self.models_sec.clone().into_any_element());
            }
            content = content.child(block(&t, searching.then(|| i.t("settings.models")), div().flex().flex_col().gap(t.space(4)).children(rows).into_any_element()));
        }

        if show("plugins") && matches_q(&q, &[&i.t("settings.plugins"), &i.t("mcp.intro"), &i.t("mcp.add")]) {
            content = content.child(block(&t, (!q.is_empty()).then(|| i.t("settings.plugins")), self.mcp.clone().into_any_element()));
        }
        if show("engines") && matches_q(&q, &[&i.t("settings.engines"), &i.t("remote.intro"), &i.t("remote.add")]) {
            content = content.child(block(&t, (!q.is_empty()).then(|| i.t("settings.engines")), self.remote.clone().into_any_element()));
        }

        for (sec, key, body, el) in [
            ("memory", "settings.more.memory", "settings.more.memoryBody", self.memory.clone().into_any_element()),
            ("automation", "settings.more.automation", "settings.more.automationBody", self.automation.clone().into_any_element()),
        ] {
            if show(sec) && matches_q(&q, &[&i.t(key), &i.t(body), &i.t(if sec == "memory" { "mem.title" } else { "auto.title" })]) {
                content = content.child(block(&t, (!q.is_empty()).then(|| i.t(key)), el));
            }
        }

        if show("skills") && matches_q(&q, &[&i.t("settings.skills"), &i.t("skills.keywords")]) {
            content = content.child(block(&t, (!q.is_empty()).then(|| i.t("settings.skills")), self.skills.clone().into_any_element()));
        }

        if show("sessions") && matches_q(&q, &[&i.t("settings.sessions"), &i.t("sess.keywords")]) {
            content = content.child(block(&t, (!q.is_empty()).then(|| i.t("settings.sessions")), self.sessions.clone().into_any_element()));
        }

        if show("data") && matches_q(&q, &[&i.t("settings.data"), &i.t("settings.export"), &i.t("settings.import"), &i.t("settings.resetAll")]) {
            let json = serde_json::to_string_pretty(&Value::Object(st.all())).unwrap_or_default();
            let explicit = st.explicit_json();
            let rows = vec![
                row(
                    &t,
                    i.t("settings.export"),
                    Some(i.t("settings.exportBody")),
                    button("set-export").label(i.t("settings.exportButton")).size(ControlSize::Sm).on_click(cx.listener(move |_, _, _, cx| {
                        let explicit = explicit.clone();
                        let rx = cx.prompt_for_new_path(&dirs_home(), Some("zandor-settings.json"));
                        cx.spawn(async move |_, _| {
                            if let Ok(Ok(Some(p))) = rx.await {
                                let _ = std::fs::write(p, format!("{explicit}\n"));
                            }
                        })
                        .detach();
                    })),
                    None,
                )
                .into_any_element(),
                row(
                    &t,
                    i.t("settings.import"),
                    Some(i.t("settings.importBody")),
                    button("set-import").label(i.t("settings.importButton")).size(ControlSize::Sm).on_click(cx.listener(|_, _, _, cx| {
                        let rx = cx.prompt_for_paths(gpui::PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
                        cx.spawn(async move |this, cx| {
                            if let Ok(Ok(Some(paths))) = rx.await {
                                let text = paths.first().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
                                this.update(cx, |s, cx| {
                                    let errs = s.settings.update(cx, |st, cx| st.import(&text, cx));
                                    if !errs.is_empty() {
                                        let msg = cx.global::<I18n>().tp("settings.importError", &[("error", &errs.join("; "))]);
                                        Toasts::show(ToastInput { title: msg.into(), description: None, tone: ToastTone::Danger, timeout_ms: None, action: None }, cx);
                                    }
                                })
                                .ok();
                            }
                        })
                        .detach();
                    })),
                    None,
                )
                .into_any_element(),
                row(
                    &t,
                    i.t("settings.resetAll"),
                    Some(i.t("settings.resetAllHelp")),
                    button("set-resetall")
                        .label(i.t("settings.resetAll"))
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Danger)
                        .on_click(cx.listener(|s, _, _, cx| s.settings.update(cx, |st, cx| st.reset_all(cx)))),
                    None,
                )
                .into_any_element(),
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
                            .child(
                                div()
                                    .id("set-toggle-json")
                                    .flex()
                                    .flex_1()
                                    .items_center()
                                    .gap(t.space(2))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.show_json = !s.show_json;
                                        cx.notify();
                                    }))
                                    .child(icon(if self.show_json { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm).color(t.colors.fg_muted))
                                    .child(div().font_weight(FontWeight::MEDIUM).child(i.t("settings.current"))),
                            )
                            .child(icon_button("set-copyjson", "copy", i.t("chat.copy")).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click({
                                let j = json.clone();
                                move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(j.clone()))
                            })),
                    )
                    .when(self.show_json, |d| d.child(card(&t, SurfaceKind::Inset).p(t.space(3)).code(&t).child(json)))
                    .into_any_element(),
            ];
            content = content.child(group(&t, if q.is_empty() { String::new() } else { i.t("settings.data") }, rows));
        }

        div()
            .flex()
            .size_full()
            .rounded(inner_r)
            .bg(t.colors.bg)
            .child(side)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(header)
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .child(div().id("set-scroll").size_full().rounded_br(inner_r).bg(t.colors.bg).overflow_y_scroll().track_scroll(&self.scroll).child(content))
                            .child(crate::ui::vscrollbar(&self.scroll, &self.scroll_drag)),
                    ),
            )
    }
}

fn dirs_home() -> std::path::PathBuf {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(Into::into).unwrap_or_else(std::env::temp_dir)
}
