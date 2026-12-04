// Ikon i systembakken: minimér og/eller luk til bakken i stedet for at afslutte.
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Window, WindowEvent, Wry};

pub struct Tray {
    minimize: AtomicBool,
    close: AtomicBool,
    show: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show Skal", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;
    let mut b = TrayIconBuilder::with_id("main")
        .tooltip("Skal")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "show" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        b = b.icon(icon.clone());
    }
    b.build(app)?;
    app.manage(Tray { minimize: AtomicBool::new(true), close: AtomicBool::new(true), show, quit });
    Ok(())
}

pub fn on_window_event(w: &Window, e: &WindowEvent) {
    let Some(t) = w.app_handle().try_state::<Tray>() else { return };
    match e {
        WindowEvent::CloseRequested { api, .. } if t.close.load(Ordering::Relaxed) => {
            api.prevent_close();
            let _ = w.hide();
        }
        WindowEvent::Resized(_) if t.minimize.load(Ordering::Relaxed) && w.is_minimized().unwrap_or(false) => {
            let _ = w.hide();
        }
        _ => {}
    }
}

// Brugerfladen sender valgene (gemt i localStorage) og menuteksterne på brugerens sprog
#[tauri::command]
pub fn tray_set(t: tauri::State<'_, Tray>, minimize: bool, close: bool, show: String, quit: String) {
    t.minimize.store(minimize, Ordering::Relaxed);
    t.close.store(close, Ordering::Relaxed);
    let _ = t.show.set_text(show);
    let _ = t.quit.set_text(quit);
}

// Én kopi ad gangen (standard): slås fra med en markørfil, så det kan læses, før vinduet findes.
// Ændringen gælder fra næste start.
fn allow_multiple_file() -> std::path::PathBuf {
    crate::store::data_dir().join("allow-multiple")
}
pub fn single_instance() -> bool {
    !allow_multiple_file().exists()
}
#[tauri::command]
pub fn single_set(on: bool) -> crate::error::Result<bool> {
    let f = allow_multiple_file();
    if on {
        let _ = std::fs::remove_file(f);
    } else {
        std::fs::create_dir_all(crate::store::data_dir())?;
        std::fs::write(f, "")?;
    }
    Ok(true)
}
