//! Hundreds of real fighters in one match, each with a connection of their own.

use das_combat::{Health, Side};
use das_entity::{Entity, World};
use das_game::{new_world, write_input};
use das_net::{FromPlayer, ToPlayer, protocol};
use das_paths::{Goal, Waypoint};
use das_server::{Host, OtherEnd, link};
use lowlight_server::{
    LowlightRules, Settings,
    bots::{self, Bot},
};
use lowlight_shared::{BROOD, Input, Lowlight, Match, Player, WARDENS, stage};
use std::{collections::BTreeMap, time::Instant};

/// Someone who plays over a connection. A bot's head tells them what to do, but outside of the server and off the clock,
/// as if it were a person.
struct Guest {
    end: OtherEnd,
    me: Entity,
    head: Bot,
    /// Where the head is going. People find their own way, so the server must not look for one.
    way: Option<(Goal, Vec<Waypoint>)>,
    sent: u32,
    newest: u32,
    before: u32,
    bytes: usize,
    packets: usize,
}

impl Guest {
    fn hear(&mut self) {
        for message in self.end.from.try_iter() {
            if let Ok(ToPlayer::Welcome { player, .. }) = ToPlayer::from_bytes(&message) {
                self.me = player;
            }
            self.bytes += message.len();
            if message[0] != 1 {
                continue;
            }
            self.packets += 1;
            let number = u32::from_le_bytes(message[1..5].try_into().unwrap());
            let gone = number - self.newest;
            self.before =
                if self.newest == 0 || gone > 31 { 0 } else { self.before << gone | 1 << (gone - 1) };
            self.newest = number;
            let got = FromPlayer::Got { newest: self.newest, before: self.before };
            let _ = self.end.to.try_send(got.to_bytes());
        }
    }
}

/// Seconds, as a real server's clock.
fn clock() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn at(list: &mut [f64], part: f64) -> f64 {
    list.sort_by(f64::total_cmp);
    list[((list.len() - 1) as f64 * part) as usize]
}

/// Other programs may use this many cores before a slow run is blamed on them.
const QUIET: f64 = 0.5;

/// Seconds that programs other than this one have used on all cores since the computer started. 0 where that is not known.
/// It only sees what runs in the same Linux: under WSL, Windows programs do not show.
fn used_by_others() -> f64 {
    let numbers = |path: &str| -> Vec<f64> {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        // The name of a program is in brackets and may have spaces.
        let text = text.lines().next().map(|line| line.rsplit(") ").next().unwrap_or(line).to_owned());
        text.unwrap_or_default().split_whitespace().filter_map(|word| word.parse().ok()).collect()
    };
    let (all, own) = (numbers("/proc/stat"), numbers("/proc/self/stat"));
    // user, nice, system, then idle and waiting, then interrupts. Of our own: user and system, after its state.
    let sum = |list: &[f64], which: &[usize]| which.iter().filter_map(|i| list.get(*i)).sum::<f64>();
    (sum(&all, &[0, 1, 2, 5, 6, 7]) - sum(&own, &[10, 11])).max(0.0) / 100.0
}

/// What a match with so many costs the server, in milliseconds: a typical step, and the slowest 1 in 100. Then how many
/// cores other programs used meanwhile.
fn fight(people: u32, bots: u32) -> (f64, f64, f64) {
    let mut host = Host::<LowlightRules>::new().with_clock(clock);
    let count = people + bots;
    let settings = host.world.only::<Settings>().unwrap();
    host.world.get_mut::<Settings>(settings).unwrap().each_side = count / 2;
    let hello = FromPlayer::Hello { protocol: protocol(&new_world::<Lowlight>()), key: [0; 16] }.to_bytes();
    let mut guests: Vec<Guest> = (0..people)
        .map(|_| {
            let (server, end) = link();
            host.connect(server);
            end.to.send(hello.clone()).unwrap();
            let (me, head) = (Entity::NONE, Bot::default());
            Guest { end, me, head, way: None, sent: 0, newest: 0, before: 0, bytes: 0, packets: 0 }
        })
        .collect();
    let (mut steps, mut parts) = (Vec::new(), [Vec::new(), Vec::new(), Vec::new()]);
    let mut others = (0.0, 0.0);
    let mut alive = Vec::new();
    // Half a minute until the two sides meet, and then half a minute of fighting.
    let (meet, end) = (60 * 30, 60 * 60);
    for tick in 0..end {
        if tick == meet {
            others = (used_by_others(), clock());
            guests.iter_mut().for_each(|guest| (guest.bytes, guest.packets) = (0, 0));
        }
        let start = clock();
        host.step();
        if tick >= meet {
            steps.push((clock() - start) * 1e3);
            let times = host.times;
            if let Ok(path) = std::env::var("CROWD_STEPS") {
                use std::io::Write as _;
                let mut file = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
                let (a, b, c) = (times.listening * 1e3, times.rules * 1e3, times.sending * 1e3);
                writeln!(file, "{people} {tick} {a:.3} {b:.3} {c:.3} {:.0}", host.packets_per_second())
                    .unwrap();
            }
            for (list, part) in parts.iter_mut().zip([times.listening, times.rules, times.sending]) {
                list.push(part * 1e3);
            }
            if tick % 60 == 0 {
                alive.push(host.world.view::<(&Player, &Health)>().count() as f64);
            }
        }
        guests.iter_mut().for_each(Guest::hear);
        play_for(&mut host.world, &mut guests);
    }
    let others = (used_by_others() - others.0) / (clock() - others.1);
    let sides = [WARDENS, BROOD].map(|side| {
        host.world.view::<(&Player, &Side)>().filter(|(_, (_, s))| s.number == side).count() as u32
    });
    let (typical, slow) = (at(&mut steps, 0.5), at(&mut steps, 0.99));
    let [listening, rules, sending] = &mut parts;
    println!("{people} people and {bots} bots, {:.0} alive at a time", at(&mut alive, 0.5));
    println!("  a typical step takes {typical:.2} ms, the slowest 1 in 100 {slow:.2} ms");
    println!("  meanwhile other programs used {others:.1} cores");
    println!(
        "  typical: {:.2} listening, {:.2} rules, {:.2} sending",
        at(listening, 0.5),
        at(rules, 0.5),
        at(sending, 0.5)
    );
    println!(
        "  slowest 1 in 100: {:.2} listening, {:.2} rules, {:.2} sending",
        at(listening, 0.99),
        at(rules, 0.99),
        at(sending, 0.99)
    );
    if people > 0 {
        let mut each: Vec<f64> = guests.iter().map(|guest| guest.bytes as f64 * 8.0 / 30_000.0).collect();
        let packets =
            guests.iter().map(|guest| guest.packets).sum::<usize>() as f64 / 30.0 / f64::from(people);
        println!("  each gets {:.0} kbit/s in {packets:.0} packets a second", at(&mut each, 0.5));
        assert!(packets >= 9.5, "each gets only {packets:.1} packets a second");
    }
    assert_eq!(sides, [count / 2; 2]);
    let game = host.world.view::<&Match>().next().map(|(_, game)| *game).unwrap();
    assert_eq!(game.stage, stage::PLAYING, "the match is still going on");
    (typical, slow, others)
}

/// Lets the heads look at the world, and sends what they want.
fn play_for(world: &mut World, guests: &mut [Guest]) {
    for guest in guests.iter_mut() {
        // Does nothing before they have joined.
        world.insert(guest.me, guest.head);
        if let Some((goal, way)) = guest.way.take() {
            world.insert(guest.me, goal);
            world.list_set(guest.me, &way);
        }
    }
    world.refresh_all();
    let mut inputs: BTreeMap<Entity, Input> = bots::inputs(world, 1.0 / 60.0).into_iter().collect();
    for guest in guests {
        guest.head = world.get_or_default(guest.me);
        world.remove::<Bot>(guest.me);
        if let Some(goal) = world.get::<Goal>(guest.me).copied() {
            guest.way = Some((goal, world.list::<Waypoint>(guest.me).to_vec()));
            das_paths::stop(world, guest.me);
        }
        guest.sent += 1;
        let input = write_input(&inputs.remove(&guest.me).unwrap_or_default());
        let message = FromPlayer::Inputs { last: guest.sent, inputs: vec![input] };
        let _ = guest.end.to.try_send(message.to_bytes());
    }
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_250_fighters() {
    let count = std::env::var("FIGHTERS").ok().and_then(|text| text.parse().ok()).unwrap_or(250);
    for (people, bots) in [(count, 0), (0, count)] {
        // Other programs take cores away for a moment, and then the step that waits is slow. Such a run says nothing about
        // the engine, so it is done again. One that is slow by itself fails at once.
        for left in (0..5).rev() {
            let (typical, slow, others) = fight(people, bots);
            if slow < 8.0 {
                break;
            }
            assert!(
                others > QUIET && left > 0,
                "1 in 100 steps takes {slow:.1} ms, and a typical one {typical:.1}. The budget is 8 ms. Other programs used {others:.1} cores"
            );
            println!("  too slow, but not alone on this machine: measuring again");
        }
    }
}
