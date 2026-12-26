use crate::core::game::Move;
use crate::core::position::Position;
use crate::npc::model::Model;
use crate::npc::models::template::STATE_TEXT_TEMPLATE;
use serde::{Deserialize, Serialize};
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

    fn request_body(&self, move_options: Vec<Position>) -> String {
        // TODO (dio): replace these
        let mut moves: HashMap<String, String> = HashMap::new();
        moves.insert(String::from("move_5_3"), String::from("Move to (5,3)."));
        moves.insert(String::from("move_4_2"), String::from("Move to (4,2)."));
        moves.insert(String::from("move_6_2"), String::from("Move to (6,2)."));
        moves.insert(String::from("move_5_1"), String::from("Move to (5,1)."));
        moves.insert(String::from("wall_H_3_4"), String::from("Wall H(3,4): blocks stepping horizontally from (3,4) up to (3,5)."));
        moves.insert(String::from("wall_H_2_4"), String::from("Wall H(2,4): blocks stepping horizontally from (2,4) up to (2,5)."));
        moves.insert(String::from("wall_H_3_3"), String::from("Wall V(3,3): blocks stepping vertically from (3,3) up to (3,4)."));
        moves.insert(String::from("wall_H_2_3"), String::from("Wall H(2,3): blocks stepping horizontally from (2,3) up to (2,4)."));

        let query = D3_1Nano2BQuery {
            model: String::from(self.model.as_str()),
            state: String::from(STATE_TEXT_TEMPLATE),
            questions: D3_1Nano2BQueryQuestions {
                best_action: D3_1Nano2BQueryBestAction {
                    query_type: D3_1Nano2BQueryType::Choice,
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
        let response: D3_1Nano2BResult =
            serde_json::from_str(r).expect("unable to deserialize response");

        println!("got response: {:?}", response);
        Move::PlayerAdvance(Position { x: 0, y: 0 })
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

/// Decision model format as described in
/// <https://docs.langchain.com/oss/python/langchain/decision-models>
#[derive(Serialize, Deserialize, Debug)]
pub enum D3_1Nano2BQueryType {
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
struct D3_1Nano2BResult {
    pub model: String,
    pub answers: D3_1Nano2BResultAnswers,
}

#[derive(Deserialize, Debug)]
struct D3_1Nano2BResultAnswers {
    pub best_action: D3_1Nano2BBestAction,
}

#[derive(Deserialize, Debug)]
struct D3_1Nano2BBestAction {
    #[serde(rename = "type")]
    pub query_type: D3_1Nano2BQueryType,

    pub choice: String,

    pub probabilities: HashMap<String, f32>,
}
