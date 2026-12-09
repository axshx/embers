// checking daemon's gatehred data against the user config
// to create a vec of tracked alerts (to hold alert state)

use crate::alerts::Alert;
use crate::sinks::send::Sink;
use serde::Deserialize;

// currently only alerts, will have more
#[derive(Deserialize)]
pub struct Config {
    pub alerts: Vec<Alert>,
    pub agent: AgentConfig,
    #[serde(default)]
    pub sinks: Vec<Sink>,
}

#[derive(Deserialize)]
pub struct AgentConfig {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    #[serde(default = "default_max_turns")]
    pub max_turns: usize,
}

// for serde default above
fn default_max_turns() -> usize {
    20
}

pub fn load_config() -> (Config, Vec<Alert>) {
    let config_text = std::fs::read_to_string("config.toml").expect("can't read config.toml");
    let config: Config = toml::from_str(&config_text).unwrap_or_else(|e| panic!("bad config.toml: {e}"));
    let alert_states: Vec<Alert> = config.alerts.clone(); // clone to preserve user config
    (config, alert_states)
}
