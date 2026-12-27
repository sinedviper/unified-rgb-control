//! Presses keys in the name of a mouse button.

use serde::{Deserialize, Serialize};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, SendInput, VIRTUAL_KEY, VK_MEDIA_NEXT_TRACK,
    VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK, VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Media {
    PlayPause,
    Next,
    Previous,
    VolumeUp,
    VolumeDown,
    Mute,
}

impl Media {
    fn key(self) -> VIRTUAL_KEY {
        match self {
            Self::PlayPause => VK_MEDIA_PLAY_PAUSE,
            Self::Next => VK_MEDIA_NEXT_TRACK,
            Self::Previous => VK_MEDIA_PREV_TRACK,
            Self::VolumeUp => VK_VOLUME_UP,
            Self::VolumeDown => VK_VOLUME_DOWN,
            Self::Mute => VK_VOLUME_MUTE,
        }
    }
}

/// Keys that are held together. The names are those of `KeyboardEvent.code`,
/// which stand for places on the keyboard and not for letters.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcut {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub win: bool,
    pub key: Option<String>,
}

impl Shortcut {
    pub fn is_valid(&self) -> bool {
        self.key
            .as_ref()
            .map_or(self.ctrl || self.shift || self.alt || self.win, |key| {
                scan_code(key).is_some()
            })
    }

    /// In the order in which they are pressed.
    fn scan_codes(&self) -> Vec<u16> {
        [
            (self.ctrl, "ControlLeft"),
            (self.shift, "ShiftLeft"),
            (self.alt, "AltLeft"),
            (self.win, "MetaLeft"),
        ]
        .into_iter()
        .filter_map(|(held, name)| held.then_some(name))
        .chain(self.key.as_deref())
        .filter_map(scan_code)
        .collect()
    }

    pub fn press(&self) {
        send(self.scan_codes().into_iter().map(|c| by_place(c, false)));
    }

    pub fn release(&self) {
        let codes = self.scan_codes().into_iter().rev();
        send(codes.map(|c| by_place(c, true)));
    }
}

pub fn tap(media: Media) {
    let key = |flags| KEYBDINPUT {
        wVk: media.key(),
        dwFlags: KEYEVENTF_EXTENDEDKEY | flags,
        ..Default::default()
    };
    send([key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)].into_iter());
}

/// Games often only look at the scan code.
fn by_place(code: u16, up: bool) -> KEYBDINPUT {
    let mut flags = KEYEVENTF_SCANCODE;
    if code > 0xff {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    KEYBDINPUT {
        wScan: code & 0xff,
        dwFlags: flags,
        ..Default::default()
    }
}

fn send(keys: impl Iterator<Item = KEYBDINPUT>) {
    let inputs: Vec<_> = keys
        .map(|ki| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki },
        })
        .collect();
    // SAFETY: Has no requirements besides the correct size.
    let sent = unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        log::warn!("Windows did not accept a key of the mouse");
    }
}

/// Set 1, as documented by Microsoft in "Keyboard Input Overview". 0xe000 marks
/// extended keys.
fn scan_code(key: &str) -> Option<u16> {
    const LETTERS: [(&str, u16); 3] =
        [("QWERTYUIOP", 0x10), ("ASDFGHJKL", 0x1e), ("ZXCVBNM", 0x2c)];
    if let Some(letter) = key.strip_prefix("Key").filter(|l| l.len() == 1) {
        return LETTERS
            .iter()
            .find_map(|(row, first)| Some(first + row.find(letter)? as u16));
    }
    if let Some(digit) = key.strip_prefix("Digit").filter(|d| d.len() == 1) {
        return Some(0x02 + "1234567890".find(digit)? as u16);
    }
    if let Some(number) = key.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        return match number {
            1..=10 => Some(0x3a + number),
            11 | 12 => Some(0x57 + number - 11),
            13..=23 => Some(0x64 + number - 13),
            24 => Some(0x76),
            _ => None,
        };
    }
    Some(match key {
        "Escape" => 0x01,
        "Minus" => 0x0c,
        "Equal" => 0x0d,
        "Backspace" => 0x0e,
        "Tab" => 0x0f,
        "BracketLeft" => 0x1a,
        "BracketRight" => 0x1b,
        "Enter" => 0x1c,
        "ControlLeft" => 0x1d,
        "Semicolon" => 0x27,
        "Quote" => 0x28,
        "Backquote" => 0x29,
        "ShiftLeft" => 0x2a,
        "Backslash" => 0x2b,
        "Comma" => 0x33,
        "Period" => 0x34,
        "Slash" => 0x35,
        "ShiftRight" => 0x36,
        "NumpadMultiply" => 0x37,
        "AltLeft" => 0x38,
        "Space" => 0x39,
        "CapsLock" => 0x3a,
        "ScrollLock" => 0x46,
        "Numpad7" => 0x47,
        "Numpad8" => 0x48,
        "Numpad9" => 0x49,
        "NumpadSubtract" => 0x4a,
        "Numpad4" => 0x4b,
        "Numpad5" => 0x4c,
        "Numpad6" => 0x4d,
        "NumpadAdd" => 0x4e,
        "Numpad1" => 0x4f,
        "Numpad2" => 0x50,
        "Numpad3" => 0x51,
        "Numpad0" => 0x52,
        "NumpadDecimal" => 0x53,
        "IntlBackslash" => 0x56,
        "NumpadEnter" => 0xe01c,
        "ControlRight" => 0xe01d,
        "NumpadDivide" => 0xe035,
        "PrintScreen" => 0xe037,
        "AltRight" => 0xe038,
        "Home" => 0xe047,
        "ArrowUp" => 0xe048,
        "PageUp" => 0xe049,
        "ArrowLeft" => 0xe04b,
        "ArrowRight" => 0xe04d,
        "End" => 0xe04f,
        "ArrowDown" => 0xe050,
        "PageDown" => 0xe051,
        "Insert" => 0xe052,
        "Delete" => 0xe053,
        "MetaLeft" => 0xe05b,
        "ContextMenu" => 0xe05d,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_places_of_keys() {
        for (key, code) in [
            ("KeyQ", 0x10),
            ("KeyP", 0x19),
            ("KeyA", 0x1e),
            ("KeyM", 0x32),
            ("Digit1", 0x02),
            ("Digit0", 0x0b),
            ("F1", 0x3b),
            ("F10", 0x44),
            ("F12", 0x58),
            ("Delete", 0xe053),
        ] {
            assert_eq!(scan_code(key), Some(code), "{key}");
        }
        for key in ["", "Key", "KeyQW", "Digit", "F0", "F25", "Fn"] {
            assert_eq!(scan_code(key), None, "{key}");
        }
    }

    #[test]
    fn modifiers_come_first_and_can_be_alone() {
        let mut shortcut = Shortcut {
            ctrl: true,
            key: Some("KeyC".into()),
            ..Shortcut::default()
        };
        assert_eq!(shortcut.scan_codes(), [0x1d, 0x2e]);
        shortcut.key = None;
        assert!(shortcut.is_valid());
        shortcut.ctrl = false;
        assert!(!shortcut.is_valid());
    }
}
