//! Lighting of the Logitech G Pro keyboard.
//!
//! It speaks HID++ 2.0 like the mouse. Feature `0x8070` shows an effect that the
//! keyboard runs itself. The format was learned from `Keyboard.cpp` of
//! https://github.com/MatMoul/g810-led. Nothing is stored in the keyboard.

use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

use hidapi::{HidApi, HidDevice};

use super::{on_wake_up, openrgb::dim};
use crate::devices::{
    AdapterSnapshot, Device, DeviceKind, Integration, IntegrationState, Lighting, Rgb,
    adapters::DeviceAdapter,
    effects::{ActiveEffect, Effect, EffectInfo},
    usb,
};

const ID: &str = "logitech-keyboard";
const DEVICE_ID: &str = "keyboard";
const NAME: &str = "Logitech G Pro Keyboard";
const USB_ID: (u16, u16) = (0x046d, 0xc339);
const USAGE_PAGE: u16 = 0xff43;

const LONG: u8 = 0x11;
const ITSELF: u8 = 0xff;
const ERROR: u8 = 0xff;
/// Marks our messages, so not the number that is used for the mouse.
const SOFTWARE: u8 = 0x0e;
const LIGHTING: u16 = 0x8070;
/// Where this keyboard has the feature. Elsewhere the format may differ.
const LIGHTING_INDEX: u8 = 0x0d;
const SHOW: u8 = 3;
const ANSWER_TIMEOUT: Duration = Duration::from_millis(500);

const KEYS: u8 = 0;
const LOGO: u8 = 1;

const COLOR: u8 = 1;
const COLOR_CYCLE: u8 = 3;
const WAVE: u8 = 4;
/// Number, and whether it has a color.
const EFFECTS: [(Effect, u8, bool); 3] = [
    (Effect::Breathing, 2, true),
    (Effect::ColorCycle, COLOR_CYCLE, false),
    (Effect::Wave, WAVE, false),
];
const HORIZONTAL: u8 = 1;
/// Milliseconds of one round.
const SLOWEST: u16 = 20_000;
const FASTEST: u16 = 1_000;

type Message = [u8; 20];

fn effects() -> impl Iterator<Item = EffectInfo> {
    EFFECTS.iter().map(|&(effect, _, has_color)| EffectInfo {
        effect,
        name: effect.name(),
        has_color,
        has_speed: true,
        has_brightness: has_color,
        drawn_by_app: false,
    })
}

fn message(feature: u8, function: u8, data: &[u8]) -> Message {
    let mut message = [0; 20];
    message[..4].copy_from_slice(&[LONG, ITSELF, feature, function << 4 | SOFTWARE]);
    message[4..4 + data.len()].copy_from_slice(data);
    message
}

/// `None` if the keyboard does not have the effect.
fn command(part: u8, lighting: Lighting) -> Option<Message> {
    let (number, Rgb([r, g, b]), period) = match lighting {
        Lighting::Off => (COLOR, Rgb([0; 3]), 0),
        Lighting::Static { color, brightness } => (COLOR, dim(color, brightness.min(100)), 0),
        Lighting::Effect {
            effect,
            color,
            brightness,
            speed,
        } => {
            let (_, number, has_color) = EFFECTS.iter().find(|(e, ..)| *e == effect)?;
            let faster = u32::from(SLOWEST - FASTEST) * u32::from(speed.min(100)) / 100;
            let color = if *has_color { color } else { Rgb([0; 3]) };
            // The logo is a single light, so a wave cannot run through it.
            let number = if part == LOGO && *number == WAVE {
                COLOR_CYCLE
            } else {
                *number
            };
            (
                number,
                dim(color, brightness.min(100)),
                SLOWEST - faster as u16,
            )
        }
    };
    let [high, low] = period.to_be_bytes();
    let variant = if number == WAVE { HORIZONTAL } else { 0 };
    // The last byte would store it if it was 1.
    let data = [
        part, number, r, g, b, high, low, high, low, variant, 0x64, high, 0,
    ];
    Some(message(LIGHTING_INDEX, SHOW, &data))
}

struct Keyboard(HidDevice);

impl Keyboard {
    fn open() -> Result<Self, String> {
        HidApi::disable_device_discovery(); // Only look for this vendor.
        let mut api = HidApi::new().map_err(|e| e.to_string())?;
        api.add_devices(USB_ID.0, USB_ID.1)
            .map_err(|e| e.to_string())?;
        // Windows shows one channel for each length of messages. Only the right
        // one takes the question where the lighting is.
        let mut problem = "The keyboard was not found".to_owned();
        for info in api.device_list() {
            if (info.vendor_id(), info.product_id()) != USB_ID || info.usage_page() != USAGE_PAGE {
                continue;
            }
            let answer = info
                .open_device(&api)
                .map_err(|e| e.to_string())
                .and_then(|device| {
                    let keyboard = Self(device);
                    let answer = keyboard.ask(&message(0, 0, &LIGHTING.to_be_bytes()))?;
                    Ok((keyboard, answer[4]))
                });
            match answer {
                Ok((keyboard, LIGHTING_INDEX)) => {
                    log::info!("keyboard: connected");
                    return Ok(keyboard);
                }
                Ok((_, index)) => {
                    log::warn!("keyboard: the lighting is at {index:#x}");
                    return Err("This version of the keyboard is not supported".into());
                }
                Err(error) => problem = error,
            }
        }
        Err(problem)
    }

    fn ask(&self, message: &Message) -> Result<Message, String> {
        self.0.write(message).map_err(|e| e.to_string())?;
        let start = Instant::now();
        while start.elapsed() < ANSWER_TIMEOUT {
            let mut answer = [0; 20];
            self.0
                .read_timeout(&mut answer, 50)
                .map_err(|e| e.to_string())?;
            if answer[2..5] == [ERROR, message[2], message[3]] {
                return Err(format!(
                    "The keyboard refused a setting (error {})",
                    answer[5]
                ));
            }
            if answer[..4] == message[..4] {
                return Ok(answer);
            }
        }
        Err("The keyboard does not answer".into())
    }
}

#[derive(Default)]
struct State {
    keyboard: Option<Keyboard>,
    lighting: Option<Lighting>,
    problem: Option<String>,
}

impl State {
    fn show(&mut self, lighting: Lighting) -> Result<(), String> {
        let result = self.try_to_show(lighting);
        match &result {
            Ok(()) => self.lighting = Some(lighting),
            Err(problem) => {
                log::warn!("keyboard: {problem}");
                self.keyboard = None;
            }
        }
        self.problem = result.as_ref().err().cloned();
        result
    }

    fn try_to_show(&mut self, lighting: Lighting) -> Result<(), String> {
        let keyboard = match self.keyboard.take() {
            Some(keyboard) => keyboard,
            None => Keyboard::open()?,
        };
        for part in [KEYS, LOGO] {
            let command = command(part, lighting)
                .ok_or_else(|| format!("{NAME} does not have this effect"))?;
            keyboard.ask(&command)?;
        }
        self.keyboard = Some(keyboard);
        Ok(())
    }
}

pub struct LogitechKeyboardAdapter {
    state: Arc<Mutex<State>>,
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

fn is_connected() -> bool {
    usb::is_plugged_in(USB_ID.0, USB_ID.1)
}

impl LogitechKeyboardAdapter {
    pub fn start() -> Self {
        let state = Arc::<Mutex<State>>::default();
        let shared = state.clone();
        on_wake_up(move || {
            let mut state = lock(&shared);
            match state.lighting {
                Some(lighting) if is_connected() => state.show(lighting).is_ok(),
                _ => true,
            }
        });
        Self { state }
    }
}

impl DeviceAdapter for LogitechKeyboardAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let mut state = lock(&self.state);
        let found = is_connected();
        if !found {
            // It forgets its color without power.
            *state = State::default();
        }
        let (integration, message) = match &state.problem {
            _ if !found => (IntegrationState::Disconnected, None),
            Some(problem) => (IntegrationState::Error, Some(problem.clone())),
            None => (IntegrationState::Connected, None),
        };
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "Logitech keyboard".into(),
                state: integration,
                message,
            },
            devices: found
                .then(|| to_device(state.lighting))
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
        if device_id != DEVICE_ID || zone.is_some() {
            return Err("This keyboard light does not exist".into());
        }
        lock(&self.state).show(lighting)
    }
}

fn to_device(lighting: Option<Lighting>) -> Device {
    let (color, brightness, effect) = match lighting {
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
    Device {
        id: DEVICE_ID.into(),
        integration_id: ID.into(),
        name: NAME.into(),
        vendor: "Logitech".into(),
        kind: DeviceKind::Keyboard,
        active_mode: None,
        color,
        supports_color: true,
        supports_zones: false,
        brightness,
        effect,
        effects: effects().collect(),
        zones: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_commands_as_g810_led_does() {
        let color = Lighting::Static {
            color: Rgb([255, 128, 0]),
            brightness: 100,
        };
        let expected = [
            0x11, 0xff, 0x0d, 0x3e, 0, 1, 255, 128, 0, 0, 0, 0, 0, 0, 0x64, 0, 0, 0, 0, 0,
        ];
        assert_eq!(command(KEYS, color), Some(expected));

        let wave = |speed| Lighting::Effect {
            effect: Effect::Wave,
            color: Rgb([255; 3]),
            brightness: 100,
            speed,
        };
        // 1000 ms are 0x03e8.
        let keys = command(KEYS, wave(100)).unwrap();
        assert_eq!(
            keys[4..17],
            [0, 4, 0, 0, 0, 3, 0xe8, 3, 0xe8, 1, 0x64, 3, 0]
        );
        let logo = command(LOGO, wave(100)).unwrap();
        assert_eq!((logo[4], logo[5], logo[13]), (LOGO, COLOR_CYCLE, 0));
        let rain = Lighting::Effect {
            effect: Effect::Rain,
            color: Rgb([0; 3]),
            brightness: 0,
            speed: 0,
        };
        assert_eq!(command(KEYS, rain), None);
    }

    #[test]
    #[ignore = "needs the keyboard, and changes its color"]
    fn real_keyboard_shows_colors() {
        let adapter = LogitechKeyboardAdapter::start();
        for color in [[255, 0, 0], [0, 255, 0], [0, 0, 255]] {
            let lighting = Lighting::Static {
                color: Rgb(color),
                brightness: 100,
            };
            adapter.apply(DEVICE_ID, None, lighting).unwrap();
            std::thread::sleep(Duration::from_secs(3));
        }
    }
}
