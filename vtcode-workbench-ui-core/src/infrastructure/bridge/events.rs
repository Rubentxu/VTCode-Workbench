//! Bridge-level events and inputs for the UiBridge seam.
//!
//! These types represent the protocol between the renderer (browser/terminal)
//! and the runtime host. They are separate from `RuntimeEvent`/`UiEffect`
//! which are the domain-internal types.
//!
//! - `UiEvent` — runtime → renderer (what the browser displays)
//! - `UiInput` — renderer → runtime (user actions from the browser)
//! - `OverlayInput` / `TransientSubmission` — overlay interaction results

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::domain::types::EditingMode;

// ─── Bridge-specific types with serde support ────────────────────────────────
//
// The types from vtcode_commons::ui_protocol (InlineMessageKind, InlineSegment,
// InlineTextStyle, etc.) don't implement serde because they are used for local
// rendering. For the bridge protocol, we define serializable equivalents.

/// Message kind tag for inline transcript lines (bridge version with serde).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BridgeMessageKind {
    Agent,
    Error,
    Info,
    Policy,
    Pty,
    Tool,
    User,
    Warning,
}

/// Text style for inline segments (bridge version with serde).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BridgeTextStyle {
    pub color: Option<String>, // hex color like "#ff0000"
    pub bg_color: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub dim: bool,
}

/// A styled text segment (bridge version with serde).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeSegment {
    pub text: String,
    pub style: BridgeTextStyle,
}

/// Selection value for list/wizard overlays in the bridge protocol.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum BridgeListSelection {
    Model(usize),
    DynamicModel(usize),
    CustomProvider(usize),
    RefreshDynamicModels,
    Reasoning(String),
    DisableReasoning,
    Theme(String),
    Session(String),
    SessionForkMode {
        session_id: String,
        summarize: bool,
    },
    ConfigAction(String),
    SlashCommand(String),
    ToolApproval(bool),
    ToolApprovalDenyOnce,
    ToolApprovalSession,
    ToolApprovalPermanent,
    FileConflictReload,
    FileConflictViewDiff,
    FileConflictAbort,
    SessionLimitIncrease(usize),
    RewindCheckpoint(usize),
    RewindAction(String),
    AskUserChoice {
        tab_id: String,
        choice_id: String,
        text: Option<String>,
    },
    RequestUserInputAnswer {
        question_id: String,
        selected: Vec<String>,
        other: Option<String>,
    },
    PlanApprovalExecute,
    PlanApprovalEditPlan,
    PlanApprovalAutoAccept,
    OpenAIServiceTier(String),
    CustomModel,
}

// ─── Conversions from InlineListSelection ───────────────────────────────────
//
// BridgeListSelection is the serializable version used in the bridge protocol.
// InlineListSelection (from vtcode-commons) is the canonical domain type.
//
// Note: Some variants differ in representation:
// - OpenAIServiceTier: InlineListSelection uses OpenAIServiceTierChoice enum,
//   BridgeListSelection uses String (serde rename)
// - RewindAction: InlineListSelection uses RewindAction enum,
//   BridgeListSelection uses String (serde rename)

#[cfg(feature = "commons")]
impl From<vtcode_commons::ui_protocol::InlineListSelection> for BridgeListSelection {
    fn from(other: vtcode_commons::ui_protocol::InlineListSelection) -> Self {
            use vtcode_commons::ui_protocol::InlineListSelection as I;
            use vtcode_commons::ui_protocol::OpenAIServiceTierChoice as O;
            use vtcode_commons::ui_protocol::RewindAction as R;

        match other {
            I::Model(v) => BridgeListSelection::Model(v),
            I::DynamicModel(v) => BridgeListSelection::DynamicModel(v),
            I::CustomProvider(v) => BridgeListSelection::CustomProvider(v),
            I::RefreshDynamicModels => BridgeListSelection::RefreshDynamicModels,
            I::Reasoning(v) => BridgeListSelection::Reasoning(v),
            I::DisableReasoning => BridgeListSelection::DisableReasoning,
            // OpenAIServiceTierChoice -> String via serde rename
            I::OpenAIServiceTier(O::ProjectDefault) => {
                BridgeListSelection::OpenAIServiceTier("project_default".to_string())
            }
            I::OpenAIServiceTier(O::Flex) => {
                BridgeListSelection::OpenAIServiceTier("flex".to_string())
            }
            I::OpenAIServiceTier(O::Priority) => {
                BridgeListSelection::OpenAIServiceTier("priority".to_string())
            },
            I::CustomModel => BridgeListSelection::CustomModel,
            I::Theme(v) => BridgeListSelection::Theme(v),
            I::Session(v) => BridgeListSelection::Session(v),
            I::SessionForkMode { session_id, summarize } => {
                BridgeListSelection::SessionForkMode { session_id, summarize }
            }
            I::ConfigAction(v) => BridgeListSelection::ConfigAction(v),
            I::SlashCommand(v) => BridgeListSelection::SlashCommand(v),
            I::ToolApproval(v) => BridgeListSelection::ToolApproval(v),
            I::ToolApprovalDenyOnce => BridgeListSelection::ToolApprovalDenyOnce,
            I::ToolApprovalSession => BridgeListSelection::ToolApprovalSession,
            I::ToolApprovalPermanent => BridgeListSelection::ToolApprovalPermanent,
            I::FileConflictReload => BridgeListSelection::FileConflictReload,
            I::FileConflictViewDiff => BridgeListSelection::FileConflictViewDiff,
            I::FileConflictAbort => BridgeListSelection::FileConflictAbort,
            I::SessionLimitIncrease(v) => BridgeListSelection::SessionLimitIncrease(v),
            I::RewindCheckpoint(v) => BridgeListSelection::RewindCheckpoint(v),
            // RewindAction enum -> String via snake_case variant name
            I::RewindAction(R::RestoreBoth) => BridgeListSelection::RewindAction("restore_both".to_string()),
            I::RewindAction(R::RestoreConversation) => {
                BridgeListSelection::RewindAction("restore_conversation".to_string())
            }
            I::RewindAction(R::RestoreCode) => {
                BridgeListSelection::RewindAction("restore_code".to_string())
            }
            I::RewindAction(R::SummarizeFromHere) => {
                BridgeListSelection::RewindAction("summarize_from_here".to_string())
            }
            I::RewindAction(R::NeverMind) => {
                BridgeListSelection::RewindAction("never_mind".to_string())
            }
            I::AskUserChoice { tab_id, choice_id, text } => {
                BridgeListSelection::AskUserChoice { tab_id, choice_id, text }
            }
            I::RequestUserInputAnswer { question_id, selected, other } => {
                BridgeListSelection::RequestUserInputAnswer { question_id, selected, other }
            }
            I::PlanApprovalExecute => BridgeListSelection::PlanApprovalExecute,
            I::PlanApprovalEditPlan => BridgeListSelection::PlanApprovalEditPlan,
            I::PlanApprovalAutoAccept => BridgeListSelection::PlanApprovalAutoAccept,
        }
    }
}

#[cfg(feature = "commons")]
impl From<BridgeListSelection>
    for vtcode_commons::ui_protocol::InlineListSelection
{
    fn from(other: BridgeListSelection) -> Self {
            use vtcode_commons::ui_protocol::InlineListSelection as I;
            use vtcode_commons::ui_protocol::OpenAIServiceTierChoice as O;
            use vtcode_commons::ui_protocol::RewindAction as R;

        match other {
            BridgeListSelection::Model(v) => I::Model(v),
            BridgeListSelection::DynamicModel(v) => I::DynamicModel(v),
            BridgeListSelection::CustomProvider(v) => I::CustomProvider(v),
            BridgeListSelection::RefreshDynamicModels => I::RefreshDynamicModels,
            BridgeListSelection::Reasoning(v) => I::Reasoning(v),
            BridgeListSelection::DisableReasoning => I::DisableReasoning,
            // OpenAIServiceTier String -> enum via FromStr (infallible for known variants)
            BridgeListSelection::OpenAIServiceTier(s) => {
                match s.as_str() {
                    "project_default" => I::OpenAIServiceTier(O::ProjectDefault),
                    "flex" => I::OpenAIServiceTier(O::Flex),
                    "priority" => I::OpenAIServiceTier(O::Priority),
                    // Fallback: use Flex as default for unknown variants
                    // (preserves compatibility with future enum extensions)
                    _ => I::OpenAIServiceTier(O::Flex),
                }
            }
            BridgeListSelection::CustomModel => I::CustomModel,
            BridgeListSelection::Theme(v) => I::Theme(v),
            BridgeListSelection::Session(v) => I::Session(v),
            BridgeListSelection::SessionForkMode { session_id, summarize } => {
                I::SessionForkMode { session_id, summarize }
            }
            BridgeListSelection::ConfigAction(v) => I::ConfigAction(v),
            BridgeListSelection::SlashCommand(v) => I::SlashCommand(v),
            BridgeListSelection::ToolApproval(v) => I::ToolApproval(v),
            BridgeListSelection::ToolApprovalDenyOnce => I::ToolApprovalDenyOnce,
            BridgeListSelection::ToolApprovalSession => I::ToolApprovalSession,
            BridgeListSelection::ToolApprovalPermanent => I::ToolApprovalPermanent,
            BridgeListSelection::FileConflictReload => I::FileConflictReload,
            BridgeListSelection::FileConflictViewDiff => I::FileConflictViewDiff,
            BridgeListSelection::FileConflictAbort => I::FileConflictAbort,
            BridgeListSelection::SessionLimitIncrease(v) => I::SessionLimitIncrease(v),
            BridgeListSelection::RewindCheckpoint(v) => I::RewindCheckpoint(v),
            // RewindAction String -> enum via FromStr (infallible for known variants)
            BridgeListSelection::RewindAction(s) => {
                match s.as_str() {
                    "restore_both" => I::RewindAction(R::RestoreBoth),
                    "restore_conversation" => I::RewindAction(R::RestoreConversation),
                    "restore_code" => I::RewindAction(R::RestoreCode),
                    "summarize_from_here" => I::RewindAction(R::SummarizeFromHere),
                    "never_mind" => I::RewindAction(R::NeverMind),
                    // Fallback: use NeverMind as default for unknown variants
                    _ => I::RewindAction(R::NeverMind),
                }
            }
            BridgeListSelection::AskUserChoice { tab_id, choice_id, text } => {
                I::AskUserChoice { tab_id, choice_id, text }
            }
            BridgeListSelection::RequestUserInputAnswer { question_id, selected, other } => {
                I::RequestUserInputAnswer { question_id, selected, other }
            }
            BridgeListSelection::PlanApprovalExecute => I::PlanApprovalExecute,
            BridgeListSelection::PlanApprovalEditPlan => I::PlanApprovalEditPlan,
            BridgeListSelection::PlanApprovalAutoAccept => I::PlanApprovalAutoAccept,
        }
    }
}

// ─── Overlay request types ──────────────────────────────────────────────────

/// Request to show a transient overlay in the renderer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OverlayRequest {
    Modal(ModalOverlayRequest),
    List(ListOverlayRequest),
    Wizard(WizardOverlayRequest),
    Diff(DiffOverlayRequest),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModalOverlayRequest {
    pub title: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListOverlayRequest {
    pub title: String,
    pub items: Vec<ListOverlayItem>,
    pub selected: Option<BridgeListSelection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListOverlayItem {
    pub title: String,
    pub subtitle: Option<String>,
    pub selection: Option<BridgeListSelection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardOverlayRequest {
    pub title: String,
    pub steps: Vec<WizardStep>,
    pub current_step: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardStep {
    pub title: String,
    pub question: String,
    pub items: Vec<ListOverlayItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffOverlayRequest;

// ─── UiEvent — runtime to renderer ────────────────────────────────────────

/// Event sent from the runtime to the renderer (browser/terminal).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UiEvent {
    /// Append a new transcript line with styled segments.
    RenderLine {
        kind: BridgeMessageKind,
        segments: Vec<BridgeSegment>,
    },

    /// Update the current inline (streaming) line with a new segment.
    RenderInline {
        kind: BridgeMessageKind,
        segment: BridgeSegment,
    },

    /// Replace the last N lines with new content (e.g., thought expansion).
    ReplaceLast {
        count: usize,
        kind: BridgeMessageKind,
        lines: Vec<Vec<BridgeSegment>>,
    },

    /// Set the editing mode (Edit vs Plan).
    SetEditingMode(EditingMode),

    /// Update the reasoning stage indicator.
    SetReasoningStage(Option<String>),

    /// Update the header context block.
    SetHeaderContext { context: Box<InlineHeaderContext> },

    /// Update the input area status indicators.
    SetInputStatus {
        left: Option<String>,
        right: Option<String>,
    },

    /// Update agent/user message labels.
    SetMessageLabels {
        agent: Option<String>,
        user: Option<String>,
    },

    /// Update the input placeholder hint.
    SetPlaceholder {
        hint: Option<String>,
        style: Option<BridgeTextStyle>,
    },

    /// Request to show a transient overlay.
    ShowOverlay(OverlayRequest),

    /// Request to close any open overlay.
    CloseOverlay,

    /// Session metadata was updated.
    SessionMetadata {
        provider: String,
        model: String,
        workspace: String,
        workspace_root: PathBuf,
    },

    /// Runtime is shutting down.
    Shutdown,

    /// Clear the transcript screen.
    ClearScreen,

    /// Force a full redraw.
    ForceRedraw,
}

/// Header context for the inline session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InlineHeaderContext {
    pub app_name: String,
    pub provider: String,
    pub model: String,
    pub git: String,
    pub mode: String,
    pub reasoning: String,
    pub reasoning_stage: Option<String>,
    pub workspace_trust: String,
    pub tools: String,
    pub mcp: String,
    pub editing_mode: EditingMode,
}

// ─── UiInput — renderer to runtime ──────────────────────────────────────────

/// Input/action sent from the renderer (browser/terminal) to the runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UiInput {
    /// Submit a user message.
    Submit(String),

    /// Queue a message for later submission.
    QueueSubmit(String),

    /// Steer the agent with an instruction.
    Steer(String),

    /// Process the latest queued message.
    ProcessLatestQueued,

    /// Edit items in the pending queue.
    EditQueue,

    /// Cancel the current run.
    Cancel,

    /// Exit the session.
    Exit,

    /// Interrupt the agent.
    Interrupt,

    /// Pause the agent.
    Pause,

    /// Resume the agent.
    Resume,

    /// Handle an overlay interaction result.
    Overlay(OverlayInput),
}

/// Input from a transient overlay.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OverlayInput {
    Submit(TransientSubmission),
    Cancel,
    Hotkey(String),
}

/// Result of a transient overlay submission.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransientSubmission {
    /// A single item was selected from a list.
    Selection(BridgeListSelection),

    /// Multiple items were selected from a wizard.
    Wizard(Vec<BridgeListSelection>),

    /// Apply the current diff.
    DiffApply,

    /// Reject/revert the current diff.
    DiffReject,

    /// A hotkey was pressed.
    Hotkey(String),
}
