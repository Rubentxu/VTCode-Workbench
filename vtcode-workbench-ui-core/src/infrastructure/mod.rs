//! Infrastructure layer — bridge implementations and adapters.
//!
//! This layer provides concrete implementations of the ports defined
//! in the application layer. It depends on external systems (WebSocket,
//! Tauri, etc.) but the domain never knows about these details.
//!
//! Design principle: **Dependency Inversion (D)**
//! The domain defines the trait (port). This layer implements it.

pub mod bridge;
#[cfg(feature = "tokio")]
pub mod bridge_stub;
#[cfg(feature = "tokio")]
pub mod channel_bridge;
pub mod protocol;
pub mod tui_logic;
