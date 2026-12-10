//! Agent CLI (ACP) — Pengaturan > Model dan langkah provider di Onboarding (ADR-083).
//!
//! Menampilkan Claude Code, Codex, dan Gemini (Antigravity) dengan status jujur (CLI tidak ada, adaptor belum
//! dipasang, Node.js tidak ada, galat terakhir, siap + jumlah model), sakelar aktif, pasang adaptor npm, uji koneksi
//! (ambil daftar model), dan perintah login untuk disalin. Zandor tidak memegang token: agent memakai login CLI-nya.
//! Semua pemeriksaan (cari biner, jalankan agent, npm) berjalan di latar.
use crate::core::acp::{self, agents::Missing, catalog::{CatalogEntry, Dist}, host::AgentStatus, login::LoginView};
use crate::core::services::EngineStatus;
use crate::i18n::I18n;
use crate::theme::Theme;
use crate::ui::{badge, button, icon, icon_button, switch, BadgeTone, ButtonVariant, ControlSize, IconSize, TextInput, ToastInput, ToastTone, Toasts, TypeExt};
use gpui::{div, prelude::*, AnyElement, ClipboardItem, Context, Entity, FontWeight, IntoElement, SharedString, Window};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
enum Busy {
    Toggle,
    Install,
    Test,
    Account,
}

pub struct AcpSection {
    /// None = status sedang dibaca.
    statuses: Option<Vec<AgentStatus>>,
    busy: HashMap<&'static str, Busy>,
    /// Tampilkan judul dan penjelasan bagian (Pengaturan). Onboarding memakai judulnya sendiri.
    pub heading: bool,
    /// Mode terpandu (tur pengenalan, Labs): satu aksi utama per agent — Pasang → Masuk → Aktifkan — plus penanda
    /// langkah. Pengaturan memakai mode rinci (akun, uji koneksi, perintah).
    pub guided: bool,
    /// Login CLI yang sedang berjalan per agent (dibaca berkala selama ada yang aktif).
    logins: HashMap<&'static str, LoginView>,
    polling: bool,
    /// Agent yang tautan loginnya sudah dibuka otomatis (CLI yang tidak membuka browser sendiri).
    opened: HashSet<&'static str>,
    /// Form tambah akun terbuka untuk agent ini.
    adding: Option<&'static str>,
    /// Akun yang sedang diganti nama (agent, id akun).
    renaming: Option<(&'static str, String)>,
    /// Konfirmasi hapus akun (agent, id akun, nama).
    confirm: Option<(&'static str, String, String)>,
    label: Entity<TextInput>,
    codes: HashMap<&'static str, Entity<TextInput>>,
    /// Kartu agent yang dibuka (rincian + akun). Bawaan tertutup agar daftar ringkas.
    open: HashSet<&'static str>,
    /// Katalog ACP Registry (P3, hanya mode rinci). None = belum dibaca.
    catalog: Option<Vec<CatalogEntry>>,
    catalog_loading: bool,
    catalog_error: Option<String>,
    cat_query: Entity<TextInput>,
    /// Id agent katalog (`reg-…`) yang sedang dipasang.
    cat_installing: HashSet<String>,
    /// Konfirmasi hapus agent katalog.
    removing: Option<&'static str>,
    /// Dialog logo kustom agent yang sedang dibuka.
    logo: Option<Entity<super::logo_dialog::LogoDialog>>,
}

/// Error status berarti agent perlu login (tombol Masuk ditawarkan).
fn needs_login(s: &AgentStatus) -> bool {
    s.error.as_ref().is_some_and(|e| e.contains(acp::host::NEEDS_LOGIN) || (!s.login.is_empty() && e.contains(s.login)))
}

impl AcpSection {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let i = cx.global::<I18n>().clone();
        let label = cx.new(|cx| TextInput::new(cx, i.t("acc.labelHint")));
        let codes = acp::agents::AGENTS.iter().map(|d| (d.id, cx.new(|cx| TextInput::new(cx, i.t("acp.acc.codeHint"))))).collect();
        // `bare`: bingkai dan latar milik search_box, bukan input (tanpa bingkai ganda).
        let cat_query = cx.new(|cx| {
            let mut ti = TextInput::new(cx, i.t("acp.cat.search"));
            ti.bare = true;
            ti
        });
        cx.observe(&cat_query, |_, _, cx| cx.notify()).detach();
        let mut me = Self {
            statuses: None,
            busy: HashMap::new(),
            heading: true,
            guided: false,
            logins: HashMap::new(),
            polling: false,
            opened: HashSet::new(),
            adding: None,
            renaming: None,
            confirm: None,
            label,
            codes,
            open: HashSet::new(),
            catalog: None,
            catalog_loading: false,
            catalog_error: None,
            cat_query,
            cat_installing: HashSet::new(),
            removing: None,
            logo: None,
        };
        me.reload(cx);
        me.poll(cx);
        me
    }

    /// Baca status login berkala selama ada login yang berjalan; tangani yang selesai.
    fn poll(&mut self, cx: &mut Context<Self>) {
        if self.polling {
            return;
        }
        self.polling = true;
        cx.spawn(async move |this, cx| loop {
            let Ok(active) = this.update(cx, |s, cx| s.poll_once(cx)) else { break };
            if !active {
                this.update(cx, |s, _| s.polling = false).ok();
                break;
            }
            cx.background_executor().timer(Duration::from_millis(500)).await;
        })
        .detach();
    }

    fn poll_once(&mut self, cx: &mut Context<Self>) -> bool {
        let mut active = false;
        let mut finished = vec![];
        for def in acp::agents::all() {
            match acp::login::view(def.id) {
                Some(v) if v.done.is_some() => finished.push((def.id, v)),
                Some(v) => {
                    active = true;
                    if let Some(url) = v.url.clone().filter(|_| !def.login_opens_browser && !self.opened.contains(def.id)) {
                        self.opened.insert(def.id);
                        cx.open_url(&url);
                    }
                    self.logins.insert(def.id, v);
                }
                None => {
                    self.logins.remove(def.id);
                }
            }
        }
        for (id, v) in finished {
            acp::login::clear(id);
            self.logins.remove(id);
            self.opened.remove(id);
            let i = cx.global::<I18n>().clone();
            let name = acp::agents::by_id(id).map(|d| d.name).unwrap_or(id);
            match v.done {
                Some(Ok(())) => {
                    let acc = v.account.clone();
                    Toasts::show(ToastInput { tone: ToastTone::Success, ..ToastInput::new(i.tp("acp.acc.signedIn", &[("name", name)])) }, cx);
                    let enabled = self.statuses.as_ref().and_then(|l| l.iter().find(|s| s.id == id)).is_some_and(|s| s.enabled);
                    // Proses agent dimulai ulang dengan kredensial baru; bila aktif, ambil daftar model sekaligus.
                    self.run(
                        id,
                        Busy::Test,
                        move || {
                            let h = acp::host();
                            h.login_finished(id, acc.as_deref());
                            if enabled {
                                return h.refresh_models(id).map(Some);
                            }
                            Ok(None)
                        },
                        cx,
                    );
                }
                Some(Err(e)) if e == "dibatalkan" => {}
                Some(Err(e)) => {
                    Toasts::show(ToastInput { tone: ToastTone::Danger, ..ToastInput::new(i.tp("acp.toast.failed", &[("name", name), ("error", &e)])) }, cx);
                }
                None => {}
            }
            self.reload(cx);
        }
        cx.notify();
        active
    }

    fn start_login(&mut self, id: &'static str, acc: Option<String>, cx: &mut Context<Self>) {
        self.opened.remove(id);
        self.codes.get(id).cloned().map(|c| c.update(cx, |c, cx| c.set_text("", cx)));
        match acp::host().start_login(id, acc.as_deref()) {
            Ok(()) => self.poll(cx),
            Err(e) => {
                let i = cx.global::<I18n>().clone();
                let name = acp::agents::by_id(id).map(|d| d.name).unwrap_or(id);
                Toasts::show(ToastInput { tone: ToastTone::Danger, ..ToastInput::new(i.tp("acp.toast.failed", &[("name", name), ("error", &e)])) }, cx);
            }
        }
        cx.notify();
    }

    /// Buka dialog logo kustom untuk provider agent `pid`.
    fn open_logo(&mut self, pid: &'static str, name: &'static str, cx: &mut Context<Self>) {
        let title = cx.global::<I18n>().tp("acp.logoFor", &[("name", name)]);
        let d = cx.new(|cx| super::logo_dialog::LogoDialog::new(pid, None, name, title, cx));
        cx.subscribe(&d, |s, _, _: &gpui::DismissEvent, cx| {
            s.logo = None;
            cx.notify();
        })
        .detach();
        self.logo = Some(d);
        cx.notify();
    }

    fn submit_code(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let Some(input) = self.codes.get(id).cloned() else { return };
        let code = input.read(cx).text().to_string();
        if let Err(e) = acp::login::submit(id, &code) {
            let i = cx.global::<I18n>().clone();
            let name = acp::agents::by_id(id).map(|d| d.name).unwrap_or(id);
            Toasts::show(ToastInput { tone: ToastTone::Danger, ..ToastInput::new(i.tp("acp.toast.failed", &[("name", name), ("error", &e)])) }, cx);
            return;
        }
        input.update(cx, |c, cx| c.set_text("", cx));
    }

    /// Aksi akun (tambah/ganti nama/pakai/hapus) di latar; galat jadi toast.
    fn account_job(&mut self, id: &'static str, job: impl FnOnce() -> Result<(), String> + Send + 'static, cx: &mut Context<Self>) {
        self.run(id, Busy::Account, move || job().map(|_| None), cx);
    }

    /// Baca ulang status semua agent di latar (mencari biner di PATH bisa lambat).
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        // Mode terpandu hanya tiga agent langganan; mode rinci ikut agent katalog yang terpasang.
        let guided = self.guided;
        let task = cx.background_spawn(async move {
            let defs: Vec<&'static acp::agents::AgentDef> = if guided { acp::agents::AGENTS.iter().collect() } else { acp::agents::all() };
            defs.into_iter().filter_map(|d| acp::host().status(d.id)).collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let list = task.await;
            this.update(cx, |s, cx| {
                s.statuses = Some(list);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Jalankan `job` di latar untuk agent `id`, tampilkan hasilnya sebagai toast, lalu muat ulang status dan
    /// beri tahu pemilih model bahwa daftar model berubah.
    fn run(&mut self, id: &'static str, kind: Busy, job: impl FnOnce() -> Result<Option<usize>, String> + Send + 'static, cx: &mut Context<Self>) {
        if self.busy.contains_key(id) {
            return;
        }
        self.busy.insert(id, kind);
        cx.notify();
        let task = cx.background_spawn(async move { job() });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.busy.remove(id);
                let i = cx.global::<I18n>().clone();
                let name = acp::agents::by_id(id).map(|d| d.name).unwrap_or(id);
                let toast = match (&r, kind) {
                    (Ok(Some(n)), _) => Some((i.tp("acp.toast.ready", &[("name", name), ("n", &n.to_string())]), ToastTone::Success)),
                    (Ok(None), Busy::Install) => Some((i.tp("acp.toast.installed", &[("name", name)]), ToastTone::Success)),
                    (Ok(None), _) => None,
                    (Err(e), _) => Some((i.tp("acp.toast.failed", &[("name", name), ("error", e)]), ToastTone::Danger)),
                };
                if let Some((title, tone)) = toast {
                    Toasts::show(ToastInput { tone, ..ToastInput::new(title) }, cx);
                }
                s.reload(cx);
                EngineStatus::models_changed(cx);
                // Ganti/hapus akun: kuota yang tampil harus milik akun yang sekarang dipakai.
                if kind == Busy::Account {
                    if let (Some(q), Some(def)) = (crate::core::quota::QuotaStore::try_global(cx), acp::agents::by_id(id)) {
                        q.update(cx, |q, cx| q.refresh(def.provider_id, cx));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn toggle(&mut self, id: &'static str, on: bool, needs_models: bool, cx: &mut Context<Self>) {
        self.run(
            id,
            Busy::Toggle,
            move || {
                let h = acp::host();
                h.set_enabled(id, on)?;
                // Aktif pertama kali: ambil daftar model sekarang agar langsung muncul di pemilih model.
                if on && needs_models {
                    return h.refresh_models(id).map(Some);
                }
                Ok(None)
            },
            cx,
        );
    }

    fn install(&mut self, id: &'static str, cx: &mut Context<Self>) {
        // Unduhan bisa ratusan MB: teks kemajuan (dari `acp::install::progress`) digambar ulang selama memasang.
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
            let alive = this
                .update(cx, |s, cx| {
                    cx.notify();
                    s.busy.get(id) == Some(&Busy::Install)
                })
                .unwrap_or(false);
            if !alive {
                break;
            }
        })
        .detach();
        self.run(
            id,
            Busy::Install,
            move || {
                let h = acp::host();
                h.install(id)?;
                if h.config(id).enabled {
                    return h.refresh_models(id).map(Some);
                }
                Ok(None)
            },
            cx,
        );
    }

    /// Baca katalog ACP Registry: cadangan dulu (langsung tampil), lalu versi terbaru dari jaringan.
    fn load_catalog(&mut self, cx: &mut Context<Self>) {
        if self.catalog_loading {
            return;
        }
        self.catalog_loading = true;
        self.catalog_error = None;
        if self.catalog.is_none() {
            let cached = acp::host().catalog_cached();
            if !cached.is_empty() {
                self.catalog = Some(cached);
            }
        }
        cx.notify();
        let task = cx.background_spawn(async move { acp::host().catalog_refresh() });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            let list = this
                .update(cx, |s, cx| {
                    s.catalog_loading = false;
                    match r {
                        Ok(list) => s.catalog = Some(list),
                        Err(e) => s.catalog_error = Some(e),
                    }
                    cx.notify();
                    s.catalog.clone().unwrap_or_default()
                })
                .unwrap_or_default();
            // Ikon resmi tiap agent diunduh sekali di latar, lalu daftar digambar ulang.
            let fetched = cx.background_spawn(async move { acp::host().catalog_fetch_icons(&list) }).await;
            if fetched > 0 {
                this.update(cx, |_, cx| cx.notify()).ok();
            }
        })
        .detach();
    }

    fn install_catalog(&mut self, e: CatalogEntry, cx: &mut Context<Self>) {
        let key = e.agent_id();
        if !self.cat_installing.insert(key.clone()) {
            return;
        }
        // Teks kemajuan unduhan digambar ulang selama memasang.
        let k2 = key.clone();
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(500)).await;
            let alive = this.update(cx, |s, cx| {
                cx.notify();
                s.cat_installing.contains(&k2)
            });
            if !alive.unwrap_or(false) {
                break;
            }
        })
        .detach();
        let name = e.name.clone();
        let task = cx.background_spawn(async move {
            let h = acp::host();
            let id = h.catalog_install(&e)?;
            // Langsung coba ambil daftar model; gagal karena belum login bukan kegagalan pasang.
            Ok::<_, String>((id, h.refresh_models(id).err()))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.cat_installing.remove(&key);
                let i = cx.global::<I18n>().clone();
                match r {
                    Ok((id, _)) => {
                        s.open.insert(id);
                        Toasts::show(ToastInput { tone: ToastTone::Success, ..ToastInput::new(i.tp("acp.toast.installed", &[("name", &name)])) }, cx);
                    }
                    Err(e) => {
                        Toasts::show(ToastInput { tone: ToastTone::Danger, ..ToastInput::new(i.tp("acp.toast.failed", &[("name", &name), ("error", &e)])) }, cx);
                    }
                }
                s.reload(cx);
                EngineStatus::models_changed(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn remove_catalog(&mut self, id: &'static str, cx: &mut Context<Self>) {
        self.removing = None;
        self.open.remove(id);
        self.run(id, Busy::Toggle, move || acp::host().catalog_remove(id).map(|_| None), cx);
    }

    /// Bagian "Agent lain": katalog ACP Registry dengan pencarian dan tombol Pasang.
    fn catalog_view(&mut self, t: &Theme, i: &I18n, cx: &mut Context<Self>) -> AnyElement {
        if self.catalog.is_none() && !self.catalog_loading && self.catalog_error.is_none() {
            self.load_catalog(cx);
        }
        let head = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .mt(t.space(4))
            .child(div().flex_1().min_w_0().flex().flex_col().child(div().text_size(t.rem(crate::theme::H3.size)).font_weight(FontWeight::SEMIBOLD).child(i.t("acp.cat.title"))).child(div().small(t).text_color(t.colors.fg_muted).child(i.t("acp.cat.desc"))))
            .child(icon_button("acp-cat-refresh", "refresh", i.t("acp.cat.refresh")).size(ControlSize::Sm).disabled(self.catalog_loading).on_click(cx.listener(|s, _, _, cx| s.load_catalog(cx))));
        let mut col = div().flex().flex_col().gap(t.space(2)).child(head);
        if let Some(e) = &self.catalog_error {
            col = col.child(div().small(t).text_color(t.colors.danger).child(i.tp("acp.cat.error", &[("error", e)])));
        }
        let Some(list) = self.catalog.clone() else {
            if self.catalog_loading {
                col = col.child(div().flex().items_center().gap(t.space(2)).small(t).text_color(t.colors.fg_muted).child(crate::ui::spinner(IconSize::Sm)).child(i.t("acp.cat.loading")));
            }
            return col.into_any_element();
        };
        col = col.child(crate::ui::search_box(self.cat_query.clone()));
        let q = self.cat_query.read(cx).text().to_lowercase();
        let installed: HashSet<&str> = acp::catalog::agents().iter().map(|d| d.id).collect();
        let rows: Vec<AnyElement> = list
            .into_iter()
            .filter(|e| q.is_empty() || e.name.to_lowercase().contains(&q) || e.description.to_lowercase().contains(&q))
            .map(|e| self.catalog_row(t, i, e, &installed, cx))
            .collect();
        if rows.is_empty() {
            col = col.child(div().small(t).text_color(t.colors.fg_muted).child(i.t("acp.cat.empty")));
        } else {
            col = col.child(crate::ui::settings_group(t, "", None, rows));
        }
        col.into_any_element()
    }

    fn catalog_row(&self, t: &Theme, i: &I18n, e: CatalogEntry, installed: &HashSet<&str>, cx: &mut Context<Self>) -> AnyElement {
        let key = e.agent_id();
        let installing = self.cat_installing.contains(&key);
        let done = installed.contains(key.as_str());
        let right: AnyElement = if installing {
            div().flex().items_center().gap(t.space(2)).child(crate::ui::spinner(IconSize::Sm)).child(div().small(t).text_color(t.colors.fg_muted).child(i.t("acp.installing"))).into_any_element()
        } else if done {
            badge(i.t("acp.cat.installed")).tone(BadgeTone::Success).into_any_element()
        } else if let Dist::Unsupported(why) = &e.dist {
            div()
                .id(SharedString::from(format!("acp-cat-na-{key}")))
                .child(badge(i.t("acp.cat.unsupported")).tone(BadgeTone::Outline))
                .tooltip(crate::ui::tooltip::text_tooltip(i.t(&format!("acp.cat.why.{why}")).into()))
                .into_any_element()
        } else {
            let entry = e.clone();
            button(SharedString::from(format!("acp-cat-inst-{key}")))
                .size(ControlSize::Sm)
                .label(i.t("acp.install"))
                .tooltip_text(i.tp("acp.cat.installTip", &[("name", &e.name), ("version", &e.version)]))
                .on_click(cx.listener(move |s, _, _, cx| s.install_catalog(entry.clone(), cx)))
                .into_any_element()
        };
        let mut name_col = div().flex_1().min_w_0().flex().flex_col().child(div().truncate().font_weight(FontWeight::MEDIUM).child(e.name.clone()));
        if !e.description.is_empty() {
            name_col = name_col.child(div().small(t).text_color(t.colors.fg_muted).truncate().child(e.description.clone()));
        }
        let logo = super::widgets::model_logo(t, cx, Some(&format!("acp-{key}")), None, &e.name, false, &format!("acp-cat-logo-{key}"));
        let mut row = div().flex().items_center().gap(t.space(2)).child(logo).child(name_col);
        if let Some(url) = e.website.clone() {
            row = row.child(icon_button(SharedString::from(format!("acp-cat-web-{key}")), "external_link", i.tp("acp.cat.website", &[("name", &e.name)])).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click(move |_, _, cx| cx.open_url(&url)));
        }
        let mut col = div().flex().flex_col().gap(t.space(1)).px(t.space(4)).py(t.space(3)).child(row.child(right));
        if installing {
            if let Some(p) = acp::install::progress(&key) {
                col = col.child(div().small(t).text_color(t.colors.fg_muted).child(p));
            }
        }
        col.into_any_element()
    }

    fn test(&mut self, id: &'static str, cx: &mut Context<Self>) {
        self.run(id, Busy::Test, move || acp::host().refresh_models(id).map(Some), cx);
    }

    fn row(&self, t: &Theme, i: &I18n, s: &AgentStatus, cx: &mut Context<Self>) -> AnyElement {
        let id = s.id;
        let busy = self.busy.get(id).copied();
        let def = acp::agents::by_id(id);
        let provider = def.map(|d| d.provider_id);
        let (tone, label) = match (&s.launch, &s.error) {
            (Err(Missing::Cli), _) => (BadgeTone::Danger, i.t("acp.status.noCli")),
            (Err(Missing::Adapter { .. }), _) => (BadgeTone::Warning, i.t("acp.status.noAdapter")),
            (Err(Missing::Node), _) => (BadgeTone::Warning, i.t("acp.status.noNode")),
            (Err(Missing::Agent), _) => (BadgeTone::Warning, i.t("acp.status.noAgent")),
            (Err(Missing::Command(_)), _) => (BadgeTone::Danger, i.t("acp.status.noCommand")),
            (Ok(_), Some(_)) if needs_login(s) => (BadgeTone::Warning, i.t("acp.status.login")),
            (Ok(_), Some(_)) => (BadgeTone::Danger, i.t("acp.status.error")),
            (Ok(_), None) if s.models > 0 => (BadgeTone::Success, i.tp("acp.status.ready", &[("n", &s.models.to_string())])),
            (Ok(_), None) => (BadgeTone::Outline, i.t("acp.status.untested")),
        };
        let launchable = s.launch.is_ok();
        let needs_models = s.models == 0;
        let expanded = self.open.contains(id) || self.logins.contains_key(id);
        // Baris ringkas: logo · nama + akun yang dipakai · status · buka/tutup · sakelar.
        let who = s.identity.iter().find(|(a, _)| *a == s.active_account).map(|(_, e)| e.clone());
        let mut name_col = div().flex_1().min_w_0().flex().flex_col().child(div().truncate().font_weight(FontWeight::MEDIUM).child(s.name));
        if let Some(w) = who {
            name_col = name_col.child(div().small(t).text_color(t.colors.fg_subtle).truncate().child(w));
        }
        let head = div()
            .id(SharedString::from(format!("acp-head-{id}")))
            .flex()
            .items_center()
            .gap(t.space(2))
            .cursor_pointer()
            .on_click(cx.listener(move |s, _, _, cx| {
                if !s.open.remove(id) {
                    s.open.insert(id);
                }
                cx.notify();
            }))
            .child(super::widgets::model_logo(t, cx, provider, None, s.name, busy.is_some(), &format!("acp-logo-{id}")))
            .child(name_col)
            .child(badge(label).tone(tone))
            .child(icon(if expanded { "chevron_up" } else { "chevron_down" }).size(IconSize::Sm).color(t.colors.fg_muted))
            .child(
                switch(SharedString::from(format!("acp-on-{id}")), "", s.enabled)
                    // Mematikan selalu boleh; menyalakan hanya bila agent bisa dijalankan.
                    .disabled(busy.is_some() || (!s.enabled && !launchable))
                    .on_change({
                        let me = cx.entity().downgrade();
                        move |on, _, cx| {
                            me.update(cx, |s, cx| s.toggle(id, on, needs_models, cx)).ok();
                        }
                    }),
            );
        let mut col = div().flex().flex_col().gap(t.space(2)).px(t.space(4)).py(t.space(3)).child(head);
        if !expanded {
            return col.into_any_element();
        }

        // Penjelasan sebab dan jalan keluar.
        let hint: Option<String> = match &s.launch {
            Err(Missing::Cli) => Some(i.tp("acp.hint.noCli", &[("name", s.name), ("cli", def.map(|d| d.cli).unwrap_or(id))])),
            Err(Missing::Adapter { npm: true }) => Some(i.t("acp.hint.noAdapter")),
            Err(Missing::Adapter { npm: false }) | Err(Missing::Node) => Some(i.t("acp.hint.noNode")),
            Err(Missing::Agent) => Some(i.t("acp.hint.noAgent")),
            Err(Missing::Command(c)) => Some(i.tp("acp.hint.noCommand", &[("cmd", c)])),
            Ok(_) => None,
        };
        if let Some(h) = hint {
            col = col.child(div().small(t).text_color(t.colors.fg_muted).child(h));
        }
        if let Some(e) = &s.error {
            col = col.child(div().small(t).text_color(t.colors.danger).child(e.clone()));
        }

        let login = s.login.to_string();
        let mut actions = div().flex().flex_wrap().items_center().gap(t.space(2));
        let can_install = match &s.launch {
            Err(Missing::Adapter { npm }) => *npm,
            Err(Missing::Agent) => true,
            Err(Missing::Node) => acp::install::node_installable(),
            _ => false,
        };
        if busy == Some(Busy::Install) {
            if let Some(p) = acp::install::progress(id) {
                col = col.child(div().small(t).text_color(t.colors.fg_muted).child(p));
            }
        }
        if can_install {
            let installing = busy == Some(Busy::Install);
            actions = actions.child(
                button(SharedString::from(format!("acp-inst-{id}")))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Solid)
                    .label(i.t(if installing { "acp.installing" } else { "acp.install" }))
                    .disabled(busy.is_some())
                    .on_click(cx.listener(move |s, _, _, cx| s.install(id, cx))),
            );
        }
        if let Ok(cmd) = &s.launch {
            let testing = matches!(busy, Some(Busy::Test | Busy::Toggle));
            actions = actions.child(
                button(SharedString::from(format!("acp-test-{id}")))
                    .size(ControlSize::Sm)
                    .child(icon("ping").size(IconSize::Sm))
                    .label(i.t(if testing { "acp.testing" } else { "acp.test" }))
                    // Perintah lengkap hanya di tooltip: berguna untuk diagnosis, terlalu teknis untuk ditampilkan.
                    .tooltip_text(i.tp("acp.launch", &[("cmd", cmd)]))
                    .disabled(busy.is_some())
                    .on_click(cx.listener(move |s, _, _, cx| s.test(id, cx))),
            );
        }
        let catalog = acp::catalog::is_catalog(id);
        if !login.is_empty() {
            actions = actions.child(
                icon_button(SharedString::from(format!("acp-login-{id}")), "copy", i.tp("acp.copyLogin", &[("cmd", &login)])).size(ControlSize::Sm).on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(login.clone()));
                    let title = cx.global::<I18n>().t("onb.sys.copied");
                    Toasts::show(ToastInput { timeout_ms: Some(2500), ..ToastInput::new(title) }, cx);
                }),
            );
        }
        if let Some(def) = acp::agents::by_id(id) {
            let (pid, name) = (def.provider_id, def.name);
            actions = actions.child(
                button(SharedString::from(format!("acp-logo-btn-{id}")))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .child(icon("image").size(IconSize::Sm))
                    .label(i.t("acp.logo"))
                    .tooltip_text(i.tp("acp.logoTip", &[("name", name)]))
                    .on_click(cx.listener(move |s, _, _, cx| s.open_logo(pid, name, cx))),
            );
        }
        // Agent katalog: tanpa akun terpisah; login lewat agent itu sendiri, dan bisa dihapus dari Zandor.
        if catalog {
            if s.cli.is_some() {
                actions = actions.child(
                    button(SharedString::from(format!("acp-cat-login-{id}")))
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .child(icon("user").size(IconSize::Sm))
                        .label(i.t("acp.acc.login"))
                        .disabled(busy.is_some() || self.logins.contains_key(id))
                        .on_click(cx.listener(move |s, _, _, cx| s.start_login(id, None, cx))),
                );
            }
            actions = actions.child(div().flex_1()).child(
                button(SharedString::from(format!("acp-cat-rm-{id}")))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .label(i.t("acp.cat.remove"))
                    .disabled(busy.is_some())
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.removing = Some(id);
                        cx.notify();
                    })),
            );
        }
        let mut col = col.child(actions);
        if catalog && self.removing == Some(id) {
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().flex_1().min_w_0().small(t).child(i.tp("acp.cat.removeConfirm", &[("name", s.name)])))
                    .child(button(SharedString::from(format!("acp-cat-rmok-{id}"))).size(ControlSize::Sm).variant(ButtonVariant::Danger).label(i.t("acc.remove")).on_click(cx.listener(move |s, _, _, cx| s.remove_catalog(id, cx))))
                    .child(button(SharedString::from(format!("acp-cat-rmno-{id}"))).size(ControlSize::Sm).label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| {
                        s.removing = None;
                        cx.notify();
                    }))),
            );
        }
        if let Some(v) = self.logins.get(id).filter(|_| catalog) {
            col = col.child(self.login_panel(t, i, id, v, cx));
        }
        if s.cli.is_none() || !acp::agents::by_id(id).is_some_and(acp::agents::supports_accounts) {
            return col.into_any_element();
        }
        col.child(self.accounts(t, i, s, cx)).into_any_element()
    }

    /// Daftar akun agent: login sistem + akun terpisah, masing-masing bisa dipakai dan login dari sini.
    fn accounts(&self, t: &Theme, i: &I18n, s: &AgentStatus, cx: &mut Context<Self>) -> AnyElement {
        let id = s.id;
        let busy = self.busy.contains_key(id);
        let login = self.logins.get(id);
        let logging_in = login.is_some();
        let home = acp::agents::by_id(id).map(|d| format!("~/{}", d.home_dir)).unwrap_or_default();
        let signed = |acc: &Option<String>| s.signed_in.iter().find(|(a, _)| a == acc).and_then(|(_, v)| *v);

        let mut col = div()
            .flex()
            .flex_col()
            .gap(t.space(1))
            .p(t.space(2))
            .rounded(t.rem(crate::theme::rem::RADIUS_MD))
            .bg(t.colors.surface)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().font_weight(FontWeight::MEDIUM).child(i.t("acc.title")))
                    .child(div().flex_1())
                    .when(self.adding != Some(id), |d| {
                        d.child(
                            button(SharedString::from(format!("acp-acc-add-{id}")))
                                .size(ControlSize::Sm)
                                .child(icon("plus").size(IconSize::Sm))
                                .label(i.t("acc.add"))
                                .disabled(busy)
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.adding = Some(id);
                                    s.renaming = None;
                                    s.label.update(cx, |l, cx| l.set_text("", cx));
                                    cx.notify();
                                })),
                        )
                    }),
            );

        // Baris: (id akun, nama, keterangan)
        let mut rows: Vec<(Option<String>, String, Option<String>)> = vec![(None, i.t("acp.acc.system"), Some(home))];
        rows.extend(s.accounts.iter().map(|a| (Some(a.id.clone()), a.label.clone(), None)));
        for (acc, name, mut sub) in rows {
            if let Some((_, e)) = s.identity.iter().find(|(a, _)| *a == acc) {
                sub = Some(e.clone());
            }
            let key = acc.clone().unwrap_or_else(|| "sys".into());
            let active = s.active_account == acc;
            let mut row = div().flex().items_center().gap(t.space(2)).py(t.space(1));
            if let (Some(a), Some((rid, racc))) = (&acc, &self.renaming) {
                if *rid == id && racc == a {
                    let a2 = a.clone();
                    row = row
                        .child(div().flex_1().child(self.label.clone()))
                        .child(button(SharedString::from(format!("acp-acc-rs-{id}-{key}"))).size(ControlSize::Sm).variant(ButtonVariant::Solid).label(i.t("pv.save")).on_click(cx.listener(move |s, _, _, cx| {
                            let label = s.label.read(cx).text().to_string();
                            let a = a2.clone();
                            s.renaming = None;
                            s.account_job(id, move || acp::host().rename_account(id, &a, &label), cx);
                        })))
                        .child(button(SharedString::from(format!("acp-acc-rc-{id}-{key}"))).size(ControlSize::Sm).label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| {
                            s.renaming = None;
                            cx.notify();
                        })));
                    col = col.child(row);
                    continue;
                }
            }
            if let (Some(a), Some((cid, cacc, _))) = (&acc, &self.confirm) {
                if *cid == id && cacc == a {
                    let a2 = a.clone();
                    row = row
                        .child(div().flex_1().min_w_0().small(t).child(i.tp("acp.acc.confirm", &[("name", &name)])))
                        .child(button(SharedString::from(format!("acp-acc-cd-{id}-{key}"))).size(ControlSize::Sm).variant(ButtonVariant::Danger).label(i.t("acc.remove")).on_click(cx.listener(move |s, _, _, cx| {
                            let a = a2.clone();
                            s.confirm = None;
                            s.account_job(id, move || acp::host().remove_account(id, &a), cx);
                        })))
                        .child(button(SharedString::from(format!("acp-acc-cc-{id}-{key}"))).size(ControlSize::Sm).label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| {
                            s.confirm = None;
                            cx.notify();
                        })));
                    col = col.child(row);
                    continue;
                }
            }
            let (tone, status) = match signed(&acc) {
                Some(true) => (BadgeTone::Success, i.t("acp.acc.in")),
                Some(false) => (BadgeTone::Warning, i.t("acp.acc.out")),
                None => (BadgeTone::Outline, i.t("acp.acc.unknown")),
            };
            let mut name_col = div().flex_1().min_w_0().flex().flex_col().child(div().truncate().child(name.clone()));
            if let Some(sub) = sub {
                name_col = name_col.child(div().small(t).text_color(t.colors.fg_subtle).truncate().child(sub));
            }
            row = row.child(name_col).child(badge(status).tone(tone));
            row = row.child(if active {
                badge(i.t("acc.active")).tone(BadgeTone::Success).into_any_element()
            } else {
                let a = acc.clone();
                button(SharedString::from(format!("acp-acc-use-{id}-{key}")))
                    .size(ControlSize::Sm)
                    .tooltip_text(i.tp("acc.useFor", &[("name", &name)]))
                    .label(i.t("acc.use"))
                    .disabled(busy)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        let a = a.clone();
                        s.account_job(id, move || acp::host().set_active_account(id, a.as_deref()), cx);
                    }))
                    .into_any_element()
            });
            let a = acc.clone();
            row = row.child(
                button(SharedString::from(format!("acp-acc-in-{id}-{key}")))
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .child(icon("user").size(IconSize::Sm))
                    .label(i.t(if signed(&acc) == Some(true) { "acp.acc.relogin" } else { "acp.acc.login" }))
                    .disabled(busy || logging_in)
                    .on_click(cx.listener(move |s, _, _, cx| s.start_login(id, a.clone(), cx))),
            );
            if let Some(a) = acc.clone() {
                let (a1, a2, n1, lbl) = (a.clone(), a.clone(), name.clone(), name.clone());
                row = row
                    .child(icon_button(SharedString::from(format!("acp-acc-ren-{id}-{key}")), "edit", i.tp("acc.renameFor", &[("name", &name)])).size(ControlSize::Sm).disabled(busy).on_click(cx.listener(move |s, _, _, cx| {
                        s.label.update(cx, |l, cx| l.set_text(lbl.clone(), cx));
                        s.renaming = Some((id, a1.clone()));
                        s.adding = None;
                        cx.notify();
                    })))
                    .child(icon_button(SharedString::from(format!("acp-acc-del-{id}-{key}")), "close", i.tp("acc.removeFor", &[("name", &name)])).size(ControlSize::Sm).disabled(busy).on_click(cx.listener(move |s, _, _, cx| {
                        s.confirm = Some((id, a2.clone(), n1.clone()));
                        cx.notify();
                    })));
            }
            col = col.child(row);
        }

        if self.adding == Some(id) {
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().flex_1().child(self.label.clone()))
                    .child(button(SharedString::from(format!("acp-acc-save-{id}"))).size(ControlSize::Sm).variant(ButtonVariant::Solid).label(i.t("acc.add")).on_click(cx.listener(move |s, _, _, cx| {
                        let label = s.label.read(cx).text().to_string();
                        s.adding = None;
                        s.account_job(id, move || acp::host().add_account(id, &label).map(|_| ()), cx);
                    })))
                    .child(button(SharedString::from(format!("acp-acc-cancel-{id}"))).size(ControlSize::Sm).label(i.t("ui.cancel")).on_click(cx.listener(|s, _, _, cx| {
                        s.adding = None;
                        cx.notify();
                    }))),
            );
        }

        if let Some(v) = login {
            col = col.child(self.login_panel(t, i, id, v, cx));
        }
        col.into_any_element()
    }

    /// Baris mode terpandu: logo · nama + langganan · status · satu aksi utama, lalu penanda langkah 1-2-3.
    fn guided_row(&self, t: &Theme, i: &I18n, s: &AgentStatus, cx: &mut Context<Self>) -> AnyElement {
        let id = s.id;
        let busy = self.busy.get(id).copied();
        let login = self.logins.get(id);
        let phase = guided_phase(s, busy, login.is_some());
        let def = acp::agents::by_id(id);
        let (tone, label) = match phase {
            Phase::Unavailable => (BadgeTone::Danger, i.t("acp.status.noCli")),
            Phase::NeedInstall => (BadgeTone::Outline, i.t("acp.status.noAgent")),
            Phase::Installing => (BadgeTone::Neutral, i.t("acp.installing")),
            Phase::NeedLogin => (BadgeTone::Warning, i.t("acp.status.login")),
            Phase::LoggingIn => (BadgeTone::Neutral, i.t("acp.acc.waiting")),
            Phase::Checking => (BadgeTone::Neutral, i.t("acp.guided.checking")),
            Phase::NeedEnable => (BadgeTone::Outline, i.t("acp.guided.ready")),
            Phase::Ready if s.models > 0 => (BadgeTone::Success, i.tp("acp.status.ready", &[("n", &s.models.to_string())])),
            Phase::Ready => (BadgeTone::Success, i.t("acp.guided.ready")),
        };
        let solid = |key: &str| button(SharedString::from(format!("acp-g-{id}"))).size(ControlSize::Sm).variant(ButtonVariant::Solid).label(i.t(key));
        let action: Option<AnyElement> = match phase {
            Phase::NeedInstall => Some(solid("acp.install").on_click(cx.listener(move |s, _, _, cx| s.install(id, cx))).into_any_element()),
            Phase::NeedLogin => {
                let acc = s.active_account.clone();
                Some(solid("acp.acc.login").on_click(cx.listener(move |s, _, _, cx| s.start_login(id, acc.clone(), cx))).into_any_element())
            }
            Phase::NeedEnable => {
                let needs_models = s.models == 0;
                Some(solid("acp.guided.enable").tooltip_text(i.tp("acp.guided.enableTip", &[("name", s.name)])).on_click(cx.listener(move |s, _, _, cx| s.toggle(id, true, needs_models, cx))).into_any_element())
            }
            Phase::Installing | Phase::LoggingIn | Phase::Checking => Some(crate::ui::spinner(IconSize::Sm).into_any_element()),
            Phase::Ready => Some(icon("check").size(IconSize::Sm).color(t.colors.success).into_any_element()),
            Phase::Unavailable => None,
        };
        let installed = !matches!(phase, Phase::Unavailable | Phase::NeedInstall | Phase::Installing);
        let signed = matches!(phase, Phase::NeedEnable | Phase::Ready);
        let steps = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(t.space(3))
            .child(guided_step(t, 1, i.t("acp.guided.step.install"), installed, !installed))
            .child(guided_step(t, 2, i.t("acp.guided.step.login"), signed, installed && !signed))
            .child(guided_step(t, 3, i.t("acp.guided.step.ready"), phase == Phase::Ready, signed && phase != Phase::Ready));
        let mut head = div()
            .flex()
            .items_center()
            .gap(t.space(2))
            .child(super::widgets::model_logo(t, cx, def.map(|d| d.provider_id), None, s.name, busy.is_some() || login.is_some(), &format!("acp-g-logo-{id}")))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().child(s.name))
                    .child(div().small(t).text_color(t.colors.fg_muted).truncate().child(s.identity.iter().find(|(a, _)| *a == s.active_account).map(|(_, e)| e.clone()).unwrap_or_else(|| i.t(&format!("acp.plan.{id}"))))),
            )
            .child(badge(label).tone(tone));
        if let Some(a) = action {
            head = head.child(a);
        }
        let mut col = div().flex().flex_col().gap(t.space(2)).px(t.space(4)).py(t.space(3)).child(head).child(steps);
        match phase {
            Phase::Installing => {
                if let Some(p) = acp::install::progress(id) {
                    col = col.child(div().small(t).text_color(t.colors.fg_muted).child(p));
                }
            }
            Phase::Unavailable => {
                let hint = match &s.launch {
                    Err(Missing::Command(c)) => i.tp("acp.hint.noCommand", &[("cmd", c)]),
                    Err(Missing::Node) | Err(Missing::Adapter { .. }) => i.t("acp.hint.noNode"),
                    _ => i.tp("acp.hint.noCli", &[("name", s.name), ("cli", def.map(|d| d.cli).unwrap_or(id))]),
                };
                col = col.child(div().small(t).text_color(t.colors.fg_muted).child(hint));
            }
            _ => {}
        }
        // Error selain "perlu login" (sudah jadi langkah Masuk): satu baris, teks lengkap di tooltip.
        if let Some(e) = s.error.as_ref().filter(|_| !needs_login(s) && phase != Phase::LoggingIn) {
            col = col.child(div().id(SharedString::from(format!("acp-g-err-{id}"))).small(t).text_color(t.colors.danger).truncate().child(e.clone()).tooltip(crate::ui::tooltip::text_tooltip(e.clone().into())));
        }
        if let Some(v) = login {
            col = col.child(self.login_panel(t, i, id, v, cx));
        }
        col.into_any_element()
    }

    /// Panel login yang berjalan: tautan, petunjuk CLI terakhir, kolom kode, batal.
    fn login_panel(&self, t: &Theme, i: &I18n, id: &'static str, v: &LoginView, cx: &mut Context<Self>) -> AnyElement {
        let opens = acp::agents::by_id(id).is_some_and(|d| d.login_opens_browser);
        let mut col = div()
            .flex()
            .flex_col()
            .gap(t.space(2))
            .mt(t.space(1))
            .pt(t.space(2))
            .border_t_1()
            .border_color(t.colors.border_soft)
            .child(div().flex().items_center().gap(t.space(2)).child(crate::ui::spinner(IconSize::Sm)).child(div().small(t).child(i.t(if v.url.is_some() { "acp.acc.waiting" } else { "acp.acc.starting" }))));
        if let Some(url) = v.url.clone() {
            let u2 = url.clone();
            col = col.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(t.space(2))
                    .child(button(SharedString::from(format!("acp-login-open-{id}"))).size(ControlSize::Sm).variant(ButtonVariant::Solid).child(icon("external_link").size(IconSize::Sm)).label(i.t(if opens { "acp.acc.openAgain" } else { "acp.acc.open" })).on_click(move |_, _, cx| cx.open_url(&url)))
                    .child(button(SharedString::from(format!("acp-login-copy-{id}"))).size(ControlSize::Sm).variant(ButtonVariant::Ghost).child(icon("copy").size(IconSize::Sm)).label(i.t("acp.acc.copyUrl")).on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(u2.clone()));
                        let title = cx.global::<I18n>().t("onb.sys.copied");
                        Toasts::show(ToastInput { timeout_ms: Some(2500), ..ToastInput::new(title) }, cx);
                    })),
            );
        }
        if let Some(last) = v.tail.iter().rev().find(|l| crate::core::acp::login::find_url(l).is_none()) {
            col = col.child(div().small(t).text_color(t.colors.fg_subtle).truncate().child(last.clone()));
        }
        let mut code_row = div().flex().items_center().gap(t.space(2));
        if let Some(input) = self.codes.get(id) {
            code_row = code_row.child(div().flex_1().child(input.clone())).child(button(SharedString::from(format!("acp-login-send-{id}"))).size(ControlSize::Sm).label(i.t("acp.acc.sendCode")).on_click(cx.listener(move |s, _, _, cx| s.submit_code(id, cx))));
        }
        code_row = code_row.child(button(SharedString::from(format!("acp-login-cancel-{id}"))).size(ControlSize::Sm).variant(ButtonVariant::Ghost).label(i.t("ui.cancel")).on_click(cx.listener(move |s, _, _, cx| {
            acp::login::cancel(id);
            s.logins.remove(id);
            s.opened.remove(id);
            cx.notify();
        })));
        col.child(div().small(t).text_color(t.colors.fg_muted).child(i.t("acp.acc.codeNote"))).child(code_row).into_any_element()
    }
}

impl Render for AcpSection {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let i = cx.global::<I18n>().clone();
        let mut col = div().flex().flex_col().gap(t.space(2));
        if self.heading {
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.space(2))
                    .child(div().flex_1().min_w_0().flex().flex_col().child(div().text_size(t.rem(crate::theme::H3.size)).font_weight(FontWeight::SEMIBOLD).child(i.t("acp.title"))).child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("acp.body"))))
                    .child(
                        icon_button("acp-recheck", "refresh", i.t("acp.recheck"))
                            .size(ControlSize::Sm)
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.statuses = None;
                                s.reload(cx);
                                cx.notify();
                            })),
                    ),
            );
        }
        match self.statuses.clone() {
            None => col = col.child(div().flex().items_center().gap(t.space(2)).small(&t).text_color(t.colors.fg_muted).child(crate::ui::spinner(IconSize::Sm)).child(i.t("acp.checking"))),
            Some(list) => {
                if self.guided {
                    let rows = list.iter().map(|s| self.guided_row(&t, &i, s, cx)).collect();
                    col = col
                        .child(crate::ui::settings_group(&t, "", Some(i.t("acp.guided.groupDesc").into()), rows))
                        .child(div().small(&t).text_color(t.colors.fg_muted).child(i.t("acp.guided.note")));
                    return col;
                }
                // v2: semua agent di dalam satu kartu, dipisah hairline.
                let rows = list.iter().map(|s| self.row(&t, &i, s, cx)).collect();
                col = col.child(div().mt(t.space(2)).child(crate::ui::settings_group(&t, "", None, rows)));
                col = col.child(self.catalog_view(&t, &i, cx));
                if let Some(d) = self.logo.clone() {
                    col = col.child(d);
                }
            }
        }
        col
    }
}

/// Tahap agent di mode terpandu.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Tidak bisa dipasang otomatis (mis. platform tanpa program resmi, perintah kustom hilang).
    Unavailable,
    NeedInstall,
    Installing,
    NeedLogin,
    LoggingIn,
    /// Uji koneksi / mengaktifkan sedang berjalan.
    Checking,
    /// Sudah masuk, tetapi belum diaktifkan (model belum tampil di pemilih model).
    NeedEnable,
    Ready,
}

fn guided_phase(s: &AgentStatus, busy: Option<Busy>, logging_in: bool) -> Phase {
    match busy {
        Some(Busy::Install) => return Phase::Installing,
        Some(Busy::Test | Busy::Toggle) => return Phase::Checking,
        _ => {}
    }
    if logging_in {
        return Phase::LoggingIn;
    }
    match &s.launch {
        Err(Missing::Adapter { npm: true } | Missing::Agent) => return Phase::NeedInstall,
        Err(Missing::Node) if acp::install::node_installable() => return Phase::NeedInstall,
        Err(_) => return Phase::Unavailable,
        Ok(_) => {}
    }
    let signed = s.signed_in.iter().find(|(a, _)| *a == s.active_account).and_then(|(_, v)| *v);
    // Error login dari agent paling bisa dipercaya; berkas kredensial tidak selalu ada (mis. login lewat keyring OS),
    // jadi "belum masuk" menurut berkas hanya dipakai bila agent belum pernah berhasil memberi model.
    let login_err = needs_login(s);
    if login_err || (signed == Some(false) && s.models == 0) {
        return Phase::NeedLogin;
    }
    if s.enabled { Phase::Ready } else { Phase::NeedEnable }
}

/// Penanda satu langkah: centang bila selesai, nomor bila belum; langkah sekarang lebih tegas.
fn guided_step(t: &Theme, n: usize, label: String, done: bool, now: bool) -> AnyElement {
    let mark = if done {
        icon("check").size(IconSize::Sm).color(t.colors.success).into_any_element()
    } else {
        div().child(format!("{n}.")).into_any_element()
    };
    div().flex().items_center().gap(t.space(1)).small(t).text_color(if now || done { t.colors.fg } else { t.colors.fg_muted }).child(mark).child(label).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(launch: Result<String, Missing>) -> AgentStatus {
        AgentStatus {
            id: "codex",
            name: "Codex",
            login: "codex login",
            needs_adapter: true,
            enabled: false,
            launch,
            cli: None,
            models: 0,
            running: false,
            error: None,
            accounts: vec![],
            active_account: None,
            signed_in: vec![(None, Some(false))],
            identity: vec![],
        }
    }

    #[test]
    fn tahap_terpandu_mengikuti_status() {
        assert_eq!(guided_phase(&st(Err(Missing::Agent)), None, false), Phase::NeedInstall);
        assert_eq!(guided_phase(&st(Err(Missing::Adapter { npm: true })), None, false), Phase::NeedInstall);
        assert_eq!(guided_phase(&st(Err(Missing::Adapter { npm: false })), None, false), Phase::Unavailable);
        assert_eq!(guided_phase(&st(Err(Missing::Command("x".into()))), None, false), Phase::Unavailable);
        assert_eq!(guided_phase(&st(Err(Missing::Agent)), Some(Busy::Install), false), Phase::Installing);
        let mut s = st(Ok("codex".into()));
        assert_eq!(guided_phase(&s, None, false), Phase::NeedLogin);
        assert_eq!(guided_phase(&s, None, true), Phase::LoggingIn);
        // Berkas kredensial tidak ada, tetapi agent sudah memberi model: dianggap sudah masuk.
        s.models = 3;
        assert_eq!(guided_phase(&s, None, false), Phase::NeedEnable);
        s.enabled = true;
        assert_eq!(guided_phase(&s, None, false), Phase::Ready);
        assert_eq!(guided_phase(&s, Some(Busy::Test), false), Phase::Checking);
        s.error = Some("Codex belum login. jalankan `codex login`".into());
        assert_eq!(guided_phase(&s, None, false), Phase::NeedLogin);
        s.error = None;
        s.signed_in = vec![(None, Some(true))];
        s.models = 0;
        assert_eq!(guided_phase(&s, None, false), Phase::Ready);
    }
}
