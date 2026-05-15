//! Collaboration state — shared session with multiple users.
//!
//! This module tracks collaboration state for real-time multi-user sessions.
//! It mirrors presence information and shared cursor positions.

use serde::{Deserialize, Serialize};

/// A user connected to a collaborative session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollabUser {
    /// Unique user ID.
    pub id: String,

    /// Display name.
    pub name: String,

    /// Avatar URL or initials.
    pub avatar: String,

    /// Color assigned to this user (hex).
    pub color: String,

    /// Cursor position in the editor (if active).
    pub cursor: Option<CursorPosition>,
}

/// Cursor position in a file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorPosition {
    /// File path where the cursor is.
    pub file: String,

    /// Line number (1-indexed).
    pub line: u32,

    /// Column number (1-indexed).
    pub column: u32,
}

/// Connection status for a collaborator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CollabUserStatus {
    /// Fully connected and active.
    Connected,
    /// Joining the session.
    Connecting,
    /// Disconnected from the session.
    Disconnected,
}

/// The complete collaboration state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CollabState {
    /// Whether collaboration panel/mode is active.
    pub is_active: bool,

    /// The local user (self).
    pub local_user: Option<CollabUser>,

    /// All remote users in the session.
    pub remote_users: Vec<CollabUser>,
}

impl CollabState {
    /// Activate collaboration mode.
    pub fn activate(&mut self) {
        self.is_active = true;
    }

    /// Deactivate collaboration mode.
    pub fn deactivate(&mut self) {
        self.is_active = false;
    }

    /// Set the local user.
    pub fn set_local_user(&mut self, user: CollabUser) {
        self.local_user = Some(user);
    }

    /// Add a remote user to the session.
    pub fn add_user(&mut self, user: CollabUser) {
        if !self.remote_users.iter().any(|u| u.id == user.id) {
            self.remote_users.push(user);
        }
    }

    /// Remove a user from the session.
    pub fn remove_user(&mut self, user_id: &str) {
        self.remote_users.retain(|u| u.id != user_id);
    }

    /// Update a remote user's cursor position.
    pub fn update_cursor(&mut self, user_id: &str, cursor: Option<CursorPosition>) {
        if let Some(user) = self.remote_users.iter_mut().find(|u| u.id == user_id) {
            user.cursor = cursor;
        }
    }

    /// Total number of users in the session (local + remote).
    pub fn user_count(&self) -> usize {
        self.local_user.is_some() as usize + self.remote_users.len()
    }

    /// Check if any remote users are connected.
    pub fn has_remote_users(&self) -> bool {
        !self.remote_users.is_empty()
    }

    /// Find a user by ID.
    pub fn find_user(&self, user_id: &str) -> Option<&CollabUser> {
        if let Some(local) = &self.local_user {
            if local.id == user_id {
                return Some(local);
            }
        }
        self.remote_users.iter().find(|u| u.id == user_id)
    }
}
