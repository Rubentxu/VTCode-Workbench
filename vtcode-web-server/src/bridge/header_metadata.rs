use serde::{Deserialize, Serialize};
use vtcode_workbench_ui_core::domain::types::EditingMode;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderStateViewModel {
    pub provider: Option<String>,
    pub model: Option<String>,
    pub workspace_name: Option<String>,
    pub thread_label: Option<String>,
    pub status_message: Option<String>,
    pub reasoning_stage: Option<String>,
    pub editing_mode: Option<EditingMode>,
}

pub struct HeaderSessionMetadataAdapter;
