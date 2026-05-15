use anyhow::Result;
use async_trait::async_trait;

use vtcode_core::core::interfaces::session::{SessionRuntime, SessionRuntimeParams};

use crate::agent::runloop::ResumeSession;

use super::turn::run_single_agent_loop_unified;

#[derive(Debug, Default, Clone, Copy)]
pub struct UnifiedSessionRuntime;

#[async_trait]
impl SessionRuntime<ResumeSession> for UnifiedSessionRuntime {
    async fn run_session(&self, params: SessionRuntimeParams<'_, ResumeSession>) -> Result<()> {
        let runner = run_single_agent_loop_unified(
            params.agent_config,
            params.vt_config,
            params.skip_confirmations,
            params.full_auto,
            params.plan_mode_entry_source,
            params.resume,
            params.steering_receiver.take(),
        );
        runner.await
    }
}

/// Run the VTCode agent loop in headless mode with an existing InlineSession.
/// This is the public entry point for embedding VTCode as a headless runtime
/// (e.g., in web-server or desktop applications).
///
/// Unlike `UnifiedSessionRuntime::run_session` which uses the SessionRuntime trait
/// and requires a ResumeSession, this function is designed for new sessions only.
pub async fn run_headless_agent_loop(
    agent_config: &vtcode_core::config::types::AgentConfig,
    vt_config: Option<vtcode_core::config::loader::VTCodeConfig>,
    skip_confirmations: bool,
    full_auto: bool,
    plan_mode_entry_source: vtcode_core::core::interfaces::session::PlanModeEntrySource,
    inline_session: vtcode_tui::app::InlineSession,
) -> Result<()> {
    let (steering_tx, mut steering_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut steering_receiver = Some(steering_rx);

    // Create a minimal runtime config for the headless case
    let runner = run_single_agent_loop_unified(
        agent_config,
        vt_config,
        skip_confirmations,
        full_auto,
        plan_mode_entry_source,
        None, // no resume for headless
        steering_receiver.as_mut().take().unwrap(),
    );

    // Run the agent loop
    runner.await
}
