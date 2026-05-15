//! Domain state aggregates.

mod approvals;
mod command_palette;
mod composer;
mod diffs;
mod file_picker;
mod mcp;
mod panels;
mod session;
mod sessions;
mod settings;
mod status;
mod timeline;
mod tools;
mod collab;

pub use approvals::{ApprovalRequest, ApprovalState};
pub use command_palette::{CommandPaletteState, CommandSuggestion};
pub use composer::ComposerState;
pub use diffs::{DiffHunk, DiffLine, DiffLineType, DiffState, FileDiff};
pub use file_picker::{FilePickerState, FileSuggestion};
pub use mcp::{McpServerStatus, McpServerView, McpState, McpToolView};
pub use panels::{PanelDimensions, PanelState};
pub use session::SessionUiState;
pub use sessions::{SessionSummary, SessionsState};
pub use settings::{SettingsState, Theme};
pub use status::{StatusBarState, StatusItem};
pub use timeline::{TimelineItem, TimelineState};
pub use tools::{ToolRun, ToolState};
pub use collab::{CollabState, CollabUser, CollabUserStatus, CursorPosition};
