//! Sessions state — saved sessions list for resume/fork.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::super::types::SessionId;

/// A saved session summary for display in the session list.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    /// Unique session identifier.
    pub id: SessionId,

    /// Human-readable name for the session.
    pub name: String,

    /// Parent session ID if this was forked (None for root sessions).
    pub forked_from: Option<SessionId>,

    /// When the session was created.
    pub created_at: DateTime<Utc>,

    /// When the session was last active.
    pub last_active_at: DateTime<Utc>,

    /// LLM provider.
    pub provider: String,

    /// LLM model.
    pub model: String,

    /// Workspace name.
    pub workspace_name: String,

    /// Number of messages in the conversation.
    pub message_count: usize,
}

/// State that holds all saved sessions.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionsState {
    /// All saved sessions.
    pub sessions: Vec<SessionSummary>,

    /// Currently loaded session ID (if any).
    pub current_id: Option<SessionId>,
}

impl SessionsState {
    /// Add a new session to the list.
    pub fn add(&mut self, summary: SessionSummary) {
        self.sessions.push(summary);
    }

    /// Find a session by ID.
    pub fn find(&self, id: &SessionId) -> Option<&SessionSummary> {
        self.sessions.iter().find(|s| &s.id == id)
    }

    /// Remove a session by ID.
    pub fn remove(&mut self, id: &SessionId) {
        self.sessions.retain(|s| &s.id != id);
    }

    /// Get all sessions sorted by last_active_at descending.
    pub fn recent(&self) -> Vec<&SessionSummary> {
        let mut sessions: Vec<_> = self.sessions.iter().collect();
        sessions.sort_by(|a, b| b.last_active_at.cmp(&a.last_active_at));
        sessions
    }
}
