//! Smooth, a replacement for the taskbar: https://github.com/fursonek/smooth
//!
//! Its settings may be edited by hand, but it reads them only when it starts and
//! can write them when it ends. So it is ended with its own command first.

use std::{
    env,
    ffi::{OsStr, OsString},
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use toml_edit::{DocumentMut, Item, Table, value};
use windows::{
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    core::{HSTRING, w},
};

use crate::devices::Rgb;

const PROGRAM: &str = "smooth.exe";
const QUIT_TIMEOUT: Duration = Duration::from_secs(15);
/// Percent. Smooth allows no other values.
const TINT: std::ops::RangeInclusive<u8> = 30..=95;

/// The part of Smooth's settings that a profile changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    theme: Theme,
    accent: Accent,
    glass: Glass,
    /// How solid the panels are, in percent.
    tint: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Theme {
    Dark,
    Light,
    /// Like Windows, also when that changes later.
    Windows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Accent {
    Wallpaper,
    /// Like Windows, also when that changes later.
    Windows,
    Color {
        color: Rgb,
    },
}

/// What can be seen through the panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Glass {
    Live,
    Wallpaper,
    Solid,
}

impl Look {
    pub fn is_valid(&self) -> bool {
        TINT.contains(&self.tint)
    }

    /// Unknown or missing values are read as Smooth's own defaults.
    fn read(settings: &DocumentMut) -> Self {
        let look = settings.get("look");
        let text = |key| look.and_then(|l| l.get(key)).and_then(Item::as_str);
        let tint = look
            .and_then(|l| l.get("tint"))
            .and_then(|tint| tint.as_float().or(tint.as_integer().map(|i| i as f64)))
            .unwrap_or(0.62);
        Self {
            theme: match text("theme") {
                Some("light") => Theme::Light,
                Some("auto") => Theme::Windows,
                _ => Theme::Dark,
            },
            accent: match text("accent") {
                Some("windows") => Accent::Windows,
                Some(hex) => {
                    parse_hex(hex).map_or(Accent::Wallpaper, |color| Accent::Color { color })
                }
                None => Accent::Wallpaper,
            },
            glass: match text("glass") {
                Some("wallpaper") => Glass::Wallpaper,
                Some("solid") => Glass::Solid,
                _ => Glass::Live,
            },
            tint: ((tint * 100.0).round() as u8).clamp(*TINT.start(), *TINT.end()),
        }
    }

    /// Leaves everything else in the settings as it is.
    fn write(&self, settings: &mut DocumentMut) {
        let look = settings
            .entry("look")
            .or_insert_with(|| Item::Table(Table::new()));
        look["theme"] = value(match self.theme {
            Theme::Dark => "dark",
            Theme::Light => "light",
            Theme::Windows => "auto",
        });
        look["accent"] = value(match self.accent {
            Accent::Wallpaper => String::new(),
            Accent::Windows => "windows".into(),
            Accent::Color {
                color: Rgb([r, g, b]),
            } => format!("#{r:02x}{g:02x}{b:02x}"),
        });
        look["glass"] = value(match self.glass {
            Glass::Live => "live",
            Glass::Wallpaper => "wallpaper",
            Glass::Solid => "solid",
        });
        look["tint"] = value(f64::from(self.tint) / 100.0);
    }
}

fn parse_hex(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#').filter(|d| d.len() == 6)?;
    let [_, r, g, b] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some(Rgb([r, g, b]))
}

struct Running {
    program: PathBuf,
    arguments: Vec<OsString>,
}

fn running() -> Option<Running> {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::Always)
            .with_cmd(UpdateKind::Always),
    );
    system.processes().values().find_map(|process| {
        if !process.name().eq_ignore_ascii_case(PROGRAM) {
            return None;
        }
        let arguments: Vec<_> = process.cmd().iter().skip(1).cloned().collect();
        // Its second process only looks after the first one.
        let is_helper = arguments
            .first()
            .is_some_and(|a| a == "--watch" || a == "--guard");
        (!is_helper).then(|| {
            Some(Running {
                program: process.exe()?.into(),
                arguments,
            })
        })?
    })
}

/// Smooth only writes this file when a setting is changed for the first time. It
/// may be missing, but then Smooth has to be running.
fn settings_file() -> Option<PathBuf> {
    let file = PathBuf::from(env::var_os("LOCALAPPDATA")?).join(r"Smooth\config.toml");
    (file.exists() || running().is_some()).then_some(file)
}

/// Empty if there is no file yet, which means Smooth's defaults.
fn read_settings(file: &Path) -> Result<DocumentMut, String> {
    let text = match fs::read_to_string(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        text => text.map_err(|e| e.to_string())?,
    };
    text.parse()
        .map_err(|e| format!("its settings are damaged: {e}"))
}

/// How Smooth looks now. `None` if it was never used on this PC.
pub fn current() -> Option<Look> {
    let settings = read_settings(&settings_file()?)
        .inspect_err(|error| log::warn!("Smooth: {error}"))
        .ok()?;
    Some(Look::read(&settings))
}

/// Restarts Smooth, but only if it looks different now.
pub fn apply(look: &Look) -> Result<(), String> {
    let file = settings_file().ok_or("Smooth was not found on this PC")?;
    if Look::read(&read_settings(&file)?) == *look {
        return Ok(());
    }
    let running = running();
    if let Some(smooth) = &running {
        quit(&smooth.program)?;
    }
    // Read again, because Smooth may have saved something when it ended.
    let written = read_settings(&file).and_then(|mut settings| {
        look.write(&mut settings);
        save(&file, &settings.to_string()).map_err(|e| e.to_string())
    });
    // Even if writing failed, the user needs the taskbar back.
    if let Some(smooth) = running {
        start(&smooth).map_err(|e| format!("it could not be started again: {e}"))?;
    }
    written
}

/// The command waits until Smooth has ended.
fn quit(program: &Path) -> Result<(), String> {
    let mut command = Command::new(program)
        .arg("--quit")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    while start.elapsed() < QUIT_TIMEOUT {
        let done = command.try_wait().map_err(|e| e.to_string())?.is_some();
        if done && running().is_none() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(50));
    }
    Err("it did not close, so nothing was changed".into())
}

/// Uses the Windows shell, so that Smooth inherits nothing from this program.
fn start(smooth: &Running) -> Result<(), String> {
    let program = HSTRING::from(smooth.program.as_path());
    let folder = HSTRING::from(smooth.program.parent().unwrap_or(Path::new("")));
    // Its options are plain words, which need no quotes.
    let arguments = HSTRING::from(smooth.arguments.join(OsStr::new(" ")).as_os_str());
    // SAFETY: The strings outlive the call.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &program,
            &arguments,
            &folder,
            SW_SHOWNORMAL,
        )
    };
    // Values up to 32 are errors.
    if result.0 as usize > 32 {
        Ok(())
    } else {
        Err(io::Error::last_os_error().to_string())
    }
}

fn save(file: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let temporary = file.with_extension("unified-rgb-control.tmp");
    fs::write(&temporary, text)?;
    fs::rename(temporary, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: &str = "# mine\n[general]\nsize = \"normal\"\n\n[look]\ntheme = \"dark\"\nglass = \"live\"\ntint = 0.3\naccent = \"#4ade80\"\nmarquee = true\n\n[bar]\norder = [\n    \"cpu\",\n]\n";

    #[test]
    fn changes_only_the_look() {
        let mut settings: DocumentMut = SETTINGS.parse().unwrap();
        let before = Look::read(&settings);
        assert_eq!(
            before,
            Look {
                theme: Theme::Dark,
                accent: Accent::Color {
                    color: Rgb([0x4a, 0xde, 0x80])
                },
                glass: Glass::Live,
                tint: 30,
            }
        );
        let look = Look {
            theme: Theme::Windows,
            accent: Accent::Windows,
            glass: Glass::Wallpaper,
            tint: 57,
        };
        look.write(&mut settings);
        let changed = settings.to_string();
        assert!(changed.contains("theme = \"auto\"") && changed.contains("tint = 0.57"));
        assert_eq!(Look::read(&changed.parse().unwrap()), look);
        before.write(&mut settings);
        assert_eq!(settings.to_string(), SETTINGS);
    }

    #[test]
    fn works_before_smooth_has_saved_anything() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("Smooth").join("config.toml");
        let mut settings = read_settings(&file).unwrap();
        let mut look = Look::read(&settings);
        assert_eq!((look.theme, look.tint), (Theme::Dark, 62));
        look.theme = Theme::Light;
        look.write(&mut settings);
        save(&file, &settings.to_string()).unwrap();
        assert_eq!(Look::read(&read_settings(&file).unwrap()), look);
    }

    #[test]
    fn unusual_settings_are_read_as_defaults() {
        let look = Look::read(&"[look]\ntint = 7\naccent = \"red\"".parse().unwrap());
        assert_eq!((look.tint, look.accent), (95, Accent::Wallpaper));
        assert!(Look::read(&DocumentMut::new()).is_valid());
    }

    /// Restarts Smooth twice; its settings are the same afterwards.
    #[test]
    #[ignore = "restarts Smooth"]
    fn real_smooth_takes_a_look() {
        let before = current().unwrap();
        assert!(running().is_some());
        let mut other = before.clone();
        other.tint = if before.tint < 70 { 80 } else { 40 };
        other.accent = Accent::Windows;
        let start = Instant::now();
        apply(&other).unwrap();
        println!("restart took {:?}", start.elapsed());
        thread::sleep(Duration::from_secs(5));
        let kept = (current(), running().is_some());
        apply(&before).unwrap();
        thread::sleep(Duration::from_secs(3));
        assert_eq!(kept, (Some(other), true));
        assert_eq!(current(), Some(before));
        assert!(running().is_some());
    }
}
