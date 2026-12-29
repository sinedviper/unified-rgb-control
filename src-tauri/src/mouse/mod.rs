//! Lighting, DPI and extra buttons of the mouse.
//!
//! The mouse itself maps buttons to other mouse buttons. For everything else it
//! hides the button from Windows and tells this app about it instead.

mod hidpp;
mod input;
mod lights;

use std::{
    sync::{Arc, Mutex, MutexGuard},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

pub use hidpp::MODEL;
use hidpp::{BUTTONS, ButtonMap, Event};
use input::{Media, Shortcut};
use lights::Offered;
pub use lights::{ID as INTEGRATION, LogitechAdapter};

use crate::devices::{Battery, Lighting};

pub const MAX_LEVELS: usize = 5;
/// The left, right and middle button come first and cannot be changed, so that
/// the mouse always stays usable.
const FIRST: usize = 3;
const CHANGEABLE: usize = BUTTONS - FIRST;
/// What the changeable buttons do without settings: back, forward, DPI, and
/// back and forward on the other side. This is also their factory setting.
const FACTORY: [Action; CHANGEABLE] = [
    Action::Click { button: 4 },
    Action::Click { button: 5 },
    Action::CycleDpi,
    Action::Click { button: 4 },
    Action::Click { button: 5 },
];
/// Its index in `FACTORY`. It is under the mouse and has no cap.
const DPI_BUTTON: usize = 2;
/// How the mouse starts in host mode.
const UNCHANGED: ButtonMap = [1, 2, 3, 4, 5, 6, 7, 8];

const SEARCH_INTERVAL: Duration = Duration::from_secs(5);
const EVENT_TIMEOUT: Duration = Duration::from_millis(100);
/// OpenRGB may prepare the mouse at the same time, so look again soon.
const FIRST_CHECK: Duration = Duration::from_secs(3);
const NEXT_CHECKS: Duration = Duration::from_secs(60);
/// OpenRGB still knows this mouse. When the mouse restarts, OpenRGB sends the last
/// color it knows, so the right one has to come after it.
const AFTER_OPENRGB: Duration = Duration::from_secs(3);
/// The mouse repeats `Event::Idle`, also after it is used again. It only means
/// that after a minute without use.
const LATE_IDLE: Duration = Duration::from_secs(30);
const LIGHT_ATTEMPTS: usize = 3;
const LIGHT_RETRY: Duration = Duration::from_millis(150);
/// Buttons are watched for the page of the app while it asks for them.
const VIEWED: Duration = Duration::from_secs(2);
const SHOW_PRESS: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    Factory,
    Nothing,
    /// A cap is in the place of this side button. The mouse cannot tell.
    Cap,
    /// 1 left, 2 right, 3 middle, 4 back, 5 forward.
    Click {
        button: u8,
    },
    Keys {
        shortcut: Shortcut,
    },
    Media {
        key: Media,
    },
    CycleDpi,
    NextDpi,
    PreviousDpi,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// From 1 to 5 values.
    pub levels: Vec<u16>,
    /// The level the mouse starts with.
    pub level: usize,
    /// For the buttons after the first three.
    pub buttons: Vec<Action>,
}

impl Settings {
    pub fn check(&self) -> Result<(), String> {
        let is_valid = (1..=MAX_LEVELS).contains(&self.levels.len())
            && self.levels.iter().all(|dpi| *dpi > 0)
            && self.level < self.levels.len()
            && self.buttons.len() == CHANGEABLE
            && self
                .buttons
                .iter()
                .enumerate()
                .all(|(index, action)| match action {
                    Action::Click { button } => (1..=5).contains(button),
                    Action::Cap => index != DPI_BUTTON,
                    Action::Keys { shortcut } => shortcut.is_valid(),
                    _ => true,
                });
        is_valid
            .then_some(())
            .ok_or_else(|| "These mouse settings are not valid".into())
    }

    fn action(&self, button: usize) -> Option<&Action> {
        let index = button.checked_sub(FIRST)?;
        match self.buttons.get(index)? {
            Action::Factory => FACTORY.get(index),
            action => Some(action),
        }
    }

    fn map(&self) -> ButtonMap {
        std::array::from_fn(|button| match self.action(button) {
            None => UNCHANGED[button],
            Some(Action::Click { button }) => *button,
            Some(_) => 0,
        })
    }

    fn needs_events(&self) -> bool {
        (0..BUTTONS)
            .filter_map(|button| self.action(button))
            .any(|action| !matches!(action, Action::Click { .. } | Action::Nothing | Action::Cap))
    }

    /// For the time when this app does not run: buttons it handles do what they
    /// can do alone.
    fn map_without_app(&self) -> ButtonMap {
        std::array::from_fn(|button| match self.action(button) {
            Some(Action::Click { button }) => *button,
            Some(Action::Nothing | Action::Cap) => 0,
            None => UNCHANGED[button],
            Some(_) => match FACTORY[button - FIRST] {
                Action::Click { button } => button,
                _ => UNCHANGED[button],
            },
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    connected: bool,
    dpi: u16,
    min_dpi: u16,
    max_dpi: u16,
    /// Levels in the memory of the mouse, for a start.
    stored_levels: Vec<u16>,
    level: usize,
    /// Changeable buttons that are or were just pressed.
    pressed: Vec<usize>,
    problem: Option<String>,
    settings: Option<Settings>,
}

#[derive(Default)]
struct State {
    settings: Option<Settings>,
    /// The settings have to be sent to the mouse.
    changed: bool,
    stopping: bool,
    viewed: Option<Instant>,
    view: View,
    pressed: [Option<Instant>; CHANGEABLE],
    /// The effects of the mouse, once it was found.
    offered: Option<Offered>,
    model: Option<&'static str>,
    /// What the lights should show. `None` leaves them alone.
    lighting: Option<Lighting>,
    lighting_changed: bool,
    lighting_problem: Option<String>,
    battery: Option<Battery>,
}

/// Runs on a thread of its own.
pub struct Mouse {
    state: Arc<Mutex<State>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Mouse {
    /// `found` is called when the mouse is found for the first time and has no
    /// color yet, on a thread of its own.
    pub fn start(settings: Option<Settings>, found: impl FnOnce() + Send + 'static) -> Self {
        let state = Arc::new(Mutex::new(State {
            settings,
            ..State::default()
        }));
        let shared = state.clone();
        let thread = thread::spawn(move || run(&shared, found));
        Self {
            state,
            thread: Mutex::new(Some(thread)),
        }
    }

    pub fn adapter(&self) -> LogitechAdapter {
        LogitechAdapter {
            state: self.state.clone(),
        }
    }

    pub fn view(&self) -> View {
        let mut state = lock(&self.state);
        state.viewed = Some(Instant::now());
        let pressed = (0..CHANGEABLE)
            .filter(|index| state.pressed[*index].is_some_and(|time| time.elapsed() < SHOW_PRESS))
            .collect();
        View {
            pressed,
            settings: state.settings.clone(),
            ..state.view.clone()
        }
    }

    /// `None` stops changing the mouse. It then keeps its DPI until it is
    /// switched off. Also goes to the level in `settings`.
    pub fn set(&self, settings: Option<Settings>) {
        let mut state = lock(&self.state);
        state.settings = settings;
        state.changed = true;
    }

    /// Leaves the mouse usable without this app.
    pub fn stop(&self) {
        lock(&self.state).stopping = true;
        let thread = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

fn run(state: &Mutex<State>, found: impl FnOnce() + Send + 'static) {
    let mut found = Some(found);
    let mut searched: Option<Instant> = None;
    loop {
        if lock(state).stopping {
            return;
        }
        if searched.is_none_or(|time| time.elapsed() > SEARCH_INTERVAL) {
            searched = Some(Instant::now());
            if let Some(mouse) = hidpp::Mouse::find() {
                let way = if mouse.is_on_cable() {
                    "cable"
                } else {
                    "receiver"
                };
                log::info!("mouse: connected by {way}");
                let needs_color = {
                    let mut state = lock(state);
                    state.offered = mouse.zones.first().cloned();
                    state.model = Some(mouse.model);
                    state.lighting.is_none()
                };
                if let Some(found) = found.take()
                    && needs_color
                {
                    thread::spawn(found);
                }
                if let Err(error) = Session::new(mouse, state).run() {
                    log::info!("mouse: {error}");
                }
                let mut state = lock(state);
                state.view.connected = false;
                state.battery = None;
            }
        }
        thread::sleep(EVENT_TIMEOUT);
    }
}

fn is_viewed(state: &State) -> bool {
    state.viewed.is_some_and(|time| time.elapsed() < VIEWED)
}

/// From finding the mouse until it is gone.
struct Session<'a> {
    mouse: hidpp::Mouse,
    state: &'a Mutex<State>,
    /// Whether nobody has used the mouse for a while.
    idle: bool,
    used_at: Option<Instant>,
    lights_off_at: Option<Instant>,
    show_again_at: Option<Instant>,
    /// What the mouse has been told.
    settings: Option<Settings>,
    level: usize,
    watching: bool,
    held: u16,
    /// Keys that this app holds down, by button.
    keys: [Option<Shortcut>; BUTTONS],
}

impl<'a> Session<'a> {
    fn new(mouse: hidpp::Mouse, state: &'a Mutex<State>) -> Self {
        Self {
            mouse,
            state,
            idle: false,
            used_at: None,
            lights_off_at: None,
            show_again_at: None,
            settings: None,
            level: 0,
            watching: false,
            held: 0,
            keys: Default::default(),
        }
    }

    /// Ends with an error when the mouse does not answer any more.
    fn run(&mut self) -> Result<(), String> {
        let result = self.serve();
        self.release_keys();
        result
    }

    fn serve(&mut self) -> Result<(), String> {
        let has_setup = self.mouse.has_setup();
        let levels = if has_setup {
            self.mouse.stored_levels()?
        } else {
            vec![]
        };
        {
            let mut state = lock(self.state);
            state.changed = false;
            self.settings = state.settings.clone().filter(|_| has_setup);
            state.view = View {
                connected: has_setup,
                min_dpi: self.mouse.ranges.iter().map(|r| r.0).min().unwrap_or(0),
                max_dpi: self.mouse.ranges.iter().map(|r| r.1).max().unwrap_or(0),
                stored_levels: levels,
                ..View::default()
            };
        }
        self.level = self.settings.as_ref().map_or(0, |s| s.level);
        self.apply()?;
        self.read_dpi()?;
        self.read_battery();
        self.show();
        self.show_again_at = Some(Instant::now() + AFTER_OPENRGB);
        let mut check = Instant::now() + FIRST_CHECK;
        let mut cable_check = Instant::now() + SEARCH_INTERVAL;
        loop {
            let (stopping, changed, lighting_changed, viewed) = {
                let mut state = lock(self.state);
                let changed = std::mem::take(&mut state.changed);
                (
                    state.stopping,
                    changed.then(|| state.settings.clone()),
                    std::mem::take(&mut state.lighting_changed),
                    is_viewed(&state),
                )
            };
            if stopping {
                self.release_keys();
                if let Some(settings) = &self.settings {
                    self.mouse.set_button_map(&settings.map_without_app())?;
                }
                if lock(self.state).lighting.is_some() {
                    // So that the mouse switches its lights off by itself.
                    self.mouse.release_lights()?;
                }
                return self.watch(false);
            }
            if let Some(settings) = changed {
                self.change(settings)?;
            }
            if lighting_changed && !self.lights_are_off() {
                self.show();
            }
            self.keep_time();
            let needs_events = self.settings.as_ref().is_some_and(Settings::needs_events);
            self.watch(needs_events || viewed)?;
            match self.mouse.next_event(EVENT_TIMEOUT)? {
                Some(Event::Buttons(held)) => self.buttons(held)?,
                Some(Event::Idle) => self.rest(),
                Some(Event::Active) => {
                    self.used_at = Some(Instant::now());
                    if self.idle {
                        log::info!("mouse: used again");
                        self.show();
                    }
                }
                Some(Event::Reconnected) => {
                    log::info!("mouse: woke up");
                    self.release_keys();
                    self.watching = false;
                    self.apply()?;
                    self.read_dpi()?;
                    self.read_battery();
                    self.show();
                    self.show_again_at = Some(Instant::now() + AFTER_OPENRGB);
                    lock(self.state).view.connected = has_setup;
                    check = Instant::now() + FIRST_CHECK;
                }
                Some(Event::Battery(battery)) => lock(self.state).battery = Some(battery),
                None => {}
            }
            if !self.mouse.is_on_cable() && Instant::now() > cable_check {
                // The cable alone does not mean that it can be used there.
                if hidpp::sees_cable() && self.mouse.greet().is_err() {
                    return Err("does not answer, looking for it on a cable".into());
                }
                cable_check = Instant::now() + SEARCH_INTERVAL;
            }
            if Instant::now() > check {
                // A sleeping mouse does not answer. It reports when it wakes up.
                let answers = self.check().is_ok();
                lock(self.state).view.connected = answers && has_setup;
                if answers {
                    self.read_battery();
                }
                check = Instant::now()
                    + if answers {
                        NEXT_CHECKS
                    } else {
                        SEARCH_INTERVAL
                    };
            }
        }
    }

    /// Sends the lighting. A mouse that does not answer gets it when it wakes up.
    fn show(&mut self) {
        let Some(lighting) = lock(self.state).lighting else {
            return;
        };
        let zones = self.mouse.zones.iter();
        let commands: Option<Vec<_>> = zones
            .map(|offered| lights::command(offered, lighting))
            .collect();
        let Some(commands) = commands else {
            log::warn!("mouse: a light does not have this effect");
            return;
        };
        let mut result = self.mouse.show(&commands);
        for _ in 1..LIGHT_ATTEMPTS {
            if result.is_ok() {
                break;
            }
            thread::sleep(LIGHT_RETRY);
            result = self.mouse.show(&commands);
        }
        if let Err(error) = &result {
            log::warn!("mouse: lighting: {error}");
        }
        self.idle = result.is_err();
        self.lights_off_at = None;
    }

    /// The mouse leaves it to the PC to switch its lights off.
    fn rest(&mut self) {
        let is_late = self.used_at.is_some_and(|time| time.elapsed() < LATE_IDLE);
        if self.idle || is_late || lock(self.state).lighting.is_none() {
            return;
        }
        log::info!("mouse: not used");
        self.idle = true;
        self.lights_off_at = Some(Instant::now() + self.mouse.lights_off_after);
        if let Err(error) = self.mouse.wait_for_activity() {
            log::warn!("mouse: lighting: {error}");
        }
    }

    fn lights_are_off(&self) -> bool {
        self.idle && self.lights_off_at.is_none()
    }

    fn keep_time(&mut self) {
        let now = Instant::now();
        if self.lights_off_at.is_some_and(|time| time < now) {
            self.lights_off_at = None;
            log::info!("mouse: lights off");
            if let Err(error) = self.mouse.light_power(false) {
                log::warn!("mouse: lighting: {error}");
            }
        }
        if self.show_again_at.is_some_and(|time| time < now) {
            self.show_again_at = None;
            self.show();
        }
    }

    fn change(&mut self, settings: Option<Settings>) -> Result<(), String> {
        if !self.mouse.has_setup() {
            return Ok(());
        }
        self.release_keys();
        let had_settings = std::mem::replace(&mut self.settings, settings).is_some();
        if let Some(settings) = &self.settings {
            self.level = settings.level;
            self.apply()?;
        } else if had_settings {
            self.mouse.set_button_map(&UNCHANGED)?;
            self.level = 0;
        }
        self.read_dpi()
    }

    fn apply(&mut self) -> Result<(), String> {
        let Some(settings) = &self.settings else {
            return Ok(());
        };
        let map = settings.map();
        let dpi = nearest(&self.mouse.ranges, settings.levels[self.level]);
        self.mouse.enter_host_mode()?;
        let sent = self
            .mouse
            .set_button_map(&map)
            .and_then(|()| self.mouse.set_dpi(dpi));
        // The mouse can refuse a setting and still work.
        lock(self.state).view.problem = sent.as_ref().err().cloned();
        if let Err(error) = sent {
            log::warn!("mouse: {error}");
        }
        Ok(())
    }

    /// Something else may have changed the mouse, or it has restarted unseen.
    fn check(&mut self) -> Result<(), String> {
        if lock(self.state).lighting.is_some() && !self.mouse.controls_lights()? {
            log::info!("mouse: lighting was lost, sending it again");
            self.show();
        }
        if let Some(settings) = &self.settings {
            let map = settings.map();
            let dpi = nearest(&self.mouse.ranges, settings.levels[self.level]);
            if !self.mouse.is_in_host_mode()?
                || self.mouse.button_map()? != map
                || self.mouse.dpi()?.value != dpi
            {
                log::info!("mouse: settings were lost, sending them again");
                self.watching = false;
                self.apply()?;
            }
        }
        self.read_dpi()
    }

    /// The mouse works without it, so an error only leaves the old value.
    fn read_battery(&mut self) {
        match self.mouse.battery() {
            Ok(battery) => lock(self.state).battery = battery,
            Err(error) => log::info!("mouse: battery: {error}"),
        }
    }

    fn read_dpi(&mut self) -> Result<(), String> {
        if !self.mouse.has_setup() {
            return self.mouse.greet();
        }
        let dpi = self.mouse.dpi()?.value;
        let mut state = lock(self.state);
        state.view.dpi = dpi;
        state.view.level = self.level;
        Ok(())
    }

    fn watch(&mut self, watch: bool) -> Result<(), String> {
        if self.watching != watch && self.mouse.has_setup() {
            self.mouse.watch_buttons(watch)?;
            self.watching = watch;
            self.held = 0;
        }
        Ok(())
    }

    fn buttons(&mut self, held: u16) -> Result<(), String> {
        let before = std::mem::replace(&mut self.held, held);
        for button in FIRST..BUTTONS {
            let bit = 1 << button;
            if held & bit != 0 {
                lock(self.state).pressed[button - FIRST] = Some(Instant::now());
            }
            if held & bit != 0 && before & bit == 0 {
                self.press(button)?;
            } else if held & bit == 0
                && let Some(shortcut) = self.keys[button].take()
            {
                shortcut.release();
            }
        }
        Ok(())
    }

    fn press(&mut self, button: usize) -> Result<(), String> {
        let Some(settings) = &self.settings else {
            return Ok(());
        };
        let count = settings.levels.len();
        let level = match settings.action(button) {
            Some(Action::Keys { shortcut }) => {
                shortcut.press();
                self.keys[button] = Some(shortcut.clone());
                return Ok(());
            }
            Some(Action::Media { key }) => {
                input::tap(*key);
                return Ok(());
            }
            Some(Action::CycleDpi) => (self.level + 1) % count,
            Some(Action::NextDpi) => (self.level + 1).min(count - 1),
            Some(Action::PreviousDpi) => self.level.saturating_sub(1),
            _ => return Ok(()),
        };
        if level != self.level {
            self.level = level;
            let dpi = nearest(&self.mouse.ranges, settings.levels[level]);
            self.mouse.set_dpi(dpi)?;
            self.read_dpi()?;
        }
        Ok(())
    }

    fn release_keys(&mut self) {
        for shortcut in self.keys.iter_mut().filter_map(Option::take) {
            shortcut.release();
        }
    }
}

/// The closest value that the sensor supports.
fn nearest(ranges: &[(u16, u16, u16)], dpi: u16) -> u16 {
    ranges
        .iter()
        .map(|&(low, high, step)| {
            let inside = dpi.clamp(low, high);
            let steps = (inside - low + step / 2) / step.max(1);
            (low + steps * step).min(high)
        })
        .min_by_key(|value| value.abs_diff(dpi))
        .unwrap_or(dpi)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(buttons: [Action; CHANGEABLE]) -> Settings {
        Settings {
            levels: vec![800, 1600],
            level: 0,
            buttons: buttons.into(),
        }
    }

    #[test]
    fn factory_settings_bring_all_side_buttons_back() {
        let factory = settings([const { Action::Factory }; CHANGEABLE]);
        assert_eq!(factory.map(), [1, 2, 3, 4, 5, 0, 4, 5]);
        assert!(factory.needs_events());
        assert_eq!(factory.map_without_app(), [1, 2, 3, 4, 5, 6, 4, 5]);
    }

    #[test]
    fn only_clicks_are_left_to_the_mouse() {
        let shortcut = Shortcut {
            key: Some("KeyC".into()),
            ..Shortcut::default()
        };
        let mixed = settings([
            Action::Keys { shortcut },
            Action::Click { button: 3 },
            Action::Nothing,
            Action::Factory,
            Action::NextDpi,
        ]);
        mixed.check().unwrap();
        assert_eq!(mixed.map(), [1, 2, 3, 0, 3, 0, 4, 0]);
        assert_eq!(mixed.map_without_app(), [1, 2, 3, 4, 3, 0, 4, 5]);
        let simple = settings([const { Action::Nothing }; CHANGEABLE]);
        assert!(!simple.needs_events());
    }

    #[test]
    fn places_with_a_cap_do_nothing() {
        let mut capped = settings([const { Action::Factory }; CHANGEABLE]);
        capped.buttons[3] = Action::Cap;
        capped.buttons[4] = Action::Cap;
        capped.check().unwrap();
        assert_eq!(capped.map(), [1, 2, 3, 4, 5, 0, 0, 0]);
        assert_eq!(capped.map_without_app(), [1, 2, 3, 4, 5, 6, 0, 0]);
        let json = serde_json::to_string(&capped.buttons[3]).unwrap();
        assert_eq!(json, r#"{"type":"cap"}"#);
    }

    #[test]
    fn refuses_settings_the_mouse_cannot_have() {
        let good = settings([const { Action::Factory }; CHANGEABLE]);
        let change = |change: fn(&mut Settings)| {
            let mut settings = good.clone();
            change(&mut settings);
            settings.check()
        };
        assert!(change(|_| ()).is_ok());
        assert!(change(|s| s.levels.clear()).is_err());
        assert!(change(|s| s.levels = vec![800; 6]).is_err());
        assert!(change(|s| s.level = 2).is_err());
        assert!(change(|s| s.buttons[DPI_BUTTON] = Action::Cap).is_err());
        assert!(change(|s| s.buttons.truncate(2)).is_err());
        assert!(change(|s| s.buttons[0] = Action::Click { button: 6 }).is_err());
    }

    #[test]
    fn rounds_to_values_of_the_sensor() {
        let ranges = [(100, 200, 1), (200, 500, 2), (500, 1000, 5)];
        for (wanted, expected) in [(50, 100), (133, 133), (301, 302), (803, 805), (9000, 1000)] {
            assert_eq!(nearest(&ranges, wanted), expected, "{wanted}");
        }
    }

    /// Changes the DPI for a moment. Prints the buttons pressed meanwhile.
    #[test]
    #[ignore = "needs the mouse"]
    fn real_mouse_takes_settings_and_gives_them_back() {
        let mut mouse = hidpp::Mouse::find().unwrap();
        println!("ranges {:?}", mouse.ranges);
        println!("levels {:?}", mouse.stored_levels());
        let (dpi, map) = (mouse.dpi().unwrap(), mouse.button_map().unwrap());
        println!("before {dpi:?} {map:?}");
        drop(mouse);
        let mut wanted = settings([const { Action::Factory }; CHANGEABLE]);
        wanted.levels = vec![850];
        let service = Mouse::start(Some(wanted.clone()), || {});
        thread::sleep(Duration::from_secs(5));
        println!("{:?}", service.view());
        let mut mouse = hidpp::Mouse::find().unwrap();
        let read = (mouse.dpi().unwrap().value, mouse.button_map().unwrap());
        assert_eq!(read, (850, wanted.map()));
        service.set(None);
        thread::sleep(Duration::from_secs(1));
        service.stop();
        mouse.set_dpi(dpi.value).unwrap();
        mouse.set_button_map(&map).unwrap();
        assert_eq!(
            (mouse.dpi().unwrap(), mouse.button_map().unwrap()),
            (dpi, map)
        );
    }

    #[test]
    #[ignore = "needs the mouse, and changes its color"]
    fn real_mouse_shows_colors() {
        let mut mouse = hidpp::Mouse::find().unwrap();
        println!("{:x?} {:?}", mouse.zones, mouse.lights_off_after);
        for color in [[255, 0, 0], [0, 255, 0], [0, 0, 255]] {
            let lighting = Lighting::Static {
                color: crate::devices::Rgb(color),
                brightness: 100,
            };
            let zones = mouse.zones.iter();
            let commands: Vec<_> = zones
                .map(|offered| lights::command(offered, lighting).unwrap())
                .collect();
            mouse.show(&commands).unwrap();
            assert!(mouse.controls_lights().unwrap());
            thread::sleep(Duration::from_secs(3));
        }
    }
}
