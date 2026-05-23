use serde::{Deserialize, Serialize};
use vtcode_tui::app::InlineHeaderContext;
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

impl HeaderSessionMetadataAdapter {
    /// Maps an `InlineHeaderContext` to a `HeaderStateViewModel`.
    ///
    /// Fields that don't exist in `InlineHeaderContext` (`workspace_name`,
    /// `thread_label`, `status_message`) are set to `None`.
    pub fn try_map_context(context: InlineHeaderContext) -> HeaderStateViewModel {
        let editing_mode = match context.editing_mode {
            vtcode_tui::app::EditingMode::Edit => EditingMode::Edit,
            vtcode_tui::app::EditingMode::Plan => EditingMode::Plan,
        };
        HeaderStateViewModel {
            provider: Some(context.provider),
            model: Some(context.model),
            workspace_name: None,
            thread_label: None,
            status_message: None,
            reasoning_stage: context.reasoning_stage,
            editing_mode: Some(editing_mode),
        }
    }
}
