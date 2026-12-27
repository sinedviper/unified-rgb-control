//! Fan curves of the motherboard, set through MSI Center.

pub mod curve;
pub mod helper;
pub mod live;
mod msi;
mod pipe;
mod sensors;

use std::{
    io,
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant, SystemTime},
};

use serde::{Deserialize, Serialize};

use curve::{Curves, HEADERS, Header, curve};
use pipe::Request;

pub use msi::stored_curves;

const CHECK_CLOCK: Duration = Duration::from_secs(5);
/// The clock jumps further than this when the PC has slept.
const SLEPT: Duration = Duration::from_secs(15);
/// MSI Center sets its own curves some seconds after it has started, so ours
/// are sent several times.
const REPEATS: [Duration; 3] = [
    Duration::ZERO,
    Duration::from_secs(25),
    Duration::from_secs(75),
];
/// How long to wait for MSI Center after the start.
const GIVE_UP: Duration = Duration::from_secs(300);
const RETRY: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Choice {
    /// The curves that were set in MSI Center.
    Msi,
    Silent,
    Balanced,
    Performance,
    Own {
        id: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnProfile {
    pub id: u32,
    pub name: String,
    pub curves: Curves,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// `None` leaves the fans to MSI Center.
    pub selected: Option<Choice>,
    pub own: Vec<OwnProfile>,
}

pub const PRESETS: [(Choice, &str); 3] = [
    (Choice::Silent, "Silent"),
    (Choice::Balanced, "Balanced"),
    (Choice::Performance, "Performance"),
];

const SILENT: Curves = with_case_fans(
    [(40, 20), (60, 35), (75, 60), (90, 100)],
    [(50, 50), (65, 60), (80, 85), (90, 100)],
    [(45, 20), (60, 35), (75, 60), (90, 100)],
);
const BALANCED: Curves = with_case_fans(
    [(40, 30), (55, 45), (70, 75), (85, 100)],
    [(45, 60), (60, 70), (75, 85), (85, 100)],
    [(40, 35), (57, 50), (70, 75), (85, 100)],
);
const PERFORMANCE: Curves = with_case_fans(
    [(35, 50), (50, 70), (65, 90), (75, 100)],
    [(35, 80), (50, 90), (65, 100), (75, 100)],
    [(35, 50), (50, 70), (65, 90), (75, 100)],
);

const fn with_case_fans(
    processor: [(u8, u8); 4],
    pump: [(u8, u8); 4],
    case: [(u8, u8); 4],
) -> Curves {
    let case = curve(case);
    [curve(processor), curve(pump), case, case, case]
}

impl Settings {
    pub fn curves(&self, choice: Choice) -> Result<Curves, String> {
        match choice {
            Choice::Msi => stored_curves()
                .ok_or_else(|| "The curves of MSI Center could not be read".to_string()),
            Choice::Silent => Ok(SILENT),
            Choice::Balanced => Ok(BALANCED),
            Choice::Performance => Ok(PERFORMANCE),
            Choice::Own { id } => self
                .own
                .iter()
                .find(|profile| profile.id == id)
                .map(|profile| profile.curves)
                .ok_or_else(|| "This fan profile no longer exists".into()),
        }
    }

    /// Those this app has to keep up.
    pub fn kept_curves(&self) -> Option<Curves> {
        let choice = self.selected.filter(|choice| *choice != Choice::Msi)?;
        self.curves(choice).ok()
    }

    pub fn has(&self, choice: Choice) -> bool {
        match choice {
            Choice::Own { id } => self.own.iter().any(|profile| profile.id == id),
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HelperState {
    /// Another motherboard.
    Unsupported,
    Missing,
    /// Installed, but it does not answer.
    Stopped,
    Outdated,
    Ready,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FanView {
    name: &'static str,
    min_speed: u8,
    is_critical: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProfileView {
    choice: Choice,
    name: String,
    curves: Curves,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FansView {
    helper: HelperState,
    fans: Vec<FanView>,
    profiles: Vec<ProfileView>,
    selected: Option<Choice>,
    /// Why the curves could not be sent in the background.
    problem: Option<String>,
    full_speed_by: u8,
    max_temperature: u8,
}

#[derive(Default)]
struct State {
    /// Sent again after a start and after sleep.
    kept: Option<Curves>,
    problem: Option<String>,
}

#[derive(Clone, Default)]
pub struct Fans {
    state: Arc<Mutex<State>>,
}

impl Fans {
    pub fn start(kept: Option<Curves>) -> Self {
        let fans = Self::default();
        fans.lock().kept = kept;
        if msi::is_supported() {
            let fans = fans.clone();
            thread::spawn(move || fans.keep());
        }
        fans
    }

    /// Held while sending, so that older curves cannot replace newer ones.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn keep(&self) {
        let (mut start, mut done, mut next) = (Instant::now(), 0, Instant::now());
        let mut clock = SystemTime::now();
        loop {
            if done < REPEATS.len() && Instant::now() >= next {
                let sent = self.send_kept();
                if sent || start.elapsed() > GIVE_UP {
                    done += 1;
                    if let Some(repeat) = REPEATS.get(done) {
                        next = Instant::now() + (*repeat - REPEATS[done - 1]);
                    }
                } else {
                    next = Instant::now() + RETRY;
                }
            }
            thread::sleep(CHECK_CLOCK);
            if clock.elapsed().is_ok_and(|time| time > SLEPT) {
                (start, done, next) = (Instant::now(), 0, Instant::now());
            }
            clock = SystemTime::now();
        }
    }

    /// Returns false if it should be tried again.
    fn send_kept(&self) -> bool {
        let mut state = self.lock();
        let Some(curves) = state.kept else {
            return true;
        };
        if !helper::is_installed() {
            return true; // The page tells the user.
        }
        let result = send(curves);
        match &result {
            Ok(()) => log::info!("fans: curves were sent"),
            Err(problem) => log::warn!("fans: {problem}"),
        }
        state.problem = result.err();
        state.problem.is_none()
    }

    /// Sends curves now, and keeps them if they are not those of MSI Center.
    pub fn apply(&self, curves: Curves, keep: bool) -> Result<(), String> {
        let mut state = self.lock();
        send(curves)?;
        state.kept = keep.then_some(curves);
        state.problem = None;
        Ok(())
    }

    /// Leaves the fans to MSI Center from now on.
    pub fn forget(&self) {
        *self.lock() = State::default();
    }

    pub fn view(&self, settings: &Settings) -> FansView {
        let mut profiles: Vec<_> = stored_curves()
            .map(|curves| (Choice::Msi, "MSI Center".to_owned(), curves))
            .into_iter()
            .collect();
        profiles.extend(PRESETS.iter().filter_map(|(choice, name)| {
            Some((*choice, (*name).to_owned(), settings.curves(*choice).ok()?))
        }));
        profiles.extend(settings.own.iter().map(|profile| {
            let choice = Choice::Own { id: profile.id };
            (choice, profile.name.clone(), profile.curves)
        }));
        FansView {
            helper: state_of_helper(),
            fans: HEADERS.iter().map(FanView::from).collect(),
            profiles: profiles
                .into_iter()
                .map(|(choice, name, curves)| ProfileView {
                    choice,
                    name,
                    curves,
                })
                .collect(),
            selected: settings.selected,
            problem: self.lock().problem.clone(),
            full_speed_by: curve::FULL_SPEED_BY,
            max_temperature: curve::MAX_TEMPERATURE,
        }
    }
}

impl From<&Header> for FanView {
    fn from(header: &Header) -> Self {
        Self {
            name: header.name,
            min_speed: header.min_speed,
            is_critical: header.is_critical,
        }
    }
}

fn state_of_helper() -> HelperState {
    if !msi::is_supported() {
        return HelperState::Unsupported;
    }
    match pipe::ask(pipe::NAME, Request::Status) {
        Ok(answer) if answer.version == pipe::VERSION => HelperState::Ready,
        Ok(_) => HelperState::Outdated,
        Err(_) if helper::is_installed() => HelperState::Stopped,
        Err(_) => HelperState::Missing,
    }
}

fn send(curves: Curves) -> Result<(), String> {
    curve::check(&curves)?;
    let answer = pipe::ask(pipe::NAME, Request::Set { curves }).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            "Fan control is not set up. Open the Fans page to allow it.".into()
        } else {
            format!("The fan helper did not answer: {error}")
        }
    })?;
    answer.error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_are_safe_and_get_louder() {
        let settings = Settings::default();
        let presets = PRESETS.map(|(choice, _)| settings.curves(choice).unwrap());
        for curves in &presets {
            assert_eq!(curve::check(curves), Ok(()));
        }
        let speed = |curve: &curve::Curve, temperature: u8| -> f32 {
            let after = curve.iter().position(|p| p.temperature > temperature);
            match after {
                None => curve[3].speed.into(),
                Some(0) => curve[0].speed.into(),
                Some(i) => {
                    let (a, b) = (curve[i - 1], curve[i]);
                    let part = f32::from(temperature - a.temperature)
                        / f32::from(b.temperature - a.temperature);
                    f32::from(a.speed) + part * (f32::from(b.speed) - f32::from(a.speed))
                }
            }
        };
        for fan in 0..HEADERS.len() {
            for temperature in 0..=100 {
                let speeds = presets.map(|curves| speed(&curves[fan], temperature));
                assert!(speeds.is_sorted(), "{fan} at {temperature}: {speeds:?}");
            }
        }
    }

    #[test]
    fn keeps_only_curves_of_this_app() {
        let mut settings = Settings {
            selected: Some(Choice::Msi),
            own: vec![],
        };
        assert_eq!(settings.kept_curves(), None);
        settings.selected = Some(Choice::Silent);
        assert_eq!(settings.kept_curves(), Some(SILENT));
        settings.selected = Some(Choice::Own { id: 1 });
        assert_eq!(settings.kept_curves(), None);
    }
}
