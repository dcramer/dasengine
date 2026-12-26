//! Telescope Simulator. A single projection for the yard and all three views along the tube.
mod catalogue;
mod gear;
mod grips;
mod yard;

use das_client::{Action, Camera, Controls, Heard, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_math::tan;
use das_movement::{Legs, Walker, eyes_after};
use das_place::Spot;
use das_render::Scene;
use telescope_shared::{
    Action as Use, Aim, BEARING, FINE, Input, LEAVE, Rig, Telescope, USE, WIDE, sky::Optic,
};

const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Walk ahead or aim up", keys: &["KeyW", "ArrowUp"] },
    Action { name: "back", says: "Walk back or aim down", keys: &["KeyS", "ArrowDown"] },
    Action { name: "left", says: "Go left", keys: &["KeyA", "ArrowLeft"] },
    Action { name: "right", says: "Go right", keys: &["KeyD", "ArrowRight"] },
    Action { name: "use", says: "Use", keys: &["KeyE"] },
    Action { name: "wide", says: "Sight along the tube", keys: &["KeyV"] },
    Action { name: "leave", says: "Step away", keys: &["KeyQ"] },
    Action { name: "fine", says: "Fine aim", keys: &["ShiftLeft", "ShiftRight"] },
];

#[derive(Default)]
pub struct TelescopeView {
    left: f32,
    up: f32,
    catalogue: catalogue::Catalogue,
    yard: yard::Yard,
    gear: gear::Gear,
    before: f64,
    walked: f32,
}

impl View for TelescopeView {
    type Game = Telescope;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        self.catalogue.load(models);
        self.gear.load(models);
        page.load_sounds(include_str!("../sounds/telescope.sounds"))
    }

    fn look(&mut self, controls: &Controls, world: &World, me: Entity) {
        let gain =
            if controls.is_down("fine") && world.get_or_default::<Aim>(me).view != 0 { 0.16 } else { 1.0 };
        self.left += controls.turn().0 * gain;
        self.up += controls.turn().1 * gain;
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        Input {
            right: controls.axis("right", "left"),
            ahead: controls.axis("ahead", "back"),
            look_left: std::mem::take(&mut self.left),
            look_up: std::mem::take(&mut self.up),
            buttons: controls.buttons(&[("use", USE), ("leave", LEAVE), ("wide", WIDE), ("fine", FINE)]),
        }
    }

    fn camera(&self, session: &Session<Telescope>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let mut aim = world.get_or_default::<Aim>(me);
        let optic = aim.optic();
        let spot = if aim.view == 0 {
            let rig = world.get::<Rig>(world.only::<Rig>()?)?;
            let working = rig.carrier == me && rig.busy();
            let (left, up) = if working { (0., 0.) } else { (self.left, self.up) };
            let mut eye = eyes_after(&body, world.get::<Walker>(me)?, world.get::<Legs>(me)?, left, up);
            if working {
                gear::lean(&mut eye, *rig, session, now);
            }
            eye
        } else {
            aim.nudge(-self.left, self.up);
            let tube = aim.tube();
            Spot { at: (BEARING + tube.forward() * 0.59).wide(), turn: optic.turn(tube), place: body.place }
        };
        Some(Camera { spot, field_of_view: optic.fov() })
    }

    fn show(&mut self, session: &Session<Telescope>, now: f64, scene: &mut Scene, page: &mut Page) {
        let (world, me) = (&session.world, session.me);
        let Some(base) = world.only::<Rig>() else { return };
        let rig = world.get_or_default::<Rig>(base);
        let aim = world.get_or_default::<Aim>(me);
        let optic = aim.optic();
        scene.look.trace = 0.0;
        scene.look.grain = 0.0;
        scene.look.glow = 0.025;
        scene.look.corners = 0.16;
        if aim.view == 0 {
            // Keep detail in the hand and rocker shadows when facing a lit doorway.
            scene.look.contrast = 1.07;
            scene.look.even = 0.25;
            scene.look.glow = 0.045;
            for light in &mut scene.lights {
                if light.reach > 12. {
                    // Far lights stand in for moon and sky. Scattering around
                    // these local sources would draw an extra moon in the air.
                    light.air = 0.;
                    // Bound near-field falloff for the two broad sky sources.
                    light.size = light.reach * 0.24;
                } else {
                    light.size = 0.12;
                }
            }
        } else {
            // The celestial catalogue already accounts for extinction.
            scene.air.haze = 0.;
            scene.look.adapts = 0.5;
            scene.look.darkest = 0.05;
        }
        self.yard.draw(scene);
        self.catalogue.draw(scene, optic);
        page.show("dot", optic == Optic::Eye);
        page.show("finder", optic == Optic::Finder);
        page.show("stop", optic != Optic::Eye);
        if optic != Optic::Eye {
            let diameter = 100.0 * tan(optic.field() / 2.0) / tan(optic.fov() / 2.0);
            page.set("diameter", format!("{diameter:.4}vh"));
            scene.look.adapts = 0.0;
            scene.look.even = 0.0;
            scene.look.corners = 0.0;
            scene.look.sharpness = 0.0;
            scene.sky.strength *= 0.22;
        }
        page.keep_playing(1, "wind", Heard::default());
        let dt = (now - self.before).clamp(0.0, 0.1) as f32;
        self.before = now;
        if aim.view != 0 {
            page.set("prompt", "");
            page.set(
                "hint",
                match optic {
                    Optic::Eye => "1×   ·   WASD aim    E finder    Q step away",
                    Optic::Finder => {
                        "8×50   ·   WASD aim    Shift fine    E eyepiece    V sight    Q step away"
                    }
                    Optic::Plossl => {
                        "32 mm   ·   WASD aim    Shift fine    E finder    V sight    Q step away"
                    }
                },
            );
            return;
        }
        self.gear.draw(session, now, dt, scene, rig);
        let walker = world.get_or_default::<Walker>(me);
        if walker.air_time < 0.1 {
            self.walked += walker.velocity.length() * dt;
        }
        if self.walked > 1.35 {
            self.walked = 0.0;
            page.play("step", Heard::default());
        }
        let prompt = match rig.action(world, me) {
            Some(Use::Observe) => "Press E to look through the finder",
            Some(Use::Lift) => [
                "Press E to lift the Big Tub 8",
                "Press E to pick up the 8×50 finder",
                "Press E to pick up the 32 mm eyepiece",
            ][rig.fitted as usize],
            Some(Use::Fit) => {
                ["Press E to fit the tube", "Press E to attach the finder", "Press E to insert the eyepiece"]
                    [rig.fitted as usize]
            }
            None => "",
        };
        page.set("prompt", prompt);
        let hint = if rig.carrier == me && rig.busy() {
            ""
        } else if rig.carrier == me {
            "WASD walk   ·   Fit to the mount on the patio"
        } else if !rig.carrier.is_none() || !rig.observer.is_none() {
            "WASD walk   ·   Telescope in use"
        } else {
            match rig.fitted {
                0 => "WASD walk   ·   Mouse look   ·   Tube in the shed",
                1 => "WASD walk   ·   Finder in the red-lit case",
                2 => "WASD walk   ·   Eyepiece in the red-lit case",
                _ => "WASD walk   ·   E use telescope",
            }
        };
        page.set("hint", hint);
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(TelescopeView);
