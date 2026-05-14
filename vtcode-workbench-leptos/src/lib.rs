//! # vtcode-leptos-ui
//!
//! Leptos web renderer for VTCode Workbench.
//!
//! This crate will contain Leptos components that consume `UiSnapshot`
//! and dispatch `UiAction` through the `UiRuntimeHandle`.
//!
//! ## Status: Placeholder
//!
//! The actual Leptos components will be implemented in Phase 3 of the roadmap.

pub mod dispatch;

// Re-export ui-core types for convenience
pub use vtcode_workbench_ui_core::{
    UiAction, UiEffect, UiRuntimeHandle, UiSnapshot, UiState, RuntimeEvent,
};
