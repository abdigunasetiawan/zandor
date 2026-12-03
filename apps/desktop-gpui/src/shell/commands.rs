//! Registry perintah — id, kunci judul, grup, pintasan sama persis dengan CommandCenter.tsx & ShellLayout.tsx.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    App,
    View,
    Help,
    Dev,
}

#[derive(Clone, Copy, Debug)]
pub struct CommandDef {
    pub id: &'static str,
    pub title_key: &'static str,
    pub group: Group,
    pub shortcut: Option<&'static str>,
    pub keywords: &'static [&'static str],
}

const fn c(id: &'static str, title_key: &'static str, group: Group, shortcut: Option<&'static str>) -> CommandDef {
    CommandDef { id, title_key, group, shortcut, keywords: &[] }
}

pub const COMMANDS: &[CommandDef] = &[
    c("app.openSettings", "cmd.openSettings", Group::App, Some("Ctrl+,")),
    c("chat.new", "cmd.newChat", Group::App, Some("Ctrl+N")),
    c("app.providers", "cmd.providers", Group::App, None),
    c("app.memory", "cmd.memory", Group::App, None),
    c("app.automation", "cmd.automation", Group::App, None),
    CommandDef { id: "app.usage", title_key: "cmd.usage", group: Group::App, shortcut: None, keywords: &["usage", "pemakaian", "biaya", "cost", "token", "kuota", "limit"] },
    c("app.appearance", "cmd.appearance", Group::App, None),
    CommandDef { id: "app.restart", title_key: "cmd.restart", group: Group::App, shortcut: None, keywords: &["restart", "reload", "mulai ulang", "muat ulang", "relaunch"] },
    c("app.goHome", "cmd.goHome", Group::App, None),
    c("nav.back", "cmd.back", Group::App, Some("Alt+ArrowLeft")),
    c("nav.forward", "cmd.forward", Group::App, Some("Alt+ArrowRight")),
    c("app.palette", "cmd.palette", Group::App, Some("Ctrl+K")),
    c("app.searchSessions", "cmd.searchSessions", Group::App, Some("Ctrl+Shift+F")),
    c("view.zoomIn", "cmd.zoomIn", Group::View, Some("Ctrl+=")),
    c("view.zoomOut", "cmd.zoomOut", Group::View, Some("Ctrl+-")),
    c("view.zoomReset", "cmd.zoomReset", Group::View, Some("Ctrl+0")),
    c("view.toggleTheme", "cmd.toggleTheme", Group::View, Some("Ctrl+Alt+T")),
    c("view.langId", "cmd.langId", Group::View, None),
    c("view.langEn", "cmd.langEn", Group::View, None),
    CommandDef { id: "backdrop.auto", title_key: "cmd.backdrop.auto", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.off", title_key: "cmd.backdrop.off", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.fuji", title_key: "cmd.backdrop.fuji", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.aurora", title_key: "cmd.backdrop.aurora", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.stars", title_key: "cmd.backdrop.stars", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.sunset", title_key: "cmd.backdrop.sunset", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.rain", title_key: "cmd.backdrop.rain", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.snow", title_key: "cmd.backdrop.snow", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.fireworks", title_key: "cmd.backdrop.fireworks", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.reef", title_key: "cmd.backdrop.reef", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.room", title_key: "cmd.backdrop.room", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.beach", title_key: "cmd.backdrop.beach", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.sakura", title_key: "cmd.backdrop.sakura", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.city", title_key: "cmd.backdrop.city", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "mascot.owl", title_key: "cmd.mascot.owl", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu", "owl", "kucing", "cat"] },
    CommandDef { id: "mascot.cat", title_key: "cmd.mascot.cat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu", "owl", "kucing", "cat"] },
    CommandDef { id: "mascot.auto", title_key: "cmd.mascot.auto", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu", "owl", "kucing", "cat"] },
    CommandDef { id: "mascot.off", title_key: "cmd.mascot.off", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu", "owl", "kucing", "cat"] },
    CommandDef { id: "mascot.penguin", title_key: "cmd.mascot.penguin", group: Group::View, shortcut: None, keywords: &["maskot", "mascot"] },
    CommandDef { id: "mascot.crab", title_key: "cmd.mascot.crab", group: Group::View, shortcut: None, keywords: &["maskot", "mascot"] },
    CommandDef { id: "mascot.turtle", title_key: "cmd.mascot.turtle", group: Group::View, shortcut: None, keywords: &["maskot", "mascot"] },
    CommandDef { id: "mascot.frog", title_key: "cmd.mascot.frog", group: Group::View, shortcut: None, keywords: &["maskot", "mascot"] },
    c("view.toggleSidebar", "cmd.toggleSidebar", Group::View, Some("Ctrl+1")),
    c("view.toggleChat", "cmd.toggleChat", Group::View, Some("Ctrl+2")),
    c("view.toggleDocs", "cmd.toggleDocs", Group::View, Some("Ctrl+3")),
    c("view.toggleTools", "cmd.toggleTools", Group::View, Some("Ctrl+4")),
    c("view.toggleRail", "cmd.toggleRail", Group::View, Some("Ctrl+5")),
    c("view.smartResize", "cmd.smartResize", Group::View, Some("Ctrl+Alt+0")),
    c("view.resetLayout", "cmd.resetLayout", Group::View, None),
    CommandDef { id: "view.fullscreen", title_key: "cmd.fullscreen", group: Group::View, shortcut: Some("F11"), keywords: &["fullscreen", "layar penuh", "full", "taskbar"] },
    c("dev.designSystem", "cmd.designSystem", Group::Dev, None),
    c("dev.screens", "cmd.screens", Group::Dev, None),
    c("dev.labs", "cmd.labs", Group::Dev, None),
    CommandDef { id: "dev.tools", title_key: "cmd.devTools", group: Group::Dev, shortcut: Some("Ctrl+Shift+D"), keywords: &["dev", "log", "logs", "galat", "error", "diagnostik", "debug"] },
    c("dev.deleteChats", "cmd.deleteChats", Group::Dev, None),
    c("help.about", "cmd.about", Group::Help, None),
    c("help.tour", "cmd.tour", Group::Help, None),
    CommandDef {
        id: "image.generate",
        title_key: "cmd.generateImage",
        group: Group::App,
        shortcut: None,
        keywords: &["image", "gambar", "generate", "dall-e", "gemini"],
    },
    c("window.close", "cmd.closeWindow", Group::App, None),
];

pub fn find(id: &str) -> Option<&'static CommandDef> {
    COMMANDS.iter().find(|c| c.id == id)
}

/// Perintah yang paling berguna saat `panel` sedang dipakai (urutan = urutan tampil di palet).
/// Perintah yang tidak ada di registry diabaikan oleh pemanggil; tes menjaga semuanya valid.
pub fn relevant_for(panel: super::state::PanelId) -> &'static [&'static str] {
    use super::state::PanelId::*;
    match panel {
        Sidebar => &["chat.new", "app.searchSessions", "app.automation", "app.memory", "view.toggleSidebar"],
        Chat => &["chat.new", "app.searchSessions", "image.generate", "app.providers", "app.memory", "view.toggleChat"],
        Docs => &["view.toggleDocs", "image.generate", "view.smartResize", "view.zoomIn", "view.zoomOut", "view.zoomReset"],
        Tools | Rail => &["view.toggleTools", "view.toggleRail", "view.smartResize", "view.resetLayout"],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn semua_judul_ada_di_i18n() {
        let id = crate::i18n::I18n::new(crate::i18n::Locale::Id);
        for c in super::COMMANDS {
            assert_ne!(id.t(c.title_key), c.title_key, "kunci i18n hilang: {}", c.title_key);
        }
    }

    #[test]
    fn perintah_relevan_semuanya_terdaftar() {
        use crate::shell::state::PANEL_IDS;
        for p in PANEL_IDS {
            assert!(!super::relevant_for(p).is_empty());
            for id in super::relevant_for(p) {
                assert!(super::find(id).is_some(), "perintah relevan tak terdaftar: {id}");
                assert_ne!(*id, "app.palette");
            }
        }
    }
}


/// Pintasan efektif satu perintah (override Tampilan → Shortcut, atau bawaan).
pub fn shortcut_of(id: &str, cx: &gpui::App) -> Option<String> {
    let ov = crate::core::appearance::AppearanceStore::global(cx).read(cx).shortcuts.get(id).cloned();
    ov.or_else(|| find(id).and_then(|c| c.shortcut).map(String::from))
}

/// Perintah yang memakai combo ini (memperhitungkan override).
pub fn command_for_combo(combo: &str, cx: &gpui::App) -> Option<&'static CommandDef> {
    COMMANDS.iter().find(|c| shortcut_of(c.id, cx).as_deref() == Some(combo))
}

/// Ubah pintasan; galat bila bentrok dengan perintah lain.
pub fn set_shortcut(id: &str, combo: Option<&str>, cx: &mut gpui::App) -> Result<(), String> {
    if let Some(c) = combo {
        if let Some(other) = COMMANDS.iter().find(|o| o.id != id && shortcut_of(o.id, cx).as_deref() == Some(c)) {
            return Err(format!("bentrok: {c} sudah dipakai {}", other.id));
        }
    }
    let def = find(id).and_then(|c| c.shortcut);
    let value = combo.filter(|c| Some(*c) != def);
    crate::core::appearance::AppearanceStore::global(cx).update(cx, |s, cx| s.set_shortcut(id, value, cx));
    Ok(())
}
