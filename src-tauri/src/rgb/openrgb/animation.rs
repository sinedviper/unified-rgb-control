//! Effects drawn by this app, for devices that only show fixed colors.
//!
//! Frames are streamed, so this is only for devices that do not store them.

use std::{collections::BTreeMap, ops::Range, time::Duration};

use super::{Controller, dim, pack};
use crate::devices::{
    Rgb,
    effects::{Effect, EffectInfo},
};

/// OpenRGB needs about 365 ms to write one frame to the MSI board. Sending them
/// faster only makes everything else wait.
pub const FRAME: Duration = Duration::from_millis(400);

/// Seconds one round takes. Shorter ones would have too few frames.
const SLOWEST: f32 = 40.0;
const FASTEST: f32 = 6.0;
/// Frames that a flash is on, and then off.
const FLASH_FRAMES: (f32, f32) = (6.0, 2.0);

const fn info(effect: Effect, name: &'static str, has_color: bool) -> EffectInfo {
    EffectInfo {
        effect,
        name,
        has_color,
        has_speed: true,
        has_brightness: true,
        drawn_by_app: true,
    }
}

pub const EFFECTS: [EffectInfo; 4] = [
    info(Effect::Breathing, "Breathing", true),
    info(Effect::ColorCycle, "Color cycle", false),
    info(Effect::Rainbow, "Rainbow", false),
    info(Effect::Flashing, "Flashing", true),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub info: EffectInfo,
    pub color: Rgb,
    pub brightness: u8,
    pub speed: u8,
}

impl Settings {
    /// What is left on the device when the animation ends.
    pub fn resting_color(&self) -> u32 {
        pack(dim(self.color, self.brightness))
    }

    /// `position` is the place on the device, from 0 to 1.
    fn color_at(&self, seconds: f32, position: f32) -> u32 {
        let speed = f32::from(self.speed.min(100)) / 100.0;
        let period = SLOWEST * (FASTEST / SLOWEST).powf(speed);
        let phase = seconds / period;
        let color = match self.info.effect {
            Effect::ColorCycle => hue(phase),
            Effect::Rainbow => hue(phase + position),
            Effect::Flashing => {
                let (slow, fast) = FLASH_FRAMES;
                let frames = (slow + (fast - slow) * speed).round();
                let frame = (seconds / FRAME.as_secs_f32()).round();
                let is_on = (frame / frames).floor() % 2.0 == 0.0;
                scale(self.color, if is_on { 1.0 } else { 0.0 })
            }
            Effect::Breathing => {
                let level = 0.5 + 0.5 * (phase * std::f32::consts::TAU).cos();
                // Eyes see dark colors as brighter than they are.
                scale(self.color, level * level)
            }
            _ => self.color,
        };
        pack(dim(color, self.brightness))
    }
}

fn scale(Rgb(channels): Rgb, level: f32) -> Rgb {
    Rgb(channels.map(|c| (f32::from(c) * level).round() as u8))
}

fn hue(turns: f32) -> Rgb {
    let h = turns.rem_euclid(1.0) * 6.0;
    let channel = |offset: f32| {
        let k = (offset + h) % 6.0;
        ((1.0 - k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
    };
    Rgb([channel(5.0), channel(3.0), channel(1.0)])
}

/// A device with at least one animated zone.
#[derive(Debug, Clone)]
pub struct Animated {
    pub name: String,
    /// The colors of all LEDs without the animation.
    pub base: Vec<u32>,
    pub zones: BTreeMap<usize, (Range<usize>, Settings)>,
}

impl Animated {
    pub fn new(controller: &Controller) -> Self {
        Self {
            name: controller.name.clone(),
            base: controller.colors.clone(),
            zones: BTreeMap::new(),
        }
    }

    /// Animates one zone or all of them.
    pub fn start(&mut self, controller: &Controller, zone: Option<usize>, settings: Settings) {
        for index in 0..controller.zones.len() {
            if zone.is_some_and(|zone| zone != index) {
                continue;
            }
            if let Some(range) = controller.zone_colors(index).filter(|r| !r.is_empty()) {
                self.base[range.clone()].fill(settings.resting_color());
                self.zones.insert(index, (range, settings));
            }
        }
    }

    /// Fits the animation to a device whose zones may have changed their size.
    pub fn refit(&mut self, controller: &Controller) {
        let zones = std::mem::take(&mut self.zones);
        self.base = controller.colors.clone();
        for (zone, (_, settings)) in zones {
            self.start(controller, Some(zone), settings);
        }
    }

    pub fn frame(&self, seconds: f32) -> Vec<u32> {
        let mut colors = self.base.clone();
        let count = colors.len().max(1) as f32;
        for (range, settings) in self.zones.values() {
            for led in range.clone() {
                colors[led] = settings.color_at(seconds, led as f32 / count);
            }
        }
        colors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(effect: Effect) -> Settings {
        Settings {
            info: *EFFECTS.iter().find(|e| e.effect == effect).unwrap(),
            color: Rgb([200, 0, 0]),
            brightness: 50,
            speed: 100,
        }
    }

    #[test]
    fn hues_go_around_the_color_wheel() {
        assert_eq!(hue(0.0), Rgb([255, 0, 0]));
        assert_eq!(hue(1.0 / 3.0), Rgb([0, 255, 0]));
        assert_eq!(hue(2.0 / 3.0), Rgb([0, 0, 255]));
        assert_eq!(hue(1.0), hue(0.0));
    }

    #[test]
    fn breathing_goes_from_the_dimmed_color_to_black() {
        let breathing = settings(Effect::Breathing);
        assert_eq!(breathing.color_at(0.0, 0.0), 100);
        assert_eq!(breathing.color_at(FASTEST / 2.0, 0.0), 0);
        assert_eq!(breathing.resting_color(), 100);
    }

    #[test]
    fn flashing_is_on_as_long_as_it_is_off() {
        let flashing = settings(Effect::Flashing);
        let lit = |frame: u32| flashing.color_at(frame as f32 * FRAME.as_secs_f32(), 0.0) != 0;
        let frames: Vec<_> = (0..8).map(lit).collect();
        assert_eq!(frames, [true, true, false, false, true, true, false, false]);
    }

    #[test]
    fn only_a_rainbow_differs_between_leds() {
        let color = |effect, position| settings(effect).color_at(0.3, position);
        assert_ne!(color(Effect::Rainbow, 0.0), color(Effect::Rainbow, 0.5));
        assert_eq!(
            color(Effect::ColorCycle, 0.0),
            color(Effect::ColorCycle, 0.5)
        );
    }
}
