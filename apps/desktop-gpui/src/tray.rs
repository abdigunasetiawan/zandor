//! Ikon system tray Windows. Tombol tutup jendela menyembunyikan Zandor ke tray (pengaturan `closeToTray`) sehingga
//! agent dan job latar tetap berjalan; klik ikon tray memunculkan jendela lagi, menu tray memberi "Keluar".

/// Judul jendela utama (sama dengan `main.rs`), dipakai untuk menemukan HWND.
#[cfg(windows)]
fn main_hwnd() -> windows_sys::Win32::Foundation::HWND {
    let title: Vec<u16> = (if cfg!(debug_assertions) { "Zandor Dev" } else { "Zandor" }).encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: judul berakhir NUL dan hidup selama pemanggilan.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW(std::ptr::null(), title.as_ptr()) }
}

/// Munculkan jendela utama (dari tray atau instance kedua).
#[cfg(windows)]
pub fn show_main() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW};
    let w = main_hwnd();
    if w.is_null() {
        return;
    }
    // SAFETY: handle jendela milik proses ini, hanya untuk menampilkan.
    unsafe {
        ShowWindow(w, SW_SHOW);
        if IsIconic(w) != 0 {
            ShowWindow(w, SW_RESTORE);
        }
        SetForegroundWindow(w);
    }
}

/// Sembunyikan jendela utama ke tray. false = gagal (pemanggil sebaiknya menutup jendela biasa).
#[cfg(windows)]
pub fn hide_main() -> bool {
    let w = main_hwnd();
    if w.is_null() || !is_active() {
        return false;
    }
    // SAFETY: handle jendela milik proses ini.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow(w, windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE) };
    true
}

#[cfg(windows)]
thread_local! {
    static TRAY: std::cell::RefCell<Option<tray_icon::TrayIcon>> = const { std::cell::RefCell::new(None) };
}

/// Tray terpasang (ikon berhasil dibuat).
#[cfg(windows)]
pub fn is_active() -> bool {
    TRAY.with(|t| t.borrow().is_some())
}

/// Pasang ikon tray + menu, lalu dengarkan klik/menu lewat timer di thread UI.
#[cfg(windows)]
pub fn init(cx: &mut gpui::App) {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    let i = cx.global::<crate::i18n::I18n>().clone();
    let menu = Menu::new();
    let open = MenuItem::new(i.t("tray.open"), true, None);
    let quit = MenuItem::new(i.t("tray.quit"), true, None);
    let _ = menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit]);
    let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
    let title = if cfg!(debug_assertions) { "Zandor Dev" } else { "Zandor" };
    let mut b = TrayIconBuilder::new().with_tooltip(title).with_menu(Box::new(menu)).with_menu_on_left_click(false);
    if let Ok(icon) = Icon::from_resource(1, None) {
        b = b.with_icon(icon);
    }
    match b.build() {
        Ok(tray) => TRAY.with(|t| *t.borrow_mut() = Some(tray)),
        Err(e) => {
            eprintln!("[zandor] system tray gagal dibuat: {e}");
            return;
        }
    }
    cx.spawn(async move |cx| loop {
        cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } | TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } = ev {
                show_main();
            }
        }
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == open_id {
                show_main();
            } else if ev.id == quit_id {
                let _ = cx.update(|cx| cx.quit());
            }
        }
    })
    .detach();
}

#[cfg(not(windows))]
pub fn init(_: &mut gpui::App) {}
#[cfg(not(windows))]
pub fn show_main() {}
#[cfg(not(windows))]
pub fn hide_main() -> bool {
    false
}
