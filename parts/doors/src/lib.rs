//! Doors that slide open for whoever comes near, and close behind them. Without power they stay as they are, and somebody
//! has to push. They stop people, shots, sight and light. Paths lead through them all the same: see `das_physics::layer`.
//!
//! ```
//! # use das_doors::{Door, advance, spawn};
//! # use das_entity::World;
//! # use das_math::Vec3;
//! # use das_place::{Place, Spot};
//! # let mut world = World::new();
//! # das_physics::register(&mut world);
//! das_doors::register(&mut world);
//! let hall = world.spawn((Spot::default(), Place::default()));
//! // Its front looks to -Z. The spot is the middle of the threshold.
//! let door = spawn(&mut world, Spot { place: hall, ..Spot::default() }, Vec3::new(4.0, 3.2, 0.2));
//! // In each step, with everyone who can open doors.
//! let people = [];
//! advance(&mut world, &people, 1.0 / 60.0);
//! assert_eq!(world.get::<Door>(door).unwrap().open, 0.0);
//! ```

use das_entity::{Entity, World, component};
use das_math::{DVec3, Vec3};
use das_physics::{Collider, form, layer};
use das_place::{Spot, seen_from};

component! {
    /// A door of two leaves. Its [`Spot`] is the middle of the threshold, and its front looks to -Z.
    pub struct Door: nearby {
        size: Vec3 = Vec3::new(2.0, 2.4, 0.15),
        /// From 0 for shut to 1.
        open: f32 = 0.0,
        /// Metres from its middle at which it opens by itself.
        near: f32 = 3.4,
        /// Seconds to open with power, and how many times slower it is for one who pushes.
        seconds: f32 = 0.7,
        heavy: f32 = 5.0,
        /// How long it still waits, in seconds.
        waits: f32 = 0.0,
        /// Without power nothing moves by itself. The game sets this.
        powered: bool = true,
        /// Shut and stays so, whoever comes. Paths lead around it. The game sets this.
        locked: bool = false,
        spare: u16 = 0,
    }

    /// One half of a door.
    pub struct Leaf: nearby {
        door: Entity = Entity::NONE,
        /// The side it goes to: -1 or 1.
        side: f32 = 1.0,
        spare: u32 = 0,
    }
}

/// How close somebody must stand to push, and how long a door waits after the last one, in seconds.
const PUSHES: f64 = 1.5;
const WAITS: f32 = 0.9;
/// How much of a leaf stays to be seen when it is open.
const LEFT: f32 = 0.06;

pub fn register(world: &mut World) {
    world.register::<Door>();
    world.register::<Leaf>();
}

/// Puts up a door, and says which entity it is. Give its leaves a look with [`leaves`].
pub fn spawn(world: &mut World, spot: Spot, size: Vec3) -> Entity {
    let size = size.max(Vec3::new(0.2, 0.2, 0.02));
    let door = world.spawn((spot, Door { size, ..Door::default() }));
    for side in [-1.0, 1.0] {
        let leaf = Vec3::new(size.x * 0.5, size.y, size.z);
        let middle = Vec3::new(0.0, size.y * 0.5, 0.0);
        let layers = layer::SOLID | layer::DOOR;
        world.spawn((
            Spot { at: leaf_at(&spot, size, side, 0.0), ..spot },
            Collider { size: leaf, middle, form: form::BOX, layers },
            Leaf { door, side, ..Leaf::default() },
        ));
    }
    door
}

/// Both halves of a door.
pub fn leaves(world: &World, door: Entity) -> Vec<Entity> {
    world.view::<&Leaf>().filter(|(_, leaf)| leaf.door == door).map(|(who, _)| who).collect()
}

/// Where the foot of a leaf is, for a door that is open so far.
pub fn leaf_at(spot: &Spot, size: Vec3, side: f32, open: f32) -> DVec3 {
    // Slowly at both ends, as something heavy.
    let eased = open * open * (3.0 - 2.0 * open);
    let off = size.x * (0.25 + 0.5 * eased * (1.0 - LEFT)) * side;
    spot.at + spot.turn.turn(Vec3::new(off, 0.0, 0.0)).wide()
}

/// Opens and shuts every door. `people` are those who can open one.
pub fn advance(world: &mut World, people: &[Entity], seconds: f32) {
    let people: Vec<Spot> = people.iter().filter_map(|who| world.get::<Spot>(*who).copied()).collect();
    let doors: Vec<_> =
        world.view::<(&Door, &Spot)>().map(|(who, (door, spot))| (who, *door, *spot)).collect();
    let mut moved = Vec::new();
    for (who, door, spot) in doors {
        // The nearest one, on the floor of the door. Whoever is a storey above does not count.
        let off = |person: &Spot| {
            // Somebody outside of a ship is in another place than its door.
            let same = person.place == spot.place || cfg!(fault = "doors_only_see_their_own_place");
            if same { person.at - spot.at } else { seen_from(world, person, spot.place).0 - spot.at }
        };
        let near = people.iter().map(off).filter(|off| off.y.abs() < f64::from(door.size.y));
        let near = near.map(DVec3::length).fold(f64::MAX, f64::min);
        let reach = f64::from(door.near.max(door.size.x * 0.5));
        let mut new = door;
        let step = seconds / door.seconds.max(0.05);
        // Whoever stands in it keeps it from closing, with power or without.
        let someone = near < reach;
        new.waits = if someone { WAITS } else { (door.waits - seconds).max(0.0) };
        let wanted = match (door.locked, door.powered || cfg!(fault = "doors_need_no_power")) {
            (true, _) if near > PUSHES => -step,
            (false, true) if new.waits > 0.0 => step,
            (false, true) => -step,
            (false, false) if near < PUSHES + f64::from(door.size.z) => step / door.heavy.max(1.0),
            _ => 0.0,
        };
        #[cfg(fault = "doors_shut_on_people")]
        let wanted = if door.powered { -step } else { wanted };
        new.open = (door.open + wanted).clamp(0.0, 1.0);
        if new.waits == door.waits && new.open == door.open {
            continue;
        }
        if let Some(mut door) = world.get_mut::<Door>(who) {
            *door = new;
        }
        if new.open != door.open {
            moved.push((who, spot, new));
        }
    }
    // A locked door is a wall, also for whoever plans a way.
    let mut shut = Vec::new();
    for (leaf, (of, solid)) in world.view::<(&Leaf, &Collider)>() {
        let Some(door) = world.get::<Door>(of.door) else { continue };
        let wall = door.locked && door.open == 0.0 && !cfg!(fault = "paths_lead_through_locked_doors");
        let layers = if wall { solid.layers & !layer::DOOR } else { solid.layers | layer::DOOR };
        if layers != solid.layers {
            shut.push((leaf, layers));
        }
    }
    for (leaf, layers) in shut {
        if let Some(mut solid) = world.get_mut::<Collider>(leaf) {
            solid.layers = layers;
        }
    }
    if moved.is_empty() {
        return;
    }
    world.each::<(&mut Spot, &Leaf)>(|_, (mut spot, leaf)| {
        if let Some((_, of, door)) = moved.iter().find(|(who, ..)| *who == leaf.door) {
            spot.at = leaf_at(of, door.size, leaf.side, door.open);
        }
    });
}
