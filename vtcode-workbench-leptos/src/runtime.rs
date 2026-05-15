//! LeptosAdapter — bridges ui-core state with Leptos signals.
//!
//! Holds a `RwSignal<UiSnapshot>` and provides:
//! - `dispatch(action)` — for user actions (runs `reduce()`)
//! - `apply_event(event)` — for runtime events (runs `apply_runtime_event()`)
//!
//! Both project to `UiSnapshot` and update the signal (triggers re-render).

use leptos::prelude::*;
use vtcode_workbench_ui_core::application::reducer::{reduce, apply_runtime_event, UiState};
use vtcode_workbench_ui_core::domain::action::UiAction;
use vtcode_workbench_ui_core::domain::effect::UiEffect;
use vtcode_workbench_ui_core::domain::event::RuntimeEvent;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Adapter that connects the pure ui-core state machine to Leptos signals.
pub struct LeptosAdapter {
    /// The internal state (not a signal — updated imperatively then projected).
    state: UiState,
    /// The reactive snapshot that Leptos components read.
    snapshot: RwSignal<UiSnapshot>,
}

impl LeptosAdapter {
    /// Create a new adapter with default state and a fresh signal.
    pub fn new() -> Self {
        let state = UiState::default();
        let snapshot = RwSignal::new(state.to_snapshot());
        Self { state, snapshot }
    }

    /// Get the snapshot signal for wiring into components.
    pub fn snapshot_signal(&self) -> RwSignal<UiSnapshot> {
        self.snapshot
    }

    /// Dispatch a user action: reduce → project → update signal.
    ///
    /// Returns the effects produced by the reducer (for bridge forwarding).
    pub fn dispatch(&mut self, action: UiAction) -> Vec<UiEffect> {
        let effects = reduce(&mut self.state, action);
        self.project();
        effects
    }

    /// Apply a runtime event: update state → project → update signal.
    pub fn apply_event(&mut self, event: RuntimeEvent) {
        apply_runtime_event(&mut self.state, event);
        self.project();
    }

    /// Project state to snapshot and update signal.
    fn project(&self) {
        let new_snapshot = self.state.to_snapshot();
        self.snapshot.set(new_snapshot);
    }

    /// Read-only access to the current state (for testing).
    pub fn state(&self) -> &UiState {
        &self.state
    }
}

impl Default for LeptosAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vtcode_workbench_ui_core::domain::view::TimelineItemType;

    #[test]
    fn dispatch_updates_snapshot() {
        let mut adapter = LeptosAdapter::new();
        let signal = adapter.snapshot_signal();

        // Initially empty timeline
        assert!(signal.get().timeline.is_empty());

        // Dispatch a user message
        let effects = adapter.dispatch(UiAction::SubmitMessage {
            text: "Hello".to_string(),
        });

        // Timeline should have one item now
        let snap = signal.get();
        assert_eq!(snap.timeline.len(), 1);
        assert_eq!(snap.timeline[0].content, "Hello");
        assert!(matches!(
            snap.timeline[0].item_type,
            TimelineItemType::UserMessage
        ));

        // Should produce a SendMessageToAgent effect
        assert!(!effects.is_empty());
    }

    #[test]
    fn multiple_dispatches_accumulate() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::SubmitMessage {
            text: "First".to_string(),
        });
        adapter.dispatch(UiAction::SubmitMessage {
            text: "Second".to_string(),
        });

        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.timeline.len(), 2);
    }

    #[test]
    fn runtime_event_appends_to_timeline() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::SubmitMessage {
            text: "Question".to_string(),
        });

        adapter.apply_event(RuntimeEvent::AssistantDelta {
            content: "Answer".to_string(),
        });

        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.timeline.len(), 2);

        // Second item should be assistant message
        let assistant = &snap.timeline[1];
        assert!(matches!(
            assistant.item_type,
            TimelineItemType::AssistantMessage { .. }
        ));
    }

    #[test]
    fn tool_call_flow_request_approve_complete() {
        use vtcode_workbench_ui_core::domain::types::{ToolCallId, ToolCallStatus};
        use vtcode_workbench_ui_core::domain::view::TimelineItemType;

        let mut adapter = LeptosAdapter::new();
        let tool_id = ToolCallId::from_string("tc-test-1");

        // 1. User sends message
        adapter.dispatch(UiAction::SubmitMessage {
            text: "Run the tests".to_string(),
        });

        // 2. Runtime requests a tool call that requires approval
        adapter.apply_event(RuntimeEvent::ToolCallRequested {
            id: tool_id.clone(),
            tool_name: "shell".to_string(),
            args: serde_json::json!({"command": "cargo test"}),
            requires_approval: true,
        });

        let snap = adapter.snapshot_signal().get();
        // Timeline: user message + tool call
        assert_eq!(snap.timeline.len(), 2);
        assert!(matches!(
            snap.timeline[1].item_type,
            TimelineItemType::ToolCall { .. }
        ));
        // Approval should be pending
        assert_eq!(snap.approvals.len(), 1);
        assert_eq!(snap.approvals[0].tool_name, "shell");
        // Running tools should have one entry
        assert_eq!(snap.running_tools.len(), 1);
        assert_eq!(snap.running_tools[0].status, "pending");

        // 3. User approves the tool call
        let effects = adapter.dispatch(UiAction::AcceptToolCall {
            id: tool_id.clone(),
        });
        // Should produce ApproveToolCall effect
        assert!(effects.iter().any(|e| matches!(
            e,
            vtcode_workbench_ui_core::domain::effect::UiEffect::ApproveToolCall { .. }
        )));

        let snap = adapter.snapshot_signal().get();
        // Approval should be removed
        assert!(snap.approvals.is_empty());

        // 4. Runtime sends tool output
        adapter.apply_event(RuntimeEvent::ToolCallOutput {
            id: tool_id.clone(),
            output: "All 5 tests passed".to_string(),
            is_complete: false,
        });

        // 5. Runtime completes the tool
        adapter.apply_event(RuntimeEvent::ToolCallComplete {
            id: tool_id.clone(),
            status: ToolCallStatus::Completed,
        });

        let snap = adapter.snapshot_signal().get();
        // Tool should be completed (moved from running to completed internally)
        // running_tools might be empty since it moved to completed
        assert!(snap.running_tools.is_empty() || snap.running_tools[0].status == "completed");
    }

    #[test]
    fn tool_call_reject_removes_approval() {
        use vtcode_workbench_ui_core::domain::types::ToolCallId;

        let mut adapter = LeptosAdapter::new();
        let tool_id = ToolCallId::from_string("tc-reject-1");

        adapter.apply_event(RuntimeEvent::ToolCallRequested {
            id: tool_id.clone(),
            tool_name: "dangerous_tool".to_string(),
            args: serde_json::json!({"cmd": "rm -rf /"}),
            requires_approval: true,
        });

        assert_eq!(adapter.snapshot_signal().get().approvals.len(), 1);

        let effects = adapter.dispatch(UiAction::RejectToolCall {
            id: tool_id.clone(),
        });

        assert!(effects.iter().any(|e| matches!(
            e,
            vtcode_workbench_ui_core::domain::effect::UiEffect::RejectToolCall { .. }
        )));
        assert!(adapter.snapshot_signal().get().approvals.is_empty());
    }

    #[test]
    fn command_palette_open_close_flow() {
        let mut adapter = LeptosAdapter::new();

        // Open command palette
        let effects = adapter.dispatch(UiAction::OpenCommandPalette);
        let snap = adapter.snapshot_signal().get();
        // command_palette in the snapshot is Option<CommandPaletteView>
        assert!(snap.command_palette.is_some());
        // Should produce LoadSlashCommands effect
        assert!(effects.iter().any(|e| matches!(
            e,
            vtcode_workbench_ui_core::domain::effect::UiEffect::LoadSlashCommands
        )));

        // Close overlay
        adapter.dispatch(UiAction::CloseOverlay);
        let snap = adapter.snapshot_signal().get();
        assert!(snap.command_palette.is_none());
    }

    #[test]
    fn file_picker_open_mention_flow() {
        let mut adapter = LeptosAdapter::new();

        // Open file picker (workspace_root is None by default, so effect is empty)
        let _effects = adapter.dispatch(UiAction::OpenFilePicker);
        let _snap = adapter.snapshot_signal().get();

        // Mention a file
        adapter.dispatch(UiAction::MentionFile {
            path: std::path::PathBuf::from("src/main.rs"),
        });
        let snap = adapter.snapshot_signal().get();
        assert!(snap.composer.mentioned_files.contains(&"src/main.rs".to_string()));
    }

    #[test]
    fn slash_command_sends_message() {
        let mut adapter = LeptosAdapter::new();

        let effects = adapter.dispatch(UiAction::RunSlashCommand {
            command: "help".to_string(),
        });

        // Should send "/help" as a message
        assert!(effects.iter().any(|e| matches!(
            e,
            vtcode_workbench_ui_core::domain::effect::UiEffect::SendMessageToAgent { text }
            if text == "/help"
        )));
    }

    #[test]
    fn files_changed_produces_diff_views() {
        use vtcode_workbench_ui_core::domain::types::ChangeType;

        let mut adapter = LeptosAdapter::new();

        // Initially no diffs
        assert!(adapter.snapshot_signal().get().diffs.is_empty());

        // Runtime sends file changes
        adapter.apply_event(RuntimeEvent::FilesChanged {
            changes: vec![
                vtcode_workbench_ui_core::domain::event::FileChange {
                    path: std::path::PathBuf::from("src/main.rs"),
                    change_type: ChangeType::Modified,
                },
                vtcode_workbench_ui_core::domain::event::FileChange {
                    path: std::path::PathBuf::from("src/new_file.rs"),
                    change_type: ChangeType::Added,
                },
            ],
        });

        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.diffs.len(), 2);

        // First file should be Modified
        assert_eq!(snap.diffs[0].path, "src/main.rs");
        assert_eq!(snap.diffs[0].change_type, "Modified");

        // Second file should be Added
        assert_eq!(snap.diffs[1].path, "src/new_file.rs");
        assert_eq!(snap.diffs[1].change_type, "Added");
    }

    #[test]
    fn resize_updates_panel_dimensions() {
        let mut adapter = LeptosAdapter::new();

        // Default dimensions should be 0
        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.panels.width, 0);
        assert_eq!(snap.panels.height, 0);

        // Dispatch resize
        adapter.dispatch(UiAction::Resize {
            width: 1920,
            height: 1080,
        });

        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.panels.width, 1920);
        assert_eq!(snap.panels.height, 1080);
    }

    #[test]
    fn focus_composer_switches_active_panel() {
        let mut adapter = LeptosAdapter::new();

        // Default active panel is Timeline
        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.panels.active_panel, "Timeline");

        // Focus composer
        adapter.dispatch(UiAction::FocusComposer);

        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.panels.active_panel, "Composer");
    }

    #[test]
    fn focus_timeline_switches_back() {
        let mut adapter = LeptosAdapter::new();

        // Switch to composer first
        adapter.dispatch(UiAction::FocusComposer);
        assert_eq!(adapter.snapshot_signal().get().panels.active_panel, "Composer");

        // Switch back to timeline
        adapter.dispatch(UiAction::FocusTimeline);
        assert_eq!(adapter.snapshot_signal().get().panels.active_panel, "Timeline");
    }

    #[test]
    fn settings_default_is_closed() {
        let adapter = LeptosAdapter::new();
        let snap = adapter.snapshot_signal().get();
        assert!(!snap.settings.is_open);
        assert_eq!(snap.settings.theme, vtcode_workbench_ui_core::domain::state::Theme::System);
        assert_eq!(snap.settings.font_size, 0); // u8 default, clamped on SetFontSize
    }

    #[test]
    fn open_settings_sets_is_open() {
        let mut adapter = LeptosAdapter::new();
        assert!(!adapter.snapshot_signal().get().settings.is_open);

        adapter.dispatch(UiAction::OpenSettings);
        assert!(adapter.snapshot_signal().get().settings.is_open);
    }

    #[test]
    fn close_settings_clears_is_open() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::OpenSettings);
        assert!(adapter.snapshot_signal().get().settings.is_open);

        adapter.dispatch(UiAction::CloseSettings);
        assert!(!adapter.snapshot_signal().get().settings.is_open);
    }

    #[test]
    fn toggle_settings_flips_is_open() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::ToggleSettings);
        assert!(adapter.snapshot_signal().get().settings.is_open);

        adapter.dispatch(UiAction::ToggleSettings);
        assert!(!adapter.snapshot_signal().get().settings.is_open);
    }

    #[test]
    fn set_theme_produces_apply_theme_effect() {
        let mut adapter = LeptosAdapter::new();

        let effects = adapter.dispatch(UiAction::SetTheme {
            theme: vtcode_workbench_ui_core::domain::state::Theme::Dark,
        });

        assert!(effects.iter().any(|e| matches!(
            e,
            vtcode_workbench_ui_core::domain::effect::UiEffect::ApplyTheme { theme }
            if *theme == vtcode_workbench_ui_core::domain::state::Theme::Dark
        )));

        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.settings.theme, vtcode_workbench_ui_core::domain::state::Theme::Dark);
    }

    #[test]
    fn set_font_size_clamps_to_valid_range() {
        let mut adapter = LeptosAdapter::new();

        // Too small — should clamp to 12
        adapter.dispatch(UiAction::SetFontSize { size: 5 });
        assert_eq!(adapter.snapshot_signal().get().settings.font_size, 12);

        // Valid
        adapter.dispatch(UiAction::SetFontSize { size: 16 });
        assert_eq!(adapter.snapshot_signal().get().settings.font_size, 16);

        // Too large — should clamp to 24
        adapter.dispatch(UiAction::SetFontSize { size: 99 });
        assert_eq!(adapter.snapshot_signal().get().settings.font_size, 24);
    }

    #[test]
    fn set_provider_updates_settings() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::SetProvider {
            provider: "anthropic".to_string(),
        });

        assert_eq!(adapter.snapshot_signal().get().settings.provider, "anthropic");
    }

    #[test]
    fn set_model_updates_settings() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::SetModel {
            model: "claude-sonnet-4-20250514".to_string(),
        });

        assert_eq!(adapter.snapshot_signal().get().settings.model, "claude-sonnet-4-20250514");
    }

    #[test]
    fn save_session_adds_to_sessions_list() {
        let mut adapter = LeptosAdapter::new();

        // Initially no sessions
        assert!(adapter.snapshot_signal().get().sessions.sessions.is_empty());

        adapter.dispatch(UiAction::SaveSession {
            name: "My Session".to_string(),
        });

        let sessions = adapter.snapshot_signal().get().sessions.sessions;
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].name, "My Session");
    }

    #[test]
    fn load_session_produces_resume_effect() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::SaveSession {
            name: "Test Session".to_string(),
        });

        let session_id = adapter.snapshot_signal().get().sessions.sessions[0].id.clone();

        let effects = adapter.dispatch(UiAction::LoadSession {
            id: vtcode_workbench_ui_core::domain::types::SessionId::from_string(session_id.clone()),
        });

        assert!(effects.iter().any(|e| matches!(
            e,
            vtcode_workbench_ui_core::domain::effect::UiEffect::ResumeSession { id }
            if id.to_string() == session_id
        )));
    }

    #[test]
    fn fork_current_session_produces_fork_effect() {
        let mut adapter = LeptosAdapter::new();

        let effects = adapter.dispatch(UiAction::ForkCurrentSession);

        // Should produce a ForkSession effect
        assert!(effects.iter().any(|e| matches!(
            e,
            vtcode_workbench_ui_core::domain::effect::UiEffect::ForkSession { .. }
        )));

        // Session ID should be updated
        let new_id = adapter.snapshot_signal().get().sessions.current_id;
        assert!(new_id.is_some());
    }

    #[test]
    fn multiple_save_sessions_accumulates() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::SaveSession { name: "Session 1".to_string() });
        adapter.dispatch(UiAction::SaveSession { name: "Session 2".to_string() });
        adapter.dispatch(UiAction::SaveSession { name: "Session 3".to_string() });

        let sessions = adapter.snapshot_signal().get().sessions.sessions;
        assert_eq!(sessions.len(), 3);
    }
}
