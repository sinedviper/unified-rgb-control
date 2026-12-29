//! The motherboards whose fans can be controlled, and through which program.

use std::sync::OnceLock;

use serde::Serialize;
use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

use super::gigabyte;

/// The slowest a pump may run, in percent.
const PUMP_SPEED: u8 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maker {
    Msi,
    Gigabyte,
}

/// Where the speed of a fan is shown, see `system::Readings`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FanSensor {
    CpuFan,
    Pump,
    SysFan1,
    SysFan2,
    SysFan3,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Header {
    pub name: &'static str,
    /// The number the program of the maker has for it.
    pub id: u8,
    pub min_speed: u8,
    pub sensor: FanSensor,
}

impl Header {
    /// Whether a pump is or may be connected.
    pub fn is_pump(&self) -> bool {
        self.min_speed >= PUMP_SPEED
    }

    /// Cools the processor, so it has to reach full speed in time.
    pub fn is_critical(&self) -> bool {
        matches!(self.sensor, FanSensor::CpuFan | FanSensor::Pump)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Board {
    /// As Windows knows it.
    name: &'static str,
    pub maker: Maker,
    /// Which has to be installed.
    pub program: &'static str,
    pub headers: &'static [Header],
}

const fn header(name: &'static str, id: u8, min_speed: u8, sensor: FanSensor) -> Header {
    Header {
        name,
        id,
        min_speed,
        sensor,
    }
}

pub static MSI_B850M: Board = Board {
    name: "PRO B850M-A WIFI PZ (MS-7E78)",
    maker: Maker::Msi,
    program: "MSI Center",
    headers: &[
        header("CPU Fan 1", 1, 20, FanSensor::CpuFan),
        header("PUMP SYS Fan 1", 2, PUMP_SPEED, FanSensor::Pump),
        header("SYS Fan 1", 4, 20, FanSensor::SysFan1),
        header("SYS Fan 2", 5, 20, FanSensor::SysFan2),
        header("SYS Fan 3", 6, 20, FanSensor::SysFan3),
    ],
};

/// The slowest speed is that of Gigabyte's own silent curves. The board has no
/// header for a pump, so with water cooling it may be at that of the processor.
pub static GIGABYTE_B550M: Board = Board {
    name: "B550M AORUS ELITE AX",
    maker: Maker::Gigabyte,
    program: "Gigabyte Control Center",
    headers: &[
        header("CPU Fan", 0, PUMP_SPEED, FanSensor::CpuFan),
        header("SYS Fan 1", 1, 25, FanSensor::SysFan1),
        header("SYS Fan 2", 2, 25, FanSensor::SysFan2),
    ],
};

/// That of this PC, if its fans can be controlled.
pub fn board() -> Option<&'static Board> {
    static BOARD: OnceLock<Option<&'static Board>> = OnceLock::new();
    *BOARD.get_or_init(|| {
        let name: String = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"HARDWARE\DESCRIPTION\System\BIOS")
            .and_then(|key| key.get_value("BaseBoardProduct"))
            .ok()?;
        [&MSI_B850M, &GIGABYTE_B550M]
            .into_iter()
            .find(|board| board.name == name.trim())
            .filter(|board| board.maker != Maker::Gigabyte || gigabyte::is_installed())
    })
}
