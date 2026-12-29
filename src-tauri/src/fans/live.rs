//! The sensors of the motherboard for the app, asked for in the background so that
//! nothing has to wait for them.

use std::{
    sync::{Mutex, MutexGuard, Once},
    thread,
    time::{Duration, Instant},
};

use super::{
    board::board,
    helper,
    pipe::{self, Request},
    sensors::Sensors,
};

const INTERVAL: Duration = Duration::from_secs(1);
const RETRY: Duration = Duration::from_secs(10);
/// How long after the last call of `want` the values are still asked for.
const WANTED: Duration = Duration::from_secs(10);
const MAX_AGE: Duration = Duration::from_secs(10);

struct Live {
    wanted: Option<Instant>,
    latest: Option<(Instant, Sensors)>,
}

static LIVE: Mutex<Live> = Mutex::new(Live {
    wanted: None,
    latest: None,
});

fn live() -> MutexGuard<'static, Live> {
    LIVE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Has to be called again and again while the values are shown.
pub fn want() {
    static STARTED: Once = Once::new();
    live().wanted = Some(Instant::now());
    STARTED.call_once(|| {
        if board().is_some() {
            thread::spawn(poll);
        }
    });
}

/// `None` if they are not known, or nobody wants them.
pub fn sensors() -> Option<Sensors> {
    let live = live();
    let (time, sensors) = live.latest.as_ref()?;
    (time.elapsed() < MAX_AGE).then(|| sensors.clone())
}

fn poll() {
    let mut problem = None;
    loop {
        thread::sleep(INTERVAL);
        let is_wanted = live().wanted.is_some_and(|time| time.elapsed() < WANTED);
        if !is_wanted || !helper::is_installed() {
            continue;
        }
        let result = pipe::ask(pipe::NAME, Request::Sensors)
            .map_err(|error| error.to_string())
            .and_then(|answer| answer.error.map_or(Ok(answer.sensors), Err));
        match result {
            Ok(sensors) => {
                problem = None;
                if let Some(sensors) = sensors {
                    live().latest = Some((Instant::now(), sensors));
                }
            }
            // Values that are just being written can be cut off, so it is tried
            // again at once. An older helper never answers this.
            Err(error) => {
                if problem.is_some() {
                    thread::sleep(RETRY);
                } else {
                    log::warn!("fans: no sensors: {error}");
                }
                problem = Some(error);
            }
        }
    }
}
