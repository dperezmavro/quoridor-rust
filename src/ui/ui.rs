use crate::core::player::Player;
use crate::core::player_id::PlayerId;
use crate::ui::text_panel::{TextHeading, TextPanel};
use crate::ui::ui_handler::UIHandler;
use crate::ui::utils;
use crate::ui::utils::{
    GAME_GRID_BOX_START, GAME_GRID_LEN, GAME_STATS_BOX_START,
    GAME_STATS_BOX_WIDTH, GRID_LINES_ARR, LIGHT_BLUE, LIGHT_YELLOW,
    NUM_GRID_LINES_PER_DIM, PADDING, PLAYER_FINAL_SIZE, PLAYER_RADIUS,
    TILE_SIZE, WALL_WIDTH,
};
use macroquad::color::{BLUE, Color, GRAY, LIGHTGRAY, WHITE, YELLOW};
use macroquad::input::{MouseButton, is_mouse_button_pressed, mouse_position};
use macroquad::math;
use macroquad::math::{Rect, bool, f32, u16};
use macroquad::prelude::{
    Font, TextParams, clear_background, draw_circle, draw_rectangle,
    draw_text_ex, get_text_center, load_ttf_font, next_frame,
};
use std::cell::LazyCell;

/// convenience const
const TILE_PLUS_WALL: f32 = WALL_WIDTH + TILE_SIZE;

/// Implements the UIHandler trait to wrap around macroquad
pub struct Ui {
    font: Font,
    grid_lines: LazyCell<[Rect; 2 * NUM_GRID_LINES_PER_DIM as usize]>,
}

impl UIHandler for Ui {
    async fn new() -> Self {
        let font = load_ttf_font("./assets/digital-7.ttf")
            .await
            .expect("unable to load font");
        Ui {
            font,
            grid_lines: GRID_LINES_ARR,
        }
    }

    fn draw_game_base(
        &self,
        remaining_walls: (usize, usize),
        scores: (usize, usize),
        ai_thinking: String,
    ) {
        clear_background(GRAY);

        // draws borders, grid, padding and
        draw_game_grid_base(&self.grid_lines);

        draw_game_stats(
            self,
            Some(&self.font),
            remaining_walls,
            scores,
            ai_thinking,
        );
    }

    /// Updates the text to indicate if the NPC is thinking
    fn update_npc_state(&mut self, thinking: bool) {
        // TODO (dio): fix this
        if thinking {
        } else {
        }
    }

    fn mouse_position(&self) -> (f32, f32) {
        mouse_position()
    }

    fn is_mouse_button_pressed(&self) -> bool {
        is_mouse_button_pressed(MouseButton::Left)
    }

    async fn next_frame(&self) {
        next_frame().await
    }

    /// Draws a circle representing a player on the grid
    fn draw_player(&self, p: &Player, highlight_tile: bool) {
        let x = p.position.x;
        let y = p.position.y;
        let color = match p.id {
            PlayerId::One => {
                if highlight_tile {
                    LIGHT_YELLOW
                } else {
                    YELLOW
                }
            }
            PlayerId::Two => {
                if highlight_tile {
                    LIGHT_BLUE
                } else {
                    BLUE
                }
            }
        };

        if highlight_tile {
            draw_rectangle(
                PADDING + (p.position.x as f32 * TILE_PLUS_WALL),
                PADDING + (p.position.y as f32 * TILE_PLUS_WALL),
                TILE_SIZE,
                TILE_SIZE,
                WHITE,
            )
        }

        self.draw_circle(
            GAME_GRID_BOX_START + ((x as f32) * TILE_PLUS_WALL) + PLAYER_RADIUS,
            GAME_GRID_BOX_START + ((y as f32) * TILE_PLUS_WALL) + PLAYER_RADIUS,
            PLAYER_FINAL_SIZE,
            color,
        );
    }

    fn draw_rectangle(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        draw_rectangle(x, y, w, h, color);
    }

    fn draw_circle(&self, x: f32, y: f32, r: f32, color: Color) {
        draw_circle(x, y, r, color);
    }

    fn draw_text_ex(
        &self,
        text: impl AsRef<str>,
        x: f32,
        y: f32,
        params: TextParams,
    ) {
        draw_text_ex(text, x, y, params);
    }

    fn get_text_center(
        &self,
        text: impl AsRef<str>,
        font: Option<&Font>,
        font_size: u16,
        font_scale: f32,
        rotation: f32,
    ) -> math::Vec2 {
        get_text_center(text, font, font_size, font_scale, rotation)
    }
}

/// Used for drawing player information
fn draw_game_stats<T>(
    uih: &T,
    font: Option<&Font>,
    wall_counts: (usize, usize),
    score: (usize, usize),
    ai_thinking: String,
) where
    T: UIHandler,
{
    draw_rectangle(
        GAME_STATS_BOX_START,
        PADDING,
        GAME_STATS_BOX_WIDTH,
        GAME_GRID_LEN,
        WHITE,
    );

    // let next_line_offset =
    let mut tp = TextPanel::new(PADDING);

    tp.draw_text(uih, font, TextHeading::H1, &vec!["game", "stats"]);

    tp.draw_text(
        uih,
        font,
        TextHeading::H3,
        &vec![
            "player 1",
            format!("walls: {}", wall_counts.0).as_str(),
            "player 2",
            format!("walls: {}", wall_counts.1).as_str(),
        ],
    );

    tp.draw_text(
        uih,
        font,
        TextHeading::H2,
        &vec!["Score", format!("{} - {}", score.0, score.1).as_str()],
    );

    if !ai_thinking.is_empty() {
        tp.draw_text(uih, font, TextHeading::H3, &vec![ai_thinking.as_str()]);
    }
}

/// Draws the base elements - backdrop, bounds and grid
pub fn draw_game_grid_base(
    lines: &LazyCell<[Rect; 2 * NUM_GRID_LINES_PER_DIM as usize]>,
) {
    draw_bounds();
    draw_backdrop();
    draw_grid_precomputed(lines);
}

/// Draws the grid
fn draw_grid_precomputed(
    lines: &LazyCell<[Rect; 2 * NUM_GRID_LINES_PER_DIM as usize]>,
) {
    for v in lines.iter() {
        draw_rectangle(v.x, v.y, v.w, v.h, WHITE);
    }
}

/// Draws the backdrop
fn draw_backdrop() {
    draw_rectangle(
        GAME_GRID_BOX_START,
        GAME_GRID_BOX_START,
        GAME_GRID_LEN,
        GAME_GRID_LEN,
        utils::LIGHT_RED,
    );
}

/// Draws the borders around the game grid
fn draw_bounds() {
    draw_rectangle(
        GAME_GRID_BOX_START - utils::BORDER_WIDTH,
        GAME_GRID_BOX_START - utils::BORDER_WIDTH,
        GAME_GRID_LEN + utils::BORDER_WIDTH + utils::BORDER_WIDTH,
        GAME_GRID_LEN + utils::BORDER_WIDTH + utils::BORDER_WIDTH,
        LIGHTGRAY,
    );
}
