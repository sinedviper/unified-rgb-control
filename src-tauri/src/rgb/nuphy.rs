//! Lighting of the NuPhy Air75 V3 over its USB cable.
//!
//! Commands follow <https://github.com/fldc/nuphyctl> (MIT) and NuPhy's own web
//! app. Only the session handshake, two reads and the write of the lights are
//! sent, never commands for keys or firmware. The wireless dongle answers the
//! handshake but refuses the rest, so the cable is required. The keyboard keeps
//! the color without the cable. See "Keyboard" in DEVELOPMENT_PLAN.md.

use std::{
    ops::Range,
    sync::Mutex,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use hidapi::{HidApi, HidDevice};

use crate::devices::{
    AdapterSnapshot, Battery, Device, DeviceKind, DeviceZone, Integration, IntegrationState,
    Lighting, Rgb,
    adapters::DeviceAdapter,
    effects::{ActiveEffect, Effect, EffectInfo},
    usb,
};

const ID: &str = "nuphy";
const DEVICE_ID: &str = "keyboard";
const VENDOR_ID: u16 = 0x19f5;
const KEYBOARD_ID: u16 = 0x1028;
const DONGLE_ID: u16 = 0x2620;
/// Usage page and usage of the configuration channel.
const CHANNEL: (u16, u16) = (1, 0);

const SIZE: usize = 64;
const HEADER: usize = 8;
const ANSWER_TIMEOUT: Duration = Duration::from_millis(500);
/// An answer sometimes gets lost. All commands used here can be repeated.
const ATTEMPTS: usize = 3;
/// The keyboard is still busy showing a new color after confirming it, and
/// would undo a brightness that arrives earlier.
const SHOW_TIME: Duration = Duration::from_millis(100);

const SET_SESSION_KEY: u8 = 0xee;
const GET_BASE: u8 = 0xa0;
const GET_LIGHT_STATE: u8 = 0xd5;
const SET_LIGHT_STATE: u8 = 0xd6;

/// The settings of both lights, one after the other.
type Lights = [u8; 17];

/// One light: effect, brightness, speed, direction (only the keys), multicolor,
/// palette, red, green, blue.
struct Part {
    name: &'static str,
    range: Range<usize>,
    static_effect: u8,
    /// Names in NuPhy's web app and the number of the first one.
    effects: (u8, &'static [&'static str]),
    /// The effects offered here: number, whether it has a color and a speed.
    offered: &'static [(Effect, u8, bool, bool)],
}

/// Speeds are gears from 0 to this.
const MAX_SPEED: u8 = 4;

const PARTS: [Part; 2] = [
    Part {
        name: "Keys",
        range: 0..9,
        static_effect: 3,
        effects: (
            1,
            &[
                "Ray", "Stair", "Static", "Breath", "Flower", "Wave", "Ripple", "Spout", "Galaxy",
                "Rotation", "Ripple 2", "Point", "Grid", "Time", "Rain", "Ribbon", "Gaming",
                "Identify", "Windmill", "Diagonal",
            ],
        ),
        // Settings as in NuPhy's web app. "Rainbow" is its wave band.
        offered: &[
            (Effect::Breathing, 4, true, true),
            (Effect::ColorCycle, 1, false, true),
            (Effect::Rainbow, 16, false, true),
            (Effect::Wave, 6, true, true),
            (Effect::VerticalWave, 7, true, true),
            (Effect::Ripple, 11, true, true),
            (Effect::Fountain, 8, true, true),
            (Effect::Galaxy, 9, true, true),
            (Effect::Rotation, 10, true, true),
            (Effect::Rain, 15, true, true),
            (Effect::Flowers, 5, false, true),
            (Effect::Diagonal, 20, false, true),
            (Effect::Windmill, 19, true, true),
            (Effect::Staircase, 2, true, false),
            (Effect::SinglePoint, 12, true, true),
            (Effect::Grid, 13, true, true),
            (Effect::FlowingLight, 14, true, true),
        ],
    },
    Part {
        name: "Side lights",
        range: 9..17,
        static_effect: 2,
        effects: (0, &["Time", "Neon", "Static", "Breathe", "Rhythm"]),
        offered: &[
            (Effect::Breathing, 3, true, false),
            (Effect::ColorCycle, 1, false, true),
            (Effect::FlowingLight, 0, true, true),
        ],
    },
];

impl Part {
    fn brightness(&self) -> usize {
        self.range.start + 1
    }

    fn color(&self) -> Range<usize> {
        self.range.end - 3..self.range.end
    }

    fn palette(&self) -> usize {
        self.range.end - 4
    }

    fn multicolor(&self) -> usize {
        self.range.end - 5
    }

    fn speed(&self) -> usize {
        self.range.start + 2
    }

    fn offered(&self) -> impl Iterator<Item = (u8, EffectInfo)> {
        self.offered
            .iter()
            .map(|&(effect, number, has_color, has_speed)| {
                let info = EffectInfo {
                    effect,
                    name: effect.name(),
                    has_color,
                    has_speed,
                    has_brightness: true,
                    drawn_by_app: false,
                };
                (number, info)
            })
    }

    /// The number of an effect. The side lights have no rainbow, their closest
    /// effect goes through the same colors.
    fn number(&self, effect: Effect) -> Option<u8> {
        let find = |effect| {
            self.offered()
                .find(|(_, info)| info.effect == effect)
                .map(|(number, _)| number)
        };
        find(effect).or_else(|| {
            (effect == Effect::Rainbow)
                .then(|| find(Effect::ColorCycle))
                .flatten()
        })
    }

    fn active(&self, lights: &Lights) -> Option<ActiveEffect> {
        let (_, info) = self
            .offered()
            .find(|(number, _)| *number == lights[self.range.start])?;
        let color = &lights[self.color()];
        Some(ActiveEffect::new(
            &info,
            Rgb([color[0], color[1], color[2]]),
            lights[self.speed()].min(MAX_SPEED) * (100 / MAX_SPEED),
        ))
    }

    /// Leaves the light as it is if it does not have the effect.
    fn change(&self, lights: &mut Lights, lighting: Lighting) {
        match lighting {
            Lighting::Off => lights[self.brightness()] = 0,
            Lighting::Static { color, brightness } => {
                lights[self.range.start] = self.static_effect;
                lights[self.brightness()] = brightness.min(100);
                lights[self.multicolor()] = 0;
                lights[self.palette()] = 0;
                lights[self.color()].copy_from_slice(&color.0);
            }
            Lighting::Effect {
                effect,
                color,
                brightness,
                speed,
            } => {
                let Some(number) = self.number(effect) else {
                    return;
                };
                let gear = (u16::from(speed.min(100)) * u16::from(MAX_SPEED) + 50) / 100;
                lights[self.range.start] = number;
                lights[self.brightness()] = brightness.min(100);
                lights[self.speed()] = gear as u8;
                lights[self.multicolor()] = 0;
                lights[self.palette()] = 0;
                lights[self.color()].copy_from_slice(&color.0);
            }
        }
    }

    fn effect(&self, lights: &Lights) -> &'static str {
        let (first, names) = self.effects;
        lights[self.range.start]
            .checked_sub(first)
            .and_then(|index| names.get(usize::from(index)))
            .unwrap_or(&"Effect")
    }

    fn zone(&self, index: usize, lights: &Lights) -> DeviceZone {
        let has_color =
            lights[self.range.start] == self.static_effect && lights[self.multicolor()] == 0;
        let color = &lights[self.color()];
        DeviceZone {
            index,
            name: self.name.into(),
            led_count: None,
            max_led_count: None,
            color: has_color.then(|| Rgb([color[0], color[1], color[2]])),
            brightness: lights[self.brightness()].min(100),
            effect: self.active(lights),
            effects: self.offered().map(|(_, info)| info).collect(),
        }
    }
}

type Packet = [u8; SIZE];

trait Link: Send {
    fn send(&self, packet: &Packet) -> Result<(), String>;
    /// Waits for the next packet, or returns `None` after `timeout`.
    fn receive(&self, timeout: Duration) -> Result<Option<Packet>, String>;
}

impl Link for HidDevice {
    fn send(&self, packet: &Packet) -> Result<(), String> {
        let mut report = [0; SIZE + 1]; // Starts with report number 0.
        report[1..].copy_from_slice(packet);
        self.write(&report).map(drop).map_err(|e| e.to_string())
    }

    fn receive(&self, timeout: Duration) -> Result<Option<Packet>, String> {
        let mut packet = [0; SIZE];
        let size = self
            .read_timeout(&mut packet, timeout.as_millis() as i32)
            .map_err(|e| e.to_string())?;
        Ok((size == SIZE).then_some(packet))
    }
}

fn checksum(packet: &Packet) -> u8 {
    packet[4..].iter().fold(0, |sum, b| sum.wrapping_add(*b))
}

struct Session<L> {
    link: L,
    key: u8,
}

impl<L: Link> Session<L> {
    fn open(link: L) -> Result<Self, String> {
        let mut session = Self { link, key: 0 };
        session.renew()?;
        Ok(session)
    }

    /// Agrees on a new key. The keyboard has one key for all programs, so
    /// another program may have changed it since the last command.
    fn renew(&mut self) -> Result<(), String> {
        self.key = retry(|| {
            let mut request = [0; SIZE];
            request[0] = 0x55;
            request[1] = SET_SESSION_KEY;
            // The keyboard returns these bytes combined with the key it chose. They
            // differ every time, so a late answer is not taken for the current one.
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(1, |time| time.as_nanos() as u64);
            for (i, byte) in request[HEADER..].iter_mut().enumerate() {
                *byte = (seed >> (i % 8 * 8)) as u8 ^ i as u8;
            }
            request[3] = checksum(&request);
            self.link.send(&request)?;
            let answer = wait_for(&self.link, |p| {
                let mut pairs = p[4..].iter().zip(&request[4..]);
                p[1] == SET_SESSION_KEY && pairs.all(|(got, sent)| got ^ sent == p[4])
            })?;
            Ok(answer[4])
        })?;
        Ok(())
    }

    /// `slot` selects one of several sets of settings and `offset` a place in it.
    fn command(
        &self,
        id: u8,
        slot: u8,
        offset: u8,
        size: u8,
        data: &[u8],
    ) -> Result<Vec<u8>, String> {
        let mut request = [0; SIZE];
        request[4] = size;
        request[5] = offset;
        request[7] = slot;
        request[HEADER..HEADER + data.len()].copy_from_slice(data);
        for byte in &mut request[4..HEADER + data.len()] {
            *byte ^= self.key;
        }
        request[0] = 0x55;
        request[1] = id;
        request[3] = checksum(&request);
        let answer = retry(|| {
            self.link.send(&request)?;
            wait_for(&self.link, |p| {
                p[1] == id && p[4..HEADER] == request[4..HEADER]
            })
        })?;
        if answer[2] != 0 {
            return Err(format!("the keyboard refused command {id:#04x}"));
        }
        let end = HEADER + usize::from(size);
        Ok(answer[HEADER..end].iter().map(|b| b ^ self.key).collect())
    }

    /// The lights of the mode the keyboard is in, and the slot they are stored in.
    fn lights(&self) -> Result<(u8, Lights), String> {
        // 0 is Mac and 1 is Windows, each with its own lights.
        let slot = self.command(GET_BASE, 0, 0, 8, &[])?[0];
        if slot > 1 {
            return Err(format!("the keyboard is in the unknown mode {slot}"));
        }
        // Reads ignore the offset, so always read everything.
        let size = size_of::<Lights>() as u8;
        let lights = self.command(GET_LIGHT_STATE, slot, 0, size, &[])?;
        lights
            .try_into()
            .map(|lights| (slot, lights))
            .map_err(|_| "the keyboard sent too little data".into())
    }

    /// Changes both lights, or only the one with the given index.
    fn apply(&self, zone: Option<usize>, lighting: Lighting) -> Result<(), String> {
        if let Lighting::Effect { effect, .. } = lighting
            && PARTS[zone.unwrap_or(0)].number(effect).is_none()
        {
            return Err(format!(
                "This keyboard light has no {} effect",
                effect.name()
            ));
        }
        let (slot, current) = self.lights()?;
        let mut lights = current;
        for (index, part) in PARTS.iter().enumerate() {
            if zone.is_none_or(|zone| zone == index) {
                part.change(&mut lights, lighting);
            }
        }
        self.write(slot, &current, &lights)
    }

    /// The keyboard stores every change, so only sends what is different.
    fn write(&self, slot: u8, current: &Lights, lights: &Lights) -> Result<(), String> {
        for part in &PARTS {
            if lights[part.range.clone()] == current[part.range.clone()] {
                continue;
            }
            let send = |range: Range<usize>| {
                let (offset, size) = (range.start as u8, range.len() as u8);
                self.command(SET_LIGHT_STATE, slot, offset, size, &lights[range])
            };
            let brightness = part.brightness();
            let mut only_brightness = *current;
            only_brightness[brightness] = lights[brightness];
            if lights[part.range.clone()] != only_brightness[part.range.clone()] {
                send(part.range.clone())?;
                thread::sleep(SHOW_TIME);
            }
            // The command above stores the brightness but shows the full color.
            send(brightness..brightness + 1)?;
        }
        Ok(())
    }
}

fn retry<T>(action: impl Fn() -> Result<T, String>) -> Result<T, String> {
    let mut result = action();
    for _ in 1..ATTEMPTS {
        if result.is_ok() {
            break;
        }
        result = action();
    }
    result
}

fn wait_for(link: &impl Link, matches: impl Fn(&Packet) -> bool) -> Result<Packet, String> {
    let start = Instant::now();
    loop {
        let left = ANSWER_TIMEOUT.saturating_sub(start.elapsed());
        if left.is_zero() {
            return Err("the keyboard did not answer".into());
        }
        if let Some(packet) = link.receive(left)?
            && packet[0] == 0xaa
            && packet[3] == checksum(&packet)
            && matches(&packet)
        {
            return Ok(packet);
        }
    }
}

fn to_device(lights: &Lights) -> Device {
    let is_off = PARTS.iter().all(|part| lights[part.brightness()] == 0);
    let zones: Vec<_> = PARTS
        .iter()
        .enumerate()
        .map(|(index, part)| part.zone(index, lights))
        .collect();
    let keys = &zones[0];
    let mode = if is_off {
        "Off"
    } else {
        PARTS[0].effect(lights)
    };
    Device {
        id: DEVICE_ID.into(),
        integration_id: ID.into(),
        name: "Air75 V3".into(),
        vendor: "NuPhy".into(),
        kind: DeviceKind::Keyboard,
        active_mode: Some(mode.into()),
        color: keys.color.filter(|_| !is_off),
        supports_color: true,
        supports_zones: true,
        brightness: keys.brightness,
        effect: keys.effect.filter(|_| !is_off),
        effects: keys.effects.clone(),
        zones,
    }
}

enum Failure {
    /// Only the dongle is there, or nothing at all.
    NoCable {
        dongle: bool,
    },
    Other(String),
}

impl Failure {
    fn message(self) -> String {
        match self {
            Self::NoCable { dongle: true } => "Changing the light needs the USB cable. Connect it \
                 and switch the keyboard to wired mode. The color stays after unplugging."
                .into(),
            Self::NoCable { dongle: false } => {
                "No NuPhy Air75 V3 is connected with a USB cable.".into()
            }
            Self::Other(message) => format!("NuPhy Air75 V3: {message}"),
        }
    }
}

fn connect() -> Result<Session<HidDevice>, Failure> {
    let other = |e: hidapi::HidError| Failure::Other(e.to_string());
    HidApi::disable_device_discovery(); // Only look for this vendor.
    let mut api = HidApi::new().map_err(other)?;
    api.add_devices(VENDOR_ID, 0).map_err(other)?;
    let keyboard = api.device_list().find(|device| {
        device.product_id() == KEYBOARD_ID && (device.usage_page(), device.usage()) == CHANNEL
    });
    let Some(keyboard) = keyboard else {
        let dongle = api.device_list().any(|d| d.product_id() == DONGLE_ID);
        return Err(Failure::NoCable { dongle });
    };
    let device = keyboard.open_device(&api).map_err(other)?;
    Session::open(device).map_err(Failure::Other)
}

#[derive(Default)]
pub struct NuphyAdapter {
    session: Mutex<Option<Session<HidDevice>>>,
}

impl NuphyAdapter {
    /// Runs `action` on the open session. If that fails, for example after the
    /// cable was unplugged, tries once more with a new one.
    fn with_session<T>(
        &self,
        action: impl Fn(&Session<HidDevice>) -> Result<T, String>,
    ) -> Result<T, Failure> {
        let mut slot = self.session.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mut session) = slot.take()
            && session.renew().is_ok()
            && let Ok(value) = action(&session)
        {
            *slot = Some(session);
            return Ok(value);
        }
        let session = connect()?;
        let value = action(&session).map_err(Failure::Other)?;
        *slot = Some(session);
        Ok(value)
    }
}

impl DeviceAdapter for NuphyAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let result = self.with_session(Session::lights);
        let state = match &result {
            Ok(_) => IntegrationState::Connected,
            Err(Failure::NoCable { .. }) => IntegrationState::Disconnected,
            Err(Failure::Other(_)) => IntegrationState::Error,
        };
        let (message, devices) = match result {
            Ok((_, lights)) => (None, vec![to_device(&lights)]),
            Err(failure) => (Some(failure.message()), vec![]),
        };
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "NuPhy keyboard".into(),
                state,
                message,
            },
            devices,
        }
    }

    /// No command for its charge is known. NuPhy's web app does not show it for
    /// this keyboard either. It is only seen here while the cable is connected.
    fn battery(&self) -> Option<Battery> {
        usb::is_plugged_in(VENDOR_ID, KEYBOARD_ID).then_some(Battery {
            level: None,
            charging: false,
            plugged_in: true,
        })
    }

    fn apply(
        &self,
        device_id: &str,
        zone: Option<usize>,
        lighting: Lighting,
    ) -> Result<(), String> {
        if device_id != DEVICE_ID || zone.is_some_and(|zone| zone >= PARTS.len()) {
            return Err("This keyboard light does not exist".into());
        }
        self.with_session(|session| session.apply(zone, lighting))
            .map_err(Failure::message)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    const KEY: u8 = 0x2d;
    // Read from a real keyboard.
    const RAINBOW: Lights = [
        3, 100, 2, 0, 1, 0xae, 255, 255, 255, 0, 100, 2, 0, 0x77, 255, 255, 255,
    ];
    const RED: Lights = [3, 100, 2, 0, 0, 0, 255, 0, 0, 0, 60, 2, 0, 0, 255, 255, 255];

    struct FakeKeyboard {
        mode: u8,
        refuses: bool,
        slots: RefCell<[Lights; 2]>,
        /// Offset and size of every write.
        writes: RefCell<Vec<(u8, u8)>>,
        /// How many of the next answers get lost.
        lost: RefCell<usize>,
        answer: RefCell<Option<Packet>>,
    }

    fn keyboard(mode: u8, refuses: bool) -> Session<FakeKeyboard> {
        Session::open(FakeKeyboard {
            mode,
            refuses,
            slots: RefCell::new([RAINBOW, RED]),
            writes: RefCell::default(),
            lost: RefCell::default(),
            answer: RefCell::default(),
        })
        .unwrap()
    }

    impl Link for FakeKeyboard {
        fn send(&self, packet: &Packet) -> Result<(), String> {
            assert_eq!((packet[0], packet[3]), (0x55, checksum(packet)));
            let mut answer = *packet;
            answer[0] = 0xaa;
            let slot = usize::from(packet[7] ^ KEY);
            let mut data = vec![];
            match packet[1] {
                SET_SESSION_KEY => answer[4..].iter_mut().for_each(|b| *b ^= KEY),
                _ if self.refuses => answer[2] = 0xff,
                GET_BASE => data = vec![self.mode, 8, 4, 6, 16, 0x82, 0, 0],
                GET_LIGHT_STATE => data = self.slots.borrow()[slot].to_vec(),
                SET_LIGHT_STATE => {
                    let (size, offset) = (packet[4] ^ KEY, packet[5] ^ KEY);
                    for i in 0..usize::from(size) {
                        self.slots.borrow_mut()[slot][usize::from(offset) + i] =
                            packet[HEADER + i] ^ KEY;
                    }
                    self.writes.borrow_mut().push((offset, size));
                }
                id => panic!("command {id:#x} must not be sent"),
            }
            for (to, from) in answer[HEADER..].iter_mut().zip(data) {
                *to = from ^ KEY;
            }
            answer[3] = checksum(&answer);
            *self.answer.borrow_mut() = Some(answer);
            Ok(())
        }

        fn receive(&self, _: Duration) -> Result<Option<Packet>, String> {
            let answer = self.answer.borrow_mut().take();
            let mut lost = self.lost.borrow_mut();
            if answer.is_some() && *lost > 0 {
                *lost -= 1;
                return Ok(None);
            }
            Ok(answer)
        }
    }

    fn color(color: [u8; 3], brightness: u8) -> Lighting {
        Lighting::Static {
            color: Rgb(color),
            brightness,
        }
    }

    #[test]
    fn changes_only_the_chosen_light_of_the_current_mode() {
        let session = keyboard(0, false);
        session.apply(Some(1), color([1, 2, 3], 40)).unwrap();
        session.apply(Some(1), color([1, 2, 3], 40)).unwrap();
        let mut expected = RAINBOW;
        expected[9..].copy_from_slice(&[2, 40, 2, 0, 0, 1, 2, 3]);
        assert_eq!(*session.link.slots.borrow(), [expected, RED]);
        assert_eq!(*session.link.writes.borrow(), [(9, 8), (10, 1)]);

        session.apply(None, color([4, 5, 6], 50)).unwrap();
        let expected = [3, 50, 2, 0, 0, 0, 4, 5, 6, 2, 50, 2, 0, 0, 4, 5, 6];
        assert_eq!(*session.link.slots.borrow(), [expected, RED]);
    }

    #[test]
    fn effects_change_the_lights_that_have_them() {
        let effect = |effect| Lighting::Effect {
            effect,
            color: Rgb([1, 2, 3]),
            brightness: 80,
            speed: 75,
        };
        let session = keyboard(1, false);
        session.apply(None, effect(Effect::Rainbow)).unwrap();
        let rainbow = [16, 80, 3, 0, 0, 0, 1, 2, 3, 1, 80, 3, 0, 0, 1, 2, 3];
        assert_eq!(session.lights(), Ok((1, rainbow)));

        session.apply(None, effect(Effect::Wave)).unwrap();
        let lights = session.lights().unwrap().1;
        assert_eq!((lights[0], &lights[9..]), (6, &rainbow[9..]));
        assert!(session.apply(Some(1), effect(Effect::Wave)).is_err());

        let device = to_device(&lights);
        assert_eq!(device.color, None);
        let wave = device.effect.unwrap();
        assert_eq!((wave.effect, wave.speed), (Effect::Wave, 75));
        assert_eq!(device.zones[1].effect.unwrap().effect, Effect::ColorCycle);
        assert_eq!(to_device(&RED).effect, None);
    }

    #[test]
    fn a_refusal_and_an_unknown_mode_are_errors() {
        assert!(keyboard(1, true).lights().is_err());
        let session = keyboard(2, false);
        assert!(session.apply(None, Lighting::Off).is_err());
        assert!(session.link.writes.borrow().is_empty());
    }

    #[test]
    fn repeats_a_command_when_its_answer_gets_lost() {
        let mut session = keyboard(1, false);
        *session.link.lost.borrow_mut() = 1;
        session.renew().unwrap();
        *session.link.lost.borrow_mut() = 1;
        assert_eq!(session.lights(), Ok((1, RED)));
    }

    #[test]
    fn dimming_sends_only_the_brightness() {
        let session = keyboard(1, false);
        session.apply(Some(0), color([255, 0, 0], 30)).unwrap();
        assert_eq!(session.link.slots.borrow()[1][1], 30);
        assert_eq!(*session.link.writes.borrow(), [(1, 1)]);
    }

    #[test]
    fn describes_the_lights() {
        let red = to_device(&RED);
        assert_eq!((red.color, red.brightness), (Some(Rgb([255, 0, 0])), 100));
        assert_eq!((red.zones[1].color, red.zones[1].brightness), (None, 60));
        assert_eq!(to_device(&RAINBOW).color, None);
        let session = keyboard(1, false);
        session.apply(None, Lighting::Off).unwrap();
        let off = to_device(&session.lights().unwrap().1);
        assert_eq!((off.active_mode.as_deref(), off.color), (Some("Off"), None));
    }

    #[test]
    #[ignore = "needs the keyboard on its cable; changes the color and puts it back"]
    fn real_keyboard_changes_and_restores_its_color() {
        let mut session = connect().map_err(Failure::message).unwrap();
        let (slot, before) = session.lights().unwrap();
        println!("slot {slot}, lights {before:02x?}");
        for (zone, brightness) in [(0, 50), (0, 20), (0, 80), (1, 50), (1, 20), (0, 35)] {
            for rgb in [[0, 0, 255], [0, 0, 254], [0, 0, 254]] {
                session.renew().unwrap();
                session.apply(Some(zone), color(rgb, brightness)).unwrap();
                thread::sleep(Duration::from_millis(300));
                // Set 2 is what the keyboard shows at the moment.
                let shown = session.command(GET_LIGHT_STATE, 2, 0, 17, &[]).unwrap();
                println!("{zone} {brightness}% shows {shown:02x?}");
                // The keys show a darker color, the side lights keep it.
                let share = if zone == 0 { brightness } else { 100 };
                let expected = 255 * u16::from(share) / 100;
                let blue = PARTS[zone].range.end - 1;
                assert!(u16::from(shown[blue]).abs_diff(expected) < 6);
            }
        }
        session.renew().unwrap();
        let changed = session.lights().unwrap().1;
        session.write(slot, &changed, &before).unwrap();
        thread::sleep(Duration::from_millis(500));
        session.renew().unwrap();
        assert_eq!(changed[..9], [3, 35, before[2], before[3], 0, 0, 0, 0, 254]);
        assert_eq!(changed[9..], [2, 20, before[11], 0, 0, 0, 0, 254]);
        assert_eq!(session.lights().unwrap(), (slot, before));
    }
}
