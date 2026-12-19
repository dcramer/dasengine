//! Makes models move, on the player's own machine. Nothing here decides anything: the server never asks how a
//! body looks.
//!
//! Nothing here needs recorded walks. Feet are put where the ground is and stay there, the body leans the way it
//! speeds up, and what hangs on it follows. So one rig works at every speed, on stairs, on walls and on ceilings.
//!
//! [`Pose`] is where the bones of a [`Model`](das_model::Model) are. [`Feet`] walks, and
//! [`Hips`] turn to where somebody goes who looks another way. [`Soles`] are feet with a heel and toes. [`Spring`] gives weight to
//! anything. [`Clip`] is for what has to be told step by step, such as a reload. [`Limp`] is a body that falls.
//! [`Cloth`] is a banner,
//! a flag or a cape, [`Hair`] is hair, and [`Soft`] is flesh, jelly or a full sack. [`Face`] looks, blinks, speaks and shows moods. [`Player`] plays what was recorded or made in another program, [`Library`] finds the
//! moment that fits best among many recordings, [`fit`] makes a recording fit another body, and
//! [`Flow`] makes any movement flow into another.

mod clip;
mod cloth;
mod face;
mod feet;
mod fit;
mod hair;
mod hips;
mod library;
mod limp;
mod play;
mod pose;
mod soft;
mod soles;
mod spring;

pub use clip::Clip;
pub use cloth::{Around, Cloth, Held, Round, Sheet};
pub use face::{Face, FaceRig, Features, Mood};
pub use feet::{Feet, Foot, Gait, Sway};
pub use fit::fit;
pub use hair::{Cut, Hair};
pub use hips::Hips;
pub use library::{Chooser, Library, Moment, Wanted};
pub use limp::Limp;
pub use play::{Flow, Player};
pub use pose::{Pose, Rig};
pub use soft::{Flesh, Soft};
pub use soles::{Soles, Stand};
pub use spring::{Spring, Spring3};
