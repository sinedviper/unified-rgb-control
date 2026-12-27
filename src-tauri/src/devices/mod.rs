//! Hardware-independent device model and the registry of adapters.
//! The serialized types are mirrored in `src/services/backend.ts`.

pub mod adapters;

use serde::{Deserialize, Serialize};

use crate::{ocypus::OcypusLcdAdapter, rgb::openrgb::OpenRgbAdapter};
use adapters::DeviceAdapter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum IntegrationState {
    /// The app contains no code that talks to this hardware yet.
    NotImplemented,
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

/// Red, green, blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb(pub [u8; 3]);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceZone {
    /// Position in the device's zone list, used to address the zone.
    pub index: usize,
    pub name: String,
    pub led_count: u32,
    pub color: Option<Rgb>,
    /// Percent.
    pub brightness: u8,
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
    pub zones: Vec<DeviceZone>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Lighting {
    Off,
    Static {
        color: Rgb,
        /// Percent.
        brightness: u8,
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

    pub fn with_default_adapters() -> Self {
        Self::new(vec![
            Box::new(OpenRgbAdapter::default()),
            Box::new(OcypusLcdAdapter),
        ])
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

    pub fn apply(
        &self,
        integration_id: &str,
        device_id: &str,
        zone: Option<usize>,
        lighting: Lighting,
    ) -> Result<(), String> {
        self.adapters
            .iter()
            .find(|adapter| adapter.id() == integration_id)
            .ok_or_else(|| format!("Unknown integration {integration_id}"))?
            .apply(device_id, zone, lighting)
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
                    state: IntegrationState::NotImplemented,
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
        assert_eq!(json["integrations"][0]["state"], "notImplemented");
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
    fn apply_is_routed_by_integration() {
        assert_eq!(
            registry().apply("b", "1", None, Lighting::Off),
            Err("b".into())
        );
        assert!(registry().apply("c", "1", None, Lighting::Off).is_err());
    }
}
