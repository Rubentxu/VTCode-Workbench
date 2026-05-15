//! TUI protocol types and session interface.
//!
//! When the `tui` feature is enabled, this module re-exports the full app-layer
//! protocol from `vtcode-tui`.  When the feature is disabled (headless build),
//! it re-exports the shared data types from `vtcode-commons` and provides
//! lightweight no-op stubs for `InlineHandle`, `InlineSession`, and
//! `InlineEvent`.

// ── Shared data types (always available from vtcode-commons) ────────────────

pub use vtcode_commons::ui_protocol::{
    EditingMode, InlineHeaderContext, InlineHeaderHighlight, InlineHeaderStatusBadge,
    InlineHeaderStatusTone, InlineLinkRange, InlineLinkTarget, InlineListItem,
    InlineListSearchConfig, InlineListSelection, InlineMessageKind, InlineSegment, InlineTextStyle,
    InlineTheme, LayoutModeOverride, PlanContent, PlanPhase, PlanStep, ReasoningDisplayMode,
    RewindAction, SecurePromptConfig, SessionSurface, SlashCommandItem, UiMode, WizardModalMode,
    WizardStep, convert_style, theme_from_color_fields,
};

pub use vtcode_commons::ui_protocol::KeyboardProtocolSettings;

// ── Full TUI re-exports (feature = "tui") ───────────────────────────────────

#[cfg(feature = "tui")]
pub use vtcode_tui::app::*;

// ── Headless stubs (feature = "tui" disabled) ───────────────────────────────

#[cfg(not(feature = "tui"))]
mod headless {
    use std::path::PathBuf;

    use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

    use super::{
        EditingMode, InlineHeaderContext, InlineListItem, InlineListSearchConfig,
        InlineListSelection, InlineMessageKind, InlineSegment, InlineTextStyle,
        SecurePromptConfig, WizardModalMode, WizardStep,
    };

    use crate::ui::theme::ThemeStyles;

    // =====================================================================
    // Transient overlay types (Task 1.1-1.5)
    // =====================================================================

    /// Hotkey binding for transient overlays.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct TransientHotkey {
        pub key: TransientHotkeyKey,
        pub action: TransientHotkeyAction,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum TransientHotkeyKey {
        CtrlChar(char),
        Char(char),
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum TransientHotkeyAction {
        LaunchEditor,
        OpenSourceThread,
        ReloadSubagentInspector,
        GracefulStopSubagent,
        ForceCancelSubagent,
        FocusJobOutput,
        InterruptJob,
        PreviewJobSnapshot,
    }

    /// Request for list overlay (file palette, agent palette, etc.)
    #[derive(Clone, Debug)]
    pub struct ListOverlayRequest {
        pub title: String,
        pub lines: Vec<String>,
        pub footer_hint: Option<String>,
        pub items: Vec<InlineListItem>,
        pub selected: Option<InlineListSelection>,
        pub search: Option<InlineListSearchConfig>,
        pub hotkeys: Vec<TransientHotkey>,
    }

    /// Request for modal overlay (simple text dialog).
    #[derive(Clone, Debug)]
    pub struct ModalOverlayRequest {
        pub title: String,
        pub lines: Vec<String>,
        pub secure_prompt: Option<SecurePromptConfig>,
    }

    /// Request for wizard overlay (multi-step dialog).
    #[derive(Clone, Debug)]
    pub struct WizardOverlayRequest {
        pub title: String,
        pub steps: Vec<WizardStep>,
        pub current_step: usize,
        pub search: Option<InlineListSearchConfig>,
        pub mode: WizardModalMode,
    }

    /// Stub for diff overlay — headless doesn't render diffs.
    #[derive(Clone, Debug)]
    pub struct DiffOverlayRequest;

    /// Request for file palette transient.
    #[derive(Clone, Debug)]
    pub struct FilePaletteTransientRequest {
        pub files: Vec<String>,
        pub workspace: PathBuf,
        pub visible: Option<bool>,
    }

    /// Item in the agent palette.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct AgentPaletteItem {
        pub name: String,
        pub description: Option<String>,
    }

    /// Request for agent palette transient.
    #[derive(Clone, Debug)]
    pub struct AgentPaletteTransientRequest {
        pub agents: Vec<AgentPaletteItem>,
        pub visible: Option<bool>,
    }

    /// Request for task panel transient.
    #[derive(Clone, Debug)]
    pub struct TaskPanelTransientRequest {
        pub lines: Vec<String>,
        pub visible: Option<bool>,
    }

    /// Request for local agents transient.
    #[derive(Clone, Debug)]
    pub struct LocalAgentsTransientRequest {
        pub visible: Option<bool>,
    }

    /// Unified transient overlay request — wraps all overlay types.
    #[derive(Clone, Debug)]
    pub enum TransientRequest {
        Modal(ModalOverlayRequest),
        List(ListOverlayRequest),
        Wizard(WizardOverlayRequest),
        Diff(DiffOverlayRequest),
        FilePalette(FilePaletteTransientRequest),
        AgentPalette(AgentPaletteTransientRequest),
        HistoryPicker,
        SlashPalette,
        TaskPanel(TaskPanelTransientRequest),
        LocalAgents(LocalAgentsTransientRequest),
    }

    /// Submission result from a transient overlay.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum TransientSubmission {
        Selection(InlineListSelection),
        Wizard(Vec<InlineListSelection>),
        DiffApply,
        DiffReject,
        DiffProceed,
        DiffReload,
        DiffAbort,
        Hotkey(TransientHotkeyAction),
    }

    // =====================================================================
    // InlineEvent (Task 1.6 — extended)
    // =====================================================================

    /// Headless `InlineEvent` — all variants present so match arms compile.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum InlineEvent {
        Submit(String),
        QueueSubmit(String),
        Steer(String),
        ProcessLatestQueued,
        EditQueue,
        Cancel,
        Exit,
        Interrupt,
        Pause,
        Resume,
        BackgroundOperation,
        ScrollLineUp,
        ScrollLineDown,
        ScrollPageUp,
        ScrollPageDown,
        OpenFileInEditor(String),
        OpenUrl(String),
        LaunchEditor,
        ForceCancelPtySession,
        RequestInlinePromptSuggestion(String),
        ToggleMode,
        HistoryPrevious,
        HistoryNext,
    }

    // =====================================================================
    // InlineCommand (Task 1.6 — extended)
    // =====================================================================

    /// Command surface used by headless and tests.
    #[derive(Clone, Debug)]
    pub enum InlineCommand {
        AppendLine {
            kind: InlineMessageKind,
            segments: Vec<InlineSegment>,
        },
        AppendPastedMessage {
            kind: InlineMessageKind,
            text: String,
            line_count: usize,
        },
        Inline {
            kind: InlineMessageKind,
            segment: InlineSegment,
        },
        ReplaceLast {
            count: usize,
            kind: InlineMessageKind,
            lines: Vec<Vec<InlineSegment>>,
        },
        SetInput(String),
        SetEditingMode(EditingMode),
        ShowTransient(Box<TransientRequest>),
        CloseTransient,
        SetSkipConfirmations(bool),
        SetPlaceholder {
            hint: Option<String>,
            style: Option<InlineTextStyle>,
        },
        SetMessageLabels {
            agent: Option<String>,
            user: Option<String>,
        },
        SetHeaderContext {
            context: Box<InlineHeaderContext>,
        },
        SetInputStatus {
            left: Option<String>,
            right: Option<String>,
        },
        ForceRedraw,
        Shutdown,
        ClearScreen,
        CloseModal,
        SetReasoningStage(Option<String>),
    }

    // =====================================================================
    // InlineHandle (Task 1.7 — extended)
    // =====================================================================

    /// No-op handle for headless builds. All methods silently discard.
    #[derive(Clone, Debug)]
    pub struct InlineHandle {
        sender: Option<UnboundedSender<InlineCommand>>,
    }

    impl InlineHandle {
        pub fn new(sender: UnboundedSender<InlineCommand>) -> Self {
            Self {
                sender: Some(sender),
            }
        }

        pub fn new_for_tests(sender: UnboundedSender<InlineCommand>) -> Self {
            Self {
                sender: Some(sender),
            }
        }

        fn send_command(&self, command: InlineCommand) {
            if let Some(sender) = &self.sender {
                let _ = sender.send(command);
            }
        }

        pub fn append_line(&self, kind: InlineMessageKind, segments: Vec<InlineSegment>) {
            self.send_command(InlineCommand::AppendLine { kind, segments });
        }
        pub fn append_pasted_message(
            &self,
            kind: InlineMessageKind,
            text: String,
            line_count: usize,
        ) {
            self.send_command(InlineCommand::AppendPastedMessage {
                kind,
                text,
                line_count,
            });
        }
        pub fn inline(&self, kind: InlineMessageKind, segment: InlineSegment) {
            self.send_command(InlineCommand::Inline { kind, segment });
        }
        pub fn replace_last(
            &self,
            count: usize,
            kind: InlineMessageKind,
            lines: Vec<Vec<InlineSegment>>,
        ) {
            self.send_command(InlineCommand::ReplaceLast { count, kind, lines });
        }
        pub fn set_input(&self, _content: String) {
            // No-op in headless
        }
        pub fn set_editing_mode(&self, _mode: EditingMode) {
            // No-op in headless
        }
        pub fn show_transient(&self, _request: TransientRequest) {
            // No-op in headless
        }
        pub fn close_transient(&self) {
            self.send_command(InlineCommand::CloseTransient);
        }
        pub fn set_skip_confirmations(&self, _skip: bool) {
            // No-op in headless
        }
        pub fn set_placeholder(&self, hint: Option<String>) {
            self.set_placeholder_with_style(hint, None);
        }
        pub fn set_placeholder_with_style(&self, hint: Option<String>, style: Option<InlineTextStyle>) {
            self.send_command(InlineCommand::SetPlaceholder { hint, style });
        }
        pub fn set_message_labels(&self, agent: Option<String>, user: Option<String>) {
            self.send_command(InlineCommand::SetMessageLabels { agent, user });
        }
        pub fn set_header_context(&self, context: InlineHeaderContext) {
            self.send_command(InlineCommand::SetHeaderContext {
                context: Box::new(context),
            });
        }
        pub fn set_input_status(&self, left: Option<String>, right: Option<String>) {
            self.send_command(InlineCommand::SetInputStatus { left, right });
        }
        pub fn force_redraw(&self) {
            self.send_command(InlineCommand::ForceRedraw);
        }
        pub fn shutdown(&self) {
            self.send_command(InlineCommand::Shutdown);
        }
        pub fn clear_screen(&self) {
            self.send_command(InlineCommand::ClearScreen);
        }
        pub fn show_modal(
            &self,
            _title: String,
            _lines: Vec<String>,
            _secure_prompt: Option<SecurePromptConfig>,
        ) {
            // No-op in headless — show_transient is the generic method
        }
        pub fn show_list_modal(
            &self,
            _title: String,
            _lines: Vec<String>,
            _items: Vec<InlineListItem>,
            _selected: Option<InlineListSelection>,
            _search: Option<InlineListSearchConfig>,
        ) {
            // No-op in headless
        }
        pub fn close_modal(&self) {
            self.send_command(InlineCommand::CloseModal);
        }
        pub fn set_reasoning_stage(&self, stage: Option<String>) {
            self.send_command(InlineCommand::SetReasoningStage(stage));
        }
    }

    // =====================================================================
    // InlineSession
    // =====================================================================

    /// Headless session — events never arrive.
    pub struct InlineSession {
        pub handle: InlineHandle,
        pub events: UnboundedReceiver<InlineEvent>,
    }

    impl InlineSession {
        pub async fn next_event(&mut self) -> Option<InlineEvent> {
            self.events.recv().await
        }

        pub fn clone_inline_handle(&self) -> InlineHandle {
            self.handle.clone()
        }

        pub fn set_skip_confirmations(&mut self, skip: bool) {
            self.handle.set_skip_confirmations(skip);
        }
    }

    // =====================================================================
    // SessionAppearanceConfig
    // =====================================================================

    /// Headless appearance config with sensible defaults.
    #[derive(Debug, Clone, Default)]
    pub struct SessionAppearanceConfig {
        pub theme: String,
        pub ui_mode: super::UiMode,
        pub show_sidebar: bool,
        pub min_content_width: u16,
        pub min_navigation_width: u16,
        pub navigation_width_percent: u8,
        pub transcript_bottom_padding: u16,
        pub dim_completed_todos: bool,
        pub message_block_spacing: u8,
        pub layout_mode: super::LayoutModeOverride,
        pub reasoning_display_mode: super::ReasoningDisplayMode,
        pub reasoning_visible_default: bool,
        pub vim_mode: bool,
        pub screen_reader_mode: bool,
        pub reduce_motion_mode: bool,
        pub reduce_motion_keep_progress_animation: bool,
        pub customization: (),
    }

    // =====================================================================
    // Theme helper
    // =====================================================================

    /// Build an [`InlineTheme`](super::InlineTheme) from core theme styles.
    pub fn theme_from_styles(styles: &ThemeStyles) -> super::InlineTheme {
        super::theme_from_color_fields(
            styles.foreground,
            styles.background,
            styles.primary,
            styles.secondary,
            styles.tool,
            styles.tool_detail,
            styles.pty_output,
        )
    }
}

#[cfg(not(feature = "tui"))]
pub use headless::*;
