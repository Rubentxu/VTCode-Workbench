use serde::{Deserialize, Serialize};
use vtcode_tui::core_tui::session::config::AppearanceConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ThemeChoice {
    Light,
    Dark,
    System,
    Named(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SettingsChangeRequest {
    SetTheme { theme: ThemeChoice },
    SetProvider { provider: String },
    SetModel { model: String },
    SetFontSize { size: u8 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsViewModel {
    pub theme: Option<ThemeChoice>,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub font_size: Option<u8>,
}

pub struct AppearanceSettingsAdapter;

impl AppearanceSettingsAdapter {
    /// Converts an `AppearanceConfig` from vtcode-tui into a `SettingsViewModel`.
    ///
    /// Only the `theme` field is currently mapped; `provider`, `model`, and
    /// `font_size` are not present in `AppearanceConfig` and remain `None`.
    pub fn from_appearance_config(config: &AppearanceConfig) -> SettingsViewModel {
        SettingsViewModel {
            theme: Some(Self::map_theme(&config.theme)),
            provider: None,
            model: None,
            font_size: None,
        }
    }

    /// Maps a theme string to a `ThemeChoice` variant.
    ///
    /// Common named themes ("light", "dark", "system") get their own variants;
    /// anything else is wrapped in `ThemeChoice::Named`.
    fn map_theme(theme: &str) -> ThemeChoice {
        match theme.to_lowercase().as_str() {
            "light" => ThemeChoice::Light,
            "dark" => ThemeChoice::Dark,
            "system" => ThemeChoice::System,
            other => ThemeChoice::Named(other.to_owned()),
        }
    }
}
