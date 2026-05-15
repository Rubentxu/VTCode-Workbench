//! Headless overlay shim — replaces TUI overlay prompts with no-op implementations.
//!
//! In headless mode, all overlay wait functions return immediately with
//! `OverlayWaitOutcome::Cancelled`. Overlays are logged for debugging purposes
//! but never displayed.

use std::sync::Arc;

use anyhow::Result;
use tokio::sync::Notify;

use vtcode_core::ui::tui::{InlineHandle, InlineSession, TransientRequest};

/// Outcome of an overlay wait operation.
#[derive(Clone, Debug)]
pub enum OverlayWaitOutcome<T> {
    /// User submitted a value through the overlay.
    Submitted(T),
    /// User cancelled the overlay.
    Cancelled,
    /// User interrupted (e.g., Ctrl-C).
    Interrupted,
    /// User requested exit.
    Exit,
}

/// Show an overlay and wait for user interaction.
///
/// In headless mode, this immediately returns `Cancelled` without blocking.
pub async fn show_overlay_and_wait<S, T, F>(
    _handle: &InlineHandle,
    _session: &mut S,
    request: TransientRequest,
    _ctrl_c_state: &Arc<HeadlessCtrlCState>,
    _ctrl_c_notify: &Arc<Notify>,
    _map_submission: F,
) -> Result<OverlayWaitOutcome<T>>
where
    S: UiSession + ?Sized,
    F: FnMut(TransientSubmission) -> Option<T>,
{
    // Log the overlay request for debugging
    tracing::debug!(?request, "headless: overlay requested but not displayed");
    // In headless mode, immediately cancel
    Ok(OverlayWaitOutcome::Cancelled)
}

/// Wait for an overlay submission without showing anything first.
///
/// In headless mode, this immediately returns `Cancelled`.
pub async fn wait_for_overlay_submission<S, T, F>(
    _handle: &InlineHandle,
    _session: &mut S,
    _ctrl_c_state: &Arc<HeadlessCtrlCState>,
    _ctrl_c_notify: &Arc<Notify>,
    mut _map_submission: F,
) -> Result<OverlayWaitOutcome<T>>
where
    S: UiSession + ?Sized,
    F: FnMut(TransientSubmission) -> Option<T>,
{
    Ok(OverlayWaitOutcome::Cancelled)
}

// Re-export types used by the headless shim
pub use vtcode_core::ui::tui::TransientSubmission;

// Import UiSession trait
use vtcode_core::core::interfaces::ui::UiSession;

/// Headless version of CtrlCState — always returns false/ready.
#[derive(Clone, Debug, Default)]
pub struct HeadlessCtrlCState;

impl HeadlessCtrlCState {
    /// Returns `false` — Ctrl-C never interrupts headless mode.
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
