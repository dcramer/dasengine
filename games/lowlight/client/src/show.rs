//! Turns what the world says into a picture and into sound.

use crate::{
    LowlightView,
    figures::{Ground, Now, blow},
    hands::Moves,
    kit::Kit,
};
use das_calls::Said;
use das_client::{Heard, Page, Session};
use das_combat::{Aim, Arms, Fired, Health, Impact, Projectile, path_of, weapon};
use das_doors::{Door, Leaf};
use das_effects::{Effects, RED};
use das_entity::{Entity, World};
use das_game::{Lamp, material};
use das_incidents::Incident;
use das_math::{DVec3, Quat, Random, Vec3, sin};
use das_motion::Pose;
use das_movement::{Legs, Walker};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Body, Item, Light, Mark, MarkKind, Scene};
use lowlight_shared::{
    BROOD, Blast, Building, Cocoon, Fell, InRoom, Lowlight, Match, Note, Player, WARDENS, Weld, Well,
    failure::{self, Power},
    kinds,
    litter::{Danger, Hazard},
    map,
    mishaps::{CLOUD, Mishap},
    note, side_of,
};

const WHITE: Vec3 = Vec3::new(1.0, 1.0, 1.0);
/// Flashlights besides our own that light the world around them.
const MOST_LAMPS: usize = 5;
/// The brood does not bleed red.
const AMBER: Vec3 = Vec3::new(0.62, 0.42, 0.05);

/// How things were in the last picture, to notice changes.
#[derive(Default)]
pub struct Before {
    health: f32,
    weapon: u32,
    reload_part: f32,
    air: f32,
    fall: f32,
    /// Seconds that a fire or a cable is still felt.
    scorched: f32,
    lit: Option<bool>,
    /// Steps of our own body, which nobody draws.
    walked: f32,
    /// How badly we were hurt just now, from 0 to 1.
    pub hurt: f32,
    /// How much shooting there was near us lately, from 0 to 1.
    pub heat: f32,
    /// Seconds since we hit something, and since we killed something.
    pub hit: f32,
    pub killed: f32,
    held: bool,
    /// How the reactor did, and seconds until the siren goes again.
    power: Option<Power>,
    siren: f32,
    /// What was broken in the last picture.
    broken: Vec<Entity>,
    /// How far each door was open, and where it is.
    doors: std::collections::BTreeMap<Entity, (f32, DVec3)>,
}

/// Plays sounds as they are heard from the eye.
struct Ears<'a> {
    page: &'a mut Page,
    eye: Spot,
    space: Option<&'a Space>,
    world: &'a World,
    around: &'a mut das_ears::Ears,
}

impl Ears<'_> {
    fn heard(&self, at: DVec3, loud: f32) -> Heard {
        self.around.heard(self.world, self.space, &self.eye, at, loud, What::layers(layer::SOLID))
    }

    /// The same for a sound that goes on.
    fn steady(&mut self, id: u32, at: DVec3, loud: f32) -> Heard {
        let solid = What::layers(layer::SOLID);
        self.around.steady(self.world, self.space, &self.eye, (id, at), loud, solid)
    }

    fn play(&mut self, name: &str, at: DVec3, loud: f32) {
        self.around.noise(name, at, loud);
    }

    fn own(&mut self, name: &str, loud: f32) {
        self.page.play(name, Heard { loud, ..Heard::default() });
    }

    fn keep(&mut self, who: Entity, name: &str, at: DVec3, loud: f32) {
        if at.distance(self.eye.at) < 34.0 {
            let id = who.to_bits() as u32;
            let heard = self.steady(id, at, loud);
            self.page.keep_playing(id, name, heard);
        }
    }
}

fn sound_of(weapon: u32) -> &'static str {
    match weapon {
        kinds::RIFLE => "rifle",
        kinds::PISTOL => "pistol",
        kinds::SHOTGUN => "shotgun",
        kinds::LAUNCHER => "launcher",
        kinds::TURRET_GUN => "turret",
        kinds::BITE => "bite",
        kinds::LEAP => "leap",
        kinds::SPIT => "spit",
        kinds::MEND => "mist",
        kinds::SMASH => "smash",
        kinds::CHARGE => "roar",
        kinds::SPIKES => "spike",
        _ => "",
    }
}

fn is_gun(weapon: u32) -> bool {
    matches!(weapon, kinds::RIFLE | kinds::PISTOL | kinds::SHOTGUN | kinds::TURRET_GUN)
}

/// One of the brood while it grows another body. It beats faster and faster, and glows before it opens.
fn show_cocoon(kit: &Kit, who: Entity, kind: u32, left: f32, (spot, eye): (&Spot, &Spot), scene: &mut Scene) {
    let (Some(part), Some(plan)) = (kit.building(kinds::WOMB), kinds::plan(kinds::WOMB)) else { return };
    let legs = kinds::body(kind).legs;
    let part_done = (1.0 - left / 2.5).clamp(0.0, 1.0);
    let beat = sin((part_done * (4.0 + 6.0 * part_done)).fract() * std::f32::consts::TAU).max(0.0);
    let high = (legs.height * 0.5 + 0.5) * (0.35 + 0.65 * part_done.sqrt());
    let wide = (legs.radius * 2.0 + 0.4) * (0.6 + 0.4 * part_done) * (1.0 + 0.04 * beat);
    let scale = Vec3::new(wide / plan.size.x, high / plan.size.y, wide / plan.size.z);
    let at = (spot.at - eye.at).narrow();
    let glow = 0.4 + part_done * 1.2 + beat * 0.8;
    let body = Body { id: who.to_bits(), at, turn: spot.turn, scale, glow, ..Body::default() };
    part.loaded.show(scene, body, Pose::rest(&part.rig).bones(&part.rig));
    scene.lights.push(Light {
        id: 0,
        at: at + Vec3::Y * high * 0.6,
        color: AMBER,
        strength: glow * 1.5,
        reach: 4.5,
        way: Vec3::Y,
        cone: 10.0,
        shadows: false,
        ..Light::default()
    });
}

impl LowlightView {
    pub(crate) fn show_world(
        &mut self,
        session: &Session<Lowlight>,
        now: f64,
        seconds: f32,
        eye: &Spot,
        scene: &mut Scene,
        page: &mut Page,
    ) {
        if self.kit.is_none() {
            return;
        }
        let (world, me) = (&session.world, session.me);
        let space = world.derived_before::<Space>();
        let place = eye.place;
        let ground = |from: DVec3, to: DVec3| {
            let start = Spot { at: from, place, turn: Quat::NONE };
            let way = (to - from).narrow();
            let hit = space.as_ref()?.ray(world, &start, way, What::layers(layer::SOLID))?;
            Some((from + (way * hit.part).wide(), hit.normal))
        };
        let number = world.view::<&Match>().next().map_or(0, |(_, game)| game.litter);
        if number != self.litter.0 {
            self.litter = (number, lowlight_shared::litter::litter(number).hazards);
            self.leaks = lowlight_shared::litter::litter(number).leaks;
        }
        let mut around = std::mem::take(&mut self.around);
        if let Some(space) = &space {
            page.room(around.listen(world, space, eye, now, What::layers(layer::SOLID)));
        }
        let mut ears = Ears { page, eye: *eye, space: space.as_deref(), world, around: &mut around };
        let above = world.get::<Player>(me).is_some_and(|player| player.oversees) && !self.ending.runs();
        if let Some(rooms) = &mut self.rooms {
            let mut lit = [false; crate::rooms::ROOMS];
            for (_, (of, lamp)) in world.view::<(&InRoom, &Lamp)>() {
                lit[of.room as usize % crate::rooms::ROOMS] |= lamp.strength > of.bright * 0.3;
            }
            rooms.show(eye, above, &lit, self.litter.0, scene);
        }
        if let Some(outside) = &mut self.outside {
            outside.show(eye.at.narrow(), now, scene);
        }
        if above {
            open_roof(scene, eye);
        }
        if let Some(nest) = &mut self.nest {
            nest.show(world, eye, seconds, scene);
        }
        self.show_people(session, now, seconds, eye, scene, &mut ears, &ground);
        self.show_buildings(session, now, seconds, eye, scene, &mut ears);
        self.show_doors(session, now, eye, scene, &mut ears);
        self.show_mishaps(&session.world, now, seconds, eye, scene, &mut ears);
        self.hear_news(session, eye, &mut ears, space.as_deref());
        if self.ending.runs() {
            self.before.hurt = 0.0;
        }
        if let Some(kit) = &self.kit {
            let mut hear = |name: &str, at, loud| ears.play(name, at, loud);
            self.ending.show(kit, seconds, eye, &mut self.effects, scene, &mut hear);
        }
        self.thrown.advance(world, space.as_deref(), me, seconds);
        self.show_projectiles(session, now, eye, scene);
        self.show_self(session, seconds, eye, scene, &mut ears);
        if above {
            self.show_plan(world, me, eye, scene);
        }
        if let Some(kit) = &self.kit {
            self.figures.fall_on(kit, seconds, &ground, eye.at, scene);
        }
        ears.page.play_music(Some("station"), self.before.heat, now);
        self.fill_air(eye);
        self.effects.show(world, seconds, eye, scene);
        self.hangings.show(world, seconds, eye.at, scene);
        self.adapt(world, me, seconds, above, scene);
        self.show_air(world, eye, seconds, &mut ears);
        around.play_noises(page, world, space.as_deref(), eye, What::layers(layer::SOLID));
        self.around = around;
    }

    #[expect(clippy::too_many_arguments, reason = "each is another part of the picture")]
    fn show_people(
        &mut self,
        session: &Session<Lowlight>,
        now: f64,
        seconds: f32,
        eye: &Spot,
        scene: &mut Scene,
        ears: &mut Ears,
        ground: Ground,
    ) {
        let Some(kit) = &self.kit else { return };
        let (world, me) = (&session.world, session.me);
        let mine = side_of(world, me);
        let mut lamps = Vec::new();
        let mut aimed = (0.985_f32, 0.0);
        for (who, (player, walker, legs, arms)) in world.view::<(&Player, &Walker, &Legs, &Arms)>() {
            if player.oversees || !world.has::<Health>(who) {
                continue;
            }
            let Some(spot) = session.shown(who, now) else { continue };
            if let Some(cocoon) = world.get::<Cocoon>(who) {
                let left = cocoon.until.saturating_sub(world.tick) as f32 / 60.0;
                show_cocoon(kit, who, cocoon.kind, left, (&spot, eye), scene);
                if (left * 2.0).fract() < seconds * 2.0 {
                    self.effects.splash(spot.at + DVec3::Y * 0.9, Vec3::Y);
                }
                ears.keep(who, "heart_loop", spot.at + DVec3::Y * 0.5, 0.7);
                continue;
            }
            if who == me {
                let now = Now { spot, walker: *walker, legs, arms: *arms };
                self.figures.advance(kit, who, player.kind, &now, seconds, ground);
                self.figures.draw(kit, scene, who, eye.at, WHITE, self.beside.is_none());
                continue;
            }
            let away = (spot.at - eye.at).narrow();
            // Shots are judged as they were seen, so the server must know which moment that was.
            let along = away.direction_or(Vec3::X).dot(eye.turn.forward());
            if along > aimed.0
                && let Some(tick) = session.shown_tick(who)
            {
                aimed = (along, tick);
            }
            let now = Now { spot, walker: *walker, legs, arms: *arms };
            let kind = player.kind;
            let landed = self.figures.advance(kit, who, kind, &now, seconds, ground);
            for at in landed {
                let speed = (walker.velocity.length() / 5.0).clamp(0.25, 1.3);
                match kind {
                    kinds::BRUTE => {
                        ears.play("stomp", at, 0.9 * speed);
                        self.effects.dust(at, 0.7 * speed);
                    }
                    kinds::WARDEN => ears.play(step_on(at), at, 0.95 * speed),
                    _ => ears.play("claw", at, 0.80 * speed),
                }
            }
            // The brood senses warm bodies.
            let warm = mine == BROOD && side_of(world, who) == WARDENS;
            let tint = if warm { Vec3::new(1.5, 1.05, 0.8) } else { WHITE };
            self.figures.draw(kit, scene, who, eye.at, tint, false);
            if kind == kinds::WARDEN && player.lamp && away.length() < 45.0 {
                let turn = spot.turn * Quat::around(Vec3::X, walker.pitch);
                let at = away + spot.turn.turn(Vec3::new(-0.19, 1.55 - walker.crouch * 0.4, -0.2));
                lamps.push((who.to_bits() ^ 1 << 59, at, turn.forward()));
            }
            if arms.in_hand() == kinds::TORCH
                && self.figures.get(who).is_some_and(crate::figures::Figure::works)
            {
                ears.keep(who, "torch", spot.at + DVec3::Y, 0.8);
            }
        }
        self.seen = if aimed.1 > 0.0 { aimed.1 } else { f64::from(world.tick) };
        self.flashlight.show_others(lamps, MOST_LAMPS, scene);
    }

    /// Doors, and the sound of each when it begins to move. Their lamps are out without power.
    fn show_doors(
        &mut self,
        session: &Session<Lowlight>,
        now: f64,
        eye: &Spot,
        scene: &mut Scene,
        ears: &mut Ears,
    ) {
        let Some(kit) = &self.kit else { return };
        let world = &session.world;
        let mut open = std::collections::BTreeMap::new();
        for (who, (leaf, _)) in world.view::<(&Leaf, &Spot)>() {
            let (Some(door), Some(at)) = (world.get::<Door>(leaf.door), session.shown(who, now)) else {
                continue;
            };
            // The other leaf is the same one, turned around. The leaves meet where X is -1.
            let turn =
                if leaf.side > 0.0 { at.turn } else { at.turn * Quat::around(Vec3::Y, std::f32::consts::PI) };
            let body = Body {
                id: who.to_bits(),
                at: (at.at - eye.at).narrow(),
                turn,
                scale: Vec3::new(door.size.x * 0.25, door.size.y / 3.4, 1.0),
                glow: if world.has::<Blast>(leaf.door) {
                    0.0
                } else if door.powered {
                    1.6
                } else {
                    0.0
                },
                ..Body::default()
            };
            let blast = world.get::<Blast>(leaf.door).copied();
            // What was sealed long ago is as thick as the hull.
            let sealed = blast.is_some() || world.get::<Weld>(leaf.door).is_some_and(|weld| weld.old);
            if let Some(blast) = blast {
                bar_up(&blast, door, &at, leaf.side, eye, now, scene);
            }
            let part = if sealed { &kit.bulkhead } else { &kit.door };
            part.loaded.show(scene, body, Pose::rest(&part.rig).bones(&part.rig));
            open.insert(leaf.door, (door.open, at.at));
            // The strips of light on both sides, so that one sees from afar that there is a door, and that it has power.
            let near = at.at.distance(eye.at) < 26.0;
            if leaf.side > 0.0 && door.powered && near && !sealed {
                let middle = at.at + at.turn.turn(Vec3::new(-door.size.x * 0.2, 1.7, 0.0)).wide();
                for front in [-0.7, 0.7] {
                    scene.lights.push(Light {
                        id: 0,
                        at: (middle + at.turn.turn(Vec3::new(0.0, 0.0, front)).wide() - eye.at).narrow(),
                        color: Vec3::new(1.0, 0.62, 0.20),
                        strength: 2.2,
                        reach: 5.0,
                        ..Light::default()
                    });
                }
            }
        }
        self.show_welds(session, now, eye, scene);
        for (door, (is, at)) in &open {
            let was = self.before.doors.get(door).map_or(*is, |(was, _)| *was);
            // It begins to open, or to close.
            if was == 0.0 && *is > 0.0 || was == 1.0 && *is < 1.0 {
                ears.play("door", *at + DVec3::Y * 1.5, 0.9);
            } else if was > 0.0 && *is == 0.0 {
                ears.play("door_shuts", *at + DVec3::Y * 1.5, 0.8);
            }
        }
        self.before.doors = open;
    }

    /// The seam of a door that is welded: it grows from the floor up, white where the torch is, and cools to a dull red.
    fn show_welds(&mut self, session: &Session<Lowlight>, now: f64, eye: &Spot, scene: &mut Scene) {
        for (who, (weld, door, spot)) in session.world.view::<(&Weld, &Door, &Spot)>() {
            if weld.done <= 0.0 || spot.at.distance(eye.at) > 45.0 {
                continue;
            }
            let high = (door.size.y - 0.1) * weld.done;
            let works = weld.rests < 0.2;
            // How hot it still is.
            let heat = if works { 1.0 } else { das_math::exp(-weld.rests * 0.22) };
            let color = Vec3::new(1.0, 0.16 + 0.44 * heat, 0.03 + 0.25 * heat * heat);
            let place = |up: f32, front: f32| {
                (spot.at + spot.turn.turn(Vec3::new(0.0, up, front)).wide() - eye.at).narrow()
            };
            // Not inside of what is thicker, and there only while somebody cuts it.
            let deep = if weld.old { 0.50 } else { 0.12 };
            if weld.old && weld.done >= 1.0 {
                continue;
            }
            for (n, front) in [(0, -deep), (1, deep)] {
                scene.items.push(Item {
                    id: who.to_bits() ^ (0x3e1d << 40 | n),
                    at: place(high * 0.5, front),
                    turn: spot.turn,
                    size: Vec3::new(0.035, high, 0.02),
                    rounding: 0.008,
                    color,
                    glow: 0.5 + 7.0 * heat,
                    ..Item::default()
                });
                scene.lights.push(Light {
                    id: 0,
                    at: place(high * if works { 1.0 } else { 0.5 }, front * 5.0),
                    color,
                    strength: 0.5 + 5.0 * heat,
                    reach: 6.0,
                    shadows: false,
                    ..Light::default()
                });
            }
            if works {
                let random = &mut Random::for_each_of(6, (now * 1000.0) as u64, who.to_bits());
                let front = (deep + 0.04) * if random.chance(0.5) { 1.0 } else { -1.0 };
                let at = spot.at + spot.turn.turn(Vec3::new(0.0, high, front)).wide();
                if random.chance(0.35) {
                    self.effects
                        .weld(at, spot.turn.turn(Vec3::new(random.between(-0.6, 0.6), 0.3, front.signum())));
                }
            }
        }
    }

    /// What goes wrong in the station: steam from a pipe, sparks from a box or a machine, a red lamp over a door.
    fn show_mishaps(
        &mut self,
        world: &World,
        now: f64,
        seconds: f32,
        eye: &Spot,
        scene: &mut Scene,
        ears: &mut Ears,
    ) {
        let mut there = Vec::new();
        for (who, (it, spot)) in world.view::<(&Incident, &Spot)>() {
            let Some(what) = Mishap::of(it) else { continue };
            let far = spot.at.distance(eye.at);
            let fresh = it.started && self.before.broken.binary_search(&who).is_err();
            if it.started {
                there.push(who);
            }
            if far > 45.0 {
                continue;
            }
            let id = who.to_bits();
            match what {
                Mishap::Pipe => {
                    let leaks = self.leaks.iter().find(|leak| leak.at.wide().distance(spot.at) < 0.1);
                    let way = leaks.map_or(Vec3::Y, |leak| leak.way);
                    // It hisses first, and then the room fills up.
                    self.effects.pour("leak", id, spot.at, way, if it.started { 4.0 } else { 1.8 });
                    if it.started {
                        let flat = Vec3::new(way.x, 0.0, way.z).direction_or(Vec3::X) * (CLOUD * 0.5);
                        self.effects.billow(
                            DVec3::new(spot.at.x, 0.0, spot.at.z) + flat.wide(),
                            CLOUD,
                            seconds,
                            Vec3::new(0.72, 0.75, 0.78),
                        );
                    }
                    ears.keep(who, "steam_jet", spot.at, if it.started { 1.0 } else { 0.5 });
                    if fresh {
                        ears.play("pipe_bursts", spot.at, 1.0);
                    }
                }
                Mishap::Door | Mishap::Short | Mishap::Machine => {
                    let high = match what {
                        Mishap::Door => 3.0,
                        Mishap::Short => 1.3,
                        _ => 1.6,
                    };
                    let at = spot.at + DVec3::Y * high;
                    let random = &mut Random::for_each_of(5, (now * 1000.0) as u64, id);
                    let sparks = if it.started { 0.8 } else { 2.5 };
                    if random.chance(seconds * sparks) {
                        let way = Vec3::new(random.between(-1.0, 1.0), 0.4, random.between(-1.0, 1.0));
                        self.effects.weld(at, way);
                        self.effects.flash(at, Vec3::new(0.6, 0.8, 1.0), 9.0, 6.0, 0.09);
                        ears.play("sparks", at, 0.7);
                    }
                    if fresh && what == Mishap::Door {
                        ears.play("door_shuts", at, 1.0);
                    }
                    if it.started && what != Mishap::Short {
                        let beat = 0.5 + 0.5 * sin((now * 0.8).fract() as f32 * std::f32::consts::TAU);
                        scene.lights.push(Light {
                            id: 0,
                            at: (at - eye.at).narrow() + Vec3::Y * 0.3,
                            color: RED,
                            strength: 1.0 + 7.0 * beat,
                            reach: 8.0,
                            shadows: false,
                            ..Light::default()
                        });
                    }
                }
                Mishap::Reactor => {}
            }
        }
        there.sort();
        self.before.broken = there;
    }

    fn show_buildings(
        &mut self,
        session: &Session<Lowlight>,
        now: f64,
        seconds: f32,
        eye: &Spot,
        scene: &mut Scene,
        ears: &mut Ears,
    ) {
        let Some(kit) = &self.kit else { return };
        let world = &session.world;
        for (who, (building, spot, health)) in world.view::<(&Building, &Spot, &Health)>() {
            let Some(part) = kit.building(building.kind) else { continue };
            let at = (spot.at - eye.at).narrow();
            let (rig, brood) = (&part.rig, building.kind >= kinds::HEART);
            let mut pose = Pose::rest(rig);
            let beat_time = (now * 0.6667).fract() as f32 * 1.5;
            let beat = blow(beat_time, 0.08, 0.3) + 0.6 * blow((beat_time - 0.32).max(0.0), 0.08, 0.3);
            let mut scale = WHITE;
            match building.kind {
                kinds::TURRET | kinds::SPIKER => {
                    let aim = world.get_or_default::<Aim>(who);
                    pose.turn(rig, part.bone("head"), aim.turn);
                }
                kinds::PUMP if building.works => {
                    let lift = sin((now * 1.3).fract() as f32 * std::f32::consts::TAU) * 0.10;
                    pose.shift(rig, part.bone("head"), Vec3::Y * lift);
                    ears.keep(who, "pump_loop", spot.at + DVec3::Y, 0.6);
                }
                kinds::CORE => ears.keep(who, "core_loop", spot.at + DVec3::Y, 0.4),
                kinds::HEART | kinds::ROOT | kinds::WOMB => {
                    pose.shift(rig, part.bone("beat"), Vec3::Y * (beat * 0.035));
                    scale = WHITE + Vec3::new(1.0, 0.4, 1.0) * (beat * 0.018);
                    if building.kind == kinds::HEART {
                        ears.keep(who, "heart_loop", spot.at + DVec3::Y, 1.0);
                    }
                }
                _ => {}
            }
            // It comes out of the ground while it is built. A plan is only light.
            let plan = building.done < 0.02 && building.kind != kinds::POWER;
            let up = if plan || building.kind == kinds::POWER { 1.0 } else { 0.25 + 0.75 * building.done };
            let wide = if brood { 0.45 + 0.55 * building.done } else { 1.0 };
            scale = Vec3::new(scale.x * wide, scale.y * up, scale.z * wide);
            // What has grown is larger, and shines further: whoever scouts sees it.
            let grown = f32::from(building.level.saturating_sub(1));
            scale = scale * (1.0 + 0.11 * grown);
            let hurt = 1.0 - (health.now / health.most.max(1.0)).clamp(0.0, 1.0);
            let lives = building.done >= 1.0 && building.works;
            let glow = match (plan, lives, brood) {
                (true, ..) => 2.0,
                (_, true, true) => 0.55 + beat * 0.9,
                (_, true, false) => 1.0,
                (_, false, true) => 0.35 * building.done,
                (_, false, false) => 0.02,
            };
            let tint = if plan { Vec3::new(0.35, 0.65, 1.0) } else { WHITE * (1.0 - hurt * 0.35) };
            let body = Body { id: who.to_bits(), at, turn: spot.turn, scale, tint, glow, ..Body::default() };
            part.loaded.show(scene, body, pose.bones(rig));
            let high = kinds::plan(building.kind).map_or(1.0, |plan| plan.size.y) * up;
            let top = spot.at + DVec3::new(0.0, f64::from(high * 0.8), 0.0);
            if building.kind == kinds::POWER && building.done < 1.0 {
                if Effects::flicker(now + spot.at.x) > 0.97 {
                    self.effects.chip(top, spot.turn.forward() * -1.0, 0.8);
                }
            } else if hurt > 0.55 && building.done >= 1.0 {
                self.effects.steam(top, seconds, (hurt - 0.4) * 3.0);
            }
            let is_home = building.kind == kinds::CORE || building.kind == kinds::HEART;
            if is_home || grown > 0.0 && building.done >= 1.0 {
                let (color, strength) = if brood {
                    (Vec3::new(1.0, 0.42, 0.16), 5.0 + beat * 9.0)
                } else {
                    (Vec3::new(0.45, 0.85, 1.0), 9.0)
                };
                scene.lights.push(Light {
                    id: who.to_bits() ^ 1 << 58,
                    at: at + Vec3::Y * (high * 0.9 + 0.6),
                    color,
                    strength: strength * (1.0 + 0.8 * grown),
                    reach: 12.0 + 3.0 * grown,
                    way: Vec3::Y,
                    cone: 10.0,
                    shadows: false,
                    ..Light::default()
                });
            }
        }
        self.show_hazards(session, now, eye, seconds, scene, ears);
        for (_, (_, spot)) in world.view::<(&Well, &Spot)>() {
            if spot.at.distance(eye.at) < 40.0 {
                self.effects.steam(spot.at + DVec3::new(0.0, 0.2, 0.0), seconds, 1.4);
            }
        }
    }

    /// Torn cables and fires. Each lights what is around it.
    fn show_hazards(
        &mut self,
        session: &Session<Lowlight>,
        now: f64,
        eye: &Spot,
        seconds: f32,
        scene: &mut Scene,
        ears: &mut Ears,
    ) {
        let tick = session.world.tick;
        // Another one in each picture.
        let mut random = das_math::Random::for_each_of(85, now.to_bits(), 0);
        for (index, hazard) in self.litter.1.iter().enumerate() {
            let at = hazard.at.wide();
            if at.distance(eye.at) > 45.0 {
                continue;
            }
            let id = 0x7A2C_0000 | index as u32;
            if hazard.kind == Danger::Cable {
                if let Some(kit) = &self.kit {
                    let turn = Quat::around(Vec3::Y, index as f32 * 2.1);
                    let (id, at) = (u64::from(id), (at - eye.at).narrow());
                    let body = Body { id, at, turn, ..Body::default() };
                    kit.cable.loaded.show(scene, body, Pose::rest(&kit.cable.rig).bones(&kit.cable.rig));
                    scorched(at, index as f32 * 1.7, scene);
                }
                // Also while it is still, so that nobody walks into it without a warning.
                if !hazard.is_on(tick) && random.chance(seconds * 0.9) {
                    self.effects.sparks(at + DVec3::Y * 0.12, Vec3::Y);
                }
            }
            if !hazard.is_on(tick) {
                continue;
            }
            let sound = if hazard.kind == Danger::Fire { "fire" } else { "arcs" };
            if at.distance(eye.at) < 24.0 {
                let heard = ears.steady(id, at + DVec3::Y * 0.5, 0.8);
                ears.page.keep_playing(id, sound, heard);
            }
            let shakes = das_effects::Effects::flicker(now + index as f64 * 3.7);
            let light = match hazard.kind {
                Danger::Cable => {
                    if random.chance(seconds * 14.0) {
                        let way = Vec3::new(random.between(-0.8, 0.8), 1.0, random.between(-0.8, 0.8));
                        self.effects.sparks(at + DVec3::Y * 0.12, way.direction_or(Vec3::Y));
                    }
                    Light {
                        at: (at - eye.at).narrow() + Vec3::Y * 0.35,
                        color: Vec3::new(0.55, 0.75, 1.0),
                        strength: 12.0 * (0.75 + 0.25 * shakes),
                        reach: 10.0,
                        ..Light::default()
                    }
                }
                Danger::Fire => {
                    let foot = (at - eye.at).narrow();
                    let ceiling = map::high_at(hazard.at.x, hazard.at.z);
                    let blaze = das_fire_view::Blaze { id: index as u32, at: foot, tall: 1.5, ceiling };
                    let air = das_fire_view::Outside { up: Vec3::Y, wind: Vec3::ZERO };
                    blaze.show(session.time(now), &air, scene);
                    scorched(foot, index as f32 * 2.6, scene);
                    self.effects.pour("embers", 0x4B00 + index as u64, at + DVec3::Y * 0.2, Vec3::Y, 0.5);
                    blaze.light(session.time(now), Vec3::Y)
                }
            };
            let (id, shadows) = (das_render::named("props", index as u64), at.distance(eye.at) < 18.0);
            scene.lights.push(Light { id, shadows, ..light });
        }
    }

    /// Everything that was announced and is seen in this picture.
    fn hear_news(&mut self, session: &Session<Lowlight>, eye: &Spot, ears: &mut Ears, space: Option<&Space>) {
        let (world, me) = (&session.world, session.me);
        for (spot, fired) in session.happening::<Fired>() {
            let near = 1.0 / (1.0 + spot.at.distance(eye.at) as f32 / 12.0);
            self.before.heat = (self.before.heat + 0.07 * near).min(1.0);
            self.show_shot(world, me, eye, &spot, &fired, ears, space);
        }
        for (spot, impact) in session.happening::<Impact>() {
            self.show_impact(world, me, eye, &spot, &impact, ears);
        }
        for (spot, fell) in session.happening::<Fell>() {
            let at = spot.at + DVec3::Y * 0.6;
            if fell.kind >= 100 {
                let size = kinds::plan(fell.kind - 100).map_or(1.0, |plan| plan.size.y);
                self.effects.explode(at, size * 1.3);
                self.hangings.blast(at, size * 1.3);
                ears.play("wreck", at, 1.4);
                self.hands.jolt((3.0 / (1.0 + at.distance(eye.at) as f32)).min(0.8));
            } else if let Some(kit) = &self.kit {
                let push = world.get::<Spot>(fell.by).map_or(Vec3::ZERO, |by| (spot.at - by.at).narrow());
                let push = push.direction_or(Vec3::ZERO) * 3.2 + Vec3::Y * 0.9;
                let full = Spot { turn: fell.turn, ..spot };
                self.figures.fall(kit, fell.who, fell.kind, full, fell.velocity, push);
                let color = if fell.kind == kinds::WARDEN { RED } else { AMBER };
                self.effects.bleed(at, Vec3::Y, 2.0, color);
                let below = DVec3::new(spot.at.x, spot.at.y + 0.015, spot.at.z);
                self.effects.mark(MarkKind::Wet, below, spot.turn.up(), 0.55, color, 0.8);
                let name = match fell.kind {
                    kinds::WARDEN => "man_down",
                    kinds::BRUTE => "roar",
                    _ => "shriek",
                };
                ears.play(name, at, 1.0);
            }
            self.screen.fell(world, me, &fell);
            if fell.who == me {
                // Back from there, but not into a wall.
                let away =
                    eye.turn.forward().along_plane(Vec3::Y).direction_or(Vec3::X) * -1.1 + Vec3::Y * 0.5;
                let hit =
                    space.and_then(|space| space.ray(world, eye, away * 1.25, What::layers(layer::SOLID)));
                self.backs = hit.map_or(1.0, |hit| (hit.part * 1.25 - 0.2).clamp(0.0, 1.0));
            }
            if fell.by == me && fell.who != me {
                self.before.killed = 0.0;
                ears.own("killed", 0.8);
            }
        }
        for (_, said) in session.happening::<Said>() {
            self.screen.hear(said);
            ears.own("called", 0.7);
        }
        for (_, note) in session.happening::<Note>() {
            self.screen.note(&note);
            match note.what {
                note::DONE => ears.own("done", 0.7),
                // What was learned has a sound of its own.
                note::LEARNED | note::SIDE => {}
                _ => ears.own("denied", 0.7),
            }
        }
    }

    #[expect(clippy::too_many_arguments, reason = "each is another part of the picture")]
    fn show_shot(
        &mut self,
        world: &World,
        me: Entity,
        eye: &Spot,
        spot: &Spot,
        fired: &Fired,
        ears: &mut Ears,
        space: Option<&Space>,
    ) {
        let own = fired.who == me;
        let number = fired.weapon;
        let way = fired.turn.forward();
        let brute = world.get::<Player>(fired.who).is_some_and(|player| player.kind == kinds::BRUTE);
        let muzzle = if own {
            self.hands.used(number);
            let hand = eye.at + eye.turn.turn(self.hands.muzzle).wide();
            self.thrown.throw(world, eye, hand, fired);
            hand
        } else if let Some(muzzle) = self.figures.strike(fired.who, number) {
            muzzle
        } else {
            // A building.
            spot.at + (way * 0.6).wide()
        };
        let name = sound_of(number);
        if !name.is_empty() {
            let loud = if is_gun(number) { 0.95 } else { 0.75 };
            if own { ears.own(name, loud * 0.8) } else { ears.play(name, muzzle, loud * 1.6) }
        }
        let Some(weapon) = weapon(world, number) else { return };
        let everything = What::layers(layer::SOLID | layer::BODY).but(fired.who);
        let end_of = |way: Vec3, range: f32| {
            let hit = space.and_then(|space| space.ray(world, spot, way * range, everything));
            (spot.at + (way * (range * hit.map_or(1.0, |hit| hit.part))).wide(), hit)
        };
        match number {
            _ if is_gun(number) => {
                let big = if number == kinds::SHOTGUN { 1.9 } else { 1.0 };
                self.effects.shot(muzzle, way, big);
                for pellet in (0..weapon.pellets).step_by(2) {
                    let (end, _) = end_of(path_of(&weapon, fired, pellet), weapon.range);
                    self.effects.tracer(muzzle, end, Vec3::new(1.0, 0.72, 0.40));
                }
                if number != kinds::TURRET_GUN {
                    let (at, turn) = if own {
                        (eye.at + eye.turn.turn(self.hands.shell).wide(), eye.turn)
                    } else {
                        (muzzle - (way * 0.5).wide(), fired.turn)
                    };
                    let velocity = turn.right() * 2.6 + turn.up() * 1.7;
                    // Bodies stand on the floor, so it is not far.
                    let floor = world.get::<Spot>(fired.who).map_or(0.0, |body| body.at.y);
                    self.effects.shell(at, velocity, turn, (at.y - floor) as f32, number == kinds::SHOTGUN);
                }
                if own && number == kinds::SHOTGUN {
                    ears.own("pump", 0.5);
                }
            }
            kinds::LAUNCHER => self.effects.shot(muzzle, way, 1.8),
            kinds::TORCH => {
                if let (end, Some(hit)) = end_of(way, weapon.range) {
                    self.effects.weld(end, hit.normal);
                }
            }
            kinds::MEND => self.effects.mist(muzzle, way),
            kinds::SMASH if brute => {
                let (end, _) = end_of(way, 2.0);
                self.effects.dust(DVec3::new(end.x, spot.at.y - 1.85, end.z), 1.4);
                self.hands.jolt(0.6 / (1.0 + end.distance(eye.at) as f32));
            }
            _ => {}
        }
    }

    fn show_impact(
        &mut self,
        world: &World,
        me: Entity,
        eye: &Spot,
        spot: &Spot,
        impact: &Impact,
        ears: &mut Ears,
    ) {
        let (at, way, number) = (spot.at, impact.normal, impact.weapon);
        let far = at.distance(eye.at) as f32;
        if impact.burst > 0.0 {
            self.effects.explode(at, impact.burst);
            self.hangings.blast(at, impact.burst);
            ears.play("explode", at, 2.6);
            self.hands.jolt((9.0 / (2.0 + far)).min(1.6));
            return;
        }
        if number == kinds::SPIT {
            self.effects.splash(at, way);
            ears.play("splash", at, 0.9);
        }
        if impact.damage < 0.0 {
            return;
        }
        let lives = world.has::<Legs>(impact.who);
        let brood = side_of(world, impact.who) == BROOD;
        if impact.who != Entity::NONE && impact.damage > 0.0 {
            if lives || brood {
                let color = if brood { AMBER } else { RED };
                self.effects.bleed(at, way, (impact.damage / 40.0).min(2.0), color);
                ears.play("flesh", at, 0.8);
                // Some of it lands behind.
                if lives && let Some(body) = world.get::<Spot>(impact.who) {
                    let floor = DVec3::new(at.x, body.at.y + 0.012, at.z) - (way * 0.4).wide();
                    self.effects.mark(MarkKind::Wet, floor, Vec3::Y, 0.14, color, 0.7);
                }
            } else {
                self.effects.chip(at, way, 1.1);
                ears.play("chip", at, 0.7);
            }
            self.figures.flinch(impact.who, -way, impact.damage);
            if impact.by == me {
                self.before.hit = 0.0;
                ears.own("struck", 0.55);
            }
            if impact.who == me {
                // From where the attacker is, or from where it burst.
                let from = world.get::<Spot>(impact.by).filter(|_| number != kinds::LAUNCHER);
                self.screen.struck(from.map_or(at + (way * 8.0).wide(), |by| by.at));
                self.hands.jolt((impact.damage / 60.0).clamp(0.15, 1.2));
            }
        } else if number < kinds::BITE || number == kinds::TURRET_GUN || number == kinds::SPIKES {
            self.effects.chip(at, way, 1.0);
            ears.play("chip", at, 0.6);
        } else if number != kinds::SPIT {
            self.effects.dust(at, 0.5);
        }
    }

    /// Dust and frost around the eye, and what leaks out of pipes.
    fn fill_air(&mut self, eye: &Spot) {
        let ice = matches!(map::room_at(eye.at.x as f32, eye.at.z as f32), 2 | 9);
        if ice {
            self.effects.drift("frost", 1.0);
        } else {
            self.effects.drift("motes", 1.0);
        }
        for (number, leak) in self.leaks.iter().enumerate() {
            let at = leak.at.wide();
            // Nobody sees them from further away.
            if at.distance(eye.at) < 32.0 {
                self.effects.pour(leak.kind, number as u64, at, leak.way, leak.power);
            }
        }
    }

    fn show_projectiles(&mut self, session: &Session<Lowlight>, now: f64, eye: &Spot, scene: &mut Scene) {
        let mut all: Vec<(u64, u32, DVec3, Vec3)> = self.thrown.seen().collect();
        for (who, (projectile, _)) in session.world.view::<(&Projectile, &Spot)>() {
            if !self.thrown.stands_for(who)
                && let Some(spot) = session.shown(who, now)
            {
                all.push((who.to_bits(), projectile.weapon, spot.at, projectile.velocity));
            }
        }
        for (id, weapon, spot, velocity) in all {
            let at = (spot - eye.at).narrow();
            let way = velocity.direction_or(-Vec3::Z);
            let turn = Quat::between(-Vec3::Z, way);
            let green = Vec3::new(0.50, 0.90, 0.22);
            let (size, color, glow, rounding) = match weapon {
                kinds::SPIT => (Vec3::new(0.16, 0.16, 0.24), green, 2.5, 0.08),
                kinds::SPIKES => (Vec3::new(0.022, 0.022, 0.38), Vec3::new(0.86, 0.78, 0.60), 0.0, 0.01),
                _ => (Vec3::new(0.055, 0.055, 0.13), Vec3::new(0.17, 0.18, 0.19), 0.0, 0.025),
            };
            scene.items.push(Item { id, at, turn, size, rounding, color, glow, ..Item::default() });
            match weapon {
                kinds::SPIT => {
                    self.effects.trail(spot, green * 0.8, 0.6);
                    scene.lights.push(Light {
                        id: 0,
                        at,
                        color: green,
                        strength: 1.6,
                        reach: 3.5,
                        way,
                        cone: 10.0,
                        shadows: false,
                        ..Light::default()
                    });
                }
                // Not in the shooter's own face.
                kinds::LAUNCHER if at.length() > 2.5 => {
                    self.effects.trail(spot, Vec3::new(0.62, 0.62, 0.62), 0.0);
                }
                _ => {}
            }
        }
    }

    fn show_self(
        &mut self,
        session: &Session<Lowlight>,
        seconds: f32,
        eye: &Spot,
        scene: &mut Scene,
        ears: &mut Ears,
    ) {
        let (world, me) = (&session.world, session.me);
        let before = &mut self.before;
        before.hurt = (before.hurt - seconds * 1.4).max(0.0);
        before.heat = (before.heat - seconds * 0.07).max(0.0);
        before.hit += seconds;
        before.killed += seconds;
        let (Some(walker), Some(legs), Some(arms), Some(health)) =
            (world.get::<Walker>(me), world.get::<Legs>(me), world.get::<Arms>(me), world.get::<Health>(me))
        else {
            before.health = 0.0;
            return;
        };
        let kind = world.get_or_default::<Player>(me).kind;
        if health.now + health.armour < before.health - 0.5 {
            let lost = before.health - health.now - health.armour;
            // What a brute hardly feels would kill a skitter.
            before.hurt = (before.hurt + 0.05 + lost / health.most.max(1.0) * 2.6).min(1.0);
            before.heat = (before.heat + 0.25).min(1.0);
            // What hurts a little in each tick, as a fire does, is not a blow each time.
            let near = |hazard: &Hazard| {
                (hazard.at.wide() - eye.at).narrow().along_plane(Vec3::Y).length() < Hazard::NEAR + 0.4
            };
            if self.litter.1.iter().any(near) && lost < 4.0 {
                before.scorched = 0.5;
            } else {
                ears.own("hurt", 0.5 + (lost / 60.0).min(0.5));
            }
        }
        before.health = health.now + health.armour;
        before.scorched -= seconds;
        if before.scorched > 0.0 {
            ears.page.keep_playing(4, "scorches", Heard { loud: 0.7, ..Heard::default() });
        }
        if !self.begun
            || world.has::<Cocoon>(me)
            || self.photo.is_some()
            || self.beside.is_some()
            || self.watching.who().is_some()
            || self.ending.runs()
        {
            // The title is seen from somewhere else.
            if self.photo.is_some() && self.lamp {
                // Whoever takes a picture has a lamp in the hand, as a player would.
                let hand = (eye.turn.turn(Vec3::new(0.22, -0.20, -0.55)), eye.turn.forward());
                self.flashlight.show(1 << 57, (world, ears.space), eye, hand, scene);
            }
            return;
        }

        // Our own steps, and how we land.
        let speed = walker.velocity.length();
        let stands = walker.surface != Vec3::ZERO;
        if stands {
            let (stride, name, loud) = match kind {
                kinds::BRUTE => (1.7, "stomp", 0.55),
                kinds::WARDEN => (1.45, step_on(eye.at), 0.80),
                _ => (0.55, "claw", 0.55),
            };
            before.walked += speed * seconds / stride;
            if before.walked > 1.0 {
                before.walked = 0.0;
                ears.own(name, loud * (0.5 + 0.5 * (speed / legs.run).min(1.0)));
            }
            if before.air > 0.25 && before.fall < -2.5 {
                ears.own("land", (-before.fall * 0.09).min(1.0));
                self.hands.jolt((-before.fall * 0.03).min(0.5));
            }
            (before.air, before.fall) = (0.0, 0.0);
        } else {
            before.air += seconds;
            before.fall = before.fall.min(walker.velocity.y);
        }

        let weapon = arms.in_hand();
        if weapon != before.weapon {
            if kind == kinds::WARDEN && before.weapon != 0 {
                ears.own("switch", 0.6);
            }
            (before.weapon, before.reload_part) = (weapon, 0.0);
        }
        // Nothing left to shoot with. A click for each pull of the trigger.
        let empty = arms.rounds() == (0, 0) && kinds::arm(weapon).is_some_and(|arm| arm.weapon.rounds > 0);
        if empty && arms.held && !before.held {
            ears.own("empty", 0.7);
            self.screen.out_of_rounds();
        }
        before.held = arms.held;
        if arms.reloading > 0.0
            && let Some(arm) = kinds::arm(weapon)
        {
            let part = 1.0 - arms.reloading / arm.weapon.reload;
            for (at, name) in [(0.12, "clip_out"), (0.56, "clip_in"), (0.84, "bolt")] {
                if before.reload_part < at && part >= at {
                    ears.own(name, 0.6);
                }
            }
            before.reload_part = part;
        } else {
            before.reload_part = 0.0;
        }

        let moves = Moves {
            looked: self.looked,
            velocity: eye.turn.inverse().turn(walker.velocity),
            on_ground: stands,
            runs: speed > legs.walk * 1.12 && legs.run > legs.walk,
            aims: arms.aims,
        };
        self.hands.advance(weapon, &moves, seconds);
        if let Some(kit) = &self.kit {
            self.hands.draw(kit, kind, arms, eye.turn, scene);
        }
        if weapon == kinds::TORCH && self.hands.works() {
            ears.page.keep_playing(1, "torch", Heard { loud: 0.45, ..Heard::default() });
        }
        if kind == kinds::WARDEN && self.lamp {
            // It sits at the end of the barrel. Closer to the eye it would light the own arms and the air before them.
            let muzzle = self.hands.muzzle;
            let at = eye.turn.turn(Vec3::new(muzzle.x, muzzle.y, muzzle.z.min(-0.55) - 0.06));
            let way = eye.turn * Quat::around(Vec3::Y, self.hands.shake.value.y * 0.5);
            let seen = (world, ears.space);
            self.flashlight.show(1 << 57, seen, eye, (at, way.forward()), scene);
        }
        if kind != kinds::WARDEN {
            // Eyes of the brood need no lamp. Nobody else sees this. It comes from far behind, or it would look like a lamp.
            scene.lights.push(Light {
                id: 0,
                at: eye.turn.turn(Vec3::new(0.0, 0.6, 2.4)),
                color: Vec3::new(1.0, 0.86, 0.70),
                strength: 4.0,
                reach: 22.0,
                way: Vec3::Y,
                cone: 10.0,
                shadows: false,
                ..Light::default()
            });
        }
    }

    /// The building in the overseer's hand.
    fn show_plan(&mut self, world: &World, me: Entity, eye: &Spot, scene: &mut Scene) {
        let (Some(kit), Some(plan)) = (&self.kit, kinds::plan(self.placing)) else { return };
        let Some(point) = self.pointed(eye) else { return };
        // The same question that the server will ask.
        let stands = lowlight_shared::building::stands_at(world, plan, point);
        let space = world.derived_before::<Space>();
        let fits = stands.zip(space).is_some_and(|(at, space)| {
            lowlight_shared::building::can_stand(world, &space, plan, side_of(world, me), at, eye.place)
        });
        let at = stands.unwrap_or(point);
        let Some(part) = kit.building(self.placing) else { return };
        let tint = if fits { Vec3::new(0.35, 1.0, 0.55) } else { Vec3::new(1.0, 0.25, 0.2) };
        let from_eye = (at - eye.at).narrow();
        scene.bodies.push(Body {
            id: das_render::named("show", 0),
            mesh: part.loaded.mesh,
            at: from_eye,
            tint,
            glow: 2.0,
            ..Body::default()
        });
        scene.lights.push(Light {
            id: 0,
            at: from_eye + Vec3::Y * 3.0,
            color: tint,
            strength: 8.0,
            reach: 7.0,
            way: -Vec3::Y,
            cone: 1.0,
            shadows: false,
            ..Light::default()
        });
    }

    /// Eyes of each side, and what pain does to them.
    fn adapt(&self, world: &World, me: Entity, seconds: f32, above: bool, scene: &mut Scene) {
        let look = &mut scene.look;
        // What is bright stays bright and what is dark stays dark, in one picture.
        look.wear("dark");
        let health = world.get::<Health>(me);
        if side_of(world, me) == BROOD && !above {
            // It sees a little in the dark, close by, but colours less.
            look.darkest *= 0.30;
            scene.lights.push(Light {
                id: 0,
                at: Vec3::Y * 0.3,
                color: Vec3::new(1.0, 0.62, 0.45),
                strength: 1.6,
                reach: 13.0,
                shadows: false,
                air: 0.0,
                ..Light::default()
            });
            (look.even, look.contrast) = (0.32, 1.08);
            look.saturation = 0.8;
            look.tint = Vec3::new(1.04, 0.98, 0.90);
        }
        if above {
            // A commander has to read the floor between the lamps.
            look.darkest *= 0.22;
            look.even = 0.75;
            look.contrast = 0.95;
            look.corners = 0.0;
        }
        let weak = health.map_or(0.0, |health| (0.35 - health.now / health.most.max(1.0)).max(0.0) * 1.6);
        look.tint = look.tint * self.bright;
        look.edge = Vec3::new(0.45, 0.02, 0.01);
        look.edge_amount = (self.before.hurt * 0.45 + weak).min(0.8);
        if health.is_none() && !above {
            look.saturation = 1.0 - (self.gone * 0.8).min(0.75);
            look.edge_amount = 0.08;
        }
        if self.screen.ended && !self.ending.runs() {
            // The station goes on, far behind the scores.
            (look.edge_amount, look.saturation) = (0.0, 0.55);
            (look.focus, look.soft) = (0.3, 26.0);
            look.tint = look.tint * 0.9;
        }
        let _ = seconds;
    }

    /// The room itself: its hum, its echo, and its light.
    fn show_air(&mut self, world: &World, eye: &Spot, seconds: f32, ears: &mut Ears) {
        let room = map::room_at(eye.at.x as f32, eye.at.z as f32);
        let mut lamps = world.view::<(&InRoom, &Lamp)>().filter(|(_, (of, _))| of.room == room);
        let lit = lamps.next().map(|(_, (of, lamp))| lamp.strength > of.bright * 0.3);
        if let (Some(was), Some(is)) = (self.before.lit, lit)
            && was != is
            && self.screen.room == room
        {
            ears.own(if is { "power_up" } else { "power_down" }, 0.9);
        }
        let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
        let power = failure::power(&game, world.tick);
        if power == Power::Failing && self.before.siren <= 0.0 {
            ears.own("siren", 0.45);
            self.before.siren = 2.0;
        }
        self.before.siren -= seconds;
        if power == Power::Gone && self.before.power == Some(Power::Failing) {
            ears.own("blackout", 1.0);
        }
        self.before.power = Some(power);
        self.before.lit = lit;
        self.screen.enter(room, lit.unwrap_or(false), seconds);
        // Soft enough that a step, a reload or a claw behind you stands out. `listen` in cargo das browser measures it.
        let (hum, wind) = if lit == Some(true) { (0.08, 0.06) } else { (0.003, 0.15) };
        ears.page.keep_playing(2, "hum", Heard { loud: hum, ..Heard::default() });
        ears.page.keep_playing(3, "wind", Heard { loud: wind, ..Heard::default() });
        let mut rooms = self.rooms.take();
        if let Some(rooms) = &mut rooms {
            let near = rooms.noises(eye.at.narrow(), lit == Some(true), seconds);
            for (id, name, at, pitch, loud) in near {
                let at = at.wide();
                let heard = match id {
                    Some(id) => ears.steady(id, at, loud),
                    None => ears.heard(at, loud),
                };
                let heard = Heard { pitch, ..heard };
                match id {
                    Some(id) => ears.page.keep_playing(id, name, heard),
                    None => ears.page.play(name, heard),
                }
            }
        }
        self.rooms = rooms;
    }
}

/// A boot on the floor of the room that this is in. See `looks` in `map.rs`.
fn step_on(at: DVec3) -> &'static str {
    match map::room_at(at.x as f32, at.z as f32) {
        3 | 5 => "step_plate",
        8 => "step_wood",
        2 | 9 => "step_ice",
        _ => "step",
    }
}

/// Takes away what is above people's heads, so that an overseer can look in.
fn open_roof(scene: &mut Scene, eye: &Spot) {
    const CUT: f32 = 3.0;
    let high = eye.at.y as f32;
    scene.items.retain_mut(|item| {
        let tall = item.size.y;
        if item.turn.up().y.abs() < 0.99 {
            return item.at.y + high < CUT;
        }
        let bottom = item.at.y + high - tall / 2.0;
        if bottom > CUT - 0.5 {
            return false;
        }
        let top = bottom + tall;
        if top > CUT {
            item.size.y = CUT - bottom;
            item.at.y -= (tall - item.size.y) / 2.0;
            if item.material == material::PLAIN {
                item.material = material::ROCK;
            }
        }
        true
    });
}

/// Bars of steel across one half of the blast door, its warning lamp, and the line that torches have cut.
fn bar_up(blast: &Blast, door: &Door, leaf: &Spot, side: f32, eye: &Spot, now: f64, scene: &mut Scene) {
    let wide = door.size.x * 0.5;
    let place =
        |x: f32, y: f32, z: f32| (leaf.at + leaf.turn.turn(Vec3::new(x, y, z)).wide() - eye.at).narrow();
    let key = 0xb1a57_u64 << 32 | u64::from(side > 0.0) << 8;
    let mut id = key;
    let mut item = |at: Vec3, size: Vec3, color: Vec3, glow: f32| {
        id += 1;
        scene.items.push(Item {
            id,
            at,
            turn: leaf.turn,
            size,
            rounding: 0.03,
            color,
            glow,
            ..Item::default()
        });
    };
    for front in [-0.42, 0.42] {
        if blast.cut > 0.0 {
            // From the floor up along the middle, hot while somebody works on it.
            let high = (door.size.y - 0.1) * blast.cut;
            let heat = das_math::exp(-blast.rests * 0.12);
            let color = Vec3::new(1.0, 0.14 + 0.5 * heat, 0.03 + 0.3 * heat * heat);
            item(
                place(-side * wide * 0.5, high * 0.5, front * 1.3),
                Vec3::new(0.05, high, 0.03),
                color,
                0.4 + 8.0 * heat,
            );
        }
    }
    let beat = 0.5 + 0.5 * sin((now * 0.35).fract() as f32 * std::f32::consts::TAU);
    if side > 0.0 {
        for front in [-0.66, 0.66] {
            let at = place(-wide * 0.5, door.size.y - 0.3, front);
            item(at, Vec3::new(0.5, 0.07, 0.07), Vec3::new(1.0, 0.08, 0.03), 1.0 + 7.0 * beat);
            scene.lights.push(Light {
                id: 0,
                at: at + leaf.turn.turn(Vec3::Z * front.signum() * 0.5),
                color: RED,
                strength: 6.0 + 34.0 * beat,
                reach: 13.0,
                shadows: false,
                ..Light::default()
            });
        }
    }
}

fn scorched(at: Vec3, turn: f32, scene: &mut Scene) {
    scene.marks.push(Mark {
        kind: MarkKind::Burnt,
        at,
        way: Vec3::Y,
        size: [1.5; 2],
        deep: 0.5,
        turn,
        top: Vec3::ZERO,
        color: Vec3::new(0.018, 0.016, 0.014),
        alpha: 0.95,
        glow: 0.0,
        roughness: Some(0.95),
        seed: turn * 15.0,
    });
}
