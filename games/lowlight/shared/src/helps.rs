//! What an overseer can give at once, for ore, wherever their side can see. Buildings take time, and these are for now.

use crate::{BROOD, WARDENS};
use das_math::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does {
    /// Hands a magazine to everyone near.
    Rounds,
    /// Health in a second for everyone near.
    Mends(f32),
    /// Shows the side what is there.
    Shows,
    /// Takes the power of the room.
    Dark,
}

pub struct Help {
    pub name: &'static str,
    pub about: &'static str,
    pub side: u32,
    pub cost: f32,
    pub seconds: u32,
    pub does: Does,
    /// The colour of its light, and how strong that is.
    pub color: Vec3,
    pub bright: f32,
}

/// By number, from 1.
pub const HELPS: [Help; 6] = [
    Help {
        name: "Rounds",
        about: "Up to three magazines for everyone near",
        side: WARDENS,
        cost: 5.0,
        seconds: 9,
        does: Does::Rounds,
        color: Vec3::new(1.0, 0.72, 0.3),
        bright: 6.0,
    },
    Help {
        name: "Medicine",
        about: "Mends everyone near for 5 seconds",
        side: WARDENS,
        cost: 5.0,
        seconds: 5,
        does: Does::Mends(16.0),
        color: Vec3::new(0.35, 1.0, 0.55),
        bright: 6.0,
    },
    Help {
        name: "Flare",
        about: "Lights a room for 15 seconds and shows who is in it",
        side: WARDENS,
        cost: 7.0,
        seconds: 15,
        does: Does::Shows,
        color: Vec3::new(1.0, 0.32, 0.22),
        bright: 90.0,
    },
    Help {
        name: "Spores",
        about: "Mend all of the brood near them for 5 seconds",
        side: BROOD,
        cost: 5.0,
        seconds: 5,
        does: Does::Mends(16.0),
        color: Vec3::new(1.0, 0.55, 0.15),
        bright: 5.0,
    },
    Help {
        name: "Scent",
        about: "Shows for 12 seconds who is in a room",
        side: BROOD,
        cost: 6.0,
        seconds: 12,
        does: Does::Shows,
        color: Vec3::new(0.9, 0.5, 0.15),
        bright: 2.0,
    },
    Help {
        name: "Blackout",
        about: "Takes the power of a room for 15 seconds",
        side: BROOD,
        cost: 16.0,
        seconds: 15,
        does: Does::Dark,
        color: Vec3::new(0.4, 0.15, 0.9),
        bright: 3.0,
    },
];

/// How far a help reaches, in metres.
pub const REACH: f64 = 5.0;

pub fn help(number: u32) -> Option<&'static Help> {
    HELPS.get((number as usize).checked_sub(1)?)
}

/// The numbers of what this side has.
pub fn of(side: u32) -> impl Iterator<Item = u32> {
    (1..).zip(&HELPS).filter(move |(_, help)| help.side == side).map(|(number, _)| number)
}
