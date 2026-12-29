//! What the lights of the mouse show, and the adapter that offers them.

use std::sync::{Arc, Mutex};

use super::{State, hidpp::MODEL, lock};
use crate::devices::{
    AdapterSnapshot, Battery, Device, DeviceKind, Integration, IntegrationState, Lighting, Rgb,
    adapters::DeviceAdapter,
    effects::{ActiveEffect, Effect, EffectInfo},
};

pub const ID: &str = "logitech";
const DEVICE_ID: &str = "mouse";

const STATIC: u16 = 0x0001;
/// Effects of this app with their number in feature 0x8071, and whether they
/// have a color.
const EFFECTS: [(Effect, u16, bool); 2] = [
    (Effect::Breathing, 0x000a, true),
    (Effect::ColorCycle, 0x0003, false),
];
/// Milliseconds of one round, as in OpenRGB.
const SLOWEST: u16 = 20_000;
const FASTEST: u16 = 1_000;

/// The mouse numbers its effects itself: the position is what it wants to
/// hear, the value tells which effect it is.
pub type Offered = Vec<u16>;

/// The effect, its ten settings, and whether the mouse stores it. Without
/// storing, it accepts effects but does not show them, according to OpenRGB.
pub type Command = [u8; 12];

/// `None` if the mouse does not have the effect.
pub fn command(offered: &Offered, lighting: Lighting) -> Option<Command> {
    let number = match lighting {
        Lighting::Off | Lighting::Static { .. } => STATIC,
        Lighting::Effect { effect, .. } => EFFECTS.iter().find(|(e, ..)| *e == effect)?.1,
    };
    let index = offered.iter().position(|offered| *offered == number)?;
    let mut command = [0; 12];
    command[0] = index as u8;
    let settings = &mut command[1..];
    match lighting {
        Lighting::Off => return Some(command),
        Lighting::Static { color, brightness } => {
            let Rgb(color) = dim(color, brightness);
            settings[..3].copy_from_slice(&color);
            // Marks a fixed color. Black without it is "off".
            settings[3] = if color == [0; 3] { 0 } else { 2 };
        }
        Lighting::Effect {
            effect,
            color: Rgb(color),
            brightness,
            speed,
        } => {
            let period = period(speed).to_be_bytes();
            let brightness = brightness.min(100);
            if effect == Effect::Breathing {
                settings[..3].copy_from_slice(&color);
                settings[3..5].copy_from_slice(&period);
                settings[6] = brightness;
            } else {
                settings[5..7].copy_from_slice(&period);
                settings[7] = brightness;
            }
        }
    }
    command[11] = 1;
    Some(command)
}

fn period(speed: u8) -> u16 {
    let faster = u32::from(SLOWEST - FASTEST) * u32::from(speed.min(100)) / 100;
    SLOWEST - faster as u16
}

/// The mouse has no brightness for fixed colors.
fn dim(Rgb(color): Rgb, percent: u8) -> Rgb {
    let percent = u32::from(percent.min(100));
    Rgb(color.map(|c| ((u32::from(c) * percent + 50) / 100) as u8))
}

fn effects(offered: &Offered) -> Vec<EffectInfo> {
    EFFECTS
        .iter()
        .filter(|(_, number, _)| offered.contains(number))
        .map(|&(effect, _, has_color)| EffectInfo {
            effect,
            name: effect.name(),
            has_color,
            has_speed: true,
            has_brightness: true,
            drawn_by_app: false,
        })
        .collect()
}

pub struct LogitechAdapter {
    pub(super) state: Arc<Mutex<State>>,
}

impl DeviceAdapter for LogitechAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let state = lock(&self.state);
        // A sleeping mouse stays in the list. It gets its color when it wakes up.
        let devices: Vec<_> = state
            .offered
            .iter()
            .map(|offered| to_device(state.model.unwrap_or(MODEL), offered, state.lighting))
            .collect();
        let (integration, message) = if state.lighting_problem.is_some() {
            (IntegrationState::Error, state.lighting_problem.clone())
        } else if devices.is_empty() {
            let message = "Switch the mouse on or move it to wake it up.";
            (IntegrationState::Disconnected, Some(message.into()))
        } else {
            (IntegrationState::Connected, None)
        };
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "Logitech mouse".into(),
                state: integration,
                message,
            },
            devices,
        }
    }

    /// The last known one while the mouse sleeps.
    fn battery(&self) -> Option<Battery> {
        lock(&self.state).battery
    }

    /// The thread of the mouse sends it.
    fn apply(
        &self,
        device_id: &str,
        zone: Option<usize>,
        lighting: Lighting,
    ) -> Result<(), String> {
        if device_id != DEVICE_ID || zone.is_some() {
            return Err("This mouse light does not exist".into());
        }
        let mut state = lock(&self.state);
        let offered = state.offered.as_ref().ok_or("The mouse was not found")?;
        if command(offered, lighting).is_none() {
            let model = state.model.unwrap_or(MODEL);
            return Err(format!("{model} does not have this effect"));
        }
        state.lighting = Some(lighting);
        state.lighting_changed = true;
        Ok(())
    }
}

fn to_device(model: &str, offered: &Offered, lighting: Option<Lighting>) -> Device {
    let effects = effects(offered);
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
            let active = effects
                .iter()
                .find(|info| info.effect == effect)
                .map(|info| ActiveEffect::new(info, color, speed));
            let color = active.and_then(|active| active.color);
            (Some(effect.name()), color, brightness, active)
        }
    };
    Device {
        id: DEVICE_ID.into(),
        integration_id: ID.into(),
        name: model.into(),
        vendor: "Logitech".into(),
        kind: DeviceKind::Mouse,
        active_mode: mode.map(Into::into),
        color,
        supports_color: true,
        supports_zones: false,
        brightness,
        effect,
        effects,
        zones: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb([255, 0, 0]);

    /// Read from a real mouse: off, static, breathing, color cycle.
    fn offered() -> Offered {
        vec![0, 0x0001, 0x000a, 0x0003]
    }

    fn effect(effect: Effect) -> Lighting {
        Lighting::Effect {
            effect,
            color: RED,
            brightness: 60,
            speed: 100,
        }
    }

    #[test]
    fn builds_commands() {
        let build = |lighting| command(&offered(), lighting);
        let half = Lighting::Static {
            color: RED,
            brightness: 50,
        };
        assert_eq!(build(half), Some([1, 128, 0, 0, 2, 0, 0, 0, 0, 0, 0, 1]));
        assert_eq!(
            build(Lighting::Off),
            Some([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
        );
        assert_eq!(
            build(effect(Effect::Breathing)),
            Some([2, 255, 0, 0, 0x03, 0xe8, 0, 60, 0, 0, 0, 1])
        );
        assert_eq!(
            build(effect(Effect::ColorCycle)),
            Some([3, 0, 0, 0, 0, 0, 0x03, 0xe8, 60, 0, 0, 1])
        );
        assert_eq!(build(effect(Effect::Rain)), None);
        assert_eq!((period(0), period(200)), (SLOWEST, FASTEST));
    }

    #[test]
    fn keeps_the_color_for_a_mouse_that_sleeps() {
        let adapter = LogitechAdapter {
            state: Arc::default(),
        };
        let color = Lighting::Static {
            color: RED,
            brightness: 50,
        };
        assert!(adapter.snapshot().devices.is_empty());
        assert!(adapter.apply(DEVICE_ID, None, color).is_err());

        lock(&adapter.state).offered = Some(offered());
        adapter.apply(DEVICE_ID, None, color).unwrap();
        assert!(lock(&adapter.state).lighting_changed);
        let device = adapter.snapshot().devices.remove(0);
        assert_eq!((device.color, device.brightness), (Some(RED), 50));

        assert!(
            adapter
                .apply(DEVICE_ID, None, effect(Effect::Rain))
                .is_err()
        );
        adapter
            .apply(DEVICE_ID, None, effect(Effect::ColorCycle))
            .unwrap();
        let device = adapter.snapshot().devices.remove(0);
        assert_eq!(device.effect.unwrap().color, None);
    }
}
