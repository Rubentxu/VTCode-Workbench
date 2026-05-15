use serde::{Deserialize, Serialize};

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
