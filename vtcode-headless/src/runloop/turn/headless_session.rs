//! Headless session context — context for the entire headless session lifecycle.
//!
//! This module provides `HeadlessSessionContext` which holds all the state
//! needed for a headless VTCode session.

use std::sync::Arc;

use anyhow::Result;
use tokio::sync::RwLock;

use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig;
use vtcode_core::core::interfaces::session::PlanModeEntrySource;
use vtcode_core::core::threads::ThreadManager;
use vtcode_core::llm::provider::Message;
use vtcode_core::ui::tui::InlineSession;

/// Context for the entire headless session lifecycle.
///
/// This struct holds all the state needed to run the VTCode agent loop
/// in headless mode.
pub struct HeadlessSessionContext {
    /// Agent configuration.
    pub config: AgentConfig,
    /// VTCode configuration.
    pub vt_config: Option<VTCodeConfig>,
    /// Skip user confirmations.
    pub skip_confirmations: bool,
    /// Full auto mode.
    pub full_auto: bool,
    /// Plan mode entry source.
    pub plan_mode_entry_source: PlanModeEntrySource,
    /// The InlineSession handle for sending commands and receiving events.
    pub inline_session: InlineSession,
    /// Thread manager for session archival.
    pub thread_manager: ThreadManager,
    /// Conversation history (messages).
    pub messages: Vec<Message>,
    /// Session bootstrap metadata.
    pub session_bootstrap: SessionBootstrap,
    /// Provider client for LLM calls.
    pub provider_client: Box<dyn vtcode_core::llm::provider::LLMProvider>,
    /// Tool registry.
    pub tool_registry: Arc<RwLock<vtcode_core::tools::ToolRegistry>>,
}

impl HeadlessSessionContext {
    /// Create a new `HeadlessSessionContext`.
    ///
    /// This initializes the provider client, tool registry, runtime, and other
    /// session components similar to `initialize_session()` in session_setup.
    #[allow(clippy::too_many_arguments)]
    pub async fn new(
        config: AgentConfig,
        vt_config: Option<VTCodeConfig>,
        skip_confirmations: bool,
        full_auto: bool,
        plan_mode_entry_source: PlanModeEntrySource,
        inline_session: InlineSession,
        provider_client: Box<dyn vtcode_core::llm::provider::LLMProvider>,
        tool_registry: vtcode_core::tools::ToolRegistry,
    ) -> Result<Self> {
        // Create thread manager
        let thread_manager = ThreadManager::new();

        // Create empty messages vector
        let messages = Vec::new();

        // Create session bootstrap with defaults
        let session_bootstrap = SessionBootstrap::default();

        Ok(Self {
            config,
            vt_config,
            skip_confirmations,
            full_auto,
            plan_mode_entry_source,
            inline_session,
            thread_manager,
            messages,
            session_bootstrap,
            provider_client,
            tool_registry: Arc::new(RwLock::new(tool_registry)),
        })
    }
}

/// Session bootstrap metadata.
#[derive(Default, Clone)]
pub struct SessionBootstrap {
    pub placeholder: Option<String>,
    pub prompt_addendum: Option<String>,
    pub mcp_enabled: Option<bool>,
    pub mcp_providers: Option<Vec<vtcode_core::config::mcp::McpProviderConfig>>,
    pub mcp_error: Option<String>,
    pub header_highlights: Vec<vtcode_core::ui::tui::InlineHeaderHighlight>,
    pub acp_workspace_trust: Option<vtcode_core::config::AgentClientProtocolZedWorkspaceTrustMode>,
}
