//! Text and system readings drawn over the display picture.

use std::{path::PathBuf, sync::OnceLock};

use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use image::RgbImage;
use serde::{Deserialize, Serialize};

use crate::{devices::Rgb, system::Readings};

const MAX_LAYERS: usize = 20;
const MAX_TEXT: usize = 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    /// Unique within the profile. Later layers cover earlier ones.
    id: u32,
    content: Content,
    /// Where the text is anchored, as fractions of the display. `y` is the middle.
    x: f32,
    y: f32,
    /// Font size as a fraction of the display's height.
    size: f32,
    color: Rgb,
    bold: bool,
    align: Align,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Content {
    Text {
        text: String,
    },
    Sensor {
        sensor: Sensor,
        /// Shown before the value.
        label: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Sensor {
    CpuLoad,
    CpuTemperature,
    MemoryLoad,
    GpuLoad,
    GpuTemperature,
    GpuMemoryLoad,
    DiskLoad,
    DiskTemperature,
    CpuFan,
    Pump,
    SysFan1,
    SysFan2,
    SysFan3,
}

/// Which part of the text is at `x`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Align {
    Left,
    Center,
    Right,
}

impl Layer {
    fn is_valid(&self) -> bool {
        let text = match &self.content {
            Content::Text { text } => text,
            Content::Sensor { label, .. } => label,
        };
        (0.0..=1.0).contains(&self.x)
            && (0.0..=1.0).contains(&self.y)
            && (0.02..=1.0).contains(&self.size)
            && text.chars().count() <= MAX_TEXT
    }

    fn text(&self, readings: &Readings) -> String {
        let (sensor, label) = match &self.content {
            Content::Text { text } => return text.clone(),
            Content::Sensor { sensor, label } => (sensor, label),
        };
        let (value, unit) = match sensor {
            Sensor::CpuLoad => (readings.cpu_load.map(u16::from), "%"),
            Sensor::CpuTemperature => (readings.cpu_temperature.map(u16::from), "°C"),
            Sensor::MemoryLoad => (readings.memory_load.map(u16::from), "%"),
            Sensor::GpuLoad => (readings.gpu_load.map(u16::from), "%"),
            Sensor::GpuTemperature => (readings.gpu_temperature.map(u16::from), "°C"),
            Sensor::GpuMemoryLoad => (readings.gpu_memory_load.map(u16::from), "%"),
            Sensor::DiskLoad => (readings.disk_load.map(u16::from), "%"),
            Sensor::DiskTemperature => (readings.disk_temperature.map(u16::from), "°C"),
            Sensor::CpuFan => (readings.cpu_fan, " rpm"),
            Sensor::Pump => (readings.pump, " rpm"),
            Sensor::SysFan1 => (readings.sys_fan_1, " rpm"),
            Sensor::SysFan2 => (readings.sys_fan_2, " rpm"),
            Sensor::SysFan3 => (readings.sys_fan_3, " rpm"),
        };
        let value = value.map_or("–".into(), |value| format!("{value}{unit}"));
        format!("{label} {value}").trim_start().into()
    }
}

/// Whether `fans::live::want` has to be called for these.
pub fn need_msi_center(layers: &[Layer]) -> bool {
    layers.iter().any(|layer| {
        matches!(
            layer.content,
            Content::Sensor {
                sensor: Sensor::CpuTemperature
                    | Sensor::CpuFan
                    | Sensor::Pump
                    | Sensor::SysFan1
                    | Sensor::SysFan2
                    | Sensor::SysFan3,
                ..
            }
        )
    })
}

pub fn check(layers: &[Layer]) -> Result<(), String> {
    if layers.len() > MAX_LAYERS {
        return Err(format!("A display can have at most {MAX_LAYERS} layers"));
    }
    if !layers.iter().all(Layer::is_valid) {
        return Err("A layer is outside the display or its text is too long".into());
    }
    Ok(())
}

/// The font the editor uses too, so that both look the same.
fn font(bold: bool) -> Option<&'static FontVec> {
    static FONTS: [OnceLock<Option<FontVec>>; 2] = [OnceLock::new(), OnceLock::new()];
    FONTS[usize::from(bold)]
        .get_or_init(|| {
            let windows = std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into());
            let name = if bold { "segoeuib.ttf" } else { "segoeui.ttf" };
            let path = PathBuf::from(windows).join("Fonts").join(name);
            let font = std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|data| FontVec::try_from_vec(data).map_err(|e| e.to_string()));
            font.inspect_err(|error| log::error!("{}: {error}", path.display()))
                .ok()
        })
        .as_ref()
}

pub fn draw(image: &mut RgbImage, layers: &[Layer], readings: &Readings) {
    for layer in layers {
        draw_layer(image, layer, &layer.text(readings));
    }
}

fn draw_layer(image: &mut RgbImage, layer: &Layer, text: &str) {
    let Some(font) = font(layer.bold) else {
        return;
    };
    let (width, height) = (image.width() as f32, image.height() as f32);
    // Font sizes are per em, but this library wants the height of a line.
    let per_em = font.height_unscaled() / font.units_per_em().unwrap_or(1.0);
    let font = font.as_scaled(PxScale::from(layer.size * height * per_em));

    let mut glyphs = vec![];
    let mut length = 0.0;
    for character in text.chars().filter(|c| !c.is_control()) {
        let id = font.glyph_id(character);
        if let Some((previous, _)) = glyphs.last() {
            length += font.kern(*previous, id);
        }
        glyphs.push((id, length));
        length += font.h_advance(id);
    }
    let left = layer.x * width
        - match layer.align {
            Align::Left => 0.0,
            Align::Center => length / 2.0,
            Align::Right => length,
        };
    let baseline = layer.y * height + (font.ascent() + font.descent()) / 2.0;

    for (id, offset) in glyphs {
        let glyph = id.with_scale_and_position(font.scale(), point(left + offset, baseline));
        let Some(outline) = font.outline_glyph(glyph) else {
            continue; // A space.
        };
        let corner = outline.px_bounds().min;
        outline.draw(|x, y, coverage| {
            let (x, y) = (
                corner.x as i64 + i64::from(x),
                corner.y as i64 + i64::from(y),
            );
            let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
                return;
            };
            if let Some(pixel) = image.get_pixel_mut_checked(x, y) {
                let coverage = coverage.clamp(0.0, 1.0);
                for (below, above) in pixel.0.iter_mut().zip(layer.color.0) {
                    let mixed = f32::from(*below) * (1.0 - coverage) + f32::from(above) * coverage;
                    *below = mixed.round() as u8;
                }
            }
        });
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn layers(json: serde_json::Value) -> Vec<Layer> {
        serde_json::from_value(json).unwrap()
    }

    pub fn load_layer() -> Vec<Layer> {
        layers(serde_json::json!([{
            "id": 1, "content": {"type": "sensor", "sensor": "cpuLoad", "label": "CPU"},
            "x": 0.5, "y": 0.5, "size": 0.2, "color": [255, 0, 0], "bold": true,
            "align": "center"
        }]))
    }

    /// The columns and rows that are not black.
    fn bounds(image: &RgbImage) -> (u32, u32, u32, u32) {
        let lit: Vec<_> = image
            .enumerate_pixels()
            .filter(|(_, _, p)| p.0[0] > 60)
            .map(|(x, y, _)| (x, y))
            .collect();
        (
            lit.iter().map(|p| p.0).min().unwrap(),
            lit.iter().map(|p| p.0).max().unwrap(),
            lit.iter().map(|p| p.1).min().unwrap(),
            lit.iter().map(|p| p.1).max().unwrap(),
        )
    }

    #[test]
    fn values_have_units_and_missing_ones_a_dash() {
        let layer = &load_layer()[0];
        let readings = Readings {
            cpu_load: Some(7),
            ..Readings::default()
        };
        assert_eq!(layer.text(&readings), "CPU 7%");
        assert_eq!(layer.text(&Readings::default()), "CPU –");
        assert!(!need_msi_center(&load_layer()));

        let fans = layers(serde_json::json!([{
            "id": 1, "content": {"type": "sensor", "sensor": "sysFan1", "label": ""},
            "x": 0.5, "y": 0.5, "size": 0.2, "color": [255, 0, 0], "bold": true,
            "align": "center"
        }]));
        let readings = Readings {
            sys_fan_1: Some(857),
            ..Readings::default()
        };
        assert_eq!(fans[0].text(&readings), "857 rpm");
        assert!(need_msi_center(&fans));
        let json = serde_json::to_value(readings).unwrap();
        assert_eq!(json["sysFan1"], 857);
    }

    #[test]
    fn draws_at_the_anchor_and_never_outside() {
        let mut layers = load_layer();
        let mut image = RgbImage::new(640, 480);
        draw(&mut image, &layers, &Readings::default());
        let (left, right, top, bottom) = bounds(&image);
        assert!((left + right).abs_diff(640) < 12, "{left} {right}");
        assert!(top > 150 && bottom < 330, "{top} {bottom}");

        layers[0].align = Align::Left;
        let mut image = RgbImage::new(640, 480);
        draw(&mut image, &layers, &Readings::default());
        assert!((320..335).contains(&bounds(&image).0));

        // Partly or completely outside must not panic.
        layers[0].size = 1.0;
        for (x, y) in [(0.0, 0.0), (1.0, 1.0)] {
            (layers[0].x, layers[0].y) = (x, y);
            draw(&mut image, &layers, &Readings::default());
        }
    }

    #[test]
    fn refuses_layers_that_cannot_be_shown() {
        let good = load_layer();
        assert_eq!(check(&good), Ok(()));
        assert!(check(&vec![good[0].clone(); MAX_LAYERS + 1]).is_err());
        for change in [
            |l: &mut Layer| l.x = f32::NAN,
            |l: &mut Layer| l.size = 0.0,
            |l: &mut Layer| {
                l.content = Content::Text {
                    text: "a".repeat(61),
                }
            },
        ] {
            let mut bad = good.clone();
            change(&mut bad[0]);
            assert!(check(&bad).is_err());
        }
    }
}
