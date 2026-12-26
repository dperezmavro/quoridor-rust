use crate::core::grid::NUM_TILES;
use crate::core::orientation::Orientation::Horizontal;
use crate::core::placement::Placement;
use crate::core::position::Position;
use crate::core::wall::Wall;

#[derive(Debug)]
pub enum Move {
    PlaceWall(Wall),
    PlayerAdvance(Position),
}

impl From<String> for Move {
    fn from(s: String) -> Self {
        if s.starts_with("move_") {
            let s = s.trim_prefix("move_");
            let (x_s, y_s) = s.split_once('_').expect("unable to split on _");

            let x = x_s.parse::<u8>().expect("unable to parse x");

            let y = y_s.parse::<u8>().expect("unable to parse y");

            if x >= NUM_TILES || y >= NUM_TILES {
                panic!("coordinates is outside range: ({},{})", x, y);
            }

            return Move::PlayerAdvance(Position { x, y });
        }

        // TODO(dio): fix this
        Move::PlaceWall(Wall {
            orientation: Horizontal,
            placement: Placement { lane: 0, tile: 0 },
        })
    }
}
