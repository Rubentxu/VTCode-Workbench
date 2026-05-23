//! # vtcode-ui-core
//!
//! Renderer-agnostic UI core for VTCode Workbench.
//!
//! This crate contains the **domain logic** shared by all UI renderers
//! (TUI, Leptos web, Tauri desktop). It follows DDD with SOLID principles:
//!
//! - **Domain layer**: Actions, effects, events, state aggregates, view projections
//! - **Application layer**: Reducer (pure state machine), RuntimeBridge port, UiRuntimeHandle
//! - **Infrastructure layer**: Bridge implementations (stubs, WebSocket, Tauri adapters)
//!
//! ## Architecture
//!
//! ```text
//! Domain (pure)          Application (use cases)     Infrastructure (adapters)
//! ──────────────────     ──────────────────────      ─────────────────────────
//! UiAction               reduce()                    BridgeStub
//! UiEffect               RuntimeBridge (trait)        BridgeWs (future)
//! RuntimeEvent           UiRuntimeHandle              BridgeTauri (future)
//! UiState aggregates
//! UiSnapshot views
//! ```
//!
//! ## SOLID compliance
//!
//! - **S** (Single Responsibility): Each module has one job
//! - **O** (Open/Closed): New event types and bridge impls without modifying core
//! - **L** (Liskov Substitution): Any `RuntimeBridge` impl works transparently
//! - **I** (Interface Segregation): Small focused traits, no god-interfaces
//! - **D** (Dependency Inversion): Core depends on `RuntimeBridge` trait, not concretions

pub mod application;
pub mod domain;
pub mod infrastructure;

// ─── Re-exports for ergonomic usage ─────────────────────────────────────────

// Domain types
pub use domain::{
    action::UiAction,
    effect::UiEffect,
    event::RuntimeEvent,
    types::{
        ActivePanel, ChangeType, ColorValue, CommandType, DiffLineType, EditingMode, SessionId,
        StatusTone, SuggestionId, ToolCallId, ToolCallStatus,
    },
};

// State aggregates
pub use domain::state::{
    ApprovalRequest, ApprovalState, CommandPaletteState, CommandSuggestion, ComposerState,
    DiffHunk, DiffLine, DiffState, FileDiff, FilePickerState, FileSuggestion, PanelDimensions,
    PanelState, SessionUiState, StatusBarState, StatusItem, TimelineItem, TimelineState, ToolRun,
    ToolState,
};

// Views
pub use domain::view::UiSnapshot;

// Application
#[cfg(feature = "tokio")]
pub use application::runtime::UiRuntimeHandle;
pub use application::{
    bridge::{RuntimeBridge, RuntimeEventStream},
    reducer::{UiState, apply_runtime_event, reduce},
};

// Infrastructure
#[cfg(feature = "tokio")]
pub use infrastructure::bridge_stub::BridgeStub;
