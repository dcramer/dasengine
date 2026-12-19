//! Everyone else's bodies: feet that stay where they stand, aim, blows, and how they fall.

use crate::kit::{Kit, Part};
use das_combat::Arms;
use das_entity::Entity;
use das_math::{DVec3, Quat, Vec3, asin, exp, sin};
use das_motion::{Feet, Foot, Gait, Hips, Limp, Pose, Soles, Spring, Spring3, Stand, Sway};
use das_movement::{EasedSteps, Legs, Walker, clinging};
use das_place::Spot;
use das_render::{Body, Scene};
use lowlight_shared::kinds;
use std::collections::HashMap;

/// The first solid point on a line, and which way it faces.
pub type Ground<'a> = &'a dyn Fn(DVec3, DVec3) -> Option<(DVec3, Vec3)>;

/// Fallen bodies that stay at the same time, and for how many seconds.
const MOST_FALLEN: usize = 14;
const LIES: f32 = 14.0;

/// Legs of one kind: the bones from the body outwards, and the spot that touches the ground.
struct Leg {
    bones: [&'static str; 3],
    tip: &'static str,
    offset: f32,
}

const fn leg(bones: [&'static str; 3], tip: &'static str, offset: f32) -> Leg {
    Leg { bones, tip, offset }
}

const PERSON: [Leg; 2] =
    [leg(["leg.r", "shin.r", "foot.r"], "", 0.0), leg(["leg.l", "shin.l", "foot.l"], "", 0.5)];
const SIX: [Leg; 6] = [
    leg(["front1.r", "front2.r", "front3.r"], "front.r", 0.0),
    leg(["mid1.l", "mid2.l", "mid3.l"], "mid.l", 0.08),
    leg(["back1.r", "back2.r", "back3.r"], "back.r", 0.16),
    leg(["front1.l", "front2.l", "front3.l"], "front.l", 0.5),
    leg(["mid1.r", "mid2.r", "mid3.r"], "mid.r", 0.58),
    leg(["back1.l", "back2.l", "back3.l"], "back.l", 0.66),
];
const FOUR: [Leg; 4] = [
    leg(["front1.r", "front2.r", "front3.r"], "front.r", 0.0),
    leg(["back1.l", "back2.l", "back3.l"], "back.l", 0.12),
    leg(["front1.l", "front2.l", "front3.l"], "front.l", 0.5),
    leg(["back1.r", "back2.r", "back3.r"], "back.r", 0.62),
];

fn legs_of(kind: u32) -> &'static [Leg] {
    match kind {
        kinds::SKITTER => &SIX,
        kinds::SPITTER => &FOUR,
        _ => &PERSON,
    }
}

fn gait_of(kind: u32) -> Gait {
    match kind {
        kinds::SKITTER => Gait {
            stride: [0.5, 1.5],
            quick: 7.6,
            air: [0.35, 0.5],
            lift: [0.06, 0.11],
            reach: 0.5,
            loose: 0.1,
            narrow: 0.0,
        },
        kinds::SPITTER => Gait {
            stride: [0.7, 1.7],
            quick: 5.2,
            air: [0.32, 0.5],
            lift: [0.07, 0.14],
            reach: 0.6,
            ..CREATURES
        },
        kinds::BRUTE => Gait {
            stride: [1.5, 3.9],
            quick: 6.6,
            air: [0.36, 0.60],
            lift: [0.06, 0.16],
            narrow: 0.3,
            reach: 0.9,
            loose: 0.2,
        },
        _ => PEOPLE,
    }
}

/// How people walk.
const PEOPLE: Gait = Gait {
    stride: [1.15, 3.6],
    quick: 5.6,
    air: [0.38, 0.77],
    lift: [0.03, 0.12],
    narrow: 0.5,
    reach: 0.8,
    loose: 0.12,
};
const CREATURES: Gait = Gait { narrow: 0.0, ..PEOPLE };

/// The feet of those on two legs.
fn soles_of(part: &Part, kind: u32) -> Soles {
    let legs = [0, 1].map(|leg: usize| PERSON[leg].bones.map(|bone| part.bone(bone)));
    let (heel, tip) = if kind == kinds::BRUTE { (0.10, 0.34) } else { (0.08, 0.16) };
    Soles { legs, heel, tip }
}

/// What a figure is doing now, as the world says.
pub struct Now<'a> {
    pub spot: Spot,
    pub walker: Walker,
    pub legs: &'a Legs,
    pub arms: Arms,
}

pub struct Figure {
    pub kind: u32,
    stairs: EasedSteps,
    time: f64,
    feet: Feet,
    /// Only for those with two legs.
    hips: Hips,
    homes: Vec<Foot>,
    turn: Quat,
    /// Away from what a crawler holds on to.
    up: Vec3,
    lean: Spring3,
    low: Spring,
    pitch: Spring,
    kick: Spring,
    run: Spring,
    /// Seconds since it last struck or shot, and with what.
    since: f32,
    weapon: u32,
    strikes: u32,
    pose: Pose,
    pub spot: Spot,
    velocity: Vec3,
    pub muzzle: DVec3,
    /// Seconds since it was last there to be seen.
    away: f32,
    gun: Option<(u32, Vec3, Quat)>,
}

fn homes(part: &Part, kind: u32) -> Vec<Foot> {
    let home = |leg: &Leg| {
        let at = if leg.tip.is_empty() { part.rig.rest[part.bone(leg.bones[2])] } else { part.spot(leg.tip) };
        Foot { home: Vec3::new(at.x, 0.0, at.z), offset: leg.offset }
    };
    legs_of(kind).iter().map(home).collect()
}

impl Figure {
    fn new(kit: &Kit, kind: u32, now: &Now) -> Self {
        let part = kit.body(kind);
        let homes = homes(part, kind);
        Self {
            kind,
            stairs: EasedSteps::default(),
            time: 0.0,
            feet: Feet::new(&homes, now.spot.at, now.spot.turn),
            hips: Hips::default(),
            homes,
            turn: now.spot.turn,
            up: now.spot.turn.up(),
            lean: Spring3::default(),
            low: Spring::at(now.walker.crouch),
            pitch: Spring::at(now.walker.pitch),
            kick: Spring::default(),
            run: Spring::default(),
            since: 10.0,
            weapon: 0,
            strikes: 0,
            pose: Pose::rest(&part.rig),
            spot: now.spot,
            velocity: Vec3::ZERO,
            muzzle: now.spot.at,
            away: 0.0,
            gun: None,
        }
    }

    pub fn strike(&mut self, weapon: u32) {
        (self.since, self.weapon) = (0.0, weapon);
        self.strikes = self.strikes.wrapping_add(1);
        self.kick.speed += if weapon == kinds::SHOTGUN || weapon == kinds::LAUNCHER { 7.0 } else { 2.6 };
    }

    /// Uses its tool right now.
    pub fn works(&self) -> bool {
        self.since < 0.25
    }

    /// A push from a hit, in the figure's place.
    pub fn flinch(&mut self, way: Vec3, amount: f32) {
        self.lean.speed += self.turn.inverse().turn(way) * (amount * 0.04).min(1.6);
    }

    /// Feet that came down in this picture.
    fn steps(&mut self) -> Vec<DVec3> {
        let landed: Vec<DVec3> = self.feet.landed().map(|foot| self.feet.at(foot)).collect();
        self.feet.hush();
        landed
    }

    fn to_model(&self, at: DVec3) -> Vec3 {
        self.turn.inverse().turn((at - self.spot.at).narrow())
    }

    fn advance(&mut self, kit: &Kit, now: &Now, seconds: f32, ground: Ground) {
        self.away = 0.0;
        self.since += seconds;
        self.spot = now.spot;
        self.time += f64::from(seconds);
        self.spot.at += self.stairs.at(&now.spot, now.walker.surface, self.time).wide();
        // Bodies turn a little later than eyes do. It takes the edge off.
        let mut looks_up = now.walker.pitch;
        if self.homes.len() > 2 {
            // Its body lies on what it stands on or holds on to. Only its eyes stay upright.
            let up = now.walker.surface.direction_or(now.spot.turn.up());
            let part = 1.0 - exp(-seconds * 12.0);
            // From the floor to the ceiling there is no shortest way.
            let step = if self.up.dot(up) < -0.95 { self.up + self.turn.right() * 0.2 } else { self.up };
            self.up = step.blend(up, part).direction_or(up);
            self.spot = clinging(&now.spot, &now.walker, now.legs, self.up, self.turn);
            let looks = now.spot.turn * Quat::around(Vec3::X, now.walker.pitch);
            looks_up = asin(looks.forward().dot(self.up).clamp(-1.0, 1.0));
        }
        self.turn = self.turn.blend(self.spot.turn, 1.0 - exp(-seconds * 22.0)).normalized();
        let velocity = now.walker.velocity;
        let change = self.turn.inverse().turn(velocity - self.velocity);
        self.velocity = velocity;
        let on_ground = now.walker.surface != Vec3::ZERO || now.walker.air_time < 0.08;
        let gait = gait_of(self.kind);
        if self.homes.len() == 2 && on_ground {
            self.hips.follow(self.turn.inverse().turn(velocity), seconds);
        }
        let (gait, turn) = (self.hips.gait(&gait), self.turn * self.hips.turn());
        self.feet.walk(&self.homes, &gait, self.spot.at, turn, velocity, on_ground, seconds, ground);
        // Leans into a start and back when it stops.
        self.lean.speed += Vec3::new(change.x, change.y.clamp(-6.0, 6.0), change.z) * 0.16;
        self.lean.follow(Vec3::ZERO, 1.5, 0.75, seconds);
        self.low.follow(now.walker.crouch, 3.0, 0.95, seconds);
        self.pitch.follow(looks_up, 5.0, 1.0, seconds);
        self.kick.follow(0.0, 4.0, 0.7, seconds);
        let runs =
            velocity.length() > now.legs.walk * 1.12 && self.since > 0.5 && now.legs.run > now.legs.walk;
        self.run.follow(if runs { 1.0 } else { 0.0 }, 2.2, 1.0, seconds);
        let part = kit.body(self.kind);
        self.pose = Pose::rest(&part.rig);
        self.gun = None;
        match self.kind {
            kinds::SKITTER | kinds::SPITTER => self.pose_crawler(part),
            kinds::BRUTE => self.pose_brute(part, now),
            _ => self.pose_person(kit, part, now),
        }
    }

    /// Brings the hips down as far as the legs need, and bends both legs so that the feet are where they stand.
    fn stand(&mut self, part: &Part) {
        let (rig, soles) = (&part.rig, soles_of(part, self.kind));
        let stand = Stand { at: self.spot.at, turn: self.turn };
        let dip = soles.dip(rig, &self.pose, &self.feet, &self.hips, &stand);
        self.pose.shift(rig, part.bone("hips"), Vec3::Y * -dip);
        for (leg, out) in [(0, 0.10), (1, -0.10)] {
            let ankle = soles.ankle(rig, &self.pose, &self.feet, &self.hips, &stand, leg);
            let knee = self.hips.turn().turn(Vec3::new(out, 0.0, -1.0));
            soles.bend(rig, &mut self.pose, leg, ankle, knee);
        }
    }

    fn pose_person(&mut self, kit: &Kit, part: &Part, now: &Now) {
        let rig = &part.rig;
        let bone = |name| part.bone(name);
        let Sway { rise, aside, ahead } = self.feet.sway();
        let pace = (now.walker.velocity.length() / 6.0).min(1.0);
        let crouch = self.low.value;
        let (turned, lean) = (self.hips.turn(), self.lean.value);
        let side = turned.turn(Vec3::X * (aside * 0.028));
        let down = crouch * 0.40 + pace * 0.075 + (lean.y * -0.12).clamp(-0.05, 0.28);
        let hips = side
            + Vec3::new(lean.x * 0.03, rise * (0.013 + 0.011 * pace) - down, lean.z * 0.03 + crouch * 0.10);
        // Along the axes of the hips.
        let lean = turned.inverse().turn(lean);
        self.pose.shift(rig, bone("hips"), hips);
        let pitch = self.pitch.value;
        let run = self.run.value;
        // Hips swing with the legs, and the chest against them.
        let swing = ahead * (0.05 + 0.10 * pace);
        let tilt = -((0.07 * (pace * 5.0).min(1.0) + pace * pace * (0.12 + 0.22 * run)) * self.hips.ahead()
            + crouch * 0.22)
            + (lean.z * 0.10).clamp(-0.3, 0.3);
        let roll = (-lean.x * 0.08).clamp(-0.25, 0.25) + aside * (0.045 + 0.03 * pace);
        self.pose.turn(
            rig,
            bone("hips"),
            turned
                * Quat::around(Vec3::Y, swing)
                * Quat::around(Vec3::X, tilt * 0.5)
                * Quat::around(Vec3::Z, roll),
        );
        self.stand(part);
        let blade = -0.42 * (1.0 - run * 0.5);
        self.pose.turn(
            rig,
            bone("spine"),
            self.hips.back(0.5) * Quat::around(Vec3::X, pitch * 0.35 + tilt * 0.4),
        );
        self.pose.turn(
            rig,
            bone("chest"),
            self.hips.back(0.5)
                * Quat::around(Vec3::Y, blade - swing * 1.8)
                * Quat::around(Vec3::Z, -roll * 0.8)
                * Quat::around(Vec3::X, pitch * 0.35 + self.kick.value * 0.04 + tilt * 0.1),
        );
        self.pose.turn(rig, bone("neck"), Quat::around(Vec3::X, pitch * 0.2));
        self.pose.face(rig, bone("head"), Quat::around(Vec3::X, pitch * 0.85), 1.2);
        let weapon = now.arms.in_hand();
        let Some(tool) = kit.tool(weapon) else { return };
        // The gun hangs in front of the right shoulder, and both hands go to it.
        let aim = Quat::around(Vec3::X, pitch);
        let short = weapon == kinds::PISTOL || weapon == kinds::TORCH;
        let shoulder = self.pose.point(rig, bone("chest"), Vec3::new(0.16, 1.47, -0.02));
        let hold = if short { Vec3::new(-0.10, -0.05, -0.44) } else { Vec3::new(-0.03, -0.09, -0.25) };
        let mut gun_turn = aim;
        let mut gun_at = shoulder + aim.turn(hold + Vec3::new(0.0, 0.0, self.kick.value * 0.10));
        gun_turn = gun_turn * Quat::around(Vec3::X, self.kick.value * 0.10);
        if run > 0.01 {
            let lowered = Quat::around(Vec3::Y, 0.75) * Quat::around(Vec3::X, -0.55);
            gun_turn = gun_turn.blend(lowered, run);
            gun_at = gun_at.blend(shoulder + Vec3::new(-0.05, -0.27 + rise * 0.03, -0.22), run);
        }
        let mut left = tool.part.spot("left");
        if now.arms.reloading > 0.0 {
            let time = tool.reload.seconds - now.arms.reloading;
            gun_turn = gun_turn * turn_of(tool.reload.at("gun.turn", time));
            left = left.blend(
                tool.part.spot("clip") + tool.reload.at("left.at", time),
                tool.reload.at("left.on", time).x,
            );
        }
        let palms = [part.spot("palm.r"), part.spot("palm.l")];
        let (right, left_at) = (gun_at, gun_at + gun_turn.turn(left));
        self.pose.reach(rig, [bone("arm.r"), bone("fore.r")], palms[0], right, Vec3::new(0.7, -1.0, 0.35));
        self.pose.reach(rig, [bone("arm.l"), bone("fore.l")], palms[1], left_at, Vec3::new(-0.6, -1.0, 0.2));
        self.gun = Some((weapon, gun_at, gun_turn));
        let muzzle = gun_at + gun_turn.turn(tool.part.spot("muzzle"));
        self.muzzle = self.spot.at + self.turn.turn(muzzle).wide();
    }

    fn pose_crawler(&mut self, part: &Part) {
        let rig = &part.rig;
        let bone = |name| part.bone(name);
        let Sway { rise, aside, .. } = self.feet.sway();
        let lean = self.lean.value;
        let spits = self.kind == kinds::SPITTER;
        let lunge = blow(self.since, 0.07, 0.32);
        let body = bone("body");
        let forward = if spits { lunge * 0.10 } else { -lunge * 0.16 };
        self.pose.shift(
            rig,
            body,
            Vec3::new(aside * 0.012, rise * 0.007 + (lean.y * 0.05).clamp(-0.12, 0.05), forward),
        );
        let tilt = self.pitch.value * 0.25 + (lean.z * 0.05).clamp(-0.2, 0.2) + lunge * 0.12;
        self.pose.turn(
            rig,
            body,
            Quat::around(Vec3::X, tilt) * Quat::around(Vec3::Z, (-lean.x * 0.07).clamp(-0.3, 0.3)),
        );
        self.pose.turn(
            rig,
            bone("head"),
            Quat::around(Vec3::X, self.pitch.value * 0.45) * Quat::around(Vec3::Y, aside * 0.05),
        );
        // It opens wide before it bites, and trembles a little all the time.
        let breath = 0.06 + 0.04 * sin(self.feet.phase * std::f32::consts::TAU);
        let open = breath + 0.75 * blow(self.since, 0.05, 0.16);
        self.pose.turn(rig, bone("jaw"), Quat::around(Vec3::X, -open));
        if spits {
            self.pose.shift(rig, bone("sack"), Vec3::new(0.0, -lunge * 0.05, lunge * 0.03));
        }
        for (index, leg) in legs_of(self.kind).iter().enumerate() {
            let [first, upper, lower] = leg.bones.map(|name| part.bone(name));
            let tip = part.spot(leg.tip);
            let mut goal = self.to_model(self.feet.at(index));
            // The front claws come up with a bite.
            if leg.tip.starts_with("front") && !spits {
                goal = goal.blend(Vec3::new(tip.x * 0.4, 0.30, -0.78), lunge);
            }
            let root = self.pose.at[first];
            let was = (self.pose.point(rig, lower, tip) - root).along_plane(Vec3::Y).direction_or(Vec3::Z);
            let to = (goal - root).along_plane(Vec3::Y).direction_or(was);
            self.pose.turn(rig, first, Quat::NONE.blend(Quat::between(was, to), 0.65));
            let out = Vec3::new(tip.x.signum() * 0.35, 1.0, 0.0);
            self.pose.reach(rig, [upper, lower], tip, goal, out);
        }
        let mouth = self.pose.point(rig, bone("head"), part.spot("eyes"));
        self.muzzle = self.spot.at + self.turn.turn(mouth).wide();
    }

    fn pose_brute(&mut self, part: &Part, now: &Now) {
        let rig = &part.rig;
        let bone = |name| part.bone(name);
        let Sway { rise, aside, ahead } = self.feet.sway();
        let pace = (now.walker.velocity.length() / 6.0).min(1.0);
        let lean = self.lean.value;
        // Up behind its head, and then down in front.
        let (up, slam) = (blow(self.since, 0.12, 0.10), blow((self.since - 0.10).max(0.0), 0.10, 0.45));
        let slam = if self.since < 0.10 { 0.0 } else { slam };
        self.pose.shift(
            rig,
            bone("hips"),
            Vec3::new(aside * 0.06, rise * 0.035 - pace * 0.06 - slam * 0.14, lean.z * 0.04 - slam * 0.1),
        );
        let tilt =
            -pace * 0.10 * self.hips.ahead() - slam * 0.30 + up * 0.15 + (lean.z * 0.06).clamp(-0.2, 0.2);
        self.pose.turn(
            rig,
            bone("hips"),
            self.hips.turn()
                * Quat::around(Vec3::Y, ahead * 0.13 * pace)
                * Quat::around(Vec3::Z, aside * 0.06)
                * Quat::around(Vec3::X, tilt),
        );
        self.stand(part);
        self.pose.turn(rig, bone("chest"), self.hips.back(1.0) * Quat::around(Vec3::Y, -ahead * 0.24 * pace));
        self.pose.face(rig, bone("head"), Quat::around(Vec3::X, self.pitch.value * 0.7), 0.9);
        self.pose.turn(rig, bone("jaw"), Quat::around(Vec3::X, -(0.08 + 0.55 * up.max(slam))));
        for (side, sign) in [(".r", 1.0), (".l", -1.0)] {
            let [arm, fore] = ["arm", "fore"].map(|name| part.bone(&format!("{name}{side}")));
            let fist = part.spot(&format!("fist{side}"));
            // Arms go with the other leg.
            let swing = -ahead * sign * 0.50 * pace;
            let rest = Vec3::new(fist.x, 0.20 + (-ahead * sign).max(0.0) * 0.12 * pace, fist.z - swing);
            let high = Vec3::new(sign * 0.65, 2.5, -0.25);
            let low = Vec3::new(sign * 0.30, 0.55, -1.45);
            let goal = rest.blend(high, up).blend(low, slam);
            self.pose.reach(rig, [arm, fore], fist, goal, Vec3::new(sign * 0.9, 0.2, 0.8));
        }
    }

    fn draw(&self, kit: &Kit, scene: &mut Scene, who: Entity, eye: DVec3, tint: Vec3, own: bool) {
        let part = kit.body(self.kind);
        let at = (self.spot.at - eye).narrow();
        // Our own body would stand in the light of our own torch.
        let looks = || Body { hidden: own, casts: !own, ..Body::default() };
        let body = Body { id: who.to_bits(), at, turn: self.turn, tint, ..looks() };
        part.loaded.show(scene, body.clone(), self.pose.bones(&part.rig));
        if let Some(extra) = kit.extra(self.kind, who.to_bits()).filter(|_| !own) {
            // Its shadow lies in that of the body.
            let body = Body { id: who.to_bits() ^ 1 << 60, casts: false, ..body };
            extra.loaded.show(scene, body, self.pose.bones(&part.rig));
        }
        if let Some((weapon, gun_at, gun_turn)) = self.gun
            && let Some(tool) = kit.tool(weapon)
        {
            let id = who.to_bits() ^ 1 << 62;
            let (at, turn) = (at + self.turn.turn(gun_at), self.turn * gun_turn);
            tool.part.loaded.show(scene, Body { id, at, turn, ..looks() }, []);
        }
    }
}

/// An eye this close to a joint of a fallen body would see it from within, in metres.
const INSIDE: f32 = 0.45;

/// Goes up to 1 in `up` seconds and back to 0 in `down`.
pub fn blow(since: f32, up: f32, down: f32) -> f32 {
    let part = if since < up { since / up } else { 1.0 - (since - up) / down };
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// Degrees around right, up and back, as clips have them.
pub fn turn_of(degrees: Vec3) -> Quat {
    let around = |axis, angle: f32| Quat::around(axis, angle.to_radians());
    around(Vec3::Y, degrees.y) * around(Vec3::X, degrees.x) * around(Vec3::Z, degrees.z)
}

struct Fallen {
    kind: u32,
    who: u64,
    id: u64,
    limp: Limp,
    at: DVec3,
    turn: Quat,
    age: f32,
}

/// Everybody that can be seen, and everybody that fell.
#[derive(Default)]
pub struct Figures {
    all: HashMap<Entity, Figure>,
    fallen: Vec<Fallen>,
    /// How many ever fell. Someone can fall twice before the first body is gone.
    count: u64,
}

impl Figures {
    pub fn get_mut(&mut self, who: Entity) -> Option<&mut Figure> {
        self.all.get_mut(&who)
    }

    pub fn get(&self, who: Entity) -> Option<&Figure> {
        self.all.get(&who)
    }

    /// One picture further for one of them. Gives the feet that came down.
    pub fn advance(
        &mut self,
        kit: &Kit,
        who: Entity,
        kind: u32,
        now: &Now,
        seconds: f32,
        ground: Ground,
    ) -> Vec<DVec3> {
        if self.all.get(&who).is_some_and(|figure| figure.kind != kind || figure.away > 0.3) {
            self.all.remove(&who);
        }
        let figure = self.all.entry(who).or_insert_with(|| Figure::new(kit, kind, now));
        figure.advance(kit, now, seconds, ground);
        figure.steps()
    }

    /// Someone fell. The body starts from how it stood.
    pub fn fall(&mut self, kit: &Kit, who: Entity, kind: u32, spot: Spot, velocity: Vec3, push: Vec3) {
        let part = kit.body(kind);
        let seen = self.all.remove(&who).filter(|figure| figure.kind == kind);
        let (pose, spot, turn) = match seen {
            // As it was drawn, which on a wall is not upright.
            Some(figure) => (figure.pose, figure.spot, figure.turn),
            None => (Pose::rest(&part.rig), spot, spot.turn),
        };
        let inward = |way: Vec3| turn.inverse().turn(way);
        let hit = pose.at[part.rig.len().min(3) - 1];
        let limp = Limp::new(&part.rig, &pose, inward(velocity), inward(push), hit);
        if self.fallen.len() >= MOST_FALLEN {
            self.fallen.remove(0);
        }
        self.count += 1;
        self.fallen.push(Fallen {
            kind,
            who: who.to_bits(),
            id: 1 << 61 | self.count,
            limp,
            at: spot.at,
            turn,
            age: 0.0,
        });
    }

    pub fn fall_on(&mut self, kit: &Kit, seconds: f32, ground: Ground, eye: DVec3, scene: &mut Scene) {
        for figure in self.all.values_mut() {
            figure.away += seconds;
        }
        self.all.retain(|_, figure| figure.away < 3.0);
        self.fallen.retain(|fallen| fallen.age < LIES);
        for fallen in &mut self.fallen {
            fallen.age += seconds;
            let (at, turn) = (fallen.at, fallen.turn);
            let back = turn.inverse();
            if fallen.limp.still < 0.6 {
                fallen.limp.fall(back.turn(-Vec3::Y * 9.8), seconds, |from, to| {
                    let world = |point: Vec3| at + turn.turn(point).wide();
                    let (hit, facing) = ground(world(from), world(to))?;
                    Some((back.turn((hit - at).narrow()), back.turn(facing)))
                });
            }
            let part = kit.body(fallen.kind);
            // It sinks away at the end.
            let sinks = (fallen.age - LIES + 2.0).max(0.0) * 0.3;
            let from_eye = (at - eye).narrow() - Vec3::Y * sinks;
            let pose = fallen.limp.pose(&part.rig);
            // Whoever dies looks out of the own body for a moment. Then only mirrors show it.
            let inside = pose.at.iter().any(|joint| (from_eye + turn.turn(*joint)).length() < INSIDE);
            let body = Body {
                id: fallen.id,
                hidden: inside,
                casts: !inside,
                at: from_eye,
                turn,
                glow: (1.0 - fallen.age * 0.7).max(0.0),
                ..Body::default()
            };
            part.loaded.show(scene, body.clone(), pose.bones(&part.rig));
            if let Some(extra) = kit.extra(fallen.kind, fallen.who).filter(|_| !inside) {
                let body = Body { id: fallen.id | 1 << 60, casts: false, ..body };
                extra.loaded.show(scene, body, pose.bones(&part.rig));
            }
        }
    }

    /// `own` is what only mirrors show, because we look out of it.
    pub fn draw(&self, kit: &Kit, scene: &mut Scene, who: Entity, eye: DVec3, tint: Vec3, own: bool) {
        if let Some(figure) = self.all.get(&who) {
            figure.draw(kit, scene, who, eye, tint, own);
        }
    }
}
