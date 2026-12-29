//! Tells the display that the PC goes to sleep, because sleep can cut a frame off.

use std::ffi::c_void;

use windows::Win32::{
    Foundation::HANDLE,
    System::Power::{DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, PowerRegisterSuspendResumeNotification},
    UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC, PBT_APMSUSPEND},
};

use super::Lcd;

/// Windows waits for this function, but only for about two seconds.
unsafe extern "system" fn on_power(context: *const c_void, event: u32, _: *const c_void) -> u32 {
    // SAFETY: `watch` passes a pointer that stays valid.
    let lcd = unsafe { &*context.cast::<Lcd>() };
    match event {
        PBT_APMSUSPEND => lcd.pause(),
        PBT_APMRESUMEAUTOMATIC => lcd.resume(),
        _ => {}
    }
    0
}

/// Watches until the app ends.
pub fn watch(lcd: Lcd) {
    let context: &'static Lcd = Box::leak(Box::new(lcd));
    // Windows may read it later too, so it is never freed.
    let parameters = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
        Callback: Some(on_power),
        Context: std::ptr::from_ref(context).cast_mut().cast(),
    }));
    let mut registration = std::ptr::null_mut();
    // SAFETY: Both pointers are valid for the rest of the program.
    let result = unsafe {
        PowerRegisterSuspendResumeNotification(
            DEVICE_NOTIFY_CALLBACK,
            HANDLE(std::ptr::from_mut(parameters).cast()),
            &mut registration,
        )
    };
    if result.is_err() {
        log::warn!("display: sleep is not noticed: {result:?}");
    }
}
