//! What Windows does for a normal title bar and the page cannot do: the snap
//! layouts when pointing at Maximize, and the window menu.
//!
//! Windows only shows the layouts if a window says that the mouse is over a
//! maximize button. So an empty window lies on top of the one in the page.

use std::sync::OnceLock;

use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::WM_MOUSELEAVE,
            Input::KeyboardAndMouse::{TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent},
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, EnableMenuItem, FindWindowExW, GetCursorPos,
                GetSystemMenu, HTMAXBUTTON, HWND_TOP, MF_BYCOMMAND, MF_ENABLED, MF_GRAYED,
                PostMessageW, RegisterClassW, SC_MAXIMIZE, SC_MOVE, SC_RESTORE, SC_SIZE,
                SWP_NOACTIVATE, SetForegroundWindow, SetWindowPos, TPM_RETURNCMD, TrackPopupMenu,
                WINDOW_EX_STYLE, WM_NCHITTEST, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN,
                WM_NCLBUTTONUP, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WM_SYSCOMMAND, WNDCLASSW,
                WS_CHILD, WS_CLIPSIBLINGS, WS_VISIBLE,
            },
        },
    },
    core::{PCWSTR, w},
};

use crate::background::WINDOW;

const CLASS: PCWSTR = w!("UnifiedRgbMaximizeButton");
const BUTTON_CHANGED: &str = "maximize-button";
/// Like in the style sheet: the buttons are Minimize, Maximize and Close.
const BUTTON_WIDTH: f64 = 46.0;
const BUTTON_HEIGHT: f64 = 35.0;

static APP: OnceLock<AppHandle> = OnceLock::new();

/// Has to run on the thread of the window.
pub fn set_up(window: &WebviewWindow) -> tauri::Result<()> {
    let _ = APP.set(window.app_handle().clone());
    let parent = HWND(window.hwnd()?.0);
    // SAFETY: the class name and the procedure are static, and the parent
    // destroys its child.
    unsafe {
        let module = GetModuleHandleW(None).map_err(std::io::Error::other)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: module.into(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            CLASS,
            None,
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
            0,
            0,
            0,
            0,
            Some(parent),
            None,
            Some(module.into()),
            None,
        )
        .map_err(std::io::Error::other)?;
    }
    place(window)
}

/// Follows the button in the page when the size of the window changes.
pub fn place(window: &WebviewWindow) -> tauri::Result<()> {
    let (width, scale) = (window.inner_size()?.width as i32, window.scale_factor()?);
    let button = (BUTTON_WIDTH * scale).round() as i32;
    let parent = HWND(window.hwnd()?.0);
    // SAFETY: only uses windows of this app.
    unsafe {
        let Ok(child) = FindWindowExW(Some(parent), None, CLASS, None) else {
            return Ok(());
        };
        let _ = SetWindowPos(
            child,
            Some(HWND_TOP),
            width - 2 * button,
            0,
            button,
            (BUTTON_HEIGHT * scale).round() as i32,
            SWP_NOACTIVATE,
        );
    }
    Ok(())
}

/// How the page draws the button, because it does not see the mouse there.
fn tell(state: &str) {
    if let Some(app) = APP.get() {
        let _ = app.emit_to(WINDOW, BUTTON_CHANGED, state);
    }
}

unsafe extern "system" fn on_message(
    button: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_NCHITTEST => return LRESULT(HTMAXBUTTON as isize),
        WM_NCMOUSEMOVE => {
            let mut leave = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE | TME_NONCLIENT,
                hwndTrack: button,
                dwHoverTime: 0,
            };
            // SAFETY: the structure is complete and outlives the call.
            let _ = unsafe { TrackMouseEvent(&mut leave) };
            tell("hover");
        }
        WM_NCMOUSELEAVE | WM_MOUSELEAVE => tell("none"),
        // Windows would draw its own old button.
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK => {
            tell("pressed");
            return LRESULT(0);
        }
        WM_NCLBUTTONUP => {
            tell("none");
            toggle_maximized();
            return LRESULT(0);
        }
        _ => {}
    }
    // SAFETY: passes on what Windows sent.
    unsafe { DefWindowProcW(button, message, wparam, lparam) }
}

fn toggle_maximized() {
    let Some(window) = APP.get().and_then(|app| app.get_webview_window(WINDOW)) else {
        return;
    };
    let result = match window.is_maximized() {
        Ok(true) => window.unmaximize(),
        _ => window.maximize(),
    };
    if let Err(error) = result {
        log::warn!("could not maximize the window: {error}");
    }
}

/// The menu a right click on a title bar opens. Has to run on the thread of the
/// window.
pub fn open_menu(window: &WebviewWindow) -> tauri::Result<()> {
    let is_maximized = window.is_maximized()?;
    let hwnd = HWND(window.hwnd()?.0);
    let set = |when| MF_BYCOMMAND | if when { MF_ENABLED } else { MF_GRAYED };
    // SAFETY: the menu belongs to the window, and the pointer to the stack.
    unsafe {
        let menu = GetSystemMenu(hwnd, false);
        let _ = EnableMenuItem(menu, SC_RESTORE, set(is_maximized));
        let _ = EnableMenuItem(menu, SC_MAXIMIZE, set(!is_maximized));
        let _ = EnableMenuItem(menu, SC_MOVE, set(!is_maximized));
        let _ = EnableMenuItem(menu, SC_SIZE, set(!is_maximized));
        let mut at = POINT::default();
        GetCursorPos(&mut at).map_err(std::io::Error::other)?;
        let _ = SetForegroundWindow(hwnd);
        let chosen = TrackPopupMenu(menu, TPM_RETURNCMD, at.x, at.y, None, hwnd, None);
        if chosen.0 != 0 {
            let command = WPARAM(chosen.0 as usize);
            PostMessageW(Some(hwnd), WM_SYSCOMMAND, command, LPARAM(0))
                .map_err(std::io::Error::other)?;
        }
    }
    Ok(())
}
