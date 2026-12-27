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
    profiles::ProfileStore,
};

/// Passed by Windows at startup, so that the window stays closed.
pub const HIDDEN_ARGUMENT: &str = "--hidden";
const WINDOW: &str = "main";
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

pub fn set_up(app: &App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Unified RGB Control")
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;

    follow_windows(app.handle().clone());
    if !std::env::args().any(|argument| argument == HIDDEN_ARGUMENT) {
        show_window(app.handle());
    }
    Ok(())
}

/// Takes over accent color and transparency, also when they change later.
fn follow_windows(app: AppHandle) {
    let read = |app: &AppHandle| desktop::window_look(app.state::<ProfileStore>().glass());
    let mut look = read(&app);
    set_glass(&app, look);
    thread::spawn(move || {
        loop {
            thread::sleep(CHECK_LOOK);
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
