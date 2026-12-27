//! Lighting of a Gigabyte graphics card, which has a light controller on the I2C
//! bus of the card.
//!
//! The format was learned from `GigabyteRGBFusion2BlackwellGPUController.cpp` of
//! OpenRGB. Only two of its commands are used: the question whether it is there,
//! and the one that shows an effect. The one that stores it (`0x13`) is left
//! out on purpose. See "GPU" in DEVELOPMENT_PLAN.md.

use std::{
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant, SystemTime},
};

use super::{nvapi::Gpu, openrgb::dim};
use crate::devices::{
    AdapterSnapshot, Device, DeviceKind, Integration, IntegrationState, Lighting, Rgb,
    adapters::DeviceAdapter,
    effects::{ActiveEffect, Effect, EffectInfo},
};

const ID: &str = "gigabyte-gpu";
const DEVICE_ID: &str = "gpu";
/// The name OpenRGB gives this card. Profiles find it by this name.
pub const NAME: &str = "Gigabyte GeForce RTX 5070 Ti Eagle OC ICE";
/// Device and NVIDIA, subsystem and Gigabyte. Other cards can have something
/// else at the same address, so they are never touched.
const PCI_ID: (u32, u32) = (0x2c05_10de, 0x4182_1458);
const ADDRESS: u8 = 0x75;

const SIZE: usize = 64;
const ASK: u8 = 0x10;
const SHOW: u8 = 0x12;
/// How the controller starts its answer.
const ANSWER: [u8; 3] = [1, 1, 1];

const STATIC: u8 = 1;
/// Number, and whether it has a color.
const EFFECTS: [(Effect, u8, bool); 4] = [
    (Effect::Breathing, 2, true),
    (Effect::ColorCycle, 5, false),
    (Effect::Flashing, 3, true),
    (Effect::DoubleFlash, 4, true),
];
const SPEEDS: (u8, u8) = (1, 6);
const BRIGHTNESSES: (u8, u8) = (1, 10);

/// The controller takes at most nine changes per second.
const MIN_INTERVAL: Duration = Duration::from_millis(120);
const RETRY_AFTER: Duration = Duration::from_secs(30);
/// The clock jumps further than this when the PC has slept.
const SLEPT: Duration = Duration::from_secs(15);
const CHECK_CLOCK: Duration = Duration::from_secs(5);
const ATTEMPTS_AFTER_SLEEP: usize = 5;

type Command = [u8; SIZE];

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

fn scale(percent: u8, (min, max): (u8, u8)) -> u8 {
    let percent = u32::from(percent.min(100));
    min + ((u32::from(max - min) * percent + 50) / 100) as u8
}

/// `None` if the card does not have the effect.
fn command(lighting: Lighting) -> Option<Command> {
    let full = BRIGHTNESSES.1;
    let (number, speed, brightness, Rgb([r, g, b])) = match lighting {
        Lighting::Off => (STATIC, 0, full, Rgb([0; 3])),
        Lighting::Static { color, brightness } => {
            (STATIC, 0, scale(brightness, BRIGHTNESSES), color)
        }
        Lighting::Effect {
            effect,
            color,
            brightness,
            speed,
        } => {
            let (_, number, has_color) = EFFECTS.iter().find(|(e, ..)| *e == effect)?;
            let color = if *has_color { color } else { Rgb([0; 3]) };
            let speed = scale(speed, SPEEDS);
            if effect == Effect::Breathing {
                // It always goes up to the full brightness.
                (*number, speed, full, dim(color, brightness.min(100)))
            } else {
                (*number, speed, scale(brightness, BRIGHTNESSES), color)
            }
        }
    };
    let mut command = [0; SIZE];
    command[..8].copy_from_slice(&[SHOW, 1, number, speed, brightness, r, g, b]);
    Some(command)
}

struct Card(Gpu);

impl Card {
    /// `None` if this PC does not have the card.
    fn open() -> Result<Option<Self>, String> {
        let Some(gpu) = Gpu::find(PCI_ID.0, PCI_ID.1)? else {
            return Ok(None);
        };
        let mut question = [0; SIZE];
        question[..2].copy_from_slice(&[ASK, 1]);
        gpu.write(ADDRESS, &question)?;
        let mut answer = [0; 4];
        gpu.read(ADDRESS, &mut answer)?;
        if !answer.starts_with(&ANSWER) {
            return Err(format!(
                "The light controller of the graphics card gave an unknown answer: {answer:02x?}"
            ));
        }
        Ok(Some(Self(gpu)))
    }

    fn show(&self, command: &Command) -> Result<(), String> {
        self.0.write(ADDRESS, command)
    }
}

#[derive(Default)]
struct State {
    card: Option<Card>,
    /// There is no such card, so do not look again.
    missing: bool,
    problem: Option<String>,
    last_attempt: Option<Instant>,
    last_change: Option<Instant>,
    lighting: Option<Lighting>,
}

impl State {
    fn connect(&mut self) {
        let recent = self
            .last_attempt
            .is_some_and(|time| time.elapsed() < RETRY_AFTER);
        if self.card.is_some() || self.missing || recent {
            return;
        }
        self.last_attempt = Some(Instant::now());
        match Card::open() {
            Ok(Some(card)) => {
                log::info!("graphics card: connected");
                self.card = Some(card);
                self.problem = None;
            }
            Ok(None) => self.missing = true,
            Err(problem) => {
                log::warn!("graphics card: {problem}");
                self.problem = Some(problem);
            }
        }
    }

    fn show(&mut self, command: &Command) -> Result<(), String> {
        self.connect();
        let card = self.card.as_ref().ok_or_else(|| {
            let missing = "The graphics card was not found".into();
            self.problem.clone().unwrap_or(missing)
        })?;
        if let Some(time) = self.last_change {
            thread::sleep(MIN_INTERVAL.saturating_sub(time.elapsed()));
        }
        let result = card.show(command);
        self.last_change = Some(Instant::now());
        if let Err(problem) = &result {
            log::warn!("graphics card: {problem}");
            // The driver may have been restarted, so look for the card again.
            self.card = None;
            self.last_attempt = None;
        }
        result
    }
}

#[derive(Default)]
pub struct GigabyteGpuAdapter {
    state: Arc<Mutex<State>>,
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

impl GigabyteGpuAdapter {
    pub fn start() -> Self {
        let adapter = Self::default();
        let state = adapter.state.clone();
        thread::spawn(move || {
            let mut clock = SystemTime::now();
            loop {
                thread::sleep(CHECK_CLOCK);
                if clock.elapsed().is_ok_and(|time| time > SLEPT) {
                    show_after_sleep(&state);
                }
                clock = SystemTime::now();
                if lock(&state).missing {
                    return;
                }
            }
        });
        adapter
    }
}

/// The card may have lost its color. Its driver can need a moment.
fn show_after_sleep(state: &Mutex<State>) {
    for _ in 0..ATTEMPTS_AFTER_SLEEP {
        {
            let mut state = lock(state);
            let Some(command) = state.lighting.and_then(command) else {
                return;
            };
            if state.show(&command).is_ok() {
                log::info!("graphics card: color was sent again after sleep");
                return;
            }
        }
        thread::sleep(CHECK_CLOCK);
    }
}

impl DeviceAdapter for GigabyteGpuAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let mut state = lock(&self.state);
        state.connect();
        let (integration, message) = if state.card.is_some() {
            (IntegrationState::Connected, None)
        } else if state.problem.is_some() {
            (IntegrationState::Error, state.problem.clone())
        } else {
            let message = "Only the Gigabyte RTX 5070 Ti Eagle OC ICE is supported.";
            (IntegrationState::Disconnected, Some(message.into()))
        };
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "Gigabyte graphics card".into(),
                state: integration,
                message,
            },
            devices: state
                .card
                .iter()
                .map(|_| to_device(state.lighting))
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
            return Err("This light of the graphics card does not exist".into());
        }
        let command =
            command(lighting).ok_or_else(|| format!("{NAME} does not have this effect"))?;
        let mut state = lock(&self.state);
        state.show(&command)?;
        state.lighting = Some(lighting);
        Ok(())
    }
}

fn to_device(lighting: Option<Lighting>) -> Device {
    let (mode, color, brightness, effect) = match lighting {
        None => (None, None, 100, None),
        Some(Lighting::Off) => (Some("Off"), None, 100, None),
        Some(Lighting::Static { color, brightness }) => {
            (Some("Static"), Some(color), brightness, None)
        }
        Some(Lighting::Effect {
            effect,
            color,
            brightness,
            speed,
        }) => {
            let active = effects()
                .find(|info| info.effect == effect)
                .map(|info| ActiveEffect::new(&info, color, speed));
            (Some(effect.name()), None, brightness, active)
        }
    };
    Device {
        id: DEVICE_ID.into(),
        integration_id: ID.into(),
        name: NAME.into(),
        vendor: "Gigabyte".into(),
        kind: DeviceKind::Gpu,
        active_mode: mode.map(Into::into),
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

    const RED: Rgb = Rgb([255, 0, 0]);

    fn effect(effect: Effect) -> Lighting {
        Lighting::Effect {
            effect,
            color: RED,
            brightness: 50,
            speed: 100,
        }
    }

    #[test]
    fn builds_commands() {
        let build = |lighting| command(lighting).map(|c| c[..11].to_vec());
        let half = Lighting::Static {
            color: RED,
            brightness: 50,
        };
        // The brightness goes from 1 to 10.
        let expected = vec![0x12, 1, 1, 0, 6, 255, 0, 0, 0, 0, 0];
        assert_eq!(build(half), Some(expected));
        let off = vec![0x12, 1, 1, 0, 10, 0, 0, 0, 0, 0, 0];
        assert_eq!(build(Lighting::Off), Some(off));
        let breathing = vec![0x12, 1, 2, 6, 10, 128, 0, 0, 0, 0, 0];
        assert_eq!(build(effect(Effect::Breathing)), Some(breathing));
        let cycle = vec![0x12, 1, 5, 6, 6, 0, 0, 0, 0, 0, 0];
        assert_eq!(build(effect(Effect::ColorCycle)), Some(cycle));
        assert_eq!(build(effect(Effect::Rainbow)), None);
        assert_eq!((scale(0, SPEEDS), scale(200, SPEEDS)), (1, 6));
    }

    #[test]
    fn never_builds_the_command_that_stores() {
        let all = EFFECTS.iter().map(|(e, ..)| effect(*e));
        for lighting in all.chain([Lighting::Off]) {
            assert_eq!(command(lighting).unwrap()[0], SHOW);
        }
    }

    #[test]
    fn shows_what_was_chosen() {
        let device = to_device(Some(effect(Effect::Flashing)));
        assert_eq!((device.color, device.brightness), (None, 50));
        assert_eq!(device.effect.unwrap().color, Some(RED));
        assert_eq!(to_device(Some(Lighting::Off)).color, None);
        assert_eq!(to_device(None).effects.len(), EFFECTS.len());
    }

    #[test]
    #[ignore = "needs the graphics card, asks its light controller"]
    fn real_card_answers() {
        let start = Instant::now();
        assert!(Card::open().unwrap().is_some());
        println!("{:?}", start.elapsed());
    }

    #[test]
    #[ignore = "needs the graphics card, and changes its color"]
    fn real_card_shows_colors() {
        let adapter = GigabyteGpuAdapter::default();
        let fixed = |color| Lighting::Static {
            color: Rgb(color),
            brightness: 100,
        };
        let colors = [[255, 0, 0], [0, 255, 0], [0, 0, 255]].map(fixed);
        for lighting in colors {
            let start = Instant::now();
            adapter.apply(DEVICE_ID, None, lighting).unwrap();
            println!("{:?}", start.elapsed());
            thread::sleep(Duration::from_secs(3));
        }
    }
}
