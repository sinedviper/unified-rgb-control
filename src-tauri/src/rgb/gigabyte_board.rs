//! Lighting of a Gigabyte board with an ITE light controller ("RGB Fusion 2").
//!
//! The controller runs the effects itself, so they go on without this app. The
//! format was learned from `GigabyteRGBFusion2USBController.cpp` of OpenRGB. Its
//! commands that store something in the controller (`0x33` order of the colors,
//! `0x34` LED counts, `0x47` and `0x5E` lighting) are left out on purpose.

use std::{
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::Duration,
};

use hidapi::{HidApi, HidDevice};

use super::{board_name, on_wake_up};
use crate::devices::{
    AdapterSnapshot, Device, DeviceKind, DeviceZone, Integration, IntegrationState, Lighting, Rgb,
    adapters::DeviceAdapter,
    effects::{ActiveEffect, Effect, EffectInfo},
    usb,
};

const ID: &str = "gigabyte-board";
const DEVICE_ID: &str = "board";
/// Boards share the controller but not the order of their lights.
pub const NAME: &str = "B550M AORUS ELITE AX";
const USB_ID: (u16, u16) = (0x048d, 0x5702);
const CHANNEL: (u16, u16) = (0xff89, 0xcc);

/// The names OpenRGB uses, which are printed on the board, and their numbers.
const ZONES: [(&str, u8); 5] = [
    ("D_LED1", 5),
    ("D_LED2", 6),
    ("LED_C1", 1),
    ("LED_CPU", 2),
    ("LED_C2", 4),
];

const SIZE: usize = 64;
const REPORT: u8 = 0xcc;
const FIRST_LIGHT: u8 = 0x20;
const LIGHTS: u8 = 8;
const SHOW: u8 = 0x28;
const MUSIC: u8 = 0x31;
/// Whether the headers for strips take single colors instead of effects.
const SINGLE_COLORS: u8 = 0x32;
const LAMP_ARRAY: u8 = 0x48;
const ASK: u8 = 0x60;
/// Position in the answer, and the bit for `LAMP_ARRAY`.
const ABILITIES: (usize, u8) = (11, 2);
const SETTLE: Duration = Duration::from_millis(50);

const STATIC: u8 = 1;
/// Number, and whether it has a color.
const EFFECTS: [(Effect, u8, bool); 4] = [
    (Effect::Breathing, 2, true),
    (Effect::ColorCycle, 4, false),
    (Effect::Flashing, 3, true),
    (Effect::DoubleFlash, 3, true),
];
const SLOWEST: u16 = 9;

type Report = [u8; SIZE];
type Lights = [Option<Lighting>; ZONES.len()];

fn effects() -> impl Iterator<Item = EffectInfo> {
    EFFECTS.iter().map(|&(effect, _, has_color)| EffectInfo {
        effect,
        name: effect.name(),
        has_color,
        has_speed: true,
        has_brightness: true,
        drawn_by_app: false,
    })
}

fn report(start: &[u8]) -> Report {
    let mut report = [0; SIZE];
    report[0] = REPORT;
    report[1..=start.len()].copy_from_slice(start);
    report
}

/// `None` if the board does not have the effect.
fn light_report(light: u8, lighting: Lighting) -> Option<Report> {
    let mut report = report(&[FIRST_LIGHT + light, 1 << light]);
    // Rising, falling, and holding, in milliseconds.
    let mut times = [0u16; 3];
    let mut options = [0u8; 3];
    let (number, brightness, Rgb([r, g, b])) = match lighting {
        Lighting::Off => (STATIC, 0, Rgb([0; 3])),
        Lighting::Static { color, brightness } => (STATIC, brightness, color),
        Lighting::Effect {
            effect,
            color,
            brightness,
            speed,
        } => {
            let (_, number, has_color) = EFFECTS.iter().find(|(e, ..)| *e == effect)?;
            let slow = SLOWEST - SLOWEST * u16::from(speed.min(100)) / 100;
            match effect {
                Effect::Breathing => {
                    let time = if slow <= 6 {
                        400 + slow * 100
                    } else {
                        1000 + (slow - 6) * 200
                    };
                    times = [time, time, 200];
                }
                Effect::ColorCycle => {
                    let time = slow * 100 + 300 + if slow > 8 { 1300 } else { 0 };
                    times = [time, time - 200, 0];
                    options[0] = 7; // Goes through all seven colors.
                }
                _ => {
                    times = [100, 100, slow * 200 + 700];
                    if effect == Effect::DoubleFlash {
                        options = [0, 1, 2];
                    }
                }
            }
            let color = if *has_color { color } else { Rgb([0; 3]) };
            (*number, brightness, color)
        }
    };
    // Breathing misbehaves above 100, according to OpenRGB.
    let is_breathing = number == 2;
    let full = if is_breathing { 100 } else { 255 };
    report[11] = number;
    report[12] = (u32::from(brightness.min(100)) * full / 100) as u8;
    report[14..17].copy_from_slice(&[b, g, r]);
    for (bytes, time) in report[22..28].as_chunks_mut().0.iter_mut().zip(times) {
        *bytes = time.to_le_bytes();
    }
    report[30..33].copy_from_slice(&options);
    Some(report)
}

struct Board(HidDevice);

impl Board {
    /// Only asks the controller about itself.
    fn find() -> Result<(Self, Report), String> {
        let failed = |e: &dyn std::fmt::Display| {
            format!("The light controller of the board could not be opened: {e}")
        };
        HidApi::disable_device_discovery(); // Only look for this vendor.
        let mut api = HidApi::new().map_err(|e| failed(&e))?;
        api.add_devices(USB_ID.0, USB_ID.1)
            .map_err(|e| failed(&e))?;
        let board = api
            .device_list()
            .find(|d| {
                (d.vendor_id(), d.product_id()) == USB_ID && (d.usage_page(), d.usage()) == CHANNEL
            })
            .ok_or("The light controller of the board was not found")?
            .open_device(&api)
            .map(Self)
            .map_err(|e| failed(&e))?;
        board.send(&report(&[ASK]))?;
        let mut answer = report(&[]);
        let length = board
            .0
            .get_feature_report(&mut answer)
            .map_err(|e| failed(&e))?;
        if length < SIZE || answer[0] != REPORT {
            return Err(failed(&"unknown answer"));
        }
        log::info!("board: {:02x?}", &answer[..12]);
        Ok((board, answer))
    }

    /// Clears all lights, so every one has to be sent afterwards.
    fn open() -> Result<Self, String> {
        let (board, answer) = Self::find()?;
        if answer[ABILITIES.0] & ABILITIES.1 != 0 {
            board.send(&report(&[LAMP_ARRAY, 0]))?;
        }
        for light in 0..LIGHTS {
            board.send(&report(&[FIRST_LIGHT + light]))?;
        }
        board.send(&report(&[SHOW, 0xff]))?;
        board.send(&report(&[MUSIC, 0]))?;
        board.send(&report(&[SINGLE_COLORS, 0]))?;
        thread::sleep(SETTLE);
        Ok(board)
    }

    fn send(&self, report: &Report) -> Result<(), String> {
        self.0
            .send_feature_report(report)
            .map_err(|e| format!("The board did not accept a color: {e}"))
    }

    fn show(&self, lights: &Lights) -> Result<(), String> {
        let mut changed = 0;
        for ((_, light), lighting) in ZONES.iter().zip(lights) {
            let lighting = lighting.unwrap_or(Lighting::Off);
            if let Some(report) = light_report(*light, lighting) {
                self.send(&report)?;
                changed |= 1 << light;
            }
        }
        self.send(&report(&[SHOW, changed]))
    }
}

#[derive(Default)]
struct State {
    board: Option<Board>,
    lights: Lights,
    problem: Option<String>,
}

impl State {
    fn show(&mut self, lights: Lights) -> Result<(), String> {
        let result = self.try_to_show(&lights);
        match &result {
            Ok(()) => self.lights = lights,
            Err(problem) => {
                log::warn!("board: {problem}");
                self.board = None;
            }
        }
        self.problem = result.as_ref().err().cloned();
        result
    }

    fn try_to_show(&mut self, lights: &Lights) -> Result<(), String> {
        if self.board.is_none() {
            self.board = Some(Board::open()?);
        }
        self.board.as_ref().map_or(Ok(()), |b| b.show(lights))
    }
}

pub struct GigabyteBoardAdapter {
    supported: bool,
    state: Arc<Mutex<State>>,
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is_supported() -> bool {
    board_name().as_deref() == Some(NAME)
}

impl GigabyteBoardAdapter {
    /// Leaves the board alone until there is a color for it.
    pub fn start() -> Self {
        let adapter = Self {
            supported: is_supported(),
            state: Arc::default(),
        };
        if adapter.supported {
            let state = adapter.state.clone();
            on_wake_up(move || {
                let mut state = lock(&state);
                let lights = state.lights;
                if lights == Lights::default() {
                    return true;
                }
                state.board = None;
                state.show(lights).is_ok()
            });
        }
        adapter
    }
}

impl DeviceAdapter for GigabyteBoardAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let state = lock(&self.state);
        let found = self.supported && usb::is_plugged_in(USB_ID.0, USB_ID.1);
        let (integration, message) = match &state.problem {
            _ if !found => (IntegrationState::Disconnected, None),
            Some(problem) => (IntegrationState::Error, Some(problem.clone())),
            None => (IntegrationState::Connected, None),
        };
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "Gigabyte motherboard".into(),
                state: integration,
                message,
            },
            devices: found
                .then(|| to_device(&state.lights))
                .into_iter()
                .collect(),
        }
    }

    fn apply(
        &self,
        device_id: &str,
        zone: Option<usize>,
        lighting: Lighting,
    ) -> Result<(), String> {
        let exists = self.supported && device_id == DEVICE_ID;
        if !exists || zone.is_some_and(|zone| zone >= ZONES.len()) {
            return Err("This light of the board does not exist".into());
        }
        if light_report(0, lighting).is_none() {
            return Err(format!("{NAME} does not have this effect"));
        }
        let mut state = lock(&self.state);
        let mut lights = state.lights;
        for (index, light) in lights.iter_mut().enumerate() {
            if zone.is_none_or(|zone| zone == index) {
                *light = Some(lighting);
            }
        }
        state.show(lights)
    }
}

fn to_device(lights: &Lights) -> Device {
    let zones = ZONES.iter().zip(lights).enumerate();
    Device {
        id: DEVICE_ID.into(),
        integration_id: ID.into(),
        name: NAME.into(),
        vendor: "Gigabyte".into(),
        kind: DeviceKind::Motherboard,
        active_mode: None,
        color: None,
        supports_color: true,
        supports_zones: true,
        brightness: 100,
        effect: None,
        effects: effects().collect(),
        zones: zones
            .map(|(index, ((name, _), light))| {
                let (color, brightness, effect) = match *light {
                    None => (None, 100, None),
                    Some(Lighting::Off) => (Some(Rgb([0; 3])), 100, None),
                    Some(Lighting::Static { color, brightness }) => (Some(color), brightness, None),
                    Some(Lighting::Effect {
                        effect,
                        color,
                        brightness,
                        speed,
                    }) => {
                        let info = effects().find(|info| info.effect == effect);
                        let active = info.map(|info| ActiveEffect::new(&info, color, speed));
                        (None, brightness, active)
                    }
                };
                DeviceZone {
                    index,
                    name: (*name).into(),
                    led_count: None,
                    max_led_count: None,
                    color,
                    brightness,
                    effect,
                    effects: effects().collect(),
                }
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effect(effect: Effect, speed: u8) -> Lighting {
        Lighting::Effect {
            effect,
            color: Rgb([1, 2, 3]),
            brightness: 100,
            speed,
        }
    }

    #[test]
    fn builds_reports_as_openrgb_does() {
        let color = Lighting::Static {
            color: Rgb([1, 2, 3]),
            brightness: 50,
        };
        let report = light_report(5, color).unwrap();
        let expected = [0xcc, 0x25, 0x20, 0, 0, 0, 0, 0, 0, 0, 0, 1, 127, 0, 3, 2, 1];
        assert_eq!(report[..17], expected);
        assert!(report[17..].iter().all(|byte| *byte == 0));

        let times = |e, speed| {
            let report = light_report(1, effect(e, speed)).unwrap();
            let time = |at: usize| u16::from_le_bytes([report[at], report[at + 1]]);
            let options = [report[30], report[31], report[32]];
            (report[11], [time(22), time(24), time(26)], options)
        };
        let slow = times(Effect::Breathing, 0);
        assert_eq!(slow, (2, [1600, 1600, 200], [0; 3]));
        let fast = times(Effect::Breathing, 100);
        assert_eq!(fast, (2, [400, 400, 200], [0; 3]));
        let cycle = times(Effect::ColorCycle, 0);
        assert_eq!(cycle, (4, [2500, 2300, 0], [7, 0, 0]));
        let flash = times(Effect::DoubleFlash, 100);
        assert_eq!(flash, (3, [100, 100, 700], [0, 1, 2]));
        assert!(light_report(1, effect(Effect::Rainbow, 0)).is_none());
    }

    #[test]
    fn every_light_has_its_own_report() {
        for (_, light) in ZONES {
            let report = light_report(light, Lighting::Off).unwrap();
            assert_eq!(report[1], FIRST_LIGHT + light);
            assert_eq!(report[2], 1 << light);
            assert!(light < LIGHTS);
        }
    }

    #[test]
    #[ignore = "needs the board, only reads"]
    fn real_board_answers() {
        println!("supported: {}", is_supported());
        println!("{:02x?}", Board::find().unwrap().1);
    }

    #[test]
    #[ignore = "needs the board, and changes its colors"]
    fn real_board_shows_colors() {
        let adapter = GigabyteBoardAdapter::start();
        let red = Lighting::Static {
            color: Rgb([255, 0, 0]),
            brightness: 100,
        };
        for (zone, (name, _)) in ZONES.iter().enumerate() {
            println!("{name}");
            adapter.apply(DEVICE_ID, None, Lighting::Off).unwrap();
            adapter.apply(DEVICE_ID, Some(zone), red).unwrap();
            thread::sleep(Duration::from_secs(15));
        }
        for color in [[255, 0, 0], [0, 255, 0], [0, 0, 255]] {
            let lighting = Lighting::Static {
                color: Rgb(color),
                brightness: 100,
            };
            adapter.apply(DEVICE_ID, None, lighting).unwrap();
            thread::sleep(Duration::from_secs(3));
        }
    }
}
