//! What the gallery looks like, and how visitors move.

mod living;

use das_client::{Action, Bursts, Camera, Controls, Heard, Loaded, Models, Page, Session, View};
use das_ears::Ears;
use das_entity::{Entity, World};
use das_figures::{Act, Build, Figures, Now};
use das_ground::Lands;
use das_ground_view::GroundView;
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Walker, eyes_after};
use das_nature::{Nature, Outdoors};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Body, Jet, MeshId, Pack, Packed, Scene};
use gallery_shared::{Exhibit, Gallery, Guest, Input, LAND, Vent, button, exhibit};

/// Meshes of the ground are numbered from here, away from those of models.
const GROUND_MESHES: u32 = 1 << 24;
/// How much of what is outside comes through the glass.
const THROUGH_GLASS: f32 = 0.22;
/// Radians that the exhibits turn in a second.
const TURNS: f64 = 0.12;
/// The file and the shape of each exhibit. Those without a shape are in [`living`].
const SHAPES: [(&str, &str); exhibit::NAMES.len()] = [
    ("people", "suit"),
    ("brood", "skitter"),
    ("brood", "spitter"),
    ("brood", "brute"),
    ("wardens", "warden"),
    ("lowlight", "rifle"),
    ("people", ""),
    ("animals", "grazer"),
    ("station", "core"),
    ("station", "turret"),
    ("station", "pump"),
    ("nest", "heart"),
    ("nest", "spiker"),
    ("lowlight", "shotgun"),
    ("people", ""),
    ("ship", "engine"),
    ("ship", "helm"),
];

const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Walk ahead", keys: &["KeyW", "StickUp"] },
    Action { name: "back", says: "Walk back", keys: &["KeyS", "StickDown"] },
    Action { name: "left", says: "Walk left", keys: &["KeyA", "StickLeft"] },
    Action { name: "right", says: "Walk right", keys: &["KeyD", "StickRight"] },
    Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
    Action { name: "run", says: "Run", keys: &["ShiftLeft", "LeftStick"] },
];

/// What is there once the page has started.
struct Kit {
    shapes: Vec<(Pack, &'static str)>,
    suit: Loaded,
    build: Build,
    living: living::Living,
}

pub struct GalleryView {
    left: f32,
    up: f32,
    kit: Option<Kit>,
    figures: Figures,
    specks: Bursts,
    ground: GroundView,
    ears: Ears,
    nature: Nature,
    before: f64,
}

/// No thing of the world has this number.
const HALL_AIR: u32 = u32::MAX;

impl Default for GalleryView {
    fn default() -> Self {
        Self {
            left: 0.0,
            up: 0.0,
            kit: None,
            figures: Figures::default(),
            specks: Bursts::default(),
            ground: GroundView::new(GROUND_MESHES),
            ears: Ears::default(),
            nature: Nature::default(),
            before: 0.0,
        }
    }
}

impl View for GalleryView {
    type Game = Gallery;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        let shapes = SHAPES.map(|(file, shape)| (models.pack(file), shape)).to_vec();
        let mut suit = models.add(include_str!("../../../farreach/client/models/suit.model"))?;
        suit.wear(&shapes[0].0, "suit");
        let build = Build::new(&suit.model)?;
        self.ground.use_pack(models.pack("nature"));
        self.ground.read_looks(LAND)?;
        page.load_clips("gallery");
        page.load_sounds(das_nature::SOUNDS)?;
        page.load_sounds(include_str!("../sounds/gallery.sounds"))?;
        self.kit = Some(Kit { shapes, suit, build, living: living::Living::load(models)? });
        Ok(())
    }

    fn look(&mut self, controls: &Controls, _: &World, _: Entity) {
        self.left += controls.turn().0;
        self.up += controls.turn().1;
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        Input {
            right: controls.axis("right", "left"),
            ahead: controls.axis("ahead", "back"),
            look_left: std::mem::take(&mut self.left),
            look_up: std::mem::take(&mut self.up),
            buttons: controls.buttons(&[("jump", button::JUMP), ("run", button::RUN)]),
        }
    }

    fn camera(&self, session: &Session<Gallery>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        Some(Camera { spot: eyes_after(&body, &walker, &legs, self.left, self.up), field_of_view: 1.15 })
    }

    fn help(order: &[u8]) -> Result<Packed, String> {
        das_ground_view::help(order)
    }

    fn made(&mut self, mesh: MeshId, made: &Packed) {
        self.ground.made(mesh, made);
    }

    fn show(&mut self, session: &Session<Gallery>, now: f64, scene: &mut Scene, page: &mut Page) {
        let Some(Camera { spot: eye, .. }) = self.looks_from(session, now) else { return };
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        self.before = now;
        if let Some(lands) = session.world.derived_before::<Lands>() {
            self.ground.show(&lands, |land| session.eye_in(&eye, land, now), scene);
            for (land, shell) in lands.all() {
                let outdoors =
                    Outdoors { looks: eye.turn, sun: scene.sky.sun, rain: 0.0, open: THROUGH_GLASS };
                self.nature.listen(shell, session.eye_in(&eye, land, now), &outdoors, now, page);
            }
        }
        let solid = What::layers(layer::SOLID);
        let space = session.world.derived_before::<Space>();
        if let Some(space) = &space {
            page.room(self.ears.listen(&session.world, space, &eye, now, solid));
        }
        page.keep_playing(HALL_AIR, "hall_air", Heard { loud: 0.7, ..Heard::from(Vec3::Y * 6.0) });
        let ears = self.ears.clone();
        let from = |at: DVec3, loud: f32| ears.heard(&session.world, space.as_deref(), &eye, at, loud, solid);
        let Some(kit) = &mut self.kit else { return };

        let mut nearest = (5.5, "");
        let ahead = eye.turn.forward();
        let turned = (now * TURNS).rem_euclid(std::f64::consts::TAU) as f32;
        for (who, shown, at, turn) in session.seen::<Exhibit>(&eye, now) {
            let Some((pack, shape)) = kit.shapes.get(shown.kind as usize) else { continue };
            let far = (at + Vec3::Y).length();
            if far < nearest.0 && (at + Vec3::Y).direction_or(ahead).dot(ahead) > 0.75 {
                nearest = (far, exhibit::NAMES[shown.kind as usize].0);
            }
            if shape.is_empty() {
                kit.living.show(session, (who, shown), at, now, seconds, scene);
                continue;
            }
            if far < 9.0 {
                // From the foot of its stand.
                page.keep_playing(who.to_bits() as u32, "turntable", from(eye.at + at.wide(), 0.8));
            }
            let Some(mesh) = pack.mesh(shape, far) else { continue };
            let turn = turn * Quat::around(Vec3::Y, turned + shown.kind as f32 * 1.3);
            let scale = Vec3::new(shown.size, shown.size, shown.size);
            scene.bodies.push(Body {
                id: who.to_bits(),
                mesh,
                at,
                turn,
                scale,
                glow: 0.5,
                ..Body::default()
            });
        }
        page.set("sign", nearest.1.to_owned());

        for (who, _, at, _) in session.seen::<Vent>(&eye, now) {
            page.keep_playing(who.to_bits() as u32, "embers", from(eye.at + at.wide(), 0.9));
            scene.jets.push(Jet {
                id: who.to_bits(),
                kind: self.specks.kind("embers").clone(),
                at,
                way: Vec3::Y,
                moves: Vec3::ZERO,
                pull: Vec3::new(0.0, -9.81, 0.0),
                power: 1.0,
            });
        }
        visitors(kit, &mut self.figures, session, &eye, now, seconds, scene);
        for (who, ..) in session.seen::<Guest>(&eye, now) {
            let speed = session.world.get_or_default::<Walker>(who).velocity.length();
            for foot in self.figures.steps(who) {
                let loud = 0.6 + 0.8 * (speed / 6.0).clamp(0.0, 1.0);
                // Our own are below us, and not at one ear.
                let own = Heard { loud: loud * 0.7, ..Heard::from(Vec3::new(0.0, -1.6, 0.0)) };
                page.play("step_hall", if who == session.me { own } else { from(foot, loud) });
            }
        }
        self.figures.forget(seconds);
    }
}

/// Everybody in the hall. Your own body is only in mirrors and shadows.
fn visitors(
    kit: &Kit,
    figures: &mut Figures,
    session: &Session<Gallery>,
    eye: &Spot,
    now: f64,
    seconds: f32,
    scene: &mut Scene,
) {
    let world = &session.world;
    let space = world.derived_before::<Space>();
    for (who, visitor, at, turn) in session.seen::<Guest>(eye, now) {
        let Some(spot) = session.shown(who, now) else { continue };
        let ground = |from: DVec3, to: DVec3| {
            let start = Spot { at: from, place: spot.place, turn: Quat::NONE };
            let way = (to - from).narrow();
            let hit = space.as_ref()?.ray(world, &start, way, What::layers(layer::SOLID).but(who))?;
            Some((from + (way * hit.part).wide(), hit.normal))
        };
        let walker = world.get_or_default::<Walker>(who);
        let bones = figures.show(&kit.build, who, &Now { spot, walker, act: Act::Free }, seconds, ground);
        let turn = turn * spot.turn.inverse() * figures.turn(who).unwrap_or(spot.turn);
        let hidden = who == session.me;
        let body = Body { id: who.to_bits(), at, turn, tint: visitor.color, hidden, ..Body::default() };
        kit.suit.show(scene, body, bones);
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(GalleryView);
