use vtcode_core::config::loader::VTCodeConfig;
use vtcode_core::config::types::AgentConfig as CoreAgentConfig;

pub fn load_runtime_config(
    agent_config: &CoreAgentConfig,
    vt_config: Option<VTCodeConfig>,
) -> anyhow::Result<(CoreAgentConfig, Option<VTCodeConfig>)> {
    Ok((agent_config.clone(), vt_config))
}
