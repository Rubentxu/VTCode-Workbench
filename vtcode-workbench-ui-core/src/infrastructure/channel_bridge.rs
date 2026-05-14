//! Channel-based RuntimeBridge for TUI and test environments.
//!
//! This bridge communicates through `tokio::sync::mpsc` channels,
//! translating between the renderer-agnostic protocol messages
//! (`IncomingMessage` / `OutgoingMessage`) and the domain types
//! (`RuntimeEvent` / `UiEffect`).
//!
//! The TUI adapter in `vtcode-tui` connects the other end of these
//! channels to the `InlineHandle`, translating `InlineCommand` ↔
//! `IncomingMessage` and `OutgoingMessage` ↔ `InlineEvent`.
//!
//! ## Architecture
//!
//! ```text
//! vtcode-tui (InlineHandle)
//!     ↕ InlineCommand / InlineEvent
//! TuiAdapter (in vtcode-tui)
//!     ↕ IncomingMessage / OutgoingMessage
//! ChannelBridge (in ui-core)
//!     ↕ RuntimeEvent / UiEffect
//! Reducer (pure)
//! ```

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::mpsc;

use crate::application::bridge::{RuntimeBridge, RuntimeEventStream};
use crate::domain::effect::UiEffect;
use crate::domain::event::RuntimeEvent;

use super::protocol::{translate_incoming, translate_outgoing, IncomingMessage, OutgoingMessage};

/// Channel-based bridge for communicating with a runtime via mpsc channels.
///
/// The bridge owns:
/// - An `outgoing_tx` sender to send `OutgoingMessage`s to the runtime adapter
/// - An `incoming_rx` receiver to receive `IncomingMessage`s from the runtime adapter
///
/// The adapter (in vtcode-tui or elsewhere) owns the other ends of these channels.
pub struct ChannelBridge {
    /// Send outgoing messages to the runtime adapter.
    outgoing_tx: mpsc::Sender<OutgoingMessage>,

    /// Is the runtime still alive?
    alive: Arc<AtomicBool>,
}

impl ChannelBridge {
    /// Create a new channel bridge with the given outgoing sender.
    ///
    /// Returns `(bridge, incoming_tx)` where `incoming_tx` is used by
    /// the runtime adapter to send messages INTO the bridge.
    pub fn new(
        outgoing_tx: mpsc::Sender<OutgoingMessage>,
    ) -> (Self, mpsc::Sender<IncomingMessage>) {
        let (incoming_tx, _incoming_rx) = mpsc::channel::<IncomingMessage>(256);
        let alive = Arc::new(AtomicBool::new(true));

        let bridge = Self {
            outgoing_tx,
            alive,
        };

        (bridge, incoming_tx)
    }

    /// Create a bridge from existing channels (for testing).
    pub fn from_channels(
        outgoing_tx: mpsc::Sender<OutgoingMessage>,
    ) -> Self {
        let alive = Arc::new(AtomicBool::new(true));
        Self {
            outgoing_tx,
            alive,
        }
    }

    /// Mark the runtime as dead.
    pub fn mark_dead(&self) {
        self.alive.store(false, Ordering::Relaxed);
    }

    /// Subscribe to incoming messages as a stream of RuntimeEvents.
    ///
    /// Translates each `IncomingMessage` to a `RuntimeEvent`, filtering
    /// out messages that have no domain mapping (renderer-specific).
    pub fn subscribe_from_rx(
        &self,
        mut rx: mpsc::Receiver<IncomingMessage>,
    ) -> RuntimeEventStream {
        Box::pin(async_stream::stream! {
            while let Some(msg) = rx.recv().await {
                if let Some(event) = translate_incoming(msg) {
                    yield event;
                }
            }
        })
    }
}

#[async_trait]
impl RuntimeBridge for ChannelBridge {
    async fn execute_effects(&self, effects: Vec<UiEffect>) -> anyhow::Result<()> {
        for effect in effects {
            if let Some(outgoing) = translate_outgoing(effect) {
                self.outgoing_tx
                    .send(outgoing)
                    .await
                    .map_err(|e| anyhow::anyhow!("Channel closed: {}", e))?;
            }
            // Effects that translate to None are handled locally — skip
        }
        Ok(())
    }

    fn subscribe(&self) -> RuntimeEventStream {
        // This returns a placeholder stream.
        // Use `subscribe_from_rx()` with the incoming receiver instead.
        Box::pin(futures::stream::empty())
    }

    fn is_alive(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::action::UiAction;
    use crate::application::reducer::{reduce, UiState};

    #[tokio::test]
    async fn submit_message_flows_through_bridge() {
        let (outgoing_tx, mut outgoing_rx) = mpsc::channel::<OutgoingMessage>(16);
        let bridge = ChannelBridge::from_channels(outgoing_tx);

        let effects = vec![UiEffect::SendMessageToAgent {
            text: "hello agent".to_string(),
        }];
        bridge.execute_effects(effects).await.unwrap();

        let msg = outgoing_rx.recv().await.unwrap();
        assert_eq!(
            msg,
            OutgoingMessage::Submit {
                text: "hello agent".to_string()
            }
        );
    }

    #[tokio::test]
    async fn cancel_flows_through_bridge() {
        let (outgoing_tx, mut outgoing_rx) = mpsc::channel::<OutgoingMessage>(16);
        let bridge = ChannelBridge::from_channels(outgoing_tx);

        bridge
            .execute_effects(vec![UiEffect::CancelRun])
            .await
            .unwrap();

        let msg = outgoing_rx.recv().await.unwrap();
        assert_eq!(msg, OutgoingMessage::Cancel);
    }

    #[tokio::test]
    async fn local_effects_dont_send_messages() {
        let (outgoing_tx, mut outgoing_rx) = mpsc::channel::<OutgoingMessage>(16);
        let bridge = ChannelBridge::from_channels(outgoing_tx);

        bridge
            .execute_effects(vec![UiEffect::LoadFileSuggestions {
                query: "src".to_string(),
                workspace_root: std::path::PathBuf::from("/tmp"),
            }])
            .await
            .unwrap();

        assert!(outgoing_rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn full_flow_reducer_to_bridge() {
        let (outgoing_tx, mut outgoing_rx) = mpsc::channel::<OutgoingMessage>(16);
        let bridge = ChannelBridge::from_channels(outgoing_tx);

        let mut state = UiState::default();
        let effects = reduce(&mut state, UiAction::SubmitMessage {
            text: "Fix the bug".to_string(),
        });

        bridge.execute_effects(effects).await.unwrap();

        let msg = outgoing_rx.recv().await.unwrap();
        assert_eq!(
            msg,
            OutgoingMessage::Submit {
                text: "Fix the bug".to_string()
            }
        );
    }

    #[tokio::test]
    async fn bridge_tracks_liveness() {
        let (outgoing_tx, _) = mpsc::channel::<OutgoingMessage>(16);
        let bridge = ChannelBridge::from_channels(outgoing_tx);

        assert!(bridge.is_alive());
        bridge.mark_dead();
        assert!(!bridge.is_alive());
    }

    #[tokio::test]
    async fn approve_tool_call_flows_through_bridge() {
        let (outgoing_tx, mut outgoing_rx) = mpsc::channel::<OutgoingMessage>(16);
        let bridge = ChannelBridge::from_channels(outgoing_tx);

        let id = crate::domain::types::ToolCallId::from_string("tc-approve-1");
        bridge
            .execute_effects(vec![UiEffect::ApproveToolCall { id }])
            .await
            .unwrap();

        let msg = outgoing_rx.recv().await.unwrap();
        assert_eq!(
            msg,
            OutgoingMessage::Approve {
                id: "tc-approve-1".to_string()
            }
        );
    }
}
