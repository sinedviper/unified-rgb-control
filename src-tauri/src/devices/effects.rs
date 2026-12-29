//! Lighting effects. Adapters only offer what their devices can show.

use serde::{Deserialize, Serialize};

use super::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Effect {
    Breathing,
    ColorCycle,
    Rainbow,
    Flashing,
    DoubleFlash,
    Marquee,
    Meteor,
    Staircase,
    Flowers,
    Wave,
    VerticalWave,
    CenterWave,
    Fountain,
    Galaxy,
    Rotation,
    Ripple,
    SinglePoint,
    Grid,
    FlowingLight,
    Rain,
    Windmill,
    Diagonal,
    Rhythm,
}

impl Effect {
    pub fn name(self) -> &'static str {
        match self {
            Self::Breathing => "Breathing",
            Self::ColorCycle => "Color cycle",
            Self::Rainbow => "Rainbow",
            Self::Flashing => "Flashing",
            Self::DoubleFlash => "Double flash",
            Self::Marquee => "Marquee",
            Self::Meteor => "Meteor",
            Self::Staircase => "Staircase",
            Self::Flowers => "Flowers",
            Self::Wave => "Wave",
            Self::VerticalWave => "Vertical wave",
            Self::CenterWave => "Wave from the center",
            Self::Fountain => "Fountain",
            Self::Galaxy => "Galaxy",
            Self::Rotation => "Rotation",
            Self::Ripple => "Ripple",
            Self::SinglePoint => "Single point",
            Self::Grid => "Grid",
            Self::FlowingLight => "Flowing light",
            Self::Rain => "Rain",
            Self::Windmill => "Windmill",
            Self::Diagonal => "Diagonal",
            Self::Rhythm => "Rhythm",
        }
    }
}

/// An effect a device offers, and which settings change it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectInfo {
    pub effect: Effect,
    pub name: &'static str,
    pub has_color: bool,
    pub has_speed: bool,
    pub has_brightness: bool,
    /// Only runs while this app does, and in visible steps.
    pub drawn_by_app: bool,
}

/// The effect a device shows now. Its brightness is that of the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveEffect {
    pub effect: Effect,
    pub name: &'static str,
    /// `None` if the effect chooses its own colors.
    pub color: Option<Rgb>,
    /// Percent.
    pub speed: u8,
}

impl ActiveEffect {
    pub fn new(info: &EffectInfo, color: Rgb, speed: u8) -> Self {
        Self {
            effect: info.effect,
            name: info.name,
            color: info.has_color.then_some(color),
            speed,
        }
    }
}
