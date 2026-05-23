//! UiSnapshot — the complete, serializable view of UI state.
//!
//! This is the single type that renderers consume. It is produced by
//! projecting the `UiState` aggregate into a flat, renderer-friendly
//! structure.
//!
//! **Invariant**: `UiSnapshot` must be `Serialize + Deserialize + Clone + Debug`.
//! It may travel over WebSocket, be stored as a golden test, etc.

use std::path::PathBuf;

use crate::domain::state::Theme;
use serde::{Deserialize, Serialize};

/// Complete renderer-agnostic snapshot of the UI state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiSnapshot {
    /// Session metadata (provider, model, workspace).
    pub session: SessionView,

    /// Timeline of conversation items.
    pub timeline: Vec<TimelineItemView>,

    /// Composer input state.
    pub composer: ComposerView,

    /// Command palette overlay (None = hidden).
    pub command_palette: Option<CommandPaletteView>,

    /// File picker overlay (None = hidden).
    pub file_picker: Option<FilePickerView>,

    /// Pending approval requests.
    pub approvals: Vec<ApprovalView>,

    /// Running and recently completed tool calls.
    pub running_tools: Vec<ToolRunView>,

    /// File diffs/changes.
    pub diffs: Vec<FileDiffView>,

    /// Semantic layout panel state.
    pub panels: PanelView,

    /// Status bar items.
    pub status_bar: StatusBarView,

    /// Settings panel state.
    pub settings: SettingsView,

    /// Saved sessions for resume/fork.
    pub sessions: SessionsView,

    /// MCP server connections and tools.
    pub mcp: McpView,

    /// Collaboration state.
    pub collab: CollabView,
}

impl Default for UiSnapshot {
    fn default() -> Self {
        Self {
            session: SessionView::default(),
            timeline: Vec::new(),
            composer: ComposerView::default(),
            command_palette: None,
            file_picker: None,
            approvals: Vec::new(),
            running_tools: Vec::new(),
            diffs: Vec::new(),
            panels: PanelView::default(),
            status_bar: StatusBarView::default(),
            settings: SettingsView::default(),
            sessions: SessionsView::default(),
            mcp: McpView::default(),
            collab: CollabView::default(),
        }
    }
}

// ─── View structs ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionView {
    pub provider: String,
    pub model: String,
    pub workspace_name: String,
    pub workspace_root: Option<PathBuf>,
    pub editing_mode: String,
    pub is_running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineItemView {
    pub id: String,
    pub item_type: TimelineItemType,
    pub content: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TimelineItemType {
    UserMessage,
    AssistantMessage { streaming: bool },
    ToolCall { tool_name: String, status: String },
    SystemMessage,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComposerView {
    pub text: String,
    pub placeholder: String,
    pub mentioned_files: Vec<String>,
    pub is_focused: bool,
    pub is_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandPaletteView {
    pub query: String,
    pub suggestions: Vec<CommandSuggestionView>,
    pub selected_index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandSuggestionView {
    pub id: String,
    pub label: String,
    pub description: String,
    pub command_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePickerView {
    pub query: String,
    pub suggestions: Vec<FileSuggestionView>,
    pub selected_index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSuggestionView {
    pub path: String,
    pub display_name: String,
    pub relative_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalView {
    pub id: String,
    pub tool_name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRunView {
    pub id: String,
    pub tool_name: String,
    pub status: String,
    pub output: Option<String>,
    pub requires_approval: bool,
    pub elapsed_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDiffView {
    pub path: String,
    pub change_type: String,
    pub is_expanded: bool,
    pub hunks: Vec<DiffHunkView>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffHunkView {
    pub old_start: u32,
    pub new_start: u32,
    pub lines: Vec<DiffLineView>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffLineView {
    pub line_type: String,
    pub content: String,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PanelView {
    pub active_panel: String,
    pub sidebar_visible: bool,
    pub inspector_visible: bool,
    pub drawer_visible: bool,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StatusBarView {
    pub items: Vec<StatusBarItemView>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusBarItemView {
    pub label: String,
    pub value: String,
    pub tone: String,
}

/// Settings view — serializable snapshot of user preferences.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SettingsView {
    /// Whether the settings panel is open.
    pub is_open: bool,

    /// Current theme.
    pub theme: Theme,

    /// Font size in pixels.
    pub font_size: u8,

    /// LLM provider.
    pub provider: String,

    /// LLM model.
    pub model: String,
}

/// Sessions view — list of saved sessions for resume/fork.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionsView {
    /// All saved sessions.
    pub sessions: Vec<SessionSummaryView>,

    /// Currently active session ID.
    pub current_id: Option<String>,
}

/// A single saved session summary for the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummaryView {
    pub id: String,
    pub name: String,
    pub forked_from: Option<String>,
    pub created_at: String,
    pub last_active_at: String,
    pub provider: String,
    pub model: String,
    pub workspace_name: String,
    pub message_count: usize,
}

/// MCP view — connection status and tools.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct McpView {
    /// Whether the MCP panel is open.
    pub is_open: bool,

    /// All MCP servers and their tools.
    pub servers: Vec<McpServerView>,
}

/// Connection status for an MCP server.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum McpServerStatusView {
    Connected,
    Connecting,
    Disconnected,
    Error { message: String },
}

/// An MCP tool available in the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolView {
    pub name: String,
    pub description: String,
    pub provider: String,
    pub enabled: bool,
}

/// An MCP server in the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerView {
    pub name: String,
    pub status: McpServerStatusView,
    pub tools: Vec<McpToolView>,
}

/// Collaboration view — users and presence.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CollabView {
    /// Whether collaboration mode is active.
    pub is_active: bool,

    /// Local user (self).
    pub local_user: Option<CollabUserView>,

    /// Remote collaborators.
    pub remote_users: Vec<CollabUserView>,
}

impl CollabView {
    /// Check if there are any remote users.
    pub fn has_remote_users(&self) -> bool {
        !self.remote_users.is_empty()
    }
}

/// Connection status for a collaborator in the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum CollabUserStatusView {
    Connected,
    Connecting,
    Disconnected,
}

/// A collaborator's view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollabUserView {
    pub id: String,
    pub name: String,
    pub avatar: String,
    pub color: String,
    pub status: CollabUserStatusView,
    pub cursor: Option<CursorPositionView>,
}

/// Cursor position in a file (UI view).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorPositionView {
    pub file: String,
    pub line: u32,
    pub column: u32,
}
