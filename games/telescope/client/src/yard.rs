//! Scanned architecture and fittings. The plants keep their wind-weighted instance pass.
use das_client::Models;
use das_math::{Quat, Random, Vec3};
use das_plants::{Kind, Plant, Size};
use das_render::{Body, Copied, Copies, CopyKind, Item, MeshId, Pack, Scene, named};
use std::sync::Arc;
use telescope_shared::gear::IMPORT;

const BATCHES: [&str; 7] = ["grounds", "joinery", "notes", "white", "red", "stool", "horizon"];
const DIGITS: [&str; 10] =
    ["digit0", "digit1", "digit2", "digit3", "digit4", "digit5", "digit6", "digit7", "digit8", "digit9"];

pub struct Yard {
    pack: Pack,
    trees: Option<Copies>,
    mode: u32,
    minutes: u32,
    highlight_switch: bool,
}

impl Default for Yard {
    fn default() -> Self {
        // At the initial epoch (02:15 UTC) the Sun reaches -18 degrees
        // on the way up at 11:48:49 UTC. Round up to the next minute.
        Self { pack: Pack::default(), trees: None, mode: 2, minutes: 9 * 60 + 34, highlight_switch: false }
    }
}

impl Yard {
    pub fn load(&mut self, models: &mut Models) {
        self.pack = models.pack("yard");
        self.pack.ask_all();
    }

    /// Mirror the server switch. 0 is off, 1 red, 2 white.
    pub fn set_shed_mode(&mut self, mode: u32) {
        self.mode = mode;
    }

    /// Minutes until astronomical dawn from the simulated night clock.
    pub fn set_countdown(&mut self, minutes: u32) {
        self.minutes = minutes.min(99 * 60 + 59);
    }

    /// Highlight the 3-way shed switch plate when aimed at.
    pub fn set_highlight(&mut self, highlight: bool) {
        self.highlight_switch = highlight;
    }

    fn build(&mut self, scene: &mut Scene) {
        let mut random = Random::new(9);
        // Plant meshes carry twig coordinates and wind weights in the
        // instance format. The ordinary model pass draws the whole leaf card.
        let mut kinds = Vec::new();
        for (i, kind) in [Kind::Tree, Kind::Pine, Kind::Tree, Kind::Bush].into_iter().enumerate() {
            let plant = Plant { kind, leaf: 0.24, leaves: Vec3::new(0.16, 0.25, 0.17), ..Plant::default() };
            let size = if i == 3 { Size { tall: 0.82, trunk: 0.03 } } else { Size { tall: 8., trunk: 0.22 } };
            let shape = plant.grow(size, i as u32, 1);
            let mesh = MeshId::made(i as u32);
            let packed = Arc::new(shape.pack());
            kinds.push(CopyKind {
                levels: vec![(mesh, 180.)],
                reach: packed.reach,
                casts: true,
                sways: 0.3,
                ..CopyKind::default()
            });
            scene.meshes.push((mesh, Some(packed)));
        }
        let mut list = Vec::new();
        for i in 0..68 {
            let side = random.between(-23.0, 23.0);
            let far = random.between(18.0, 30.0);
            let at = match i % 4 {
                0 => Vec3::new(side, 0.0, far),
                1 => Vec3::new(side, 0.0, -far),
                2 => Vec3::new(far, 0.0, side),
                _ => Vec3::new(-far, 0.0, side),
            };
            // Keep the alignment beacon visible along the mast's bearing.
            if at.z > 0. && (at.x + at.z * 250. / 560.).abs() < 3. {
                continue;
            }
            // Leave a gap in the south-west above the observing pad.
            let height =
                if at.z > 0.0 && at.x < 0.0 { random.between(0.35, 0.62) } else { random.between(0.6, 1.5) };
            let turn = Quat::around(Vec3::Y, random.between(0.0, std::f32::consts::TAU));
            list.push(Copied::new(i % 3, at, turn, height, Vec3::new(1., 1., 1.)));
        }
        for side in [-1., 1.] {
            for i in 0..10 {
                let at = Vec3::new(side * 11.96, 0.02, 2.96 + 0.84 * i as f32);
                let turn = Quat::around(Vec3::Y, random.between(0., std::f32::consts::TAU));
                list.push(Copied::new(3, at, turn, random.between(0.7, 1.2), Vec3::new(0.8, 0.9, 0.8)));
            }
        }
        self.trees = Some(Copies {
            id: named("treeline", 0),
            at: Vec3::ZERO,
            turn: Quat::NONE,
            reach: 40.,
            kinds: Arc::new(kinds),
            list: Arc::new(list),
        });
    }

    pub fn draw(&mut self, scene: &mut Scene) {
        if self.trees.is_none() {
            self.build(scene);
        }
        let eye = scene.eye.at.narrow();
        if let Some(trees) = &self.trees {
            scene.copies.push(Copies { at: -eye, ..trees.clone() });
        }
        for (i, name) in BATCHES.into_iter().enumerate() {
            // These meshes span the yard. Use the best available level even
            // when the player is a long way from the origin.
            let Some(mesh) = self.pack.mesh(name, 0.) else { continue };
            let lit = match name {
                "white" => self.mode == 2,
                "red" => self.mode == 1,
                _ => true,
            };
            scene.bodies.push(Body {
                id: named("yard", i as u64),
                mesh,
                at: -eye,
                turn: IMPORT,
                casts: !matches!(name, "horizon" | "white" | "red" | "notes"),
                glow: if lit { 1. } else { 0. },
                ..Body::default()
            });
        }
        let (h, m) = (self.minutes / 60, self.minutes % 60);
        for (i, digit) in [h / 10, h % 10, m / 10, m % 10].into_iter().enumerate() {
            if let Some(mesh) = self.pack.mesh(DIGITS[digit as usize], 0.) {
                scene.bodies.push(Body {
                    id: named("countdown", i as u64),
                    mesh,
                    at: Vec3::new(6.121, 2.387, -0.7 + [0.163, 0.067, -0.067, -0.163][i]) - eye,
                    turn: IMPORT,
                    casts: false,
                    ..Body::default()
                });
            }
        }
        if self.highlight_switch {
            scene.items.push(Item {
                id: named("switch", 0),
                at: Vec3::new(6.070, 1.32, 0.55) - eye,
                size: Vec3::new(0.012, 0.176, 0.106),
                rounding: 0.004,
                color: Vec3::new(0.72, 0.68, 0.56),
                roughness: 0.56,
                highlight: Vec3::new(0.95, 0.78, 0.42),
                ..Item::default()
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_asset::{Arriving, POINT_BYTES, Part};
    use das_physics::form;
    use das_render::{Eye, NoCard};
    use std::io::Read;
    use telescope_shared::yard::layout;

    fn unpack() -> Vec<u8> {
        let mut file = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/yard.pack")[..])
            .read_to_end(&mut file)
            .unwrap();
        file
    }

    #[test]
    fn streamed_yard_and_switch_show_the_right_fixtures() {
        let mut yard = Yard::default();
        yard.load(&mut Models::finished(&mut |_| MeshId::made(9)));
        let eye = Eye { at: Vec3::new(2.8, 1.65, -0.7).wide(), turn: Quat::NONE, field_of_view: 1. };
        let mut waiting = Scene::empty(eye);
        yard.draw(&mut waiting);
        assert!(waiting.bodies.is_empty() && !waiting.copies.is_empty());
        let mut card = NoCard::default();
        yard.pack.more(&unpack()).unwrap();
        while yard.pack.take_one(&mut card).unwrap() {}
        assert_eq!(card.skins, 12);
        for mode in 0..=2 {
            yard.set_shed_mode(mode);
            yard.set_countdown(67);
            let mut scene = Scene::empty(eye);
            yard.draw(&mut scene);
            assert!(scene.items.is_empty());
            assert_eq!(scene.bodies.len(), BATCHES.len() + 4);
            for (body, name) in scene.bodies.iter().zip(BATCHES) {
                assert_eq!(body.at, -eye.at.narrow());
                assert_eq!(body.turn, IMPORT);
                assert_eq!(body.mesh, yard.pack.mesh(name, 0.).unwrap());
                match name {
                    "white" => assert_eq!(body.glow > 0., mode == 2),
                    "red" => assert_eq!(body.glow > 0., mode == 1),
                    _ => {}
                }
            }
            for (body, digit) in scene.bodies[BATCHES.len()..].iter().zip([0, 1, 0, 7]) {
                assert_eq!(body.mesh, yard.pack.mesh(DIGITS[digit], 0.).unwrap());
            }
        }
    }

    #[test]
    fn exported_vertices_fit_the_shared_solids_and_touch_all_six_extents() {
        // Check the actual imported triangles, including the glTF change of
        // forward. Distant scenery and re-used LCD digits have no solids.
        let volumes = layout();
        let mut touches = vec![[false; 6]; volumes.len()];
        let parts = Arriving::default().more(&unpack()).unwrap();
        let Part::Contents(contents) = &parts[0] else { panic!("missing yard manifest") };
        let mut seen = 0;
        for part in &parts {
            let Part::Level { shape, level: 0, mesh } = part else { continue };
            // The pack quantizes each axis to 16 bits over this mesh's
            // bounds. Allow half a cell and f32 roundoff in the local frame.
            let outline = &contents.shapes[*shape];
            let cell = (outline.high - outline.low) / 65535.;
            let eps = cell.length() * 0.5 + 0.00001;
            let name = outline.name.as_str();
            if name == "horizon" || DIGITS.contains(&name) {
                continue;
            }
            seen += 1;
            for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
                let coord = |i| f32::from_le_bytes(point[i..i + 4].try_into().unwrap());
                let at = IMPORT.turn(Vec3::new(coord(0), coord(4), coord(8)));
                if at.x.abs().max(at.z.abs()) <= 2.3 {
                    assert!(at.y <= 0.035 + cell.y * 0.5 + 0.00001, "obstruction on pad at {at:?}");
                }
                let mut covered = false;
                for (solid, edges) in volumes.iter().zip(&mut touches) {
                    let p = solid.turn.inverse().turn(at - solid.middle);
                    let half = solid.size * 0.5;
                    let d = p.abs() - half;
                    if d.x > eps || d.y > eps || d.z > eps {
                        continue;
                    }
                    if solid.form == form::CYLINDER && p.x.hypot(p.z) > half.x + eps {
                        continue;
                    }
                    if solid.form == form::WEDGE && p.y * half.z + p.z * half.y > eps * half.z {
                        continue;
                    }
                    covered = true;
                    for (i, q) in (p + half).to_array().into_iter().chain((p - half).to_array()).enumerate() {
                        edges[i] |= q.abs() < eps;
                    }
                }
                assert!(covered, "{name} outside the colliders at {at:?}");
            }
        }
        assert_eq!(seen, BATCHES.len() - 1);
        for (solid, edges) in volumes.iter().zip(touches) {
            assert!(
                edges.into_iter().all(|b| b),
                "oversized collider at {:?}, touched {edges:?}",
                solid.middle
            );
        }
    }
}
