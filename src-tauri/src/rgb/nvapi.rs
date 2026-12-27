//! The I2C bus of an NVIDIA card, through the `nvapi64.dll` of its driver.
//!
//! The I2C functions are not in NVIDIA's public documentation. Their numbers and
//! the structure are known from `NVFC/nvapi.h` of OpenRGB.

use std::{
    ffi::c_void,
    mem::{size_of, transmute},
    ptr,
};

use windows::{
    Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
    core::{s, w},
};

const INITIALIZE: u32 = 0x0150_e828;
const ENUM_PHYSICAL_GPUS: u32 = 0xe5ac_921f;
const GET_PCI_IDENTIFIERS: u32 = 0x2ddf_b66e;
const I2C_WRITE_EX: u32 = 0x283a_c65a;
const I2C_READ_EX: u32 = 0x4d7b_0709;
const MAX_GPUS: usize = 64;
/// Where light controllers are connected. Displays use other ports.
const LIGHT_PORT: u8 = 1;
/// Tells the driver to use `speed_khz`, where 0 stands for the default.
const SPEED_DEPRECATED: u32 = 0xffff;

type Handle = *mut c_void;
type Initialize = unsafe extern "C" fn() -> i32;
type EnumPhysicalGpus = unsafe extern "C" fn(*mut Handle, *mut i32) -> i32;
type GetPciIdentifiers =
    unsafe extern "C" fn(Handle, *mut u32, *mut u32, *mut u32, *mut u32) -> i32;
type I2cTransfer = unsafe extern "C" fn(Handle, *mut I2cInfo, *mut u32) -> i32;

#[repr(C)]
struct I2cInfo {
    version: u32,
    display_mask: u32,
    is_ddc_port: u8,
    address: u8,
    register: *mut u8,
    register_size: u32,
    data: *mut u8,
    size: u32,
    speed: u32,
    speed_khz: u32,
    port: u8,
    is_port_set: u32,
}

pub struct Gpu {
    handle: Handle,
    write: I2cTransfer,
    read: I2cTransfer,
}

// The driver accepts its handles on every thread.
unsafe impl Send for Gpu {}

impl Gpu {
    /// Finds the card with these PCI numbers: device and vendor, then subsystem
    /// and its vendor. `None` if there is no such card.
    pub fn find(device: u32, subsystem: u32) -> Result<Option<Self>, String> {
        // SAFETY: the types match the functions that the numbers stand for, and
        // all pointers are valid during the calls. The library is never unloaded.
        unsafe {
            let Ok(library) = LoadLibraryExW(w!("nvapi64.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
            else {
                return Ok(None); // No NVIDIA driver.
            };
            let query = GetProcAddress(library, s!("nvapi_QueryInterface"))
                .ok_or("The NVIDIA driver is not supported")?;
            let query: unsafe extern "C" fn(u32) -> *const c_void = transmute(query);
            let function = |number: u32| {
                let address = query(number);
                if address.is_null() {
                    Err(format!("The NVIDIA driver has no function {number:#010x}"))
                } else {
                    Ok(address)
                }
            };
            let initialize: Initialize = transmute(function(INITIALIZE)?);
            let enumerate: EnumPhysicalGpus = transmute(function(ENUM_PHYSICAL_GPUS)?);
            let identify: GetPciIdentifiers = transmute(function(GET_PCI_IDENTIFIERS)?);
            let write: I2cTransfer = transmute(function(I2C_WRITE_EX)?);
            let read: I2cTransfer = transmute(function(I2C_READ_EX)?);

            check(initialize())?;
            let mut handles = [ptr::null_mut(); MAX_GPUS];
            let mut count = 0;
            check(enumerate(handles.as_mut_ptr(), &mut count))?;
            for handle in handles.into_iter().take(count.max(0) as usize) {
                let (mut found, mut found_subsystem, mut revision, mut extended) = (0, 0, 0, 0);
                check(identify(
                    handle,
                    &mut found,
                    &mut found_subsystem,
                    &mut revision,
                    &mut extended,
                ))?;
                if (found, found_subsystem) == (device, subsystem) {
                    return Ok(Some(Self {
                        handle,
                        write,
                        read,
                    }));
                }
            }
            Ok(None)
        }
    }

    pub fn write(&self, address: u8, data: &[u8]) -> Result<(), String> {
        // The driver only reads the data, but takes a pointer that could write.
        self.transfer(self.write, address, &mut data.to_vec())
    }

    pub fn read(&self, address: u8, data: &mut [u8]) -> Result<(), String> {
        self.transfer(self.read, address, data)
    }

    fn transfer(&self, function: I2cTransfer, address: u8, data: &mut [u8]) -> Result<(), String> {
        let mut info = I2cInfo {
            version: 3 << 16 | size_of::<I2cInfo>() as u32,
            display_mask: 0,
            is_ddc_port: 0,
            address: address << 1,
            register: ptr::null_mut(),
            register_size: 0,
            data: data.as_mut_ptr(),
            size: data.len() as u32,
            speed: SPEED_DEPRECATED,
            speed_khz: 0,
            port: LIGHT_PORT,
            is_port_set: 1,
        };
        let mut unknown = 0;
        // SAFETY: `info` and the data it points to outlive the call.
        check(unsafe { function(self.handle, &mut info, &mut unknown) })
    }
}

fn check(status: i32) -> Result<(), String> {
    match status {
        0 => Ok(()),
        status => Err(format!("The NVIDIA driver reports error {status}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_structure_has_the_size_the_driver_expects() {
        assert_eq!(size_of::<I2cInfo>(), 64);
    }
}
