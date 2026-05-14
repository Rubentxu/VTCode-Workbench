//! WebSocket handler — bridges JSON messages between browser and session.

use axum::extract::ws::{Message, WebSocket};
use axum::extract::WebSocketUpgrade;
use axum::response::IntoResponse;
use futures::{SinkExt, StreamExt};
use tracing::{error, info, warn};

use crate::session::Session;

/// HTTP upgrade handler for WebSocket connections.
pub async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

/// Handle an individual WebSocket connection.
async fn handle_socket(socket: WebSocket) {
    let (sender, mut receiver) = socket.split();

    // Create session: echo bot for now
    let (session, mut client_rx) = Session::new_echo();

    info!("WebSocket client connected");

    // Spawn a task to send messages from the session to the client
    let send_task = tokio::spawn(async move {
        let mut sender = sender;
        while let Some(msg) = client_rx.recv().await {
            let json = match serde_json::to_string(&msg) {
                Ok(j) => j,
                Err(e) => {
                    error!("Failed to serialize outgoing message: {e}");
                    continue;
                }
            };
            if sender.send(Message::Text(json.into())).await.is_err() {
                break;
            }
        }
    });

    // Process incoming messages from the client
    while let Some(Ok(msg)) = receiver.next().await {
        match msg {
            Message::Text(text) => {
                match serde_json::from_str::<
                    vtcode_workbench_ui_core::infrastructure::protocol::OutgoingMessage,
                >(&text)
                {
                    Ok(outgoing) => {
                        if let Err(e) = session.handle_outgoing(outgoing) {
                            error!("Error handling outgoing message: {e}");
                        }
                    }
                    Err(e) => {
                        warn!("Failed to parse incoming JSON: {e}");
                    }
                }
            }
            Message::Close(_) => {
                info!("WebSocket client disconnected");
                break;
            }
            _ => {} // Ignore binary, ping, pong
        }
    }

    send_task.abort();
    info!("WebSocket session ended");
}
