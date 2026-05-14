//! UiRuntimeHandle — application service that orchestrates state + bridge.
//!
//! The handle owns the `UiState` and coordinates:
//! 1. User actions → reducer → effects → bridge
//! 2. Runtime events → state mutations → snapshot notifications
//!
//! Design principle: **Single Responsibility (S)**
//! This service orchestrates; it does not contain business logic
//! (that's in the reducer) or I/O details (that's in the bridge).

use std::sync::Arc;

use tokio::sync::{broadcast, RwLock};

use crate::application::bridge::RuntimeBridge;
use crate::application::reducer::{apply_runtime_event, reduce, UiState};
use crate::domain::action::UiAction;
use crate::domain::event::RuntimeEvent;
use crate::domain::view::UiSnapshot;

/// Handle to the UI runtime — shared between renderers and the event loop.
#[derive(Clone)]
pub struct UiRuntimeHandle {
    /// Shared state, protected by async RwLock.
    state: Arc<RwLock<UiState>>,

    /// Broadcast channel for snapshot updates.
    /// Renderers subscribe to this to receive new snapshots.
    snapshot_tx: broadcast::Sender<UiSnapshot>,

    /// The runtime bridge (injected dependency).
    bridge: Arc<dyn RuntimeBridge>,
}

impl UiRuntimeHandle {
    /// Create a new runtime handle with the given bridge implementation.
    pub fn new(bridge: Arc<dyn RuntimeBridge>) -> Self {
        let (snapshot_tx, _) = broadcast::channel(256);
        let state = Arc::new(RwLock::new(UiState::default()));

        Self {
            state,
            snapshot_tx,
            bridge,
        }
    }

    /// Dispatch a user action through the reducer.
    ///
    /// This is the main entry point for renderers to send user interactions.
    /// It applies the reducer and forwards effects to the bridge.
    pub async fn dispatch(&self, action: UiAction) {
        let effects = {
            let mut state = self.state.write().await;
            let effects = reduce(&mut state, action);

            // Notify subscribers of the new snapshot
            let snapshot = state.to_snapshot();
            let _ = self.snapshot_tx.send(snapshot);

            effects
        };

        // Forward effects to the bridge (outside the lock)
        if !effects.is_empty() {
            if let Err(e) = self.bridge.execute_effects(effects).await {
                tracing::error!("Bridge error: {}", e);
            }
        }
    }

    /// Apply a runtime event to the state.
    ///
    /// Called by the event loop when the runtime pushes events.
    pub async fn apply_event(&self, event: RuntimeEvent) {
        let mut state = self.state.write().await;
        apply_runtime_event(&mut state, event);

        let snapshot = state.to_snapshot();
        let _ = self.snapshot_tx.send(snapshot);
    }

    /// Get the current snapshot (one-shot read).
    pub async fn snapshot(&self) -> UiSnapshot {
        let state = self.state.read().await;
        state.to_snapshot()
    }

    /// Subscribe to snapshot updates.
    ///
    /// Returns a receiver that yields a new `UiSnapshot` every time
    /// state changes (from user actions or runtime events).
    pub fn subscribe_snapshots(&self) -> broadcast::Receiver<UiSnapshot> {
        self.snapshot_tx.subscribe()
    }

    /// Check if the runtime bridge is alive.
    pub fn is_alive(&self) -> bool {
        self.bridge.is_alive()
    }
}
