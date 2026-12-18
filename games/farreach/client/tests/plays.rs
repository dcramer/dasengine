//! Plays Farreach as a browser would: walks aboard, flies, builds and breaks things, with a crew inside.

use das_entity::{Entity, Whole, World};
use das_forces::Driven;
use das_machines::{Arm, Machine, Part};
use das_math::{DVec3, Quat, Vec3, atan2};
use das_place::{Spot, seen_from};
use das_server::{Host, Rules};
use das_try::Play;
use farreach_client::FarreachView;
use farreach_server::{Away, FarreachRules};
use farreach_shared::{Pilot, fly, kinds};
use std::{collections::BTreeMap, io::Read as _};

type Farreach = Play<FarreachView, FarreachRules>;

fn ship_of(world: &World) -> Entity {
    world.view::<(&Machine, &Driven)>().map(|(ship, _)| ship).next().expect("there is a ship")
}

fn outside(world: &World, who: Entity) -> DVec3 {
    seen_from(world, world.get::<Spot>(who).unwrap(), Entity::NONE).0
}

/// Turns towards a point in the place that they are in, up and down as well.
fn look_at(game: &mut Farreach, seat: usize, at: DVec3) {
    let seat = &mut game.seats[seat];
    let eyes = farreach_shared::sight(seat.world(), seat.session.me).unwrap();
    let body = seat.spot();
    let way = body.turn.inverse().turn((at - eyes.at).narrow());
    let left = atan2(-way.x, -way.z);
    let flat = (way.x * way.x + way.z * way.z).sqrt();
    let pitch = seat.world().get::<das_movement::Walker>(seat.session.me).unwrap().pitch;
    let up = atan2(way.y, flat) - pitch;
    seat.turn(left, up);
}

fn walk_to(game: &mut Farreach, seat: usize, at: DVec3, near: f64) {
    game.seats[seat].hold(&["KeyW"]);
    game.until("they are there", 900, |game| {
        let eye = game.seats[seat].spot();
        look_at(game, seat, DVec3::new(at.x, eye.at.y + 1.65, at.z));
        let flat = DVec3::new(eye.at.x, at.y, eye.at.z);
        flat.distance(at) < near
    });
    game.seats[seat].hold(&[]);
}

/// Everyone on the deck of the ship, and the first one at the helm.
fn aboard(players: usize) -> (Farreach, Entity) {
    aboard_on(Host::new(), players)
}

fn aboard_on(host: Host<FarreachRules>, players: usize) -> (Farreach, Entity) {
    let mut game = Farreach::on(host, players);
    game.steps(90);
    let ship = ship_of(&game.host.world);
    for seat in 0..players {
        walk_to(&mut game, seat, DVec3::new(0.0, 0.5, -9.0), 0.4);
        game.seats[seat].hold(&["KeyW"]);
        game.until("they are aboard", 300, |game| game.seats[seat].spot().place == ship);
        game.seats[seat].hold(&[]);
        let z = if seat == 0 { -3.6 } else { 2.0 + seat as f64 };
        walk_to(&mut game, seat, DVec3::new(0.2 * seat as f64, 0.5, z), 0.3);
    }
    (game, ship)
}

#[test]
fn you_walk_aboard_and_fly_away_with_a_crew() {
    let (mut game, ship) = aboard(2);
    assert_eq!(game.seats[0].page.value("can-sit"), "1");
    game.seats[0].press("KeyF");
    game.steps(30);
    assert_eq!(game.seats[0].page.value("mode"), "flies");
    let walking = game.seats[0].session.corrections;
    let start = outside(&game.host.world, ship);
    game.seats[0].hold(&["KeyW"]);
    let mut late = 0.0_f64;
    for tick in 0..240 {
        if tick > 60 && tick < 120 {
            game.seats[0].turn(0.013, 0.0);
        }
        game.step();
        // How far the crew is from where the ship carries them.
        let spot = game.seats[1].spot();
        assert_eq!(spot.place, ship, "the crew fell off");
        late = late.max(spot.at.distance(DVec3::new(0.2, 0.5, 3.0)));
    }
    assert!(late < 0.6, "the crew slid by {late} m");
    let gone = outside(&game.host.world, ship).distance(start);
    assert!(gone > 60.0, "{gone} m");
    let speed: f32 = game.seats[0].page.value("speed").parse().unwrap();
    assert!(speed > 30.0, "{speed}");
    // The pilot's own browser knows where the ship will be.
    let pilot = game.seats[0].session.corrections;
    let (checked, wrong) = (pilot.checked - walking.checked, pilot.wrong - walking.wrong);
    println!("{wrong} of {checked} guesses at the helm were off, at worst by {} m", pilot.worst);
    assert!(wrong * 50 <= checked, "{pilot:?}");
    // And they can get up while it flies.
    game.seats[0].hold(&[]);
    game.seats[0].press("KeyF");
    game.steps(30);
    assert!(fly::flies(game.seats[0].world(), game.seats[0].session.me).is_none());
    walk_to(&mut game, 0, DVec3::new(0.0, 0.5, 4.0), 0.5);
    assert_eq!(game.seats[0].spot().place, ship);
}

#[test]
fn a_pilot_sees_the_ship_where_the_server_will_have_it() {
    let (mut game, ship) = aboard(1);
    game.seats[0].press("KeyF");
    game.steps(20);
    game.seats[0].hold(&["KeyW", "Space"]);
    // Where the server has the ship in each tick, and what the browser guessed for it.
    let mut guesses = Vec::new();
    let (mut worst, mut compared) = (0.0_f64, 0);
    for tick in 0..200 {
        if tick < 60 {
            game.seats[0].turn(0.009, -0.0045);
        }
        game.step();
        let seat = &game.seats[0];
        guesses.push((seat.world().tick + seat.world().ahead, outside(seat.world(), ship)));
        let now = game.host.world.tick;
        let truth = outside(&game.host.world, ship);
        for (_, guess) in guesses.iter().filter(|(tick, _)| *tick == now) {
            worst = worst.max(guess.distance(truth));
            compared += 1;
        }
        guesses.retain(|(tick, _)| *tick > now);
    }
    let speed = game.host.world.get::<Driven>(ship).unwrap().velocity.length();
    println!(
        "at {speed:.0} m/s the pilot's ship was off by at most {:.3} mm in {compared} ticks",
        worst * 1e3
    );
    assert!(compared > 150 && speed > 20.0 && worst < 0.05, "{worst} m in {compared} ticks");
}

#[test]
fn a_pilot_sees_a_ship_with_a_piston_and_a_rotor_where_the_server_will_have_it() {
    let (mut game, ship) = aboard(1);
    let mut heads = Vec::new();
    for kind in [kinds::PISTON, kinds::ROTOR] {
        let arm = with_arm(&mut game.host.world, ship, kind);
        let Arm { head, high, speed, low, .. } = *game.host.world.get::<Arm>(arm).unwrap();
        das_machines::send(&mut game.host.world, arm, if low < high { high } else { speed });
        heads.push(head);
    }
    game.steps(30);
    game.seats[0].press("KeyF");
    game.steps(20);
    game.seats[0].hold(&["KeyW", "Space"]);
    let mut guesses = Vec::new();
    let (mut worst, mut compared) = ([0.0_f64; 3], 0);
    for tick in 0..240 {
        if tick < 60 {
            game.seats[0].turn(0.009, -0.0045);
        }
        game.step();
        let all = |world: &World| [ship, heads[0], heads[1]].map(|who| outside(world, who));
        let world = game.seats[0].world();
        guesses.push((world.tick + world.ahead, all(world)));
        let now = game.host.world.tick;
        let truth = all(&game.host.world);
        for (_, guess) in guesses.iter().filter(|(tick, _)| *tick == now) {
            for i in 0..3 {
                worst[i] = worst[i].max(guess[i].distance(truth[i]));
            }
            compared += 1;
        }
        guesses.retain(|(tick, _)| *tick > now);
    }
    let driven = *game.host.world.get::<Driven>(ship).unwrap();
    let speed = driven.velocity.length();
    println!("at {speed:.0} m/s the ship and its two arms were off by {worst:.3?} m in {compared} ticks");
    assert!(!driven.held && compared > 150 && speed > 15.0);
    assert!(worst.iter().all(|worst| *worst < 0.05), "{worst:?}");
}

/// Builds an arm wherever there is room for it on top of a ship.
fn with_arm(world: &mut World, ship: Entity, kind: u16) -> Entity {
    let all: Vec<Part> = world.list::<Part>(ship).to_vec();
    let is_top =
        |part: &&Part| !all.iter().any(|other| (other.x, other.z) == (part.x, part.z) && other.y > part.y);
    let mut tops: Vec<Part> = all.iter().filter(is_top).copied().collect();
    // One at the bow and one at the stern, so that they do not reach each other.
    tops.sort_by_key(|part| if kind == kinds::PISTON { part.z } else { -part.z });
    for part in tops {
        for up in 1..5 {
            let new = Part { kind, y: part.y + up, id: 0, turn: 0, ..part };
            let Ok(id) = das_machines::build(world, ship, new) else { continue };
            if let Ok(Some(arm)) = das_machines::extend(world, ship, id) {
                return arm;
            }
            das_machines::remove(world, ship, &[id]);
        }
    }
    panic!("no room for an arm of kind {kind}");
}

#[test]
fn you_build_onto_the_ship_and_take_it_off_again() {
    let (mut game, ship) = aboard(1);
    let parts = |world: &World| world.list::<Part>(ship).len();
    let before = parts(&game.host.world);
    walk_to(&mut game, 0, DVec3::new(0.0, 0.5, 2.0), 0.3);
    // On the floor in front of them.
    look_at(&mut game, 0, DVec3::new(0.6, 0.5, -0.6));
    game.steps(3);
    let ghost = game.seats[0].scene.as_ref().unwrap().bodies.iter().any(|body| body.id == 1);
    assert!(ghost, "they see where it would go");
    game.seats[0].press("Mouse0");
    game.steps(40);
    assert_eq!(parts(&game.host.world), before + 1);
    assert_eq!(parts(game.seats[0].world()), before + 1, "the browser has heard of it");
    // It is there: another one goes on top. Then both go away.
    game.seats[0].press("Mouse0");
    game.steps(40);
    assert_eq!(parts(&game.host.world), before + 2);
    for _ in 0..2 {
        game.seats[0].press("Mouse2");
        game.steps(40);
    }
    assert_eq!(parts(&game.host.world), before);
    // Nothing goes where someone stands or where there is nothing to hold on to.
    game.seats[0].press("Digit3");
    look_at(&mut game, 0, DVec3::new(0.0, 0.5, 1.95));
    game.steps(3);
    game.seats[0].press("Mouse0");
    game.steps(20);
    assert_eq!(game.seats[0].page.value("note"), "Something is in the way");
    assert_eq!(parts(&game.host.world), before);
}

#[test]
fn charges_break_a_ship_and_all_of_it_can_be_shown() {
    let (mut game, ship) = aboard(2);
    let before = game.host.world.list::<Part>(ship).len();
    game.seats[1].press("Equal");
    for shot in 0..14 {
        let at = DVec3::new(if shot % 2 == 0 { 2.8 } else { -2.8 }, 1.5, -5.0 + f64::from(shot) * 0.7);
        look_at(&mut game, 1, at);
        game.steps(3);
        game.seats[1].press("Mouse0");
        game.steps(50);
    }
    let left = game.host.world.list::<Part>(ship).len();
    println!("{before} parts became {left}, in {} machines", game.host.world.view::<&Machine>().count());
    assert!(left + 20 < before, "{left} of {before} parts are left");
    game.steps(120);
    // Both sides agree on what is left.
    for seat in &game.seats {
        for (machine, parts) in game.host.world.lists::<Part>() {
            if seat.world().is_alive(machine) {
                assert_eq!(parts, seat.world().list::<Part>(machine), "{machine}");
            }
        }
    }
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_playing_in_a_test() {
    let mut game = Farreach::new(1);
    game.steps(120);
    let start = std::time::Instant::now();
    game.steps(600);
    let faster = 10.0 / start.elapsed().as_secs_f64();
    println!("server, browser and view together run {faster:.0} times as fast as real time");
    assert!(faster > 10.0, "{faster}");
}

const CINDER: f32 = 900.0;
const MOSS: f32 = 700.0;

/// The planet of this radius.
fn planet_of(world: &World, radius: f32) -> Entity {
    let mut lands = world.view::<&das_ground::Land>();
    lands.find(|(_, land)| land.radius == radius).expect("there is such a planet").0
}

/// Everyone on the planet, a few steps from the ship that waits there.
fn on_the_planet(players: usize, radius: f32) -> (Farreach, Entity) {
    let mut game = Farreach::new(players);
    game.steps(60);
    let planet = planet_of(&game.host.world, radius);
    let lands = game.host.world.derived::<das_ground::Lands>();
    let land = lands.of(planet).unwrap();
    for seat in 0..players {
        let at = land.first_surface(DVec3::new(18.0 + 3.0 * seat as f64, f64::from(radius), 4.0));
        let me = game.seats[seat].session.me;
        let spot = Spot { at: at + DVec3::new(0.0, 0.2, 0.0), place: planet, ..Spot::default() };
        game.host.world.insert(me, spot);
    }
    game.until("everyone sees all of the ground", 1500, |game| {
        game.seats.iter().all(|seat| seat.spot().place == planet && seat.view.sees_all_ground())
    });
    (game, planet)
}

#[test]
fn you_walk_and_dig_on_a_planet() {
    let (mut game, planet) = on_the_planet(2, CINDER);
    let walked = game.seats[0].session.corrections;
    // Around the small world for a while, over whatever comes.
    game.seats[0].hold(&["KeyW", "ShiftLeft"]);
    let start = game.seats[0].spot().at;
    let mut gaps = 0;
    for tick in 0..900 {
        if tick % 90 == 0 {
            game.seats[0].turn(if tick % 180 == 0 { -0.31 } else { 0.37 }, 0.0);
        }
        game.step();
        let seat = &game.seats[0];
        let lands = seat.world().derived_before::<das_ground::Lands>().unwrap();
        let height = lands.of(planet).unwrap().above_first(seat.spot().at);
        assert!((-6.0..9.0).contains(&height), "{height} m over the ground in tick {tick}");
        gaps += u32::from(seat.scene.as_ref().is_none_or(|scene| scene.bodies.is_empty()));
    }
    assert_eq!(gaps, 0, "the ground was gone from {gaps} pictures");
    let gone = game.seats[0].spot().at.distance(start);
    assert!(gone > 25.0, "{gone} m");
    let now = game.seats[0].session.corrections;
    let (checked, wrong) = (now.checked - walked.checked, now.wrong - walked.wrong);
    println!("{gone:.0} m on foot. {wrong} of {checked} guesses were off, at worst by {} m", now.worst);
    assert!(wrong * 50 <= checked, "{now:?}");
    game.seats[0].hold(&[]);
    game.steps(60);
    // Straight down, for as long as the button is held.
    game.seats[0].press("KeyG");
    let down = {
        let spot = game.seats[0].spot();
        spot.at - (spot.turn.up() * 4.0).wide() + (spot.turn.forward() * 0.3).wide()
    };
    look_at(&mut game, 0, down);
    let before = game.seats[0].spot().at.length();
    game.seats[0].hold(&["Mouse0"]);
    game.steps(200);
    game.seats[0].hold(&[]);
    game.steps(60);
    let deep = before - game.seats[0].spot().at.length();
    let haul = *game.host.world.get::<farreach_shared::Haul>(game.seats[0].session.me).unwrap();
    let much: f32 = haul.all().iter().map(|(_, much)| much).sum();
    println!("dug {deep:.1} m deep, with {haul:?}");
    assert!(deep > 4.0 && much > 20.0, "{deep} m deep, {haul:?}");
    assert!(game.seats[0].page.value("about").contains("m³"), "{}", game.seats[0].page.value("about"));
    // The other one hears of the same hole, and stands on the same ground.
    let place = game.seats[0].spot().at;
    let lands =
        |world: &World| world.derived_before::<das_ground::Lands>().unwrap().of(planet).unwrap().clone();
    let (server, theirs) = (lands(&game.host.world), lands(game.seats[1].world()));
    for i in 0..200 {
        let at = place + DVec3::new(f64::from(i % 7) - 3.0, f64::from(i % 5), f64::from(i / 40) - 2.0);
        let (a, b) =
            (das_physics::Ground::distance(&*server, at), das_physics::Ground::distance(&*theirs, at));
        assert_eq!(a.0.to_bits(), b.0.to_bits(), "at {at:?}: {} and {}", a.0, b.0);
    }
    assert!(server.version() > 1);
}

fn nearest_tree(shell: &das_ground::Shell, here: DVec3) -> das_ground::Grown {
    let recipe = shell.field().recipe();
    let is_tree = |grown: &das_ground::Grown| grown.strength(recipe).is_some();
    shell.nearest_that(here, 190.0, is_tree).expect("a tree within 190 m")
}

#[test]
fn a_drill_fells_a_tree_and_everyone_sees_it_fall() {
    let (mut game, planet) = on_the_planet(2, MOSS);
    let lands = |world: &World| world.derived_before::<das_ground::Lands>().unwrap();
    let shell = lands(&game.host.world).of(planet).unwrap().clone();
    let tree = nearest_tree(&shell, game.seats[0].spot().at);
    // Beside it, and the other one a little further away.
    let aside = tree.up.cross(Vec3::X).direction_or(Vec3::Z);
    for (seat, far) in [(0, 1.6), (1, 7.0)] {
        let who = game.seats[seat].session.me;
        let at = tree.foot + (aside * far + tree.up * 1.2).wide();
        let turn = das_math::Quat::between(Vec3::Y, tree.up);
        game.host.world.insert(who, Spot { at, turn, place: planet });
    }
    game.steps(90);
    let middle = tree.foot + (tree.up * 1.3).wide();
    look_at(&mut game, 0, middle);
    game.seats[0].press("KeyG");
    game.steps(3);
    look_at(&mut game, 0, middle);
    game.seats[0].hold(&["Mouse0"]);
    game.until("the tree is cut", 60, |game| game.host.world.view::<&das_ground::Fallen>().next().is_some());
    game.seats[0].hold(&[]);
    game.steps(60 * 6);
    let (trunk, _) = game.host.world.view::<&das_ground::Fallen>().next().unwrap();
    let theirs = game.seats[1].world();
    assert!(theirs.has::<das_ground::Fallen>(trunk), "the other player does not see it");
    for world in [&game.host.world, theirs] {
        let up = world.get::<Spot>(trunk).unwrap().turn.turn(Vec3::Y);
        println!("{:.2} of it still points up", up.dot(tree.up));
        assert!(up.dot(tree.up) < 0.6, "it should lie on the ground: {up:?}");
        assert!(lands(world).of(planet).unwrap().nearest_grown(tree.foot, 0.05).is_none(), "it still stands");
    }
}

#[test]
fn trees_grass_and_sea_are_there_on_the_green_planet() {
    let (mut game, planet) = on_the_planet(1, MOSS);
    game.steps(30);
    let scene = game.seats[0].scene.as_ref().expect("there is a picture");
    let (stands, grass): (Vec<_>, Vec<_>) =
        scene.copies.iter().partition(|copies| copies.kinds.iter().any(|kind| kind.casts));
    let trees: usize = stands.iter().map(|copies| copies.list.len()).sum();
    println!("{trees} trees, bushes and stones, {} squares of grass", grass.len());
    assert!(trees > 5000, "{trees}");
    assert!(grass.len() > 8, "{} squares of grass", grass.len());
    assert!(scene.sea.is_some_and(|sea| (0.0..40.0).contains(&sea.height)), "{:?}", scene.sea);
    assert!(scene.atmosphere.is_some_and(|air| (air.radius - MOSS).abs() < 1.0), "{:?}", scene.atmosphere);
    // Nobody walks through a trunk, and the browser knows that as well as the server.
    let shell = game.host.world.derived::<das_ground::Lands>().of(planet).unwrap().clone();
    let tree = nearest_tree(&shell, game.seats[0].spot().at);
    game.seats[0].hold(&["KeyW", "ShiftLeft"]);
    let start = game.seats[0].session.corrections;
    let mut closest = f64::MAX;
    let far = game.seats[0].spot().at.distance(tree.foot);
    // The landing is kept clear, so there is some way to go.
    for _ in 0..400 + (far * 20.0) as u32 {
        let up = game.seats[0].spot().turn.up();
        look_at(&mut game, 0, tree.foot + (up * 1.6).wide());
        game.step();
        let off = (game.seats[0].spot().at - tree.foot).narrow();
        closest = closest.min(f64::from(off.along_plane(tree.up).length()));
    }
    let now = game.seats[0].session.corrections;
    println!("{closest:.2} m from the middle of {tree:?}, {} guesses wrong", now.wrong - start.wrong);
    assert!((0.2..2.6).contains(&closest), "{closest} m from the middle of {tree:?}");
    assert!((now.wrong - start.wrong) * 50 <= now.checked - start.checked, "{now:?}");
}

#[test]
fn a_ship_lands_on_the_planet_and_you_step_out() {
    let (mut game, ship) = aboard(1);
    let planet = planet_of(&game.host.world, CINDER);
    game.seats[0].press("KeyF");
    game.steps(20);
    // Close to the ground, or it would take minutes. The rest is flown.
    let lands = game.host.world.derived::<das_ground::Lands>();
    let ground = lands.of(planet).unwrap().first_surface(DVec3::new(28.0, 900.0, -8.0));
    let high = ground + DVec3::new(0.0, 520.0, 0.0);
    let place = *game.host.world.get::<Spot>(planet).unwrap();
    game.host.world.insert(ship, Spot { at: place.at + high, place: place.place, ..Spot::default() });
    assert!(high.y > 900.0 + 460.0, "it starts outside");
    game.steps(30);
    game.seats[0].hold(&["KeyC"]);
    let mut entered = false;
    game.until("it is near the ground", 2400, |game| {
        let spot = game.host.world.get::<Spot>(ship).unwrap();
        entered |= spot.place == planet;
        let above = spot.at.distance(ground);
        let fast = game.host.world.get::<Driven>(ship).unwrap().velocity.length();
        // Brakes in time, as a pilot would.
        let brake = f64::from(fast * fast) / 6.0 + 4.0 > above;
        game.seats[0].hold(if brake && fast > 3.0 { &["Space"] } else { &["KeyC"] });
        entered && above < 2.5
    });
    game.seats[0].hold(&[]);
    game.steps(120);
    let parts = game.host.world.list::<Part>(ship).len();
    println!("landed with {parts} parts, at {:?}", game.host.world.get::<Spot>(ship).unwrap().at);
    game.seats[0].press("KeyF");
    game.steps(20);
    // Down the ramp at the back, or wherever the deck ends, until they stand on the planet.
    walk_to(&mut game, 0, DVec3::new(0.0, 0.5, 5.0), 0.6);
    game.seats[0].hold(&["KeyW"]);
    game.until("they are on the planet", 600, |game| {
        let me = game.seats[0].spot();
        if me.place == ship {
            look_at(game, 0, DVec3::new(0.0, me.at.y + 1.65, 40.0));
        }
        me.place == planet
    });
    game.seats[0].hold(&[]);
    game.steps(120);
    let walker = *game.host.world.get::<das_movement::Walker>(game.seats[0].session.me).unwrap();
    assert!(walker.air_time == 0.0, "they stand: {walker:?}");
    assert!(parts > 100, "{parts} parts are left");
}

/// A place on the sea of the green planet with this much water under it.
fn at_sea(world: &mut World, deep: f64) -> (Entity, DVec3) {
    let planet = planet_of(world, MOSS);
    let lands = world.derived::<das_ground::Lands>();
    let land = lands.of(planet).unwrap();
    let mut random = das_math::Random::new(5);
    for _ in 0..4000 {
        let way = Vec3::new(random.unit() - 0.5, random.unit() - 0.5, random.unit() - 0.5);
        let Some(way) = way.direction() else { continue };
        if f64::from(MOSS) - land.first_surface((way * MOSS).wide()).length() > deep {
            return (planet, (way * MOSS).wide());
        }
    }
    panic!("the sea is nowhere {deep} m deep");
}

#[test]
fn a_ship_floats_on_the_sea_and_you_swim_beside_it() {
    let (mut game, ship) = aboard(2);
    let (planet, at) = at_sea(&mut game.host.world, 12.0);
    let up = at.narrow().direction_or(Vec3::Y);
    let turn = Quat::between(Vec3::Y, up);
    game.host.world.insert(ship, Spot { at: at + (up * 8.0).wide(), turn, place: planet });
    // The second one is in the water close by.
    let swimmer = game.seats[1].session.me;
    let beside = at + turn.turn(Vec3::new(14.0, 1.0, 0.0)).wide();
    game.host.world.insert(swimmer, Spot { at: beside, turn, place: planet });
    game.steps(30);
    // A ship holds itself where it is, so it has to be flown down.
    game.seats[0].press("KeyF");
    game.steps(20);
    game.seats[0].hold(&["KeyC"]);
    game.steps(600);
    game.seats[0].hold(&[]);
    game.steps(300);
    let (ship_at, tilt) = {
        let spot = game.host.world.get::<Spot>(ship).unwrap();
        (spot.at.length() - f64::from(MOSS), spot.turn.up().dot(spot.at.narrow().direction_or(up)))
    };
    println!("the ship lies {ship_at:.2} m over the sea at {at:?}, upright by {tilt:.3}");
    assert!((-3.0..2.0).contains(&ship_at) && tilt > 0.98, "{ship_at} m, {tilt}");
    // Dry inside: whoever is aboard stands and does not swim.
    let aboard = game.seats[0].session.me;
    assert_eq!(das_movement::wet(&game.host.world, aboard), 0.0);
    let scene = game.seats[0].scene.as_ref().unwrap();
    assert!(scene.sea.is_some_and(|sea| sea.dry.is_some()), "{:?}", scene.sea);
    // Outside: the head is over the water, and swimming is guessed as well as walking.
    assert!((0.7..0.95).contains(&das_movement::wet(&game.host.world, swimmer)));
    let before = game.seats[1].session.corrections;
    let start = game.seats[1].spot().at;
    game.seats[1].hold(&["KeyW"]);
    game.steps(300);
    let after = game.seats[1].session.corrections;
    let gone = game.seats[1].spot().at.distance(start);
    println!(
        "swam {gone:.1} m, {} of {} guesses wrong",
        after.wrong - before.wrong,
        after.checked - before.checked
    );
    assert!(gone > 8.0, "{gone} m");
    assert!((after.wrong - before.wrong) * 50 <= after.checked - before.checked, "{after:?}");
}

#[test]
fn a_flying_ship_breaks_like_any_other() {
    let (mut game, ship) = aboard(1);
    game.seats[0].press("KeyF");
    game.steps(20);
    game.seats[0].hold(&["KeyW"]);
    game.steps(150);
    game.seats[0].hold(&[]);
    game.seats[0].press("KeyF");
    game.steps(30);
    let before = game.host.world.list::<Part>(ship).len();
    game.seats[0].press("Equal");
    look_at(&mut game, 0, DVec3::new(2.8, 1.5, -2.0));
    game.steps(3);
    game.seats[0].press("Mouse0");
    game.steps(30);
    let speed = game.host.world.get::<Driven>(ship).unwrap().velocity.length();
    let left = game.host.world.list::<Part>(ship).len();
    assert!(left < before, "{left} of {before} parts are left at {speed} m/s");
}

fn hauled(game: &Farreach, seat: usize) -> f32 {
    let haul = game.host.world.get::<farreach_shared::Haul>(game.seats[seat].session.me);
    haul.map_or(0.0, |haul| haul.all().iter().map(|(_, much)| much).sum())
}

/// The server ends, and another one goes on with what was kept, long after everyone had left.
fn next_week(game: &mut Farreach, whole: &mut Whole, players: usize) -> Farreach {
    whole.take(game.host.changes());
    let host = Host::<FarreachRules>::from_kept(whole, FarreachRules::VERSION).unwrap();
    assert_eq!(host.world.view::<&Pilot>().count(), 0, "somebody is still there");
    let mut game = Farreach::on(host, 0);
    game.steps(300);
    (0..players).for_each(|_| game.join());
    game.until("everyone is there again", 600, |game| {
        game.seats.iter().all(|seat| seat.scene.is_some() && seat.view.sees_all_ground())
    });
    game
}

#[test]
fn after_a_restart_holes_ships_and_people_are_where_they_were() {
    let (mut game, planet) = on_the_planet(2, CINDER);
    let mut whole = Whole::default();
    whole.take(game.host.changes());
    game.seats[0].press("KeyG");
    let spot = game.seats[0].spot();
    look_at(&mut game, 0, spot.at - (spot.turn.up() * 4.0).wide() + (spot.turn.forward() * 0.3).wide());
    game.seats[0].hold(&["Mouse0"]);
    game.steps(150);
    game.seats[0].hold(&[]);
    game.steps(60);
    let much = hauled(&game, 0);
    assert!(much > 10.0, "{much} m³");
    let bag = |game: &Farreach| {
        let me = game.seats[0].session.me;
        game.host.world.list::<das_items::Slot>(me).to_vec()
    };
    let before = bag(&game);
    assert!(before.iter().any(|slot| slot.count > 0), "drilling fills the bag as well");
    let people = [0, 1].map(|seat| game.seats[seat].spot());
    let deep = |game: &Farreach| {
        let lands = game.host.world.derived_before::<das_ground::Lands>().unwrap();
        let land = lands.of(planet).unwrap();
        [0.0, 1.0, 2.0, 3.0].map(|up| {
            let at = people[0].at + (people[0].turn.up() * up).wide();
            das_physics::Ground::distance(&**land, at).0.to_bits()
        })
    };
    let ship = ship_of(&game.host.world);
    let hull = |game: &Farreach| {
        let parts = game.host.world.list::<Part>(ship).len();
        (parts, *game.host.world.get::<Spot>(ship).unwrap())
    };
    let (hole, (parts, there)) = (deep(&game), hull(&game));

    let mut game = next_week(&mut game, &mut whole, 2);
    let (parts_now, there_now) = hull(&game);
    let moved = there.at.distance(there_now.at);
    println!("{} pieces kept. The ship moved {moved:.3} m. {much:.1} m³ in the bag", whole.pieces.len());
    assert!(deep(&game) == hole && parts == parts_now && there.place == there_now.place && moved < 0.5);
    assert_eq!(hauled(&game, 0).to_bits(), much.to_bits());
    assert_eq!(bag(&game), before);
    for (seat, before) in people.iter().enumerate() {
        let now = game.seats[seat].spot();
        assert_eq!(now.place, before.place);
        assert!(now.at.distance(before.at) < 0.3, "seat {seat}: {before:?}, and then {now:?}");
    }
    assert_eq!(game.host.world.view::<&Away>().count(), 0);

    // While they are away, somebody parks a stone where the second one stood. Better on the station than inside it.
    let block = das_physics::Collider { size: Vec3::new(3.0, 3.0, 3.0), ..Default::default() };
    game.seats.pop();
    game.step();
    game.host.world.spawn((people[1], block));
    let game = next_week(&mut game, &mut whole, 2);
    assert_eq!(game.seats[0].spot().place, planet);
    assert_ne!(game.seats[1].spot().place, planet);
}

#[test]
fn every_scan_that_a_planet_names_is_in_the_pack() {
    let (packed, mut file) = (std::fs::read("assets/nature.pack").unwrap(), Vec::new());
    flate2::read::GzDecoder::new(&packed[..]).read_to_end(&mut file).unwrap();
    let (pack, mut card) = (das_render::Pack::default(), das_render::NoCard::default());
    pack.ask_all();
    pack.more(&file).unwrap();
    while pack.take_one(&mut card).unwrap() {}
    assert!(pack.is_whole());
    let mut named = 0;
    for recipe in [farreach_shared::CINDER, farreach_shared::MOSS, farreach_shared::DRIFTER] {
        let looks = das_ground_view::Looks::read(recipe).unwrap().1;
        for shape in looks.imports.values().flat_map(|import| &import.shapes) {
            assert!(pack.kind(shape).is_some(), "there is no {shape}, only {}", pack.names().join(", "));
            named += 1;
        }
    }
    assert!(named > 5);
}

#[test]
fn herds_live_on_the_green_planet_and_run_from_a_charge() {
    use das_herds::{Animal, mood};
    let (mut game, _) = on_the_planet(1, MOSS);
    game.until("a herd is there", 1800, |game| game.host.world.view::<&Animal>().count() >= 5);
    let (one, there) = game.host.world.view::<(&Spot, &Animal)>().map(|(e, (s, _))| (e, *s)).next().unwrap();
    // Close enough to be seen, and too far to frighten anybody.
    let who = game.seats[0].session.me;
    let lands = game.host.world.derived::<das_ground::Lands>();
    let land = lands.of(there.place).unwrap().clone();
    let at = land.first_surface(there.at + DVec3::new(75.0, 0.0, 0.0));
    let turn = Quat::between(Vec3::Y, at.narrow().direction_or(Vec3::Y));
    game.host.world.insert(
        who,
        Spot { at: at + at.narrow().direction_or(Vec3::Y).wide() * 0.3, turn, place: there.place },
    );
    game.until("the browser shows it", 600, |game| {
        let Some(shown) = &game.seats[0].scene else { return false };
        shown.bodies.iter().any(|body| body.id == one.to_bits() && !body.bones.is_empty())
    });
    let scene = game.seats[0].scene.as_ref().expect("there is a picture");
    let worn = [1_u64 << 62, 1 << 63].map(|part| one.to_bits() ^ part);
    assert!(scene.items.iter().all(|item| !worn.contains(&item.id)), "an animal wears a space suit");
    assert!(scene.bones.iter().flatten().flatten().all(|v| v.is_finite()));
    das_herds::startle(&mut game.host.world, there.place, at, 160.0, &farreach_server::animals::KINDS);
    game.steps(30);
    let mood = |world: &World| world.get::<Animal>(one).map(|animal| animal.mood);
    assert_eq!(mood(&game.host.world), Some(mood::RUN));
    assert_eq!(mood(game.seats[0].world()), Some(mood::RUN), "the browser should know that it runs");
}

#[test]
fn a_charge_brings_down_a_flyer_for_everybody() {
    use das_birds::{Downed, Flushed, Wild};
    use farreach_shared::{FLYERS, roosts};
    let (mut game, planet) = on_the_planet(2, MOSS);
    let lands = game.host.world.derived::<das_ground::Lands>();
    let ground = |at| roosts(lands.of(planet).unwrap(), at);
    let who = game.seats[0].session.me;
    let mut shots = 0;
    while game.host.world.view::<&Downed>().count() == 0 {
        shots += 1;
        assert!(shots < 20, "nobody hits a flyer with 20 charges from 12 m away");
        let world = &mut game.host.world;
        let now = f64::from(world.tick) / 60.0;
        let wild = Wild { place: planet, kind: &FLYERS, now, sleep: 0.0, ground: &ground };
        let from = world.get::<Spot>(who).unwrap().at;
        let birds = wild.near(world, from, 500.0);
        let bird = birds.iter().find(|bird| bird.folded == 0.0).expect("flyers live here");
        let up = bird.at.narrow().direction_or(Vec3::Y);
        let eyes = Spot { at: bird.at - (up * 12.0).wide(), place: planet, turn: Quat::facing(up, Vec3::X) };
        assert!(
            farreach_server::animals::hit(world, &eyes, up * 100.0).is_some(),
            "the shot goes right through one"
        );
        farreach_server::animals::blast(world, &Spot { at: bird.at, ..eyes }, 4.0);
        game.steps(10);
    }
    let world = &mut game.host.world;
    let (body, there) = world.view::<(&Spot, &Downed)>().map(|(who, (spot, _))| (who, *spot)).next().unwrap();
    assert!(world.view::<&Flushed>().count() > 0, "the others fled");
    // Both come to look at it.
    for seat in &game.seats {
        let at = lands.of(planet).unwrap().first_surface(there.at + DVec3::new(25.0, 0.0, 0.0));
        let up = at.narrow().direction_or(Vec3::Y);
        let spot = Spot { at: at + (up * 0.3).wide(), turn: Quat::between(Vec3::Y, up), place: planet };
        world.insert(seat.session.me, spot);
    }
    game.steps(420);
    let fallen = *game.host.world.get::<Downed>(body).unwrap();
    assert!(fallen.lies, "it lies on the ground: {fallen:?}");
    for seat in &game.seats {
        assert_eq!(seat.world().get::<Downed>(body).expect("both know of it").bird, fallen.bird);
        let bodies = &seat.scene.as_ref().unwrap().bodies;
        assert!(bodies.iter().any(|body| body.id == fallen.bird), "it is shown");
    }
}

#[test]
fn a_player_tames_an_animal_and_rides_it() {
    use das_herds::{Animal, Tame};
    use das_movement::{Saddle, mount_of};
    let (mut game, _) = on_the_planet(1, MOSS);
    game.until("a herd is there", 1800, |game| game.host.world.view::<&Animal>().count() >= 5);
    game.steps(2);
    let world = &mut game.host.world;
    // Hunters carry nobody.
    let mut grazers = world.view::<(&Spot, &Animal)>().filter(|(_, (_, animal))| animal.kind == 0);
    let (one, there) = grazers.next().map(|(e, (s, _))| (e, *s)).unwrap();
    drop(grazers);
    let up = there.at.narrow().direction_or(Vec3::Y);
    let who = game.seats[0].session.me;
    let beside = there.at + (there.turn.right() * 1.3 + up * 0.3).wide();
    world.insert(who, Spot { at: beside, turn: there.turn, place: there.place });
    game.until("the browser sees the saddle", 300, |game| game.seats[0].world().has::<Saddle>(one));
    game.seats[0].press("KeyF");
    game.until("they sit on it", 60, |game| mount_of(&game.host.world, who).is_some());
    let mount = mount_of(&game.host.world, who).unwrap();
    game.steps(20);
    assert_eq!(game.host.world.get::<Tame>(mount).map(|tame| tame.by), Some(who));
    assert_eq!(mount_of(game.seats[0].world(), who), Some(mount), "the browser knows it too");
    let from = game.host.world.get::<Spot>(mount).unwrap().at;
    let before = game.seats[0].session.corrections;
    game.seats[0].hold(&["KeyW"]);
    game.steps(240);
    game.seats[0].hold(&[]);
    let now = game.seats[0].session.corrections;
    let (wrong, checked) = (now.wrong - before.wrong, now.checked - before.checked);
    println!("{wrong} of {checked} guesses wrong while riding");
    assert!(checked > 50 && wrong * 20 <= checked, "{wrong} of {checked} guesses were wrong");
    let at = |world: &World, who| world.get::<Spot>(who).unwrap().at;
    let gone = at(&game.host.world, mount).distance(from);
    assert!(gone > 3.0, "it went only {gone} m");
    assert!(at(&game.host.world, who).distance(at(&game.host.world, mount)) < 0.6);
    game.steps(60);
    game.seats[0].press("KeyF");
    game.until("they get off", 60, |game| mount_of(&game.host.world, who).is_none());
}

/// What this program holds in memory, in MB.
fn memory() -> f64 {
    let about = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    about.split(' ').nth(1).and_then(|pages| pages.parse::<f64>().ok()).unwrap_or(0.0) * 4096.0 / 1e6
}

/// People come, dig, blow things up, build and go, for as many hours as `HOURS` says. Nothing may pile up but
/// the holes that they dug.
#[test]
#[ignore = "takes long: HOURS=24 cargo test --release -p farreach_client --test plays -- --ignored a_long_time --nocapture"]
fn a_long_time_passes_and_nothing_piles_up() {
    let hours: u32 = std::env::var("HOURS").ok().and_then(|hours| hours.parse().ok()).unwrap_or(1);
    let (mut game, _) = on_the_planet(1, MOSS);
    // As old as a world that has run for a year.
    game.host.world.tick += 365 * 24 * 3600 * 60;
    game.seats.clear();
    game.steps(60);
    let mut whole = Whole::default();
    let mut random = das_math::Random::for_each_of(77, 0, 0);
    let (mut rows, mut before) = (Vec::new(), BTreeMap::<String, u32>::new());
    for hour in 0..hours {
        game.join();
        game.until("they see something", 1500, |game| game.seats[0].scene.is_some());
        let planet = planet_of(&game.host.world, if hour % 2 == 0 { MOSS } else { CINDER });
        let me = game.seats[0].session.me;
        let radius = game.host.world.get::<das_ground::Land>(planet).unwrap().radius;
        let lands = game.host.world.derived::<das_ground::Lands>();
        let way = DVec3::new(f64::from(random.between(-0.6, 0.6)), 1.0, f64::from(random.between(-0.6, 0.6)));
        let at = lands.of(planet).unwrap().first_surface(way.direction_or(DVec3::Y) * f64::from(radius));
        let up = at.narrow().direction_or(Vec3::Y);
        let spot = Spot { at: at + up.wide() * 0.5, turn: Quat::between(Vec3::Y, up), place: planet };
        game.host.world.insert(me, spot);
        game.steps(120);
        let checked = game.seats[0].session.corrections;
        // Two minutes with somebody there, and then nobody comes for an hour.
        for turn in 0..12 {
            game.seats[0].turn(random.between(-2.0, 2.0), random.between(-0.2, 0.09));
            match turn % 6 {
                0 => game.seats[0].press("KeyG"),
                3 => game.seats[0].press("Equal"),
                4 => game.seats[0].press("Digit1"),
                _ => {}
            }
            game.seats[0].hold(if turn % 6 < 3 { &["Mouse0"] } else { &["KeyW", "ShiftLeft"] });
            game.steps(40);
            game.seats[0].press("Mouse0");
            game.steps(560);
        }
        let now = game.seats[0].session.corrections;
        let wrong = f64::from(now.wrong - checked.wrong) / f64::from((now.checked - checked.checked).max(1));
        game.seats.clear();
        game.steps(3600 * 60);
        whole.take(game.host.changes());
        let bytes: usize = whole.pieces.values().map(Vec::len).sum();
        let world = &game.host.world;
        let (things, machines) = (world.count(), world.view::<&Machine>().count());
        println!(
            "hour {hour:3}: {things:5} things, {machines:3} machines, {:6} kept pieces, {:7.1} kB kept, {:6.0} MB, a step {:.2} ms, {:.2} % wrong guesses",
            whole.pieces.len(),
            bytes as f64 / 1e3,
            memory(),
            game.host.usual_step() * 1e3,
            wrong * 100.0
        );
        let mut kinds = BTreeMap::new();
        for entity in world.entities() {
            let names: Vec<_> = world.components_of(entity).iter().map(|(_, info)| info.name).collect();
            *kinds.entry(names.join("+")).or_insert(0) += 1;
        }
        for (kind, now) in &kinds {
            let was = before.get(kind).copied().unwrap_or(0);
            if was != *now {
                println!("          {was} to {now} {kind}");
            }
        }
        before = kinds;
        // Holes stay, as they should.
        let holes = world.view::<&das_ground::Region>().count();
        rows.push((things - holes, memory()));
    }
    assert!(game.host.problems.is_empty(), "{:?}", game.host.problems);
    let half = rows.len() / 2;
    let most = |rows: &[(usize, f64)]| rows.iter().fold((0, 0.0_f64), |a, b| (a.0.max(b.0), a.1.max(b.1)));
    let (early, late) = (most(&rows[..half]), most(&rows[half..]));
    assert!(late.0 <= early.0 + early.0 / 4 && late.1 < early.1 * 1.25, "{early:?}, and later {late:?}");
}

/// A ship with its crew jumps to another star, which is a world on another server.
#[test]
fn a_ship_jumps_to_another_star_with_its_crew() {
    use das_server::{Leaving, name_of};
    use farreach_server::Loose;
    let [sol, ember] = ["sol", "ember"].map(|name| name_of(name).unwrap());
    let (mut game, ship) = aboard_on(Host::named(sol), 2);
    let parts = game.host.world.list::<Part>(ship).to_vec();
    let inside = das_server::all_inside(&game.host.world, ship).len();
    let mut far = Host::<FarreachRules>::named(ember);
    game.seats[0].press("KeyF");
    game.until("they sit", 120, |game| fly::flies(game.seats[0].world(), game.seats[0].session.me).is_some());
    // Nobody answers there yet.
    game.seats[0].press("KeyJ");
    game.steps(60);
    assert!(game.host.world.view::<&farreach_shared::Jump>().next().is_none());
    game.host.neighbour(ember, "ember.example", true);
    far.neighbour(sol, "sol.example", true);
    game.seats[0].hold(&["Space"]);
    game.steps(120);
    game.seats[0].hold(&[]);
    // Changing their mind costs nothing.
    for _ in 0..2 {
        game.seats[0].press("KeyJ");
        game.steps(60);
    }
    assert!(game.host.world.has::<Machine>(ship));
    game.seats[0].press("KeyJ");
    game.until("it has left", 400, |game| game.host.world.only::<Leaving>().is_some());
    assert!(!game.host.world.is_alive(ship));
    pass(&mut far, 400);
    let parcel = game.host.parcel(ember, u32::MAX).unwrap();
    println!("{} parts and {inside} things with 2 people are {} kB", parts.len(), parcel.bytes.len() / 1000);
    far.take_in(sol, parcel);
    far.step();
    let there = far
        .world
        .view::<(&Machine, &Driven, &Spot)>()
        .filter(|(_, (_, _, spot))| far.world.has::<farreach_server::Space>(spot.place) && spot.at.y > 200.0);
    let there: Vec<Entity> = there.map(|(who, _)| who).collect();
    let [new] = there[..] else { panic!("{there:?}") };
    assert_eq!(das_server::all_inside(&far.world, new).len(), inside);
    let same = |a: &Part, b: &Part| (a.id, a.kind, a.at(), a.turn) == (b.id, b.kind, b.at(), b.turn);
    assert!(far.world.list::<Part>(new).iter().zip(&parts).all(|(a, b)| same(a, b)));
    let pilot = far.world.view::<&Pilot>().find(|(who, _)| fly::flies(&far.world, *who).is_some());
    assert_eq!(fly::flies(&far.world, pilot.unwrap().0).unwrap().0, new, "still at the helm");
    pass(&mut far, 300);
    assert!(far.problems.is_empty(), "{:?}", far.problems);
    assert!(far.world.get::<Spot>(new).unwrap().at.y > 200.0, "it floats where it came out");
    assert_eq!(far.world.view::<&Loose>().count(), 0);
}

fn pass(host: &mut Host<FarreachRules>, count: u32) {
    (0..count).for_each(|_| host.step());
}

#[test]
fn the_keeper_has_work_and_pays_for_it() {
    use farreach_shared::tale::ITEMS;
    let mut game = Farreach::new(1);
    game.steps(60);
    walk_to(&mut game, 0, DVec3::new(-2.6, 0.5, -1.0), 0.3);
    let me = game.seats[0].session.me;
    assert_eq!(game.seats[0].page.value("can-talk"), "1");
    // Finds the answer that starts like this on the page, and clicks it.
    let say = |game: &mut Farreach, words: &str| {
        let rows = game.seats[0].page.value("answers").to_owned();
        let row = rows.lines().find(|row| row.starts_with(words));
        let row = row.unwrap_or_else(|| panic!("nobody can say \"{words}\" now. There is:\n{rows}"));
        let asked = row.split('\t').nth(1).unwrap().to_owned();
        game.seats[0].controls.asked.push(asked);
        game.steps(30);
    };
    let give = |game: &mut Farreach, name: &str, count: u32| {
        let left = das_items::give(&mut game.host.world, &ITEMS, me, ITEMS.number(name).unwrap(), count);
        assert_eq!(left, 0, "no room for {count} {name}");
        game.steps(30);
    };
    let thrust = |game: &Farreach| game.host.world.get::<das_movement::Legs>(me).unwrap().thrust;
    game.seats[0].press("KeyF");
    let mut ticks = 0;
    while game.seats[0].page.value("talks").is_empty() {
        game.step();
        ticks += 1;
        assert!(ticks < 20, "the keeper takes too long to answer");
    }
    println!("the keeper answers after {ticks} ticks");
    game.steps(10);
    say(&mut game, "Is there anything to do?");
    say(&mut game, "I will.");
    assert_eq!(game.seats[0].page.value("talks"), "", "that was the end of it");
    assert!(game.seats[0].page.value("tasks").contains("bring the keeper 10 stones\t0 of 10"));
    give(&mut game, "stone", 12);
    let before = thrust(&game);
    game.seats[0].press("KeyF");
    game.steps(30);
    say(&mut game, "I have your stones.");
    assert_eq!((thrust(&game), game.seats[0].page.value("tasks")), (before * 2.0, ""));
    say(&mut game, "Thank you.");
    // The second one needs something that is made at the bench.
    game.seats[0].press("KeyF");
    game.steps(30);
    say(&mut game, "Anything else?");
    say(&mut game, "I will.");
    give(&mut game, "plate", 2);
    give(&mut game, "log", 1);
    game.seats[0].press("KeyI");
    game.steps(5);
    assert!(game.seats[0].page.value("recipes").contains("make 1\t"));
    game.seats[0].controls.asked.push("make 1".to_owned());
    game.steps(30);
    assert!(!game.seats[0].page.value("slots").contains("Storm lantern"), "it takes four seconds");
    game.seats[0].press("KeyI");
    // Away from the bench it stops, and everything is back in the bag.
    let at = game.seats[0].spot().at;
    walk_to(&mut game, 0, DVec3::new(3.0, 0.5, -1.0), 0.4);
    let count =
        |game: &Farreach, name| das_items::count(game.seats[0].world(), me, ITEMS.number(name).unwrap());
    assert_eq!((count(&game, "plate"), count(&game, "lantern")), (2, 0));
    walk_to(&mut game, 0, at, 0.3);
    walk_to(&mut game, 0, DVec3::new(-3.6, 0.5, -1.9), 0.4);
    game.seats[0].press("KeyI");
    game.seats[0].controls.asked.push("make 1".to_owned());
    game.steps(270);
    assert_eq!((count(&game, "plate"), count(&game, "lantern")), (0, 1));
    // A slot goes where the next click is.
    game.seats[0].controls.asked.extend(["slot 0".to_owned(), "slot 7".to_owned()]);
    game.steps(30);
    assert!(game.seats[0].page.value("slots").lines().nth(7).unwrap().starts_with("Stone\t2"));
    game.seats[0].press("KeyI");
    game.seats[0].press("KeyF");
    game.steps(30);
    say(&mut game, "Here is the lantern.");
    assert_eq!(game.host.world.get::<das_items::Bag>(me).unwrap().most, 120.0);
    // Orders that make no sense, as a changed browser could send.
    for asked in ["say 900", "make 77", "slot 4000", "slot 1", "say -1", "make"] {
        game.seats[0].controls.asked.push(asked.to_owned());
    }
    game.steps(30);
    assert_eq!(count(&game, "stone"), 2);
    // Whoever goes away in the middle of making something loses nothing.
    give(&mut game, "ore", 2);
    game.seats[0].controls.asked.push("make 0".to_owned());
    game.steps(30);
    assert_eq!(count(&game, "ore"), 0);
    let world = &mut game.host.world;
    world.insert(me, das_server::Visitor { account: 7 });
    FarreachRules::leave(world, me);
    let (record, _) = world.view::<&Away>().next().unwrap();
    assert_eq!(das_items::count(world, record, ITEMS.number("ore").unwrap()), 2);
}

#[test]
fn two_players_trade() {
    use farreach_shared::tale::ITEMS;
    let mut game = Farreach::new(2);
    game.steps(60);
    walk_to(&mut game, 0, DVec3::new(2.0, 0.5, -4.0), 0.3);
    walk_to(&mut game, 1, DVec3::new(3.0, 0.5, -4.0), 0.6);
    let who = [0, 1].map(|seat| game.seats[seat].session.me);
    for (seat, name, count) in [(0, "stone", 12), (1, "plate", 3)] {
        das_items::give(&mut game.host.world, &ITEMS, who[seat], ITEMS.number(name).unwrap(), count);
        game.seats[seat].press("KeyI");
    }
    game.steps(30);
    let ask = |game: &mut Farreach, seat: usize, what: &str| {
        game.seats[seat].controls.asked.push(what.to_owned());
        game.steps(30);
    };
    let page = |game: &Farreach, seat: usize, name: &str| game.seats[seat].page.value(name).to_owned();
    assert_eq!(page(&game, 0, "can-trade"), "1");
    ask(&mut game, 0, "trade");
    assert_eq!((page(&game, 0, "trade-asks"), page(&game, 1, "trade-asked")), ("1".into(), "1".into()));
    ask(&mut game, 1, "trade");
    ask(&mut game, 0, "slot 0");
    ask(&mut game, 1, "slot 0");
    assert_eq!(page(&game, 1, "gets").trim(), "12 stone");
    assert_eq!(page(&game, 0, "gets").trim(), page(&game, 1, "gives").trim());
    ask(&mut game, 0, "agree");
    assert_eq!(
        (page(&game, 1, "trade-they"), page(&game, 1, "trade-you")),
        ("They agree".into(), String::new())
    );
    ask(&mut game, 1, "agree");
    let has = |game: &Farreach, seat: usize, name| {
        das_items::count(&game.host.world, who[seat], ITEMS.number(name).unwrap())
    };
    assert_eq!((has(&game, 0, "stone"), has(&game, 0, "plate")), (0, 3));
    assert_eq!((has(&game, 1, "stone"), has(&game, 1, "plate")), (12, 0));
    // One of them walks away in the middle of the next one.
    ask(&mut game, 0, "trade");
    ask(&mut game, 1, "trade");
    assert_eq!(page(&game, 0, "trades"), "1");
    game.seats[1].press("KeyI");
    walk_to(&mut game, 1, DVec3::new(8.0, 0.5, -4.0), 0.4);
    game.steps(30);
    assert_eq!(page(&game, 0, "trades"), "");
}

#[test]
fn a_rover_drives_over_the_ground_and_its_driver_guesses_right() {
    let mut game = Farreach::on(Host::new(), 1);
    game.steps(30);
    let world = &mut game.host.world;
    let rover = world.view::<&Machine>().map(|(ship, _)| ship).find(|ship| fly::rolls(world, *ship)).unwrap();
    let helm = world.view::<(&farreach_shared::Helm, &Spot)>().find(|(_, (_, spot))| spot.place == rover);
    let seat = farreach_shared::seat(helm.map(|(_, (_, spot))| spot).unwrap());
    let me = game.seats[0].session.me;
    world.insert(me, seat);
    game.steps(120);
    let up = |world: &World| world.get::<Spot>(rover).unwrap().turn.up();
    let before = (outside(&game.host.world, rover), up(&game.host.world));
    game.steps(240);
    let slid = outside(&game.host.world, rover).distance(before.0);
    println!("in four seconds it slid {:.1} mm, and stands {:.3} upright", slid * 1000.0, before.1.y);
    assert!(slid < 0.02, "it must stand still until somebody drives");
    assert_eq!(game.seats[0].page.value("can-drive"), "1");
    game.seats[0].press("KeyF");
    game.steps(30);
    assert_eq!(game.seats[0].page.value("mode"), "drives");
    let guesses = game.seats[0].session.corrections;
    game.seats[0].hold(&["KeyW"]);
    game.steps(300);
    let speed: f32 = game.seats[0].page.value("speed").parse().unwrap();
    game.seats[0].hold(&["KeyW", "KeyD"]);
    game.steps(120);
    let gone = outside(&game.host.world, rover).distance(before.0);
    let now = game.seats[0].session.corrections;
    let (checked, wrong) = (now.checked - guesses.checked, now.wrong - guesses.wrong);
    println!(
        "{gone:.0} m away, {speed} m/s, {wrong} of {checked} guesses wrong, the worst by {} m",
        now.worst
    );
    assert!(gone > 25.0 && speed > 7.0);
    let scene = game.seats[0].scene.as_ref().expect("there is a picture");
    let tracks: Vec<_> = scene.marks.iter().filter(|mark| mark.kind == das_render::MarkKind::Track).collect();
    println!("{} tracks and {} puffs, the first {:?}", tracks.len(), scene.puffs.len(), tracks.first());
    assert!(tracks.len() > 100 && scene.puffs.len() > 20, "soft ground shows where it went");
    assert!(wrong * 10 <= checked, "{now:?}");
    // It stops where it is when they get off, and they stand beside the helm.
    game.seats[0].hold(&[]);
    game.seats[0].press("KeyF");
    game.steps(300);
    assert!(game.host.world.get::<Driven>(rover).unwrap().velocity.length() < 0.05);
    assert_eq!(game.seats[0].spot().place, rover);
}
