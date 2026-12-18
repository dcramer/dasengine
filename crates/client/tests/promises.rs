//! A real server and real sessions with a slow, uneven connection between them. No browser needed.

use das_client::Session;
use das_entity::{Entity, World, component};
use das_game::Game;
use das_math::{DVec3, Quat, Random, Vec3};
use das_place::{Place, Spot, move_places, seen_from};
use das_server::{Account, Host, Link, OtherEnd, Rules, link};
use std::collections::VecDeque;

component! {
    pub struct Input {
        push: Vec3 = Vec3::ZERO,
    }
    /// Wanders in a way that depends on where it is, so a wrong guess would grow.
    pub struct Mover: nearby predicted {
        velocity: Vec3 = Vec3::ZERO,
    }
    pub struct Bot {}
    /// A place where the wind blows in from outside.
    pub struct Windy: nearby {}
}

struct Gliders;

fn glide(world: &mut World, who: Entity, push: Vec3, seconds: f32) {
    let Some(mut mover) = world.get::<Mover>(who).copied() else { return };
    let Some(place) = world.get::<Spot>(who).map(|spot| spot.place) else { return };
    let outside = das_place::between(world, Entity::NONE, place);
    // Wind from outside. It turns with the room, so guessing the room wrongly would show.
    let wind = if world.has::<Windy>(place) { outside.direction(Vec3::X) } else { Vec3::ZERO };
    let Some(mut spot) = world.get_mut::<Spot>(who) else { return };
    let home = -spot.at.narrow();
    mover.velocity =
        mover.velocity * 0.97 + (push.shortened_to(1.0) * 20.0 + wind * 6.0 + home * 0.5) * seconds;
    spot.at += (mover.velocity * seconds).wide();
    if let Some(mut slot) = world.get_mut::<Mover>(who) {
        *slot = mover;
    }
}

impl Game for Gliders {
    const NAME: &'static str = "Gliders";
    type Input = Input;
    fn register(world: &mut World) {
        world.register::<Mover>();
        world.register::<Windy>();
    }
    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        glide(world, player, input.push, seconds);
    }
}

/// A room 100,000 km out. `TURNS` says whether it turns and flies.
struct Room<const TURNS: bool, const WINDY: bool = false>;

impl<const TURNS: bool, const WINDY: bool> Rules for Room<TURNS, WINDY> {
    type Game = Gliders;
    fn start(world: &mut World) {
        let motion = if TURNS {
            Place {
                spin: Vec3::new(0.0, std::f32::consts::FRAC_PI_6, 0.0),
                velocity: Vec3::new(900.0, 0.0, 0.0),
                ..Place::default()
            }
        } else {
            Place::default()
        };
        let room = world.spawn((Spot { at: DVec3::new(1e8, 0.0, 0.0), ..Spot::default() }, motion));
        if WINDY {
            world.insert(room, Windy {});
        }
        for i in 0..5 {
            let at = DVec3::new(f64::from(i), 0.0, 3.0);
            world.spawn((Spot { at, place: room, ..Spot::default() }, Mover::default(), Bot {}));
        }
    }
    fn join(world: &mut World, _: Account) -> Entity {
        let room = world.only::<Place>().unwrap();
        world
            .spawn((Spot { at: DVec3::new(1.0, 0.0, 0.0), place: room, ..Spot::default() }, Mover::default()))
    }
    fn tick(world: &mut World, seconds: f32) {
        let mut bots = Vec::new();
        world.each::<das_entity::With<Bot>>(|bot, ()| bots.push(bot));
        let phase = world.tick as f32 * 0.02;
        for (i, bot) in bots.into_iter().enumerate() {
            let turn = Quat::around(Vec3::Y, phase + i as f32);
            glide(world, bot, turn.turn(Vec3::X), seconds);
        }
        move_places(world, seconds);
    }
}

/// Carries messages with a delay that keeps changing.
struct Player {
    session: Session<Gliders>,
    end: OtherEnd,
    up: VecDeque<(f64, Vec<u8>)>,
    down: VecDeque<(f64, Vec<u8>)>,
    delay: f64,
    random: Random,
}

impl Player {
    fn new(delay: f64, seed: u64) -> (Self, Link) {
        let (server, end) = link();
        let session = Session::new();
        let up = VecDeque::from([(0.0, session.hello())]);
        (Self { session, end, up, down: VecDeque::new(), delay, random: Random::new(seed) }, server)
    }

    /// In order, as a WebSocket does.
    fn later(random: &mut Random, line: &VecDeque<(f64, Vec<u8>)>, now: f64, delay: f64) -> f64 {
        let arrival = now + delay / 2.0 + f64::from(random.between(0.0, 0.015));
        line.back().map_or(arrival, |(last, _)| arrival.max(*last))
    }

    fn frame(&mut self, now: f64) {
        for message in self.end.from.try_iter() {
            let when = Self::later(&mut self.random, &self.down, now, self.delay);
            self.down.push_back((when, message));
        }
        let mut answers = Vec::new();
        while self.down.front().is_some_and(|(when, _)| *when <= now) {
            let (_, message) = self.down.pop_front().unwrap();
            answers.extend(self.session.receive(&message, now).unwrap());
        }
        let push = Quat::around(Vec3::Y, now as f32).turn(Vec3::Z);
        answers.extend(self.session.act(now, |_, _| Input { push }));
        for answer in answers {
            let when = Self::later(&mut self.random, &self.up, now, self.delay);
            self.up.push_back((when, answer));
        }
        while self.up.front().is_some_and(|(when, _)| *when <= now) {
            let _ = self.end.to.try_send(self.up.pop_front().unwrap().1);
        }
    }
}

/// Runs for 20 seconds with pictures at 144 a second. Calls `watch` for each picture after the first 3 s.
fn play<const TURNS: bool, const WINDY: bool>(
    delay: f64,
    mut watch: impl FnMut(&Host<Room<TURNS, WINDY>>, &Session<Gliders>, f64),
) -> Session<Gliders> {
    let mut host = Host::<Room<TURNS, WINDY>>::new();
    let (mut player, server) = Player::new(delay, 5);
    host.connect(server);
    let mut ticks = 0_u32;
    for picture in 0..20 * 144_u32 {
        let now = f64::from(picture) / 144.0;
        while f64::from(ticks) / 60.0 <= now {
            host.step();
            ticks += 1;
        }
        player.frame(now);
        if now > 3.0 {
            watch(&host, &player.session, now);
        }
    }
    player.session
}

#[test]
fn a_turning_room_needs_no_more_corrections_than_a_still_one() {
    for delay in [0.0, 0.1, 0.25] {
        let still = play::<false, false>(delay, |_, _, _| {}).corrections;
        let turning = play::<true, false>(delay, |_, _, _| {}).corrections;
        assert!(still.checked > 300, "{still:?}");
        assert_eq!(still.wrong, 0, "the guess should match at {delay} s: {still:?}");
        assert_eq!(turning.wrong, 0, "turning must make no difference at {delay} s: {turning:?}");
    }
}

#[test]
fn what_happens_outside_is_guessed_too() {
    // When inputs come a tick late, the room has turned half a degree more than we thought. That much
    // cannot be known early. Anything beyond it can. 5 cm is the mark in docs/milestone-0.md.
    let windy = play::<true, true>(0.25, |_, _, _| {}).corrections;
    assert!(windy.checked > 300 && windy.wrong * 100 <= windy.checked && windy.worst < 0.05, "{windy:?}");
}

/// The largest change in speed between two pictures, for one thing seen from our own place.
fn roughest<const TURNS: bool>(delay: f64) -> f32 {
    let mut seen: Vec<Vec3> = Vec::new();
    let mut worst = 0.0_f32;
    let mut watched = None;
    play::<TURNS, false>(delay, |_, session, now| {
        let bot = *watched.get_or_insert_with(|| {
            session.world.view::<&Mover>().map(|(e, _)| e).find(|e| *e != session.me).unwrap()
        });
        let eye = session.shown(session.me, now).unwrap();
        let eye = Spot { at: DVec3::ZERO, ..eye };
        let at = session.seen::<Mover>(&eye, now).find(|(e, ..)| *e == bot).unwrap().2;
        seen.push(at);
        if let [.., a, b, c] = seen[..] {
            worst = worst.max(((c - b) - (b - a)).length() * 144.0);
        }
    });
    worst
}

#[test]
fn others_move_smoothly_on_an_uneven_connection() {
    let (still, turning) = (roughest::<false>(0.1), roughest::<true>(0.1));
    assert!(still < 0.6, "a jolt of {still} m/s in a still room");
    assert!(turning < 0.6, "a jolt of {turning} m/s in a turning room");
}

#[test]
fn everyone_agrees_about_the_past() {
    // What is shown is where the server had it, a fraction of a second ago.
    let mut history: VecDeque<Vec<DVec3>> = VecDeque::new();
    let mut worst = 0.0_f64;
    play::<true, false>(0.1, |host, session, now| {
        let bots: Vec<Entity> = host.world.view::<das_entity::With<Bot>>().map(|(e, _)| e).collect();
        history.push_back(bots.iter().map(|bot| host.world.get::<Spot>(*bot).unwrap().at).collect());
        if history.len() > 60 {
            history.pop_front();
            for (i, bot) in bots.iter().enumerate() {
                let shown = session.shown(*bot, now).unwrap().at;
                let path = history.iter().zip(history.iter().skip(1)).map(|(a, b)| {
                    let (a, way) = (a[i], b[i] - a[i]);
                    let along =
                        if way == DVec3::ZERO { 0.0 } else { (shown - a).dot(way) / way.length_squared() };
                    (a + way * along.clamp(0.0, 1.0)).distance(shown)
                });
                let closest = path.fold(f64::MAX, f64::min);
                worst = worst.max(closest);
            }
        }
    });
    assert!(worst < 0.05, "shown {worst} m from anywhere it has been");
}

#[test]
fn an_old_page_is_told_to_reload() {
    let mut host = Host::<Room<false>>::new();
    let (server, end) = link();
    host.connect(server);
    end.to.send(das_net::FromPlayer::Hello { protocol: 1, key: [0; 16] }.to_bytes()).unwrap();
    host.step();
    let mut session = Session::<Gliders>::new();
    session.receive(&end.from.try_recv().unwrap(), 0.0).unwrap();
    assert!(session.outdated && session.refused.unwrap().contains("Reload"));
}

#[test]
fn going_back_in_time_does_not_confuse_the_browser() {
    let mut host = Host::<Room<true>>::new().recorded();
    let (mut player, server) = Player::new(0.1, 5);
    host.connect(server);
    for tick in 0..1200_u32 {
        if tick == 700 {
            host.go_back(400).unwrap();
        }
        host.step();
        player.frame(f64::from(tick) / 60.0);
    }
    let session = &player.session;
    let (truth, shown) =
        (host.world.get::<Spot>(session.me).unwrap(), session.world.get::<Spot>(session.me).unwrap());
    assert!(truth.at.distance(shown.at) < 3.0, "{} m apart", truth.at.distance(shown.at));
    assert!(session.corrections.wrong <= 3, "{:?}", session.corrections);
    assert_eq!(session.world.count(), host.world.count());
}

#[test]
fn seen_from_agrees_with_places() {
    let session = play::<true, false>(0.0, |_, _, _| {});
    let me = *session.world.get::<Spot>(session.me).unwrap();
    assert!(seen_from(&session.world, &me, Entity::NONE).0.x > 1e8);
}

/// The server hangs up on whoever says nothing for 20 seconds. While somebody has paused it, a page has to go on saying
/// that it is there, and plays on from the same moment afterwards.
#[test]
fn a_server_that_stands_still_is_waited_for() {
    let mut host = Host::<Room<true>>::new();
    let (mut player, server) = Player::new(0.03, 5);
    host.connect(server);
    player.end.to.send(player.session.hello()).unwrap();
    let push = |_: &World, _: Entity| Input { push: Vec3::X };
    let mut spoke = 0.0;
    let mut longest = 0.0_f64;
    let (mut me, mut before) = (Entity::NONE, 0);
    for tick in 0..60 * 50 {
        let now = f64::from(tick) / 60.0;
        let paused = (5.0..45.0).contains(&now);
        if !paused {
            host.step();
        }
        for message in player.end.from.try_iter() {
            if let Some(answer) = player.session.receive(&message, now).unwrap() {
                let _ = player.end.to.try_send(answer);
            }
        }
        if let Some(inputs) = player.session.act(now, push) {
            assert!(player.end.to.try_send(inputs).is_ok(), "it says too much after {now} s");
            longest = longest.max(now - spoke);
            spoke = now;
        }
        if tick == 60 * 5 - 1 {
            (me, before) = (player.session.me, player.session.world.tick);
        }
    }
    println!("the longest silence was {longest:.2} s");
    assert!(longest < 2.0 && 50.0 - spoke < 1.0, "{longest} s, and nothing after {spoke} s");
    assert_eq!(player.session.me, me, "it did not have to join again");
    assert!(
        player.session.world.tick > before + 200,
        "time goes on: {before}, {}",
        player.session.world.tick
    );
}

/// Behind another tab a page speaks only twice a second. It keeps its place in the world, does nothing in a hurry, and
/// plays on at once when somebody looks at it again.
#[test]
fn a_hidden_page_stays_in_the_world() {
    let mut host = Host::<Room<true>>::new();
    let (mut player, server) = Player::new(0.03, 5);
    host.connect(server);
    player.end.to.send(player.session.hello()).unwrap();
    let (mut me, mut most, mut left, mut after) = (Entity::NONE, 0, 0, 0);
    for tick in 0..60 * 50 {
        host.step();
        let now = f64::from(tick) / 60.0;
        let hidden = (5.0..45.0).contains(&now);
        if hidden && tick % 30 != 0 {
            continue;
        }
        for message in player.end.from.try_iter() {
            if let Some(answer) = player.session.receive(&message, now).unwrap() {
                assert!(player.end.to.try_send(answer).is_ok(), "it says too much after {now} s");
            }
        }
        let mut asked = 0;
        let inputs = player.session.act(now, |_, _| {
            asked += 1;
            Input::default()
        });
        if let Some(inputs) = inputs {
            assert!(player.end.to.try_send(inputs).is_ok(), "the server does not listen after {now} s");
        }
        if now < 5.0 {
            (me, left) = (player.session.me, player.session.world.tick);
        } else if hidden {
            most = most.max(asked);
        } else {
            after += asked;
        }
    }
    assert_eq!(player.session.me, me, "it did not have to join again");
    assert!(
        player.session.world.tick > left + 60 * 40,
        "it knows what happened: {left}, {}",
        player.session.world.tick
    );
    assert!((1..=2).contains(&most), "{most} inputs at once");
    assert!(after > 60 * 4, "only {after} inputs in the 5 s after it came back");
}
