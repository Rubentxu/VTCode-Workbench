//! Command palette state — search and selection for slash commands.

use serde::{Deserialize, Serialize};

use super::super::types::CommandType;

/// State of the command palette overlay.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommandPaletteState {
    /// Whether the palette is visible.
    pub is_open: bool,

    /// Current search query.
    pub query: String,

    /// Available suggestions.
    pub suggestions: Vec<CommandSuggestion>,

    /// Index of the currently highlighted suggestion.
    pub selected_index: usize,
}

/// A single command suggestion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandSuggestion {
    pub id: String,
    pub label: String,
    pub description: String,
    pub command_type: CommandType,
}

impl CommandPaletteState {
    /// Open the palette.
    pub fn open(&mut self) {
        self.is_open = true;
        self.query.clear();
        self.selected_index = 0;
    }

    /// Close the palette.
    pub fn close(&mut self) {
        self.is_open = false;
        self.query.clear();
        self.selected_index = 0;
    }

    /// Move selection up.
    pub fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    /// Move selection down.
    pub fn select_next(&mut self) {
        if !self.suggestions.is_empty() && self.selected_index < self.suggestions.len() - 1 {
            self.selected_index += 1;
        }
    }

    /// Get the currently selected suggestion.
    pub fn selected(&self) -> Option<&CommandSuggestion> {
        self.suggestions.get(self.selected_index)
    }

    /// Filter suggestions by query.
    pub fn apply_filter(&mut self) {
        // Re-filter is typically done by the reducer when the query changes
        // This is a placeholder for the filtering logic
    }
}
