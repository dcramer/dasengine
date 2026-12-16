//! Farreach on the server alone.

use das_entity::{Entity, World};
use das_forces::Driven;
use das_game::new_world;
use das_machines::{Machine, Machines, Part, prepare};
use das_math::{DVec3, Quat, Vec3};
use das_place::{Place, Spot, seen_from};
use das_server::{Host, link};
use farreach_server::{FarreachRules, skiff, station};
use farreach_shared::{Farreach, Input, Pilot, button, fly};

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
    let spots =
        |world: &World| -> Vec<(Entity, Spot)> { world.view::<&Spot>().map(|(e, s)| (e, *s)).collect() };
    let before = spots(&host.world);
    (0..600).for_each(|_| host.step());
    let after = spots(&host.world);
    assert_eq!(before.len(), after.len(), "something broke by itself");
    for ((who, a), (_, b)) in before.iter().zip(&after) {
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
