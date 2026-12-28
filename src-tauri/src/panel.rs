//! The small window above the clock: themes, readings and new versions.

use std::{
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const WINDOW: &str = "panel";
const OPENED: &str = "panel-opened";
const WIDTH: f64 = 364.0;
const START_HEIGHT: f64 = 320.0;
/// Clicking the tray icon first takes the focus from the panel, which hides it.
const CLICK: Duration = Duration::from_millis(300);

#[derive(Default)]
struct State {
    /// Shown as soon as the page knows its height. Holds whether it gets the focus.
    waiting: Option<bool>,
    hidden_at: Option<Instant>,
}

#[derive(Default)]
pub struct Panel(Mutex<State>);

pub fn toggle(app: &AppHandle) {
    let just_hidden = with_state(app, |state| {
        state.hidden_at.is_some_and(|time| time.elapsed() < CLICK)
    });
    let is_visible = app
        .get_webview_window(WINDOW)
        .is_some_and(|window| window.is_visible().unwrap_or(false));
    if is_visible {
        hide(app);
    } else if !just_hidden {
        open(app, true);
    }
}

/// Does not take the focus from what the user is doing.
pub fn offer_update(app: &AppHandle) {
    open(app, false);
}

pub fn hide(app: &AppHandle) {
    with_state(app, |state| {
        state.waiting = None;
        state.hidden_at = Some(Instant::now());
    });
    if let Some(window) = app.get_webview_window(WINDOW) {
        let _ = window.hide();
    }
}

fn with_state<T>(app: &AppHandle, action: impl FnOnce(&mut State) -> T) -> T {
    let panel = app.state::<Panel>();
    let mut state = panel.0.lock().unwrap_or_else(|e| e.into_inner());
    action(&mut state)
}

fn open(app: &AppHandle, focus: bool) {
    if let Some(window) = app.get_webview_window(WINDOW) {
        show(&window, focus);
        let _ = app.emit_to(WINDOW, OPENED, ());
        return;
    }
    with_state(app, |state| state.waiting = Some(focus));
    let app = app.clone();
    // Creating a window waits for the thread that handles clicks.
    thread::spawn(move || {
        let page = WebviewUrl::App("index.html#/panel".into());
        let window = WebviewWindowBuilder::new(&app, WINDOW, page)
            .title("Unified RGB Control")
            .inner_size(WIDTH, START_HEIGHT)
            .visible(false)
            .focused(false)
            .decorations(false)
            .shadow(false)
            .transparent(true)
            .resizable(false)
            .skip_taskbar(true)
            .always_on_top(true)
            .build();
        if let Err(error) = window {
            log::error!("could not open the panel: {error}");
        }
    });
}

fn show(window: &WebviewWindow, focus: bool) {
    let shown = place(window)
        .and_then(|()| window.show())
        .and_then(|()| if focus { window.set_focus() } else { Ok(()) });
    if let Err(error) = shown {
        log::error!("could not show the panel: {error}");
    }
}

/// In the corner next to the clock.
fn place(window: &WebviewWindow) -> tauri::Result<()> {
    let Some(monitor) = window.primary_monitor()? else {
        return Ok(());
    };
    let (area, size) = (monitor.work_area(), window.outer_size()?);
    window.set_position(PhysicalPosition::new(
        area.position.x + area.size.width as i32 - size.width as i32,
        area.position.y + area.size.height as i32 - size.height as i32,
    ))
}

/// The page tells how much room it needs.
pub fn fit(app: &AppHandle, height: f64) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(WINDOW) else {
        return Ok(());
    };
    window.set_size(LogicalSize::new(WIDTH, height.clamp(80.0, 900.0)))?;
    match with_state(app, |state| state.waiting.take()) {
        Some(focus) => show(&window, focus),
        None => place(&window)?,
    }
    Ok(())
}
