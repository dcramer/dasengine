//! Where things are.
//!
//! A **place** is anything you can be inside or on that moves as a whole: a planet, a ship, a lift.
//! Everything has a [`Spot`]: which place it is in, and where in that place. So walking around in a
//! turning ship is the same as walking around in a still one, and nothing shakes far from the centre.
//!
//! **Limit:** rotations are 32-bit. That is exact to about 6 mm at the surface of a planet with a
//! radius of 60 km, and only matters when crossing between a turning planet and space.

use das_entity::{Entity, World, component};
use das_math::{DVec3, Quat, Vec3};

component! {
    /// Where something is. A place has one too, inside its own parent.
    pub struct Spot: nearby predicted {
        /// Metres from the middle of its place.
        at: DVec3 = DVec3::ZERO,
        /// The place it is in, or none for open space.
        place: Entity = Entity::NONE,
        turn: Quat = Quat::NONE,
    }

    /// How far something reaches from its spot, for what is large. Such things are seen from further away.
    pub struct Extent: nearby {
        radius: f32 = 1.0,
    }

    /// Makes an entity a place: others can be inside it and move along.
    pub struct Place: nearby {
        /// Metres a second, along the axes of its parent.
        velocity: Vec3 = Vec3::ZERO,
        /// How it turns: an axis times radians a second, along the axes of its parent.
        spin: Vec3 = Vec3::ZERO,
        /// The same pull everywhere inside, along its own axes. A ship's artificial gravity.
        gravity: Vec3 = Vec3::ZERO,
        /// A pull towards the middle, as on a planet: metres per second squared at `radius`.
        pull: f32 = 0.0,
        /// Where `pull` is measured. Inside it, the pull weakens towards the middle.
        radius: f32 = 1.0,
        /// Also feel the gravity of the place around it, as in a lift.
        inherits_gravity: bool = true,
        spare_a: u8 = 0,
        spare_b: u16 = 0,
    }

    /// The space a place takes up. Whoever gets inside comes along with it.
    pub struct Inside: nearby {
        low: Vec3 = Vec3::ZERO,
        high: Vec3 = Vec3::ZERO,
        /// Ships and loose things come along too, and not only people. For planets.
        loose: bool = false,
        spare_a: u8 = 0,
        spare_b: u16 = 0,
    }
}

impl Inside {
    /// Whether a point is in it, or no more than `more` metres outside.
    pub fn holds(&self, at: DVec3, more: f64) -> bool {
        let (at, low, high) = (at.to_array(), self.low.wide().to_array(), self.high.wide().to_array());
        (0..3).all(|i| at[i] > low[i] - more && at[i] < high[i] + more)
    }
}

/// More levels than any real case needs. It also ends a loop, if damaged data makes one.
const DEEPEST: usize = 16;

/// How one place sits inside another: where its middle is, how it is turned, and how both change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub at: DVec3,
    pub turn: Quat,
    pub velocity: Vec3,
    pub spin: Vec3,
}

impl Frame {
    pub const SAME: Self = Self { at: DVec3::ZERO, turn: Quat::NONE, velocity: Vec3::ZERO, spin: Vec3::ZERO };

    pub fn point(&self, inside: DVec3) -> DVec3 {
        self.at + self.turn.turn_wide(inside)
    }

    pub fn direction(&self, inside: Vec3) -> Vec3 {
        self.turn.turn(inside)
    }

    /// How fast a point that is fixed inside moves, seen from outside.
    pub fn velocity_at(&self, inside: DVec3) -> Vec3 {
        self.velocity + self.spin.cross(self.turn.turn_wide(inside).narrow())
    }

    /// The same relation, seen from the other side.
    pub fn inverse(&self) -> Self {
        let back = self.turn.inverse();
        let at = -back.turn_wide(self.at);
        // From inside, the outside's middle moves the opposite way, and swings round as we turn.
        let velocity = -back.turn(self.velocity - self.spin.cross(self.at.narrow()));
        Self { at, turn: back, velocity, spin: -back.turn(self.spin) }
    }

    /// `inner` sits inside this one. Gives how it sits in whatever this one sits in.
    pub fn with(&self, inner: &Self) -> Self {
        Self {
            at: self.point(inner.at),
            turn: (self.turn * inner.turn).normalized(),
            velocity: self.velocity_at(inner.at) + self.turn.turn(inner.velocity),
            spin: self.spin + self.turn.turn(inner.spin),
        }
    }
}

fn frame_in_parent(world: &World, place: Entity) -> Option<(Frame, Entity)> {
    let (spot, place) = (world.get::<Spot>(place)?, world.get::<Place>(place)?);
    let frame = Frame { at: spot.at, turn: spot.turn, velocity: place.velocity, spin: place.spin };
    Some((frame, spot.place))
}

/// How a place sits in the one around it. `None` for open space, and for what is not a place.
pub fn frame_of(world: &World, place: Entity) -> Option<Frame> {
    frame_in_parent(world, place).map(|(frame, _)| frame)
}

/// The place, the one around it, and so on outwards. A place that is gone counts as open space.
fn chain(world: &World, place: Entity) -> Vec<Entity> {
    let mut found = Vec::with_capacity(4);
    let mut next = place;
    while !next.is_none() && found.len() < DEEPEST {
        let Some((_, parent)) = frame_in_parent(world, next) else { break };
        found.push(next);
        next = parent;
    }
    found
}

/// How `from` sits, seen from `to`. Works through the closest place that holds both, so two things in
/// one ship never meet the ship's huge distance from the centre.
pub fn between(world: &World, from: Entity, to: Entity) -> Frame {
    if from == to {
        return Frame::SAME;
    }
    let (from, to) = (chain(world, from), chain(world, to));
    let shared = from.iter().rev().zip(to.iter().rev()).take_while(|(a, b)| a == b).count();
    let climb = |chain: &[Entity]| {
        chain[..chain.len() - shared].iter().fold(Frame::SAME, |inner, place| {
            frame_in_parent(world, *place).map_or(inner, |(frame, _)| frame.with(&inner))
        })
    };
    let (up, down) = (climb(&from), climb(&to));
    if to.len() == shared { up } else { down.inverse().with(&up) }
}

/// Where a spot is, seen from `place`: position and rotation.
pub fn seen_from(world: &World, spot: &Spot, place: Entity) -> (DVec3, Quat) {
    let frame = between(world, spot.place, place);
    (frame.point(spot.at), (frame.turn * spot.turn).normalized())
}

/// The way from one spot to another, along the axes of the first one's place.
pub fn offset(world: &World, from: &Spot, to: &Spot) -> Vec3 {
    (seen_from(world, to, from.place).0 - from.at).narrow()
}

/// Steps from one place into another. Seen from outside, nothing jumps: position, facing and speed
/// all carry over. `velocity` is along the axes of the place.
pub fn cross_over(world: &World, spot: &Spot, velocity: Vec3, to: Entity) -> (Spot, Vec3) {
    let frame = between(world, spot.place, to);
    let velocity = frame.velocity_at(spot.at) + frame.direction(velocity);
    #[cfg(fault = "crossing_forgets_speed")]
    let velocity = velocity - frame.velocity_at(spot.at);
    (Spot { at: frame.point(spot.at), place: to, turn: (frame.turn * spot.turn).normalized() }, velocity)
}

/// The pull on something at a point in a place, along the axes of that place.
pub fn gravity_at(world: &World, place: Entity, at: DVec3) -> Vec3 {
    let (mut total, mut turn) = (Vec3::ZERO, Quat::NONE);
    let (mut place, mut at) = (place, at);
    for _ in 0..DEEPEST {
        let (Some(settings), Some(spot)) = (world.get::<Place>(place), world.get::<Spot>(place)) else {
            break;
        };
        let mut pull = settings.gravity;
        let distance = at.length();
        if settings.pull != 0.0 && distance > 1e-6 {
            let radius = f64::from(settings.radius).max(1e-3);
            let strength =
                if distance < radius { distance / radius } else { (radius / distance) * (radius / distance) };
            pull += (at * (-f64::from(settings.pull) * strength / distance)).narrow();
        }
        #[cfg(not(fault = "outer_gravity_is_not_turned"))]
        {
            total += turn.turn(pull);
        }
        #[cfg(fault = "outer_gravity_is_not_turned")]
        {
            total += pull;
        }
        if !settings.inherits_gravity {
            break;
        }
        at = spot.at + spot.turn.turn_wide(at);
        turn = turn * spot.turn.inverse();
        place = spot.place;
    }
    total
}

/// Which way is up at a point in a place. `None` where nothing pulls, so whoever asks must decide.
pub fn up_at(world: &World, place: Entity, at: DVec3) -> Option<Vec3> {
    let gravity = gravity_at(world, place, at);
    (gravity.length() > 0.01).then(|| -gravity).and_then(Vec3::direction)
}

/// Moves and turns every place for one tick. Whatever is inside comes along without being touched.
pub fn move_places(world: &mut World, seconds: f32) {
    world.each::<(&mut Spot, &Place)>(|_, (mut spot, place)| {
        if place.velocity != Vec3::ZERO {
            spot.at += (place.velocity * seconds).wide();
        }
        if place.spin != Vec3::ZERO {
            spot.turn = spot.turn.spun(place.spin, seconds);
        }
    });
}
