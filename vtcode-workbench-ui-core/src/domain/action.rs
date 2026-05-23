//! Domain actions — semantic user intents.
//!
//! Every user interaction (keyboard, mouse, touch, voice) is translated
//! into a `UiAction` by the renderer. The domain layer never sees raw
//! input events — only these meaningful commands.
//!
//! Design principle: **Interface Segregation (I in SOLID)**
//! Each variant carries only the data it needs. No god-enum with
//! twenty optional fields.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::types::{EditingMode, SessionId, SuggestionId, ToolCallId};

/// A semantic action from the user, renderer-agnostic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UiAction {
    // ─── Composer ───────────────────────────────────────────────────────
    /// User submits a message to the agent.
    SubmitMessage { text: String },

    /// Insert text at cursor (from paste, autocomplete, etc.).
    InsertText { text: String },

    /// Cancel the currently running agent turn.
    CancelCurrentRun,

    // ─── Overlays ───────────────────────────────────────────────────────
    /// Open the command palette / slash command list.
    OpenCommandPalette,

    /// Close whatever overlay is currently active.
    CloseOverlay,

    /// Execute a slash command by name.
    RunSlashCommand { command: String },

    // ─── File references ────────────────────────────────────────────────
    /// Open the file picker modal.
    OpenFilePicker,

    /// Mention a file in the composer (via `@path`).
    MentionFile { path: PathBuf },

    /// Select an item from a suggestion list.
    SelectSuggestion { id: SuggestionId },

    // ─── Tool calls ─────────────────────────────────────────────────────
    /// Approve a pending tool call.
    AcceptToolCall { id: ToolCallId },

    /// Reject a pending tool call.
    RejectToolCall { id: ToolCallId },

    // ─── Session lifecycle ──────────────────────────────────────────────
    /// Compact the conversation context.
    CompactContext,

    /// Resume a previous session.
    ResumeSession { id: SessionId },

    /// Fork the current session into a new branch.
    ForkSession { id: SessionId },

    /// Save the current session to the sessions list.
    SaveSession { name: String },

    /// Load a saved session (produces ResumeSession effect).
    LoadSession { id: SessionId },

    /// Fork the current session (produces ForkSession effect).
    ForkCurrentSession,

    // ─── Navigation ─────────────────────────────────────────────────────
    /// Scroll the timeline by delta lines.
    ScrollTimeline { delta: i32 },

    /// Move keyboard focus to the composer.
    FocusComposer,

    /// Move keyboard focus to the timeline.
    FocusTimeline,

    // ─── Layout ─────────────────────────────────────────────────────────
    /// Window / panel resized.
    Resize { width: u32, height: u32 },

    /// Toggle the editing mode (Edit → Auto → Plan → Edit).
    ToggleEditingMode,

    /// Set the editing mode explicitly.
    SetEditingMode { mode: EditingMode },

    // ─── Settings ─────────────────────────────────────────────────────────
    /// Open the settings panel.
    OpenSettings,

    /// Close the settings panel.
    CloseSettings,

    /// Toggle settings panel open/closed.
    ToggleSettings,

    /// Update the active theme.
    SetTheme { theme: crate::domain::state::Theme },

    /// Update the font size.
    SetFontSize { size: u8 },

    /// Update the LLM provider.
    SetProvider { provider: String },

    /// Update the LLM model.
    SetModel { model: String },

    // ─── MCP ──────────────────────────────────────────────────────────────
    /// Open the MCP panel.
    OpenMcpPanel,

    /// Close the MCP panel.
    CloseMcpPanel,

    /// Toggle the MCP panel open/closed.
    ToggleMcpPanel,

    /// Enable or disable a specific MCP tool.
    SetMcpToolEnabled {
        server: String,
        tool: String,
        enabled: bool,
    },

    /// Connect to an MCP server.
    ConnectMcpServer { name: String },

    /// Disconnect from an MCP server.
    DisconnectMcpServer { name: String },

    // ─── Collaboration ───────────────────────────────────────────────────────
    /// Activate collaboration mode.
    ActivateCollab,

    /// Deactivate collaboration mode.
    DeactivateCollab,

    /// Join a collaboration session by invite code.
    JoinCollabSession { invite_code: String },

    /// Leave the current collaboration session.
    LeaveCollabSession,

    /// Update the local user's cursor position.
    UpdateCursorPosition {
        file: String,
        line: u32,
        column: u32,
    },

    /// A remote user joined the session.
    CollabUserJoined {
        id: String,
        name: String,
        avatar: String,
        color: String,
    },

    /// A remote user left the session.
    CollabUserLeft { id: String },

    /// A remote user's cursor moved.
    CollabCursorMoved {
        user_id: String,
        file: String,
        line: u32,
        column: u32,
    },
}
