//! Runloop module for vtcode-headless.
//!
//! This module contains the headless agent runloop extracted from
//! `vtcode/src/agent/runloop/unified/`.

mod session_runtime;
mod turn;

// Re-export the main entry point.
pub use session_runtime::{run_headless_agent_loop, UnifiedSessionRuntime};
