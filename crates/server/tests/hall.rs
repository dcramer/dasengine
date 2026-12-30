//! Who goes to which world.
#![cfg(feature = "serve")]

mod online;

use das_math::Random;
use das_server::{Account, Hall, Settings, Skill, serve};
use online::{Online, PairRules, ask, ask_map, open};
use std::{collections::BTreeMap, net::TcpStream, time::Duration};

fn person(i: u64) -> Account {
    Account(1000 + i)
}

fn hall(most: usize, players: usize) -> Hall<u32> {
    let mut hall = Hall::new(most, players, 5);
    hall.start(0.0, |number| number);
    hall
}

/// The world somebody gets without an invitation.
fn enter(hall: &mut Hall<u32>, who: Account, now: f64) -> Result<u32, String> {
    hall.enter((who, Skill::default()), "", now, |number| number).map(|way| way.world)
}

#[test]
fn people_play_together_and_a_full_world_starts_another() {
    let mut hall = hall(3, 4);
    let worlds: Vec<u32> = (0..12).map(|i| enter(&mut hall, person(i), 0.0).unwrap()).collect();
    assert_eq!(worlds, [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3]);
    let why = enter(&mut hall, person(99), 0.0).unwrap_err();
    assert!(why.contains("Every world is full") && why.contains("Try again"), "{why}");
    // One leaves the first world and two the second. The fuller one gets the next.
    hall.leave(1, person(0), 1.0);
    hall.leave(2, person(4), 1.0);
    hall.leave(2, person(5), 1.0);
    assert_eq!([20, 21, 22].map(|i| enter(&mut hall, person(i), 2.0).unwrap()), [1, 2, 2]);
}

#[test]
fn a_lost_connection_finds_its_world_again() {
    let mut hall = hall(4, 4);
    for i in 0..6 {
        enter(&mut hall, person(i), 0.0).unwrap();
    }
    hall.leave(2, person(5), 10.0);
    hall.leave(1, person(0), 10.0);
    // The first world is fuller, but this person was in the second.
    assert_eq!(enter(&mut hall, person(5), 100.0), Ok(2));
    // Someone who comes back much later is like anyone else.
    hall.leave(2, person(5), 110.0);
    assert_eq!(enter(&mut hall, person(5), 400.0), Ok(1));
    // Nobody can tell two guests apart.
    hall.leave(1, person(5), 401.0);
    assert_eq!(enter(&mut hall, Account::GUEST, 402.0), Ok(1));
    hall.leave(1, Account::GUEST, 403.0);
    assert_eq!(enter(&mut hall, person(5), 404.0), Ok(1));
}

#[test]
fn an_invitation_brings_friends_together_or_says_why_not() {
    let mut hall = hall(3, 3);
    let friend = hall.enter((person(0), Skill::default()), "", 0.0, |number| number).unwrap();
    hall.start(0.0, |number| number);
    for i in 1..3 {
        enter(&mut hall, person(i), 0.0).unwrap();
    }
    let why =
        hall.enter((person(3), Skill::default()), &friend.invitation, 0.0, |number| number).unwrap_err();
    assert!(why.contains("invited to is full") && why.contains("without the invitation"), "{why}");
    hall.leave(1, person(2), 1.0);
    let small = friend.invitation.to_lowercase();
    assert_eq!(hall.enter((person(3), Skill::default()), &small, 1.0, |number| number).unwrap().world, 1);
    // It also opens a world that takes no newcomers.
    hall.leave(1, person(3), 2.0);
    hall.tell(1, false);
    assert_eq!(enter(&mut hall, person(4), 2.0), Ok(2));
    assert_eq!(
        hall.enter((person(5), Skill::default()), &friend.invitation, 2.0, |number| number).unwrap().world,
        1
    );
    // One for a world that is over is no reason to turn somebody away.
    assert_eq!(hall.enter((person(6), Skill::default()), "NOSUCH1", 2.0, |number| number).unwrap().world, 2);
}

#[test]
fn an_evening_loses_nobody_and_overfills_nothing() {
    let mut random = Random::new(3);
    let mut hall = hall(5, 8);
    let mut where_are: BTreeMap<u64, u32> = BTreeMap::new();
    let mut open = vec![1_u32];
    let (mut refused, mut ended, mut most) = (0, 0, 0);
    for step in 0..20_000 {
        let now = f64::from(step);
        // Busy at first, then quieter.
        let crowd = if step < 12_000 { 60 } else { 9 };
        let who = u64::from(random.below(60));
        // Most people stay for a while, and later they go home.
        let stays = step < 12_000 && random.below(4) > 0;
        if let Some(world) = where_are.get(&who).copied() {
            if !stays {
                where_are.remove(&who);
                hall.leave(world, person(who), now);
            }
        } else if where_are.len() < crowd {
            let result = hall.enter((person(who), Skill::default()), "", now, |number| {
                open.push(number);
                number
            });
            match result {
                Ok(way) => {
                    assert!(way.world == way.door && open.contains(&way.world), "it is over");
                    where_are.insert(who, way.world);
                }
                Err(_) => {
                    refused += 1;
                    assert_eq!(where_are.len(), 40, "there was room");
                }
            }
        }
        for world in open.clone() {
            let here = where_are.values().filter(|other| **other == world).count();
            assert!(here <= 8);
            if hall.may_end(world, now) {
                assert!(here == 0 && world != 1);
                open.retain(|other| *other != world);
                ended += 1;
            }
        }
        most = most.max(open.len());
        assert!(open.len() <= 5);
    }
    assert!(refused > 50 && ended > 2 && most == 5, "{refused} {ended} {most}");
}

const ADDRESS: &str = "127.0.0.1:17813";

#[test]
fn a_server_runs_several_worlds() {
    std::thread::spawn(|| {
        serve::<PairRules>(Settings {
            address: ADDRESS.to_owned(),
            files: "nowhere".into(),
            reports: None,
            quick: None,
            tools: true,
            names: Vec::new(),
            people: None,
            here: 0,
            neighbours: Vec::new(),
            secret: String::new(),
            keep: None,
            worlds: 2,
            finish: 0.0,
        })
    });
    while TcpStream::connect(ADDRESS).is_err() {
        std::thread::sleep(Duration::from_millis(20));
    }
    let ann = Online::come(ADDRESS, 1, "");
    let bob = Online::come(ADDRESS, 2, "");
    let cat = Online::come(ADDRESS, 3, "");
    assert_eq!(ann.session.invitation, bob.session.invitation);
    assert_ne!(ann.session.invitation, cat.session.invitation);
    let dan = Online::come(ADDRESS, 4, &cat.session.invitation);
    assert_eq!(dan.session.invitation, cat.session.invitation);
    let late = Online::come(ADDRESS, 5, "");
    assert!(late.session.me.is_none() && late.session.refused.unwrap().contains("Every world is full"));

    let list = ask(ADDRESS, "worlds");
    assert!(list.contains("world 1: 2 of 2") && list.contains("world 2: 2 of 2"), "{list}");
    // Each world answers for itself.
    let look = |world: &str| ask(ADDRESS, &format!("{world} look {}", cat.session.me));
    assert!(!look("@2").contains("FAILED"), "{}", look("@2"));
    assert!(ask(ADDRESS, "@7 look").contains("there is no world 7"));
    // As a page, too.
    let page = open(ADDRESS, &format!("/why/@2/{}", cat.session.me));
    assert!(page.starts_with("HTTP/1.1 200") && page.contains("nothing was noted about"), "{page}");
    assert!(open(ADDRESS, "/why/@7").contains("there is no world 7"));
    // The map is for our own page only, and only for moving things.
    let page = open(ADDRESS, "/map");
    assert!(page.starts_with("HTTP/1.1 200") && page.contains("script-src 'self'"), "{page}");
    assert!(open(ADDRESS, "/map/map.js").contains("text/javascript"));
    let own = format!("http://{ADDRESS}");
    let map = ask_map(ADDRESS, &own, "@2 look above");
    assert!(map.starts_with("HTTP/1.1 200") && map.contains(&format!("\n{} 0 0 0", cat.session.me)), "{map}");
    assert!(ask_map(ADDRESS, "http://elsewhere.example", "@2 look above").contains("403"));
    assert!(ask_map(ADDRESS, &own, "@2 stop").contains("403"));

    // Whoever left makes room, and finds the way back.
    drop(bob);
    std::thread::sleep(Duration::from_millis(300));
    let bob = Online::come(ADDRESS, 2, "");
    assert_eq!(bob.session.invitation, ann.session.invitation);
}

/// People come and go all evening. Those who are good should mostly meet others who are, and nobody waits longer for it.
#[test]
fn people_meet_others_who_are_about_as_good() {
    let evening = |knows: bool| {
        let mut random = Random::new(8);
        let mut hall = hall(6, 10);
        let truth: Vec<f32> =
            (0..400).map(|_| 25.0 + 7.0 * (random.between(-1.0, 1.0) + random.between(-1.0, 1.0))).collect();
        let mut here: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        let (mut apart, mut times, mut alone) = (0.0, 0, 0);
        for step in 0..12_000 {
            let now = f64::from(step) * 5.0;
            let who = random.below(400) as usize;
            let there = here.iter().find(|(_, people)| people.contains(&who)).map(|(world, _)| *world);
            if let Some(world) = there {
                here.get_mut(&world).unwrap().retain(|other| *other != who);
                hall.leave(world, person(who as u64), now);
            } else if here.values().map(Vec::len).sum::<usize>() < 45 {
                let skill = if knows { Skill { guess: truth[who], unsure: 1.5 } } else { Skill::default() };
                let way = hall.enter((person(who as u64), skill), "", now, |number| number).unwrap();
                let people = here.entry(way.world).or_default();
                people.push(who);
                alone += u32::from(people.len() == 1);
            }
            for people in here.values().filter(|people| people.len() > 1 && step > 1000) {
                let mean = people.iter().map(|who| truth[*who]).sum::<f32>() / people.len() as f32;
                apart +=
                    people.iter().map(|who| (truth[*who] - mean).abs()).sum::<f32>() / people.len() as f32;
                times += 1;
            }
            for world in here.keys().copied().collect::<Vec<_>>() {
                if hall.may_end(world, now) {
                    here.remove(&world);
                }
            }
        }
        (apart / times as f32, alone)
    };
    let ((blind, alone_before), (known, alone)) = (evening(false), evening(true));
    println!(
        "from the middle of their world: {blind:.2} without skill, {known:.2} with it. Came to an empty world: {alone_before} and {alone}"
    );
    assert!(known < blind * 0.6, "{known} and {blind}");
    assert!(alone <= alone_before + 10, "{alone} and {alone_before}");
}
