//! Composer aggregate — the user's input area.
//!
/// Manages text buffer, cursor position, and mentions.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// State of the message composer.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComposerState {
    /// Current text in the input buffer.
    pub text: String,

    /// Cursor position (byte offset).
    pub cursor_position: usize,

    /// Files mentioned via `@path` that will be attached to the message.
    pub mentioned_files: Vec<PathBuf>,

    /// Whether the composer is in multi-line mode.
    pub is_multiline: bool,

    /// Placeholder text shown when the input is empty.
    pub placeholder: String,

    /// Whether the composer is focused.
    pub is_focused: bool,
}

impl ComposerState {
    /// Clear the composer after submission.
    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor_position = 0;
        self.mentioned_files.clear();
        self.is_multiline = false;
    }

    /// Insert text at the current cursor position.
    pub fn insert(&mut self, text: &str) {
        self.text.insert_str(self.cursor_position, text);
        self.cursor_position += text.len();
    }

    /// Add a file mention.
    pub fn mention_file(&mut self, path: PathBuf) {
        if !self.mentioned_files.contains(&path) {
            self.mentioned_files.push(path);
        }
    }

    /// Whether the composer has content ready to submit.
    pub fn has_content(&self) -> bool {
        !self.text.trim().is_empty()
    }
}
