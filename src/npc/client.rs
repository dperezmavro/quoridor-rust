use crate::core::mv::Move;
use crate::core::position::Position;
use crate::npc::config::Config;
use reqwest::Url;
use tokio::runtime::Builder;
use tokio::task::JoinHandle;

/// Used for managing the communication with the LLM
pub struct Client {
    config: Config,
    reqwest_cl: reqwest::Client,
    runtime: tokio::runtime::Runtime,
}

impl Client {
    /// Asks the model for the next move
    /// # Panics
    /// The request task panics if the request fails; awaiting the handle
    /// then returns an error.
    pub fn ask_model(
        &self,
        move_options: &[Move],
        p1_pos: Position,
        p2_pos: Position,
        move_history: &[Move],
    ) -> JoinHandle<String> {
        // Everything the task needs is prepared here, as owned values,
        // so the task borrows nothing from `self` or the caller.
        let body = self.config.model().request_body(
            move_options,
            &p1_pos,
            &p2_pos,
            move_history,
        );
        let url = self.config.endpoint();
        let http = self.reqwest_cl.clone();
        let model_name = String::from(self.config.model_name());
        self.runtime.spawn(async move {
            println!("[*] Calling model {}", model_name);
            let response = http
                .post(url)
                .header("Content-Type", "application/json")
                .body(body.clone())
                .send()
                .await
                .expect("failed to execute request");

            if !response.status().is_success() {
                panic!(
                    "request failed with {} for message: {}",
                    response.status(),
                    body
                );
            }

            response.text().await.expect("unable to read response")
        })
    }

    /// Create a new instance with the specified model
    pub fn new(model: &str) -> Self {
        Self {
            config: Config::new(model),
            reqwest_cl: reqwest::Client::new(),
            runtime: Builder::new_multi_thread()
                .worker_threads(1)
                .enable_all()
                .build()
                .expect("Failed to build tokio runtime"),
        }
    }

    /// Turns the model's raw response into a move.
    #[must_use]
    pub fn parse_move(&self, response: &str) -> Move {
        self.config.model().parse_response(response)
    }

    /// Convenience function to get formatted URL
    pub fn url(&self) -> Url {
        self.config.endpoint()
    }

    /// Return the model name
    pub fn name(&self) -> &str {
        self.config.model().name()
    }
}
