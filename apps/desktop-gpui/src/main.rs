//! Zandor — rewrite ke Rust + GPUI.
// Build rilis = aplikasi GUI Windows: tanpa jendela konsol (cmd) yang ikut terbuka. Build debug tetap berkonsol
// supaya log `eprintln!` terlihat saat pengembangan.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod assets;
mod core;
mod i18n;
mod perf;
mod shell;
mod theme;
mod ui;

// ---- Backend bersama dengan Tauri: sumber tunggal di apps/desktop/src-tauri/src ----
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/bundled_skills.rs"]
mod bundled_skills;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/files.rs"]
mod files;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/git.rs"]
mod git;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/jobs.rs"]
mod jobs;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/memory.rs"]
mod memory;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/providers.rs"]
mod providers;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/registry.rs"]
mod registry;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/secrets.rs"]
mod secrets;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/shells.rs"]
mod shells;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/syscheck.rs"]
mod syscheck;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/fonts.rs"]
mod fonts;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/images.rs"]
mod images;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/office_check.rs"]
mod office_check;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/openvsx.rs"]
mod openvsx;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/openwith.rs"]
mod openwith;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/control.rs"]
mod control;
#[allow(dead_code, unused_imports)]
#[path = "../../desktop/src-tauri/src/netprobe.rs"]
mod netprobe;
#[allow(dead_code)]
#[path = "../../desktop/src-tauri/src/liveserver.rs"]
mod liveserver;
#[allow(dead_code)]
#[path = "host/engine.rs"]
mod engine;
#[path = "host/voice.rs"]
mod voice;
#[allow(dead_code)]
#[path = "host/voice_dsp.rs"]
mod voice_dsp;
#[allow(dead_code)]
#[path = "host/voice_capture.rs"]
mod voice_capture;
#[allow(dead_code)]
#[path = "host/voice_stt.rs"]
mod voice_stt;
#[allow(dead_code)]
#[path = "host/voice_session.rs"]
mod voice_session;
#[allow(dead_code)]
#[path = "host/voice_models.rs"]
mod voice_models;
#[allow(dead_code)]
#[path = "host/sound.rs"]
mod sound;

/// `syscheck.rs` (dibagi dengan Tauri) memanggil `crate::sidecar_path()`.
pub(crate) fn sidecar_path() -> std::path::PathBuf {
    core::services::sidecar_path()
}

use gpui::{px, size, App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions};
use i18n::{detect_locale, I18n};
use shell::root::Root;
use shell::state::AppState;
use theme::{Theme, ThemeMode};

mod single_instance;
mod tray;

fn main() {
    // Server MCP Zandor untuk agent ACP (Claude Code, Codex, Antigravity): proses stdio tanpa jendela, dijalankan
    // oleh agent itu sendiri. Harus diperiksa sebelum kunci instance tunggal (aplikasi utama sedang berjalan).
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some(core::acp::zandor::MCP_FLAG) {
        std::process::exit(core::acp::mcp::run(&args[1..]));
    }
    if !single_instance::acquire_or_activate() {
        return;
    }
    // Pindahkan folder data lama (id.web.zandor.app) ke %APPDATA%\Zandor sebelum apa pun membacanya (ADR-084).
    let _ = core::services::app_data_dir();
    // Pembaruan yang sudah terunduh tapi belum terpasang (Zandor sempat dihentikan paksa): pasang lalu buka ulang.
    if core::update::apply_pending_at_start() {
        return;
    }
    // Daftarkan AUMID + logo Zandor untuk notifikasi sistem Windows (terpisah antara Dev dan Rilis).
    sound::init_notifications();
    gpui_platform::application()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            assets::load_fonts(cx);
            ui::text_input::bind_keys(cx);
            shell::command_center::bind_keys(cx);
            shell::pdf_view::bind_keys(cx);
            shell::chat_panel::bind_keys(cx);
            cx.set_global(Theme::new(ThemeMode::Dark, true, 1.0));
            cx.set_global(I18n::new(detect_locale(std::env::var("LANG").ok().as_deref())));
            // Build debug: `ZANDOR_START_ROUTE` membuka halaman tertentu saat mulai (uji tampilan tanpa klik).
            let start = std::env::var("ZANDOR_START_ROUTE").ok().filter(|r| cfg!(debug_assertions) && r.starts_with('/')).unwrap_or_else(|| "/".into());
            AppState::init(&start, cx);
            core::services::init(cx);
            core::update::Updater::init(cx);
            cx.on_app_quit(|cx| {
                // Proses yang masih berjalan dihitung sebelum layanan dimatikan: pembaruan tidak dipasang bila ada.
                let busy = core::services::busy_work(cx).any();
                core::services::shutdown(cx);
                // Job latar (dev server dll.) ikut dihentikan agar tidak tetap berjalan setelah Zandor ditutup.
                shell::jobs_panel::stop_all_running();
                core::update::Updater::apply_on_quit(cx, busy);
                async {}
            })
            .detach();
            let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Maximized(bounds)), // langsung penuh layar kerja; `bounds` = ukuran saat di-restore
                    // Tanpa bingkai (sama dengan tauri.conf.json `decorations: false`).
                    titlebar: Some(TitlebarOptions {
                        title: Some(if cfg!(debug_assertions) { "Zandor Dev" } else { "Zandor" }.into()),
                        appears_transparent: true,
                        traffic_light_position: None,
                    }),
                    window_decorations: Some(WindowDecorations::Client),
                    window_min_size: Some(size(px(720.), px(480.))),
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| Root::new(window, cx)),
            )
            .expect("buka jendela");
            tray::init(cx);
            cx.activate(true);
        });
}
