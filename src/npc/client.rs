use crate::core::game::Move;
use crate::core::position::Position;
use crate::npc::config::Config;
use reqwest::Url;

/// Used for managing the communication with the LLM
pub struct Client {
    config: Config,
    reqwest_cl: reqwest::Client,
}

impl Client {
    /// Asks the model for the next move
    /// # Panics
    /// This will panic if there is a failure
    /// when performing the request
    pub async fn ask_model(&self, move_options: Vec<Position>) -> Move {
        println!("Calling decision model");
        let req = self
            .reqwest_cl
            .post(self.config.endpoint())
            .body(self.config.model().request_body(move_options))
            .build()
            .expect("Failed to build request");

        let res = self
            .reqwest_cl
            .execute(req)
            .await
            .expect("Failed to execute request");

        if !res.status().is_success() {
            panic!("Failed to request {}", res.status());
        }

        self.config.model().parse_response(
            res.text().await.expect("unable to read response").as_str(),
        )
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
        }
    }
}
