//! # vtcode-workbench-leptos
//!
//! Leptos web renderer for VTCode Workbench.
//!
//! Consumes `UiSnapshot` from `vtcode-workbench-ui-core` and renders
//! it in the browser using Leptos components.

pub mod app;
pub mod components;
pub mod dispatch;
pub mod runtime;

#[cfg(feature = "csr")]
pub mod ws_client;

// Re-export ui-core types for convenience
pub use vtcode_workbench_ui_core::{
    RuntimeEvent, UiAction, UiEffect, UiSnapshot, UiState,
};
