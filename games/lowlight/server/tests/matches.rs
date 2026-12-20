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
    world.get_mut::<Settings>(settings).unwrap().each_side = each_side;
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

/// First everybody builds. Whoever looks for a fight has to go and find one.
#[test]
fn a_match_begins_quietly() {
    let mut world = station(8);
    (0..60 * 100).for_each(|_| step(&mut world));
    let kills: u32 = world.view::<&Score>().map(|(_, score)| score.kills).sum();
    assert!(kills <= 2, "{kills} kills in the first 100 seconds");
    for side in [WARDENS, BROOD] {
        assert!(team(&world, side).unwrap().1.wells >= 2, "side {side} did not build");
    }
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
    (0..5).for_each(|_| step(&mut world));
    let who = world.view::<(&Player, &Side)>().find(|(_, (_, side))| side.number == WARDENS).unwrap().0;
    let entity = team(&world, WARDENS).unwrap().0;
    world.get_mut::<Team>(entity).unwrap().ore = 60.0;
    let ask = |world: &mut World, number: u32| {
        let order = order::STUDY + number;
        world.tell(Order { player: who, order, target: Entity::NONE, point: DVec3::ZERO });
        step(world);
    };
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
    world.get_mut::<Team>(entity).unwrap().studied = 44.0;
    (0..61).for_each(|_| step(&mut world));
    let now = *world.get::<Team>(entity).unwrap();
    assert!(now.knows(1) && now.may_study().any(|number| number == 3), "{now:?}");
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
                lowlight_server::begin(&mut world);
                let mut shots = std::collections::BTreeMap::<u32, [f32; 3]>::new();
                let start = world.tick;
                while game(&world).stage == stage::PLAYING && world.tick < start + 25 * 3600 {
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
                    }
                }
                let kills = [WARDENS, BROOD].map(|side| {
                    world.view::<&Score>().filter(|(_, s)| s.side == side).map(|(_, s)| s.kills).sum::<u32>()
                });
                (game(&world).winner, (world.tick - start) / 60, kills, shots)
            })
        })
        .collect();
    let games: Vec<_> = games.into_iter().map(|game| game.join().unwrap()).collect();
    let mut shots = std::collections::BTreeMap::<u32, [f32; 3]>::new();
    for (winner, seconds, kills, of) in &games {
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
    let kills = games.iter().fold([0, 0], |sum, (_, _, kills, _)| [sum[0] + kills[0], sum[1] + kills[1]]);
    let part = f64::from(kills[0]) / f64::from(kills[0] + kills[1]);
    assert!((0.4..0.6).contains(&part), "wardens have {part:.2} of all kills");
    // Of 36 matches each, wardens won 17 with 4 on each side, and 16 with 8.
    assert!(wins.iter().all(|wins| *wins >= 2), "one side hardly ever wins: {wins:?}");
    assert!(wins[0] + wins[1] >= 11, "too many matches never end: only {wins:?} of 12 did");
}

#[test]
fn the_map_is_fair_and_every_room_can_be_reached() {
    let world = station(0);
    let fair = lowlight_server::fair::check(&world).unwrap();
    println!("{}", fair.told());
    let large = |patches: &[das_paths::Patch]| {
        patches.iter().any(|patch| !patch.open && patch.square_metres >= lowlight_server::fair::SMALL)
    };
    assert!(!large(&fair.survey.cut_off) && !large(&fair.survey.traps), "{}", fair.survey.told(4.0));
    let far: Vec<[f32; 2]> = fair.wells.iter().map(|walks| walks.map(|far| far.expect("no way"))).collect();
    // Each side has about the same walks as the other, in some order. The map is not a mirror, so they can differ a little.
    // Who wins is measured in `matches_are_fair`.
    let mut sides = [0, 1].map(|side| far.iter().map(|walks| walks[side]).collect::<Vec<_>>());
    sides.iter_mut().for_each(|walks| walks.sort_by(f32::total_cmp));
    for (a, b) in sides[0].iter().zip(&sides[1]) {
        assert!((a - b).abs() < a.max(*b) * 0.10 + 8.0, "one side walks {a} m and the other {b} m");
    }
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
        for x in -26..=26 {
            for z in -26..=26 {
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
                let home = DVec3::new(f64::from(map::HEART_AT[0]), 0.0, f64::from(map::HEART_AT[1]) + 4.0);
                world.get_mut::<Spot>(who).unwrap().at = if side == WARDENS { at } else { home };
            }
            step(world);
        };
        let core = DVec3::new(f64::from(map::CORE_AT[0]), 0.0, f64::from(map::CORE_AT[1]) + 4.0);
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
        assert!(before >= 4, "{before} rooms are lit at first");
        while world.tick < soon + 90 {
            go(&mut world, core);
        }
        let some = lit(&world);
        assert!((1..before).contains(&some), "{some} of {before} rooms after a second and a half");
        while world.tick < soon + 60 * 20 {
            go(&mut world, core);
        }
        assert_eq!(lit(&world), 0, "somewhere there is still light");
        let ore = |world: &World, side: u32| {
            world.view::<&Team>().find(|(_, team)| team.side == side).unwrap().1.ore
        };
        let had = [ore(&world, WARDENS), ore(&world, BROOD)];
        let from = world.tick;
        while lit(&world) == 0 && world.tick < from + 3600 * 3 {
            go(&mut world, if restarts { PANEL } else { core });
        }
        let took = (world.tick - from) as f32 / 60.0;
        let got = [ore(&world, WARDENS) - had[0], ore(&world, BROOD) - had[1]];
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
    let far = DVec3::new(f64::from(map::CORE_AT[0]), 0.0, f64::from(map::CORE_AT[1]) + 4.0);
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
    wait(&mut world, 2, at);
    assert!(open(&world) > 0.9, "it never opens again");
}
