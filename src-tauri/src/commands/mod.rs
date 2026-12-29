//! Tauri commands: the only entry points the frontend can call.
//! They wait for I/O, so they are marked async to stay off the UI thread.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, Manager, State, WebviewWindow,
    ipc::{InvokeBody, Request, Response},
};
use tauri_plugin_dialog::DialogExt;

use crate::{
    background::{self, Autostart},
    desktop::{self, Desktop, engine, smooth},
    devices::{AdapterRegistry, DeviceBattery, DeviceSnapshot, Lighting},
    fans::{self, Fans, FansView, curve::Curves},
    language::{self, BACKUP, LanguageChoice, LanguageView, PICTURES, PICTURES_AND_VIDEOS},
    mouse::{self, Mouse},
    ocypus::Lcd,
    overlay::Layer,
    panel,
    picture::Crop,
    profiles::backup::{self, Settings, Summary},
    profiles::{
        self, CropSource, DesktopView, EngineWallpaper, ProfileStore, ProfilesView, SavedWallpaper,
        Screen, WindowsColors,
    },
    rgb::{msi_board, msi_memory, openrgb::OpenRgbAdapter},
    system::{self, Disk, Readings, SystemInfo},
    title_bar,
    updates::{self, UpdateView, Updates},
    wallpapers::{Page, wallhaven, workshop},
};

/// After Windows starts, OpenRGB and MSI Center can take a while to get ready.
const START_TIMEOUT: Duration = Duration::from_secs(180);
/// Sent for every device or zone while a profile is applied.
const LIGHT_ANSWER: &str = "light-answer";
const START_INTERVAL: Duration = Duration::from_secs(3);

/// The look of Windows survives a restart, except that Wallpaper Engine brings
/// its own wallpaper back.
fn uncover_wallpaper(app: AppHandle, id: u32) {
    thread::spawn(move || {
        let store = app.state::<ProfileStore>();
        let has_picture = || {
            let only_picture = |d: Desktop| d.picture.is_some() && d.moving.is_none();
            store.is_active(id) && store.desktop(id).is_ok_and(only_picture)
        };
        if has_picture() {
            engine::close_after_start(has_picture);
        }
    });
}

/// Applies the last profile in the background, if the user turned that on. Each
/// device gets its color once, as soon as it is available.
pub fn apply_start_profile(app: AppHandle) {
    thread::spawn(move || {
        let store = app.state::<ProfileStore>();
        let Some((id, entries)) = store.start_profile() else {
            return;
        };
        uncover_wallpaper(app.clone(), id);
        if let Err(problem) = show_active_picture(&store, &app.state::<Lcd>()) {
            log::warn!("start profile: {problem}");
        }
        let registry = app.state::<AdapterRegistry>();
        let mut done = HashSet::new();
        let start = Instant::now();
        // Stops when the user chooses another profile.
        while store.is_active(id) && start.elapsed() < START_TIMEOUT {
            if profiles::apply_to_new_devices(&registry, &entries, &mut done) {
                break;
            }
            thread::sleep(START_INTERVAL);
        }
        log::info!("start profile: changed {} devices or zones", done.len());
    });
}

/// The first time, takes over the LED counts that were set in OpenRGB.
pub fn adopt_led_counts(app: AppHandle) {
    let store = app.state::<ProfileStore>();
    if !msi_board::is_supported() || store.led_counts().is_some() {
        return;
    }
    thread::spawn(move || {
        let store = app.state::<ProfileStore>();
        let openrgb = OpenRgbAdapter::default();
        let start = Instant::now();
        // Stops when the user enters them.
        while store.led_counts().is_none() && start.elapsed() < START_TIMEOUT {
            let counts = openrgb.led_counts_of(msi_board::NAME);
            if counts.is_empty() {
                thread::sleep(START_INTERVAL);
                continue;
            }
            let registry = app.state::<AdapterRegistry>();
            let mut problems = registry.restore_led_counts(&counts);
            problems.extend(store.set_led_counts(registry.led_counts()).err());
            log::info!("board: took {} LED counts from OpenRGB", counts.len());
            for problem in problems {
                log::warn!("board: {problem}");
            }
        }
    });
}

/// The start profile only waits a while for devices, but a mouse can sleep longer,
/// and iCUE can start later.
pub fn color_late_device(app: &AppHandle, integration: &str) {
    let (Some(store), Some(registry)) = (
        app.try_state::<ProfileStore>(),
        app.try_state::<AdapterRegistry>(),
    ) else {
        return; // The app is still starting, so the start profile will do it.
    };
    if let Some((_, entries)) = store.start_profile() {
        for problem in profiles::apply_to_integration(&registry, &entries, integration) {
            log::warn!("{integration}: {problem}");
        }
    }
}

#[tauri::command(async)]
pub fn get_autostart(app: AppHandle) -> Result<Autostart, String> {
    background::autostart(&app)
}

#[tauri::command(async)]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    background::set_autostart(&app, enabled)
}

#[tauri::command(async)]
pub fn get_device_snapshot(registry: State<'_, AdapterRegistry>) -> DeviceSnapshot {
    registry.snapshot()
}

#[tauri::command(async)]
pub fn get_batteries(registry: State<'_, AdapterRegistry>) -> Vec<DeviceBattery> {
    registry.batteries()
}

#[tauri::command(async)]
pub fn apply_lighting(
    registry: State<'_, AdapterRegistry>,
    integration_id: String,
    device_id: String,
    zone: Option<usize>,
    lighting: Lighting,
) -> Result<(), String> {
    registry.apply(&integration_id, &device_id, zone, lighting)
}

#[tauri::command(async)]
pub fn set_led_count(
    registry: State<'_, AdapterRegistry>,
    store: State<'_, ProfileStore>,
    integration_id: String,
    device_id: String,
    zone: usize,
    count: u32,
) -> Result<(), String> {
    registry.set_led_count(&integration_id, &device_id, zone, count)?;
    store.set_led_counts(registry.led_counts())
}

/// Shows the administrator prompt of Windows.
#[tauri::command(async)]
pub fn set_memory_access(allow: bool) -> Result<(), String> {
    msi_memory::set_access(allow)
}

#[tauri::command(async)]
pub fn get_profiles(store: State<'_, ProfileStore>, lcd: State<'_, Lcd>) -> ProfilesView {
    store.view(lcd.size(), &system::readings())
}

/// Returns a list of problems, for example devices that are not connected.
#[tauri::command(async)]
pub fn apply_profile(
    app: AppHandle,
    registry: State<'_, AdapterRegistry>,
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    fans: State<'_, Fans>,
    id: u32,
) -> Result<Vec<String>, String> {
    let entries = store.activate(id)?;
    let mut problems = profiles::apply_entries(&registry, &entries, |answer| {
        let _ = app.emit(LIGHT_ANSWER, answer);
    });
    if let Err(problem) = show_active_picture(&store, &lcd) {
        problems.push(problem);
    }
    problems.extend(store.apply_desktop(&store.desktop(id)?));
    if let Some(choice) = store.profile_fans(id)
        && let Err(problem) = use_fans(&store, &fans, choice)
    {
        problems.push(problem);
    }
    Ok(problems)
}

#[tauri::command(async)]
pub fn create_profile(
    registry: State<'_, AdapterRegistry>,
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    name: String,
) -> Result<(), String> {
    store.create(&name, &registry.snapshot().devices)?;
    show_active_picture(&store, &lcd)
}

#[tauri::command(async)]
pub fn update_profile_lighting(
    registry: State<'_, AdapterRegistry>,
    store: State<'_, ProfileStore>,
    id: u32,
) -> Result<(), String> {
    store.update_lighting(id, &registry.snapshot().devices)
}

/// Goes back to the saved lights and leaves everything else alone. Returns a
/// list of problems. Missing devices are none, because nothing changed there.
#[tauri::command(async)]
pub fn restore_profile_lighting(
    app: AppHandle,
    registry: State<'_, AdapterRegistry>,
    store: State<'_, ProfileStore>,
    id: u32,
) -> Result<Vec<String>, String> {
    let entries = store.entries(id)?;
    let (_, rejected) = profiles::apply_connected(&registry, &entries, |answer| {
        let _ = app.emit(LIGHT_ANSWER, answer);
    });
    Ok(rejected)
}

#[tauri::command(async)]
pub fn rename_profile(store: State<'_, ProfileStore>, id: u32, name: String) -> Result<(), String> {
    store.rename(id, &name)
}

#[tauri::command(async)]
pub fn delete_profile(
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    id: u32,
) -> Result<(), String> {
    let was_active = store.is_active(id);
    store.delete(id)?;
    if was_active {
        lcd.show(None);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn set_apply_on_start(store: State<'_, ProfileStore>, enabled: bool) -> Result<(), String> {
    store.set_apply_on_start(enabled)
}

/// The video the user chose last. The frontend can only read this one.
#[derive(Default)]
pub struct ChosenVideo(Mutex<Option<PathBuf>>);

const MAX_VIDEO_BYTES: u64 = 500 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Choice {
    Cancelled,
    /// It is in the profile now.
    Picture,
    /// The frontend has to convert it, because only the WebView can play it.
    Video,
}

/// Lets the user pick a file.
#[tauri::command(async)]
pub fn choose_profile_picture(
    app: AppHandle,
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    video: State<'_, ChosenVideo>,
    id: u32,
) -> Result<Choice, String> {
    let Some(file) = app
        .dialog()
        .file()
        .add_filter(
            language::word(&app, PICTURES_AND_VIDEOS),
            &[
                &["png", "jpg", "jpeg", "webp", "gif", "bmp"][..],
                &engine::VIDEO_EXTENSIONS,
            ]
            .concat(),
        )
        .blocking_pick_file()
    else {
        return Ok(Choice::Cancelled);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    if path.extension().is_some_and(|extension| {
        engine::VIDEO_EXTENSIONS
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    }) {
        *video.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(path);
        return Ok(Choice::Video);
    }
    store.set_picture(id, Some(&path))?;
    if store.is_active(id) {
        show_active_picture(&store, &lcd)?;
    }
    Ok(Choice::Picture)
}

/// A video of Wallpaper Engine for the display.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineVideo {
    /// Its `project.json`.
    id: PathBuf,
    title: String,
    preview: Option<String>,
    workshop_id: Option<String>,
}

#[tauri::command(async)]
pub fn get_engine_videos() -> Vec<EngineVideo> {
    engine::videos()
        .into_iter()
        .map(|video| EngineVideo {
            preview: video
                .preview
                .as_deref()
                .and_then(profiles::wallpaper_thumbnail),
            workshop_id: video.workshop_id().map(Into::into),
            title: video.title,
            id: video.file,
        })
        .collect()
}

/// Lets the frontend read a video from `get_engine_videos`.
#[tauri::command(async)]
pub fn choose_engine_video(video: State<'_, ChosenVideo>, id: PathBuf) -> Result<(), String> {
    let path = engine::videos()
        .into_iter()
        .find(|installed| installed.file == id)
        .and_then(|installed| installed.video)
        .ok_or("This Wallpaper Engine wallpaper is no longer installed")?;
    *video.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(path);
    Ok(())
}

#[tauri::command(async)]
pub fn read_chosen_video(video: State<'_, ChosenVideo>) -> Result<Response, String> {
    let path = video.0.lock().unwrap_or_else(|e| e.into_inner()).take();
    let path = path.ok_or("Choose a video first")?;
    let failed = |e: std::io::Error| format!("Could not read the video: {e}");
    if fs::metadata(&path).map_err(failed)?.len() > MAX_VIDEO_BYTES {
        return Err("The video can be at most 500 MB".into());
    }
    fs::read(&path).map(Response::new).map_err(failed)
}

/// Takes the converted video as the body, and the profile in a header.
#[tauri::command(async)]
pub fn set_profile_video(
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    request: Request<'_>,
) -> Result<(), String> {
    let id = request
        .headers()
        .get("profile")
        .and_then(|id| id.to_str().ok()?.parse().ok())
        .ok_or("The profile is missing")?;
    let InvokeBody::Raw(data) = request.body() else {
        return Err("The video is missing".into());
    };
    store.set_picture_data(id, data.clone())?;
    if store.is_active(id) {
        show_active_picture(&store, &lcd)?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn search_gifs(query: workshop::Query) -> Result<Page<workshop::Found>, String> {
    workshop::search_gifs(&query)
}

/// Where a picture for the display was found.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PictureSite {
    Workshop,
    Wallhaven,
}

/// Downloads a found picture into the profile.
#[tauri::command(async)]
pub fn download_profile_picture(
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    id: u32,
    site: PictureSite,
    picture: String,
) -> Result<(), String> {
    let data = match site {
        PictureSite::Workshop => workshop::download_preview(&picture)?,
        PictureSite::Wallhaven => wallhaven::download(&picture)?,
    };
    store.set_picture_data(id, data)?;
    if store.is_active(id) {
        show_active_picture(&store, &lcd)?;
    }
    Ok(())
}

/// The whole picture, to choose the visible area.
#[tauri::command(async)]
pub fn get_crop_source(
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    id: u32,
) -> Result<CropSource, String> {
    store.crop_source(id, lcd.ask_size())
}

#[tauri::command(async)]
pub fn set_profile_crop(
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    id: u32,
    crop: Crop,
) -> Result<(), String> {
    store.set_crop(id, crop)?;
    if store.is_active(id) {
        show_active_picture(&store, &lcd)?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn remove_profile_picture(
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    id: u32,
) -> Result<(), String> {
    store.set_picture(id, None)?;
    if store.is_active(id) {
        show_active_picture(&store, &lcd)?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn get_profile_layers(store: State<'_, ProfileStore>, id: u32) -> Result<Vec<Layer>, String> {
    store.layers(id)
}

#[tauri::command(async)]
pub fn set_profile_layers(
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    id: u32,
    layers: Vec<Layer>,
) -> Result<(), String> {
    // Showing everything again would restart an animation.
    let keep_playing = !layers.is_empty() && lcd.is_showing();
    store.set_layers(id, layers.clone())?;
    if store.is_active(id) {
        if keep_playing {
            lcd.set_layers(layers);
        } else {
            show_active_picture(&store, &lcd)?;
        }
    }
    Ok(())
}

#[tauri::command(async)]
pub fn get_profile_desktop(store: State<'_, ProfileStore>, id: u32) -> Result<DesktopView, String> {
    store.desktop_view(id)
}

/// Lets the user pick a file. Returns false if they cancel.
#[tauri::command(async)]
pub fn choose_profile_wallpaper(
    app: AppHandle,
    store: State<'_, ProfileStore>,
    id: u32,
    screen: Screen,
) -> Result<bool, String> {
    let Some(file) = app
        .dialog()
        .file()
        .add_filter(
            language::word(&app, PICTURES),
            &["png", "jpg", "jpeg", "webp", "bmp"],
        )
        .blocking_pick_file()
    else {
        return Ok(false);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let file = add_to_library(&store, &path)?;
    set_saved_wallpaper(store, id, screen, file)?;
    Ok(true)
}

fn add_to_library(store: &ProfileStore, path: &Path) -> Result<String, String> {
    let data = fs::read(path).map_err(|e| format!("Could not read the picture: {e}"))?;
    store.library().add(&data)
}

#[tauri::command(async)]
pub fn get_saved_wallpapers(store: State<'_, ProfileStore>) -> Vec<SavedWallpaper> {
    store.saved_wallpapers()
}

/// Lets the user pick files. Returns what went wrong with some of them.
#[tauri::command(async)]
pub fn add_wallpapers(app: AppHandle, store: State<'_, ProfileStore>) -> Vec<String> {
    app.dialog()
        .file()
        .add_filter(
            language::word(&app, PICTURES),
            &["png", "jpg", "jpeg", "webp", "bmp"],
        )
        .blocking_pick_files()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|file| {
            let path = file.into_path().ok()?;
            let error = add_to_library(&store, &path).err()?;
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            Some(format!("{name}: {error}"))
        })
        .collect()
}

#[tauri::command(async)]
pub fn delete_wallpaper(store: State<'_, ProfileStore>, file: String) -> Result<(), String> {
    store.delete_wallpaper(&file)
}

#[tauri::command(async)]
pub fn set_saved_wallpaper(
    store: State<'_, ProfileStore>,
    id: u32,
    screen: Screen,
    file: String,
) -> Result<(), String> {
    store.set_wallpaper(id, screen, Some(file))?;
    show_screen(&store, id, screen)
}

#[tauri::command(async)]
pub fn search_workshop(query: workshop::Query) -> Result<Page<workshop::Found>, String> {
    workshop::search(&query)
}

/// Installed Workshop wallpapers by their number. Empty if Wallpaper Engine is
/// not running.
#[tauri::command(async)]
pub fn get_workshop_files() -> HashMap<String, PathBuf> {
    engine::workshop_files()
}

#[tauri::command(async)]
pub fn open_in_steam(id: String) -> Result<(), String> {
    workshop::open_in_steam(&id)
}

#[tauri::command(async)]
pub fn search_pictures(query: wallhaven::Query) -> Result<Page<wallhaven::Found>, String> {
    wallhaven::search(&query)
}

/// Downloads a picture into the library and returns its name there.
#[tauri::command(async)]
pub fn save_picture(store: State<'_, ProfileStore>, id: String) -> Result<String, String> {
    store.library().add(&wallhaven::download(&id)?)
}

/// Windows keeps showing the picture until another one is applied.
#[tauri::command(async)]
pub fn remove_profile_wallpaper(
    store: State<'_, ProfileStore>,
    id: u32,
    screen: Screen,
) -> Result<(), String> {
    store.set_wallpaper(id, screen, None)
}

#[tauri::command(async)]
pub fn use_wallpaper_on_lock_screen(store: State<'_, ProfileStore>, id: u32) -> Result<(), String> {
    store.use_wallpaper_on_lock_screen(id)?;
    show_screen(&store, id, Screen::Lock)
}

fn show_screen(store: &ProfileStore, id: u32, screen: Screen) -> Result<(), String> {
    show_changed_desktop(store, id, |desktop| match screen {
        Screen::Desktop => Desktop {
            picture: desktop.picture,
            moving: desktop.moving,
            ..Desktop::default()
        },
        Screen::Lock => Desktop {
            lock_screen: desktop.lock_screen,
            ..Desktop::default()
        },
    })
}

#[tauri::command(async)]
pub fn has_wallpaper_engine() -> bool {
    engine::is_available()
}

/// `None` if Wallpaper Engine is not running.
#[tauri::command(async)]
pub fn get_engine_wallpapers(store: State<'_, ProfileStore>) -> Option<Vec<EngineWallpaper>> {
    store.engine_wallpapers()
}

#[tauri::command(async)]
pub fn hide_engine_wallpaper(
    store: State<'_, ProfileStore>,
    file: PathBuf,
    hidden: bool,
) -> Result<(), String> {
    store.hide_engine_wallpaper(file, hidden)
}

/// `None` removes it, which uncovers the picture of the profile.
#[tauri::command(async)]
pub fn set_engine_wallpaper(
    store: State<'_, ProfileStore>,
    id: u32,
    file: Option<PathBuf>,
) -> Result<(), String> {
    store.set_engine_wallpaper(id, file)?;
    show_screen(&store, id, Screen::Desktop)
}

/// Uses a picture of the wallpaper. Takes some seconds.
#[tauri::command(async)]
pub fn set_engine_picture(
    store: State<'_, ProfileStore>,
    id: u32,
    screen: Screen,
    file: PathBuf,
) -> Result<(), String> {
    store.set_engine_picture(id, screen, &file)?;
    show_screen(&store, id, screen)
}

/// Heard within a second if the profile is active, see `keep_wallpaper_volume`.
#[tauri::command(async)]
pub fn set_engine_volume(
    store: State<'_, ProfileStore>,
    id: u32,
    volume: u8,
) -> Result<(), String> {
    store.set_engine_volume(id, volume)
}

pub fn keep_wallpaper_volume(app: AppHandle) {
    desktop::keep_volume(move || app.state::<ProfileStore>().engine_volume());
}

#[tauri::command(async)]
pub fn set_profile_windows_colors(
    store: State<'_, ProfileStore>,
    id: u32,
    colors: WindowsColors,
) -> Result<(), String> {
    store.set_windows_colors(id, colors)?;
    show_changed_desktop(&store, id, |desktop| Desktop {
        accent: desktop.accent,
        mode: desktop.mode,
        transparency: desktop.transparency,
        ..Desktop::default()
    })
}

/// How the taskbar replacement Smooth looks now. `None` without it.
#[tauri::command(async)]
pub fn get_smooth_look() -> Option<smooth::Look> {
    smooth::current()
}

/// Only saves, because Smooth has to be restarted for every change.
#[tauri::command(async)]
pub fn set_profile_smooth(
    store: State<'_, ProfileStore>,
    id: u32,
    look: Option<smooth::Look>,
) -> Result<(), String> {
    store.set_smooth(id, look)
}

#[tauri::command(async)]
pub fn apply_profile_smooth(store: State<'_, ProfileStore>, id: u32) -> Result<(), String> {
    match store.desktop(id)?.smooth {
        Some(look) => smooth::apply(&look),
        None => Ok(()),
    }
}

/// Applies the changed part right away if the profile is active.
fn show_changed_desktop(
    store: &ProfileStore,
    id: u32,
    changed: impl FnOnce(Desktop) -> Desktop,
) -> Result<(), String> {
    if !store.is_active(id) {
        return Ok(());
    }
    let problems = store.apply_desktop(&changed(store.desktop(id)?));
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join(" "))
    }
}

#[tauri::command(async)]
pub fn get_mouse(mouse: State<'_, Mouse>) -> mouse::View {
    mouse.view()
}

/// `None` stops changing the mouse.
#[tauri::command(async)]
pub fn set_mouse(
    store: State<'_, ProfileStore>,
    mouse: State<'_, Mouse>,
    settings: Option<mouse::Settings>,
) -> Result<(), String> {
    store.set_mouse(settings.clone())?;
    mouse.set(settings);
    Ok(())
}

fn settings(
    app: &AppHandle,
    registry: &AdapterRegistry,
    palette: Vec<String>,
) -> Result<Settings, String> {
    Ok(Settings {
        palette,
        autostart: background::autostart(app)?.enabled,
        led_counts: registry.led_counts(),
    })
}

/// Lets the user choose where to save. Returns the path, or `None` if they
/// cancel.
#[tauri::command(async)]
pub fn export_backup(
    app: AppHandle,
    registry: State<'_, AdapterRegistry>,
    store: State<'_, ProfileStore>,
    palette: Vec<String>,
    file_name: String,
) -> Result<Option<PathBuf>, String> {
    let Some(file) = app
        .dialog()
        .file()
        .add_filter(language::word(&app, BACKUP), &["zip"])
        .set_file_name(file_name)
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    store.export(&path, settings(&app, &registry, palette)?)?;
    Ok(Some(path))
}

/// Lets the user pick a backup and tells what is in it. Changes nothing.
#[tauri::command(async)]
pub fn choose_backup(app: AppHandle) -> Result<Option<Summary>, String> {
    app.dialog()
        .file()
        .add_filter(language::word(&app, BACKUP), &["zip"])
        .blocking_pick_file()
        .map(|file| backup::summary(file.into_path().map_err(|e| e.to_string())?))
        .transpose()
}

#[derive(Serialize)]
pub struct Imported {
    palette: Vec<String>,
    problems: Vec<String>,
    /// A backup of what was replaced.
    previous: PathBuf,
}

/// `palette` is the current one, for the backup of what gets replaced.
#[tauri::command(async)]
pub fn import_backup(
    app: AppHandle,
    registry: State<'_, AdapterRegistry>,
    store: State<'_, ProfileStore>,
    mouse: State<'_, Mouse>,
    fans: State<'_, Fans>,
    path: PathBuf,
    palette: Vec<String>,
) -> Result<Imported, String> {
    let current = settings(&app, &registry, palette)?;
    let had_autostart = current.autostart;
    let restored = store.import(&path, current)?;
    mouse.set(store.mouse());
    let mut problems = registry.restore_led_counts(&restored.led_counts);
    problems.extend(store.set_led_counts(registry.led_counts()).err());
    if let Some(choice) = store.fans().selected
        && fans::helper::is_installed()
    {
        problems.extend(use_fans(&store, &fans, choice).err());
    }
    if restored.autostart != had_autostart
        && let Err(problem) = background::set_autostart(&app, restored.autostart)
    {
        problems.push(format!(
            "Start with Windows could not be changed: {problem}"
        ));
    }
    Ok(Imported {
        palette: restored.palette,
        problems,
        previous: store.previous_backup(),
    })
}

/// Only stored if it could be sent, so that the page shows what is true.
fn use_fans(store: &ProfileStore, fans: &Fans, choice: fans::Choice) -> Result<(), String> {
    fans.apply(&store.fans(), choice)?;
    store.select_fans(Some(choice))
}

#[tauri::command(async)]
pub fn get_fans(store: State<'_, ProfileStore>, fans: State<'_, Fans>) -> FansView {
    fans.view(&store.fans())
}

#[tauri::command(async)]
pub fn select_fans(
    store: State<'_, ProfileStore>,
    fans: State<'_, Fans>,
    choice: fans::Choice,
) -> Result<(), String> {
    use_fans(&store, &fans, choice)
}

/// Returns the ID. A profile that is in use changes the fans at once.
#[tauri::command(async)]
pub fn save_fan_profile(
    store: State<'_, ProfileStore>,
    fans: State<'_, Fans>,
    id: Option<u32>,
    name: String,
    curves: Curves,
) -> Result<u32, String> {
    fans::check(&curves)?;
    let id = store.save_fan_profile(id, &name, curves)?;
    let choice = fans::Choice::Own { id };
    if store.fans().selected == Some(choice) {
        use_fans(&store, &fans, choice)?;
    }
    Ok(id)
}

#[tauri::command(async)]
pub fn delete_fan_profile(store: State<'_, ProfileStore>, id: u32) -> Result<(), String> {
    store.delete_fan_profile(id)
}

#[tauri::command(async)]
pub fn set_profile_fans(
    store: State<'_, ProfileStore>,
    id: u32,
    choice: Option<fans::Choice>,
) -> Result<(), String> {
    store.set_profile_fans(id, choice)
}

/// Shows the administrator prompt of Windows. Without the helper, the fans go
/// back to the curves of the program of the motherboard.
#[tauri::command(async)]
pub fn set_fan_helper(
    store: State<'_, ProfileStore>,
    fans: State<'_, Fans>,
    install: bool,
) -> Result<(), String> {
    if !install
        && store.fans().kept_curves().is_some()
        && let Err(problem) = use_fans(&store, &fans, fans::Choice::Maker)
    {
        // A broken helper has to be removable too.
        log::warn!("fans: {problem}");
    }
    fans::helper::set_installed(install)?;
    if !install {
        fans.forget();
        store.select_fans(None)?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn get_language(store: State<'_, ProfileStore>) -> LanguageView {
    let choice = store.language();
    LanguageView {
        choice,
        language: choice.language(),
    }
}

#[tauri::command(async)]
pub fn set_language(
    app: AppHandle,
    store: State<'_, ProfileStore>,
    choice: LanguageChoice,
) -> Result<(), String> {
    store.set_language(choice)?;
    language::apply(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn get_window_look(store: State<'_, ProfileStore>) -> desktop::WindowLook {
    desktop::window_look(store.glass())
}

/// The window follows within a second.
#[tauri::command(async)]
pub fn set_glass(store: State<'_, ProfileStore>, glass: desktop::Glass) -> Result<(), String> {
    store.set_glass(glass)
}

#[tauri::command(async)]
pub fn get_disks() -> Vec<Disk> {
    system::disks()
}

#[tauri::command(async)]
pub fn get_readings() -> Readings {
    fans::live::want();
    system::readings()
}

#[tauri::command(async)]
pub fn get_system_info() -> SystemInfo {
    system::info()
}

fn show_active_picture(store: &ProfileStore, lcd: &Lcd) -> Result<(), String> {
    let content = store.active_content();
    lcd.show(content.as_ref().ok().cloned().flatten());
    content.map(|_| ())
}

#[tauri::command(async)]
pub fn get_update(updates: State<'_, Updates>) -> UpdateView {
    updates.view()
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<(), String> {
    updates::check(&app).await
}

/// Ends the app if it works.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    updates::install(&app).await
}

/// Answers when the display is back.
#[tauri::command(async)]
pub fn restart_display(lcd: State<'_, Lcd>) -> Result<(), String> {
    lcd.restart()
}

/// Sends the picture again, on a new connection.
#[tauri::command(async)]
pub fn reconnect_display(lcd: State<'_, Lcd>) {
    lcd.reconnect();
}

#[tauri::command(async)]
pub fn get_background_updates(store: State<'_, ProfileStore>) -> bool {
    store.background_updates()
}

/// A version that is already known is downloaded at once.
#[tauri::command(async)]
pub fn set_background_updates(
    app: AppHandle,
    store: State<'_, ProfileStore>,
    enabled: bool,
) -> Result<(), String> {
    store.set_background_updates(enabled)?;
    if enabled {
        updates::prepare(&app, false);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn postpone_update(app: AppHandle) {
    updates::postpone(&app);
}

#[tauri::command(async)]
pub fn close_news(app: AppHandle) {
    updates::forget_news(&app);
}

/// The panel is as high as its content.
#[tauri::command(async)]
pub fn fit_panel(app: AppHandle, height: f64) -> Result<(), String> {
    panel::fit(&app, height).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn hide_panel(app: AppHandle) {
    panel::hide(&app);
}

#[tauri::command(async)]
pub fn show_main_window(app: AppHandle) {
    background::show_window(&app);
}

/// Not async, because the menu belongs to the thread of the window.
#[tauri::command]
pub fn open_window_menu(window: WebviewWindow) -> Result<(), String> {
    title_bar::open_menu(&window).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn quit(app: AppHandle) {
    app.exit(0);
}
