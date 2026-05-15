use serde::{Deserialize, Serialize};
use vtcode_tui::app::InlineEvent;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayViewModel {
    pub title: Option<String>,
    pub body: OverlayBody,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OverlayBody {
    Text { lines: Vec<String> },
    List { items: Vec<TransientItemViewModel> },
    Custom { kind: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransientViewModel {
    pub title: String,
    pub lines: Vec<String>,
    pub items: Vec<TransientItemViewModel>,
    pub selected: Option<TransientChoice>,
    pub hotkeys: Vec<TransientHotkeyViewModel>,
    pub mode: TransientMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransientItemViewModel {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
    pub choice: TransientChoice,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransientChoice {
    ConfigAction(String),
    ToolApproval(super::permission_prompt::PermissionPromptChoice),
    ListSelection(String),
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransientHotkeyViewModel {
    pub key: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransientMode {
    List,
    Wizard,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OverlayResponse {
    Cancel,
    Submit { value: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransientResponse {
    Cancel,
    Select { choice: TransientChoice },
    Hotkey { action: String },
}

pub struct OverlayTransientAdapter;

impl OverlayTransientAdapter {
    pub fn map_overlay_response(_response: OverlayResponse) -> InlineEvent {
        InlineEvent::Cancel
    }

    pub fn map_transient_response(_response: TransientResponse) -> InlineEvent {
        InlineEvent::Cancel
    }
}
