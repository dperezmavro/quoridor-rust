mod cli;
mod core;
mod game_launcher;
mod save_file;
mod ui;

use crate::core::player_id::PlayerId;
use crate::game_launcher::GameLauncher;
use crate::save_file::SaveFileManager;
use crate::ui::ui_handler::UIHandler;
use crate::ui::utils::Ui;
use crate::ui::utils::window_conf;
use core::game_rounds_state::GameRoundsState;

use std::cell::RefCell;
use std::rc::Rc;

#[macroquad::main(window_conf)]
async fn main() {
    let q_cli = cli::parse();
    let ui: Ui = Ui::new().await;
    let sfm = SaveFileManager::new();
    let mut game_launcher = GameLauncher::new(q_cli, ui, sfm);
    game_launcher.setup();

    loop {
        game_launcher.run().await;
    }
}