//! A small Windows service, because the programs of the makers only listen to administrators.
//!
//! It is this program again, started with another argument, from a folder only
//! administrators can change. It takes nothing but curves that pass
//! `curve::check`, so other programs cannot do harm through it.

use std::{
    env,
    ffi::{OsStr, OsString},
    fs, io,
    path::{Path, PathBuf},
    process,
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_CANCELLED},
        System::{
            Com::CoTaskMemFree,
            Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
        },
        UI::{
            Shell::{
                FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS,
                SHELLEXECUTEINFOW, SHGetKnownFolderPath, ShellExecuteExW,
            },
            WindowsAndMessaging::SW_HIDE,
        },
    },
    core::{GUID, HSTRING, PCWSTR, w},
};
use windows_service::{
    define_windows_service,
    service::{
        Service, ServiceAccess, ServiceControl, ServiceControlAccept, ServiceErrorControl,
        ServiceExitCode, ServiceInfo, ServiceStartType, ServiceState, ServiceStatus, ServiceType,
    },
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher,
    service_manager::{ServiceManager, ServiceManagerAccess},
};
use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

use super::{
    board::{Maker, board},
    curve, gigabyte, msi,
    pipe::{self, Request},
    sensors::{self, Sensors},
};

const SERVICE: &str = "UnifiedRgbFanHelper";
const DISPLAY_NAME: &str = "Unified RGB Control Fan Helper";
const DESCRIPTION: &str =
    "Passes fan curves from Unified RGB Control on to the program of the motherboard.";
const FOLDER: &str = "Unified RGB Control Fan Helper";
const FILE: &str = "fan-helper.exe";

const RUN: &str = "--fan-helper";
const INSTALL: &str = "--install-fan-helper";
const REMOVE: &str = "--remove-fan-helper";

const STOP_TIMEOUT: Duration = Duration::from_secs(15);

/// Returns whether this process is not the app itself.
pub fn run_from_arguments() -> bool {
    let argument = env::args().nth(1);
    let result = match argument.as_deref() {
        Some(RUN) => service_dispatcher::start(SERVICE, ffi_main).map_err(|e| e.to_string()),
        Some(INSTALL) => install().map_err(|e| e.to_string()),
        Some(REMOVE) => remove().map_err(|e| e.to_string()),
        _ => return false,
    };
    process::exit(i32::from(result.is_err()));
}

define_windows_service!(ffi_main, service_main);

fn service_main(_: Vec<OsString>) {
    let handler = |control| match control {
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        ServiceControl::Stop => {
            // The fans keep their curves.
            thread::spawn(|| {
                thread::sleep(Duration::from_millis(100));
                match board().map(|board| board.maker) {
                    Some(Maker::Msi) => sensors::stop(),
                    Some(Maker::Gigabyte) => gigabyte::stop(),
                    None => {}
                }
                process::exit(0);
            });
            ServiceControlHandlerResult::NoError
        }
        _ => ServiceControlHandlerResult::NotImplemented,
    };
    let Ok(status) = service_control_handler::register(SERVICE, handler) else {
        return;
    };
    let report = |state, code| {
        let _ = status.set_service_status(ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: state,
            controls_accepted: ServiceControlAccept::STOP,
            exit_code: ServiceExitCode::Win32(code),
            checkpoint: 0,
            wait_hint: Duration::ZERO,
            process_id: None,
        });
    };
    report(ServiceState::Running, 0);
    match board().map(|board| board.maker) {
        Some(Maker::Msi) => drop(thread::spawn(sensors::watch)),
        Some(Maker::Gigabyte) => drop(thread::spawn(gigabyte::watch)),
        None => {}
    }
    let one_at_a_time = Mutex::new(());
    let result = pipe::serve(pipe::NAME, pipe::ACCESS, move |request| {
        let _guard = one_at_a_time.lock().unwrap_or_else(|e| e.into_inner());
        handle(request)
    });
    let code = result.err().and_then(|e| e.raw_os_error()).unwrap_or(1);
    report(ServiceState::Stopped, code as u32);
}

fn handle(request: Request) -> Result<Option<Sensors>, String> {
    let board = board().ok_or("The fans of this motherboard are not supported")?;
    match (request, board.maker) {
        (Request::Status, _) => Ok(None),
        (Request::Sensors, Maker::Msi) => sensors::read(),
        (Request::Sensors, Maker::Gigabyte) => gigabyte::sensors().map(Some),
        (Request::Set { curves }, maker) => {
            curve::check(board.headers, &curves)?;
            match maker {
                Maker::Msi => msi::set(&curves),
                Maker::Gigabyte => gigabyte::set(&curves),
            }
            .map(|()| None)
        }
        (Request::Restore, Maker::Msi) => Err("Not needed for this motherboard".into()),
        (Request::Restore, Maker::Gigabyte) => gigabyte::restore().map(|()| None),
    }
}

type Result2<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// Not from the environment, which other programs of the user can change.
pub fn known_folder(id: &GUID) -> Result2<PathBuf> {
    // SAFETY: the text is copied before it is freed.
    let folder = unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        text?
    };
    Ok(folder.into())
}

/// Only administrators can change what is in it.
pub fn folder() -> Result2<PathBuf> {
    Ok(known_folder(&FOLDERID_ProgramFiles)?.join(FOLDER))
}

/// Also updates an older helper. Needs administrator rights.
fn install() -> Result2 {
    let folder = folder()?;
    let file = folder.join(FILE);
    let manager = ServiceManager::local_computer(
        None::<&str>,
        ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE,
    )?;
    let access = ServiceAccess::QUERY_STATUS
        | ServiceAccess::START
        | ServiceAccess::STOP
        | ServiceAccess::CHANGE_CONFIG;
    let existing = manager.open_service(SERVICE, access).ok();
    if let Some(service) = &existing {
        stop(service)?;
    }
    fs::create_dir_all(&folder)?;
    copy(&env::current_exe()?, &file)?;
    if board().is_some_and(|board| board.maker == Maker::Gigabyte) {
        fs::write(folder.join(gigabyte::SCRIPT_FILE), gigabyte::SCRIPT)?;
    }
    let info = ServiceInfo {
        name: SERVICE.into(),
        display_name: DISPLAY_NAME.into(),
        service_type: ServiceType::OWN_PROCESS,
        start_type: ServiceStartType::AutoStart,
        error_control: ServiceErrorControl::Normal,
        executable_path: file,
        launch_arguments: vec![RUN.into()],
        dependencies: vec![],
        account_name: None,
        account_password: None,
    };
    let service = match existing {
        Some(service) => {
            service.change_config(&info)?;
            service
        }
        None => manager.create_service(&info, access)?,
    };
    service.set_description(DESCRIPTION)?;
    service.start::<&OsStr>(&[])?;
    wait_for(&service, ServiceState::Running)
}

/// The file stays locked for a moment after the service has stopped.
fn copy(from: &Path, to: &Path) -> io::Result<()> {
    let start = Instant::now();
    loop {
        match fs::copy(from, to) {
            Err(_) if start.elapsed() < STOP_TIMEOUT => thread::sleep(Duration::from_millis(200)),
            result => return result.map(|_| ()),
        }
    }
}

fn remove() -> Result2 {
    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)?;
    let access = ServiceAccess::QUERY_STATUS | ServiceAccess::STOP | ServiceAccess::DELETE;
    let service = manager.open_service(SERVICE, access)?;
    stop(&service)?;
    service.delete()?;
    let (folder, start) = (folder()?, Instant::now());
    while folder.exists() && fs::remove_dir_all(&folder).is_err() {
        if start.elapsed() > STOP_TIMEOUT {
            return Err("the folder could not be removed".into());
        }
        thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}

fn stop(service: &Service) -> Result2 {
    if service.query_status()?.current_state != ServiceState::Stopped {
        // Fails if it stops by itself right now.
        let _ = service.stop();
    }
    wait_for(service, ServiceState::Stopped)
}

fn wait_for(service: &Service, state: ServiceState) -> Result2 {
    let start = Instant::now();
    while service.query_status()?.current_state != state {
        if start.elapsed() > STOP_TIMEOUT {
            return Err("the service did not react".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

pub fn is_installed() -> bool {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(format!(r"SYSTEM\CurrentControlSet\Services\{SERVICE}"))
        .is_ok()
}

/// Shows the administrator prompt of Windows and waits for the result.
pub fn set_installed(install: bool) -> Result<(), String> {
    let failed = "The fan helper could not be changed";
    let file = env::current_exe().map_err(|e| format!("{failed}: {e}"))?;
    let file = HSTRING::from(file.as_path());
    let argument = HSTRING::from(if install { INSTALL } else { REMOVE });
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(argument.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    let mut code = 1;
    // SAFETY: the texts outlive the call, and the handle is closed once.
    unsafe {
        ShellExecuteExW(&mut info).map_err(|error| {
            if error.code() == ERROR_CANCELLED.to_hresult() {
                "The permission was not given".into()
            } else {
                format!("{failed}: {error}")
            }
        })?;
        WaitForSingleObject(info.hProcess, INFINITE);
        let _ = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
    }
    if code == 0 {
        Ok(())
    } else {
        Err(failed.into())
    }
}
