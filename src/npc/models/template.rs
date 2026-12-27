use crate::core::mv::Move;
use crate::core::position::Position;
use handlebars::Handlebars;
use std::collections::BTreeMap;

const STATE_TEXT_TEMPLATE : &str = "
We are playing a round of the board game Quoridor and you are Player_2, trying to win against Player_1.

The rules of Quoridor are specified as follows:
    - Quordor is a 1 v. 1 player board game.
    - The Quoridor grid is a square grid of 9x9 possible positions.
    - Player coordinates are specified as (x,y) pairs, with x = column 0-8 and y = row 0-8.
    - Quoridor is a turn-based game and players take turns performing 1 action at a time.
    - In each turn, a player might perform 1 of 2 actions:
        1) place a wall on the grid in one of the locations allowed (to hamper your opponent)
        2) move to one of the available positions around you to advance your position.
    - Walls span 2 positions, detailed bellow.
    - Players start off on an empty grid and Player_1 starts first.
    - The starting positions for each player are:
        1) Player_1 (your opponent) has a starting position of (4, 0) - at the top row.
        2) Player_2 (you) have a starting position of (4, 8) - at the bottom row.
    - The goal of each player is to reach the opposite end of the grid
        + Player_1 is aiming to reach any position in row 8 (y coordinate of 8)
        + Player_2 is aiming to reach any position in row 0 (y coordinate of 0).
    - The first player to reach their target position wins the round.
    - The aim of the game is to win as many rounds as possible.


Wall notation:
    - H(x,y) is a horizontal wall under cells (x,y) and (x+1,y); it blocks movement between rows y and y+1 in columns x and x+1.
    - V(x,y) is a vertical wall to the right of cells (x,y) and (x,y+1); it blocks movement between columns x and x+1 in rows y and y+1.

The game engine will always supply you with valid wall placement options, as well as valid moving options.

Your task is to rank all the available moves you are supplied with in order of which one is most likely to get you to win.
The best move might include either moving your player to a position towards the winning row (preferred), or blocking your opponent from advancing.


It is your turn to play.

This is a history of the game moves so far:
Game started: Player_1 starts at (4,0), Player_2 starts at (4,8).
{{move_history}}

Available choices of actions (including moves and wall placements):
{{available_moves}}

The latest positions of the players are given bellow:
Player_1: ({{player_1_x}},{{player_1_y}})
Player_2 (you): ({{player_2_x}},{{player_2_y}})
";

/// Dynamically renders a template
pub fn template(
    move_options_arr: &[Move],
    p1_pos: &Position,
    p2_pos: &Position,
    move_history_arr: &[Move],
) -> String {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_string("base_template", STATE_TEXT_TEMPLATE)
        .expect("unable to register template");

    // render player positions
    let mut data: BTreeMap<&str, String> = BTreeMap::new();
    data.insert("move_history", String::from("NOT_IMPLEMENTED"));
    data.insert("player_1_x", format!("{}", p1_pos.x));
    data.insert("player_1_y", format!("{}", p1_pos.y));
    data.insert("player_2_x", format!("{}", p2_pos.x));
    data.insert("player_2_y", format!("{}", p2_pos.y));

    // render available moves
    let mut available_moves: String = String::new();
    for mo in move_options_arr {
        let m = mo.label();
        available_moves.push_str(&format!("{}: {}\n", m.0, m.1));
    }
    data.insert("available_moves", available_moves);

    // render move history
    let mut move_history: String = String::new();
    for m in move_history_arr.iter().enumerate() {
        move_history
            .push_str(format!("Player {}: {}\n", (m.0 % 2) + 1, m.1).as_str());
    }
    data.insert("move_history", move_history);

    // result
    handlebars
        .render("base_template", &data)
        .expect("unable to render template")
}
