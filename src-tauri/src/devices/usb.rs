//! Whether a USB device is plugged in. Reads a list that Windows keeps, without
//! opening or asking any device, so it is quick enough to repeat often.

use windows::{
    Win32::Devices::DeviceAndDriverInstallation::{
        CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
        CM_Get_Device_Interface_ListW, CR_SUCCESS,
    },
    core::{GUID, PCWSTR},
};

/// `GUID_DEVINTERFACE_HID`
const HID: GUID = GUID::from_u128(0x4d1e55b2_f16f_11cf_88cb_001111000030);

/// Only for HID devices, such as mice and keyboards.
pub fn is_plugged_in(vendor: u16, product: u16) -> bool {
    contains(&list().unwrap_or_default(), vendor, product)
}

/// The paths of all present HID devices, separated by zeros.
fn list() -> Option<String> {
    let mut size = 0;
    // SAFETY: `size` outlives the call.
    let result = unsafe {
        CM_Get_Device_Interface_List_SizeW(
            &mut size,
            &HID,
            PCWSTR::null(),
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        )
    };
    if result != CR_SUCCESS {
        return None;
    }
    let mut paths = vec![0; size as usize];
    // SAFETY: the length of `paths` is passed along with it.
    let result = unsafe {
        CM_Get_Device_Interface_ListW(
            &HID,
            PCWSTR::null(),
            &mut paths,
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        )
    };
    (result == CR_SUCCESS).then(|| String::from_utf16_lossy(&paths))
}

fn contains(paths: &str, vendor: u16, product: u16) -> bool {
    paths
        .to_ascii_lowercase()
        .contains(&format!("hid#vid_{vendor:04x}&pid_{product:04x}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_device_by_its_numbers() {
        let paths = "\\\\?\\HID#VID_046D&PID_C543&MI_02&Col02#8&1#{4d1e55b2}\0\
                     \\\\?\\HID#VID_19F5&PID_1028&MI_03#8&2#{4d1e55b2}\0\0";
        assert!(contains(paths, 0x19f5, 0x1028));
        assert!(!contains(paths, 0x046d, 0x1028));
    }

    #[test]
    #[ignore = "prints what is plugged in"]
    fn real_devices_are_found_quickly() {
        let start = std::time::Instant::now();
        let mouse = is_plugged_in(0x046d, 0xc09a);
        println!("mouse on cable: {mouse} in {:?}", start.elapsed());
        println!("mouse receiver: {}", is_plugged_in(0x046d, 0xc543));
        println!("keyboard on cable: {}", is_plugged_in(0x19f5, 0x1028));
    }
}
