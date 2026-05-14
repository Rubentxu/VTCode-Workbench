//! Tool state aggregate — tracks running and completed tool invocations.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::super::types::{ToolCallId, ToolCallStatus};

/// State of all tool invocations.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolState {
    /// Currently running or pending tools.
    pub running: Vec<ToolRun>,

    /// Completed tool runs (kept for the session lifetime).
    pub completed: Vec<ToolRun>,
}

/// A single tool invocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRun {
    pub id: ToolCallId,
    pub tool_name: String,
    pub args: serde_json::Value,
    pub status: ToolCallStatus,
    pub output: Option<String>,
    pub requires_approval: bool,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl ToolState {
    /// Add a new pending tool call.
    pub fn add_pending(
        &mut self,
        id: ToolCallId,
        tool_name: String,
        args: serde_json::Value,
        requires_approval: bool,
    ) {
        self.running.push(ToolRun {
            id,
            tool_name,
            args,
            status: ToolCallStatus::Pending,
            output: None,
            requires_approval,
            started_at: Utc::now(),
            completed_at: None,
        });
    }

    /// Transition a tool from pending to running.
    pub fn mark_running(&mut self, id: &ToolCallId) {
        if let Some(tool) = self.running.iter_mut().find(|t| t.id == *id) {
            tool.status = ToolCallStatus::Running;
        }
    }

    /// Append output to a running tool.
    pub fn append_output(&mut self, id: &ToolCallId, output: &str) {
        if let Some(tool) = self.running.iter_mut().find(|t| t.id == *id) {
            if let Some(existing) = &mut tool.output {
                existing.push_str(output);
            } else {
                tool.output = Some(output.to_string());
            }
        }
    }

    /// Complete a tool call and move it to the completed list.
    pub fn complete(&mut self, id: &ToolCallId, success: bool) {
        if let Some(pos) = self.running.iter().position(|t| t.id == *id) {
            let mut tool = self.running.remove(pos);
            tool.status = if success {
                ToolCallStatus::Completed
            } else {
                ToolCallStatus::Failed
            };
            tool.completed_at = Some(Utc::now());
            self.completed.push(tool);
        }
    }

    /// Get a reference to a tool by ID (running or completed).
    pub fn get(&self, id: &ToolCallId) -> Option<&ToolRun> {
        self.running
            .iter()
            .find(|t| t.id == *id)
            .or_else(|| self.completed.iter().find(|t| t.id == *id))
    }

    /// Whether there are any pending approvals.
    pub fn has_pending_approvals(&self) -> bool {
        self.running
            .iter()
            .any(|t| t.requires_approval && t.status == ToolCallStatus::Pending)
    }
}
