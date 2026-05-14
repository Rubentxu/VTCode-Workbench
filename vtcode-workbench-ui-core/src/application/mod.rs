//! Application layer — use cases, ports, and orchestration.
//!
//! This layer orchestrates domain objects to fulfill use cases.
//! It defines **ports** (traits) that the infrastructure layer implements.
//!
//! Design principles:
//! - **Dependency Inversion (D)**: Domain depends on abstractions, not concretions.
//! - **Open/Closed (O)**: New bridge implementations don't change this layer.

pub mod bridge;
pub mod reducer;
#[cfg(feature = "tokio")]
pub mod runtime;

pub use bridge::{RuntimeBridge, RuntimeEventStream};
pub use reducer::{apply_runtime_event, reduce};
#[cfg(feature = "tokio")]
pub use runtime::UiRuntimeHandle;
