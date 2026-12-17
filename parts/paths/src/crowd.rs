//! People who make way for each other.

use crate::Goal;
use das_entity::{Entity, World, ask_few};
use das_math::{Quat, Vec3};
use das_movement::{Legs, Walker, Wish};
use das_place::Spot;
use std::collections::BTreeMap;

/// Metres. Nobody looks further ahead.
const SIGHT: f32 = 5.0;
/// Of so many others, the nearest, somebody takes care.
const MOST: usize = 10;
/// Seconds. A bump that is further away does not matter yet.
const SOON: f32 = 3.0;
/// Metres that people like to keep between their shoulders.
const ROOM: f32 = 0.12;
/// Radians to the left or right of where they want to go, and what part of their pace.
const TURNS: [f32; 11] = [0.0, -0.25, 0.25, -0.5, 0.5, -0.8, 0.8, -1.15, 1.15, -1.6, 1.6];
const PACES: [f32; 3] = [1.0, 0.65, 0.3];

struct Body {
    who: Entity,
    at: Vec3,
    moves: Vec3,
    radius: f32,
}

/// Changes each wish a little, so that people walk around each other and around everybody else with legs, and slow down where
/// it is tight. Whoever is stuck for a moment squeezes through. Call it between [`follow`](crate::follow) and `das_movement::walk_all`.
///
/// Everyone does half of what it takes to avoid a bump, and rather to their own right. After "Reciprocal Velocity
/// Obstacles", van den Berg, Lin and Manocha, 2008.
pub fn make_way(world: &World, wishes: &mut [(Entity, Wish)]) {
    if cfg!(fault = "nobody_makes_way") {
        return;
    }
    let mut cells: BTreeMap<(Entity, [i32; 3]), Vec<Body>> = BTreeMap::new();
    for (who, (spot, walker, legs)) in world.view::<(&Spot, &Walker, &Legs)>() {
        let at = spot.at.narrow();
        let body = Body { who, at, moves: walker.velocity, radius: legs.radius };
        cells.entry((spot.place, cell(at))).or_default().push(body);
    }
    let new = ask_few(wishes, |(who, wish)| change(world, &cells, *who, wish));
    for ((_, wish), new) in wishes.iter_mut().zip(new) {
        (wish.right, wish.ahead) = new.unwrap_or((wish.right, wish.ahead));
    }
}

fn cell(at: Vec3) -> [i32; 3] {
    at.to_array().map(|at| (at / SIGHT).floor() as i32)
}

fn change(
    world: &World,
    cells: &BTreeMap<(Entity, [i32; 3]), Vec<Body>>,
    who: Entity,
    wish: &Wish,
) -> Option<(f32, f32)> {
    let (spot, legs) = (world.get::<Spot>(who)?, world.get::<Legs>(who)?);
    let own = world.get::<Walker>(who)?.velocity;
    let pace = if wish.run { legs.run } else { legs.walk };
    let wanted = Vec3::new(wish.right, 0.0, -wish.ahead);
    if wanted.length() * pace < 0.05 {
        return None;
    }
    let (at, up) = (spot.at.narrow(), spot.turn.up());
    let middle = cell(at);
    let mut near: Vec<(f32, &Body)> = Vec::new();
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                let key = (spot.place, [middle[0] + x, middle[1] + y, middle[2] + z]);
                for body in cells.get(&key).into_iter().flatten() {
                    let apart = body.at - at;
                    // Whoever is on another floor is in nobody's way.
                    if body.who != who && apart.length() < SIGHT && apart.dot(up).abs() < legs.height {
                        near.push((apart.length_squared(), body));
                    }
                }
            }
        }
    }
    if near.is_empty() {
        return None;
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.who.cmp(&b.1.who)));
    near.truncate(MOST);
    // Whoever gets no further squeezes through.
    let stuck = world.get::<Goal>(who).map_or(0.0, |goal| goal.stuck);
    let squeeze = ((stuck - 0.4) * 2.0).clamp(0.0, 1.0);
    let (room, part) = (ROOM * (1.0 - squeeze), 1.0 - squeeze * 0.27);
    let cost = |inside: Vec3| {
        let moves = spot.turn.turn(inside) * pace;
        let soonest = near.iter().map(|(_, body)| {
            // As if the other one did the other half.
            let passes = (moves * 2.0 - own - body.moves).along_plane(up);
            bump((body.at - at).along_plane(up), passes, (legs.radius + body.radius) * part + room)
        });
        let soonest = soonest.fold(f32::MAX, f32::min);
        let hurry = if soonest < SOON { (SOON - soonest) / (soonest + 0.15) } else { 0.0 };
        (inside - wanted).length() * pace + hurry * 0.7
    };
    let mut best = (cost(Vec3::ZERO) + 0.2, Vec3::ZERO);
    for pace in PACES {
        for turn in TURNS {
            let inside = Quat::around(Vec3::Y, turn).turn(wanted) * pace;
            // Two who meet head-on both go to their right, and not both to the same side.
            let cost = cost(inside) + if turn > 0.0 { 0.12 } else { 0.0 };
            if cost < best.0 {
                best = (cost, inside);
            }
        }
    }
    Some((best.1.x, -best.1.z))
}

/// Seconds until two circles touch, one at `apart` from the other, which moves towards it with `passes`.
fn bump(apart: Vec3, passes: Vec3, reach: f32) -> f32 {
    let gap = apart.length_squared() - reach * reach;
    let nearer = apart.dot(passes);
    if nearer <= 0.0 {
        return f32::MAX;
    }
    if gap <= 0.0 {
        return 0.0;
    }
    let speed = passes.length_squared();
    let under = nearer * nearer - speed * gap;
    if under < 0.0 { f32::MAX } else { gap / (nearer + under.sqrt()) }
}
