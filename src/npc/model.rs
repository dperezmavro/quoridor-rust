use crate::core::mv::Move;
use crate::core::position::Position;
use reqwest::Url;

/// Trait to represent a model
pub trait Model: Send + Sync {
    /// Returns the name of a model
    fn name(&self) -> &str;

    /// Returns a formatted JSON body for the particular model
    fn request_body(
        &self,
        move_options: &[Move],
        p1: &Position,
        p2: &Position,
        move_history: &[Move],
    ) -> String;

    /// Parses the response to a required
    fn parse_response(&self, response: &str) -> Move;

    /// Returns this model's endpoint
    fn endpoint(&self) -> Url;
}
