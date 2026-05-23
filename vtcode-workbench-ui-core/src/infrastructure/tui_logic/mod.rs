//! Pure TUI logic extracted from vtcode-tui for use in workbench renderers.
//!
//! This module contains logic that was originally in vtcode-tui but is NOT tied
//! to Ratatui/Crossterm rendering. It can be used by both TUI and web/desktop renderers.

pub mod file_palette;
pub mod input;
pub mod list_nav;
pub mod scroll;
pub mod slash_palette;
pub mod trust;

// Re-exports for convenience
pub use input::{ContentPart, InputHistoryEntry, InputManager};
pub use list_nav::ListNavigator;
pub use scroll::ScrollManager;
pub use slash_palette::{SlashCommandRange, command_prefix, command_range};
pub use trust::{TrustManager, TrustMode, TrustSetting};
