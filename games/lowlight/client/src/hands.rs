//! What you see of yourself: hands and a gun, or claws. All of it is in the space of the eye.

use crate::{
    figures::{blow, turn_of},
    kit::{Kit, Part},
};
use das_combat::Arms;
use das_math::{Quat, Vec3, sin};
use das_motion::{Pose, Spring, Spring3};
use das_render::{Body, Item, Scene};
use lowlight_shared::kinds;
use std::f32::consts::TAU;

/// Nothing else in the picture has these.
const HANDS: u64 = 1 << 60;
const GUN: u64 = HANDS + 1;

const SCREEN: u64 = HANDS + 2;

/// Metres from the eye to the sight of a weapon that one looks along. Closer, and the screen behind it is cut off, so that
/// 29 looks like 70.
const AIMED_AT: f32 = 0.30;
/// Degrees. As in `art/rifle.py`.
const SCREEN_LEANS: f32 = 34.0;

/// Which of its seven strokes a digit has: top, upper right, lower right, bottom, lower left, upper left, middle.
const STROKES: [u8; 10] = [
    0b011_1111, 0b000_0110, 0b101_1011, 0b100_1111, 0b110_0110, 0b110_1101, 0b111_1101, 0b000_0111,
    0b111_1111, 0b110_1111,
];

/// Two digits and a bar on a small screen that looks along Z, with its middle at `at`.
fn screen(rounds: u32, most: u32, at: Vec3, turn: Quat, scene: &mut Scene) {
    let part = rounds as f32 / most.max(1) as f32;
    let color = if part > 0.25 { Vec3::new(0.35, 0.85, 1.0) } else { Vec3::new(1.0, 0.16, 0.06) };
    let mut stroke = |number: u64, middle: Vec3, size: Vec3| {
        scene.items.push(Item {
            id: SCREEN + number,
            at: at + turn.turn(middle),
            turn,
            size,
            color,
            glow: 2.2,
            ..Item::default()
        });
    };
    const HIGH: f32 = 0.0205;
    const WIDE: f32 = 0.0112;
    const THICK: f32 = 0.0021;
    for (place, digit) in [(rounds / 10) % 10, rounds % 10].into_iter().enumerate() {
        let x = (place as f32 - 0.5) * 0.0190;
        let (side, half) = (WIDE * 0.5, HIGH * 0.25);
        let strokes = [
            (0.0, HIGH * 0.5, true),
            (side, half, false),
            (side, -half, false),
            (0.0, -HIGH * 0.5, true),
            (-side, -half, false),
            (-side, half, false),
            (0.0, 0.0, true),
        ];
        for (index, (right, up, lies)) in strokes.into_iter().enumerate() {
            if STROKES[digit as usize] >> index & 1 == 1 {
                let long = if lies { WIDE - THICK * 1.3 } else { HIGH * 0.5 - THICK * 1.3 };
                let size = if lies { Vec3::new(long, THICK, 0.0006) } else { Vec3::new(THICK, long, 0.0006) };
                stroke((place * 7 + index) as u64, Vec3::new(x + right, up + 0.0022, 0.0), size);
            }
        }
    }
    const BAR: f32 = 0.046;
    if part > 0.0 {
        let long = BAR * part.min(1.0);
        stroke(14, Vec3::new((long - BAR) * 0.5, -0.0135, 0.0), Vec3::new(long, 0.0016, 0.0006));
    }
}

#[derive(Default)]
pub struct Hands {
    weapon: u32,
    /// Seconds since this weapon came up.
    up: f32,
    /// Seconds since the last use, and how often.
    since: f32,
    uses: u32,
    lag: Spring3,
    back: Spring,
    rise: Spring,
    roll: Spring,
    fall: Spring,
    run: Spring,
    /// 1 when the eye looks along the weapon.
    aim: Spring,
    bolt: f32,
    walked: f32,
    going: f32,
    /// Moves the camera with each shot, a little.
    pub shake: Spring3,
    /// How much of all that the player does not want, from 0 to 1.
    pub calm: f32,
    /// The end of the barrel, from the eye and in its space.
    pub muzzle: Vec3,
    pub shell: Vec3,
}

/// What moves the hands in this picture.
pub struct Moves {
    /// Radians that the eye turned, to the left and up.
    pub looked: (f32, f32),
    /// Metres a second, in the eye's space.
    pub velocity: Vec3,
    pub on_ground: bool,
    pub runs: bool,
    pub aims: bool,
}

/// How hard a weapon kicks: back in metres a second, up in radians a second.
fn kick_of(weapon: u32) -> (f32, f32) {
    match weapon {
        kinds::RIFLE => (0.75, 1.0),
        kinds::PISTOL => (1.0, 3.4),
        kinds::SHOTGUN => (2.4, 5.0),
        kinds::LAUNCHER => (2.2, 3.4),
        kinds::TORCH => (0.05, 0.0),
        _ => (0.0, 0.0),
    }
}

impl Hands {
    pub fn used(&mut self, weapon: u32) {
        self.since = 0.0;
        self.uses = self.uses.wrapping_add(1);
        let (back, up) = kick_of(weapon);
        let side = if self.uses.wrapping_mul(0x9e37_79b9) >> 31 == 0 { 1.0 } else { -1.0 };
        self.back.speed += back;
        self.rise.speed += up;
        self.roll.speed += side * up * 0.35;
        self.shake.speed += Vec3::new(up * 0.11, side * up * 0.04, 0.0);
        if weapon >= kinds::BITE {
            self.shake.speed += Vec3::new(-0.35, side * 0.25, side * 0.3);
        }
        self.bolt = 1.0;
    }

    /// Uses the tool right now.
    pub fn works(&self) -> bool {
        self.since < 0.25
    }

    /// Something shook the ground, or us.
    pub fn jolt(&mut self, amount: f32) {
        let side = if self.uses.is_multiple_of(2) { 1.0 } else { -1.0 };
        self.uses = self.uses.wrapping_add(1);
        self.shake.speed += Vec3::new(amount, side * amount * 0.6, side * amount * 0.8);
    }

    pub fn advance(&mut self, weapon: u32, moves: &Moves, seconds: f32) {
        if weapon != self.weapon {
            (self.weapon, self.up) = (weapon, 0.0);
        }
        self.up += seconds;
        self.since += seconds;
        let rate = 1.0 / seconds.max(1e-3);
        let (left, up) = (moves.looked.0 * rate, moves.looked.1 * rate);
        let lag = Vec3::new(left.clamp(-6.0, 6.0) * 0.008, -up.clamp(-6.0, 6.0) * 0.007, 0.0);
        self.lag.follow(lag + moves.velocity * -0.0025, 2.6, 0.75, seconds);
        self.back.follow(0.0, 5.5, 0.8, seconds);
        self.rise.follow(0.0, 4.5, 0.75, seconds);
        self.roll.follow(0.0, 4.0, 0.6, seconds);
        self.shake.follow(Vec3::ZERO, 4.0, 0.7, seconds);
        self.fall.follow((-moves.velocity.y * 0.006).clamp(-0.05, 0.05), 2.2, 0.6, seconds);
        self.run.follow(if moves.runs && self.since > 0.4 { 1.0 } else { 0.0 }, 2.0, 1.0, seconds);
        self.aim.follow(if moves.aims { 1.0 } else { 0.0 }, 3.2, 1.0, seconds);
        self.bolt = (self.bolt - seconds * 16.0).max(0.0);
        let speed = if moves.on_ground { moves.velocity.length() } else { 0.0 };
        self.going += ((speed / 4.6).min(1.3) - self.going) * (seconds * 7.0).min(1.0);
        self.walked = (self.walked + seconds * (0.35 + speed * 0.27)).fract();
    }

    /// The part of the usual field of view that is left while one aims.
    pub fn narrows(&self) -> f32 {
        1.0 - 0.30 * self.aim.value.clamp(0.0, 1.0)
    }

    /// How the eye moves with the body.
    pub fn eye(&self) -> (Vec3, Quat) {
        let step = self.walked * TAU;
        let wanted = 1.0 - self.calm;
        let bob = Vec3::new(sin(step) * 0.010, -sin(step * 2.0).abs() * 0.014, 0.0) * (self.going * wanted);
        let shake = self.shake.value * wanted;
        let turn = Quat::around(Vec3::X, shake.x)
            * Quat::around(Vec3::Y, shake.y)
            * Quat::around(Vec3::Z, shake.z + sin(step) * 0.0022 * self.going * wanted);
        (bob, turn)
    }

    pub fn draw(&mut self, kit: &Kit, kind: u32, arms: &Arms, eye: Quat, scene: &mut Scene) {
        let part = &kit.own[(kind.max(1) as usize - 1).min(kit.own.len() - 1)];
        match kind {
            kinds::WARDEN => self.draw_gun(kit, part, arms, eye, scene),
            kinds::BRUTE => self.draw_fists(part, eye, scene),
            _ => self.draw_claws(part, kind, eye, scene),
        }
    }

    fn sway(&self) -> Vec3 {
        let step = self.walked * TAU;
        let slow = (self.up * 0.23).fract() * TAU;
        let bob = Vec3::new(sin(step) * 0.011, sin(step * 2.0) * 0.009, sin(step * 2.0 + 1.0) * 0.005);
        let breath = Vec3::new(sin(slow) * 0.0012, sin(slow * 2.0) * 0.0016, 0.0);
        self.lag.value + bob * self.going + breath + Vec3::Y * self.fall.value
    }

    fn draw_gun(&mut self, kit: &Kit, part: &Part, arms: &Arms, eye: Quat, scene: &mut Scene) {
        let weapon = arms.in_hand();
        let Some(tool) = kit.tool(weapon) else { return };
        let hold = match weapon {
            kinds::PISTOL => Vec3::new(0.085, -0.155, -0.46),
            kinds::TORCH => Vec3::new(0.145, -0.175, -0.42),
            kinds::LAUNCHER => Vec3::new(0.140, -0.225, -0.42),
            _ => Vec3::new(0.120, -0.205, -0.42),
        };
        let spot = |name| tool.part.spot(name);
        let aim = self.aim.value.clamp(0.0, 1.0);
        // Then the sight is in the middle of the picture.
        let along = -(spot("sight") + Vec3::Z * AIMED_AT);
        let hold = hold.blend(along, aim);
        let sway = self.sway() * (1.0 - aim * 0.85);
        // It comes up from below.
        let ready = 1.0 - blow(self.up.min(0.28), 0.28, 1.0);
        let run = self.run.value;
        let mut at = hold + sway + Vec3::new(0.0, -0.30 * ready, self.back.value * 0.55);
        at += Vec3::new(-0.05, -0.045, 0.05) * run;
        let mut turn = Quat::around(Vec3::Y, 0.02 * (1.0 - aim) + sway.x * 1.4 + run * 0.62)
            * Quat::around(
                Vec3::X,
                self.rise.value * (0.35 - 0.27 * aim) + sway.y * 1.2 - ready * 0.9 - run * 0.42,
            )
            * Quat::around(Vec3::Z, self.roll.value * 0.3 + sway.x * 1.6 + run * 0.15);
        let mut left = spot("left");
        let mut clip = Vec3::ZERO;
        let mut bolt = Vec3::Z * (self.bolt * if weapon == kinds::PISTOL { 0.03 } else { 0.045 });
        if weapon == kinds::SHOTGUN {
            // The pump goes back and forth after each shot.
            bolt = Vec3::Z * (0.10 * blow(self.since - 0.22, 0.14, 0.18));
            left += bolt;
        }
        if weapon == kinds::TORCH {
            bolt = Vec3::ZERO;
        }
        if arms.reloading > 0.0 {
            // The weapon may take longer than the clip was drawn for.
            let time = tool.reload.seconds - arms.reloading;
            let track = |name| tool.reload.at(name, time);
            turn = turn * turn_of(track("gun.turn"));
            at += track("gun.at");
            left = left.blend(spot("clip") + track("left.at"), track("left.on").x);
            clip = track("clip.at");
            bolt += track("bolt.at");
        }
        let rig = &tool.part.rig;
        let mut pose = Pose::rest(rig);
        pose.shift(rig, tool.part.bone("clip"), clip);
        pose.shift(rig, tool.part.bone("bolt"), bolt);
        (self.muzzle, self.shell) = (at + turn.turn(spot("muzzle")), at + turn.turn(spot("shell")));
        let body = Body { id: GUN, casts: false, at: eye.turn(at), turn: eye * turn, ..Body::default() };
        tool.part.loaded.show(scene, body, pose.bones(rig));
        if weapon == kinds::RIFLE {
            let most = kinds::arm(weapon).map_or(0, |arm| arm.weapon.rounds);
            let lean = turn * Quat::around(Vec3::X, -SCREEN_LEANS.to_radians());
            let front = at + turn.turn(spot("screen")) + lean.turn(Vec3::Z * 0.0012);
            screen(u32::from(arms.rounds().0), most, eye.turn(front), eye * lean, scene);
            // The dot in the sight.
            scene.items.push(Item {
                id: SCREEN + 20,
                at: eye.turn(at + turn.turn(spot("sight"))),
                turn: eye * turn,
                size: Vec3::new(0.0011, 0.0011, 0.0002),
                rounding: 0.0005,
                color: Vec3::new(1.0, 0.12, 0.04),
                glow: 5.0,
                ..Item::default()
            });
        }

        // The arms' model stands so that its shoulders are below and beside the eye.
        let own = Vec3::new(0.0, -1.74, -0.04);
        let rig = &part.rig;
        let mut pose = Pose::rest(rig);
        let bone = |name| part.bone(name);
        // Turned a little to the right, which brings the left shoulder forward.
        pose.shift(rig, bone("arm.r"), Vec3::new(0.0, 0.0, 0.06));
        pose.shift(rig, bone("arm.l"), Vec3::new(0.06, -0.03, -0.24));
        let right = at + turn.turn(Vec3::new(0.0, -0.01, 0.015)) - own;
        let other = at + turn.turn(left) - own;
        let palms = [part.spot("palm.r"), part.spot("palm.l")];
        pose.reach(rig, [bone("arm.r"), bone("fore.r")], palms[0], right, Vec3::new(0.9, -1.0, 0.3));
        pose.reach(rig, [bone("arm.l"), bone("fore.l")], palms[1], other, Vec3::new(-0.9, -1.0, 0.1));
        let body = Body { id: HANDS, casts: false, at: eye.turn(own), turn: eye, ..Body::default() };
        part.loaded.show(scene, body, pose.bones(rig));
    }

    fn draw_claws(&mut self, part: &Part, kind: u32, eye: Quat, scene: &mut Scene) {
        let rig = &part.rig;
        let spits = kind == kinds::SPITTER;
        let own = if spits { Vec3::new(0.0, -0.86, -0.02) } else { Vec3::new(0.0, -0.66, 0.0) };
        let sway = self.sway();
        let strike = blow(self.since, 0.07, 0.30);
        let mut pose = Pose::rest(rig);
        for (side, sign) in [(".r", 1.0), (".l", -1.0)] {
            let [first, upper, lower] =
                ["front1", "front2", "front3"].map(|name| part.bone(&format!("{name}{side}")));
            let tip = part.spot(&format!("front{side}"));
            // One claw after the other while it walks.
            let step = self.walked * TAU + if sign > 0.0 { 0.0 } else { TAU / 2.0 };
            let lift = Vec3::new(0.0, sin(step).max(0.0) * 0.05, -das_math::cos(step) * 0.07) * self.going;
            let rest = Vec3::new(sign * 0.27, -0.33, -0.56) + lift;
            let hit = Vec3::new(sign * 0.05, -0.10, -0.74);
            let goal = rest.blend(hit, if spits { 0.0 } else { strike }) + sway * 1.5 - own;
            pose.turn(rig, first, Quat::around(Vec3::Y, -sign * 0.25));
            // Seen from right above, a thigh looks like a ball. So the hips are below the picture.
            let hip =
                if spits { Vec3::new(sign * 0.10, -0.16, 0.06) } else { Vec3::new(sign * 0.08, -0.13, 0.05) };
            pose.shift(rig, first, hip);
            pose.reach(rig, [upper, lower], tip, goal, Vec3::new(sign * 0.6, 1.0, 0.2));
        }
        self.muzzle = Vec3::new(0.0, -0.12, -0.45);
        let body = Body { id: HANDS, casts: false, at: eye.turn(own), turn: eye, ..Body::default() };
        part.loaded.show(scene, body, pose.bones(rig));
    }

    fn draw_fists(&mut self, part: &Part, eye: Quat, scene: &mut Scene) {
        let rig = &part.rig;
        let own = Vec3::new(0.0, -2.12, 0.42);
        let sway = self.sway() * 2.2;
        let mut pose = Pose::rest(rig);
        for (side, sign) in [(".r", 1.0), (".l", -1.0)] {
            let mine = (self.uses.is_multiple_of(2)) == (sign > 0.0);
            let since = if mine { self.since } else { 10.0 };
            let up = blow(since, 0.10, 0.10);
            let slam = if since < 0.09 { 0.0 } else { blow(since - 0.09, 0.09, 0.45) };
            let step = self.walked * TAU;
            let swing = Vec3::new(0.0, sin(step * 2.0) * 0.03, sin(step) * sign * 0.14) * self.going;
            let rest = Vec3::new(sign * 0.62, -0.66, -0.95) + swing;
            let high = Vec3::new(sign * 0.62, 0.30, -0.80);
            let low = Vec3::new(sign * 0.02, -0.42, -1.45);
            let goal = rest.blend(high, up).blend(low, slam) + sway - own;
            let [arm, fore] = ["arm", "fore"].map(|name| part.bone(&format!("{name}{side}")));
            let fist = part.spot(&format!("fist{side}"));
            pose.reach(rig, [arm, fore], fist, goal, Vec3::new(sign, 0.1, 0.4));
        }
        self.muzzle = Vec3::new(0.0, -0.2, -0.8);
        let body = Body { id: HANDS, casts: false, at: eye.turn(own), turn: eye, ..Body::default() };
        part.loaded.show(scene, body, pose.bones(rig));
    }
}
