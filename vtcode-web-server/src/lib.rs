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

pub mod app;
pub mod bridge;
pub mod runtime;
pub mod session;
pub mod transport;
pub mod ws;

use anyhow::Result;
use std::sync::Arc;
use tracing::info;

use crate::session::factory::WebHostSessionFactory;
use crate::session::manager::SessionManager;

/// Run the web server.
pub async fn run_server(addr: &str, static_dir: &str) -> Result<()> {
    let factory = Arc::new(WebHostSessionFactory);
    let runner = Arc::new(crate::session::runner::EmbeddedRuntimeSessionRunner);
    let session_manager = Arc::new(SessionManager::new(factory, runner));
    let app = app::build_app(static_dir, session_manager);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!("VTCode Web Server listening on {addr}");
    info!("Serving static files from {static_dir}");
    info!("WebSocket endpoint: ws://{addr}/ws");

    axum::serve(listener, app).await?;
    Ok(())
}
