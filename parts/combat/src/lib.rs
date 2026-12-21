//! Fighting.
//!
//! Each kind of weapon is one entity with a [`Weapon`], which every player knows. So changing a number on a
//! running server changes the weapon at once, for everyone. Someone who can fight has [`Arms`], which name up to
//! four weapons.
//!
//! In each tick:
//! 1. [`operate`] runs for each player on both sides. It counts rounds and time, and says when a weapon fires.
//! 2. [`resolve`] runs only on the server. It decides what was hit, and tells it as [`Hurt`].
//! 3. The game may change or drop any [`Hurt`]. Then [`apply`] takes it off the health, and tells who [`Died`].

mod arms;
mod hits;

pub use arms::{Trigger, operate};
pub use hits::{apply, burst, path_of, remember, resolve};

use das_entity::{Entity, World, component};
use das_math::{DVec3, Vec3};

component! {
    /// Can be hurt.
    pub struct Health: nearby {
        now: f32 = 100.0,
        most: f32 = 100.0,
        /// Takes part of the harm while there is any.
        armour: f32 = 0.0,
        most_armour: f32 = 0.0,
    }

    /// Who it fights for. The same number does not hurt each other. 0 is nobody's friend.
    pub struct Side: nearby {
        number: u32 = 0,
    }

    /// One kind of weapon, tool or claw.
    pub struct Weapon: nearby {
        /// What [`Arms`] call it. From 1.
        number: u32 = 0,
        /// For one pellet. Below 0 it mends friends instead of hurting others.
        damage: f32 = 10.0,
        /// Seconds between two uses.
        every: f32 = 0.1,
        /// Seconds to bring it up after choosing it.
        ready: f32 = 0.4,
        /// Metres.
        range: f32 = 100.0,
        /// Up to this many metres it does all of its damage, and from there on less and less.
        full_until: f32 = 1000.0,
        /// The part of the damage that is left at the end of its range.
        far_part: f32 = 0.3,
        /// Metres. 0 is as thin as a bullet. A claw or a beam is wider.
        width: f32 = 0.0,
        /// Degrees around where it points.
        spread: f32 = 0.0,
        pellets: u32 = 1,
        /// Rounds before it must be reloaded. 0 for endless.
        rounds: u32 = 0,
        /// Seconds.
        reload: f32 = 1.5,
        /// Taken from the user's energy with each use.
        energy: f32 = 0.0,
        /// Metres a second. 0 hits at once.
        speed: f32 = 0.0,
        /// How much a projectile feels gravity.
        falls: f32 = 0.0,
        /// It explodes, and hurts everything this near, in metres.
        burst: f32 = 0.0,
        /// Metres a second. Throws the user where they look, as a leap does. `damage` is then for the first one they fly into,
        /// and `width` how close that is.
        lunge: f32 = 0.0,
        /// Keeps going while the trigger is held.
        automatic: bool = true,
        spare_a: bool = false,
        spare_b: u16 = 0,
        /// The part of the spread that is left while its user aims. See [`Arms::aims`].
        aimed: f32 = 1.0,
        spare_c: u32 = 0,
    }

    /// What someone fights with. Holds the number of up to four weapons.
    pub struct Arms: nearby predicted {
        weapon_0: u32 = 0,
        weapon_1: u32 = 0,
        weapon_2: u32 = 0,
        weapon_3: u32 = 0,
        /// Which of the four is in hand.
        slot: u32 = 0,
        /// Rounds left in each.
        rounds_0: u16 = 0,
        rounds_1: u16 = 0,
        rounds_2: u16 = 0,
        rounds_3: u16 = 0,
        /// Rounds to reload from.
        spare_0: u16 = 0,
        spare_1: u16 = 0,
        spare_2: u16 = 0,
        spare_3: u16 = 0,
        /// Seconds until it can be used again.
        wait: f32 = 0.0,
        /// Seconds until it is reloaded, or 0.
        reloading: f32 = 0.0,
        energy: f32 = 100.0,
        /// Energy that comes back in a second.
        recovers: f32 = 12.0,
        /// How often anything was fired. The same number gives the same spread on server and browser.
        uses: u32 = 0,
        /// The trigger was held in the last tick.
        held: bool = false,
        /// Looks along the weapon, for a better shot. Nobody does while they reload or bring it up.
        aims: bool = false,
        spare_b: u16 = 0,
        /// Thousandths of a second until each of the four can be used again, while another one is in hand.
        rest_0: u16 = 0,
        rest_1: u16 = 0,
        rest_2: u16 = 0,
        rest_3: u16 = 0,
    }

    /// Where something without legs points its weapon, such as a turret. Along the axes of its own spot.
    pub struct Aim: nearby {
        /// From its spot to the end of the barrel.
        at: Vec3 = Vec3::ZERO,
        turn: das_math::Quat = das_math::Quat::NONE,
        spare: u32 = 0,
    }

    /// Flies until it hits something.
    pub struct Projectile: nearby {
        velocity: Vec3 = Vec3::ZERO,
        /// The number of its weapon.
        weapon: u32 = 0,
        by: Entity = Entity::NONE,
        /// Seconds before it ends by itself.
        left: f32 = 5.0,
        /// Metres it has flown.
        flown: f32 = 0.0,
    }

    /// Flies at somebody after a weapon with `lunge`. Never sent.
    pub struct Pounces {
        weapon: u32 = 0,
        until: u32 = 0,
    }

    /// Where a body was a moment ago, so that shots can be judged as they were seen. A list, one for each of the
    /// last ticks. Never sent.
    pub struct Past {
        at: DVec3 = DVec3::ZERO,
        place: Entity = Entity::NONE,
        turn: das_math::Quat = das_math::Quat::NONE,
        tick: u32 = 0,
        spare: u32 = 0,
    }

    /// Announced for everyone near: somebody used a weapon.
    pub struct Fired: nearby {
        who: Entity = Entity::NONE,
        /// Where it pointed. See [`path_of`] for where each pellet went.
        turn: das_math::Quat = das_math::Quat::NONE,
        weapon: u32 = 0,
        /// See [`Arms::uses`].
        uses: u32 = 0,
        /// See [`Arms::aims`].
        aimed: bool = false,
        spare_a: bool = false,
        spare_b: u16 = 0,
        spare_c: u32 = 0,
    }

    /// Announced for everyone near: something was hit.
    pub struct Impact: nearby {
        /// None for something without health.
        who: Entity = Entity::NONE,
        by: Entity = Entity::NONE,
        /// Away from what was hit.
        normal: Vec3 = Vec3::Y,
        weapon: u32 = 0,
        damage: f32 = 0.0,
        /// Metres, if it exploded.
        burst: f32 = 0.0,
    }
}

/// A rule heard that something is being hurt. The game may change it before [`apply`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hurt {
    pub who: Entity,
    pub by: Entity,
    /// The number of the weapon, or 0.
    pub weapon: u32,
    pub amount: f32,
}

/// Somebody or something has no health left. The game decides what that means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Died {
    pub who: Entity,
    pub by: Entity,
    pub weapon: u32,
}

/// Call once where the game registers its components. The browser needs the same.
pub fn register(world: &mut World) {
    world.register::<Health>();
    world.register::<Side>();
    world.register::<Weapon>();
    world.register::<Arms>();
    world.register::<Aim>();
    world.register::<Projectile>();
    world.register::<Pounces>();
    world.register::<Fired>();
    world.register::<Impact>();
    world.register_list::<Past>();
}

/// The settings of a weapon, by its number.
pub fn weapon(world: &World, number: u32) -> Option<Weapon> {
    if number == 0 {
        return None;
    }
    world.view::<&Weapon>().map(|(_, weapon)| *weapon).find(|weapon| weapon.number == number)
}

impl Arms {
    /// Full, with these weapons in its four slots and this many reloads for each. 0 for an empty slot.
    pub fn with(world: &World, weapons: [u32; 4], reloads: u16) -> Self {
        let rounds = weapons.map(|number| weapon(world, number).map_or(0, |weapon| weapon.rounds as u16));
        let spare = rounds.map(|rounds| rounds.saturating_mul(reloads));
        Self {
            weapon_0: weapons[0],
            weapon_1: weapons[1],
            weapon_2: weapons[2],
            weapon_3: weapons[3],
            rounds_0: rounds[0],
            rounds_1: rounds[1],
            rounds_2: rounds[2],
            rounds_3: rounds[3],
            spare_0: spare[0],
            spare_1: spare[1],
            spare_2: spare[2],
            spare_3: spare[3],
            ..Self::default()
        }
    }

    pub fn weapons(&self) -> [u32; 4] {
        [self.weapon_0, self.weapon_1, self.weapon_2, self.weapon_3]
    }

    /// The number of the weapon in hand.
    pub fn in_hand(&self) -> u32 {
        self.weapons()[self.slot.min(3) as usize]
    }

    /// Rounds in the weapon in hand, and rounds to reload from.
    pub fn rounds(&self) -> (u16, u16) {
        match self.slot {
            0 => (self.rounds_0, self.spare_0),
            1 => (self.rounds_1, self.spare_1),
            2 => (self.rounds_2, self.spare_2),
            _ => (self.rounds_3, self.spare_3),
        }
    }

    fn rounds_mut(&mut self) -> (&mut u16, &mut u16) {
        match self.slot {
            0 => (&mut self.rounds_0, &mut self.spare_0),
            1 => (&mut self.rounds_1, &mut self.spare_1),
            2 => (&mut self.rounds_2, &mut self.spare_2),
            _ => (&mut self.rounds_3, &mut self.spare_3),
        }
    }
}
