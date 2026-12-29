//! Lighting of the Logitech G Pro keyboard.
//!
//! It speaks HID++ 2.0 like the mouse. Feature `0x8070` shows an effect that the
//! keyboard runs itself, feature `0x8080` a color for every key. The formats were
//! learned from `Keyboard.cpp` of https://github.com/MatMoul/g810-led and from
//! `LogitechHIDPP20Controller.cpp` of OpenRGB. Nothing is stored in the keyboard.
//!
//! Its light button shows an effect of its own. The keyboard then accepts others
//! but does not show them, unless the PC has control while it sends them.

use std::{
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

use hidapi::{HidApi, HidDevice};

use super::{
    on_wake_up,
    openrgb::dim,
    patterns::{self, DRAWN, Drawing, Key},
};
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
/// The channels for long and for very long messages.
const CHANNEL: (u16, u16) = (0xff43, 0x0602);
const LARGE_CHANNEL: (u16, u16) = (0xff43, 0x0604);

const LONG: u8 = 0x11;
const VERY_LONG: u8 = 0x12;
const ITSELF: u8 = 0xff;
const ERROR: u8 = 0xff;
/// Marks our messages, so not the number that is used for the mouse.
const SOFTWARE: u8 = 0x0e;
const LIGHTING: u16 = 0x8070;
const KEY_COLORS: u16 = 0x8080;
/// Where this keyboard has the features. Elsewhere the format may differ.
const LIGHTING_INDEX: u8 = 0x0d;
const KEY_COLORS_INDEX: u8 = 0x0c;
const SHOW: u8 = 3;
const CONTROL: u8 = 8;
const SET_KEYS: u8 = 3;
const SHOW_KEYS: u8 = 5;
/// Kinds of keys, and how many fit into one message.
const NORMAL_KEYS: u8 = 1;
const LOGO_KEYS: u8 = 0x10;
const KEYS_AT_ONCE: usize = 14;
/// The keyboard needs 40 ms for a picture.
const FRAME: Duration = Duration::from_millis(70);
const RETRY: Duration = Duration::from_secs(5);
const ANSWER_TIMEOUT: Duration = Duration::from_millis(500);

const KEYS: u8 = 0;
const LOGO: u8 = 1;

const COLOR: u8 = 1;
const COLOR_CYCLE: u8 = 3;
const WAVE: u8 = 4;
/// Number, direction of a wave, and whether it has a color. These are all that
/// the keyboard has. The last one starts at a key when it is pressed.
const EFFECTS: [(Effect, u8, u8, bool); 6] = [
    (Effect::Breathing, 2, 0, true),
    (Effect::ColorCycle, COLOR_CYCLE, 0, false),
    (Effect::Wave, WAVE, 1, false),
    (Effect::VerticalWave, WAVE, 2, false),
    (Effect::CenterWave, WAVE, 3, false),
    (Effect::Ripple, 5, 0, false),
];
/// Milliseconds of one round.
const SLOWEST: u16 = 20_000;
const FASTEST: u16 = 1_000;

type Message = [u8; 20];
type LargeMessage = [u8; 64];

fn effects() -> impl Iterator<Item = EffectInfo> {
    let own = EFFECTS.iter().map(|&(effect, _, _, has_color)| EffectInfo {
        effect,
        name: effect.name(),
        has_color,
        has_speed: true,
        has_brightness: has_color,
        drawn_by_app: false,
    });
    own.chain(DRAWN.map(|effect| EffectInfo {
        effect,
        name: effect.name(),
        has_color: true,
        has_speed: true,
        has_brightness: true,
        drawn_by_app: true,
    }))
}

/// `None` if the keyboard shows it itself.
fn drawn(lighting: Lighting) -> Option<Drawing> {
    match lighting {
        Lighting::Effect {
            effect,
            color,
            brightness,
            speed,
        } if DRAWN.contains(&effect) => Some(Drawing {
            effect,
            color,
            brightness,
            speed,
        }),
        _ => None,
    }
}

fn key_message(kind: u8, keys: &[(u8, Rgb)]) -> LargeMessage {
    let mut message = [0; 64];
    let code = SET_KEYS << 4 | SOFTWARE;
    message[..4].copy_from_slice(&[VERY_LONG, ITSELF, KEY_COLORS_INDEX, code]);
    message[5] = kind;
    message[7] = keys.len() as u8;
    for (bytes, (id, Rgb([r, g, b]))) in message[8..].as_chunks_mut().0.iter_mut().zip(keys) {
        *bytes = [*id, *r, *g, *b];
    }
    message
}

fn message(feature: u8, function: u8, data: &[u8]) -> Message {
    let mut message = [0; 20];
    message[..4].copy_from_slice(&[LONG, ITSELF, feature, function << 4 | SOFTWARE]);
    message[4..4 + data.len()].copy_from_slice(data);
    message
}

/// `None` if the keyboard does not have the effect.
fn command(part: u8, lighting: Lighting) -> Option<Message> {
    let (number, direction, Rgb([r, g, b]), period) = match lighting {
        Lighting::Off => (COLOR, 0, Rgb([0; 3]), 0),
        Lighting::Static { color, brightness } => (COLOR, 0, dim(color, brightness.min(100)), 0),
        Lighting::Effect {
            effect,
            color,
            brightness,
            speed,
        } => {
            let (_, number, direction, has_color) = EFFECTS.iter().find(|(e, ..)| *e == effect)?;
            let faster = u32::from(SLOWEST - FASTEST) * u32::from(speed.min(100)) / 100;
            let color = if *has_color { color } else { Rgb([0; 3]) };
            // The logo is a single light and only has the first ones.
            let (number, direction) = if part == LOGO && *number >= WAVE {
                (COLOR_CYCLE, 0)
            } else {
                (*number, *direction)
            };
            (
                number,
                direction,
                dim(color, brightness.min(100)),
                SLOWEST - faster as u16,
            )
        }
    };
    let [high, low] = period.to_be_bytes();
    // The last byte would store it if it was 1.
    let data = [
        part, number, r, g, b, high, low, high, low, direction, 0x64, high, 0,
    ];
    Some(message(LIGHTING_INDEX, SHOW, &data))
}

struct Keyboard {
    device: HidDevice,
    /// For messages with colors of keys. The answers come on `device`.
    large: HidDevice,
}

impl Keyboard {
    fn open() -> Result<Self, String> {
        HidApi::disable_device_discovery(); // Only look for this vendor.
        let mut api = HidApi::new().map_err(|e| e.to_string())?;
        api.add_devices(USB_ID.0, USB_ID.1)
            .map_err(|e| e.to_string())?;
        let open = |channel| {
            api.device_list()
                .find(|d| {
                    (d.vendor_id(), d.product_id()) == USB_ID
                        && (d.usage_page(), d.usage()) == channel
                })
                .ok_or("The keyboard was not found")?
                .open_device(&api)
                .map_err(|e| e.to_string())
        };
        let keyboard = Self {
            device: open(CHANNEL)?,
            large: open(LARGE_CHANNEL)?,
        };
        for (feature, index) in [(LIGHTING, LIGHTING_INDEX), (KEY_COLORS, KEY_COLORS_INDEX)] {
            let answer = keyboard.ask(&message(0, 0, &feature.to_be_bytes()))?;
            if answer[4] != index {
                log::warn!("keyboard: feature {feature:#x} is at {:#x}", answer[4]);
                return Err("This version of the keyboard is not supported".into());
            }
        }
        log::info!("keyboard: connected");
        Ok(keyboard)
    }

    fn ask(&self, message: &Message) -> Result<Message, String> {
        self.device.write(message).map_err(|e| e.to_string())?;
        self.answer_to(message)
    }

    fn answer_to(&self, message: &[u8]) -> Result<Message, String> {
        let start = Instant::now();
        while start.elapsed() < ANSWER_TIMEOUT {
            let mut answer = [0; 20];
            self.device
                .read_timeout(&mut answer, 50)
                .map_err(|e| e.to_string())?;
            if answer[2..5] == [ERROR, message[2], message[3]] {
                return Err(format!(
                    "The keyboard refused a setting (error {})",
                    answer[5]
                ));
            }
            if answer[2..4] == message[2..4] {
                return Ok(answer);
            }
        }
        Err("The keyboard does not answer".into())
    }

    /// Effects stay after the control is given back, and the light button works.
    fn show(&self, lighting: Lighting) -> Result<(), String> {
        let control = |on| self.ask(&message(LIGHTING_INDEX, CONTROL, &[u8::from(on)]));
        control(true)?;
        let result = [KEYS, LOGO].into_iter().try_for_each(|part| {
            let command = command(part, lighting)
                .ok_or_else(|| format!("{NAME} does not have this effect"))?;
            self.ask(&command).map(|_| ())
        });
        control(false)?;
        result
    }

    fn draw(&self, drawing: &Drawing, seconds: f32) -> Result<(), String> {
        let colored = |key: &Key| (key.id, drawing.color_at(&key.spot(), seconds));
        let keys = patterns::KEYS.each_ref().map(colored);
        let logo = [colored(&patterns::LOGO)];
        let parts = keys.chunks(KEYS_AT_ONCE).map(|keys| (NORMAL_KEYS, keys));
        for (kind, keys) in parts.chain([(LOGO_KEYS, &logo[..])]) {
            let message = key_message(kind, keys);
            self.large.write(&message).map_err(|e| e.to_string())?;
            self.answer_to(&message)?;
        }
        self.ask(&message(KEY_COLORS_INDEX, SHOW_KEYS, &[]))?;
        Ok(())
    }
}

#[derive(Default)]
struct State {
    keyboard: Option<Keyboard>,
    lighting: Option<Lighting>,
    problem: Option<String>,
    /// Counts changes, so that a thread that draws ends when there is a new one.
    change: u64,
}

impl State {
    fn use_keyboard(
        &mut self,
        action: impl FnOnce(&Keyboard) -> Result<(), String>,
    ) -> Result<(), String> {
        let result = match self.keyboard.take() {
            Some(keyboard) => Ok(keyboard),
            None => Keyboard::open(),
        }
        .and_then(|keyboard| {
            action(&keyboard)?;
            self.keyboard = Some(keyboard);
            Ok(())
        });
        if let Err(problem) = &result {
            log::warn!("keyboard: {problem}");
        }
        self.problem = result.as_ref().err().cloned();
        result
    }
}

fn show(shared: &Arc<Mutex<State>>, lighting: Lighting) -> Result<(), String> {
    let mut state = lock(shared);
    let drawing = drawn(lighting);
    if let Some(drawing) = &drawing {
        state.use_keyboard(|keyboard| keyboard.draw(drawing, 0.0))?;
    } else {
        state.use_keyboard(|keyboard| {
            if matches!(
                lighting,
                Lighting::Effect {
                    effect: Effect::Ripple,
                    ..
                }
            ) {
                // It starts from what is shown.
                keyboard.show(Lighting::Off)?;
            }
            keyboard.show(lighting)
        })?;
    }
    state.lighting = Some(lighting);
    state.change += 1;
    if let Some(drawing) = drawing {
        let (shared, change) = (shared.clone(), state.change);
        thread::spawn(move || draw(&shared, &drawing, change));
    }
    Ok(())
}

/// Until something else is shown.
fn draw(shared: &Mutex<State>, drawing: &Drawing, change: u64) {
    let start = Instant::now();
    loop {
        let frame = Instant::now();
        {
            let mut state = lock(shared);
            if state.change != change {
                return;
            }
            let seconds = start.elapsed().as_secs_f32();
            if state
                .use_keyboard(|keyboard| keyboard.draw(drawing, seconds))
                .is_err()
            {
                drop(state);
                thread::sleep(RETRY);
                continue;
            }
        }
        // Never without a pause, so that others get to the state.
        let rest = FRAME.saturating_sub(frame.elapsed());
        thread::sleep(rest.max(Duration::from_millis(10)));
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
            let lighting = lock(&shared).lighting;
            match lighting {
                Some(lighting) if is_connected() => show(&shared, lighting).is_ok(),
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
            *state = State {
                change: state.change + 1,
                ..State::default()
            };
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
        show(&self.state, lighting)
    }

    /// Nobody draws any more, so the color of the effect stays.
    fn stop(&self) {
        let lighting = lock(&self.state).lighting;
        if let Some(Drawing {
            color, brightness, ..
        }) = lighting.and_then(drawn)
            && is_connected()
        {
            // A failure is in the log.
            let _ = show(&self.state, Lighting::Static { color, brightness });
        }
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
        let ripple = Lighting::Effect {
            effect: Effect::Ripple,
            color: Rgb([0; 3]),
            brightness: 100,
            speed: 100,
        };
        assert_eq!(command(KEYS, ripple).unwrap()[5], 5);
        assert_eq!(command(LOGO, ripple).unwrap()[5], COLOR_CYCLE);
        let rhythm = Lighting::Effect {
            effect: Effect::Rhythm,
            color: Rgb([0; 3]),
            brightness: 0,
            speed: 0,
        };
        assert_eq!(command(KEYS, rhythm), None);
        assert_eq!(drawn(rhythm), None);
    }

    #[test]
    fn builds_colors_of_keys_as_openrgb_does() {
        let message = key_message(1, &[(4, Rgb([1, 2, 3])), (5, Rgb([6, 7, 8]))]);
        let start = [0x12, 0xff, 0x0c, 0x3e, 0, 1, 0, 2, 4, 1, 2, 3, 5, 6, 7, 8];
        assert_eq!(message[..16], start);
        assert!(message[16..].iter().all(|byte| *byte == 0));
        let full = key_message(1, &[(9, Rgb([9; 3])); KEYS_AT_ONCE]);
        assert_eq!((full[7], full[63]), (14, 9));
    }

    #[test]
    #[ignore = "needs the keyboard, only reads"]
    fn real_keyboard_has_the_lighting() {
        HidApi::disable_device_discovery();
        let mut api = HidApi::new().unwrap();
        api.add_devices(USB_ID.0, USB_ID.1).unwrap();
        for info in api.device_list() {
            println!("{:04x}:{:04x}", info.usage_page(), info.usage());
        }
        assert!(is_connected());
        let keyboard = Keyboard::open().unwrap();
        let ask = |feature, function, data: &[u8]| {
            keyboard
                .ask(&message(feature, function, data))
                .map(|answer| answer[4..].to_vec())
        };
        for id in [0x8080u16, 0x8081, 0x4522, 0x8100, 0x8040] {
            println!("feature {id:x}: {:02x?}", ask(0, 0, &id.to_be_bytes()));
        }
        println!("lights: {:02x?}", ask(LIGHTING_INDEX, 0, &[]));
        for part in [KEYS, LOGO] {
            let info = ask(LIGHTING_INDEX, 1, &[part]).unwrap();
            println!("part {part}: {info:02x?}");
            for effect in 0..info[3] {
                println!("  {:02x?}", ask(LIGHTING_INDEX, 2, &[part, effect]));
            }
        }
    }

    #[test]
    #[ignore = "needs the keyboard, and changes its color"]
    fn real_keyboard_shows_colors() {
        let adapter = LogitechKeyboardAdapter::start();
        // The keyboard tells the color of its keys, starting with A.
        let first_key = || {
            HidApi::disable_device_discovery();
            let mut api = HidApi::new().unwrap();
            api.add_devices(USB_ID.0, USB_ID.1).unwrap();
            let open = |usage| {
                api.device_list()
                    .find(|d| (d.product_id(), d.usage()) == (USB_ID.1, usage))
                    .unwrap()
                    .open_device(&api)
                    .unwrap()
            };
            let (asking, answering) = (open(0x0602), open(0x0604));
            asking.write(&message(0x0c, 2, &[0, 1, 0, 0, 0])).unwrap();
            let mut answer = [0; 64];
            answering.read_timeout(&mut answer, 500).unwrap();
            [answer[9], answer[10], answer[11]]
        };
        for color in [[255, 0, 0], [0, 255, 0]] {
            let lighting = Lighting::Static {
                color: Rgb(color),
                brightness: 100,
            };
            adapter.apply(DEVICE_ID, None, lighting).unwrap();
            assert_eq!(first_key(), color);
            std::thread::sleep(Duration::from_secs(15));
        }
        for effect in effects().map(|info| info.effect) {
            println!("{effect:?}");
            let lighting = Lighting::Effect {
                effect,
                color: Rgb([0, 160, 255]),
                brightness: 100,
                speed: 50,
            };
            adapter.apply(DEVICE_ID, None, lighting).unwrap();
            std::thread::sleep(Duration::from_secs(5));
            assert_eq!(adapter.snapshot().integration.message, None);
        }
        adapter.stop();
        assert_eq!(first_key(), [0, 160, 255]);
    }
}
