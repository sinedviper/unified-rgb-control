//! Looks for new versions among the releases on GitHub and installs them.
//!
//! The updater only accepts installers that carry the signature of this project.

use std::{
    fs,
    path::Path,
    sync::{Mutex, MutexGuard},
    thread,
    time::Duration,
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{background, panel};

const CHANGED: &str = "update-changed";
const TIMEOUT: Duration = Duration::from_secs(20);
const INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
/// After Windows starts, it can take a while until the network is ready.
const RETRY_INTERVAL: Duration = Duration::from_secs(60);
const QUICK_RETRIES: u32 = 10;
/// Which version ran last, to notice an update.
const VERSION_FILE: &str = "version.txt";

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Status {
    /// Not looked yet, or without success.
    #[default]
    Unknown,
    Checking,
    Newest,
    Available,
    Downloading {
        percent: Option<u8>,
    },
    Installing,
    Failed {
        message: String,
    },
}

#[derive(Default)]
struct State {
    update: Option<Update>,
    status: Status,
    /// The user does not want this version before the next start.
    postponed: bool,
    /// The version before the update that was just installed.
    updated_from: Option<String>,
}

#[derive(Default)]
pub struct Updates(Mutex<State>);

/// What the pages show.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateView {
    status: Status,
    version: Option<String>,
    /// What is new, as written in the release.
    notes: Option<String>,
    postponed: bool,
    updated_from: Option<String>,
}

impl Updates {
    /// Remembers this version and notices whether it is newer than the last one.
    pub fn new(folder: &Path, version: &str) -> Self {
        let updated_from = remember_version(folder, version);
        Self(Mutex::new(State {
            updated_from,
            ..State::default()
        }))
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn was_updated(&self) -> bool {
        self.lock().updated_from.is_some()
    }

    pub fn view(&self) -> UpdateView {
        let state = self.lock();
        UpdateView {
            status: state.status.clone(),
            version: state.update.as_ref().map(|u| u.version.clone()),
            notes: state.update.as_ref().and_then(|u| u.body.clone()),
            postponed: state.postponed,
            updated_from: state.updated_from.clone(),
        }
    }
}

fn remember_version(folder: &Path, current: &str) -> Option<String> {
    let file = folder.join(VERSION_FILE);
    let last = fs::read_to_string(&file).ok();
    if last.as_deref() != Some(current)
        && let Err(error) = fs::create_dir_all(folder).and_then(|()| fs::write(&file, current))
    {
        // Without it, the news would be shown at every start.
        log::warn!("could not remember the version: {error}");
        return None;
    }
    let last = last?.trim().to_owned();
    let is_newer = semver::Version::parse(&last).ok()? < semver::Version::parse(current).ok()?;
    is_newer.then_some(last)
}

fn change(app: &AppHandle, change: impl FnOnce(&mut State)) {
    change(&mut app.state::<Updates>().lock());
    let _ = app.emit(CHANGED, ());
}

/// Looks for a new version now and every few hours.
pub fn start(app: AppHandle) {
    // The development version cannot replace itself.
    if tauri::is_dev() {
        return;
    }
    thread::spawn(move || {
        let mut failures = 0;
        loop {
            let pause = match tauri::async_runtime::block_on(check(&app)) {
                Ok(()) => {
                    failures = 0;
                    INTERVAL
                }
                Err(error) => {
                    failures += 1;
                    if failures == 1 {
                        log::info!("could not look for updates: {error}");
                    }
                    if failures <= QUICK_RETRIES {
                        RETRY_INTERVAL
                    } else {
                        INTERVAL
                    }
                }
            };
            thread::sleep(pause);
        }
    });
}

/// Offers a new version once. The panel does that while the window is hidden.
pub async fn check(app: &AppHandle) -> Result<(), String> {
    let before = {
        let updates = app.state::<Updates>();
        let state = updates.lock();
        match state.status {
            Status::Checking | Status::Downloading { .. } | Status::Installing => return Ok(()),
            _ => state.update.as_ref().map(|u| u.version.clone()),
        }
    };
    change(app, |state| state.status = Status::Checking);
    let handle = app.clone();
    let found = async {
        app.updater_builder()
            .timeout(TIMEOUT)
            .on_before_exit(move || background::shut_down(&handle))
            .build()?
            .check()
            .await
    }
    .await;
    match found {
        Ok(update) => {
            let version = update.as_ref().map(|u| u.version.clone());
            let is_news = version.is_some() && version != before;
            change(app, |state| {
                state.status = match update {
                    Some(_) => Status::Available,
                    None => Status::Newest,
                };
                state.postponed &= !is_news;
                // The time limit is for looking only.
                state.update = update.map(|mut update| {
                    update.timeout = None;
                    update
                });
            });
            if is_news && !background::is_window_visible(app) {
                panel::offer_update(app);
            }
            Ok(())
        }
        Err(error) => {
            change(app, |state| {
                state.status = match state.update {
                    Some(_) => Status::Available,
                    None => Status::Unknown,
                }
            });
            Err(error.to_string())
        }
    }
}

/// Ends the app if it works. The installer starts the new version.
pub async fn install(app: &AppHandle) -> Result<(), String> {
    let update = {
        let updates = app.state::<Updates>();
        let mut state = updates.lock();
        if matches!(
            state.status,
            Status::Downloading { .. } | Status::Installing
        ) {
            return Ok(());
        }
        let update = state.update.clone().ok_or("There is no new version")?;
        state.status = Status::Downloading { percent: None };
        update
    };
    change(app, |_| {});
    let (mut received, mut shown) = (0, None);
    let progress = |length: usize, total: Option<u64>| {
        received += length as u64;
        let percent = total
            .filter(|total| *total > 0)
            .map(|total| (received * 100 / total).min(100) as u8);
        if percent != shown {
            shown = percent;
            change(app, |state| state.status = Status::Downloading { percent });
        }
    };
    let result = match update.download(progress, || {}).await {
        Ok(installer) => {
            change(app, |state| state.status = Status::Installing);
            update.install(installer)
        }
        Err(error) => Err(error),
    };
    result.map_err(|error| {
        log::warn!("could not update: {error}");
        let message = error.to_string();
        change(app, |state| {
            state.status = Status::Failed {
                message: message.clone(),
            }
        });
        message
    })
}

/// Until the next start.
pub fn postpone(app: &AppHandle) {
    change(app, |state| {
        state.postponed = true;
        if state.update.is_some() {
            state.status = Status::Available;
        }
    });
}

/// The user has seen what is new.
pub fn forget_news(app: &AppHandle) {
    change(app, |state| state.updated_from = None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_newer_versions_are_news() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("new");
        assert_eq!(remember_version(&folder, "0.9.0"), None);
        assert_eq!(remember_version(&folder, "0.9.0"), None);
        assert_eq!(remember_version(&folder, "0.10.0"), Some("0.9.0".into()));
        assert_eq!(remember_version(&folder, "0.10.0"), None);
        assert_eq!(remember_version(&folder, "0.9.0"), None);
        fs::write(folder.join(VERSION_FILE), "nonsense").unwrap();
        assert_eq!(remember_version(&folder, "0.9.0"), None);
    }
}
