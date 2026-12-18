//! Finds what touches what.

use crate::{Mass, solve::Contact, solve::Point};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_physics::{Collider, Near, Patch, Placed, Space, What, layer, patch};
use das_place::{Place, Spot, between};

/// Whose shape something is, seen from the place where the question is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Owner {
    /// Something with a mass.
    Loose(Entity),
    /// Something that no force moves: a wall, or a lift.
    Fixed(Entity),
    /// Someone who walks. Gives way, but moves by other rules.
    Walker(Entity),
    /// In another place around this one.
    Outside(Entity),
    /// Loose inside something else, which is none of our business.
    Inside,
}

pub fn owner(world: &World, thing: Entity, place: Entity) -> Owner {
    if thing == place {
        // The hull around us does not move, seen from inside.
        return Owner::Fixed(Entity::NONE);
    }
    let mut now = thing;
    for _ in 0..16 {
        let Some(spot) = world.get::<Spot>(now) else { return Owner::Outside(thing) };
        let heavy = world.has::<Mass>(now);
        if spot.place == place {
            let walks = now == thing && world.get::<Collider>(now).is_some_and(|c| c.layers == layer::BODY);
            return match heavy {
                true => Owner::Loose(now),
                false if walks => Owner::Walker(now),
                false => Owner::Fixed(now),
            };
        }
        if heavy {
            return Owner::Inside;
        }
        if spot.place.is_none() {
            break;
        }
        now = spot.place;
    }
    Owner::Outside(thing)
}

/// How something moves that no force moves: velocity and spin, and the point that this is for.
pub fn carried(world: &World, owner: Owner, place: Entity) -> Option<(Vec3, Vec3, DVec3)> {
    match owner {
        Owner::Fixed(entity) => {
            let moving = world.get::<Place>(entity)?;
            let still = moving.velocity == Vec3::ZERO && moving.spin == Vec3::ZERO;
            (!still).then_some((moving.velocity, moving.spin, world.get::<Spot>(entity)?.at))
        }
        Owner::Outside(entity) => {
            let spot = world.get::<Spot>(entity)?;
            let frame = between(world, spot.place, place);
            Some((frame.velocity_at(spot.at), frame.spin, frame.point(spot.at)))
        }
        _ => None,
    }
}

/// Two shapes that touch.
pub struct Meeting {
    pub other: Entity,
    pub owner: Owner,
    pub patch: Patch,
    /// How large it is where it is round. 0 if it is not.
    pub round: f32,
    /// What the points of the patch are measured from.
    pub origin: DVec3,
}

/// Everything that one loose thing touches, or will touch before it `comes` so many metres further. Leaves out the
/// loose things that have `seen` it already.
pub fn meetings(
    world: &World,
    space: &Space,
    (who, spot): (Entity, &Spot),
    comes: f32,
    seen: &dyn Fn(Entity) -> bool,
    out: &mut Vec<Meeting>,
) {
    let margin = 0.01 + comes;
    let is_place = world.has::<Place>(who);
    let what = What::layers(layer::SOLID | layer::BODY);
    let what = if is_place { what } else { what.but(who) };
    let mut own: Vec<Placed> = Vec::new();
    let near: Near;
    let mut owners: Vec<Owner> = Vec::new();
    if is_place {
        near = space.near(world, spot, space.reach_of(who) as f32 + margin, what);
        owners.extend(near.things().iter().map(|(thing, _)| owner(world, *thing, spot.place)));
        let solid =
            |thing| world.get::<Collider>(thing).is_none_or(|collider| collider.layers & layer::SOLID != 0);
        let all = near.things().iter().zip(&owners);
        let hull = all.filter(|((thing, _), owner)| **owner == Owner::Loose(who) && solid(*thing));
        own.extend(hull.map(|((_, placed), _)| *placed));
    } else {
        let Some(placed) = world.get::<Collider>(who).map(|collider| Placed {
            form: das_physics::Form::of(collider),
            at: spot.turn.turn(collider.middle),
            turn: spot.turn,
        }) else {
            return;
        };
        near = space.near(world, spot, placed.at.length() + placed.form.reach() + margin, what);
        own.push(placed);
    }
    let first = out.len();
    // Most of what is around a large hull is far from all of its parts.
    let whole = own.iter().fold(None, |whole: Option<(Vec3, Vec3)>, shape| {
        let reach = shape.form.reach() + margin;
        let reach = Vec3::new(reach, reach, reach);
        let (low, high) = (shape.at - reach, shape.at + reach);
        Some(whole.map_or((low, high), |(a, b)| (a.min(low), b.max(high))))
    });
    let far = |placed: &Placed| {
        whole.is_none_or(|(low, high)| {
            let off = placed.at - placed.at.max(low).min(high);
            let reach = placed.form.reach();
            off.length_squared() > reach * reach
        })
    };
    for (index, (thing, placed)) in near.things().iter().enumerate() {
        if far(placed) {
            continue;
        }
        let owner = owners.get(index).copied().unwrap_or_else(|| owner(world, *thing, spot.place));
        let skip = match owner {
            Owner::Inside => true,
            Owner::Loose(other) => other == who || seen(other),
            _ => false,
        };
        if skip {
            continue;
        }
        for shape in &own {
            let reach = shape.form.reach() + placed.form.reach() + margin;
            if (shape.at - placed.at).length_squared() > reach * reach {
                continue;
            }
            if let Some(patch) = patch(shape, placed, margin) {
                let round = shape.form.roundness().max(placed.form.roundness());
                out.push(Meeting { other: *thing, owner, patch, round, origin: near.origin() });
            }
        }
    }
    for shape in &own {
        near.on_ground(shape, margin, |place, patch| {
            let owner = owner(world, place, spot.place);
            let own_ground = matches!(owner, Owner::Loose(other) if other == who || seen(other));
            if owner != Owner::Inside && !own_ground {
                let round = shape.form.roundness();
                out.push(Meeting { other: place, owner, patch, round, origin: near.origin() });
            }
        });
    }
    // A flying mountain has no shapes of its own, so whatever is around it is laid on its ground.
    if is_place && near.has_ground(who) && !cfg!(fault = "land_flies_through_everything") {
        for ((thing, placed), owner) in near.things().iter().zip(&owners) {
            let skip = match *owner {
                Owner::Inside => true,
                Owner::Loose(other) => other == who || seen(other),
                _ => false,
            };
            if !skip {
                near.on_ground_of(who, placed, margin, |patch| {
                    let round = placed.form.roundness();
                    let (patch, origin) = (patch.flipped(), near.origin());
                    out.push(Meeting { other: *thing, owner: *owner, patch, round, origin });
                });
            }
        }
        near.ground_on_ground(who, margin, |place, patch| {
            let owner = owner(world, place, spot.place);
            let known = matches!(owner, Owner::Loose(other) if other == who || seen(other));
            if owner != Owner::Inside && !known {
                out.push(Meeting { other: place, owner, patch, round: 0.0, origin: near.origin() });
            }
        });
    }
    forget_seams(out, first);
}

/// A floor made of many pieces has edges inside it, and nothing may trip over those. An edge that lies in the
/// plane of another piece's flat side is such a seam.
fn forget_seams(all: &mut Vec<Meeting>, first: usize) {
    let is_still = |meeting: &Meeting| !matches!(meeting.owner, Owner::Loose(_));
    let hidden: Vec<bool> = all[first..]
        .iter()
        .map(|edge| {
            is_still(edge)
                && all[first..].iter().any(|flat| {
                    let (up, on) = (flat.patch.normal, flat.patch.points()[0]);
                    is_still(flat)
                        && flat.patch.points().len() >= 3
                        && edge.patch.normal.dot(up).abs() < 0.99
                        && edge.patch.points().iter().all(|(at, _)| (*at - on.0).dot(up) < 0.006 + on.1.abs())
                })
        })
        .collect();
    let mut index = 0;
    all.retain(|_| {
        index += 1;
        index <= first || !hidden[index - 1 - first]
    });
}

/// Makes a contact from a meeting, with arms from the middles of both.
pub fn contact(meeting: &Meeting, a: (usize, DVec3), b: (usize, DVec3), rough: f32, bounce: f32) -> Contact {
    let found = meeting.patch.points();
    let mut contact = Contact::new(a.0, b.0, meeting.patch.normal);
    for (point, (at, apart)) in contact.points.iter_mut().zip(found) {
        let at = meeting.origin + at.wide();
        *point = Point::new((at - a.1).narrow(), (at - b.1).narrow(), *apart);
    }
    (contact.friction, contact.bounce, contact.count) = (rough, bounce, found.len());
    // Half a hundredth of its radius, as a rubber ball on concrete. A flat patch does not roll.
    contact.rolls = if found.len() < 3 { meeting.round * 0.005 } else { 0.0 };
    contact
}
