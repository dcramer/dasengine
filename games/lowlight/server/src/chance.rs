//! What is another in each match: where both sides begin, where there is ore, which lamps still burn, and which doors people
//! welded shut before they ran. All of it follows from one number, so that a match can be played again.

use crate::{ANY, builds, settings, station, welds};
use das_combat::Health;
use das_entity::{Entity, World};
use das_game::Shape;
use das_math::{Quat, Random, Vec3};
use das_physics::Collider;
use das_place::Spot;
use das_placing::{Placed, PlacingRules};
use lowlight_shared::{
    InRoom, Match, Player, Weld, Well,
    litter::{self, Hazard},
    map::{self, Doorway, Fixture, Start},
};
use std::sync::LazyLock;

das_entity::component! {
    /// A lamp or a door that is only there for this match.
    pub struct ThisMatch {
        spare: u32 = 0,
    }
}

/// The room in the middle of the station.
const HUB: u32 = 3;
/// Harm that an old weld takes. A new one takes less.
const HOLDS: f32 = 4200.0;
/// So far from both homes no way is shut at the beginning, in metres.
const FREE: f32 = 24.0;

/// Up to so many on each side, a match begins closer together.
const FEW: u32 = 8;

pub fn few(world: &World) -> bool {
    settings(world).each_side <= FEW
}

/// Where a match begins.
pub fn start(world: &World, random: &mut Random) -> &'static Start {
    match settings(world).start {
        ANY => {
            let all: Vec<_> = map::starts(few(world)).collect();
            all[random.below(all.len() as u32) as usize]
        }
        start => map::start(start),
    }
}

fn near(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn spot_of(door: &Doorway, place: Entity) -> Spot {
    Spot {
        at: door.at.wide(),
        turn: Quat::around(Vec3::Y, door.quarters * std::f32::consts::FRAC_PI_2),
        place,
    }
}

/// The rules for what depends on where both sides live.
static RULES: LazyLock<PlacingRules> = LazyLock::new(|| {
    PlacingRules::read(include_str!("../secret.rules"))
        .unwrap_or_else(|error| panic!("secret.rules, {error}"))
});

/// The rooms with ore, and the doors that are welded shut.
pub fn secrets(start: &Start, closed: &[usize], number: u64) -> Result<(Vec<u32>, Vec<Doorway>), String> {
    let whose =
        |at: [f32; 2]| if near(at, start.wardens.at) < near(at, start.brood.at) { "ours" } else { "theirs" };
    let mut spots = Vec::new();
    for (room, number) in map::ROOMS.iter().zip(1..) {
        let [x, z] = room.well;
        let mut spot =
            das_placing::Spot::new(Vec3::new(x, 0.0, z), &["room", whose(room.well), &litter::tag(number)]);
        if number == start.wardens.room || number == start.brood.room {
            spot.tags.push("home".to_owned());
        }
        if number == HUB {
            spot.tags.push("hub".to_owned());
        }
        spot.number = number;
        spots.push(spot);
    }
    let doorways = map::doorways();
    let blast = map::blast_door();
    for (index, door) in doorways.iter().enumerate() {
        let at = [door.at.x, door.at.z];
        let far = near(at, [0.0, 0.0]);
        let place = if far < 24.0 {
            "hub"
        } else if far > 56.0 {
            "outer"
        } else {
            "ring"
        };
        let mut spot =
            das_placing::Spot::new(door.at, &["doorway", whose(at), place, &litter::tag(door.room)]);
        if near(at, start.wardens.at) < FREE
            || near(at, start.brood.at) < FREE
            || door.at.distance(blast.at) < 6.0
        {
            spot.tags.push("near-home".to_owned());
        }
        spot.number = index as u32;
        spots.push(spot);
    }
    let allows = |placed: &Placed| {
        let shut = placed.of("sealed-door").map(|spot| doorways[spot.number as usize].space);
        map::joined(&closed.iter().copied().chain(shut).collect::<Vec<_>>())
    };
    let placed = RULES.solve(number, &spots, &allows)?;
    let mut ore: Vec<u32> = placed.of("ore").map(|spot| spot.number).collect();
    ore.sort_unstable();
    Ok((ore, placed.of("sealed-door").map(|spot| doorways[spot.number as usize]).collect()))
}

/// What lies about: a number for the whole match, which everybody may know.
pub fn litter(world: &World) -> u32 {
    if settings(world).start == 0 {
        return 0;
    }
    1 + Random::for_each_of(84, u64::from(world.tick), 0).below(1 << 20)
}

/// Everything that is dangerous in this match.
pub fn hazards(world: &World) -> Vec<Hazard> {
    world.derived_before::<Hazards>().map_or_else(Vec::new, |all| all.1.clone())
}

/// Cables and fires hurt whoever stands in them, but never kill.
pub fn hurt(world: &mut World, seconds: f32) {
    let number = world.view::<&Match>().next().map_or(0, |(_, game)| game.litter);
    if number == 0 {
        return;
    }
    let all = world.derived::<Hazards>();
    let tick = world.tick;
    world.each::<(&Player, &Spot, &mut Health)>(|_, (_, spot, mut health)| {
        let at = spot.at.narrow();
        let near = |hazard: &&Hazard| {
            (hazard.at - at).along_plane(Vec3::Y).length() < Hazard::NEAR && at.y < 1.5 && hazard.is_on(tick)
        };
        if health.now > Hazard::LEAVES
            && let Some(hazard) = all.1.iter().find(near)
        {
            health.now = (health.now - hazard.harm() * seconds).max(Hazard::LEAVES);
        }
    });
}

/// Those of the match with this number.
#[derive(Default)]
pub struct Hazards(u32, Vec<Hazard>);

impl das_entity::Derived for Hazards {
    fn refresh(&mut self, world: &World) {
        let number = world.view::<&Match>().next().map_or(0, |(_, game)| game.litter);
        if self.0 != number {
            *self = Self(number, litter::litter(number).hazards);
        }
    }
}

/// Makes the station ready for a new match.
pub fn deal(world: &mut World, start: &Start, number: u32, random: &mut Random) {
    let place = station(world);
    let litter = litter::litter(number);
    let old: Vec<Entity> = world.view::<&ThisMatch>().map(|(who, _)| who).collect();
    for who in old {
        for leaf in das_doors::leaves(world, who) {
            world.despawn(leaf);
        }
        world.despawn(who);
    }
    let old: Vec<Entity> = world.view::<&Well>().map(|(who, _)| who).collect();
    old.into_iter().for_each(|who| {
        world.despawn(who);
    });
    // The small station of tests is always the same.
    let varies = settings(world).start != 0;
    let everywhere = || ((1..=map::ROOMS.len() as u32).collect(), Vec::new());
    let secret = u64::from(random.below(1 << 30));
    // PlacingRules that cannot be kept never stop a match. A test looks for them.
    let (rooms, shut) = if varies {
        secrets(start, &litter.closed, secret).unwrap_or_else(|_| everywhere())
    } else {
        everywhere()
    };
    for room in rooms {
        let [x, z] = map::ROOMS[room as usize - 1].well;
        world.spawn((Spot { at: Vec3::new(x, 0.0, z).wide(), place, ..Spot::default() }, Well { room }));
    }
    for piece in &litter.pieces {
        let turn = Quat::around(Vec3::Y, piece.quarters * std::f32::consts::FRAC_PI_2);
        let collider = Collider { size: piece.size, form: piece.form, ..Collider::default() };
        let shape = Shape { size: piece.size, ..piece.look };
        world.spawn((Spot { at: piece.at.wide(), turn, place }, collider, shape, ThisMatch::default()));
    }
    for mut light in map::lights() {
        // What shines by itself or marks a way always does. Of the rest some have failed since, and some were mended.
        if varies
            && !light.own
            && !light.backup
            && matches!(light.fixture, Fixture::Ceiling | Fixture::Cable(_))
        {
            if light.works && random.chance(0.16) {
                light.works = random.chance(0.4);
                light.flicker = 0.8;
            } else if !light.works && random.chance(0.25) {
                light.works = true;
            }
        }
        builds::hang_up(world, place, &light);
    }
    if !varies {
        return;
    }
    for door in shut {
        let who = world
            .view::<(&das_doors::Door, &Spot)>()
            .find(|(_, (_, spot))| spot.at.narrow().distance(door.at) < 1.0)
            .map(|(who, _)| who);
        let who = who.unwrap_or_else(|| {
            let who = das_doors::spawn(world, spot_of(&door, place), Vec3::new(door.wide, door.high, 0.16));
            world.insert(who, InRoom { room: door.room, ..InRoom::default() });
            world.insert(who, ThisMatch::default());
            who
        });
        let weld = Weld {
            done: 1.0,
            shut: true,
            old: true,
            holds: HOLDS,
            left: 1.0,
            rests: 100.0,
            ..Weld::default()
        };
        welds::finish(world, who, weld);
    }
}
