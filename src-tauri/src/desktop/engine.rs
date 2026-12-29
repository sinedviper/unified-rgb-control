//! Wallpaper Engine, controlled with its documented command line:
//! https://help.wallpaperengine.io/en/functionality/cli.html

use std::{
    collections::HashMap,
    ffi::OsStr,
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde::Deserialize;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CMONITORS};
use winreg::{RegKey, enums::HKEY_CURRENT_USER};

const KEY: &str = r"Software\WallpaperEngine";
const PROGRAMS: [&str; 2] = ["wallpaper64.exe", "wallpaper32.exe"];
/// Folder of the Steam Workshop with its wallpapers.
const WORKSHOP: &str = r"workshop\content\431960";
/// Videos the frontend can convert for the display.
pub const VIDEO_EXTENSIONS: [&str; 4] = ["mp4", "m4v", "mov", "webm"];
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const COMMAND_TIMEOUT: Duration = Duration::from_secs(5);

const START_TIMEOUT: Duration = Duration::from_secs(180);
const START_DELAY: Duration = Duration::from_secs(8);

#[derive(Debug, Clone)]
pub struct Installed {
    pub title: String,
    /// Its `project.json`.
    pub file: PathBuf,
    pub preview: Option<PathBuf>,
    /// "video", "scene" or "web".
    pub kind: String,
    /// The file it plays, if it is a video.
    pub video: Option<PathBuf>,
}

impl Installed {
    /// Its number, if it comes from the Steam Workshop.
    pub fn workshop_id(&self) -> Option<&str> {
        workshop_id(&self.file)
    }
}

fn workshop_id(file: &Path) -> Option<&str> {
    let folder = file.parent()?;
    folder
        .parent()?
        .ends_with(WORKSHOP)
        .then(|| folder.file_name()?.to_str())?
}

/// Finds a Workshop wallpaper again if Steam has moved to another folder.
pub fn locate(file: &Path) -> PathBuf {
    if !file.exists()
        && let Some(id) = workshop_id(file)
        && let Some(moved) = workshop_files().remove(id)
    {
        return moved;
    }
    file.into()
}

#[derive(Deserialize)]
struct Project {
    title: Option<String>,
    preview: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    file: Option<String>,
}

/// The running program. It has to run to accept commands.
fn program() -> Option<PathBuf> {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    system.processes().values().find_map(|process| {
        let name = process.name().to_string_lossy();
        PROGRAMS
            .iter()
            .any(|program| name.eq_ignore_ascii_case(program))
            .then(|| process.exe().map(Into::into))?
    })
}

/// Whether this PC has Wallpaper Engine, running or not.
pub fn is_available() -> bool {
    installed_program().is_some()
}

fn installed_program() -> Option<PathBuf> {
    // It leaves its key behind when it is uninstalled, but not the program.
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(KEY)
        .and_then(|key| key.get_value::<String, _>("installPath"))
        .ok()
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .or_else(program)
}

/// `None` if Wallpaper Engine is not running.
pub fn installed() -> Option<Vec<Installed>> {
    installed_next_to(&program()?)
}

/// The installed wallpapers that are videos the app can read. Wallpaper Engine
/// does not have to run for this.
pub fn videos() -> Vec<Installed> {
    let mut videos = installed_program()
        .and_then(|program| installed_next_to(&program))
        .unwrap_or_default();
    videos.retain(|wallpaper| {
        let extension = wallpaper.video.as_deref().and_then(Path::extension);
        extension.is_some_and(|extension| {
            VIDEO_EXTENSIONS
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
    });
    videos
}

fn installed_next_to(program: &Path) -> Option<Vec<Installed>> {
    let folder = program.parent()?;
    let mut sources = vec![
        folder.join(r"projects\myprojects"),
        folder.join(r"projects\defaultprojects"),
    ];
    // steamapps/common/wallpaper_engine
    if let Some(steam_apps) = folder.ancestors().nth(2) {
        sources.insert(0, steam_apps.join(WORKSHOP));
    }
    Some(
        sources
            .iter()
            .flat_map(|source| read_folder(source))
            .collect(),
    )
}

/// The files of installed Workshop wallpapers by their number.
pub fn workshop_files() -> HashMap<String, PathBuf> {
    installed()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|wallpaper| Some((wallpaper.workshop_id()?.to_owned(), wallpaper.file)))
        .collect()
}

fn read_folder(folder: &Path) -> Vec<Installed> {
    let Ok(entries) = fs::read_dir(folder) else {
        return vec![];
    };
    let mut found: Vec<_> = entries
        .flatten()
        .filter_map(|entry| read_project(&entry.path().join("project.json")))
        .collect();
    found.sort_by_key(|wallpaper| wallpaper.title.to_lowercase());
    found
}

/// `None` for anything that is not a wallpaper, such as an asset.
pub fn read_project(file: &Path) -> Option<Installed> {
    let data = fs::read(file).ok()?;
    let project: Project = serde_json::from_slice(&data).ok()?;
    let kind = project.kind?.to_lowercase();
    if !["video", "scene", "web"].contains(&kind.as_str()) {
        return None;
    }
    // Only a file next to the project.
    let neighbor = |name: Option<String>| {
        name.filter(|name| Path::new(name).file_name() == Some(OsStr::new(name)))
            .and_then(|name| Some(file.parent()?.join(name)))
    };
    Some(Installed {
        title: project.title?,
        preview: neighbor(project.preview),
        video: neighbor(project.file).filter(|_| kind == "video"),
        file: file.into(),
        kind,
    })
}

pub fn open(file: &Path) -> Result<(), String> {
    let file = locate(file);
    if !file.exists() {
        return Err("This Wallpaper Engine wallpaper is no longer installed".into());
    }
    let program = program().ok_or("Wallpaper Engine is not running")?;
    // SAFETY: Has no requirements.
    let monitors = unsafe { GetSystemMetrics(SM_CMONITORS) }.max(1);
    for monitor in 0..monitors {
        run(Command::new(&program)
            .args(["-control", "openWallpaper", "-file"])
            .arg(&file)
            .args(["-monitor", &monitor.to_string()]))?;
    }
    Ok(())
}

/// Shows a wallpaper in a window with this title.
pub fn open_window(file: &Path, title: &str, width: i32, height: i32) -> Result<(), String> {
    let program = program().ok_or("Wallpaper Engine is not running")?;
    run(Command::new(program)
        .args(["-control", "openWallpaper", "-file"])
        .arg(locate(file))
        .args(["-playInWindow", title, "-borderless"])
        .args(["-width", &width.to_string(), "-height", &height.to_string()]))
}

pub fn close_window(title: &str) -> Result<(), String> {
    let program = program().ok_or("Wallpaper Engine is not running")?;
    run(Command::new(program).args(["-control", "closeWallpaper", "-location", title]))
}

/// Removes its wallpapers, so that the picture of Windows can be seen. Does
/// nothing if Wallpaper Engine is not running.
pub fn close() -> Result<(), String> {
    match program() {
        Some(program) => run(Command::new(program).args(["-control", "closeWallpaper"])),
        None => Ok(()),
    }
}

/// Windows starts Wallpaper Engine with its last wallpaper, which would cover the
/// picture of a profile. Waits for it to start and closes that wallpaper.
/// `wanted` tells whether this is still needed.
pub fn close_after_start(wanted: impl Fn() -> bool) {
    let start = Instant::now();
    while start.elapsed() < START_TIMEOUT {
        if program().is_some() {
            // It opens the wallpaper a moment after it has started.
            thread::sleep(START_DELAY);
            if wanted()
                && let Err(error) = close()
            {
                log::warn!("start profile: {error}");
            }
            return;
        }
        thread::sleep(Duration::from_secs(5));
    }
}

fn run(command: &mut Command) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("Wallpaper Engine could not be reached: {e}");
    let mut process = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(failed)?;
    let start = Instant::now();
    while process.try_wait().map_err(failed)?.is_none() {
        // It has quit meanwhile and this command has started it instead.
        if start.elapsed() > COMMAND_TIMEOUT {
            log::warn!("Wallpaper Engine did not confirm a command");
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_wallpapers_and_skips_everything_else() {
        let folder = tempfile::tempdir().unwrap();
        let add = |name: &str, json: &str| {
            fs::create_dir(folder.path().join(name)).unwrap();
            fs::write(folder.path().join(name).join("project.json"), json).unwrap();
        };
        add("1", r#"{"title":"b","type":"Scene","preview":"p.gif"}"#);
        add("2", r#"{"title":"A","type":"video","preview":"..\\p.gif"}"#);
        add("3", r#"{"title":"Asset"}"#);
        add("4", "{");
        let found = read_folder(folder.path());
        let titles: Vec<_> = found.iter().map(|w| w.title.as_str()).collect();
        assert_eq!(titles, ["A", "b"]);
        assert_eq!(found[0].preview, None);
        assert_eq!(
            found[1].preview,
            Some(folder.path().join("1").join("p.gif"))
        );
    }

    #[test]
    #[ignore = "needs Wallpaper Engine"]
    fn real_list() {
        assert!(is_available());
        for wallpaper in installed().unwrap() {
            println!("{wallpaper:?}");
        }
    }

    #[test]
    fn finds_the_file_of_a_video() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("project.json");
        let read = |json: &str| {
            fs::write(&file, json).unwrap();
            read_project(&file).unwrap().video
        };
        let video = read(r#"{"title":"A","type":"Video","file":"a.mp4"}"#);
        assert_eq!(video, Some(folder.path().join("a.mp4")));
        // Never a file somewhere else.
        let outside = read(r#"{"title":"A","type":"video","file":"../a.mp4"}"#);
        assert_eq!(outside, None);
        assert_eq!(
            read(r#"{"title":"A","type":"scene","file":"a.json"}"#),
            None
        );
    }

    #[test]
    #[ignore = "needs Wallpaper Engine"]
    fn real_videos() {
        for wallpaper in videos() {
            println!("{:?}", wallpaper.video);
        }
    }
}
