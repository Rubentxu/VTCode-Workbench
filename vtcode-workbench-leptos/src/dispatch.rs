//! DOM event → UiAction translation layer.
//!
//! Converts browser events into semantic `UiAction` values.
//! This is the Leptos equivalent of `crossterm_to_action.rs` in the TUI.

use vtcode_workbench_ui_core::{ToolCallId, UiAction};

/// Translate a form submit event into a UiAction.
pub fn on_composer_submit(text: String) -> UiAction {
    UiAction::SubmitMessage { text }
}

/// Translate a cancel button click.
pub fn on_cancel_click() -> UiAction {
    UiAction::CancelCurrentRun
}

/// Translate an approve button click.
pub fn on_approve_click(id: String) -> UiAction {
    UiAction::AcceptToolCall {
        id: ToolCallId::from_string(id),
    }
}

/// Translate a reject button click.
pub fn on_reject_click(id: String) -> UiAction {
    UiAction::RejectToolCall {
        id: ToolCallId::from_string(id),
    }
}

/// Translate a command palette open action.
pub fn on_open_command_palette() -> UiAction {
    UiAction::OpenCommandPalette
}

/// Translate an overlay close.
pub fn on_close_overlay() -> UiAction {
    UiAction::CloseOverlay
}

/// Translate a file picker open.
pub fn on_open_file_picker() -> UiAction {
    UiAction::OpenFilePicker
}

/// Translate a window resize.
pub fn on_resize(width: u32, height: u32) -> UiAction {
    UiAction::Resize { width, height }
}

/// Translate a slash command selection.
pub fn on_slash_command(command: String) -> UiAction {
    UiAction::RunSlashCommand { command }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submit_translates_correctly() {
        let action = on_composer_submit("hello".to_string());
        match action {
            UiAction::SubmitMessage { text } => assert_eq!(text, "hello"),
            _ => panic!("Expected SubmitMessage"),
        }
    }

    #[test]
    fn approve_translates_correctly() {
        let action = on_approve_click("tc-123".to_string());
        match action {
            UiAction::AcceptToolCall { id } => assert_eq!(id.as_str(), "tc-123"),
            _ => panic!("Expected AcceptToolCall"),
        }
    }
}
