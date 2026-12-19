//! The banners of both sides. People brush past them, and bursts throw them about. Nobody but this player's browser knows
//! how they hang.

use das_client::Models;
use das_entity::World;
use das_game::material;
use das_math::{DVec3, Quat, Vec3, sin};
use das_model::MeshPoint;
use das_motion::{Around, Cloth, Held, Round, Sheet};
use das_place::Spot;
use das_render::{Body, MeshId, Scene, bone};
use lowlight_shared::{Player, WARDENS, map};
use std::f32::consts::FRAC_PI_2;

/// Metres at which it is still worth moving one. Further away it hangs as it was.
const FAR: f64 = 45.0;

struct Hanging {
    at: DVec3,
    turn: Quat,
    cloth: Cloth,
    mesh: MeshId,
}

#[derive(Default)]
pub struct Hangings {
    all: Vec<Hanging>,
}

/// The colour of a banner at a part of its width and length, or nothing where it is torn.
fn paint(side: u8, long: f32, u: f32, v: f32) -> Option<MeshPoint> {
    let wardens = u32::from(side) == WARDENS;
    // How long it is here. Both ends of the hem hang lower than its middle on one, and the other is in rags.
    let notch = if wardens {
        0.90 + 0.10 * (u - 0.5).abs() * 2.0
    } else {
        0.84 + 0.10 * sin(u * 23.0) + 0.06 * sin(u * 61.0 + 1.0)
    };
    // The colours stay where they were woven, however the hem was cut.
    let shorter = (1.0 - notch) * v * v;
    let v = v - shorter;
    let hole = !wardens && {
        let away = |x: f32, y: f32| ((u - x) * 1.0).hypot((v - y) * 2.0);
        // Its edge is torn as well.
        let torn = 0.02 * sin(u * 47.0 + v * 90.0);
        away(0.31, 0.46) + torn < 0.09 || away(0.72, 0.69) + torn < 0.12
    };
    if hole {
        return None;
    }
    let (ground, sign) = if wardens {
        (Vec3::new(0.16, 0.24, 0.33), Vec3::new(0.86, 0.60, 0.22))
    } else {
        (Vec3::new(0.34, 0.11, 0.09), Vec3::new(0.62, 0.50, 0.36))
    };
    // A ring around a lamp, over two stripes.
    let ring = (u - 0.5).hypot((v - 0.36) * 2.1);
    // 1 between two lines and 0 outside, with a soft edge that is as wide as a few threads.
    let between = |at: f32, low: f32, high: f32| ((at - low).min(high - at) / 0.012 + 0.5).clamp(0.0, 1.0);
    let marked = [
        between(ring, 0.19, 0.27),
        between(ring, -1.0, 0.085),
        between(v, 0.655, 0.695),
        between(v, 0.715, 0.735),
    ];
    let edge = 1.0 - between(u, 0.035, 0.965).min(between(v, 0.02, 2.0));
    let color = ground.blend(ground * 0.55, edge).blend(sign, marked.into_iter().fold(0.0, f32::max));
    // Dust gathers below.
    let color = color.blend(Vec3::new(0.30, 0.27, 0.23), 0.35 * v * v);
    let at = Vec3::Y * (shorter * long);
    Some(MeshPoint { at, color, roughness: 0.92, material: material::CLOTH, ..MeshPoint::default() })
}

impl Hangings {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        // Many are alike, and share their form.
        let mut known: Vec<([u32; 3], MeshId)> = Vec::new();
        let one = |hanging: map::Hanging| {
            let map::Hanging { at, quarters, wide, long, side } = hanging;
            let sheet = Sheet {
                wide,
                long,
                across: 13,
                down: 19,
                heavy: 0.35,
                stiff: 0.3,
                held: Held::Top,
                gathered: 0.12,
            };
            let cloth = Cloth::new(&sheet)?;
            let kind = [u32::from(side), wide.to_bits(), long.to_bits()];
            let mesh = match known.iter().find(|(own, _)| *own == kind) {
                Some((_, mesh)) => *mesh,
                None => {
                    let mesh = models.add_mesh(&cloth.mesh(6, |u, v| paint(side, long, u, v)));
                    known.push((kind, mesh));
                    mesh
                }
            };
            Ok(Hanging {
                at: at.wide(),
                turn: Quat::around(Vec3::Y, f32::from(quarters) * FRAC_PI_2),
                cloth,
                mesh,
            })
        };
        Ok(Self { all: map::hangings().into_iter().map(one).collect::<Result<_, String>>()? })
    }

    pub fn blast(&mut self, at: DVec3, size: f32) {
        for hanging in &mut self.all {
            let from = hanging.turn.inverse().turn((at - hanging.at).narrow());
            hanging.cloth.blast(from, 9.0 + 3.0 * size, 4.0 + 2.0 * size);
        }
    }

    pub fn show(&mut self, world: &World, seconds: f32, eye: DVec3, scene: &mut Scene) {
        let people: Vec<DVec3> = world
            .view::<(&Player, &Spot)>()
            .filter(|(_, (player, _))| !player.oversees)
            .map(|(_, (_, spot))| spot.at)
            .collect();
        for (index, hanging) in self.all.iter_mut().enumerate() {
            let Hanging { at, turn, cloth, mesh } = hanging;
            if at.distance(eye) < FAR {
                let round = |feet: &DVec3| {
                    let point = |high: f64| turn.inverse().turn((*feet + DVec3::Y * high - *at).narrow());
                    Round { a: point(0.35), b: point(1.55), radius: 0.36 }
                };
                let solids: Vec<Round> =
                    people.iter().filter(|feet| feet.distance(*at) < 6.0).map(round).collect();
                // The air of the station is never quite still.
                let time = f64::from(world.tick) as f32 / 60.0 + index as f32 * 1.7;
                let draught = Vec3::new(0.25 * sin(time * 0.31), 0.0, 0.7 * sin(time * 0.53));
                let around = Around {
                    seconds,
                    gravity: Vec3::new(0.0, -9.8, 0.0),
                    wind: turn.turn(draught),
                    solids: &solids,
                    floor: None,
                };
                cloth.step(*at, *turn, &around);
            }
            let first = scene.bones.len() as u32;
            scene.bones.extend(cloth.bones().map(|(turn, shift)| bone(turn, shift)));
            scene.bodies.push(Body {
                id: 1 << 58 | index as u64,
                mesh: *mesh,
                at: (*at - eye).narrow(),
                turn: *turn,
                bones: first..scene.bones.len() as u32,
                ..Body::default()
            });
        }
    }
}
