use crate::npc::model::Model;
use crate::npc::models::d3_1_nano_2b::D3_1Nano2b;

/// `Config` contains information for connecting to an LLM
pub struct Config {
    endpoint: String,
    model: Box<dyn Model>,
}

const DEFAULT_ENDPOINT: &str = "http://localhost:11434/v1/systemone";

impl Config {
    /// Returns the name of the model used in this config
    pub fn model_name(&self) -> &str {
        self.model.model()
    }

    /// Returns a URL object by parsing the string
    /// # Panics
    /// This will panic if the URL parsing fails
    pub fn endpoint(&self) -> reqwest::Url {
        self.endpoint.parse().expect("invalid url")
    }

    /// Returns the current model
    #[must_use]
    pub fn model(&self) -> &dyn Model {
        self.model.as_ref()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            model: Box::new(D3_1Nano2b::default()),
            endpoint: String::from(DEFAULT_ENDPOINT),
        }
    }
}
