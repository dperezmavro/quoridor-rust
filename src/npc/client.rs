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
    /// This will panic if there is a failure
    /// when performing the request
    pub async fn ask_model(
        &self,
        move_options: Vec<Move>,
        p1_pos: Position,
        p2_pos: Position,
        move_history: Vec<Move>,
    ) -> JoinHandle<Move> {
        self.runtime.spawn(async move {
            let body = self.config.model().request_body(
                move_options,
                p1_pos,
                p2_pos,
                move_history,
            );
            println!("[*] Calling decision model with {}", body);
            let req = self
                .reqwest_cl
                .post(self.config.endpoint())
                .body(body)
                .header("Content-Type", "application/json")
                .build()
                .expect("Failed to build request");

            let response = self
                .reqwest_cl
                .execute(req)
                .await
                .expect("Failed to execute req");

            if !response.status().is_success() {
                panic!("Failed to request {}", response.status());
            }

            crate::core::mv::Move::PlayerAdvance(Position{x:1, y:1})

            // self.config.model().parse_response(
            //     response.text().await.expect("unable to parse response").as_str(),
            // )
        })
    }

    /// Convenience function to get formatted URL
    pub fn url(&self) -> Url {
        self.config.endpoint()
    }
}

impl Default for Client {
    fn default() -> Self {
        Self {
            config: Config::default(),
            reqwest_cl: reqwest::Client::new(),
            runtime: Builder::new_current_thread()
                .worker_threads(1)
                .enable_all()
                .build()
                .expect("Failed to build tokio runtime"),
        }
    }
}
