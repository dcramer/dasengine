//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_math::{Quat, Vec3};
use das_movement::{Legs, Walker, walk_all};
use das_paths::{Walkable, plan};
use das_physics::{Collider, form, layer};
use das_place::{Place, Spot};
use das_residents::{Book, Doing, Now, Post, Resident, call_away, live};
use std::collections::BTreeSet;

const TICK: f32 = 1.0 / 60.0;
/// Two minutes of game time in each second, so a day takes 12 minutes.
const HOURS: f64 = 1.0 / 1800.0;

const TOWN: &str = "
post 1 bed
post 2 forge
post 3 table // to eat at
post 4 stall
routine 1 smith spread 20
  6:30 at forge or stall
  12:00 at table
  13:00 at stall or table every 40
  21:00 at bed
";

struct Town {
    world: World,
    book: Book,
    room: Entity,
    hours: f64,
    people: Vec<Entity>,
}

impl Town {
    fn new() -> Self {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        das_movement::register(&mut world);
        das_paths::register(&mut world);
        das_residents::register(&mut world);
        world.tick = 1;
        let gravity = Vec3::new(0.0, -9.81, 0.0);
        let (low, high) = (Vec3::new(-20.0, -2.0, -20.0), Vec3::new(20.0, 6.0, 20.0));
        let area = Walkable { low, high, ..Walkable::default() };
        let room = world.spawn((Spot::default(), Place { gravity, ..Place::default() }, area));
        let mut town = Self { world, book: Book::read(TOWN).unwrap(), room, hours: 5.0, people: Vec::new() };
        town.block([0.0, -0.5, 0.0], [40.0, 1.0, 40.0]);
        // A wall with a door at x = 8.
        town.block([-6.6, 2.0, 0.0], [26.8, 4.0, 0.3]);
        town.block([14.6, 2.0, 0.0], [10.8, 4.0, 0.3]);
        town
    }

    fn block(&mut self, at: [f32; 3], size: [f32; 3]) {
        self.world.spawn((
            Spot { at: Vec3::from_array(at).wide(), place: self.room, ..Spot::default() },
            Collider { size: Vec3::from_array(size), ..Collider::default() },
        ));
    }

    fn post(&mut self, name: &str, x: f32, z: f32) -> Entity {
        let at = Vec3::new(x, 0.0, z).wide();
        let kind = self.book.post(name).unwrap();
        self.world.spawn((
            Spot { at, place: self.room, turn: Quat::around(Vec3::Y, 1.5) },
            Post { kind, ..Post::default() },
        ))
    }

    fn resident(&mut self, x: f32, z: f32) -> Entity {
        let legs = Legs { walk: 1.6, ..Legs::default() };
        let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
        let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
        let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
        self.world.spawn((
            Spot { at: Vec3::new(x, 0.0, z).wide(), place: self.room, ..Spot::default() },
            Walker::default(),
            legs,
            body,
            Resident { routine: 1, ..Resident::default() },
        ))
    }

    /// Eight people, their beds on one side of the wall and their work on the other. There is room for three at the forge.
    fn full() -> (Self, Vec<Entity>) {
        let mut town = Self::new();
        let mut all = Vec::new();
        for i in 0..8 {
            let x = i as f32 * 2.0 - 12.0;
            all.push(town.resident(x, 12.0));
            town.post("bed", x, 16.0);
            town.post("table", x, -14.0);
            town.post("stall", x, -6.0);
            if i < 3 {
                town.post("forge", x, -10.0);
            }
        }
        (town, all)
    }

    fn until(&mut self, hour: f64) {
        while self.hours < hour {
            self.world.tick += 1;
            self.world.refresh_all();
            self.hours += HOURS * f64::from(TICK) * 60.0;
            plan(&mut self.world);
            let now = Now { hours: self.hours, people: &self.people, near: 60.0 };
            let wishes = live(&mut self.world, &self.book, now, TICK);
            walk_all(&mut self.world, &wishes, TICK);
        }
    }

    fn doing(&self, who: Entity) -> &str {
        self.book.called(self.world.get_or_default::<Doing>(who).kind)
    }

    fn count(&self, all: &[Entity], what: &str) -> usize {
        all.iter().filter(|who| self.doing(**who) == what).count()
    }

    fn reasons(&self, who: Entity) -> String {
        self.world.notes_about(who).iter().map(|note| format!("{}\n", note.text)).collect()
    }
}

#[test]
fn everyone_is_where_their_routine_says() {
    for seen in [false, true] {
        let (mut town, all) = Town::full();
        if seen {
            let spot = Spot { place: town.room, ..Spot::default() };
            town.people = vec![town.world.spawn(spot)];
        }
        for (hour, what, count) in [(11.5, "forge", 3), (11.5, "stall", 5), (12.6, "table", 8)] {
            town.until(hour);
            let there = town.count(&all, what);
            assert_eq!(there, count, "{what} at {hour}, seen: {seen}\n{}", town.reasons(all[7]));
        }
        town.until(23.5);
        assert_eq!(town.count(&all, "bed"), 8, "seen: {seen}\n{}", town.reasons(all[0]));
        // They stand at their posts and look the way these do.
        for who in &all {
            let post = town.world.get::<Resident>(*who).unwrap().post;
            let (own, there) = (town.world.get::<Spot>(*who).unwrap(), town.world.get::<Spot>(post).unwrap());
            assert!(own.at.distance(there.at) < 1.1, "{} m away", own.at.distance(there.at));
            assert!(!seen || own.turn.forward().dot(there.turn.forward()) > 0.98);
        }
    }
}

#[test]
fn nobody_shares_a_post_and_owners_keep_theirs() {
    let (mut town, all) = Town::full();
    // The first bed belongs to whoever starts furthest away from it.
    let bed = town.book.post("bed").unwrap();
    let first = town.world.view::<&Post>().find(|(_, post)| post.kind == bed).unwrap().0;
    town.world.get_mut::<Post>(first).unwrap().owner = all[7];
    let mut hour = 5.0;
    while hour < 29.0 {
        hour += 0.1;
        town.until(hour);
        let posts: Vec<Entity> =
            all.iter().map(|who| town.world.get::<Resident>(*who).unwrap().post).collect();
        let posts: Vec<Entity> = posts.into_iter().filter(|post| !post.is_none()).collect();
        assert_eq!(posts.iter().collect::<BTreeSet<_>>().len(), posts.len(), "at {hour:.1}: {posts:?}");
    }
    assert_eq!(town.world.get::<Resident>(all[7]).unwrap().post, first);
}

#[test]
fn a_post_that_goes_or_cannot_be_reached_is_left_for_another() {
    let mut town = Town::new();
    let who = town.resident(-10.0, 12.0);
    let (near, far) = (town.post("forge", -10.0, 8.0), town.post("forge", -10.0, -8.0));
    town.until(9.0);
    assert_eq!(town.world.get::<Resident>(who).unwrap().post, near);
    town.world.despawn(near);
    town.until(11.0);
    assert_eq!((town.world.get::<Resident>(who).unwrap().post, town.doing(who)), (far, "forge"));
    // There are no tables.
    town.until(12.8);
    assert_eq!(town.doing(who), "nothing");
    // The nearer bed is walled in.
    town.post("bed", -4.0, -12.0);
    for (at, size) in [
        ([-4.0, 2.0, -14.0], [4.0, 4.0, 0.3]),
        ([-4.0, 2.0, -10.0], [4.0, 4.0, 0.3]),
        ([-6.0, 2.0, -12.0], [0.3, 4.0, 4.3]),
        ([-2.0, 2.0, -12.0], [0.3, 4.0, 4.3]),
    ] {
        town.block(at, size);
    }
    let open = town.post("bed", 12.0, 12.0);
    town.world.keep_notes(das_entity::Notes::default());
    town.until(23.8);
    assert_eq!(town.world.get::<Resident>(who).unwrap().post, open, "{}", town.reasons(who));
    let why = town.reasons(who);
    assert!(why.contains("cannot get to") && why.contains("goes to bed"), "{why}");
}

#[test]
fn whoever_was_called_away_goes_back() {
    let mut town = Town::new();
    let who = town.resident(-10.0, 12.0);
    town.post("forge", -6.0, 12.0);
    town.until(8.0);
    assert_eq!(town.doing(who), "forge");
    call_away(&mut town.world, who, 600);
    assert_eq!(town.doing(who), "nothing");
    town.until(8.2);
    assert_eq!(town.doing(who), "nothing");
    town.until(9.0);
    assert_eq!(town.doing(who), "forge");
    // Nothing happens to those without a routine.
    call_away(&mut town.world, Entity::NONE, 5);
}

#[test]
fn the_same_town_lives_the_same_day() {
    let end = || {
        let (mut town, _) = Town::full();
        town.until(20.0);
        town.world.save()
    };
    assert_eq!(end(), end());
}

#[test]
fn mistakes_in_the_text_are_explained() {
    let book = Book::read(TOWN).unwrap();
    assert_eq!((book.posts.len(), book.routines[0].entries.len()), (4, 4));
    for (text, what) in [
        ("post 1 bed\npost 1 forge", "line 2: this number or name is taken"),
        ("post 1 bed\nroutine 1 a\n 7:00 at bet", "there is no post bet. There is bed"),
        ("post 1 bed\n7:00 at bed", "Write routine 1 smith over it"),
        ("post 1 bed\nroutine 1 a\n 7:00 at bed\n 6:00 at bed", "Write the hours in order"),
        ("post 1 bed\nroutine 1 a\n 24:00 at bed", "an hour from 0:00 to 23:59"),
        ("post 1 bed\nroutine 1 a\n 7:00", "needs a place"),
        ("post 1 bed\nroutine 1 a\n 7:00 at bed every 0", "a number from 1 to 720"),
        ("post 1 bed\nroutine 1 a", "routine a has no hours. Add a line such as 7:00 at bed"),
        ("post 1 bed\nroutine 1 a late 5", "Use spread 15"),
        ("post x bed", "a number from 1 to 60000"),
    ] {
        let found = Book::read(text).unwrap_err();
        assert!(found.contains(what), "{text}\n{found}");
    }
}
