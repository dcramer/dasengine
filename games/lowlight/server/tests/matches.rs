//! Bots play whole matches against each other, without a network or a picture.

use das_calls::Said;
use das_combat::{Health, Side};
use das_dark::{DARK, Lights};
use das_entity::{Entity, World};
use das_game::{Lamp, new_world};
use das_math::DVec3;
use das_movement::Legs;
use das_net::Announcement;
use das_place::Spot;
use das_server::{MatchOver, Rules};
use lowlight_server::{LowlightRules, Settings, team};
use lowlight_shared::{
    BROOD, Building, Cocoon, InRoom, Lowlight, Match, Order, Player, Score, Sent, Team, WARDENS, Well, kinds,
    map, note, order, stage,
};
use std::time::Instant;

const TICK: f32 = 1.0 / 60.0;

fn station(each_side: u32) -> World {
    let mut world = new_world::<Lowlight>();
    LowlightRules::start(&mut world);
    let settings = world.only::<Settings>().unwrap();
    world.insert(settings, Settings { each_side, start: 0, ..Settings::default() });
    lowlight_server::begin(&mut world);
    world
}

/// Later in the match, when the sides have built up and look for each other.
fn fights(world: &mut World) {
    step(world);
    world.tick += 60 * 151;
}

/// A side knows this from now on.
fn learns(world: &mut World, side: u32, study: u32) {
    let entity = team(world, side).unwrap().0;
    world.get_mut::<Team>(entity).unwrap().knows |= 1 << study;
}

fn step(world: &mut World) {
    step_and(world, |_| {});
}

fn step_and(world: &mut World, then: impl FnOnce(&mut World)) {
    world.tick += 1;
    world.refresh_all();
    LowlightRules::tick(world, TICK);
    then(world);
    world.hear::<MatchOver>();
    assert_eq!(world.forget_mail(), Vec::<String>::new());
    let tick = world.tick;
    world.forget_ended_before(tick.saturating_sub(60));
}

/// One side can talk without the other one knowing, and nobody can point at what they do not look at.
#[test]
fn only_the_own_side_hears_a_call() {
    let mut world = station(4);
    (0..600).for_each(|_| step(&mut world));
    let who = world.view::<(&Player, &Legs, &Health)>().next().expect("somebody lives").0;
    let side = world.get::<Side>(who).unwrap().number;
    // A point that a browser made up.
    let point = DVec3::new(4000.0, 0.0, 4000.0);
    world.tell(Order { player: who, order: order::CALL + 1, target: Entity::NONE, point });
    let mut heard = Vec::new();
    step_and(&mut world, |world| heard = world.hear::<Announcement>());
    let heard: Vec<_> = heard.iter().filter_map(|one| Some((one.only, one.is::<Said>(&world)?))).collect();
    assert_eq!(heard.len(), 4, "everyone on this side");
    for (hearer, said) in heard {
        assert_eq!(world.get::<Side>(hearer).unwrap().number, side);
        assert!(said.by == who && said.at.is_finite() && said.at.length() < 100.0, "{said:?}");
    }
}

/// In a match of hundreds nobody could listen to everybody. And whoever is hurt badly asks for help, also a bot.
#[test]
fn a_hurt_bot_asks_those_who_are_near() {
    let mut world = station(30);
    fights(&mut world);
    let mut calls = std::collections::BTreeMap::<(u32, Entity), usize>::new();
    for _ in 0..60 * 90 {
        step_and(&mut world, |world| {
            for one in world.hear::<Announcement>().iter().filter_map(|one| one.is::<Said>(world)) {
                *calls.entry((world.tick, one.by)).or_default() += 1;
            }
        });
    }
    println!("{} calls in a minute and a half", calls.len());
    assert!((3..200).contains(&calls.len()), "{} calls", calls.len());
    assert!(calls.values().all(|hearers| (1..=18).contains(hearers)), "{calls:?}");
}

fn game(world: &World) -> Match {
    world.get_or_default(world.only::<Match>().unwrap())
}

/// What a match is like, in one line.
fn story(world: &World) -> String {
    let count = |side: u32, kinds: &[u32]| {
        world
            .view::<(&Building, &Side)>()
            .filter(|(_, (building, s))| {
                s.number == side && building.done >= 1.0 && kinds.contains(&building.kind)
            })
            .count()
    };
    let kills =
        |side: u32| world.view::<&Score>().filter(|(_, s)| s.side == side).map(|(_, s)| s.kills).sum::<u32>();
    let ore = |side: u32| team(world, side).map_or(0.0, |(_, team)| team.ore);
    let lit = lowlight_server::builds::powered(world).iter().filter(|on| **on).count();
    format!(
        "{:>4} s | wardens: {} pumps, {} turrets, {} supplies, {:.0} ore, {} kills | brood: {} roots, {} spikers, {} wombs, {:.0} ore, {} kills | {lit} rooms lit",
        world.tick / 60,
        count(WARDENS, &[kinds::PUMP]),
        count(WARDENS, &[kinds::TURRET]),
        count(WARDENS, &[kinds::SUPPLY]),
        ore(WARDENS),
        kills(WARDENS),
        count(BROOD, &[kinds::ROOT]),
        count(BROOD, &[kinds::SPIKER]),
        count(BROOD, &[kinds::WOMB]),
        ore(BROOD),
        kills(BROOD),
    )
}

fn check(world: &World) {
    let edge = f64::from(kinds::EDGE);
    for (who, (spot, player)) in world.view::<(&Spot, &Player)>() {
        if !world.has::<Health>(who) {
            continue;
        }
        let DVec3 { x, y, z } = spot.at;
        assert!(
            x.abs() < edge && z.abs() < edge && (-0.5..10.5).contains(&y),
            "{player:?} is outside: {spot:?}"
        );
        assert!(map::room_at(x as f32, z as f32) > 0, "{player:?} is in the rock: {spot:?}");
    }
}

/// A new body takes a moment in a cocoon, which cannot move, and which others can see and break.
#[test]
fn a_new_body_grows_in_a_cocoon() {
    for dies in [false, true] {
        let mut world = station(1);
        (0..5).for_each(|_| step(&mut world));
        let who = world.view::<(&Player, &Side)>().find(|(_, (_, side))| side.number == BROOD).unwrap().0;
        world.get_mut::<Player>(who).unwrap().points = 100.0;
        let order = order::BECOME + kinds::BRUTE;
        world.tell(Order { player: who, order, target: Entity::NONE, point: DVec3::ZERO });
        step(&mut world);
        assert!(!world.has::<Cocoon>(who), "its side has not learned that yet");
        assert_eq!(world.get::<Player>(who).unwrap().points.floor(), 100.0, "and it cost something");
        learns(&mut world, BROOD, 12);
        world.tell(Order { player: who, order, target: Entity::NONE, point: DVec3::ZERO });
        step(&mut world);
        assert!(world.has::<Cocoon>(who), "it did not begin to grow");
        assert_eq!(world.get::<Player>(who).unwrap().kind, kinds::SKITTER);
        let at = world.get::<Spot>(who).unwrap().at;
        (0..100).for_each(|_| step(&mut world));
        assert_eq!(world.get::<Spot>(who).unwrap().at, at, "a cocoon walks");
        if dies {
            world.get_mut::<Health>(who).unwrap().now = 1.0;
            world.tell(das_combat::Hurt { who, by: Entity::NONE, weapon: 0, amount: 500.0 });
        }
        (0..80).for_each(|_| step(&mut world));
        assert!(!world.has::<Cocoon>(who));
        let kind = world.get::<Player>(who).unwrap().kind;
        assert_eq!(kind, if dies { kinds::SKITTER } else { kinds::BRUTE });
        assert_eq!(world.has::<Health>(who), !dies);
    }
}

/// First everybody builds, and then the brood comes for whoever goes out alone. Nobody has much for a long time.
#[test]
fn a_match_begins_quietly() {
    let mut world = station(8);
    // On the large station, not on the small one of the other tests.
    let settings = world.only::<Settings>().unwrap();
    world.get_mut::<Settings>(settings).unwrap().start = 5;
    lowlight_server::begin(&mut world);
    let kills = |world: &World| world.view::<&Score>().map(|(_, score)| score.kills).sum::<u32>();
    (0..60 * 50).for_each(|_| step(&mut world));
    assert!(kills(&world) <= 2, "{} kills in the first 50 seconds", kills(&world));
    (0..60 * 70).for_each(|_| step(&mut world));
    println!("{} kills in the first two minutes", kills(&world));
    assert!(kills(&world) <= 12, "{} kills in the first two minutes", kills(&world));
    let has = [WARDENS, BROOD].map(|side| team(&world, side).unwrap().1.wells);
    assert!(has.iter().all(|wells| (1..=3).contains(wells)), "{has:?} wells after two minutes");
}

/// What an overseer gives counts at once, costs ore, and is over after a while.
#[test]
fn an_overseer_can_help_at_once() {
    let mut world = station(1);
    (0..5).for_each(|_| step(&mut world));
    let find = |world: &World, side: u32| {
        world.view::<(&Player, &Side)>().find(|(_, (_, of))| of.number == side).unwrap().0
    };
    let (warden, brood) = (find(&world, WARDENS), find(&world, BROOD));
    let give = lowlight_server::helps::give;
    let ore = |world: &World, side: u32| team(world, side).unwrap().1.ore;
    let entity = team(&world, BROOD).unwrap().0;
    world.get_mut::<Team>(entity).unwrap().ore = 30.0;

    // The dark comes to a room with power, and goes again.
    let home = world.get::<Spot>(warden).unwrap().at;
    let room = map::room_at(home.x as f32, home.z as f32) as usize;
    assert_eq!(give(&mut world, WARDENS, 6, home), note::NOT_HERE, "wardens have no blackout");
    assert!(lowlight_server::builds::powered(&world)[room]);
    assert_eq!(give(&mut world, BROOD, 6, home), note::DONE);
    assert_eq!(ore(&world, BROOD), 14.0);
    assert!(!lowlight_server::builds::powered(&world)[room]);
    assert_eq!(give(&mut world, BROOD, 6, home), note::TAKEN);
    (0..60 * 16).for_each(|_| step(&mut world));
    assert!(lowlight_server::builds::powered(&world)[room], "it stays dark");
    assert_eq!(give(&mut world, BROOD, 6, DVec3::new(500.0, 0.0, 0.0)), note::NOT_HERE);

    // A flare shows who is there to those who are far away.
    let at = world.get::<Spot>(brood).unwrap().at;
    let entity = team(&world, WARDENS).unwrap().0;
    world.get_mut::<Team>(entity).unwrap().ore = 30.0;
    das_sight::forget(&mut world, brood);
    assert!(!LowlightRules::may_know(&world, warden, brood));
    assert_eq!(give(&mut world, WARDENS, 3, at), note::DONE);
    (0..10).for_each(|_| step(&mut world));
    assert!(LowlightRules::may_know(&world, warden, brood), "the flare shows nobody");
}

/// What a room gives is there while a machine works on its well, and gone with it. Dark rooms help whoever learned that.
#[test]
fn rooms_and_ways_change_what_a_blow_does() {
    let mut world = station(1);
    (0..5).for_each(|_| step(&mut world));
    let find = |world: &World, side: u32| {
        world.view::<(&Player, &Side)>().find(|(_, (_, of))| of.number == side).unwrap().0
    };
    let (warden, brood) = (find(&world, WARDENS), find(&world, BROOD));
    let harm = lowlight_server::harm;
    assert_eq!(harm(&world, brood, warden), 1.0);
    learns(&mut world, BROOD, 21);
    let lit = lowlight_server::builds::powered(&world);
    let at = world.get::<Spot>(warden).unwrap().at;
    assert!(lit[map::room_at(at.x as f32, at.z as f32) as usize], "the wardens begin in the light");
    assert_eq!(harm(&world, brood, warden), 1.0);
    let boxes = world.view::<&Building>().filter(|(_, it)| it.kind == kinds::POWER).map(|(who, _)| who);
    for power in boxes.collect::<Vec<_>>() {
        lowlight_server::builds::ruin(&mut world, power);
    }
    assert!((harm(&world, brood, warden) - 1.15).abs() < 1e-5);

    // The Reactor makes buildings harder.
    let well = |world: &World, room: u32| {
        world.view::<(&Well, &Spot)>().find(|(_, (well, _))| well.room == room).map(|(_, (_, spot))| spot.at)
    };
    let core = world.view::<&Building>().find(|(_, it)| it.kind == kinds::CORE).unwrap().0;
    let before = harm(&world, brood, core);
    let at = well(&world, 4).unwrap();
    let pump = lowlight_server::builds::place(&mut world, kinds::PUMP, WARDENS, at, 0.0, 1.0);
    (0..120).for_each(|_| step(&mut world));
    assert!(team(&world, WARDENS).unwrap().1.holds(4));
    assert!((harm(&world, brood, core) / before - 0.85).abs() < 1e-4);
    lowlight_server::builds::ruin(&mut world, pump);
    (0..120).for_each(|_| step(&mut world));
    assert!((harm(&world, brood, core) - before).abs() < 1e-5);
}

/// Nobody gets through to the other's home. Whoever holds more wells wins all the same.
#[test]
fn a_match_that_drags_on_is_decided_by_wells() {
    for winner in [WARDENS, BROOD] {
        let mut world = station(0);
        step(&mut world);
        let own = if winner == WARDENS { kinds::PUMP } else { kinds::ROOT };
        let wells: Vec<DVec3> = world.view::<(&Well, &Spot)>().map(|(_, (_, spot))| spot.at).collect();
        for at in wells.into_iter().take(3) {
            lowlight_server::builds::place(&mut world, own, winner, at, 0.0, 1.0);
        }
        let entity = world.only::<Match>().unwrap();
        world.get_mut::<Match>(entity).unwrap().wears_from = 0;
        world.tick = lowlight_shared::FAILS_AFTER;
        let mut seconds = 0;
        while game(&world).stage == stage::PLAYING && seconds < 290 {
            (0..60).for_each(|_| step(&mut world));
            seconds += 1;
        }
        assert_eq!(game(&world).winner, winner, "after {seconds} s");
        assert!((200..280).contains(&seconds), "it took {seconds} s");
    }
}

#[test]
fn a_side_learns_and_is_stronger() {
    let mut world = station(3);
    (0..8).for_each(|_| step(&mut world));
    let who = world.view::<(&Player, &Side)>().find(|(_, (_, side))| side.number == WARDENS).unwrap().0;
    let entity = team(&world, WARDENS).unwrap().0;
    world.get_mut::<Team>(entity).unwrap().ore = 60.0;
    let ask = |world: &mut World, number: u32| {
        let order = order::STUDY + number;
        world.tell(Order { player: who, order, target: Entity::NONE, point: DVec3::ZERO });
        step(world);
    };
    world.get_mut::<Team>(entity).unwrap().wells = 3;
    ask(&mut world, 1);
    assert_eq!(world.get::<Team>(entity).unwrap().study, 0, "only an overseer begins it");
    world.get_mut::<Player>(who).unwrap().oversees = true;
    ask(&mut world, 3);
    assert_eq!(world.get::<Team>(entity).unwrap().study, 0, "something else comes first");
    ask(&mut world, 1);
    let now = *world.get::<Team>(entity).unwrap();
    assert!(now.study == 1 && now.ore < 40.0, "{now:?}");
    ask(&mut world, 2);
    assert_eq!(world.get::<Team>(entity).unwrap().study, 1, "one at a time");
    world.get_mut::<Team>(entity).unwrap().studied =
        lowlight_shared::studies::study(1).unwrap().seconds - 1.0;
    (0..61).for_each(|_| step(&mut world));
    let now = *world.get::<Team>(entity).unwrap();
    let grown = Team { wells: 3, knows: now.knows | 1 << 26, ..now };
    assert!(
        !Team { wells: 3, ..now }.may_study().any(|number| number == 3),
        "it needs a command deck as well"
    );
    assert!(now.knows(1) && grown.may_study().any(|number| number == 3), "{now:?}");
    let bodies = world.view::<(&Health, &Player, &Side)>().filter(|(_, (.., side))| side.number == WARDENS);
    let armour: Vec<f32> = bodies.map(|(_, (health, ..))| health.most_armour).collect();
    assert!(!armour.is_empty() && armour.iter().all(|most| *most == 60.0), "{armour:?}");
}

#[test]
fn an_overseer_sends_some_of_their_own_and_nobody_else() {
    let mut world = station(4);
    (0..30).for_each(|_| step(&mut world));
    let of = |world: &World, side: u32| {
        let all = world.view::<(&Player, &Side, &Health)>().filter(move |(_, (_, s, _))| s.number == side);
        all.map(|(who, _)| who).collect::<Vec<_>>()
    };
    let (ours, theirs) = (of(&world, WARDENS), of(&world, BROOD));
    let to = DVec3::new(0.0, 0.0, 6.0);
    let send = |world: &mut World, target: Entity| {
        world.tell(Order { player: ours[0], order: order::SEND, target, point: to });
        step(world);
    };
    send(&mut world, ours[1]);
    assert!(!world.has::<Sent>(ours[1]), "only an overseer sends people");
    world.get_mut::<Player>(ours[0]).unwrap().oversees = true;
    send(&mut world, theirs[0]);
    assert!(!world.has::<Sent>(theirs[0]), "nobody orders the enemy about");
    send(&mut world, ours[1]);
    let at = |world: &World, who: Entity| world.get::<Spot>(who).unwrap().at.distance(to);
    let before = at(&world, ours[1]);
    // It may have to fight on the way, but it goes. Whether it would live is not asked here.
    let mut health = world.get_mut::<Health>(ours[1]).unwrap();
    (health.now, health.most) = (1e6, 1e6);
    // An order holds for 3600 ticks.
    let nearest = (0..3000)
        .map(|_| {
            step(&mut world);
            at(&world, ours[1])
        })
        .fold(before, f64::min);
    assert!(nearest < 8.0, "came to {nearest:.0} m, from {before:.0} m");
}

#[test]
fn whoever_gets_out_of_the_station_comes_back() {
    let mut world = station(2);
    (0..60).for_each(|_| step(&mut world));
    let who = world.view::<(&Player, &Health)>().next().unwrap().0;
    world.get_mut::<Spot>(who).unwrap().at.x = 400.0;
    let mut back = None;
    for tick in 0..60 * 30 {
        step(&mut world);
        if world.has::<Health>(who) && world.get::<Spot>(who).is_some_and(|spot| spot.at.length() < 80.0) {
            back = Some(tick);
            break;
        }
    }
    assert!(back.is_some(), "still outside after 30 seconds");
}

#[test]
fn nobody_is_hurt_after_the_last_blow() {
    let mut world = station(6);
    fights(&mut world);
    let lost = |world: &mut World| {
        let all = |world: &World| {
            let all = world.view::<(&Player, &Health)>();
            all.map(|(who, (_, health))| (who, health.now + health.armour)).collect::<Vec<_>>()
        };
        let mut lost = 0.0;
        for _ in 0..600 {
            let before = all(world);
            step(world);
            let now = |who| world.get::<Health>(who).map_or(0.0, |health| health.now + health.armour);
            lost += before.into_iter().map(|(who, had)| (had - now(who)).max(0.0)).sum::<f32>();
        }
        lost
    };
    // The end comes in the middle of a fight.
    let fought = (0..18).map(|_| lost(&mut world)).find(|lost| *lost > 100.0).unwrap_or(0.0);
    let game = world.only::<Match>().unwrap();
    let next = world.tick + 5000;
    let mut now = world.get_mut::<Match>(game).unwrap();
    (now.stage, now.next_at) = (stage::OVER, next);
    let after = lost(&mut world);
    assert!(fought > 100.0 && after == 0.0, "{fought} in the fight and {after} after it");
}

#[test]
fn nobody_comes_back_inside_of_the_rock() {
    let mut world = station(4);
    (0..120).for_each(|_| step(&mut world));
    let is_home = |kind| matches!(kind, kinds::HEART | kinds::WOMB);
    let homes = world.view::<(&Building, &Spot)>().filter(|(_, (building, _))| is_home(building.kind));
    let homes: Vec<_> = homes.map(|(home, (_, spot))| (home, spot.at)).collect();
    let who = world.view::<(&Player, &Side)>().find(|(_, (_, side))| side.number == BROOD).unwrap().0;
    // As if everything around them were taken. It is far outside.
    for (home, _) in &homes {
        world.get_mut::<Spot>(*home).unwrap().at = DVec3::new(500.0, 0.0, 500.0);
    }
    world.remove::<Health>(who);
    let now = world.tick;
    world.get_mut::<Player>(who).unwrap().back_at = now + 1;
    (0..30).for_each(|_| step(&mut world));
    assert!(!world.has::<Health>(who), "there is no room for them");
    assert!(world.get::<Player>(who).unwrap().back_at > now, "they still wait");
    for (home, at) in &homes {
        world.get_mut::<Spot>(*home).unwrap().at = *at;
    }
    (0..30).for_each(|_| step(&mut world));
    assert!(world.has::<Health>(who), "now there is");
    check(&world);
}

/// Plays until someone wins. Returns the winner and how many seconds it took.
fn play(world: &mut World, most_minutes: u32, tell: bool) -> (u32, u32) {
    let start = world.tick;
    while game(world).stage == stage::PLAYING {
        step(world);
        if world.tick.is_multiple_of(60) {
            check(world);
        }
        if tell && world.tick.is_multiple_of(60 * 60) {
            println!("{}", story(world));
        }
        if world.tick > start + most_minutes * 3600 {
            return (0, most_minutes * 60);
        }
    }
    (game(world).winner, (world.tick - start) / 60)
}

#[test]
fn a_match_comes_to_an_end_and_another_begins() {
    let mut world = station(8);
    let (winner, seconds) = play(&mut world, 40, true);
    println!("{} win after {seconds} s", ["nobody", "wardens", "brood"][winner as usize]);
    assert!(winner != 0, "nobody won: {}", story(&world));
    let first = game(&world);
    // The pause with the scores, and a moment for the new cores to be counted.
    let pause = world.view::<&lowlight_server::Settings>().next().unwrap().1.pause as u32;
    for _ in 0..60 * (pause + 1) {
        step(&mut world);
    }
    let second = game(&world);
    assert_eq!((second.stage, second.number), (stage::PLAYING, first.number + 1));
    let lives = [WARDENS, BROOD].map(|side| team(&world, side).unwrap().1.lives);
    assert_eq!(lives, [1, 1]);
}

#[test]
fn a_match_is_the_same_every_time() {
    let run = || {
        let mut world = station(6);
        (0..60 * 60).for_each(|_| step(&mut world));
        world.fingerprint()
    };
    assert_eq!(run(), run());
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_a_big_match() {
    let mut world = station(50);
    (0..60 * 40).for_each(|_| step(&mut world));
    let mut times: Vec<f64> = (0..600)
        .map(|_| {
            let start = Instant::now();
            step(&mut world);
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    let (typical, slow) = (times[300], times[594]);
    println!("100 bots in a match: {typical:.2} ms typical, {slow:.2} ms for the slowest 1 in 100");
    assert!(typical < 6.0, "a tick with 100 bots is over its budget of 6 ms: {typical:.2}");
}

/// Many different matches at once. Prints who wins, how long it takes and how well each weapon does, to tune the
/// numbers in `kinds.rs` with: `cargo test --release -p lowlight_server fair -- --ignored --nocapture`.
#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn matches_are_fair() {
    // For a closer look: EACH_SIDE=24 FIRST=12 plays 12 other matches with 24 on each side.
    let set =
        |name: &str, usual| std::env::var(name).ok().and_then(|text| text.parse().ok()).unwrap_or(usual);
    let (each_side, first) = (set("EACH_SIDE", 8), set("FIRST", 0));
    let games: Vec<_> = (first..first + 12)
        .map(|seed| {
            std::thread::spawn(move || {
                let mut world = station(each_side);
                // Everything random depends on the tick.
                world.tick = 1 + seed * 7919;
                let settings = world.only::<Settings>().unwrap();
                world.get_mut::<Settings>(settings).unwrap().start =
                    1 + seed % (map::STARTS.len() as u32 - 1);
                lowlight_server::begin(&mut world);
                let mut shots = std::collections::BTreeMap::<u32, [f32; 3]>::new();
                let start = world.tick;
                let (mut spread, mut met, mut found) = (Vec::new(), 0, [0, 0]);
                while game(&world).stage == stage::PLAYING && world.tick < start + 32 * 3600 {
                    step_and(&mut world, |world| {
                        for said in world.hear::<das_net::Announcement>() {
                            if let Some(fired) = said.is::<das_combat::Fired>(world) {
                                shots.entry(fired.weapon).or_default()[0] += 1.0;
                            }
                            let hit = said.is::<das_combat::Impact>(world);
                            if let Some(hit) = hit.filter(|hit| hit.damage > 0.0) {
                                let shot = shots.entry(hit.weapon).or_default();
                                shot[1] += 1.0;
                                shot[2] += hit.damage;
                            }
                        }
                    });
                    if world.tick.is_multiple_of(60) {
                        check(&world);
                        let now = (world.tick - start) / 60;
                        let fell = world.view::<&Score>().any(|(_, score)| score.kills > 0);
                        met = if met == 0 && fell { now } else { met };
                        for (side, found) in found.iter_mut().enumerate() {
                            let team = team(&world, side as u32 + 1).unwrap().1;
                            *found = if *found == 0 && team.found > 0 { now } else { *found };
                        }
                    }
                    if (world.tick - start).is_multiple_of(2 * 3600) {
                        spread.push([WARDENS, BROOD].map(|side| {
                            let team = team(&world, side).unwrap().1;
                            [team.wells, team.knows.count_ones()]
                        }));
                    }
                }
                println!(
                    "start {}: the first one fell after {met} s, and the homes were found after {found:?} s",
                    1 + seed % (map::STARTS.len() as u32 - 1)
                );
                let kills = [WARDENS, BROOD].map(|side| {
                    world.view::<&Score>().filter(|(_, s)| s.side == side).map(|(_, s)| s.kills).sum::<u32>()
                });
                (game(&world).winner, (world.tick - start) / 60, kills, shots, spread)
            })
        })
        .collect();
    let games: Vec<_> = games.into_iter().map(|game| game.join().unwrap()).collect();
    let mut shots = std::collections::BTreeMap::<u32, [f32; 3]>::new();
    for minutes in (2..=24).step_by(2) {
        let all: Vec<_> = games.iter().filter_map(|(.., spread)| spread.get(minutes / 2 - 1)).collect();
        let mean = |side: usize, what: usize| {
            all.iter().map(|now| now[side][what] as f32).sum::<f32>() / all.len().max(1) as f32
        };
        let [a, b, c, d] = [mean(0, 0), mean(1, 0), mean(0, 1), mean(1, 1)];
        println!(
            "spread at {minutes:>2} min: wells {a:.1} and {b:.1}, studies {c:.1} and {d:.1}, {} still play",
            all.len()
        );
    }
    for (winner, seconds, kills, of, _) in &games {
        println!(
            "{:>8} after {seconds:>4} s, kills {kills:?}",
            ["nobody", "wardens", "brood"][*winner as usize]
        );
        for (weapon, counts) in of {
            let all = shots.entry(*weapon).or_default();
            (0..3).for_each(|i| all[i] += counts[i]);
        }
    }
    for (weapon, [fired, hit, amount]) in shots {
        println!(
            "{:>14}: {fired:>6} fired, {:>4.0} hits in 100, {amount:>7.0} damage",
            kinds::arm(weapon).map_or("?", |arm| arm.name.as_str()),
            hit / fired * 100.0
        );
    }
    let wins = [WARDENS, BROOD].map(|side| games.iter().filter(|(winner, ..)| *winner == side).count());
    println!("wardens win {}, the brood {}", wins[0], wins[1]);
    let kills = games.iter().fold([0, 0], |sum, (_, _, kills, ..)| [sum[0] + kills[0], sum[1] + kills[1]]);
    let part = f64::from(kills[0]) / f64::from(kills[0] + kills[1]);
    assert!((0.4..0.6).contains(&part), "wardens have {part:.2} of all kills");
    // Of 36 matches each, wardens won 17 with 4 on each side, and 16 with 8.
    assert!(wins.iter().all(|wins| *wins >= 2), "one side hardly ever wins: {wins:?}");
    assert!(wins[0] + wins[1] >= 11, "too many matches never end: only {wins:?} of 12 did");
}

#[test]
fn the_map_is_fair_and_every_room_can_be_reached() {
    let world = station(0);
    for start in 1..map::STARTS.len() as u32 {
        is_fair(&world, start);
    }
}

fn is_fair(world: &World, start: u32) {
    let fair = lowlight_server::fair::check(world, start).unwrap();
    let large = |patches: &[das_paths::Patch]| {
        patches.iter().any(|patch| !patch.open && patch.square_metres >= lowlight_server::fair::SMALL)
    };
    assert!(!large(&fair.survey.cut_off) && !large(&fair.survey.traps), "{}", fair.survey.told(4.0));
    let far: Vec<[f32; 2]> = fair.wells.iter().map(|walks| walks.map(|far| far.expect("no way"))).collect();
    // Each side has about the same walks as the other, in some order. The map is not a mirror, so they can differ a little.
    // Who wins is measured in `matches_are_fair`.
    let mut sides = [0, 1].map(|side| far.iter().map(|walks| walks[side]).collect::<Vec<_>>());
    sides.iter_mut().for_each(|walks| walks.sort_by(f32::total_cmp));
    let names = [map::STARTS[start as usize].wardens.room, map::STARTS[start as usize].brood.room];
    let apart = fair.wells[names[1] as usize - 1][0].unwrap();
    println!("start {start}, {:?}: {apart:.0} m from home to home", names.map(map::room_name));
    for walks in &sides {
        println!("  {:?}", walks.iter().map(|far| far.round() as i32).collect::<Vec<_>>());
    }
    // Small teams begin closer to each other, or nobody would ever meet.
    let close = map::starts(true).any(|near| std::ptr::eq(near, map::start(start)));
    assert!(
        apart > if close { 100.0 } else { 115.0 },
        "both homes are only {apart} m from each other, so nobody has to scout"
    );
    // The first five wells are those that decide how rich a side gets. The rest is for whoever holds the middle.
    let sum = |walks: &[f32]| walks.iter().take(5).sum::<f32>();
    let (a, b) = (sum(&sides[0]), sum(&sides[1]));
    assert!(
        (a - b).abs() < a.max(b) * 0.28,
        "to its five nearest wells one side walks {a} m and the other {b} m"
    );
}

/// Half of the lamps are broken. If all shone, or none in some room, nobody would have a reason to switch a flashlight on.
#[test]
fn every_room_has_light_and_dark() {
    let mut world = station(0);
    // As if every room had power.
    world.each::<(&mut Lamp, &InRoom)>(|_, (mut lamp, room)| {
        lamp.strength = if room.backup { 0.0 } else { room.bright }
    });
    let lights = Lights::of(&world);
    for (index, room) in map::ROOMS.iter().enumerate() {
        let number = index as u32 + 1;
        let (mut bright, mut dark) = (0, 0);
        for x in -51..=51 {
            for z in -51..=51 {
                let (x, z) = (x as f32 * 2.0, z as f32 * 2.0);
                if map::room_at(x, z) == number {
                    let light = lights.at(DVec3::new(f64::from(x), 1.2, f64::from(z)));
                    bright += usize::from(light > 3.0);
                    dark += usize::from(light < DARK);
                }
            }
        }
        println!("{}: {bright} bright and {dark} dark places", room.name);
        assert!(bright >= 4, "{} has no bright place with its power on", room.name);
        assert!(dark * 4 > bright + dark, "{} has no dark to be afraid of", room.name);
    }
}

/// Bots switch their flashlights on in the dark and off under lamps, and the brood has none.
#[test]
fn bots_use_their_flashlights() {
    let mut world = station(6);
    let (mut on, mut in_the_dark, mut wasted, mut in_the_light) = (0, 0, 0, 0);
    for tick in 0..60 * 120 {
        step(&mut world);
        if tick % 30 != 0 {
            continue;
        }
        let lights = Lights::of(&world);
        for (who, (player, spot, _)) in world.view::<(&Player, &Spot, &Health)>() {
            if world.get::<Side>(who).unwrap().number == BROOD {
                assert!(!player.lamp, "a creature has a flashlight");
                continue;
            }
            let near = [0.0, 5.0].map(|far| lights.at(spot.at + (spot.turn.forward() * far).wide()));
            if near[0].max(near[1]) < 0.3 {
                (on, in_the_dark) = (on + u32::from(player.lamp), in_the_dark + 1);
            } else if near[0].min(near[1]) > DARK * 2.6 {
                (wasted, in_the_light) = (wasted + u32::from(player.lamp), in_the_light + 1);
            }
        }
    }
    println!("{on} of {in_the_dark} times on in the dark, {wasted} of {in_the_light} times in the light");
    assert!(in_the_dark > 50 && on * 10 > in_the_dark * 8, "{on} of {in_the_dark}");
    assert!(in_the_light > 10 && wasted * 2 < in_the_light, "{wasted} of {in_the_light}");
}

/// The reactor fails, the station goes dark room by room, and it pays to start it again.
#[test]
fn the_reactor_fails_and_can_be_started_again() {
    use lowlight_shared::failure::{self, PANEL};
    use lowlight_shared::mishaps::BOOK;
    let kind = &BOOK.kinds[BOOK.number("reactor").unwrap() as usize];
    for restarts in [true, false] {
        let mut world = station(1);
        lowlight_server::begin(&mut world);
        step(&mut world);
        // One warden and one of the brood, who stay where they are put.
        let go = |world: &mut World, at: DVec3| {
            let all: Vec<_> =
                world.view::<(&Player, &Side)>().map(|(who, (_, side))| (who, side.number)).collect();
            for (who, side) in all {
                let home = DVec3::new(
                    f64::from(map::STARTS[0].brood.at[0]),
                    0.0,
                    f64::from(map::STARTS[0].brood.at[1]) + 4.0,
                );
                world.get_mut::<Spot>(who).unwrap().at = if side == WARDENS { at } else { home };
            }
            step(world);
        };
        let core = DVec3::new(
            f64::from(map::STARTS[0].wardens.at[0]),
            0.0,
            f64::from(map::STARTS[0].wardens.at[1]) + 4.0,
        );
        let soon = world.tick + failure::WARNS * 60;
        assert_eq!(failure::WARNS as f32, kind.warns);
        lowlight_server::mishaps::happens(&mut world, "reactor").unwrap();
        let bright = |world: &World, room: u32| {
            let lamps = world.view::<(&InRoom, &das_game::Lamp)>();
            lamps
                .filter(|(_, (of, _))| of.room == room && !of.backup)
                .map(|(_, (of, lamp))| lamp.strength / of.bright.max(1.0))
                .fold(0.0, f32::max)
        };
        let lit = |world: &World| (0..map::NUMBERS as u32).filter(|room| bright(world, *room) > 0.3).count();
        let before = lit(&world);
        assert!(before >= 3, "{before} rooms are lit at first");
        while world.tick < soon + 60 * 7 {
            go(&mut world, core);
        }
        let some = lit(&world);
        assert!((1..before).contains(&some), "{some} of {before} rooms after seven seconds");
        while world.tick < soon + 60 * 20 {
            go(&mut world, core);
        }
        assert_eq!(lit(&world), 0, "somewhere there is still light");
        let ore = |world: &World, side: u32| {
            world.view::<&Team>().find(|(_, team)| team.side == side).unwrap().1.ore
        };
        // What comes in at one moment. Overseers spend in the meantime.
        let mut got = [0.0_f32; 2];
        let from = world.tick;
        while lit(&world) == 0 && world.tick < from + 3600 * 3 {
            let had = [ore(&world, WARDENS), ore(&world, BROOD)];
            go(&mut world, if restarts { PANEL } else { core });
            for (got, (side, had)) in got.iter_mut().zip([WARDENS, BROOD].into_iter().zip(had)) {
                *got = got.max(ore(&world, side) - had);
            }
        }
        let took = (world.tick - from) as f32 / 60.0;
        if restarts {
            assert!((kind.fix - 1.0..kind.fix + 2.0).contains(&took), "{took} seconds");
            assert!(got[0] > got[1] + 5.0, "{got:?}");
        } else {
            assert!(took > kind.lasts - 25.0, "{took} seconds");
            assert!(got[1] > got[0] + 5.0, "{got:?}");
        }
    }
}

/// Steam hides people, a door jams, and a broken machine gives nothing until somebody mends it.
#[test]
fn what_goes_wrong_matters_and_can_be_mended() {
    use das_incidents::Incident;
    use lowlight_server::mishaps::happens;
    let mut world = station(1);
    lowlight_server::begin(&mut world);
    step(&mut world);
    let team_of = |world: &World| team(world, WARDENS).unwrap().1;
    // The hall is theirs.
    let well = map::ROOMS[2].well;
    let warden = world.view::<(&Player, &Side)>().find(|(_, (_, side))| side.number == WARDENS).unwrap().0;
    let far = DVec3::new(
        f64::from(map::STARTS[0].wardens.at[0]),
        0.0,
        f64::from(map::STARTS[0].wardens.at[1]) + 4.0,
    );
    let wait = |world: &mut World, seconds: u32, at: DVec3| {
        for _ in 0..seconds * 60 {
            world.get_mut::<Spot>(warden).unwrap().at = at;
            step(world);
        }
    };
    let hall = DVec3::new(f64::from(well[0]), 0.0, f64::from(well[1]));
    lowlight_server::place_for_test(&mut world, kinds::PUMP, WARDENS, hall);
    wait(&mut world, 2, far);
    assert!(team_of(&world).holds(3));
    let machine = happens(&mut world, "machine").unwrap();
    wait(&mut world, 2, far);
    assert!(!team_of(&world).holds(3), "a broken machine still helps");
    let fix = lowlight_shared::mishaps::BOOK.kind(world.get::<Incident>(machine).unwrap()).unwrap().fix;
    let points = world.get::<Player>(warden).unwrap().points;
    wait(&mut world, fix as u32 + 2, hall + DVec3::new(2.4, 0.0, 0.0));
    assert!(world.get::<Incident>(machine).is_none() && team_of(&world).holds(3), "it is not mended");
    assert!(world.get::<Player>(warden).unwrap().points > points + 2.0);
    // A door that jams stays shut before somebody.
    let door = happens(&mut world, "door").unwrap();
    let at = world.get::<Spot>(door).unwrap().at;
    let open = |world: &World| {
        let mut doors = world.view::<(&das_doors::Door, &Spot)>();
        doors.find(|(_, (_, spot))| spot.at.distance(at) < 0.1).unwrap().1.0.open
    };
    wait(&mut world, 5, far);
    wait(&mut world, 4, at);
    assert_eq!(open(&world), 0.0, "it opens although it is jammed");
    wait(&mut world, 40, far);
    // Without power it takes several times as long.
    wait(&mut world, 5, at);
    assert!(open(&world) > 0.9, "it never opens again");
}

#[test]
fn somebody_on_a_well_steps_aside_for_the_pump_of_their_side() {
    let mut world = station(4);
    (0..60).for_each(|_| step(&mut world));
    let (well, _) = (DVec3::new(0.0, 0.0, 0.0), step(&mut world));
    let who = |world: &World, side| {
        let all = world.view::<(&Player, &Legs, &Health)>();
        all.map(|(who, _)| who).find(|who| world.get::<Side>(*who).unwrap().number == side).unwrap()
    };
    let (own, foe) = (who(&world, WARDENS), who(&world, BROOD));
    let mut try_with = |on_it: Entity, near: Entity| {
        world.get_mut::<Spot>(on_it).unwrap().at = well;
        world.get_mut::<Spot>(near).unwrap().at = well + DVec3::X * 6.0;
        let entity = team(&world, WARDENS).unwrap().0;
        world.get_mut::<Team>(entity).unwrap().ore = 100.0;
        world.refresh_all();
        lowlight_server::builds::order(&mut world, kinds::PUMP, WARDENS, well);
        let pumps = world.view::<(&Building, &Spot)>();
        let stands = pumps
            .filter(|(_, (it, _))| it.kind == kinds::PUMP)
            .any(|(_, (_, spot))| spot.at.distance(well) < 0.5);
        (stands, world.get::<Spot>(on_it).unwrap().at.distance(well))
    };
    assert!(!try_with(foe, own).0, "an enemy on the well is in the way");
    let (stands, far) = try_with(own, foe);
    assert!(stands && (0.8..3.0).contains(&far), "stands: {stands}, and the soldier is {far} m away");
}

/// Finds bots that stay in one spot for a long time, and says why they think they are there.
#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn bots_do_not_stand_around() {
    let games: Vec<_> = (0..6u32)
        .map(|seed| {
            std::thread::spawn(move || {
                let mut world = station(8);
                world.tick = 1 + seed * 7919;
                world.keep_notes(das_entity::Notes::default());
                lowlight_server::begin(&mut world);
                let start = world.tick;
                let mut since = std::collections::BTreeMap::<Entity, (DVec3, u32)>::new();
                let (mut lazy, mut all, mut worst) = (0, 0, Vec::new());
                while game(&world).stage == stage::PLAYING && world.tick < start + 8 * 3600 {
                    step(&mut world);
                    if !world.tick.is_multiple_of(60) {
                        continue;
                    }
                    let people = world.view::<(&lowlight_server::bots::Bot, &Spot, &Health)>();
                    let people: Vec<_> = people.map(|(who, (_, spot, _))| (who, spot.at)).collect();
                    since.retain(|who, _| people.iter().any(|(other, _)| other == who));
                    for (who, at) in people {
                        let (from, when) = since.entry(who).or_insert((at, world.tick));
                        if from.distance(at) > 2.0 {
                            (*from, *when) = (at, world.tick);
                        }
                        let still = (world.tick - *when) / 60;
                        all += 1;
                        lazy += u32::from(still >= 40);
                        if still == 40 {
                            let side = world.get::<Side>(who).unwrap().number;
                            worst.push(format!(
                                "{:>4} s: side {side} body {} at {:.1} {:.1} {:.1}: {:?}",
                                (world.tick - start) / 60,
                                world.get::<Player>(who).unwrap().kind,
                                at.x,
                                at.y,
                                at.z,
                                world
                                    .notes_about(who)
                                    .iter()
                                    .rev()
                                    .take(3)
                                    .map(|note| note.text.clone())
                                    .collect::<Vec<_>>()
                            ));
                        }
                    }
                }
                (lazy, all, worst)
            })
        })
        .collect();
    let (mut lazy, mut all) = (0, 0);
    for game in games {
        let (some, of, worst) = game.join().unwrap();
        (lazy, all) = (lazy + some, all + of);
        worst.iter().for_each(|line| println!("{line}"));
    }
    let part = f64::from(lazy) / f64::from(all) * 100.0;
    println!("bots stand around for {part:.1}% of the time");
    // It was 27% before they went round, strolled and knew how to get off a shelf.
    assert!(part < 3.0);
}

/// Shut with the torch, and open again: by force, or with the torch, and never by itself.
#[test]
fn a_door_can_be_welded_shut_and_opened_again() {
    use das_doors::Door;
    use das_game::Game;
    use lowlight_shared::{Input, Weld, button, welds};
    let mut world = station(0);
    let who = LowlightRules::join(&mut world, das_server::Account::default());
    step(&mut world);
    // A door that has power, seen from 2.6 metres before it.
    let all = world.view::<(&Door, &Spot)>().filter(|(_, (door, _))| door.powered);
    let (door, spot) = all.map(|(door, (_, spot))| (door, *spot)).next().unwrap();
    let stand = |world: &mut World| {
        let mut own = world.get_mut::<Spot>(who).unwrap();
        (own.at, own.turn) = (spot.at + spot.turn.turn(das_math::Vec3::Z * 2.6).wide(), spot.turn);
        world.get_mut::<das_combat::Arms>(who).unwrap().slot = 2;
    };
    let hold = |world: &mut World, seconds: f32, fires: bool| {
        for _ in 0..(seconds * 60.0) as u32 {
            stand(world);
            let buttons = if fires { button::FIRE } else { 0 };
            Lowlight::act_all(world, &[(who, Input { buttons, ..Input::default() })], TICK);
            step(world);
        }
    };
    let shut = |world: &World| {
        let door = world.get::<Door>(door).unwrap();
        door.locked && door.open == 0.0
    };
    hold(&mut world, 1.5, false);
    assert!(!shut(&world), "it opens for whoever stands before it");
    hold(&mut world, welds::TAKES * 0.5, true);
    hold(&mut world, welds::TAKES, false);
    assert!(!shut(&world), "half a seam does not hold");
    hold(&mut world, welds::TAKES + 3.0, true);
    assert!(shut(&world) && world.get::<Weld>(door).unwrap().shut, "going on does not cut it open again");
    hold(&mut world, 10.0, false);
    assert!(shut(&world));
    hold(&mut world, welds::CUTS + 0.5, true);
    hold(&mut world, 1.5, false);
    assert!(!shut(&world), "a torch opens it again");
    hold(&mut world, welds::TAKES + 0.5, true);
    let leaf = das_doors::leaves(&world, door)[0];
    for _ in 0..10 {
        assert!(shut(&world));
        world.tell(das_combat::Hurt {
            who: leaf,
            by: Entity::NONE,
            weapon: kinds::BITE,
            amount: welds::HOLDS / 9.5,
        });
        hold(&mut world, 0.1, false);
    }
    hold(&mut world, 1.5, false);
    assert!(!shut(&world), "enough blows break it");
    hold(&mut world, welds::TAKES + 0.5, true);
    hold(&mut world, 200.0, false);
    assert!(shut(&world), "it holds until somebody opens it");
}

/// Behind a welded door nobody is safe from the brood for long.
#[test]
fn the_brood_tears_a_welded_door_open() {
    use das_doors::Door;
    use lowlight_shared::{Weld, welds};
    let mut world = station(4);
    (0..60).for_each(|_| step(&mut world));
    let (door, spot) = world.view::<(&Door, &Spot)>().map(|(who, (_, spot))| (who, *spot)).next().unwrap();
    let weld = Weld { done: 1.0, shut: true, holds: welds::HOLDS, rests: 0.0, ..Weld::default() };
    lowlight_server::weld_for_test(&mut world, door, weld);
    let brood =
        world.view::<(&lowlight_server::bots::Bot, &Side)>().filter(|(_, (_, side))| side.number == BROOD);
    let brood: Vec<_> = brood.map(|(who, _)| who).collect();
    for (who, off) in brood.iter().zip([-0.9f32, 0.9]) {
        world.get_mut::<Spot>(*who).unwrap().at =
            spot.at + spot.turn.turn(das_math::Vec3::new(off, 0.1, 3.0)).wide();
    }
    let ticks = (0..60 * 60).find(|_| {
        step(&mut world);
        !world.has::<Weld>(door)
    });
    println!("open after {:?} s", ticks.map(|ticks| ticks / 60));
    assert!(ticks.is_some_and(|ticks| ticks > 60 * 3), "{ticks:?}");
}

/// Nobody gets through the blast door before they have learned how, and then it is open for the rest of the match.
#[test]
fn the_blast_door_holds_until_somebody_can_cut_it() {
    use das_game::Game;
    use lowlight_shared::{Blast, Input, button, welds};
    let mut world = station(0);
    let who = LowlightRules::join(&mut world, das_server::Account::default());
    step(&mut world);
    let (_, _, spot) = welds::blast(&world).expect("it is shut at first");
    let hold = |world: &mut World, seconds: f32| {
        for _ in 0..(seconds * 60.0) as u32 {
            let at = spot.at + spot.turn.turn(das_math::Vec3::Z * 2.6).wide();
            *world.get_mut::<Spot>(who).unwrap() = Spot { at, ..spot };
            world.get_mut::<das_combat::Arms>(who).unwrap().slot = 2;
            let input = Input { buttons: button::FIRE, ..Input::default() };
            Lowlight::act_all(world, &[(who, input)], TICK);
            step(world);
        }
    };
    hold(&mut world, 3.0);
    assert_eq!(welds::blast(&world).unwrap().1.cut, 0.0);
    let study = lowlight_shared::studies::needed_for(lowlight_shared::studies::Gives::Cuts);
    world.each::<&mut Team>(|_, mut team| team.knows |= 1 << study);
    hold(&mut world, welds::BLAST * 0.5);
    let half = welds::blast(&world).unwrap().1.cut;
    assert!((0.45..0.55).contains(&half), "{half}");
    hold(&mut world, welds::BLAST * 0.6);
    assert!(welds::blast(&world).is_none(), "it is open");
    lowlight_server::begin(&mut world);
    assert_eq!(world.view::<&Blast>().count(), 1, "a new match shuts it again");
}

/// No two matches are the same, each half of the station has as much ore as the other, and what is welded shut from before can
/// be walked around.
#[test]
fn every_match_is_another_and_all_are_fair() {
    use lowlight_server::chance;
    use std::collections::BTreeSet;
    let (mut seen, mut doors) = (BTreeSet::new(), BTreeSet::new());
    for number in 0..200_u32 {
        let start = map::start(1 + number % (map::STARTS.len() as u32 - 1));
        let closed = lowlight_shared::litter::litter(1 + number % 40).closed;
        assert!(closed.len() > 1, "the rules in lowlight.rules were not kept");
        let (wells, shut) = chance::secrets(start, &closed, u64::from(number)).unwrap();
        assert!([start.wardens.room, start.brood.room, 3].iter().all(|room| wells.contains(room)));
        let far = |room: u32, home: [f32; 2]| {
            let [x, z] = map::ROOMS[room as usize - 1].well;
            (x - home[0]).hypot(z - home[1])
        };
        let ours =
            wells.iter().filter(|room| far(**room, start.wardens.at) < far(**room, start.brood.at)).count();
        assert!((4..=7).contains(&ours), "{ours} of {} wells are nearer to the wardens", wells.len());
        assert!((6..=9).contains(&shut.len()), "{} doors are shut", shut.len());
        let all: Vec<usize> = closed.iter().copied().chain(shut.iter().map(|door| door.space)).collect();
        assert!(map::joined(&all), "somebody is shut in");
        doors.extend(shut.iter().map(|door| [door.at.x as i32, door.at.z as i32]));
        seen.insert((wells, shut.iter().map(|door| door.at.x as i32).collect::<Vec<_>>()));
    }
    println!("{} different matches of 200, with {} different doors", seen.len(), doors.len());
    assert!(seen.len() > 195 && doors.len() > 25);
}

#[test]
#[ignore = "prints how far all homes are from each other"]
fn how_far_apart() {
    let world = station(0);
    for start in 1..map::STARTS.len() as u32 {
        let pair = map::start(start);
        let fair = lowlight_server::fair::check(&world, start).unwrap();
        let near = map::starts(true).any(|near| std::ptr::eq(near, pair));
        let apart = fair.wells[pair.brood.room as usize - 1][0].unwrap();
        let mut sums = [0, 1].map(|side| {
            let mut all: Vec<f32> = fair.wells.iter().map(|walks| walks[side].unwrap_or(999.0)).collect();
            all.sort_by(f32::total_cmp);
            all[..5].iter().sum::<f32>()
        });
        sums.iter_mut().for_each(|sum| *sum = sum.round());
        let names = [pair.wardens.room, pair.brood.room].map(map::room_name);
        println!("{start} {names:?} {apart:.0} m, five wells {sums:?}{}", if near { ", near" } else { "" });
    }
}

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// A low way is worth its place if it saves the small ones a long walk.
#[test]
fn every_vent_is_a_short_cut() {
    let world = station(0);
    // One with a bend is made of several, and nobody can leave it where they meet.
    let mut whole: Vec<Vec<[f32; 2]>> = Vec::new();
    for [from, to] in map::vents() {
        match whole.iter_mut().find(|way| apart(way[way.len() - 1], from) < 0.6) {
            Some(way) => way.push(to),
            None => whole.push(vec![from, to]),
        }
    }
    let mut lazy = Vec::new();
    for way in &whole {
        let long: f32 = way.windows(2).map(|two| apart(two[0], two[1])).sum();
        // A step out of each mouth, where everybody walks.
        let last = way.len() - 1;
        let out = [(way[0], way[1]), (way[last], way[last - 1])].map(|(a, b)| {
            let part = apart(a, b);
            [a[0] + (a[0] - b[0]) / part * 1.6, a[1] + (a[1] - b[1]) / part * 1.6]
        });
        let around = lowlight_server::fair::between(&world, out[0], out[1]);
        let rooms = out.map(|[x, z]| map::room_name(map::room_at(x, z)));
        println!("{rooms:?}: {long:.0} m, or {around:.0?} m around");
        assert!(rooms.iter().all(|room| !room.is_empty()), "a vent ends in no room: {way:?}");
        // The one beside the blast door is the only way out of the den as long as that is shut.
        if rooms.contains(&"The Deep") {
            continue;
        }
        let around =
            around.unwrap_or_else(|| panic!("something stands before a mouth of the vent {rooms:?}"));
        if around < long + 24.0 {
            lazy.push(rooms);
        }
    }
    assert!(lazy.is_empty(), "these save nobody a walk: {lazy:?}");
}

#[test]
#[ignore = "prints how much each side moves in the first minutes, and what those who stand say"]
fn how_busy_they_are() {
    let mut world = station(5);
    world.keep_notes(das_entity::Notes::default());
    let mut before = std::collections::BTreeMap::<Entity, DVec3>::new();
    let mut idle = std::collections::BTreeMap::<(u32, u32, String), u32>::new();
    let mut share = std::collections::BTreeMap::<(u32, u32), [u32; 2]>::new();
    for second in 0..240_u32 {
        (0..60).for_each(|_| step(&mut world));
        let bots: Vec<_> = world
            .view::<(&Player, &Spot, &Side, &Health)>()
            .map(|(who, (_, spot, side, _))| (who, spot.at, side.number))
            .collect();
        for (who, at, side) in bots {
            let Some(last) = before.insert(who, at) else { continue };
            let slot = share.entry((side, second / 30)).or_default();
            slot[1] += 1;
            if last.distance(at) < 0.7 {
                slot[0] += 1;
                let notes = world.notes_about(who);
                let say = |topic: &str| {
                    notes
                        .iter()
                        .rev()
                        .find(|note| note.topic == topic)
                        .map_or(String::new(), |note| note.text.clone())
                };
                *idle
                    .entry((
                        side,
                        second / 60,
                        format!(
                            "{} | {}{}",
                            say("goal"),
                            say("errand"),
                            if world.get::<lowlight_server::bots::Bot>(who).is_some_and(|bot| bot.waits) {
                                " | WAITS"
                            } else {
                                ""
                            }
                        ),
                    ))
                    .or_default() += 1;
            }
        }
    }
    for ((side, part), [stands, all]) in share {
        println!("side {side} from {:>3} s: stands {:.0}%", part * 30, stands as f32 / all as f32 * 100.0);
    }
    let mut idle: Vec<_> = idle.into_iter().collect();
    idle.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    for ((side, minute, why), count) in idle.iter().take(24) {
        println!("{count:>4} s side {side} minute {minute}: {why}");
    }
}
