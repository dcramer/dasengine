//! Scanned architecture, garden fittings and the distant skyline.
use das_client::Models;
use das_math::{Quat, Vec3, exp, sin};
use das_render::{Body, Item, Light, Pack, Puff, PuffKind, Scene, named};
use std::f32::consts::{PI, TAU};
use telescope_shared::{
    gear::IMPORT,
    house_life::{
        self, BINOCULARS_TABLE_POS, BINOCULARS_TABLE_YAW, BinocularsState, CURTAINS, FRIDGE_DOOR_HINGE,
        FRIDGE_LIGHT_POS, HouseLife, NEIGHBOR_FLOODLIGHT_POS, RUBBER_DUCK_POS,
    },
    house_state::{LIGHT_BED, LIGHT_PORCH, LIGHT_STRINGS},
    sky::DEG,
    yard::{DOORS, FESTOONS, INITIAL_DOORS, PORCH, SHED_SWITCH, SWITCHES, TASK, TOYS},
};

const BATCHES: [&str; 16] = [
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
    "filaments",
    "shelf_notes",
];
const FIXTURES: [&str; 7] =
    ["lamp_porch", "lamp_strings", "lamp_living", "lamp_kitchen", "lamp_den", "lamp_bed", "lamp_bath"];
const PLATES: [&str; 7] =
    ["switch_0", "switch_1", "switch_2", "switch_3", "switch_4", "switch_5", "switch_6"];
const DOOR_GLASS: [&str; 2] = ["back_door_l_pane", "back_door_r_pane"];
const SHED: u8 = 7;
const LOCATOR: Vec3 = Vec3::new(1., 0.43, 0.10);
// Centres of the two glass drums in yard_models.py. PORCH is the
// shared light source out in front of them, between the fixtures.
const SCONCES: [Vec3; 2] = [Vec3::new(-2.31, 2.26, -9.7), Vec3::new(0.36, 2.26, -9.7)];
const SWITCH_RIM: Vec3 = Vec3::new(1., 0.85, 0.45);
// The rim pass adds linear light. Bias it towards cyan against warm brass.
const TOY_RIM: Vec3 = Vec3::new(0.22, 4.8, 7.2);
const DIGITS: [&str; 10] =
    ["digit0", "digit1", "digit2", "digit3", "digit4", "digit5", "digit6", "digit7", "digit8", "digit9"];

fn rim(active: bool) -> Vec3 {
    if active { SWITCH_RIM } else { Vec3::ZERO }
}

// The porcelain rockers and screws share each plate mesh. Ease the
// locator on the moving face without tilting the whole plate.
#[derive(Default, Clone, Copy)]
struct Pilot {
    mode: Option<u32>,
    changed: f64,
}

impl Pilot {
    fn update(&mut self, mode: u32, now: f64) -> f32 {
        const STROKE: f64 = 0.12;
        match self.mode.replace(mode) {
            None => self.changed = now - STROKE,
            Some(old) if old != mode => self.changed = now,
            _ => {}
        }
        let t = ((now - self.changed) / STROKE).clamp(0., 1.) as f32;
        t * t * (3. - 2. * t)
    }
}

fn pilot(scene: &mut Scene, at: Vec3, color: Vec3, glow: f32) {
    scene.puffs.push(Puff {
        kind: PuffKind::Point,
        at: at - scene.eye.at.narrow(),
        size: 0.0025,
        color,
        alpha: 0.75,
        glow,
        soft: 0.001,
        ..Puff::default()
    });
}

/// Deterministic glow-in-the-dark phosphor star stickers across the bedroom ceiling (`y = 3.065 m`),
/// including a recognizable Big Dipper & Cassiopeia directly above the platform bed (`-7.05, -16.0`).
const CEILING_STARS: [(f32, f32, f32); 32] = [
    // Big Dipper asterism right above the bed
    (-6.65, -16.35, 1.00),
    (-6.20, -16.28, 0.92),
    (-5.80, -16.05, 0.95),
    (-5.45, -15.80, 0.85),
    (-5.30, -15.32, 0.90),
    (-4.72, -15.42, 0.96),
    (-4.82, -15.92, 1.05),
    // Cassiopeia W-shape to the north-west
    (-7.15, -16.90, 0.90),
    (-6.70, -17.12, 0.85),
    (-6.25, -16.95, 0.95),
    (-5.85, -17.18, 0.88),
    (-5.40, -16.88, 0.92),
    // Surrounding glowing constellation field across the bedroom ceiling
    (-7.25, -15.55, 0.72),
    (-7.10, -14.85, 0.80),
    (-6.50, -14.68, 0.68),
    (-6.05, -15.10, 0.76),
    (-5.70, -14.65, 0.70),
    (-5.10, -14.75, 0.84),
    (-4.45, -14.85, 0.74),
    (-4.15, -15.45, 0.82),
    (-4.20, -16.25, 0.78),
    (-4.55, -16.75, 0.72),
    (-4.95, -17.25, 0.68),
    (-3.85, -16.85, 0.75),
    (-3.45, -16.20, 0.88),
    (-3.30, -15.35, 0.70),
    (-3.65, -14.75, 0.78),
    (-6.90, -15.98, 0.66),
    (-6.40, -15.62, 0.64),
    (-5.95, -16.58, 0.68),
    (-5.15, -16.45, 0.72),
    (-3.95, -15.95, 0.65),
];

// Match the centres between successive cable samples in festoon().
fn string_glass(scene: &mut Scene) {
    let eye = scene.eye.at.narrow();
    let anchors = [
        Vec3::new(-12.522, 3.26, -0.944),
        Vec3::new(-5.935, 3.23, -6.465),
        Vec3::new(4.335, 3.23, -6.465),
        Vec3::new(5.13, 3.12, 1.72),
    ];
    let cosh = |x| (exp(x) + exp(-x)) * 0.5;
    for (ends, count) in anchors.windows(2).zip([14, 17, 14]) {
        let point = |i: i32| {
            let t = i as f32 / count as f32;
            let drop = 0.385 * (cosh(0.9) - cosh(1.8 * t - 0.9)) / (cosh(0.9) - 1.);
            ends[0].blend(ends[1], t) - eye - Vec3::Y * (drop + 0.112)
        };
        let mut a = point(0);
        for i in 1..=count {
            let b = point(i);
            let centre = (a + b) * 0.5;
            a = b;
            if centre.dot(scene.eye.turn.forward()) < -0.15 || centre.length() > 18. {
                continue;
            }
            let front = centre - centre.direction_or(Vec3::Y) * 0.041;
            for (size, alpha, glow) in [(0.023, 0.42, 1.6), (0.153, 0.23, 0.55)] {
                scene.puffs.push(Puff {
                    kind: PuffKind::Point,
                    at: front,
                    size,
                    color: Vec3::new(1., 0.54, 0.16),
                    alpha,
                    glow,
                    soft: 0.003,
                    ..Puff::default()
                });
            }
        }
    }
}

pub struct Yard {
    pack: Pack,
    extras: Pack,
    mode: u32,
    minutes: u32,
    headlamp_on_hook: bool,
    highlight_headlamp: bool,
    highlight_switch: Option<u8>,
    lights: u32,
    pilots: [Pilot; 8],
    doors: [f32; 7],
    highlight_door: Option<usize>,
    toys: [f32; 7],
    highlight_toy: Option<usize>,
    house_life: HouseLife,
    highlight_curtain: Option<usize>,
    highlight_fridge: bool,
    highlight_duck: bool,
    highlight_binos: bool,
}

impl Default for Yard {
    fn default() -> Self {
        // At the initial epoch (02:15 UTC) the Sun reaches -18 degrees
        // on the way up at 11:48:49 UTC. Round up to the next minute.
        Self {
            pack: Pack::default(),
            extras: Pack::default(),
            mode: 2,
            minutes: 9 * 60 + 34,
            headlamp_on_hook: true,
            highlight_headlamp: false,
            highlight_switch: None,
            lights: 0x7f,
            pilots: [Pilot::default(); 8],
            doors: INITIAL_DOORS,
            highlight_door: None,
            toys: [0.; 7],
            highlight_toy: None,
            house_life: HouseLife::default(),
            highlight_curtain: None,
            highlight_fridge: false,
            highlight_duck: false,
            highlight_binos: false,
        }
    }
}

impl Yard {
    pub fn load(&mut self, models: &mut Models) {
        self.pack = models.pack("yard");
        self.pack.ask_all();
        self.extras = models.pack("yard_extras");
        self.extras.ask_all();
    }

    pub fn extras_pack(&self) -> Pack {
        self.extras.clone()
    }

    pub fn set_house_life(
        &mut self,
        life: HouseLife,
        highlight_curtain: Option<usize>,
        highlight_fridge: bool,
        highlight_duck: bool,
        highlight_binos: bool,
    ) {
        self.house_life = life;
        self.highlight_curtain = highlight_curtain;
        self.highlight_fridge = highlight_fridge;
        self.highlight_duck = highlight_duck;
        self.highlight_binos = highlight_binos;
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
                lamp.size = 0.51;
                if self.mode == 1 {
                    lamp.strength *= 0.82;
                    lamp.cone = 67. * DEG;
                }
            }
        }
        if self.mode == 1 {
            // Reflected light from the south and east strips and the north shelf.
            // Short throws keep the fence and the observing pad dark.
            for (i, (at, direction, strength)) in [
                (Vec3::new(7.73, 2.29, 0.43), Vec3::new(-0.23, -1., 0.42), 2.15),
                (Vec3::new(9.69, 2.24, 0.46), Vec3::new(0.42, -1., 0.15), 1.8),
                (Vec3::new(8.19, 2.18, -1.55), Vec3::new(0.08, -0.67, -1.), 1.55),
            ]
            .into_iter()
            .enumerate()
            {
                scene.lights.push(Light {
                    id: named("shed_bounce", i as u64),
                    at: at - eye,
                    way: direction.direction_or(-Vec3::Y),
                    cone: 142. * DEG,
                    color: Vec3::new(1., 0.058, 0.024),
                    strength,
                    reach: 3.25,
                    size: 0.86,
                    even: 0.54,
                    shadows: false,
                    ..Light::default()
                });
            }
        }
        let dynamic_gnome_mesh = self.extras.mesh("garden_gnome", 0.);
        for (i, name) in BATCHES.into_iter().enumerate() {
            if name == "headlamp" && !self.headlamp_on_hook {
                continue;
            }
            if name == "gnome" && dynamic_gnome_mesh.is_some() {
                continue;
            }
            // These meshes span the yard. Use the best available level even
            // when the player is a long way from the origin.
            let Some(mesh) = self.pack.mesh(name, 0.) else { continue };
            if name == "plate" {
                let t = self.pilots[SHED as usize].update(self.mode, scene.seconds);
                let (color, glow, y) = match self.mode {
                    1 => (Vec3::new(1., 0.025, 0.05), 1.4, 0.),
                    2 => (Vec3::new(0.81, 0.90, 1.), 1., 0.033),
                    _ => (LOCATOR, 0.48, -0.033),
                };
                // The three buttons are 33 mm apart, facing into the shed.
                pilot(scene, SHED_SWITCH + Vec3::new(0.002, y, 0.), color, glow * (0.35 + 0.65 * t));
            }
            let lit = match name {
                "white" => self.mode == 2,
                "red" => self.mode == 1,
                "filaments" => self.lights & LIGHT_STRINGS != 0,
                _ => true,
            };
            scene.bodies.push(Body {
                id: named("yard", i as u64),
                mesh,
                at: -eye,
                turn: IMPORT,
                casts: !matches!(name, "horizon" | "white" | "red" | "notes" | "pane" | "filaments"),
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
                at: SHED_SWITCH - eye - Vec3::X * 0.021,
                size: Vec3::new(0.009, 0.183, 0.113),
                rounding: 0.004,
                color: Vec3::new(1., 0.79, 0.42),
                glow: 0.55,
                highlight: SWITCH_RIM,
                ..Item::default()
            });
        }
        for (i, (fixture, plate)) in FIXTURES.into_iter().zip(PLATES).enumerate() {
            let bit = 1 << i;
            let lit = self.lights & bit != 0;
            if let Some(mesh) = self.pack.mesh(fixture, 0.) {
                if bit == LIGHT_STRINGS && lit {
                    string_glass(scene);
                }
                if bit == LIGHT_PORCH && lit {
                    for glass in SCONCES {
                        // Place the halo just outside the near side of the
                        // opaque 66 mm radius glass so depth testing keeps it.
                        let front = (eye - glass).along_plane(Vec3::Y).direction_or(Vec3::Z);
                        scene.puffs.push(Puff {
                            kind: PuffKind::Point,
                            at: glass - eye + front * 0.070,
                            size: 0.115,
                            color: Vec3::new(1., 0.68, 0.34),
                            alpha: 0.28,
                            glow: 0.42,
                            soft: 0.008,
                            ..Puff::default()
                        });
                    }
                }
                scene.bodies.push(Body {
                    id: named("fixture", i as u64),
                    clear: if bit == LIGHT_STRINGS { 0.74 } else { 0. },
                    mesh,
                    at: -eye,
                    turn: IMPORT,
                    casts: false,
                    glow: if lit { 1. } else { 0. },
                    ..Body::default()
                });
            }
            if let Some(mesh) = self.pack.mesh(plate, 0.) {
                let t = self.pilots[i].update(u32::from(lit), scene.seconds);
                if !lit {
                    let switch = SWITCHES[i];
                    // The rocker leans -0.13 rad about X. Sit 2 mm proud
                    // of its upper face on either side of the wall.
                    let at = switch.pos
                        + switch.normal * 0.009
                        + Quat::around(Vec3::X, -0.13).turn(Vec3::Y * 0.018 + switch.normal * 0.009);
                    pilot(scene, at, LOCATOR, 0.2 + 0.7 * t);
                }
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

        // Gap #7 Living House & Backyard Immersion (`yard_extras.pack` + dynamic house life):
        // 1. Three pairs of drawable linen window curtains (`curtain_panel`).
        if let Some(mesh) = self.extras.mesh("curtain_panel", 0.) {
            for spec in &CURTAINS {
                let closed_t = self.house_life.curtain_closed_t(spec.index);
                let half_w = spec.window_width_m * 0.5 + 0.04;
                let width_scale = house_life::curtain_panel_width_scale(closed_t);
                let sx = half_w * width_scale;
                let sy = spec.drop_height_m / 1.50;
                let room_inward = -spec.outward_normal;
                let turn = if spec.outward_normal.z > 0.0 { IMPORT } else { Quat::NONE };
                let hl = rim(self.highlight_curtain == Some(spec.index));
                for (side_idx, sign) in [-1.0_f32, 1.0_f32].into_iter().enumerate() {
                    let x_off = sign * (half_w - 0.5 * sx);
                    let at = spec.rod_center + Vec3::X * x_off + room_inward * 0.025 - eye;
                    scene.bodies.push(Body {
                        id: named("curtain", (spec.index * 2 + side_idx) as u64),
                        mesh,
                        at,
                        turn,
                        scale: Vec3::new(sx, sy, 1.0),
                        highlight: hl,
                        ..Body::default()
                    });
                }
            }
        }

        // 2. Wandering backyard garden gnome (`garden_gnome`) at `GNOME_SPOTS[house_life.gnome_spot]`.
        if let Some(mesh) = dynamic_gnome_mesh {
            let spot = self.house_life.gnome_spot();
            scene.bodies.push(Body {
                id: named("garden_gnome", 0),
                mesh,
                at: spot.pos - eye,
                turn: Quat::around(Vec3::Y, spot.yaw_rad) * IMPORT,
                ..Body::default()
            });
        }

        // 3. Bathroom squeaky rubber duck (`rubber_duck`) with spring-damped squash & stretch.
        if let Some(mesh) = self.extras.mesh("rubber_duck", 0.) {
            scene.bodies.push(Body {
                id: named("rubber_duck", 0),
                mesh,
                at: RUBBER_DUCK_POS - eye,
                turn: Quat::around(Vec3::Y, -2.2) * IMPORT,
                scale: self.house_life.duck_squash_vec3(),
                highlight: if self.highlight_duck { TOY_RIM } else { Vec3::ZERO },
                ..Body::default()
            });
        }

        // 4. Living room coffee-table 10×50 binoculars (`binoculars`, hidden once carried).
        if self.house_life.binoculars_state() == BinocularsState::OnCoffeeTable
            && let Some(mesh) = self.extras.mesh("binoculars", 0.)
        {
            scene.bodies.push(Body {
                id: named("binoculars", 0),
                mesh,
                at: BINOCULARS_TABLE_POS + Vec3::Y * 0.002 - eye,
                turn: Quat::around(Vec3::Y, BINOCULARS_TABLE_YAW) * IMPORT,
                highlight: if self.highlight_binos { SWITCH_RIM } else { Vec3::ZERO },
                ..Body::default()
            });
        }

        // 5. Kitchen refrigerator upper door leaf (always rendered flush over the carved cavity
        //    at 0° closed, swinging smoothly 0° → FRIDGE_MAX_ANGLE_DEG into the kitchen around
        //    its external front-corner hinge pin so neither the 60 mm steel casing, the handle,
        //    nor the stocked `fridge_bins` liner ever clips the adjacent green kitchen wall) +
        //    brushed-steel handle + warm-white interior cavity point light when open.
        const FRIDGE_DOOR_THICKNESS: f32 = 0.060;
        let fridge_light = self.house_life.fridge_light_intensity();
        let swing = Quat::around(Vec3::Y, -self.house_life.fridge_angle_rad());
        let hinge_pin = FRIDGE_DOOR_HINGE - Vec3::X * FRIDGE_DOOR_THICKNESS;
        let leaf_center = hinge_pin + swing.turn(Vec3::new(FRIDGE_DOOR_THICKNESS * 0.5, 0.0, 0.438));
        scene.items.push(Item {
            id: named("fridge_door", 0),
            at: leaf_center - eye,
            turn: swing,
            size: Vec3::new(FRIDGE_DOOR_THICKNESS, 1.155, 0.876),
            rounding: 0.012,
            color: Vec3::new(0.76, 0.80, 0.84),
            metal: 0.72,
            roughness: 0.28,
            highlight: rim(self.highlight_fridge),
            ..Item::default()
        });
        if let Some(mesh) = self.pack.mesh("fridge_bins", 0.) {
            scene.bodies.push(Body {
                id: named("fridge_bins", 0),
                mesh,
                at: hinge_pin + swing.turn(Vec3::X * FRIDGE_DOOR_THICKNESS) - eye,
                turn: swing * IMPORT,
                ..Body::default()
            });
        }
        let handle_z = 0.818; // Z = -13.090 when closed
        let handle_y = -0.10;
        let handle_parts = [
            (Vec3::new(-0.088, handle_y, handle_z), Vec3::new(0.018, 0.46, 0.018)),
            (Vec3::new(-0.070, handle_y + 0.19, handle_z), Vec3::new(0.022, 0.018, 0.018)),
            (Vec3::new(-0.070, handle_y - 0.19, handle_z), Vec3::new(0.022, 0.018, 0.018)),
        ];
        for (idx, (local_pos, size)) in handle_parts.into_iter().enumerate() {
            scene.items.push(Item {
                id: named("fridge_handle", idx as u64),
                at: hinge_pin + swing.turn(local_pos + Vec3::X * FRIDGE_DOOR_THICKNESS) - eye,
                turn: swing,
                size,
                rounding: 0.006,
                color: Vec3::new(0.84, 0.86, 0.89),
                metal: 0.88,
                roughness: 0.22,
                highlight: rim(self.highlight_fridge),
                ..Item::default()
            });
        }
        if fridge_light > 0.01 {
            scene.lights.push(Light {
                id: named("fridge_light", 0),
                at: FRIDGE_LIGHT_POS - eye,
                color: Vec3::new(1., 0.83, 0.63),
                strength: 2.2 * fridge_light,
                reach: 4.2,
                size: 0.22,
                even: 0.65,
                ..Light::default()
            });
            scene.puffs.push(Puff {
                kind: PuffKind::Point,
                at: FRIDGE_LIGHT_POS - Vec3::X * 0.16 - eye,
                size: 0.24,
                color: Vec3::new(1., 0.88, 0.71),
                alpha: 0.35 * fridge_light,
                glow: 1.35 * fridge_light,
                soft: 0.06,
                ..Puff::default()
            });
        }

        // 6. Bedroom glow-in-the-dark phosphor ceiling stars (glow soft green when bedroom light is off).
        let star_glow = house_life::ceiling_star_visibility(
            self.house_life.ceiling_star_charge,
            self.lights & LIGHT_BED != 0,
        );
        if star_glow > 0.005 {
            for (x, z, weight) in CEILING_STARS {
                scene.puffs.push(Puff {
                    kind: PuffKind::Point,
                    at: Vec3::new(x, 3.065, z) - eye,
                    size: 0.018 + 0.014 * weight,
                    color: Vec3::new(0.42, 1.0, 0.56),
                    alpha: (0.28 + 0.72 * star_glow).clamp(0.0, 1.0),
                    glow: (1.9 * star_glow * weight).max(0.02),
                    soft: 0.008,
                    ..Puff::default()
                });
            }
        }

        // 7. Neighbor 7 s motion-sensor security floodlight glare.
        let flood = self.house_life.floodlight_intensity.clamp(0.0, 1.0);
        if flood > 0.005 {
            let flood_dir = (Vec3::new(0.0, 0.5, -1.0) - NEIGHBOR_FLOODLIGHT_POS).direction_or(-Vec3::X);
            scene.lights.push(Light {
                id: named("neighbor_floodlight", 0),
                at: NEIGHBOR_FLOODLIGHT_POS - eye,
                color: Vec3::new(1.0, 0.94, 0.80),
                strength: 28.0 * flood,
                reach: 30.0,
                way: flood_dir,
                cone: 68.0 * DEG,
                shadows: false,
                air: 0.0,
                lens: 0.45,
                size: 0.25,
                even: 0.4,
            });
            scene.puffs.push(Puff {
                kind: PuffKind::Point,
                at: NEIGHBOR_FLOODLIGHT_POS - eye,
                size: 0.28,
                color: Vec3::new(1.0, 0.95, 0.82),
                alpha: 0.85 * flood,
                glow: 4.5 * flood,
                soft: 0.08,
                ..Puff::default()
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
    use telescope_shared::{
        house_life::FRIDGE_MAX_ANGLE_DEG,
        yard::{SHED_HEADLAMP, door_solid, layout},
    };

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
            // Hinged fridge door + 3 handle parts are always rendered; switch lip renders when highlighted.
            assert_eq!(scene.items.len(), 4 + usize::from(mode == 1));
            assert!(scene.items.iter().any(|it| it.id == named("fridge_door", 0)));
            let switch_item = scene.items.iter().find(|it| it.id == named("switch", 0));
            assert_eq!(switch_item.is_some(), mode == 1);
            if let Some(sw) = switch_item {
                assert_eq!(sw.highlight, SWITCH_RIM);
            }
            let architecture = BATCHES.len() + FIXTURES.len() + PLATES.len();
            let moving = DOORS.len() + DOOR_GLASS.len() + TOYS.len() + 2; // tonearm and fridge bins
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
    fn string_glass_and_shed_fill_follow_independent_switches() {
        let mut yard = Yard::default();
        yard.load(&mut Models::finished(&mut |_| MeshId::made(9)));
        yard.pack.more(&unpack()).unwrap();
        let mut card = NoCard::default();
        while yard.pack.take_one(&mut card).unwrap() {}
        let eye = Eye { at: Vec3::new(0., 1.65, 3.).wide(), turn: Quat::NONE, field_of_view: 1. };
        for mode in 0..=2 {
            for strings in [false, true] {
                yard.set_shed_mode(mode);
                yard.set_lights(if strings { LIGHT_STRINGS } else { 0 });
                let mut scene = Scene::empty(eye);
                yard.draw(&mut scene);
                let bulbs = scene.puffs.iter().filter(|p| p.size == 0.153);
                assert_eq!(bulbs.count(), if strings { 45 } else { 0 });
                let wire = yard.pack.mesh("filaments", 0.).unwrap();
                let filament = scene.bodies.iter().find(|b| b.mesh == wire).unwrap();
                assert_eq!(filament.glow > 0., strings);
                for i in 0..3 {
                    let fill = scene.lights.iter().find(|l| l.id == named("shed_bounce", i));
                    assert_eq!(fill.is_some(), mode == 1);
                    if let Some(light) = fill {
                        assert!(light.strength > 0. && light.color.x > 10. * light.color.y);
                    }
                }
            }
        }
    }

    #[test]
    fn pilots_and_both_porch_glasses_follow_the_switches() {
        let mut yard = Yard::default();
        yard.load(&mut Models::finished(&mut |_| MeshId::made(9)));
        let eye = Eye { at: Vec3::new(0., 1.65, -7.).wide(), turn: Quat::NONE, field_of_view: 1. };
        let draw = |yard: &mut Yard, seconds| {
            let mut scene = Scene::empty(eye);
            scene.seconds = seconds;
            yard.draw(&mut scene);
            scene.puffs
        };
        assert!(draw(&mut yard, 0.).is_empty());
        yard.pack.more(&unpack()).unwrap();
        let mut card = NoCard::default();
        while yard.pack.take_one(&mut card).unwrap() {}
        let world = |p: &Puff| p.at + eye.at.narrow();
        let initial = draw(&mut yard, 0.);
        assert_eq!(initial.len(), 3);
        for glass in SCONCES {
            assert!(initial.iter().any(|p| world(p).distance(glass) < 0.071 && p.glow > 0.));
        }
        for (i, switch) in SWITCHES.iter().enumerate() {
            yard.set_lights(0x7f ^ (1 << i));
            let mut previous = 0.;
            for seconds in [0., 0.06, 0.12] {
                let puffs = draw(&mut yard, i as f64 + 1. + seconds);
                assert_eq!(puffs.len(), if i == 0 { 2 } else { 4 });
                let dot = puffs.iter().find(|p| world(p).distance(switch.pos) < 0.03).unwrap();
                assert_eq!(dot.color, LOCATOR);
                assert_eq!(dot.kind, PuffKind::Point);
                assert_eq!(dot.size, 0.0025);
                assert!((world(dot) - switch.pos).dot(switch.normal) > 0.015);
                assert!(dot.glow > previous);
                previous = dot.glow;
            }
        }
        yard.set_lights(0);
        for (mode, color) in [(0, LOCATOR), (1, Vec3::new(1., 0.025, 0.05)), (2, Vec3::new(0.81, 0.90, 1.))] {
            yard.set_shed_mode(mode);
            let puffs = draw(&mut yard, 9. + f64::from(mode));
            assert_eq!(puffs.len(), 8);
            assert!(puffs.iter().all(|p| p.size == 0.0025 && p.glow > 0.));
            let shed = puffs.iter().find(|p| world(p).distance(SHED_SWITCH) < 0.04).unwrap();
            assert_eq!(shed.color, color);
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
            yard.house_life.fridge_open_t = amount;
            let mut scene = Scene::empty(eye);
            yard.draw(&mut scene);
            let body = |tag, index| scene.bodies.iter().find(|b| b.id == named(tag, index as u64)).unwrap();
            let bins = body("fridge_bins", 0);
            let fridge_swing = Quat::around(Vec3::Y, -(FRIDGE_MAX_ANGLE_DEG * amount) * DEG);
            let hinge_pin = FRIDGE_DOOR_HINGE - Vec3::X * 0.060;
            assert_eq!(bins.at, hinge_pin + fridge_swing.turn(Vec3::X * 0.060) - eye.at.narrow());
            assert_eq!(bins.turn, fridge_swing * IMPORT);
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
            if matches!(name, "fridge_bins" | "shelf_notes") {
                // Decorative contents fit entirely inside the empty bays.
                // Neither changes a shared collision volume.
                let (low, high) = if name == "fridge_bins" {
                    moving += 1;
                    (Vec3::new(-0.002, -0.53, 0.07), Vec3::new(0.109, 0.51, 0.808))
                } else {
                    seen += 1;
                    (Vec3::new(10.148, 0.2604, -1.56), Vec3::new(10.95, 0.65, 0.16))
                };
                for v in mesh.points.as_chunks::<POINT_BYTES>().0 {
                    let p = IMPORT.turn(Vec3::from_array(std::array::from_fn(|i| {
                        f32::from_le_bytes(v[i * 4..i * 4 + 4].try_into().unwrap())
                    })));
                    if name == "fridge_bins" && p.x > 0.05 {
                        let height = FRIDGE_DOOR_HINGE.y + p.y;
                        for shelf in [1.195, 1.476, 1.749] {
                            assert!((height - shelf).abs() > 0.022, "bin hits shelf at {p:?}");
                        }
                        // Sweeping the far corner past the opposite jamb
                        // takes it just beyond its closed Z coordinate.
                        assert!(p.x.hypot(p.z) < 0.827);
                    }
                    assert!(p.min(low) == low && p.max(high) == high, "{name} outside bay at {p:?}");
                }
                continue;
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
        assert_eq!(moving, TOYS.len() + 2);
        for (solid, edges) in volumes.iter().zip(touches) {
            assert!(
                edges.into_iter().all(|b| b),
                "oversized collider at {:?}, touched {edges:?}",
                solid.middle
            );
        }
    }

    #[test]
    fn fridge_door_bins_and_handle_clear_kitchen_north_wall_across_full_swing() {
        const MIN_CLEARANCE_M: f32 = 0.010;
        const {
            assert!(
                FRIDGE_MAX_ANGLE_DEG >= 72.0,
                "fridge door must open wide enough (>= 72 deg) to inspect interior"
            );
        }

        let parts = Arriving::default().more(&unpack()).unwrap();
        let Part::Contents(contents) = &parts[0] else { panic!("missing yard manifest") };

        // Measure the exact green kitchen north wall face (+Z side facing the kitchen) directly
        // from the packed `yard.pack` vertices at refrigerator door heights (y in 0.94..2.11 m).
        let mut wall_z = f32::NEG_INFINITY;
        let mut bin_vertices = Vec::new();
        for part in &parts {
            let Part::Level { shape, level: 0, mesh } = part else { continue };
            let name = contents.shapes[*shape].name.as_str();
            if name == "fridge_bins" {
                for v in mesh.points.as_chunks::<POINT_BYTES>().0 {
                    let raw = Vec3::from_array(std::array::from_fn(|i| {
                        f32::from_le_bytes(v[i * 4..i * 4 + 4].try_into().unwrap())
                    }));
                    bin_vertices.push(raw);
                }
            } else if matches!(name, "grounds" | "joinery" | "interior") {
                let pts = mesh.points.as_chunks::<POINT_BYTES>().0;
                let world_pt = |idx: u32| {
                    let v = &pts[idx as usize];
                    IMPORT.turn(Vec3::from_array(std::array::from_fn(|i| {
                        f32::from_le_bytes(v[i * 4..i * 4 + 4].try_into().unwrap())
                    })))
                };
                for tri in mesh.order.as_chunks::<3>().0 {
                    let a = world_pt(tri[0]);
                    let b = world_pt(tri[1]);
                    let c = world_pt(tri[2]);
                    let min_x = a.x.min(b.x).min(c.x);
                    let max_x = a.x.max(b.x).max(c.x);
                    let min_y = a.y.min(b.y).min(c.y);
                    let max_y = a.y.max(b.y).max(c.y);
                    let min_z = a.z.min(b.z).min(c.z);
                    let max_z = a.z.max(b.z).max(c.z);
                    // Kitchen north wall spans x in 2.46..6.24, full room height y in 0.36..3.08,
                    // with its celadon kitchen face at z = -13.940 (above the y <= 0.478 baseboard).
                    if max_x >= 4.5
                        && min_x <= 6.24
                        && max_y >= 0.94
                        && min_y <= 2.11
                        && min_z >= -14.08
                        && max_z <= -13.90
                    {
                        wall_z = wall_z.max(max_z);
                    }
                }
            }
        }
        assert!(!bin_vertices.is_empty(), "yard.pack must contain packed fridge_bins vertices");
        assert!(
            (wall_z - (-13.940)).abs() < 0.001,
            "expected kitchen north wall plane near z = -13.940 m, measured {wall_z:.6} m"
        );

        // Sanity-check that the legacy 95° swing around FRIDGE_DOOR_HINGE reproduces Visual Critic #34's
        // ~38.34 mm wall penetration on the packed `fridge_bins` mesh.
        let legacy_swing = Quat::around(Vec3::Y, -95.0 * DEG) * IMPORT;
        let legacy_min_z = bin_vertices
            .iter()
            .map(|&raw| (FRIDGE_DOOR_HINGE + legacy_swing.turn(raw)).z)
            .fold(f32::INFINITY, f32::min);
        let legacy_penetration_mm = (wall_z - legacy_min_z) * 1000.0;
        assert!(
            (legacy_penetration_mm - 38.340).abs() < 0.05,
            "expected legacy 95° bin penetration near 38.340 mm, measured {legacy_penetration_mm:.3} mm"
        );

        // Sweep the actual rendered `Yard::draw` output from closed (0.0) to full open (1.0).
        let mut yard = Yard::default();
        yard.load(&mut Models::finished(&mut |_| MeshId::made(9)));
        yard.pack.more(&unpack()).unwrap();
        let mut card = NoCard::default();
        while yard.pack.take_one(&mut card).unwrap() {}
        let eye = Eye { at: Vec3::new(4.8, 1.54, -13.4).wide(), turn: Quat::NONE, field_of_view: 1. };

        let mut worst_bins_clearance = f32::INFINITY;
        let mut worst_door_clearance = f32::INFINITY;
        let mut worst_handle_clearance = f32::INFINITY;

        for step in 0..=100 {
            let t = step as f32 / 100.0;
            yard.house_life.fridge_open_t = t;
            let mut scene = Scene::empty(eye);
            yard.draw(&mut scene);

            let bins = scene
                .bodies
                .iter()
                .find(|b| b.id == named("fridge_bins", 0))
                .expect("fridge_bins body must render");
            let bins_origin = bins.at + eye.at.narrow();
            for &raw in &bin_vertices {
                let world = bins_origin + bins.turn.turn(raw);
                let clearance = world.z - wall_z;
                worst_bins_clearance = worst_bins_clearance.min(clearance);
                assert!(
                    clearance >= MIN_CLEARANCE_M,
                    "fridge_bins penetrated/crowded kitchen wall at t={t:.2} ({:.2}°): clearance={:.3} mm",
                    t * FRIDGE_MAX_ANGLE_DEG,
                    clearance * 1000.0
                );
                // While any bin vertex is still inside the cabinet cavity (x > 5.610), verify it
                // clears both the north (-13.863) and south (-13.077) refrigerator jambs.
                if world.x > 5.610 {
                    assert!(
                        world.z > -13.863 && world.z < -13.077,
                        "fridge_bins hit cabinet jamb at t={t:.2}: world={world:?}"
                    );
                }
            }

            let min_item_z = |item: &Item| -> f32 {
                let center = item.at + eye.at.narrow();
                let half = item.size * 0.5;
                let mut min_z = f32::INFINITY;
                for sx in [-1.0_f32, 1.0] {
                    for sy in [-1.0_f32, 1.0] {
                        for sz in [-1.0_f32, 1.0] {
                            let corner =
                                center + item.turn.turn(Vec3::new(sx * half.x, sy * half.y, sz * half.z));
                            min_z = min_z.min(corner.z);
                        }
                    }
                }
                min_z
            };

            let door = scene
                .items
                .iter()
                .find(|it| it.id == named("fridge_door", 0))
                .expect("fridge_door item must render");
            let door_clearance = min_item_z(door) - wall_z;
            worst_door_clearance = worst_door_clearance.min(door_clearance);
            assert!(
                door_clearance >= MIN_CLEARANCE_M,
                "fridge_door casing crowded kitchen wall at t={t:.2} ({:.2}°): clearance={:.3} mm",
                t * FRIDGE_MAX_ANGLE_DEG,
                door_clearance * 1000.0
            );

            for idx in 0..3 {
                let handle = scene
                    .items
                    .iter()
                    .find(|it| it.id == named("fridge_handle", idx))
                    .expect("fridge_handle item must render");
                let handle_clearance = min_item_z(handle) - wall_z;
                worst_handle_clearance = worst_handle_clearance.min(handle_clearance);
                assert!(
                    handle_clearance >= MIN_CLEARANCE_M,
                    "fridge_handle[{idx}] crowded kitchen wall at t={t:.2} ({:.2}°): clearance={:.3} mm",
                    t * FRIDGE_MAX_ANGLE_DEG,
                    handle_clearance * 1000.0
                );
            }
        }

        println!(
            "wall_z={wall_z:.6} m | legacy_95_bins_penetration={legacy_penetration_mm:.3} mm | \
             max_angle={FRIDGE_MAX_ANGLE_DEG:.1}° clearances: door={:.3} mm, bins={:.3} mm, handle={:.3} mm",
            worst_door_clearance * 1000.0,
            worst_bins_clearance * 1000.0,
            worst_handle_clearance * 1000.0
        );
    }
}
