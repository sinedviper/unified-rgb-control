mod animation;
pub mod gigabyte_board;
pub mod gigabyte_gpu;
pub mod icue_memory;
pub mod logitech_keyboard;
pub mod msi_board;
pub mod msi_memory;
pub mod nuphy;
mod nvapi;
pub mod openrgb;
mod patterns;

use std::{
    thread,
    time::{Duration, SystemTime},
};

use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

const CHECK_CLOCK: Duration = Duration::from_secs(5);
/// The clock jumps further than this when the PC has slept.
const SLEPT: Duration = Duration::from_secs(15);
const ATTEMPTS_AFTER_SLEEP: usize = 5;

/// The model of the motherboard, as Windows knows it.
fn board_name() -> Option<String> {
    let name: String = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"HARDWARE\DESCRIPTION\System\BIOS")
        .and_then(|key| key.get_value("BaseBoardProduct"))
        .ok()?;
    Some(name.trim().into())
}

/// Calls `resend` when the PC has slept, because devices can lose their colors
/// then. It returns whether it worked. Drivers can need a moment.
fn on_wake_up(resend: impl Fn() -> bool + Send + 'static) {
    thread::spawn(move || {
        let mut clock = SystemTime::now();
        loop {
            thread::sleep(CHECK_CLOCK);
            if clock.elapsed().is_ok_and(|time| time > SLEPT) {
                for _ in 0..ATTEMPTS_AFTER_SLEEP {
                    if resend() {
                        break;
                    }
                    thread::sleep(CHECK_CLOCK);
                }
            }
            clock = SystemTime::now();
        }
    });
}
