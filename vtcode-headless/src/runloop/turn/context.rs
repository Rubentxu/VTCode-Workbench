//! Headless turn context — context passed to each turn of the agent loop.
//!
//! This module contains `HeadlessTurnContext` and `HeadlessCtrlCState` which
//! provide headless adaptations of the TUI turn context types.

use std::sync::Arc;

use tokio::sync::{Notify, RwLock};

use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig;
use vtcode_core::llm::provider::Message;
use vtcode_core::tools::registry::ToolRegistry;
use vtcode_core::ui::tui::{InlineHandle, InlineSession};

/// Headless version of CtrlCState — always returns false/ready.
///
/// In headless mode, Ctrl-C never interrupts the session.
#[derive(Clone, Debug, Default)]
pub struct HeadlessCtrlCState;

impl HeadlessCtrlCState {
    /// Returns `false` — Ctrl-C never exits in headless mode.
    pub fn is_exit_requested(&self) -> bool {
        false
    }

    /// Returns `false` — Ctrl-C never cancels in headless mode.
    pub fn is_cancel_requested(&self) -> bool {
        false
    }

    /// Returns `false` — Ctrl-C never stops in headless mode.
    pub fn is_stop_requested(&self) -> bool {
        false
    }

    /// No-op reset.
    pub fn reset(&self) {}
}

// Type aliases for the headless context
// These are simplified versions that don't require TUI-specific types

/// Context passed to each turn of the agent loop.
///
/// This is a headless adaptation of `TurnProcessingContext` that removes
/// all TUI dependencies and uses headless-compatible types.
pub struct HeadlessTurnContext<'a> {
    // Tool context
    pub tool_result_cache: &'a Arc<RwLock<vtcode_core::tools::ToolResultCache>>,
    pub approval_recorder: &'a Arc<vtcode_core::tools::ApprovalRecorder>,
    pub tool_registry: &'a mut ToolRegistry,
    pub tools: &'a Arc<RwLock<Vec<vtcode_core::llm::provider::ToolDefinition>>>,

    // LLM context
    pub provider_client: &'a mut Box<dyn vtcode_core::llm::provider::LLMProvider>,
    pub config: &'a mut AgentConfig,
    pub vt_cfg: Option<&'a VTCodeConfig>,

    // UI context (headless-stripped)
    pub handle: &'a InlineHandle,
    pub session: &'a mut InlineSession,
    pub session_stats: &'a mut vtcode_core::core::agent::session::SessionStats,
    pub ctrl_c_state: &'a Arc<HeadlessCtrlCState>,
    pub ctrl_c_notify: &'a Arc<Notify>,

    // Turn state
    pub working_history: &'a mut Vec<Message>,
    pub skip_confirmations: bool,
    pub full_auto: bool,
}
