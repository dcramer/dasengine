//! The garden is static in yard space. Only the streamed mesh levels change.
use das_client::Models;
use das_math::{Quat, Random, Vec3, sin, sin_cos};
use das_render::{Copied, Copies, Pack, Scene, named};
use std::{f32::consts::TAU, sync::Arc};
use telescope_shared::BEARING;

const NAMES: [&str; 8] =
    ["oak_tall", "maple_wide", "pine_spruce", "pine_slim", "bush_a", "bush_b", "grass_short", "grass_lush"];

#[derive(Default)]
pub struct Foliage {
    pack: Pack,
    version: usize,
    garden: Option<Copies>,
}

impl Foliage {
    pub fn load(&mut self, models: &mut Models) {
        self.pack = models.pack("foliage");
        self.pack.ask_all();
        self.version = 0;
        self.garden = None;
    }

    pub fn draw(&mut self, scene: &mut Scene) {
        if self.pack.version() != self.version {
            self.version = self.pack.version();
            let garden = self.garden.get_or_insert_with(plant);
            let mut kinds = Vec::with_capacity(NAMES.len());
            for name in NAMES {
                let mut kind = self.pack.kind(name).unwrap_or_default();
                kind.sways = 0.15;
                if name.starts_with("grass_") {
                    // Copies dithers out the final level. Stagger the transition
                    // with the tuft's scale and keep grass out of lamp maps.
                    kind.casts = false;
                    kind.rough.clear();
                    if let Some(last) = kind.levels.iter().position(|&(_, until)| until >= 13.) {
                        kind.levels.truncate(last + 1);
                        kind.levels[last].1 = 13.;
                    }
                } else {
                    for part in &mut kind.rough {
                        part.leaves = true;
                        part.stops = 0.45;
                    }
                }
                kinds.push(kind);
            }
            garden.kinds = Arc::new(kinds);
        }
        if let Some(garden) = &self.garden {
            if scene.wind == Vec3::ZERO {
                scene.wind = Vec3::new(0.85, 0., 0.38);
            }
            scene.copies.push(Copies { at: -scene.eye.at.narrow(), ..garden.clone() });
        }
    }
}

#[derive(Clone, Copy)]
struct Footprint {
    x: f32,
    z: f32,
    half_x: f32,
    half_z: f32,
}

impl Footprint {
    fn clearance(self, at: Vec3) -> f32 {
        ((at.x - self.x).abs() - self.half_x).max((at.z - self.z).abs() - self.half_z)
    }
}

fn footprints() -> Vec<Footprint> {
    let mut paving = vec![
        Footprint { x: 0., z: 0., half_x: 2.35, half_z: 2.35 },
        Footprint { x: 8.6, z: -0.7, half_x: 2.8, half_z: 2.7 },
        Footprint { x: -0.8, z: -12.2, half_x: 7.4, half_z: 6. },
        // Raised cedar deck front steps, fire pit, raised garden bed, pots & gnome.
        Footprint { x: -1.0, z: -6.225, half_x: 1.65, half_z: 0.22 },
        Footprint { x: -5.24, z: -0.91, half_x: 0.72, half_z: 0.72 },
        Footprint { x: -10.54, z: -6.18, half_x: 0.68, half_z: 1.68 },
        Footprint { x: -3.46, z: -6.04, half_x: 0.30, half_z: 0.26 },
        Footprint { x: -2.94, z: -5.87, half_x: 0.16, half_z: 0.14 },
        Footprint { x: 0.99, z: -5.99, half_x: 0.38, half_z: 0.31 },
        Footprint { x: 3.74, z: -6.04, half_x: 0.26, half_z: 0.26 },
    ];
    // Include the small rotations in yard_models.py in each stone's envelope.
    for i in 0..4 {
        paving.push(Footprint {
            x: 3.37 + 0.74 * i as f32,
            z: if i % 2 == 0 { -0.67 } else { -0.73 },
            half_x: 0.338,
            half_z: 0.499,
        });
    }
    for i in 0..5 {
        paving.push(Footprint {
            x: -0.16 * i as f32,
            z: -2.74 - 0.735 * i as f32,
            half_x: 0.47,
            half_z: 0.335,
        });
    }
    paving
}

fn direction(angle: f32) -> Vec3 {
    let (x, z) = sin_cos(angle);
    Vec3::new(x, 0., -z)
}

fn trees(random: &mut Random, paving: &[Footprint], list: &mut Vec<Copied>) {
    // Include the radio beacon (just east of the lunar window) and room
    // for the outermost branch, even with the whole tree leaning.
    let east = direction(202_f32.to_radians());
    let west = direction(226_f32.to_radians());
    for (near, far, count, light) in [(14., 26., 23, 1.), (28., 42., 29, 0.73)] {
        let goal = list.len() + count;
        for _ in 0..500 {
            if list.len() == goal {
                break;
            }
            let kind = random.below(4) as u8;
            let at = direction(random.between(0., TAU)) * random.between(near, far);
            let scale = random.between(0.76, 1.26);
            let radius = ([4.8, 5.3, 2.85, 2.27][kind as usize] + 0.68) * scale;
            let offset = at - BEARING;
            if (east.cross(offset).y <= radius && west.cross(offset).y >= -radius)
                || (at.x.abs() < 13.6 && (-11.8..15.2).contains(&at.z))
                || paving.iter().any(|area| area.clearance(at) < radius)
                || list.iter().any(|other| other.at.distance(at) < 3.5)
            {
                continue;
            }
            let yaw = Quat::around(Vec3::Y, random.between(0., TAU));
            let lean = Quat::around(Vec3::X, random.between(-0.055, 0.055));
            let tint = Vec3::new(random.between(0.8, 1.), random.between(0.84, 1.), random.between(0.82, 1.))
                * light;
            list.push(Copied::new(kind, at, yaw * lean, scale, tint));
        }
    }
}

fn shrubs(random: &mut Random, paving: &[Footprint], list: &mut Vec<Copied>) {
    for (x, z) in [
        (-10.8, -9.3),
        (-11.5, -3.1),
        (-11.4, 3.8),
        (-11.2, 9.8),
        (-9.7, 11.6),
        (-6.3, -5.3),
        (-3.9, -5.4),
        (2.9, -5.2),
        (5.2, -5.1),
        (9.3, -9.7),
        (11.2, 4.1),
        (11.5, 8.7),
        (10.2, 11.5),
        (4.7, 11.6),
        (-2.3, 11.3),
    ] {
        for _ in 0..8 {
            let at = Vec3::new(x + random.between(-1.65, 1.65), 0., z + random.between(-1.2, 1.2));
            let scale = random.between(0.53, 1.13);
            let radius = scale * 1.06;
            if at.x.abs() + radius > 12.5
                || at.z + radius > 12.6
                || at.z - radius < -10.9
                || paving.iter().any(|area| area.clearance(at) < radius)
                || list.iter().any(|other| other.at.distance(at) < 0.56 * (other.size + scale))
            {
                continue;
            }
            let yaw = Quat::around(Vec3::Y, random.between(0., TAU));
            let tint = Vec3::new(random.between(0.78, 1.), random.between(0.83, 1.), random.between(0.7, 1.));
            list.push(Copied::new(4 + random.below(2) as u8, at, yaw, scale, tint));
        }
    }
}

fn lawn(random: &mut Random, paving: &[Footprint], list: &mut Vec<Copied>) {
    let mut tuft = |random: &mut Random, x: f32, z: f32, border: bool| {
        let at = Vec3::new(x, 0., z);
        let scale = random.between(0.67, 1.19);
        if x.abs() > 12.3
            || !(-10.75..=12.3).contains(&z)
            || paving.iter().any(|area| area.clearance(at) < scale * 0.13)
        {
            return;
        }
        let yaw = Quat::around(Vec3::Y, random.between(0., TAU));
        let kind = if random.chance(if border { 0.59 } else { 0.23 }) { 7 } else { 6 };
        let tint = Vec3::new(random.between(0.71, 0.98), random.between(0.81, 1.), random.between(0.74, 1.));
        list.push(Copied::new(kind, at, yaw, scale, tint));
    };
    // Jittered cells under two broad waves of differing periods. Thicken
    // the grass at the player's feet and along the fence.
    for i in 0..88 {
        for j in 0..83 {
            let x = -12.3 + 0.28 * (i as f32 + random.unit());
            let z = -10.75 + 0.28 * (j as f32 + random.unit());
            let patch = sin(x * 1.1 + sin(z * 1.53)) * sin(0.86 * z - x * 0.4);
            let near = x * x + z * z < 38.;
            let fence = x.abs() > 11.5 || !(-10.0..=11.6).contains(&z);
            if near || fence || random.chance(0.47 + 0.4 * patch) {
                tuft(random, x, z, near || fence);
            }
        }
    }
    // Follow both axes of the curb, shed, deck and individual stones.
    for area in paving {
        for along_x in [true, false] {
            let (width, depth) =
                if along_x { (area.half_x, area.half_z) } else { (area.half_z, area.half_x) };
            for side in [-1., 1.] {
                for _ in 0..(width * 22.) as usize {
                    let along = random.between(-width, width);
                    let across = side * (depth + random.between(0.11, 0.35));
                    let (dx, dz) = if along_x { (along, across) } else { (across, along) };
                    tuft(random, area.x + dx, area.z + dz, true);
                }
            }
        }
    }
}

fn plant() -> Copies {
    let paving = footprints();
    let mut list = Vec::with_capacity(4500);
    trees(&mut Random::new(372), &paving, &mut list);
    shrubs(&mut Random::new(741), &paving, &mut list);
    lawn(&mut Random::new(184), &paving, &mut list);
    Copies {
        id: named("telescope foliage", 0),
        at: Vec3::ZERO,
        turn: Quat::NONE,
        reach: 42.,
        kinds: Arc::default(),
        list: Arc::new(list),
    }
}
