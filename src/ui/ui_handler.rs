use crate::core::player::Player;
use macroquad::prelude::TextParams;
use macroquad::{color::Color, math, text};

pub trait UIHandler {
    async fn new() -> Self;

    /// Convenience function to draw the background, game grid
    /// placed blocks and score information
    fn draw_game_base(
        &self,
        remaining_walls: (usize, usize),
        scores: (usize, usize),
        ai_thinking: String,
    );

    /// Updates the text to indicate if the NPC is thinking
    fn update_npc_state(&mut self, thinking: bool);

    /// Returns the mouse's x,y coordinates
    fn mouse_position(&self) -> (f32, f32);

    /// Checks whether the left mouse button is pressed
    fn is_mouse_button_pressed(&self) -> bool;

    /// Needed by `MacroQuad` for rendering
    async fn next_frame(&self);

    /// Draws the player on the grid
    fn draw_player(&self, p: &Player, highlight: bool);

    /// Convenience function to wrap macroquad's `draw_rectangle`
    fn draw_rectangle(&self, x: f32, y: f32, w: f32, h: f32, color: Color);

    /// Convenience function to wrap macroquad's `draw_circle`
    fn draw_circle(&self, x: f32, y: f32, r: f32, color: Color);

    fn draw_text_ex(
        &self,
        text: impl AsRef<str>,
        x: f32,
        y: f32,
        params: TextParams,
    );

    fn get_text_center(
        &self,
        text: impl AsRef<str>,
        font: Option<&text::Font>,
        font_size: u16,
        font_scale: f32,
        rotation: f32,
    ) -> math::Vec2;
}
