//! Keeps the app running in the tray, starts it with Windows, and gives the
//! window the look of Windows.

use std::{thread, time::Duration};

use serde::Serialize;
use tauri::{
    App, AppHandle, Emitter, Manager, Window, WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    window::{Effect, EffectsBuilder},
};
use tauri_plugin_autostart::ManagerExt;

use crate::{
    desktop::{self, WindowLook},
    devices::AdapterRegistry,
    fans::live,
    language::{self, Shown},
    mouse::Mouse,
    ocypus::Lcd,
    panel,
    profiles::ProfileStore,
    title_bar,
    updates::Updates,
};

/// Passed by Windows at startup, so that the window stays closed.
pub const HIDDEN_ARGUMENT: &str = "--hidden";
/// Sent by the installer, which cannot replace a running app.
pub const QUIT_ARGUMENT: &str = "--quit";
pub const WINDOW: &str = "main";
const LOOK_CHANGED: &str = "window-look";
const CHECK_LOOK: Duration = Duration::from_secs(1);

pub fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(WINDOW) {
        let shown = window
            .show()
            .and_then(|()| window.unminimize())
            .and_then(|()| window.set_focus());
        if let Err(error) = shown {
            log::error!("could not show the window: {error}");
        }
    }
}

pub fn is_window_visible(app: &AppHandle) -> bool {
    app.get_webview_window(WINDOW)
        .is_some_and(|window| window.is_visible().unwrap_or(false))
}

pub fn has_argument(arguments: &[String], wanted: &str) -> bool {
    arguments.iter().any(|argument| argument == wanted)
}

/// The app was started while it already runs.
pub fn on_second_start(app: &AppHandle, arguments: &[String]) {
    if has_argument(arguments, QUIT_ARGUMENT) {
        app.exit(0);
    } else {
        show_window(app);
    }
}

/// Leaves the devices in a state that lasts without the app.
pub fn shut_down(app: &AppHandle) {
    app.state::<Lcd>().stop();
    app.state::<AdapterRegistry>().stop();
    app.state::<Mouse>().stop();
}

pub fn set_up(app: &App) -> tauri::Result<()> {
    let language = app.state::<ProfileStore>().language().language();
    let [open, quit] = language.tray();
    let open = MenuItem::with_id(app, "open", open, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit, true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Unified RGB Control")
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| match event {
            // The sensors need a moment to start, so that they are ready when
            // the panel opens.
            TrayIconEvent::Enter { .. } => live::want(),
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => panel::toggle(tray.app_handle()),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    app.manage(Shown::new(language, [open, quit]));

    follow_windows(app.handle().clone());
    if let Some(window) = app.get_webview_window(WINDOW)
        && let Err(error) = title_bar::set_up(&window)
    {
        log::warn!("no snap layouts: {error}");
    }
    keep_autostart(app.handle());

    let arguments: Vec<_> = std::env::args().collect();
    // After an update, the window shows what is new.
    if !has_argument(&arguments, HIDDEN_ARGUMENT) || app.state::<Updates>().was_updated() {
        show_window(app.handle());
    }
    Ok(())
}

/// Takes over accent color, transparency and language, also when they change later.
fn follow_windows(app: AppHandle) {
    let read = |app: &AppHandle| desktop::window_look(app.state::<ProfileStore>().glass());
    let mut look = read(&app);
    set_glass(&app, look);
    thread::spawn(move || {
        loop {
            thread::sleep(CHECK_LOOK);
            language::apply(&app);
            let next = read(&app);
            if next != look {
                if next.transparency != look.transparency {
                    set_glass(&app, next);
                }
                look = next;
                let _ = app.emit(LOOK_CHANGED, look);
            }
        }
    });
}

/// Blurs what is behind the window. The page itself leaves room for it.
fn set_glass(app: &AppHandle, look: WindowLook) {
    let Some(window) = app.get_webview_window(WINDOW) else {
        return;
    };
    let effects = look
        .transparency
        .then(|| EffectsBuilder::new().effect(Effect::Acrylic).build());
    if let Err(error) = window.set_effects(effects) {
        log::warn!("could not change the transparency: {error}");
    }
}

/// Closing the window only hides it. The tray menu quits the app.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if window.label() == panel::WINDOW {
        if let WindowEvent::Focused(false) = event {
            panel::hide(window.app_handle());
        }
        return;
    }
    if let WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } = event
        && let Some(window) = window.get_webview_window(WINDOW)
        && let Err(error) = title_bar::place(&window)
    {
        log::warn!("no snap layouts: {error}");
    }
    if let WindowEvent::CloseRequested { api, .. } = event {
        match window.hide() {
            Ok(()) => api.prevent_close(),
            Err(error) => log::error!("could not hide the window: {error}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Autostart {
    pub enabled: bool,
    /// The development version needs its dev server and cannot start alone.
    pub available: bool,
}

/// The installed app takes over from a copy that was started from elsewhere.
fn keep_autostart(app: &AppHandle) {
    let is_installed =
        std::env::current_exe().is_ok_and(|file| file.with_file_name("uninstall.exe").exists());
    let autolaunch = app.autolaunch();
    if is_installed
        && autolaunch.is_enabled().unwrap_or(false)
        && let Err(error) = autolaunch.enable()
    {
        log::warn!("could not keep the start with Windows: {error}");
    }
}

pub fn autostart(app: &AppHandle) -> Result<Autostart, String> {
    Ok(Autostart {
        enabled: app.autolaunch().is_enabled().map_err(|e| e.to_string())?,
        available: !tauri::is_dev(),
    })
}

pub fn set_autostart(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let autolaunch = app.autolaunch();
    if !enabled {
        return autolaunch.disable().map_err(|e| e.to_string());
    }
    if tauri::is_dev() {
        return Err("Install the app to start it with Windows".into());
    }
    autolaunch.enable().map_err(|e| e.to_string())
}
