//! Fire on the green planet.

use das_fire::{Flame, flames};
use das_ground::{Fallen, Lands};
use das_math::DVec3;
use das_server::Host;
use das_weather::Weather;
use farreach_server::{FarreachRules, fires};
use farreach_shared::roosts;

const TICK: f32 = 1.0 / 60.0;

#[test]
fn grass_burns_with_the_wind_and_trees_fall() {
    let mut host = Host::<FarreachRules>::new();
    host.step();
    let land = host.world.view::<&Weather>().map(|(land, _)| land).next().expect("Moss has weather");
    let lands = host.world.derived::<Lands>();
    let shell = lands.of(land).unwrap().clone();
    // A tree in a meadow.
    let wood = |tree: &das_ground::Grown| tree.strength(shell.field().recipe()).is_some();
    let mut spots = (0..4000)
        .map(|i| DVec3::new(f64::from(i % 63) * 4.0 - 126.0, 690.0, f64::from(i / 63) * 4.0 - 126.0));
    let tree =
        spots.find_map(|at| shell.nearest_that(shell.first_surface(at), 6.0, wood)).expect("there are woods");
    let calm = Weather { cover: 0.2, ..Weather::default() };
    host.world.insert(land, calm);
    let start = (0..40)
        .map(|i| f64::from(i) * 0.3)
        .find_map(|off| roosts(&shell, tree.foot + DVec3::new(off, 0.0, 0.0)));
    let start = start.expect("trees stand in grass").0;
    let lit = fires::set(&mut host.world, land, start, 4.0);
    assert!(lit > 10, "{lit}");
    let count = |host: &Host<FarreachRules>| {
        let all = flames(&host.world, land, start, 200.0, f64::from(host.world.tick), TICK);
        (all.iter().filter(|seen| seen.strong > 0.0).count(), all.len())
    };
    // The weather goes on by itself, so it has to be said again.
    let run = |host: &mut Host<FarreachRules>, weather: Weather, steps: u32| {
        for _ in 0..steps {
            host.world.insert(land, weather);
            host.step();
        }
    };
    run(&mut host, calm, 1200);
    let (burns, all) = count(&host);
    println!("after 20 s: {burns} burn of {all}");
    assert!(all > lit * 2, "it spreads: {all} from {lit}");
    run(&mut host, calm, 2400);
    println!("after a minute: {:?}", count(&host));
    assert!(host.world.view::<&Fallen>().count() > 0, "a trunk burnt through");
    // A trunk that has just caught fire goes on for up to 12 s in heavy rain, and some still catch while others die down.
    run(&mut host, Weather { rain: 1.0, wet: 1.0, ..calm }, 1200);
    assert_eq!(count(&host).0, 0, "rain puts it out");
    assert!(host.world.lists::<Flame>().next().is_some(), "but it stays black");
}
