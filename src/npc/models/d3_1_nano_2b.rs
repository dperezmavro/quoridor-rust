use crate::npc::model::Model;

pub struct D3_1Nano2b {
    model: String,
}

impl D3_1Nano2b {
    pub fn new() -> Self {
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

struct D3_1Nano2DQuery {
    model: String,
    state: String,
    // type:

}