//! Session manager — bridges WebSocket messages with the runtime.
//!
//! For the spike, provides an **echo bot** that simulates agent responses.
//! The real implementation will connect to the VTCode runtime via InlineHandle.

use tokio::sync::mpsc;
use tracing::info;
use vtcode_workbench_ui_core::infrastructure::protocol::{
    IncomingMessage, OutgoingMessage,
};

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

                // Send session metadata first
                let _ = self.to_client.send(IncomingMessage::SessionMetadata {
                    provider: "echo".to_string(),
                    model: "echo-bot".to_string(),
                    workspace: "demo".to_string(),
                });

                // Simulate assistant streaming response
                let response = format!("Echo: {text}");
                let _ = self
                    .to_client
                    .send(IncomingMessage::AssistantDelta { content: response });
                // SessionEnded signals the response is complete
                // (no AssistantComplete variant exists — we use SessionEnded
                //  or just stop sending deltas)
            }
            OutgoingMessage::Cancel => {
                info!("Echo session: cancel requested");
            }
            OutgoingMessage::Approve { id } => {
                info!("Echo session: approve {id}");
            }
            OutgoingMessage::Reject { id } => {
                info!("Echo session: reject {id}");
            }
        }
        Ok(())
    }
}
