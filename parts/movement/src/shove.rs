use crate::{Legs, Walker, Wish};
use das_entity::{Entity, World};
use das_forces::{Mass, Moving, push, speed_at};
use das_math::Vec3;
use das_physics::{Form, SKIN, Space, What, layer};
use das_place::{Spot, gravity_at};

/// Pushes what is loose and in the way, and weighs down what it stands on. For the server, after [`walk`] with the
/// same wish. Browsers see the result a moment later. `strength` is in newtons, and 500 is a strong person.
///
/// [`walk`]: crate::walk
pub fn shove(world: &mut World, who: Entity, wish: &Wish, strength: f32, seconds: f32) {
    let (Some(spot), Some(walker), Some(legs)) =
        (world.get::<Spot>(who).copied(), world.get::<Walker>(who).copied(), world.get::<Legs>(who).copied())
    else {
        return;
    };
    let height = legs.height_at(walker.crouch);
    let up = spot.turn.up();
    let middle = Spot { at: spot.at + (up * (height / 2.0)).wide(), ..spot };
    let form = Form::capsule(legs.radius, height);
    let space = world.derived::<Space>();
    let touching = space.touching(world, form, &middle, SKIN * 3.0, What::layers(layer::SOLID).but(who));
    if touching.is_empty() {
        return;
    }
    let wanted = spot.turn.turn(Vec3::new(wish.right, 0.0, -wish.ahead)).shortened_to(1.0) * legs.walk;
    let gravity = gravity_at(world, spot.place, spot.at);
    // As heavy as something of that size that is alive.
    let kilograms = legs.radius * legs.radius * height * 2000.0;
    for near in touching {
        let Some(mass) = world.get::<Mass>(near.entity).copied() else { continue };
        if world.get::<Spot>(near.entity).is_none_or(|theirs| theirs.place != spot.place) {
            continue;
        }
        let way = -near.normal;
        let under = way.dot(-up) > 0.7;
        let impulse = if under {
            gravity * (kilograms * seconds)
        } else {
            let slower = (wanted - speed_at(world, near.entity, near.point)).dot(way);
            // Not all at once, or it would jump away and come back.
            way * (slower * mass.kilograms * 0.3).clamp(0.0, strength.max(0.0) * seconds)
        };
        // What sleeps carries people well enough. Standing on it must not keep it awake.
        let sleeps = world.get::<Moving>(near.entity).is_some_and(Moving::is_asleep);
        if impulse != Vec3::ZERO && !(under && sleeps) {
            push(world, near.entity, near.point, impulse);
        }
    }
}
