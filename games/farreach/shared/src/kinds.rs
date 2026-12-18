//! Every kind of part. Sizes are in cells of half a metre.

use das_forces::joint;
use das_game::material;
use das_machines::{ArmKind, HOLLOW, PartKind, WheelKind, WingKind, side};
use das_math::Vec3;
use das_physics::form;

pub struct Kind {
    pub name: &'static str,
    /// What the builder reads about it.
    pub about: &'static str,
    pub size: [u16; 3],
    pub kilograms: f32,
    pub strength: f32,
    pub form: u32,
    pub joins: u16,
    pub color: Vec3,
    pub roughness: f32,
    pub metal: f32,
    pub material: u32,
    /// Takes the colour that the builder chose.
    pub painted: bool,
}

pub const BLOCK: u16 = 1;
pub const FLOOR: u16 = 2;
pub const WALL: u16 = 3;
pub const SLOPE: u16 = 4;
pub const FRAME: u16 = 5;
pub const ENGINE: u16 = 6;
pub const HELM: u16 = 7;
pub const LAMP: u16 = 8;
pub const WINDOW: u16 = 9;
pub const PISTON: u16 = 10;
pub const ROTOR: u16 = 11;
pub const WING: u16 = 12;
pub const WHEEL: u16 = 13;
pub const FRONT_WHEEL: u16 = 14;
pub const DOOR: u16 = 15;
pub const VENT: u16 = 16;

const PLAIN: Kind = Kind {
    name: "",
    about: "",
    size: [1; 3],
    kilograms: 60.0,
    strength: 120.0,
    form: form::BOX,
    joins: side::ALL,
    color: Vec3::new(0.62, 0.64, 0.66),
    roughness: 0.5,
    metal: 0.0,
    material: material::PANELS,
    painted: true,
};

/// By number, from 1.
pub const KINDS: [Kind; 16] = [
    Kind { name: "block", about: "Half a metre of hull. Fits anywhere", ..PLAIN },
    Kind {
        name: "floor",
        about: "Two by two metres to walk on",
        size: [4, 1, 4],
        kilograms: 420.0,
        strength: 300.0,
        color: Vec3::new(0.34, 0.36, 0.38),
        roughness: 0.6,
        material: material::GRATE,
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "wall",
        about: "Two by two metres of hull",
        size: [4, 4, 1],
        kilograms: 480.0,
        strength: 400.0,
        ..PLAIN
    },
    Kind {
        name: "slope",
        about: "For bows, roofs and ramps",
        size: [2, 2, 2],
        kilograms: 220.0,
        strength: 260.0,
        form: form::WEDGE,
        material: material::WORN,
        ..PLAIN
    },
    Kind {
        name: "frame",
        about: "Open and light. You can climb through it",
        size: [2, 2, 2],
        kilograms: 30.0,
        strength: 60.0,
        form: HOLLOW,
        color: Vec3::new(0.75, 0.52, 0.16),
        material: material::WORN,
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "engine",
        about: "Pushes away from its nozzle with 240 kN",
        size: [4, 4, 6],
        kilograms: 2400.0,
        strength: 500.0,
        color: Vec3::new(0.40, 0.42, 0.45),
        roughness: 0.4,
        metal: 0.6,
        material: material::BRUSHED,
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "helm",
        about: "Press F in front of it to fly the ship",
        size: [2, 2, 1],
        kilograms: 90.0,
        strength: 150.0,
        color: Vec3::new(0.22, 0.24, 0.27),
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "lamp",
        about: "Lights up a room",
        kilograms: 8.0,
        strength: 20.0,
        color: Vec3::new(0.95, 0.90, 0.80),
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "window",
        about: "One by one metre of view. Breaks easily",
        size: [2, 2, 1],
        kilograms: 70.0,
        strength: 45.0,
        color: Vec3::new(0.26, 0.28, 0.31),
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "piston",
        about: "Pushes what you build on its end up to 3 metres away. Look at it and press F",
        size: [1, 2, 1],
        kilograms: 180.0,
        strength: 260.0,
        joins: side::ALL - side::TOP,
        color: Vec3::new(0.80, 0.56, 0.14),
        roughness: 0.4,
        metal: 0.3,
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "rotor",
        about: "Turns what you build on its end. Look at it and press F",
        kilograms: 140.0,
        strength: 220.0,
        joins: side::ALL - side::TOP,
        color: Vec3::new(0.30, 0.33, 0.37),
        roughness: 0.35,
        metal: 0.6,
        material: material::BRUSHED,
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "wing",
        about: "Carries a fast ship where there is air. Its long sides go left and right",
        size: [4, 1, 2],
        kilograms: 150.0,
        strength: 220.0,
        roughness: 0.4,
        metal: 0.2,
        ..PLAIN
    },
    Kind {
        name: "wheel",
        about: "Rolls and drives. Put it on the side of something with a helm",
        size: [1, 3, 3],
        kilograms: 160.0,
        strength: 260.0,
        form: HOLLOW,
        joins: side::LEFT | side::RIGHT,
        color: Vec3::new(0.05, 0.05, 0.055),
        roughness: 0.75,
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "front-wheel",
        about: "A wheel that also steers. Behind the others it steers the other way round",
        size: [1, 3, 3],
        kilograms: 160.0,
        strength: 260.0,
        form: HOLLOW,
        joins: side::LEFT | side::RIGHT,
        color: Vec3::new(0.05, 0.05, 0.055),
        roughness: 0.75,
        painted: false,
        ..PLAIN
    },
    Kind {
        name: "door",
        about: "Slides aside when you press F, and keeps the air in when it is closed",
        size: [2, 4, 1],
        kilograms: 190.0,
        strength: 260.0,
        ..PLAIN
    },
    Kind {
        name: "vent",
        about: "Fills a closed room with air, 4 cubic metres a second",
        kilograms: 40.0,
        strength: 80.0,
        ..PLAIN
    },
];

pub fn kind(number: u16) -> Option<&'static Kind> {
    KINDS.get(usize::from(number).checked_sub(1)?)
}

impl Kind {
    /// What the engine has to know about it.
    pub fn part_kind(&self, number: u16) -> PartKind {
        let [wide, high, deep] = self.size;
        PartKind {
            number: number.into(),
            kilograms: self.kilograms,
            strength: self.strength,
            form: self.form,
            wide,
            high,
            deep,
            joins: self.joins,
        }
    }
}

/// What moves by itself.
pub fn arm_kind(number: u16) -> Option<ArmKind> {
    let arm = ArmKind { head: BLOCK.into(), breaks: 900_000.0, ..ArmKind::default() };
    match number {
        PISTON => Some(ArmKind { high: 3.0, speed: 0.8, power: 160_000.0, ..arm }),
        ROTOR => Some(ArmKind { moves: joint::HINGE, high: 0.0, speed: 0.9, power: 60_000.0, ..arm }),
        _ => None,
    }
}

/// What carries. Larger than it looks, so that a ship does not need wings as long as those of an airliner.
pub fn wing_kind(number: u16) -> Option<WingKind> {
    (number == WING).then_some(WingKind { area: 9.0, tipped: 0.04 })
}

/// What rolls. The ground out there is rough, so the springs are long.
pub fn wheel_kind(number: u16) -> Option<WheelKind> {
    let wheel = WheelKind {
        radius: 0.75,
        wide: 0.45,
        travel: 0.5,
        firm: 1.7,
        grip: 0.95,
        force: 5000.0,
        power: 26_000.0,
        brake: 11_000.0,
        ..WheelKind::default()
    };
    match number {
        WHEEL => Some(wheel),
        FRONT_WHEEL => Some(WheelKind { steers: 0.55, ..wheel }),
        _ => None,
    }
}

/// The colours that a builder can choose from.
pub const COLORS: [Vec3; 8] = [
    Vec3::new(1.0, 1.0, 1.0),
    Vec3::new(0.95, 0.42, 0.18),
    Vec3::new(0.96, 0.76, 0.22),
    Vec3::new(0.38, 0.62, 0.42),
    Vec3::new(0.30, 0.52, 0.78),
    Vec3::new(0.62, 0.25, 0.25),
    Vec3::new(0.34, 0.36, 0.40),
    Vec3::new(0.12, 0.13, 0.15),
];
