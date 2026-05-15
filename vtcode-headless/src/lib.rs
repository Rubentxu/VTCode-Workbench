//! `vtcode-headless` — Headless VTCode runtime crate.
//!
//! This crate contains the extracted and adapted unified agent runloop from
//! `vtcode/src/agent/runloop/unified/`, compiled without any TUI/ratatui/crossterm
//! dependencies. It is designed to be embedded in web-server and desktop applications.
//!
//! ## Architecture
//!
//! - [`run_headless_agent_loop`] is the main entry point for headless execution.
//! - The session is driven by [`vtcode_core::ui::tui::InlineSession`] which provides
//!   an `InlineHandle` for sending commands and an event stream for receiving events.
//!
//! ## Key Constraint
//!
//! This crate MUST NOT import `vtcode_tui` directly. All TUI-dependent types are
//! stubbed in `vtcode_core::ui::tui` behind the `#[cfg(not(feature = "tui"))]` flag.

pub mod runloop;

// Re-export the main entry point and types for convenience.
pub use runloop::{run_headless_agent_loop, UnifiedSessionRuntime};

/// Alias for the headless InlineSession type from vtcode-core.
pub type HeadlessInlineSession = vtcode_core::ui::tui::InlineSession;

/// Alias for the headless InlineHandle type from vtcode-core.
pub type HeadlessInlineHandle = vtcode_core::ui::tui::InlineHandle;
