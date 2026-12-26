use crate::core::game::Move;
use crate::core::position::Position;

/// Trait to represent a model
pub trait Model {
    /// Returns the name of a model
    fn model(&self) -> &str;

    /// Returns a formatted JSON body for the particular model
    fn request_body(&self, move_options: Vec<Position>) -> String;

    /// Parses the response to a required
    fn parse_response(&self, response: &str) -> Move;
}
