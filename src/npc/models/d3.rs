use crate::core::mv::Move;
use crate::core::position::Position;
use crate::npc::model::Model;
use crate::npc::models::template;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Default model variant for d3
pub const MODEL_DEFAULT: &str = MODEL_4B;

/// 4B model variant
pub const MODEL_4B: &str = "d3:4b";

/// 2B model variant
pub const MODEL_2B: &str = "d3:2b";

const ENDPOINT: &str = "http://localhost:11434/v1/systemone";

/// Instance of d3
/// <https://ollama.com/library/d3>
pub struct D3 {
    model: String,
    endpoint: Url,
}

impl D3 {
    /// Construct a new instance of d3 with the specified model
    pub fn new(model: String) -> Self {
        Self {
            model,
            endpoint: ENDPOINT.parse().expect("invalid endpoint"),
        }
    }
}

impl Model for D3 {
    fn name(&self) -> &str {
        &self.model
    }

    fn endpoint(&self) -> Url {
        self.endpoint.clone()
    }

    fn request_body(
        &self,
        move_options: &[Move],
        p1_pos: &Position,
        p2_pos: &Position,
        move_history: &[Move],
    ) -> String {
        let rendered_state =
            template::template(move_options, p1_pos, p2_pos, move_history);

        let mut moves: HashMap<String, String> = HashMap::new();

        for p in move_options {
            let (mv, description) = p.label();
            moves.insert(mv, description);
        }

        let query = D3Query {
            model: String::from(self.model.as_str()),
            state: rendered_state,
            questions: D3QueryQuestions {
                best_action: D3QueryBestAction {
                    query_type: D3QueryType::Choice,
                    instructions: String::from(
                        "Which action gives Player_2 the best chance of winning the game?",
                    ),
                    criteria: moves,
                },
            },
        };
        serde_json::to_string(&query).expect("unable to serialise query")
    }

    fn parse_response(&self, r: &str) -> Move {
        let response: D3Result =
            serde_json::from_str(r).expect("unable to deserialize response");

        println!("[*] Model response: {:?}", response.answers.best_action);

        Move::from(response.answers.best_action.choice)
    }
}

#[derive(Serialize)]
struct D3Query {
    model: String,
    state: String,
    questions: D3QueryQuestions,
}

#[derive(Serialize)]
struct D3QueryQuestions {
    best_action: D3QueryBestAction,
}

#[derive(Serialize)]
struct D3QueryBestAction {
    #[serde(rename = "type")]
    query_type: D3QueryType,
    instructions: String,
    criteria: HashMap<String, String>,
}

/// Decision model format as described in
/// <https://docs.langchain.com/oss/python/langchain/decision-models>
#[derive(Serialize, Deserialize, Debug)]
enum D3QueryType {
    /// Selects one label from a fixed, unordered set.
    /// The answer includes the selected label, a probability for each option,
    /// and a confidence value. Use it for routing or intent classification.
    #[serde(rename = "choice")]
    Choice,

    /// Binary judgment. Returns the probability that the answer is yes.
    /// A value near 0.5 means uncertainty, not a middle severity.
    #[serde(rename = "noul")]
    Noul,

    /// Rates state along ordered levels. The returned score is a
    /// probability-weighted average of level indices and can fall between levels.
    #[serde(rename = "score")]
    Score,

    /// Locates what the instructions describe in an image in the state.
    /// The answer gives box edges as fractions of image height and width.
    #[serde(rename = "box")]
    Box,
}

#[derive(Deserialize, Debug)]
struct D3Result {
    #[expect(dead_code)]
    model: String,

    answers: D3ResultAnswers,
}

#[derive(Deserialize, Debug)]
struct D3ResultAnswers {
    best_action: D3BestAction,
}

#[derive(Deserialize, Debug)]
struct D3BestAction {
    #[expect(dead_code)]
    #[serde(rename = "type")]
    query_type: D3QueryType,

    /// This holds the generated model response
    choice: String,

    #[expect(dead_code)]
    probabilities: HashMap<String, f32>,
}
