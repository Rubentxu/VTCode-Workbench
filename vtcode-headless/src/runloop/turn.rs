//! Turn processing module for headless runtime.
//!
//! This module contains the turn loop implementation adapted from
//! `vtcode/src/agent/runloop/unified/turn/`.

// Headless shims — replace TUI-specific implementations
pub mod headless_overlay;
pub mod headless_postamble;
pub mod headless_renderer;
pub mod headless_ui;

// Context structs
pub mod context;
pub mod headless_session;

// Re-exports for convenience
pub use context::{HeadlessCtrlCState, HeadlessTurnContext};
pub use headless_overlay::{OverlayWaitOutcome, HeadlessCtrlCState as OverlayCtrlCState};
pub use headless_session::HeadlessSessionContext;
