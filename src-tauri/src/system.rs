//! Load and temperature of the PC, as far as Windows and the NVIDIA driver tell
//! them without administrator rights. The temperature of the CPU and the fan
//! speeds come from the program of the motherboard, see `fans::live`.

mod disks;
mod smbios;

use std::{
    sync::{Mutex, MutexGuard, OnceLock},
    time::{Duration, Instant},
};

use nvml_wrapper::{Nvml, enum_wrappers::device::TemperatureSensor};
use serde::Serialize;
use sysinfo::{MINIMUM_CPU_UPDATE_INTERVAL, System};
use windows::Win32::{Foundation::FILETIME, System::Threading::GetSystemTimes};

use crate::fans::{
    board::{FanSensor, board},
    live,
};
pub use disks::Disk;
use smbios::Hardware;

const MAX_AGE: Duration = Duration::from_secs(1);
/// Disks change slowly.
const MAX_DISK_AGE: Duration = Duration::from_secs(10);

/// Percent, degrees Celsius and turns per minute. `None` if it cannot be read on this PC.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Readings {
    pub cpu_load: Option<u8>,
    /// This and the fans only while `fans::live::want` is called.
    pub cpu_temperature: Option<u8>,
    pub memory_load: Option<u8>,
    pub gpu_load: Option<u8>,
    pub gpu_temperature: Option<u8>,
    pub gpu_memory_load: Option<u8>,
    /// Of the disk Windows is on.
    pub disk_load: Option<u8>,
    pub disk_temperature: Option<u8>,
    pub cpu_fan: Option<u16>,
    pub pump: Option<u16>,
    pub sys_fan_1: Option<u16>,
    pub sys_fan_2: Option<u16>,
    pub sys_fan_3: Option<u16>,
}

/// What the readings belong to. `None` if it cannot be read on this PC.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    os: Option<String>,
    cpu: Option<String>,
    memory_bytes: u64,
    gpu: Option<String>,
    gpu_memory_bytes: Option<u64>,
    #[serde(flatten)]
    hardware: Hardware,
}

struct Monitor {
    system: System,
    nvml: Option<Nvml>,
    readings: Readings,
    disks: Vec<Disk>,
    disks_read_at: Instant,
    /// The CPU load is an average since the previous reading.
    read_at: Instant,
    cpu_times: Option<CpuTimes>,
}

/// How long all cores together were idle and running since the start. Unlike the
/// performance counters of Windows, which can be broken, this always works.
#[derive(Debug, Clone, Copy)]
struct CpuTimes {
    idle: u64,
    total: u64,
}

impl CpuTimes {
    fn read() -> Option<Self> {
        let [mut idle, mut kernel, mut user] = [FILETIME::default(); 3];
        // SAFETY: the pointers are valid for the call.
        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
        let number =
            |time: FILETIME| u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime);
        Some(Self {
            idle: number(idle),
            // The time of the kernel contains the idle time.
            total: number(kernel) + number(user),
        })
    }

    fn load_since(self, before: Self) -> Option<u8> {
        let total = self.total.saturating_sub(before.total);
        let idle = self.idle.saturating_sub(before.idle);
        percent(total.saturating_sub(idle), total)
    }
}

impl Monitor {
    fn new() -> Self {
        let mut system = System::new();
        // For the name of the CPU.
        system.refresh_cpu_usage();
        let cpu_times = CpuTimes::read();
        let nvml = Nvml::init()
            .inspect_err(|error| log::info!("no NVIDIA readings: {error}"))
            .ok();
        std::thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
        let mut monitor = Self {
            system,
            nvml,
            readings: Readings::default(),
            disks: disks::read(),
            disks_read_at: Instant::now(),
            read_at: Instant::now(),
            cpu_times,
        };
        monitor.refresh();
        monitor
    }

    fn refresh(&mut self) {
        let cpu_times = CpuTimes::read();
        let cpu_load = cpu_times
            .zip(self.cpu_times)
            .and_then(|(now, before)| now.load_since(before));
        self.cpu_times = cpu_times;
        self.system.refresh_memory();
        if self.disks_read_at.elapsed() >= MAX_DISK_AGE {
            self.disks = disks::read();
            self.disks_read_at = Instant::now();
        }
        let disk = self.disks.first();
        self.readings = Readings {
            cpu_load,
            memory_load: percent(self.system.used_memory(), self.system.total_memory()),
            disk_load: disk.and_then(|disk| {
                let (used, total) = disk.usage();
                percent(used, total)
            }),
            disk_temperature: disk.and_then(|disk| disk.temperature),
            ..Readings::default()
        };
        // With several cards, only the first one is read.
        if let Some(gpu) = self.nvml.as_ref().and_then(|n| n.device_by_index(0).ok()) {
            let small = |value: u32| u8::try_from(value).ok();
            self.readings.gpu_load = gpu.utilization_rates().ok().and_then(|u| small(u.gpu));
            self.readings.gpu_temperature =
                gpu.temperature(TemperatureSensor::Gpu).ok().and_then(small);
            self.readings.gpu_memory_load = gpu
                .memory_info()
                .ok()
                .and_then(|memory| percent(memory.used, memory.total));
        }
        if let Some(sensors) = live::sensors() {
            let readings = &mut self.readings;
            readings.cpu_temperature = sensors.cpu_temperature;
            let headers = board().map_or(&[][..], |board| board.headers);
            for (header, speed) in headers.iter().zip(sensors.speeds) {
                let reading = match header.sensor {
                    FanSensor::CpuFan => &mut readings.cpu_fan,
                    FanSensor::Pump => &mut readings.pump,
                    FanSensor::SysFan1 => &mut readings.sys_fan_1,
                    FanSensor::SysFan2 => &mut readings.sys_fan_2,
                    FanSensor::SysFan3 => &mut readings.sys_fan_3,
                };
                *reading = Some(speed);
            }
        }
        self.read_at = Instant::now();
    }
}

fn percent(part: u64, whole: u64) -> Option<u8> {
    (whole > 0).then(|| (part as f64 / whole as f64 * 100.0).round().min(100.0) as u8)
}

fn monitor() -> MutexGuard<'static, Monitor> {
    static MONITOR: OnceLock<Mutex<Monitor>> = OnceLock::new();
    MONITOR
        .get_or_init(|| Mutex::new(Monitor::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

pub fn info() -> SystemInfo {
    let monitor = monitor();
    let gpu = monitor
        .nvml
        .as_ref()
        .and_then(|nvml| nvml.device_by_index(0).ok());
    let cpu = monitor.system.cpus().first().map(|cpu| cpu.brand().trim());
    SystemInfo {
        os: System::long_os_version(),
        cpu: cpu.filter(|name| !name.is_empty()).map(Into::into),
        memory_bytes: monitor.system.total_memory(),
        gpu: gpu.as_ref().and_then(|gpu| gpu.name().ok()),
        gpu_memory_bytes: gpu.and_then(|gpu| gpu.memory_info().ok()).map(|m| m.total),
        hardware: smbios::read(),
    }
}

fn fresh_monitor() -> MutexGuard<'static, Monitor> {
    let mut monitor = monitor();
    if monitor.read_at.elapsed() >= MAX_AGE {
        monitor.refresh();
    }
    monitor
}

/// At most a second old.
pub fn readings() -> Readings {
    fresh_monitor().readings
}

/// At most ten seconds old. The disk of Windows comes first.
pub fn disks() -> Vec<Disk> {
    fresh_monitor().disks.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_this_pc() {
        let readings = readings();
        println!("{readings:?} {:?}", info());
        assert!(info().cpu.is_some() && info().memory_bytes > 0);
        assert!(readings.cpu_load.is_some_and(|load| load <= 100));
        assert!(readings.memory_load.is_some_and(|load| load > 0));
    }

    #[test]
    fn cpu_load_is_the_time_without_idling() {
        let before = CpuTimes {
            idle: 100,
            total: 1000,
        };
        let now = CpuTimes {
            idle: 175,
            total: 1100,
        };
        assert_eq!(now.load_since(before), Some(25));
        assert_eq!(now.load_since(now), None);
    }

    #[test]
    fn percent_of_nothing_is_unknown() {
        assert_eq!(percent(1, 0), None);
        assert_eq!(percent(1, 3), Some(33));
    }
}
