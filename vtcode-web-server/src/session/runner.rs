use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;
use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig as CoreAgentConfig;
use vtcode_core::core::interfaces::session::PlanModeEntrySource;
use vtcode_core::ui::tui::{
    InlineCommand as CoreInlineCommand, InlineEvent as CoreInlineEvent,
    InlineHandle as CoreInlineHandle, InlineSession as CoreInlineSession,
};
use vtcode_tui::app::{InlineCommand, InlineEvent, TransientRequest};
use vtcode_workbench_ui_core::infrastructure::bridge::{
    HeadlessUiBridge, UiBridge, UiEvent,
};

use crate::bridge::{WebUiOutboundMessage, uievent_to_web_message};
use crate::runtime::resume::ResumeDescriptor;

pub struct RuntimeLaunchRequest {
    pub agent_config: CoreAgentConfig,
    pub vt_config: Option<VTCodeConfig>,
    pub skip_confirmations: bool,
    pub full_auto: bool,
    pub plan_mode_entry_source: PlanModeEntrySource,
    pub resume: Option<ResumeDescriptor>,
    /// Channel to receive commands from the UI (vtcode_tui type)
    pub inline_command_rx: mpsc::UnboundedReceiver<InlineCommand>,
    /// Channel to send events to the UI (vtcode_tui type)
    pub inline_event_tx: mpsc::UnboundedSender<InlineEvent>,
    /// Broadcast channel for sending WebUiOutboundMessage to clients
    pub outbound_tx: broadcast::Sender<WebUiOutboundMessage>,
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

// =============================================================================
// Translation layer: vtcode_tui <-> vtcode_core
// =============================================================================

/// Translates a vtcode_tui::InlineCommand to vtcode_core::ui::tui::InlineCommand.
/// Returns None for commands that have no equivalent in the headless protocol.
fn translate_command(cmd: InlineCommand) -> Option<CoreInlineCommand> {
    use InlineCommand as TuiCmd;
    use CoreInlineCommand as CoreCmd;

    match cmd {
        TuiCmd::AppendLine { kind, segments } => Some(CoreCmd::AppendLine { kind, segments }),
        TuiCmd::AppendPastedMessage {
            kind,
            text,
            line_count,
        } => Some(CoreCmd::AppendPastedMessage {
            kind,
            text,
            line_count,
        }),
        TuiCmd::Inline { kind, segment } => Some(CoreCmd::Inline { kind, segment }),
        TuiCmd::ReplaceLast {
            count,
            kind,
            lines,
            link_ranges: _,
        } => Some(CoreCmd::ReplaceLast { count, kind, lines }),
        TuiCmd::SetInput(text) => Some(CoreCmd::SetInput(text)),
        TuiCmd::SetEditingMode(mode) => Some(CoreCmd::SetEditingMode(mode)),
        TuiCmd::ShowTransient { request } => {
            Some(CoreCmd::ShowTransient(Box::new(translate_transient_request(*request)?)))
        }
        TuiCmd::CloseTransient => Some(CoreCmd::CloseTransient),
        TuiCmd::ClearScreen => Some(CoreCmd::ClearScreen),
        TuiCmd::Shutdown => Some(CoreCmd::Shutdown),
        TuiCmd::SetSkipConfirmations(v) => Some(CoreCmd::SetSkipConfirmations(v)),
        TuiCmd::SetPlaceholder { hint, style } => Some(CoreCmd::SetPlaceholder { hint, style }),
        TuiCmd::SetMessageLabels { agent, user } => Some(CoreCmd::SetMessageLabels { agent, user }),
        TuiCmd::SetHeaderContext { context } => Some(CoreCmd::SetHeaderContext { context }),
        TuiCmd::SetInputStatus { left, right } => Some(CoreCmd::SetInputStatus { left, right }),
        TuiCmd::ForceRedraw => Some(CoreCmd::ForceRedraw),
        TuiCmd::SetReasoningStage(stage) => Some(CoreCmd::SetReasoningStage(stage)),
        // TUI-specific commands that have no headless equivalent
        TuiCmd::SetPrompt { .. } => None,
        TuiCmd::SetTheme { .. } => None,
        TuiCmd::SetAppearance { .. } => None,
        TuiCmd::SetVimModeEnabled(_) => None,
        TuiCmd::SetQueuedInputs { .. } => None,
        TuiCmd::SetSubprocessEntries { .. } => None,
        TuiCmd::SetSubagentPreview { .. } => None,
        TuiCmd::SetLocalAgents { .. } => None,
        TuiCmd::SetCursorVisible(_) => None,
        TuiCmd::SetInputEnabled(_) => None,
        TuiCmd::ApplySuggestedPrompt(_) => None,
        TuiCmd::SetInlinePromptSuggestion { .. } => None,
        TuiCmd::ClearInlinePromptSuggestion => None,
        TuiCmd::ClearInput => None,
        TuiCmd::SuspendEventLoop => None,
        TuiCmd::ResumeEventLoop => None,
        TuiCmd::ClearInputQueue => None,
        TuiCmd::SetAutonomousMode(_) => None,
        TuiCmd::SetTerminalTitleItems { .. } => None,
        TuiCmd::SetTerminalTitleThreadLabel { .. } => None,
        TuiCmd::SetTerminalTitleGitBranch { .. } => None,
    }
}

/// Translates a vtcode_tui TransientRequest to vtcode_core TransientRequest.
/// Returns None if the request type has no headless equivalent.
fn translate_transient_request(
    request: TransientRequest,
) -> Option<vtcode_core::ui::tui::TransientRequest> {
    use TransientRequest as TuiReq;
    use vtcode_core::ui::tui::TransientRequest as CoreReq;

    match request {
        TuiReq::Modal(modal) => Some(CoreReq::Modal(
            vtcode_core::ui::tui::ModalOverlayRequest {
                title: modal.title,
                lines: modal.lines,
                secure_prompt: modal.secure_prompt,
            },
        )),
        TuiReq::List(list) => Some(CoreReq::List(
            vtcode_core::ui::tui::ListOverlayRequest {
                title: list.title,
                lines: list.lines,
                footer_hint: list.footer_hint,
                items: list.items,
                selected: list.selected,
                search: list.search,
                hotkeys: vec![], // vtcode_core doesn't have hotkeys in headless
            },
        )),
        TuiReq::Wizard(wizard) => Some(CoreReq::Wizard(
            vtcode_core::ui::tui::WizardOverlayRequest {
                title: wizard.title,
                steps: wizard.steps,
                current_step: wizard.current_step,
                search: wizard.search,
                mode: wizard.mode,
            },
        )),
        TuiReq::Diff(_) => Some(CoreReq::Diff(vtcode_core::ui::tui::DiffOverlayRequest)),
        TuiReq::FilePalette(fp) => Some(CoreReq::FilePalette(
            vtcode_core::ui::tui::FilePaletteTransientRequest {
                files: fp.files,
                workspace: fp.workspace,
                visible: fp.visible,
            },
        )),
        TuiReq::AgentPalette(ap) => Some(CoreReq::AgentPalette(
            vtcode_core::ui::tui::AgentPaletteTransientRequest {
                agents: ap
                    .agents
                    .into_iter()
                    .map(|a| vtcode_core::ui::tui::AgentPaletteItem {
                        name: a.name,
                        description: a.description,
                    })
                    .collect(),
                visible: ap.visible,
            },
        )),
        TuiReq::HistoryPicker => Some(CoreReq::HistoryPicker),
        TuiReq::SlashPalette => Some(CoreReq::SlashPalette),
        TuiReq::TaskPanel(tp) => Some(CoreReq::TaskPanel(
            vtcode_core::ui::tui::TaskPanelTransientRequest {
                lines: tp.lines,
                visible: tp.visible,
            },
        )),
        TuiReq::LocalAgents(la) => Some(CoreReq::LocalAgents(
            vtcode_core::ui::tui::LocalAgentsTransientRequest {
                visible: la.visible,
            },
        )),
    }
}

/// Translates a vtcode_core::ui::tui::InlineEvent to vtcode_tui::InlineEvent.
fn translate_event(event: CoreInlineEvent) -> InlineEvent {
    use CoreInlineEvent as CoreEv;
    use InlineEvent as TuiEv;

    match event {
        CoreEv::Submit(text) => TuiEv::Submit(text),
        CoreEv::QueueSubmit(text) => TuiEv::QueueSubmit(text),
        CoreEv::Steer(text) => TuiEv::Steer(text),
        CoreEv::ProcessLatestQueued => TuiEv::ProcessLatestQueued,
        CoreEv::EditQueue => TuiEv::EditQueue,
        CoreEv::Cancel => TuiEv::Cancel,
        CoreEv::Exit => TuiEv::Exit,
        CoreEv::Interrupt => TuiEv::Interrupt,
        CoreEv::Pause => TuiEv::Pause,
        CoreEv::Resume => TuiEv::Resume,
        CoreEv::BackgroundOperation => TuiEv::BackgroundOperation,
        CoreEv::ScrollLineUp => TuiEv::ScrollLineUp,
        CoreEv::ScrollLineDown => TuiEv::ScrollLineDown,
        CoreEv::ScrollPageUp => TuiEv::ScrollPageUp,
        CoreEv::ScrollPageDown => TuiEv::ScrollPageDown,
        CoreEv::OpenFileInEditor(path) => TuiEv::OpenFileInEditor(path),
        CoreEv::OpenUrl(url) => TuiEv::OpenUrl(url),
        CoreEv::LaunchEditor => TuiEv::LaunchEditor,
        CoreEv::ForceCancelPtySession => TuiEv::ForceCancelPtySession,
        CoreEv::RequestInlinePromptSuggestion(draft) => {
            TuiEv::RequestInlinePromptSuggestion(draft)
        }
        CoreEv::ToggleMode => TuiEv::ToggleMode,
        CoreEv::HistoryPrevious => TuiEv::HistoryPrevious,
        CoreEv::HistoryNext => TuiEv::HistoryNext,
    }
}

/// Run the headless VTCode runtime.
///
/// This function bridges between the web-server's use of vtcode_tui types
/// and the vtcode_headless crate which uses vtcode_core::ui::tui types.
async fn run_headless_runtime(req: RuntimeLaunchRequest) -> anyhow::Result<()> {
    tracing::info!("runtime task started (headless)");

    // Create channels for the headless runtime (vtcode_core types)
    // Command channel: web-server -> bridge -> headless runtime
    let (headless_command_tx, headless_command_rx) = mpsc::unbounded_channel::<CoreInlineCommand>();
    // Event channel: headless runtime -> bridge -> web-server
    let (headless_event_tx, headless_event_rx) = mpsc::unbounded_channel::<CoreInlineEvent>();

    // Create a separate channel for the headless runtime's session events.
    // The session's next_event() reads from this, but the runtime doesn't
    // actually use session events in the current implementation.
    let (_session_event_tx, session_event_rx) = mpsc::unbounded_channel::<CoreInlineEvent>();

    // Create the headless InlineSession for run_headless_agent_loop
    // Clone the command tx because InlineHandle takes ownership
    let headless_inline_handle = CoreInlineHandle::new(headless_command_tx.clone());
    let headless_inline_session = CoreInlineSession {
        handle: headless_inline_handle,
        events: session_event_rx,
    };

    // Clone the web-server's event tx for use in the bridge task
    let web_event_tx = req.inline_event_tx.clone();

    // Create a channel for HeadlessUiBridge to emit UiEvents
    let (bridge_event_tx, bridge_event_rx) = tokio::sync::mpsc::unbounded_channel::<UiEvent>();

    // Create the HeadlessUiBridge with the event receiver
    let (mut headless_ui_bridge, _command_rx) = HeadlessUiBridge::with_receiver(bridge_event_tx, bridge_event_rx);

    // Take the event receiver from the bridge for the WebSocket forwarding task
    let event_receiver = headless_ui_bridge
        .take_event_receiver()
        .expect("HeadlessUiBridge should have an event receiver");

    // Clone the outbound_tx for use in the WebSocket forwarding task
    let outbound_tx = req.outbound_tx.clone();

    // Spawn the bridge task that translates commands and forwards events
    let bridge_handle = tokio::spawn(async move {
        bridge_loop(
            req.inline_command_rx,
            headless_command_tx,
            headless_event_rx,
            web_event_tx,
        )
        .await;
    });

    // Spawn the task that forwards UiEvents from HeadlessUiBridge to WebSocket
    let uievent_forward_handle = tokio::spawn(async move {
        forward_uievent_to_websocket(event_receiver, outbound_tx).await;
    });

    // Run the headless agent loop with the HeadlessUiBridge
    let result = vtcode_headless::run_headless_agent_loop(
        &req.agent_config,
        req.vt_config,
        req.skip_confirmations,
        req.full_auto,
        req.plan_mode_entry_source,
        headless_inline_session,
        headless_command_rx,
        headless_event_tx,
        Some(&mut headless_ui_bridge),
    )
    .await;

    // Ensure the bridge tasks are stopped
    bridge_handle.abort();
    uievent_forward_handle.abort();

    tracing::info!("runtime task ended (headless)");
    result
}

/// Forwards UiEvents from HeadlessUiBridge to WebSocket clients.
///
/// Receives UiEvents, converts them via `uievent_to_web_message`, and sends
/// the resulting WebUiOutboundMessages to all subscribed WebSocket clients.
async fn forward_uievent_to_websocket(
    mut event_rx: tokio::sync::mpsc::UnboundedReceiver<UiEvent>,
    outbound_tx: broadcast::Sender<WebUiOutboundMessage>,
) {
    while let Some(event) = event_rx.recv().await {
        if let Some(web_message) = uievent_to_web_message(event) {
            if outbound_tx.send(web_message).is_err() {
                tracing::debug!("no outbound receivers for UiEvent");
                break;
            }
        }
    }
    tracing::debug!("forward_uievent_to_websocket task ended");
}

/// Bridge loop that:
/// - Receives vtcode_tui commands from the web-server, translates them, and sends to headless
/// - Receives vtcode_core events from headless, translates them, and sends to web-server
async fn bridge_loop(
    mut tui_command_rx: mpsc::UnboundedReceiver<InlineCommand>,
    headless_command_tx: mpsc::UnboundedSender<CoreInlineCommand>,
    mut headless_event_rx: mpsc::UnboundedReceiver<CoreInlineEvent>,
    web_event_tx: mpsc::UnboundedSender<InlineEvent>,
) {
    loop {
        tokio::select! {
            // Receive commands from the web-server (vtcode_tui type)
            cmd = tui_command_rx.recv() => {
                match cmd {
                    Some(tui_cmd) => {
                        if let Some(core_cmd) = translate_command(tui_cmd) {
                            if headless_command_tx.send(core_cmd).is_err() {
                                tracing::debug!("headless command channel closed");
                                break;
                            }
                        }
                        // If translate_command returns None, the command is TUI-specific
                        // and has no headless equivalent - silently drop it
                    }
                    None => {
                        tracing::info!("tui command channel closed, bridge ending");
                        break;
                    }
                }
            }
            // Receive events from the headless runtime (vtcode_core type)
            event = headless_event_rx.recv() => {
                match event {
                    Some(core_event) => {
                        let tui_event = translate_event(core_event);
                        if web_event_tx.send(tui_event).is_err() {
                            tracing::debug!("web event channel closed");
                            break;
                        }
                    }
                    None => {
                        tracing::info!("headless event channel closed, bridge ending");
                        break;
                    }
                }
            }
        }
    }
    tracing::debug!("bridge_loop task ended");
}
