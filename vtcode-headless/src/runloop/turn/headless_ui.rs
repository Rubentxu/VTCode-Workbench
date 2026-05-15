//! Headless UI — stub implementations for InlineSession interactions.
//!
//! This module provides helper functions for headless InlineSession usage.
//! Note: `InlineSession` already implements `UiSession` from `vtcode_core::core::interfaces::ui`.

// Re-export InlineSession and InlineHandle from vtcode-core
pub use vtcode_core::ui::tui::{InlineHandle, InlineSession};
