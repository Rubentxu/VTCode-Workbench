//! Turn processing module for headless runtime.
//!
//! This module contains the turn loop implementation adapted from
//! `vtcode/src/agent/runloop/unified/turn/`.
//!
//! # Status
//!
//! This is a placeholder. Full implementation requires copying and adapting
//! the turn processing logic from the unified runloop.

use anyhow::Result;
use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig;
use vtcode_core::core::interfaces::session::PlanModeEntrySource;

/// Run a single agent turn in unified mode (headless adaptation).
///
/// This is a placeholder function signature that matches the original
/// `run_single_agent_loop_unified` from the unified runloop.
pub async fn run_single_agent_loop_unified(
    _agent_config: &AgentConfig,
    _vt_config: Option<VTCodeConfig>,
    _skip_confirmations: bool,
    _full_auto: bool,
    _plan_mode_entry_source: PlanModeEntrySource,
    _resume: Option<()>,
    _steering_receiver: Option<tokio::sync::mpsc::UnboundedReceiver<()>>,
) -> Result<()> {
    // Placeholder - full implementation requires extensive adaptation
    Ok(())
}
