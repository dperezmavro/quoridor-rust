//! Quoridor game for 2 players. Can optionally enable an AI opponent.


mod cli;
mod core;
mod game_launcher;
pub mod npc;
mod save_file;
mod ui;

use crate::game_launcher::GameLauncher;
use crate::save_file::SaveFileManager;
use crate::ui::ui_handler::UIHandler;
use crate::ui::utils::Ui;
use crate::ui::utils::window_conf;

#[macroquad::main(window_conf)]
async fn main() {
    let q_cli = cli::parse();
    let ui: Ui = Ui::new().await;
    let sfm = SaveFileManager::new();
    let mut game_launcher: GameLauncher<Ui>;

    if let Some(file) = q_cli.load_file {
        game_launcher = GameLauncher::new_from_file(ui, sfm, file);
    } else {
        game_launcher = GameLauncher::new(ui, sfm);
    }

    if q_cli.play_against_computer {
        game_launcher.enable_npc()
    }

    game_launcher.setup();

    loop {
        game_launcher.run().await;
    }
}
