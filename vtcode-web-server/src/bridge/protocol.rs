use vtcode_tui::app::{InlineCommand, InlineEvent};
use vtcode_workbench_ui_core::domain::effect::UiEffect;

use super::outputs::HostBridgeOutput;

pub trait InlineProtocolBridge: Send + Sync {
    fn ui_effect_to_inline_events(&self, effect: UiEffect) -> Vec<InlineEvent>;

    fn inline_command_to_outputs(&self, command: InlineCommand) -> Vec<HostBridgeOutput>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct WebInlineProtocolBridge;

impl InlineProtocolBridge for WebInlineProtocolBridge {
    fn ui_effect_to_inline_events(&self, _effect: UiEffect) -> Vec<InlineEvent> {
        Vec::new()
    }

    fn inline_command_to_outputs(&self, _command: InlineCommand) -> Vec<HostBridgeOutput> {
        vec![HostBridgeOutput::Ignore]
    }
}
