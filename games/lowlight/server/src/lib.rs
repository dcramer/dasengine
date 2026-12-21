//! What is true in Lowlight, and only the server knows.

pub mod bots;
pub mod builds;
pub mod chance;
pub mod fair;
pub mod helps;
pub mod mishaps;
mod orders;
mod people;
mod sight;
mod squads;
mod studies;
mod welds;

pub use studies::harm;

use das_combat::{Died, Health, Hurt, Side, Weapon};
use das_doors::Door;
use das_entity::{Entity, World, component};
use das_game::{Shape, Surroundings};
use das_math::{DVec3, Quat, Vec3};
use das_net::{Everywhere, announce};
use das_paths::Walkable;
use das_physics::Collider;
use das_place::{Place, Spot};
use das_server::{Account, Rules};
use lowlight_shared::{
    BROOD, Building, FAILS_AFTER, Fell, Given, InRoom, Lowlight, Match, Player, Score, Team, View, WARDENS,
    enemy, kinds, map, overseer_eye, side_of, stage, wells_held,
};

component! {
    /// What a host may change about a match, also while it runs.
    pub struct Settings {
        /// Bots fill each side up to this many.
        each_side: u32 = 8,
        /// How well bots aim, from 0 to 1.
        skill: f32 = 0.55,
        /// Ore a side starts with.
        ore: f32 = 20.0,
        /// Seconds before someone who fell comes back.
        back_after: f32 = 9.0,
        /// Seconds between two matches.
        pause: f32 = 20.0,
        /// Makes everything about money this much quicker.
        pace: f32 = 1.0,
        /// Minutes until everything that was built gets weaker and weaker.
        wears_after: f32 = 18.0,
        /// Which of [`map::STARTS`] a match begins at. [`ANY`] for one that nobody can foresee.
        start: u32 = ANY,
    }

    /// The station itself.
    pub struct Station {}
}

/// See [`Settings::start`].
pub const ANY: u32 = u32::MAX;

pub struct LowlightRules;

pub fn station(world: &World) -> Entity {
    world.only::<Station>().unwrap_or(Entity::NONE)
}

pub fn settings(world: &World) -> Settings {
    world.only::<Settings>().map_or(Settings::default(), |entity| world.get_or_default(entity))
}

pub fn team(world: &World, side: u32) -> Option<(Entity, Team)> {
    world.view::<&Team>().find(|(_, team)| team.side == side).map(|(entity, team)| (entity, *team))
}

/// Pays if the side can. Says whether it could.
fn pay(world: &mut World, side: u32, ore: f32) -> bool {
    let Some((entity, team)) = team(world, side) else { return false };
    if team.ore < ore {
        return false;
    }
    if ore > 0.0
        && let Some(mut team) = world.get_mut::<Team>(entity)
    {
        team.ore -= ore;
    }
    true
}

impl Rules for LowlightRules {
    type Game = Lowlight;
    const REACH: f32 = 120.0;

    fn start(world: &mut World) {
        das_paths::register(world);
        world.register::<Settings>();
        world.register::<Station>();
        das_sight::register(world);
        world.register::<bots::Bot>();
        world.register::<squads::Plan>();
        world.register::<sight::Noted>();
        world.register::<chance::ThisMatch>();
        world.register_derived::<chance::Hazards>();
        world.register::<squads::Follows>();
        world.register::<people::Came>();
        world.register::<people::Fought>();
        world.register::<people::Seated>();
        arm_all(world);
        world.spawn((Match::default(), Settings::default(), Everywhere {}));
        for side in [WARDENS, BROOD] {
            world.spawn((Team { side, ..Team::default() }, Everywhere {}));
        }
        let edge = kinds::EDGE;
        let area = Walkable {
            low: Vec3::new(-edge, -0.5, -edge),
            high: Vec3::new(edge, 9.9, edge),
            radius: 0.4,
            ..Walkable::default()
        };
        // More than on Earth. With 9.81 everybody hangs in the air for a second, which feels like floating.
        let gravity = Vec3::new(0.0, -13.5, 0.0);
        // All light comes from lamps and through the windows, and the air is damp.
        let air = Surroundings {
            // Through the windows one sees that the wheel turns: the planet, the sun and the stars go by in a quarter of an hour.
            sun: Vec3::new(1.0, 0.20, 0.0),
            sun_color: Vec3::new(1.0, 0.90, 0.76),
            sun_strength: 5.0,
            stars: 1.0,
            spin: Vec3::new(0.0, 0.4, 0.0),
            // Below the plane of its rings, which are then seen from the side that the sun shines on.
            globe: Vec3::new(-0.80, -0.24, 0.62),
            globe_size: 27.0,
            // Saturn. The ice that the station ran into came out of its rings.
            globe_color: Vec3::new(0.70, 0.56, 0.36),
            globe_air: Vec3::new(0.85, 0.72, 0.48),
            globe_bands: 1.0,
            globe_rings: 1.0,
            sky_strength: 0.010,
            above: Vec3::new(0.3, 0.45, 0.6),
            horizon: Vec3::new(0.3, 0.4, 0.5),
            ground: Vec3::new(0.2, 0.25, 0.3),
            haze: 0.0036,
            haze_low: 0.005,
            haze_outside: 0.0,
            haze_color: Vec3::new(0.75, 0.88, 1.0),
            // An eye that gets used to everything makes every room the same grey.
            darkest: 0.05,
            brightest: 1.5,
            adapts: 0.5,
            ..Surroundings::default()
        };
        let place =
            world.spawn((Spot::default(), Place { gravity, ..Place::default() }, area, Station {}, air));
        let at = |at: Vec3| Spot { at: at.wide(), place, ..Spot::default() };
        for piece in lowlight_shared::litter::fixed() {
            let collider = Collider { size: piece.size, form: piece.form, ..Collider::default() };
            let turn = Quat::around(Vec3::Y, piece.quarters * std::f32::consts::FRAC_PI_2);
            world.spawn((Spot { turn, ..at(piece.at) }, collider, Shape { size: piece.size, ..piece.look }));
        }
        for door in map::doors() {
            let turn = Quat::around(Vec3::Y, door.quarters * std::f32::consts::FRAC_PI_2);
            let size = Vec3::new(door.wide, door.high, 0.16);
            let who = das_doors::spawn(world, Spot { turn, ..at(door.at) }, size);
            world.insert(who, InRoom { room: door.room, ..InRoom::default() });
        }
        begin(world);
    }

    fn join(world: &mut World, _: Account) -> Entity {
        // Whoever comes to a station with only bots sees a match from its beginning, and at a place that depends on when
        // they came.
        let alone = !world.view::<&Player>().any(|(who, _)| !world.has::<bots::Bot>(who));
        if alone && settings(world).start == ANY {
            begin(world);
            world.each::<&mut Match>(|_, mut game| game.stage = stage::WAITS);
        }
        people::join(world, None)
    }

    fn leave(world: &mut World, player: Entity) {
        people::forget(world, player);
    }

    fn answer(world: &World, words: &[String]) -> Result<String, String> {
        match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            ["map"] => Ok(fair::check(world, 1)?.told()),
            ["map", start] => {
                let start = start.parse().map_err(|_| format!("{start} is no number of a start"))?;
                Ok(fair::check(world, start)?.told())
            }
            // Such as rifle, or rifle.Weapon.damage.
            ["kind", which] => kinds::KINDS.as_ref()?.why(which),
            _ => Err("you can ask for: map, map START, kind NAME".to_owned()),
        }
    }

    fn tick(world: &mut World, seconds: f32) {
        // A new version of the program may have other weapons than the world it took over.
        if world.derived_before::<Armed>().is_none() {
            arm_all(world);
        }
        if world.view::<&Match>().any(|(_, game)| game.stage == stage::WAITS) {
            orders::obey(world);
            sight::look(world);
            people::fill_up(world);
            das_place::move_places(world, seconds);
            return;
        }
        bots::act(world, seconds);
        orders::obey(world);
        sight::look(world);
        sight::scout(world);
        builds::work(world, seconds);
        helps::work(world);
        mishaps::work(world, seconds);
        chance::hurt(world, seconds);
        welds::work(world, seconds);
        welds::lock(world);
        doors(world, seconds);
        das_combat::resolve(world, seconds);
        judge(world);
        fail(world);
        lose(world);
        das_combat::apply(world);
        for died in world.hear::<Died>() {
            fall(world, &died);
        }
        people::hatch(world);
        people::come_back(world);
        builds::earn(world, seconds);
        studies::advance(world);
        bots::oversee(world);
        referee(world);
        people::fill_up(world);
        das_place::move_places(world, seconds);
        das_combat::remember(world);
    }

    /// Between two matches.
    fn may_end_now(world: &World) -> bool {
        world
            .only::<Match>()
            .is_none_or(|entity| world.get_or_default::<Match>(entity).stage != stage::PLAYING)
    }

    fn eye(world: &World, player: Entity) -> Option<Spot> {
        let oversees = world.get::<Player>(player)?.oversees;
        let view = world.get::<View>(player).filter(|_| oversees);
        view.map(|view| overseer_eye(view, station(world))).or_else(|| world.get::<Spot>(player).copied())
    }

    fn may_know(world: &World, player: Entity, thing: Entity) -> bool {
        sight::may_know(world, player, thing)
    }

    /// A side shares what it sees.
    fn knows_like(world: &World, player: Entity) -> Option<u32> {
        Some(side_of(world, player))
    }
}

/// Doors open for everyone who lives, also for the other side. Without power somebody has to push.
fn doors(world: &mut World, seconds: f32) {
    let powered = builds::powered(world);
    // Lamps follow the power, however it came or went.
    builds::light_up(world);
    world.each::<(&mut Door, &InRoom)>(|_, (mut door, of)| {
        if door.powered != powered[of.room as usize] {
            door.powered = powered[of.room as usize];
        }
    });
    let people = world.view::<(&Player, &Health)>().filter(|(_, (player, _))| !player.oversees);
    let people: Vec<_> = people.map(|(who, _)| who).collect();
    das_doors::advance(world, &people, seconds);
}

/// Something that is built already, for tests.
pub fn place_for_test(world: &mut World, kind: u32, side: u32, at: DVec3) -> Entity {
    builds::place(world, kind, side, at, 0.0, 1.0)
}

/// A door that is welded already, for tests.
pub fn weld_for_test(world: &mut World, door: Entity, weld: lowlight_shared::Weld) {
    welds::finish(world, door, weld);
}

/// A new match with the same players.
pub fn begin(world: &mut World) {
    let sided = world.view::<(&Side, Option<&Player>)>();
    let all: Vec<_> = sided.filter(|(_, (_, player))| player.is_none()).map(|(entity, _)| entity).collect();
    for entity in all {
        world.despawn(entity);
    }
    let given: Vec<_> = world.view::<&Given>().map(|(who, _)| who).collect();
    for who in given {
        world.despawn(who);
    }
    let ore = settings(world).ore;
    let mut random = das_math::Random::for_each_of(81, u64::from(world.tick), 0);
    let start = chance::start(world, &mut random);
    let (wardens, brood) = (start.wardens, start.brood);
    world.each::<&mut Team>(|_, mut team| {
        *team = Team { side: team.side, ore, home: start.home(team.side).room, ..Team::default() };
    });
    let first = [
        (kinds::CORE, WARDENS, wardens.at, wardens.faces()),
        (kinds::PUMP, WARDENS, map::ROOMS[wardens.room as usize - 1].well, 0.0),
        (kinds::HEART, BROOD, brood.at, 0.0),
        (kinds::ROOT, BROOD, map::ROOMS[brood.room as usize - 1].well, 0.0),
        (kinds::WOMB, BROOD, brood.beside, 0.0),
        (kinds::SUPPLY, WARDENS, wardens.beside, 0.0),
    ];
    for (kind, side, [x, z], turn) in first {
        builds::place(world, kind, side, DVec3::new(f64::from(x), 0.0, f64::from(z)), turn, 1.0);
    }
    for (index, room) in map::ROOMS.iter().enumerate() {
        // The wardens' own room and the hub have power from the start. Everything else has to be won from the dark.
        let room_number = index as u32 + 1;
        let done = if room_number == wardens.room || room_number == 3 { 1.0 } else { 0.0 };
        let [x, z] = room.power;
        let turn = room.faces * std::f32::consts::FRAC_PI_2;
        builds::place(world, kinds::POWER, WARDENS, DVec3::new(f64::from(x), 0.0, f64::from(z)), turn, done);
    }
    mishaps::begin(world);
    let teams: Vec<_> = world.view::<&Team>().map(|(team, _)| team).collect();
    for team in teams {
        world.insert(team, squads::Plan::default());
    }
    let welded: Vec<_> = world.view::<&lowlight_shared::Weld>().map(|(door, _)| door).collect();
    welded.into_iter().for_each(|door| welds::open(world, door));
    // The number is sent to everybody, so it does not come from what decides where both sides live.
    let litter = chance::litter(world);
    chance::deal(world, start, litter, &mut random);
    welds::shut_the_den(world);
    builds::light_up(world);
    let players: Vec<_> = world.view::<&Player>().map(|(player, _)| player).collect();
    for player in players {
        people::reset(world, player);
    }
    let tick = world.tick;
    let near = u32::from(chance::few(world));
    let wears_from = tick + (settings(world).wears_after * 3600.0) as u32;
    world.each::<&mut Match>(|_, mut game| {
        *game = Match {
            stage: stage::PLAYING,
            since: tick,
            number: game.number + 1,
            wears_from,
            litter,
            near,
            ..Match::default()
        };
    });
}

/// Somebody has pressed Start: from now on time counts.
pub fn start_it(world: &mut World) {
    let (tick, wears) = (world.tick, (settings(world).wears_after * 3600.0) as u32);
    let mut starts = false;
    world.each::<&mut Match>(|_, mut game| {
        if game.stage == stage::WAITS {
            (game.stage, game.since, game.wears_from) = (stage::PLAYING, tick, tick + wears);
            starts = true;
        }
    });
    if starts {
        mishaps::begin(world);
    }
}

/// The game's own say about each hurt: a torch builds what is not done yet.
fn judge(world: &mut World) {
    let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
    // Twice as weak after three minutes, three times after six.
    // Slowly at first. After 15 minutes more, nothing stands for long.
    let late = world.tick.saturating_sub(game.wears_from) as f32 / (3.0 * 3600.0);
    let worn = 1.0 + late + late * late;
    for mut hurt in world.hear::<Hurt>() {
        if welds::struck(world, &hurt) {
            continue;
        }
        if hurt.amount > 0.0 {
            hurt.amount *= studies::harm(world, hurt.by, hurt.who);
            studies::drink(world, hurt.by, hurt.who, hurt.amount);
        }
        let building = world.get::<Building>(hurt.who).copied();
        if let Some(building) = building {
            if hurt.amount < 0.0 && building.done < 1.0 {
                builds::help(world, hurt.who, -hurt.amount);
                continue;
            }
            // A plan that nobody has worked on is only an idea.
            if building.done == 0.0 {
                continue;
            }
            hurt.amount = if hurt.amount > 0.0 { hurt.amount * worn } else { hurt.amount / worn };
        }
        world.tell(hurt);
        bots::notice(world, hurt.who, hurt.by);
    }
}

/// A match in which nobody gets through to the other's home still has to end. Whoever holds more of the station wins it.
fn fail(world: &mut World) {
    let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
    let from = game.wears_from + FAILS_AFTER;
    if game.stage == stage::OVER || world.tick < from || !world.tick.is_multiple_of(60) {
        return;
    }
    let [wardens, brood] = wells_held(world);
    let homes: Vec<Hurt> = world
        .view::<(&Building, &Side, &Health)>()
        .filter(|(_, (building, ..))| matches!(building.kind, kinds::CORE | kinds::HEART))
        .map(|(who, (_, side, health))| {
            let behind = if side.number == WARDENS { wardens < brood } else { brood < wardens };
            // Gone in four minutes, or in five.
            let part = if behind { 1.0 / 240.0 } else { 1.0 / 300.0 };
            Hurt { who, by: Entity::NONE, weapon: 0, amount: (health.most + health.most_armour) * part }
        })
        .collect();
    homes.into_iter().for_each(|hurt| world.tell(hurt));
}

/// Nobody should ever get out of the station. Whoever does must not drift away for ever: they die, and come back.
fn lose(world: &mut World) {
    let lost: Vec<Hurt> = world
        .view::<(&Player, &Spot, &Health)>()
        .filter(|(_, (_, spot, _))| spot.at.length() > LOST)
        .map(|(who, (.., health))| Hurt {
            who,
            by: Entity::NONE,
            weapon: 0,
            amount: health.now + health.armour + 1.0,
        })
        .collect();
    lost.into_iter().for_each(|hurt| world.tell(hurt));
}

/// Metres from the middle of the station. The hull ends long before.
const LOST: f64 = 170.0;

/// Somebody or something has no health left.
fn fall(world: &mut World, died: &Died) {
    let Some(spot) = world.get::<Spot>(died.who).copied() else { return };
    let side = side_of(world, died.who);
    let building = world.get::<Building>(died.who).copied();
    let velocity = world.get_or_default::<das_movement::Walker>(died.who).velocity;
    let kind = building
        .map_or_else(|| world.get_or_default::<Player>(died.who).kind, |building| building.kind + 100);
    let (who, by, weapon) = (died.who, died.by, died.weapon);
    let fell = Fell { who, by, velocity, kind, weapon, turn: spot.turn, spare: 0 };
    announce(world, spot, 150.0, Entity::NONE, fell);
    let worth = match building {
        Some(building) => kinds::plan(building.kind).map_or(0.0, |plan| plan.cost * 0.3),
        None => 1.5 + kinds::body(kind).cost * 0.25,
    };
    if side_of(world, by) == enemy(side) {
        people::reward(world, by, worth, building.is_none());
    }
    if building.is_some_and(|building| matches!(building.kind, kinds::CORE | kinds::HEART)) {
        world.each::<&mut Match>(|_, mut game| game.at = spot.at);
    }
    squads::mourn(world, side, building.is_some());
    if building.is_some() {
        builds::ruin(world, died.who);
    } else {
        people::fall(world, died.who);
    }
}

/// Decides who has won, and starts the next match.
fn referee(world: &mut World) {
    let Some(entity) = world.only::<Match>() else { return };
    let game = world.get_or_default::<Match>(entity);
    if game.stage == stage::OVER {
        if world.tick >= game.next_at {
            people::even_out(world);
            begin(world);
        }
        return;
    }
    let mut lives = [0, 0];
    for (_, (building, side)) in world.view::<(&Building, &Side)>() {
        if building.done >= 1.0 && matches!(building.kind, kinds::CORE | kinds::HEART) {
            lives[(side.number as usize - 1).min(1)] += 1;
        }
    }
    world.each::<&mut Team>(|_, mut team| {
        let count = lives[(team.side as usize - 1).min(1)];
        if team.lives != count {
            team.lives = count;
        }
    });
    let winner = match lives {
        [0, 0] => {
            // Both in the same moment. Then whoever fought better.
            let kills = [WARDENS, BROOD].map(|side| {
                world.view::<&Score>().filter(|(_, s)| s.side == side).map(|(_, s)| s.kills).sum::<u32>()
            });
            if kills[0] >= kills[1] { WARDENS } else { BROOD }
        }
        [0, _] => BROOD,
        [_, 0] => WARDENS,
        _ => return,
    };
    let judged = people::judged(world, winner, game.since);
    world.tell(judged);
    let since = world.tick;
    let next = since + (settings(world).pause * 60.0) as u32;
    if let Some(mut game) = world.get_mut::<Match>(entity) {
        (game.stage, game.winner, game.since) = (stage::OVER, winner, since);
        game.next_at = next;
    }
}

/// Whether a body of this size fits somewhere, feet first.
fn fits(world: &mut World, at: DVec3, turn: Quat, size: Vec3) -> bool {
    let space = world.derived::<das_physics::Space>();
    lowlight_shared::building::fits(world, &space, at, turn, size, station(world))
}

/// Says that this program has put its weapons into the world. It is not saved, and not registered, or it would be there
/// before anyone looks.
#[derive(Default)]
struct Armed;

impl das_entity::Derived for Armed {
    fn refresh(&mut self, _: &World) {}
}

/// Every weapon of the text is one thing in the world.
fn arm_all(world: &mut World) {
    let arms = kinds::KINDS.as_ref().map(|_| &*kinds::ARMS).unwrap_or_else(|wrong| panic!("{wrong}"));
    for arm in arms {
        let known = world.view::<&Weapon>().find(|(_, weapon)| weapon.number == arm.weapon.number);
        match known.map(|(entity, weapon)| (entity, *weapon)) {
            Some((entity, weapon)) if weapon != arm.weapon => drop(world.insert(entity, arm.weapon)),
            Some(_) => {}
            None => drop(world.spawn((arm.weapon, Everywhere {}))),
        }
    }
    world.set_derived(Armed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_world_gets_the_weapons_of_the_text() {
        let mut world = World::new();
        LowlightRules::start(&mut world);
        let count = world.view::<&Weapon>().count();
        let (first, weapon) =
            world.view::<&Weapon>().map(|(entity, weapon)| (entity, *weapon)).next().unwrap();
        world.insert(first, Weapon { damage: 1.0, ..weapon });
        arm_all(&mut world);
        assert_eq!(world.get::<Weapon>(first), Some(&weapon));
        assert_eq!(world.view::<&Weapon>().count(), count, "no weapon is there twice");
    }
}
