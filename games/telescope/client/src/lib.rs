//! Telescope Simulator. A single projection for the yard and all three views along the tube.
mod audio;
mod catalogue;
mod foliage;
mod gear;
mod grips;
mod yard;

use das_client::{Action, Camera, Controls, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_math::{Vec3, tan};
use das_movement::{Legs, Walker, eyes_after};
use das_place::Spot;
use das_render::{Pack, Scene};
use telescope_shared::{
    Action as Use, Aim, BEARING, FINE, Input, LEAVE, Rig, SkyClock, Telescope, USE, WIDE, handling,
    sky::{Optic, SkyState},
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
    Action { name: "chart", says: "Constellation lines", keys: &["KeyN"] },
];

#[derive(Default)]
pub struct TelescopeView {
    left: f32,
    up: f32,
    catalogue: catalogue::Catalogue,
    foliage: foliage::Foliage,
    yard: yard::Yard,
    gear: gear::Gear,
    audio: audio::Soundscape,
    constellations: bool,
    before: f64,
    previous: Option<(u32, u32, u32, u32)>,
}

impl TelescopeView {
    pub fn gear_pack(&self) -> Pack {
        self.gear.pack()
    }
}

impl View for TelescopeView {
    type Game = Telescope;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        self.catalogue.load(models);
        self.foliage.load(models);
        self.yard.load(models);
        self.gear.load(models);
        self.audio.start(page)
    }

    fn look(&mut self, controls: &Controls, world: &World, me: Entity) {
        if controls.struck.contains("chart") {
            self.constellations = !self.constellations;
        }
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
        let clock = world.get_or_default::<SkyClock>(base);
        let aim = world.get_or_default::<Aim>(me);
        let optic = aim.optic();
        let target = if aim.view == 0 { rig.action(world, me) } else { None };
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
        let lamps = if clock.shed_mode == 2 { 0.35 } else { 0.10 };
        let sky = SkyState::at(f64::from(clock.elapsed), lamps, clock.adapt);
        let until_dawn = (9 * 60 + 34_u32).saturating_sub((clock.elapsed.max(0.0) / 60.0) as u32);
        self.yard.set_shed_mode(clock.shed_mode);
        self.yard.set_countdown(until_dawn);
        self.yard.set_highlight(target == Some(Use::SwitchShed));
        self.yard.draw(scene);
        self.foliage.draw(scene);
        self.catalogue.draw_at(scene, optic, &sky, self.constellations);
        page.show("dot", optic == Optic::Eye);
        page.show("sight", aim.view == 3);
        page.show("finder", optic == Optic::Finder);
        page.show("stop", optic != Optic::Eye);
        if optic != Optic::Eye {
            let diameter = 100.0 * tan(optic.field() / 2.0) / tan(optic.fov() / 2.0);
            page.set("diameter", format!("{diameter:.4}vh"));
            scene.look.contrast = 1.0;
            scene.look.adapts = 0.0;
            scene.look.even = 0.0;
            scene.look.corners = 0.0;
            scene.look.sharpness = 0.0;
            scene.sky.strength *= 0.22;
        } else {
            page.set("diameter", "");
        }
        let dt = (now - self.before).clamp(0.0, 0.1) as f32;
        self.before = now;
        let body_pos = world.get_or_default::<Spot>(me).at.narrow();
        let walker = world.get_or_default::<Walker>(me);
        let speed = if aim.view == 0 { walker.velocity.along_plane(Vec3::Y).length() } else { 0.0 };
        let grounded = aim.view == 0 && walker.air_time < 0.1;
        self.audio.update(page, body_pos, speed, grounded, clock.shed_mode == 2, dt);
        let state = (rig.phase, rig.fitted, clock.shed_mode, aim.view);
        if let Some((prev_phase, prev_fitted, prev_mode, prev_view)) = self.previous {
            if rig.phase == handling::LIFT && prev_phase != handling::LIFT {
                self.audio.on_lift(page, rig.fitted == 0);
            }
            if (rig.phase == handling::FIT && prev_phase != handling::FIT)
                || (rig.fitted > prev_fitted && prev_phase != handling::FIT)
            {
                self.audio.on_fit(page, prev_fitted == 0);
            }
            if clock.shed_mode != prev_mode {
                self.audio.on_switch(page, clock.shed_mode != 0, true);
            }
            if aim.view != prev_view {
                self.audio.on_optic_switch(page);
            }
        }
        self.previous = Some(state);
        if aim.view != 0 {
            page.set("prompt", "");
            page.set(
                "hint",
                match optic {
                    Optic::Eye => "1×   ·   WASD aim   Shift fine   E finder   N lines   Q exit",
                    Optic::Finder => "8×50   ·   WASD aim   Shift fine   E eyepiece   V sight   Q exit",
                    Optic::Plossl => "32 mm   ·   WASD aim   Shift fine   E finder   V sight   Q exit",
                },
            );
            return;
        }
        self.gear.draw(session, now, dt, scene, rig, target);
        let prompt = match target {
            Some(Use::Observe) => "look through the finder",
            Some(Use::Lift) => {
                ["lift the Big Tub 8", "pick up the 8×50 finder", "pick up the 32 mm eyepiece"]
                    [rig.fitted as usize]
            }
            Some(Use::Fit) => {
                ["fit the tube", "attach the finder", "insert the eyepiece"][rig.fitted as usize]
            }
            Some(Use::SwitchShed) => match clock.shed_mode {
                2 => "switch shed light to red",
                1 => "turn shed light off",
                _ => "turn shed light on",
            },
            None => "",
        };
        page.set("prompt", prompt);
        let hint = if rig.carrier == me && rig.busy() {
            ""
        } else {
            "WASD walk   ·   Mouse look   ·   E use   ·   N sky lines"
        };
        page.set("hint", hint);
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(TelescopeView);
