//! Domain effects — side-effects produced by the reducer.
//!
//! The reducer is a pure function: `(state, action) → (state, effects)`.
//! Effects are the "what needs to happen" without the "how".
//! The application layer interprets effects via the RuntimeBridge.
//!
//! Design principle: **Dependency Inversion (D in SOLID)**
//! The domain defines what it needs (this enum). The infrastructure
//! provides the how (RuntimeBridge implementation).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::types::{SessionId, ToolCallId};
use crate::domain::state::Theme;

/// A side-effect that the domain requests the infrastructure to perform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UiEffect {
    /// Send a user message to the agent runtime.
    SendMessageToAgent { text: String },

    /// Cancel the current agent run.
    CancelRun,

    /// Approve a tool call that requires human approval.
    ApproveToolCall { id: ToolCallId },

    /// Reject a tool call that requires human approval.
    RejectToolCall { id: ToolCallId },

    /// Compact the conversation context to free up token budget.
    CompactContext,

    /// Resume a previously saved session.
    ResumeSession { id: SessionId },

    /// Fork the current session into a new branch.
    ForkSession { id: SessionId },

    /// Load file suggestions matching a query for the file picker.
    LoadFileSuggestions {
        query: String,
        workspace_root: PathBuf,
    },

    /// Load slash command definitions from the runtime.
    LoadSlashCommands,

    /// Apply a theme to the renderer.
    ApplyTheme { theme: Theme },

    /// Apply a font size to the renderer.
    ApplyFontSize { size: u8 },

    // ─── MCP ──────────────────────────────────────────────────────────────
    /// Connect to an MCP server.
    ConnectMcpServer { name: String },

    /// Disconnect from an MCP server.
    DisconnectMcpServer { name: String },

    /// Enable or disable an MCP tool.
    SetMcpToolEnabled {
        server: String,
        tool: String,
        enabled: bool,
    },

    // ─── Collaboration ───────────────────────────────────────────────────────
    /// Join a collaboration session.
    JoinCollabSession { invite_code: String },

    /// Leave the collaboration session.
    LeaveCollabSession,

    /// Broadcast cursor position to collaborators.
    BroadcastCursor {
        file: String,
        line: u32,
        column: u32,
    },
}
