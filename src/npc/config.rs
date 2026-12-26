use macroquad::miniquad::native::apple::frameworks::Sel;

/// `Config` contains information for connecting to an LLM
pub struct Config {
    endpoint: String,
    model: Box<dyn Model>,
}

const DEFAULT_ENDPOINT: &str = "http://localhost:11434";
const DEFAULT_MODEL: &str = "d3.1-nano:2b";

impl Config {
    fn model_name(&self) -> &str {
        self.model.model()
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

trait Model {
    fn model(&self) -> &str;
}

struct D3_1Nano2b {
    model: String,
}

impl D3_1Nano2b {
    fn new() -> Self {
        Self {
            model: String::from(DEFAULT_MODEL),
        }
    }
}

impl Model for D3_1Nano2b {
    fn model(&self) -> &str {
        &self.model
    }
}
