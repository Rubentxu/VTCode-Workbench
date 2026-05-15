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
pub async fn run_headless_agent_loop(
    agent_config: &AgentConfig,
    vt_config: Option<VTCodeConfig>,
    skip_confirmations: bool,
    full_auto: bool,
    plan_mode_entry_source: PlanModeEntrySource,
    inline_session: vtcode_core::ui::tui::InlineSession,
) -> Result<()> {
    // TODO: Implement full headless runtime by adapting the unified runloop from
    // vtcode/src/agent/runloop/unified/. The implementation requires:
    //
    // 1. Copy remaining headless-compatible modules from unified/
    // 2. Replace all `crate::` imports with proper external crate references
    // 3. Stub out TUI-specific functionality (panic_hook, ANSI rendering, etc.)
    // 4. Wire up the turn loop to use the provided InlineSession
    //
    // For now, this is a minimal stub that logs the configuration and returns.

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

    // Keep the session alive by processing events until the channel closes
    let mut session = inline_session;
    while let Some(event) = session.next_event().await {
        tracing::debug!(?event, "headless session event");
    }

    tracing::info!("run_headless_agent_loop: session ended");
    Ok(())
}
