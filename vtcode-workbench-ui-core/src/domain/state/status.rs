//! Status bar state — bottom bar information.

use serde::{Deserialize, Serialize};

use super::super::types::StatusTone;

/// State of the status bar.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StatusBarState {
    /// Ordered status items (left to right).
    pub items: Vec<StatusItem>,

    /// Secondary message (right-aligned or tooltip).
    pub message: Option<String>,
}

/// A single item in the status bar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusItem {
    pub label: String,
    pub value: String,
    pub tone: StatusTone,
}

impl StatusBarState {
    /// Update or add a status item by label.
    pub fn set_item(
        &mut self,
        label: impl Into<String>,
        value: impl Into<String>,
        tone: StatusTone,
    ) {
        let label = label.into();
        if let Some(item) = self.items.iter_mut().find(|i| i.label == label) {
            item.value = value.into();
            item.tone = tone;
        } else {
            self.items.push(StatusItem {
                label,
                value: value.into(),
                tone,
            });
        }
    }
}
