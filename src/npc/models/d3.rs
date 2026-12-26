use crate::core::mv::Move;
use crate::core::position::Position;
use crate::npc::model::Model;
use crate::npc::models::template;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const DEFAULT_MODEL: &str = "d3:4b";

/// Instance of d3
/// <https://ollama.com/library/d3>
pub struct D3 {
    model: String,
}

impl Default for D3 {
    fn default() -> Self {
        Self {
            model: String::from(DEFAULT_MODEL),
        }
    }
}

impl Model for D3 {
    fn model(&self) -> &str {
        &self.model
    }

    fn request_body(
        &self,
        move_options: &[Position],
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

        let query = D3_1Nano2BQuery {
            model: String::from(self.model.as_str()),
            state: rendered_state,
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

        println!("[*] Model response: {:?}", response.answers.best_action);

        Move::from(response.answers.best_action.choice)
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
enum D3_1Nano2BQueryType {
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
    #[expect(dead_code)]
    model: String,

    answers: D3_1Nano2BResultAnswers,
}

#[derive(Deserialize, Debug)]
struct D3_1Nano2BResultAnswers {
    best_action: D3_1Nano2BBestAction,
}

#[derive(Deserialize, Debug)]
struct D3_1Nano2BBestAction {
    #[expect(dead_code)]
    #[serde(rename = "type")]
    query_type: D3_1Nano2BQueryType,

    /// This holds the generated model response
    choice: String,

    #[expect(dead_code)]
    probabilities: HashMap<String, f32>,
}
