//! MCP state — MCP server connections and tool registry for the UI.
//!
//! This module tracks MCP server connections and their available tools
//! for display in the workbench UI. It mirrors the upstream MCP integration
//! in vtcode-core without depending on it directly.

use serde::{Deserialize, Serialize};

/// Connection status of an MCP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum McpServerStatus {
    /// Connected and ready.
    Connected,
    /// Connection is being established.
    Connecting,
    /// Disconnected.
    Disconnected,
    /// Connection failed with an error.
    Error(String),
}

/// An MCP tool exposed by a connected server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolView {
    /// Full tool name (e.g. "filesystem/read_file").
    pub name: String,

    /// Human-readable description.
    pub description: String,

    /// The server/provider that provides this tool.
    pub provider: String,

    /// Whether this tool is currently enabled.
    pub enabled: bool,
}

/// An MCP server that the workbench is connected to.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerView {
    /// Server name/ID.
    pub name: String,

    /// Connection status.
    pub status: McpServerStatus,

    /// Tools provided by this server.
    pub tools: Vec<McpToolView>,
}

/// The complete MCP state for the UI.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct McpState {
    /// Whether the MCP panel is open.
    pub is_open: bool,

    /// All connected MCP servers.
    pub servers: Vec<McpServerView>,
}

impl McpState {
    /// Open the MCP panel.
    pub fn open(&mut self) {
        self.is_open = true;
    }

    /// Close the MCP panel.
    pub fn close(&mut self) {
        self.is_open = false;
    }

    /// Toggle the MCP panel.
    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    /// Get all available tools across all servers.
    pub fn all_tools(&self) -> Vec<&McpToolView> {
        self.servers
            .iter()
            .filter(|s| matches!(s.status, McpServerStatus::Connected))
            .flat_map(|s| s.tools.iter())
            .filter(|t| t.enabled)
            .collect()
    }

    /// Find a server by name.
    pub fn server(&self, name: &str) -> Option<&McpServerView> {
        self.servers.iter().find(|s| s.name == name)
    }

    /// Check if any server is connected.
    pub fn is_connected(&self) -> bool {
        self.servers
            .iter()
            .any(|s| matches!(s.status, McpServerStatus::Connected))
    }
}
