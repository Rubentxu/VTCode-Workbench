//! Translation layer between ui-core domain types and the inline protocol.
//!
//! This module provides pure functions that map:
//! - `InlineCommand` (from runtime) → `RuntimeEvent` (for the reducer)
//! - `UiEffect` (from the reducer) → `InlineEvent` (for the runtime)
//!
//! Design principle: **Pure translation, no side effects**
//! These functions are stateless and testable. The bridge itself only
//! orchestrates channels; the translation logic lives here.

use serde::{Deserialize, Serialize};

use crate::domain::effect::UiEffect;
use crate::domain::event::RuntimeEvent;
use crate::domain::types::{ChangeType, EditingMode, ToolCallId, ToolCallStatus};

// ─── Incoming: protocol message → RuntimeEvent ────────────────────────────

/// Raw message from the runtime, before translation.
///
/// This is a renderer-agnostic representation of what the inline protocol
/// carries. Each renderer adapter (TUI, WS, Tauri) produces these from
/// its native protocol types.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IncomingMessage {
    /// Streaming text delta from the assistant.
    AssistantDelta { content: String },

    /// Streaming text delta from a tool.
    ToolOutput { tool_name: String, content: String },

    /// A tool call was requested by the agent.
    ToolCallRequested {
        id: String,
        tool_name: String,
        args: serde_json::Value,
        requires_approval: bool,
    },

    /// A tool call completed.
    ToolCallComplete { id: String, status: ToolCallStatus },

    /// An error message from the runtime.
    Error { message: String },

    /// Status/informational message.
    Info { message: String },

    /// Editing mode changed.
    EditingModeChanged { mode: EditingMode },

    /// Reasoning stage changed.
    ReasoningStage { stage: Option<String> },

    /// Session metadata updated.
    SessionMetadata {
        provider: String,
        model: String,
        workspace: String,
    },

    /// Session ended.
    SessionEnded,

    /// Input was enabled or disabled.
    InputEnabled { enabled: bool },

    /// Files were changed by the agent.
    FilesChanged { paths: Vec<(std::path::PathBuf, ChangeType)> },
}

/// Translate an incoming protocol message to a RuntimeEvent.
///
/// Returns `None` for messages that are renderer-specific and should
/// be handled locally (e.g., theme changes, cursor visibility).
pub fn translate_incoming(msg: IncomingMessage) -> Option<RuntimeEvent> {
    match msg {
        IncomingMessage::AssistantDelta { content } => {
            Some(RuntimeEvent::AssistantDelta { content })
        }
        IncomingMessage::ToolOutput { content, .. } => {
            // Tool output is treated as assistant delta for now.
            // When we have tool call tracking, this becomes ToolCallOutput.
            Some(RuntimeEvent::AssistantDelta { content: format!("{}\n", content) })
        }
        IncomingMessage::ToolCallRequested {
            id,
            tool_name,
            args,
            requires_approval,
        } => {
            if requires_approval {
                Some(RuntimeEvent::ApprovalRequired {
                    id: ToolCallId::from_string(id),
                    tool_name,
                    reason: "Tool call requires approval".to_string(),
                    args,
                })
            } else {
                Some(RuntimeEvent::ToolCallRequested {
                    id: ToolCallId::from_string(id),
                    tool_name,
                    args,
                    requires_approval,
                })
            }
        }
        IncomingMessage::ToolCallComplete { id, status } => {
            Some(RuntimeEvent::ToolCallComplete {
                id: ToolCallId::from_string(id),
                status,
            })
        }
        IncomingMessage::Error { message } => {
            Some(RuntimeEvent::Error { message })
        }
        IncomingMessage::Info { message } => {
            Some(RuntimeEvent::StatusUpdate { message })
        }
        IncomingMessage::EditingModeChanged { mode } => {
            Some(RuntimeEvent::EditingModeChanged { mode })
        }
        IncomingMessage::ReasoningStage { stage } => {
            Some(RuntimeEvent::ReasoningStage { stage })
        }
        IncomingMessage::SessionMetadata {
            provider,
            model,
            workspace,
        } => Some(RuntimeEvent::SessionMetadata {
            provider,
            model,
            workspace: workspace.clone(),
            workspace_root: std::path::PathBuf::from(workspace),
        }),
        IncomingMessage::SessionEnded => Some(RuntimeEvent::SessionEnded),
        IncomingMessage::InputEnabled { .. } => {
            // Renderer-specific — no domain event
            None
        }
        IncomingMessage::FilesChanged { paths } => Some(RuntimeEvent::FilesChanged {
            changes: paths
                .into_iter()
                .map(|(path, change_type)| crate::domain::event::FileChange {
                    path,
                    change_type,
                })
                .collect(),
        }),
    }
}

// ─── Outgoing: UiEffect → protocol message ────────────────────────────────

/// Raw message to send to the runtime, after translation.
///
/// Renderer-agnostic representation of outgoing commands.
/// Each renderer adapter converts these to its native protocol types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OutgoingMessage {
    /// Submit user text to the agent.
    Submit { text: String },

    /// Cancel the current run.
    Cancel,

    /// Approve a tool call.
    Approve { id: String },

    /// Reject a tool call.
    Reject { id: String },
}

/// Translate a UiEffect to an outgoing protocol message.
///
/// Returns `None` for effects that are handled locally without
/// contacting the runtime (e.g., file suggestions, slash commands).
pub fn translate_outgoing(effect: UiEffect) -> Option<OutgoingMessage> {
    match effect {
        UiEffect::SendMessageToAgent { text } => {
            Some(OutgoingMessage::Submit { text })
        }
        UiEffect::CancelRun => Some(OutgoingMessage::Cancel),
        UiEffect::ApproveToolCall { id } => {
            Some(OutgoingMessage::Approve { id: id.to_string() })
        }
        UiEffect::RejectToolCall { id } => {
            Some(OutgoingMessage::Reject { id: id.to_string() })
        }
        // These effects are handled locally — no runtime message needed
        UiEffect::CompactContext => None,
        UiEffect::ResumeSession { .. } => None,
        UiEffect::ForkSession { .. } => None,
        UiEffect::LoadFileSuggestions { .. } => None,
        UiEffect::LoadSlashCommands => None,
        // Visual effects — handled by the renderer directly
        UiEffect::ApplyTheme { .. } => None,
        UiEffect::ApplyFontSize { .. } => None,
        // MCP effects — renderer manages server connections locally
        UiEffect::ConnectMcpServer { .. } => None,
        UiEffect::DisconnectMcpServer { .. } => None,
        UiEffect::SetMcpToolEnabled { .. } => None,
        // Collaboration effects — handled locally or via separate collab channel
        UiEffect::JoinCollabSession { .. } => None,
        UiEffect::LeaveCollabSession => None,
        UiEffect::BroadcastCursor { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assistant_delta_translates() {
        let msg = IncomingMessage::AssistantDelta {
            content: "Hello".to_string(),
        };
        let event = translate_incoming(msg).unwrap();
        assert_eq!(
            event,
            RuntimeEvent::AssistantDelta {
                content: "Hello".to_string()
            }
        );
    }

    #[test]
    fn editing_mode_translates() {
        let msg = IncomingMessage::EditingModeChanged {
            mode: EditingMode::Plan,
        };
        let event = translate_incoming(msg).unwrap();
        assert_eq!(
            event,
            RuntimeEvent::EditingModeChanged {
                mode: EditingMode::Plan
            }
        );
    }

    #[test]
    fn input_enabled_is_none() {
        let msg = IncomingMessage::InputEnabled { enabled: true };
        assert!(translate_incoming(msg).is_none());
    }

    #[test]
    fn submit_effect_translates() {
        let effect = UiEffect::SendMessageToAgent {
            text: "hello agent".to_string(),
        };
        let outgoing = translate_outgoing(effect).unwrap();
        assert_eq!(
            outgoing,
            OutgoingMessage::Submit {
                text: "hello agent".to_string()
            }
        );
    }

    #[test]
    fn cancel_effect_translates() {
        let effect = UiEffect::CancelRun;
        let outgoing = translate_outgoing(effect).unwrap();
        assert_eq!(outgoing, OutgoingMessage::Cancel);
    }

    #[test]
    fn load_file_suggestions_is_none() {
        let effect = UiEffect::LoadFileSuggestions {
            query: "src".to_string(),
            workspace_root: std::path::PathBuf::from("/tmp"),
        };
        assert!(translate_outgoing(effect).is_none());
    }

    #[test]
    fn tool_call_with_approval_becomes_approval_required() {
        let msg = IncomingMessage::ToolCallRequested {
            id: "tc-1".to_string(),
            tool_name: "write_file".to_string(),
            args: serde_json::json!({"path": "/tmp/test.rs"}),
            requires_approval: true,
        };
        let event = translate_incoming(msg).unwrap();
        match event {
            RuntimeEvent::ApprovalRequired { id, tool_name, .. } => {
                assert_eq!(id.as_str(), "tc-1");
                assert_eq!(tool_name, "write_file");
            }
            _ => panic!("Expected ApprovalRequired, got {:?}", event),
        }
    }

    #[test]
    fn tool_call_without_approval_becomes_requested() {
        let msg = IncomingMessage::ToolCallRequested {
            id: "tc-2".to_string(),
            tool_name: "read_file".to_string(),
            args: serde_json::json!({"path": "/tmp/test.rs"}),
            requires_approval: false,
        };
        let event = translate_incoming(msg).unwrap();
        match event {
            RuntimeEvent::ToolCallRequested {
                id, tool_name, ..
            } => {
                assert_eq!(id.as_str(), "tc-2");
                assert_eq!(tool_name, "read_file");
            }
            _ => panic!("Expected ToolCallRequested, got {:?}", event),
        }
    }
}
