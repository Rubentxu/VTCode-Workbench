//! Domain events — notifications from the runtime to the UI.
//!
//! These represent facts that have already happened in the agent runtime.
//! The UI applies them to update its state. They are the "push" channel:
//! runtime → UI.
//!
//! Design principle: **Open/Closed (O in SOLID)**
//! New event types can be added without modifying existing handlers.
//! Each event carries all the data needed to update state.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::types::{ChangeType, EditingMode, SessionId, ToolCallId, ToolCallStatus};

/// An event from the agent runtime that the UI must react to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RuntimeEvent {
    // ─── Assistant response ─────────────────────────────────────────────
    /// Streaming delta of assistant's response text.
    AssistantDelta { content: String },

    /// Assistant's response turn is complete.
    AssistantComplete,

    // ─── Tool calls ─────────────────────────────────────────────────────
    /// The agent wants to execute a tool.
    ToolCallRequested {
        id: ToolCallId,
        tool_name: String,
        args: serde_json::Value,
        requires_approval: bool,
    },

    /// Partial or complete output from a running tool.
    ToolCallOutput {
        id: ToolCallId,
        output: String,
        is_complete: bool,
    },

    /// Tool invocation finished.
    ToolCallComplete {
        id: ToolCallId,
        status: ToolCallStatus,
    },

    // ─── Approvals ──────────────────────────────────────────────────────
    /// A tool call requires explicit human approval.
    ApprovalRequired {
        id: ToolCallId,
        tool_name: String,
        reason: String,
        args: serde_json::Value,
    },

    // ─── Session lifecycle ──────────────────────────────────────────────
    /// A new session has been started.
    SessionStarted { id: SessionId },

    /// The current session has ended.
    SessionEnded,

    /// Session metadata has been updated.
    SessionMetadata {
        provider: String,
        model: String,
        workspace: String,
        workspace_root: PathBuf,
    },

    // ─── Context management ─────────────────────────────────────────────
    /// The context was compacted.
    ContextCompacted,

    // ─── File changes ───────────────────────────────────────────────────
    /// One or more files were modified by the agent.
    FilesChanged {
        changes: Vec<FileChange>,
    },

    // ─── Status ─────────────────────────────────────────────────────────
    /// Status update for the status bar.
    StatusUpdate { message: String },

    /// Reasoning stage changed.
    ReasoningStage { stage: Option<String> },

    /// Editing mode changed.
    EditingModeChanged { mode: EditingMode },

    // ─── Errors ─────────────────────────────────────────────────────────
    /// An error occurred in the runtime.
    Error { message: String },
}

/// A single file change event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileChange {
    pub path: PathBuf,
    pub change_type: ChangeType,
}
