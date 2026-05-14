//! Bridge stub — a no-op RuntimeBridge for testing and development.
//!
//! Useful for:
//! - Unit tests that need a bridge but don't care about side effects
//! - Early development before the real runtime is connected
//! - UI prototyping without a running agent

use async_trait::async_trait;

use crate::application::bridge::{RuntimeBridge, RuntimeEventStream};
use crate::domain::effect::UiEffect;

/// A stub bridge that records effects and produces no events.
pub struct BridgeStub {
    alive: std::sync::atomic::AtomicBool,
}

impl BridgeStub {
    pub fn new() -> Self {
        use std::sync::atomic::AtomicBool;
        Self {
            alive: AtomicBool::new(true),
        }
    }

    /// Mark the stub as dead (for testing `is_alive()`).
    pub fn kill(&self) {
        use std::sync::atomic::Ordering;
        self.alive.store(false, Ordering::SeqCst);
    }
}

impl Default for BridgeStub {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl RuntimeBridge for BridgeStub {
    async fn execute_effects(&self, effects: Vec<UiEffect>) -> anyhow::Result<()> {
        // Log effects for debugging but do nothing
        for effect in &effects {
            tracing::debug!(?effect, "BridgeStub: swallowed effect");
        }
        Ok(())
    }

    fn subscribe(&self) -> RuntimeEventStream {
        // Produce no events
        Box::pin(futures::stream::empty())
    }

    fn is_alive(&self) -> bool {
        use std::sync::atomic::Ordering;
        self.alive.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn stub_accepts_effects() {
        let stub = BridgeStub::new();
        let effects = vec![UiEffect::CancelRun];
        assert!(stub.execute_effects(effects).await.is_ok());
    }

    #[tokio::test]
    async fn stub_starts_alive_can_be_killed() {
        let stub = BridgeStub::new();
        assert!(stub.is_alive());
        stub.kill();
        assert!(!stub.is_alive());
    }
}
