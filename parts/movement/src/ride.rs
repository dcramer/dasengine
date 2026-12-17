//! Sitting on something that walks. The rider says where to go, and the animal goes there on its own legs.

use crate::{Legs, STEEPEST_LOOK, Walker, Wish, walk};
use das_entity::{Entity, World, component};
use das_math::{Quat, Vec3};
use das_net::OwnedBy;
use das_physics::{Form, Space, What, layer};
use das_place::Spot;

component! {
    /// Somebody can ride on it. It needs a [`Walker`] and [`Legs`] of its own.
    pub struct Saddle: nearby predicted {
        rider: Entity = Entity::NONE,
        /// Where the feet of a rider would be, along the axes of what they ride.
        seat: Vec3 = Vec3::new(0.0, 0.5, 0.0),
        /// Radians a second. How fast it turns to where its rider looks.
        turns: f32 = 2.4,
    }

    /// Who rides. Give it to everyone who can.
    pub struct Rider: nearby predicted {
        mount: Entity = Entity::NONE,
        /// How far they look to the left of straight ahead, in radians.
        left: f32 = 0.0,
        spare: u32 = 0,
    }
}

/// How far a rider can look aside, in radians.
const LOOKS: f32 = 2.2;
/// Backwards it goes at this part of its speed.
const BACK: f32 = 0.4;

/// What somebody rides, if it is still there.
pub fn mount_of(world: &World, who: Entity) -> Option<Entity> {
    let mount = world.get::<Rider>(who)?.mount;
    world.get::<Saddle>(mount).filter(|saddle| saddle.rider == who).map(|_| mount)
}

/// Who sits on it.
pub fn rider_of(world: &World, mount: Entity) -> Option<Entity> {
    let rider = world.get::<Saddle>(mount)?.rider;
    world.get::<Rider>(rider).filter(|own| own.mount == mount).map(|_| rider)
}

/// The nearest thing within `reach` metres that somebody could get on.
pub fn saddle_near(world: &World, who: Entity, reach: f32) -> Option<Entity> {
    let spot = world.get::<Spot>(who)?;
    world.get::<Rider>(who)?;
    let near = world.view::<(&Saddle, &Spot)>().filter(|(mount, (_, theirs))| {
        *mount != who && theirs.place == spot.place && rider_of(world, *mount).is_none()
    });
    let near = near.map(|(mount, (_, theirs))| (theirs.at.distance(spot.at), mount));
    let near = near.filter(|(far, _)| *far < f64::from(reach));
    near.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|(_, mount)| mount)
}

/// How high a ridden animal is together with its rider. So nobody loses their head at a low door.
pub(crate) fn height_with_rider(world: &World, mount: Entity, own: f32) -> f32 {
    let Some(saddle) = world.get::<Saddle>(mount) else { return own };
    let rider = rider_of(world, mount).and_then(|rider| world.get::<Legs>(rider));
    #[cfg(fault = "riders_go_through_roofs")]
    let rider = rider.filter(|_| false);
    rider.map_or(own, |legs| own.max(saddle.seat.y + legs.height))
}

fn is_free(world: &mut World, spot: &Spot, legs: &Legs, height: f32) -> bool {
    let middle = Spot { at: spot.at + (spot.turn.up() * (height / 2.0)).wide(), ..*spot };
    // A little thinner, because feet stand on the ground.
    let form = Form::capsule(legs.radius * 0.9, height * 0.96);
    world.derived::<Space>().touching(world, form, &middle, 0.0, What::layers(layer::SOLID)).is_empty()
}

/// Tells the browser of each rider that what they ride is theirs, so that it can guess where it goes. For the server, in
/// every tick after [`get_on`] and [`get_off`].
pub fn own_what_is_ridden(world: &mut World) {
    let all = world.view::<&Saddle>().map(|(mount, _)| mount);
    let all: Vec<(Entity, Option<Entity>)> = all.map(|mount| (mount, rider_of(world, mount))).collect();
    for (mount, rider) in all {
        let owner = world.get::<OwnedBy>(mount).map(|owned| owned.player);
        #[cfg(fault = "browsers_do_not_know_what_they_ride")]
        let rider = rider.filter(|_| false);
        match rider {
            Some(player) if owner != Some(player) => _ = world.insert(mount, OwnedBy { player }),
            None if owner.is_some() => _ = world.remove::<OwnedBy>(mount),
            _ => {}
        }
    }
}

/// Sits down on something. Returns whether it worked: it has to be free, and there has to be room above it. For the
/// server. A browser cannot take it back if it guessed wrong, because what it does not own is not restored.
pub fn get_on(world: &mut World, who: Entity, mount: Entity) -> bool {
    let (Some(saddle), Some(spot), Some(legs), Some(own)) = (
        world.get::<Saddle>(mount).copied(),
        world.get::<Spot>(mount).copied(),
        world.get::<Legs>(mount).copied(),
        world.get::<Legs>(who).copied(),
    ) else {
        return false;
    };
    let height = legs.height.max(saddle.seat.y + own.height);
    let free = rider_of(world, mount).is_none() && mount_of(world, who).is_none();
    if who == mount || !free || !world.has::<Rider>(who) || !is_free(world, &spot, &legs, height) {
        return false;
    }
    world.insert(who, Rider { mount, ..Rider::default() });
    world.insert(mount, Saddle { rider: who, ..saddle });
    sit(world, who, mount, 0.0);
    true
}

/// Gets down beside it. Returns false if there is no room on any side. Then the rider stays where they are.
pub fn get_off(world: &mut World, who: Entity) -> bool {
    let Some(mount) = mount_of(world, who) else { return false };
    let (Some(spot), Some(legs), Some(own), Some(rider)) = (
        world.get::<Spot>(mount).copied(),
        world.get::<Legs>(mount).copied(),
        world.get::<Legs>(who).copied(),
        world.get::<Rider>(who).copied(),
    ) else {
        return false;
    };
    let far = legs.radius + own.radius + 0.15;
    for way in [-Vec3::X, Vec3::X, Vec3::Z, -Vec3::Z] {
        let at = spot.at + spot.turn.turn(way * far + Vec3::Y * 0.12).wide();
        let turn = (spot.turn * Quat::around(Vec3::Y, rider.left)).normalized();
        let beside = Spot { at, turn, place: spot.place };
        if is_free(world, &beside, &own, own.height) {
            let velocity = world.get::<Walker>(mount).map_or(Vec3::ZERO, |walker| walker.velocity);
            let_go(world, who);
            world.insert(who, beside);
            if let Some(mut walker) = world.get_mut::<Walker>(who) {
                walker.velocity = velocity;
            }
            return true;
        }
    }
    false
}

/// Ends a ride without moving anybody. For rules that put a rider somewhere else.
pub fn let_go(world: &mut World, who: Entity) {
    if let Some(mount) = mount_of(world, who)
        && let Some(mut saddle) = world.get_mut::<Saddle>(mount)
    {
        saddle.rider = Entity::NONE;
    }
    if world.has::<Rider>(who) {
        world.insert(who, Rider::default());
    }
}

/// Lets a rider ride for one tick. Returns whether they do. If not, call [`walk`] for them. It turns to where the rider
/// looks when it goes, and `right` turns it as well.
pub fn ride(world: &mut World, who: Entity, wish: &Wish, seconds: f32) -> bool {
    let Some(mount) = mount_of(world, who) else {
        if world.get::<Rider>(who).is_some_and(|rider| !rider.mount.is_none()) {
            let_go(world, who);
        }
        return false;
    };
    let (Some(mut rider), Some(saddle)) =
        (world.get::<Rider>(who).copied(), world.get::<Saddle>(mount).copied())
    else {
        return false;
    };
    let most = saddle.turns.max(0.0) * seconds;
    rider.left = (rider.left + wish.look_left.clamp(-3.0, 3.0)).clamp(-LOOKS, LOOKS);
    let follows = if wish.ahead.abs() > 0.1 { rider.left.clamp(-most, most) } else { 0.0 };
    rider.left -= follows;
    let turns = (follows - wish.right.clamp(-1.0, 1.0) * most).clamp(-most, most);
    let ahead = if wish.ahead < 0.0 { wish.ahead * BACK } else { wish.ahead };
    let run = wish.run && wish.ahead > 0.0;
    let own = Wish { ahead, look_left: turns, jump: wish.jump, run, rise: wish.rise, ..Wish::default() };
    walk(world, mount, &own, seconds);
    world.insert(who, rider);
    sit(world, who, mount, wish.look_up);
    true
}

/// Puts a rider where the saddle is now.
fn sit(world: &mut World, who: Entity, mount: Entity, look_up: f32) {
    let (Some(spot), Some(saddle), Some(rider)) = (
        world.get::<Spot>(mount).copied(),
        world.get::<Saddle>(mount).copied(),
        world.get::<Rider>(who).copied(),
    ) else {
        return;
    };
    let velocity = world.get::<Walker>(mount).map_or(Vec3::ZERO, |walker| walker.velocity);
    let turn = (spot.turn * Quat::around(Vec3::Y, rider.left)).normalized();
    world.insert(who, Spot { at: spot.at + spot.turn.turn(saddle.seat).wide(), turn, place: spot.place });
    let pitch = world.get::<Walker>(who).map_or(0.0, |walker| walker.pitch) + look_up.clamp(-3.0, 3.0);
    let pitch = pitch.clamp(-STEEPEST_LOOK, STEEPEST_LOOK);
    world.insert(who, Walker { velocity, pitch, ..Walker::default() });
}
