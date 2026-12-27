pub mod commands;
pub mod devices;
pub mod ocypus;
pub mod picture;
pub mod profiles;
pub mod rgb;

use tauri::Manager;

use devices::AdapterRegistry;
use ocypus::{Lcd, OcypusLcdAdapter};
use profiles::ProfileStore;
use rgb::{msi_memory::MsiMemoryAdapter, nuphy::NuphyAdapter, openrgb::OpenRgbAdapter};

pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let lcd = Lcd::start();
            app.manage(AdapterRegistry::new(vec![
                Box::new(OpenRgbAdapter::default()),
                Box::new(MsiMemoryAdapter::default()),
                Box::new(NuphyAdapter::default()),
                Box::new(OcypusLcdAdapter::new(lcd.clone())),
            ]));
            app.manage(lcd);
            app.manage(ProfileStore::load(app.path().app_data_dir()?));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_device_snapshot,
            commands::apply_lighting,
            commands::set_memory_access,
            commands::get_profiles,
            commands::apply_profile,
            commands::create_profile,
            commands::update_profile_lighting,
            commands::rename_profile,
            commands::delete_profile,
            commands::set_apply_on_start,
            commands::choose_profile_picture,
            commands::remove_profile_picture,
            commands::get_crop_source,
            commands::set_profile_crop,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
