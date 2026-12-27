//! HID++ 2.0, the protocol of Logitech devices: numbered features with up to 16
//! functions. Only features the mouse reports are used. Sources:
//! - Logitech's public documents, https://github.com/Logitech/cpg-docs
//! - 0x2202 (DPI): Solaar, https://github.com/pwr-Solaar/Solaar
//! - 0x8071 (lighting): `LogitechHIDPP20Controller.cpp` of OpenRGB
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

const LOGITECH: u16 = 0x046d;
/// The channel for long messages.
const CHANNEL: (u16, u16) = (0xff00, 2);
/// The first device of a receiver.
const DEVICE: u8 = 1;
const LONG: u8 = 0x11;
const ERROR: u8 = 0xff;
/// Marks our messages. OpenRGB uses another number, events have 0.
const SOFTWARE: u8 = 0x0d;
const ANSWER_TIMEOUT: Duration = Duration::from_millis(1000);
/// The layout of the buttons is only known for this mouse.
pub const MODEL: &str = "PRO 2 LIGHTSPEED";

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
/// All its lights are one zone.
const ZONE: u8 = 0;
/// Values above this are steps between the values around them.
const STEP: u16 = 0xe000;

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dpi {
    pub value: u16,
    /// How high the mouse can be lifted. Kept as it is.
    lift: u8,
}

pub struct Mouse {
    device: HidDevice,
    dpi: u8,
    buttons: u8,
    onboard: u8,
    status: Option<u8>,
    lighting: u8,
    /// Its effects.
    pub offered: Offered,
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
        api.device_list()
            .filter(|d| d.vendor_id() == LOGITECH && (d.usage_page(), d.usage()) == CHANNEL)
            .find_map(|info| Self::open(info.open_device(&api).ok()?))
    }

    fn open(device: HidDevice) -> Option<Self> {
        let mut mouse = Self {
            device,
            dpi: 0,
            buttons: 0,
            onboard: 0,
            status: None,
            lighting: 0,
            offered: vec![],
            lights_off_after: Duration::ZERO,
            ranges: vec![],
            events: VecDeque::new(),
        };
        if mouse.name()? != MODEL {
            return None;
        }
        mouse.dpi = mouse.feature(0x2202)?;
        mouse.buttons = mouse.feature(0x8110)?;
        mouse.onboard = mouse.feature(0x8100)?;
        mouse.status = mouse.feature(0x1d4b);
        mouse.lighting = mouse.feature(0x8071)?;
        mouse.offered = mouse.read_effects().ok()?;
        mouse.lights_off_after = mouse.read_lights_off_after().ok()?;
        if usize::from(mouse.ask(mouse.buttons, 0, &[]).ok()?[0]) != BUTTONS {
            return None;
        }
        mouse.ranges = mouse.read_ranges().ok()?;
        (!mouse.ranges.is_empty()).then_some(mouse)
    }

    fn feature(&mut self, id: u16) -> Option<u8> {
        let index = self.ask(0, 0, &id.to_be_bytes()).ok()?[0];
        (index != 0).then_some(index)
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

    fn read_effects(&mut self) -> Result<Offered, String> {
        let count = self.ask(self.lighting, 0, &[ZONE, 0xff])?[4];
        (0..count)
            .map(|index| {
                let answer = self.ask(self.lighting, 0, &[ZONE, index, 0, 0])?;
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
        Ok(self.ask(self.lighting, 5, &[0])?[1] == PC_CONTROL)
    }

    fn control_lights(&mut self, control: u8, parts: u8) -> Result<(), String> {
        self.ask(self.lighting, 5, &[1, control, parts])?;
        Ok(())
    }

    /// Takes control of the lights if needed, and shows an effect.
    pub fn show(&mut self, command: &Command) -> Result<(), String> {
        if !self.controls_lights()? {
            self.control_lights(PC_CONTROL, CONTROL_STARTING)?;
        }
        self.light_power(true)?;
        self.enter_host_mode()?;
        let mut data = [0; 13];
        data[0] = ZONE;
        data[1..].copy_from_slice(command);
        self.ask(self.lighting, 1, &data)?;
        self.control_lights(PC_CONTROL, CONTROL_ACTIVE)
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
        self.light_power(true)?;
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

    /// `Err` if the receiver is gone.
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
        message[..4].copy_from_slice(&[LONG, DEVICE, feature, code]);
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
        Ok((length == message.len() && message[..2] == [LONG, DEVICE]).then_some(message))
    }

    fn keep_event(&mut self, message: &[u8; 20]) {
        self.events
            .extend(to_event(message, self.buttons, self.status, self.lighting));
    }
}

fn to_event(message: &[u8; 20], buttons: u8, status: Option<u8>, lighting: u8) -> Option<Event> {
    // The second event of the lighting tells about activity.
    if message[2] == lighting && message[3] == 0x10 {
        return Some(if message[4] == 0 {
            Event::Idle
        } else {
            Event::Active
        });
    }
    // Function and software number are 0 for the first event of a feature.
    if message[3] != 0 {
        None
    } else if message[2] == buttons {
        Some(Event::Buttons(u16::from_be_bytes([message[4], message[5]])))
    } else if Some(message[2]) == status {
        Some(Event::Reconnected)
    } else {
        None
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
    fn tells_events_from_answers() {
        let message = |start: [u8; 6]| std::array::from_fn(|i| *start.get(i).unwrap_or(&0));
        let read = |start| to_event(&message(start), 16, Some(4), 9);
        assert_eq!(
            read([LONG, DEVICE, 16, 0, 0, 0x18]),
            Some(Event::Buttons(0x18))
        );
        assert_eq!(read([LONG, DEVICE, 4, 0, 1, 1]), Some(Event::Reconnected));
        assert_eq!(read([LONG, DEVICE, 16, 0x3d, 1, 2]), None);
        assert_eq!(read([LONG, DEVICE, 9, 0x10, 0, 0]), Some(Event::Idle));
        assert_eq!(read([LONG, DEVICE, 9, 0x10, 1, 0]), Some(Event::Active));
        assert_eq!(read([LONG, DEVICE, 9, 0x1a, 1, 0]), None);
        assert_eq!(read([LONG, DEVICE, 9, 0, 1, 2]), None);
    }
}
