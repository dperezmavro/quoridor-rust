/// Trait to represent a model
pub trait Model {
    /// Returns the name of a model
    fn model(&self) -> &str;

    /// Returns a formatted JSON body for the particular model
    fn request_body(&self, state: &str) -> String;
}
