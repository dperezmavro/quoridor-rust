//! Wrapper around the main UI loop, handles UI clients and NPC.

use crate::core::game::GameState;
use crate::core::game_rounds_state::GameRoundsState;
use crate::core::grid::NUM_TILES;
use crate::core::mv::Move;
use crate::core::orientation::Orientation;
use crate::core::placement::Placement;
use crate::core::player::NUM_WALLS;
use crate::core::player_id::PlayerId;
use crate::core::wall::Wall;
use crate::npc::client::Client;
use crate::save_file::SaveFileManager;
use crate::ui::ui_handler::UIHandler;
use crate::ui::utils::{
    MouseState, draw_move_preview, draw_placed_wall, draw_wall,
    get_mouse_pointer_state, highlight_player_options, player_colour,
};
pub struct GameLauncher<T>
where
    T: UIHandler,
{
    load_file: Option<String>,
    ui_handler: T,
    save_file_manager: SaveFileManager,
    game_rounds_state: GameRoundsState,
    npc_client: Option<Client>,
}

impl<T> GameLauncher<T>
where
    T: UIHandler,
{
    pub fn new(ui_handler: T, sfm: SaveFileManager) -> GameLauncher<T> {
        GameLauncher {
            load_file: None,
            ui_handler,
            save_file_manager: sfm,
            game_rounds_state: GameRoundsState::new(),
            npc_client: None,
        }
    }

    pub fn enable_npc(&mut self) {
        self.npc_client = Some(Client::default());
    }

    /// Function to set-up running the game loop
    pub fn load_game_from_file(&mut self, file: String) {
        self.load_file = Some(file);
        if let Some(load_file) = self.load_file.take() {
            let safe_file = self.save_file_manager.load_file(load_file);
            self.game_rounds_state = safe_file.to_game_round_state();
        }
    }

    fn draw_game_board(
        &self,
        turn: PlayerId,
        walls: &Vec<Wall>,
        ai_thinking: String,
    ) {
        self.ui_handler.draw_game_base(
            self.game_rounds_state.game.player_wall_counts(),
            self.game_rounds_state.scores(),
            ai_thinking,
        );

        // draw players
        self.ui_handler.draw_player(
            &self.game_rounds_state.game.p1,
            turn == PlayerId::One,
        );
        self.ui_handler.draw_player(
            &self.game_rounds_state.game.p2,
            turn != PlayerId::One,
        );

        // draw walls that have already been placed
        for b in walls {
            draw_placed_wall(&self.ui_handler, *b);
        }
    }

    /// Entry point for game starting
    pub async fn run(&mut self) {
        println!("[*] Game start!");
        let winner_id = self.game_loop().await;
        self.game_rounds_state.record_win(winner_id);
        self.game_rounds_state.new_game();
    }

    /// Runs the game loop for a single game
    pub async fn game_loop(&mut self) -> PlayerId {
        let mut walls: Vec<Wall> = Vec::with_capacity(2 * NUM_WALLS);
        let mut history: Vec<Move> = Vec::with_capacity(50);
        loop {
            let turn = self.game_rounds_state.game.get_player_turn();

            self.draw_game_board(turn, &walls, "".to_string());

            if let Some(client) = &self.npc_client
                && turn == PlayerId::Two
            {
                let mut player_2_options: Vec<Move> = self
                    .game_rounds_state
                    .game
                    .get_player_options()
                    .iter()
                    .map(|p| Move::PlayerAdvance(*p))
                    .collect();

                // check if player 2 has walls remaining
                if self.game_rounds_state.game.player_wall_counts().1 > 0 {
                    for orientation in
                        [Orientation::Horizontal, Orientation::Vertical]
                    {
                        let p1_x = self.game_rounds_state.game.p1.position.x;
                        let start =
                            std::cmp::max(p1_x as i32 - 2i32, 0i32) as u8;
                        let end =
                            std::cmp::min(p1_x as i32 + 2i32, NUM_TILES as i32)
                                as u8;
                        for lane in start..end {
                            if lane >= (NUM_TILES - 1) {
                                continue; // out of bounds
                            }
                            for tile in start..end {
                                if tile >= NUM_TILES {
                                    continue; //out of bounds
                                }
                                let w = Wall {
                                    orientation,
                                    placement: Placement { lane, tile },
                                };
                                if self.game_rounds_state.game.can_add_wall(&w)
                                {
                                    player_2_options.push(Move::PlaceWall(w))
                                }
                            }
                        }
                    }
                }

                let move_handle = client.ask_model(
                    &player_2_options,
                    self.game_rounds_state.game.p1.position,
                    self.game_rounds_state.game.p2.position,
                    &history,
                );

                // This is to stop the UI glitching
                let mut counter = 0;
                while !move_handle.is_finished() {
                    let mut status_str: String = String::from("D3 thinking");

                    if counter % 11 == 0 {
                        status_str += ".";
                        counter %= 3;
                    }
                    counter += 1;

                    self.draw_game_board(PlayerId::Two, &walls, status_str);
                    self.ui_handler.next_frame().await;
                }

                let response = move_handle.await.expect("Failed to get move");
                let m: Move = client.parse_move(&response);

                if !self.game_rounds_state.game.process_move(&m) {
                    panic!("unable to process move {:?}", m);
                }

                if let Move::PlaceWall(w) = m {
                    walls.push(w);
                }
                history.push(m);
            } else {
                let res =
                    get_mouse_pointer_state(self.ui_handler.mouse_position());
                match &res {
                    // hovering above a wall position
                    MouseState::WallPosition(w) => {
                        // hovering above a wall position
                        if self.game_rounds_state.game.can_add_wall(w) {
                            self.draw_wall_placement_preview(*w, turn);
                        }

                        if self.ui_handler.is_mouse_button_pressed()
                            && self.game_rounds_state.game.can_add_wall(w)
                        {
                            let m = &Move::PlaceWall(*w);
                            history.push(Move::PlaceWall(*w));
                            if self.game_rounds_state.game.process_move(m) {
                                walls.push(*w);
                            }
                        }
                    }
                    MouseState::RowCol(pos) => {
                        let player_options =
                            self.game_rounds_state.game.get_player_options();
                        highlight_player_options(
                            &self.ui_handler,
                            turn,
                            &player_options,
                        );

                        if player_options.contains(pos)
                            && !self
                                .game_rounds_state
                                .game
                                .is_position_occupied_by_player(pos)
                        {
                            draw_move_preview(&self.ui_handler, pos);
                        }

                        if self.ui_handler.is_mouse_button_pressed() {
                            self.game_rounds_state
                                .game
                                .process_move(&Move::PlayerAdvance(*pos));
                            history.push(Move::PlayerAdvance(*pos));
                        }
                    }
                    // anything else isn't drawable
                    _ => {}
                }
            }

            self.ui_handler.next_frame().await;
            if let GameState::GameFinished(player_turn) =
                self.game_rounds_state.game.state
            {
                return player_turn;
            }
        }
    }
    /// Draws a preview of where a wall could go
    pub fn draw_wall_placement_preview(&self, wall: Wall, player_id: PlayerId) {
        draw_wall(&self.ui_handler, wall, player_colour(player_id));
    }
}

impl<T> Drop for GameLauncher<T>
where
    T: UIHandler,
{
    fn drop(&mut self) {
        println!(
            "Game launcher dropped, saving file: {}",
            self.save_file_manager.save_file(&self.game_rounds_state)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::player::Player;
    use crate::core::player_id::PlayerId;
    use macroquad::prelude::{TextParams, Vec2};
    use macroquad::{color::Color, text};
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::io::Write;
    use std::option::Option;
    use vfs::MemoryFS;

    struct MockUiHandler {
        click_coordinates: RefCell<VecDeque<(f32, f32)>>,
    }

    impl UIHandler for MockUiHandler {
        async fn new() -> Self {
            Self {
                click_coordinates: RefCell::new(VecDeque::with_capacity(10)),
            }
        }

        fn draw_game_base(
            &self,
            _remaining_walls: (usize, usize),
            _scores: (usize, usize),
            _ai_thinking: String,
        ) {
        }

        fn update_npc_state(&mut self, _thinking: bool) {}

        fn mouse_position(&self) -> (f32, f32) {
            println!("popping location");
            let r = self
                .click_coordinates
                .borrow_mut()
                .pop_front()
                .expect("error getting next mouse_position");
            println!("returning {:?}", r);

            r
        }

        fn is_mouse_button_pressed(&self) -> bool {
            true
        }

        async fn next_frame(&self) {}

        fn draw_player(&self, _p: &Player, _highlight: bool) {}

        fn draw_rectangle(
            &self,
            _x: f32,
            _y: f32,
            _w: f32,
            _h: f32,
            _color: Color,
        ) {
        }

        fn draw_circle(&self, _x: f32, _y: f32, _r: f32, _color: Color) {}

        fn draw_text_ex(
            &self,
            _text: impl AsRef<str>,
            _x: f32,
            _y: f32,
            _params: TextParams,
        ) {
        }

        fn get_text_center(
            &self,
            _text: impl AsRef<str>,
            _font: Option<&text::Font>,
            _font_size: u16,
            _font_scale: f32,
            _rotation: f32,
        ) -> Vec2 {
            Vec2 { x: 0.0, y: 0.0 }
        }
    }

    const TILE_COORD_0: f32 = 75.0;
    const TILE_COORD_1: f32 = 150.0;
    const TILE_COORD_2: f32 = 230.0;
    const TILE_COORD_3: f32 = 320.0;
    const TILE_COORD_4: f32 = 375.0;
    const TILE_COORD_5: f32 = 460.0;
    const TILE_COORD_6: f32 = 520.0;
    const TILE_COORD_7: f32 = 600.0;

    const WALL_LANE_0_COORD: f32 = 120.0;
    const WALL_LANE_1_COORD: f32 = 190.0;

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_game_setup() {
        let mut mui = MockUiHandler::new().await;
        let click_coordinates = RefCell::new(VecDeque::from([
            (TILE_COORD_4, TILE_COORD_1), // p1 - y = 1
            (TILE_COORD_4, TILE_COORD_7), // p2 - y = 7
            (TILE_COORD_4, TILE_COORD_2), // p1 - y = 2
            (TILE_COORD_4, TILE_COORD_6), // p2 - y = 6
            (TILE_COORD_4, TILE_COORD_3), // p1 - y = 3
            (TILE_COORD_4, TILE_COORD_5), // p2 - y = 5
            (TILE_COORD_4, TILE_COORD_4), // p1 - y = 4
            (TILE_COORD_4, TILE_COORD_3), // p2 - y = 3
            (TILE_COORD_4, TILE_COORD_5), // p1 - y = 5
            (TILE_COORD_4, TILE_COORD_2), // p2 - y = 2
            (TILE_COORD_4, TILE_COORD_6), // p1 - y = 6
            (TILE_COORD_4, TILE_COORD_1), // p2 - y = 1
            (TILE_COORD_4, TILE_COORD_7), // p1 - y = 7
            (TILE_COORD_4, TILE_COORD_0), // p2 - y = 0
        ]));
        mui.click_coordinates = click_coordinates;

        let sfm = SaveFileManager::new();
        let mut gl = GameLauncher::new(mui, sfm);
        // gl.load_game_from_file();
        gl.run().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_game_setup_from_save_file() {
        let mut mui = MockUiHandler::new().await;
        let click_coordinates = RefCell::new(VecDeque::from([
            (TILE_COORD_3, TILE_COORD_0), // p2 - y = 0
        ]));
        mui.click_coordinates = click_coordinates;

        let save_file = "/save.json";

        let sfm = SaveFileManager {
            fs: MemoryFS::new().into(),
        };

        let state = String::from(
            r#"{"p1_score":0,"p2_score":0,"total_rounds":0,"current_player_id":1,"players":[{"id":0,"name":"p1","position":{"x":4,"y":1},"remaining_walls":10},{"id":1,"name":"p2","position":{"x":3,"y":1},"remaining_walls":10}],"walls":[]}"#,
        );

        sfm.fs
            .join(save_file)
            .expect("unable to oin paths")
            .create_file()
            .expect("unable to create file")
            .write_all(state.as_bytes())
            .expect("unable to write");

        let mut gl = GameLauncher::new(mui, sfm);
        gl.load_game_from_file(String::from(save_file));
        assert_eq!(4, gl.game_rounds_state.game.p1.position.x);
        assert_eq!(1, gl.game_rounds_state.game.p1.position.y);

        assert_eq!(3, gl.game_rounds_state.game.p2.position.x);
        assert_eq!(1, gl.game_rounds_state.game.p2.position.y);

        assert_eq!(PlayerId::Two, gl.game_rounds_state.game.get_player_turn());

        gl.run().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_straight_move_no_walls() {
        let grs = GameRoundsState::new();

        let mut mui = MockUiHandler::new().await;
        let click_coordinates = RefCell::new(VecDeque::from([
            (TILE_COORD_4, TILE_COORD_1), // p1 - y = 1
            (TILE_COORD_4, TILE_COORD_7), // p2 - y = 7
            (TILE_COORD_4, TILE_COORD_2), // p1 - y = 2
            (TILE_COORD_4, TILE_COORD_6), // p2 - y = 6
            (TILE_COORD_4, TILE_COORD_3), // p1 - y = 3
            (TILE_COORD_4, TILE_COORD_5), // p2 - y = 5
            (TILE_COORD_4, TILE_COORD_4), // p1 - y = 4
            (TILE_COORD_4, TILE_COORD_3), // p2 - y = 3
            (TILE_COORD_4, TILE_COORD_5), // p1 - y = 5
            (TILE_COORD_4, TILE_COORD_2), // p2 - y = 2
            (TILE_COORD_4, TILE_COORD_6), // p1 - y = 6
            (TILE_COORD_4, TILE_COORD_1), // p2 - y = 1
            (TILE_COORD_4, TILE_COORD_7), // p1 - y = 7
            (TILE_COORD_4, TILE_COORD_0), // p2 - y = 0
        ]));
        mui.click_coordinates = click_coordinates;
        let mut gl = GameLauncher {
            ui_handler: mui,
            npc_client: None,
            game_rounds_state: grs,
            load_file: None,
            save_file_manager: SaveFileManager::new(),
        };
        assert_eq!(PlayerId::Two, gl.game_loop().await);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_place_walls() {
        let grs = GameRoundsState::new();

        let mut mui = MockUiHandler::new().await;
        let click_coordinates = RefCell::new(VecDeque::from([
            (WALL_LANE_0_COORD, TILE_COORD_0), // p1 place wall vertical in 0,0
            (WALL_LANE_1_COORD, TILE_COORD_2), // p1 place wall vertical in 1,2
            (TILE_COORD_4, TILE_COORD_1),      // p1 - y = 1
            (TILE_COORD_4, TILE_COORD_7),      // p2 - y = 7
            (TILE_COORD_4, TILE_COORD_2),      // p1 - y = 2
            (TILE_COORD_4, TILE_COORD_6),      // p2 - y = 6
            (TILE_COORD_4, TILE_COORD_3),      // p1 - y = 3
            (TILE_COORD_4, TILE_COORD_5),      // p2 - y = 5
            (TILE_COORD_4, TILE_COORD_4),      // p1 - y = 4
            (TILE_COORD_4, TILE_COORD_3),      // p2 - y = 3
            (TILE_COORD_4, TILE_COORD_5),      // p1 - y = 5
            (TILE_COORD_4, TILE_COORD_2),      // p2 - y = 2
            (TILE_COORD_4, TILE_COORD_6),      // p1 - y = 6
            (TILE_COORD_4, TILE_COORD_1),      // p2 - y = 1
            (TILE_COORD_4, TILE_COORD_7),      // p1 - y = 7
            (TILE_COORD_4, TILE_COORD_0),      // p2 - y = 0
        ]));
        mui.click_coordinates = click_coordinates;

        let mut gl = GameLauncher {
            ui_handler: mui,
            npc_client: None,
            game_rounds_state: grs,
            load_file: None,
            save_file_manager: SaveFileManager::new(),
        };
        assert_eq!(PlayerId::Two, gl.game_loop().await);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_random_click() {
        let grs = GameRoundsState::new();

        let mut mui = MockUiHandler::new().await;
        let click_coordinates = RefCell::new(VecDeque::from([
            (10.0, 10.0),                 // random click - p1
            (2.5, 120.5),                 // random click - p1
            (TILE_COORD_4, TILE_COORD_1), // p1 - y = 1
            (TILE_COORD_4, TILE_COORD_7), // p2 - y = 7
            (TILE_COORD_4, TILE_COORD_2), // p1 - y = 2
            (TILE_COORD_4, TILE_COORD_6), // p2 - y = 6
            (TILE_COORD_4, TILE_COORD_3), // p1 - y = 3
            (150.0, 850.0),               // random click p2
            (TILE_COORD_4, TILE_COORD_5), // p2 - y = 5
            (TILE_COORD_4, TILE_COORD_4), // p1 - y = 4
            (TILE_COORD_4, TILE_COORD_3), // p2 - y = 3
            (TILE_COORD_4, TILE_COORD_5), // p1 - y = 5
            (TILE_COORD_4, TILE_COORD_2), // p2 - y = 2
            (TILE_COORD_4, TILE_COORD_6), // p1 - y = 6
            (TILE_COORD_4, TILE_COORD_1), // p2 - y = 1
            (TILE_COORD_4, TILE_COORD_7), // p1 - y = 7
            (TILE_COORD_4, TILE_COORD_0), // p2 - y = 0
        ]));
        mui.click_coordinates = click_coordinates;

        let mut gl = GameLauncher {
            ui_handler: mui,
            npc_client: None,
            game_rounds_state: grs,
            load_file: None,
            save_file_manager: SaveFileManager::new(),
        };
        assert_eq!(PlayerId::Two, gl.game_loop().await);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_game_setup_straight_move_no_walls() {
        let mut mui = MockUiHandler::new().await;
        let click_coordinates = RefCell::new(VecDeque::from([
            (TILE_COORD_4, TILE_COORD_1), // p1 - y = 1
            (TILE_COORD_4, TILE_COORD_7), // p2 - y = 7
            (TILE_COORD_4, TILE_COORD_2), // p1 - y = 2
            (TILE_COORD_4, TILE_COORD_6), // p2 - y = 6
            (TILE_COORD_4, TILE_COORD_3), // p1 - y = 3
            (TILE_COORD_4, TILE_COORD_5), // p2 - y = 5
            (TILE_COORD_4, TILE_COORD_4), // p1 - y = 4
            (TILE_COORD_4, TILE_COORD_3), // p2 - y = 3
            (TILE_COORD_4, TILE_COORD_5), // p1 - y = 5
            (TILE_COORD_4, TILE_COORD_2), // p2 - y = 2
            (TILE_COORD_4, TILE_COORD_6), // p1 - y = 6
            (TILE_COORD_4, TILE_COORD_1), // p2 - y = 1
            (TILE_COORD_4, TILE_COORD_7), // p1 - y = 7
            (TILE_COORD_4, TILE_COORD_0), // p2 - y = 0
        ]));
        mui.click_coordinates = click_coordinates;

        let sfm = SaveFileManager::new();
        let mut gl = GameLauncher::new(mui, sfm);
        gl.run().await;
    }
}
