//! An evening on a square with hundreds of people.

pub mod people;
pub mod town;

use das_entity::{Entity, World};
use das_game::Surroundings;
use das_math::{DVec3, Random, Vec3};
use das_paths::Walkable;
use das_place::{Place, Spot};
use das_server::{Account, Rules};
use people::{Crowd, Sight, Stroller};
use square_shared::Square;
use town::{BALCONY, HIGH, LONG, WIDE};

das_entity::component! {
    /// The place that everything stands in.
    pub struct Town {}
}

/// Ticks within which everybody sets out.
pub const HEAD_START: u32 = 60 * 12;

pub struct SquareRules;

impl Rules for SquareRules {
    type Game = Square;

    fn start(world: &mut World) {
        world.register::<Town>();
        world.register::<Crowd>();
        world.register::<Sight>();
        world.register::<Stroller>();
        das_paths::register(world);
        let place = Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() };
        let sky = Surroundings {
            // Low, so the air makes its light warm.
            sun: Vec3::new(-0.80, 0.17, 0.28),
            sun_strength: 5.0,
            air: 1.0,
            clouds: 0.35,
            wind: Vec3::new(2.0, 0.0, 1.0),
            haze: 0.0022,
            haze_color: Vec3::new(0.80, 0.86, 1.0),
            ..Surroundings::default()
        };
        // Nobody who lives here goes up to the balcony.
        let floors = Walkable {
            low: Vec3::new(-WIDE - 2.5, -0.5, -LONG - 2.5),
            high: Vec3::new(WIDE + 2.5, 3.0, LONG + 0.5),
            ..Walkable::default()
        };
        let town = world.spawn((Spot::default(), place, sky, floors, Town {}));
        world.spawn((Crowd::default(),));
        town::build(world, town);
    }

    fn join(world: &mut World, _: Account) -> Entity {
        let Some(town) = world.only::<Town>() else { return Entity::NONE };
        let number = u64::from(world.tick) << 16 | world.count() as u64;
        let mut random = Random::for_each_of(1, number, 0);
        let x = f64::from(random.between(-1.5, 1.5));
        let at = DVec3::new(x, f64::from(HIGH), f64::from(BALCONY) - 2.0);
        let who = people::person(world, town, at, number);
        if let Some(mut spot) = world.get_mut::<Spot>(who) {
            spot.turn = das_math::Quat::NONE;
        }
        world.insert(who, das_movement::Legs::default());
        who
    }

    fn tick(world: &mut World, seconds: f32) {
        people::fill(world);
        people::stroll(world, seconds);
    }
}
