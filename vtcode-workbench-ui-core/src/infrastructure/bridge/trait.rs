//! UiBridge trait — the seam between runtime and renderer implementation.
//!
//! Implementors:
//! - `TuiUiBridge`: wraps real `AnsiRenderer` + `InlineHandle`, delegates to TUI
//! - `HeadlessUiBridge`: buffers/filters for web protocol

use tokio::sync::mpsc::UnboundedReceiver;

use super::events::{BridgeMessageKind, BridgeSegment, UiEvent};

/// Outcome of an overlay wait in headless mode.
#[derive(Debug, Clone)]
pub enum HeadlessOverlayOutcome<T> {
    Submitted(T),
    Cancelled,
    Interrupted,
    Exit,
}

/// Renderer trait — abstracts the text rendering capability.
///
/// This trait is implemented by:
/// - `AnsiRenderer` in vtcode-core (for TUI)
/// - A no-op renderer in headless mode
pub trait Renderer: Send + Sync {
    /// Render a complete line with styled segments.
    fn line(&mut self, kind: BridgeMessageKind, segments: Vec<BridgeSegment>)
    -> anyhow::Result<()>;
}

/// Command sender trait — abstracts sending commands to the UI.
///
/// This trait is implemented by:
/// - `InlineHandle` in vtcode-tui (for TUI)
/// - A buffering sender in headless mode
pub trait CommandSender: Send + Sync {
    /// Send a command to the UI.
    fn send_command(&self, command: UiCommand);
}

/// UI command types for the command sender.
#[derive(Debug, Clone)]
pub enum UiCommand {
    AppendLine {
        kind: BridgeMessageKind,
        segments: Vec<BridgeSegment>,
    },
    SetPlaceholder {
        hint: Option<String>,
    },
    // ... other command variants as needed
}

/// Trait owning the UI-interaction surface for a VTCode runtime session.
///
/// Implementors:
/// - `TuiUiBridge`: wraps real `AnsiRenderer` + `InlineHandle`, delegates to TUI
/// - `HeadlessUiBridge`: buffers/filters for web protocol
pub trait UiBridge: Send + Sync {
    // ─── Accessors for upstream ─────────────────────────────────────

    /// Get mutable reference to the renderer for text rendering.
    fn as_renderer_mut(&mut self) -> &mut dyn Renderer;

    /// Get reference to the command sender for sending commands to the UI.
    fn as_command_sender(&self) -> &dyn CommandSender;

    // ─── Headless-only: event emission ────────────────────────────

    /// Emit a UI event for headless transport to the frontend.
    fn emit_ui_event(&self, _event: UiEvent) {}

    /// Returns a channel receiver for UI events (headless only).
    fn take_event_receiver(&mut self) -> Option<UnboundedReceiver<UiEvent>> {
        None
    }

    /// Check if the headless session should cancel blocking overlays.
    fn is_cancelled(&self) -> bool {
        false
    }

    // ─── Convenience helpers ───────────────────────────────────────

    /// Forward a render call to the owned renderer.
    fn render_line(
        &mut self,
        kind: BridgeMessageKind,
        segments: Vec<BridgeSegment>,
    ) -> anyhow::Result<()> {
        self.as_renderer_mut().line(kind, segments)
    }

    /// Send a command through the owned command sender.
    fn send_command(&self, command: UiCommand) {
        self.as_command_sender().send_command(command);
    }
}
