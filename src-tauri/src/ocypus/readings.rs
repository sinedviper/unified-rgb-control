//! System readings for the layers, read on a thread of their own. A disk or a
//! driver that answers late must not hold up the pictures: the display goes back
//! to its own content when none arrive.

use std::{
    sync::{Mutex, MutexGuard, Once},
    thread,
    time::{Duration, Instant},
};

use crate::system::{self, Readings};

const INTERVAL: Duration = Duration::from_secs(1);
/// How long after the last call of `latest` they are still read.
const WANTED: Duration = Duration::from_secs(5);

struct Latest {
    wanted: Option<Instant>,
    readings: Readings,
}

static LATEST: Mutex<Option<Latest>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<Latest>> {
    LATEST.lock().unwrap_or_else(|e| e.into_inner())
}

/// Never waits. Empty at first.
pub fn latest() -> Readings {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        thread::spawn(poll);
    });
    let mut latest = lock();
    let latest = latest.get_or_insert(Latest {
        wanted: None,
        readings: Readings::default(),
    });
    latest.wanted = Some(Instant::now());
    latest.readings
}

fn poll() {
    loop {
        let is_wanted = lock()
            .as_ref()
            .and_then(|latest| latest.wanted)
            .is_some_and(|time| time.elapsed() < WANTED);
        if is_wanted {
            let start = Instant::now();
            let readings = system::readings();
            if start.elapsed() > INTERVAL {
                log::info!("display: readings took {:?}", start.elapsed());
            }
            if let Some(latest) = &mut *lock() {
                latest.readings = readings;
            }
        }
        thread::sleep(INTERVAL);
    }
}
