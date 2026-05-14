//! File picker state — search and select files for `@mentions`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// State of the file picker overlay.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FilePickerState {
    /// Whether the picker is visible.
    pub is_open: bool,

    /// Current search query.
    pub query: String,

    /// Available file suggestions.
    pub suggestions: Vec<FileSuggestion>,

    /// Index of the currently highlighted suggestion.
    pub selected_index: usize,
}

/// A single file suggestion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSuggestion {
    pub path: PathBuf,
    pub display_name: String,
    pub relative_path: String,
}

impl FilePickerState {
    /// Open the picker.
    pub fn open(&mut self) {
        self.is_open = true;
        self.query.clear();
        self.selected_index = 0;
    }

    /// Close the picker.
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

    /// Get the currently selected file.
    pub fn selected(&self) -> Option<&FileSuggestion> {
        self.suggestions.get(self.selected_index)
    }
}
