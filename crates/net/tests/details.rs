//! Small promises that are easy to break. Most were found by an agent that planted bugs without seeing our tests.

use das_entity::*;
use das_math::{DVec3, Quat, Vec3};
use das_net::*;
use das_place::{Place, Spot};
use std::io::Cursor;
component! {
    pub struct Look: nearby { a: u32 = 0 }
    pub struct Lamp: nearby { on: u32 = 0 }
    pub struct Gate: nearby { exact: f64 = 0.0, open: bool = false, s1: bool = false, s2: u16 = 0, s3: u32 = 0 }
}
mod v1 {
    das_entity::component! { pub struct K { a: u32 = 0 } }
}
mod v2 {
    das_entity::component! { pub struct K { a: f32 = 0.0 } }
}
fn world() -> World {
    let mut w = World::new();
    w.register::<Spot>();
    w.register::<Place>();
    w.register::<OwnedBy>();
    w.register::<Look>();
    w.register::<Lamp>();
    w.register::<Gate>();
    w.tick = 1;
    w
}
fn at(x: f64, z: f64) -> Spot {
    Spot { at: DVec3::new(x, 0.0, z), ..Spot::default() }
}
struct Pair {
    s: World,
    c: World,
    near: Nearby,
    v: Viewer,
    r: Receiver,
    me: Entity,
    limit: usize,
}
impl Pair {
    fn new() -> Self {
        let mut s = world();
        let me = s.spawn(at(0.0, 0.0));
        Self {
            s,
            c: world(),
            near: Nearby::default(),
            v: Viewer::new(me),
            r: Receiver::new(),
            me,
            limit: 1600,
        }
    }
    fn packet(&mut self) -> Vec<u8> {
        self.near.refresh(&self.s);
        let eye = *self.s.get::<Spot>(self.me).unwrap();
        let rel = self.near.to(&self.s, self.me, &eye, 150.0);
        self.v.update(&self.s, &self.near, &rel, Used::default(), self.limit)
    }
    fn got(&mut self) {
        if let FromPlayer::Got { newest, before } = self.r.got() {
            self.v.confirm(newest, before)
        }
    }
    /// Returns how many bytes were sent.
    fn step(&mut self, arrives: bool) -> usize {
        self.s.tick += 1;
        let p = self.packet();
        if arrives {
            self.r.apply(&mut self.c, &p).unwrap();
            self.got();
        }
        p.len()
    }
}

#[test]
fn a_damaged_packet_does_not_count_as_arrived() {
    let mut p = Pair::new();
    p.s.spawn((at(3.0, 0.0), Look::default()));
    p.s.tick += 1;
    let good = p.packet();
    let mut bad = good.clone();
    bad.pop();
    let before = p.r.got();
    assert!(p.r.apply(&mut p.c, &bad).is_err());
    assert_eq!(p.r.got(), before);
    assert!(p.r.apply(&mut p.c, &good).unwrap().is_some());
}

#[test]
fn becoming_a_place_sends_everything_exactly() {
    let mut p = Pair::new();
    let e = p.s.spawn((Spot { turn: Quat::around(Vec3::Y, 0.3), ..at(3.3, 0.0) }, Look { a: 7 }));
    for _ in 0..5 {
        p.step(true);
    }
    p.s.tick += 1;
    p.s.insert(e, Place::default());
    p.s.tick -= 1;
    for _ in 0..5 {
        p.step(true);
    }
    assert_eq!(p.c.get::<Spot>(e), p.s.get::<Spot>(e));
    assert_eq!(p.c.get::<Look>(e).unwrap().a, 7);
}

#[test]
fn what_stands_still_arrives_exactly_and_only_once_more() {
    let mut p = Pair::new();
    let wall = Spot { turn: Quat::around(Vec3::Y, 0.6), ..at(3.123_456_789, 1.7) };
    let e = p.s.spawn((wall, Look { a: 7 }));
    let run = |p: &mut Pair, ticks: u32| -> usize {
        (0..ticks).map(|_| p.step(true)).filter(|bytes| *bytes > 20).count()
    };
    run(&mut p, 20);
    assert_ne!(p.c.get::<Spot>(e), Some(&wall), "whatever is new may still move, and goes in few bytes");
    run(&mut p, 60);
    assert_eq!(p.c.get::<Spot>(e), Some(&wall));
    assert_eq!(run(&mut p, 200), 0, "it is sent again and again");
    // Whatever moves goes in few bytes again, and stops exactly where it stops.
    let there = Spot { at: DVec3::new(4.987_654_321, 0.0, 2.0), ..wall };
    p.s.insert(e, there);
    run(&mut p, 20);
    let seen = p.c.get::<Spot>(e).unwrap().at.distance(there.at);
    assert!(seen > 0.0 && seen < 0.001, "{seen}");
    run(&mut p, 60);
    assert_eq!((p.c.get::<Spot>(e), p.c.get::<Look>(e).unwrap().a), (Some(&there), 7));
}

#[test]
fn ids_far_apart_stay_within_the_limit() {
    let mut p = Pair::new();
    for i in 0..60_000 {
        if i % 200 == 0 {
            p.s.spawn((at(f64::from(i % 90), 1.0), Look { a: i }));
        } else {
            p.s.spawn(());
        }
    }
    for _ in 0..20 {
        p.s.tick += 1;
        let b = p.packet();
        assert!(b.len() <= p.limit, "{}", b.len());
    }
}

#[test]
fn what_is_gone_disappears_even_in_a_crowd() {
    let mut p = Pair::new();
    p.limit = 600;
    let all: Vec<_> = (0..150)
        .map(|i| p.s.spawn((at(f64::from(i) * 0.2, 1.0), Look::default(), Lamp::default())))
        .collect();
    let touch = |p: &mut Pair| {
        p.s.tick += 1;
        for e in &all {
            if let Some(mut l) = p.s.get_mut::<Look>(*e) {
                l.a += 1;
            }
        }
        p.s.tick -= 1;
    };
    for _ in 0..60 {
        p.step(true);
        touch(&mut p);
    }
    // Someone who was only just sent.
    p.step(true);
    let gone = *all.iter().max_by_key(|e| p.c.get::<Look>(**e).map_or(0, |l| l.a)).unwrap();
    p.s.despawn(gone);
    for _ in 0..60 {
        touch(&mut p);
        p.step(true);
    }
    assert!(!p.c.is_alive(gone));
}

#[test]
fn a_message_of_126_bytes_is_framed_right() {
    let mut out = Vec::new();
    websocket::write(&mut out, &[7; 126]).unwrap();
    assert_eq!(out[..4], [0x82, 126, 0, 126]);
}

#[test]
fn endless_pieces_are_refused() {
    let mut b = Vec::new();
    for i in 0..3 {
        b.extend([if i == 0 { 2 } else { 0 }, 0x80 | 126]);
        b.extend(40_000_u16.to_be_bytes());
        b.extend([0; 4]);
        b.extend(vec![1; 40_000]);
    }
    assert!(websocket::read(&mut Cursor::new(b)).unwrap_err().to_string().contains("too long"));
}

#[test]
fn a_field_that_changes_kind_needs_a_new_page() {
    let (mut a, mut b) = (World::new(), World::new());
    a.register::<v1::K>();
    b.register::<v2::K>();
    assert_ne!(protocol(&a), protocol(&b));
}

#[test]
fn someone_alone_still_has_the_ground() {
    let mut p = Pair::new();
    let ship = p.s.spawn((at(0.0, 0.0), Place::default()));
    *p.s.get_mut::<Spot>(p.me).unwrap() = Spot { place: ship, ..at(1000.0, 0.0) };
    p.step(true);
    assert!(p.c.is_alive(ship));
}

#[test]
fn the_grid_is_searched_to_its_edges() {
    let mut w = world();
    let me = w.spawn(at(0.0, 0.0));
    let mut all = vec![me];
    for x in -20..=20 {
        for z in -20..=20 {
            all.push(w.spawn(at(f64::from(x) * 24.0 + 1.0, f64::from(z) * 24.0 + 1.0)));
        }
    }
    let near = Nearby::of(&w);
    for x in [0.0, 400.0] {
        let eye = at(x, 0.0);
        let found = near.to(&w, me, &eye, 150.0).len();
        let truth = all
            .iter()
            .filter(|e| **e == me || w.get::<Spot>(**e).unwrap().at.distance(eye.at) <= 150.0)
            .count();
        assert_eq!(found, truth);
    }
}

#[test]
fn numbers_with_all_64_bits_arrive() {
    let mut b = Vec::new();
    put_varint(&mut b, 1 << 63);
    assert_eq!(get_varint(&mut Reader::new(&b)).unwrap(), 1 << 63);
}

#[test]
fn a_lost_last_change_is_sent_again() {
    let mut p = Pair::new();
    let e = p.s.spawn((at(3.0, 0.0), Look::default()));
    for _ in 0..5 {
        p.step(true);
    }
    p.s.tick += 1;
    p.s.get_mut::<Look>(e).unwrap().a = 9;
    p.s.tick -= 1;
    p.step(false);
    for _ in 0..40 {
        p.step(true);
    }
    assert_eq!(p.c.get::<Look>(e).unwrap().a, 9);
}

#[test]
fn a_removed_component_disappears_for_everyone() {
    let mut p = Pair::new();
    let e = p.s.spawn((at(3.0, 0.0), Look::default(), Lamp::default()));
    for _ in 0..5 {
        p.step(true);
    }
    assert!(p.c.has::<Lamp>(e));
    p.s.remove::<Lamp>(e);
    for _ in 0..5 {
        p.step(true);
    }
    assert!(!p.c.has::<Lamp>(e));
}

#[test]
fn an_edit_in_a_paused_world_can_be_sent() {
    // What Host::change and then Host::send do while the world is paused.
    let mut p = Pair::new();
    let e = p.s.spawn((at(3.0, 0.0), Look::default()));
    p.step(true);
    p.s.tick += 1;
    p.s.write(e, "Look.a", Value::Number(3.0)).unwrap();
    p.s.tick -= 1;
    p.packet();
}

#[test]
fn a_damaged_packet_changes_nothing() {
    let mut p = Pair::new();
    let ship = p.s.spawn((at(3.0, 0.0), Place { inherits_gravity: true, ..Place::default() }));
    p.s.tick += 1;
    let good = p.packet();
    let before = p.c.fingerprint();
    // Any single byte turned into 2 must leave the world and the confirmations alone, or be accepted.
    let _ = ship;
    let mut broken = 0;
    for i in 0..good.len() {
        let mut bad = good.clone();
        bad[i] = 2;
        let (mut c, mut r) = (world(), Receiver::new());
        let (w0, g0) = (c.fingerprint(), r.got());
        if r.apply(&mut c, &bad).is_err() && (c.fingerprint() != w0 || r.got() != g0) {
            broken += 1;
        }
    }
    let _ = before;
    assert_eq!(broken, 0, "{broken} damaged packets were refused after changing the world");
}

#[test]
fn a_new_owner_gets_exact_numbers() {
    let mut p = Pair::new();
    let e = p.s.spawn((
        Spot { turn: Quat::around(Vec3::new(0.6, 0.8, 0.0), 0.777), ..at(3.123_456_789, 0.0) },
        OwnedBy::default(),
    ));
    for _ in 0..5 {
        p.step(true);
    }
    p.s.tick += 1;
    p.s.get_mut::<OwnedBy>(e).unwrap().player = p.me;
    p.s.tick -= 1;
    for _ in 0..60 {
        p.step(true);
    }
    assert_eq!(p.c.get::<OwnedBy>(e).unwrap().player, p.me);
    assert_eq!(p.c.get::<Spot>(e), p.s.get::<Spot>(e), "the owner's numbers must be exact");
}

#[test]
fn long_messages_survive_a_network_that_mixes_and_loses() {
    let mut random = das_math::Random::new(9);
    let mut parts = Parts::default();
    let (mut whole, mut torn) = (0, 0);
    // Numbers start over on the way.
    for start in 0..400_u16 {
        let mut pieces = Vec::new();
        let messages: Vec<Vec<u8>> =
            (0..3).map(|i| (0..start * 9 + i).map(|n| (n * 7 + i) as u8).collect()).collect();
        for (i, message) in messages.iter().enumerate() {
            let number = (start * 3 + i as u16).wrapping_sub(500);
            let some = split(number, message, 1000).unwrap();
            assert!(some.iter().all(|piece| piece.len() <= 1000));
            let lost = random.below(4) == 0;
            torn += usize::from(lost);
            pieces.extend(some.iter().skip(usize::from(lost)).cloned());
            // Some come twice.
            pieces.push(some[some.len() - 1].clone());
            if lost && some.len() == 1 {
                pieces.pop();
            }
        }
        for i in (1..pieces.len()).rev() {
            pieces.swap(i, random.below(i as u32 + 1) as usize);
        }
        for piece in pieces {
            if let Some(message) = parts.take(&piece).unwrap() {
                assert!(messages.contains(&message), "{} bytes that nobody sent", message.len());
                whole += 1;
            }
        }
    }
    assert_eq!(whole, 1200 - torn, "each arrives once, unless a piece of it was lost");
    assert!(torn > 200);
}

#[test]
fn pieces_that_make_no_sense_are_refused() {
    let mut parts = Parts::default();
    for bad in [&[][..], &[1, 0, 0], &[1, 0, 3, 3], &[1, 0, 0, 0]] {
        assert!(parts.take(bad).is_err(), "{bad:?}");
    }
    assert_eq!(parts.take(&[1, 0, 0, 2, 5]), Ok(None));
    assert!(parts.take(&[1, 0, 1, 3, 5]).unwrap_err().contains("2 pieces and also 3"));
    assert!(split(0, &[0; 100_000], 100).is_none(), "more than 255 pieces");
    assert!(split(0, &[1], 4).is_none());
}

/// Updates can overtake the welcome that they belong to. They must wait for it, and count for nothing until then.
#[test]
fn news_before_its_welcome_is_neither_used_nor_confirmed() {
    let mut p = Pair::new();
    for _ in 0..2 {
        p.v.restart(p.me);
        let early = p.packet();
        let before = p.r.got();
        assert_eq!(
            p.r.apply(&mut p.c, &early).unwrap(),
            None,
            "it belongs to a start that we do not know yet"
        );
        assert_eq!(p.r.got(), before, "the server must not think that we have it");
        // The welcome is here.
        p.c = world();
        p.r.restart(p.v.start());
        for _ in 0..20 {
            p.step(true);
        }
        assert!(p.c.is_alive(p.me));
    }
}
