//! The part of Gigabyte Control Center that controls the fans.
//!
//! Its service `EasyTuneEngineService` answers .NET programs of administrators,
//! so `gigabyte.ps1` stands in between, with the installed libraries of
//! Gigabyte. The curves are kept by the chip of the board, and the ones that
//! were there before ours are stored next to the helper. None of this is
//! documented, so anything unexpected is refused. See "Fans" in
//! DEVELOPMENT_PLAN.md.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        Mutex, MutexGuard,
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use windows::{
    Win32::UI::Shell::{FOLDERID_ProgramFilesX86, FOLDERID_System},
    core::GUID,
};

use super::{
    board::{GIGABYTE_B550M, Header},
    curve::{Curve, MAX_TEMPERATURE},
    helper::{folder, known_folder},
    sensors::Sensors,
};

pub const SCRIPT: &str = include_str!("gigabyte.ps1");
pub const SCRIPT_FILE: &str = "gigabyte.ps1";
/// The curves of Gigabyte, to go back to them.
const STORED_FILE: &str = "gigabyte-curves.json";
const LIBRARIES: &str = r"GIGABYTE\EasyTuneEngineService";
const LIBRARY: &str = "Gigabyte.EnvironmentControl.Common.dll";
const PORT: &str = "GigabyteEngine";
/// What the service calls the fans of the board, in the order of its headers.
const TITLES: [&str; 3] = ["CPU", "System 1", "System 2"];
const PROCESSOR: &str = "CPU";

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const ANSWER_TIMEOUT: Duration = Duration::from_secs(20);
/// How long nobody has to ask before the script ends.
const UNUSED: Duration = Duration::from_secs(15);
const CHECK: Duration = Duration::from_secs(5);

/// The chip takes as many, and Gigabyte always sets all of them.
const POINTS: usize = 8;
const FULL_SPEED: u8 = 255;
/// The modes this app can go back to.
const MODES: [&str; 2] = ["SmartFanMode", "StairStepMode"];

/// How the service describes a fan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct State {
    mode: String,
    delta: i32,
    speed: i32,
    /// The number of the temperature the fan follows.
    source: usize,
    /// Degrees Celsius, and the speed from 0 to 255.
    points: Vec<(u8, u8)>,
}

/// What was set before this app, and what this app has set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Stored {
    original: Vec<State>,
    ours: Vec<State>,
}

pub fn is_installed() -> bool {
    libraries().is_ok_and(|folder| folder.join(LIBRARY).is_file())
}

fn libraries() -> Result<PathBuf, String> {
    Ok(system_folder(&FOLDERID_ProgramFilesX86)?.join(LIBRARIES))
}

fn system_folder(id: &GUID) -> Result<PathBuf, String> {
    known_folder(id).map_err(|e| e.to_string())
}

/// The running script.
struct Client {
    process: Child,
    input: ChildStdin,
    answers: Receiver<String>,
    /// The number of the temperature of the processor.
    processor: usize,
    used: Instant,
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

#[derive(Deserialize)]
struct Info {
    fans: Vec<String>,
    temperatures: Vec<String>,
}

#[derive(Deserialize)]
struct Measured {
    temperatures: Vec<f32>,
    speeds: Vec<f32>,
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    value: Value,
    error: Option<String>,
}

impl Client {
    fn start(script: &Path, libraries: &Path, port: &str) -> Result<Self, String> {
        let failed = |error| format!("Gigabyte Control Center could not be reached: {error}");
        let shell = system_folder(&FOLDERID_System)?.join(r"WindowsPowerShell\v1.0\powershell.exe");
        let mut process = Command::new(shell)
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy"])
            .args(["Bypass", "-File"])
            .arg(script)
            .arg("-Folder")
            .arg(libraries)
            .args(["-Port", port])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(failed)?;
        let (input, output) = (process.stdin.take(), process.stdout.take());
        let (Some(input), Some(output)) = (input, output) else {
            return Err("Gigabyte Control Center did not answer".into());
        };
        let (sender, answers) = mpsc::channel();
        // Reading from a pipe has no timeout of its own.
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let mut client = Self {
            process,
            input,
            answers,
            processor: 0,
            used: Instant::now(),
        };
        let info: Info = client.ask(json!({"type": "info"}))?;
        if info.fans != TITLES {
            return Err("Gigabyte Control Center lists other fans than expected".into());
        }
        client.processor = info
            .temperatures
            .iter()
            .position(|title| title == PROCESSOR)
            .ok_or("Gigabyte Control Center does not know the temperature of the processor")?;
        Ok(client)
    }

    fn ask<T: DeserializeOwned>(&mut self, request: Value) -> Result<T, String> {
        let failed =
            |error: String| format!("Gigabyte Control Center could not be reached: {error}");
        self.used = Instant::now();
        writeln!(self.input, "{request}").map_err(|e| failed(e.to_string()))?;
        let answer = self
            .answers
            .recv_timeout(ANSWER_TIMEOUT)
            .map_err(|_| "Gigabyte Control Center did not answer")?;
        let answer: Answer = serde_json::from_str(&answer).map_err(|e| failed(e.to_string()))?;
        match answer.error {
            Some(error) => Err(failed(error.trim().into())),
            None => serde_json::from_value(answer.value).map_err(|e| failed(e.to_string())),
        }
    }

    fn sensors(&mut self) -> Result<Sensors, String> {
        let measured: Measured = self.ask(json!({"type": "sensors"}))?;
        let temperature = measured
            .temperatures
            .get(self.processor)
            .filter(|value| (1.0..=150.0).contains(*value));
        Ok(Sensors {
            cpu_temperature: temperature.map(|value| value.round() as u8),
            speeds: (0..TITLES.len())
                .map(|fan| measured.speeds.get(fan).map_or(0, |v| v.round() as u16))
                .collect(),
        })
    }

    fn states(&mut self) -> Result<Vec<State>, String> {
        (0..TITLES.len())
            .map(|fan| self.ask(json!({"type": "get", "fan": fan})))
            .collect()
    }

    fn write(&mut self, fan: usize, state: &State) -> Result<(), String> {
        self.ask::<Value>(json!({"type": "set", "fan": fan, "state": state}))
            .map(|_| ())
    }

    fn set(&mut self, curves: &[Curve], file: &Path) -> Result<(), String> {
        let current = self.states()?;
        // Without them there would be no way back.
        if !current.iter().all(can_go_back) {
            return Err("Gigabyte Control Center uses an unknown fan curve".into());
        }
        let ours: Vec<_> = current
            .iter()
            .zip(curves)
            .map(|(current, curve)| State {
                mode: MODES[0].into(),
                delta: current.delta,
                speed: 0,
                source: self.processor,
                points: points(curve),
            })
            .collect();
        let mut stored = Stored {
            original: originals(&current, load(file)),
            ours,
        };
        save(file, &stored)?;
        let mut result = Ok(());
        for (fan, (current, ours)) in current.iter().zip(&stored.ours).enumerate() {
            if result.is_ok() && current != ours {
                result = self.write(fan, ours);
            }
        }
        let result = result.and_then(|()| self.states()).and_then(|written| {
            if written
                .iter()
                .zip(&stored.ours)
                .all(|(a, b)| is_close(a, b))
            {
                Ok(written)
            } else {
                Err("Gigabyte Control Center did not take the fan curves".into())
            }
        });
        match result {
            Ok(written) => {
                stored.ours = written;
                save(file, &stored)
            }
            Err(error) => {
                // As it was before, as far as that works.
                for (fan, state) in current.iter().enumerate() {
                    let _ = self.write(fan, state);
                }
                Err(error)
            }
        }
    }

    /// Fans that were changed in Gigabyte Control Center since are left alone.
    fn restore(&mut self, file: &Path) -> Result<(), String> {
        let Some(stored) = load(file) else {
            return Ok(());
        };
        let current = self.states()?;
        for (fan, state) in current.iter().enumerate() {
            if *state == stored.ours[fan] && *state != stored.original[fan] {
                self.write(fan, &stored.original[fan])?;
            }
        }
        let _ = fs::remove_file(file);
        Ok(())
    }
}

/// Curves this app has set are not those of Gigabyte.
fn originals(current: &[State], stored: Option<Stored>) -> Vec<State> {
    let Some(stored) = stored else {
        return current.to_vec();
    };
    current
        .iter()
        .enumerate()
        .map(|(fan, state)| {
            if *state == stored.ours[fan] {
                stored.original[fan].clone()
            } else {
                state.clone()
            }
        })
        .collect()
}

/// The service writes nonsense to the chip unless the last point is full speed.
fn can_go_back(state: &State) -> bool {
    MODES.contains(&&*state.mode)
        && (3..=POINTS + 1).contains(&state.points.len())
        && state.points.last().is_some_and(|p| p.1 == FULL_SPEED)
}

/// The chip may round.
fn is_close(a: &State, b: &State) -> bool {
    a.mode == b.mode
        && a.source == b.source
        && a.points.len() == b.points.len()
        && a.points
            .iter()
            .zip(&b.points)
            .all(|(a, b)| a.0.abs_diff(b.0) <= 1 && a.1.abs_diff(b.1) <= 2)
}

/// The same curve as the service wants it: it starts flat, ends at full speed,
/// and has eight points.
fn points(curve: &Curve) -> Vec<(u8, u8)> {
    let speed = |percent: u8| (f32::from(percent) * 2.55).round() as u8;
    let mut points = vec![(0, speed(curve[0].speed))];
    for point in curve {
        let temperature = point.temperature.max(1);
        if points.last().is_some_and(|last| temperature > last.0) {
            points.push((temperature, speed(point.speed)));
        }
    }
    match points.last_mut() {
        Some(last) if last.0 == MAX_TEMPERATURE => last.1 = FULL_SPEED,
        Some(last) if last.1 < FULL_SPEED => points.push((MAX_TEMPERATURE, FULL_SPEED)),
        _ => {}
    }
    while points.len() < POINTS {
        // The widest gap, but not in the flat start.
        let widest = (2..points.len()).max_by_key(|i| points[*i].0 - points[i - 1].0);
        let Some(i) = widest.filter(|i| points[*i].0 - points[i - 1].0 > 1) else {
            break;
        };
        let ((t1, s1), (t2, s2)) = (points[i - 1], points[i]);
        let temperature = t1 + (t2 - t1) / 2;
        let part = f32::from(temperature - t1) / f32::from(t2 - t1);
        let speed = (f32::from(s1) + part * f32::from(s2 - s1)).round() as u8;
        points.insert(i, (temperature, speed));
    }
    points
}

fn load(file: &Path) -> Option<Stored> {
    let stored: Stored = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    let is_valid = stored.ours.len() == TITLES.len()
        && stored.original.len() == TITLES.len()
        && stored.original.iter().all(can_go_back);
    is_valid.then_some(stored)
}

fn save(file: &Path, stored: &Stored) -> Result<(), String> {
    serde_json::to_vec(stored)
        .map_err(|e| e.to_string())
        .and_then(|json| fs::write(file, json).map_err(|e| e.to_string()))
        .map_err(|e| format!("The fan curves of Gigabyte could not be stored: {e}"))
}

static CLIENT: Mutex<Option<Client>> = Mutex::new(None);

fn client() -> MutexGuard<'static, Option<Client>> {
    CLIENT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Starts the script if necessary, and again after an error.
fn run<T>(action: impl FnOnce(&mut Client) -> Result<T, String>) -> Result<T, String> {
    let mut client = client();
    let mut current = match client.take() {
        Some(current) => current,
        None => {
            let script = folder().map_err(|e| e.to_string())?.join(SCRIPT_FILE);
            Client::start(&script, &libraries()?, PORT)?
        }
    };
    let result = action(&mut current)?;
    *client = Some(current);
    Ok(result)
}

fn stored_file() -> Result<PathBuf, String> {
    Ok(folder().map_err(|e| e.to_string())?.join(STORED_FILE))
}

/// Needs administrator rights, as all of these. The caller has checked the curves.
pub fn set(curves: &[Curve]) -> Result<(), String> {
    let file = stored_file()?;
    run(|client| client.set(curves, &file))
}

/// Back to the curves of Gigabyte.
pub fn restore() -> Result<(), String> {
    let file = stored_file()?;
    run(|client| client.restore(&file))
}

pub fn sensors() -> Result<Sensors, String> {
    run(Client::sensors)
}

/// Ends the script when nobody needs it anymore.
pub fn watch() {
    loop {
        thread::sleep(CHECK);
        let mut client = client();
        if client.as_ref().is_some_and(|c| c.used.elapsed() > UNUSED) {
            *client = None;
        }
    }
}

pub fn stop() {
    *client() = None;
}

// The titles are checked against the headers by number.
const _: () = {
    let headers: &[Header] = GIGABYTE_B550M.headers;
    assert!(headers.len() == TITLES.len());
};

#[cfg(test)]
mod tests {
    use std::env;

    use super::{super::curve::curve, *};

    fn state(source: usize, points: &[(u8, u8)]) -> State {
        State {
            mode: MODES[0].into(),
            delta: 1,
            speed: 0,
            source,
            points: points.to_vec(),
        }
    }

    #[test]
    fn curves_become_eight_points_up_to_full_speed() {
        let check = |points: &[(u8, u8)]| {
            assert_eq!(points.len(), POINTS, "{points:?}");
            assert!(
                points
                    .windows(2)
                    .all(|p| p[0].0 < p[1].0 && p[0].1 <= p[1].1)
            );
            assert_eq!((points[0].0, points[0].1), (0, points[1].1));
            assert_eq!(points[POINTS - 1].1, FULL_SPEED);
        };
        let full = points(&curve([(40, 30), (55, 45), (70, 75), (85, 100)]));
        check(&full);
        assert!(
            [(40, 77), (55, 115), (70, 191), (85, 255)]
                .iter()
                .all(|p| full.contains(p))
        );
        // A fixed speed only rises above the last point.
        let fixed = points(&curve([(40, 50), (60, 50), (80, 50), (90, 50)]));
        check(&fixed);
        assert!(fixed.iter().all(|p| p.0 > 90 || p.1 == 128));
        check(&points(&curve([(0, 25), (1, 30), (2, 40), (100, 80)])));
    }

    #[test]
    fn keeps_the_curves_of_gigabyte() {
        let theirs = state(0, &[(0, 61), (20, 61), (60, 255)]);
        let ours = state(2, &[(0, 77), (40, 77), (85, 255)]);
        let changed = state(1, &[(0, 90), (30, 90), (70, 255)]);
        let current = [ours.clone(), changed.clone()];
        let stored = Stored {
            original: vec![theirs.clone(), theirs.clone()],
            ours: vec![ours.clone(), ours],
        };
        assert_eq!(originals(&current, None), current);
        assert_eq!(originals(&current, Some(stored)), [theirs, changed]);
    }

    fn real(port: &str, libraries: &Path) -> (Client, PathBuf) {
        let folder = env::temp_dir().join(format!("unified-rgb-fans-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let script = folder.join(SCRIPT_FILE);
        fs::write(&script, SCRIPT).unwrap();
        let client = Client::start(&script, libraries, port).unwrap();
        (client, folder.join(STORED_FILE))
    }

    /// The port is that of a stand-in for the service.
    #[test]
    #[ignore = "needs GIGABYTE_PORT and GIGABYTE_LIBRARIES"]
    fn sets_and_restores_curves() {
        let libraries = env::var("GIGABYTE_LIBRARIES").unwrap();
        let port = env::var("GIGABYTE_PORT").unwrap();
        assert_ne!(port, PORT);
        let (mut client, file) = real(&port, Path::new(&libraries));
        println!("{:?}", client.sensors().unwrap());
        let before = client.states().unwrap();
        let first = vec![curve([(40, 30), (55, 45), (70, 75), (85, 100)]); 3];
        let second = vec![curve([(40, 50), (60, 50), (80, 50), (90, 100)]); 3];
        client.set(&first, &file).unwrap();
        client.set(&first, &file).unwrap();
        client.set(&second, &file).unwrap();
        let after = client.states().unwrap();
        println!("{after:?}");
        assert!(after.iter().all(|s| s.source == client.processor));
        client.restore(&file).unwrap();
        assert_eq!(client.states().unwrap(), before);
        assert!(!file.exists());
    }

    #[test]
    #[ignore = "needs a Gigabyte board and administrator rights"]
    fn real_sensors_answer() {
        let (mut client, _) = real(PORT, &libraries().unwrap());
        for _ in 0..3 {
            println!("{:?}", client.sensors().unwrap());
            thread::sleep(Duration::from_secs(1));
        }
        println!("{:#?}", client.states().unwrap());
    }

    /// Only the first case fan, for ten seconds.
    #[test]
    #[ignore = "speeds up a real fan, needs a Gigabyte board and administrator rights"]
    fn real_case_fan_speeds_up_and_back() {
        let (mut client, _) = real(PORT, &libraries().unwrap());
        let before = client.states().unwrap();
        println!("before {:?} {:?}", client.sensors().unwrap(), before[1]);
        assert!(can_go_back(&before[1]));
        let fast = State {
            source: client.processor,
            points: points(&curve([(20, 80), (40, 90), (60, 95), (80, 100)])),
            ..before[1].clone()
        };
        let written = client.write(1, &fast).and_then(|()| client.states());
        for _ in 0..10 {
            thread::sleep(Duration::from_secs(1));
            println!("{:?}", client.sensors());
        }
        client.write(1, &before[1]).unwrap();
        let after = client.states().unwrap();
        println!("written {:?}", written.as_ref().map(|states| &states[1]));
        println!("after {:?}", after[1]);
        for _ in 0..5 {
            thread::sleep(Duration::from_secs(1));
            println!("{:?}", client.sensors());
        }
        assert_eq!(after, before);
        assert!(is_close(&written.unwrap()[1], &fast));
    }
}
