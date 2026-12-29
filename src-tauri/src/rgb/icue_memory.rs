//! Memory lighting through Corsair's iCUE and its official SDK.
//!
//! The SDK is a library that talks to iCUE, which has to run and to allow other
//! programs in its settings. Corsair's license does not allow passing it on, so
//! it is downloaded from Corsair when iCUE is there. Its colors lie above those
//! of iCUE, and are gone when this app ends. iCUE only answers programs of the
//! user who is signed in. See https://corsairofficial.github.io/cue-sdk

use std::{
    ffi::{CStr, c_char, c_int, c_void},
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    ptr,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicI32, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use sha2::{Digest, Sha256};
use windows::{
    Win32::{
        Foundation::HMODULE,
        System::LibraryLoader::{GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW},
    },
    core::{HSTRING, PCSTR, s},
};
use zip::ZipArchive;

use super::patterns::{Drawing, Spot};
use crate::{
    devices::{
        AdapterSnapshot, Device, DeviceKind, Integration, IntegrationState, Lighting, Rgb,
        adapters::DeviceAdapter,
        effects::{ActiveEffect, Effect, EffectInfo},
    },
    wallpapers::http,
};

pub const ID: &str = "icue-memory";
const DEVICE_ID: &str = "memory";

const PIPE: &str = "iCUESDKv4";
const DOWNLOAD: &str =
    "https://github.com/CorsairOfficial/cue-sdk/releases/download/v4.0.84/iCUESDK_4.0.84.zip";
const MAX_DOWNLOAD: usize = 5 * 1024 * 1024;
const LIBRARY: &str = "iCUESDK.x64_2019.dll";
const IN_ARCHIVE: &str = "iCUESDK/redist/x64/iCUESDK.x64_2019.dll";
/// SHA-256 of the library. It is signed by Corsair.
const CHECKSUM: &str = "d72fd819b91fd1d3b0c3db2ea17a47dcfe3b38e26269aa967ecfee10d2e93884";

const SEARCH: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_secs(60);
const IDLE: Duration = Duration::from_millis(500);
const FRAME: Duration = Duration::from_millis(60);

const CONNECTING: i32 = 2;
const REFUSED: i32 = 4;
const CONNECTED: i32 = 6;
const MEMORY: c_int = 0x80;
const MAX_DEVICES: usize = 64;
const MAX_LIGHTS: usize = 512;

/// Effects this app draws, and whether they have a color.
const EFFECTS: [(Effect, bool); 14] = [
    (Effect::Breathing, true),
    (Effect::ColorCycle, false),
    (Effect::Rainbow, false),
    (Effect::Wave, true),
    (Effect::VerticalWave, true),
    (Effect::Diagonal, true),
    (Effect::Rain, true),
    (Effect::Galaxy, true),
    (Effect::Meteor, true),
    (Effect::Fountain, true),
    (Effect::FlowingLight, true),
    (Effect::Marquee, true),
    (Effect::SinglePoint, true),
    (Effect::Flashing, true),
];

fn effects() -> impl Iterator<Item = EffectInfo> {
    EFFECTS.iter().map(|&(effect, has_color)| EffectInfo {
        effect,
        name: effect.name(),
        has_color,
        has_speed: true,
        has_brightness: true,
        drawn_by_app: true,
    })
}

fn is_moving(lighting: Lighting) -> bool {
    matches!(lighting, Lighting::Effect { .. })
}

fn color_at(lighting: Lighting, spot: &Spot, seconds: f32) -> Rgb {
    match lighting {
        Lighting::Off => Rgb([0; 3]),
        Lighting::Static { color, brightness } => super::openrgb::dim(color, brightness.min(100)),
        Lighting::Effect {
            effect,
            color,
            brightness,
            speed,
        } => Drawing {
            effect,
            color,
            brightness,
            speed,
        }
        .color_at(spot, seconds),
    }
}

// These match `iCUESDK.h`.
type Id = [c_char; 128];

#[repr(C)]
#[derive(Clone, Copy)]
struct DeviceInfo {
    kind: c_int,
    id: Id,
    serial: Id,
    model: Id,
    lights: c_int,
    channels: c_int,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Position {
    id: u32,
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Color {
    id: u32,
    rgb: [u8; 3],
    alpha: u8,
}

type OnState = unsafe extern "C" fn(*mut c_void, *const c_int);
type Connect = unsafe extern "C" fn(OnState, *mut c_void) -> c_int;
type Disconnect = unsafe extern "C" fn() -> c_int;
type GetDevices = unsafe extern "C" fn(*const c_int, c_int, *mut DeviceInfo, *mut c_int) -> c_int;
type GetPositions = unsafe extern "C" fn(*const c_char, c_int, *mut Position, *mut c_int) -> c_int;
type SetColors = unsafe extern "C" fn(*const c_char, c_int, *const Color) -> c_int;

/// What the SDK reported last. It calls from a thread of its own.
static SESSION: AtomicI32 = AtomicI32::new(0);

unsafe extern "C" fn on_state(_: *mut c_void, change: *const c_int) {
    // SAFETY: the SDK passes a valid pointer. The state is the first field.
    if let Some(state) = unsafe { change.as_ref() } {
        SESSION.store(*state, Ordering::Release);
    }
}

fn check(code: c_int) -> Result<(), String> {
    match code {
        0 => Ok(()),
        code => Err(format!("iCUE refused the color (error {code})")),
    }
}

/// Stays loaded until the app ends.
struct Sdk {
    disconnect: Disconnect,
    get_devices: GetDevices,
    get_positions: GetPositions,
    set_colors: SetColors,
}

impl Sdk {
    /// It keeps looking for iCUE by itself from now on.
    fn connect(library: &Path) -> Result<Self, String> {
        let failed = |e: windows::core::Error| format!("Corsair's SDK could not be loaded: {e}");
        // SAFETY: the file was checked to be the known library.
        let module =
            unsafe { LoadLibraryExW(&HSTRING::from(library), None, LOAD_WITH_ALTERED_SEARCH_PATH) }
                .map_err(failed)?;
        // SAFETY: the types match the header of this version of the library.
        let (connect, sdk) = unsafe {
            let connect: Connect = std::mem::transmute(find(module, s!("CorsairConnect"))?);
            let sdk = Self {
                disconnect: std::mem::transmute::<*const c_void, Disconnect>(find(
                    module,
                    s!("CorsairDisconnect"),
                )?),
                get_devices: std::mem::transmute::<*const c_void, GetDevices>(find(
                    module,
                    s!("CorsairGetDevices"),
                )?),
                get_positions: std::mem::transmute::<*const c_void, GetPositions>(find(
                    module,
                    s!("CorsairGetLedPositions"),
                )?),
                set_colors: std::mem::transmute::<*const c_void, SetColors>(find(
                    module,
                    s!("CorsairSetLedColors"),
                )?),
            };
            (connect, sdk)
        };
        // SAFETY: the callback is a function that always exists.
        check(unsafe { connect(on_state, ptr::null_mut()) })?;
        Ok(sdk)
    }

    fn memory(&self) -> Result<Vec<Memory>, String> {
        // SAFETY: plain data, for which zeros are valid.
        let mut infos = vec![unsafe { std::mem::zeroed::<DeviceInfo>() }; MAX_DEVICES];
        let mut count = 0;
        // SAFETY: the pointers are valid, and the size is that of the list.
        check(unsafe {
            (self.get_devices)(
                &MEMORY,
                MAX_DEVICES as c_int,
                infos.as_mut_ptr(),
                &mut count,
            )
        })?;
        infos.truncate(count.max(0) as usize);
        let mut found = vec![];
        for info in infos.iter().filter(|info| info.kind == MEMORY) {
            let mut lights = vec![Position::default(); MAX_LIGHTS];
            let mut count = 0;
            // SAFETY: as above. The SDK ends the name with a zero.
            check(unsafe {
                (self.get_positions)(
                    info.id.as_ptr(),
                    MAX_LIGHTS as c_int,
                    lights.as_mut_ptr(),
                    &mut count,
                )
            })?;
            lights.truncate(count.max(0) as usize);
            found.push(Memory {
                id: info.id,
                model: text(&info.model),
                spots: spots(&lights),
                lights: lights.iter().map(|light| light.id).collect(),
            });
        }
        found.retain(|memory| !memory.lights.is_empty());
        Ok(found)
    }

    fn show(&self, memory: &Memory, lighting: Lighting, seconds: f32) -> Result<(), String> {
        let lights = memory.lights.iter().zip(&memory.spots);
        let colors: Vec<_> = lights
            .map(|(id, spot)| Color {
                id: *id,
                rgb: color_at(lighting, spot, seconds).0,
                alpha: 255,
            })
            .collect();
        // SAFETY: the pointers are valid, and the size is that of the list.
        check(unsafe {
            (self.set_colors)(memory.id.as_ptr(), colors.len() as c_int, colors.as_ptr())
        })
    }
}

fn find(module: HMODULE, name: PCSTR) -> Result<*const c_void, String> {
    // SAFETY: the module is loaded, and the name ends with a zero.
    unsafe { GetProcAddress(module, name) }
        .map(|function| function as *const c_void)
        .ok_or_else(|| "Corsair's SDK could not be loaded: unknown version".into())
}

fn text(id: &Id) -> String {
    let bytes = id.map(|c| c as u8);
    CStr::from_bytes_until_nul(&bytes)
        .map(|text| text.to_string_lossy().trim().into())
        .unwrap_or_default()
}

struct Memory {
    id: Id,
    model: String,
    lights: Vec<u32>,
    spots: Vec<Spot>,
}

/// The modules stand next to each other, with their lights in a row.
fn spots(lights: &[Position]) -> Vec<Spot> {
    let places = |value: fn(&Position) -> f64| {
        let mut all: Vec<_> = lights.iter().map(value).collect();
        all.sort_by(f64::total_cmp);
        all.dedup();
        all
    };
    let (columns, rows) = (places(|l| l.x), places(|l| l.y));
    let index = |all: &[f64], value: f64| all.iter().position(|v| *v == value).unwrap_or(0) as f32;
    let share = |index: f32, count: usize| index / (count.max(2) - 1) as f32;
    lights
        .iter()
        .enumerate()
        .map(|(number, light)| {
            let (column, row) = (index(&columns, light.x), index(&rows, light.y));
            Spot {
                x: share(column, columns.len()),
                y: share(row, rows.len()),
                column,
                row,
                columns: columns.len() as f32,
                rows: rows.len() as f32,
                index: number,
                count: lights.len(),
            }
        })
        .collect()
}

fn is_genuine(library: &[u8]) -> bool {
    let checksum: String = Sha256::digest(library)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    checksum == CHECKSUM
}

fn unpack(archive: Vec<u8>) -> Option<Vec<u8>> {
    let mut archive = ZipArchive::new(Cursor::new(archive)).ok()?;
    let file = archive.by_name(IN_ARCHIVE).ok()?;
    let mut library = vec![];
    file.take(MAX_DOWNLOAD as u64)
        .read_to_end(&mut library)
        .ok()?;
    is_genuine(&library).then_some(library)
}

/// The library in `folder`, downloaded if needed.
fn library(folder: &Path) -> Result<PathBuf, String> {
    let path = folder.join(LIBRARY);
    if fs::read(&path).is_ok_and(|library| is_genuine(&library)) {
        return Ok(path);
    }
    log::info!("memory: downloading Corsair's SDK");
    let archive = http::bytes("github.com", DOWNLOAD, MAX_DOWNLOAD)?;
    let library = unpack(archive).ok_or("The download of Corsair's SDK is not the known file")?;
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(&path, library))
        .map_err(|e| format!("Corsair's SDK could not be saved: {e}"))?;
    Ok(path)
}

fn icue_is_running() -> bool {
    fs::read_dir(r"\\.\pipe\")
        .is_ok_and(|mut pipes| pipes.any(|pipe| pipe.is_ok_and(|p| p.file_name() == PIPE)))
}

#[derive(Default)]
struct State {
    /// The name of the memory while iCUE offers it.
    model: Option<String>,
    lighting: Option<Lighting>,
    changed: bool,
    refused: bool,
    problem: Option<String>,
    stopping: bool,
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

/// Uses the SDK, on a thread of its own.
fn run(state: &Mutex<State>, folder: &Path, found: impl FnOnce() + Send + 'static) {
    let mut found = Some(found);
    let mut sdk: Option<Sdk> = None;
    let mut memory: Vec<Memory> = vec![];
    let mut started = Instant::now();
    loop {
        if lock(state).stopping {
            if let Some(sdk) = &sdk {
                // SAFETY: has no arguments. iCUE shows its own colors again.
                unsafe { (sdk.disconnect)() };
            }
            return;
        }
        let Some(connected) = &sdk else {
            let mut pause = SEARCH;
            if icue_is_running() {
                match library(folder).and_then(|library| Sdk::connect(&library)) {
                    Ok(loaded) => {
                        sdk = Some(loaded);
                        pause = IDLE;
                    }
                    Err(problem) => {
                        log::warn!("memory: {problem}");
                        lock(state).problem = Some(problem);
                        pause = RETRY;
                    }
                }
            }
            thread::park_timeout(pause);
            continue;
        };
        let sdk = connected;
        let session = SESSION.load(Ordering::Acquire);
        if session != CONNECTED {
            memory.clear();
            {
                let mut state = lock(state);
                state.model = None;
                // It tries again and again.
                if session != CONNECTING {
                    state.refused = session == REFUSED;
                }
                state.problem = None;
            }
            thread::park_timeout(IDLE);
            continue;
        }
        if memory.is_empty() {
            // iCUE lists its devices a moment after it has answered.
            memory = sdk
                .memory()
                .inspect_err(|e| log::warn!("memory: {e}"))
                .unwrap_or_default();
            let mut state = lock(state);
            state.refused = false;
            state.model = memory.first().map(|memory| memory.model.clone());
            state.changed = true;
            if let Some(model) = &state.model {
                let lights: usize = memory.iter().map(|memory| memory.lights.len()).sum();
                log::info!("memory: {model}, {lights} lights");
                if let Some(found) = found.take()
                    && state.lighting.is_none()
                {
                    thread::spawn(found);
                }
            } else {
                drop(state);
                thread::park_timeout(SEARCH);
                continue;
            }
        }
        let (lighting, changed) = {
            let mut state = lock(state);
            (state.lighting, std::mem::take(&mut state.changed))
        };
        if changed {
            started = Instant::now();
        }
        let frame = Instant::now();
        let mut pause = IDLE;
        if let Some(lighting) = lighting
            && (changed || is_moving(lighting))
        {
            let seconds = started.elapsed().as_secs_f32();
            let result = memory
                .iter()
                .try_for_each(|memory| sdk.show(memory, lighting, seconds));
            if is_moving(lighting) {
                pause = FRAME.saturating_sub(frame.elapsed());
            }
            if let Err(problem) = &result {
                log::warn!("memory: {problem}");
                // The memory may have changed, so it is looked for again.
                memory.clear();
                pause = SEARCH;
            }
            lock(state).problem = result.err();
        }
        thread::park_timeout(pause);
    }
}

pub struct IcueMemoryAdapter {
    state: Arc<Mutex<State>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl IcueMemoryAdapter {
    /// The SDK is kept in `folder`. Without iCUE nothing is downloaded. `found`
    /// is called when the memory is found for the first time and has no color
    /// yet, because iCUE can start later than this app.
    pub fn start(folder: PathBuf, found: impl FnOnce() + Send + 'static) -> Self {
        let state = Arc::<Mutex<State>>::default();
        let shared = state.clone();
        let thread = thread::spawn(move || run(&shared, &folder, found));
        Self {
            state,
            thread: Mutex::new(Some(thread)),
        }
    }

    fn wake(&self) {
        let thread = self.thread.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(thread) = &*thread {
            thread.thread().unpark();
        }
    }
}

impl DeviceAdapter for IcueMemoryAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let state = lock(&self.state);
        let (integration, message) = if state.refused {
            let message = "iCUE does not let other programs change colors. Turn on its SDK in the settings of iCUE.";
            (IntegrationState::Error, Some(message.into()))
        } else if let Some(problem) = &state.problem {
            (IntegrationState::Error, Some(problem.clone()))
        } else if state.model.is_none() {
            let message = "Start iCUE to change the color of the memory.";
            (IntegrationState::Disconnected, Some(message.into()))
        } else {
            (IntegrationState::Connected, None)
        };
        let model = state.model.as_ref();
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "Memory via iCUE".into(),
                state: integration,
                message,
            },
            devices: model
                .map(|model| to_device(model, state.lighting))
                .into_iter()
                .collect(),
        }
    }

    fn apply(
        &self,
        device_id: &str,
        zone: Option<usize>,
        lighting: Lighting,
    ) -> Result<(), String> {
        if device_id != DEVICE_ID || zone.is_some() {
            return Err("This memory module does not exist".into());
        }
        if let Lighting::Effect { effect, .. } = lighting
            && !EFFECTS.iter().any(|(e, _)| *e == effect)
        {
            return Err(format!("The memory has no {} effect", effect.name()));
        }
        {
            let mut state = lock(&self.state);
            // At the start of Windows iCUE can be later than this app.
            state.lighting = Some(lighting);
            state.changed = true;
            if state.model.is_none() {
                return Err("Start iCUE to change the color of the memory.".into());
            }
        }
        self.wake();
        Ok(())
    }

    fn stop(&self) {
        lock(&self.state).stopping = true;
        self.wake();
        let thread = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

fn to_device(model: &str, lighting: Option<Lighting>) -> Device {
    let (color, brightness, effect) = match lighting {
        None => (None, 100, None),
        Some(Lighting::Off) => (Some(Rgb([0; 3])), 100, None),
        Some(Lighting::Static { color, brightness }) => (Some(color), brightness, None),
        Some(Lighting::Effect {
            effect,
            color,
            brightness,
            speed,
        }) => {
            let info = effects().find(|info| info.effect == effect);
            let active = info.map(|info| ActiveEffect::new(&info, color, speed));
            (None, brightness, active)
        }
    };
    Device {
        id: DEVICE_ID.into(),
        integration_id: ID.into(),
        name: format!("Corsair {model}"),
        vendor: "via iCUE".into(),
        kind: DeviceKind::Memory,
        active_mode: None,
        color,
        supports_color: true,
        supports_zones: false,
        brightness,
        effect,
        effects: effects().collect(),
        zones: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As iCUE describes four modules with ten lights each.
    fn lights() -> Vec<Position> {
        (0..40)
            .map(|index| Position {
                id: 0x80001 + index,
                x: f64::from(108 + index / 10 * 16),
                y: 132.8 - f64::from(index % 10) * 14.4,
            })
            .collect()
    }

    #[test]
    fn places_the_lights_of_the_modules() {
        let spots = spots(&lights());
        let place = |index: usize| (spots[index].x, spots[index].y);
        assert_eq!((spots[0].columns, spots[0].rows), (4.0, 10.0));
        assert_eq!((place(0), place(9)), ((0.0, 1.0), (0.0, 0.0)));
        assert_eq!((place(30), place(39)), ((1.0, 1.0), (1.0, 0.0)));
        assert_eq!(super::spots(&[Position::default()])[0].x, 0.0);
    }

    #[test]
    fn matches_the_header_of_the_sdk() {
        assert_eq!(size_of::<DeviceInfo>(), 396);
        assert_eq!(size_of::<Position>(), 24);
        assert_eq!(size_of::<Color>(), 8);
    }

    #[test]
    fn effects_change_over_time() {
        let spots = spots(&lights());
        for (effect, _) in EFFECTS {
            let lighting = Lighting::Effect {
                effect,
                color: Rgb([255, 0, 0]),
                brightness: 100,
                speed: 50,
            };
            let frame = |seconds| -> Vec<_> {
                let colors = spots.iter().map(|spot| color_at(lighting, spot, seconds));
                colors.collect()
            };
            let start = frame(0.0);
            assert!(
                [0.4, 0.8, 1.7].iter().any(|t| frame(*t) != start),
                "{effect:?}"
            );
        }
    }

    #[test]
    fn keeps_a_color_for_icue_that_starts_later() {
        let adapter = IcueMemoryAdapter {
            state: Arc::default(),
            thread: Mutex::new(None),
        };
        let red = Lighting::Static {
            color: Rgb([255, 0, 0]),
            brightness: 100,
        };
        assert!(adapter.apply(DEVICE_ID, None, red).is_err());
        assert_eq!(lock(&adapter.state).lighting, Some(red));
        assert!(adapter.snapshot().devices.is_empty());
        lock(&adapter.state).model = Some("VENGEANCE RGB PRO".into());
        adapter.apply(DEVICE_ID, None, red).unwrap();
        let device = adapter.snapshot().devices.remove(0);
        assert_eq!(device.name, "Corsair VENGEANCE RGB PRO");
        assert_eq!(device.color, Some(Rgb([255, 0, 0])));
    }

    #[test]
    #[ignore = "downloads Corsair's SDK"]
    fn real_sdk_loads() {
        let folder = tempfile::tempdir().unwrap();
        let path = library(folder.path()).unwrap();
        println!("iCUE is running: {}", icue_is_running());
        let sdk = Sdk::connect(&path).unwrap();
        thread::sleep(Duration::from_secs(3));
        println!("session {}", SESSION.load(Ordering::Acquire));
        println!("memory: {:?}", sdk.memory().map(|memory| memory.len()));
        // SAFETY: has no arguments.
        unsafe { (sdk.disconnect)() };
        // The library is still in use, so the folder cannot be deleted.
        let _ = folder.keep();
    }

    #[test]
    #[ignore = "needs iCUE and its memory, and changes the color"]
    fn real_memory_shows_effects() {
        let folder = tempfile::tempdir().unwrap().keep();
        let adapter = IcueMemoryAdapter::start(folder, || ());
        thread::sleep(Duration::from_secs(20));
        println!("{:?}", adapter.snapshot());
        for (effect, _) in EFFECTS {
            println!("{effect:?}");
            let lighting = Lighting::Effect {
                effect,
                color: Rgb([0, 160, 255]),
                brightness: 100,
                speed: 50,
            };
            adapter.apply(DEVICE_ID, None, lighting).unwrap();
            thread::sleep(Duration::from_secs(5));
        }
        println!("{:?}", adapter.snapshot().integration);
        adapter.stop();
    }
}
