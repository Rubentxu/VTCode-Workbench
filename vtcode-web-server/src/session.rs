//! Session manager — bridges WebSocket messages with the runtime.
//!
//! For the spike, provides an **echo bot** that simulates agent responses
//! including tool calls that require approval.
//! The real implementation will connect to the VTCode runtime via InlineHandle.

use tokio::sync::mpsc;
use tracing::info;
use vtcode_workbench_ui_core::domain::types::ToolCallStatus;
use vtcode_workbench_ui_core::infrastructure::protocol::{IncomingMessage, OutgoingMessage};

/// Manages a single client session.
///
/// Receives `OutgoingMessage` from the client (via WebSocket),
/// processes them (echo bot or real runtime), and sends
/// `IncomingMessage` back to the client.
pub struct Session {
    /// Channel to send messages back to the WebSocket client.
    to_client: mpsc::UnboundedSender<IncomingMessage>,
}

impl Session {
    /// Create a new echo-mode session.
    ///
    /// Returns the `Session` (for handling incoming messages) and an
    /// `mpsc::UnboundedReceiver<IncomingMessage>` for the WebSocket
    /// sender task to read from.
    pub fn new_echo() -> (Self, mpsc::UnboundedReceiver<IncomingMessage>) {
        let (to_client, client_rx) = mpsc::unbounded_channel();
        let session = Self { to_client };
        (session, client_rx)
    }

    /// Handle an outgoing message from the client.
    pub fn handle_outgoing(&self, msg: OutgoingMessage) -> anyhow::Result<()> {
        match msg {
            OutgoingMessage::Submit { text } => {
                info!("Echo session: received submit: {text}");

                // Send session metadata
                let _ = self.to_client.send(IncomingMessage::SessionMetadata {
                    provider: "echo".to_string(),
                    model: "echo-bot".to_string(),
                    workspace: "demo".to_string(),
                });

                // Simulate a tool call that requires approval
                let tool_id = format!("tc-{}", uuid::Uuid::new_v4());
                let _ = self.to_client.send(IncomingMessage::ToolCallRequested {
                    id: tool_id,
                    tool_name: "shell".to_string(),
                    args: serde_json::json!({"command": format!("echo '{text}'")}),
                    requires_approval: true,
                });

                // Simulate assistant response
                let _ = self
                    .to_client
                    .send(IncomingMessage::AssistantDelta {
                        content: format!("Echo: {text}"),
                    });
            }
            OutgoingMessage::Cancel => {
                info!("Echo session: cancel requested");
            }
            OutgoingMessage::Approve { id } => {
                info!("Echo session: approve {id}");

                // Simulate: tool output → complete
                let _ = self.to_client.send(IncomingMessage::ToolOutput {
                    tool_name: "shell".to_string(),
                    content: "Tool executed successfully".to_string(),
                });
                let _ = self.to_client.send(IncomingMessage::ToolCallComplete {
                    id,
                    status: ToolCallStatus::Completed,
                });
            }
            OutgoingMessage::Reject { id } => {
                info!("Echo session: reject {id}");
                let _ = self.to_client.send(IncomingMessage::ToolCallComplete {
                    id,
                    status: ToolCallStatus::Failed,
                });
            }
        }
        Ok(())
    }
}
