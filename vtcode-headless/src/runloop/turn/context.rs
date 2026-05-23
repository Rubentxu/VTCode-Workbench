//! Headless turn context — context for headless runtime.
//!
//! This module contains `HeadlessCtrlCState` which provides a no-op
//! Ctrl-C handling for headless mode.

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
