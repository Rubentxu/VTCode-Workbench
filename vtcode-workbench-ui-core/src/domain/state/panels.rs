//! Panel state aggregate — semantic layout zones.

use serde::{Deserialize, Serialize};

use super::super::types::ActivePanel;

/// State of the semantic layout panels.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PanelState {
    pub active_panel: ActivePanel,
    pub dimensions: PanelDimensions,
}

/// Dimensions of semantic layout zones.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PanelDimensions {
    /// Sidebar width in pixels (None = hidden).
    pub sidebar_width: Option<u32>,

    /// Inspector panel width in pixels (None = hidden).
    pub inspector_width: Option<u32>,

    /// Bottom drawer height in pixels (None = hidden).
    pub drawer_height: Option<u32>,

    /// Total available width.
    pub total_width: u32,

    /// Total available height.
    pub total_height: u32,
}

impl PanelState {
    /// Resize the layout.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.dimensions.total_width = width;
        self.dimensions.total_height = height;
    }

    /// Set the active (focused) panel.
    pub fn focus(&mut self, panel: ActivePanel) {
        self.active_panel = panel;
    }
}
