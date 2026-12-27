use super::{AdapterSnapshot, LedCount, Lighting};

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
    /// The LED counts that the user has set for headers.
    fn led_counts(&self) -> Vec<LedCount> {
        vec![]
    }
    /// Sets the counts of headers that have none.
    fn restore_led_counts(&self, _counts: &[LedCount]) -> Result<(), String> {
        Ok(())
    }
    /// Sends the current colors again to devices that lose them in their sleep.
    fn restore_after_sleep(&self) {}
    /// Leaves the devices in a lasting state. Called once before the app ends.
    fn stop(&self) {}
}
