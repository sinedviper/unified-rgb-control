//! The part of MSI Center that controls the fans.
//!
//! Its service `CC_Engine_x64.exe` takes commands as UTF-16 text through a named
//! pipe that only administrators can open, and answers `Success`. The curves
//! that were set in MSI Center itself stay stored in the registry. None of this
//! is documented, so anything unexpected is refused. See "Fans" in
//! DEVELOPMENT_PLAN.md.

use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    os::windows::fs::OpenOptionsExt,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use serde::Deserialize;
use windows::Win32::{Foundation::ERROR_PIPE_BUSY, Storage::FileSystem::SECURITY_IDENTIFICATION};
use winreg::{
    RegKey,
    enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY},
};

use super::curve::{self, Curve, Curves, HEADERS, Point};

const PIPE: &str = r"\\.\pipe\MSI_CC_Engine";
const SETTINGS: &str = r"SOFTWARE\MSI\MSI Center\Component\Engine\CW_Data";
const BOARDS: [&str; 1] = ["PRO B850M-A WIFI PZ (MS-7E78)"];
const BUSY_TIMEOUT: Duration = Duration::from_secs(2);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(10);

pub fn is_supported() -> bool {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"HARDWARE\DESCRIPTION\System\BIOS")
        .and_then(|key| key.get_value::<String, _>("BaseBoardProduct"))
        .is_ok_and(|name| BOARDS.contains(&&*name))
}

/// Needs administrator rights. The caller has checked the curves.
pub fn set(curves: &Curves) -> Result<(), String> {
    for (header, curve) in HEADERS.iter().zip(curves) {
        let answer = ask(command(header.id, curve))?;
        if answer != "Success" {
            return Err(format!("MSI Center refused to change {}", header.name));
        }
    }
    Ok(())
}

/// Makes its service measure, as its window does when it opens.
pub fn start_sensors() -> Result<(), String> {
    ask("DC_Launch".into()).map(|_| ())
}

pub fn stop_sensors() -> Result<(), String> {
    ask("DC_Close".into()).map(|_| ())
}

fn command(id: u8, curve: &Curve) -> String {
    let points = curve.map(|p| format!("{};{};", p.temperature, p.speed));
    format!("SetSmartFAN;{id};{}", points.concat())
}

fn ask(command: String) -> Result<String, String> {
    let (sender, receiver) = mpsc::channel();
    // Reading from a pipe has no timeout of its own.
    thread::spawn(move || {
        let _ = sender.send(exchange(&command));
    });
    receiver
        .recv_timeout(ANSWER_TIMEOUT)
        .map_err(|_| "MSI Center did not answer")?
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => "The service of MSI Center is not running".into(),
            _ => format!("MSI Center could not be reached: {error}"),
        })
}

fn exchange(command: &str) -> io::Result<String> {
    let mut pipe = open()?;
    let bytes: Vec<u8> = command.encode_utf16().flat_map(u16::to_le_bytes).collect();
    pipe.write_all(&bytes)?;
    let mut answer = [0; 1024];
    let length = pipe.read(&mut answer)?;
    let (units, _) = answer[..length].as_chunks();
    let units: Vec<u16> = units.iter().copied().map(u16::from_le_bytes).collect();
    let answer = String::from_utf16_lossy(&units);
    Ok(answer.trim_end_matches('\0').to_owned())
}

fn open() -> io::Result<File> {
    let start = Instant::now();
    loop {
        let result = OpenOptions::new()
            .read(true)
            .write(true)
            // Whoever is at the other end must not act as this service.
            .security_qos_flags(SECURITY_IDENTIFICATION.0)
            .open(PIPE);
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

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Board {
    model: String,
    profile: usize,
    content: Vec<Content>,
}

#[derive(Deserialize)]
struct Content {
    #[serde(rename = "SmartFAN_Info")]
    fans: Vec<Levels>,
}

#[derive(Deserialize)]
struct Levels {
    #[serde(rename = "Level_T")]
    temperatures: String,
    #[serde(rename = "Level_D")]
    speeds: String,
}

/// The curves the user has set in MSI Center.
pub fn stored_curves() -> Option<Curves> {
    let json: String = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(SETTINGS, KEY_READ | KEY_WOW64_32KEY)
        .and_then(|key| key.get_value("PC"))
        .ok()?;
    parse(&json)
}

fn parse(json: &str) -> Option<Curves> {
    let boards: Vec<Board> = serde_json::from_str(json).ok()?;
    let board = boards
        .into_iter()
        .find(|board| BOARDS.iter().any(|name| name.starts_with(&board.model)))?;
    let fans = &board.content.get(board.profile)?.fans;
    let curves: Vec<Curve> = fans.iter().take(HEADERS.len()).map_while(levels).collect();
    let curves = curves.try_into().ok()?;
    curve::check(&curves).ok().map(|()| curves)
}

fn levels(levels: &Levels) -> Option<Curve> {
    let temperatures = BASE64_STANDARD.decode(&levels.temperatures).ok()?;
    let speeds = BASE64_STANDARD.decode(&levels.speeds).ok()?;
    let points: Vec<_> = temperatures
        .into_iter()
        .zip(speeds)
        .take(4)
        .map(|(temperature, speed)| Point { temperature, speed })
        .collect();
    points.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::{super::curve::tests::USERS, *};

    #[test]
    fn writes_commands_like_msi_center() {
        assert_eq!(
            command(4, &USERS[2]),
            "SetSmartFAN;4;40;30;57;40;70;59;90;89;"
        );
    }

    #[test]
    fn reads_the_settings_of_msi_center() {
        let fan = |t: &str, d: &str| format!(r#"{{"Level_T":"{t}","Level_D":"{d}"}}"#);
        let fans = [
            fan("AC1BUFBQUFBQUA==", "FCNGZGRkZGRkZA=="),
            fan("PEZQXFpaWlpaWg==", "O0ZQZGRkZGRkZA=="),
            fan("KDlGWlVVVVVVVQ==", "Hig7WWRkZGRkZA=="),
            fan("KDdGVVVVVVVVVQ==", "MkZaZGRkZGRkZA=="),
            fan("KDxGWlVVVVVVVQ==", "Hik7ZGRkZGRkZA=="),
            fan("AAAAAAAAAAAAAA==", "AAAAAAAAAAAAAA=="),
        ]
        .join(",");
        let json = |model: &str, profile: u8| {
            format!(
                r#"[{{"Model":"{model}","Profile":{profile},"Content":[{{"CurMode":[2],"SmartFAN_Info":[{fans}]}}]}}]"#
            )
        };
        assert_eq!(parse(&json("PRO B850M-A WIFI PZ", 0)), Some(USERS));
        assert_eq!(parse(&json("PRO B850M-A WIFI PZ", 1)), None);
        assert_eq!(parse(&json("Another board", 0)), None);
        assert_eq!(parse("[]"), None);
    }

    #[test]
    #[ignore = "needs MSI Center"]
    fn reads_the_curves_of_this_pc() {
        println!("{:#?}", stored_curves().unwrap());
    }
}
