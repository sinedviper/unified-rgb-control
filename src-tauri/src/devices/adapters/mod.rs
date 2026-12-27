use super::{AdapterSnapshot, Lighting};

/// A source of controllable devices, such as an OpenRGB server.
///
/// Adapters must only report devices and capabilities that the hardware or its
/// driver actually returned.
pub trait DeviceAdapter: Send + Sync {
    fn id(&self) -> &'static str;
    fn snapshot(&self) -> AdapterSnapshot;
    /// Changes the whole device, or only the zone with the given index.
    fn apply(&self, device_id: &str, zone: Option<usize>, lighting: Lighting)
    -> Result<(), String>;
}
