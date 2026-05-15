use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig as CoreAgentConfig;

pub struct RuntimeBootstrap;

impl RuntimeBootstrap {
    pub fn prepare_config(
        agent_config: &CoreAgentConfig,
        vt_config: Option<VTCodeConfig>,
    ) -> anyhow::Result<(CoreAgentConfig, Option<VTCodeConfig>)> {
        Ok((agent_config.clone(), vt_config))
    }
}
