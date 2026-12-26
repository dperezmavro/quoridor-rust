use crate::core::grid::NUM_TILES;
use crate::core::orientation::Orientation;
use crate::core::placement::Placement;
use crate::core::position::Position;
use crate::core::wall::Wall;
use std::fmt::Display;

#[derive(Debug, PartialEq, Eq)]
pub enum Move {
    PlaceWall(Wall),
    PlayerAdvance(Position),
}

impl Move {
    pub fn label(&self) -> (String, String) {
        match self {
            Move::PlaceWall(w) => (
                w.to_string(),
                format!(
                    "Place a {} orientation, on tile {} and lane {}",
                    w.orientation, w.placement.tile, w.placement.lane
                ),
            ),
            Move::PlayerAdvance(p) => p.label(),
        }
    }
}

const PREFIX_WALL: &str = "wall_";
const PREFIX_MOVE: &str = "move_";

const ORIENTATION_H: &str = "H";
const ORIENTATION_V: &str = "V";

impl From<String> for Move {
    fn from(s: String) -> Self {
        if s.starts_with(PREFIX_MOVE) {
            let s = s.trim_prefix(PREFIX_MOVE);
            let (x_s, y_s) = s.split_once('_').expect("unable to split on _");

            let x = x_s.parse::<u8>().expect("unable to parse x");

            let y = y_s.parse::<u8>().expect("unable to parse y");

            if x >= NUM_TILES || y >= NUM_TILES {
                panic!("coordinates is outside range: ({},{})", x, y);
            }

            Move::PlayerAdvance(Position { x, y })
        } else if s.starts_with(PREFIX_WALL) {
            let s = s.trim_prefix(PREFIX_WALL);
            let (or_s, coords) =
                s.split_once('_').expect("unable to split on _");
            // wall_H_3_4
            let orientation = match or_s {
                ORIENTATION_H => Orientation::Horizontal,
                ORIENTATION_V => Orientation::Vertical,
                _ => {
                    panic!("invalid orientation: {}", or_s);
                }
            };

            let (x_s, y_s) =
                coords.split_once('_').expect("unable to split on _");

            let x = x_s.parse::<u8>().expect("unable to parse x");

            let y = y_s.parse::<u8>().expect("unable to parse y");

            if x >= NUM_TILES || y >= NUM_TILES {
                panic!("coordinates is outside range: ({},{})", x, y);
            }

            Move::PlaceWall(Wall {
                orientation,
                placement: Placement { tile: x, lane: y },
            })
        } else {
            panic!("invalid move: {}", s);
        }
    }
}

impl Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut res: String = String::new();
        match self {
            Move::PlaceWall(w) => res.push_str(
                format!(
                    "wall_{}_{}_{}",
                    match w.orientation {
                        Orientation::Horizontal => ORIENTATION_H,
                        Orientation::Vertical => ORIENTATION_V,
                    },
                    w.placement.tile,
                    w.placement.lane
                )
                .as_str(),
            ),
            Move::PlayerAdvance(pos) => {
                res.push_str(format!("mov_{}_{}", pos.x, pos.y).as_str())
            }
        }

        f.write_str(res.as_str())
    }
}
