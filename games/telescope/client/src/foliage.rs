//! The garden is static in yard space. Only the streamed mesh levels change.
use das_client::Models;
use das_math::{Quat, Random, Vec3, sin, sin_cos};
use das_render::{Copied, Copies, Item, Pack, Puff, PuffKind, Scene, named};
use std::{f32::consts::TAU, sync::Arc};
use telescope_shared::{BEARING, yard::PORCH};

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
            insects(scene);
            scene.copies.push(Copies { at: -scene.eye.at.narrow(), ..garden.clone() });
        }
    }
}

// Small, local flights over the shrub line. The two porch moths orbit
// the actual sconces only while their shared light is on.
fn insects(scene: &mut Scene) {
    let eye = scene.eye.at.narrow();
    let porch = scene.lights.iter().any(|l| l.strength > 0. && (l.at + eye).distance(PORCH) < 0.01);
    let time = scene.seconds as f32;
    for (i, (x, y, z)) in [
        (-2.31, 2.18, -9.41),
        (0.36, 2.2, -9.39),
        (-4.1, 0.86, -4.8),
        (-3.5, 1.03, -4.6),
        (3.1, 0.71, -4.7),
        (4.7, 0.98, -4.6),
        (7.9, 0.78, 4.2),
        (-6.4, 0.66, 5.1),
        (-5.7, 1.12, 4.7),
        (2.25, 1.02, 6.8),
        (2.7, 0.82, 6.3),
    ]
    .into_iter()
    .enumerate()
    {
        let moth = i < 2;
        let origin = Vec3::new(x, y, z) - eye;
        if (moth && !porch) || origin.length() > 10. || origin.dot(scene.eye.turn.forward()) < -0.6 {
            continue;
        }
        let phase = i as f32 * 7.31;
        let t = time * (if moth { 5.4 } else { 0.93 }) + phase;
        let (s, c) = sin_cos(t);
        let at = origin + Vec3::new(0.32 * s, 0.14 * sin(t * 1.67), 0.18 * c);
        let pulse = if moth {
            0.12
        } else {
            let p = 0.5 + 0.5 * sin(t * 2.31 + phase);
            let p2 = p * p;
            p2 * p2
        };
        let flight = Quat::facing(Vec3::new(c, 0.18 * sin(t * 3.), -s), Vec3::Y);
        let near = at.length() < 4.;
        let tail = at - flight.forward() * 0.008;
        let gold = Vec3::new(0.84, 1., 0.23);
        if !moth || !near {
            for (size, alpha) in [(0.009, 0.9), (0.055, 0.16)] {
                scene.puffs.push(Puff {
                    kind: PuffKind::Point,
                    at: if moth { at } else { tail },
                    size,
                    color: if moth { Vec3::new(1., 0.78, 0.49) } else { gold },
                    alpha: alpha * pulse,
                    glow: 1.3,
                    soft: 0.002,
                    ..Puff::default()
                });
            }
        }
        if !near {
            continue;
        }
        scene.items.push(Item {
            id: named("insect_body", i as u64),
            at,
            turn: flight,
            size: Vec3::new(0.006, 0.006, if moth { 0.022 } else { 0.015 }),
            rounding: 0.0028,
            color: Vec3::new(0.59, 0.31, 0.08),
            glow: 0.09,
            ..Item::default()
        });
        if !moth {
            scene.items.push(Item {
                id: named("insect_lantern", i as u64),
                at: tail,
                turn: flight,
                size: Vec3::new(0.006, 0.006, 0.008),
                rounding: 0.0029,
                color: gold,
                glow: 0.1 + 2.6 * pulse,
                ..Item::default()
            });
        }
        let span = if moth { 0.025 } else { 0.013 };
        for (j, side) in [-1., 1.].into_iter().enumerate() {
            let bank = side * (0.31 + 0.86 * sin(phase + time * 48.));
            let turn = flight * Quat::around(Vec3::Z, bank) * Quat::around(Vec3::Y, side * 0.26);
            let wing = (2 * i + j) as u64;
            if moth {
                let hind = turn * Quat::around(Vec3::Y, -side * 0.88);
                scene.items.push(Item {
                    id: named("moth_hindwing", wing),
                    at: at - flight.forward() * 0.004 + hind.right() * (side * 0.009),
                    size: Vec3::new(0.017, 0.0022, 0.013),
                    rounding: 0.001,
                    turn: hind,
                    color: Vec3::new(0.73, 0.53, 0.34),
                    glow: 0.19,
                    ..Item::default()
                });
            }
            scene.items.push(Item {
                id: named("insect_wing", wing),
                at: at + turn.right() * (side * span * 0.49),
                size: Vec3::new(span, 0.002, span * if moth { 0.66 } else { 0.42 }),
                rounding: 0.00095,
                turn,
                color: if moth { Vec3::new(1., 0.89, 0.68) } else { Vec3::new(0.73, 0.56, 0.28) },
                glow: if moth { 0.32 } else { 0.10 + 0.15 * pulse },
                ..Item::default()
            });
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
        Footprint { x: 8.6, z: -0.7, half_x: 2.95, half_z: 2.88 },
        Footprint { x: -0.8, z: -12.3, half_x: 7.55, half_z: 6.1 },
        // horizon() rotates the west and east houses a quarter turn.
        // Each sloping roof reaches 1.88 + 2.085 cos(.37) + .09 sin(.37).
        Footprint { x: -17., z: 6., half_x: 3.86, half_z: 4.5 },
        Footprint { x: 22., z: -1., half_x: 3.86, half_z: 4.5 },
        Footprint { x: 7., z: 19., half_x: 4.5, half_z: 3.86 },
        // Raised cedar deck front steps, fire pit, raised garden bed, pots & gnome.
        Footprint { x: -1.0, z: -6.225, half_x: 1.65, half_z: 0.22 },
        Footprint { x: -5.24, z: -0.91, half_x: 0.72, half_z: 0.72 },
        Footprint { x: -10.54, z: -6.18, half_x: 0.68, half_z: 1.68 },
        Footprint { x: -3.48, z: -6.02, half_x: 0.30, half_z: 0.26 },
        Footprint { x: -2.94, z: -5.87, half_x: 0.16, half_z: 0.14 },
        Footprint { x: 0.98, z: -5.96, half_x: 0.38, half_z: 0.31 },
        Footprint { x: 3.71, z: -6.04, half_x: 0.26, half_z: 0.26 },
    ];
    // Include the small rotations in yard_models.py in each stone's envelope.
    for (i, z) in [-0.734, -0.716, -0.735, -0.682].into_iter().enumerate() {
        paving.push(Footprint { x: 3.37 + 0.74 * i as f32, z, half_x: 0.36, half_z: 0.5 });
    }
    for i in 0..5 {
        paving.push(Footprint {
            x: -0.16 * i as f32,
            z: -2.74 - 0.735 * i as f32,
            half_x: 0.49,
            half_z: 0.336,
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
            let scale = if kind >= 2 { random.between(0.62, 1.31) } else { random.between(0.76, 1.26) };
            // Full card corners plus lean (10.62 * .075) and maximum wind (.16).
            let radius = ([5.16, 5.58, 3.0, 2.35][kind as usize] + 0.97) * scale;
            let offset = at - BEARING;
            if (east.cross(offset).y <= radius && west.cross(offset).y >= -radius)
                || (at.x.abs() < 13.6 && (-11.8..15.2).contains(&at.z))
                || paving.iter().any(|area| area.clearance(at) < radius)
                || list.iter().any(|other| other.at.distance(at) < 3.5)
            {
                continue;
            }
            let yaw = Quat::around(Vec3::Y, random.between(0., TAU));
            let lean = Quat::around(Vec3::X, random.between(-0.075, 0.075));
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
            let radius = scale * 1.09;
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

// Smoothly interpolate four seeded values so nearby patches share growth,
// colour and lean without repeating a wave across the yard.
fn growth(x: f32, z: f32) -> f32 {
    let smooth = |t: f32| t * t * (3. - 2. * t);
    let u = smooth(x - x.floor());
    let v = smooth(z - z.floor());
    let row = |z: i32| {
        let value = |x: i32| Random::for_each_of(591, x as u64, z as u64).unit();
        let x = x.floor() as i32;
        value(x) * (1. - u) + value(x + 1) * u
    };
    let z = z.floor() as i32;
    row(z) * (1. - v) + row(z + 1) * v
}

struct Turf {
    density: f32,
    dry: f32,
    lean: f32,
}

fn turf(x: f32, z: f32) -> Turf {
    // Rotate the smaller octaves across the broad swath. Bend its contours
    // with the same field that turns clusters of stems along the ground.
    let sweep = growth(x * 0.24 + 9., z * 0.24);
    let meadow = growth(x * 0.16 + sweep, z * 0.21);
    let clumps = growth(x * 0.36 - z * 0.27, z * 0.36 + x * 0.27 + 16.);
    let fine = growth(x * 1.25 + 8., z * 1.25);
    let density = (0.5 * meadow + 0.34 * clumps + 0.16 * fine - 0.25) * 2.;
    Turf {
        density: density.clamp(0., 1.),
        dry: 0.65 * (1. - meadow) + 0.35 * fine,
        lean: TAU * (0.74 * sweep + 0.26 * clumps),
    }
}

fn lawn(random: &mut Random, paving: &[Footprint], list: &mut Vec<Copied>) {
    let woody = list.len();
    let mut tuft = |random: &mut Random, x: f32, z: f32, patch: Turf, border: bool| {
        if x.abs() > 12.3 || !(-10.75..=13.8).contains(&z) {
            return;
        }
        let at = Vec3::new(x, 0., z);
        let fence = x.abs() > 11.7 || !(-10.1..=13.2).contains(&z);
        let shrub = list[..woody].iter().any(|p| p.kind() >= 4 && p.at.distance(at) < p.size + 0.22);
        let edge = border || fence || shrub;
        let lush = edge && random.chance(0.25 + 0.58 * patch.density);
        let scale = if lush {
            random.between(0.60, 1.06) + patch.density * 0.25
        } else {
            random.between(0.73, 1.13) + patch.density * 0.22
        };
        let radius = if lush { 0.14 } else { 0.278 };
        if paving.iter().any(|area| area.clearance(at) <= scale * radius) {
            return;
        }
        // Smaller patches fill the strip just inside the fence posts.
        // Both radii include the card corners and the default breeze.
        let room = (12.45 - x.abs()).min(13.95 - z).min(z + 10.85);
        let scale = scale.min(room / radius);
        if scale < 0.60 {
            return;
        }
        let yaw = Quat::around(Vec3::Y, -patch.lean + random.between(-1.32, 1.32));
        let olive = Vec3::new(0.70, 0.93, 0.98);
        let straw = Vec3::new(1., 0.88, 0.60);
        let tint = olive.blend(straw, (patch.dry + random.between(-0.12, 0.12)).clamp(0., 1.));
        // Mow after scattering so the same seed still gives the same
        // swaths elsewhere. Short grass spreads wider than tall blades.
        let curb = paving[0].clearance(at);
        let scale = scale.min(0.60 + (curb - 0.22).max(0.) * 0.82);
        let mown = lush && curb < 0.75;
        let mut at = at;
        if mown {
            // Move the wider footprint away from the square patio, fading
            // the offset to zero where the taller grass starts again.
            at += at.direction_or(Vec3::X) * (0.18 * (0.75 - curb));
            if paving.iter().any(|area| area.clearance(at) <= scale * 0.278) {
                return;
            }
        }
        let kind = if lush && !mown { 7 } else { 6 };
        list.push(Copied::new(kind, at, yaw, scale, tint));
    };
    // Free scatter leaves openings between swaths. In deeper growth,
    // carry the patch along the prevailing lean in short, uneven runs.
    for _ in 0..3100 {
        let x = random.between(-12.3, 12.3);
        let z = random.between(-10.75, 13.8);
        let patch = turf(x, z);
        let near = (1. - ((x - 1.4) * (x - 1.4) + (z + 0.7) * (z + 0.7)) / 55.).max(0.);
        let spread = patch.density * 0.89 + near * 0.35;
        for side in [-1., 1.] {
            if random.chance((spread * spread + 0.08).min(1.)) {
                let offset =
                    direction(patch.lean + random.between(-0.7, 0.7)) * (side * random.between(0.16, 0.41));
                let (u, v) = (x + offset.x, z + offset.z);
                tuft(random, u, v, turf(u, v), false);
            }
        }
        tuft(random, x, z, patch, false);
    }
    // Follow both axes of the curb, shed, deck and individual stones.
    for area in paving {
        for along_x in [true, false] {
            let (width, depth) =
                if along_x { (area.half_x, area.half_z) } else { (area.half_z, area.half_x) };
            // Neighbouring stones reject many more candidates than long curbs.
            let rate = if width < 0.55 { 39. } else { 10. };
            for side in [-1., 1.] {
                for _ in 0..(width * rate) as usize {
                    let along = random.between(-width, width);
                    let across = side * (depth + random.between(0.13, 0.44));
                    let (dx, dz) = if along_x { (along, across) } else { (across, along) };
                    let (x, z) = (area.x + dx, area.z + dz);
                    tuft(random, x, z, turf(x, z), true);
                }
            }
        }
    }
}

fn plant() -> Copies {
    let paving = footprints();
    let mut list = Vec::with_capacity(4600);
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

#[cfg(test)]
mod tests {
    use super::*;
    use das_render::{Eye, Light};

    #[test]
    fn porch_switch_and_flight_phase_control_nearby_insects() {
        let draw = |at: Vec3, seconds, lit| {
            let mut scene = Scene::empty(Eye { at: at.wide(), turn: Quat::NONE, field_of_view: 1. });
            scene.seconds = seconds;
            if lit {
                scene.lights.push(Light { at: PORCH - at, strength: 1., ..Light::default() });
            }
            insects(&mut scene);
            scene
        };
        let step = Vec3::new(-2.31, 1.54, -8.5);
        let wing = named("insect_wing", 0);
        assert!(draw(step, 0., false).items.iter().all(|item| item.id != wing));
        let flap = |t| draw(step, t, true).items.into_iter().find(|item| item.id == wing).unwrap().turn;
        assert_eq!(flap(0.25), flap(0.25));
        assert_ne!(flap(0.), flap(0.025));
        let shrub = Vec3::new(-4.1, 1.54, -4.);
        let glow = |t| {
            let scene = draw(shrub, t, false);
            let part = |tag| scene.items.iter().find(|item| item.id == named(tag, 2)).unwrap();
            let lantern = part("insect_lantern");
            assert!((lantern.at.distance(part("insect_body").at) - 0.008).abs() < 0.00001);
            lantern.glow
        };
        assert_ne!(glow(0.), glow(1.));
    }
}
