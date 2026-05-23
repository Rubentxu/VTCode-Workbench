//! TUI implementation of UiBridge — wraps real AnsiRenderer + InlineHandle.
//!
//! This bridge is used in the actual terminal TUI environment where
//! AnsiRenderer handles ANSI escape sequences and InlineHandle communicates
//! with the TUI session.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use anstyle::{Ansi256Color, AnsiColorEnum, Color, Effects, RgbColor, Style as AnsiStyle};

use vtcode_commons::ui_protocol::{InlineMessageKind, InlineSegment, InlineTextStyle};

use super::events::{BridgeMessageKind, BridgeSegment, UiEvent};
use super::trait::{CommandSender, HeadlessOverlayOutcome, Renderer, UiBridge, UiCommand};

/// TUI implementation of the UiBridge trait.
///
/// Wraps `AnsiRenderer` for text rendering and `InlineHandle` for
/// sending commands to the TUI session.
pub struct TuiUiBridge {
    /// The ANSI renderer for producing terminal output.
    renderer: TuiAnsiRenderer,

    /// Handle to the TUI session for sending commands.
    handle: vtcode_tui::core_tui::app::InlineHandle,

    /// Command sender adapter for InlineHandle.
    command_sender: InlineHandleSender,

    /// Cancellation flag.
    cancelled: AtomicBool,
}

/// Adapter that implements `Renderer` for the TUI's AnsiRenderer.
pub struct TuiAnsiRenderer {
    /// Inner renderer — uses MessageStyle internally.
    inner: vtcode_core::utils::ansi::AnsiRenderer,
}

impl TuiUiBridge {
    /// Create a new TUI bridge with the given renderer and handle.
    pub fn new(
        renderer: vtcode_core::utils::ansi::AnsiRenderer,
        handle: vtcode_tui::core_tui::app::InlineHandle,
    ) -> Self {
        let command_sender = InlineHandleSender::new(handle.clone());
        Self {
            renderer: TuiAnsiRenderer { inner: renderer },
            handle,
            command_sender,
            cancelled: AtomicBool::new(false),
        }
    }

    /// Get a reference to the inner renderer.
    pub fn renderer_mut(&mut self) -> &mut vtcode_core::utils::ansi::AnsiRenderer {
        &mut self.renderer.inner
    }
}

// ─── BridgeMessageKind → MessageStyle ─────────────────────────────────────────

impl From<BridgeMessageKind> for vtcode_core::utils::message_style::MessageStyle {
    fn from(kind: BridgeMessageKind) -> Self {
        match kind {
            BridgeMessageKind::Agent => vtcode_core::utils::message_style::MessageStyle::Response,
            BridgeMessageKind::Error => vtcode_core::utils::message_style::MessageStyle::Error,
            BridgeMessageKind::Info => vtcode_core::utils::message_style::MessageStyle::Info,
            BridgeMessageKind::Policy => vtcode_core::utils::message_style::MessageStyle::Reasoning,
            BridgeMessageKind::Pty => vtcode_core::utils::message_style::MessageStyle::Output,
            BridgeMessageKind::Tool => vtcode_core::utils::message_style::MessageStyle::Tool,
            BridgeMessageKind::User => vtcode_core::utils::message_style::MessageStyle::User,
            BridgeMessageKind::Warning => vtcode_core::utils::message_style::MessageStyle::Warning,
        }
    }
}

// ─── BridgeTextStyle → InlineTextStyle ────────────────────────────────────────

/// Convert a bridge text style to an inline text style.
fn convert_bridge_style(style: &BridgeTextStyle) -> InlineTextStyle {
    let mut effects = Effects::empty();
    if style.bold {
        effects |= Effects::BOLD;
    }
    if style.italic {
        effects |= Effects::ITALIC;
    }
    if style.underline {
        effects |= Effects::UNDERLINE;
    }
    if style.dim {
        effects |= Effects::DIMMED;
    }

    InlineTextStyle {
        color: style.color.as_ref().and_then(|c| parse_hex_color(c)),
        bg_color: style.bg_color.as_ref().and_then(|c| parse_hex_color(c)),
        effects,
    }
}

/// Parse a hex color string (e.g., "#ff0000") to an AnsiColorEnum.
fn parse_hex_color(hex: &str) -> Option<AnsiColorEnum> {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(AnsiColorEnum::Rgb(RgbColor::new(r, g, b)))
    } else if hex.len() == 3 {
        let r = u8::from_str_radix(&hex[0..1], 16).ok()?;
        let g = u8::from_str_radix(&hex[1..2], 16).ok()?;
        let b = u8::from_str_radix(&hex[2..3], 16).ok()?;
        // Expand 3-digit hex to 6-digit
        let r = (r << 4) | r;
        let g = (g << 4) | g;
        let b = (b << 4) | b;
        Some(AnsiColorEnum::Rgb(RgbColor::new(r, g, b)))
    } else {
        None
    }
}

/// Convert bridge segments to inline segments.
fn convert_segments(segments: Vec<BridgeSegment>) -> Vec<InlineSegment> {
    segments
        .into_iter()
        .map(|seg| InlineSegment {
            text: seg.text,
            style: Arc::new(convert_bridge_style(&seg.style)),
        })
        .collect()
}

// ─── Renderer implementation ───────────────────────────────────────────────────

impl Renderer for TuiAnsiRenderer {
    fn line(
        &mut self,
        kind: BridgeMessageKind,
        segments: Vec<BridgeSegment>,
    ) -> anyhow::Result<()> {
        let style = kind.into();
        // Join all segment texts with empty string
        let text = segments
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join("");
        self.inner.line(style, &text)?;
        Ok(())
    }
}

// ─── CommandSender implementation ─────────────────────────────────────────────

/// Adapter that implements CommandSender for InlineHandle.
pub struct InlineHandleSender {
    handle: vtcode_tui::core_tui::app::InlineHandle,
}

impl InlineHandleSender {
    pub fn new(handle: vtcode_tui::core_tui::app::InlineHandle) -> Self {
        Self { handle }
    }
}

impl CommandSender for InlineHandleSender {
    fn send_command(&self, command: UiCommand) {
        match command {
            UiCommand::AppendLine { kind, segments } => {
                let kind = convert_message_kind(kind);
                let segments = convert_segments(segments);
                self.handle.append_line(kind, segments);
            }
            UiCommand::SetPlaceholder { hint } => {
                self.handle.set_placeholder(hint, None);
            }
        }
    }
}

/// Convert bridge message kind to inline message kind.
fn convert_message_kind(kind: BridgeMessageKind) -> InlineMessageKind {
    match kind {
        BridgeMessageKind::Agent => InlineMessageKind::Agent,
        BridgeMessageKind::Error => InlineMessageKind::Error,
        BridgeMessageKind::Info => InlineMessageKind::Info,
        BridgeMessageKind::Policy => InlineMessageKind::Policy,
        BridgeMessageKind::Pty => InlineMessageKind::Pty,
        BridgeMessageKind::Tool => InlineMessageKind::Tool,
        BridgeMessageKind::User => InlineMessageKind::User,
        BridgeMessageKind::Warning => InlineMessageKind::Warning,
    }
}

// ─── UiBridge implementation ───────────────────────────────────────────────────

impl UiBridge for TuiUiBridge {
    fn as_renderer_mut(&mut self) -> &mut dyn Renderer {
        &mut self.renderer
    }

    fn as_command_sender(&self) -> &dyn CommandSender {
        &self.command_sender
    }

    fn emit_ui_event(&self, _event: UiEvent) {
        // In TUI mode, events are rendered directly via the renderer
        // This is a no-op for the headless event channel
    }

    fn take_event_receiver(&mut self) -> Option<tokio::sync::mpsc::UnboundedReceiver<UiEvent>> {
        None
    }

    fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    fn render_line(
        &mut self,
        kind: BridgeMessageKind,
        segments: Vec<BridgeSegment>,
    ) -> anyhow::Result<()> {
        // Convert and send to InlineHandle for TUI rendering
        let inline_kind = convert_message_kind(kind);
        let inline_segments = convert_segments(segments);
        self.handle.append_line(inline_kind, inline_segments);

        // Also render to AnsiRenderer for transcript
        self.renderer.line(kind, segments)
    }

    fn send_command(&self, command: UiCommand) {
        self.as_command_sender().send_command(command);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_message_kind_to_message_style() {
        assert_eq!(
            BridgeMessageKind::Agent.into(),
            vtcode_core::utils::message_style::MessageStyle::Response
        );
        assert_eq!(
            BridgeMessageKind::Error.into(),
            vtcode_core::utils::message_style::MessageStyle::Error
        );
        assert_eq!(
            BridgeMessageKind::Info.into(),
            vtcode_core::utils::message_style::MessageStyle::Info
        );
        assert_eq!(
            BridgeMessageKind::Tool.into(),
            vtcode_core::utils::message_style::MessageStyle::Tool
        );
        assert_eq!(
            BridgeMessageKind::User.into(),
            vtcode_core::utils::message_style::MessageStyle::User
        );
    }

    #[test]
    fn parse_hex_color_valid() {
        assert!(parse_hex_color("#ff0000").is_some());
        assert!(parse_hex_color("#000000").is_some());
        assert!(parse_hex_color("ff0000").is_some());
        assert!(parse_hex_color("#fff").is_some());
        assert!(parse_hex_color("#abc").is_some());
    }

    #[test]
    fn parse_hex_color_invalid() {
        assert!(parse_hex_color("not-a-color").is_none());
        assert!(parse_hex_color("#gggggg").is_none());
        assert!(parse_hex_color("").is_none());
    }

    #[test]
    fn convert_bridge_style_full() {
        use super::super::events::BridgeTextStyle;

        let style = BridgeTextStyle {
            color: Some("#ff0000".to_string()),
            bg_color: Some("#0000ff".to_string()),
            bold: true,
            italic: true,
            underline: true,
            dim: false,
        };

        let inline = convert_bridge_style(&style);

        assert!(inline.color.is_some());
        assert!(inline.bg_color.is_some());
        let effects = inline.effects;
        assert!(effects.contains(Effects::BOLD));
        assert!(effects.contains(Effects::ITALIC));
        assert!(effects.contains(Effects::UNDERLINE));
        assert!(!effects.contains(Effects::DIMMED));
    }

    #[test]
    fn convert_segments_multiple() {
        use super::super::events::BridgeTextStyle;

        let segments = vec![
            BridgeSegment {
                text: "Hello ".to_string(),
                style: BridgeTextStyle::default(),
            },
            BridgeSegment {
                text: "World".to_string(),
                style: BridgeTextStyle {
                    bold: true,
                    ..Default::default()
                },
            },
        ];

        let inline = convert_segments(segments);
        assert_eq!(inline.len(), 2);
        assert_eq!(inline[0].text, "Hello ");
        assert_eq!(inline[1].text, "World");
        assert!(inline[1].style.effects.contains(Effects::BOLD));
    }
}
