//! Session aggregate root — the identity of the user's current interaction.
//!
/// Holds session metadata (provider, model, workspace) and identity.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::super::types::{EditingMode, SessionId};

/// Aggregate root for a session's UI state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionUiState {
    /// Unique session identifier.
    pub id: Option<SessionId>,

    /// Display name of the LLM provider (e.g. "OpenAI", "Anthropic").
    pub provider: String,

    /// Display name of the model (e.g. "gpt-4o", "claude-sonnet-4-20250514").
    pub model: String,

    /// Display name of the workspace.
    pub workspace_name: String,

    /// Absolute path to the workspace root.
    pub workspace_root: Option<PathBuf>,

    /// Current editing mode.
    pub editing_mode: EditingMode,

    /// Whether the agent is currently processing.
    pub is_running: bool,

    /// Whether the session has been initialized.
    pub is_initialized: bool,
}

impl Default for SessionUiState {
    fn default() -> Self {
        Self {
            id: None,
            provider: String::new(),
            model: String::new(),
            workspace_name: String::new(),
            workspace_root: None,
            editing_mode: EditingMode::default(),
            is_running: false,
            is_initialized: false,
        }
    }
}

impl SessionUiState {
    /// Mark the session as running (agent is processing).
    pub fn start_run(&mut self) {
        self.is_running = true;
    }

    /// Mark the session as idle (agent finished).
    pub fn end_run(&mut self) {
        self.is_running = false;
    }
}
