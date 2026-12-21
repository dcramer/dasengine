//! Every body, weapon and building, as data.

use crate::{BROOD, WARDENS};
use das_combat::Weapon;
use das_entity::{Component, Kinds};
use das_math::Vec3;
use das_movement::Legs;
use std::sync::LazyLock;

/// Half the width of the station, in metres.
pub const EDGE: f32 = 102.0;

pub struct Body {
    pub name: &'static str,
    pub about: &'static str,
    pub side: u32,
    pub cost: f32,
    pub health: f32,
    pub armour: f32,
    pub weapons: [u32; 4],
    pub legs: Legs,
}

pub const WARDEN: u32 = 1;
pub const SKITTER: u32 = 2;
pub const SPITTER: u32 = 3;
pub const BRUTE: u32 = 4;

const PERSON: Legs = Legs {
    height: 1.8,
    radius: 0.35,
    eyes: 1.65,
    crouched: 0.65,
    walk: 4.0,
    run: 5.6,
    creep: 2.2,
    grip: 45.0,
    air_grip: 9.0,
    jump: 5.4,
    step: 0.45,
    steepest: 46.0,
    clings: false,
    spare_a: false,
    spare_b: 0,
    thrust: 0.0,
    righting: 9.0,
    swim: 3.2,
    skids: 0.0,
};

/// By number, from 1.
pub const BODIES: [Body; 4] = [
    Body {
        name: "Warden",
        about: "Rifle, pistol and torch",
        side: WARDENS,
        cost: 0.0,
        health: 100.0,
        armour: 40.0,
        weapons: [RIFLE, PISTOL, TORCH, 0],
        legs: PERSON,
    },
    Body {
        name: "Skitter",
        about: "Small and quick. Runs on walls and leaps",
        side: BROOD,
        cost: 0.0,
        health: 70.0,
        armour: 10.0,
        weapons: [BITE, LEAP, 0, 0],
        legs: Legs {
            height: 0.7,
            radius: 0.35,
            eyes: 0.45,
            walk: 7.3,
            run: 7.3,
            grip: 60.0,
            air_grip: 14.0,
            jump: 6.5,
            clings: true,
            righting: 12.0,
            skids: 9.0,
            ..PERSON
        },
    },
    Body {
        name: "Spitter",
        about: "Spits from afar and mends the brood",
        side: BROOD,
        cost: 16.0,
        health: 180.0,
        armour: 70.0,
        weapons: [SPIT, MEND, 0, 0],
        legs: Legs {
            height: 1.0,
            radius: 0.45,
            eyes: 0.8,
            walk: 4.6,
            run: 4.6,
            clings: true,
            righting: 8.0,
            ..PERSON
        },
    },
    Body {
        name: "Brute",
        about: "Huge. Breaks bodies and buildings",
        side: BROOD,
        cost: 40.0,
        health: 700.0,
        armour: 350.0,
        weapons: [SMASH, CHARGE, 0, 0],
        legs: Legs { height: 2.3, radius: 0.75, eyes: 1.9, walk: 4.6, run: 5.6, jump: 4.7, ..PERSON },
    },
];

pub fn body(number: u32) -> &'static Body {
    &BODIES[(number.max(1) as usize - 1).min(BODIES.len() - 1)]
}

pub const RIFLE: u32 = 1;
pub const PISTOL: u32 = 2;
pub const TORCH: u32 = 3;
pub const SHOTGUN: u32 = 4;
pub const LAUNCHER: u32 = 5;
pub const BITE: u32 = 11;
pub const LEAP: u32 = 12;
pub const SPIT: u32 = 13;
pub const MEND: u32 = 14;
pub const SMASH: u32 = 15;
pub const CHARGE: u32 = 16;
pub const TURRET_GUN: u32 = 21;
pub const SPIKES: u32 = 22;

das_entity::component! {
    /// What something costs.
    pub struct Price { points: f32 = 0.0 }
}

/// Magazines that somebody has besides the one in the weapon: at first, and at the most. Few, so that people think before
/// they fire, and want a supply near where they fight.
pub const MAGAZINES: [u16; 2] = [1, 2];
/// The same for grenades.
pub const GRENADES: [u16; 2] = [0, 1];

pub struct Arm {
    pub name: String,
    /// 0 if it cannot be bought.
    pub cost: f32,
    pub weapon: Weapon,
}

/// Every weapon is a few lines of text. A test reads it, so a mistake in it never reaches a player.
pub static KINDS: LazyLock<Result<Kinds, String>> = LazyLock::new(|| {
    let knows = [Weapon::INFO, Price::INFO];
    Kinds::read(&knows, "games/lowlight/shared/kinds/arms.kinds", include_str!("../kinds/arms.kinds"))
});

/// Those with a number. The others are only there to build on.
pub static ARMS: LazyLock<Vec<Arm>> = LazyLock::new(|| {
    let Ok(kinds) = &*KINDS else { return Vec::new() };
    let arm = |name| {
        let weapon = kinds.get::<Weapon>(name).filter(|weapon| weapon.number > 0)?;
        let cost = kinds.get::<Price>(name).unwrap_or_default().points;
        Some(Arm { name: kinds.title(name).to_owned(), cost, weapon })
    };
    kinds.names().filter_map(arm).collect()
});

pub fn arm(number: u32) -> Option<&'static Arm> {
    ARMS.iter().find(|arm| arm.weapon.number == number)
}

pub struct Plan {
    pub name: &'static str,
    pub about: &'static str,
    pub side: u32,
    pub cost: f32,
    pub health: f32,
    pub armour: f32,
    /// Width, height and depth in metres.
    pub size: Vec3,
    /// Seconds for one builder, or to grow.
    pub takes: f32,
    /// Goes on a well, and nowhere else.
    pub on_well: bool,
    pub needs_power: bool,
    /// The number of its weapon, or 0.
    pub weapon: u32,
    /// Wells that the side has to hold before it can have one.
    pub wells: u32,
}

pub const CORE: u32 = 1;
pub const PUMP: u32 = 2;
pub const TURRET: u32 = 3;
pub const SUPPLY: u32 = 4;
pub const POWER: u32 = 5;
pub const HEART: u32 = 6;
pub const ROOT: u32 = 7;
pub const SPIKER: u32 = 8;
pub const WOMB: u32 = 9;

/// By number, from 1.
pub const BUILDINGS: [Plan; 9] = [
    Plan {
        name: "Command post",
        about: "The heart of the station. Lose the last one and you lose",
        side: WARDENS,
        cost: 0.0,
        health: 2900.0,
        armour: 1000.0,
        size: Vec3::new(3.2, 2.6, 3.2),
        takes: 60.0,
        on_well: false,
        needs_power: false,
        weapon: 0,
        wells: 0,
    },
    Plan {
        name: "Pump",
        about: "Brings up ore from a well",
        side: WARDENS,
        cost: 11.0,
        health: 950.0,
        armour: 200.0,
        size: Vec3::new(1.8, 2.8, 1.8),
        takes: 24.0,
        on_well: true,
        needs_power: false,
        weapon: 0,
        wells: 0,
    },
    Plan {
        name: "Turret",
        about: "Shoots what it sees. Needs power",
        side: WARDENS,
        cost: 18.0,
        health: 400.0,
        armour: 100.0,
        size: Vec3::new(0.9, 1.5, 0.9),
        takes: 20.0,
        on_well: false,
        needs_power: true,
        weapon: TURRET_GUN,
        wells: 2,
    },
    Plan {
        name: "Supply",
        about: "Rounds and mending for everyone near. Needs power",
        side: WARDENS,
        cost: 14.0,
        health: 500.0,
        armour: 100.0,
        size: Vec3::new(1.4, 1.7, 0.9),
        takes: 22.0,
        on_well: false,
        needs_power: true,
        weapon: 0,
        wells: 0,
    },
    Plan {
        name: "Power box",
        about: "Runs the lights, the doors and the machines of a room",
        side: WARDENS,
        cost: 0.0,
        health: 550.0,
        armour: 100.0,
        size: Vec3::new(1.2, 1.8, 0.5),
        takes: 14.0,
        on_well: false,
        needs_power: false,
        weapon: 0,
        wells: 0,
    },
    Plan {
        name: "Heart",
        about: "The brood lives through it. Lose the last one and you lose",
        side: BROOD,
        cost: 0.0,
        health: 3700.0,
        armour: 1000.0,
        size: Vec3::new(3.4, 3.4, 3.4),
        takes: 90.0,
        on_well: false,
        needs_power: false,
        weapon: 0,
        wells: 0,
    },
    Plan {
        name: "Root",
        about: "Drinks ore from a well",
        side: BROOD,
        cost: 18.0,
        health: 1000.0,
        armour: 100.0,
        size: Vec3::new(1.8, 2.2, 1.8),
        takes: 65.0,
        on_well: true,
        needs_power: false,
        weapon: 0,
        wells: 0,
    },
    Plan {
        name: "Spiker",
        about: "Throws spikes at what it sees",
        side: BROOD,
        cost: 15.0,
        health: 420.0,
        armour: 50.0,
        size: Vec3::new(1.0, 1.4, 1.0),
        takes: 38.0,
        on_well: false,
        needs_power: false,
        weapon: SPIKES,
        wells: 2,
    },
    Plan {
        name: "Womb",
        about: "Mends the brood near it, and they can return here",
        side: BROOD,
        cost: 15.0,
        health: 750.0,
        armour: 50.0,
        size: Vec3::new(1.7, 1.5, 1.7),
        takes: 45.0,
        on_well: false,
        needs_power: false,
        weapon: 0,
        wells: 0,
    },
];

pub fn plan(number: u32) -> Option<&'static Plan> {
    BUILDINGS.get((number as usize).checked_sub(1)?)
}

const NAMES: [&str; 40] = [
    "Ash", "Birch", "Cinder", "Dace", "Ember", "Finch", "Gale", "Hazel", "Iris", "Jay", "Kestrel", "Lark",
    "Moss", "Nettle", "Onyx", "Pike", "Quill", "Rook", "Sable", "Tarn", "Umber", "Vale", "Wren", "Yarrow",
    "Zephyr", "Alder", "Briar", "Coal", "Drift", "Elm", "Flint", "Gorse", "Heron", "Indigo", "Juniper",
    "Knot", "Linden", "Marl", "North", "Otter",
];

/// How many different names there are.
pub fn names() -> usize {
    NAMES.len()
}

pub fn name(number: u32) -> &'static str {
    NAMES[number as usize % NAMES.len()]
}
