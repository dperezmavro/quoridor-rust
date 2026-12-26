use crate::npc::config::Config;
use macroquad::miniquad::native::macos::run;
use reqwest::Url;
use serde_json::json;

/// Used for managing the communication with the LLM
pub struct Client {
    config: Config,
    reqwest_cl: reqwest::Client,
}

impl Client {
    /// Asks the model for the next move]
    /// # Panics
    /// This will panic if there is a failure
    /// when performing the request
    pub async fn ask_model(&self) {
        let req = self
            .reqwest_cl
            .post(self.url())
            .body(String::from(""))
            .build()
            .expect("Failed to build request");

        let res = self
            .reqwest_cl
            .execute(req)
            .await
            .expect("Failed to execute request");

        if !res.status().is_success() {
            panic!("Failed to request {}",res.status());
        }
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
