use crate::core::mv::Move;
use crate::core::position::Position;
use crate::npc::model::Model;
use crate::npc::models::template;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Model variant for Bonsai2
pub const MODEL_DEFAULT: &str = MODEL_9B;

/// 9B model variant
pub const MODEL_9B: &str = "bonsai-2:9b";

/// 27B model variant
pub const MODEL_27B: &str = "bonsai-2:27b";

const ENDPOINT: &str = "http://localhost:11434/api/chat";

/// Instance of bonsai2
/// <https://ollama.com/library/bonsai-2>
pub struct Bonsai2 {
    model: String,
    endpoint_url: Url,
}

impl Bonsai2 {
    /// Customise model
    pub fn new(model: String) -> Self {
        Self {
            model,
            endpoint_url: Url::parse(ENDPOINT).expect("URL parse error"),
        }
    }
}

impl Model for Bonsai2 {
    fn name(&self) -> &str {
        &self.model
    }

    fn endpoint(&self) -> Url {
        self.endpoint_url.clone()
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

        let mut labels: Vec<String> = Vec::with_capacity(move_options.len());
        let mut options_text = String::new();
        for p in move_options {
            let (mv, description) = p.label();
            options_text.push_str(&format!("- {mv}: {description}\n"));
            labels.push(mv);
        }

        let query = Bonsai2Query {
            model: self.model.clone(),
            messages: vec![
                Bonsai2Message {
                    role: Bonsai2Role::System,
                    content: rendered_state,
                },
                Bonsai2Message {
                    role: Bonsai2Role::User,
                    content: format!(
                        "Available actions:\n
                        {options_text}\n
                         Which action gives Player_2 the best chance of winning the game? \
                         Reply with the action label in `best_action`."
                    ),
                },
            ],
            format: best_action_schema(&labels),
            stream: false,
            think: false,
            options: Bonsai2Options::default(),
        };

        serde_json::to_string(&query).expect("unable to serialise query")
    }

    fn parse_response(&self, r: &str) -> Move {
        let response: Bonsai2Response =
            serde_json::from_str(r).expect("unable to deserialize response");

        // With `format` set, `message.content` is itself a JSON document.
        let answer: Bonsai2Answer =
            serde_json::from_str(&response.message.content)
                .expect("model content is not valid JSON for the schema");
        Move::from(answer.best_action)
    }
}

/// JSON schema for the structured answer: one field whose value must be
/// one of the legal move labels.
fn best_action_schema(labels: &[String]) -> Value {
    json!({
        "type": "object",
        "properties": {
            "best_action": {
                "type": "string",
                "enum": labels,
            }
        },
        "required": ["best_action"],
    })
}

#[derive(Serialize)]
struct Bonsai2Query {
    /// Model name
    model: String,

    /// Conversation messages
    messages: Vec<Bonsai2Message>,

    /// JSON schema the reply must match (structured outputs).
    format: Value,

    /// Stream toggle
    stream: bool,

    /// Thinking toggle
    think: bool,

    /// Options controlling model behaviour
    options: Bonsai2Options,
}

#[derive(Serialize, Deserialize, Debug)]
struct Bonsai2Message {
    role: Bonsai2Role,
    content: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
enum Bonsai2Role {
    System,
    User,
    Assistant,
}

/// Sampling options. The model's own defaults are temperature 1,
/// top_k 20, top_p 0.95
#[derive(Serialize)]
struct Bonsai2Options {
    temperature: f32,
    top_k: u32,
    top_p: f32,
}

impl Default for Bonsai2Options {
    fn default() -> Self {
        Self {
            temperature: 0.2,
            top_k: 20,
            top_p: 0.95,
        }
    }
}

/// Body of a non-streamed `/api/chat` response (fields not needed are ignored).
#[derive(Deserialize, Debug)]
struct Bonsai2Response {
    #[expect(dead_code)]
    model: String,
    message: Bonsai2Message,
}

/// The JSON object the model writes into `message.content`.
#[derive(Deserialize, Debug)]
struct Bonsai2Answer {
    best_action: String,
}
