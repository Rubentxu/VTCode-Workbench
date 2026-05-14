//! Domain types — value objects shared across the bounded context.
//!
//! These are the "words" of the domain language: small, immutable,
//! self-validating types that carry meaning.

use serde::{Deserialize, Serialize};

// ─── Identifiers (value objects) ────────────────────────────────────────────

/// Unique identifier for a tool call within a session.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ToolCallId(pub String);

impl ToolCallId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4().to_string())
    }

    pub fn from_string(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ToolCallId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a session.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub String);

impl SessionId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4().to_string())
    }

    pub fn from_string(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a suggestion in command palette / file picker.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SuggestionId(pub String);

impl SuggestionId {
    pub fn from_string(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// ─── Enums (domain vocabulary) ──────────────────────────────────────────────

/// Editing mode of the composer.
///
/// Aligned with `vtcode_commons::ui_protocol::EditingMode` (2 variants: Edit, Plan).
/// The `Auto` variant was removed as it doesn't exist upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum EditingMode {
    #[default]
    Edit,
    Plan,
}

impl std::fmt::Display for EditingMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Edit => write!(f, "Edit"),
            Self::Plan => write!(f, "Plan"),
        }
    }
}

/// Lifecycle status of a tool invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolCallStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

/// Type of file change detected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChangeType {
    Added,
    Modified,
    Deleted,
    Renamed,
}

/// The currently focused panel in the layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ActivePanel {
    #[default]
    Timeline,
    Composer,
    Inspector,
    Sidebar,
}

/// Type of command suggestion in the palette.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandType {
    Slash,
    Action,
    Recent,
}

/// Type of diff line.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiffLineType {
    Context,
    Added,
    Removed,
}

// ─── Theme types ────────────────────────────────────────────────────────────

/// A color value, renderer-agnostic.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ColorValue(pub String);

impl ColorValue {
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }
}

/// Tone of a status badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum StatusTone {
    #[default]
    Neutral,
    Success,
    Warning,
    Error,
    Info,
    InProgress,
}
