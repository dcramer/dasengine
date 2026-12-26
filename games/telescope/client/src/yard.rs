//! Scanned architecture, garden fittings and the distant skyline.
use das_client::Models;
use das_math::Vec3;
use das_render::{Body, Item, Pack, Scene, named};
use telescope_shared::{
    gear::IMPORT,
    yard::{FESTOONS, PORCH, TASK},
};

const BATCHES: [&str; 10] =
    ["grounds", "joinery", "notes", "white", "red", "stool", "gnome", "pane", "plate", "horizon"];
const SWITCH_RIM: Vec3 = Vec3::new(1., 0.85, 0.45);
const DIGITS: [&str; 10] =
    ["digit0", "digit1", "digit2", "digit3", "digit4", "digit5", "digit6", "digit7", "digit8", "digit9"];

pub struct Yard {
    pack: Pack,
    mode: u32,
    minutes: u32,
    highlight_switch: bool,
}

impl Default for Yard {
    fn default() -> Self {
        // At the initial epoch (02:15 UTC) the Sun reaches -18 degrees
        // on the way up at 11:48:49 UTC. Round up to the next minute.
        Self { pack: Pack::default(), mode: 2, minutes: 9 * 60 + 34, highlight_switch: false }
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

    pub fn draw(&mut self, scene: &mut Scene) {
        let eye = scene.eye.at.narrow();
        // The game sets a default lamp width before this pass. A group of
        // nearby bulbs lights a much wider area than a single spot.
        for lamp in &mut scene.lights {
            let near = |p: Vec3| (p - eye - lamp.at).length() < 0.01;
            if FESTOONS.into_iter().any(near) {
                lamp.size = 1.15;
            } else if near(PORCH) {
                lamp.size = 0.72;
            } else if near(TASK) {
                lamp.size = 0.44;
            }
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
                casts: !matches!(name, "horizon" | "white" | "red" | "notes" | "pane"),
                clear: if name == "pane" { 0.94 } else { 0. },
                highlight: if name == "plate" && self.highlight_switch { SWITCH_RIM } else { Vec3::ZERO },
                glow: if lit { 1. } else { 0. },
                ..Body::default()
            });
        }
        if self.highlight_switch {
            // A narrow lip behind the bevel keeps the rim readable head-on.
            scene.items.push(Item {
                id: named("switch", 0),
                at: telescope_shared::yard::SHED_SWITCH - eye - Vec3::X * 0.021,
                size: Vec3::new(0.009, 0.183, 0.113),
                rounding: 0.004,
                color: Vec3::new(1., 0.79, 0.42),
                glow: 0.55,
                highlight: SWITCH_RIM,
                ..Item::default()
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_asset::{Arriving, POINT_BYTES, Part};
    use das_math::Quat;
    use das_physics::form;
    use das_render::{Eye, Light, MeshId, NoCard};
    use std::io::Read;
    use telescope_shared::yard::layout;

    fn unpack() -> Vec<u8> {
        assert!(include_bytes!("../assets/yard.pack").len() < 10_000_000);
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
        for p in [FESTOONS[0], FESTOONS[1], PORCH, TASK] {
            waiting.lights.push(Light { at: p - eye.at.narrow(), ..Light::default() });
        }
        yard.draw(&mut waiting);
        assert!(waiting.lights.iter().all(|light| light.size >= 0.44));
        assert!(waiting.bodies.is_empty() && waiting.copies.is_empty());
        let mut card = NoCard::default();
        yard.pack.more(&unpack()).unwrap();
        while yard.pack.take_one(&mut card).unwrap() {}
        assert_eq!(card.skins, 15);
        for mode in 0..=2 {
            yard.set_shed_mode(mode);
            yard.set_highlight(mode == 1);
            yard.set_countdown(67);
            let mut scene = Scene::empty(eye);
            yard.draw(&mut scene);
            assert_eq!(scene.items.len(), usize::from(mode == 1));
            if mode == 1 {
                assert_eq!(scene.items[0].highlight, SWITCH_RIM);
            }
            assert_eq!(scene.bodies.len(), BATCHES.len() + 4);
            for (body, name) in scene.bodies.iter().zip(BATCHES) {
                assert_eq!(body.at, -eye.at.narrow());
                assert_eq!(body.turn, IMPORT);
                assert_eq!(body.mesh, yard.pack.mesh(name, 0.).unwrap());
                assert_eq!(
                    body.highlight,
                    if mode == 1 && name == "plate" { Vec3::new(1., 0.85, 0.45) } else { Vec3::ZERO }
                );
                assert_eq!(body.clear > 0., name == "pane");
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
            if name == "horizon" {
                // The whole ridge lies inside the sky even from the far fence.
                let mut ridge = 0;
                for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
                    let coord = |i| f32::from_le_bytes(point[i..i + 4].try_into().unwrap());
                    let radius = coord(0).hypot(coord(8));
                    if radius > 80. {
                        assert!((85.0..=95.0).contains(&radius));
                        ridge += 1;
                    }
                }
                assert!(ridge >= 512);
                continue;
            }
            if DIGITS.contains(&name) {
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
