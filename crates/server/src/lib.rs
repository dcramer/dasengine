//! Runs a game's world and keeps every player up to date.
//!
//! [`Host`] is the world and its players, with no network, so tests can run it at any speed.
//! [`serve`] puts it on the web.

mod balance;
mod change;
mod files;
mod hall;
mod host;
mod link;
mod map;
mod neighbours;
mod quick;
mod record;
mod serve;
mod sim;
mod skill;
mod stop;
mod tools;
mod travel;
mod update;
mod usage;
mod why;

pub use balance::{Elsewhere, Movable, Whereabouts, whereabouts};
pub use change::Change;
pub use das_net::{name_from, name_of};
pub use hall::{Hall, Way};
pub use host::{Goodbyes, Host, Rules, StepTimes};
pub use link::{Link, OtherEnd, link};
pub use neighbours::{Neighbour, Parcel};
pub use quick::Quick;
pub use record::{Difference, Recording};
pub use serve::{Settings, main, serve};
pub use sim::{Event, KeepNow, Visitor};
pub use skill::{MatchOver, Skill, chance, fair_sides, learn};
pub use travel::{Answer, Arrived, Depart, Gone, Here, Leaving, Route, all_inside};
pub use usage::{Cost, Prices, Usage};

pub use das_net::Account;
pub use tools::{HELP, Pace, Tools};
