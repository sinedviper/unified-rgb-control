//! Lighting of the fan and ARGB headers of an MSI board.
//!
//! The board has a USB controller for its lights. A setup report prepares it
//! for colors from the PC, then every header takes a report with the colors of
//! its LEDs. Nothing is stored in the board, so effects are drawn here. The
//! format was learned from `MSIMotherboard761Controller.cpp` of OpenRGB. See
//! "Motherboard and ARGB" in DEVELOPMENT_PLAN.md.

use std::{
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime},
};

use hidapi::{HidApi, HidDevice};
use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

use super::{
    animation::{self, Settings},
    openrgb::dim,
};
use crate::devices::{
    AdapterSnapshot, Device, DeviceKind, DeviceZone, Integration, IntegrationState, LedCount,
    Lighting, Rgb, adapters::DeviceAdapter, effects::ActiveEffect,
};

const ID: &str = "msi-board";
const DEVICE_ID: &str = "board";
/// The name the controller gives itself. Profiles find the board by it.
pub const NAME: &str = "MSI MYSTIC LIGHT";
/// Many boards share the USB ID but not the format, so ask Windows for the name.
const BOARDS: [&str; 1] = ["PRO B850M-A WIFI PZ (MS-7E78)"];
const USB_ID: (u16, u16) = (0x0db0, 0x0076);

/// Name, row in the setup report, and address in the color report.
const HEADERS: [(&str, usize, [u8; 2]); 4] = [
    ("JAF", 3, [0x08, 0]),
    ("JARGB 1", 0, [0x04, 0]),
    ("JARGB 2", 1, [0x04, 1]),
    ("JARGB 3", 2, [0x04, 2]),
];
pub const MAX_LEDS: u32 = 240;

const SETUP_REPORT: u8 = 0x50;
const COLOR_REPORT: u8 = 0x51;
const ROW: usize = 16;
const ROWS: usize = 18;
const SETUP_SIZE: usize = 1 + ROWS * ROW + 1;
const COLORS_START: usize = 7;
const COLORS_SIZE: usize = COLORS_START + 3 * MAX_LEDS as usize;

/// MSI Center can change the board, and colors stay invisible afterwards. So
/// the setup is sent again before a change, but not while dragging a slider.
const PREPARE_AFTER: Duration = Duration::from_secs(5);
const RETRY_AFTER: Duration = Duration::from_secs(3);
/// The clock jumps further than this when the PC has slept. The board has lost
/// its colors then.
const SLEPT: Duration = Duration::from_secs(15);
const CHECK_CLOCK: Duration = Duration::from_secs(5);

type Counts = [u32; HEADERS.len()];
type Lights = [Option<Lighting>; HEADERS.len()];

pub fn is_supported() -> bool {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"HARDWARE\DESCRIPTION\System\BIOS")
        .and_then(|key| key.get_value::<String, _>("BaseBoardProduct"))
        .is_ok_and(|name| BOARDS.contains(&&*name))
}

fn setup_report(counts: &Counts) -> [u8; SETUP_SIZE] {
    // A lit row, and one for lights this board does not have.
    const LIT: [u8; ROW] = [
        0x09, 0xff, 0, 0, 0, 0xff, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0x03, 0x15, 0x78,
    ];
    const UNUSED: [u8; ROW] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x1e];
    // The last row stands for all lights. OpenRGB leaves it like this.
    const ALL: [u8; ROW] = [
        0x09, 0xff, 0, 0, 0, 0xff, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0x03, 0x95, 0x1e,
    ];
    let mut report = [0; SETUP_SIZE];
    report[0] = SETUP_REPORT;
    for (row, bytes) in report[1..].as_chunks_mut::<ROW>().0.iter_mut().enumerate() {
        bytes.copy_from_slice(match row {
            0..4 => &LIT,
            17 => &ALL,
            _ => &UNUSED,
        });
    }
    for ((_, row, _), count) in HEADERS.iter().zip(counts) {
        report[(row + 1) * ROW] = *count as u8;
    }
    report
}

fn color_report(header: usize, colors: &[Rgb]) -> [u8; COLORS_SIZE] {
    let (_, _, [kind, number]) = HEADERS[header];
    let mut report = [0; COLORS_SIZE];
    let count = colors.len() as u8;
    report[..COLORS_START].copy_from_slice(&[COLOR_REPORT, 0x09, kind, number, 0, 0, count]);
    for (bytes, Rgb(color)) in report[COLORS_START..]
        .as_chunks_mut()
        .0
        .iter_mut()
        .zip(colors)
    {
        *bytes = *color;
    }
    report
}

struct Board(HidDevice);

impl Board {
    fn open() -> Result<Self, String> {
        // The other devices are not needed. Every user of `HidApi` has to call
        // this first, or the next one that does panics.
        HidApi::disable_device_discovery();
        let api = HidApi::new().map_err(|e| e.to_string())?;
        api.open(USB_ID.0, USB_ID.1)
            .map(Self)
            .map_err(|e| format!("The light controller of the board could not be opened: {e}"))
    }

    fn send(&self, report: &[u8]) -> Result<(), String> {
        self.0
            .send_feature_report(report)
            .map_err(|e| format!("The board did not accept a color: {e}"))
    }
}

#[derive(Default)]
struct State {
    supported: bool,
    found: bool,
    problem: Option<String>,
    counts: Counts,
    lights: Lights,
    /// Grows with every change.
    revision: u64,
    last_change: Option<Instant>,
    needs_setup: bool,
    stopped: bool,
}

impl State {
    fn changed(&mut self) {
        // The setup also clears headers that have not changed.
        for (light, count) in self.lights.iter_mut().zip(self.counts) {
            if count > 0 {
                light.get_or_insert(Lighting::Off);
            }
        }
        self.needs_setup |= self
            .last_change
            .is_none_or(|time| time.elapsed() >= PREPARE_AFTER);
        self.last_change = Some(Instant::now());
        self.revision += 1;
    }

    fn set_count(&mut self, header: usize, count: u32) {
        if self.counts[header] != count {
            self.counts[header] = count;
            // Before the first color there is nothing to show.
            if self.revision > 0 {
                self.changed();
                self.needs_setup = true;
            }
        }
    }
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    /// Wakes the thread up.
    signal: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Waits until something changes, but not longer than `time`.
    fn wait(&self, revision: u64, time: Duration) {
        let _ = self
            .signal
            .wait_timeout_while(self.lock(), time, |state| {
                state.revision == revision && !state.stopped
            })
            .unwrap_or_else(|e| e.into_inner());
    }

    /// Runs on its own thread, because the board takes its time.
    fn run(&self) {
        while !self.lock().stopped {
            let result = Board::open().and_then(|board| {
                let mut state = self.lock();
                state.found = true;
                state.problem = None;
                state.needs_setup = true;
                drop(state);
                log::info!("board: connected");
                self.show(&board)
            });
            let Err(problem) = result else { return };
            let mut state = self.lock();
            if state.problem.as_ref() != Some(&problem) {
                log::warn!("board: {problem}");
            }
            state.problem = Some(problem);
            let revision = state.revision;
            drop(state);
            self.wait(revision, RETRY_AFTER);
        }
    }

    /// Ends without an error when the app does.
    fn show(&self, board: &Board) -> Result<(), String> {
        let start = Instant::now();
        let mut shown: [Vec<Rgb>; HEADERS.len()] = Default::default();
        let mut clock = SystemTime::now();
        loop {
            let frame_start = Instant::now();
            let mut state = self.lock();
            if clock.elapsed().is_ok_and(|time| time > SLEPT) {
                log::info!("board: colors are sent again after sleep");
                state.needs_setup = true;
            }
            clock = SystemTime::now();
            let (counts, lights) = (state.counts, state.lights);
            let (revision, stopped) = (state.revision, state.stopped);
            // Leave the board alone until there is a color for it.
            let setup = revision > 0 && std::mem::take(&mut state.needs_setup);
            drop(state);

            if setup {
                board.send(&setup_report(&counts))?;
                shown = Default::default();
            }
            // Effects end with the app, so leave their color behind.
            let seconds = (!stopped).then(|| start.elapsed().as_secs_f32());
            let colors = frame(&counts, &lights, seconds);
            for (header, colors) in colors.into_iter().enumerate() {
                if !colors.is_empty() && shown[header] != colors {
                    board.send(&color_report(header, &colors))?;
                    shown[header] = colors;
                }
            }
            if stopped {
                return Ok(());
            }
            let is_animated = lights
                .iter()
                .any(|light| matches!(light, Some(Lighting::Effect { .. })));
            let pause = if is_animated {
                animation::FRAME.saturating_sub(frame_start.elapsed())
            } else {
                CHECK_CLOCK
            };
            self.wait(revision, pause);
        }
    }
}

/// The colors of all LEDs. Without a time, effects show their fixed color.
fn frame(counts: &Counts, lights: &Lights, seconds: Option<f32>) -> [Vec<Rgb>; HEADERS.len()] {
    let total = counts.iter().sum::<u32>().max(1) as f32;
    let mut start = 0;
    std::array::from_fn(|header| {
        let leds = start..start + counts[header];
        start = leds.end;
        let Some(light) = lights[header] else {
            return vec![];
        };
        let fixed = match light {
            Lighting::Off => Rgb([0; 3]),
            Lighting::Static { color, brightness } => dim(color, brightness),
            Lighting::Effect { .. } => match (settings(light), seconds) {
                (Some(settings), Some(seconds)) => {
                    return leds
                        .map(|led| settings.color_at(seconds, led as f32 / total))
                        .collect();
                }
                (Some(settings), None) => settings.resting_color(),
                (None, _) => return vec![],
            },
        };
        vec![fixed; leds.len()]
    })
}

/// `None` if it is not an effect this app can draw.
fn settings(light: Lighting) -> Option<Settings> {
    let Lighting::Effect {
        effect,
        color,
        brightness,
        speed,
    } = light
    else {
        return None;
    };
    let info = animation::EFFECTS.iter().find(|i| i.effect == effect)?;
    Some(Settings {
        info: *info,
        color,
        brightness: brightness.min(100),
        speed: speed.min(100),
    })
}

pub struct MsiBoardAdapter {
    shared: Arc<Shared>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl MsiBoardAdapter {
    pub fn start(counts: &[LedCount]) -> Self {
        let shared = Arc::<Shared>::default();
        let supported = is_supported();
        {
            let mut state = shared.lock();
            state.supported = supported;
            set_counts(&mut state, counts);
        }
        let thread = supported.then(|| {
            let shared = shared.clone();
            thread::spawn(move || shared.run())
        });
        Self {
            shared,
            thread: Mutex::new(thread),
        }
    }
}

fn set_counts(state: &mut State, counts: &[LedCount]) {
    for saved in counts.iter().filter(|saved| saved.device == NAME) {
        if let Some(header) = HEADERS.iter().position(|(name, ..)| *name == saved.zone) {
            state.set_count(header, saved.count.min(MAX_LEDS));
        }
    }
}

impl DeviceAdapter for MsiBoardAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let state = self.shared.lock();
        let (integration, message) = if !state.supported {
            let message = "Only the MSI PRO B850M-A WIFI PZ is supported.";
            (IntegrationState::Disconnected, Some(message.into()))
        } else if state.problem.is_some() {
            (IntegrationState::Error, state.problem.clone())
        } else if !state.found {
            (IntegrationState::Disconnected, None)
        } else if state.counts == [0; HEADERS.len()] {
            let message = "Enter how many LEDs are connected to the board on the Devices page.";
            (IntegrationState::Connected, Some(message.into()))
        } else {
            (IntegrationState::Connected, None)
        };
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "MSI motherboard".into(),
                state: integration,
                message,
            },
            devices: state.found.then(|| to_device(&state)).into_iter().collect(),
        }
    }

    /// The thread of the board sends it.
    fn apply(
        &self,
        device_id: &str,
        zone: Option<usize>,
        lighting: Lighting,
    ) -> Result<(), String> {
        let mut state = self.shared.lock();
        if device_id != DEVICE_ID || zone.is_some_and(|zone| zone >= HEADERS.len()) {
            return Err("This light of the board does not exist".into());
        }
        if let Some(problem) = &state.problem {
            return Err(problem.clone());
        }
        if let Lighting::Effect { effect, .. } = lighting
            && settings(lighting).is_none()
        {
            return Err(format!("{NAME} has no {} effect", effect.name()));
        }
        let headers: Vec<_> = (0..HEADERS.len())
            .filter(|header| zone.is_none_or(|zone| zone == *header) && state.counts[*header] > 0)
            .collect();
        if headers.is_empty() {
            return Err(format!(
                "{NAME} has no LEDs here. Enter how many there are on the Devices page."
            ));
        }
        for header in headers {
            state.lights[header] = Some(lighting);
        }
        state.changed();
        drop(state);
        self.shared.signal.notify_all();
        Ok(())
    }

    fn led_counts(&self) -> Vec<LedCount> {
        let counts = self.shared.lock().counts;
        HEADERS
            .iter()
            .zip(counts)
            .filter(|(_, count)| *count > 0)
            .map(|((name, ..), count)| LedCount {
                device: NAME.into(),
                zone: (*name).into(),
                count,
            })
            .collect()
    }

    fn restore_led_counts(&self, counts: &[LedCount]) -> Result<(), String> {
        set_counts(&mut self.shared.lock(), counts);
        self.shared.signal.notify_all();
        Ok(())
    }

    fn set_led_count(&self, device_id: &str, zone: usize, count: u32) -> Result<(), String> {
        if device_id != DEVICE_ID || zone >= HEADERS.len() {
            return Err("This header does not exist".into());
        }
        if count > MAX_LEDS {
            return Err(format!("A header can have up to {MAX_LEDS} LEDs"));
        }
        self.shared.lock().set_count(zone, count);
        self.shared.signal.notify_all();
        Ok(())
    }

    fn stop(&self) {
        self.shared.lock().stopped = true;
        self.shared.signal.notify_all();
        let thread = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

fn to_device(state: &State) -> Device {
    let zones: Vec<_> = HEADERS
        .iter()
        .enumerate()
        .map(|(index, (name, ..))| {
            let light = state.lights[index];
            let (color, brightness) = match light {
                Some(Lighting::Static { color, brightness }) => (Some(color), brightness),
                Some(Lighting::Off) => (Some(Rgb([0; 3])), 100),
                Some(Lighting::Effect { brightness, .. }) => (None, brightness),
                None => (None, 100),
            };
            let settings = light.and_then(settings);
            DeviceZone {
                index,
                name: (*name).into(),
                led_count: Some(state.counts[index]),
                max_led_count: Some(MAX_LEDS),
                color,
                brightness,
                effect: settings.map(|s| ActiveEffect::new(&s.info, s.color, s.speed)),
                effects: animation::EFFECTS.into(),
            }
        })
        .collect();
    let lit: Vec<_> = zones.iter().filter(|z| z.led_count != Some(0)).collect();
    let first = lit.first();
    let is_animated = lit.iter().any(|zone| zone.effect.is_some());
    let effect = first
        .and_then(|zone| zone.effect)
        .filter(|effect| lit.iter().all(|zone| zone.effect == Some(*effect)));
    Device {
        id: DEVICE_ID.into(),
        integration_id: ID.into(),
        name: NAME.into(),
        vendor: "MSI".into(),
        kind: DeviceKind::Motherboard,
        active_mode: (state.revision > 0).then(|| "Direct".into()),
        color: first.and_then(|zone| zone.color).filter(|_| !is_animated),
        supports_color: !lit.is_empty(),
        supports_zones: lit.len() > 1,
        brightness: first.map_or(100, |zone| zone.brightness),
        effect,
        effects: animation::EFFECTS.into(),
        zones,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::effects::Effect;

    const RED: Lighting = Lighting::Static {
        color: Rgb([255, 0, 0]),
        brightness: 50,
    };

    /// Without a thread, so nothing is sent.
    fn adapter(counts: Counts) -> MsiBoardAdapter {
        let shared = Arc::<Shared>::default();
        {
            let mut state = shared.lock();
            (state.supported, state.found, state.counts) = (true, true, counts);
        }
        MsiBoardAdapter {
            shared,
            thread: Mutex::new(None),
        }
    }

    fn effect(effect: Effect) -> Lighting {
        Lighting::Effect {
            effect,
            color: Rgb([200, 0, 0]),
            brightness: 50,
            speed: 100,
        }
    }

    #[test]
    fn builds_the_setup() {
        let report = setup_report(&[0, 1, 2, 3]);
        assert_eq!((report.len(), report[0]), (290, 0x50));
        // The last byte of a row: JARGB 1 to 3, JAF, and an unused one.
        let last = [16, 32, 48, 64, 80].map(|index: usize| report[index]);
        assert_eq!(last, [1, 2, 3, 0, 0x1e]);
        assert_eq!(report[1..4], [0x09, 0xff, 0]);
        assert_eq!(report[65..68], [0, 0, 0]);
        assert_eq!(report[287..], [0x95, 0x1e, 0]);
    }

    #[test]
    fn builds_colors() {
        let report = color_report(3, &[Rgb([1, 2, 3]), Rgb([4, 5, 6])]);
        assert_eq!(report.len(), 727);
        let start = [0x51, 9, 4, 2, 0, 0, 2, 1, 2, 3, 4, 5, 6, 0];
        assert_eq!(report[..14], start);
        assert_eq!(color_report(0, &[])[2..4], [8, 0]);
        color_report(1, &[Rgb([9; 3]); MAX_LEDS as usize]);
    }

    #[test]
    fn a_header_keeps_its_light_when_another_changes() {
        let board = adapter([0, 1, 0, 2]);
        board.apply(DEVICE_ID, Some(1), RED).unwrap();
        board
            .apply(DEVICE_ID, Some(3), effect(Effect::Breathing))
            .unwrap();
        assert!(board.apply(DEVICE_ID, Some(2), RED).is_err());
        assert!(
            board
                .apply(DEVICE_ID, None, effect(Effect::Meteor))
                .is_err()
        );
        let device = board.snapshot().devices.remove(0);
        assert_eq!((device.color, device.effect), (None, None));
        assert_eq!(device.zones[1].color, Some(Rgb([255, 0, 0])));
        assert_eq!(device.zones[1].brightness, 50);
        assert!(device.zones[3].effect.is_some());

        let state = board.shared.lock();
        let dark = Rgb([128, 0, 0]);
        let bright = Rgb([100, 0, 0]);
        let expected = [vec![], vec![dark], vec![], vec![bright; 2]];
        assert_eq!(frame(&state.counts, &state.lights, None), expected);
        assert_eq!(frame(&state.counts, &state.lights, Some(0.0)), expected);
    }

    #[test]
    fn prepares_the_board_once_for_changes_in_quick_succession() {
        let board = adapter([0, 1, 1, 0]);
        board.apply(DEVICE_ID, Some(1), RED).unwrap();
        let mut state = board.shared.lock();
        assert!(std::mem::take(&mut state.needs_setup));
        // The setup would leave this one in a color nobody chose.
        assert_eq!(state.lights[2], Some(Lighting::Off));
        drop(state);
        board.apply(DEVICE_ID, Some(1), RED).unwrap();
        assert!(!board.shared.lock().needs_setup);
        board.set_led_count(DEVICE_ID, 1, 20).unwrap();
        assert!(board.shared.lock().needs_setup);
    }

    #[test]
    fn led_counts_can_be_saved_and_restored() {
        let board = adapter([0; 4]);
        assert!(board.apply(DEVICE_ID, None, RED).is_err());
        assert!(board.set_led_count(DEVICE_ID, 1, MAX_LEDS + 1).is_err());
        board.set_led_count(DEVICE_ID, 1, 12).unwrap();
        let saved = board.led_counts();
        assert_eq!((&*saved[0].zone, saved[0].count), ("JARGB 1", 12));
        let other = adapter([0; 4]);
        other.restore_led_counts(&saved).unwrap();
        assert_eq!(other.led_counts(), saved);
    }

    #[test]
    #[ignore = "needs the board, and changes its colors"]
    fn real_board_shows_colors() {
        assert!(is_supported());
        let board = Board::open().unwrap();
        println!("{:?}", board.0.get_product_string());
        let counts = [0, 1, 2, 3];
        let time = |report: &[u8]| {
            let start = Instant::now();
            board.send(report).unwrap();
            start.elapsed().as_millis()
        };
        println!("setup: {} ms", time(&setup_report(&counts)));
        for color in [[255, 0, 0], [0, 255, 0], [0, 0, 255]] {
            for header in 1..HEADERS.len() {
                let colors = vec![Rgb(color); counts[header] as usize];
                let name = HEADERS[header].0;
                println!("{name}: {} ms", time(&color_report(header, &colors)));
            }
            thread::sleep(Duration::from_secs(3));
        }
    }
}
