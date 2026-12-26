use crate::npc::model::Model;
use serde::Serialize;
use std::collections::HashMap;

/// Instance of d3.1-nano:2b
/// <https://ollama.com/library/d3.1-nano>
pub struct D3_1Nano2b {
    model: String,
}

impl Default for D3_1Nano2b {
    fn default() -> Self {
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

#[derive(Serialize)]
struct D3_1Nano2BQuery {
    model: String,
    state: String,
    questions: D3_1Nano2BQueryQuestions,
}

#[derive(Serialize)]
struct D3_1Nano2BQueryQuestions {
    best_action: D3_1Nano2BQueryBestAction,
}

#[derive(Serialize)]
struct D3_1Nano2BQueryBestAction {
    #[serde(rename = "type")]
    query_type: D3_1Nano2BQueryType,
    instructions: String,
    criteria: HashMap<String, String>,
}

#[derive(Serialize)]
enum D3_1Nano2BQueryType {
    #[serde(rename = "choice")]
    Choice,

    #[serde(rename = "noul")]
    Noul,
}
