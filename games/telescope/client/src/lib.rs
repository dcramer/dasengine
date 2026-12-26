//! Telescope Simulator. Walk-in house, light-pollution & dark-adaptation loop,
//! free-form physical gear simulator, and optical eyepiece + focuser views.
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
    Aim, BEARING, FINE, Input, LEAVE, Observing, REMOVE, TargetInfo, Telescope, USE, WIDE, WorldTarget,
    house_state::{
        DOORS as HOUSE_DOORS, HouseDoors, HouseLights, HouseToys, SHED_SWITCH_INDEX, SWITCHES, TOY_COUNT,
    },
    inspect_target,
    items::{
        self, GearItem, ItemAction, PART_BIG_TUB_8, PART_COUNT, PART_DOB_BASE, PART_EYEPIECE_9,
        PART_EYEPIECE_32, PART_FINDER_850, STATE_CARRIED, STATE_FITTED, STATE_HOME, STATE_LOOSE,
    },
    sky::{Optic, SkyState},
};

const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Walk ahead or aim up", keys: &["KeyW", "ArrowUp"] },
    Action { name: "back", says: "Walk back or aim down", keys: &["KeyS", "ArrowDown"] },
    Action { name: "left", says: "Go left", keys: &["KeyA", "ArrowLeft"] },
    Action { name: "right", says: "Go right", keys: &["KeyD", "ArrowRight"] },
    Action { name: "use", says: "Use / pick up / fit", keys: &["KeyE"] },
    Action { name: "remove", says: "Take off / disassemble", keys: &["KeyX"] },
    Action { name: "wide", says: "Sight along the tube", keys: &["KeyV"] },
    Action { name: "leave", says: "Drop item / exit view", keys: &["KeyQ"] },
    Action { name: "fine", says: "Fine aim / microfocus", keys: &["ShiftLeft", "ShiftRight"] },
    Action { name: "chart", says: "Constellation lines", keys: &["KeyN"] },
    Action { name: "focus_in", says: "Focus in", keys: &["BracketLeft"] },
    Action { name: "focus_out", says: "Focus out", keys: &["BracketRight"] },
];

#[derive(Clone, Copy)]
struct PreviousAudio {
    lights_mask: u32,
    shed_mode: u32,
    door_bits: u32,
    view: u32,
    focus_mm: f32,
    gear_states: [u32; PART_COUNT],
    toys: HouseToys,
}

#[derive(Default)]
pub struct TelescopeView {
    left: f32,
    up: f32,
    focus: f32,
    catalogue: catalogue::Catalogue,
    foliage: foliage::Foliage,
    yard: yard::Yard,
    gear: gear::Gear,
    audio: audio::Soundscape,
    constellations: bool,
    before: f64,
    last_focus_sound: f64,
    previous: Option<PreviousAudio>,
}

impl TelescopeView {
    pub fn gear_pack(&self) -> Pack {
        self.gear.pack()
    }
}

fn short_name(kind: u32) -> &'static str {
    match kind {
        PART_DOB_BASE => "Dobsonian rocker base",
        PART_BIG_TUB_8 => "Big Tub 8",
        PART_FINDER_850 => "8×50 finder",
        PART_EYEPIECE_32 => "32 mm eyepiece",
        PART_EYEPIECE_9 => "9 mm eyepiece",
        _ => "equipment",
    }
}

fn fit_verb(kind: u32) -> &'static str {
    match kind {
        PART_BIG_TUB_8 => "fit",
        PART_FINDER_850 => "attach",
        _ => "insert",
    }
}

fn remove_phrase(kind: u32) -> String {
    match kind {
        PART_BIG_TUB_8 => "X lift Big Tub 8 off base".to_owned(),
        PART_FINDER_850 => "X take off 8×50 finder".to_owned(),
        PART_EYEPIECE_32 => "X take out 32 mm eyepiece".to_owned(),
        PART_EYEPIECE_9 => "X take out 9 mm eyepiece".to_owned(),
        _ => format!("X pick up {}", short_name(kind)),
    }
}

fn format_prompt(
    world: &World,
    lights: HouseLights,
    doors: &HouseDoors,
    toys: &HouseToys,
    target: TargetInfo,
) -> String {
    let kind_of = |e: Entity| world.get::<GearItem>(e).map_or(PART_DOB_BASE, |g| g.kind);

    if let Some(primary) = target.primary {
        match primary {
            WorldTarget::Switch(idx) => {
                if idx == SHED_SWITCH_INDEX {
                    return match lights.shed_mode {
                        2 => "E switch shed light to red".to_owned(),
                        1 => "E turn shed light off".to_owned(),
                        _ => "E turn shed light on".to_owned(),
                    };
                }
                if let Some(sw) = SWITCHES.get(idx as usize) {
                    let verb = if lights.is_on(sw.bit) { "turn off" } else { "turn on" };
                    return format!("E {verb} {}", sw.label);
                }
            }
            WorldTarget::Door(idx) => {
                if let Some(door) = HOUSE_DOORS.get(idx) {
                    let verb = if doors.is_target_open(idx) { "close" } else { "open" };
                    return format!("E {verb} {}", door.name);
                }
            }
            WorldTarget::Toy(idx) => {
                let text = match idx {
                    0 => {
                        if toys.vinyl_playing {
                            "E stop the record"
                        } else {
                            "E play the record"
                        }
                    }
                    1 => "E ring the bell",
                    2 => "E jingle the keys",
                    3 => "E grind the coffee mill",
                    4 => "E wind the kitchen timer",
                    5 => {
                        if toys.tin_open {
                            "E close the biscuit tin"
                        } else {
                            "E open the biscuit tin"
                        }
                    }
                    _ => "E trigger the cuckoo clock",
                };
                return text.to_owned();
            }
            WorldTarget::Item(action) => match action {
                ItemAction::PickUp(e) => {
                    return format!("E pick up {}", short_name(kind_of(e)));
                }
                ItemAction::PutHome(e) => {
                    return format!("E put {} back · Q drop", short_name(kind_of(e)));
                }
                ItemAction::PlaceBase { item, .. } => {
                    return format!("E set down {} · Q drop", short_name(kind_of(item)));
                }
                ItemAction::Fit { item, .. } => {
                    let kind = kind_of(item);
                    return format!("E {} {} · Q drop", fit_verb(kind), short_name(kind));
                }
                ItemAction::Observe(_) => {
                    if let Some(ItemAction::Remove(sub)) = target.secondary {
                        return format!("E look through telescope · {}", remove_phrase(kind_of(sub)));
                    }
                    return "E look through telescope".to_owned();
                }
                ItemAction::Remove(e) => return remove_phrase(kind_of(e)),
                ItemAction::Drop(e) => return format!("Q drop {}", short_name(kind_of(e))),
            },
        }
    }

    if let Some(ItemAction::Remove(sub)) = target.secondary {
        return remove_phrase(kind_of(sub));
    }
    if let Some(ItemAction::Drop(held)) = target.drop {
        return format!("Q drop {}", short_name(kind_of(held)));
    }
    String::new()
}

fn gear_states_array(world: &World) -> [u32; PART_COUNT] {
    let mut states = [STATE_HOME; PART_COUNT];
    for (_, g) in world.view::<&GearItem>() {
        if (g.kind as usize) < PART_COUNT {
            states[g.kind as usize] = g.state;
        }
    }
    states
}

fn bearing_for_observer(world: &World) -> Vec3 {
    let tube = world
        .only::<Observing>()
        .and_then(|root| world.get::<Observing>(root))
        .map(|obs| obs.tube)
        .filter(|e| !e.is_none())
        .or_else(|| items::find_kind(world, PART_BIG_TUB_8));
    if let Some(tube_e) = tube {
        if let Some(tube_gear) = world.get::<GearItem>(tube_e)
            && !tube_gear.parent.is_none()
            && let Some(base_spot) = world.get::<Spot>(tube_gear.parent)
        {
            return base_spot.at.narrow() + Vec3::Y * items::BEARING_HEIGHT;
        }
        if let Some(spot) = world.get::<Spot>(tube_e) {
            return spot.at.narrow();
        }
    }
    BEARING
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
        let view = world.get_or_default::<Aim>(me).view;
        let gain = if controls.is_down("fine") && view != 0 { 0.16 } else { 1.0 };
        self.left += controls.turn().0 * gain;
        self.up += controls.turn().1 * gain;
        if view == 2 && controls.wheel != 0.0 {
            self.focus += controls.wheel * 0.5;
        }
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        let key_focus = controls.axis("focus_out", "focus_in") * 0.25;
        Input {
            right: controls.axis("right", "left"),
            ahead: controls.axis("ahead", "back"),
            look_left: std::mem::take(&mut self.left),
            look_up: std::mem::take(&mut self.up),
            buttons: controls.buttons(&[
                ("use", USE),
                ("leave", LEAVE),
                ("wide", WIDE),
                ("fine", FINE),
                ("remove", REMOVE),
            ]),
            focus_delta: std::mem::take(&mut self.focus) + key_focus,
        }
    }

    fn camera(&self, session: &Session<Telescope>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let mut aim = world.get_or_default::<Aim>(me);
        let optic = aim.optic();
        let spot = if aim.view == 0 {
            eyes_after(&body, world.get::<Walker>(me)?, world.get::<Legs>(me)?, self.left, self.up)
        } else {
            aim.nudge(-self.left, self.up);
            let tube = aim.tube();
            let bearing = bearing_for_observer(world);
            Spot { at: (bearing + tube.forward() * 0.59).wide(), turn: optic.turn(tube), place: body.place }
        };
        Some(Camera { spot, field_of_view: optic.fov() })
    }

    fn show(&mut self, session: &Session<Telescope>, now: f64, scene: &mut Scene, page: &mut Page) {
        let (world, me) = (&session.world, session.me);
        let Some(root) = world.only::<HouseLights>() else { return };
        let lights = world.get_or_default::<HouseLights>(root);
        let doors = world.get_or_default::<HouseDoors>(root);
        let toys = world.get_or_default::<HouseToys>(root);
        let aim = world.get_or_default::<Aim>(me);
        let optic = aim.optic();
        let target = if aim.view == 0 { inspect_target(world, me) } else { TargetInfo::default() };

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
                    light.air = 0.;
                    light.size = light.reach * 0.24;
                } else {
                    light.size = 0.12;
                }
            }
        } else {
            scene.air.haze = 0.;
            scene.look.adapts = 0.5;
            scene.look.darkest = 0.05;
        }

        let lamps = lights.stray_lamps(doors.shed_closed());
        let sky = SkyState::at(f64::from(lights.elapsed), lamps, lights.adapt);
        let until_dawn = (9 * 60 + 34_u32).saturating_sub((lights.elapsed.max(0.0) / 60.0) as u32);

        let highlight_switch = match target.primary {
            Some(WorldTarget::Switch(idx)) => Some(idx),
            _ => None,
        };
        let highlight_door = match target.primary {
            Some(WorldTarget::Door(idx)) => Some(idx),
            _ => None,
        };
        let highlight_toy = match target.primary {
            Some(WorldTarget::Toy(idx)) => Some(idx),
            _ => None,
        };

        self.yard.set_lights(lights.mask);
        self.yard.set_shed_mode(lights.shed_mode);
        self.yard.set_countdown(until_dawn);
        self.yard.set_highlight_switch(highlight_switch);
        self.yard.set_doors(doors.open_array(), highlight_door);
        self.yard.set_toys(toys.poses(), highlight_toy);
        self.yard.draw(scene);
        self.foliage.draw(scene);

        let ep_kind = if aim.eyepiece == PART_EYEPIECE_9 { PART_EYEPIECE_9 } else { PART_EYEPIECE_32 };
        let defocus = if aim.view == 2 { items::defocus_arcsec(ep_kind, aim.focus_mm) } else { 0.0 };
        scene.look.blur = if aim.view == 2 && defocus > 0.5 {
            let fov_arcsec = optic.fov() * (180.0 / std::f32::consts::PI) * 3600.0;
            (0.5 * defocus / fov_arcsec.max(1.0)).clamp(0.0, 0.045)
        } else {
            0.0
        };
        self.catalogue.draw_at(scene, optic, &sky, self.constellations, defocus);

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
        self.audio.update(page, body_pos, speed, grounded, lights.shed_mode == 2, dt);

        let gear_states = gear_states_array(world);
        if let Some(prev) = self.previous {
            let flipped_lights = prev.lights_mask ^ lights.mask;
            if flipped_lights != 0 {
                let turned_on = (lights.mask & flipped_lights) != 0;
                self.audio.on_switch(page, turned_on, false);
            }
            if lights.shed_mode != prev.shed_mode {
                self.audio.on_switch(page, lights.shed_mode != 0, true);
            }
            let flipped_doors = prev.door_bits ^ doors.target_bits;
            if flipped_doors != 0 {
                let opened = (doors.target_bits & flipped_doors) != 0;
                self.audio.on_door(page, opened);
            }
            if aim.view != prev.view {
                self.audio.on_optic_switch(page);
            }
            if aim.view == 2
                && (aim.focus_mm - prev.focus_mm).abs() > 0.02
                && now - self.last_focus_sound >= 0.12
            {
                self.audio.on_focus(page);
                self.last_focus_sound = now;
            }
            for kind in 0..PART_COUNT {
                let before = prev.gear_states[kind];
                let after = gear_states[kind];
                if before != after {
                    let heavy = items::spec(kind as u32).two_handed;
                    match (before, after) {
                        (_, STATE_CARRIED) => self.audio.on_lift(page, heavy),
                        (STATE_CARRIED, STATE_FITTED | STATE_HOME) => self.audio.on_fit(page, heavy),
                        (STATE_CARRIED, STATE_LOOSE) => self.audio.on_drop(page, heavy),
                        _ => {}
                    }
                }
            }
            let toy_triggered = [
                toys.vinyl_playing != prev.toys.vinyl_playing,
                toys.bell_t > prev.toys.bell_t + 0.05,
                toys.keys_t > prev.toys.keys_t + 0.05,
                toys.mill_t > prev.toys.mill_t + 0.05,
                toys.timer_t > prev.toys.timer_t + 0.05,
                toys.tin_open != prev.toys.tin_open,
                toys.cuckoo_t > prev.toys.cuckoo_t + 0.05,
            ];
            for (idx, fired) in toy_triggered.into_iter().enumerate().take(TOY_COUNT) {
                if fired {
                    self.audio.on_toy(page, idx);
                }
            }
        }
        self.previous = Some(PreviousAudio {
            lights_mask: lights.mask,
            shed_mode: lights.shed_mode,
            door_bits: doors.target_bits,
            view: aim.view,
            focus_mm: aim.focus_mm,
            gear_states,
            toys,
        });

        if aim.view != 0 {
            page.set("prompt", "");
            page.show("prompt_low", false);
            page.show("prompt_top", false);
            let focus_status = if defocus <= 1.5 { "in focus" } else { "out of focus" };
            let hint = match optic {
                Optic::Eye => "1× · WASD aim · Shift fine · E optic · N lines · Q exit".to_owned(),
                Optic::Finder => {
                    "8×50 · WASD aim · Shift fine · E eyepiece · V sight · N lines · Q exit".to_owned()
                }
                Optic::Plossl => format!(
                    "32 mm (37.5×) · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · E finder · V sight · N lines · Q exit",
                    aim.focus_mm
                ),
                Optic::Plossl9 => format!(
                    "9 mm (133×) · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · E finder · V sight · N lines · Q exit",
                    aim.focus_mm
                ),
            };
            page.set("hint", hint);
            return;
        }

        self.gear.draw_items(session, now, dt, scene, target);
        let prompt = format_prompt(world, lights, &doors, &toys, target);
        let top_prompt = walker.pitch < -0.30;
        page.show("prompt_low", !prompt.is_empty() && !top_prompt);
        page.show("prompt_top", !prompt.is_empty() && top_prompt);
        page.set("prompt", prompt);
        page.set("hint", "WASD walk · Mouse look · E use · X remove · Q drop · N sky lines");
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(TelescopeView);
