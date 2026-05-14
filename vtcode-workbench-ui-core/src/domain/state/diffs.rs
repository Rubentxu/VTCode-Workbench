//! Diff state aggregate — file change tracking and visualization.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::super::types::ChangeType;

/// State of file diffs/changes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiffState {
    /// All file diffs tracked in the session.
    pub changes: Vec<FileDiff>,
}

/// A single file diff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDiff {
    pub path: PathBuf,
    pub change_type: ChangeType,
    pub hunks: Vec<DiffHunk>,
    pub is_expanded: bool,
}

/// A single diff hunk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffHunk {
    pub old_start: u32,
    pub new_start: u32,
    pub lines: Vec<DiffLine>,
}

/// A single line within a diff hunk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffLine {
    pub line_type: DiffLineType,
    pub content: String,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
}

/// Type of diff line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiffLineType {
    Context,
    Added,
    Removed,
}

impl DiffState {
    /// Add or update a file diff.
    pub fn upsert(&mut self, diff: FileDiff) {
        if let Some(existing) = self.changes.iter_mut().find(|d| d.path == diff.path) {
            *existing = diff;
        } else {
            self.changes.push(diff);
        }
    }

    /// Toggle expand/collapse for a file diff.
    pub fn toggle_expand(&mut self, path: &PathBuf) {
        if let Some(diff) = self.changes.iter_mut().find(|d| d.path == *path) {
            diff.is_expanded = !diff.is_expanded;
        }
    }

    /// Clear all diffs.
    pub fn clear(&mut self) {
        self.changes.clear();
    }
}
