//! # ui
//!
//! `ui` is a module with collections of utilities that abstract
//! macroquad, used for convenience.

/// Trait used for facilitating testing of the game loop
pub mod ui_handler;

mod text_panel;
/// Module that has all the UI interaction and drawing code
pub mod utils;

#[allow(clippy::module_inception)]
pub mod ui;
