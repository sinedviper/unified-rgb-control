//! Ocypus Sigma L24 Pro LCD, a serial device that shows a stream of pictures.

mod protocol;
mod readings;
mod sleep;

use std::{
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use serialport::{ClearBuffer, SerialPort, SerialPortType};
use windows::Win32::{
    Foundation::ERROR_SEM_TIMEOUT,
    UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN},
};

use protocol::DisplayInfo;

use crate::{
    devices::{AdapterSnapshot, Integration, IntegrationState, Lighting, adapters::DeviceAdapter},
    fans::live,
    overlay::{self, Layer},
    picture::{self, Crop, FrameSource, Picture, fit},
    system,
};

const ID: &str = "ocypus-lcd";
const USB_ID: (u16, u16) = (0x33c3, 0x7789);
const BAUD_RATE: u32 = 2_000_000;
/// The display goes back to its own content when frames stop arriving, so a
/// still picture is sent repeatedly too.
const RESEND_INTERVAL: Duration = Duration::from_millis(100);
const KEEP_ALIVE_INTERVAL: Duration = Duration::from_millis(1500);
/// How often system readings on the display are updated.
const READING_INTERVAL: Duration = Duration::from_secs(1);
/// After a longer break the display may not listen any more.
const MAX_BREAK: Duration = Duration::from_secs(1);
/// A display that has just come back on USB answers before it takes pictures.
const AFTER_ARRIVAL: Duration = Duration::from_secs(4);
/// The vendor software waits this long after every picture.
const AFTER_PICTURE: Duration = Duration::from_millis(33);
/// Pictures of an animation that may be left out to keep up its speed.
const MAX_SKIPPED: usize = 3;
const RETRY_INTERVAL: Duration = Duration::from_secs(3);
/// The display may take this long to accept a frame.
const WRITE_TIMEOUT: Duration = Duration::from_secs(3);
/// Longer than `WRITE_TIMEOUT`, but short enough not to hold up quitting.
const STOP_TIMEOUT: Duration = Duration::from_secs(4);
/// Windows does not wait longer before it sleeps.
const PAUSE_TIMEOUT: Duration = Duration::from_millis(1800);
const HANGS: &str = "The display hangs. Quit the app, shut the PC down and switch off its power supply for 30 seconds.";
/// A display that took pictures for so long did not hang.
const WORKS_AFTER: Duration = Duration::from_secs(60);
const BRIGHTNESS: u8 = 100;
/// Pictures shown before a restart, because the display ignores it otherwise.
const BEFORE_RESTART: Duration = Duration::from_secs(4);
/// How long the display may take to leave USB, and to come back.
const RESTART_TIMEOUT: Duration = Duration::from_secs(6);
/// Longer than a whole restart with all its waiting.
const RESTART_ANSWER_TIMEOUT: Duration = Duration::from_secs(30);

/// What a profile shows on the display.
#[derive(Clone)]
pub struct Content {
    pub picture: Picture,
    pub crop: Option<Crop>,
    pub layers: Vec<Layer>,
}

/// Pixels of the display. Assumed until the display was asked once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DisplaySize {
    pub width: u32,
    pub height: u32,
    pub confirmed: bool,
}

/// The panel of the only display model known so far.
const ASSUMED_SIZE: DisplaySize = DisplaySize {
    width: 640,
    height: 480,
    confirmed: false,
};

#[derive(Default)]
struct State {
    picture: Option<Arc<(Picture, Option<Crop>)>>,
    layers: Arc<Vec<Layer>>,
    size: Option<DisplaySize>,
    /// Increases whenever the picture changes.
    revision: u64,
    /// Whether the thread is using the port to show pictures.
    streaming: bool,
    /// What the thread is busy with, for the log.
    doing: &'static str,
    /// The PC goes to sleep.
    paused: bool,
    quitting: bool,
    restart: Restart,
    /// Connect again, although nothing seems wrong.
    reconnect: bool,
    /// The display was not on USB at the last attempt.
    was_missing: bool,
    error: Option<String>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default, PartialEq)]
enum Restart {
    #[default]
    No,
    Wanted,
    Done(Result<(), String>),
}

impl State {
    /// The picture to show now.
    fn wanted(&self) -> Option<&Arc<(Picture, Option<Crop>)>> {
        self.picture
            .as_ref()
            .filter(|_| !self.paused && self.restart != Restart::Wanted)
    }

    fn wants_restart(&self) -> bool {
        self.restart == Restart::Wanted && !self.paused
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Waits until the picture differs from `revision` or the time is over.
    fn wait(&self, revision: u64, timeout: Duration) {
        let _ = self
            .changed
            .wait_timeout_while(self.lock(), timeout, |s| s.revision == revision);
    }
}

/// Handle to the thread that owns the display. Nothing is sent, and the port is
/// not even opened, until a picture is set.
#[derive(Clone)]
pub struct Lcd {
    shared: Arc<Shared>,
}

impl Lcd {
    pub fn start() -> Self {
        let shared = Arc::<Shared>::default();
        let worker = shared.clone();
        thread::spawn(move || run(&worker));
        let lcd = Self { shared };
        sleep::watch(lcd.clone());
        lcd
    }

    /// `None` releases the display for other programs.
    pub fn show(&self, content: Option<Content>) {
        let mut state = self.shared.lock();
        state.picture = None;
        if let Some(content) = content {
            state.picture = Some(Arc::new((content.picture, content.crop)));
            state.layers = Arc::new(content.layers);
        }
        state.revision += 1;
        state.error = None;
        self.shared.changed.notify_all();
    }

    /// Ends after a whole frame. The display can hang until its power is cut if
    /// the app quits in the middle of one.
    pub fn stop(&self) {
        self.shared.lock().quitting = true;
        self.show(None);
        self.wait_until_idle(STOP_TIMEOUT, "quitting");
    }

    /// Brings a display back that answers but stays black. Takes some seconds.
    pub fn restart(&self) -> Result<(), String> {
        let mut state = self.shared.lock();
        state.restart = Restart::Wanted;
        state.revision += 1;
        self.shared.changed.notify_all();
        let (mut state, _) = self
            .shared
            .changed
            .wait_timeout_while(state, RESTART_ANSWER_TIMEOUT, |s| {
                s.restart == Restart::Wanted
            })
            .unwrap_or_else(|e| e.into_inner());
        match std::mem::take(&mut state.restart) {
            Restart::Done(result) => result,
            _ => Err("The display did not restart".into()),
        }
    }

    /// For a display that shows its own content although pictures are sent. It
    /// does not tell, so only the user can notice.
    pub fn reconnect(&self) {
        let mut state = self.shared.lock();
        state.reconnect = true;
        state.error = None;
        state.revision += 1;
        self.shared.changed.notify_all();
    }

    /// Ends the pictures before the PC sleeps, and keeps what to show afterwards.
    fn pause(&self) {
        self.set_paused(true);
        self.wait_until_idle(PAUSE_TIMEOUT, "going to sleep");
    }

    fn resume(&self) {
        self.set_paused(false);
    }

    fn set_paused(&self, paused: bool) {
        let mut state = self.shared.lock();
        state.paused = paused;
        state.revision += 1;
        self.shared.changed.notify_all();
    }

    fn wait_until_idle(&self, timeout: Duration, reason: &str) {
        let (state, _) = self
            .shared
            .changed
            .wait_timeout_while(self.shared.lock(), timeout, |s| s.streaming)
            .unwrap_or_else(|e| e.into_inner());
        if state.streaming {
            log::warn!("display: still {} while {reason}", state.doing);
        }
    }

    pub fn is_showing(&self) -> bool {
        self.shared.lock().picture.is_some()
    }

    /// Changes the layers without starting an animation again.
    pub fn set_layers(&self, layers: Vec<Layer>) {
        self.shared.lock().layers = Arc::new(layers);
    }

    pub fn size(&self) -> DisplaySize {
        self.shared.lock().size.unwrap_or(ASSUMED_SIZE)
    }

    /// Asks the display for its size, unless it is known or the port is in use.
    pub fn ask_size(&self) -> DisplaySize {
        let (known, busy) = {
            let state = self.shared.lock();
            (state.size.is_some(), state.picture.is_some())
        };
        if !known
            && !busy
            && let Err(error) = connect(&self.shared)
        {
            log::info!("display size not confirmed: {error}");
        }
        self.size()
    }
}

fn run(shared: &Shared) {
    // Whether a hanging display was restarted since it last worked.
    let mut tried = false;
    loop {
        let revision = {
            let mut state = shared
                .changed
                .wait_while(shared.lock(), |s| {
                    s.wanted().is_none() && !s.wants_restart()
                })
                .unwrap_or_else(|e| e.into_inner());
            state.streaming = true;
            state.doing = "connecting";
            state.reconnect = false;
            state.revision
        };
        if shared.lock().wants_restart() {
            let result = restart(shared);
            match &result {
                Ok(()) => log::info!("display: restarted"),
                Err(message) => log::warn!("display: no restart: {message}"),
            }
            let mut state = shared.lock();
            state.streaming = false;
            state.restart = Restart::Done(result);
            shared.changed.notify_all();
            continue;
        }
        let start = Instant::now();
        let mut result = stream(shared);
        if start.elapsed() > WORKS_AFTER {
            tried = false;
        }
        if !tried && result.as_ref().is_err_and(|message| message == HANGS) {
            tried = true;
            log::info!("display: hangs, restarting it");
            match restart(shared) {
                Ok(()) => result = Ok(()),
                Err(message) => log::warn!("display: no restart: {message}"),
            }
        }
        shared.lock().streaming = false;
        shared.changed.notify_all();
        if let Err(message) = result {
            let mut state = shared.lock();
            // A failure is of no interest if the picture was just removed.
            if state.wanted().is_some() {
                if state.error.as_ref() != Some(&message) {
                    log::warn!("display: {message}");
                }
                state.error = Some(message);
            }
            drop(state);
            shared.wait(revision, RETRY_INTERVAL);
        }
    }
}

/// Plays the frames of a picture in a loop. Frames are prepared during the first
/// round, so that a long animation starts at once.
struct Playback {
    crop: Option<Crop>,
    source: Option<FrameSource>,
    prepared: Vec<(Vec<u8>, Duration)>,
    position: usize,
    overlay: Overlay,
}

/// The current frame with layers drawn over it.
#[derive(Default)]
struct Overlay {
    layers: Arc<Vec<Layer>>,
    readings: system::Readings,
    read_at: Option<Instant>,
    frame: Option<Vec<u8>>,
}

impl Playback {
    fn new(picture: &Picture, crop: Option<Crop>) -> Result<Self, String> {
        Ok(Self {
            crop,
            source: Some(picture.frames().map_err(|e| e.to_string())?),
            prepared: vec![],
            position: 0,
            overlay: Overlay::default(),
        })
    }

    /// Moves to the next frame and returns how long to show it.
    fn advance(&mut self, width: u32, height: u32) -> Result<Duration, String> {
        self.overlay.frame = None;
        match self.source.as_mut().and_then(Iterator::next) {
            Some(Ok((image, delay))) => {
                let frame = protocol::encode_frame(&fit(image, self.crop, width, height))
                    .map_err(|e| e.to_string())?;
                self.position = self.prepared.len();
                self.prepared.push((frame, delay));
                return Ok(delay);
            }
            Some(Err(error)) if self.prepared.is_empty() => return Err(error.to_string()),
            _ => self.source = None,
        }
        if self.prepared.is_empty() {
            return Err("The picture is empty".into());
        }
        self.position = (self.position + 1) % self.prepared.len();
        Ok(self.prepared[self.position].1)
    }

    /// Uses new layers and readings from now on.
    fn update_overlay(&mut self, layers: &Arc<Vec<Layer>>) {
        let overlay = &mut self.overlay;
        if !Arc::ptr_eq(&overlay.layers, layers) {
            overlay.layers = layers.clone();
            overlay.frame = None;
        }
        let outdated = |time: Instant| time.elapsed() >= READING_INTERVAL;
        if !layers.is_empty() && overlay.read_at.is_none_or(outdated) {
            if overlay::need_msi_center(layers) {
                live::want();
            }
            let readings = readings::latest();
            if readings != overlay.readings {
                overlay.readings = readings;
                overlay.frame = None;
            }
            overlay.read_at = Some(Instant::now());
        }
    }

    fn frame(&mut self) -> Result<&[u8], String> {
        let plain = &self.prepared[self.position].0;
        let Overlay {
            layers,
            readings,
            frame,
            ..
        } = &mut self.overlay;
        if layers.is_empty() {
            return Ok(plain);
        }
        if frame.is_none() {
            let mut image =
                picture::from_jpeg(protocol::jpeg_of(plain)).map_err(|e| e.to_string())?;
            overlay::draw(&mut image, layers, readings);
            *frame = Some(protocol::encode_frame(&image).map_err(|e| e.to_string())?);
        }
        Ok(frame.as_deref().unwrap_or(plain))
    }
}

fn lost(error: std::io::Error) -> String {
    // It is on USB, but takes no data any more. Only cutting its power helped.
    if error.raw_os_error() == Some(ERROR_SEM_TIMEOUT.0 as i32) {
        log::warn!("display: {error}");
        return HANGS.into();
    }
    format!("Lost the connection to the display: {error}")
}

/// Opens the display and checks that it is a supported model.
fn connect(shared: &Shared) -> Result<(Box<dyn SerialPort>, DisplayInfo), String> {
    if find_port().is_none() {
        shared.lock().was_missing = true;
    } else if std::mem::take(&mut shared.lock().was_missing) {
        log::info!("display: has just arrived, waiting");
        // Not longer than there is something to show.
        let _ = shared
            .changed
            .wait_timeout_while(shared.lock(), AFTER_ARRIVAL, |s| s.wanted().is_some());
    }
    let mut port = open()?;
    thread::sleep(Duration::from_millis(500));
    protocol::reset(&mut port).map_err(lost)?;
    thread::sleep(Duration::from_millis(200));
    let _ = port.clear(ClearBuffer::Input);
    let info = protocol::read_info(&mut port).map_err(lost)?;
    log::info!("display: {info:?}");
    info.check_supported()?;
    port.set_timeout(WRITE_TIMEOUT).map_err(|e| e.to_string())?;
    shared.lock().size = Some(DisplaySize {
        width: info.width,
        height: info.height,
        confirmed: true,
    });
    Ok((port, info))
}

/// Shows black for a moment and restarts the display.
fn restart(shared: &Shared) -> Result<(), String> {
    let (mut port, info) = connect(shared)?;
    shared.lock().doing = "restarting";
    protocol::set_brightness(&mut port, BRIGHTNESS).map_err(lost)?;
    if let Err(message) = show_black(&mut port, &info) {
        // A hanging display takes no pictures, but maybe still short commands.
        log::warn!("display: restarting without a picture: {message}");
        drop(port);
        (port, _) = connect(shared)?;
        protocol::start_stream(&mut port).map_err(lost)?;
        thread::sleep(protocol::PAUSE);
    }
    protocol::restart(&mut port).map_err(lost)?;
    // The display cannot leave USB properly while the port is open.
    thread::sleep(RESEND_INTERVAL);
    drop(port);
    if wait_for_port(false) && wait_for_port(true) {
        shared.lock().was_missing = true;
        Ok(())
    } else {
        Err("The display did not restart".into())
    }
}

/// The display ignores a restart unless it has just shown pictures.
fn show_black(port: &mut Box<dyn SerialPort>, info: &DisplayInfo) -> Result<(), String> {
    let black = image::RgbImage::new(info.width, info.height);
    let frame = protocol::encode_frame(&black).map_err(|e| e.to_string())?;
    let start = Instant::now();
    let mut started: Option<Instant> = None;
    while start.elapsed() < BEFORE_RESTART {
        if started.is_none_or(|time| time.elapsed() >= KEEP_ALIVE_INTERVAL) {
            protocol::start_stream(port).map_err(lost)?;
            started = Some(Instant::now());
        }
        std::io::Write::write_all(port, &frame).map_err(lost)?;
        thread::sleep(RESEND_INTERVAL);
    }
    Ok(())
}

/// Whether the display was found, or was gone, in time.
fn wait_for_port(present: bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < RESTART_TIMEOUT {
        if find_port().is_some() == present {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    false
}

/// The PC is shutting down or the user logs off.
fn is_session_ending() -> bool {
    // SAFETY: Only reads a number.
    unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
}

/// Sends the current picture until it is removed.
fn stream(shared: &Shared) -> Result<(), String> {
    let (mut port, info) = connect(shared)?;
    protocol::set_brightness(&mut port, BRIGHTNESS).map_err(lost)?;

    let mut playing: Option<(u64, Playback)> = None;
    let mut next_frame = Instant::now();
    let mut started: Option<Instant> = None;
    let mut sent: Option<Instant> = None;
    loop {
        let (picture, layers, revision) = {
            let mut state = shared.lock();
            state.doing = "preparing a picture";
            if state.reconnect {
                log::info!("display: connecting again");
                drop(state);
                return protocol::reset(&mut port).map_err(lost);
            }
            (
                state.wanted().cloned(),
                state.layers.clone(),
                state.revision,
            )
        };
        let Some(picture) = picture else {
            let quitting = {
                let mut state = shared.lock();
                state.doing = "ending the pictures";
                if state.wants_restart() {
                    return Ok(());
                }
                state.quitting
            };
            // Without the app, the display shows its logo. It goes dark with the PC.
            return if quitting && !is_session_ending() {
                protocol::restart(&mut port)
            } else {
                protocol::stop_stream(&mut port)
            }
            .map_err(lost);
        };
        if playing.as_ref().is_none_or(|(r, _)| *r != revision) {
            playing = Some((revision, Playback::new(&picture.0, picture.1)?));
            next_frame = Instant::now();
        }
        let Some((_, playback)) = &mut playing else {
            continue;
        };
        if next_frame <= Instant::now() {
            for _ in 0..=MAX_SKIPPED {
                next_frame += playback.advance(info.width, info.height)?;
                if next_frame > Instant::now() {
                    break;
                }
            }
            // Slows down instead of rushing when that is not enough.
            next_frame = next_frame.max(Instant::now());
        }
        playback.update_overlay(&layers);
        let frame = playback.frame()?;
        {
            let mut state = shared.lock();
            // Nothing new is sent if the picture was removed meanwhile.
            if state.wanted().is_none() {
                continue;
            }
            state.doing = "sending a picture";
        }
        if let Some(time) = sent.filter(|time| time.elapsed() > MAX_BREAK) {
            log::info!("display: no picture for {:?}", time.elapsed());
            protocol::reset(&mut port).map_err(lost)?;
            thread::sleep(protocol::PAUSE);
            started = None;
        }
        if started.is_none_or(|time| time.elapsed() >= KEEP_ALIVE_INTERVAL) {
            protocol::start_stream(&mut port).map_err(lost)?;
            started = Some(Instant::now());
        }
        std::io::Write::write_all(&mut port, frame).map_err(lost)?;
        sent = Some(Instant::now());
        shared.lock().error = None;
        let until_next = next_frame.saturating_duration_since(Instant::now());
        shared.wait(revision, until_next.clamp(AFTER_PICTURE, RESEND_INTERVAL));
    }
}

fn find_port() -> Option<String> {
    let ports = serialport::available_ports().ok()?;
    ports.into_iter().find_map(|port| match port.port_type {
        SerialPortType::UsbPort(usb) if (usb.vid, usb.pid) == USB_ID => Some(port.port_name),
        _ => None,
    })
}

fn open() -> Result<Box<dyn SerialPort>, String> {
    let name = find_port().ok_or("The display was not found on USB.")?;
    serialport::new(&name, BAUD_RATE)
        .timeout(Duration::from_millis(100))
        .dtr_on_open(true)
        .open()
        .map_err(|error| {
            format!(
                "Could not open the display on {name} ({}). \
                 Quit Ocypus Display completely, including its tray icon.",
                error.to_string().trim_end_matches('.')
            )
        })
}

pub struct OcypusLcdAdapter {
    lcd: Lcd,
}

impl OcypusLcdAdapter {
    pub fn new(lcd: Lcd) -> Self {
        Self { lcd }
    }
}

impl DeviceAdapter for OcypusLcdAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let error = self.lcd.shared.lock().error.clone();
        let (state, message) = match error {
            _ if find_port().is_none() => (
                IntegrationState::Disconnected,
                Some("The Ocypus display was not found on USB.".into()),
            ),
            Some(message) => (IntegrationState::Error, Some(message)),
            None => (IntegrationState::Connected, None),
        };
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "Ocypus LCD".into(),
                state,
                message,
            },
            devices: vec![],
        }
    }

    fn apply(&self, _: &str, _: Option<usize>, _: Lighting) -> Result<(), String> {
        Err("The display has no lighting".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopping_waits_for_the_last_frame() {
        let shared = Arc::<Shared>::default();
        let lcd = Lcd {
            shared: shared.clone(),
        };
        // Nothing to wait for.
        let start = Instant::now();
        lcd.stop();
        assert!(start.elapsed() < STOP_TIMEOUT / 2);

        shared.lock().streaming = true;
        let worker = thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            shared.lock().streaming = false;
            shared.changed.notify_all();
        });
        let start = Instant::now();
        lcd.stop();
        assert!(!lcd.shared.lock().streaming);
        assert!(start.elapsed() < STOP_TIMEOUT);
        worker.join().unwrap();
    }

    #[test]
    fn reconnecting_keeps_the_picture() {
        let lcd = Lcd {
            shared: Arc::default(),
        };
        lcd.show(Some(Content {
            picture: Picture::Still(image::RgbImage::new(64, 48)),
            crop: None,
            layers: vec![],
        }));
        lcd.reconnect();
        let state = lcd.shared.lock();
        assert!(state.reconnect && state.wanted().is_some());
    }

    #[test]
    fn sleep_keeps_the_picture_for_later() {
        let lcd = Lcd {
            shared: Arc::default(),
        };
        lcd.show(Some(Content {
            picture: Picture::Still(image::RgbImage::new(64, 48)),
            crop: None,
            layers: vec![],
        }));
        lcd.pause();
        assert!(lcd.shared.lock().wanted().is_none());
        assert!(lcd.is_showing());
        lcd.resume();
        assert!(lcd.shared.lock().wanted().is_some());
    }

    #[test]
    fn animations_loop_and_change_frames() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.gif");
        crate::picture::tests::write_gif(&path, &[[255, 0, 0, 255], [0, 0, 255, 255]], 40);
        let mut playback = Playback::new(&Picture::open(&path).unwrap(), None).unwrap();
        let mut shown = vec![];
        for _ in 0..5 {
            assert_eq!(playback.advance(64, 48), Ok(Duration::from_millis(40)));
            shown.push(playback.frame().unwrap().to_vec());
        }
        assert_ne!(shown[0], shown[1]);
        assert_eq!(shown[0], shown[2]);
        assert_eq!(shown[1], shown[3]);
        assert_eq!(shown[0], shown[4]);
        assert_eq!(playback.prepared.len(), 2);
    }

    #[test]
    fn layers_are_drawn_and_removed_without_restarting() {
        let picture = Picture::Still(image::RgbImage::new(64, 48));
        let mut playback = Playback::new(&picture, None).unwrap();
        playback.advance(640, 480).unwrap();
        let plain = playback.frame().unwrap().to_vec();
        playback.update_overlay(&Arc::new(overlay::tests::load_layer()));
        let start = Instant::now();
        let with_layer = playback.frame().unwrap().to_vec();
        println!("one frame with a layer: {:?}", start.elapsed());
        assert_ne!(plain, with_layer);
        playback.update_overlay(&Arc::default());
        assert_eq!(playback.frame().unwrap(), plain);
    }

    /// Plays a moving bar at 25 frames per second on the real display.
    #[test]
    #[ignore = "needs the display"]
    fn real_display_plays_an_animation() {
        use image::{Delay, Frame, Rgba, RgbaImage, codecs::gif::GifEncoder};
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.gif");
        let mut encoder = GifEncoder::new_with_speed(std::fs::File::create(&path).unwrap(), 30);
        for step in 0..32 {
            let image = RgbaImage::from_fn(640, 480, |x, _| {
                let on = (step * 20..step * 20 + 80).contains(&x);
                Rgba(if on {
                    [255, 255, 255, 255]
                } else {
                    [0, 60, 160, 255]
                })
            });
            let delay = Delay::from_numer_denom_ms(40, 1);
            encoder
                .encode_frame(Frame::from_parts(image, 0, 0, delay))
                .unwrap();
        }
        drop(encoder);

        let (mut port, _) = connect(&Shared::default()).unwrap();
        // Noise gives the largest frames the driver sends.
        let mut seed = 1u32;
        let noise = image::RgbImage::from_fn(640, 480, |_, _| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            image::Rgb([(seed >> 24) as u8, (seed >> 16) as u8, (seed >> 8) as u8])
        });
        let frame = protocol::encode_frame(&noise).unwrap();
        protocol::start_stream(&mut port).unwrap();
        let start = Instant::now();
        for _ in 0..50 {
            std::io::Write::write_all(&mut port, &frame).unwrap();
        }
        println!(
            "{} bytes per frame: {:?} each",
            frame.len(),
            start.elapsed() / 50
        );
        protocol::stop_stream(&mut port).unwrap();
        drop(port);

        let shared = Arc::<Shared>::default();
        let lcd = Lcd {
            shared: shared.clone(),
        };
        lcd.show(Some(Content {
            picture: Picture::open(&path).unwrap(),
            crop: None,
            layers: overlay::tests::load_layer(),
        }));
        let worker = thread::spawn(move || stream(&shared));
        thread::sleep(Duration::from_secs(10));
        lcd.show(None);
        assert_eq!(worker.join().unwrap(), Ok(()));
    }

    /// Shows red, green, blue and white quarters on the real display.
    /// Run with `cargo test real_display -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs the display"]
    fn real_display_accepts_a_picture() {
        let picture = image::RgbImage::from_fn(640, 480, |x, y| {
            image::Rgb(match (x < 320, y < 240) {
                (true, true) => [255, 0, 0],
                (false, true) => [0, 255, 0],
                (true, false) => [0, 0, 255],
                (false, false) => [255, 255, 255],
            })
        });
        let shared = Arc::<Shared>::default();
        let lcd = Lcd {
            shared: shared.clone(),
        };
        lcd.show(Some(Content {
            picture: Picture::Still(picture),
            crop: None,
            layers: vec![],
        }));
        let worker = thread::spawn(move || stream(&shared));
        thread::sleep(Duration::from_secs(15));
        let stopped_early = worker.is_finished();
        lcd.show(None);
        assert_eq!(worker.join().unwrap(), Ok(()));
        assert!(!stopped_early);
    }

    /// Shows a color, restarts the display, shows the color again and quits.
    #[test]
    #[ignore = "needs the display"]
    fn real_display_restarts() {
        let lcd = Lcd::start();
        lcd.show(Some(Content {
            picture: Picture::Still(image::RgbImage::from_pixel(
                640,
                480,
                image::Rgb([0, 90, 255]),
            )),
            crop: None,
            layers: vec![],
        }));
        thread::sleep(Duration::from_secs(8));
        let start = Instant::now();
        assert_eq!(lcd.restart(), Ok(()));
        println!("restarted after {:?}", start.elapsed());
        thread::sleep(Duration::from_secs(12));
        assert_eq!(lcd.shared.lock().error, None);
        lcd.stop();
        assert!(!lcd.shared.lock().streaming);
        assert!(wait_for_port(false) && wait_for_port(true));
    }

    /// Quits and starts again at once, as an update does. Every round has its own
    /// color, and the display must not show its own content for long.
    #[test]
    #[ignore = "needs the display"]
    fn real_display_survives_quick_starts() {
        for (name, color) in [
            ("red", [255, 0, 0]),
            ("green", [0, 255, 0]),
            ("blue", [0, 0, 255]),
        ] {
            let lcd = Lcd::start();
            lcd.show(Some(Content {
                picture: Picture::Still(image::RgbImage::from_pixel(640, 480, image::Rgb(color))),
                crop: None,
                layers: vec![],
            }));
            for _ in 0..20 {
                thread::sleep(Duration::from_secs(1));
                let state = lcd.shared.lock();
                println!("{name}: {} {:?}", state.doing, state.error);
            }
            let start = Instant::now();
            lcd.stop();
            println!("{name}: quit after {:?}", start.elapsed());
        }
    }
}
