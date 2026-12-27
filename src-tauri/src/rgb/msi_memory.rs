//! Memory lighting through the MSI Center service.
//!
//! The service keeps the lighting of every device in the registry value
//! `SettingData`. When that value changes while `ML_UI_Apply` is `True`, it
//! applies the entries whose numbers `SyncStatus` lists before the `|`, and sets
//! `ML_UI_Apply` back to `False`. Only the memory is selected and changed here;
//! the service itself talks to the modules. This is not a documented interface,
//! so anything unexpected is refused. See "RAM" in DEVELOPMENT_PLAN.md.

use std::{
    io,
    os::windows::process::CommandExt,
    process::Command,
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
use winreg::{
    RegKey,
    enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, KEY_WOW64_32KEY},
};

use super::openrgb::dim;
use crate::devices::{
    AdapterSnapshot, Device, DeviceKind, Integration, IntegrationState, Lighting, Rgb,
    adapters::DeviceAdapter,
    effects::{ActiveEffect, Effect, EffectInfo},
};

const ID: &str = "msi-memory";
const DEVICE_ID: &str = "memory";
const KEY: &str = r"SOFTWARE\MSI\MSI Center\Component\Mystic Light\LED";
const VALUE: &str = "SettingData";
const APPLY: &str = "ML_UI_Apply";
const SELECTED: &str = "SyncStatus";
const SERVICE: &str = "LEDKeeper2.exe";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// The service usually needs about 100 ms to apply a change, but it has taken
/// more than 6 s after several effects in a row.
const MIN_INTERVAL: Duration = Duration::from_millis(400);
const APPLY_TIMEOUT: Duration = Duration::from_secs(12);

/// Numbers of the styles, in the order MSI Center lists them for memory.
const STYLES: [&str; 7] = [
    "Off",
    "Rainbow",
    "Marquee",
    "Meteor",
    "Breathing",
    "Flashing",
    STEADY,
];
const STEADY: &str = "Steady";

/// MSI Center has no speed for memory in its settings.
const EFFECTS: [(Effect, bool); 5] = [
    (Effect::Breathing, true),
    (Effect::Rainbow, false),
    (Effect::Flashing, true),
    (Effect::Marquee, true),
    (Effect::Meteor, true),
];

fn effects() -> impl Iterator<Item = EffectInfo> {
    EFFECTS.iter().map(|&(effect, has_color)| EffectInfo {
        effect,
        name: effect.name(),
        has_color,
        has_speed: false,
        // Dimming is done with a darker color.
        has_brightness: has_color,
        drawn_by_app: false,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Memory {
    name: String,
    style: String,
    color: Rgb,
}

/// Finds the memory among entries such as
/// `T01,DRAM MSI,G Skill Intl,T,6,255,38,41,F,0,0`, separated by `|`.
fn find(data: &str) -> Option<(usize, Vec<&str>)> {
    let mut found = data
        .split('|')
        .map(|entry| entry.split(',').collect::<Vec<_>>())
        .enumerate()
        .filter(|(_, fields)| fields.get(1) == Some(&"DRAM MSI"));
    let (index, fields) = found.next()?;
    let known_format = fields.len() == 11
        && fields[4].parse::<u8>().is_ok()
        && fields[5..8].iter().all(|f| f.parse::<u8>().is_ok());
    // More than one entry has never been seen, so it is not known what to do.
    (known_format && found.next().is_none()).then_some((index, fields))
}

fn read(data: &str) -> Option<Memory> {
    let (_, fields) = find(data)?;
    let channel = |index: usize| fields[index].parse().ok();
    let style = fields[4]
        .parse::<usize>()
        .ok()
        .and_then(|number| STYLES.get(number));
    Some(Memory {
        name: format!("{} memory", fields[2]),
        style: style.unwrap_or(&"Effect").to_string(),
        color: Rgb([channel(5)?, channel(6)?, channel(7)?]),
    })
}

/// Changes only the style and color of the memory.
fn with_style(data: &str, style: &str, Rgb(color): Rgb) -> Option<String> {
    let (index, mut fields) = find(data)?;
    let number = STYLES.iter().position(|s| *s == style)?.to_string();
    let color = color.map(|c| c.to_string());
    fields[4] = &number;
    for (field, channel) in fields[5..8].iter_mut().zip(&color) {
        *field = channel;
    }
    let changed = fields.join(",");
    let mut entries: Vec<_> = data.split('|').collect();
    entries[index] = &changed;
    Some(entries.join("|"))
}

/// Selects only the memory in a list such as `0,1,2|M0110,T0115`.
fn select_memory(data: &str, selected: &str) -> Option<String> {
    let (index, _) = find(data)?;
    let (_, rest) = selected.split_once('|')?;
    Some(format!("{index}|{rest}"))
}

/// Lets the service apply `changed` and waits until it has done so. Without an
/// answer the previous settings are put back.
fn apply_settings(
    key: &RegKey,
    data: &str,
    changed: &str,
    timeout: Duration,
) -> Result<(), String> {
    let failed = |e: io::Error| format!("Could not change the memory color: {e}");
    let is_applying = || {
        key.get_value::<String, _>(APPLY)
            .map(|value| value == "True")
            .map_err(failed)
    };
    if is_applying()? {
        return Err("MSI Center is applying other lighting settings, try again".into());
    }
    let selected: String = key.get_value(SELECTED).map_err(failed)?;
    let only_memory = select_memory(data, &selected)
        .ok_or("MSI Center stores its selected devices in an unknown format")?;

    let run = || -> Result<bool, String> {
        if only_memory != selected {
            key.set_value(SELECTED, &only_memory).map_err(failed)?;
        }
        key.set_value(APPLY, &"True").map_err(failed)?;
        key.set_value(VALUE, &changed).map_err(failed)?;
        let start = Instant::now();
        while start.elapsed() < timeout {
            if !is_applying()? {
                return Ok(true);
            }
            thread::sleep(Duration::from_millis(10));
        }
        Ok(false)
    };
    let result = run();
    if !matches!(result, Ok(true)) {
        key.set_value(APPLY, &"False").map_err(failed)?;
        key.set_value(VALUE, &data).map_err(failed)?;
    }
    if only_memory != selected {
        key.set_value(SELECTED, &selected).map_err(failed)?;
    }
    match result? {
        true => Ok(()),
        false => Err("The MSI Center lighting service did not apply the color".into()),
    }
}

fn open(access: u32) -> io::Result<RegKey> {
    RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(KEY, access | KEY_WOW64_32KEY)
}

fn service_is_running() -> bool {
    let mut system = System::new();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    system
        .processes()
        .values()
        .any(|process| process.name().eq_ignore_ascii_case(SERVICE))
}

/// Asks for administrator rights once and lets the current user change MSI
/// Center's lighting settings, or takes that right away again. Everything else
/// keeps running without administrator rights.
pub fn set_access(allow: bool) -> Result<(), String> {
    let action = if allow {
        "AddAccessRule"
    } else {
        "RemoveAccessRuleAll"
    };
    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$inner = @"
`$ErrorActionPreference = 'Stop'
`$base = [Microsoft.Win32.RegistryKey]::OpenBaseKey('LocalMachine', 'Registry32')
`$key = `$base.OpenSubKey('{KEY}', 'ReadWriteSubTree', 'ReadPermissions, ChangePermissions')
`$acl = `$key.GetAccessControl('Access')
`$user = New-Object Security.Principal.SecurityIdentifier '$sid'
`$rule = New-Object Security.AccessControl.RegistryAccessRule(`$user, 'SetValue', 'Allow')
[void]`$acl.{action}(`$rule)
`$key.SetAccessControl(`$acl)
"@
$encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($inner))
Start-Process powershell -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList "-NoProfile -EncodedCommand $encoded"
"#
    );
    Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Could not ask for permission: {e}"))?;
    if open(KEY_SET_VALUE).is_ok() == allow {
        Ok(())
    } else {
        Err("The permission was not changed".into())
    }
}

/// The color that was chosen behind the darker one that was sent.
struct Sent {
    sent: Rgb,
    color: Rgb,
    brightness: u8,
}

#[derive(Default)]
struct State {
    sent: Option<Sent>,
    last_change: Option<Instant>,
}

#[derive(Default)]
pub struct MsiMemoryAdapter {
    state: Mutex<State>,
}

impl MsiMemoryAdapter {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn device(&self, memory: Memory, supports_color: bool) -> Device {
        let state = self.lock();
        let (color, brightness) = match &state.sent {
            Some(sent) if sent.sent == memory.color => (sent.color, sent.brightness),
            _ => (memory.color, 100),
        };
        Device {
            id: DEVICE_ID.into(),
            integration_id: ID.into(),
            name: memory.name,
            vendor: "via MSI Center".into(),
            kind: DeviceKind::Memory,
            color: (memory.style == STEADY).then_some(color),
            effect: effects()
                .find(|info| info.name == memory.style)
                .map(|info| ActiveEffect::new(&info, color, 0)),
            effects: effects().collect(),
            active_mode: Some(memory.style),
            supports_color,
            supports_zones: false,
            brightness,
            zones: vec![],
        }
    }
}

impl DeviceAdapter for MsiMemoryAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        let data = open(KEY_READ).and_then(|key| key.get_value::<String, _>(VALUE));
        let memory = data.as_deref().ok().and_then(read);
        let (state, message, device) = match memory {
            None if data.is_err() => (
                IntegrationState::Disconnected,
                Some("MSI Center with Mystic Light was not found."),
                None,
            ),
            None => (
                IntegrationState::Error,
                Some("MSI Center does not list any memory in a known format."),
                None,
            ),
            Some(_) if !service_is_running() => (
                IntegrationState::Disconnected,
                Some("The MSI Center lighting service is not running."),
                None,
            ),
            Some(memory) if open(KEY_SET_VALUE).is_err() => (
                IntegrationState::NeedsAccess,
                Some("Windows has to allow this app to change MSI Center's lighting settings."),
                Some(self.device(memory, false)),
            ),
            Some(memory) => (
                IntegrationState::Connected,
                None,
                Some(self.device(memory, true)),
            ),
        };
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "Memory via MSI Center".into(),
                state,
                message: message.map(Into::into),
            },
            devices: device.into_iter().collect(),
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
        if !service_is_running() {
            return Err("The MSI Center lighting service is not running".into());
        }
        let (style, color, brightness) = match lighting {
            Lighting::Static { color, brightness } => (STEADY, color, brightness.min(100)),
            Lighting::Off => (STEADY, Rgb([0, 0, 0]), 100),
            Lighting::Effect {
                effect,
                color,
                brightness,
                ..
            } => {
                let info = effects()
                    .find(|info| info.effect == effect)
                    .ok_or_else(|| format!("The memory has no {} effect", effect.name()))?;
                (info.name, color, brightness.min(100))
            }
        };
        let sent = dim(color, brightness);

        let mut state = self.lock();
        if let Some(time) = state.last_change {
            thread::sleep(MIN_INTERVAL.saturating_sub(time.elapsed()));
        }
        let failed = |e: io::Error| format!("Could not change the memory color: {e}");
        let key = open(KEY_READ | KEY_SET_VALUE).map_err(failed)?;
        let data: String = key.get_value(VALUE).map_err(failed)?;
        let changed = with_style(&data, style, sent)
            .ok_or("MSI Center stores its settings in an unknown format")?;
        if changed != data {
            apply_settings(&key, &data, &changed, APPLY_TIMEOUT)?;
            state.last_change = Some(Instant::now());
        }
        state.sent = Some(Sent {
            sent,
            color,
            brightness,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = "M01,MS-7E78_1,JARGB_V2_1,T,1,255,0,0,F,0,0|\
                        M01,MS-7E78_1,SELECT ALL,T,1,255,0,0,T,2,5|\
                        T01,DRAM MSI,G Skill Intl,T,6,27,27,255,F,0,0";

    #[test]
    fn reads_the_memory() {
        let memory = read(DATA).unwrap();
        assert_eq!(memory.name, "G Skill Intl memory");
        assert_eq!(memory.style, "Steady");
        assert_eq!(memory.color, Rgb([27, 27, 255]));
    }

    #[test]
    fn changes_nothing_but_the_memory() {
        // What MSI Center itself wrote for this color.
        let expected = DATA.replace("6,27,27,255", "6,255,38,41");
        assert_eq!(
            with_style(DATA, STEADY, Rgb([255, 38, 41])).as_deref(),
            Some(&*expected)
        );
        let effect = DATA.replace("T,6,27", "T,1,27");
        assert_eq!(
            with_style(&effect, STEADY, Rgb([255, 38, 41])).as_deref(),
            Some(&*expected)
        );
    }

    #[test]
    fn every_effect_has_a_style() {
        for info in effects() {
            let changed = with_style(DATA, info.name, Rgb([1, 2, 3])).unwrap();
            assert_eq!(read(&changed).unwrap().style, info.name);
        }
        let breathing = with_style(DATA, "Breathing", Rgb([27, 27, 255])).unwrap();
        assert_eq!(breathing, DATA.replace("T,6,27", "T,4,27"));
    }

    #[test]
    fn selects_only_the_memory() {
        let all = "0,1,2|M0110,T0115";
        assert_eq!(select_memory(DATA, all).as_deref(), Some("2|M0110,T0115"));
        assert_eq!(select_memory(DATA, "0,1,2"), None);
        assert_eq!(select_memory("", all), None);
    }

    /// Stands in for the service on a temporary key of the current user.
    #[test]
    fn waits_for_the_service_and_undoes_a_change_it_ignored() {
        let user = RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
        let path = format!(r"Software\unified-rgb-control-test-{}", std::process::id());
        let (key, _) = user.create_subkey(&path).unwrap();
        let get = |name: &str| key.get_value::<String, _>(name).unwrap();
        key.set_value(VALUE, &DATA).unwrap();
        key.set_value(APPLY, &"False").unwrap();
        key.set_value(SELECTED, &"0,1|M0110").unwrap();
        let changed = with_style(DATA, STEADY, Rgb([1, 2, 3])).unwrap();

        let ignored = apply_settings(&key, DATA, &changed, Duration::from_secs(1));
        let after_ignored = [get(VALUE), get(APPLY), get(SELECTED)];

        let service = thread::spawn({
            let (path, changed) = (path.clone(), changed.clone());
            move || {
                let (key, _) = RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
                    .create_subkey(path)
                    .unwrap();
                let get = |name: &str| key.get_value::<String, _>(name).unwrap();
                let start = Instant::now();
                while get(VALUE) != changed && start.elapsed() < APPLY_TIMEOUT {
                    thread::sleep(Duration::from_millis(1));
                }
                let seen = (get(APPLY), get(SELECTED));
                key.set_value(APPLY, &"False").unwrap();
                seen
            }
        });
        let applied = apply_settings(&key, DATA, &changed, Duration::from_secs(1));
        let seen = service.join().unwrap();
        let after_applied = [get(VALUE), get(SELECTED)];
        user.delete_subkey_all(&path).unwrap();

        assert!(ignored.is_err());
        assert_eq!(after_ignored, [DATA, "False", "0,1|M0110"]);
        assert_eq!(applied, Ok(()));
        assert_eq!(seen, ("True".into(), "2|M0110".into()));
        assert_eq!(after_applied, [&*changed, "0,1|M0110"]);
    }

    #[test]
    fn unknown_formats_are_refused() {
        let refused = [
            String::new(),
            DATA.replace("DRAM MSI", "OTHER"),
            DATA.replace("F,0,0", "F,0"),
            DATA.replace("27,27,255", "27,27,256"),
            format!("{DATA}|T01,DRAM MSI,Second,T,6,1,2,3,F,0,0"),
        ];
        for data in refused {
            assert_eq!(read(&data), None);
            assert_eq!(with_style(&data, STEADY, Rgb([1, 2, 3])), None);
        }
    }
}
