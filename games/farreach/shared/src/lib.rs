//! Farreach: build onto a small ship, walk around inside while it flies, break it, and land on a planet to dig.

pub mod fly;
pub mod kinds;
pub mod tale;

use das_birds::Birds;
use das_entity::{Entity, World, component};
use das_forces::glide;
use das_game::Game;
use das_ground::{Land, Lands, Scans, Shell};
use das_machines::{Machine, Machines, Part, Target, arm_of, look_at, turned_size};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Walker, Wish, walk};
use das_place::{Inside, Spot, seen_from};
use das_weather::Weather;

/// What [`Dug`] says when it was a tree. No ground is made of it.
pub const WOOD: u32 = 1000;

/// What stands on decks: the name of its model in `assets/deck.pack`, and the box that people bump into. Its middle is that
/// far from the spot where it stands. The numbers are kept in saved worlds, so new ones go to the end.
pub const FITTINGS: [(&str, Vec3, Vec3); 6] = [
    ("mast", Vec3::new(0.16, 3.6, 0.16), Vec3::new(0.0, 1.8, 0.0)),
    ("rail", Vec3::new(2.0, 1.08, 0.08), Vec3::new(0.0, 0.54, 0.0)),
    ("tanks", Vec3::new(2.4, 1.40, 3.6), Vec3::new(0.0, 0.70, -0.1)),
    ("dish", Vec3::new(0.8, 2.2, 0.8), Vec3::new(0.0, 1.1, 0.0)),
    ("power", Vec3::new(1.62, 1.52, 0.96), Vec3::new(0.0, 0.76, 0.0)),
    ("wing", Vec3::new(8.0, 0.5, 3.0), Vec3::new(3.95, 0.9, 0.0)),
];

component! {
    /// One of the animals that nobody wrote: the seed of its world made its kind. See `fauna.rs` on the server.
    pub struct Creature: nearby {
        /// 1 is as large as the model.
        size: f32 = 1.0,
        color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
        /// 0 for the legs of a grazer, 1 for those of a hunter.
        form: u32 = 0,
    }

    /// One tick's wish.
    pub struct Input {
        right: f32 = 0.0,
        ahead: f32 = 0.0,
        rise: f32 = 0.0,
        roll: f32 = 0.0,
        look_left: f32 = 0.0,
        look_up: f32 = 0.0,
        /// See [`button`].
        buttons: u32 = 0,
        /// What is in the builder's hand. See [`Choice`].
        choice: u32 = 0,
        /// What was chosen in a menu. See [`tale::Order`].
        order: u32 = 0,
    }

    /// Who sits at a helm. On the player.
    pub struct Pilot: nearby predicted {
        helm: Entity = Entity::NONE,
        /// Where they look, from straight ahead. The ship turns until that is straight ahead.
        left: f32 = 0.0,
        up: f32 = 0.0,
    }

    /// Somebody in a suit, for the picture. The colour goes over its light parts.
    pub struct Suit: nearby {
        color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
    }

    /// The lamp on someone's helmet is on.
    pub struct SuitLamp: nearby {}

    /// A ship is flown from here. An entity inside the ship, tied to its part.
    pub struct Helm: nearby {}

    /// A cargo crate, as wide as it is high.
    pub struct Crate: nearby {}

    /// Something that stands on a deck and stays there. The kind is one of [`FITTINGS`].
    pub struct Fitting: nearby {
        kind: u32 = 0,
    }

    /// A lump of stone.
    pub struct Rock: nearby {
        radius: f32 = 1.0,
        form: u32 = 0,
    }

    /// What someone has dug up, in cubic metres of each matter of [`CINDER`].
    pub struct Haul: nearby {
        rock: f32 = 0.0,
        soil: f32 = 0.0,
        sand: f32 = 0.0,
        snow: f32 = 0.0,
        ore: f32 = 0.0,
    }

    /// Which star this is, and which can be reached from here. Numbers of names, see `das_net::name_from`.
    pub struct Star: nearby {
        here: u64 = 0,
        to: u64 = 0,
    }

    /// A ship gets ready to jump to another star.
    pub struct Jump: nearby {
        to: u64 = 0,
        /// Seconds until it is gone.
        left: f32 = 0.0,
        spare: u32 = 0,
    }

    /// Announced: ground was dug up or poured out.
    pub struct Dug: nearby {
        matter: u32 = 0,
        radius: f32 = 1.0,
        out: Vec3 = Vec3::ZERO,
    }

    /// Announced: something blew up.
    pub struct Boom: nearby {
        size: f32 = 1.0,
    }

    /// Announced: a part broke. Browsers throw its shards about.
    pub struct Wreck: nearby {
        kind: u32 = 0,
        color: u32 = 0,
        /// How it moved.
        speed: Vec3 = Vec3::ZERO,
    }

    /// Announced: something was built or taken away, or two things ran into each other.
    pub struct Noise: nearby {
        /// One of [`noise`].
        what: u32 = 0,
        loud: f32 = 1.0,
    }

    /// Announced to one player: why something did not work. See [`why`].
    pub struct Note: nearby {
        why: u32 = 0,
    }
}

pub mod button {
    pub const JUMP: u32 = 1;
    pub const RUN: u32 = 2;
    pub const CROUCH: u32 = 4;
    /// Sit down at a helm, or stand up. For one tick.
    pub const USE: u32 = 8;
    pub const BUILD: u32 = 16;
    pub const TAKE: u32 = 32;
    pub const BLAST: u32 = 64;
    /// Back to the station.
    pub const HOME: u32 = 128;
    pub const DIG: u32 = 256;
    pub const POUR: u32 = 512;
    /// The suit's lamp on or off. For one tick.
    pub const LAMP: u32 = 1024;
    /// Jump to another star, or stop that. Only at the helm.
    pub const STAR: u32 = 2048;
}

pub mod noise {
    pub const BUILT: u32 = 1;
    pub const TAKEN: u32 = 2;
    pub const BUMP: u32 = 3;
    pub const BROKE: u32 = 4;
    pub const JUMPED: u32 = 5;
    pub const DOOR: u32 = 6;
}

pub mod why {
    pub const NOTHING_THERE: u32 = 1;
    pub const NO_ROOM: u32 = 2;
    pub const SOMEONE_THERE: u32 = 3;
    pub const NOTHING_TO_HOLD: u32 = 4;
    pub const NO_GROUND: u32 = 5;
    pub const TOO_DEEP: u32 = 6;
    pub const NOTHING_TO_POUR: u32 = 7;
    pub const NO_STAR: u32 = 8;
    pub const NOT_FREE: u32 = 9;
    pub const CAME_BACK: u32 = 10;
    pub const TOO_FULL: u32 = 11;
    pub const CANNOT_MAKE: u32 = 12;
    pub const WANTS_TO_TRADE: u32 = 13;
    pub const TRADED: u32 = 14;
    pub const CANNOT_CARRY: u32 = 15;
}

/// How far a builder reaches, in metres.
pub const REACH: f32 = 7.0;
/// How far a charge flies.
pub const FAR: f32 = 160.0;

/// The planet: its shape for the server and the browser, and its looks for the browser.
pub const CINDER: &str = include_str!("../ground/cinder.ground");
/// The green one.
pub const MOSS: &str = include_str!("../ground/moss.ground");
/// The rock near the station that can be dug and pushed.
pub const DRIFTER: &str = include_str!("../ground/drifter.ground");
/// The shapes of the scans that lie about on both. `client/assets/README.md` says how to make it.
pub const NATURE: &str = include_str!("../ground/nature.solids");

impl Haul {
    /// The hold for a matter of [`CINDER`].
    pub fn of(&mut self, matter: u16) -> &mut f32 {
        match matter {
            // What has grass on it is soil.
            2 | 6 => &mut self.soil,
            3 => &mut self.sand,
            4 => &mut self.snow,
            5 => &mut self.ore,
            _ => &mut self.rock,
        }
    }

    /// The matter there is most of.
    pub fn most(&self) -> u16 {
        let all = self.all().into_iter().zip(1..);
        all.max_by(|a, b| a.0.1.total_cmp(&b.0.1)).map_or(1, |(_, matter)| matter)
    }

    pub fn all(&self) -> [(&'static str, f32); 5] {
        [
            ("rock", self.rock),
            ("soil", self.soil),
            ("sand", self.sand),
            ("snow", self.snow),
            ("ore", self.ore),
        ]
    }
}

/// What a builder wants to place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    pub kind: u16,
    pub turn: u8,
    pub color: u8,
}

impl Choice {
    pub fn packed(self) -> u32 {
        u32::from(self.kind) << 16 | u32::from(self.turn) << 8 | u32::from(self.color)
    }

    pub fn from_packed(all: u32) -> Self {
        Self { kind: (all >> 16) as u16, turn: (all >> 8) as u8, color: all as u8 }
    }

    /// The part in front of what someone looks at. `None` if there is no such kind.
    pub fn part(self, target: &Target) -> Option<Part> {
        let size = kinds::kind(self.kind)?.size.map(i32::from);
        let size = turned_size(size, self.turn);
        // It touches with its near side, and its middle is where they look.
        let low: [i32; 3] = std::array::from_fn(|i| match target.out[i] {
            1 => target.free[i],
            -1 => target.free[i] - size[i] + 1,
            _ => target.free[i] - (size[i] - 1) / 2,
        });
        let [x, y, z] = low.map(|part| part.clamp(-30_000, 30_000) as i16);
        Some(Part { kind: self.kind, turn: self.turn, color: self.color, x, y, z, ..Part::default() })
    }
}

/// Told by [`Game::act`] for the server, which decides.
#[derive(Clone, Copy, Debug)]
pub struct Asked {
    pub player: Entity,
    pub buttons: u32,
    pub choice: Choice,
}

/// Told when someone wants to ride.
#[derive(Clone, Copy, Debug)]
pub struct Mounts {
    pub player: Entity,
    pub mount: Entity,
}

/// Told when someone walked, for what they push on the way.
#[derive(Clone, Copy, Debug)]
pub struct Walked {
    pub player: Entity,
    pub wish: Wish,
}

/// Told when someone chose something in a menu.
#[derive(Clone, Copy, Debug)]
pub struct Ordered {
    pub player: Entity,
    pub order: tale::Order,
}

/// The number of grass in the recipe of Moss.
pub const GRASS: u16 = 6;

/// The wind near the ground of a round world, in metres a second. It turns slowly, and is harder in bad weather.
pub fn breeze(weather: &Weather, at: DVec3) -> Vec3 {
    let up = at.narrow().direction_or(Vec3::Y);
    let turned = (weather.gone * 9.0 % std::f64::consts::TAU) as f32 + 0.7;
    let (one, other) = (Vec3::X - up * up.x, Vec3::Z - up * up.z);
    let way = (one * das_math::cos(turned) + other * das_math::sin(turned)).direction_or(Vec3::ZERO);
    way * (1.5 + 4.0 * weather.cover.max(weather.rain))
}

/// What the browser shows of a [`Creature`]. The numbers of `das_behaviours::Shown`.
pub mod shows {
    pub const GRAZES: u32 = 1;
    /// Goes low, with its head ahead.
    pub const STALKS: u32 = 2;
    pub const THREATENS: u32 = 3;
}

/// The flyers of Moss: few in a flock, large and slow.
pub const FLYERS: Birds = Birds {
    seed: 23,
    square: 190.0,
    often: 0.5,
    flock: [5, 14],
    apart: 3.6,
    wide: [32.0, 62.0],
    high: [14.0, 30.0],
    fast: 11.5,
    strokes: 1.15,
    flies: 80.0,
    sits: 35.0,
    far: 460.0,
    body: 0.35,
};

/// The ground that they sit on. Grass is never under water.
pub fn roosts(land: &Shell, at: DVec3) -> Option<(DVec3, Vec3)> {
    let (ground, matter) = land.field().ground_at(at);
    (matter == GRASS).then(|| (ground, ground.narrow().direction_or(Vec3::Y)))
}

pub struct Farreach;

impl Game for Farreach {
    const NAME: &'static str = "Farreach";
    type Input = Input;

    fn register(world: &mut World) {
        das_physics::register(world);
        das_forces::register(world);
        das_movement::register(world);
        das_machines::register(world);
        das_rooms::register(world);
        das_ground::register(world);
        world.set_derived(Scans::read(&[CINDER, MOSS, DRIFTER], NATURE).unwrap_or_default());
        das_weather::register(world);
        das_fire::register(world);
        das_herds::register(world);
        das_behaviours::register(world);
        world.register::<Creature>();
        das_birds::register(world);
        tale::register(world);
        world.register::<Pilot>();
        world.register::<Helm>();
        world.register::<Suit>();
        world.register::<SuitLamp>();
        world.register::<Star>();
        world.register::<Jump>();
        world.register::<Crate>();
        world.register::<Rock>();
        world.register::<Haul>();
        world.register::<Dug>();
        world.register::<Boom>();
        world.register::<Wreck>();
        world.register::<Noise>();
        world.register::<Note>();
        world.register::<Fitting>();
    }

    fn prepare(world: &mut World) {
        das_machines::prepare(world);
        das_ground::prepare(world);
        room_inside(world);
    }

    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        // A browser hears about a large ship bit by bit. Until all of it is there, nobody can walk in it.
        let place = world.get::<Spot>(player).map_or(Entity::NONE, |spot| spot.place);
        if !is_here(world, place) {
            return;
        }
        let pressed = |button| input.buttons & button != 0;
        let order = tale::Order::from_packed(input.order);
        if order != tale::Order::None {
            world.tell(Ordered { player, order });
        }
        if das_scenes::watched_by(world, player).is_some() {
            // Whoever watches does nothing else, but they still fall or float.
            walk(world, player, &Wish::default(), seconds);
            return;
        }
        // Whoever stands next to the keeper wants to talk, and the server sees to that.
        let other = tale::near::<tale::Keeper>(world, player).is_some()
            || arm_ahead(world, player).is_some()
            || door_ahead(world, player).is_some();
        if pressed(button::USE) && !other {
            if das_movement::mount_of(world, player).is_some() {
                das_movement::get_off(world, player);
            } else if let Some(mount) = mount_near(world, player) {
                // Only the server lets people get on something.
                world.tell(Mounts { player, mount });
            } else {
                fly::sit_or_stand(world, player);
            }
        }
        if pressed(button::STAR) {
            world.tell(Asked { player, buttons: button::STAR, choice: Choice::from_packed(input.choice) });
        }
        if fly::steer(world, player, input, seconds) {
            return;
        }
        let wish = Wish {
            right: input.right,
            ahead: input.ahead,
            rise: input.rise,
            roll: input.roll,
            look_left: input.look_left,
            look_up: input.look_up,
            jump: pressed(button::JUMP),
            run: pressed(button::RUN),
            crouch: pressed(button::CROUCH),
            ..Wish::default()
        };
        if !das_movement::ride(world, player, &wish, seconds) {
            walk(world, player, &wish, seconds);
            sweep_along(world, player, seconds);
            world.tell(Walked { player, wish });
        }
        let asks = button::BUILD
            | button::TAKE
            | button::BLAST
            | button::HOME
            | button::DIG
            | button::POUR
            | button::LAMP
            | button::USE;
        if input.buttons & asks != 0 {
            world.tell(Asked { player, buttons: input.buttons, choice: Choice::from_packed(input.choice) });
        }
    }

    fn guess(world: &mut World, seconds: f32) {
        das_machines::blow(world, seconds);
        glide(world, seconds);
    }
}

/// Whether all of a ship or a planet has arrived, if the place is one.
pub fn is_here(world: &World, place: Entity) -> bool {
    if world.has::<Land>(place) {
        return world.derived_before::<Lands>().is_some_and(|lands| lands.of(place).is_some());
    }
    let Some(machine) = world.get::<Machine>(place) else { return true };
    let machines = world.derived_before::<Machines>();
    machines.is_none_or(|machines| machines.of(place).is_some_and(|built| built.is_whole(machine)))
}

/// The room in and around a machine where its own gravity counts.
fn room_inside(world: &mut World) {
    let Some(machines) = world.derived_before::<Machines>() else { return };
    let all: Vec<(Entity, bool)> =
        world.view::<&Machine>().map(|(entity, machine)| (entity, machine.anchored)).collect();
    for (entity, anchored) in all {
        let Some(built) = machines.of(entity) else { continue };
        // Around a station it reaches far enough to walk on the outside.
        let (side, above) = if anchored { (1.5, 9.0) } else { (0.3, 2.2) };
        let new = Inside {
            low: built.low - Vec3::new(side, side, side),
            high: built.high + Vec3::new(side, above, side),
            ..Inside::default()
        };
        if world.get::<Inside>(entity) != Some(&new) {
            world.insert(entity, new);
        }
    }
}

/// Where a player looks from and to.
pub fn sight(world: &World, player: Entity) -> Option<Spot> {
    let (spot, walker) = (world.get::<Spot>(player)?, world.get::<Walker>(player)?);
    let legs = world.get::<das_movement::Legs>(player)?;
    Some(das_movement::eyes(spot, walker, legs))
}

/// How much harder air pulls than in reality, so that a hole in a ship is worth running from.
pub const PULLS: f32 = 4.0;

/// Air that rushes out of a ship takes people along.
fn sweep_along(world: &mut World, player: Entity, seconds: f32) {
    let Some((spot, walker)) = world.get::<Spot>(player).copied().zip(world.get::<Walker>(player).copied())
    else {
        return;
    };
    let middle = spot.at.narrow() + spot.turn.up() * 0.9;
    // Someone in a suit: how heavy they are, and how large they look.
    let body = (120.0, 0.8);
    let faster = das_rooms::drag(world, spot.place, middle, walker.velocity, body, PULLS, seconds);
    if faster != Vec3::ZERO {
        world.insert(player, Walker { velocity: walker.velocity + faster, ..walker });
    }
}

/// The piston or rotor that a player looks at and could move.
pub fn arm_ahead(world: &World, player: Entity) -> Option<Entity> {
    if fly::flies(world, player).is_some() {
        return None;
    }
    let eyes = sight(world, player)?;
    let target = look_at(world, &eyes, eyes.turn.forward() * REACH)?;
    arm_of(world, target.machine, target.part)
}

/// The door that a player could open or close: the nearest one ahead, open or not.
pub fn door_ahead(world: &World, player: Entity) -> Option<(Entity, u32)> {
    if fly::flies(world, player).is_some() {
        return None;
    }
    let eyes = sight(world, player)?;
    let machines = world.derived_before::<Machines>()?;
    let near = |(machine, _): (Entity, &Machine)| {
        let built = machines.of(machine)?;
        let from = seen_from(world, &eyes, machine);
        let doors = built.parts().iter().filter(|part| part.kind == kinds::DOOR);
        let ahead = doors.filter_map(|door| {
            let way = built.spot_of(&machines, door)?.0 - from.0.narrow();
            let far = way.length();
            let seen = from.1.forward().dot(way.direction_or(Vec3::Y));
            (far < REACH.min(2.6) && (seen > 0.75 || far < 0.9)).then_some((far, machine, door.id))
        });
        ahead.min_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)))
    };
    let all = world.view::<&Machine>().filter_map(near);
    let door = all.min_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    door.map(|(_, machine, door)| (machine, door))
}

/// The animal that someone could get on.
pub fn mount_near(world: &World, player: Entity) -> Option<Entity> {
    if fly::flies(world, player).is_some() || fly::helm_near(world, player).is_some() {
        return None;
    }
    das_movement::saddle_near(world, player, 2.4)
}

/// Where someone sits at a helm: behind it, facing it.
pub fn seat(helm: &Spot) -> Spot {
    let back = helm.turn.turn(Vec3::new(0.0, 0.0, 0.85));
    // The helm is a metre high, and its spot is its middle.
    let at = helm.at + (back - helm.turn.up() * 0.5).wide();
    Spot { at, turn: helm.turn, place: helm.place }
}

/// Straight ahead for a ship is where its helm looks.
pub fn bow(helm: &Spot) -> Quat {
    helm.turn
}
