use crate::{
    Mass, Moving,
    step::{balance, weigh},
};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_physics::{Form, Space, What, layer};
use das_place::{Place, Spot, seen_from};

/// Wakes something up, because what it lies on is about to change.
pub fn wake(world: &mut World, who: Entity) {
    if world.get::<Moving>(who).is_some_and(|moving| moving.still_for > 0.0)
        && let Some(mut moving) = world.get_mut::<Moving>(who)
    {
        moving.still_for = 0.0;
    }
}

/// Hits something that has a [`Mass`]: at a point of its place, with so many kilograms times metres a second.
/// Does nothing to anything else.
pub fn push(world: &mut World, who: Entity, at: DVec3, impulse: Vec3) {
    let (Some(spot), Some(mass)) = (world.get::<Spot>(who).copied(), world.get::<Mass>(who).copied()) else {
        return;
    };
    let arm = (at - spot.at).narrow() - spot.turn.turn(balance(world, who, &mass));
    push_and_turn(world, who, &spot, &mass, impulse, arm.cross(impulse));
}

/// The same for a push through the middle, and one that only turns it.
pub(crate) fn push_and_turn(
    world: &mut World,
    who: Entity,
    spot: &Spot,
    mass: &Mass,
    impulse: Vec3,
    turns: Vec3,
) {
    let sound = impulse.is_finite() && turns.is_finite();
    let Some(weight) = weigh(world, who, spot, mass).filter(|_| sound) else { return };
    let (faster, spun) = (impulse * weight.lightness, weight.loose.of(turns));
    let moving = world.get::<Moving>(who).copied();
    if world.has::<Place>(who) {
        // The next step finds in the place what we add here.
        let middle = spot.turn.turn(balance(world, who, mass));
        let faster = if moving.is_some() { faster } else { faster - spun.cross(middle) };
        if let Some(mut place) = world.get_mut::<Place>(who) {
            place.velocity += faster;
            place.spin += spun;
        }
        wake(world, who);
        #[cfg(not(fault = "pushes_count_twice"))]
        return;
    }
    let mut moving = moving.unwrap_or_default();
    moving.velocity += faster;
    moving.spin += spun;
    moving.still_for = 0.0;
    world.insert(who, moving);
}

/// How fast a point of something moves, along the axes of its place.
pub fn speed_at(world: &World, who: Entity, at: DVec3) -> Vec3 {
    let Some(spot) = world.get::<Spot>(who) else { return Vec3::ZERO };
    let (velocity, spin) = match (world.get::<Place>(who), world.get::<Moving>(who)) {
        (Some(place), _) => (place.velocity, place.spin),
        (None, Some(moving)) => (moving.velocity, moving.spin),
        (None, None) => return Vec3::ZERO,
    };
    let mass = world.get::<Mass>(who).filter(|_| !world.has::<Place>(who));
    let middle = mass.map_or(Vec3::ZERO, |mass| spot.turn.turn(balance(world, who, mass)));
    velocity + spin.cross((at - spot.at).narrow() - middle)
}

/// Pushes away everything loose within `radius` metres that is not behind something. `strength` is the impulse
/// on a square metre right next to it.
pub fn burst(world: &mut World, spot: &Spot, radius: f32, strength: f32) {
    let space = world.derived::<Space>();
    let solid = What::layers(layer::SOLID);
    let mut hits = Vec::new();
    for near in space.touching(world, Form::ball(radius), spot, 0.0, solid) {
        let Some((mass, theirs)) = world.get::<Mass>(near.entity).zip(world.get::<Spot>(near.entity)) else {
            continue;
        };
        let middle = theirs.at + theirs.turn.turn(balance(world, near.entity, mass)).wide();
        let from = seen_from(world, spot, theirs.place).0;
        let way = (middle - from).narrow();
        let far = way.length();
        // Whatever is in between takes the blow, unless it is thrown away itself.
        let start = Spot { at: from, place: theirs.place, ..Spot::default() };
        let first = space.ray(world, &start, way * 0.999, solid);
        if first.is_some_and(|hit| hit.entity != near.entity && !world.has::<Mass>(hit.entity)) {
            continue;
        }
        let size = world.get::<das_physics::Collider>(near.entity).map_or(Vec3::ZERO, |c| c.size);
        let area = (size.x * size.y + size.y * size.z + size.z * size.x) / 3.0;
        let part = (1.0 - far / (radius + size.length() / 2.0)).clamp(0.0, 1.0);
        let impulse = way.direction_or(Vec3::Y) * (strength * area * part);
        // A little off the middle, so that it tumbles.
        let off = Vec3::new(size.z, size.x, size.y) * 0.1;
        hits.push((near.entity, middle + off.wide(), impulse));
    }
    hits.into_iter().for_each(|(who, at, impulse)| push(world, who, at, impulse));
}
