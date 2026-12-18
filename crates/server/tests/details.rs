//! Small promises that are easy to break. Most were found by an agent that planted bugs without seeing our tests.

use das_entity::*;
use das_game::{new_world, write_input};
use das_net::*;
use das_place::Spot;
use das_server::*;
use mini::*;

mod mini;

struct P {
    end: OtherEnd,
    c: World,
    r: Receiver,
    me: Entity,
    next: u32,
}
fn join(h: &mut Host<MiniRules>) -> P {
    let (l, end) = link();
    h.connect(l);
    end.to
        .send(FromPlayer::Hello { protocol: protocol(&new_world::<Mini>()), key: [0; 16] }.to_bytes())
        .unwrap();
    P { end, c: new_world::<Mini>(), r: Receiver::new(), me: Entity::NONE, next: 1 }
}
impl P {
    fn hear(&mut self) {
        while let Ok(m) = self.end.from.try_recv() {
            match ToPlayer::from_bytes(&m).unwrap() {
                ToPlayer::Welcome { player, start, .. } => {
                    self.me = player;
                    self.c = new_world::<Mini>();
                    self.r.restart(start);
                }
                ToPlayer::Update(b) => {
                    self.r.apply(&mut self.c, &b).unwrap();
                    self.end.to.send(self.r.got().to_bytes()).unwrap();
                }
                _ => {}
            }
        }
    }
    fn send(&mut self, xs: &[f32]) {
        let last = self.next + xs.len() as u32 - 1;
        self.next = last + 1;
        let inputs = xs.iter().map(|x| write_input(&Push2 { x: *x, ..Push2::default() })).collect();
        let _ = self.end.to.send(FromPlayer::Inputs { last, inputs }.to_bytes());
    }
}
fn x(h: &Host<MiniRules>, e: Entity) -> f64 {
    h.world.get::<Spot>(e).unwrap().at.x
}
fn cmd(t: &mut Tools, h: &mut Host<MiniRules>, s: &str) -> String {
    t.command(h, s)
}

#[test]
fn going_back_forgets_inputs_not_used_yet() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut p = join(&mut h);
    for _ in 0..30 {
        h.step();
        p.hear();
    }
    let t = h.world.tick;
    let was = x(&h, p.me);
    p.send(&[1.0, 1.0, 1.0]);
    h.step();
    h.go_back(t).unwrap();
    p.hear();
    for _ in 0..5 {
        h.step();
    }
    assert_eq!(x(&h, p.me), was);
}

#[test]
fn going_back_shows_everyone_the_old_world() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut p = join(&mut h);
    for _ in 0..30 {
        h.step();
        p.hear();
    }
    let t = h.world.tick;
    let c = h.world.view::<(&Spot, &Mark)>().find(|(e, _)| *e != p.me).unwrap().0;
    let was = x(&h, c);
    h.change(Change::Set {
        entity: c,
        path: "Spot.at".into(),
        value: Value::DVec3(das_math::DVec3::new(9.0, 0.0, 0.0)),
    })
    .unwrap();
    for _ in 0..30 {
        h.step();
        p.hear();
    }
    h.go_back(t).unwrap();
    for _ in 0..30 {
        h.step();
        p.hear();
    }
    assert_eq!(p.c.get::<Spot>(c).unwrap().at.x, was);
}

#[test]
fn a_new_future_replaces_the_old_one() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut p = join(&mut h);
    for _ in 0..30 {
        h.step();
        p.hear();
    }
    let t = h.world.tick;
    for _ in 0..30 {
        p.send(&[1.0]);
        h.step();
        p.hear();
    }
    h.go_back(t).unwrap();
    for _ in 0..90 {
        p.send(&[0.5]);
        h.step();
        p.hear();
    }
    h.check_replay().unwrap();
}

#[test]
fn one_edit_of_many_parts_is_undone_backwards() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut t = Tools::default();
    let e = h.world.entities().next().unwrap();
    assert!(cmd(&mut t, &mut h, &format!("edit {e} +Mark Mark.value=5")).starts_with("ok"));
    let r = cmd(&mut t, &mut h, "edit undo 1");
    assert!(r.starts_with("ok"), "{r}");
    assert!(!h.world.has::<Mark>(e));
}

#[test]
fn edits_cannot_be_undone_after_going_back() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut t = Tools::default();
    for _ in 0..200 {
        h.step();
    }
    let e = h.world.view::<&Mark>().next().unwrap().0;
    cmd(&mut t, &mut h, &format!("edit {e} Mark.value=5"));
    h.step();
    cmd(&mut t, &mut h, "time back 1");
    let r = cmd(&mut t, &mut h, "edit undo 1");
    assert!(r.starts_with("FAILED"), "{r}");
}

#[test]
fn recorded_edits_keep_every_digit() {
    let mut h = Host::<MiniRules>::new().recorded();
    let e = h.world.view::<&Mark>().next().unwrap().0;
    h.change(Change::Set { entity: e, path: "Mark.value".into(), value: Value::Number(16_777_217.0) })
        .unwrap();
    for _ in 0..40 {
        h.step();
    }
    h.check_replay().unwrap();
    Recording::<Push2>::from_bytes(&h.recording().unwrap().to_bytes()).unwrap().check::<MiniRules>().unwrap();
}

#[test]
fn the_first_recorded_tick_can_be_reached() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut t = Tools::default();
    for _ in 0..200 {
        h.step();
    }
    let r = cmd(&mut t, &mut h, "time back 60");
    assert!(!r.starts_with("FAILED"), "{r}");
}

#[test]
fn silence_does_not_save_up_turns() {
    let mut h = Host::<MiniRules>::new();
    let mut p = join(&mut h);
    for _ in 0..3600 {
        h.step();
        p.hear();
    }
    let was = x(&h, p.me);
    for _ in 0..120 {
        p.send(&[1.0; 4]);
        h.step();
        p.hear();
    }
    assert!(x(&h, p.me) - was <= 136.0, "{}", x(&h, p.me) - was);
}

#[test]
fn the_highest_input_number_is_harmless() {
    let mut h = Host::<MiniRules>::new();
    let mut p = join(&mut h);
    for _ in 0..3 {
        h.step();
        p.hear();
    }
    p.end.to.send(FromPlayer::Inputs { last: u32::MAX, inputs: vec![] }.to_bytes()).unwrap();
    h.step();
}

#[test]
fn a_recording_that_ends_before_it_starts_is_refused() {
    let mut h = Host::<MiniRules>::new();
    for _ in 0..50 {
        h.step();
    }
    let mut h = h.recorded();
    for _ in 0..50 {
        h.step();
    }
    let mut b = h.recording().unwrap().to_bytes();
    b[8..12].copy_from_slice(&3_u32.to_le_bytes());
    let r =
        std::panic::catch_unwind(|| Recording::<Push2>::from_bytes(&b).and_then(|r| r.check::<MiniRules>()));
    assert!(matches!(r, Ok(Err(_))), "{r:?}");
}

#[test]
fn an_undo_that_failed_can_be_tried_again() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut t = Tools::default();
    let e = h.world.entities().next().unwrap();
    cmd(&mut t, &mut h, &format!("edit {e} +Mark"));
    cmd(&mut t, &mut h, &format!("edit {e} -Mark"));
    assert!(cmd(&mut t, &mut h, "edit undo 1").starts_with("FAILED"));
    assert!(cmd(&mut t, &mut h, "edit undo 2").starts_with("ok"));
    let r = cmd(&mut t, &mut h, "edit undo 1");
    assert!(r.starts_with("ok"), "{r}");
}

#[test]
fn undoing_an_end_brings_back_lists() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut t = Tools::default();
    let e = h.world.view::<&Mark>().next().unwrap().0;
    h.world.list_push(e, Mark { value: 4 });
    cmd(&mut t, &mut h, &format!("edit end {e}"));
    let r = cmd(&mut t, &mut h, "edit undo 1");
    let back = h.world.view::<&Mark>().next().unwrap().0;
    assert_eq!(h.world.list::<Mark>(back).len(), 1, "{r}");
}

#[test]
fn edits_cannot_make_infinity() {
    let mut h = Host::<MiniRules>::new();
    let mut t = Tools::default();
    let e = h.world.view::<&das_place::Place>().next().unwrap().0;
    let r = cmd(&mut t, &mut h, &format!("edit {e} Place.velocity=1e300,0,0"));
    assert!(r.starts_with("FAILED"), "{r}");
}

#[test]
fn going_back_does_not_bring_back_those_who_left() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut p = join(&mut h);
    for _ in 0..30 {
        h.step();
        p.hear();
    }
    let (t, me) = (h.world.tick, p.me);
    drop(p);
    h.step();
    assert!(!h.world.is_alive(me));
    h.go_back(t).unwrap();
    for _ in 0..600 {
        h.step();
    }
    assert!(
        !h.world.is_alive(me),
        "{} players, but the body of one who left still stands",
        h.players().count()
    );
}

#[test]
fn going_back_forgets_inputs_on_their_way() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut p = join(&mut h);
    for _ in 0..30 {
        h.step();
        p.hear();
    }
    let (t, was) = (h.world.tick, x(&h, p.me));
    // The world is paused; the browser goes on until it is 90 ahead. Then the tool goes back.
    for _ in 0..90 {
        p.send(&[1.0]);
    }
    h.go_back(t).unwrap();
    p.hear();
    for _ in 0..120 {
        h.step();
    }
    assert_eq!(x(&h, p.me), was, "walked on by itself");
}

#[test]
fn a_speed_near_zero_is_refused() {
    let mut h = Host::<MiniRules>::new();
    let mut t = Tools::default();
    let r = cmd(&mut t, &mut h, "time speed 1e-30");
    if r.starts_with("FAILED") {
        return;
    }
    std::time::Duration::try_from_secs_f64(1.0 / 60.0 / t.pace.speed).expect("serve sleeps this long");
}

#[test]
fn a_world_says_why_also_after_going_back() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut t = Tools::default();
    let mut p = join(&mut h);
    (0..60).for_each(|_| h.step());
    p.hear();
    let c = h.world.view::<(&Spot, &Mark)>().find(|(e, _)| *e != p.me).unwrap().0;
    let first = cmd(&mut t, &mut h, &format!("look why {c}"));
    assert!(first.contains("side     for 1.0 s now") && first.contains("is on the left, with 0"), "{first}");
    let was = h.world.tick;
    h.change(Change::Set {
        entity: c,
        path: "Spot.at".into(),
        value: Value::DVec3(das_math::DVec3::new(9.0, 0.0, 0.0)),
    })
    .unwrap();
    (0..120).for_each(|_| h.step());
    let both = cmd(&mut t, &mut h, &format!("look why {c} side"));
    let lines: Vec<&str> = both.lines().skip(1).collect();
    assert!(lines[0].contains("for 2.0 s now") && lines[0].contains("right"), "{both}");
    assert!(lines[1].contains("2.0 s ago, for 1.0 s") && lines[1].contains("left"), "{both}");
    // Before the edit nobody knows what came of it, but everything from before is there.
    h.go_back(was).unwrap();
    assert_eq!(cmd(&mut t, &mut h, &format!("look why {c}")), first);
    // Everyone, somebody who is gone, and mistakes.
    let all = cmd(&mut t, &mut h, "look why");
    assert!(all.contains("2 have reasons") && all.contains(&c.to_string()), "{all}");
    assert!(cmd(&mut t, &mut h, &format!("look why {c} goal")).contains("There is: side"));
    assert!(cmd(&mut t, &mut h, "look why them").contains("is not an id like e12"));
    assert!(cmd(&mut t, &mut h, "look why e999").contains("world.note(who"));
    h.world.despawn(c);
    assert!(cmd(&mut t, &mut h, &format!("look why {c}")).contains("it is gone"));
    // Nobody pays for it when nobody records.
    let mut plain = Host::<MiniRules>::new();
    (0..5).for_each(|_| plain.step());
    assert!(plain.world.noted().is_empty());
}

#[test]
fn me_is_the_player_who_came_last() {
    let mut h = Host::<MiniRules>::new().recorded();
    let mut t = Tools::default();
    assert!(cmd(&mut t, &mut h, "look me").contains("nobody plays yet"));
    let _first = join(&mut h);
    let _second = join(&mut h);
    h.step();
    let last = h.players().last().unwrap();
    assert_eq!(h.players().count(), 2);
    assert!(cmd(&mut t, &mut h, "look me").contains(&last.to_string()));
    assert!(cmd(&mut t, &mut h, "edit me Spot.at=3,0,0").starts_with("ok edit 1"));
    assert_eq!(h.world.get::<Spot>(last).unwrap().at.x, 3.0);
}
