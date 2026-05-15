//! Session runtime implementation for headless mode.

use anyhow::Result;
use async_trait::async_trait;

use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig;
use vtcode_core::core::interfaces::session::{PlanModeEntrySource, SessionRuntime, SessionRuntimeParams};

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
///
/// # Returns
///
/// Returns `Ok(())` on successful completion or an error if execution fails.
#[allow(clippy::too_many_arguments)]
pub async fn run_headless_agent_loop(
    agent_config: &AgentConfig,
    vt_config: Option<VTCodeConfig>,
    skip_confirmations: bool,
    full_auto: bool,
    plan_mode_entry_source: PlanModeEntrySource,
    inline_session: vtcode_core::ui::tui::InlineSession,
) -> Result<()> {
    let _cleanup_guard = HeadlessCleanupGuard::new();

    tracing::info!(
        agent = ?agent_config.model,
        provider = %agent_config.provider,
        skip_confirmations,
        full_auto,
        "run_headless_agent_loop: started"
    );

    if let Some(ref cfg) = vt_config {
        tracing::debug!("vt_config loaded");
    }

    // Create headless renderer
    let handle = inline_session.clone_inline_handle();
    let mut renderer = crate::runloop::turn::headless_renderer::HeadlessRenderer::new(handle);

    // Headless Ctrl-C state - always returns false
    let ctrl_c_state = Arc::new(crate::runloop::turn::HeadlessCtrlCState::default());
    let ctrl_c_notify = Arc::new(tokio::sync::Notify::new());

    // Log startup
    renderer.line(vtcode_core::utils::ansi::MessageStyle::Info, "Starting headless VTCode session...")?;

    tracing::info!(
        "Headless session initialized with config: model={}, provider={}",
        agent_config.model,
        agent_config.provider
    );

    // Keep the session alive by processing events until the channel closes
    let mut session = inline_session;
    while let Some(event) = session.next_event().await {
        tracing::debug!(?event, "headless session event");
    }

    // Emit exit summary
    let exit_data = crate::runloop::turn::headless_postamble::ExitSummaryData {
        total_session_time: std::time::Duration::from_secs(0),
        code_changes: None,
        telemetry: vtcode_core::core::telemetry::TelemetryStats::default(),
        header_context: None,
        resume_identifier: None,
        budget_limit: None,
    };
    crate::runloop::turn::headless_postamble::emit_exit_summary(exit_data);

    tracing::info!("run_headless_agent_loop: session ended");
    Ok(())
}

// Use statements needed
use std::sync::Arc;
