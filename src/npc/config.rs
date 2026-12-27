use crate::npc::model::Model;
use crate::npc::models::{bonsai2, d3};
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

    /// Create a new instance with the specified model
    pub fn new(model: &str) -> Self {
        let m: Box<dyn Model> = match model {
            d3::MODEL_4B => {
                Box::new(d3::D3::new(model.to_string())) as Box<dyn Model>
            }
            bonsai2::MODEL_9B | bonsai2::MODEL_27B => {
                Box::new(bonsai2::Bonsai2::new(model.to_string()))
                    as Box<dyn Model>
            }
            _ => Box::new(d3::D3::new(d3::MODEL_DEFAULT.to_string()))
                as Box<dyn Model>,
        };

        let endpoint_url = &m.endpoint();
        Self {
            model: m,
            endpoint_url: endpoint_url.clone(),
        }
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
