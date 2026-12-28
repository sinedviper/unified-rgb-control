//! Which language the app speaks. The pages have their own texts in `src/i18n`,
//! where the messages of Rust are translated too.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, Wry, menu::MenuItem};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

use crate::profiles::ProfileStore;

const CHANGED: &str = "language-changed";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    En,
    Uk,
    Ru,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LanguageChoice {
    /// Follows Windows.
    #[default]
    Auto,
    En,
    Uk,
    Ru,
}

#[derive(Serialize)]
pub struct LanguageView {
    pub choice: LanguageChoice,
    pub language: Language,
}

impl LanguageChoice {
    pub fn language(self) -> Language {
        match self {
            // SAFETY: takes no arguments and only returns a number.
            Self::Auto => Language::of_windows(unsafe { GetUserDefaultUILanguage() }),
            Self::En => Language::En,
            Self::Uk => Language::Uk,
            Self::Ru => Language::Ru,
        }
    }
}

impl Language {
    /// The lower ten bits are the language, the others the country.
    fn of_windows(id: u16) -> Self {
        match id & 0x3ff {
            0x22 => Self::Uk,
            0x19 => Self::Ru,
            _ => Self::En,
        }
    }

    pub fn of(self, Words { en, uk, ru }: Words) -> &'static str {
        match self {
            Self::En => en,
            Self::Uk => uk,
            Self::Ru => ru,
        }
    }

    /// Open and quit in the menu of the tray icon.
    pub fn tray(self) -> [&'static str; 2] {
        [self.of(OPEN), self.of(QUIT)]
    }
}

/// The few words that Windows shows for the app.
#[derive(Clone, Copy)]
pub struct Words {
    en: &'static str,
    uk: &'static str,
    ru: &'static str,
}

const OPEN: Words = Words {
    en: "Open",
    uk: "Відкрити",
    ru: "Открыть",
};
const QUIT: Words = Words {
    en: "Quit",
    uk: "Вийти",
    ru: "Выйти",
};
pub const PICTURES: Words = Words {
    en: "Pictures",
    uk: "Зображення",
    ru: "Картинки",
};
pub const PICTURES_AND_VIDEOS: Words = Words {
    en: "Pictures and videos",
    uk: "Зображення та відео",
    ru: "Картинки и видео",
};
pub const BACKUP: Words = Words {
    en: "Backup",
    uk: "Резервна копія",
    ru: "Резервная копия",
};

/// One of these words in the language of the app.
pub fn word(app: &AppHandle, words: Words) -> &'static str {
    app.state::<ProfileStore>().language().language().of(words)
}

/// The language now on the screen, and the menu that shows it.
pub struct Shown {
    language: Mutex<Language>,
    tray: [MenuItem<Wry>; 2],
}

impl Shown {
    pub fn new(language: Language, tray: [MenuItem<Wry>; 2]) -> Self {
        Self {
            language: Mutex::new(language),
            tray,
        }
    }
}

/// Shows the chosen language if it is not shown yet.
pub fn apply(app: &AppHandle) {
    let language = app.state::<ProfileStore>().language().language();
    let shown = app.state::<Shown>();
    {
        let mut current = shown.language.lock().unwrap_or_else(|e| e.into_inner());
        if *current == language {
            return;
        }
        *current = language;
    }
    for (item, text) in shown.tray.iter().zip(language.tray()) {
        if let Err(error) = item.set_text(text) {
            log::warn!("could not translate the tray menu: {error}");
        }
    }
    let _ = app.emit(CHANGED, language);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_windows() {
        assert_eq!(Language::of_windows(0x0422), Language::Uk);
        assert_eq!(Language::of_windows(0x0419), Language::Ru);
        assert_eq!(Language::of_windows(0x0819), Language::Ru);
        assert_eq!(Language::of_windows(0x0409), Language::En);
        assert_eq!(Language::of_windows(0x0407), Language::En);
    }
}
