//! Tauri commands: the only entry points the frontend can call.
//! They wait for network I/O, so they are marked async to stay off the UI thread.

use tauri::State;

use crate::devices::{AdapterRegistry, DeviceSnapshot, Lighting};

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
