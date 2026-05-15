//! Web session lifecycle handler.
//!
//! Bridges the gap between the web UI's `UiAction` domain actions and
//! the VTCode runtime via InlineEvent/InlineCommand channels.

use tokio::sync::mpsc;
use vtcode_tui::app::{InlineEvent, InlineHandle};
use vtcode_workbench_ui_core::domain::action::UiAction;

use crate::transport::WebUiInboundMessage;

/// Handles the lifecycle of a web session, bridging between UI actions
/// and the VTCode runtime via InlineEvent/InlineCommand channels.
pub struct WebSessionLifecycle {
    /// Handle to send commands to the runtime
    handle: InlineHandle,
    /// Channel to send events to the runtime (e.g., Cancel, Interrupt)
    event_tx: mpsc::UnboundedSender<InlineEvent>,
}

impl WebSessionLifecycle {
    pub fn new(
        handle: InlineHandle,
        event_tx: mpsc::UnboundedSender<InlineEvent>,
    ) -> Self {
        Self {
            handle,
            event_tx,
        }
    }

    /// Handle an incoming UI message from a web client.
    /// Converts `UiAction` domain actions to `InlineCommand` for the runtime.
    pub async fn handle_ui_message(&self, msg: WebUiInboundMessage) -> anyhow::Result<()> {
        match msg {
            WebUiInboundMessage::UiAction(action) => {
                self.handle_ui_action(action).await?;
            }
            WebUiInboundMessage::PermissionPromptResponse(resp) => {
                tracing::debug!("permission prompt response: {:?}", resp);
            }
            WebUiInboundMessage::OverlayResponse(resp) => {
                tracing::debug!("overlay response: {:?}", resp);
            }
            WebUiInboundMessage::TransientResponse(resp) => {
                tracing::debug!("transient response: {:?}", resp);
            }
            WebUiInboundMessage::Ping => {
                // Ping is handled at the WebSocket level
            }
            WebUiInboundMessage::Disconnect => {
                // Disconnect is handled at the connection level
            }
        }

        Ok(())
    }

    /// Convert a `UiAction` to `InlineCommand` and send to the runtime.
    async fn handle_ui_action(&self, action: UiAction) -> anyhow::Result<()> {
        match action {
            UiAction::SubmitMessage { text } => {
                self.handle.set_input(text);
                tracing::debug!("submit message");
            }
            UiAction::InsertText { text } => {
                self.handle.set_input(text);
            }
            UiAction::CancelCurrentRun => {
                tracing::debug!("cancel current run");
                // Send Cancel event to the runtime
                let _ = self.event_tx.send(InlineEvent::Cancel);
            }
            UiAction::OpenCommandPalette => {
                tracing::debug!("open command palette requested");
            }
            UiAction::CloseOverlay => {
                tracing::debug!("close overlay");
            }
            UiAction::RunSlashCommand { command } => {
                self.handle.set_input(command);
                tracing::debug!("run slash command");
            }
            UiAction::OpenFilePicker => {
                tracing::debug!("file picker requested");
            }
            UiAction::MentionFile { path } => {
                let text = format!("@{}", path.display());
                self.handle.set_input(text);
            }
            UiAction::SelectSuggestion { id } => {
                tracing::debug!("select suggestion: {:?}", id);
            }
            UiAction::AcceptToolCall { id } => {
                tracing::debug!("accept tool call: {:?}", id);
            }
            UiAction::RejectToolCall { id } => {
                tracing::debug!("reject tool call: {:?}", id);
            }
            UiAction::CompactContext => {
                tracing::debug!("compact context");
            }
            UiAction::ResumeSession { id } => {
                tracing::debug!("resume session: {:?}", id);
            }
            UiAction::ForkSession { id } => {
                tracing::debug!("fork session: {:?}", id);
            }
            UiAction::SaveSession { name } => {
                tracing::debug!("save session: {}", name);
            }
            UiAction::LoadSession { id } => {
                tracing::debug!("load session: {:?}", id);
            }
            UiAction::ForkCurrentSession => {
                tracing::debug!("fork current session");
            }
            UiAction::ScrollTimeline { delta } => {
                tracing::debug!("scroll timeline: delta={}", delta);
            }
            UiAction::FocusComposer => {}
            UiAction::FocusTimeline => {}
            UiAction::Resize { width, height } => {
                tracing::debug!("resize: {}x{}", width, height);
            }
            UiAction::ToggleEditingMode => {
                tracing::debug!("toggle editing mode");
            }
            UiAction::SetEditingMode { mode } => {
                let inline_mode = match mode {
                    vtcode_workbench_ui_core::domain::types::EditingMode::Edit => {
                        vtcode_tui::app::EditingMode::Edit
                    }
                    vtcode_workbench_ui_core::domain::types::EditingMode::Plan => {
                        vtcode_tui::app::EditingMode::Plan
                    }
                };
                self.handle.set_editing_mode(inline_mode);
            }
            UiAction::OpenSettings => {
                tracing::debug!("open settings");
            }
            UiAction::CloseSettings => {
                tracing::debug!("close settings");
            }
            UiAction::ToggleSettings => {
                tracing::debug!("toggle settings");
            }
            UiAction::SetTheme { theme } => {
                tracing::debug!("set theme: {:?}", theme);
            }
            UiAction::SetFontSize { size } => {
                tracing::debug!("set font size: {}", size);
            }
            UiAction::SetProvider { provider } => {
                tracing::debug!("set provider: {}", provider);
            }
            UiAction::SetModel { model } => {
                tracing::debug!("set model: {}", model);
            }
            UiAction::OpenMcpPanel => {
                tracing::debug!("open MCP panel");
            }
            UiAction::CloseMcpPanel => {
                tracing::debug!("close MCP panel");
            }
            UiAction::ToggleMcpPanel => {
                tracing::debug!("toggle MCP panel");
            }
            UiAction::SetMcpToolEnabled {
                server,
                tool,
                enabled,
            } => {
                tracing::debug!("set MCP tool {} on {} enabled: {}", tool, server, enabled);
            }
            UiAction::ConnectMcpServer { name } => {
                tracing::debug!("connect MCP server: {}", name);
            }
            UiAction::DisconnectMcpServer { name } => {
                tracing::debug!("disconnect MCP server: {}", name);
            }
            UiAction::ActivateCollab => {
                tracing::debug!("activate collab");
            }
            UiAction::DeactivateCollab => {
                tracing::debug!("deactivate collab");
            }
            UiAction::JoinCollabSession { invite_code } => {
                tracing::debug!("join collab session: {}", invite_code);
            }
            UiAction::LeaveCollabSession => {
                tracing::debug!("leave collab session");
            }
            UiAction::UpdateCursorPosition { file, line, column } => {
                tracing::debug!("update cursor: {}:{}:{}", file, line, column);
            }
            UiAction::CollabUserJoined {
                id,
                name,
                avatar: _,
                color: _,
            } => {
                tracing::debug!("collab user joined: {} ({})", name, id);
            }
            UiAction::CollabUserLeft { id } => {
                tracing::debug!("collab user left: {}", id);
            }
            UiAction::CollabCursorMoved {
                user_id,
                file,
                line,
                column,
            } => {
                tracing::debug!(
                    "collab cursor moved: {} at {}:{}:{}",
                    user_id,
                    file,
                    line,
                    column
                );
            }
        }

        Ok(())
    }

    /// Shutdown the session lifecycle.
    pub async fn shutdown(&self) -> anyhow::Result<()> {
        self.handle.shutdown();
        Ok(())
    }
}
