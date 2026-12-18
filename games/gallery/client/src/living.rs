//! Exhibits that move by themselves: hair on a head that turns, and an egg that gives way to whoever walks into it.

use das_client::{Loaded, Models, Session};
use das_entity::Entity;
use das_math::{Quat, Vec3, cos, sin};
use das_model::{Mesh, MeshPoint, material};
use das_motion::{Around, Cut, Flesh, Hair, Round, Soft};
use das_place::Spot;
use das_render::{Body, MeshId, Scene, bone};
use gallery_shared::{Exhibit, Gallery, Guest, exhibit};
use std::f32::consts::{PI, TAU};

const DOWN: Vec3 = Vec3::new(0.0, -9.81, 0.0);
/// The middle of the head, over the plinth, and half of its size.
const HEAD: Vec3 = Vec3::new(0.0, 0.50, 0.0);
const SIZE: Vec3 = Vec3::new(0.122, 0.168, 0.150);
/// Hair is made of straight parts, which would dip into a round head.
const LIFT: f32 = 0.005;
const HAIRS: usize = 9000;
/// How high the egg is, and how wide at its widest.
const TALL: f32 = 1.75;
const WIDE: f32 = 0.62;

pub struct Living {
    bust: Loaded,
    hair: Hair,
    hairs: MeshId,
    egg: Soft,
    shell: MeshId,
}

/// Where hair grows on a head, and which way it leaves the skin. The face, at -Z, stays free.
fn skin() -> Vec<(Vec3, Vec3)> {
    let on_a_ball = (0..HAIRS * 2).map(|i| {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / (HAIRS * 2) as f32;
        let (wide, turn) = ((1.0 - y * y).max(0.0).sqrt(), i as f32 * 2.399_963);
        Vec3::new(cos(turn) * wide, y, sin(turn) * wide)
    });
    let grows = |way: &Vec3| way.y > -0.25 + 0.70 * (0.25 - way.z).clamp(0.0, 1.0);
    on_a_ball.filter(grows).map(|way| (HEAD + way.each_times(SIZE) + way * LIFT, way)).collect()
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
        let bust = models.add(include_str!("../models/bust.model"))?;
        let cut = Cut {
            long: 0.42,
            stiff: 0.10,
            curl: 0.006,
            winds: 2.5,
            combed: Vec3::new(0.0, -0.9, 0.55),
            thick: 0.0009,
        };
        let (hair, mesh) = Hair::grow(&cut, &skin(), Vec3::new(0.30, 0.15, 0.075), 7)?;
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
        Ok(Self { bust, hair, hairs, egg: egg_moves, shell: models.add_mesh(&shape) })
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
        let body = Body { id: who.to_bits(), at, glow: 0.6, ..Body::default() };
        if shown.kind as usize == exhibit::HAIR {
            // It looks to one side and to the other, quickly enough for its hair to fly.
            let t = (now % 3600.0) as f32;
            let looks = sin(t * 0.9);
            let turn =
                spot.turn * Quat::around(Vec3::Y, PI * -0.5 + 1.1 * looks * (1.5 - 0.5 * looks * looks));
            let ball = |y: f32, z: f32, radius: f32| Round {
                a: Vec3::new(0.0, y, z),
                b: Vec3::new(0.0, y, z),
                radius,
            };
            let solids = [
                ball(HEAD.y + 0.052, -0.022, 0.138),
                ball(HEAD.y + 0.048, 0.024, 0.140),
                ball(HEAD.y - 0.06, -0.03, 0.098),
                Round { a: Vec3::new(0.0, 0.20, 0.03), b: Vec3::new(0.0, 0.42, 0.02), radius: 0.078 },
                Round { a: Vec3::new(-0.21, 0.135, 0.03), b: Vec3::new(0.21, 0.135, 0.03), radius: 0.10 },
            ];
            let wind = Vec3::new(0.5 + 0.7 * sin(t * 0.7), 0.0, 0.4 * sin(t * 1.3));
            let around = Around { seconds, gravity: DOWN, wind, solids: &solids, floor: None };
            self.hair.step(spot.at, turn, &around);
            self.bust.show(scene, Body { turn, ..body.clone() }, []);
            let first = scene.bones.len() as u32;
            scene.bones.extend(self.hair.bones().map(|(turn, shift)| bone(turn, shift)));
            let bones = first..scene.bones.len() as u32;
            scene.bodies.push(Body { id: body.id ^ 1 << 62, mesh: self.hairs, turn, bones, ..body });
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
        scene.bodies.push(Body { mesh: self.shell, bones, ..body });
    }
}
