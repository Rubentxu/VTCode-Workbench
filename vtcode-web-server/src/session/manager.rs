use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::{RwLock, broadcast};
use uuid::Uuid;
use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig as CoreAgentConfig;
use vtcode_core::core::interfaces::session::PlanModeEntrySource;
use vtcode_tui::app::InlineEvent;
use vtcode_workbench_ui_core::domain::event::RuntimeEvent;

use crate::bridge::WebUiOutboundMessage;
use crate::runtime::resume::ResumeDescriptor;
use crate::session::factory::{HostSessionFactory, HostSessionParts};
use crate::session::runner::{HostRuntimeRunner, RuntimeLaunchRequest, RuntimeTaskHandle};
use crate::transport::WebUiInboundMessage;

use super::active::{ActiveSession, SessionStatus};
use super::ids::HostSessionId;
use super::lifecycle::WebSessionLifecycle;

pub struct CreateSessionRequest {
    pub agent_config: CoreAgentConfig,
    pub vt_config: Option<VTCodeConfig>,
    pub skip_confirmations: bool,
    pub full_auto: bool,
    pub plan_mode_entry_source: PlanModeEntrySource,
    pub resume: Option<ResumeDescriptor>,
}

pub struct SessionHandle {
    pub session_id: HostSessionId,
}

pub struct ClientAttachment {
    pub outbound_rx: broadcast::Receiver<WebUiOutboundMessage>,
}

#[derive(Clone)]
pub struct SessionManager {
    sessions: Arc<RwLock<HashMap<String, ActiveSession>>>,
    session_factory: Arc<dyn HostSessionFactory>,
    runtime_runner: Arc<dyn HostRuntimeRunner>,
}

impl SessionManager {
    pub fn new(
        session_factory: Arc<dyn HostSessionFactory>,
        runtime_runner: Arc<dyn HostRuntimeRunner>,
    ) -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            session_factory,
            runtime_runner,
        }
    }

    /// Create a new session with the real InlineSession/InlineHandle channels
    /// and start the runtime task.
    pub async fn create_session(&self, req: CreateSessionRequest) -> anyhow::Result<SessionHandle> {
        // Create the InlineSession/InlineHandle channels via the factory
        let HostSessionParts {
            inline_session,
            inline_handle,
            inline_command_rx,
            inline_event_tx,
            event_broadcast_tx,
        } = self.session_factory.create()?;

        // Create broadcast channel for client subscriptions (WebUiOutboundMessage)
        let (outbound_tx, _) = broadcast::channel(256);

        // Spawn task to forward InlineEvents from runtime to WebUiOutboundMessage for clients
        // This converts InlineEvent (from vtcode-tui) to RuntimeEvent (from ui-core)
        let mut event_rx = event_broadcast_tx.subscribe();
        let outbound_tx_clone = outbound_tx.clone();
        let _forward_task = tokio::spawn(async move {
            while let Ok(event) = event_rx.recv().await {
                let outbound = inline_event_to_web_outbound(event);
                if outbound_tx_clone.send(outbound).is_err() {
                    // No receivers, that's fine - continue
                    tracing::debug!("no outbound receivers for event");
                }
            }
        });

        // Create the session lifecycle handler
        let lifecycle = WebSessionLifecycle::new(inline_handle.clone(), inline_event_tx.clone());

        // Build the runtime launch request
        let runtime_req = RuntimeLaunchRequest {
            agent_config: req.agent_config.clone(),
            vt_config: req.vt_config.clone(),
            skip_confirmations: req.skip_confirmations,
            full_auto: req.full_auto,
            plan_mode_entry_source: req.plan_mode_entry_source,
            resume: req.resume.clone(),
            inline_command_rx,
            inline_event_tx: inline_event_tx.clone(),
            outbound_tx: outbound_tx.clone(),
        };

        // Launch the runtime task
        let RuntimeTaskHandle { join_handle } = self.runtime_runner.launch(runtime_req)?;

        // Create the active session
        let session_id = HostSessionId(Uuid::new_v4().to_string());
        let session = ActiveSession {
            id: session_id.clone(),
            inline_session: Arc::new(inline_session),
            inline_handle: inline_handle.clone(),
            inline_event_tx,
            outbound_tx: outbound_tx.clone(),
            runtime_task: join_handle,
            lifecycle: Some(lifecycle),
            status: SessionStatus::Starting,
            created_at: std::time::Instant::now(),
            // Note: forward_task is detached - it will run until the broadcast channel closes
        };

        // Store the session
        {
            let mut sessions = self.sessions.write().await;
            sessions.insert(session_id.0.clone(), session);
        }

        tracing::info!(session_id = %session_id.0, "session created");

        Ok(SessionHandle { session_id })
    }

    /// Attach a client to an existing session, returning a receiver for outbound messages.
    pub async fn attach_client(&self, session_id: &str) -> anyhow::Result<ClientAttachment> {
        let sessions = self.sessions.read().await;
        let session = sessions
            .get(session_id)
            .ok_or_else(|| anyhow::anyhow!("session not found: {}", session_id))?;

        // Subscribe to outbound messages
        let outbound_rx = session.outbound_tx.subscribe();

        tracing::info!(session_id, "client attached");

        Ok(ClientAttachment { outbound_rx })
    }

    /// Send a UI message to a session for processing.
    pub async fn send_ui_message(
        &self,
        session_id: &str,
        msg: WebUiInboundMessage,
    ) -> anyhow::Result<()> {
        let sessions = self.sessions.read().await;
        let session = sessions
            .get(session_id)
            .ok_or_else(|| anyhow::anyhow!("session not found: {}", session_id))?;

        // Forward the message to the session lifecycle for processing
        if let Some(lifecycle) = &session.lifecycle {
            lifecycle.handle_ui_message(msg).await?;
        }

        Ok(())
    }

    /// Close a session gracefully.
    pub async fn close_session(&self, session_id: &str) -> anyhow::Result<()> {
        let session = {
            let mut sessions = self.sessions.write().await;
            sessions.remove(session_id)
        };

        if let Some(mut session) = session {
            tracing::info!(session_id, "closing session");

            // Update status to closing
            session.status = SessionStatus::Closing;

            // Signal shutdown to the lifecycle
            if let Some(lifecycle) = session.lifecycle.take() {
                lifecycle.shutdown().await?;
            }

            // Abort the runtime task if still running
            if !session.runtime_task.is_finished() {
                session.runtime_task.abort();
            }

            // Update status to closed
            session.status = SessionStatus::Closed;

            tracing::info!(session_id, "session closed");
        }

        Ok(())
    }

    /// Check if a session is alive (exists and is not closed/failed).
    pub async fn is_alive(&self, session_id: &str) -> bool {
        let sessions = self.sessions.read().await;
        if let Some(session) = sessions.get(session_id) {
            matches!(
                session.status,
                SessionStatus::Starting | SessionStatus::Running
            )
        } else {
            false
        }
    }

    /// Get session status.
    pub async fn session_status(&self, session_id: &str) -> Option<SessionStatus> {
        let sessions = self.sessions.read().await;
        sessions.get(session_id).map(|s| s.status)
    }

    /// Update session status to Running (called after initialization).
    pub async fn mark_running(&self, session_id: &str) -> anyhow::Result<()> {
        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(session_id) {
            session.status = SessionStatus::Running;
        }
        Ok(())
    }
}

/// Convert an InlineEvent from the runtime to a WebUiOutboundMessage for web clients.
/// This is a stub conversion - the real mapping would be more complex.
fn inline_event_to_web_outbound(event: InlineEvent) -> WebUiOutboundMessage {
    use vtcode_tui::app::InlineEvent as TuiEvent;

    // Convert InlineEvent to a simple RuntimeEvent for web clients
    // The stub runtime only sends BackgroundOperation events for now
    let runtime_event = match event {
        TuiEvent::BackgroundOperation => RuntimeEvent::StatusUpdate {
            message: "runtime heartbeat".into(),
        },
        TuiEvent::Submit(content) => RuntimeEvent::AssistantDelta { content },
        TuiEvent::Cancel => RuntimeEvent::Error {
            message: "operation cancelled".into(),
        },
        TuiEvent::Interrupt => RuntimeEvent::Error {
            message: "operation interrupted".into(),
        },
        TuiEvent::Exit => RuntimeEvent::SessionEnded,
        _ => {
            // For other events, send a generic status update
            RuntimeEvent::StatusUpdate {
                message: format!("event: {:?}", std::any::type_name_of_val(&event)),
            }
        }
    };

    WebUiOutboundMessage::RuntimeEvent(runtime_event)
}
