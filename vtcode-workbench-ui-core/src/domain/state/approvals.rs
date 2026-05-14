//! Approval state aggregate — pending human-in-the-loop approvals.

use serde::{Deserialize, Serialize};

use super::super::types::ToolCallId;

/// State of pending approvals.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApprovalState {
    /// Approval requests awaiting user decision.
    pub pending: Vec<ApprovalRequest>,
}

/// A single approval request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub id: ToolCallId,
    pub tool_name: String,
    pub reason: String,
    pub args: serde_json::Value,
}

impl ApprovalState {
    /// Add a new approval request.
    pub fn add(&mut self, request: ApprovalRequest) {
        if !self.pending.iter().any(|a| a.id == request.id) {
            self.pending.push(request);
        }
    }

    /// Remove an approval after the user accepts or rejects it.
    pub fn remove(&mut self, id: &ToolCallId) -> Option<ApprovalRequest> {
        if let Some(pos) = self.pending.iter().position(|a| a.id == *id) {
            Some(self.pending.remove(pos))
        } else {
            None
        }
    }

    /// Whether there are pending approvals.
    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }
}
