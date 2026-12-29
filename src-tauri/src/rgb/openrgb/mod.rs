//! Adapter for devices controlled by a running OpenRGB SDK server.

mod client;
mod protocol;

use std::{
    collections::HashMap,
    net::{Ipv4Addr, SocketAddr},
    ops::Range,
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

use super::{gigabyte_board, gigabyte_gpu, msi_board};
use crate::{
    devices::{
        AdapterSnapshot, Device, DeviceKind, DeviceZone, Integration, IntegrationState, LedCount,
        Lighting, Rgb,
        adapters::DeviceAdapter,
        effects::{ActiveEffect, Effect, EffectInfo},
    },
    mouse,
};
use client::{Client, Error};
use protocol::{
    Controller, MODE_COLORS_MODE_SPECIFIC, MODE_COLORS_NONE, MODE_COLORS_PER_LED,
    MODE_FLAG_AUTOMATIC_SAVE, MODE_FLAG_HAS_BRIGHTNESS, MODE_FLAG_HAS_MODE_SPECIFIC_COLOR,
    MODE_FLAG_HAS_PER_LED_COLOR, MODE_FLAG_HAS_SPEED, Mode,
};

const ID: &str = "openrgb";
const DEFAULT_PORT: u16 = 6742;
/// Windows takes half a second to find out that nothing answers, and OpenRGB is
/// optional. So do not try every time the devices are listed.
const RETRY_AFTER: Duration = Duration::from_secs(20);

/// The OpenRGB driver of newer Logitech devices. It drops changes while a
/// device sleeps but still reports them as active, so what it reports is no
/// reason to skip sending a mode. Its Direct mode is not an alternative: a
/// PRO 2 LIGHTSPEED accepts those colors without showing them.
const LOGITECH_DRIVER: &str = "Logitech HID++ 2.0 Device";

/// Effects of devices and the modes that show them.
const EFFECT_MODES: [(Effect, &[&str]); 5] = [
    (Effect::Breathing, &["Breathing", "Pulse"]),
    (Effect::ColorCycle, &["Color Cycle", "Spectrum Cycle"]),
    (Effect::Rainbow, &["Rainbow", "Rainbow Wave"]),
    (Effect::Flashing, &["Flashing", "Flash"]),
    (Effect::DoubleFlash, &["Double Flash"]),
];

/// Most devices have no brightness setting, so dimming is done by sending a
/// darker color. This remembers what the user chose for each dimmed color.
#[derive(Default)]
struct Dimmed(HashMap<(u32, usize), DimmedColor>);

#[derive(Clone, Copy)]
struct DimmedColor {
    sent: u32,
    color: Rgb,
    brightness: u8,
}

impl Dimmed {
    /// The chosen color and brightness behind a color read from a device. If
    /// something else has changed the color since, that color is the answer.
    fn resolve(&self, device: u32, led: usize, packed: u32) -> (Rgb, u8) {
        match self.0.get(&(device, led)) {
            Some(entry) if entry.sent == packed => (entry.color, entry.brightness),
            _ => (unpack(packed), 100),
        }
    }
}

pub struct OpenRgbAdapter {
    address: SocketAddr,
    client: Mutex<Option<Client>>,
    /// When the last attempt to connect failed.
    failed: Mutex<Option<Instant>>,
    dimmed: Mutex<Dimmed>,
    /// Names of devices this app controls itself.
    own_devices: Vec<&'static str>,
}

impl Default for OpenRgbAdapter {
    fn default() -> Self {
        Self::new((Ipv4Addr::LOCALHOST, DEFAULT_PORT).into())
    }
}

impl OpenRgbAdapter {
    fn new(address: SocketAddr) -> Self {
        let board = msi_board::is_supported()
            .then_some(msi_board::NAME)
            .or(gigabyte_board::is_supported().then_some(gigabyte_board::NAME));
        Self {
            address,
            client: Mutex::new(None),
            failed: Mutex::new(None),
            dimmed: Mutex::default(),
            own_devices: board
                .into_iter()
                .chain([mouse::MODEL, gigabyte_gpu::NAME])
                .collect(),
        }
    }

    /// How many LEDs the user has set in OpenRGB for the headers of a device.
    /// Empty while OpenRGB does not answer.
    pub fn led_counts_of(&self, device: &str) -> Vec<LedCount> {
        self.read_led_counts(|name| name == device)
    }

    fn read_led_counts(&self, wanted: impl Fn(&str) -> bool) -> Vec<LedCount> {
        let controllers = self.with_client(|client| {
            let ids = client.controller_ids()?;
            ids.into_iter().map(|id| client.controller(id)).collect()
        });
        let controllers: Vec<Controller> = controllers.unwrap_or_default();
        let mut counts = vec![];
        for controller in controllers.iter().filter(|c| wanted(&c.name)) {
            for zone in controller.zones.iter().filter(|z| z.led_count > 0) {
                counts.push(LedCount {
                    device: controller.name.clone(),
                    zone: zone.name.clone(),
                    count: zone.led_count,
                });
            }
        }
        counts
    }

    fn dimmed(&self) -> MutexGuard<'_, Dimmed> {
        self.dimmed.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Runs `action` on the current connection, connecting first if needed.
    /// A broken connection is dropped so that the next call reconnects.
    fn with_client<T>(
        &self,
        action: impl FnOnce(&mut Client) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let mut slot = self.client.lock().unwrap_or_else(|e| e.into_inner());
        let mut client = match slot.take() {
            Some(client) => client,
            None => {
                let mut failed = self.failed.lock().unwrap_or_else(|e| e.into_inner());
                if failed.is_some_and(|time| time.elapsed() < RETRY_AFTER) {
                    return Err(Error::Io(std::io::ErrorKind::NotConnected.into()));
                }
                let client = Client::connect(self.address).inspect_err(|error| {
                    *failed = matches!(error, Error::Io(_)).then(Instant::now);
                })?;
                *failed = None;
                log::info!("connected to OpenRGB at {}", self.address);
                client
            }
        };
        let result = action(&mut client);
        match &result {
            Err(Error::Io(error)) => log::warn!("dropping the OpenRGB connection: {error}"),
            _ => *slot = Some(client),
        }
        result
    }
}

impl DeviceAdapter for OpenRgbAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let result = self.with_client(|client| {
            client
                .controller_ids()?
                .into_iter()
                .filter_map(|id| {
                    let controller = match client.controller(id) {
                        Ok(controller) => controller,
                        Err(error) => return Some(Err(error)),
                    };
                    if self.own_devices.contains(&&*controller.name) {
                        return None;
                    }
                    Some(Ok(to_device(id, &controller, &self.dimmed())))
                })
                .collect::<Result<Vec<_>, Error>>()
        });
        let (state, message, devices) = match result {
            Ok(devices) => (IntegrationState::Connected, None, devices),
            Err(Error::Io(_)) => (
                IntegrationState::Disconnected,
                Some("Optional. Only for devices this app cannot control itself.".into()),
                vec![],
            ),
            Err(error) => (IntegrationState::Error, Some(error.to_string()), vec![]),
        };
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "OpenRGB".into(),
                state,
                message,
            },
            devices,
        }
    }

    fn apply(
        &self,
        device_id: &str,
        zone: Option<usize>,
        lighting: Lighting,
    ) -> Result<(), String> {
        let id: u32 = device_id
            .parse()
            .map_err(|_| format!("Unknown device {device_id}"))?;
        self.with_client(|client| {
            let controller = client.controller(id)?;
            let plan = match plan(&controller, zone, lighting) {
                Ok(plan) => plan,
                Err(message) => return Ok(Err(message)),
            };
            if let Err(message) = send(client, id, &controller, &plan)? {
                return Ok(Err(message));
            }
            let mut dimmed = self.dimmed();
            for led in plan.changed {
                match plan.dimmed {
                    Some(entry) => dimmed.0.insert((id, led), entry),
                    None => dimmed.0.remove(&(id, led)),
                };
            }
            Ok(Ok(()))
        })
        .map_err(|error| {
            log::error!("device {id}: {error}");
            error.to_string()
        })
        .and_then(|outcome| outcome)
    }

    /// Those of the own board are kept by its adapter.
    fn led_counts(&self) -> Vec<LedCount> {
        self.read_led_counts(|name| !self.own_devices.contains(&name))
    }

    /// Only headers can have no LEDs, so nothing else is changed. OpenRGB saves
    /// the new counts itself.
    fn restore_led_counts(&self, counts: &[LedCount]) -> Result<(), String> {
        if counts.is_empty() {
            return Ok(());
        }
        self.with_client(|client| {
            for id in client.controller_ids()? {
                let controller = client.controller(id)?;
                if self.own_devices.contains(&&*controller.name) {
                    continue;
                }
                for (index, zone) in controller.zones.iter().enumerate() {
                    let saved = counts
                        .iter()
                        .find(|c| c.device == controller.name && c.zone == zone.name);
                    if let Some(saved) = saved.filter(|_| zone.led_count == 0) {
                        client.resize_zone(id, index, saved.count)?;
                    }
                }
            }
            Ok(())
        })
        .map_err(|error| {
            format!(
                "The LED counts could not be restored: {error}. Start OpenRGB and import again."
            )
        })
    }
}

fn effect_mode(controller: &Controller, effect: Effect) -> Option<usize> {
    let (_, names) = EFFECT_MODES.iter().find(|(e, _)| *e == effect)?;
    controller
        .modes
        .iter()
        .position(|mode| names.contains(&&*mode.name) && !mode.has(MODE_FLAG_AUTOMATIC_SAVE))
}

fn mode_effect(effect: Effect, mode: &Mode) -> EffectInfo {
    let has_color = mode.has(MODE_FLAG_HAS_PER_LED_COLOR | MODE_FLAG_HAS_MODE_SPECIFIC_COLOR);
    EffectInfo {
        effect,
        name: effect.name(),
        has_color,
        has_speed: mode.has(MODE_FLAG_HAS_SPEED),
        // Without a setting, a darker color is sent.
        has_brightness: has_color || mode.has(MODE_FLAG_HAS_BRIGHTNESS),
        drawn_by_app: false,
    }
}

/// The effects of the device itself. They are never drawn by this app, because
/// devices may store every color they get and would wear out.
fn effects(controller: &Controller) -> Vec<EffectInfo> {
    EFFECT_MODES
        .iter()
        .filter_map(|(effect, _)| {
            let index = effect_mode(controller, *effect)?;
            Some(mode_effect(*effect, &controller.modes[index]))
        })
        .collect()
}

/// The outer error is a transport failure, the inner one a device limitation.
fn send(
    client: &mut Client,
    id: u32,
    controller: &Controller,
    plan: &Plan,
) -> Result<Result<(), String>, Error> {
    let Plan { index, mode, .. } = plan;
    let unreliable = controller.description == LOGITECH_DRIVER;
    if unreliable || *index != controller.active_mode || *mode != controller.modes[*index] {
        client.update_mode(id, *index, mode)?;
        // The server acknowledges modes it silently ignored, so check.
        if client.controller(id)?.active_mode != *index {
            return Ok(Err(format!(
                "{} did not accept the {} mode",
                controller.name, mode.name
            )));
        }
    }
    if let Some(colors) = &plan.colors {
        client.update_leds(id, colors)?;
    }
    Ok(Ok(()))
}

struct Plan {
    index: usize,
    mode: Mode,
    /// Colors of all LEDs, for modes that color LEDs individually.
    colors: Option<Vec<u32>>,
    /// The LEDs whose color was chosen, and how it was dimmed.
    changed: Range<usize>,
    dimmed: Option<DimmedColor>,
}

/// Chooses a mode the device reports and the values to send with it.
fn plan(controller: &Controller, zone: Option<usize>, lighting: Lighting) -> Result<Plan, String> {
    let (color, brightness) = match lighting {
        Lighting::Static { color, brightness } => (color, brightness.min(100)),
        Lighting::Off => {
            let off = controller.modes.iter().position(|m| m.name == "Off");
            if let (Some(index), None) = (off, zone) {
                return Ok(Plan {
                    index,
                    mode: controller.modes[index].clone(),
                    colors: None,
                    changed: 0..0,
                    dimmed: None,
                });
            }
            (Rgb([0, 0, 0]), 100)
        }
        Lighting::Effect {
            color, brightness, ..
        } => (color, brightness.min(100)),
    };

    let index = match lighting {
        Lighting::Effect { effect, .. } => effect_mode(controller, effect)
            .ok_or_else(|| format!("{} has no {} effect", controller.name, effect.name()))?,
        _ => static_mode(controller)
            .ok_or_else(|| format!("{} has no mode with a fixed color", controller.name))?,
    };
    let mut mode = controller.modes[index].clone();
    if let Lighting::Effect { speed, .. } = lighting
        && mode.has(MODE_FLAG_HAS_SPEED)
    {
        mode.speed = from_percent(speed, mode.speed_min, mode.speed_max);
    }

    let (packed, dimmed) = if mode.has(MODE_FLAG_HAS_BRIGHTNESS) {
        if lighting != Lighting::Off {
            mode.brightness = from_percent(brightness, mode.brightness_min, mode.brightness_max);
        }
        (pack(color), None)
    } else {
        let sent = pack(dim(color, brightness));
        let entry = (brightness < 100).then_some(DimmedColor {
            sent,
            color,
            brightness,
        });
        (sent, entry)
    };

    let mut plan = Plan {
        index,
        mode,
        colors: None,
        changed: 0..1,
        dimmed,
    };
    if plan.mode.has(MODE_FLAG_HAS_PER_LED_COLOR) {
        plan.changed = match zone {
            Some(zone) => controller
                .zone_colors(zone)
                .ok_or_else(|| format!("{} has no zone {zone}", controller.name))?,
            None => 0..controller.colors.len(),
        };
        if plan.changed.is_empty() {
            return Err(format!(
                "{} has no LEDs configured. Set the zone sizes in OpenRGB.",
                controller.name
            ));
        }
        let mut colors = controller.colors.clone();
        colors[plan.changed.clone()].fill(packed);
        plan.colors = Some(colors);
        plan.mode.color_mode = MODE_COLORS_PER_LED;
    } else if zone.is_some() {
        return Err(format!(
            "{} can only have one color for all zones",
            controller.name
        ));
    } else if !plan.mode.has(MODE_FLAG_HAS_MODE_SPECIFIC_COLOR) {
        plan.mode.color_mode = MODE_COLORS_NONE;
        plan.changed = 0..0;
        plan.dimmed = None;
    } else {
        plan.mode.color_mode = MODE_COLORS_MODE_SPECIFIC;
        plan.mode.colors = vec![packed; plan.mode.colors_min.max(1) as usize];
    }
    Ok(plan)
}

fn pack(Rgb([r, g, b]): Rgb) -> u32 {
    u32::from_le_bytes([r, g, b, 0])
}

fn unpack(packed: u32) -> Rgb {
    let [r, g, b, _] = packed.to_le_bytes();
    Rgb([r, g, b])
}

pub(super) fn dim(Rgb(channels): Rgb, percent: u8) -> Rgb {
    Rgb(channels.map(|c| ((u32::from(c) * u32::from(percent) + 50) / 100) as u8))
}

/// Prefers the device's own Static mode, otherwise Direct. Modes that write to
/// the device's memory on every change are never used.
fn static_mode(controller: &Controller) -> Option<usize> {
    ["Static", "Direct"].iter().find_map(|name| {
        controller.modes.iter().position(|mode| {
            mode.name == *name
                && !mode.has(MODE_FLAG_AUTOMATIC_SAVE)
                && mode.has(MODE_FLAG_HAS_PER_LED_COLOR | MODE_FLAG_HAS_MODE_SPECIFIC_COLOR)
        })
    })
}

fn to_device(id: u32, controller: &Controller, dimmed: &Dimmed) -> Device {
    let active = controller.modes.get(controller.active_mode);
    let hardware_brightness = active
        .filter(|mode| mode.has(MODE_FLAG_HAS_BRIGHTNESS))
        .map(|mode| to_percent(mode.brightness, mode.brightness_min, mode.brightness_max));
    let resolve = |led: usize, packed: u32| {
        let (color, brightness) = dimmed.resolve(id, led, packed);
        (Some(color), hardware_brightness.unwrap_or(brightness))
    };
    let unknown = (None, hardware_brightness.unwrap_or(100));

    let per_led = active.is_some_and(|mode| mode.color_mode == MODE_COLORS_PER_LED);
    let (color, brightness) = match active {
        Some(_) if per_led => controller.colors.first().map(|c| resolve(0, *c)),
        Some(mode) if mode.color_mode == MODE_COLORS_MODE_SPECIFIC => {
            mode.colors.first().map(|c| resolve(0, *c))
        }
        _ => None,
    }
    .unwrap_or(unknown);

    let zones: Vec<_> = controller
        .zones
        .iter()
        .enumerate()
        .map(|(index, zone)| {
            let (color, brightness) = controller
                .zone_colors(index)
                .filter(|range| per_led && !range.is_empty())
                .map_or(unknown, |range| {
                    resolve(range.start, controller.colors[range.start])
                });
            DeviceZone {
                index,
                name: zone.name.clone(),
                led_count: Some(zone.led_count),
                max_led_count: None,
                color,
                brightness,
                effect: None,
                effects: vec![],
            }
        })
        .collect();
    let effect = active.and_then(|mode| {
        let (effect, _) = EFFECT_MODES
            .iter()
            .find(|(_, names)| names.contains(&&*mode.name))?;
        let info = mode_effect(*effect, mode);
        let speed = to_percent(mode.speed, mode.speed_min, mode.speed_max);
        Some(ActiveEffect::new(
            &info,
            color.unwrap_or(Rgb([255; 3])),
            speed,
        ))
    });

    let fixed = static_mode(controller).map(|index| &controller.modes[index]);
    Device {
        id: id.to_string(),
        integration_id: ID.into(),
        name: controller.name.clone(),
        vendor: controller.vendor.clone(),
        kind: match controller.kind {
            0 => DeviceKind::Motherboard,
            1 => DeviceKind::Memory,
            2 => DeviceKind::Gpu,
            3 => DeviceKind::Cooler,
            5 => DeviceKind::Keyboard,
            6 => DeviceKind::Mouse,
            _ => DeviceKind::Other,
        },
        active_mode: active.map(|mode| mode.name.clone()),
        color: color.filter(|_| effect.is_none()),
        supports_color: fixed.is_some(),
        supports_zones: fixed.is_some_and(|mode| mode.has(MODE_FLAG_HAS_PER_LED_COLOR))
            && zones
                .iter()
                .filter(|zone| zone.led_count != Some(0))
                .count()
                > 1,
        brightness,
        effect,
        effects: effects(controller),
        zones,
    }
}

// Some OpenRGB drivers report min > max for inverted scales, hence the i64.
fn from_percent(percent: u8, min: u32, max: u32) -> u32 {
    let (min, max) = (i64::from(min), i64::from(max));
    let scaled = (max - min) * i64::from(percent.min(100));
    (min + (scaled as f64 / 100.0).round() as i64) as u32
}

fn to_percent(value: u32, min: u32, max: u32) -> u8 {
    if min == max {
        return 100;
    }
    let ratio = (f64::from(value) - f64::from(min)) / (f64::from(max) - f64::from(min));
    (ratio * 100.0).round().clamp(0.0, 100.0) as u8
}

#[cfg(test)]
mod tests {
    use std::{io::Write, net::TcpListener, thread};

    use super::protocol::{Zone, packet, read_packet, test_data::*, write_packet};
    use super::*;

    const RED: Lighting = Lighting::Static {
        color: Rgb([255, 0, 0]),
        brightness: 50,
    };

    fn controller(modes: Vec<Mode>, leds: usize) -> Controller {
        Controller {
            kind: 0,
            name: "Board".into(),
            vendor: "Vendor".into(),
            description: "Driver".into(),
            active_mode: 0,
            modes,
            zones: vec![Zone {
                name: "JARGB 1".into(),
                led_count: leds as u32,
                color_count: leds,
            }],
            colors: vec![0; leds],
        }
    }

    fn direct() -> Mode {
        mode(
            "Direct",
            MODE_FLAG_HAS_PER_LED_COLOR,
            MODE_COLORS_PER_LED,
            vec![],
        )
    }

    #[test]
    fn dims_the_color_of_every_led_without_hardware_brightness() {
        let plan = plan(&controller(vec![direct()], 3), None, RED).unwrap();
        assert_eq!((plan.index, plan.colors), (0, Some(vec![128; 3])));
    }

    #[test]
    fn prefers_static_and_hardware_brightness() {
        let fixed = mode(
            "Static",
            MODE_FLAG_HAS_MODE_SPECIFIC_COLOR | MODE_FLAG_HAS_BRIGHTNESS,
            MODE_COLORS_MODE_SPECIFIC,
            vec![0],
        );
        let device = controller(vec![direct(), fixed], 1);
        let result = plan(&device, None, RED).unwrap();
        assert_eq!((result.index, result.mode.brightness), (1, 6));
        assert_eq!((result.colors, result.mode.colors), (None, vec![0x0000ff]));
        assert!(plan(&device, Some(0), RED).is_err());
    }

    #[test]
    fn a_zone_change_keeps_the_other_zones() {
        let mut device = controller(vec![direct()], 1);
        device.zones.push(Zone {
            name: "JARGB 3".into(),
            led_count: 2,
            color_count: 2,
        });
        device.colors = vec![7, 8, 9];
        let result = plan(&device, Some(0), RED).unwrap();
        assert_eq!(result.colors, Some(vec![128, 8, 9]));
        let off = plan(&device, Some(1), Lighting::Off).unwrap();
        assert_eq!(off.colors, Some(vec![7, 0, 0]));
        assert!(plan(&device, Some(2), RED).is_err());
    }

    #[test]
    fn dimmed_colors_are_reported_as_chosen_until_changed_elsewhere() {
        let mut device = controller(vec![direct()], 1);
        let entry = plan(&device, None, RED).unwrap().dimmed.unwrap();
        let dimmed = Dimmed(HashMap::from([((7, 0), entry)]));
        device.colors = vec![128];
        let shown = to_device(7, &device, &dimmed);
        assert_eq!(
            (shown.color, shown.brightness),
            (Some(Rgb([255, 0, 0])), 50)
        );
        assert_eq!(shown.zones[0].brightness, 50);
        device.colors = vec![0xff00];
        let shown = to_device(7, &device, &dimmed);
        assert_eq!(
            (shown.color, shown.brightness),
            (Some(Rgb([0, 255, 0])), 100)
        );
    }

    #[test]
    fn never_uses_a_mode_that_saves_automatically() {
        let saving = mode(
            "Static",
            MODE_FLAG_HAS_MODE_SPECIFIC_COLOR | MODE_FLAG_AUTOMATIC_SAVE,
            MODE_COLORS_MODE_SPECIFIC,
            vec![0],
        );
        let device = controller(vec![saving.clone(), direct()], 1);
        assert_eq!(plan(&device, None, RED).unwrap().index, 1);
        assert!(plan(&controller(vec![saving], 1), None, RED).is_err());
    }

    fn effect(effect: Effect) -> Lighting {
        Lighting::Effect {
            effect,
            color: Rgb([255, 0, 0]),
            brightness: 50,
            speed: 100,
        }
    }

    #[test]
    fn device_effects_use_the_settings_they_have() {
        let mut pulse = mode(
            "Pulse",
            MODE_FLAG_HAS_PER_LED_COLOR | MODE_FLAG_HAS_SPEED,
            MODE_COLORS_PER_LED,
            vec![],
        );
        (pulse.speed_min, pulse.speed_max) = (1, 6);
        let cycle = mode("Color Cycle", MODE_FLAG_HAS_SPEED, MODE_COLORS_NONE, vec![]);
        let mut gpu = controller(vec![direct(), pulse, cycle], 1);
        let names: Vec<_> = effects(&gpu).iter().map(|e| e.name).collect();
        assert_eq!(names, ["Breathing", "Color cycle"]);

        let breathing = plan(&gpu, None, effect(Effect::Breathing)).unwrap();
        assert_eq!((breathing.index, breathing.mode.speed), (1, 6));
        assert_eq!(breathing.colors, Some(vec![128]));
        let cycle = plan(&gpu, None, effect(Effect::ColorCycle)).unwrap();
        assert_eq!((cycle.index, cycle.colors), (2, None));
        assert!(plan(&gpu, None, effect(Effect::Rainbow)).is_err());

        gpu.active_mode = 1;
        gpu.modes[1].speed = 6;
        gpu.colors = vec![255];
        let shown = to_device(7, &gpu, &Dimmed::default());
        assert_eq!(shown.color, None);
        let active = shown.effect.unwrap();
        assert_eq!((active.effect, active.speed), (Effect::Breathing, 100));
        assert_eq!(active.color, Some(Rgb([255, 0, 0])));
    }

    #[test]
    fn off_uses_the_off_mode_or_black() {
        let off = mode("Off", 0, 0, vec![]);
        let device = controller(vec![direct(), off], 1);
        assert_eq!(plan(&device, None, Lighting::Off).unwrap().index, 1);
        let black = plan(&controller(vec![direct()], 2), None, Lighting::Off).unwrap();
        assert_eq!(black.colors, Some(vec![0, 0]));
    }

    #[test]
    fn a_device_without_leds_is_an_error() {
        assert!(plan(&controller(vec![direct()], 0), None, RED).is_err());
    }

    #[test]
    fn percent_conversion_round_trips() {
        assert_eq!((from_percent(0, 1, 10), from_percent(100, 1, 10)), (1, 10));
        assert_eq!((from_percent(100, 10, 1), to_percent(1, 10, 1)), (1, 100));
        assert_eq!(to_percent(5, 10, 10), 100);
    }

    /// Serves one client with one device and returns the write packets it got.
    fn fake_server(version: u32) -> (SocketAddr, thread::JoinHandle<Vec<u32>>) {
        fake_server_with(version, controller(vec![direct()], 2))
    }

    fn fake_server_with(
        version: u32,
        device: Controller,
    ) -> (SocketAddr, thread::JoinHandle<Vec<u32>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut writes = vec![];
            while let Ok(p) = read_packet(&mut stream) {
                // Unsolicited notification that the client has to skip.
                write_packet(&mut stream, 0, 100, &[]).unwrap();
                let reply = match p.id {
                    packet::REQUEST_PROTOCOL_VERSION => Some(version.to_le_bytes().to_vec()),
                    packet::REQUEST_CONTROLLER_COUNT => {
                        Some([1u32, 7].map(u32::to_le_bytes).concat())
                    }
                    packet::REQUEST_CONTROLLER_DATA => Some(encode_controller(&device)),
                    packet::SET_CLIENT_NAME => None,
                    id => {
                        writes.push(id);
                        None
                    }
                };
                if let Some(data) = reply {
                    write_packet(&mut stream, p.device_id, p.id, &data).unwrap();
                }
                let ack = [p.id, 0].map(u32::to_le_bytes).concat();
                write_packet(&mut stream, p.device_id, packet::ACK, &ack).unwrap();
                stream.flush().unwrap();
            }
            writes
        });
        (address, handle)
    }

    #[test]
    fn lists_and_colors_devices_over_tcp() {
        let (address, server) = fake_server(6);
        let adapter = OpenRgbAdapter::new(address);
        let snapshot = adapter.snapshot();
        assert_eq!(snapshot.integration.state, IntegrationState::Connected);
        assert_eq!(snapshot.devices[0].id, "7");
        adapter.apply("7", None, RED).unwrap();
        drop(adapter);
        // Direct is already active, so only the colors are sent.
        assert_eq!(server.join().unwrap(), [packet::UPDATE_LEDS]);
    }

    #[test]
    fn restores_led_counts_of_empty_headers_only() {
        for (leds, expected) in [(0, vec![packet::RESIZE_ZONE]), (2, vec![])] {
            let mut board = controller(vec![direct()], leds);
            board.zones[0].led_count = leds as u32;
            let count = LedCount {
                device: board.name.clone(),
                zone: board.zones[0].name.clone(),
                count: 3,
            };
            let (address, server) = fake_server_with(6, board);
            let adapter = OpenRgbAdapter::new(address);
            adapter.restore_led_counts(&[count]).unwrap();
            drop(adapter);
            assert_eq!(server.join().unwrap(), expected);
        }
    }

    #[test]
    fn sends_a_logitech_mode_even_if_it_is_reported_as_active() {
        let red = mode(
            "Static",
            MODE_FLAG_HAS_MODE_SPECIFIC_COLOR,
            MODE_COLORS_MODE_SPECIFIC,
            vec![128],
        );
        for (driver, expected) in [
            (LOGITECH_DRIVER, vec![packet::UPDATE_MODE]),
            ("Driver", vec![]),
        ] {
            let mut mouse = controller(vec![red.clone(), direct()], 1);
            mouse.description = driver.into();
            let (address, server) = fake_server_with(6, mouse);
            let adapter = OpenRgbAdapter::new(address);
            adapter.apply("7", None, RED).unwrap();
            drop(adapter);
            assert_eq!(server.join().unwrap(), expected);
        }
    }

    #[test]
    fn reconnects_after_losing_the_connection_during_apply() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adapter = OpenRgbAdapter::new(listener.local_addr().unwrap());
        // A connection whose other end is already closed.
        let dead = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            for reply in [Some(6u32), None] {
                let p = read_packet(&mut stream).unwrap();
                if let Some(version) = reply {
                    write_packet(&mut stream, 0, p.id, &version.to_le_bytes()).unwrap();
                }
                let ack = [p.id, 0].map(u32::to_le_bytes).concat();
                write_packet(&mut stream, 0, packet::ACK, &ack).unwrap();
            }
        });
        assert!(adapter.apply("7", None, RED).is_err());
        dead.join().unwrap();
        assert!(adapter.client.lock().unwrap().is_none());
    }

    #[test]
    fn reports_old_and_missing_servers() {
        let (address, _server) = fake_server(4);
        let old = OpenRgbAdapter::new(address).snapshot();
        assert_eq!(old.integration.state, IntegrationState::Error);

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let missing = OpenRgbAdapter::new(address).snapshot();
        assert_eq!(missing.integration.state, IntegrationState::Disconnected);
    }
}
