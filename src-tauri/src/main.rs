// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if !unified_rgb_control_lib::fans::helper::run_from_arguments() {
        unified_rgb_control_lib::run();
    }
}
