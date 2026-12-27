use crate::npc::model::Model;
use crate::npc::models::bonsai2::Bonsai2;
use reqwest::Url;

/// `Config` contains information for connecting to an LLM
pub struct Config {
    endpoint_url: Url,
    model: Box<dyn Model>,
}

impl Config {
    /// Returns the name of the model used in this config
    pub fn model_name(&self) -> &str {
        self.model.name()
    }

    /// Returns a URL object by parsing the string
    /// # Panics
    /// This will panic if the URL parsing fails
    pub fn endpoint(&self) -> Url {
        self.endpoint_url.clone()
    }

    /// Returns the current model
    #[must_use]
    pub fn model(&self) -> &dyn Model {
        self.model.as_ref()
    }
}

impl Default for Config {
    fn default() -> Self {
        let m = Box::new(Bonsai2::default()) as Box<dyn Model>;
        let endpoint_url = &m.endpoint();
        Self {
            model: m,
            endpoint_url: endpoint_url.clone(),
        }
    }
}
