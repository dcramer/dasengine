//! Every body, weapon and building, as data.

use crate::{BROOD, WARDENS};
use das_combat::Weapon;
use das_math::Vec3;
use das_movement::Legs;

/// Half the width of the station, in metres.
pub const EDGE: f32 = 54.0;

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
    walk: 4.6,
    run: 6.6,
    creep: 2.2,
    grip: 45.0,
    air_grip: 9.0,
    jump: 4.6,
    step: 0.45,
    steepest: 46.0,
    clings: false,
    spare_a: false,
    spare_b: 0,
    thrust: 0.0,
    righting: 9.0,
    swim: 3.2,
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
        health: 85.0,
        armour: 10.0,
        weapons: [BITE, LEAP, 0, 0],
        legs: Legs {
            height: 0.7,
            radius: 0.35,
            eyes: 0.45,
            walk: 7.6,
            run: 7.6,
            grip: 60.0,
            air_grip: 14.0,
            jump: 5.5,
            clings: true,
            righting: 12.0,
            ..PERSON
        },
    },
    Body {
        name: "Spitter",
        about: "Spits from afar and mends the brood",
        side: BROOD,
        cost: 10.0,
        health: 180.0,
        armour: 70.0,
        weapons: [SPIT, MEND, 0, 0],
        legs: Legs {
            height: 1.0,
            radius: 0.45,
            eyes: 0.8,
            walk: 5.2,
            run: 5.2,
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
        legs: Legs { height: 2.3, radius: 0.75, eyes: 1.9, walk: 5.4, run: 6.6, jump: 4.0, ..PERSON },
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

pub struct Arm {
    pub name: &'static str,
    /// 0 if it cannot be bought.
    pub cost: f32,
    pub weapon: Weapon,
}

/// The start of every weapon below. What is not said there is like this.
const BASE: Weapon = Weapon {
    number: 0,
    damage: 10.0,
    every: 0.1,
    ready: 0.4,
    range: 60.0,
    full_until: 25.0,
    far_part: 0.4,
    width: 0.0,
    spread: 0.0,
    pellets: 1,
    rounds: 0,
    reload: 1.5,
    energy: 0.0,
    speed: 0.0,
    falls: 0.0,
    burst: 0.0,
    lunge: 0.0,
    automatic: true,
    spare_a: false,
    spare_b: 0,
};
const CLAW: Weapon = Weapon { full_until: 1000.0, ..BASE };

pub const ARMS: [Arm; 13] = [
    Arm {
        name: "Rifle",
        cost: 0.0,
        weapon: Weapon { number: RIFLE, spread: 1.4, rounds: 50, reload: 2.2, ..BASE },
    },
    Arm {
        name: "Pistol",
        cost: 0.0,
        weapon: Weapon {
            number: PISTOL,
            damage: 25.0,
            every: 0.17,
            spread: 0.4,
            rounds: 10,
            reload: 1.2,
            ready: 0.25,
            automatic: false,
            ..BASE
        },
    },
    Arm {
        name: "Torch",
        cost: 0.0,
        weapon: Weapon { number: TORCH, damage: -9.0, every: 0.15, range: 2.4, width: 0.3, ..CLAW },
    },
    Arm {
        name: "Shotgun",
        cost: 20.0,
        weapon: Weapon {
            number: SHOTGUN,
            damage: 15.0,
            pellets: 10,
            spread: 5.5,
            every: 0.88,
            rounds: 6,
            reload: 2.8,
            range: 30.0,
            full_until: 7.0,
            far_part: 0.1,
            ..BASE
        },
    },
    Arm {
        name: "Launcher",
        cost: 25.0,
        weapon: Weapon {
            number: LAUNCHER,
            damage: 130.0,
            burst: 5.0,
            speed: 24.0,
            falls: 1.0,
            every: 1.0,
            rounds: 4,
            reload: 3.2,
            range: 60.0,
            width: 0.08,
            ..CLAW
        },
    },
    Arm {
        name: "Bite",
        cost: 0.0,
        weapon: Weapon {
            number: BITE,
            damage: 72.0,
            every: 0.45,
            range: 1.5,
            width: 0.35,
            energy: 5.5,
            ready: 0.0,
            ..CLAW
        },
    },
    Arm {
        name: "Leap",
        cost: 0.0,
        weapon: Weapon {
            number: LEAP,
            damage: 0.0,
            every: 0.5,
            lunge: 13.0,
            energy: 38.0,
            ready: 0.0,
            automatic: false,
            ..CLAW
        },
    },
    Arm {
        name: "Spit",
        cost: 0.0,
        weapon: Weapon {
            number: SPIT,
            damage: 28.0,
            every: 0.5,
            speed: 32.0,
            falls: 0.3,
            width: 0.15,
            range: 50.0,
            energy: 7.0,
            ready: 0.1,
            ..CLAW
        },
    },
    Arm {
        name: "Mending mist",
        cost: 0.0,
        weapon: Weapon {
            number: MEND,
            damage: -16.0,
            every: 0.4,
            range: 4.0,
            width: 0.8,
            energy: 5.0,
            ready: 0.1,
            ..CLAW
        },
    },
    Arm {
        name: "Smash",
        cost: 0.0,
        weapon: Weapon {
            number: SMASH,
            damage: 105.0,
            every: 0.8,
            range: 2.4,
            width: 0.6,
            energy: 7.0,
            ready: 0.0,
            ..CLAW
        },
    },
    Arm {
        name: "Charge",
        cost: 0.0,
        weapon: Weapon {
            number: CHARGE,
            damage: 0.0,
            every: 1.0,
            lunge: 11.0,
            energy: 50.0,
            ready: 0.0,
            automatic: false,
            ..CLAW
        },
    },
    Arm {
        name: "Turret",
        cost: 0.0,
        weapon: Weapon {
            number: TURRET_GUN,
            damage: 9.0,
            every: 0.15,
            spread: 1.6,
            range: 22.0,
            ready: 0.0,
            ..BASE
        },
    },
    Arm {
        name: "Spikes",
        cost: 0.0,
        weapon: Weapon {
            number: SPIKES,
            damage: 22.0,
            every: 0.7,
            spread: 0.8,
            speed: 45.0,
            range: 20.0,
            width: 0.08,
            ready: 0.0,
            ..CLAW
        },
    },
];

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
        name: "Core",
        about: "The heart of the station. Lose the last one and you lose",
        side: WARDENS,
        cost: 0.0,
        health: 2600.0,
        armour: 1000.0,
        size: Vec3::new(3.2, 2.6, 3.2),
        takes: 60.0,
        on_well: false,
        needs_power: false,
        weapon: 0,
    },
    Plan {
        name: "Pump",
        about: "Brings up ore from a well",
        side: WARDENS,
        cost: 10.0,
        health: 700.0,
        armour: 200.0,
        size: Vec3::new(1.8, 2.8, 1.8),
        takes: 8.0,
        on_well: true,
        needs_power: false,
        weapon: 0,
    },
    Plan {
        name: "Turret",
        about: "Shoots what it sees. Needs power",
        side: WARDENS,
        cost: 14.0,
        health: 400.0,
        armour: 100.0,
        size: Vec3::new(0.9, 1.5, 0.9),
        takes: 6.0,
        on_well: false,
        needs_power: true,
        weapon: TURRET_GUN,
    },
    Plan {
        name: "Supply",
        about: "Rounds and mending for everyone near. Needs power",
        side: WARDENS,
        cost: 10.0,
        health: 500.0,
        armour: 100.0,
        size: Vec3::new(1.4, 1.7, 0.9),
        takes: 6.0,
        on_well: false,
        needs_power: true,
        weapon: 0,
    },
    Plan {
        name: "Power box",
        about: "Keeps a room lit and its buildings running",
        side: WARDENS,
        cost: 0.0,
        health: 550.0,
        armour: 100.0,
        size: Vec3::new(1.2, 1.8, 0.5),
        takes: 10.0,
        on_well: false,
        needs_power: false,
        weapon: 0,
    },
    Plan {
        name: "Heart",
        about: "The brood lives through it. Lose the last one and you lose",
        side: BROOD,
        cost: 0.0,
        health: 3600.0,
        armour: 1000.0,
        size: Vec3::new(3.4, 3.4, 3.4),
        takes: 90.0,
        on_well: false,
        needs_power: false,
        weapon: 0,
    },
    Plan {
        name: "Root",
        about: "Drinks ore from a well",
        side: BROOD,
        cost: 10.0,
        health: 650.0,
        armour: 100.0,
        size: Vec3::new(1.8, 2.2, 1.8),
        takes: 24.0,
        on_well: true,
        needs_power: false,
        weapon: 0,
    },
    Plan {
        name: "Spiker",
        about: "Throws spikes at what it sees",
        side: BROOD,
        cost: 12.0,
        health: 420.0,
        armour: 50.0,
        size: Vec3::new(1.0, 1.4, 1.0),
        takes: 18.0,
        on_well: false,
        needs_power: false,
        weapon: SPIKES,
    },
    Plan {
        name: "Womb",
        about: "Mends the brood near it, and they can return here",
        side: BROOD,
        cost: 12.0,
        health: 750.0,
        armour: 50.0,
        size: Vec3::new(1.7, 1.5, 1.7),
        takes: 20.0,
        on_well: false,
        needs_power: false,
        weapon: 0,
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

pub fn name(number: u32) -> &'static str {
    NAMES[number as usize % NAMES.len()]
}
