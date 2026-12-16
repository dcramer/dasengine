//! From one star to another. Each star is a world of its own, on a server of its own, and a ship jumps there with everyone
//! inside.

use crate::{Charges, Loose, Space};
use das_entity::{Entity, World};
use das_forces::{Driven, Moving};
use das_herds::Mind;
use das_math::{DVec3, Random, Vec3};
use das_net::{Everywhere, announce, announce_to, name_of};
use das_place::{Place, Spot};
use das_server::{Arrived, Depart, Here, Route, all_inside};
use farreach_shared::{Jump, Noise, Note, Pilot, Star, fly, noise, why};

/// Seconds between asking for it and being gone.
const CHARGE: f32 = 4.0;
/// Metres above the ring of rocks where ships come out.
const ABOVE: f64 = 420.0;

/// Whether this is the second star. Any other name is the first.
pub fn is_ember(world: &World) -> bool {
    let here = world.only::<Here>().map_or(0, |who| world.get_or_default::<Here>(who).name);
    name_of("ember") == Ok(here)
}

/// Somebody at a helm wants to go.
pub fn ask(world: &mut World, player: Entity) {
    let Some((ship, _)) = fly::flies(world, player) else { return };
    // The same key stops it.
    if world.remove::<Jump>(ship).is_some() {
        return;
    }
    let to = world.view::<&Route>().filter(|(_, route)| route.open).map(|(_, route)| route.to).min();
    let why = match to {
        None => why::NO_STAR,
        Some(_) if !is_in_space(world, ship) => why::NOT_FREE,
        Some(to) => {
            world.insert(ship, Jump { to, left: CHARGE, spare: 0 });
            return;
        }
    };
    announce_to(world, player, Note { why });
}

fn is_in_space(world: &World, ship: Entity) -> bool {
    world.get::<Spot>(ship).is_some_and(|spot| world.has::<Space>(spot.place))
}

pub fn jump(world: &mut World, seconds: f32) {
    let jumping: Vec<(Entity, Jump)> = world.view::<&Jump>().map(|(ship, jump)| (ship, *jump)).collect();
    for (ship, jump) in jumping {
        let flown =
            world.view::<&Pilot>().any(|(who, _)| fly::flies(world, who).is_some_and(|(s, _)| s == ship));
        let open = world.view::<&Route>().any(|(_, route)| route.open && route.to == jump.to);
        if !flown || !open || !is_in_space(world, ship) {
            world.remove::<Jump>(ship);
        } else if jump.left > seconds {
            world.insert(ship, Jump { left: jump.left - seconds, ..jump });
        } else {
            world.remove::<Jump>(ship);
            if let Some(spot) = world.get::<Spot>(ship).copied() {
                announce(world, spot, 600.0, Entity::NONE, Noise { what: noise::JUMPED, loud: 2.0 });
            }
            world.tell(Depart { what: ship, to: jump.to, with: Vec::new() });
        }
    }
    show_the_way(world);
}

/// Tells everyone where they are, and where they could go.
fn show_the_way(world: &mut World) {
    let here = world.only::<Here>().map_or(0, |who| world.get_or_default::<Here>(who).name);
    let to = world.view::<&Route>().filter(|(_, route)| route.open).map(|(_, route)| route.to).min();
    let now = Star { here, to: to.unwrap_or(0) };
    match world.only::<Star>() {
        Some(star) if world.get_or_default::<Star>(star) == now => {}
        Some(star) => _ = world.insert(star, now),
        None if here != 0 => _ = world.spawn((now, Everywhere {})),
        None => {}
    }
}

/// A ship is here, or back.
pub fn arrive(world: &mut World, what: &Arrived) {
    let Some((_, ship)) = what.party.all.first().copied() else { return };
    let tick = world.tick;
    for (_, who) in &what.party.all {
        if let Some(mut loose) = world.get_mut::<Loose>(*who) {
            loose.since = what.party.tick(loose.since);
        }
        if let Some(mut charges) = world.get_mut::<Charges>(*who) {
            charges.ready = what.party.tick(charges.ready);
        }
        if let Some(mut moving) = world.get_mut::<Moving>(*who) {
            moving.asleep_since = what.party.tick(moving.asleep_since);
        }
        if let Some(mut mind) = world.get_mut::<Mind>(*who) {
            mind.until = what.party.tick(mind.until);
        }
    }
    let space = world.only::<Space>().unwrap_or(Entity::NONE);
    let turn = world.get_or_default::<Spot>(ship).turn;
    let mut random = Random::for_each_of(77, u64::from(tick), ship.to_bits());
    let ships: Vec<DVec3> = world
        .view::<(&Driven, &Spot)>()
        .filter(|(who, (_, spot))| *who != ship && spot.place == space)
        .map(|(_, (_, spot))| spot.at)
        .collect();
    let mut at = DVec3::ZERO;
    for _ in 0..40 {
        let aside = |random: &mut Random| f64::from(random.between(-260.0, 260.0));
        at = DVec3::new(aside(&mut random), ABOVE + aside(&mut random) * 0.2, aside(&mut random));
        if ships.iter().all(|other| other.distance(at) > 90.0) {
            break;
        }
    }
    let spot = Spot { at, turn, place: space };
    world.insert(ship, spot);
    if let Some(mut place) = world.get_mut::<Place>(ship) {
        (place.velocity, place.spin) = (Vec3::ZERO, Vec3::ZERO);
    }
    if let Some(mut driven) = world.get_mut::<Driven>(ship) {
        *driven = Driven::default();
    }
    announce(world, spot, 600.0, Entity::NONE, Noise { what: noise::JUMPED, loud: 2.0 });
    if what.is_back {
        let crew: Vec<Entity> =
            all_inside(world, ship).into_iter().filter(|who| world.has::<Pilot>(*who)).collect();
        crew.into_iter().for_each(|who| announce_to(world, who, Note { why: why::CAME_BACK }));
    }
}
