use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig as CoreAgentConfig;
use vtcode_core::core::interfaces::session::PlanModeEntrySource;
use vtcode_tui::app::{InlineCommand, InlineEvent};

use crate::runtime::resume::ResumeDescriptor;

pub struct RuntimeLaunchRequest {
    pub agent_config: CoreAgentConfig,
    pub vt_config: Option<VTCodeConfig>,
    pub skip_confirmations: bool,
    pub full_auto: bool,
    pub plan_mode_entry_source: PlanModeEntrySource,
    pub resume: Option<ResumeDescriptor>,
    /// Channel to receive commands from the UI
    pub inline_command_rx: mpsc::UnboundedReceiver<InlineCommand>,
    /// Channel to send events to the UI
    pub inline_event_tx: mpsc::UnboundedSender<InlineEvent>,
}

pub struct RuntimeTaskHandle {
    pub join_handle: JoinHandle<anyhow::Result<()>>,
}

pub trait HostRuntimeRunner: Send + Sync {
    fn launch(&self, req: RuntimeLaunchRequest) -> anyhow::Result<RuntimeTaskHandle>;
}

/// Runtime runner that launches the headless VTCode agent loop.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmbeddedRuntimeSessionRunner;

impl HostRuntimeRunner for EmbeddedRuntimeSessionRunner {
    fn launch(&self, req: RuntimeLaunchRequest) -> anyhow::Result<RuntimeTaskHandle> {
        tracing::info!(
            agent_config = ?req.agent_config.model,
            "launching embedded runtime session (headless)"
        );

        let join_handle = tokio::spawn(async move {
            run_headless_runtime(req).await
        });
        Ok(RuntimeTaskHandle { join_handle })
    }
}

/// Run the headless VTCode runtime.
///
/// This function bridges between the web-server's use of vtcode_tui types
/// and the vtcode_headless crate which uses vtcode_core::ui::tui types.
///
/// Note: The current implementation is a placeholder that logs events.
/// Full integration requires implementing the turn processing loop in vtcode-headless.
async fn run_headless_runtime(mut req: RuntimeLaunchRequest) -> anyhow::Result<()> {
    tracing::info!("runtime task started (headless)");

    // Clone the event tx for use in this async context
    let event_tx = req.inline_event_tx.clone();

    // Main loop: consume commands from the UI
    // This is a simplified version - the full implementation would
    // process commands and send events via vtcode_headless
    loop {
        tokio::select! {
            // Receive commands from the UI
            cmd = req.inline_command_rx.recv() => {
                match cmd {
                    Some(InlineCommand::AppendLine { kind, segments }) => {
                        tracing::debug!("AppendLine: kind={:?}, segments_len={}", kind, segments.len());
                        let _ = event_tx.send(InlineEvent::BackgroundOperation);
                    }
                    Some(InlineCommand::SetInput(text)) => {
                        tracing::debug!("SetInput: {}", text);
                    }
                    Some(InlineCommand::SetEditingMode(mode)) => {
                        tracing::debug!("SetEditingMode: {:?}", mode);
                    }
                    Some(InlineCommand::ShowTransient { request }) => {
                        tracing::debug!("ShowTransient: request_type={}", std::any::type_name_of_val(&*request));
                    }
                    Some(InlineCommand::CloseTransient) => {
                        tracing::debug!("CloseTransient");
                    }
                    Some(InlineCommand::ClearScreen) => {
                        tracing::debug!("ClearScreen");
                    }
                    Some(InlineCommand::Shutdown) => {
                        tracing::info!("Shutdown received");
                        break;
                    }
                    Some(InlineCommand::SetSkipConfirmations(v)) => {
                        tracing::debug!("SetSkipConfirmations: {}", v);
                    }
                    Some(InlineCommand::SetPlaceholder { hint, style: _ }) => {
                        tracing::debug!("SetPlaceholder: hint={:?}", hint);
                    }
                    Some(InlineCommand::SetMessageLabels { agent, user }) => {
                        tracing::debug!("SetMessageLabels: agent={:?}, user={:?}", agent, user);
                    }
                    Some(_other) => {
                        tracing::debug!("Other command");
                    }
                    None => {
                        tracing::info!("command channel closed, runtime exiting");
                        break;
                    }
                }
            }
            // Periodically send a heartbeat to keep session alive
            _ = tokio::time::sleep(tokio::time::Duration::from_secs(30)) => {
                tracing::debug!("runtime heartbeat");
                let _ = event_tx.send(InlineEvent::BackgroundOperation);
            }
        }
    }

    tracing::info!("runtime task ended (headless)");
    Ok(())
}
