//! What is true in Valley. Browsers never see this code, and cannot change anything but through their input.

mod birds;
mod views;

use das_entity::{Entity, World};
use das_game::Surroundings;
use das_ground::{Grown, Lands, Recipe};
use das_herds::Species;
use das_math::{DVec3, Quat, Random, Vec3};
use das_movement::{Legs, Walker};
use das_net::Everywhere;
use das_physics::{Collider, form, layer};
use das_place::{Extent, Inside, Place, Spot, move_places};
use das_server::{Account, Rules};
use das_weather::Climate;
use valley_shared::{Asked, Guest, LAND, VIEWS, Valley};

/// Seconds from one noon to the next.
const DAY: f32 = 1500.0;
/// The world turns around this. The sun goes up on one side of the meadow and down on the other.
const AXIS: Vec3 = Vec3::new(0.0, 0.42, 0.91);
/// How far up its sky belongs to it, in metres.
const SKY: f32 = 1200.0;
/// Grazers, and packs that live on them.
const KINDS: [Species; 2] = [Species::START, Species::PACK];
const PACKS: usize = 1;
const HERDS: usize = 4;
/// The number of grass in the recipe.
const GRASS: u16 = 6;

das_entity::component! {
    /// The world that everybody walks on.
    pub struct Home {}

    /// A place that is worth a look, by its number.
    pub struct Outlook {
        view: u32 = 0,
    }
}

pub struct ValleyRules;

impl Rules for ValleyRules {
    type Game = Valley;

    fn start(world: &mut World) {
        world.register::<Home>();
        world.register::<Outlook>();
        world.register::<birds::Arm>();
        let recipe = Recipe::read(LAND).unwrap_or_else(|problem| panic!("ground/valley.ground: {problem}"));
        let radius = recipe.land.radius;
        let light = Surroundings {
            sun: Vec3::new(1.0, 0.0, 0.0),
            sun_color: Vec3::new(1.0, 0.95, 0.88),
            sun_strength: 4.0,
            sky_strength: 0.06,
            above: Vec3::new(0.10, 0.13, 0.22),
            horizon: Vec3::new(0.12, 0.13, 0.20),
            ground: Vec3::new(0.10, 0.13, 0.09),
            haze: 0.0,
            darkest: 0.07,
            ..Surroundings::default()
        };
        let space = world.spawn((Spot::default(), Place::default(), light, Everywhere {}));
        let reach = Vec3::new(1.0, 1.0, 1.0) * (radius + SKY);
        // The sun stays where it is, and the world turns under it.
        let day = Surroundings { sun: Vec3::ZERO, wind: Vec3::new(2.6, 0.2, 1.9), ..light };
        let axis = AXIS.direction_or(Vec3::Y);
        let spin = axis * (std::f32::consts::TAU / DAY);
        let home = world.spawn((
            // The middle of the morning.
            Spot { place: space, turn: Quat::around(axis, -2.3), ..Spot::default() },
            Place { pull: 9.0, radius, spin, ..Place::default() },
            Inside { low: -reach, high: reach, loose: true, ..Inside::default() },
            Extent { radius: radius + 600.0 },
            day,
            Home {},
            Everywhere {},
        ));
        recipe.put(world, home);
        let climate = Climate {
            clearest: 0.18,
            cloudiest: 0.85,
            rainy: 0.25,
            lasts: 240.0,
            changes: 60.0,
            wind: 1.2e-3,
            seed: 9,
            ..Climate::START
        };
        world.insert(home, climate);
        das_ground::prepare(world);
        let lands = world.derived::<Lands>();
        let Some(land) = lands.of(home) else { return };
        for (view, spot) in views::find(land).into_iter().enumerate() {
            world.spawn((Spot { place: home, ..spot }, Outlook { view: view as u32 }));
        }
    }

    fn join(world: &mut World, _: Account) -> Entity {
        let mut random = Random::for_each_of(1, u64::from(world.tick), world.count() as u64);
        let color = Vec3::new(random.between(0.4, 1.0), random.between(0.4, 1.0), random.between(0.4, 1.0));
        let legs = Legs { run: 9.0, ..Legs::default() };
        let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
        let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
        let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
        let spot = beside(world, 0, &mut random);
        world.spawn((spot, Walker::default(), legs, body, Guest { color }))
    }

    fn tick(world: &mut World, seconds: f32) {
        for Asked { player, view, later, throws } in world.hear::<Asked>() {
            if throws {
                birds::throw(world, player);
            }
            if (1..=VIEWS.len() as u32).contains(&view) {
                let mut random = Random::for_each_of(2, u64::from(world.tick), player.to_bits());
                let spot = beside(world, view - 1, &mut random);
                world.insert(player, spot);
                world.insert(player, Walker::default());
            }
            if later {
                let turn = Quat::around(AXIS.direction_or(Vec3::Y), std::f32::consts::TAU / 8.0);
                world.each::<(&mut Spot, &Home)>(|_, (mut spot, _)| {
                    spot.turn = (turn * spot.turn).normalized();
                });
            }
        }
        das_weather::pass(world, seconds);
        animals(world, seconds);
        birds::live(world, seconds);
        move_places(world, seconds);
    }
}

/// At one of the views, but not inside of somebody else.
fn beside(world: &World, view: u32, random: &mut Random) -> Spot {
    let found = world.view::<(&Spot, &Outlook)>().find(|(_, (_, outlook))| outlook.view == view);
    let Some((_, (spot, _))) = found else { return Spot::default() };
    let aside = Vec3::new(random.between(-1.5, 1.5), 0.0, random.between(-0.5, 1.5));
    let at = spot.at + spot.turn.turn(aside).wide();
    let ground =
        world.derived_before::<Lands>().and_then(|lands| Some(lands.of(spot.place)?.first_surface(at)));
    Spot { at: ground.unwrap_or(at), ..*spot }
}

/// Herds that graze in clearings around everybody.
fn animals(world: &mut World, seconds: f32) {
    let Some(home) = world.only::<Home>() else { return };
    let lands = world.derived::<Lands>();
    let Some(land) = lands.of(home) else { return };
    let suits = |_: &World, _: Entity, at: DVec3| {
        let ground = land.first_surface(at);
        (land.matter_at(ground) == GRASS).then_some(ground)
    };
    let growths = &land.field().recipe().growths;
    let tree = |grown: &Grown| growths[usize::from(grown.which)].tall > 3.0;
    let open = |world: &World, place: Entity, at: DVec3| {
        suits(world, place, at).filter(|at| land.nearest_that(*at, 12.0, tree).is_none())
    };
    let people: Vec<Entity> = world.view::<&Guest>().map(|(who, _)| who).collect();
    das_herds::settle(world, home, (0, &KINDS[0]), HERDS, &people, &open);
    das_herds::settle(world, home, (1, &KINDS[1]), PACKS, &people, &open);
    das_herds::live(world, &KINDS, &people, &suits, seconds);
}
