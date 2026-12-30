//! Runs a game's world and keeps every player up to date.
//!
//! [`Host`] is the world and its players, with no network, so tests can run it at any speed.
//! `serve` puts it on the web.
//!
//! Without default features there is only the host, for a program that has its server inside: [`link`] joins the two without
//! a network. The feature `keep` adds worlds on disk, and `serve`, which is on by default, everything else.

mod balance;
mod change;
#[cfg(feature = "serve")]
mod files;
#[cfg(feature = "serve")]
mod hall;
mod host;
#[cfg(feature = "keep")]
mod kept;
mod link;
mod map;
#[cfg(feature = "serve")]
mod neighbours;
#[cfg(feature = "serve")]
mod quick;
mod record;
#[cfg(feature = "serve")]
mod serve;
mod sim;
mod skill;
#[cfg(feature = "serve")]
mod stop;
mod tools;
mod travel;
#[cfg(feature = "serve")]
mod update;
mod usage;
mod why;

pub use balance::{Elsewhere, Movable, Whereabouts, whereabouts};
pub use change::Change;
pub use das_net::{name_from, name_of};
#[cfg(feature = "serve")]
pub use hall::{Hall, Way};
pub use host::{Goodbyes, Host, Rules, StepTimes};
#[cfg(feature = "keep")]
pub use kept::{Keeper, Keeping, Progress};
pub use link::{Link, OtherEnd, link};
#[cfg(feature = "serve")]
pub use neighbours::Neighbour;
#[cfg(feature = "serve")]
pub use quick::Quick;
pub use record::{Difference, Recording};
#[cfg(feature = "serve")]
pub use serve::{Settings, main, serve};
pub use sim::{Event, KeepNow, Visitor};
pub use skill::{MatchOver, Skill, chance, fair_sides, learn};
pub use travel::{Answer, Arrived, Depart, Gone, Here, Leaving, Parcel, Route, all_inside};
pub use usage::{Cost, Prices, Usage};

pub use das_net::Account;
pub use tools::{HELP, Pace, Tools};
