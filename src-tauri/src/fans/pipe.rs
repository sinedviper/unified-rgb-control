//! The connection between the app and its helper: one line of JSON each way.

use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    os::windows::{fs::OpenOptionsExt, io::FromRawHandle},
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use windows::{
    Win32::{
        Foundation::{
            CloseHandle, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, HANDLE, HLOCAL,
            INVALID_HANDLE_VALUE, LocalFree,
        },
        Security::{
            Authorization::{
                ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
            },
            PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES,
        },
        Storage::FileSystem::{
            FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAGS_AND_ATTRIBUTES, PIPE_ACCESS_DUPLEX,
            SECURITY_IDENTIFICATION,
        },
        System::Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_TYPE_BYTE, PIPE_WAIT,
        },
    },
    core::HSTRING,
};

use super::{curve::Curves, sensors::Sensors};

pub const NAME: &str = r"\\.\pipe\unified-rgb-control-fans";
/// Raised when the helper changes, so that the app can ask to update it. Not
/// for Gigabyte's part, as nothing changed for those who already have a helper.
pub const VERSION: u32 = 2;
/// The system and administrators may do everything. Users of this PC may only
/// read and write, not add pipes of the same name.
pub const ACCESS: &str = "D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;0x12019b;;;IU)";
const CLIENT_ACCESS: u32 = 0x0012_019b;
const MAX_CONNECTIONS: u32 = 8;
const MAX_LINE: u64 = 16 * 1024;
const BUSY_TIMEOUT: Duration = Duration::from_secs(2);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Request {
    Status,
    Set {
        curves: Curves,
    },
    /// Back to the curves of Gigabyte. The app knows those of MSI itself.
    Restore,
    Sensors,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Answer {
    pub version: u32,
    pub error: Option<String>,
    /// Only for `Request::Sensors`, and only once there are values.
    pub sensors: Option<Sensors>,
}

/// Runs until the process ends. Fails if another program has the pipe.
pub fn serve(
    name: &str,
    access: &str,
    handler: impl Fn(Request) -> Result<Option<Sensors>, String> + Send + Sync + 'static,
) -> io::Result<()> {
    let handler = Arc::new(handler);
    let access = Access::parse(access)?;
    let mut next = create(name, &access, true)?;
    loop {
        // SAFETY: the handle is a pipe that is still open.
        let result = unsafe { ConnectNamedPipe(next, None) };
        if result.is_ok_and_connected() {
            // SAFETY: nothing else uses or closes the handle.
            let pipe = unsafe { File::from_raw_handle(next.0) };
            let handler = handler.clone();
            thread::spawn(move || {
                if let Err(error) = answer(pipe, &*handler) {
                    log::warn!("fan helper: {error}");
                }
            });
        } else {
            // SAFETY: the handle is not used afterwards.
            let _ = unsafe { CloseHandle(next) };
        }
        next = loop {
            match create(name, &access, false) {
                Ok(pipe) => break pipe,
                // All of them are in use.
                Err(_) => thread::sleep(Duration::from_millis(100)),
            }
        };
    }
}

trait Connected {
    fn is_ok_and_connected(&self) -> bool;
}

impl Connected for windows::core::Result<()> {
    /// It is an error if the client was faster, but a good one.
    fn is_ok_and_connected(&self) -> bool {
        match self {
            Ok(()) => true,
            Err(error) => error.code() == ERROR_PIPE_CONNECTED.to_hresult(),
        }
    }
}

fn answer(
    pipe: File,
    handler: &dyn Fn(Request) -> Result<Option<Sensors>, String>,
) -> io::Result<()> {
    let request = read_line(&pipe)?;
    let (sensors, error) = match handler(request) {
        Ok(sensors) => (sensors, None),
        Err(error) => (None, Some(error)),
    };
    let answer = Answer {
        version: VERSION,
        error,
        sensors,
    };
    write_line(&pipe, &answer)?;
    // Waits until the client has read it.
    pipe.sync_all()
}

fn read_line<T: DeserializeOwned>(pipe: &File) -> io::Result<T> {
    let mut line = String::new();
    BufReader::new(pipe.take(MAX_LINE)).read_line(&mut line)?;
    Ok(serde_json::from_str(&line)?)
}

fn write_line(mut pipe: &File, value: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    pipe.write_all(&line)
}

struct Access(PSECURITY_DESCRIPTOR);

impl Access {
    fn parse(text: &str) -> io::Result<Self> {
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: Windows allocates the descriptor, which `drop` frees.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                &HSTRING::from(text),
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )
        }?;
        Ok(Self(descriptor))
    }
}

impl Drop for Access {
    fn drop(&mut self) {
        // SAFETY: allocated by Windows with `LocalAlloc`, and not used anymore.
        unsafe { LocalFree(Some(HLOCAL(self.0.0))) };
    }
}

fn create(name: &str, access: &Access, is_first: bool) -> io::Result<HANDLE> {
    let attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: access.0.0,
        bInheritHandle: false.into(),
    };
    let first = if is_first {
        FILE_FLAG_FIRST_PIPE_INSTANCE
    } else {
        FILE_FLAGS_AND_ATTRIBUTES(0)
    };
    // SAFETY: the name and the attributes outlive the call.
    let pipe = unsafe {
        CreateNamedPipeW(
            &HSTRING::from(name),
            PIPE_ACCESS_DUPLEX | first,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            MAX_CONNECTIONS,
            4096,
            4096,
            0,
            Some(&attributes),
        )
    };
    if pipe == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    Ok(pipe)
}

/// Asks the helper.
pub fn ask(name: &str, request: Request) -> io::Result<Answer> {
    let pipe = open(name)?;
    let (sender, receiver) = mpsc::channel();
    // Reading from a pipe has no timeout of its own.
    thread::spawn(move || {
        let answer = write_line(&pipe, &request).and_then(|()| read_line(&pipe));
        let _ = sender.send(answer);
    });
    receiver
        .recv_timeout(ANSWER_TIMEOUT)
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
}

fn open(name: &str) -> io::Result<File> {
    let start = Instant::now();
    loop {
        let result = OpenOptions::new()
            .access_mode(CLIENT_ACCESS)
            .security_qos_flags(SECURITY_IDENTIFICATION.0)
            .open(name);
        match result {
            Err(error)
                if error.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32)
                    && start.elapsed() < BUSY_TIMEOUT =>
            {
                thread::sleep(Duration::from_millis(20));
            }
            result => return result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::curve::tests::USERS, *};

    fn sensors() -> Sensors {
        Sensors {
            cpu_temperature: Some(50),
            speeds: vec![0, 3108, 857, 0, 854],
        }
    }

    #[test]
    fn app_and_helper_understand_each_other() {
        let name = format!(r"\\.\pipe\unified-rgb-control-test-{}", std::process::id());
        // The test itself is no administrator, so everyone may add pipes.
        let served = name.clone();
        thread::spawn(move || {
            serve(&served, "D:P(A;;GA;;;WD)", |request| match request {
                Request::Status | Request::Restore => Ok(None),
                Request::Sensors => Ok(Some(sensors())),
                Request::Set { curves } if curves == USERS => Err("as expected".into()),
                Request::Set { .. } => Err("other curves arrived".into()),
            })
            .unwrap();
        });
        let start = Instant::now();
        while open(&name).is_err() && start.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(10));
        }
        for _ in 0..20 {
            let answer = ask(&name, Request::Status).unwrap();
            assert_eq!((answer.version, answer.error), (VERSION, None));
        }
        let answer = ask(
            &name,
            Request::Set {
                curves: USERS.to_vec(),
            },
        )
        .unwrap();
        assert_eq!(answer.error.as_deref(), Some("as expected"));
        let answer = ask(&name, Request::Sensors).unwrap();
        assert_eq!(answer.sensors, Some(sensors()));
        // Nonsense only ends that connection.
        let mut pipe = open(&name).unwrap();
        pipe.write_all(b"nonsense\n").unwrap();
        assert_eq!(pipe.read(&mut [0; 8]).unwrap_or(0), 0);
        assert!(ask(&name, Request::Status).is_ok());
        // The name cannot be taken over.
        assert!(serve(&name, "D:P(A;;GA;;;WD)", |_| Ok(None)).is_err());
    }

    #[test]
    fn real_access_rules_are_valid() {
        Access::parse(ACCESS).unwrap();
    }
}
