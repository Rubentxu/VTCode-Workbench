//! Headless implementation of UiBridge — buffers/filters for web protocol.
//!
//! This bridge is used in headless environments (web/desktop renderers) where
//! there is no actual terminal rendering. It buffers events and commands
//! through channels for transport to the frontend.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use super::events::{BridgeMessageKind, BridgeSegment, UiEvent};
use super::r#trait::{CommandSender, Renderer, UiBridge, UiCommand};

/// Headless UI bridge that buffers events and commands through channels.
///
/// This bridge is used when there is no actual terminal rendering.
/// Events are sent through a channel for the frontend to consume,
/// and commands from the frontend are received through another channel.
pub struct HeadlessUiBridge {
    /// Channel sender for emitting UI events to the frontend.
    event_tx: UnboundedSender<UiEvent>,

    /// Cached receiver for UI events — taken once by the runtime.
    event_rx: Option<UnboundedReceiver<UiEvent>>,

    /// Cancellation flag for aborting blocking overlays.
    cancelled: Arc<AtomicBool>,

    /// Renderer implementation — buffers rendered lines.
    renderer: HeadlessRenderer,

    /// Command sender — buffered for headless transport.
    command_tx: UnboundedSender<UiCommand>,
}

impl HeadlessUiBridge {
    /// Create a new headless bridge.
    ///
    /// Returns the bridge and the command receiver.
    pub fn new(
        event_tx: UnboundedSender<UiEvent>,
    ) -> (Self, UnboundedReceiver<UiCommand>) {
        let (command_tx, command_rx) = tokio::sync::mpsc::unbounded_channel();
        let cancelled = Arc::new(AtomicBool::new(false));

        let bridge = Self {
            event_tx,
            event_rx: None,
            cancelled,
            renderer: HeadlessRenderer::new(),
            command_tx,
        };

        (bridge, command_rx)
    }

    /// Create a headless bridge with an event receiver.
    ///
    /// Use this when you need to provide the event receiver upfront.
    pub fn with_receiver(
        event_tx: UnboundedSender<UiEvent>,
        event_rx: UnboundedReceiver<UiEvent>,
    ) -> (Self, UnboundedReceiver<UiCommand>) {
        let (command_tx, command_rx) = tokio::sync::mpsc::unbounded_channel();
        let cancelled = Arc::new(AtomicBool::new(false));

        let bridge = Self {
            event_tx,
            event_rx: Some(event_rx),
            cancelled,
            renderer: HeadlessRenderer::new(),
            command_tx,
        };

        (bridge, command_rx)
    }

    /// Check if the bridge has been cancelled.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// Mark the bridge as cancelled.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}

// ─── Renderer implementation ──────────────────────────────────────────────────

/// A no-op renderer for headless mode that optionally buffers lines.
pub struct HeadlessRenderer {
    /// Buffered lines for debugging/testing.
    buffer: Vec<(BridgeMessageKind, Vec<BridgeSegment>)>,
}

impl HeadlessRenderer {
    /// Create a new headless renderer.
    pub fn new() -> Self {
        Self { buffer: Vec::new() }
    }

    /// Take and clear the buffered lines.
    pub fn take_buffer(&mut self) -> Vec<(BridgeMessageKind, Vec<BridgeSegment>)> {
        std::mem::take(&mut self.buffer)
    }

    /// Check if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }
}

impl Default for HeadlessRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer for HeadlessRenderer {
    fn line(
        &mut self,
        kind: BridgeMessageKind,
        segments: Vec<BridgeSegment>,
    ) -> anyhow::Result<()> {
        // Buffer the line for potential debugging/testing
        self.buffer.push((kind, segments));
        Ok(())
    }
}

// ─── CommandSender implementation ─────────────────────────────────────────────

/// A command sender that sends to a buffered channel.
pub struct BufferedCommandSender {
    tx: UnboundedSender<UiCommand>,
}

impl BufferedCommandSender {
    /// Create a new buffered command sender.
    pub fn new(tx: UnboundedSender<UiCommand>) -> Self {
        Self { tx }
    }
}

impl CommandSender for BufferedCommandSender {
    fn send_command(&self, command: UiCommand) {
        // Silently drop if the receiver is closed (headless mode)
        let _ = self.tx.send(command);
    }
}

// ─── UiBridge implementation ───────────────────────────────────────────────────

impl UiBridge for HeadlessUiBridge {
    fn as_renderer_mut(&mut self) -> &mut dyn Renderer {
        &mut self.renderer
    }

    fn as_command_sender(&self) -> &dyn CommandSender {
        // HeadlessUiBridge itself implements CommandSender via the below impl
        self
    }

    fn emit_ui_event(&self, event: UiEvent) {
        // Silently drop if the receiver is closed
        let _ = self.event_tx.send(event);
    }

    fn take_event_receiver(&mut self) -> Option<UnboundedReceiver<UiEvent>> {
        self.event_rx.take()
    }

    fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    fn render_line(
        &mut self,
        kind: BridgeMessageKind,
        segments: Vec<BridgeSegment>,
    ) -> anyhow::Result<()> {
        // For headless mode, emit a RenderLine event instead of actual rendering
        self.emit_ui_event(UiEvent::RenderLine {
            kind,
            segments: segments.clone(),
        });
        self.renderer.line(kind, segments)
    }

    fn send_command(&self, command: UiCommand) {
        self.as_command_sender().send_command(command);
    }
}

// Implement CommandSender for HeadlessUiBridge directly
impl CommandSender for HeadlessUiBridge {
    fn send_command(&self, command: UiCommand) {
        // Silently drop if the receiver is closed (headless mode)
        let _ = self.command_tx.send(command);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::bridge::events::BridgeTextStyle;

    fn make_segment(text: &str) -> BridgeSegment {
        BridgeSegment {
            text: text.to_string(),
            style: BridgeTextStyle::default(),
        }
    }

    #[tokio::test]
    async fn headless_bridge_emit_events() {
        let (event_tx, mut event_rx) = tokio::sync::mpsc::unbounded_channel();
        let (bridge, _command_rx) = HeadlessUiBridge::new(event_tx);

        let segment = make_segment("Hello");
        bridge.emit_ui_event(UiEvent::RenderLine {
            kind: BridgeMessageKind::Info,
            segments: vec![segment],
        });

        // Event should be received
        let event = tokio::time::timeout(std::time::Duration::from_millis(100), event_rx.recv())
            .await
            .unwrap()
            .unwrap();

        match event {
            UiEvent::RenderLine { kind, segments } => {
                assert_eq!(kind, BridgeMessageKind::Info);
                assert_eq!(segments.len(), 1);
                assert_eq!(segments[0].text, "Hello");
            }
            _ => panic!("Expected RenderLine event"),
        }
    }

    #[tokio::test]
    async fn headless_bridge_take_event_receiver() {
        let (event_tx, event_rx) = tokio::sync::mpsc::unbounded_channel();
        let (mut bridge, _command_rx) = HeadlessUiBridge::with_receiver(event_tx, event_rx);

        // First take should return the receiver
        let receiver = bridge.take_event_receiver();
        assert!(receiver.is_some());

        // Second take should return None
        let receiver = bridge.take_event_receiver();
        assert!(receiver.is_none());
    }

    #[tokio::test]
    async fn headless_bridge_send_command() {
        let (event_tx, _event_rx) = tokio::sync::mpsc::unbounded_channel();
        let (bridge, mut command_rx) = HeadlessUiBridge::new(event_tx);

        UiBridge::send_command(&bridge, UiCommand::SetPlaceholder {
            hint: Some("Enter a message".to_string()),
        });

        // Command should be received
        let cmd = tokio::time::timeout(std::time::Duration::from_millis(100), command_rx.recv())
            .await
            .unwrap()
            .unwrap();

        match cmd {
            UiCommand::SetPlaceholder { hint } => {
                assert_eq!(hint, Some("Enter a message".to_string()));
            }
            _ => panic!("Expected SetPlaceholder command"),
        }
    }

    #[test]
    fn headless_renderer_buffers_lines() {
        let mut renderer = HeadlessRenderer::new();

        renderer
            .line(BridgeMessageKind::Info, vec![make_segment("Line 1")])
            .unwrap();
        renderer
            .line(BridgeMessageKind::Agent, vec![make_segment("Line 2")])
            .unwrap();

        let buffer = renderer.take_buffer();
        assert_eq!(buffer.len(), 2);
        assert_eq!(buffer[0].0, BridgeMessageKind::Info);
        assert_eq!(buffer[0].1[0].text, "Line 1");
        assert_eq!(buffer[1].0, BridgeMessageKind::Agent);
        assert_eq!(buffer[1].1[0].text, "Line 2");
    }

    #[test]
    fn headless_renderer_buffer_empty_after_take() {
        let mut renderer = HeadlessRenderer::new();
        renderer
            .line(BridgeMessageKind::Info, vec![make_segment("Line")])
            .unwrap();

        assert!(!renderer.is_empty());
        renderer.take_buffer();
        assert!(renderer.is_empty());
    }
}
