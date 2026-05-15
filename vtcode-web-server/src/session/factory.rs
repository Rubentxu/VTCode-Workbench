use tokio::sync::{broadcast, mpsc};
use vtcode_tui::app::{InlineCommand, InlineEvent, InlineHandle, InlineSession};

pub struct HostSessionParts {
    pub inline_session: InlineSession,
    pub inline_handle: InlineHandle,
    pub inline_command_rx: mpsc::UnboundedReceiver<InlineCommand>,
    /// Sender for the runtime to send events to the host
    pub inline_event_tx: mpsc::UnboundedSender<InlineEvent>,
    /// Broadcast channel for web server to receive events from runtime
    pub event_broadcast_tx: broadcast::Sender<InlineEvent>,
}

pub trait HostSessionFactory: Send + Sync {
    fn create(&self) -> anyhow::Result<HostSessionParts>;
}

pub struct WebHostSessionFactory;

impl HostSessionFactory for WebHostSessionFactory {
    fn create(&self) -> anyhow::Result<HostSessionParts> {
        let (command_tx, command_rx) = mpsc::unbounded_channel();
        // Channel for runtime to send events (used by stub runtime)
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        // Broadcast channel for web server to receive events
        let (broadcast_tx, _broadcast_rx) = broadcast::channel(256);

        // Spawn a task to forward events from runtime to broadcast channel
        // This allows the web server to receive events via broadcast_rx
        let broadcast_tx_for_spawn = broadcast_tx.clone();
        tokio::spawn(async move {
            let mut rx = event_rx;
            let broadcast_tx = broadcast_tx_for_spawn;
            while let Some(event) = rx.recv().await {
                // Ignore result - if no receivers, that's fine
                let _ = broadcast_tx.send(event);
            }
        });

        let inline_handle = InlineHandle::new_for_tests(command_tx);
        // Create a dummy receiver - the stub runtime doesn't use InlineSession.events
        // The real TUI runtime would use this, but for web server we use broadcast_rx
        let (_dummy_tx, dummy_rx) = mpsc::unbounded_channel::<InlineEvent>();
        let inline_session = InlineSession {
            handle: inline_handle.clone(),
            events: dummy_rx,
        };

        Ok(HostSessionParts {
            inline_session,
            inline_handle,
            inline_command_rx: command_rx,
            inline_event_tx: event_tx,
            event_broadcast_tx: broadcast_tx,
        })
    }
}
