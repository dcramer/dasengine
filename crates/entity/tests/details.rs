//! Small promises that are easy to break. Most were found by an agent that planted bugs without seeing our tests.

use das_entity::*;
component! {
    pub struct Health: nearby { now: f32 = 100.0 }
    pub struct Lamp: nearby { on: u32 = 0 }
    pub struct Old: nearby { x: u32 = 0 }
    pub struct Never { x: u32 = 0 }
}
mod v1 {
    das_entity::component! { pub struct Seed { seed: u64 = 1 } pub struct K { a: u32 = 0 } }
}
mod v2 {
    das_entity::component! { pub struct Seed { seed: u64 = 1, more: u64 = 2 } pub struct K { a: f32 = 0.0 } }
}
fn tick_of<T: Component>(w: &World, e: Entity) -> u32 {
    w.bytes(e, w.registry().id_of::<T>().unwrap()).unwrap().1
}

#[test]
fn adding_a_component_does_not_mark_the_others() {
    let mut w = World::new();
    w.tick = 1;
    let e = w.spawn(Health { now: 3.0 });
    w.tick = 10;
    w.insert(e, Lamp::default());
    assert_eq!(tick_of::<Health>(&w, e), 1);
}

#[test]
fn a_claimed_id_is_not_given_out_again() {
    let mut w = World::new();
    let a = w.spawn(Health::default());
    w.despawn(a);
    assert!(w.spawn_as(a, Health::default()));
    w.spawn(Health::default());
    assert!(w.is_alive(a));
}

#[test]
fn what_ended_is_reported_once() {
    let mut w = World::new();
    w.tick = 5;
    let a = w.spawn(());
    w.despawn(a);
    assert_eq!(w.ended_since(5).count(), 0);
    assert_eq!(w.ended_since(4).count(), 1);
}

#[test]
fn old_saves_keep_when_things_changed() {
    let mut w = World::new();
    w.register::<Health>();
    w.register::<Old>();
    w.tick = 5;
    let a = w.spawn(Health::default());
    w.tick = 9;
    let b = w.spawn((Health::default(), Old::default()));
    w.tick = 20;
    let save = w.save();
    let mut n = World::new();
    n.register::<Health>();
    n.load(&save).unwrap();
    assert_eq!((tick_of::<Health>(&n, a), tick_of::<Health>(&n, b)), (5, 9));
}

#[test]
fn removing_from_a_list_marks_the_hole_and_the_end() {
    let mut w = World::new();
    w.tick = 1;
    let e = w.spawn(());
    for i in 0..50 {
        w.list_push(e, Lamp { on: i });
    }
    w.tick = 2;
    w.list_remove::<Lamp>(e, 3);
    assert_eq!(w.list_changes::<Lamp>(e, 1).map(|(at, _)| at).collect::<Vec<_>>(), [0, 32]);
}

#[test]
fn lists_end_with_their_entity() {
    let mut w = World::new();
    w.register_list::<Lamp>();
    let e = w.spawn(());
    w.list_push(e, Lamp::default());
    w.despawn(e);
    let s = w.save();
    w.load(&s).unwrap();
}

#[test]
fn huge_whole_numbers_survive_a_new_version() {
    let mut w = World::new();
    let e = w.spawn(v1::Seed { seed: 0xDEAD_BEEF_CAFE_F00D });
    let mut n = World::new();
    n.register::<v2::Seed>();
    n.load(&w.save()).unwrap();
    assert_eq!(n.get::<v2::Seed>(e).unwrap().seed, 0xDEAD_BEEF_CAFE_F00D);
}

#[test]
fn a_change_is_seen_one_tick_later_too() {
    let mut w = World::new();
    w.tick = 5;
    w.spawn(Health::default());
    w.tick = 6;
    assert_eq!(w.view::<Changed<Health>>().count(), 1);
}

#[test]
fn without_works_for_components_never_used() {
    let mut w = World::new();
    w.spawn(Health::default());
    assert_eq!(w.view::<(&Health, Without<Never>)>().count(), 1);
}

#[test]
fn a_field_that_changes_kind_is_converted() {
    let mut w = World::new();
    let e = w.spawn(v1::K { a: 7 });
    let mut n = World::new();
    n.register::<v2::K>();
    n.load(&w.save()).unwrap();
    assert_eq!(n.get::<v2::K>(e).unwrap().a, 7.0);
}

#[test]
fn a_list_that_loses_its_last_block_says_so() {
    let mut w = World::new();
    w.tick = 1;
    let e = w.spawn(());
    for i in 0..33 {
        w.list_push(e, Lamp { on: i });
    }
    w.tick = 2;
    w.list_remove::<Lamp>(e, 32);
    assert!(w.list_changes::<Lamp>(e, 1).count() > 0, "the list got shorter and nothing says so");
}

#[test]
fn a_save_that_frees_an_id_twice_is_refused() {
    let mut w = World::new();
    let a = w.spawn(());
    let b = w.spawn(());
    w.despawn(a);
    w.despawn(b);
    let mut s = w.save();
    // mark 8, version 4, tick 4, count 4, three lives, count 4, then the free slots
    let at = 8 + 4 + 4 + 4 + 12 + 4;
    assert_eq!(s[at], 1);
    assert_eq!(s[at + 4], 2);
    s[at + 4] = 1;
    if w.load(&s).is_err() {
        return;
    }
    let a = w.spawn(());
    let b = w.spawn(());
    assert!(w.is_alive(a) && w.is_alive(b), "two entities got one slot");
}

#[test]
fn what_ended_is_saved() {
    let mut w = World::new();
    w.tick = 5;
    let a = w.spawn(());
    w.tick = 6;
    w.despawn(a);
    let mut n = World::new();
    n.load(&w.save()).unwrap();
    assert_eq!(n.ended_since(5).count(), w.ended_since(5).count());
}

#[test]
fn numbers_too_large_for_a_field_are_refused() {
    let mut w = World::new();
    let e = w.spawn(Health::default());
    let v = Value::parse(Kind::F32, "1e300").unwrap();
    let r = w.write(e, "Health.now", v);
    assert!(r.is_err() || w.get::<Health>(e).unwrap().now.is_finite(), "{r:?}");
}
