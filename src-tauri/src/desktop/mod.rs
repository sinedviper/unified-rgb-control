//! The look of Windows: wallpaper, lock screen, accent color, dark or light mode.
//!
//! Wallpaper and lock screen use documented interfaces. Windows has none for the
//! accent color and the mode, so these are written where its Settings app keeps
//! them, followed by the message that tells programs to read them again.

pub mod engine;
pub mod smooth;
mod sound;
mod still;

use std::{
    io,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use image::RgbImage;
use serde::{Deserialize, Serialize};
use windows::{
    Storage::StorageFile,
    System::UserProfile::LockScreen,
    Win32::{
        Foundation::{LPARAM, WPARAM},
        System::Com::{
            CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
        },
        UI::{
            Shell::{DWPOS_FILL, DesktopWallpaper, IDesktopWallpaper},
            WindowsAndMessaging::{
                HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
            },
        },
    },
    core::{HSTRING, PCWSTR, w},
};
use winreg::{
    RegKey, RegValue,
    enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, RegType},
};

use crate::devices::Rgb;
use sound::Keeper;

const DESKTOP_KEY: &str = r"Control Panel\Desktop";
const MODE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const ACCENT_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
const VOLUME_INTERVAL: Duration = Duration::from_secs(1);
const DWM_KEY: &str = r"Software\Microsoft\Windows\DWM";

/// What a profile changes. Whatever is `None` stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SavedDesktop")]
pub struct Desktop {
    /// Name of a file in the pictures folder.
    pub picture: Option<String>,
    /// Covers the picture as long as Wallpaper Engine runs.
    pub moving: Option<Moving>,
    /// Name of a file in the pictures folder.
    pub lock_screen: Option<String>,
    pub accent: Option<Rgb>,
    pub mode: Option<Mode>,
    /// Whether panels and menus of Windows are translucent.
    pub transparency: Option<bool>,
    pub smooth: Option<smooth::Look>,
}

/// A wallpaper of Wallpaper Engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moving {
    /// Its `project.json`.
    pub file: PathBuf,
    /// In percent. Off unless the user wants to hear it.
    #[serde(default)]
    pub volume: u8,
}

/// Until version 0.3.2, a profile had either a picture or a moving wallpaper.
#[derive(Default, Deserialize)]
#[serde(default)]
struct SavedDesktop {
    wallpaper: Option<OldWallpaper>,
    picture: Option<String>,
    moving: Option<Moving>,
    lock_screen: Option<String>,
    accent: Option<Rgb>,
    mode: Option<Mode>,
    transparency: Option<bool>,
    smooth: Option<smooth::Look>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum OldWallpaper {
    Picture { file: String },
    Engine(Moving),
}

impl From<SavedDesktop> for Desktop {
    fn from(saved: SavedDesktop) -> Self {
        let (picture, moving) = match saved.wallpaper {
            Some(OldWallpaper::Picture { file }) => (Some(file), None),
            Some(OldWallpaper::Engine(moving)) => (None, Some(moving)),
            None => (None, None),
        };
        Self {
            picture: saved.picture.or(picture),
            moving: saved.moving.or(moving),
            lock_screen: saved.lock_screen,
            accent: saved.accent,
            mode: saved.mode,
            transparency: saved.transparency,
            smooth: saved.smooth,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Dark,
    Light,
}

/// Returns what did not work.
pub fn apply(desktop: &Desktop, pictures: &Path) -> Vec<String> {
    let mut problems = vec![];
    let mut check = |what: &str, result: Result<(), String>| {
        if let Err(error) = result {
            log::warn!("{what}: {error}");
            problems.push(format!("Could not change the {what}: {error}"));
        }
    };
    if let Some(file) = &desktop.picture {
        check("wallpaper", set_wallpaper(&pictures.join(file)));
    }
    let shown = match &desktop.moving {
        Some(moving) => engine::open(&moving.file),
        None => Err(String::new()),
    };
    // Otherwise the last moving wallpaper would cover the picture.
    if shown.is_err() && desktop.picture.is_some() {
        check("wallpaper", engine::close());
    }
    if desktop.moving.is_some() {
        check("moving wallpaper", shown);
    }
    if let Some(file) = &desktop.lock_screen {
        check("lock screen", set_lock_screen(&pictures.join(file)));
    }
    // After the wallpaper, because Windows can take the accent color from it.
    if desktop.accent.is_some() || desktop.mode.is_some() || desktop.transparency.is_some() {
        let written = desktop
            .accent
            .map_or(Ok(()), write_accent)
            .and_then(|()| desktop.mode.map_or(Ok(()), write_mode))
            .and_then(|()| desktop.transparency.map_or(Ok(()), write_transparency));
        announce_colors();
        check("Windows colors", written.map_err(|e| e.to_string()));
    }
    if let Some(look) = &desktop.smooth {
        check("look of Smooth", smooth::apply(look));
    }
    problems
}

/// A picture of a Wallpaper Engine wallpaper. Takes some seconds.
pub fn still(file: &Path) -> Result<RgbImage, String> {
    with_com(|| Ok(still::take(file)))?
}

/// Keeps Wallpaper Engine as loud as wanted. `None` leaves it alone.
pub fn keep_volume(wanted: impl Fn() -> Option<u8> + Send + 'static) {
    thread::spawn(move || {
        // SAFETY: This thread runs as long as the app.
        if let Err(error) = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok() {
            log::error!("volume of wallpapers: {error}");
            return;
        }
        let mut keeper = Keeper::default();
        let mut failed = false;
        loop {
            if let Some(_idle) = still::idle() {
                let result = keeper.keep(wanted());
                if let (Err(error), false) = (&result, failed) {
                    log::warn!("volume of wallpapers: {error}");
                }
                failed = result.is_err();
            }
            thread::sleep(VOLUME_INTERVAL);
        }
    });
}

/// The picture Windows shows behind the icons, if any.
pub fn current_wallpaper() -> Option<PathBuf> {
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(DESKTOP_KEY)
        .ok()?;
    let path: String = key.get_value("WallPaper").ok()?;
    (!path.is_empty()).then(|| path.into())
}

/// Runs on a thread of its own, because COM is set up per thread.
fn with_com<T: Send>(
    action: impl FnOnce() -> windows::core::Result<T> + Send,
) -> Result<T, String> {
    let run = || {
        // SAFETY: Balanced by CoUninitialize on the same thread, after `action`
        // has released everything it created.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        let result = action();
        unsafe { CoUninitialize() };
        result
    };
    thread::scope(|scope| scope.spawn(run).join())
        .map_err(|_| "Windows did not answer".to_string())?
        .map_err(|error| error.message())
}

fn set_wallpaper(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err("The picture file is missing".into());
    }
    let path = HSTRING::from(path);
    with_com(move || {
        // SAFETY: COM is initialized and the string outlives the calls.
        unsafe {
            let desktop: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
            desktop.SetPosition(DWPOS_FILL)?;
            // No monitor means all of them.
            desktop.SetWallpaper(PCWSTR::null(), &path)
        }
    })
}

fn set_lock_screen(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err("The picture file is missing".into());
    }
    let path = HSTRING::from(path);
    with_com(move || {
        let file = StorageFile::GetFileFromPathAsync(&path)?.join()?;
        LockScreen::SetImageFileAsync(&file)?.join()
    })
}

fn open_key(path: &str) -> io::Result<RegKey> {
    let (key, _) =
        RegKey::predef(HKEY_CURRENT_USER).create_subkey_with_flags(path, KEY_READ | KEY_WRITE)?;
    Ok(key)
}

/// How translucent the window of this app is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Glass {
    mode: GlassMode,
    /// Percent of the blurred background that shows through.
    strength: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum GlassMode {
    /// As set in Windows.
    Windows,
    On,
    Off,
}

impl Default for Glass {
    /// Gray text stays readable with this, even over a white window.
    fn default() -> Self {
        Self {
            mode: GlassMode::Windows,
            strength: 40,
        }
    }
}

impl Glass {
    pub fn is_valid(&self) -> bool {
        self.strength <= 100
    }
}

/// The colors and the transparency of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowLook {
    /// The shade Windows uses in dark apps. `None` if it cannot be read.
    accent: Option<Rgb>,
    pub transparency: bool,
    /// Whether Windows allows it at all. Otherwise it blurs nothing.
    windows_transparency: bool,
    glass: Glass,
}

pub fn window_look(glass: Glass) -> WindowLook {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let palette = user
        .open_subkey(ACCENT_KEY)
        .and_then(|key| key.get_raw_value("AccentPalette"));
    let windows_transparency = user
        .open_subkey(MODE_KEY)
        .and_then(|key| key.get_value::<u32, _>("EnableTransparency"))
        .is_ok_and(|enabled| enabled != 0);
    WindowLook {
        accent: palette.ok().and_then(|value| light_accent(&value.bytes)),
        transparency: match glass.mode {
            GlassMode::Windows => windows_transparency,
            GlassMode::On => true,
            GlassMode::Off => false,
        },
        windows_transparency,
        glass,
    }
}

/// The second of eight shades with four bytes each.
fn light_accent(palette: &[u8]) -> Option<Rgb> {
    match palette.get(4..7)? {
        &[r, g, b] => Some(Rgb([r, g, b])),
        _ => None,
    }
}

fn write_mode(mode: Mode) -> io::Result<()> {
    let key = open_key(MODE_KEY)?;
    let light = u32::from(mode == Mode::Light);
    key.set_value("AppsUseLightTheme", &light)?;
    key.set_value("SystemUsesLightTheme", &light)
}

fn write_transparency(enabled: bool) -> io::Result<()> {
    open_key(MODE_KEY)?.set_value("EnableTransparency", &u32::from(enabled))
}

fn write_accent(accent: Rgb) -> io::Result<()> {
    let desktop = open_key(DESKTOP_KEY)?;
    // Otherwise the next wallpaper would replace the color.
    if desktop.get_value::<u32, _>("AutoColorization").is_ok() {
        desktop.set_value("AutoColorization", &0u32)?;
    }
    let palette = accent_palette(accent);
    let key = open_key(ACCENT_KEY)?;
    key.set_raw_value(
        "AccentPalette",
        &RegValue {
            vtype: RegType::REG_BINARY,
            bytes: palette
                .iter()
                .flat_map(|Rgb([r, g, b])| [*r, *g, *b, 0])
                .collect::<Vec<_>>()
                .into(),
        },
    )?;
    key.set_value("AccentColorMenu", &abgr(accent))?;
    key.set_value("StartColorMenu", &abgr(palette[4]))?;

    let Rgb([r, g, b]) = accent;
    let window = u32::from_be_bytes([0xc4, r, g, b]);
    let key = open_key(DWM_KEY)?;
    key.set_value("AccentColor", &abgr(accent))?;
    key.set_value("ColorizationColor", &window)?;
    key.set_value("ColorizationAfterglow", &window)
}

fn abgr(Rgb([r, g, b]): Rgb) -> u32 {
    u32::from_be_bytes([0xff, b, g, r])
}

/// Three lighter shades, the color, three darker ones, and one Windows keeps for
/// contrast. The darker shades follow those Windows makes.
fn accent_palette(accent: Rgb) -> [Rgb; 8] {
    let mix = |target: f32, amount: f32| {
        Rgb(accent
            .0
            .map(|c| (f32::from(c) * (1.0 - amount) + target * amount).round() as u8))
    };
    [
        mix(255.0, 0.65),
        mix(255.0, 0.4),
        mix(255.0, 0.18),
        accent,
        mix(0.0, 0.13),
        mix(0.0, 0.43),
        mix(0.0, 0.71),
        mix(128.0, 0.8),
    ]
}

fn announce_colors() {
    let area = w!("ImmersiveColorSet");
    // SAFETY: The string is static. Programs that hang are skipped.
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(area.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            200,
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_stored_like_windows_does() {
        // Taken from a PC where Settings had chosen this color.
        let accent = Rgb([0x00, 0xb7, 0xc3]);
        assert_eq!(abgr(accent), 4_291_016_448);
        let palette = accent_palette(accent);
        assert_eq!(palette[3], accent);
        let bytes: Vec<u8> = palette
            .iter()
            .flat_map(|Rgb([r, g, b])| [*r, *g, *b, 0])
            .collect();
        assert_eq!(light_accent(&bytes), Some(palette[1]));
        assert_eq!(light_accent(&[]), None);
        assert_eq!(palette[4], Rgb([0x00, 0x9f, 0xaa]));
    }

    #[test]
    fn reads_wallpapers_of_old_versions() {
        let read = |json: &str| serde_json::from_str::<Desktop>(json).unwrap();
        let old = read(r#"{"wallpaper":{"type":"picture","file":"a"},"lock_screen":"b"}"#);
        assert_eq!(old.picture.as_deref(), Some("a"));
        assert_eq!((old.moving, old.lock_screen.as_deref()), (None, Some("b")));
        let old = read(r#"{"wallpaper":{"type":"engine","file":"p","volume":30}}"#);
        assert_eq!(old.picture, None);
        let moving = Some(Moving {
            file: "p".into(),
            volume: 30,
        });
        assert_eq!(old.moving, moving);
        let both = Desktop {
            picture: Some("a".into()),
            moving,
            ..Desktop::default()
        };
        assert_eq!(read(&serde_json::to_string(&both).unwrap()), both);
    }

    #[test]
    fn missing_pictures_are_reported() {
        let desktop = Desktop {
            picture: Some("no".into()),
            lock_screen: Some("no".into()),
            ..Desktop::default()
        };
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(apply(&desktop, folder.path()).len(), 2);
        assert!(apply(&Desktop::default(), folder.path()).is_empty());
    }

    /// Sets the picture Windows already has.
    #[test]
    #[ignore = "changes Windows settings"]
    fn real_windows_takes_a_wallpaper() {
        let current = current_wallpaper().unwrap();
        let read = || {
            with_com(|| unsafe {
                let desktop: IDesktopWallpaper =
                    CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
                Ok(desktop.GetPosition()?.0)
            })
            .unwrap()
        };
        let position = read();
        set_wallpaper(&current).unwrap();
        assert_eq!(read(), DWPOS_FILL.0);
        assert_eq!(current_wallpaper().unwrap(), current);
        with_com(|| unsafe {
            let desktop: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
            desktop.SetPosition(windows::Win32::UI::Shell::DESKTOP_WALLPAPER_POSITION(
                position,
            ))
        })
        .unwrap();
        assert_eq!(read(), position);
    }

    /// Changes accent color and mode for a moment and puts them back.
    #[test]
    #[ignore = "changes Windows settings"]
    fn real_windows_takes_colors() {
        use windows::UI::ViewManagement::{UIColorType, UISettings};
        let keys = [MODE_KEY, ACCENT_KEY, DWM_KEY, DESKTOP_KEY].map(|path| open_key(path).unwrap());
        let before: Vec<Vec<_>> = keys
            .iter()
            .map(|key| key.enum_values().map(Result::unwrap).collect())
            .collect();
        let shown = || {
            let settings = UISettings::new().unwrap();
            [
                UIColorType::Accent,
                UIColorType::Background,
                UIColorType::AccentLight2,
            ]
            .map(|kind| {
                let c = settings.GetColorValue(kind).unwrap();
                Rgb([c.R, c.G, c.B])
            })
        };
        let original = shown();
        let desktop = Desktop {
            accent: Some(Rgb([140, 0, 255])),
            mode: Some(Mode::Light),
            transparency: Some(false),
            ..Desktop::default()
        };
        let problems = apply(&desktop, Path::new(""));
        thread::sleep(std::time::Duration::from_secs(2));
        let changed = shown();
        let translucent = UISettings::new().unwrap().AdvancedEffectsEnabled().unwrap();
        for (key, values) in keys.iter().zip(&before) {
            for (name, value) in values {
                if key.get_raw_value(name).ok().as_ref() != Some(value) {
                    key.set_raw_value(name, value).unwrap();
                }
            }
        }
        announce_colors();
        thread::sleep(std::time::Duration::from_secs(1));
        println!("{original:?}\n{changed:?}\n{:?}", shown());
        assert!(problems.is_empty());
        assert!(!translucent);
        assert_eq!(changed[0], Rgb([140, 0, 255]));
        assert_eq!(changed[1], Rgb([255, 255, 255]));
        assert_eq!(shown(), original);
    }

    #[test]
    #[ignore = "needs Wallpaper Engine"]
    fn real_still() {
        let file = std::env::var("WALLPAPER").unwrap();
        let picture = still(Path::new(&file)).unwrap();
        println!("{:?}", picture.dimensions());
        picture.save(std::env::var("OUT").unwrap()).unwrap();
    }
}
