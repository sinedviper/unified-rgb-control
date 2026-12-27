//! Tauri commands: the only entry points the frontend can call.
//! They wait for I/O, so they are marked async to stay off the UI thread.

use std::{
    collections::HashSet,
    thread,
    time::{Duration, Instant},
};

use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::{
    background::{self, Autostart},
    devices::{AdapterRegistry, DeviceSnapshot, Lighting},
    ocypus::Lcd,
    overlay::Layer,
    picture::Crop,
    profiles::{self, CropSource, ProfileStore, ProfilesView},
    rgb::msi_memory,
    system::{self, Readings, SystemInfo},
};

/// After Windows starts, OpenRGB and MSI Center can take a while to get ready.
const START_TIMEOUT: Duration = Duration::from_secs(180);
const START_INTERVAL: Duration = Duration::from_secs(3);

/// Applies the last profile in the background, if the user turned that on. Each
/// device gets its color once, as soon as it is available.
pub fn apply_start_profile(app: AppHandle) {
    thread::spawn(move || {
        let store = app.state::<ProfileStore>();
        let Some((id, entries)) = store.start_profile() else {
            return;
        };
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
pub fn apply_lighting(
    registry: State<'_, AdapterRegistry>,
    integration_id: String,
    device_id: String,
    zone: Option<usize>,
    lighting: Lighting,
) -> Result<(), String> {
    registry.apply(&integration_id, &device_id, zone, lighting)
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
    registry: State<'_, AdapterRegistry>,
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    id: u32,
) -> Result<Vec<String>, String> {
    let entries = store.activate(id)?;
    let mut problems = profiles::apply_entries(&registry, &entries);
    if let Err(problem) = show_active_picture(&store, &lcd) {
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

/// Lets the user pick a file. Returns false if they cancel.
#[tauri::command(async)]
pub fn choose_profile_picture(
    app: AppHandle,
    store: State<'_, ProfileStore>,
    lcd: State<'_, Lcd>,
    id: u32,
) -> Result<bool, String> {
    let Some(file) = app
        .dialog()
        .file()
        .add_filter("Pictures", &["png", "jpg", "jpeg", "webp", "gif", "bmp"])
        .blocking_pick_file()
    else {
        return Ok(false);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    store.set_picture(id, Some(&path))?;
    if store.is_active(id) {
        show_active_picture(&store, &lcd)?;
    }
    Ok(true)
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
pub fn get_readings() -> Readings {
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
