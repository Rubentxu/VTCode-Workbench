use serde::{Deserialize, Serialize};
use vtcode_tui::app::{
    DiffOverlayRequest, InlineEvent, InlineListItem, InlineListSelection, ListOverlayRequest,
    ModalOverlayRequest, TransientHotkeyKey, TransientRequest, WizardOverlayRequest,
};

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

    /// Maps a `TransientRequest` to a `TransientViewModel`.
    ///
    /// Returns `None` for request types that don't map to a view model
    /// (e.g., `HistoryPicker`, `SlashPalette`, `FilePalette`, `AgentPalette`,
    /// `TaskPanel`, `LocalAgents`).
    pub fn try_map_transient(request: &TransientRequest) -> Option<TransientViewModel> {
        match request {
            TransientRequest::List(list) => Some(map_list_request(list)),
            TransientRequest::Modal(modal) => Some(map_modal_request(modal)),
            TransientRequest::Wizard(wizard) => Some(map_wizard_request(wizard)),
            TransientRequest::Diff(diff) => Some(map_diff_request(diff)),
            // These variants don't have a direct view model mapping
            TransientRequest::FilePalette(_) => None,
            TransientRequest::AgentPalette(_) => None,
            TransientRequest::HistoryPicker => None,
            TransientRequest::SlashPalette => None,
            TransientRequest::TaskPanel(_) => None,
            TransientRequest::LocalAgents(_) => None,
        }
    }
}

fn map_list_request(list: &ListOverlayRequest) -> TransientViewModel {
    let items: Vec<TransientItemViewModel> = list
        .items
        .iter()
        .map(|item| map_inline_list_item(item))
        .collect();

    let selected = list
        .selected
        .as_ref()
        .map(|sel| map_selection_to_choice(sel));

    let hotkeys = list
        .hotkeys
        .iter()
        .map(|hk| TransientHotkeyViewModel {
            key: match &hk.key {
                TransientHotkeyKey::CtrlChar(c) => format!("^{}", c),
                TransientHotkeyKey::Char(c) => c.to_string(),
            },
            action: format!("{:?}", hk.action),
        })
        .collect();

    TransientViewModel {
        title: list.title.clone(),
        lines: list.lines.clone(),
        items,
        selected,
        hotkeys,
        mode: TransientMode::List,
    }
}

fn map_modal_request(modal: &ModalOverlayRequest) -> TransientViewModel {
    TransientViewModel {
        title: modal.title.clone(),
        lines: modal.lines.clone(),
        items: Vec::new(),
        selected: None,
        hotkeys: Vec::new(),
        mode: TransientMode::Custom,
    }
}

fn map_wizard_request(wizard: &WizardOverlayRequest) -> TransientViewModel {
    let mut lines = vec![wizard.title.clone()];
    for step in &wizard.steps {
        lines.push(step.title.clone());
    }

    let mut items = Vec::new();
    for (step_idx, step) in wizard.steps.iter().enumerate() {
        for item in &step.items {
            let mut vm = map_inline_list_item(item);
            // Prefix id with step index to avoid collisions
            vm.id = format!("step{}_{}", step_idx, vm.id);
            items.push(vm);
        }
    }

    TransientViewModel {
        title: wizard.title.clone(),
        lines,
        items,
        selected: None,
        hotkeys: Vec::new(),
        mode: TransientMode::Wizard,
    }
}

fn map_diff_request(diff: &DiffOverlayRequest) -> TransientViewModel {
    TransientViewModel {
        title: diff.file_path.clone(),
        lines: vec![diff.before.clone(), diff.after.clone()],
        items: Vec::new(),
        selected: None,
        hotkeys: Vec::new(),
        mode: TransientMode::Custom,
    }
}

fn map_inline_list_item(item: &InlineListItem) -> TransientItemViewModel {
    TransientItemViewModel {
        id: item.title.clone(),
        label: item.title.clone(),
        description: item.subtitle.clone(),
        choice: item
            .selection
            .as_ref()
            .map(map_selection_to_choice)
            .unwrap_or(TransientChoice::Custom("none".to_string())),
    }
}

fn map_selection_to_choice(selection: &InlineListSelection) -> TransientChoice {
    use super::permission_prompt::PermissionPromptChoice as P;
    use vtcode_tui::app::InlineListSelection as T;
    match selection {
        T::ConfigAction(s) => TransientChoice::ConfigAction(s.clone()),
        T::ToolApproval(true) => TransientChoice::ToolApproval(P::ApproveOnce),
        T::ToolApproval(false) => TransientChoice::ToolApproval(P::DenyPermanent),
        T::ToolApprovalDenyOnce => TransientChoice::ToolApproval(P::DenyOnce),
        T::ToolApprovalSession => TransientChoice::ToolApproval(P::ApproveSession),
        T::ToolApprovalPermanent => TransientChoice::ToolApproval(P::ApprovePermanent),
        _ => TransientChoice::ListSelection(format!("{:?}", selection)),
    }
}
