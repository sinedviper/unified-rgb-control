pub mod background;
pub mod commands;
pub mod desktop;
pub mod devices;
pub mod fans;
pub mod language;
pub mod mouse;
pub mod ocypus;
pub mod overlay;
pub mod panel;
pub mod picture;
pub mod profiles;
pub mod rgb;
pub mod system;
pub mod title_bar;
pub mod updates;
pub mod wallpapers;

use tauri::{Manager, RunEvent};

use devices::AdapterRegistry;
use fans::Fans;
use mouse::Mouse;
use ocypus::{Lcd, OcypusLcdAdapter};
use panel::Panel;
use profiles::ProfileStore;
use rgb::{
    gigabyte_board::GigabyteBoardAdapter,
    gigabyte_gpu::GigabyteGpuAdapter,
    icue_memory::{self, IcueMemoryAdapter},
    logitech_keyboard::LogitechKeyboardAdapter,
    msi_board::MsiBoardAdapter,
    msi_memory::MsiMemoryAdapter,
    nuphy::NuphyAdapter,
    openrgb::OpenRgbAdapter,
};
use updates::Updates;

pub fn run() {
    tauri::Builder::default()
        // Has to be the first plugin. A second start only shows the window.
        .plugin(tauri_plugin_single_instance::init(|app, arguments, _| {
            background::on_second_start(app, &arguments);
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg(background::HIDDEN_ARGUMENT)
                .build(),
        )
        .on_window_event(background::on_window_event)
        .setup(|app| {
            // There was no running app to quit.
            let arguments: Vec<_> = std::env::args().collect();
            if background::has_argument(&arguments, background::QUIT_ARGUMENT) {
                std::process::exit(0);
            }
            let version = app.package_info().version.to_string();
            app.manage(Updates::new(&app.path().app_data_dir()?, &version));
            app.manage(Panel::default());
            let lcd = Lcd::start();
            let store = ProfileStore::load(app.path().app_data_dir()?);
            let handle = app.handle().clone();
            let mouse = Mouse::start(store.mouse(), move || {
                commands::color_late_device(&handle, mouse::INTEGRATION);
            });
            let board = MsiBoardAdapter::start(&store.led_counts().unwrap_or_default());
            app.manage(Fans::start(store.fans().kept_curves()));
            app.manage(store);
            let memory_handle = app.handle().clone();
            let icue_folder = app.path().app_data_dir()?.join("icue");
            app.manage(AdapterRegistry::new(vec![
                Box::new(GigabyteGpuAdapter::start()),
                Box::new(board),
                Box::new(GigabyteBoardAdapter::start()),
                Box::new(LogitechKeyboardAdapter::start()),
                Box::new(mouse.adapter()),
                Box::new(NuphyAdapter::default()),
                Box::new(OpenRgbAdapter::default()),
                // Can take seconds, so the others go first.
                Box::new(MsiMemoryAdapter::default()),
                Box::new(IcueMemoryAdapter::start(icue_folder, move || {
                    commands::color_late_device(&memory_handle, icue_memory::ID);
                })),
                Box::new(OcypusLcdAdapter::new(lcd.clone())),
            ]));
            app.manage(lcd);
            app.manage(commands::ChosenVideo::default());
            app.manage(mouse);
            commands::adopt_led_counts(app.handle().clone());
            commands::apply_start_profile(app.handle().clone());
            commands::keep_wallpaper_volume(app.handle().clone());
            background::set_up(app)?;
            updates::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_device_snapshot,
            commands::get_batteries,
            commands::apply_lighting,
            commands::set_led_count,
            commands::set_memory_access,
            commands::get_profiles,
            commands::apply_profile,
            commands::create_profile,
            commands::update_profile_lighting,
            commands::restore_profile_lighting,
            commands::rename_profile,
            commands::delete_profile,
            commands::set_apply_on_start,
            commands::choose_profile_picture,
            commands::read_chosen_video,
            commands::get_engine_videos,
            commands::choose_engine_video,
            commands::set_profile_video,
            commands::remove_profile_picture,
            commands::get_crop_source,
            commands::set_profile_crop,
            commands::get_profile_layers,
            commands::set_profile_layers,
            commands::get_profile_desktop,
            commands::choose_profile_wallpaper,
            commands::remove_profile_wallpaper,
            commands::use_wallpaper_on_lock_screen,
            commands::has_wallpaper_engine,
            commands::get_engine_wallpapers,
            commands::set_engine_wallpaper,
            commands::set_engine_picture,
            commands::set_engine_volume,
            commands::hide_engine_wallpaper,
            commands::get_saved_wallpapers,
            commands::add_wallpapers,
            commands::delete_wallpaper,
            commands::set_saved_wallpaper,
            commands::search_workshop,
            commands::search_gifs,
            commands::download_profile_picture,
            commands::get_workshop_files,
            commands::open_in_steam,
            commands::search_pictures,
            commands::save_picture,
            commands::set_profile_windows_colors,
            commands::get_smooth_look,
            commands::set_profile_smooth,
            commands::apply_profile_smooth,
            commands::restart_display,
            commands::reconnect_display,
            commands::get_mouse,
            commands::set_mouse,
            commands::get_fans,
            commands::select_fans,
            commands::save_fan_profile,
            commands::delete_fan_profile,
            commands::set_profile_fans,
            commands::set_fan_helper,
            commands::export_backup,
            commands::choose_backup,
            commands::import_backup,
            commands::get_readings,
            commands::get_language,
            commands::set_language,
            commands::get_window_look,
            commands::set_glass,
            commands::get_disks,
            commands::get_system_info,
            commands::get_update,
            commands::check_update,
            commands::install_update,
            commands::get_background_updates,
            commands::set_background_updates,
            commands::postpone_update,
            commands::close_news,
            commands::fit_panel,
            commands::hide_panel,
            commands::show_main_window,
            commands::open_window_menu,
            commands::quit,
            commands::get_autostart,
            commands::set_autostart,
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                background::shut_down(app);
            }
        });
}
