pub mod commands;
pub mod devices;
pub mod ocypus;
pub mod rgb;

use devices::AdapterRegistry;

pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .manage(AdapterRegistry::with_default_adapters())
        .invoke_handler(tauri::generate_handler![
            commands::get_device_snapshot,
            commands::apply_lighting
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
