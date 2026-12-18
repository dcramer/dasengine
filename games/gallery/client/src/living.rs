//! Exhibits that move by themselves: a woman who looks at whoever comes near, and an egg that gives way to whoever walks into it.

use das_client::{Loaded, Models, Session};
use das_entity::Entity;
use das_math::{Quat, Vec3, atan2, cos, exp, sin};
use das_model::{Mesh, MeshPoint, material};
use das_motion::{Around, Cut, Face, FaceRig, Flesh, Hair, Mood, Round, Soft};
use das_place::Spot;
use das_render::{Body, MeshId, Scene, bone};
use gallery_shared::{Exhibit, Gallery, Guest, exhibit};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const DOWN: Vec3 = Vec3::new(0.0, -9.81, 0.0);
/// Where the bust is cut off below, as the model has it.
const CUT_OFF: f32 = 1.315;
/// What her neck and her head turn around, and where her eyes are.
const NECK: Vec3 = Vec3::new(0.0, 1.55, 0.01);
const HEAD: Vec3 = Vec3::new(0.0, 1.62, 0.0);
const EYES: Vec3 = Vec3::new(0.0, 1.756, -0.08);
/// The eyes of a visitor, over their feet, and how near she notices them.
const TALL_AS: Vec3 = Vec3::new(0.0, 1.70, 0.0);
const NOTICES: f32 = 6.0;
/// How far her head turns to either side, and up and down, in radians.
const TURNS: [f32; 2] = [0.95, 0.30];
/// How high the egg is, and how wide at its widest.
const TALL: f32 = 1.75;
const WIDE: f32 = 0.62;

pub struct Living {
    woman: Loaded,
    rig: FaceRig,
    face: Face,
    /// How far her head is turned, to the left and up.
    looks: [f32; 2],
    hair: Hair,
    hairs: MeshId,
    egg: Soft,
    shell: MeshId,
}

/// What a bone does that turns around `at`, on another that moves by `under`.
fn turned(under: (Quat, Vec3), at: Vec3, by: Quat) -> (Quat, Vec3) {
    let turn = under.0 * by;
    (turn, under.0.turn(at) + under.1 - turn.turn(at))
}

fn egg() -> Mesh {
    const AROUND: u32 = 48;
    const UP: u32 = 32;
    let mut mesh = Mesh::default();
    let at = |row: f32, column: f32| {
        let (part, turn) = (row / UP as f32 * PI, column / AROUND as f32 * TAU);
        // Wider below than above, with soft furrows from top to bottom.
        let wide = WIDE * sin(part) * (1.0 - 0.16 * cos(part)) * (1.0 + 0.035 * cos(turn * 7.0) * sin(part));
        Vec3::new(cos(turn) * wide, TALL * 0.5 * (1.0 + cos(part)), sin(turn) * wide)
    };
    for row in 0..=UP {
        for column in 0..=AROUND {
            let (y, x) = (row as f32, column as f32);
            let here = at(y, x);
            let near = y.clamp(0.02, UP as f32 - 0.02);
            let out =
                (at(near, x + 0.01) - at(near, x - 0.01)).cross(at(near + 0.01, x) - at(near - 0.01, x));
            let facing = out.direction_or(Vec3::Y);
            let away = here - Vec3::Y * (TALL * 0.5);
            let facing = if facing.dot(away) < 0.0 { -facing } else { facing };
            let furrow = 0.5 - 0.5 * cos(x / AROUND as f32 * TAU * 7.0);
            let color = Vec3::new(0.62, 0.30, 0.22).blend(Vec3::new(0.36, 0.12, 0.12), furrow * 0.7);
            let glow = 0.10 * (1.0 - furrow);
            let look = MeshPoint { roughness: 0.32, material: material::FLESH, glow, ..MeshPoint::default() };
            mesh.points.push(MeshPoint { at: here, facing, color, ..look });
            if row < UP && column < AROUND {
                let a = row * (AROUND + 1) + column;
                let (b, c, d) = (a + 1, a + AROUND + 1, a + AROUND + 2);
                mesh.order.extend([a, b, c, b, d, c]);
            }
        }
    }
    mesh
}

impl Living {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let mut woman = models.add(include_str!("../models/woman.model"))?;
        woman.wear(&models.pack("guests"), "woman");
        let rig = FaceRig::new(&woman.model)?;
        let cut = Cut {
            long: 0.40,
            stiff: 0.05,
            curl: 0.005,
            winds: 2.0,
            combed: Vec3::new(0.0, -0.80, 0.22),
            parted: 1.0,
            thick: 0.0008,
        };
        let skin = Hair::roots(include_str!("../models/woman.hair"))?;
        let (hair, mesh) = Hair::grow(&cut, &skin, Vec3::new(0.27, 0.125, 0.062), 7)?;
        let hairs = models.add_mesh(&mesh);
        let half = WIDE * 1.12;
        let flesh = Flesh {
            low: Vec3::new(-half, 0.0, -half),
            high: Vec3::new(half, TALL, half),
            points: [5, 6, 5],
            swings: 2.2,
            calms: 0.08,
        };
        let mut egg_moves = Soft::new(&flesh)?;
        egg_moves.hold(|at| at.y < 0.01);
        let mut shape = egg();
        egg_moves.bind(&mut shape);
        let shell = models.add_mesh(&shape);
        Ok(Self { woman, rig, face: Face::new(4), looks: [0.0; 2], hair, hairs, egg: egg_moves, shell })
    }

    /// `at` is where the exhibit is in the picture.
    pub fn show(
        &mut self,
        session: &Session<Gallery>,
        (who, shown): (Entity, &Exhibit),
        at: Vec3,
        now: f64,
        seconds: f32,
        scene: &mut Scene,
    ) {
        let Some(spot) = session.world.get::<Spot>(who).copied() else { return };
        let body = Body { id: who.to_bits(), at, ..Body::default() };
        if shown.kind as usize == exhibit::WOMAN {
            self.show_woman(session, &spot, (body, now), seconds, scene);
            return;
        }
        let near = session.seen::<Guest>(&spot, now).map(|(_, _, at, _)| at).filter(|at| at.length() < 3.0);
        let people: Vec<Round> =
            near.map(|at| Round { a: at + Vec3::Y * 0.35, b: at + Vec3::Y * 1.6, radius: 0.36 }).collect();
        self.egg.step(
            spot.at,
            Quat::NONE,
            &Around { seconds, gravity: DOWN, solids: &people, ..Around::default() },
        );
        let first = scene.bones.len() as u32;
        scene.bones.extend(self.egg.bones().map(|(turn, shift)| bone(turn, shift)));
        let bones = first..scene.bones.len() as u32;
        scene.bodies.push(Body { mesh: self.shell, bones, glow: 0.6, ..body });
    }

    /// She turns her head to whoever is near, and looks around when nobody is.
    fn show_woman(
        &mut self,
        session: &Session<Gallery>,
        spot: &Spot,
        (body, now): (Body, f64),
        seconds: f32,
        scene: &mut Scene,
    ) {
        // Down the middle of the hall.
        let stands = Quat::around(Vec3::Y, -FRAC_PI_2);
        let from_her = |at: Vec3| stands.inverse().turn(at + TALL_AS) + Vec3::Y * CUT_OFF;
        let near =
            session.seen::<Guest>(spot, now).map(|(_, _, at, _)| at).filter(|at| at.length() < NOTICES);
        let nearest = near.min_by(|a, b| a.length().total_cmp(&b.length())).map(from_her);
        let t = (now % 3600.0) as f32;
        let wanders = [0.5 * sin(t * 0.31) + 0.25 * sin(t * 0.83), 0.08 * sin(t * 0.47)];
        // Whoever is behind her is not seen.
        let seen = nearest.filter(|at| at.z < 0.4);
        let goal = seen.map_or(wanders, |at| {
            let way = (at - EYES).direction_or(-Vec3::Z);
            [atan2(-way.x, -way.z), FRAC_PI_2 - atan2((way.x * way.x + way.z * way.z).sqrt(), way.y)]
        });
        for ((is, goal), most) in self.looks.iter_mut().zip(goal).zip(TURNS) {
            *is += (goal.clamp(-most, most) - *is) * (1.0 - exp(-3.5 * seconds));
        }
        let by = |part: f32| {
            Quat::around(Vec3::Y, self.looks[0] * part) * Quat::around(Vec3::X, self.looks[1] * part)
        };
        let neck = turned((Quat::NONE, Vec3::ZERO), NECK, by(0.35));
        let head = turned(neck, HEAD, by(0.65));
        let mut bones = vec![(Quat::NONE, Vec3::ZERO); self.woman.model.bones.len()];
        for (name, moved) in [("neck", neck), ("head", head)] {
            if let Some(bone) = self.woman.model.bone(name).and_then(|bone| bones.get_mut(bone)) {
                *bone = moved;
            }
        }
        let mood = Mood { joy: if seen.is_some() { 0.55 } else { 0.1 }, ..Mood::default() };
        self.face.step(&self.rig, seen, &mood, seconds, &mut bones);

        let at = body.at - Vec3::Y * CUT_OFF;
        let (lean, shift) = head;
        // The skull goes with the hair, and the shoulders stay where they are.
        let still = |a: Vec3, b: Vec3, radius: f32| Round {
            a: lean.inverse().turn(a - shift),
            b: lean.inverse().turn(b - shift),
            radius,
        };
        let solids = [
            Round { a: Vec3::new(0.0, 1.800, -0.022), b: Vec3::new(0.0, 1.800, 0.028), radius: 0.0775 },
            Round { a: Vec3::new(0.0, 1.735, -0.035), b: Vec3::new(0.0, 1.700, -0.035), radius: 0.060 },
            still(Vec3::new(0.0, 1.70, 0.022), Vec3::new(0.0, 1.55, 0.022), 0.062),
            still(Vec3::new(-0.145, 1.425, 0.03), Vec3::new(0.0, 1.490, 0.03), 0.060),
            still(Vec3::new(0.145, 1.425, 0.03), Vec3::new(0.0, 1.490, 0.03), 0.060),
            still(Vec3::new(-0.05, 1.38, 0.02), Vec3::new(0.05, 1.38, 0.02), 0.110),
        ];
        let around = Around { seconds, gravity: DOWN, solids: &solids, ..Around::default() };
        self.hair.step(spot.at + stands.turn(shift).wide(), stands * lean, &around);
        let first = scene.bones.len() as u32;
        scene.bones.extend(self.hair.bones().map(|(turn, shift)| bone(turn, shift)));
        let hairs = first..scene.bones.len() as u32;
        scene.bodies.push(Body {
            id: body.id ^ 1 << 62,
            mesh: self.hairs,
            at: at + stands.turn(shift),
            turn: stands * lean,
            bones: hairs,
            ..body.clone()
        });
        self.woman.show(scene, Body { at, turn: stands, ..body }, bones);
    }
}
