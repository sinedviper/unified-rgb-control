use super::{AdapterSnapshot, Battery, LedCount, Lighting};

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
    /// Of the only device, if it has one and it is known. Asked every few seconds.
    fn battery(&self) -> Option<Battery> {
        None
    }
    /// The LED counts that the user has set for headers.
    fn led_counts(&self) -> Vec<LedCount> {
        vec![]
    }
    /// Sets how many LEDs are connected to a header.
    fn set_led_count(&self, _device_id: &str, _zone: usize, _count: u32) -> Result<(), String> {
        Err("The LEDs of this device cannot be changed".into())
    }
    /// Restores counts that `led_counts` returned earlier.
    fn restore_led_counts(&self, _counts: &[LedCount]) -> Result<(), String> {
        Ok(())
    }
    /// Leaves the devices in a lasting state. Called once before the app ends.
    fn stop(&self) {}
}
