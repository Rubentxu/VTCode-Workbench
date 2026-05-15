use serde::{Deserialize, Serialize};
use vtcode_workbench_ui_core::domain::event::RuntimeEvent;

use super::appearance_settings::SettingsViewModel;
use super::header_metadata::HeaderStateViewModel;
use super::overlay_transient::{OverlayViewModel, TransientViewModel};
use super::permission_prompt::PermissionPromptViewModel;

#[derive(Debug, Clone)]
pub enum HostBridgeOutput {
    RuntimeEvent(RuntimeEvent),
    HostUiMessage(HostUiMessage),
    Ignore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WebUiOutboundMessage {
    RuntimeEvent(RuntimeEvent),
    HostUiMessage(HostUiMessage),
    SessionStarted { session_id: String },
    SessionEnded { session_id: String },
    Error { message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HostUiMessage {
    PermissionPromptRequested(PermissionPromptViewModel),
    HeaderStateChanged(HeaderStateViewModel),
    SettingsChanged(SettingsViewModel),
    OverlayRequested(OverlayViewModel),
    OverlayClosed,
    TransientRequested(TransientViewModel),
    TransientClosed,
}
