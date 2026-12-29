//! Temperature and fan speeds as measured by the program of the motherboard.
//!
//! The service of MSI Center writes them to shared memory that only administrators can read,
//! once a second, but only between `DC_Launch` and `DC_Close`, which its window
//! sends too. So this runs in the helper and starts it when the app asks.

use std::{
    ffi::OsStr,
    slice,
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use sysinfo::{ProcessesToUpdate, System};
use windows::{
    Win32::{
        Foundation::CloseHandle,
        System::Memory::{
            FILE_MAP_READ, MEMORY_BASIC_INFORMATION, MapViewOfFile, OpenFileMappingW,
            UnmapViewOfFile, VirtualQuery,
        },
    },
    core::w,
};

use super::{board::MSI_B850M, msi};

const MAX_BYTES: usize = 1024 * 1024;
/// The values are written every second.
const MAX_AGE: Duration = Duration::from_secs(5);
/// Commands renew the time of the values too, but not the values.
const FIRST_VALUES: Duration = Duration::from_millis(500);
/// How long nobody has to ask before the measuring ends.
const UNUSED: Duration = Duration::from_secs(15);
const CHECK: Duration = Duration::from_secs(5);
/// The window of MSI Center.
const WINDOW: &str = "DCv2.exe";
/// The number MSI Center has for the sensor of the processor.
const PROCESSOR: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sensors {
    /// Degrees Celsius.
    pub cpu_temperature: Option<u8>,
    /// Turns per minute, for each header of the board.
    pub speeds: Vec<u16>,
}

struct Measuring {
    /// When it was started, as time since 1970.
    since: Duration,
    asked: Instant,
}

static MEASURING: Mutex<Option<Measuring>> = Mutex::new(None);

fn measuring() -> MutexGuard<'static, Option<Measuring>> {
    MEASURING.lock().unwrap_or_else(|e| e.into_inner())
}

/// `None` until there are new values, which takes about a second.
pub fn read() -> Result<Option<Sensors>, String> {
    let mut measuring = measuring();
    let now = since_1970();
    if let Some(current) = measuring.as_mut() {
        current.asked = Instant::now();
        let (time, sensors) = parse(&shared_text()?)?;
        if time > current.since + FIRST_VALUES && now.saturating_sub(time) < MAX_AGE {
            return Ok(Some(sensors));
        }
        if now.saturating_sub(current.since) < MAX_AGE {
            return Ok(None);
        }
        // Its window was closed, or the service has started again.
    }
    msi::start_sensors()?;
    *measuring = Some(Measuring {
        since: since_1970(),
        asked: Instant::now(),
    });
    Ok(None)
}

/// Ends the measuring when nobody needs it anymore.
pub fn watch() {
    loop {
        thread::sleep(CHECK);
        let mut measuring = measuring();
        if measuring
            .as_ref()
            .is_some_and(|current| current.asked.elapsed() > UNUSED)
            && !is_window_open()
        {
            *measuring = None;
            let _ = msi::stop_sensors();
        }
    }
}

pub fn stop() {
    if measuring().take().is_some() && !is_window_open() {
        let _ = msi::stop_sensors();
    }
}

/// It shows the values too, and ends the measuring itself.
fn is_window_open() -> bool {
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    system
        .processes_by_exact_name(OsStr::new(WINDOW))
        .next()
        .is_some()
}

fn since_1970() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

fn shared_text() -> Result<String, String> {
    let failed = |error| format!("The sensors of MSI Center could not be read: {error}");
    // SAFETY: the view is only read, within its size, before it is closed.
    unsafe {
        let mapping =
            OpenFileMappingW(FILE_MAP_READ.0, false, w!(r"Global\SharedMemory_CC_Engine"))
                .map_err(failed)?;
        let view = MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, 0);
        let error = windows::core::Error::from_thread();
        let _ = CloseHandle(mapping);
        if view.Value.is_null() {
            return Err(failed(error));
        }
        let mut region = MEMORY_BASIC_INFORMATION::default();
        VirtualQuery(
            Some(view.Value),
            &mut region,
            size_of::<MEMORY_BASIC_INFORMATION>(),
        );
        let units = region.RegionSize.min(MAX_BYTES) / 2;
        let units = slice::from_raw_parts(view.Value.cast::<u16>(), units).to_vec();
        let _ = UnmapViewOfFile(view);
        let end = units.iter().position(|unit| *unit == 0);
        Ok(String::from_utf16_lossy(
            &units[..end.unwrap_or(units.len())],
        ))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Values {
    #[serde(rename = "CurFanID")]
    fan_ids: Vec<u32>,
    #[serde(rename = "CurFanSpeed")]
    fan_speeds: Vec<f32>,
    #[serde(rename = "CurTempID")]
    temperature_ids: Vec<u32>,
    #[serde(rename = "TemperatureValue")]
    temperatures: Vec<f32>,
    /// Milliseconds since 1970.
    current_tick: u64,
}

fn parse(json: &str) -> Result<(Duration, Sensors), String> {
    let values: Values =
        serde_json::from_str(json).map_err(|e| format!("Unknown sensors of MSI Center: {e}"))?;
    let speed = |id: u8| {
        let index = values.fan_ids.iter().position(|i| *i == u32::from(id))?;
        values.fan_speeds.get(index).copied()
    };
    let cpu_temperature = values
        .temperature_ids
        .iter()
        .position(|id| *id == PROCESSOR)
        .and_then(|index| values.temperatures.get(index).copied())
        .filter(|value| (1.0..=150.0).contains(value));
    let sensors = Sensors {
        cpu_temperature: cpu_temperature.map(|value| value.round() as u8),
        speeds: MSI_B850M
            .headers
            .iter()
            .map(|header| speed(header.id).unwrap_or(0.0).round() as u16)
            .collect(),
    };
    Ok((Duration::from_millis(values.current_tick), sensors))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_values_by_their_number() {
        let json = r#"{"Other":[{}],"CurFanID":[1,2,5,4,6,0],
            "CurFanSpeed":[0,3108.4,700,857.0,854,0],"CurTempID":[3,1,4,0],
            "TemperatureValue":[34,50.6,40,0],"CurrentTick":1798359861000}"#;
        let (time, sensors) = parse(json).unwrap();
        assert_eq!(time.as_secs(), 1_798_359_861);
        assert_eq!(sensors.cpu_temperature, Some(51));
        assert_eq!(sensors.speeds, [0, 3108, 857, 700, 854]);
        assert!(parse("{}").is_err());
        assert!(parse(&json[..80]).is_err());
    }
}
