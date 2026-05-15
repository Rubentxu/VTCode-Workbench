use serde::{Deserialize, Serialize};
use vtcode_workbench_ui_core::domain::action::UiAction;

use crate::bridge::overlay_transient::{OverlayResponse, TransientResponse};
use crate::bridge::permission_prompt::PermissionPromptResponse;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WebUiInboundMessage {
    UiAction(UiAction),
    PermissionPromptResponse(PermissionPromptResponse),
    OverlayResponse(OverlayResponse),
    TransientResponse(TransientResponse),
    Ping,
    Disconnect,
}
