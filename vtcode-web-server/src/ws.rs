//! WebSocket handler — bridges JSON messages between browser and the host session manager.

use std::sync::Arc;

use axum::extract::State;
use axum::extract::WebSocketUpgrade;
use axum::extract::ws::{Message, WebSocket};
use axum::response::IntoResponse;
use futures::{SinkExt, StreamExt};
use tracing::{error, info, warn};

use crate::bridge::WebUiOutboundMessage;
use crate::session::manager::{
    ClientAttachment, CreateSessionRequest, SessionHandle, SessionManager,
};
use crate::transport::WebUiInboundMessage;

/// HTTP upgrade handler for WebSocket connections.
/// Each WebSocket connection creates a new session.
pub async fn ws_handler(
    State(session_manager): State<Arc<SessionManager>>,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, session_manager))
}

/// Create a default AgentConfig for testing/preview.
/// In production, this should come from client configuration.
fn default_agent_config() -> vtcode_core::config::types::AgentConfig {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use vtcode_core::config::types::*;

    AgentConfig {
        model: "gpt-4".to_string(),
        api_key: std::env::var("OPENAI_API_KEY").unwrap_or_default(),
        provider: "openai".to_string(),
        openai_chatgpt_auth: None,
        api_key_env: "OPENAI_API_KEY".to_string(),
        workspace: PathBuf::from("."),
        verbose: false,
        quiet: false,
        theme: "default".to_string(),
        reasoning_effort: ReasoningEffortLevel::default(),
        ui_surface: UiSurfacePreference::Auto,
        prompt_cache: vtcode_core::config::core::prompt_cache::PromptCachingConfig::default(),
        model_source: ModelSelectionSource::WorkspaceConfig,
        custom_api_keys: BTreeMap::new(),
        checkpointing_enabled: false,
        checkpointing_storage_dir: None,
        checkpointing_max_snapshots: 50,
        checkpointing_max_age_days: Some(30),
        max_conversation_turns: 100,
        model_behavior: None,
    }
}

/// Handle an individual WebSocket connection.
async fn handle_socket(socket: WebSocket, session_manager: Arc<SessionManager>) {
    let (mut sender, mut receiver) = socket.split();

    info!("WebSocket client connected");

    // Create a new session with default agent config
    // TODO: Accept config via query params or first message from client
    let create_req = CreateSessionRequest {
        agent_config: default_agent_config(),
        vt_config: None,
        skip_confirmations: false,
        full_auto: false,
        plan_mode_entry_source:
            vtcode_core::core::interfaces::session::PlanModeEntrySource::default(),
        resume: None,
    };

    let SessionHandle { session_id } = match session_manager.create_session(create_req).await {
        Ok(handle) => {
            info!(session_id = %handle.session_id.0, "session created for WebSocket");
            handle
        }
        Err(e) => {
            error!("Failed to create session: {e}");
            let json = serde_json::json!({
                "type": "error",
                "message": format!("Failed to create session: {}", e)
            })
            .to_string();
            let _ = sender.send(Message::Text(json.into())).await;
            return;
        }
    };

    // Attach client to receive outbound messages
    let ClientAttachment { mut outbound_rx } =
        match session_manager.attach_client(&session_id.0).await {
            Ok(attachment) => {
                info!(session_id = %session_id.0, "client attached to session");
                attachment
            }
            Err(e) => {
                error!("Failed to attach client: {e}");
                let json = serde_json::json!({
                    "type": "error",
                    "message": format!("Failed to attach client: {}", e)
                })
                .to_string();
                let _ = sender.send(Message::Text(json.into())).await;
                let _ = session_manager.close_session(&session_id.0).await;
                return;
            }
        };

    // Send session started message
    let started = WebUiOutboundMessage::SessionStarted {
        session_id: session_id.0.clone(),
    };
    if let Ok(json) = serde_json::to_string(&started) {
        let _ = sender.send(Message::Text(json.into())).await;
    }

    // Process incoming messages from the client and outbound messages from the session
    loop {
        tokio::select! {
            // Receive from WebSocket
            msg = receiver.next() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        let text_str = text.to_string();
                        if let Err(e) = handle_inbound(&session_manager, &session_id.0, &text_str, &mut sender).await {
                            error!("Error handling inbound: {e}");
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) => {
                        info!("WebSocket client disconnected gracefully");
                        break;
                    }
                    Some(Err(e)) => {
                        warn!("WebSocket error: {e}");
                        break;
                    }
                    None => {
                        info!("WebSocket stream ended");
                        break;
                    }
                    _ => {} // Ignore binary, ping, pong
                }
            }
            // Receive from session outbound
            msg = outbound_rx.recv() => {
                match msg {
                    Ok(outbound) => {
                        let json = serde_json::to_string(&outbound).unwrap_or_else(|e| {
                            serde_json::json!({
                                "type": "error",
                                "message": format!("Serialization error: {}", e)
                            }).to_string()
                        });
                        if sender.send(Message::Text(json.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(_) => {
                        // Channel closed
                        info!(session_id = %session_id.0, "outbound channel closed");
                        break;
                    }
                }
            }
            // Check if session is still alive periodically
            _ = tokio::time::sleep(tokio::time::Duration::from_secs(30)) => {
                if !session_manager.is_alive(&session_id.0).await {
                    info!(session_id = %session_id.0, "session died, closing WebSocket");
                    break;
                }
            }
        }
    }

    // Cleanup
    info!(session_id = %session_id.0, "closing session");
    let _ = session_manager.close_session(&session_id.0).await;
    info!(session_id = %session_id.0, "WebSocket session ended");
}

/// Handle an inbound message from the client.
async fn handle_inbound(
    session_manager: &Arc<SessionManager>,
    session_id: &str,
    text: &str,
    sender: &mut futures::stream::SplitSink<WebSocket, Message>,
) -> anyhow::Result<()> {
    match serde_json::from_str::<WebUiInboundMessage>(text) {
        Ok(inbound) => {
            if let WebUiInboundMessage::Ping = inbound {
                sender.send(Message::Text("pong".into())).await?;
                return Ok(());
            }

            session_manager.send_ui_message(session_id, inbound).await?;
        }
        Err(e) => {
            warn!("Failed to parse incoming JSON: {e}");
            let json = serde_json::json!({
                "type": "error",
                "message": format!("Invalid JSON: {}", e)
            })
            .to_string();
            sender.send(Message::Text(json.into())).await?;
        }
    }
    Ok(())
}
