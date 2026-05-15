use serde::{Deserialize, Serialize};
use vtcode_tui::app::{
    InlineEvent, InlineListSelection, TransientEvent, TransientRequest, TransientSubmission,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionPromptViewModel {
    pub title: String,
    pub description_lines: Vec<String>,
    pub options: Vec<PermissionPromptOption>,
    pub default_option: Option<PermissionPromptChoice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionPromptOption {
    pub choice: PermissionPromptChoice,
    pub label: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PermissionPromptChoice {
    ApproveOnce,
    ApproveSession,
    ApprovePermanent,
    DenyOnce,
    DenyPermanent,
    Cancel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionPromptResponse {
    pub choice: PermissionPromptChoice,
}

pub struct PermissionPromptAdapter;

impl PermissionPromptAdapter {
    pub fn try_map_request(_request: &TransientRequest) -> Option<PermissionPromptViewModel> {
        None
    }

    pub fn map_response(response: PermissionPromptResponse) -> InlineEvent {
        let selection = match response.choice {
            PermissionPromptChoice::ApproveOnce => InlineListSelection::ToolApproval(true),
            PermissionPromptChoice::ApproveSession => InlineListSelection::ToolApprovalSession,
            PermissionPromptChoice::ApprovePermanent => InlineListSelection::ToolApprovalPermanent,
            PermissionPromptChoice::DenyOnce => InlineListSelection::ToolApprovalDenyOnce,
            PermissionPromptChoice::DenyPermanent => InlineListSelection::ToolApproval(false),
            PermissionPromptChoice::Cancel => {
                return InlineEvent::Transient(TransientEvent::Cancelled);
            }
        };

        InlineEvent::Transient(TransientEvent::Submitted(TransientSubmission::Selection(
            selection,
        )))
    }
}
