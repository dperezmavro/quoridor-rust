use crate::npc::config::Config;

/// Used for managing the communication with the LLM
pub struct Client {
    config: Config,
}

impl Client {}

impl Default for Client {
    fn default() -> Self {
        Self {
            config: Config::default(),
        }
    }
}
