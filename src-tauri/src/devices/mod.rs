//! Hardware-independent device model and the registry of adapters.
//! The serialized types are mirrored in `src/services/backend.ts`.

pub mod adapters;
pub mod effects;
pub mod usb;

use serde::{Deserialize, Serialize};

use adapters::DeviceAdapter;
use effects::{ActiveEffect, Effect, EffectInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum IntegrationState {
    /// The user has to grant a permission first.
    NeedsAccess,
    Connected,
    Disconnected,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Integration {
    pub id: String,
    pub name: String,
    pub state: IntegrationState,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceKind {
    Motherboard,
    Memory,
    Gpu,
    Cooler,
    Keyboard,
    Mouse,
    Other,
}

/// The power of a device with a battery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    /// Percent. `None` if the device does not tell.
    pub level: Option<u8>,
    pub charging: bool,
    /// It has power from a cable, even if it is full.
    pub plugged_in: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceBattery {
    pub integration_id: String,
    #[serde(flatten)]
    pub battery: Battery,
}

/// Red, green, blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb(pub [u8; 3]);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceZone {
    /// Position in the device's zone list, used to address the zone.
    pub index: usize,
    pub name: String,
    /// `None` if the device does not tell.
    pub led_count: Option<u32>,
    /// Set if the user has to tell how many LEDs are connected.
    pub max_led_count: Option<u32>,
    pub color: Option<Rgb>,
    /// Percent.
    pub brightness: u8,
    pub effect: Option<ActiveEffect>,
    pub effects: Vec<EffectInfo>,
}

/// How many LEDs are connected to a header, which only the user knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedCount {
    /// Name of the device.
    pub device: String,
    /// Name of the zone.
    pub zone: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// Unique within its integration.
    pub id: String,
    pub integration_id: String,
    pub name: String,
    pub vendor: String,
    pub kind: DeviceKind,
    pub active_mode: Option<String>,
    /// Current color, if the active mode has one.
    pub color: Option<Rgb>,
    pub supports_color: bool,
    /// Whether zones can have different colors.
    pub supports_zones: bool,
    /// Percent.
    pub brightness: u8,
    /// Set if the whole device shows one effect.
    pub effect: Option<ActiveEffect>,
    /// Effects for the whole device. Zones can have others.
    pub effects: Vec<EffectInfo>,
    pub zones: Vec<DeviceZone>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Lighting {
    Off,
    Static {
        color: Rgb,
        /// Percent.
        brightness: u8,
    },
    /// Devices ignore the settings an effect does not have.
    Effect {
        effect: Effect,
        color: Rgb,
        /// Percent.
        brightness: u8,
        /// Percent.
        speed: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterSnapshot {
    pub integration: Integration,
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    pub devices: Vec<Device>,
    pub integrations: Vec<Integration>,
}

pub struct AdapterRegistry {
    adapters: Vec<Box<dyn DeviceAdapter>>,
}

impl AdapterRegistry {
    pub fn new(adapters: Vec<Box<dyn DeviceAdapter>>) -> Self {
        Self { adapters }
    }

    pub fn snapshot(&self) -> DeviceSnapshot {
        let mut snapshot = DeviceSnapshot {
            devices: vec![],
            integrations: vec![],
        };
        for adapter in &self.adapters {
            let part = adapter.snapshot();
            snapshot.devices.extend(part.devices);
            snapshot.integrations.push(part.integration);
        }
        snapshot
    }

    /// Quick, and leaves the lights alone.
    pub fn batteries(&self) -> Vec<DeviceBattery> {
        self.adapters
            .iter()
            .filter_map(|adapter| {
                Some(DeviceBattery {
                    integration_id: adapter.id().into(),
                    battery: adapter.battery()?,
                })
            })
            .collect()
    }

    pub fn apply(
        &self,
        integration_id: &str,
        device_id: &str,
        zone: Option<usize>,
        lighting: Lighting,
    ) -> Result<(), String> {
        self.adapter(integration_id)?
            .apply(device_id, zone, lighting)
    }

    fn adapter(&self, id: &str) -> Result<&dyn DeviceAdapter, String> {
        self.adapters
            .iter()
            .find(|adapter| adapter.id() == id)
            .map(|adapter| &**adapter)
            .ok_or_else(|| format!("Unknown integration {id}"))
    }

    pub fn led_counts(&self) -> Vec<LedCount> {
        self.adapters.iter().flat_map(|a| a.led_counts()).collect()
    }

    pub fn set_led_count(
        &self,
        integration_id: &str,
        device_id: &str,
        zone: usize,
        count: u32,
    ) -> Result<(), String> {
        self.adapter(integration_id)?
            .set_led_count(device_id, zone, count)
    }

    /// Returns what did not work.
    pub fn restore_led_counts(&self, counts: &[LedCount]) -> Vec<String> {
        self.adapters
            .iter()
            .filter_map(|adapter| adapter.restore_led_counts(counts).err())
            .collect()
    }

    /// Called once before the app ends.
    pub fn stop(&self) {
        for adapter in &self.adapters {
            adapter.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StubAdapter(&'static str);

    impl DeviceAdapter for StubAdapter {
        fn id(&self) -> &'static str {
            self.0
        }

        fn snapshot(&self) -> AdapterSnapshot {
            AdapterSnapshot {
                integration: Integration {
                    id: self.0.into(),
                    name: self.0.into(),
                    state: IntegrationState::Connected,
                    message: None,
                },
                devices: vec![Device {
                    id: "1".into(),
                    integration_id: self.0.into(),
                    name: "Stub".into(),
                    vendor: "Test".into(),
                    kind: DeviceKind::Gpu,
                    active_mode: None,
                    color: Some(Rgb([1, 2, 3])),
                    supports_color: true,
                    supports_zones: false,
                    brightness: 100,
                    effect: None,
                    effects: vec![],
                    zones: vec![],
                }],
            }
        }

        fn apply(&self, _: &str, _: Option<usize>, _: Lighting) -> Result<(), String> {
            Err(self.0.into())
        }
    }

    fn registry() -> AdapterRegistry {
        AdapterRegistry::new(vec![Box::new(StubAdapter("a")), Box::new(StubAdapter("b"))])
    }

    #[test]
    fn snapshot_merges_adapters_and_matches_the_frontend_contract() {
        let json = serde_json::to_value(registry().snapshot()).unwrap();
        assert_eq!(json["devices"][1]["integrationId"], "b");
        assert_eq!(json["devices"][0]["color"], serde_json::json!([1, 2, 3]));
        assert_eq!(json["devices"][0]["kind"], "gpu");
        assert_eq!(json["integrations"][0]["state"], "connected");
    }

    #[test]
    fn lighting_matches_the_frontend_contract() {
        let lighting: Lighting = serde_json::from_value(serde_json::json!({
            "type": "static", "color": [1, 2, 3], "brightness": 40
        }))
        .unwrap();
        assert_eq!(
            lighting,
            Lighting::Static {
                color: Rgb([1, 2, 3]),
                brightness: 40
            }
        );
    }

    #[test]
    fn effects_match_the_frontend_contract() {
        let lighting: Lighting = serde_json::from_value(serde_json::json!({
            "type": "effect", "effect": "colorCycle",
            "color": [1, 2, 3], "brightness": 40, "speed": 60
        }))
        .unwrap();
        assert_eq!(
            lighting,
            Lighting::Effect {
                effect: Effect::ColorCycle,
                color: Rgb([1, 2, 3]),
                brightness: 40,
                speed: 60
            }
        );
    }

    #[test]
    fn apply_is_routed_by_integration() {
        assert_eq!(
            registry().apply("b", "1", None, Lighting::Off),
            Err("b".into())
        );
        assert!(registry().apply("c", "1", None, Lighting::Off).is_err());
    }
}
