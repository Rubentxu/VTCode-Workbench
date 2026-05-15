//! Application router — HTTP + WebSocket routes.

use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use tower_http::services::ServeDir;

use crate::session::SessionManager;
use crate::ws;

/// Build the application router with HTTP and WebSocket routes.
pub fn build_app(static_dir: &str, session_manager: Arc<SessionManager>) -> Router {
    Router::new()
        // WebSocket endpoint for session communication
        .route("/ws", get(ws::ws_handler))
        // Health check endpoint
        .route("/health", get(health_handler))
        // List active sessions (debug endpoint)
        .route("/api/sessions", get(list_sessions_handler))
        // Static file serving (fallback)
        .with_state(session_manager)
        .fallback_service(ServeDir::new(static_dir))
}

/// Health check handler.
async fn health_handler() -> StatusCode {
    StatusCode::OK
}

/// List active sessions (debug endpoint).
async fn list_sessions_handler(
    State(_session_manager): State<Arc<SessionManager>>,
) -> axum::Json<Vec<SessionInfo>> {
    // This is a simplified debug endpoint
    // In production, you'd want proper session tracking
    vec![SessionInfo {
        active_count: 0,
        message: "Session tracking not yet implemented".to_string(),
    }]
    .into()
}

#[derive(serde::Serialize)]
struct SessionInfo {
    active_count: usize,
    message: String,
}
