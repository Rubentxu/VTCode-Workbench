//! Reducer — pure state transitions.
//!
//! The reducer is a **pure function**: `(state, action) → effects`.
//! It contains ALL UI business logic. No I/O, no async, no side effects.
//!
//! Design principle: **Single Responsibility (S)**
//! The reducer is the single authority on how state changes.
//! Renderers never mutate state directly.
//!
//! ## Usage
//!
//! ```rust,ignore
//! let effects = reduce(&mut state, action);
//! // effects are handed to the RuntimeBridge for execution
//! ```

use crate::domain::action::UiAction;
use crate::domain::effect::UiEffect;
use crate::domain::state::{
    ApprovalRequest, CollabState, CommandPaletteState, ComposerState, DiffState, FilePickerState,
    McpState, PanelState, SessionSummary, SessionUiState, StatusBarState, TimelineState, ToolState,
};
use crate::domain::types::ActivePanel;
use crate::domain::view::UiSnapshot;

/// The complete UI state — aggregate root.
#[derive(Debug, Clone)]
pub struct UiState {
    pub session: SessionUiState,
    pub timeline: TimelineState,
    pub composer: ComposerState,
    pub command_palette: CommandPaletteState,
    pub file_picker: FilePickerState,
    pub approvals: crate::domain::state::ApprovalState,
    pub tools: ToolState,
    pub diffs: DiffState,
    pub panels: PanelState,
    pub status: StatusBarState,
    pub settings: crate::domain::state::SettingsState,
    pub sessions: crate::domain::state::SessionsState,
    pub mcp: McpState,
    pub collab: CollabState,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            session: SessionUiState::default(),
            timeline: TimelineState {
                auto_scroll: true,
                ..Default::default()
            },
            composer: ComposerState {
                placeholder: "Send a message...".to_string(),
                is_focused: true,
                ..Default::default()
            },
            command_palette: CommandPaletteState::default(),
            file_picker: FilePickerState::default(),
            approvals: crate::domain::state::ApprovalState::default(),
            tools: ToolState::default(),
            diffs: DiffState::default(),
            panels: PanelState::default(),
            status: StatusBarState::default(),
            settings: crate::domain::state::SettingsState::default(),
            sessions: crate::domain::state::SessionsState::default(),
            mcp: McpState::default(),
            collab: CollabState::default(),
        }
    }
}

impl UiState {
    /// Project the current state into a renderable snapshot.
    pub fn to_snapshot(&self) -> UiSnapshot {
        use crate::domain::types::ToolCallStatus;
        use crate::domain::view::*;

        UiSnapshot {
            session: SessionView {
                provider: self.session.provider.clone(),
                model: self.session.model.clone(),
                workspace_name: self.session.workspace_name.clone(),
                workspace_root: self.session.workspace_root.clone(),
                editing_mode: self.session.editing_mode.to_string(),
                is_running: self.session.is_running,
            },

            timeline: self
                .timeline
                .items
                .iter()
                .map(|item| match item {
                    crate::domain::state::TimelineItem::UserMessage { text, timestamp } => {
                        TimelineItemView {
                            id: format!("user-{}", timestamp.timestamp_millis()),
                            item_type: TimelineItemType::UserMessage,
                            content: text.clone(),
                            timestamp: timestamp.to_rfc3339(),
                        }
                    }
                    crate::domain::state::TimelineItem::AssistantMessage {
                        id,
                        content,
                        streaming,
                        timestamp,
                    } => TimelineItemView {
                        id: id.clone(),
                        item_type: TimelineItemType::AssistantMessage {
                            streaming: *streaming,
                        },
                        content: content.clone(),
                        timestamp: timestamp.to_rfc3339(),
                    },
                    crate::domain::state::TimelineItem::ToolCall {
                        id,
                        tool_name,
                        status,
                    } => TimelineItemView {
                        id: id.to_string(),
                        item_type: TimelineItemType::ToolCall {
                            tool_name: tool_name.clone(),
                            status: match status {
                                ToolCallStatus::Pending => "pending".to_string(),
                                ToolCallStatus::Running => "running".to_string(),
                                ToolCallStatus::Completed => "completed".to_string(),
                                ToolCallStatus::Failed => "failed".to_string(),
                            },
                        },
                        content: String::new(),
                        timestamp: String::new(),
                    },
                    crate::domain::state::TimelineItem::SystemMessage { text, timestamp } => {
                        TimelineItemView {
                            id: format!("sys-{}", timestamp.timestamp_millis()),
                            item_type: TimelineItemType::SystemMessage,
                            content: text.clone(),
                            timestamp: timestamp.to_rfc3339(),
                        }
                    }
                })
                .collect(),

            composer: ComposerView {
                text: self.composer.text.clone(),
                placeholder: self.composer.placeholder.clone(),
                mentioned_files: self
                    .composer
                    .mentioned_files
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect(),
                is_focused: self.composer.is_focused,
                is_enabled: !self.session.is_running,
            },

            command_palette: if self.command_palette.is_open {
                Some(CommandPaletteView {
                    query: self.command_palette.query.clone(),
                    suggestions: self
                        .command_palette
                        .suggestions
                        .iter()
                        .map(|s| CommandSuggestionView {
                            id: s.id.clone(),
                            label: s.label.clone(),
                            description: s.description.clone(),
                            command_type: format!("{:?}", s.command_type),
                        })
                        .collect(),
                    selected_index: self.command_palette.selected_index,
                })
            } else {
                None
            },

            file_picker: if self.file_picker.is_open {
                Some(FilePickerView {
                    query: self.file_picker.query.clone(),
                    suggestions: self
                        .file_picker
                        .suggestions
                        .iter()
                        .map(|s| FileSuggestionView {
                            path: s.path.display().to_string(),
                            display_name: s.display_name.clone(),
                            relative_path: s.relative_path.clone(),
                        })
                        .collect(),
                    selected_index: self.file_picker.selected_index,
                })
            } else {
                None
            },

            approvals: self
                .approvals
                .pending
                .iter()
                .map(|a| ApprovalView {
                    id: a.id.to_string(),
                    tool_name: a.tool_name.clone(),
                    reason: a.reason.clone(),
                })
                .collect(),

            running_tools: self
                .tools
                .running
                .iter()
                .map(|t| {
                    let elapsed = t
                        .completed_at
                        .map(|c| (c - t.started_at).num_milliseconds())
                        .unwrap_or_else(|| (chrono::Utc::now() - t.started_at).num_milliseconds());
                    ToolRunView {
                        id: t.id.to_string(),
                        tool_name: t.tool_name.clone(),
                        status: match t.status {
                            ToolCallStatus::Pending => "pending".to_string(),
                            ToolCallStatus::Running => "running".to_string(),
                            ToolCallStatus::Completed => "completed".to_string(),
                            ToolCallStatus::Failed => "failed".to_string(),
                        },
                        output: t.output.clone(),
                        requires_approval: t.requires_approval,
                        elapsed_ms: Some(elapsed),
                    }
                })
                .collect(),

            diffs: self
                .diffs
                .changes
                .iter()
                .map(|d| FileDiffView {
                    path: d.path.display().to_string(),
                    change_type: format!("{:?}", d.change_type),
                    is_expanded: d.is_expanded,
                    hunks: d
                        .hunks
                        .iter()
                        .map(|h| DiffHunkView {
                            old_start: h.old_start,
                            new_start: h.new_start,
                            lines: h
                                .lines
                                .iter()
                                .map(|l| DiffLineView {
                                    line_type: format!("{:?}", l.line_type),
                                    content: l.content.clone(),
                                    old_line: l.old_line,
                                    new_line: l.new_line,
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),

            panels: PanelView {
                active_panel: format!("{:?}", self.panels.active_panel),
                sidebar_visible: self.panels.dimensions.sidebar_width.is_some(),
                inspector_visible: self.panels.dimensions.inspector_width.is_some(),
                drawer_visible: self.panels.dimensions.drawer_height.is_some(),
                width: self.panels.dimensions.total_width,
                height: self.panels.dimensions.total_height,
            },

            status_bar: StatusBarView {
                items: self
                    .status
                    .items
                    .iter()
                    .map(|i| StatusBarItemView {
                        label: i.label.clone(),
                        value: i.value.clone(),
                        tone: format!("{:?}", i.tone),
                    })
                    .collect(),
                message: self.status.message.clone(),
            },

            settings: SettingsView {
                is_open: self.settings.is_open,
                theme: self.settings.theme.clone(),
                font_size: self.settings.font_size,
                provider: self.settings.provider.clone(),
                model: self.settings.model.clone(),
            },

            sessions: SessionsView {
                sessions: self
                    .sessions
                    .sessions
                    .iter()
                    .map(|s| SessionSummaryView {
                        id: s.id.to_string(),
                        name: s.name.clone(),
                        forked_from: s.forked_from.as_ref().map(|id| id.to_string()),
                        created_at: s.created_at.to_rfc3339(),
                        last_active_at: s.last_active_at.to_rfc3339(),
                        provider: s.provider.clone(),
                        model: s.model.clone(),
                        workspace_name: s.workspace_name.clone(),
                        message_count: s.message_count,
                    })
                    .collect(),
                current_id: self.sessions.current_id.as_ref().map(|id| id.to_string()),
            },

            mcp: McpView {
                is_open: self.mcp.is_open,
                servers: self
                    .mcp
                    .servers
                    .iter()
                    .map(|s| McpServerView {
                        name: s.name.clone(),
                        status: match &s.status {
                            crate::domain::state::McpServerStatus::Connected => {
                                McpServerStatusView::Connected
                            }
                            crate::domain::state::McpServerStatus::Connecting => {
                                McpServerStatusView::Connecting
                            }
                            crate::domain::state::McpServerStatus::Disconnected => {
                                McpServerStatusView::Disconnected
                            }
                            crate::domain::state::McpServerStatus::Error(msg) => {
                                McpServerStatusView::Error {
                                    message: msg.clone(),
                                }
                            }
                        },
                        tools: s
                            .tools
                            .iter()
                            .map(|t| McpToolView {
                                name: t.name.clone(),
                                description: t.description.clone(),
                                provider: t.provider.clone(),
                                enabled: t.enabled,
                            })
                            .collect(),
                    })
                    .collect(),
            },

            collab: CollabView {
                is_active: self.collab.is_active,
                local_user: self.collab.local_user.as_ref().map(|u| CollabUserView {
                    id: u.id.clone(),
                    name: u.name.clone(),
                    avatar: u.avatar.clone(),
                    color: u.color.clone(),
                    status: CollabUserStatusView::Connected,
                    cursor: u.cursor.as_ref().map(|c| CursorPositionView {
                        file: c.file.clone(),
                        line: c.line,
                        column: c.column,
                    }),
                }),
                remote_users: self
                    .collab
                    .remote_users
                    .iter()
                    .map(|u| CollabUserView {
                        id: u.id.clone(),
                        name: u.name.clone(),
                        avatar: u.avatar.clone(),
                        color: u.color.clone(),
                        status: CollabUserStatusView::Connected,
                        cursor: u.cursor.as_ref().map(|c| CursorPositionView {
                            file: c.file.clone(),
                            line: c.line,
                            column: c.column,
                        }),
                    })
                    .collect(),
            },
        }
    }
}

// ─── Pure reducer function ──────────────────────────────────────────────────

/// Apply a user action to the state and return effects.
///
/// This is a **pure function** — no I/O, no async, no side effects.
/// The returned effects are handed to the RuntimeBridge.
pub fn reduce(state: &mut UiState, action: UiAction) -> Vec<UiEffect> {
    match action {
        // ─── Composer ───────────────────────────────────────────────────
        UiAction::SubmitMessage { text } => {
            if text.trim().is_empty() {
                return Vec::new();
            }

            state.timeline.push_user_message(text.clone());
            state.composer.clear();
            state.session.start_run();

            vec![UiEffect::SendMessageToAgent { text }]
        }

        UiAction::InsertText { text } => {
            state.composer.insert(&text);
            Vec::new()
        }

        UiAction::CancelCurrentRun => {
            state.session.end_run();
            vec![UiEffect::CancelRun]
        }

        // ─── Overlays ───────────────────────────────────────────────────
        UiAction::OpenCommandPalette => {
            state.command_palette.open();
            vec![UiEffect::LoadSlashCommands]
        }

        UiAction::CloseOverlay => {
            state.command_palette.close();
            state.file_picker.close();
            Vec::new()
        }

        UiAction::RunSlashCommand { command } => {
            state.command_palette.close();
            state.session.start_run();
            // Slash commands are handled by sending as a message
            vec![UiEffect::SendMessageToAgent {
                text: format!("/{command}"),
            }]
        }

        UiAction::SelectSuggestion { id } => {
            if state.command_palette.is_open {
                if let Some(suggestion) = state
                    .command_palette
                    .suggestions
                    .iter()
                    .find(|s| s.id == id.as_str())
                    .cloned()
                {
                    state.command_palette.close();
                    state.session.start_run();
                    return vec![UiEffect::SendMessageToAgent {
                        text: format!("/{}", suggestion.label),
                    }];
                }
            }
            Vec::new()
        }

        // ─── File references ────────────────────────────────────────────
        UiAction::OpenFilePicker => {
            state.file_picker.open();
            if let Some(root) = &state.session.workspace_root {
                vec![UiEffect::LoadFileSuggestions {
                    query: String::new(),
                    workspace_root: root.clone(),
                }]
            } else {
                Vec::new()
            }
        }

        UiAction::MentionFile { path } => {
            state.composer.mention_file(path);
            state.file_picker.close();
            Vec::new()
        }

        // ─── Tool calls ─────────────────────────────────────────────────
        UiAction::AcceptToolCall { id } => {
            state.approvals.remove(&id);
            vec![UiEffect::ApproveToolCall { id }]
        }

        UiAction::RejectToolCall { id } => {
            state.approvals.remove(&id);
            vec![UiEffect::RejectToolCall { id }]
        }

        // ─── Session lifecycle ──────────────────────────────────────────
        UiAction::CompactContext => {
            vec![UiEffect::CompactContext]
        }

        UiAction::ResumeSession { id } => {
            vec![UiEffect::ResumeSession { id }]
        }

        UiAction::ForkSession { id } => {
            vec![UiEffect::ForkSession { id }]
        }

        UiAction::SaveSession { name } => {
            use chrono::Utc;
            let id = state
                .session
                .id
                .clone()
                .unwrap_or_else(|| crate::domain::types::SessionId::new());
            let summary = SessionSummary {
                id: id.clone(),
                name,
                forked_from: None,
                created_at: Utc::now(),
                last_active_at: Utc::now(),
                provider: state.session.provider.clone(),
                model: state.session.model.clone(),
                workspace_name: state.session.workspace_name.clone(),
                message_count: state.timeline.items.len(),
            };
            state.sessions.add(summary);
            state.sessions.current_id = Some(id);
            Vec::new()
        }

        UiAction::LoadSession { id } => {
            state.sessions.current_id = Some(id.clone());
            vec![UiEffect::ResumeSession { id }]
        }

        UiAction::ForkCurrentSession => {
            let new_id = crate::domain::types::SessionId::new();
            state.session.id = Some(new_id.clone());
            state.sessions.current_id = Some(new_id.clone());
            vec![UiEffect::ForkSession { id: new_id }]
        }

        // ─── Navigation ─────────────────────────────────────────────────
        UiAction::ScrollTimeline { delta } => {
            state.timeline.scroll(delta);
            Vec::new()
        }

        UiAction::FocusComposer => {
            state.composer.is_focused = true;
            state.panels.focus(ActivePanel::Composer);
            Vec::new()
        }

        UiAction::FocusTimeline => {
            state.composer.is_focused = false;
            state.panels.focus(ActivePanel::Timeline);
            Vec::new()
        }

        // ─── Layout ─────────────────────────────────────────────────────
        UiAction::Resize { width, height } => {
            state.panels.resize(width, height);
            Vec::new()
        }

        UiAction::ToggleEditingMode => {
            state.session.editing_mode = match state.session.editing_mode {
                crate::domain::types::EditingMode::Edit => crate::domain::types::EditingMode::Plan,
                crate::domain::types::EditingMode::Plan => crate::domain::types::EditingMode::Edit,
            };
            Vec::new()
        }

        UiAction::SetEditingMode { mode } => {
            state.session.editing_mode = mode;
            Vec::new()
        }

        // ─── Settings ─────────────────────────────────────────────────────
        UiAction::OpenSettings => {
            state.settings.open();
            Vec::new()
        }

        UiAction::CloseSettings => {
            state.settings.close();
            Vec::new()
        }

        UiAction::ToggleSettings => {
            state.settings.toggle();
            Vec::new()
        }

        UiAction::SetTheme { theme } => {
            state.settings.set_theme(theme);
            vec![crate::domain::effect::UiEffect::ApplyTheme {
                theme: state.settings.theme.clone(),
            }]
        }

        UiAction::SetFontSize { size } => {
            state.settings.set_font_size(size);
            vec![crate::domain::effect::UiEffect::ApplyFontSize {
                size: state.settings.font_size,
            }]
        }

        UiAction::SetProvider { provider } => {
            state.settings.set_provider(provider);
            Vec::new()
        }

        UiAction::SetModel { model } => {
            state.settings.set_model(model);
            Vec::new()
        }

        // ─── MCP ───────────────────────────────────────────────────────
        UiAction::OpenMcpPanel => {
            state.mcp.open();
            Vec::new()
        }

        UiAction::CloseMcpPanel => {
            state.mcp.close();
            Vec::new()
        }

        UiAction::ToggleMcpPanel => {
            state.mcp.toggle();
            Vec::new()
        }

        UiAction::SetMcpToolEnabled {
            server,
            tool,
            enabled,
        } => {
            if let Some(s) = state.mcp.servers.iter_mut().find(|s| s.name == server) {
                if let Some(t) = s.tools.iter_mut().find(|t| t.name == tool) {
                    t.enabled = enabled;
                }
            }
            vec![crate::domain::effect::UiEffect::SetMcpToolEnabled {
                server,
                tool,
                enabled,
            }]
        }

        UiAction::ConnectMcpServer { name } => {
            // Optimistically set status to Connecting
            if !state.mcp.servers.iter().any(|s| s.name == *name) {
                use crate::domain::state::McpServerStatus;
                state.mcp.servers.push(crate::domain::state::McpServerView {
                    name: name.clone(),
                    status: McpServerStatus::Connecting,
                    tools: Vec::new(),
                });
            }
            vec![crate::domain::effect::UiEffect::ConnectMcpServer { name }]
        }

        UiAction::DisconnectMcpServer { name } => {
            state.mcp.servers.retain(|s| s.name != *name);
            vec![crate::domain::effect::UiEffect::DisconnectMcpServer { name }]
        }

        // ─── Collaboration ─────────────────────────────────────────────────
        UiAction::ActivateCollab => {
            state.collab.activate();
            Vec::new()
        }

        UiAction::DeactivateCollab => {
            state.collab.deactivate();
            state.collab.remote_users.clear();
            Vec::new()
        }

        UiAction::JoinCollabSession { invite_code } => {
            state.collab.activate();
            vec![crate::domain::effect::UiEffect::JoinCollabSession { invite_code }]
        }

        UiAction::LeaveCollabSession => {
            state.collab.deactivate();
            state.collab.remote_users.clear();
            vec![crate::domain::effect::UiEffect::LeaveCollabSession]
        }

        UiAction::UpdateCursorPosition { file, line, column } => {
            let cursor = crate::domain::state::CursorPosition {
                file: file.clone(),
                line,
                column,
            };
            if let Some(user) = state.collab.local_user.as_mut() {
                user.cursor = Some(cursor);
            }
            vec![crate::domain::effect::UiEffect::BroadcastCursor { file, line, column }]
        }

        UiAction::CollabUserJoined {
            id,
            name,
            avatar,
            color,
        } => {
            state.collab.add_user(crate::domain::state::CollabUser {
                id,
                name,
                avatar,
                color,
                cursor: None,
            });
            Vec::new()
        }

        UiAction::CollabUserLeft { id } => {
            state.collab.remove_user(&id);
            Vec::new()
        }

        UiAction::CollabCursorMoved {
            user_id,
            file,
            line,
            column,
        } => {
            state.collab.update_cursor(
                &user_id,
                Some(crate::domain::state::CursorPosition { file, line, column }),
            );
            Vec::new()
        }
    }
}

/// Apply a runtime event to the state.
///
/// This is also a pure function — it only mutates state, no effects.
pub fn apply_runtime_event(state: &mut UiState, event: crate::domain::event::RuntimeEvent) {
    use crate::domain::event::RuntimeEvent;

    match event {
        RuntimeEvent::AssistantDelta { content } => {
            state.timeline.append_assistant_delta(&content);
        }

        RuntimeEvent::AssistantComplete => {
            state.timeline.finalize_assistant_message();
            state.session.end_run();
        }

        RuntimeEvent::ToolCallRequested {
            id,
            tool_name,
            args,
            requires_approval,
        } => {
            state
                .tools
                .add_pending(id.clone(), tool_name.clone(), args, requires_approval);
            state.timeline.push_tool_call(id.clone(), tool_name.clone());

            if requires_approval {
                state.approvals.add(ApprovalRequest {
                    id: id.clone(),
                    tool_name: tool_name.clone(),
                    reason: format!("Tool '{}' requires approval", tool_name),
                    args: serde_json::Value::Null,
                });
            }
        }

        RuntimeEvent::ToolCallOutput { id, output, .. } => {
            state.tools.append_output(&id, &output);
        }

        RuntimeEvent::ToolCallComplete { id, status } => {
            let success = matches!(status, crate::domain::types::ToolCallStatus::Completed);
            state.tools.complete(&id, success);
        }

        RuntimeEvent::ApprovalRequired {
            id,
            tool_name,
            reason,
            args,
        } => {
            state.approvals.add(ApprovalRequest {
                id,
                tool_name,
                reason,
                args,
            });
        }

        RuntimeEvent::SessionStarted { id } => {
            state.session.id = Some(id);
            state.session.is_initialized = true;
        }

        RuntimeEvent::SessionEnded => {
            state.session.is_running = false;
        }

        RuntimeEvent::SessionMetadata {
            provider,
            model,
            workspace,
            workspace_root,
        } => {
            state.session.provider = provider;
            state.session.model = model;
            state.session.workspace_name = workspace;
            state.session.workspace_root = Some(workspace_root);
        }

        RuntimeEvent::ContextCompacted => {
            // Could add a system message to timeline
        }

        RuntimeEvent::FilesChanged { changes } => {
            use crate::domain::state::FileDiff;

            for change in changes {
                state.diffs.upsert(FileDiff {
                    path: change.path.clone(),
                    change_type: change.change_type,
                    hunks: Vec::new(), // Full diff hunks come from a separate event
                    is_expanded: false,
                });
            }
        }

        RuntimeEvent::StatusUpdate { message } => {
            state.status.message = Some(message);
        }

        RuntimeEvent::ReasoningStage { stage } => {
            if let Some(s) = &stage {
                state
                    .status
                    .set_item("reasoning", s, crate::domain::types::StatusTone::Info);
            }
        }

        RuntimeEvent::EditingModeChanged { mode } => {
            state.session.editing_mode = mode;
        }

        RuntimeEvent::Error { message } => {
            state
                .status
                .set_item("error", &message, crate::domain::types::StatusTone::Error);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::action::UiAction;
    use crate::domain::effect::UiEffect;
    use crate::domain::event::RuntimeEvent;
    use crate::domain::state::{McpServerStatus, McpServerView, McpToolView};
    use crate::domain::types::ToolCallId;

    #[test]
    fn submit_message_adds_to_timeline_and_produces_effect() {
        let mut state = UiState::default();

        let effects = reduce(
            &mut state,
            UiAction::SubmitMessage {
                text: "hello agent".to_string(),
            },
        );

        assert_eq!(effects.len(), 1);
        assert!(
            matches!(&effects[0], UiEffect::SendMessageToAgent { text } if text == "hello agent")
        );
        assert_eq!(state.timeline.len(), 1);
        assert!(state.composer.text.is_empty());
        assert!(state.session.is_running);
    }

    #[test]
    fn submit_empty_message_is_ignored() {
        let mut state = UiState::default();

        let effects = reduce(
            &mut state,
            UiAction::SubmitMessage {
                text: "   ".to_string(),
            },
        );

        assert!(effects.is_empty());
        assert!(state.timeline.is_empty());
    }

    #[test]
    fn assistant_delta_appends_to_timeline() {
        let mut state = UiState::default();

        apply_runtime_event(
            &mut state,
            RuntimeEvent::AssistantDelta {
                content: "Hello ".to_string(),
            },
        );
        apply_runtime_event(
            &mut state,
            RuntimeEvent::AssistantDelta {
                content: "world".to_string(),
            },
        );

        assert_eq!(state.timeline.len(), 1);
    }

    #[test]
    fn assistant_complete_ends_run() {
        let mut state = UiState::default();
        state.session.start_run();

        apply_runtime_event(
            &mut state,
            RuntimeEvent::AssistantDelta {
                content: "response".to_string(),
            },
        );
        apply_runtime_event(&mut state, RuntimeEvent::AssistantComplete);

        assert!(!state.session.is_running);
    }

    #[test]
    fn tool_call_with_approval_creates_approval_request() {
        let mut state = UiState::default();
        let id = ToolCallId::new();

        apply_runtime_event(
            &mut state,
            RuntimeEvent::ToolCallRequested {
                id: id.clone(),
                tool_name: "shell".to_string(),
                args: serde_json::json!({"command": "rm -rf /"}),
                requires_approval: true,
            },
        );

        assert!(state.approvals.has_pending());

        let effects = reduce(&mut state, UiAction::AcceptToolCall { id: id.clone() });
        assert!(matches!(&effects[0], UiEffect::ApproveToolCall { .. }));
        assert!(!state.approvals.has_pending());
    }

    #[test]
    fn snapshot_is_serializable() {
        let state = UiState::default();
        let snapshot = state.to_snapshot();

        let json = serde_json::to_string(&snapshot).unwrap();
        let deserialized: UiSnapshot = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.timeline.len(), snapshot.timeline.len());
    }

    #[test]
    fn toggle_editing_mode_cycles() {
        use crate::domain::types::EditingMode;

        let mut state = UiState::default();
        assert_eq!(state.session.editing_mode, EditingMode::Edit);

        reduce(&mut state, UiAction::ToggleEditingMode);
        assert_eq!(state.session.editing_mode, EditingMode::Plan);

        reduce(&mut state, UiAction::ToggleEditingMode);
        assert_eq!(state.session.editing_mode, EditingMode::Edit);
    }

    #[test]
    fn mcp_panel_open_close_toggle() {
        let mut state = UiState::default();
        assert!(!state.mcp.is_open);

        reduce(&mut state, UiAction::OpenMcpPanel);
        assert!(state.mcp.is_open);

        reduce(&mut state, UiAction::CloseMcpPanel);
        assert!(!state.mcp.is_open);

        reduce(&mut state, UiAction::ToggleMcpPanel);
        assert!(state.mcp.is_open);

        reduce(&mut state, UiAction::ToggleMcpPanel);
        assert!(!state.mcp.is_open);
    }

    #[test]
    fn mcp_connect_disconnect_server() {
        let mut state = UiState::default();
        assert!(state.mcp.servers.is_empty());

        let effects = reduce(
            &mut state,
            UiAction::ConnectMcpServer {
                name: "test-server".to_string(),
            },
        );
        assert!(
            matches!(&effects[0], UiEffect::ConnectMcpServer { name } if name == "test-server")
        );
        assert_eq!(state.mcp.servers.len(), 1);
        assert!(matches!(
            state.mcp.servers[0].status,
            McpServerStatus::Connecting
        ));

        let effects = reduce(
            &mut state,
            UiAction::DisconnectMcpServer {
                name: "test-server".to_string(),
            },
        );
        assert!(
            matches!(&effects[0], UiEffect::DisconnectMcpServer { name } if name == "test-server")
        );
        assert!(state.mcp.servers.is_empty());
    }

    #[test]
    fn mcp_set_tool_enabled() {
        let mut state = UiState::default();

        // Add a server with a tool
        state.mcp.servers.push(McpServerView {
            name: "test".to_string(),
            status: McpServerStatus::Connected,
            tools: vec![McpToolView {
                name: "tool1".to_string(),
                description: "A test tool".to_string(),
                provider: "test-provider".to_string(),
                enabled: true,
            }],
        });

        let effects = reduce(
            &mut state,
            UiAction::SetMcpToolEnabled {
                server: "test".to_string(),
                tool: "tool1".to_string(),
                enabled: false,
            },
        );
        assert!(
            matches!(&effects[0], UiEffect::SetMcpToolEnabled { server, tool, enabled }
            if server == "test" && tool == "tool1" && !enabled)
        );
        assert!(!state.mcp.servers[0].tools[0].enabled);
    }

    #[test]
    fn mcp_state_is_connected() {
        let mut state = UiState::default();
        assert!(!state.mcp.is_connected());

        state.mcp.servers.push(McpServerView {
            name: "test".to_string(),
            status: McpServerStatus::Connected,
            tools: Vec::new(),
        });
        assert!(state.mcp.is_connected());

        state.mcp.servers[0].status = McpServerStatus::Disconnected;
        assert!(!state.mcp.is_connected());
    }

    #[test]
    fn mcp_snapshot_serialization() {
        let mut state = UiState::default();
        state.mcp.servers.push(McpServerView {
            name: "test".to_string(),
            status: McpServerStatus::Connected,
            tools: vec![McpToolView {
                name: "tool1".to_string(),
                description: "desc".to_string(),
                provider: "prov".to_string(),
                enabled: true,
            }],
        });
        state.mcp.open();

        let snapshot = state.to_snapshot();
        let json = serde_json::to_string(&snapshot).unwrap();
        assert!(json.contains("\"mcp\""));
        assert!(json.contains("\"is_open\":true"));
        assert!(json.contains("\"name\":\"test\""));
    }

    // ─── Collaboration tests ────────────────────────────────────────────────

    #[test]
    fn activate_collab_sets_is_active() {
        let mut state = UiState::default();
        assert!(!state.collab.is_active);

        reduce(&mut state, UiAction::ActivateCollab);

        assert!(state.collab.is_active);
    }

    #[test]
    fn deactivate_collab_clears_state() {
        let mut state = UiState::default();
        state.collab.activate();
        state
            .collab
            .set_local_user(crate::domain::state::CollabUser {
                id: "local".to_string(),
                name: "Local User".to_string(),
                avatar: "L".to_string(),
                color: "#ff0000".to_string(),
                cursor: None,
            });
        state.collab.add_user(crate::domain::state::CollabUser {
            id: "remote1".to_string(),
            name: "Remote User".to_string(),
            avatar: "R".to_string(),
            color: "#00ff00".to_string(),
            cursor: None,
        });
        assert!(state.collab.is_active);
        assert!(state.collab.local_user.is_some());
        assert_eq!(state.collab.remote_users.len(), 1);

        reduce(&mut state, UiAction::DeactivateCollab);

        assert!(!state.collab.is_active);
        // local_user is preserved on deactivate (session info retained)
        assert!(state.collab.local_user.is_some());
        // remote_users are cleared
        assert!(state.collab.remote_users.is_empty());
    }

    #[test]
    fn join_collab_session_activates_and_produces_effect() {
        let mut state = UiState::default();
        assert!(!state.collab.is_active);

        let effects = reduce(
            &mut state,
            UiAction::JoinCollabSession {
                invite_code: "ABC123".to_string(),
            },
        );

        assert!(state.collab.is_active);
        assert_eq!(effects.len(), 1);
        assert!(
            matches!(&effects[0], UiEffect::JoinCollabSession { invite_code }
            if invite_code == "ABC123")
        );
    }

    #[test]
    fn leave_collab_session_deactivates_and_clears_users() {
        let mut state = UiState::default();
        state.collab.activate();
        state.collab.add_user(crate::domain::state::CollabUser {
            id: "remote1".to_string(),
            name: "Remote".to_string(),
            avatar: "R".to_string(),
            color: "#0000ff".to_string(),
            cursor: None,
        });

        let effects = reduce(&mut state, UiAction::LeaveCollabSession);

        assert!(!state.collab.is_active);
        assert!(state.collab.remote_users.is_empty());
        assert_eq!(effects.len(), 1);
        assert!(matches!(&effects[0], UiEffect::LeaveCollabSession));
    }

    #[test]
    fn collab_user_joined_adds_remote_user() {
        let mut state = UiState::default();

        reduce(
            &mut state,
            UiAction::CollabUserJoined {
                id: "user1".to_string(),
                name: "Alice".to_string(),
                avatar: "A".to_string(),
                color: "#ff00ff".to_string(),
            },
        );

        assert!(state.collab.has_remote_users());
        assert_eq!(state.collab.remote_users.len(), 1);
        assert_eq!(state.collab.remote_users[0].id, "user1");
        assert_eq!(state.collab.remote_users[0].name, "Alice");
    }

    #[test]
    fn collab_user_joined_prevents_duplicates() {
        let mut state = UiState::default();

        reduce(
            &mut state,
            UiAction::CollabUserJoined {
                id: "user1".to_string(),
                name: "Alice".to_string(),
                avatar: "A".to_string(),
                color: "#ff00ff".to_string(),
            },
        );
        reduce(
            &mut state,
            UiAction::CollabUserJoined {
                id: "user1".to_string(),
                name: "Alice Renamed".to_string(),
                avatar: "AR".to_string(),
                color: "#ffff00".to_string(),
            },
        );

        assert_eq!(state.collab.remote_users.len(), 1);
        assert_eq!(state.collab.remote_users[0].name, "Alice"); // unchanged
    }

    #[test]
    fn collab_user_left_removes_user() {
        let mut state = UiState::default();
        state.collab.add_user(crate::domain::state::CollabUser {
            id: "user1".to_string(),
            name: "Alice".to_string(),
            avatar: "A".to_string(),
            color: "#ff00ff".to_string(),
            cursor: None,
        });
        state.collab.add_user(crate::domain::state::CollabUser {
            id: "user2".to_string(),
            name: "Bob".to_string(),
            avatar: "B".to_string(),
            color: "#00ffff".to_string(),
            cursor: None,
        });

        reduce(
            &mut state,
            UiAction::CollabUserLeft {
                id: "user1".to_string(),
            },
        );

        assert_eq!(state.collab.remote_users.len(), 1);
        assert_eq!(state.collab.remote_users[0].id, "user2");
    }

    #[test]
    fn update_cursor_position_updates_local_user_cursor() {
        let mut state = UiState::default();
        state
            .collab
            .set_local_user(crate::domain::state::CollabUser {
                id: "local".to_string(),
                name: "Me".to_string(),
                avatar: "M".to_string(),
                color: "#ffffff".to_string(),
                cursor: None,
            });

        let effects = reduce(
            &mut state,
            UiAction::UpdateCursorPosition {
                file: "src/main.rs".to_string(),
                line: 42,
                column: 10,
            },
        );

        let cursor = state
            .collab
            .local_user
            .as_ref()
            .unwrap()
            .cursor
            .as_ref()
            .unwrap();
        assert_eq!(cursor.file, "src/main.rs");
        assert_eq!(cursor.line, 42);
        assert_eq!(cursor.column, 10);
        assert_eq!(effects.len(), 1);
        assert!(
            matches!(&effects[0], UiEffect::BroadcastCursor { file, line, column }
            if file == "src/main.rs" && *line == 42 && *column == 10)
        );
    }

    #[test]
    fn update_cursor_position_no_local_user_still_broadcasts() {
        let mut state = UiState::default();
        assert!(state.collab.local_user.is_none());

        // Even without a local user, the broadcast effect is produced
        // (the cursor might come from a remote source that needs forwarding)
        let effects = reduce(
            &mut state,
            UiAction::UpdateCursorPosition {
                file: "src/main.rs".to_string(),
                line: 42,
                column: 10,
            },
        );

        assert_eq!(effects.len(), 1);
        assert!(
            matches!(&effects[0], UiEffect::BroadcastCursor { file, line, column }
            if file == "src/main.rs" && *line == 42 && *column == 10)
        );
    }

    #[test]
    fn collab_cursor_moved_updates_remote_user_cursor() {
        let mut state = UiState::default();
        state.collab.add_user(crate::domain::state::CollabUser {
            id: "user1".to_string(),
            name: "Alice".to_string(),
            avatar: "A".to_string(),
            color: "#ff00ff".to_string(),
            cursor: None,
        });

        reduce(
            &mut state,
            UiAction::CollabCursorMoved {
                user_id: "user1".to_string(),
                file: "src/lib.rs".to_string(),
                line: 100,
                column: 5,
            },
        );

        let cursor = state.collab.remote_users[0].cursor.as_ref().unwrap();
        assert_eq!(cursor.file, "src/lib.rs");
        assert_eq!(cursor.line, 100);
        assert_eq!(cursor.column, 5);
    }

    #[test]
    fn collab_user_count_includes_local_and_remote() {
        let mut state = UiState::default();
        assert_eq!(state.collab.user_count(), 0);

        state
            .collab
            .set_local_user(crate::domain::state::CollabUser {
                id: "local".to_string(),
                name: "Me".to_string(),
                avatar: "M".to_string(),
                color: "#ffffff".to_string(),
                cursor: None,
            });
        assert_eq!(state.collab.user_count(), 1);

        state.collab.add_user(crate::domain::state::CollabUser {
            id: "r1".to_string(),
            name: "R1".to_string(),
            avatar: "1".to_string(),
            color: "#111111".to_string(),
            cursor: None,
        });
        state.collab.add_user(crate::domain::state::CollabUser {
            id: "r2".to_string(),
            name: "R2".to_string(),
            avatar: "2".to_string(),
            color: "#222222".to_string(),
            cursor: None,
        });
        assert_eq!(state.collab.user_count(), 3);
    }

    #[test]
    fn collab_snapshot_serialization() {
        let mut state = UiState::default();
        state.collab.activate();
        state
            .collab
            .set_local_user(crate::domain::state::CollabUser {
                id: "local".to_string(),
                name: "Me".to_string(),
                avatar: "M".to_string(),
                color: "#ffffff".to_string(),
                cursor: Some(crate::domain::state::CursorPosition {
                    file: "src/main.rs".to_string(),
                    line: 10,
                    column: 5,
                }),
            });
        state.collab.add_user(crate::domain::state::CollabUser {
            id: "remote1".to_string(),
            name: "Alice".to_string(),
            avatar: "A".to_string(),
            color: "#ff00ff".to_string(),
            cursor: None,
        });

        let snapshot = state.to_snapshot();
        let json = serde_json::to_string(&snapshot).unwrap();

        assert!(json.contains("\"collab\""));
        assert!(json.contains("\"is_active\":true"));
        assert!(json.contains("\"local_user\""));
        assert!(json.contains("\"remote_users\""));
        assert!(json.contains("\"name\":\"Me\""));
        assert!(json.contains("\"name\":\"Alice\""));
    }

    #[test]
    fn collab_find_user() {
        let mut state = UiState::default();
        state
            .collab
            .set_local_user(crate::domain::state::CollabUser {
                id: "local".to_string(),
                name: "Me".to_string(),
                avatar: "M".to_string(),
                color: "#ffffff".to_string(),
                cursor: None,
            });
        state.collab.add_user(crate::domain::state::CollabUser {
            id: "remote1".to_string(),
            name: "Alice".to_string(),
            avatar: "A".to_string(),
            color: "#ff00ff".to_string(),
            cursor: None,
        });

        // Find local user
        let user = state.collab.find_user("local").unwrap();
        assert_eq!(user.name, "Me");

        // Find remote user
        let user = state.collab.find_user("remote1").unwrap();
        assert_eq!(user.name, "Alice");

        // Non-existent user
        assert!(state.collab.find_user("nonexistent").is_none());
    }
}
