//! HID++ 2.0, the protocol of Logitech devices: numbered features with up to 16
//! functions. Only features the mouse reports are used. Sources:
//! - Logitech's public documents, https://github.com/Logitech/cpg-docs
//! - 0x2202 (DPI): Solaar, https://github.com/pwr-Solaar/Solaar
//! - 0x8071 (lighting): `LogitechHIDPP20Controller.cpp` of OpenRGB
//! - 0x8070 (older lighting): `LogitechProtocolCommon.cpp` of OpenRGB
//! - 0x1001 and 0x1004 (battery): `hid-logitech-hidpp.c` of Linux
//! - 0x8110 (buttons): `IMouseButtonSpy.h` in https://github.com/cvuchener/hidpp
//!
//! DPI and buttons are forgotten when the mouse is switched off, and its
//! profiles are never written. It stores the last lighting effect.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use hidapi::{HidApi, HidDevice};

use super::lights::{Command, Offered};
use crate::devices::{Battery, usb};

const LOGITECH: u16 = 0x046d;
/// The channels for long messages, of a receiver and of a mouse on its cable.
const RECEIVER: (u16, u16) = (0xff00, 2);
const CABLE: (u16, u16) = (0xff43, 0x0302);
/// The mice themselves. Their receivers have other numbers. The last two are
/// both versions of the G903, with the channel that OpenRGB uses.
const ON_CABLE: [(u16, (u16, u16)); 3] = [(0xc09a, CABLE), (0xc086, RECEIVER), (0xc091, RECEIVER)];
/// The first device of a receiver.
const FIRST_DEVICE: u8 = 1;
/// The device at the other end of a cable.
const ITSELF: u8 = 0xff;
const LONG: u8 = 0x11;
const ERROR: u8 = 0xff;
/// Marks our messages. OpenRGB uses another number, events have 0.
const SOFTWARE: u8 = 0x0d;
const ANSWER_TIMEOUT: Duration = Duration::from_millis(1000);
/// The layout of the buttons is only known for this mouse.
pub const MODEL: &str = "PRO 2 LIGHTSPEED";
/// Only its lighting and battery are supported. Its full name depends on the
/// version, "Logitech G903 Wired/Wireless Gaming Mouse" is one of them.
const G903: &str = "G903";
const G903_NAME: &str = "G903 LIGHTSPEED";
/// The G903 has two lights. This only limits the search.
const MAX_ZONES: u8 = 4;
/// If the mouse does not tell when its lights should go off.
const LIGHTS_OFF_AFTER: Duration = Duration::from_secs(60);
/// Millivolts and percent, measured by Solaar.
const CHARGES: [(u16, u16); 13] = [
    (4186, 100),
    (4067, 90),
    (3989, 80),
    (3922, 70),
    (3859, 60),
    (3811, 50),
    (3778, 40),
    (3751, 30),
    (3717, 20),
    (3671, 10),
    (3646, 5),
    (3579, 2),
    (3500, 0),
];

pub const BUTTONS: usize = 8;
const HOST_MODE: u8 = 2;
/// The lighting follows the PC.
const PC_CONTROL: u8 = 3;
/// Which parts of the lighting the PC controls, as OpenRGB does it. At first the
/// mouse keeps showing its own effect, so that nothing flashes. The last two
/// make it report when it is not used any more, and when it is used again.
const CONTROL_STARTING: u8 = 6;
const CONTROL_ACTIVE: u8 = 5;
const CONTROL_IDLE: u8 = 3;
/// Values above this are steps between the values around them.
const STEP: u16 = 0xe000;

/// The mouse knows its charge in percent, not only as a rough level.
const BATTERY_PERCENT: u8 = 2;

type Message = [u8; 16];
/// For each button the number of the button it acts as, or 0 for none.
pub type ButtonMap = [u8; BUTTONS];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The held buttons, one bit each.
    Buttons(u16),
    /// The mouse was switched on or woke up, and has forgotten its settings.
    Reconnected,
    /// Nobody uses the mouse. The lighting may go off.
    Idle,
    /// The mouse is used again after `Idle`.
    Active,
    /// The charge changed, or the cable was plugged in or out.
    Battery(Battery),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dpi {
    pub value: u16,
    /// How high the mouse can be lifted. Kept as it is.
    lift: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BatteryFeature {
    Percent(u8),
    Voltage(u8),
}

pub struct Mouse {
    device: HidDevice,
    pub model: &'static str,
    /// `FIRST_DEVICE` or `ITSELF`.
    address: u8,
    dpi: u8,
    buttons: u8,
    onboard: u8,
    status: Option<u8>,
    /// `None` if the mouse does not tell its charge in percent.
    battery: Option<BatteryFeature>,
    lighting: u8,
    /// It has the older lighting, which goes off without help from the PC.
    lights_itself: bool,
    /// The effects of each light. There is at least one.
    pub zones: Vec<Offered>,
    /// How long after `Event::Idle` its lights should go off.
    pub lights_off_after: Duration,
    /// Smallest value, largest value and step of each range.
    pub ranges: Vec<(u16, u16, u16)>,
    events: VecDeque<Event>,
}

impl Mouse {
    /// `None` if there is no supported mouse, or if it is switched off.
    pub fn find() -> Option<Self> {
        HidApi::disable_device_discovery(); // Only look for this vendor.
        let mut api = HidApi::new().ok()?;
        api.add_devices(LOGITECH, 0).ok()?;
        // On its cable the mouse does not answer through the receiver.
        [ITSELF, FIRST_DEVICE].into_iter().find_map(|address| {
            api.device_list()
                .filter(|d| {
                    let channel = (d.usage_page(), d.usage());
                    let cable = ON_CABLE.iter().find(|(id, _)| *id == d.product_id());
                    d.vendor_id() == LOGITECH
                        && match cable {
                            Some((_, wanted)) => address == ITSELF && channel == *wanted,
                            None => address == FIRST_DEVICE && channel == RECEIVER,
                        }
                })
                .find_map(|info| Self::open(info.open_device(&api).ok()?, address))
        })
    }

    pub fn is_on_cable(&self) -> bool {
        self.address == ITSELF
    }

    fn open(device: HidDevice, address: u8) -> Option<Self> {
        let mut mouse = Self {
            device,
            model: MODEL,
            address,
            dpi: 0,
            buttons: 0,
            onboard: 0,
            status: None,
            battery: None,
            lighting: 0,
            lights_itself: false,
            zones: vec![],
            lights_off_after: Duration::ZERO,
            ranges: vec![],
            events: VecDeque::new(),
        };
        let name = mouse.name()?;
        if name.contains(G903) {
            mouse.model = G903_NAME;
            return mouse.open_lights_only();
        }
        if name != MODEL {
            return None;
        }
        mouse.dpi = mouse.feature(0x2202)?;
        mouse.buttons = mouse.feature(0x8110)?;
        mouse.onboard = mouse.feature(0x8100)?;
        mouse.status = mouse.feature(0x1d4b);
        mouse.battery = mouse.find_battery();
        mouse.lighting = mouse.feature(0x8071)?;
        mouse.zones = vec![mouse.read_effects(0).ok()?];
        mouse.lights_off_after = mouse.read_lights_off_after().ok()?;
        if usize::from(mouse.ask(mouse.buttons, 0, &[]).ok()?[0]) != BUTTONS {
            return None;
        }
        mouse.ranges = mouse.read_ranges().ok()?;
        (!mouse.ranges.is_empty()).then_some(mouse)
    }

    fn open_lights_only(mut self) -> Option<Self> {
        self.status = self.feature(0x1d4b);
        self.battery = self.find_battery();
        self.lighting = match self.feature(0x8071) {
            Some(feature) => feature,
            None => {
                self.lights_itself = true;
                self.feature(0x8070)?
            }
        };
        for zone in 0..MAX_ZONES {
            match self.read_effects(zone) {
                Ok(offered) if !offered.is_empty() => self.zones.push(offered),
                _ => break,
            }
        }
        self.lights_off_after = LIGHTS_OFF_AFTER;
        if !self.lights_itself
            && let Ok(time) = self.read_lights_off_after()
            && !time.is_zero()
        {
            self.lights_off_after = time;
        }
        log::info!(
            "mouse: {}, older lighting: {}, effects {:x?}, battery {:?}, off after {:?}",
            self.model,
            self.lights_itself,
            self.zones,
            self.battery,
            self.lights_off_after,
        );
        (!self.zones.is_empty()).then_some(self)
    }

    /// Whether this app knows its DPI and buttons.
    pub fn has_setup(&self) -> bool {
        self.model == MODEL
    }

    /// `Err` if the mouse sleeps or is gone.
    pub fn greet(&mut self) -> Result<(), String> {
        self.ask(0, 1, &[])?;
        Ok(())
    }

    fn feature(&mut self, id: u16) -> Option<u8> {
        let index = self.ask(0, 0, &id.to_be_bytes()).ok()?[0];
        (index != 0).then_some(index)
    }

    fn find_battery(&mut self) -> Option<BatteryFeature> {
        let Some(feature) = self.feature(0x1004) else {
            return self.feature(0x1001).map(BatteryFeature::Voltage);
        };
        let abilities = self.ask(feature, 0, &[]).ok()?;
        (abilities[1] & BATTERY_PERCENT != 0).then_some(BatteryFeature::Percent(feature))
    }

    pub fn battery(&mut self) -> Result<Option<Battery>, String> {
        Ok(match self.battery {
            None => None,
            Some(BatteryFeature::Percent(feature)) => {
                Some(to_battery(&self.ask(feature, 1, &[])?[..4]))
            }
            Some(BatteryFeature::Voltage(feature)) => {
                let status = self.ask(feature, 0, &[])?;
                Some(voltage_to_battery(&status[..3], self.is_on_cable()))
            }
        })
    }

    fn name(&mut self) -> Option<String> {
        let feature = self.feature(0x0005)?;
        let length = self.ask(feature, 0, &[]).ok()?[0];
        let mut name = vec![];
        while name.len() < length.into() {
            name.extend(self.ask(feature, 1, &[name.len() as u8]).ok()?);
        }
        name.truncate(length.into());
        String::from_utf8(name).ok()
    }

    fn read_ranges(&mut self) -> Result<Vec<(u16, u16, u16)>, String> {
        let mut words = vec![];
        for page in 0..16 {
            // Three bytes repeat the question.
            let answer = self.ask(self.dpi, 2, &[0, 0, page])?;
            words.extend_from_slice(&answer[3..]);
            if ends(&words) {
                break;
            }
        }
        Ok(ranges(&words))
    }

    fn read_effects(&mut self, zone: u8) -> Result<Offered, String> {
        let (count, function) = if self.lights_itself {
            (self.ask(self.lighting, 1, &[zone])?[3], 2)
        } else {
            (self.ask(self.lighting, 0, &[zone, 0xff])?[4], 0)
        };
        (0..count)
            .map(|index| {
                let answer = self.ask(self.lighting, function, &[zone, index, 0, 0])?;
                Ok(u16::from_be_bytes([answer[2], answer[3]]))
            })
            .collect()
    }

    fn read_lights_off_after(&mut self) -> Result<Duration, String> {
        let answer = self.ask(self.lighting, 7, &[0])?;
        let seconds = |index| u16::from_be_bytes([answer[index], answer[index + 1]]);
        let (idle, off) = (seconds(3), seconds(5));
        Ok(Duration::from_secs(off.saturating_sub(idle).into()))
    }

    pub fn controls_lights(&mut self) -> Result<bool, String> {
        if self.lights_itself {
            return Ok(true);
        }
        Ok(self.ask(self.lighting, 5, &[0])?[1] == PC_CONTROL)
    }

    fn control_lights(&mut self, control: u8, parts: u8) -> Result<(), String> {
        self.ask(self.lighting, 5, &[1, control, parts])?;
        Ok(())
    }

    /// Takes control of the lights if needed, and shows an effect. Every light
    /// has its own command.
    pub fn show(&mut self, commands: &[Command]) -> Result<(), String> {
        if self.lights_itself {
            return self.send_commands(3, commands);
        }
        if !self.controls_lights()? {
            self.control_lights(PC_CONTROL, CONTROL_STARTING)?;
        }
        if self.has_setup() {
            self.light_power(true)?;
            self.enter_host_mode()?;
        } else if let Err(error) = self.light_power(true) {
            // It may not know this. Host mode would change its DPI and buttons.
            log::info!("mouse: light power: {error}");
        }
        self.send_commands(1, commands)?;
        self.control_lights(PC_CONTROL, CONTROL_ACTIVE)
    }

    fn send_commands(&mut self, function: u8, commands: &[Command]) -> Result<(), String> {
        for (zone, command) in commands.iter().enumerate() {
            let mut data = [0; 13];
            data[0] = zone as u8;
            data[1..].copy_from_slice(command);
            if self.lights_itself {
                data[12] = 0; // Shows it without storing it.
            }
            self.ask(self.lighting, function, &data)?;
        }
        Ok(())
    }

    pub fn wait_for_activity(&mut self) -> Result<(), String> {
        self.control_lights(PC_CONTROL, CONTROL_IDLE)
    }

    /// The mouse fades its lights out.
    pub fn light_power(&mut self, on: bool) -> Result<(), String> {
        self.ask(self.lighting, 8, &[1, if on { 1 } else { 3 }, 0])?;
        Ok(())
    }

    pub fn release_lights(&mut self) -> Result<(), String> {
        if self.lights_itself {
            return Ok(());
        }
        let power = self.light_power(true);
        if self.has_setup() {
            power?;
        }
        self.control_lights(0, 0)
    }

    /// The levels in the memory of the mouse.
    pub fn stored_levels(&mut self) -> Result<Vec<u16>, String> {
        let answer = self.ask(self.dpi, 3, &[0])?;
        Ok(words(&answer[2..])
            .take_while(|dpi| *dpi != 0)
            .take(super::MAX_LEVELS)
            .collect())
    }

    pub fn dpi(&mut self) -> Result<Dpi, String> {
        let answer = self.ask(self.dpi, 5, &[0])?;
        Ok(Dpi {
            value: u16::from_be_bytes([answer[1], answer[2]]),
            lift: answer[9],
        })
    }

    pub fn set_dpi(&mut self, value: u16) -> Result<(), String> {
        let lift = self.dpi()?.lift;
        let [high, low] = value.to_be_bytes();
        self.ask(self.dpi, 6, &[0, high, low, high, low, lift])?;
        Ok(())
    }

    /// The mouse only follows DPI and buttons from the PC in this mode. OpenRGB
    /// uses it for the lighting too.
    pub fn is_in_host_mode(&mut self) -> Result<bool, String> {
        Ok(self.ask(self.onboard, 2, &[])?[0] == HOST_MODE)
    }

    pub fn enter_host_mode(&mut self) -> Result<(), String> {
        if !self.is_in_host_mode()? {
            self.ask(self.onboard, 1, &[HOST_MODE])?;
        }
        Ok(())
    }

    pub fn button_map(&mut self) -> Result<ButtonMap, String> {
        let answer = self.ask(self.buttons, 3, &[])?;
        Ok(std::array::from_fn(|index| answer[index]))
    }

    pub fn set_button_map(&mut self, map: &ButtonMap) -> Result<(), String> {
        self.ask(self.buttons, 4, map)?;
        Ok(())
    }

    /// Turns `Event::Buttons` on or off.
    pub fn watch_buttons(&mut self, watch: bool) -> Result<(), String> {
        self.ask(self.buttons, if watch { 1 } else { 2 }, &[])?;
        Ok(())
    }

    /// `Err` if the receiver is gone, or the cable.
    pub fn next_event(&mut self, timeout: Duration) -> Result<Option<Event>, String> {
        if self.events.is_empty()
            && let Some(message) = self.read(timeout)?
        {
            self.keep_event(&message);
        }
        Ok(self.events.pop_front())
    }

    /// `function` is counted from 0.
    fn ask(&mut self, feature: u8, function: u8, data: &[u8]) -> Result<Message, String> {
        let code = function << 4 | SOFTWARE;
        let mut message = [0; 20];
        message[..4].copy_from_slice(&[LONG, self.address, feature, code]);
        message[4..4 + data.len()].copy_from_slice(data);
        self.device.write(&message).map_err(|e| e.to_string())?;
        let start = Instant::now();
        while start.elapsed() < ANSWER_TIMEOUT {
            let Some(answer) = self.read(Duration::from_millis(100))? else {
                continue;
            };
            if answer[2..5] == [ERROR, feature, code] {
                return Err(format!("The mouse refused a setting (error {})", answer[5]));
            }
            if answer[2..4] == [feature, code] {
                return Ok(std::array::from_fn(|index| answer[index + 4]));
            }
            self.keep_event(&answer);
        }
        Err("The mouse does not answer".into())
    }

    fn read(&self, timeout: Duration) -> Result<Option<[u8; 20]>, String> {
        let mut message = [0; 20];
        let length = self
            .device
            .read_timeout(&mut message, timeout.as_millis() as i32)
            .map_err(|e| e.to_string())?;
        Ok((length == message.len() && message[..2] == [LONG, self.address]).then_some(message))
    }

    fn keep_event(&mut self, message: &[u8; 20]) {
        let battery = match self.battery {
            Some(BatteryFeature::Percent(feature)) if message[2..4] == [feature, 0] => {
                Some(to_battery(&message[4..8]))
            }
            Some(BatteryFeature::Voltage(feature)) if message[2..4] == [feature, 0] => {
                Some(voltage_to_battery(&message[4..7], self.is_on_cable()))
            }
            _ => None,
        };
        if let Some(battery) = battery {
            self.events.push_back(Event::Battery(battery));
            return;
        }
        let buttons = self.has_setup().then_some(self.buttons);
        let lighting = (!self.lights_itself).then_some(self.lighting);
        self.events
            .extend(to_event(message, buttons, self.status, lighting));
    }
}

/// Whether the mouse is connected by cable. Sends nothing.
pub fn sees_cable() -> bool {
    ON_CABLE
        .iter()
        .any(|(id, _)| usb::is_plugged_in(LOGITECH, *id))
}

fn to_event(
    message: &[u8; 20],
    buttons: Option<u8>,
    status: Option<u8>,
    lighting: Option<u8>,
) -> Option<Event> {
    // The second event of the lighting tells about activity.
    if Some(message[2]) == lighting && message[3] == 0x10 {
        return Some(if message[4] == 0 {
            Event::Idle
        } else {
            Event::Active
        });
    }
    // Function and software number are 0 for the first event of a feature.
    if message[3] != 0 {
        None
    } else if Some(message[2]) == buttons {
        Some(Event::Buttons(u16::from_be_bytes([message[4], message[5]])))
    } else if Some(message[2]) == status {
        Some(Event::Reconnected)
    } else {
        None
    }
}

fn to_battery(status: &[u8]) -> Battery {
    Battery {
        level: Some(status[0].min(100)),
        charging: matches!(status[2], 1 | 2),
        plugged_in: status[3] != 0,
    }
}

/// An estimate. The mouse can also charge without a cable, on its mat.
fn voltage_to_battery(status: &[u8], on_cable: bool) -> Battery {
    let voltage = u16::from_be_bytes([status[0], status[1]]);
    let (highest, lowest) = (CHARGES[0], CHARGES[CHARGES.len() - 1]);
    let voltage = voltage.clamp(lowest.0, highest.0);
    let level = CHARGES.windows(2).find_map(|pair| {
        let ((high, more), (low, less)) = (pair[0], pair[1]);
        (voltage >= low).then(|| less + (more - less) * (voltage - low) / (high - low))
    });
    let has_power = status[2] & 0x80 != 0;
    let is_full = has_power && status[2] & 7 == 1;
    Battery {
        level: if is_full {
            Some(100)
        } else {
            level.map(|level| level as u8)
        },
        charging: has_power && status[2] & 7 == 0,
        plugged_in: on_cable,
    }
}

fn words(data: &[u8]) -> impl Iterator<Item = u16> {
    data.as_chunks()
        .0
        .iter()
        .map(|pair| u16::from_be_bytes(*pair))
}

fn ends(data: &[u8]) -> bool {
    words(data).any(|word| word == 0)
}

fn ranges(data: &[u8]) -> Vec<(u16, u16, u16)> {
    let list: Vec<_> = words(data).take_while(|word| *word != 0).collect();
    list.windows(3)
        .filter(|w| w[0] < STEP && w[1] > STEP && w[2] < STEP && w[0] < w[2])
        .map(|w| (w[0], w[2], w[1] - STEP))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_ranges_of_the_sensor() {
        // The first two answers of a real mouse, and an end.
        let data = [
            0x00, 0x64, 0xe0, 0x01, 0x00, 0xc8, 0xe0, 0x02, 0x01, 0xf4, 0xe0, 0x05, 0x03, 0xe8, 0,
            0, 0x12, 0x34,
        ];
        assert_eq!(
            ranges(&data),
            [(100, 200, 1), (200, 500, 2), (500, 1000, 5)]
        );
        assert!(ends(&data) && !ends(&data[..14]));
    }

    #[test]
    fn reads_the_battery() {
        let battery = |level, charging, plugged_in| Battery {
            level: Some(level),
            charging,
            plugged_in,
        };
        // The first two are from a real mouse.
        assert_eq!(to_battery(&[0x20, 4, 0, 0]), battery(32, false, false));
        assert_eq!(to_battery(&[0x24, 4, 1, 1]), battery(36, true, true));
        assert_eq!(to_battery(&[100, 8, 3, 1]), battery(100, false, true));
    }

    #[test]
    fn estimates_the_charge_from_the_voltage() {
        let read = |voltage: u16, flags| {
            let [high, low] = voltage.to_be_bytes();
            let battery = voltage_to_battery(&[high, low, flags], false);
            (battery.level, battery.charging)
        };
        // Solaar shows 90% for this voltage of a real G903.
        assert_eq!(read(4079, 0), (Some(91), false));
        assert_eq!(read(3811, 0x80), (Some(50), true));
        assert_eq!(read(4150, 0x81), (Some(100), false));
        assert_eq!(read(0, 0), (Some(0), false));
        assert_eq!(read(u16::MAX, 0), (Some(100), false));
    }

    #[test]
    #[ignore = "needs a mouse, only reads"]
    fn real_mouse_is_found() {
        HidApi::disable_device_discovery();
        let mut api = HidApi::new().unwrap();
        api.add_devices(LOGITECH, 0).unwrap();
        for d in api.device_list() {
            let channel = (d.usage_page(), d.usage());
            println!("{:04x} {channel:04x?}", d.product_id());
        }
        let mut mouse = Mouse::find().unwrap();
        println!("{}, on cable: {}", mouse.model, mouse.is_on_cable());
        println!("effects {:x?}, {:?}", mouse.zones, mouse.lights_off_after);
        println!("older lighting: {}", mouse.lights_itself);
        println!("PC controls lights: {:?}", mouse.controls_lights());
        println!("{:?}", mouse.battery);
        println!("{:?}", mouse.battery());
    }

    #[test]
    #[ignore = "needs the mouse, only reads"]
    fn real_mouse_tells_its_charge() {
        let mut mouse = Mouse::find().unwrap();
        let feature = mouse.feature(0x1004).unwrap();
        println!("abilities {:x?}", mouse.ask(feature, 0, &[]));
        println!("status {:x?}", mouse.ask(feature, 1, &[]));
        println!("{:?}, on cable: {}", mouse.battery(), mouse.is_on_cable());
        let start = Instant::now();
        println!("sees cable: {} in {:?}", sees_cable(), start.elapsed());
    }

    #[test]
    fn tells_events_from_answers() {
        let message = |start: [u8; 6]| std::array::from_fn(|i| *start.get(i).unwrap_or(&0));
        let read = |start| to_event(&message(start), Some(16), Some(4), Some(9));
        assert_eq!(
            read([LONG, FIRST_DEVICE, 16, 0, 0, 0x18]),
            Some(Event::Buttons(0x18))
        );
        assert_eq!(
            read([LONG, FIRST_DEVICE, 4, 0, 1, 1]),
            Some(Event::Reconnected)
        );
        assert_eq!(read([LONG, FIRST_DEVICE, 16, 0x3d, 1, 2]), None);
        assert_eq!(read([LONG, FIRST_DEVICE, 9, 0x10, 0, 0]), Some(Event::Idle));
        assert_eq!(
            read([LONG, FIRST_DEVICE, 9, 0x10, 1, 0]),
            Some(Event::Active)
        );
        assert_eq!(read([LONG, FIRST_DEVICE, 9, 0x1a, 1, 0]), None);
        assert_eq!(read([LONG, FIRST_DEVICE, 9, 0, 1, 2]), None);
    }
}
