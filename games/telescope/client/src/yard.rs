//! Scanned architecture, garden fittings and the distant skyline.
use das_client::Models;
use das_math::{Quat, Vec3, sin};
use das_render::{Body, Item, Pack, Scene, named};
use std::f32::consts::{PI, TAU};
use telescope_shared::{
    gear::IMPORT,
    yard::{DOORS, FESTOONS, INITIAL_DOORS, PORCH, TASK, TOYS},
};

const BATCHES: [&str; 14] = [
    "grounds",
    "joinery",
    "notes",
    "white",
    "red",
    "stool",
    "gnome",
    "pane",
    "plate",
    "horizon",
    "interior",
    "planting",
    "headlamp",
    "bell_shell",
];
const FIXTURES: [&str; 7] =
    ["lamp_porch", "lamp_strings", "lamp_living", "lamp_kitchen", "lamp_den", "lamp_bed", "lamp_bath"];
const PLATES: [&str; 7] =
    ["switch_0", "switch_1", "switch_2", "switch_3", "switch_4", "switch_5", "switch_6"];
const DOOR_GLASS: [&str; 2] = ["back_door_l_pane", "back_door_r_pane"];
const SHED: u8 = 7;
const SWITCH_RIM: Vec3 = Vec3::new(1., 0.85, 0.45);
// The rim pass adds linear light. Bias it towards cyan against warm brass.
const TOY_RIM: Vec3 = Vec3::new(0.12, 1.55, 2.4);
const DIGITS: [&str; 10] =
    ["digit0", "digit1", "digit2", "digit3", "digit4", "digit5", "digit6", "digit7", "digit8", "digit9"];

fn rim(active: bool) -> Vec3 {
    if active { SWITCH_RIM } else { Vec3::ZERO }
}

pub struct Yard {
    pack: Pack,
    mode: u32,
    minutes: u32,
    headlamp_on_hook: bool,
    highlight_headlamp: bool,
    highlight_switch: Option<u8>,
    lights: u32,
    doors: [f32; 7],
    highlight_door: Option<usize>,
    toys: [f32; 7],
    highlight_toy: Option<usize>,
}

impl Default for Yard {
    fn default() -> Self {
        // At the initial epoch (02:15 UTC) the Sun reaches -18 degrees
        // on the way up at 11:48:49 UTC. Round up to the next minute.
        Self {
            pack: Pack::default(),
            mode: 2,
            minutes: 9 * 60 + 34,
            headlamp_on_hook: true,
            highlight_headlamp: false,
            highlight_switch: None,
            lights: 0x7f,
            doors: INITIAL_DOORS,
            highlight_door: None,
            toys: [0.; 7],
            highlight_toy: None,
        }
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

    /// The hook stays in the joinery when the player takes the lamp.
    pub fn set_headlamp(&mut self, on_hook: bool, highlight: bool) {
        self.headlamp_on_hook = on_hook;
        self.highlight_headlamp = highlight;
    }

    /// Minutes until astronomical dawn from the simulated night clock.
    pub fn set_countdown(&mut self, minutes: u32) {
        self.minutes = minutes.min(99 * 60 + 59);
    }

    /// Highlight the 3-way shed switch plate when aimed at.
    #[cfg(test)]
    pub fn set_highlight(&mut self, highlight: bool) {
        if highlight || self.highlight_switch == Some(SHED) {
            self.set_highlight_switch(highlight.then_some(SHED));
        }
    }

    /// Bits 0..6 follow SWITCHES. Shed mode stays independent.
    pub fn set_lights(&mut self, mask: u32) {
        self.lights = mask;
    }

    pub fn set_highlight_switch(&mut self, switch: Option<u8>) {
        self.highlight_switch = switch;
    }

    pub fn set_doors(&mut self, open: [f32; 7], highlight_door: Option<usize>) {
        self.doors = open;
        self.highlight_door = highlight_door;
    }

    /// Server-driven poses in TOYS order. Vinyl uses accumulated turns
    /// (zero parks the arm), keys use signed deflection, the rest use 0..1.
    pub fn set_toys(&mut self, state: [f32; 7], highlight_toy: Option<usize>) {
        self.toys = state;
        self.highlight_toy = highlight_toy;
    }

    fn toy_rim(&self, index: usize) -> Vec3 {
        if self.highlight_toy == Some(index) { TOY_RIM } else { Vec3::ZERO }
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
            if name == "headlamp" && !self.headlamp_on_hook {
                continue;
            }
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
                highlight: match name {
                    "plate" => rim(self.highlight_switch == Some(SHED)),
                    "headlamp" => rim(self.highlight_headlamp),
                    // Only the striker moves. One colour joins both silhouettes.
                    "bell_shell" => self.toy_rim(1),
                    _ => Vec3::ZERO,
                },
                glow: if lit { 1. } else { 0. },
                ..Body::default()
            });
        }
        if self.highlight_switch == Some(SHED) {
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
        for (i, (fixture, plate)) in FIXTURES.into_iter().zip(PLATES).enumerate() {
            if let Some(mesh) = self.pack.mesh(fixture, 0.) {
                scene.bodies.push(Body {
                    id: named("fixture", i as u64),
                    mesh,
                    at: -eye,
                    turn: IMPORT,
                    casts: false,
                    glow: if self.lights & (1 << i) != 0 { 1. } else { 0. },
                    ..Body::default()
                });
            }
            if let Some(mesh) = self.pack.mesh(plate, 0.) {
                scene.bodies.push(Body {
                    id: named("plate", i as u64),
                    mesh,
                    at: -eye,
                    turn: IMPORT,
                    highlight: rim(self.highlight_switch == Some(i as u8)),
                    ..Body::default()
                });
            }
        }
        for (i, door) in DOORS.iter().enumerate() {
            let turn = door.turn(self.doors[i]) * IMPORT;
            let at = door.hinge - eye;
            if let Some(mesh) = self.pack.mesh(door.mesh, 0.) {
                scene.bodies.push(Body {
                    id: named("door", i as u64),
                    mesh,
                    at,
                    turn,
                    highlight: rim(self.highlight_door == Some(i)),
                    ..Body::default()
                });
            }
            if let 2..=3 = i
                && let Some(mesh) = self.pack.mesh(DOOR_GLASS[i - 2], 0.)
            {
                scene.bodies.push(Body {
                    id: named("glazing", i as u64),
                    mesh,
                    at,
                    turn,
                    clear: 0.94,
                    casts: false,
                    ..Body::default()
                });
            }
        }
        let [record, bell, keys, mill, timer, lid, bird] = self.toys;
        let poses = [
            (Vec3::ZERO, Vec3::Y, -TAU * record),
            (-Vec3::Y * (0.014 * bell), Vec3::Y, 0.),
            (Vec3::ZERO, Vec3::X, 0.48 * keys),
            (Vec3::ZERO, Vec3::Y, 0.2 + TAU * 3. * mill),
            (Vec3::ZERO, Vec3::Y, 1.8 * PI * timer),
            (Vec3::ZERO, Vec3::X, -1.8 * lid),
            (Vec3::Z * (0.152 * bird), Vec3::Y, 0.28 * sin(9. * bird)),
        ];
        for (i, (toy, (offset, axis, angle))) in TOYS.iter().zip(poses).enumerate() {
            if let Some(mesh) = self.pack.mesh(toy.mesh, 0.) {
                scene.bodies.push(Body {
                    id: named("toy", i as u64),
                    mesh,
                    at: toy.pivot + offset - eye,
                    turn: Quat::around(axis, angle) * IMPORT,
                    highlight: self.toy_rim(i),
                    ..Body::default()
                });
            }
        }
        if let Some(mesh) = self.pack.mesh("toy_arm", 0.) {
            let swing = (record.abs() * 4.).min(1.);
            scene.bodies.push(Body {
                id: named("tonearm", 0),
                mesh,
                at: Vec3::new(-2.803, 1.11, -10.325) - eye,
                turn: Quat::around(Vec3::Y, -0.64 * swing)
                    * Quat::around(Vec3::X, 0.1 * sin(PI * swing))
                    * IMPORT,
                highlight: self.toy_rim(0),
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_asset::{Arriving, POINT_BYTES, Part};
    use das_physics::form;
    use das_render::{Eye, Light, MeshId, NoCard};
    use std::io::Read;
    use telescope_shared::yard::{SHED_HEADLAMP, door_solid, layout};

    #[test]
    fn compact_eyepiece_fits_the_envelope_used_for_both_wells() {
        let mut file = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/gear.pack")[..])
            .read_to_end(&mut file)
            .unwrap();
        let parts = Arriving::default().more(&file).unwrap();
        let Part::Contents(gear) = &parts[0] else { panic!("missing gear manifest") };
        let shape = |name| gear.shapes.iter().find(|s| s.name == name).unwrap();
        let (short, long) = (shape("e9"), shape("e32"));
        assert!((short.low.y - long.low.y).abs() < 1e-6);
        assert!(short.low.x > long.low.x && short.low.z > long.low.z);
        assert!(short.high.x < long.high.x && short.high.z < long.high.z);
        assert!((short.high.y - long.high.y * 0.8).abs() < 0.0001);
    }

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
        assert_eq!(card.skins, 22);
        assert_eq!(yard.doors, INITIAL_DOORS);
        assert_eq!(yard.lights, 0x7f);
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
            let architecture = BATCHES.len() + FIXTURES.len() + PLATES.len();
            let moving = DOORS.len() + DOOR_GLASS.len() + TOYS.len() + 1;
            assert_eq!(scene.bodies.len(), architecture + moving + 4);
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
            for (body, digit) in scene.bodies[scene.bodies.len() - 4..].iter().zip([0, 1, 0, 7]) {
                assert_eq!(body.mesh, yard.pack.mesh(DIGITS[digit], 0.).unwrap());
            }
        }
    }

    #[test]
    fn taking_the_headlamp_leaves_the_hook_and_joinery_alone() {
        let mut yard = Yard::default();
        yard.load(&mut Models::finished(&mut |_| MeshId::made(9)));
        yard.pack.more(&unpack()).unwrap();
        let mut card = NoCard::default();
        while yard.pack.take_one(&mut card).unwrap() {}
        let lamp = yard.pack.mesh("headlamp", 0.).unwrap();
        let joinery = yard.pack.mesh("joinery", 0.).unwrap();
        let eye = Eye { at: Vec3::new(7., 1.65, 1.11).wide(), turn: Quat::NONE, field_of_view: 1. };
        for (on_hook, highlight) in [(true, true), (false, true), (false, false), (true, false)] {
            yard.set_headlamp(on_hook, highlight);
            let mut scene = Scene::empty(eye);
            yard.draw(&mut scene);
            let hanging = scene.bodies.iter().find(|b| b.mesh == lamp);
            assert_eq!(hanging.map(|b| b.highlight), on_hook.then_some(rim(highlight)));
            let wall = scene.bodies.iter().find(|b| b.mesh == joinery).unwrap();
            assert_eq!(wall.highlight, Vec3::ZERO);
        }
    }

    #[test]
    fn plate_glow_and_moving_parts_follow_server_poses() {
        let mut yard = Yard::default();
        yard.load(&mut Models::finished(&mut |_| MeshId::made(9)));
        yard.pack.more(&unpack()).unwrap();
        let mut card = NoCard::default();
        while yard.pack.take_one(&mut card).unwrap() {}
        let eye = Eye { at: Vec3::new(-1.8, 2., -12.).wide(), turn: Quat::NONE, field_of_view: 1. };
        for target in 0..7 {
            let amount = target as f32 / 6.;
            yard.set_lights(1 << target);
            yard.set_highlight_switch(Some(target as u8));
            yard.set_highlight(false);
            yard.set_doors([amount; 7], Some(target));
            yard.set_toys([amount; 7], Some(target));
            let mut scene = Scene::empty(eye);
            yard.draw(&mut scene);
            let body = |tag, index| scene.bodies.iter().find(|b| b.id == named(tag, index as u64)).unwrap();
            for i in 0..7 {
                assert_eq!(body("fixture", i).glow > 0., i == target);
                assert_eq!(body("fixture", i).mesh, yard.pack.mesh(FIXTURES[i], 0.).unwrap());
                for tag in ["plate", "door"] {
                    assert_eq!(body(tag, i).highlight, rim(i == target));
                }
                assert_eq!(body("door", i).at, DOORS[i].hinge - eye.at.narrow());
                assert_eq!(body("door", i).turn, door_solid(i, amount).turn * IMPORT);
                assert_eq!(body("toy", i).highlight, if i == target { TOY_RIM } else { Vec3::ZERO });
                assert_eq!(body("toy", i).mesh, yard.pack.mesh(TOYS[i].mesh, 0.).unwrap());
            }
            for i in [2, 3] {
                assert_eq!(body("glazing", i).turn, body("door", i).turn);
                assert_eq!(body("glazing", i).at, body("door", i).at);
                assert!(body("glazing", i).clear > 0.);
            }
            assert_eq!(body("tonearm", 0).highlight, body("toy", 0).highlight);
            let shell = yard.pack.mesh("bell_shell", 0.).unwrap();
            let bell = scene.bodies.iter().find(|b| b.mesh == shell).unwrap();
            assert_eq!(bell.highlight, body("toy", 1).highlight);
            assert_eq!(bell.at, -eye.at.narrow());
            assert_eq!(body("toy", 1).at, TOYS[1].pivot - Vec3::Y * (0.014 * amount) - eye.at.narrow());
            assert_eq!(body("toy", 5).turn, Quat::around(Vec3::X, -1.8 * amount) * IMPORT);
            assert_eq!(body("toy", 6).at, TOYS[6].pivot + Vec3::Z * (0.152 * amount) - eye.at.narrow());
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
        // Simplified copies can collapse the spacing between trim and siding.
        assert!(contents.shapes.iter().all(|shape| shape.errors.len() == 1));
        let mut triangles = 0;
        let mut seen = 0;
        let mut doors = [false; 7];
        let mut moving = 0;
        for part in &parts {
            let Part::Level { shape, level: 0, mesh } = part else { continue };
            triangles += mesh.order.len() / 3;
            // The pack quantizes each axis to 16 bits over this mesh's
            // bounds. Allow half a cell and f32 roundoff in the local frame.
            let outline = &contents.shapes[*shape];
            let cell = (outline.high - outline.low) / 65535.;
            let eps = cell.length() * 0.5 + 0.00001;
            let name = outline.name.as_str();
            if name == "headlamp" {
                let centre = IMPORT.turn((outline.low + outline.high) * 0.5);
                assert!(centre.distance(SHED_HEADLAMP) < 0.002, "lamp off hook at {centre:?}");
            }
            if matches!(name, "headlamp" | "interior" | "notes" | "bell_shell") || name.contains("_door") {
                assert!(mesh.coplanar_overlaps().is_empty(), "separate overlapping faces in {name}");
            }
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
            if let Some(i) = DOORS.iter().position(|d| d.mesh == name.trim_end_matches("_pane")) {
                doors[i] |= name == DOORS[i].mesh;
                for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
                    let coord = |i| f32::from_le_bytes(point[i..i + 4].try_into().unwrap());
                    let local = IMPORT.turn(Vec3::new(coord(0), coord(4), coord(8)));
                    for open in [0., 0.5, 1.] {
                        let solid = door_solid(i, open);
                        let world = DOORS[i].hinge + DOORS[i].turn(open).turn(local);
                        let d = solid.turn.inverse().turn(world - solid.middle).abs() - solid.size * 0.5;
                        assert!(d.x <= eps && d.y <= eps && d.z <= eps, "{name} outside leaf at {local:?}");
                    }
                }
                continue;
            }
            if name == "toy_arm" || TOYS.iter().any(|t| t.mesh == name) {
                moving += 1;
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
        println!("{triangles} level-zero triangles, {} static solids, {} leaves", volumes.len(), doors.len());
        assert_eq!(seen, BATCHES.len() + FIXTURES.len() + PLATES.len() - 1);
        assert!(doors.into_iter().all(|seen| seen));
        assert_eq!(moving, TOYS.len() + 1);
        for (solid, edges) in volumes.iter().zip(touches) {
            assert!(
                edges.into_iter().all(|b| b),
                "oversized collider at {:?}, touched {edges:?}",
                solid.middle
            );
        }
    }
}
