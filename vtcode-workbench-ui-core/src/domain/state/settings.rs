//! Settings state — user preferences and visual configuration.

use serde::{Deserialize, Serialize};

/// Theme option for the UI.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Dark,
    Light,
    #[default]
    System,
}

/// User-facing settings and preferences.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SettingsState {
    /// Whether the settings panel is open.
    pub is_open: bool,

    /// Active theme.
    pub theme: Theme,

    /// Font size in pixels (12–24).
    pub font_size: u8,

    /// LLM provider name.
    pub provider: String,

    /// LLM model name.
    pub model: String,
}

impl SettingsState {
    /// Open the settings panel.
    pub fn open(&mut self) {
        self.is_open = true;
    }

    /// Close the settings panel.
    pub fn close(&mut self) {
        self.is_open = false;
    }

    /// Toggle the settings panel open/closed.
    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    /// Update the theme.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// Update the font size.
    pub fn set_font_size(&mut self, size: u8) {
        self.font_size = size.clamp(12, 24);
    }

    /// Update the provider.
    pub fn set_provider(&mut self, provider: String) {
        self.provider = provider;
    }

    /// Update the model.
    pub fn set_model(&mut self, model: String) {
        self.model = model;
    }
}
