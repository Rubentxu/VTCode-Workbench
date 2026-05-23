//! UiBridge seam — separates runtime from renderer implementation.
//!
//! - `UiBridge` trait: the seam interface
//! - `UiEvent`: events from runtime to renderer
//! - `UiInput`: inputs from renderer to runtime
//! - `HeadlessUiBridge`: headless implementation for web/desktop renderers
//! - `TuiUiBridge`: TUI implementation wrapping AnsiRenderer + InlineHandle

pub mod events;
pub mod headless_bridge;
pub mod r#trait;
#[cfg(feature = "tui")]
pub mod tui_bridge;

pub use events::{
    BridgeListSelection, BridgeMessageKind, BridgeSegment, BridgeTextStyle, DiffOverlayRequest,
    InlineHeaderContext, ListOverlayItem, ListOverlayRequest, ModalOverlayRequest, OverlayInput,
    OverlayRequest, TransientSubmission, UiEvent, UiInput, WizardOverlayRequest, WizardStep,
};
pub use headless_bridge::{HeadlessUiBridge, HeadlessRenderer};
pub use r#trait::{CommandSender, HeadlessOverlayOutcome, Renderer, UiBridge, UiCommand};
#[cfg(feature = "tui")]
pub use tui_bridge::TuiUiBridge;
