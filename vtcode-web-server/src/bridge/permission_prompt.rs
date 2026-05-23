use serde::{Deserialize, Serialize};
use vtcode_tui::app::{
    InlineEvent, InlineListSelection, ListOverlayRequest, TransientEvent, TransientRequest,
    TransientSubmission,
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
    pub fn try_map_request(request: &TransientRequest) -> Option<PermissionPromptViewModel> {
        let TransientRequest::List(list_request) = request else {
            return None;
        };

        // Check if this list contains tool approval selections
        if !Self::is_tool_approval_list(list_request) {
            return None;
        }

        let title = list_request.title.clone();
        let description_lines = list_request.lines.clone();

        let options: Vec<PermissionPromptOption> = list_request
            .items
            .iter()
            .filter_map(|item| {
                let choice = Self::map_selection_to_choice(item.selection.as_ref())?;
                Some(PermissionPromptOption {
                    choice,
                    label: item.title.clone(),
                    description: item.subtitle.clone(),
                })
            })
            .collect();

        // Determine which option is currently selected/highlighted
        let default_option = list_request
            .selected
            .as_ref()
            .and_then(|sel| Self::map_selection_to_choice(Some(sel)));

        Some(PermissionPromptViewModel {
            title,
            description_lines,
            options,
            default_option,
        })
    }

    fn is_tool_approval_list(request: &ListOverlayRequest) -> bool {
        request
            .items
            .iter()
            .any(|item| matches!(item.selection, Some(InlineListSelection::ToolApproval(_))))
            || request
                .items
                .iter()
                .any(|item| {
                    matches!(
                        item.selection,
                        Some(
                            InlineListSelection::ToolApprovalDenyOnce
                                | InlineListSelection::ToolApprovalSession
                                | InlineListSelection::ToolApprovalPermanent,
                        ),
                    )
                })
    }

    fn map_selection_to_choice(selection: Option<&InlineListSelection>) -> Option<PermissionPromptChoice> {
        match selection {
            Some(InlineListSelection::ToolApproval(true)) => Some(PermissionPromptChoice::ApproveOnce),
            Some(InlineListSelection::ToolApproval(false)) => Some(PermissionPromptChoice::DenyPermanent),
            Some(InlineListSelection::ToolApprovalDenyOnce) => Some(PermissionPromptChoice::DenyOnce),
            Some(InlineListSelection::ToolApprovalSession) => Some(PermissionPromptChoice::ApproveSession),
            Some(InlineListSelection::ToolApprovalPermanent) => Some(PermissionPromptChoice::ApprovePermanent),
            _ => None,
        }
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
