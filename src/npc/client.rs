use crate::core::mv::Move;
use crate::core::position::Position;
use crate::npc::config::Config;
use reqwest::Url;
use reqwest::blocking;

/// Used for managing the communication with the LLM
pub struct Client {
    config: Config,
    reqwest_cl: blocking::Client,
}

impl Client {
    /// Asks the model for the next move
    /// # Panics
    /// This will panic if there is a failure
    /// when performing the request
    pub async fn ask_model(
        &self,
        move_options: &[Position],
        p1_pos: Position,
        p2_pos: Position,
        move_history: &[Move],
    ) -> Move {
        let body = self.config.model().request_body(
            move_options,
            &p1_pos,
            &p2_pos,
            move_history,
        );
        println!("[*] Calling decision model with {}", body);
        let req = self
            .reqwest_cl
            .post(self.config.endpoint())
            .body(body)
            .build()
            .expect("Failed to build request");

        let res = self
            .reqwest_cl
            .execute(req)
            .expect("Failed to execute request");

        if !res.status().is_success() {
            panic!("Failed to request {}", res.status());
        }

        self.config.model().parse_response(
            res.text().expect("unable to read response").as_str(),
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
            reqwest_cl: blocking::Client::new(),
        }
    }
}
