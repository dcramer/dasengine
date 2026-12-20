//! What can go wrong in the station, by the names in `lowlight.incidents`.

use das_incidents::{Book, Incident};
use std::sync::LazyLock;

pub static BOOK: LazyLock<Book> = LazyLock::new(|| {
    Book::read(include_str!("../lowlight.incidents"))
        .unwrap_or_else(|problem| panic!("lowlight.incidents: {problem}"))
});

/// Stops eyes, and nothing else.
pub const STEAM: u32 = 1 << 8;
/// How large the cloud before a burst pipe is, in metres.
pub const CLOUD: f32 = 5.0;
/// How near somebody has to be to mend something.
pub const REACH: f64 = 3.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mishap {
    Pipe,
    Door,
    Machine,
    Short,
    Reactor,
}

impl Mishap {
    pub fn of(incident: &Incident) -> Option<Self> {
        Self::named(&BOOK.kind(incident)?.name)
    }

    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "pipe" => Self::Pipe,
            "door" => Self::Door,
            "machine" => Self::Machine,
            "short" => Self::Short,
            "reactor" => Self::Reactor,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_knows_whatever_can_go_wrong() {
        for kind in &BOOK.kinds {
            assert!(Mishap::named(&kind.name).is_some(), "nobody knows what \"{}\" does", kind.name);
        }
    }
}
