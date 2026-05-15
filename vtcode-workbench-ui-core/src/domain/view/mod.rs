//! Domain views — read-model projections for renderers.
//!
//! Views are **serializable, renderer-agnostic snapshots** of the domain state.
//! Renderers (Leptos, Ratatui) consume these to paint pixels. They never
//! read raw domain state directly.
//!
//! Design principle: **Single Responsibility (S in SOLID)**
//! Views are projections optimized for rendering, not business logic.

mod snapshot;

pub use snapshot::{
    ApprovalView, CollabUserStatusView, CollabUserView, CollabView, CommandPaletteView,
    CommandSuggestionView, ComposerView, CursorPositionView, DiffHunkView, DiffLineView,
    FileDiffView, FilePickerView, FileSuggestionView, McpServerStatusView, McpServerView,
    McpToolView, McpView, PanelView, SessionSummaryView, SessionView, SessionsView,
    SettingsView, StatusBarItemView, StatusBarView, TimelineItemView, TimelineItemType,
    ToolRunView, UiSnapshot,
};
