//! # npc
//!
//! `npc` contains logic and helper functions to
//! connect to LLMs.

/// The main config object
pub mod config;

/// The client used to connect to the LLMs
pub mod client;

/// Exports the common trait
pub mod model;

/// Different model client implementations
pub mod models;
