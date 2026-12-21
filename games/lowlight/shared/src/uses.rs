//! What some rooms are used for. That is another thing in each match: where the sick lay in one match, the crew lived in the
//! next. Walls, ways, wells and homes stay where they are, and what holding a room gives stays the same.

use crate::map::{self, Piece};

/// Another use of a room than the one that the map gives it.
pub struct Use {
    pub room: u32,
    pub name: &'static str,
    /// The sign over the ways to it.
    pub sign: &'static str,
    /// What stands in it: the model, how far from the axis, at which angle, how high, and its quarter turns.
    things: &'static [(&'static str, f32, f32, f32, f32)],
}

pub const USES: [Use; 3] = [
    // Racks of what nobody came back for.
    Use {
        room: 8,
        name: "Stores",
        sign: "sign-17",
        things: &[
            ("shelf", 25.4, 218.6, 0.0, 0.0),
            ("shelf", 25.4, 224.0, 0.0, 0.02),
            ("shelf", 25.4, 229.4, 0.0, 0.0),
            ("container", 19.2, 212.4, 0.0, 0.2),
            ("case", 19.2, 212.4, 1.8, 0.5),
            ("tall", 18.9, 243.0, 0.0, 0.1),
            ("low", 25.6, 240.0, 0.0, 0.7),
            ("counter", 26.2, 246.8, 0.0, 0.0),
        ],
    },
    // Bunks along both walls, and tables between them.
    Use {
        room: 13,
        name: "Crew Quarters",
        sign: "sign-18",
        things: &[
            ("bed", 80.2, 234.4, 0.0, 0.0),
            ("bed", 80.2, 236.4, 0.0, 0.03),
            ("bed", 80.2, 238.4, 0.0, 0.0),
            ("bed", 80.2, 243.8, 0.0, -0.05),
            ("bed", 80.2, 245.8, 0.0, 0.0),
            ("bed", 80.2, 247.8, 0.0, 0.3),
            ("bed", 80.2, 249.8, 0.0, 0.0),
            ("bed", 62.0, 234.8, 0.0, 2.0),
            ("bed", 62.0, 247.4, 0.0, 2.0),
            ("bed", 62.0, 249.8, 0.0, 2.1),
            ("mess-table", 67.6, 247.4, 0.0, 0.1),
            ("mess-table", 70.4, 235.4, 0.0, 1.1),
            ("cabinet", 76.6, 234.6, 0.0, 1.0),
            ("cabinet", 78.6, 241.2, 0.0, 0.0),
            ("dispenser", 81.2, 252.2, 0.0, 2.0),
            ("seats", 70.0, 243.4, 0.0, 0.9),
        ],
    },
    // A ship that was taken apart and never put together again.
    Use {
        room: 15,
        name: "Hangar",
        sign: "sign-19",
        things: &[
            ("shuttle", 86.4, 35.6, 0.0, 1.0),
            ("shelf", 66.0, 33.4, 0.0, 1.0),
            ("shelf", 90.8, 45.2, 0.0, 1.0),
            ("shelf", 90.8, 49.4, 0.0, 1.0),
            ("barrier", 80.4, 32.6, 0.0, 0.9),
            ("barrier", 71.6, 47.6, 0.0, 0.2),
            ("container", 75.0, 51.0, 0.0, 0.3),
            ("case", 75.0, 51.0, 1.8, 0.6),
            ("low", 77.4, 51.8, 0.0, 0.1),
            ("cabinet", 72.6, 33.0, 0.0, 0.1),
            ("ingots", 81.0, 41.6, 0.0, 0.4),
            ("tall", 79.2, 44.6, 0.0, 0.8),
        ],
    },
];

/// Those that this match has. Match 0 is the station as the map has it.
pub fn uses(number: u32) -> impl Iterator<Item = &'static Use> {
    USES.iter()
        .enumerate()
        .filter(move |(index, _)| number > 0 && number >> (index + 1) & 1 == 1)
        .map(|(_, it)| it)
}

/// Whether a room may be something else in another match.
pub fn varies(room: u32) -> bool {
    USES.iter().any(|other| other.room == room)
}

/// What a room is called in this match.
pub fn name(room: u32, number: u32) -> &'static str {
    uses(number).find(|other| other.room == room).map_or_else(|| map::room_name(room), |other| other.name)
}

impl Use {
    pub fn pieces(&self) -> Vec<Piece> {
        let one = |&(model, far, angle, y, turn): &(&str, f32, f32, f32, f32)| {
            map::stands(model, self.room, [far, angle, y, turn])
        };
        self.things.iter().map(one).collect()
    }
}
