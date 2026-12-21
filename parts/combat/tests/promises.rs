//! Tests behind the promises in trust.toml.

use das_combat::{
    Arms, Died, Health, Hurt, Projectile, Side, Trigger, Weapon, apply, burst, operate, remember, resolve,
};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3};
use das_movement::{Legs, Walker};
use das_physics::{Collider, form, layer};
use das_place::{Place, Spot, move_places};
use std::time::Instant;

const TICK: f32 = 1.0 / 60.0;

struct Range {
    world: World,
    room: Entity,
    died: Vec<Died>,
}

impl Range {
    fn new(weapons: &[Weapon]) -> Self {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        das_movement::register(&mut world);
        das_combat::register(&mut world);
        world.tick = 100;
        let motion =
            Place { spin: Vec3::new(0.1, 0.2, 0.0), gravity: Vec3::new(0.0, -10.0, 0.0), ..Place::default() };
        let room = world.spawn((Spot::default(), motion));
        for (index, weapon) in weapons.iter().enumerate() {
            world.spawn(Weapon { number: index as u32 + 1, ..*weapon });
        }
        Self { world, room, died: Vec::new() }
    }

    /// Someone who looks along -Z.
    fn someone(&mut self, at: Vec3, side: u32) -> Entity {
        let size = Vec3::new(0.7, 1.8, 0.7);
        let middle = Vec3::new(0.0, 0.9, 0.0);
        let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
        let arms = Arms::with(&self.world, [1, 2, 0, 0], 2);
        self.world.spawn((
            Spot { at: at.wide(), place: self.room, ..Spot::default() },
            body,
            Health::default(),
            Side { number: side },
            Walker::default(),
            Legs::default(),
            arms,
        ))
    }

    fn wall(&mut self, at: Vec3, size: Vec3) -> Entity {
        self.world.spawn((
            Spot { at: at.wide(), place: self.room, ..Spot::default() },
            Collider { size, ..Collider::default() },
        ))
    }

    fn tick(&mut self, triggers: &[(Entity, Trigger)]) {
        self.world.tick += 1;
        self.world.refresh_all();
        for (who, trigger) in triggers {
            operate(&mut self.world, *who, trigger, TICK);
        }
        resolve(&mut self.world, TICK);
        apply(&mut self.world);
        let died = self.world.hear::<Died>();
        self.died.extend(died);
        move_places(&mut self.world, TICK);
        remember(&mut self.world);
        assert_eq!(self.world.forget_mail(), Vec::<String>::new());
    }

    fn health(&self, who: Entity) -> f32 {
        self.world.get::<Health>(who).unwrap().now
    }

    fn look_at(&mut self, who: Entity, at: DVec3) {
        let eye = self.world.get::<Spot>(who).unwrap().at + DVec3::new(0.0, 1.65, 0.0);
        let way = (at - eye).narrow();
        let level = Vec3::new(way.x, 0.0, way.z).direction().unwrap();
        self.world.get_mut::<Spot>(who).unwrap().turn = Quat::facing(level, Vec3::Y);
        self.world.get_mut::<Walker>(who).unwrap().pitch =
            das_math::atan2(way.y, Vec3::new(way.x, 0.0, way.z).length());
    }
}

const FIRE: Trigger = Trigger { fire: true, reload: false, choose: 0, seen: 0.0, aim: false };
const IDLE: Trigger = Trigger { fire: false, ..FIRE };
const RIFLE: Weapon = Weapon {
    number: 0,
    damage: 10.0,
    every: 0.1,
    ready: 0.4,
    range: 100.0,
    full_until: 1000.0,
    far_part: 0.3,
    width: 0.0,
    spread: 0.0,
    pellets: 1,
    rounds: 0,
    reload: 1.0,
    energy: 0.0,
    speed: 0.0,
    falls: 0.0,
    burst: 0.0,
    lunge: 0.0,
    automatic: true,
    spare_a: false,
    spare_b: 0,
    aimed: 1.0,
    spare_c: 0,
};

#[test]
fn a_shot_hits_what_the_shooter_saw() {
    // Someone runs across at 7 m/s, 20 m away. The shooter sees them some ticks late and aims at what they see.
    // The same after two weeks and after two years: a world may run for long.
    let cases =
        [0.0, 4.5, 9.0, 14.25].map(|behind| [100, 72_000_003, 3_800_000_001].map(|tick| (behind, tick)));
    for (behind, start) in cases.into_iter().flatten() {
        let mut range = Range::new(&[RIFLE]);
        range.world.tick = start;
        let (me, them) = (range.someone(Vec3::ZERO, 1), range.someone(Vec3::new(-8.0, 0.0, -20.0), 2));
        let mut hits = 0;
        for tick in 0..60 {
            range.world.get_mut::<Spot>(them).unwrap().at.x += f64::from(7.0 * TICK);
            if tick % 6 != 5 || tick < 20 {
                range.tick(&[(me, IDLE)]);
                continue;
            }
            let x = range.world.get::<Spot>(them).unwrap().at.x;
            // In the coming tick, what is seen is `behind` ticks old.
            let seen = f64::from(range.world.tick) + 1.0 - behind;
            range.look_at(me, DVec3::new(x - f64::from(7.0 * TICK) * behind, 1.0, -20.0));
            let before = range.health(them);
            range.tick(&[(me, Trigger { seen, ..FIRE })]);
            hits += u32::from(range.health(them) < before);
        }
        assert_eq!(hits, 7, "{behind} ticks behind, from tick {start}");
    }
}

#[test]
fn nobody_can_shoot_further_into_the_past() {
    let mut range = Range::new(&[RIFLE]);
    let (me, them) = (range.someone(Vec3::ZERO, 1), range.someone(Vec3::new(0.0, 0.0, -20.0), 2));
    (0..10).for_each(|_| range.tick(&[]));
    // They stood in front of me 25 ticks ago, and hid since.
    range.world.get_mut::<Spot>(them).unwrap().at.x = 30.0;
    (0..25).for_each(|_| range.tick(&[]));
    for seen in [f64::from(range.world.tick) - 24.0, 1.0, -5.0, f64::MAX] {
        range.tick(&[(me, IDLE)]);
        range.tick(&[(me, Trigger { seen, ..FIRE })]);
        (0..6).for_each(|_| range.tick(&[(me, IDLE)]));
        assert_eq!(range.health(them), 100.0, "seen {seen}");
    }
}

#[test]
fn walls_stop_shots() {
    let mut range = Range::new(&[RIFLE]);
    let (me, them) = (range.someone(Vec3::ZERO, 1), range.someone(Vec3::new(0.0, 0.0, -20.0), 2));
    range.wall(Vec3::new(0.0, 0.5, -10.0), Vec3::new(4.0, 1.0, 0.2));
    range.look_at(me, DVec3::new(0.0, 0.3, -20.0));
    range.tick(&[(me, FIRE)]);
    assert_eq!(range.health(them), 100.0);
    // Over it.
    range.look_at(me, DVec3::new(0.0, 1.6, -20.0));
    (0..7).for_each(|_| range.tick(&[(me, FIRE)]));
    assert_eq!(range.health(them), 90.0);
}

#[test]
fn weapons_keep_their_pace_and_run_dry() {
    let rifle = Weapon { rounds: 5, ..RIFLE };
    let single = Weapon { automatic: false, damage: 1.0, ..RIFLE };
    let mut range = Range::new(&[rifle, single]);
    let (me, them) = (range.someone(Vec3::ZERO, 1), range.someone(Vec3::new(0.0, 0.0, -5.0), 2));
    range.world.get_mut::<Health>(them).unwrap().now = 1000.0;
    // 5 rounds in half a second, then a reload of 1 second, then 5 more.
    (0..30).for_each(|_| range.tick(&[(me, FIRE)]));
    assert_eq!(range.health(them), 950.0);
    (0..50).for_each(|_| range.tick(&[(me, FIRE)]));
    assert_eq!(range.health(them), 950.0, "it is reloading");
    (0..240).for_each(|_| range.tick(&[(me, FIRE)]));
    assert_eq!(range.health(them), 850.0, "and after 15 rounds there are no more");
    assert_eq!(range.world.get::<Arms>(me).unwrap().rounds(), (0, 0));
    // The other one needs a press for each shot.
    range.tick(&[(me, Trigger { choose: 2, ..FIRE })]);
    (0..60).for_each(|_| range.tick(&[(me, FIRE)]));
    assert_eq!(range.health(them), 850.0);
    for _ in 0..3 {
        (0..10).for_each(|_| range.tick(&[(me, IDLE)]));
        (0..10).for_each(|_| range.tick(&[(me, FIRE)]));
    }
    assert_eq!(range.health(them), 847.0);
}

#[test]
fn changing_weapons_is_no_way_around_the_wait() {
    let slow = Weapon { every: 1.0, ready: 0.1, ..RIFLE };
    let mut range = Range::new(&[slow, Weapon { damage: 0.0, ready: 0.1, ..RIFLE }]);
    let (me, them) = (range.someone(Vec3::ZERO, 1), range.someone(Vec3::new(0.0, 0.0, -5.0), 2));
    range.world.get_mut::<Health>(them).unwrap().now = 1000.0;
    range.tick(&[(me, FIRE)]);
    // To the other one and back, and fire all the time.
    (0..10).for_each(|_| range.tick(&[(me, Trigger { choose: 2, ..FIRE })]));
    (0..40).for_each(|_| range.tick(&[(me, Trigger { choose: 1, ..FIRE })]));
    assert_eq!(range.health(them), 990.0, "it fired again before a second was over");
    (0..15).for_each(|_| range.tick(&[(me, FIRE)]));
    assert_eq!(range.health(them), 980.0, "and then it is ready");
}

#[test]
fn damage_falls_with_distance_and_energy_runs_out() {
    let mut range = Range::new(&[Weapon { full_until: 10.0, range: 30.0, energy: 40.0, ..RIFLE }]);
    let (me, them) = (range.someone(Vec3::ZERO, 1), range.someone(Vec3::new(0.0, 0.0, -20.35), 2));
    (0..60).for_each(|_| range.tick(&[(me, FIRE)]));
    // Half way between full and far: 10 x (1 + 0.3) / 2. Two uses, then not enough energy.
    assert!((range.health(them) - (100.0 - 13.0)).abs() < 0.1, "{}", range.health(them));
}

#[test]
fn friends_are_not_hurt() {
    let mender = Weapon { damage: -8.0, width: 0.3, range: 3.0, ..RIFLE };
    let mut range = Range::new(&[RIFLE, mender]);
    let me = range.someone(Vec3::ZERO, 1);
    let friend = range.someone(Vec3::new(0.0, 0.0, -2.0), 1);
    let foe = range.someone(Vec3::new(0.0, 0.0, -4.0), 2);
    range.tick(&[(me, FIRE)]);
    assert_eq!((range.health(friend), range.health(foe)), (100.0, 90.0), "it passes friends");
    range.world.get_mut::<Health>(friend).unwrap().now = 50.0;
    range.tick(&[(me, Trigger { choose: 2, ..IDLE })]);
    (0..30).for_each(|_| range.tick(&[(me, IDLE)]));
    range.tick(&[(me, FIRE)]);
    assert_eq!((range.health(friend), range.health(foe)), (58.0, 90.0));
}

#[test]
fn whoever_aims_hits_more() {
    let wild = Weapon { spread: 5.0, aimed: 0.2, damage: 0.01, rounds: 200, reload: 0.5, ..RIFLE };
    let hits = |aim: bool| {
        let mut range = Range::new(&[wild]);
        let me = range.someone(Vec3::ZERO, 1);
        let them = range.someone(Vec3::new(0.0, 0.0, -18.0), 2);
        range.look_at(me, DVec3::new(0.0, 0.9, -18.0));
        let before = range.health(them);
        (0..600).for_each(|_| range.tick(&[(me, Trigger { aim, ..FIRE })]));
        ((before - range.health(them)) / 0.01).round()
    };
    let (aimed, free) = (hits(true), hits(false));
    assert!(aimed > 90.0 && free < aimed * 0.6, "{aimed} hits with aiming and {free} without");
    // Nobody aims while they reload.
    let mut range = Range::new(&[wild]);
    let me = range.someone(Vec3::ZERO, 1);
    range.tick(&[(me, Trigger { aim: true, ..FIRE })]);
    assert!(range.world.get::<Arms>(me).unwrap().aims);
    (0..3).for_each(|_| range.tick(&[(me, Trigger { aim: true, reload: true, ..IDLE })]));
    assert!(!range.world.get::<Arms>(me).unwrap().aims);
}

#[test]
fn armour_takes_its_part() {
    let mut range = Range::new(&[Weapon { damage: 50.0, ..RIFLE }]);
    let (me, them) = (range.someone(Vec3::ZERO, 1), range.someone(Vec3::new(0.0, 0.0, -5.0), 2));
    range.world.get_mut::<Health>(them).unwrap().armour = 40.0;
    range.tick(&[(me, FIRE)]);
    let health = *range.world.get::<Health>(them).unwrap();
    assert!((health.now - 80.0).abs() < 1e-3 && (health.armour - 10.0).abs() < 1e-3, "{health:?}");
    (0..14).for_each(|_| range.tick(&[(me, FIRE)]));
    assert_eq!(range.health(them), 0.0);
    assert_eq!(range.died, [Died { who: them, by: me, weapon: 1 }], "once, and by whom");
}

#[test]
fn explosions_reach_around_nothing() {
    let mut range = Range::new(&[]);
    let bomb = Weapon { damage: 100.0, burst: 6.0, ..RIFLE };
    let (open, hidden) =
        (range.someone(Vec3::new(3.0, 0.0, 0.0), 2), range.someone(Vec3::new(-3.0, 0.0, 0.0), 2));
    let far = range.someone(Vec3::new(8.0, 0.0, 0.0), 2);
    let crate_ = range.wall(Vec3::new(0.0, 0.5, 3.0), Vec3::new(1.0, 1.0, 1.0));
    range.world.insert(crate_, Health::default());
    range.wall(Vec3::new(-1.5, 1.5, 0.0), Vec3::new(0.2, 3.0, 3.0));
    range.world.refresh_all();
    let spot = Spot { at: DVec3::new(0.0, 1.0, 0.0), place: range.room, ..Spot::default() };
    burst(&mut range.world, &bomb, Entity::NONE, spot);
    let hurt = range.world.hear::<Hurt>();
    let amount = |who| hurt.iter().find(|hurt| hurt.who == who).map_or(0.0, |hurt| hurt.amount);
    assert!((amount(open) - 100.0 * (1.0 - 0.8 * 2.65 / 6.0)).abs() < 1.0, "{hurt:?}");
    assert_eq!((amount(hidden), amount(far)), (0.0, 0.0), "{hurt:?}");
    assert!(amount(crate_) > 50.0, "things with health are hurt too: {hurt:?}");
}

#[test]
fn projectiles_fly_and_hit() {
    let grenade = Weapon { speed: 20.0, falls: 1.0, burst: 4.0, damage: 80.0, range: 60.0, ..RIFLE };
    let bolt = Weapon { speed: 60.0, width: 0.1, damage: 30.0, ..RIFLE };
    let mut range = Range::new(&[grenade, bolt]);
    let (me, them) = (range.someone(Vec3::ZERO, 1), range.someone(Vec3::new(0.0, 0.0, -14.0), 2));
    range.wall(Vec3::new(0.0, -0.5, 0.0), Vec3::new(100.0, 1.0, 100.0));
    range.tick(&[(me, FIRE)]);
    let mut ticks = 0;
    while range.world.view::<&Projectile>().next().is_some() {
        range.tick(&[(me, IDLE)]);
        ticks += 1;
        assert!(ticks < 200, "it never lands");
    }
    // From 1.65 m it falls for 0.57 s, and flies 11.5 m. Then it goes off 2.3 m away from them.
    assert!((30..40).contains(&ticks), "{ticks}");
    assert!((20.0..70.0).contains(&range.health(them)), "{}", range.health(them));
    let before = range.health(them);
    range.tick(&[(me, Trigger { choose: 2, ..IDLE })]);
    (0..30).for_each(|_| range.tick(&[(me, IDLE)]));
    range.tick(&[(me, FIRE)]);
    (0..20).for_each(|_| range.tick(&[(me, IDLE)]));
    assert!((before - range.health(them) - 30.0).abs() < 0.01 || range.health(them) == 0.0);
}

#[test]
fn a_leap_throws_you_where_you_look() {
    let mut range = Range::new(&[Weapon { lunge: 12.0, range: 1.5, ..RIFLE }]);
    let me = range.someone(Vec3::ZERO, 1);
    range.tick(&[(me, FIRE)]);
    let velocity = range.world.get::<Walker>(me).unwrap().velocity;
    assert!(velocity.distance(Vec3::new(0.0, 2.4, -12.0)) < 0.01, "{velocity:?}");
}

/// It went into the floor when its user looked at somebody's feet, and passed through people without a scratch.
#[test]
fn a_leap_goes_along_the_ground_and_hurts_whom_it_meets_once() {
    let mut range = Range::new(&[Weapon { lunge: 12.0, damage: 30.0, width: 0.3, ..RIFLE }]);
    let (me, them, friend) = (
        range.someone(Vec3::ZERO, 1),
        range.someone(Vec3::new(0.0, 0.0, -5.0), 2),
        range.someone(Vec3::new(0.0, 0.0, -2.5), 1),
    );
    let mut walker = *range.world.get::<Walker>(me).unwrap();
    (walker.surface, walker.pitch) = (Vec3::Y, -0.5);
    range.world.insert(me, walker);
    range.tick(&[(me, FIRE)]);
    let velocity = range.world.get::<Walker>(me).unwrap().velocity;
    assert!(velocity.y > 2.0 && velocity.z < -11.9, "{velocity:?}");
    for _ in 0..30 {
        range.world.get_mut::<Spot>(me).unwrap().at += (Vec3::new(0.0, 0.0, -12.0) * TICK).wide();
        range.world.get_mut::<Walker>(me).unwrap().velocity = Vec3::new(0.0, 0.0, -12.0);
        range.tick(&[(me, IDLE)]);
    }
    assert_eq!((range.health(them), range.health(friend)), (70.0, 100.0));
}

fn melee(seed: u64, ticks: u32, people: u32) -> (Range, Vec<Entity>, f64) {
    let shotgun = Weapon { pellets: 6, spread: 4.0, every: 0.5, damage: 15.0, ..RIFLE };
    let rocket = Weapon { speed: 25.0, burst: 3.0, damage: 20.0, every: 0.8, ..RIFLE };
    let mut range = Range::new(&[if seed == 7 { RIFLE } else { shotgun }, rocket]);
    let mut random = Random::new(seed);
    let wide = (people as f32).sqrt() * 3.0;
    let anywhere =
        |random: &mut Random| Vec3::new(random.between(-wide, wide), 0.0, random.between(-wide, wide));
    let everyone: Vec<_> = (0..people).map(|i| range.someone(anywhere(&mut random), 1 + i % 2)).collect();
    for _ in 0..people * 4 {
        range.wall(anywhere(&mut random), Vec3::new(1.0, 2.0, 1.0));
    }
    let mut least = f64::MAX;
    for tick in 0..ticks {
        let triggers: Vec<_> = everyone
            .iter()
            .map(|who| {
                let choose = if random.chance(0.02) { 1 + random.below(2) } else { 0 };
                let seen = f64::from(range.world.tick) - f64::from(random.between(0.0, 12.0));
                range.world.get_mut::<Spot>(*who).unwrap().turn =
                    Quat::around(Vec3::Y, random.between(-3.0, 3.0));
                (*who, Trigger { fire: true, reload: false, choose, seen, aim: false })
            })
            .collect();
        let start = Instant::now();
        range.tick(&triggers);
        if tick > 30 {
            least = least.min(start.elapsed().as_secs_f64() * 1e3);
        }
    }
    (range, everyone, least)
}

#[test]
fn a_fight_is_the_same_every_time() {
    let (one, everyone, _) = melee(3, 400, 24);
    let (two, ..) = melee(3, 400, 24);
    assert_eq!(one.world.fingerprint(), two.world.fingerprint());
    assert_eq!(one.died, two.died);
    assert!(!one.died.is_empty() && one.died.len() <= everyone.len(), "{}", one.died.len());
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_500_shooters() {
    let (_, _, least) = melee(7, 80, 500);
    println!("500 people firing 10 times a second: {least:.2} ms for a whole tick");
    assert!(least < 4.0, "500 shooters are over their budget of 4 ms: {least:.2}");
}
