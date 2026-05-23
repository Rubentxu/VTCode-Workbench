//! Session runtime implementation for headless mode.

use std::time::Instant;

use anyhow::Result;
use async_trait::async_trait;
use tokio::sync::mpsc;

use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig;
use vtcode_core::core::interfaces::session::{PlanModeEntrySource, SessionRuntime, SessionRuntimeParams};
use vtcode_core::ui::tui::{InlineCommand, InlineEvent, InlineMessageKind};
use vtcode_workbench_ui_core::infrastructure::bridge::{
    BridgeMessageKind, BridgeSegment, BridgeTextStyle, UiBridge,
};

/// Unified session runtime for headless execution.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnifiedSessionRuntime;

#[async_trait]
impl SessionRuntime<()> for UnifiedSessionRuntime {
    async fn run_session(&self, _params: SessionRuntimeParams<'_, ()>) -> Result<()> {
        // Headless runtime does not use the SessionRuntime trait directly.
        // Use run_headless_agent_loop instead for headless execution.
        Ok(())
    }
}

/// Headless cleanup guard - no-op Drop implementation.
///
/// In headless mode, we don't need terminal cleanup since there's no terminal.
pub struct HeadlessCleanupGuard;

impl HeadlessCleanupGuard {
    pub fn new() -> Self {
        Self
    }
}

impl Drop for HeadlessCleanupGuard {
    fn drop(&mut self) {
        // No-op in headless mode
    }
}

/// Run the VTCode agent loop in headless mode with an existing InlineSession.
///
/// This is the public entry point for embedding VTCode as a headless runtime
/// (e.g., in web-server or desktop applications).
///
/// # Parameters
///
/// * `agent_config` - Agent configuration (model, provider, etc.)
/// * `vt_config` - Optional VTCode configuration
/// * `skip_confirmations` - Skip user confirmations
/// * `full_auto` - Full auto mode
/// * `plan_mode_entry_source` - Plan mode entry source
/// * `inline_session` - Session with handle for sending commands and receiving events
/// * `inline_command_rx` - Receiver for commands from the UI
/// * `inline_event_tx` - Sender for events to the UI
/// * `ui_bridge` - Optional HeadlessUiBridge for emitting UiEvent to web clients
///
/// # Returns
///
/// Returns `Ok(())` on successful completion or an error if execution fails.
#[allow(clippy::too_many_arguments)]
pub async fn run_headless_agent_loop(
    agent_config: &AgentConfig,
    _vt_config: Option<VTCodeConfig>,
    _skip_confirmations: bool,
    _full_auto: bool,
    _plan_mode_entry_source: PlanModeEntrySource,
    inline_session: vtcode_core::ui::tui::InlineSession,
    mut inline_command_rx: mpsc::UnboundedReceiver<InlineCommand>,
    inline_event_tx: mpsc::UnboundedSender<InlineEvent>,
    mut ui_bridge: Option<&mut dyn UiBridge>,
) -> Result<()> {
    let _cleanup_guard = HeadlessCleanupGuard::new();
    let session_start = Instant::now();

    tracing::info!(
        agent = ?agent_config.model,
        provider = %agent_config.provider,
        skip_confirmations = _skip_confirmations,
        full_auto = _full_auto,
        "run_headless_agent_loop: started"
    );

    // Create headless renderer (used when no bridge is provided)
    let handle = inline_session.clone_inline_handle();
    let mut fallback_renderer =
        crate::runloop::turn::headless_renderer::HeadlessRenderer::new(handle.clone());

    // Send startup event
    let _ = inline_event_tx.send(InlineEvent::BackgroundOperation);

    // Log startup - use bridge if available, otherwise fallback renderer
    let startup_style = vtcode_core::utils::ansi::MessageStyle::Info;
    let startup_text = "Starting headless VTCode session...";
    if let Some(bridge) = ui_bridge.as_mut() {
        let kind = message_style_to_bridge_kind(startup_style.message_kind());
        let segments = vec![BridgeSegment {
            text: startup_text.to_string(),
            style: BridgeTextStyle::default(),
        }];
        bridge.render_line(kind, segments)?;
    } else {
        fallback_renderer.line(startup_style, startup_text)?;
    }

    tracing::info!(
        "Headless session initialized with config: model={}, provider={}",
        agent_config.model,
        agent_config.provider
    );

    // Main event loop: process both commands and events
    let mut session = inline_session;
    loop {
        tokio::select! {
            // Receive commands from the UI
            cmd = inline_command_rx.recv() => {
                match cmd {
                    Some(InlineCommand::Shutdown) => {
                        tracing::info!("Shutdown command received");
                        break;
                    }
                    Some(InlineCommand::SetInput(text)) => {
                        tracing::info!(text = %text, "SetInput command - would process message");
                        // Send event acknowledging the input
                        let _ = inline_event_tx.send(InlineEvent::BackgroundOperation);
                        let style = vtcode_core::utils::ansi::MessageStyle::Info;
                        let text = format!("Received input: {}", text);
                        if let Some(bridge) = ui_bridge.as_mut() {
                            let kind = message_style_to_bridge_kind(style.message_kind());
                            let segments = vec![BridgeSegment {
                                text: text.clone(),
                                style: BridgeTextStyle::default(),
                            }];
                            bridge.render_line(kind, segments)?;
                        } else {
                            fallback_renderer.line(style, &text)?;
                        }
                    }
                    Some(InlineCommand::SetEditingMode(mode)) => {
                        tracing::info!(mode = ?mode, "SetEditingMode command");
                    }
                    Some(InlineCommand::SetSkipConfirmations(v)) => {
                        tracing::info!(skip_confirmations = v, "SetSkipConfirmations command");
                    }
                    Some(InlineCommand::AppendLine { kind, segments }) => {
                        tracing::debug!(?kind, segments_len = segments.len(), "AppendLine command");
                    }
                    Some(InlineCommand::ClearScreen) => {
                        tracing::debug!("ClearScreen command");
                    }
                    Some(InlineCommand::ShowTransient(request)) => {
                        tracing::debug!("ShowTransient: {:?}", request);
                    }
                    Some(InlineCommand::CloseTransient) => {
                        tracing::debug!("CloseTransient command");
                    }
                    Some(other) => {
                        tracing::debug!("Other command: {:?}", other);
                    }
                    None => {
                        tracing::info!("Command channel closed, exiting");
                        break;
                    }
                }
            }
            // Receive events from the session
            event = session.next_event() => {
                match event {
                    Some(InlineEvent::BackgroundOperation) => {
                        tracing::debug!("Background operation event");
                    }
                    Some(InlineEvent::Exit) => {
                        tracing::info!("Exit event received");
                        break;
                    }
                    Some(InlineEvent::Cancel) => {
                        tracing::info!("Cancel event received");
                        let _ = inline_event_tx.send(InlineEvent::Cancel);
                    }
                    Some(other) => {
                        tracing::debug!(?other, "Other event");
                    }
                    None => {
                        tracing::info!("Event channel closed, exiting");
                        break;
                    }
                }
            }
            // Periodic heartbeat to keep session alive
            _ = tokio::time::sleep(std::time::Duration::from_secs(30)) => {
                tracing::debug!("Heartbeat - session still alive");
                let _ = inline_event_tx.send(InlineEvent::BackgroundOperation);
            }
        }
    }

    // Calculate session duration
    let session_duration = session_start.elapsed();

    // Emit exit summary
    let exit_data = crate::runloop::turn::headless_postamble::ExitSummaryData {
        total_session_time: session_duration,
        code_changes: None,
        telemetry: vtcode_core::core::telemetry::TelemetryStats::default(),
        header_context: None,
        resume_identifier: None,
        budget_limit: None,
    };
    crate::runloop::turn::headless_postamble::emit_exit_summary(exit_data);

    // Send exit event
    let _ = inline_event_tx.send(InlineEvent::Exit);

    tracing::info!("run_headless_agent_loop: session ended after {:?}", session_duration);
    Ok(())
}

/// Convert InlineMessageKind to BridgeMessageKind.
///
/// These enums have identical variants but live in different crates:
/// - InlineMessageKind in vtcode_core (for TUI/InlineSession protocol)
/// - BridgeMessageKind in vtcode_workbench_ui_core (for web protocol)
fn message_style_to_bridge_kind(kind: InlineMessageKind) -> BridgeMessageKind {
    match kind {
        InlineMessageKind::Agent => BridgeMessageKind::Agent,
        InlineMessageKind::Error => BridgeMessageKind::Error,
        InlineMessageKind::Info => BridgeMessageKind::Info,
        InlineMessageKind::Policy => BridgeMessageKind::Policy,
        InlineMessageKind::Pty => BridgeMessageKind::Pty,
        InlineMessageKind::Tool => BridgeMessageKind::Tool,
        InlineMessageKind::User => BridgeMessageKind::User,
        InlineMessageKind::Warning => BridgeMessageKind::Warning,
    }
}
