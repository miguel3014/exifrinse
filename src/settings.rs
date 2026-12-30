//! Choices that are kept between sessions.

use eframe::egui::ThemePreference;
use eframe::Storage;

use crate::i18n::{Language, Strings};

pub struct Settings {
    /// `None` follows the system.
    pub language: Option<Language>,
    pub theme: ThemePreference,
    pub neutral_names: bool,
}

impl Settings {
    pub fn load(storage: Option<&dyn Storage>) -> Self {
        let get = |key| storage.and_then(|s| s.get_string(key));
        Self {
            language: get("language").and_then(|code| Language::from_code(&code)),
            theme: match get("theme").as_deref() {
                Some("light") => ThemePreference::Light,
                Some("dark") => ThemePreference::Dark,
                _ => ThemePreference::System,
            },
            neutral_names: get("neutral_names").as_deref() != Some("false"),
        }
    }

    pub fn save(&self, storage: &mut dyn Storage) {
        let language = self.language.map_or("system", Language::code);
        let theme = match self.theme {
            ThemePreference::System => "system",
            ThemePreference::Light => "light",
            ThemePreference::Dark => "dark",
        };
        storage.set_string("language", language.into());
        storage.set_string("theme", theme.into());
        storage.set_string("neutral_names", self.neutral_names.to_string());
    }

    pub fn strings(&self) -> &'static Strings {
        self.language.unwrap_or_else(Language::of_system).strings()
    }
}
