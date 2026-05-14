//! # vtcode-web-server
//!
//! WebSocket server that bridges the VTCode runtime with the Leptos web UI.
//!
//! ## Architecture
//!
//! ```text
//!  Browser (Leptos)                Server                     Runtime
//!  ┌──────────────┐   WebSocket   ┌──────────────┐           ┌──────────┐
//!  │ RuntimeBridge │◄────────────►│ WsSession    │◄─────────►│ VTCode   │
//!  │ Ws (client)   │   JSON       │ (server)     │  Channels │ Runtime  │
//!  └──────────────┘               └──────────────┘           └──────────┘
//! ```
//!
//! ## Protocol
//!
//! Client → Server: `OutgoingMessage` (JSON)
//! Server → Client: `IncomingMessage` (JSON)
//!
//! See `vtcode-workbench-ui-core/src/infrastructure/protocol.rs` for the
//! message types.

pub mod session;
pub mod ws;

use anyhow::Result;
use axum::Router;
use tower_http::services::ServeDir;
use tracing::info;

/// Run the web server.
pub async fn run_server(addr: &str, static_dir: &str) -> Result<()> {
    let app = Router::new()
        .route("/ws", axum::routing::get(ws::ws_handler))
        .fallback_service(ServeDir::new(static_dir));

    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!("VTCode Web Server listening on {addr}");
    info!("Serving static files from {static_dir}");
    info!("WebSocket endpoint: ws://{addr}/ws");

    axum::serve(listener, app).await?;
    Ok(())
}
