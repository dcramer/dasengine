//! Farreach on the server alone.

use das_entity::{Entity, World};
use das_forces::Driven;
use das_game::new_world;
use das_machines::{Machine, Machines, Part, prepare};
use das_math::{DVec3, Quat, Vec3};
use das_place::{Place, Spot, seen_from};
use das_residents::{Doing, Resident};
use das_server::{Host, link};
use farreach_server::{FarreachRules, skiff, station};
use farreach_shared::{
    Farreach, Input, Pilot, button, fly, kinds,
    tale::{Crew, ROUTINES},
};

fn ship_of(world: &World) -> Entity {
    world.view::<(&Machine, &Driven)>().map(|(ship, _)| ship).next().expect("there is a ship")
}

#[test]
fn the_plans_hold_together() {
    for (plan, name) in [(skiff(), "skiff"), (station(), "station")] {
        let mut world = new_world::<Farreach>();
        for (name, kind) in farreach_server::kinds_by_name() {
            assert!(!name.is_empty());
            world.spawn(kind);
        }
        let machine = plan.found(&mut world, Spot::default(), Place::default(), [0; 3], false);
        prepare(&mut world);
        // Taking one part away and nothing else must not make anything fall off.
        let ids: Vec<u32> = plan.parts.iter().map(|part| part.id).collect();
        for id in ids.iter().step_by(17) {
            let mut one = new_world::<Farreach>();
            for kind in farreach_server::kinds_by_name().into_values() {
                one.spawn(kind);
            }
            let machine = plan.found(&mut one, Spot::default(), Place::default(), [0; 3], false);
            prepare(&mut one);
            let loose = das_machines::remove(&mut one, machine, &[*id]);
            let parts: usize = loose.iter().map(|piece| one.list::<Part>(*piece).len()).sum();
            assert!(parts < 8, "without part {id} of the {name}, {parts} parts fall off");
        }
        let built = world.derived::<Machines>();
        let built = built.of(machine).unwrap();
        println!(
            "{name}: {} parts, {:.0} kg, from {:?} to {:?}, power {:?}",
            ids.len(),
            built.kilograms,
            built.low,
            built.high,
            fly::power(built)
        );
    }
}

#[test]
fn nothing_moves_until_somebody_does() {
    let mut host = Host::<FarreachRules>::new();
    (0..60).for_each(|_| host.step());
    // By entity: the order of a view changes when something gets a component.
    let spots = |world: &World| -> std::collections::BTreeMap<Entity, Spot> {
        // The crew and the rangers have work to do, and so do the works.
        let carried: Vec<Entity> = world.view::<&das_machines::Arm>().map(|(_, arm)| arm.head).collect();
        let still = world.view::<&Spot>();
        let still = still.filter(|(who, _)| {
            !world.has::<Crew>(*who) && !world.has::<Resident>(*who) && !carried.contains(who)
        });
        still.map(|(who, spot)| (who, *spot)).collect()
    };
    let before = spots(&host.world);
    (0..600).for_each(|_| host.step());
    let after = spots(&host.world);
    assert_eq!(before.len(), after.len(), "something broke by itself");
    for ((who, a), (same, b)) in before.iter().zip(&after) {
        assert_eq!(who, same, "something else is there now");
        assert!(a.at.distance(b.at) < 0.02 && a.place == b.place, "{who} moved: {a:?} {b:?}");
    }
}

/// A pilot who flies without a network in between.
struct Flight {
    host: Host<FarreachRules>,
    player: Entity,
    ship: Entity,
}

impl Flight {
    fn new() -> Self {
        let mut host = Host::<FarreachRules>::new();
        let (server, _end) = link();
        host.connect(server);
        host.step();
        let ship = ship_of(&host.world);
        let player = farreach_server::someone(&mut host.world, ship, DVec3::new(0.0, 0.5, -3.0), Vec3::ZERO);
        host.step();
        Self { host, player, ship }
    }

    fn act(&mut self, input: Input, ticks: u32) {
        for _ in 0..ticks {
            // Straight into the rules, as the host does it for players.
            let seconds = 1.0 / 60.0;
            <Farreach as das_game::Game>::act(&mut self.host.world, self.player, &input, seconds);
            self.host.step();
        }
    }

    fn at(&self) -> DVec3 {
        seen_from(&self.host.world, self.host.world.get::<Spot>(self.ship).unwrap(), Entity::NONE).0
    }
}

#[test]
fn a_pilot_flies_away_turns_and_stops() {
    let mut flight = Flight::new();
    flight.act(Input { buttons: button::USE, ..Input::default() }, 1);
    assert!(!flight.host.world.get::<Pilot>(flight.player).unwrap().helm.is_none(), "no helm in reach");
    let start = flight.at();
    flight.act(Input { ahead: 1.0, ..Input::default() }, 300);
    let gone = flight.at() - start;
    assert!(gone.z < -40.0 && gone.x.abs() < 1.0 && gone.y.abs() < 1.0, "straight ahead: {gone:?}");
    // Looks left by 60 degrees, and the ship follows.
    flight.act(Input { look_left: 1.05 / 30.0, ..Input::default() }, 30);
    flight.act(Input::default(), 1000);
    let world = &flight.host.world;
    let ahead = world.get::<Spot>(flight.ship).unwrap().turn.forward();
    let wanted = Quat::around(Vec3::Y, 1.05).forward();
    assert!(ahead.dot(wanted) > 0.995, "it looks to {ahead:?}, and not to {wanted:?}");
    let (driven, place) =
        (world.get::<Driven>(flight.ship).unwrap(), world.get::<Place>(flight.ship).unwrap());
    assert!(driven.velocity.length() < 0.2 && place.spin.length() < 0.02, "{driven:?} {place:?}");
    assert_eq!(world.get::<Spot>(flight.player).unwrap().place, flight.ship);
}

#[test]
fn wings_carry_a_ship_where_there_is_air() {
    // What the engines push up at 60 metres a second and level, with and without wings.
    let lifts = |wings: bool| {
        let mut flight = Flight::new();
        let world = &mut flight.host.world;
        let moss = world.view::<&das_machines::Air>().max_by(|a, b| a.1.density.total_cmp(&b.1.density));
        let (moss, air) = moss.map(|(who, air)| (who, *air)).unwrap();
        if wings {
            let free: Vec<Part> = (-30_i16..30)
                .flat_map(|x| {
                    (-20_i16..20).map(move |z| Part { kind: kinds::WING, x, y: 1, z, ..Part::default() })
                })
                .collect();
            let count =
                free.iter().filter(|part| das_machines::build(world, flight.ship, **part).is_ok()).count();
            println!("{count} wings");
            assert!(count > 6);
        }
        let at = DVec3::new(0.0, f64::from(air.ground) + 120.0, 0.0);
        let velocity = Vec3::new(0.0, 0.0, -60.0);
        world.insert(flight.ship, Spot { at, place: moss, ..Spot::default() });
        world.get_mut::<Place>(flight.ship).unwrap().velocity = velocity;
        world.insert(flight.ship, Driven { velocity, ..Driven::default() });
        flight.act(Input { buttons: button::USE, ..Input::default() }, 1);
        assert!(!flight.host.world.get::<Pilot>(flight.player).unwrap().helm.is_none(), "no helm in reach");
        flight.act(Input { ahead: 0.6, ..Input::default() }, 90);
        let world = &flight.host.world;
        let (driven, spot) =
            (world.get::<Driven>(flight.ship).unwrap(), world.get::<Spot>(flight.ship).unwrap());
        println!("wings {wings}: {driven:?} at {:.1} m", spot.at.length() - f64::from(air.ground));
        let up = spot.turn.inverse().turn(driven.velocity).y;
        assert!(up.abs() < 0.5, "it climbs with {up} m/s");
        driven.force.y
    };
    let (without, with) = (lifts(false), lifts(true));
    assert!(without > 0.0 && with < without * 0.75, "{with} N with wings, and {without} N without");
}

#[test]
fn a_player_builds_a_lift_and_rides_it() {
    let mut flight = Flight::new();
    let world = &mut flight.host.world;
    let station = world.view::<&das_machines::Machine>().map(|(who, _)| who).find(|who| *who != flight.ship);
    let station = station.unwrap();
    // On a free spot of the deck. What is built there is one above it.
    let floor = world.list::<Part>(station).iter().filter(|part| part.kind == kinds::FLOOR).copied();
    let mut lift = None;
    for part in floor.collect::<Vec<_>>() {
        let on = Part { kind: kinds::PISTON, x: part.x + 1, y: part.y + 1, z: part.z + 1, ..Part::default() };
        if let Ok(id) = das_machines::build(world, station, on) {
            farreach_server::fit(world, station, id);
            let Some(arm) = das_machines::arm_of(world, station, id) else { continue };
            let head = world.get::<das_machines::Arm>(arm).unwrap().head;
            let floor = Part { kind: kinds::FLOOR, x: on.x - 1, y: on.y + 3, z: on.z - 1, ..Part::default() };
            // Not under a roof.
            let over = Part { y: on.y + 12, ..floor };
            if das_machines::can_build(world, station, &over) == Err(das_machines::Why::NothingToHold)
                && das_machines::build(world, head, floor).is_ok()
            {
                lift = Some((arm, head, on));
                break;
            }
        }
    }
    let (arm, head, on) = lift.expect("there is no free spot on the deck");
    // Somebody stands on it.
    let over = |x: f64, y: f64, z: f64| {
        DVec3::new(f64::from(on.x) + x, f64::from(on.y) + y, f64::from(on.z) + z) * 0.5
    };
    let rider = farreach_server::someone(world, head, over(0.5, 4.0, 0.5), Vec3::ZERO);
    flight.host.step();
    farreach_server::use_arm(&mut flight.host.world, arm);
    (0..360).for_each(|_| flight.host.step());
    let world = &flight.host.world;
    let far = das_machines::reach_of(world, arm).unwrap();
    assert!((far - 3.0).abs() < 0.03, "it is {far} m out");
    assert_eq!(world.get::<Spot>(rider).unwrap().place, head, "the rider fell off");
}

/// A day on the station takes 24 minutes. Everyone gets to their posts, and nobody falls off.
#[test]
fn the_crew_gets_to_its_posts() {
    let mut host = Host::<FarreachRules>::new();
    let crew: Vec<Entity> = host.world.view::<&Crew>().map(|(who, _)| who).collect();
    let mut done = std::collections::BTreeSet::new();
    let (mut there, mut all) = (0, 0);
    // From 8:00 until 21:00.
    for tick in 0..13 * 60 * 60 {
        host.step();
        if tick % 60 != 0 || tick < 40 * 60 {
            continue;
        }
        for who in &crew {
            let kind = host.world.get_or_default::<Doing>(*who).kind;
            let spot = host.world.get::<Spot>(*who).unwrap();
            assert!((spot.at.y - 0.5).abs() < 0.3, "{who} is at {:?}", spot.at);
            done.insert(ROUTINES.called(kind).to_owned());
            (there, all) = (there + usize::from(kind > 0), all + 1);
        }
    }
    let share = there as f32 / all as f32;
    println!("at a post for {:.0}% of the day: {done:?}", share * 100.0);
    assert!(["stores", "lookout", "bench", "rest"].iter().all(|name| done.contains(*name)), "{done:?}");
    assert!(share > 0.6, "{share}");
}

/// They walk over open land with a day of their own, upright and never in the water.
#[test]
fn rangers_get_from_lookout_to_lookout() {
    let mut host = Host::<FarreachRules>::new();
    let on_land = |world: &World, who: Entity| {
        world.get::<Spot>(who).is_some_and(|spot| world.has::<das_ground::Land>(spot.place))
    };
    let all: Vec<Entity> =
        host.world.view::<&Resident>().map(|(who, _)| who).filter(|who| on_land(&host.world, *who)).collect();
    assert_eq!(all.len(), 2);
    // Somebody watches one of them all the time, so that they really walk.
    let spot = *host.world.get::<Spot>(all[0]).unwrap();
    let watcher = host.world.spawn((spot, Pilot::default()));
    let mut posts = std::collections::BTreeSet::new();
    let (mut there, mut times) = (0, 0);
    for tick in 0..13 * 60 * 60 {
        host.step();
        let spot = *host.world.get::<Spot>(all[0]).unwrap();
        host.world.insert(watcher, spot);
        if tick % 60 != 0 {
            continue;
        }
        for who in &all {
            let (world, spot) = (&host.world, host.world.get::<Spot>(*who).unwrap());
            let up = das_place::up_at(world, spot.place, spot.at).unwrap();
            assert!(spot.turn.up().dot(up) > 0.98, "{who} leans over");
            assert!(das_physics::water_over(world, spot.place, spot.at).unwrap_or(0.0) < 1.2, "{who} swims");
            let doing = world.get_or_default::<Doing>(*who);
            posts.extend((doing.kind > 0).then_some((*who, doing.post)));
            (there, times) = (there + usize::from(doing.kind > 0), times + 1);
        }
    }
    println!(
        "at a lookout for {:.0}% of the day, {} times somewhere new",
        there as f32 / times as f32 * 100.0,
        posts.len()
    );
    for who in &all {
        assert!(posts.iter().filter(|(ranger, _)| ranger == who).count() >= 2, "{posts:?}");
    }
}

/// The works beside the station run by themselves, and nothing comes off.
#[test]
fn the_works_keep_going() {
    use das_machines::{Arm, reach_of};
    use farreach_server::works::Keeps;
    let mut game = Flight::new();
    let arms: Vec<Entity> = game.host.world.view::<(&Keeps, &Arm)>().map(|(arm, _)| arm).collect();
    assert_eq!(arms.len(), 7, "a wheel, four lifts, and two arms of the crane");
    let machines = game.host.world.view::<&Machine>().count();
    let mut most = vec![(f32::MAX, f32::MIN); arms.len()];
    for _ in 0..60 {
        game.act(Input::default(), 20);
        for (arm, (low, high)) in arms.iter().zip(&mut most) {
            let now = reach_of(&game.host.world, *arm).expect("it still holds its head");
            (*low, *high) = (low.min(now), high.max(now));
        }
    }
    println!("they went {most:.2?}");
    assert!(most.iter().all(|(low, high)| high - low > 1.0), "{most:?}");
    assert_eq!(game.host.world.view::<&Machine>().count(), machines, "something came off");
}
