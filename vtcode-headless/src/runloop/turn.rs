//! Turn processing module for headless runtime.
//!
//! This module contains the turn loop implementation adapted from
//! `vtcode/src/agent/runloop/unified/turn/`.

// Headless shims — replace TUI-specific implementations
pub mod headless_postamble;
pub mod headless_renderer;
pub mod headless_ui;

// Context structs
pub mod context;

// Re-exports for convenience
pub use context::HeadlessCtrlCState;
