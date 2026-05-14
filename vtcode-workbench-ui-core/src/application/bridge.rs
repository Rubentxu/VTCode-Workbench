//! RuntimeBridge — the port (trait) for communicating with the agent runtime.
//!
//! This is the **primary abstraction boundary** between the UI and the backend.
//! Every renderer (TUI, Leptos, Desktop) gets a RuntimeBridge implementation.
//!
//! Design principle: **Interface Segregation (I)**
//! The trait is focused: send commands and subscribe to events.
//! It does NOT expose the agent's internal state or tool registry.

use std::pin::Pin;

use async_trait::async_trait;
use futures::Stream;

use crate::domain::effect::UiEffect;
use crate::domain::event::RuntimeEvent;

/// Type alias for the event stream returned by the bridge.
pub type RuntimeEventStream =
    Pin<Box<dyn Stream<Item = RuntimeEvent> + Send + 'static>>;

/// Port for communicating with the VTCode agent runtime.
///
/// Implementations:
/// - `RuntimeBridgeTui` — adapts to `InlineEvent`/`InlineCommand` channels
/// - `RuntimeBridgeWs` — communicates over WebSocket with a remote runtime
/// - `RuntimeBridgeTauri` — uses Tauri commands to a local runtime process
#[async_trait]
pub trait RuntimeBridge: Send + Sync {
    /// Execute a batch of UI effects.
    ///
    /// Effects are produced by the reducer and must be handled by the runtime.
    /// Errors are logged but do not crash the UI — the reducer remains pure.
    async fn execute_effects(&self, effects: Vec<UiEffect>) -> anyhow::Result<()>;

    /// Subscribe to runtime events.
    ///
    /// Returns a stream that produces events until the runtime shuts down.
    /// The UI reads from this stream and applies events to state via
    /// `apply_runtime_event()`.
    fn subscribe(&self) -> RuntimeEventStream;

    /// Check if the runtime is still alive.
    fn is_alive(&self) -> bool;
}

// ─── Convenience methods for single effects ─────────────────────────────────

/// Execute a single effect through the bridge.
#[inline]
pub async fn execute_effect(bridge: &dyn RuntimeBridge, effect: UiEffect) -> anyhow::Result<()> {
    bridge.execute_effects(vec![effect]).await
}
