//! Headless renderer — no-op AnsiRenderer for headless builds.
//!
//! In headless mode, we don't render to a terminal. All output is either
//! discarded or emitted to tracing logs.

use vtcode_core::ui::tui::InlineHandle;
use vtcode_core::utils::ansi::MessageStyle;

/// Headless renderer that discards all output.
///
/// All methods are no-ops or emit `tracing::debug!` for debugging purposes.
#[derive(Clone, Debug, Default)]
pub struct HeadlessRenderer {
    // Empty — all methods are no-ops
}

impl HeadlessRenderer {
    /// Create a new HeadlessRenderer.
    pub fn new(_handle: InlineHandle) -> Self {
        Self {}
    }

    /// Emit a line of text.
    ///
    /// In headless mode, this logs the text at debug level.
    pub fn line(&mut self, style: MessageStyle, text: &str) -> anyhow::Result<()> {
        tracing::debug!(style = ?style, text = %text, "headless renderer: line");
        Ok(())
    }

    /// Emit a line only if not empty.
    ///
    /// In headless mode, this is a no-op.
    pub fn line_if_not_empty(&mut self, _style: MessageStyle) -> anyhow::Result<()> {
        Ok(())
    }

    /// Returns `false` — headless does not support inline UI.
    pub fn supports_inline_ui(&self) -> bool {
        false
    }

    /// Returns `false` — headless does not use Unicode formatting.
    pub fn should_use_unicode_formatting(&self) -> bool {
        false
    }
}
