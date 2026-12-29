//! Effects this app draws on devices that take a color for every light. The
//! same patterns as in the previews, see `src/features/lamps/effects.ts`.

use std::f32::consts::{PI, TAU};

use super::animation::hue;
use crate::devices::{Rgb, effects::Effect};

/// All of them have a color. The rest of the effects would look like one that
/// keyboards can show themselves.
pub const DRAWN: [Effect; 14] = [
    Effect::Rain,
    Effect::Galaxy,
    Effect::Meteor,
    Effect::Fountain,
    Effect::Flowers,
    Effect::Rotation,
    Effect::Windmill,
    Effect::Diagonal,
    Effect::Staircase,
    Effect::FlowingLight,
    Effect::Marquee,
    Effect::SinglePoint,
    Effect::Grid,
    Effect::Flashing,
];

const COLUMNS: f32 = 18.0;
const ROWS: f32 = 6.0;

/// The place of a light among all lights of a device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// From 0 at the left and at the top to 1.
    pub x: f32,
    pub y: f32,
    pub column: f32,
    pub row: f32,
    pub columns: f32,
    pub rows: f32,
    /// Its number, and how many there are.
    pub index: usize,
    pub count: usize,
}

/// The place of a key, in key widths from the top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    /// Its number in the USB standard for keyboards.
    pub id: u8,
    x: f32,
    row: u8,
}

const fn key(id: u8, x: f32, row: u8) -> Key {
    Key { id, x, row }
}

/// A keyboard without number pad. The keys of both the American and the
/// European layout are listed.
#[rustfmt::skip]
pub const KEYS: [Key; 89] = [
    key(0x29, 0.0, 0), key(0x3a, 2.0, 0), key(0x3b, 3.0, 0), key(0x3c, 4.0, 0),
    key(0x3d, 5.0, 0), key(0x3e, 6.5, 0), key(0x3f, 7.5, 0), key(0x40, 8.5, 0),
    key(0x41, 9.5, 0), key(0x42, 11.0, 0), key(0x43, 12.0, 0), key(0x44, 13.0, 0),
    key(0x45, 14.0, 0), key(0x46, 15.2, 0), key(0x47, 16.2, 0), key(0x48, 17.2, 0),
    // 1 to 0
    key(0x35, 0.0, 1), key(0x1e, 1.0, 1), key(0x1f, 2.0, 1), key(0x20, 3.0, 1),
    key(0x21, 4.0, 1), key(0x22, 5.0, 1), key(0x23, 6.0, 1), key(0x24, 7.0, 1),
    key(0x25, 8.0, 1), key(0x26, 9.0, 1), key(0x27, 10.0, 1), key(0x2d, 11.0, 1),
    key(0x2e, 12.0, 1), key(0x2a, 13.5, 1), key(0x49, 15.2, 1), key(0x4a, 16.2, 1),
    key(0x4b, 17.2, 1),
    // Q to P
    key(0x2b, 0.2, 2), key(0x14, 1.5, 2), key(0x1a, 2.5, 2), key(0x08, 3.5, 2),
    key(0x15, 4.5, 2), key(0x17, 5.5, 2), key(0x1c, 6.5, 2), key(0x18, 7.5, 2),
    key(0x0c, 8.5, 2), key(0x12, 9.5, 2), key(0x13, 10.5, 2), key(0x2f, 11.5, 2),
    key(0x30, 12.5, 2), key(0x31, 13.7, 2), key(0x4c, 15.2, 2), key(0x4d, 16.2, 2),
    key(0x4e, 17.2, 2),
    // A to L
    key(0x39, 0.4, 3), key(0x04, 1.7, 3), key(0x16, 2.7, 3), key(0x07, 3.7, 3),
    key(0x09, 4.7, 3), key(0x0a, 5.7, 3), key(0x0b, 6.7, 3), key(0x0d, 7.7, 3),
    key(0x0e, 8.7, 3), key(0x0f, 9.7, 3), key(0x33, 10.7, 3), key(0x34, 11.7, 3),
    key(0x32, 12.7, 3), key(0x28, 13.4, 3),
    // Z to M
    key(0xe1, 0.1, 4), key(0x64, 1.2, 4), key(0x1d, 2.2, 4), key(0x1b, 3.2, 4),
    key(0x06, 4.2, 4), key(0x19, 5.2, 4), key(0x05, 6.2, 4), key(0x11, 7.2, 4),
    key(0x10, 8.2, 4), key(0x36, 9.2, 4), key(0x37, 10.2, 4), key(0x38, 11.2, 4),
    key(0xe5, 13.1, 4), key(0x52, 16.2, 4),
    // Space
    key(0xe0, 0.1, 5), key(0xe3, 1.4, 5), key(0xe2, 2.6, 5), key(0x2c, 6.4, 5),
    key(0xe6, 10.1, 5), key(0xe7, 11.4, 5), key(0x65, 12.6, 5), key(0xe4, 13.9, 5),
    key(0x50, 15.2, 5), key(0x51, 16.2, 5), key(0x4f, 17.2, 5),
];
/// A logo at the top left.
pub const LOGO: Key = key(1, 0.0, 0);

impl Key {
    pub fn spot(&self) -> Spot {
        Spot {
            x: self.x / (COLUMNS - 1.0),
            y: f32::from(self.row) / (ROWS - 1.0),
            column: self.x.round(),
            row: f32::from(self.row),
            columns: COLUMNS,
            rows: ROWS,
            // Other keys than these are never the single point.
            index: KEYS
                .iter()
                .position(|key| key == self)
                .unwrap_or(KEYS.len()),
            count: KEYS.len(),
        }
    }
}

/// The settings of an effect, as in `Lighting::Effect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Drawing {
    pub effect: Effect,
    pub color: Rgb,
    pub brightness: u8,
    pub speed: u8,
}

impl Drawing {
    /// `seconds` since the start of the effect.
    pub fn color_at(&self, spot: &Spot, seconds: f32) -> Rgb {
        // From a third to three times the speed of the preview.
        let t = seconds * 3f32.powf(f32::from(self.speed.min(100)) / 50.0 - 1.0);
        let (Rgb(color), level) = match self.effect {
            Effect::ColorCycle => (hue(t / 6.0), 1.0),
            Effect::Rainbow => (hue(spot.x * 0.9 - t / 4.0), 1.0),
            effect => (self.color, level(effect, spot, t)),
        };
        let light = level * f32::from(self.brightness.min(100)) / 100.0;
        Rgb(color.map(|c| (f32::from(c) * light).round() as u8))
    }
}

/// The same "random" number for the same seed.
fn noise(seed: f32) -> f32 {
    ((seed * 127.1).sin() * 43758.547).rem_euclid(1.0)
}

fn crest(phase: f32) -> f32 {
    0.1 + 0.9 * (TAU * phase).sin().max(0.0).powi(2)
}

/// How bright a key is at a time in seconds, from 0 to 1.
fn level(effect: Effect, spot: &Spot, t: f32) -> f32 {
    let Spot {
        x, y, column, row, ..
    } = *spot;
    // Seen from the center. Most devices are wider than high.
    let (dx, dy) = ((x - 0.5) * 2.4, y - 0.5);
    let light = match effect {
        Effect::Breathing => 0.1 + 0.9 * (0.5 - 0.5 * (TAU * t / 3.0).cos()),
        Effect::Wave => crest(x * 1.4 - t * 0.5),
        Effect::VerticalWave => crest(y * 1.1 - t * 0.5),
        Effect::Rain => {
            let drop = t * (0.5 + noise(column)) + noise(column + 9.0) * 1.6;
            let tail = drop.rem_euclid(1.6) - y;
            if (0.0..0.55).contains(&tail) {
                1.0 - tail / 0.55
            } else {
                0.05
            }
        }
        Effect::Galaxy => {
            let r = dx.hypot(dy);
            let arms = (2.0 * dy.atan2(dx) + r * 9.0 - t * 2.0).cos().max(0.0);
            (-r * 7.0).exp().max(arms.powi(3) * (-r * 0.9).exp()) + 0.05
        }
        Effect::Meteor => {
            let tail = (t * 0.9).rem_euclid(1.7) - x;
            if (0.0..0.5).contains(&tail) {
                (1.0 - tail / 0.5).powi(2)
            } else {
                0.04
            }
        }
        Effect::Fountain => {
            let side = (x - 0.5).abs() * 2.0;
            if y <= side * side * 0.9 {
                0.05
            } else {
                0.15 + 0.85 * (1.0 - y - t * 0.8 + side).rem_euclid(1.0).powi(2)
            }
        }
        Effect::Flowers => (0..5u8).map(f32::from).fold(0.05, |light: f32, k| {
            let time = t * 0.45 + k / 5.0;
            let age = time.rem_euclid(1.0);
            let seed = k + time.floor() * 7.0;
            let distance = ((x - noise(seed)) * 2.4).hypot(y - noise(seed + 3.0));
            let size = 0.12 + age * 0.35;
            light.max((-(distance / size).powi(2)).exp() * (PI * age).sin())
        }),
        Effect::Rotation => 0.06 + 0.94 * ((dy.atan2(dx) - t * 2.0).rem_euclid(TAU) / TAU).powi(4),
        Effect::Windmill => 0.06 + 0.94 * (4.0 * (dy.atan2(dx) - t)).cos().max(0.0).powi(3),
        Effect::Diagonal => crest(x * 1.2 + y * 0.5 - t * 0.5),
        Effect::Staircase => {
            let step = ((x * 5.0).floor() / 5.0 + t * 0.4).rem_euclid(1.2);
            if (step - (1.0 - y)).abs() < 0.16 {
                1.0
            } else if step > 1.0 - y {
                0.3
            } else {
                0.05
            }
        }
        Effect::FlowingLight => {
            let tail = (t * 0.5 - x).rem_euclid(1.0);
            0.05 + 0.95 * (1.0 - tail * 1.8).max(0.0).powi(2)
        }
        Effect::Marquee => {
            if (column - (t * 4.0).floor()).rem_euclid(3.0) < 0.5 {
                1.0
            } else {
                0.1
            }
        }
        Effect::SinglePoint => {
            let point = |step: f32| (step * 17.0 + 24.0).rem_euclid(spot.count as f32) as usize;
            let step = (t * 1.5).floor();
            if spot.index == point(step) {
                1.0
            } else if spot.index == point(step - 1.0) {
                1.0 - (t * 1.5).rem_euclid(1.0)
            } else {
                0.05
            }
        }
        Effect::Grid => {
            let line = |phase: f32, count: f32| (phase.rem_euclid(1.0) * count).floor();
            let is_lit = column == line(t * 0.35, spot.columns)
                || column == line(t * 0.35 + 0.5, spot.columns)
                || row == line(t * 0.5, spot.rows);
            if is_lit { 1.0 } else { 0.07 }
        }
        Effect::Flashing if t.rem_euclid(1.0) >= 0.5 => 0.0,
        _ => 1.0,
    };
    light.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_listed_once() {
        let mut ids: Vec<_> = KEYS.iter().map(|key| key.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), KEYS.len());
    }

    #[test]
    fn patterns_move_and_stay_in_range() {
        for effect in DRAWN {
            let frame = |t| KEYS.map(|key| level(effect, &key.spot(), t));
            let frames = [0.0, 0.3, 0.7, 1.4, 1000.0].map(frame);
            assert!(
                frames
                    .as_flattened()
                    .iter()
                    .all(|l| (0.0..=1.0).contains(l))
            );
            assert!(frames[1..].iter().any(|f| *f != frames[0]), "{effect:?}");
        }
    }
}
