//! A still picture of a Wallpaper Engine wallpaper, for the lock screen. The
//! previews of the Workshop are small squares, so the wallpaper is opened in a
//! window of its own for a moment and photographed there.

use std::{
    path::Path,
    sync::{Mutex, MutexGuard, TryLockError},
    thread,
    time::{Duration, Instant},
};

use image::RgbImage;
use windows::{
    Win32::{
        Foundation::{HWND, RECT},
        Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleBitmap, CreateCompatibleDC,
            DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SelectObject,
        },
        Storage::Xps::{PRINT_WINDOW_FLAGS, PW_CLIENTONLY, PrintWindow},
        UI::WindowsAndMessaging::{
            FindWindowW, GetClientRect, GetSystemMetrics, HWND_BOTTOM, PW_RENDERFULLCONTENT,
            SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_XVIRTUALSCREEN, SWP_NOACTIVATE,
            SetWindowPos,
        },
    },
    core::{HSTRING, PCWSTR},
};

use super::{engine, sound::Silence};

const WINDOW: &str = "Unified RGB Control picture";
const TIMEOUT: Duration = Duration::from_secs(20);
/// Many wallpapers fade in.
const SETTLE: Duration = Duration::from_secs(3);
const INTERVAL: Duration = Duration::from_millis(50);

static TAKING: Mutex<()> = Mutex::new(());

/// Held while a picture is taken, which also silences Wallpaper Engine.
pub fn idle() -> Option<MutexGuard<'static, ()>> {
    match TAKING.try_lock() {
        Ok(guard) => Some(guard),
        Err(TryLockError::Poisoned(guard)) => Some(guard.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
}

/// Takes some seconds. Needs COM.
pub fn take(file: &Path) -> Result<RgbImage, String> {
    let _taking = TAKING.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: Has no requirements.
    let (width, height) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let mut silence = Silence::default();
    silence.renew();
    engine::open_window(file, WINDOW, width, height)?;
    let picture = photograph(width, height, &mut silence);
    if let Err(error) = engine::close_window(WINDOW) {
        log::warn!("{error}");
    }
    picture
}

fn photograph(width: i32, height: i32, silence: &mut Silence) -> Result<RgbImage, String> {
    let start = Instant::now();
    let mut moved = None;
    let mut seen: Option<Instant> = None;
    while start.elapsed() < TIMEOUT {
        thread::sleep(INTERVAL);
        silence.renew();
        let title = HSTRING::from(WINDOW);
        // SAFETY: The title outlives the call.
        let Ok(window) = (unsafe { FindWindowW(PCWSTR::null(), &title) }) else {
            continue;
        };
        if moved != Some(window) {
            move_aside(window, width, height);
            moved = Some(window);
            continue;
        }
        if seen.is_some_and(|seen| seen.elapsed() < SETTLE) {
            continue;
        }
        let picture = capture(window).filter(|picture| !is_blank(picture));
        match (picture, seen) {
            (Some(picture), Some(_)) => return Ok(picture),
            (Some(_), None) => seen = Some(Instant::now()),
            (None, _) => {}
        }
    }
    Err("Wallpaper Engine did not show this wallpaper".into())
}

/// To the right of all monitors, where it does not disturb.
fn move_aside(window: HWND, width: i32, height: i32) {
    // SAFETY: Windows checks the handle.
    let moved = unsafe {
        let right = GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN);
        SetWindowPos(
            window,
            Some(HWND_BOTTOM),
            right + 100,
            0,
            width,
            height,
            SWP_NOACTIVATE,
        )
    };
    if let Err(error) = moved {
        log::warn!("could not move the window of a wallpaper: {error}");
    }
}

fn capture(window: HWND) -> Option<RgbImage> {
    let mut area = RECT::default();
    // SAFETY: Windows checks the handle.
    unsafe { GetClientRect(window, &mut area) }.ok()?;
    let (width, height) = (area.right, area.bottom);
    if width <= 0 || height <= 0 {
        return None;
    }
    let mut pixels = vec![0_u8; width as usize * height as usize * 4];
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // From top to bottom.
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: Everything created here is released, and the buffer has room for
    // all lines of 32 bit pixels.
    let lines = unsafe {
        let screen = GetDC(None);
        let context = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, width, height);
        let before = SelectObject(context, bitmap.into());
        let flags = PRINT_WINDOW_FLAGS(PW_CLIENTONLY.0 | PW_RENDERFULLCONTENT);
        let printed = PrintWindow(window, context, flags).as_bool();
        SelectObject(context, before);
        let lines = if printed {
            GetDIBits(
                context,
                bitmap,
                0,
                height as u32,
                Some(pixels.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            )
        } else {
            0
        };
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(context);
        ReleaseDC(None, screen);
        lines
    };
    if lines != height {
        return None;
    }
    let rgb = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|pixel| [pixel[2], pixel[1], pixel[0]])
        .collect();
    RgbImage::from_raw(width as u32, height as u32, rgb)
}

/// Whether there is nothing but one color, as before the first frame.
fn is_blank(picture: &RgbImage) -> bool {
    let first = picture.get_pixel(0, 0);
    picture
        .pixels()
        .all(|pixel| (0..3).all(|i| pixel[i].abs_diff(first[i]) < 8))
}

#[cfg(test)]
mod tests {
    use image::Rgb;

    use super::*;

    #[test]
    fn waits_for_the_first_frame() {
        let mut picture = RgbImage::new(4, 4);
        assert!(is_blank(&picture));
        picture.put_pixel(2, 2, Rgb([200, 0, 0]));
        assert!(!is_blank(&picture));
    }
}
