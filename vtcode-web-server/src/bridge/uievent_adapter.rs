//! UiEvent to WebUiOutboundMessage protocol mapping.
//!
//! Converts bridge-level UiEvent (from HeadlessUiBridge) to WebSocket outbound
//! messages for the web frontend.
//!
//! ## Mapping strategy
//!
//! - `UiEvent::ShowOverlay` → `WebUiOutboundMessage::HostUiMessage::OverlayRequested`
//! - `UiEvent::CloseOverlay` → `WebUiOutboundMessage::HostUiMessage::OverlayClosed`
//! - `UiEvent::Shutdown`     → `WebUiOutboundMessage::Error`
//! - Other variants (RenderLine, SetEditingMode, etc.) are currently dropped —
//!   the web frontend builds transcript state independently.
//!
//! ## Type relationships
//!
//! ```ignore
//! UiEvent (ui-core bridge)    WebUiOutboundMessage (web-server)
//! ├─ ShowOverlay(OverlayRequest)  → HostUiMessage::OverlayRequested(OverlayViewModel)
//! ├─ CloseOverlay                → HostUiMessage::OverlayClosed
//! ├─ Shutdown                    → Error { message }
//! └─ (others)                    → dropped (no WebUiOutboundMessage equivalent)
//! ```

use vtcode_workbench_ui_core::infrastructure::bridge::events::{
    BridgeListSelection, DiffOverlayRequest, ListOverlayItem,
    OverlayRequest, UiEvent, WizardOverlayRequest,
};

use super::overlay_transient::{OverlayBody, OverlayViewModel};
use super::WebUiOutboundMessage;

/// Attempts to convert a `UiEvent` to a `WebUiOutboundMessage`.
///
/// Returns `None` if the event has no WebSocket equivalent (e.g., RenderLine
/// which the web frontend handles independently).
pub fn uievent_to_web_message(event: UiEvent) -> Option<WebUiOutboundMessage> {
    match event {
        UiEvent::ShowOverlay(request) => {
            Some(WebUiOutboundMessage::HostUiMessage(
                super::HostUiMessage::OverlayRequested(overlay_request_to_view_model(request)?),
            ))
        }

        UiEvent::CloseOverlay => Some(WebUiOutboundMessage::HostUiMessage(
            super::HostUiMessage::OverlayClosed,
        )),

        UiEvent::Shutdown => Some(WebUiOutboundMessage::Error {
            message: "runtime shutdown".to_string(),
        }),

        // Transcript rendering events — the web frontend builds transcript
        // from RuntimeEvent::AssistantDelta, not from UiEvent::RenderLine.
        UiEvent::RenderLine { .. } => None,
        UiEvent::RenderInline { .. } => None,
        UiEvent::ReplaceLast { .. } => None,

        // Session metadata — could be forwarded as status, but currently dropped
        UiEvent::SessionMetadata { .. } => None,

        // UI state updates — no WebUiOutboundMessage equivalent yet
        UiEvent::SetEditingMode(_) => None,
        UiEvent::SetReasoningStage(_) => None,
        UiEvent::SetHeaderContext { .. } => None,
        UiEvent::SetInputStatus { .. } => None,
        UiEvent::SetMessageLabels { .. } => None,
        UiEvent::SetPlaceholder { .. } => None,

        // Screen operations — no WebUiOutboundMessage equivalent
        UiEvent::ClearScreen => None,
        UiEvent::ForceRedraw => None,
    }
}

/// Converts an `OverlayRequest` (ui-core bridge type) to an `OverlayViewModel`
/// (web-server type).
///
/// Returns `None` if the request type cannot be represented in the web protocol
/// (e.g., wizard steps which have no web equivalent).
fn overlay_request_to_view_model(request: OverlayRequest) -> Option<OverlayViewModel> {
    match request {
        OverlayRequest::Modal(modal) => Some(OverlayViewModel {
            title: Some(modal.title),
            body: OverlayBody::Text { lines: modal.lines },
        }),

        OverlayRequest::List(list) => Some(OverlayViewModel {
            title: Some(list.title),
            body: OverlayBody::List {
                items: list
                    .items
                    .into_iter()
                    .map(list_overlay_item_to_view_model_item)
                    .collect(),
            },
        }),

        // Wizard and Diff overlays don't have a clean web representation —
        // map them to Custom body with a kind tag.
        OverlayRequest::Wizard(WizardOverlayRequest { title, .. }) => Some(OverlayViewModel {
            title: Some(title),
            body: OverlayBody::Custom {
                kind: "wizard".to_string(),
            },
        }),

        OverlayRequest::Diff(DiffOverlayRequest {}) => Some(OverlayViewModel {
            title: None,
            body: OverlayBody::Custom {
                kind: "diff".to_string(),
            },
        }),
    }
}

/// Converts a `ListOverlayItem` (ui-core bridge type) to a `TransientItemViewModel`
/// (web-server type).
fn list_overlay_item_to_view_model_item(item: ListOverlayItem) -> super::overlay_transient::TransientItemViewModel {
    use super::overlay_transient::TransientChoice;

    let choice = item.selection.map(|sel| match sel {
        BridgeListSelection::ConfigAction(s) => TransientChoice::ConfigAction(s),
        BridgeListSelection::ToolApproval(true) => TransientChoice::ToolApproval(
            super::permission_prompt::PermissionPromptChoice::ApproveOnce,
        ),
        BridgeListSelection::ToolApproval(false) => TransientChoice::ToolApproval(
            super::permission_prompt::PermissionPromptChoice::DenyPermanent,
        ),
        BridgeListSelection::ToolApprovalDenyOnce => TransientChoice::ToolApproval(
            super::permission_prompt::PermissionPromptChoice::DenyOnce,
        ),
        BridgeListSelection::ToolApprovalSession => TransientChoice::ToolApproval(
            super::permission_prompt::PermissionPromptChoice::ApproveSession,
        ),
        BridgeListSelection::ToolApprovalPermanent => TransientChoice::ToolApproval(
            super::permission_prompt::PermissionPromptChoice::ApprovePermanent,
        ),
        BridgeListSelection::Session(s) => TransientChoice::ListSelection(s),
        BridgeListSelection::SessionForkMode { session_id, .. } => {
            TransientChoice::ListSelection(session_id)
        }
        BridgeListSelection::AskUserChoice { choice_id, text, .. } => {
            TransientChoice::ListSelection(format!("{}: {:?}", choice_id, text))
        }
        // Fallback for unhandled selection variants
        other => TransientChoice::Custom(format!("{:?}", other)),
    });

    super::overlay_transient::TransientItemViewModel {
        id: item.title.clone(),
        label: item.title,
        description: item.subtitle,
        choice: choice.unwrap_or(TransientChoice::Custom("none".to_string())),
    }
}
