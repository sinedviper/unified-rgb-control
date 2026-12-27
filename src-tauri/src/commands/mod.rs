//! Tauri commands: the only entry points the frontend can call.
//! They wait for I/O, so they are marked async to stay off the UI thread.

use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::{
    devices::{AdapterRegistry, DeviceSnapshot, Lighting},
    ocypus::Lcd,
    picture::Crop,
    profiles::{self, CropSource, ProfileStore, ProfilesView},
    rgb::msi_memory,
};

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
    store.view(lcd.size())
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
        lcd.set_picture(None);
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
        lcd.set_picture(None);
    }
    Ok(())
}

fn show_active_picture(store: &ProfileStore, lcd: &Lcd) -> Result<(), String> {
    let picture = store.active_picture();
    lcd.set_picture(picture.as_ref().ok().cloned().flatten());
    picture.map(|_| ())
}
