//! How loud Wallpaper Engine is, set like in the volume mixer of Windows. Its own
//! command line can only mute, and not reliably. Windows remembers the volume of
//! a program, so also wallpapers opened later start with it.

use std::{collections::HashSet, path::Path};

use windows::{
    Win32::{
        Foundation::CloseHandle,
        Media::Audio::{
            DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
            ISimpleAudioVolume, MMDeviceEnumerator, eRender,
        },
        System::{
            Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree},
            Threading::{
                OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
                QueryFullProcessImageNameW,
            },
        },
    },
    core::{Interface, PWSTR, Result},
};

const PROGRAM_FOLDER: &str = "wallpaper_engine";

struct Session {
    id: String,
    volume: ISimpleAudioVolume,
}

/// Sets every sound of Wallpaper Engine once, so the user can still change it in
/// the volume mixer. Needs COM.
#[derive(Default)]
pub struct Keeper {
    percent: Option<u8>,
    done: HashSet<String>,
}

impl Keeper {
    /// `None` leaves the volume alone.
    pub fn keep(&mut self, percent: Option<u8>) -> Result<()> {
        if self.percent != percent {
            self.percent = percent;
            self.done.clear();
        }
        let Some(percent) = percent else {
            return Ok(());
        };
        for session in sessions()? {
            if self.done.contains(&session.id) {
                continue;
            }
            // SAFETY: Plain calls on a valid interface.
            unsafe {
                if percent > 0 {
                    let level = f32::from(percent) / 100.0;
                    session.volume.SetMasterVolume(level, std::ptr::null())?;
                }
                session.volume.SetMute(percent == 0, std::ptr::null())?;
            }
            self.done.insert(session.id);
        }
        Ok(())
    }
}

/// Silences Wallpaper Engine until it is dropped. Needs COM.
#[derive(Default)]
pub struct Silence {
    muted: Vec<ISimpleAudioVolume>,
}

impl Silence {
    /// Has to be called again for sounds that have started since.
    pub fn renew(&mut self) {
        for session in sessions().unwrap_or_default() {
            // SAFETY: Plain calls on a valid interface.
            unsafe {
                if session.volume.GetMute().is_ok_and(|muted| !muted.as_bool())
                    && session.volume.SetMute(true, std::ptr::null()).is_ok()
                {
                    self.muted.push(session.volume);
                }
            }
        }
    }
}

impl Drop for Silence {
    fn drop(&mut self) {
        for volume in &self.muted {
            // SAFETY: A plain call on a valid interface.
            let _ = unsafe { volume.SetMute(false, std::ptr::null()) };
        }
    }
}

/// The sounds of Wallpaper Engine on all outputs.
fn sessions() -> Result<Vec<Session>> {
    let mut found = vec![];
    // SAFETY: COM is initialized by the caller and all strings are copied before
    // they are freed.
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let outputs = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for output in 0..outputs.GetCount()? {
            let manager: IAudioSessionManager2 =
                outputs.Item(output)?.Activate(CLSCTX_ALL, None)?;
            let list = manager.GetSessionEnumerator()?;
            for index in 0..list.GetCount()? {
                let control: IAudioSessionControl2 = list.GetSession(index)?.cast()?;
                if !control.GetProcessId().is_ok_and(is_wallpaper_engine) {
                    continue;
                }
                let id = control.GetSessionInstanceIdentifier()?;
                found.push(Session {
                    id: id.to_string().unwrap_or_default(),
                    volume: control.cast()?,
                });
                CoTaskMemFree(Some(id.as_ptr().cast()));
            }
        }
    }
    Ok(found)
}

/// Web wallpapers run in a program of their own in a folder further down.
fn is_wallpaper_engine(process: u32) -> bool {
    let mut path = [0; 1024];
    let mut length = path.len() as u32;
    // SAFETY: The buffer outlives the call and the handle is closed.
    let known = unsafe {
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) else {
            return false;
        };
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(process);
        result.is_ok()
    };
    known && in_program_folder(&String::from_utf16_lossy(&path[..length as usize]))
}

fn in_program_folder(path: &str) -> bool {
    Path::new(path)
        .components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case(PROGRAM_FOLDER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_programs_of_wallpaper_engine() {
        let steam = r"D:\SteamLibrary\steamapps\common";
        for program in [
            r"wallpaper_engine\wallpaper64.exe",
            r"Wallpaper_Engine\bin\webwallpaper32.exe",
        ] {
            assert!(in_program_folder(&format!(r"{steam}\{program}")));
        }
        assert!(!in_program_folder(&format!(r"{steam}\game\game.exe")));
    }
}
