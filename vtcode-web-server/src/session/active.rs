use std::sync::Arc;
use std::time::Instant;

use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;
use vtcode_tui::app::{InlineEvent, InlineHandle, InlineSession};

use crate::bridge::WebUiOutboundMessage;
use crate::session::lifecycle::WebSessionLifecycle;

use super::ids::HostSessionId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Starting,
    Running,
    Closing,
    Closed,
    Failed,
}

pub struct ActiveSession {
    pub id: HostSessionId,
    /// The VTCode InlineSession - used by the runtime to receive events
    pub inline_session: Arc<InlineSession>,
    /// The VTCode InlineHandle - used to send commands to the runtime
    pub inline_handle: InlineHandle,
    /// Channel to send InlineEvents to the session
    pub inline_event_tx: mpsc::UnboundedSender<InlineEvent>,
    /// Broadcast channel for client subscriptions
    pub outbound_tx: broadcast::Sender<WebUiOutboundMessage>,
    /// The runtime task handle
    pub runtime_task: JoinHandle<anyhow::Result<()>>,
    /// Session lifecycle handler
    pub lifecycle: Option<WebSessionLifecycle>,
    /// Current session status
    pub status: SessionStatus,
    /// When the session was created
    pub created_at: Instant,
}
