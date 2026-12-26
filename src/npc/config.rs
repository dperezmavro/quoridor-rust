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
    pub fn model(&self) -> &dyn Model {
        self.model.as_ref()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            model: Box::new(D3_1Nano2b::new()),
            endpoint: String::from(DEFAULT_ENDPOINT),
        }
    }
}

/// Trait to represent a model
pub trait Model {
    /// Returns the name of a model
    fn model(&self) -> &str;

    /// Returns a formatted JSON body for the particular model
    fn request_body(&self, state: &str) -> String;
}

struct D3_1Nano2b {
    model: String,
}

impl D3_1Nano2b {
    fn new() -> Self {
        Self {
            model: String::from("d3.1-nano:2b"),
        }
    }
}

impl Model for D3_1Nano2b {
    fn model(&self) -> &str {
        &self.model
    }

    fn request_body(&self, state: &str) -> String {
        String::from("state")
    }
}
