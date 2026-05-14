//! # vtcode-workbench-leptos
//!
//! Leptos web renderer for VTCode Workbench.
//!
//! Consumes `UiSnapshot` from `vtcode-workbench-ui-core` and renders
//! it in the browser using Leptos components.

pub mod app;
pub mod dispatch;

// Re-export ui-core types for convenience
pub use vtcode_workbench_ui_core::{
    UiAction, UiEffect, UiSnapshot, UiState, RuntimeEvent,
};
