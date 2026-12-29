//! Fan curves of the motherboard, set through the program of its maker.

pub mod board;
pub mod curve;
mod gigabyte;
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

use board::{Board, FanSensor, Header, Maker, board};
use curve::{Curve, Curves, Point, curve};
use pipe::Request;

const CHECK_CLOCK: Duration = Duration::from_secs(5);
/// The clock jumps further than this when the PC has slept.
const SLEPT: Duration = Duration::from_secs(15);
/// The program of the maker sets its own curves some seconds after it has started, so ours
/// are sent several times.
const REPEATS: [Duration; 3] = [
    Duration::ZERO,
    Duration::from_secs(25),
    Duration::from_secs(75),
];
/// How long to wait for that program after the start.
const GIVE_UP: Duration = Duration::from_secs(300);
const RETRY: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Choice {
    /// The curves that were set in the program of the maker.
    #[serde(rename = "msi")]
    Maker,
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
    /// `None` leaves the fans to the program of the maker.
    pub selected: Option<Choice>,
    pub own: Vec<OwnProfile>,
}

pub const PRESETS: [(Choice, &str); 3] = [
    (Choice::Silent, "Silent"),
    (Choice::Balanced, "Balanced"),
    (Choice::Performance, "Performance"),
];

/// For the processor, a pump and the case.
type Preset = [Curve; 3];

const SILENT: Preset = [
    curve([(40, 20), (60, 35), (75, 60), (90, 100)]),
    curve([(50, 50), (65, 60), (80, 85), (90, 100)]),
    curve([(45, 20), (60, 35), (75, 60), (90, 100)]),
];
const BALANCED: Preset = [
    curve([(40, 30), (55, 45), (70, 75), (85, 100)]),
    curve([(45, 60), (60, 70), (75, 85), (85, 100)]),
    curve([(40, 35), (57, 50), (70, 75), (85, 100)]),
];
const PERFORMANCE: Preset = [
    curve([(35, 50), (50, 70), (65, 90), (75, 100)]),
    curve([(35, 80), (50, 90), (65, 100), (75, 100)]),
    curve([(35, 50), (50, 70), (65, 90), (75, 100)]),
];

fn for_board(board: &Board, [processor, pump, case]: Preset) -> Curves {
    let curve = |header: &Header| {
        let curve = if header.is_pump() {
            pump
        } else if header.is_critical() {
            processor
        } else {
            case
        };
        curve.map(|point| Point {
            speed: point.speed.max(header.min_speed),
            ..point
        })
    };
    board.headers.iter().map(curve).collect()
}

impl Settings {
    fn curves(&self, board: &Board, choice: Choice) -> Result<Curves, String> {
        match choice {
            Choice::Maker => msi::stored_curves()
                .ok_or_else(|| "The curves of MSI Center could not be read".to_string()),
            Choice::Silent => Ok(for_board(board, SILENT)),
            Choice::Balanced => Ok(for_board(board, BALANCED)),
            Choice::Performance => Ok(for_board(board, PERFORMANCE)),
            Choice::Own { id } => {
                let profile = self.own.iter().find(|profile| profile.id == id);
                let curves = &profile.ok_or("This fan profile no longer exists")?.curves;
                curve::check(board.headers, curves)?;
                Ok(curves.clone())
            }
        }
    }

    /// Those this app has to keep up.
    pub fn kept_curves(&self) -> Option<Curves> {
        self.kept_curves_of(board()?)
    }

    fn kept_curves_of(&self, board: &Board) -> Option<Curves> {
        let choice = self.selected.filter(|choice| *choice != Choice::Maker)?;
        self.curves(board, choice).ok()
    }

    fn profiles(&self, board: &Board) -> Vec<ProfileView> {
        let mut names = vec![(Choice::Maker, board.program)];
        names.extend(PRESETS);
        let own = self.own.iter();
        names.extend(own.map(|p| (Choice::Own { id: p.id }, &*p.name)));
        names
            .into_iter()
            .filter_map(|(choice, name)| {
                let is_hidden = choice == Choice::Maker && board.maker == Maker::Gigabyte;
                let curves = if is_hidden {
                    None
                } else {
                    // Those for another motherboard are left out.
                    Some(self.curves(board, choice).ok()?)
                };
                Some(ProfileView {
                    choice,
                    name: name.to_owned(),
                    curves,
                })
            })
            .collect()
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
    sensor: FanSensor,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProfileView {
    choice: Choice,
    name: String,
    /// `None` if they cannot be shown.
    curves: Option<Curves>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FansView {
    helper: HelperState,
    /// Of the maker of the motherboard.
    program: &'static str,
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
        if board().is_some() {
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
        let Some(curves) = state.kept.clone() else {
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

    /// Sends curves now, and keeps them if they are not those of the maker.
    pub fn apply(&self, settings: &Settings, choice: Choice) -> Result<(), String> {
        let board = supported()?;
        let mut state = self.lock();
        if choice == Choice::Maker && board.maker == Maker::Gigabyte {
            ask(Request::Restore)?;
            state.kept = None;
        } else {
            let curves = settings.curves(board, choice)?;
            send(curves.clone())?;
            state.kept = (choice != Choice::Maker).then_some(curves);
        }
        state.problem = None;
        Ok(())
    }

    /// Leaves the fans to the program of the maker from now on.
    pub fn forget(&self) {
        *self.lock() = State::default();
    }

    pub fn view(&self, settings: &Settings) -> FansView {
        let board = board();
        FansView {
            helper: state_of_helper(),
            program: board.map_or("", |board| board.program),
            fans: board.map_or(vec![], |b| b.headers.iter().map(FanView::from).collect()),
            profiles: board.map_or(vec![], |board| settings.profiles(board)),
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
            is_critical: header.is_critical(),
            sensor: header.sensor,
        }
    }
}

fn state_of_helper() -> HelperState {
    if board().is_none() {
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
    check(&curves)?;
    ask(Request::Set { curves })
}

fn supported() -> Result<&'static Board, String> {
    board().ok_or_else(|| "The fans of this motherboard are not supported".into())
}

/// Whether these are safe on this PC.
pub fn check(curves: &[Curve]) -> Result<(), String> {
    curve::check(supported()?.headers, curves)
}

fn ask(request: Request) -> Result<(), String> {
    let answer = pipe::ask(pipe::NAME, request).map_err(|error| {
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
    use super::{
        board::{GIGABYTE_B550M, MSI_B850M},
        *,
    };

    fn speed(curve: &Curve, temperature: u8) -> f32 {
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
    }

    #[test]
    fn presets_are_safe_and_get_louder() {
        for board in [&MSI_B850M, &GIGABYTE_B550M] {
            let presets =
                PRESETS.map(|(choice, _)| Settings::default().curves(board, choice).unwrap());
            for curves in &presets {
                assert_eq!(curve::check(board.headers, curves), Ok(()));
            }
            for fan in 0..board.headers.len() {
                for temperature in 0..=100 {
                    let speeds = presets.each_ref().map(|c| speed(&c[fan], temperature));
                    assert!(speeds.is_sorted(), "{fan} at {temperature}: {speeds:?}");
                }
            }
        }
    }

    #[test]
    fn keeps_only_curves_of_this_app() {
        let mut settings = Settings {
            selected: Some(Choice::Maker),
            own: vec![],
        };
        assert_eq!(settings.kept_curves_of(&MSI_B850M), None);
        settings.selected = Some(Choice::Silent);
        let silent = for_board(&MSI_B850M, SILENT);
        assert_eq!(settings.kept_curves_of(&MSI_B850M), Some(silent));
        settings.selected = Some(Choice::Own { id: 1 });
        assert_eq!(settings.kept_curves_of(&MSI_B850M), None);
    }

    #[test]
    fn leaves_out_profiles_of_another_motherboard() {
        let settings = Settings {
            selected: None,
            own: vec![OwnProfile {
                id: 1,
                name: "Mine".into(),
                curves: for_board(&MSI_B850M, BALANCED),
            }],
        };
        let names = |board| -> Vec<String> {
            let profiles = settings.profiles(board).into_iter();
            profiles
                .map(|p| p.name)
                .filter(|n| n != "MSI Center")
                .collect()
        };
        assert_eq!(
            names(&MSI_B850M),
            ["Silent", "Balanced", "Performance", "Mine"]
        );
        assert_eq!(
            names(&GIGABYTE_B550M),
            [
                "Gigabyte Control Center",
                "Silent",
                "Balanced",
                "Performance"
            ]
        );
    }

    #[test]
    fn choices_are_stored_as_before() {
        let json = serde_json::to_string(&Choice::Maker).unwrap();
        assert_eq!(json, r#"{"type":"msi"}"#);
    }
}
