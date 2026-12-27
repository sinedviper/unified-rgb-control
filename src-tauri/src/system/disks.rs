//! Drives of this PC with their name, space and temperature. Only asks for
//! things Windows tells every user, so no administrator rights are needed.

use std::{env, ffi::c_void};

use serde::Serialize;
use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE},
        Storage::FileSystem::{
            CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
            GetDiskFreeSpaceExW, OPEN_EXISTING,
        },
        System::{
            IO::DeviceIoControl,
            Ioctl::{
                IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_STORAGE_GET_DEVICE_NUMBER,
                IOCTL_STORAGE_QUERY_PROPERTY, STORAGE_PROPERTY_ID,
                StorageAdapterTemperatureProperty, StorageDeviceProperty,
                StorageDeviceProtocolSpecificProperty, StorageDeviceSeekPenaltyProperty,
                StorageDeviceTemperatureProperty,
            },
        },
    },
    core::HSTRING,
};

const MAX_DISKS: u32 = 32;
/// The device type of hard disks and SSDs.
const FILE_DEVICE_DISK: u32 = 7;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    pub name: String,
    pub is_ssd: bool,
    pub bytes: u64,
    /// Degrees Celsius.
    pub temperature: Option<u8>,
    /// Those with a drive letter.
    pub volumes: Vec<Volume>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    pub letter: char,
    pub bytes: u64,
    pub used_bytes: u64,
}

impl Disk {
    /// Bytes that are used, and that all volumes have.
    pub fn usage(&self) -> (u64, u64) {
        self.volumes.iter().fold((0, 0), |(used, total), volume| {
            (used + volume.used_bytes, total + volume.bytes)
        })
    }
}

/// The disk of Windows comes first.
pub fn read() -> Vec<Disk> {
    let mut volumes: Vec<_> = ('A'..='Z').filter_map(volume).collect();
    let mut disks: Vec<_> = (0..MAX_DISKS)
        .filter_map(|number| {
            let mut disk = disk(number)?;
            let (own, others) = volumes.drain(..).partition(|(disk, _)| *disk == number);
            volumes = others;
            let own: Vec<(u32, Volume)> = own;
            disk.volumes = own.into_iter().map(|(_, volume)| volume).collect();
            Some(disk)
        })
        .collect();
    let windows = env::var("SystemDrive").ok().and_then(|d| d.chars().next());
    disks.sort_by_key(|disk| !disk.volumes.iter().any(|v| Some(v.letter) == windows));
    disks
}

struct Device(HANDLE);

impl Device {
    fn open(path: &str) -> Option<Self> {
        // SAFETY: the path outlives the call. Without any access rights only
        // questions about the device are possible.
        unsafe {
            CreateFileW(
                &HSTRING::from(path),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        }
        .ok()
        .map(Self)
    }

    fn ask(&self, code: u32, question: &[u8]) -> Option<Answer> {
        let mut answer = vec![0u8; 1024];
        let mut length = 0;
        let has_question = !question.is_empty();
        // SAFETY: the sizes are those of the buffers, which outlive the call.
        unsafe {
            DeviceIoControl(
                self.0,
                code,
                has_question.then_some(question.as_ptr().cast::<c_void>()),
                question.len() as u32,
                Some(answer.as_mut_ptr().cast()),
                answer.len() as u32,
                Some(&mut length),
                None,
            )
        }
        .ok()?;
        answer.truncate(length as usize);
        Some(Answer(answer))
    }

    fn property(&self, id: STORAGE_PROPERTY_ID) -> Option<Answer> {
        // The property, the standard query, and an unused byte with padding.
        let question = [id.0, 0, 0].map(i32::to_le_bytes).concat();
        self.ask(IOCTL_STORAGE_QUERY_PROPERTY, &question)
    }

    /// From the health log every NVMe drive has. Not all of them answer the
    /// general question for the temperature.
    fn nvme_temperature(&self) -> Option<u8> {
        const PROTOCOL_NVME: i32 = 3;
        const LOG_PAGE: i32 = 2;
        const HEALTH: i32 = 2;
        const LOG_SIZE: i32 = 512;
        /// Of `STORAGE_PROTOCOL_SPECIFIC_DATA`, which the log follows.
        const HEADER_SIZE: i32 = 40;
        let id = StorageDeviceProtocolSpecificProperty.0;
        let question = [
            [id, 0, PROTOCOL_NVME, LOG_PAGE, HEALTH, 0].as_slice(),
            &[HEADER_SIZE, LOG_SIZE, 0, 0, 0, 0],
        ]
        .concat();
        let mut bytes: Vec<u8> = question.into_iter().flat_map(i32::to_le_bytes).collect();
        bytes.resize(bytes.len() + LOG_SIZE as usize, 0);
        self.ask(IOCTL_STORAGE_QUERY_PROPERTY, &bytes)?
            .nvme_temperature()
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        // SAFETY: the handle is open and not used afterwards.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Numbers and texts at fixed places, as `winioctl.h` lays them out.
struct Answer(Vec<u8>);

impl Answer {
    fn number<const SIZE: usize>(&self, offset: usize) -> Option<[u8; SIZE]> {
        self.0.get(offset..offset + SIZE)?.try_into().ok()
    }

    fn u32(&self, offset: usize) -> Option<u32> {
        self.number(offset).map(u32::from_le_bytes)
    }

    /// `offset` is where the place of the text is stored.
    fn text(&self, offset: usize) -> Option<String> {
        let start = self.u32(offset).filter(|start| *start > 0)? as usize;
        let bytes = self.0.get(start..)?.split(|byte| *byte == 0).next()?;
        let text = String::from_utf8_lossy(bytes).trim().to_owned();
        (!text.is_empty()).then_some(text)
    }

    /// The log starts after two headers. Its temperature is in Kelvin.
    fn nvme_temperature(&self) -> Option<u8> {
        let kelvin = self.number(8 + 40 + 1).map(u16::from_le_bytes)?;
        likely(i32::from(kelvin) - 273)
    }

    /// Of `STORAGE_TEMPERATURE_DATA_DESCRIPTOR`, the first sensor.
    fn temperature(&self) -> Option<u8> {
        let count = self.number(12).map(u16::from_le_bytes)?;
        let value = self.number(26).map(i16::from_le_bytes)?;
        likely(value.into()).filter(|_| count > 0)
    }
}

/// Some drives report 0 if they have no sensor.
fn likely(celsius: i32) -> Option<u8> {
    u8::try_from(celsius)
        .ok()
        .filter(|value| (1..=125).contains(value))
}

fn disk(number: u32) -> Option<Disk> {
    let device = Device::open(&format!(r"\\.\PhysicalDrive{number}"))?;
    let descriptor = device.property(StorageDeviceProperty)?;
    let is_removable = descriptor.0.get(10).is_none_or(|flag| *flag != 0);
    if is_removable {
        return None;
    }
    let name = match (descriptor.text(12), descriptor.text(16)) {
        (Some(vendor), Some(product)) => format!("{vendor} {product}"),
        (vendor, product) => product.or(vendor)?,
    };
    let geometry = device.ask(IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &[])?;
    let seeks = device.property(StorageDeviceSeekPenaltyProperty);
    let temperature = |id| device.property(id)?.temperature();
    Some(Disk {
        name,
        is_ssd: seeks.is_some_and(|answer| answer.0.get(8) == Some(&0)),
        bytes: geometry.number(24).map(u64::from_le_bytes)?,
        temperature: device
            .nvme_temperature()
            .or_else(|| temperature(StorageDeviceTemperatureProperty))
            .or_else(|| temperature(StorageAdapterTemperatureProperty)),
        volumes: vec![],
    })
}

/// With the number of its disk.
fn volume(letter: char) -> Option<(u32, Volume)> {
    let device = Device::open(&format!(r"\\.\{letter}:"))?;
    let number = device.ask(IOCTL_STORAGE_GET_DEVICE_NUMBER, &[])?;
    if number.u32(0)? != FILE_DEVICE_DISK {
        return None;
    }
    let (mut bytes, mut free) = (0, 0);
    let root = HSTRING::from(format!(r"{letter}:\"));
    // SAFETY: all pointers are valid during the call.
    unsafe { GetDiskFreeSpaceExW(&root, None, Some(&mut bytes), Some(&mut free)) }.ok()?;
    let volume = Volume {
        letter,
        bytes,
        used_bytes: bytes.saturating_sub(free),
    };
    Some((number.u32(4)?, volume))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_disk_of_windows() {
        let disks = read();
        println!("{disks:#?}");
        let (used, total) = disks[0].usage();
        assert!(!disks[0].name.is_empty() && used > 0 && used <= total);
        assert!(total <= disks[0].bytes);
    }

    #[test]
    fn unlikely_temperatures_are_unknown() {
        let answer = |count: u8, value: i16| {
            let mut data = vec![0; 40];
            data[12] = count;
            data[26..28].copy_from_slice(&value.to_le_bytes());
            Answer(data).temperature()
        };
        assert_eq!(answer(1, 45), Some(45));
        for (count, value) in [(0, 45), (1, 0), (1, i16::MIN), (1, 300)] {
            assert_eq!(answer(count, value), None);
        }
        assert_eq!(Answer(vec![]).temperature(), None);
        let mut log = vec![0; 560];
        assert_eq!(Answer(log.clone()).nvme_temperature(), None);
        log[49..51].copy_from_slice(&[0x36, 0x01]);
        assert_eq!(Answer(log).nvme_temperature(), Some(37));
    }
}
