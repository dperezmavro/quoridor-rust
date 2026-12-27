//! # models
//!
//! `models` contains various model-specific clients

/// Client for bonsai2
/// <https://ollama.com/library/bonsai2
pub mod bonsai2;

/// Client for d3
/// <https://ollama.com/library/d3>
pub mod d3;
mod template;

/// Default model to use if unspecified
pub const DEFAULT_MODEL: &str = d3::MODEL_DEFAULT;
