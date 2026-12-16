//! Turns joints into the movements they do not allow.

use crate::{
    Joint, Strain, joint,
    solve::{Bar, Pin, Rows, STEPS, Soft},
};
use das_math::{DVec3, Quat, Vec3, atan2};

/// One end of a joint.
#[derive(Clone, Copy, Debug)]
pub struct End {
    pub solid: usize,
    /// Where it balances.
    pub middle: DVec3,
    pub at: DVec3,
    /// How the joint is turned there.
    pub turn: Quat,
}

/// Which part of the [`Strain`] a bar belongs to.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    Pull(Vec3),
    Twist(Vec3),
    Motor,
    /// The sign it is kept with.
    Limit(f32),
}

fn small_turn(turn: Quat) -> Vec3 {
    let side = 2.0_f32.copysign(turn.w);
    Vec3::new(turn.x, turn.y, turn.z) * side
}

/// What a joint does not allow: that a point leaves another, and single directions.
#[derive(Default)]
pub struct Bars {
    pub all: Vec<(Bar, Part)>,
    pub pins: Vec<Pin>,
}

pub fn bars(settings: &Joint, strain: &Strain, a: End, b: End, tick: f32, out: &mut Bars) {
    let seconds = tick / STEPS as f32;
    let stiff = Soft::spring(60.0, 5.0, seconds);
    let soft = if settings.soft > 0.0 { Soft::spring(settings.soft.min(60.0), 0.5, seconds) } else { stiff };
    let bar = |soft: Soft| Bar::new(a.solid, b.solid, soft);
    let apart = (a.at - b.at).narrow();
    let (arm_a, arm_b) = ((a.at - a.middle).narrow(), (b.at - b.middle).narrow());
    let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| b.turn.turn(axis));
    let off = small_turn(a.turn * b.turn.inverse());
    let moves = |way: Vec3, soft: Soft| Bar { way, arm_a, arm_b, off: apart.dot(way), ..bar(soft) };
    // Along an axis of `b`, seen from where `a` is now.
    let along = |way: Vec3, soft: Soft| Bar {
        way,
        arm_a,
        arm_b: (a.at - b.middle).narrow(),
        off: apart.dot(way),
        ..bar(soft)
    };
    let turns = |around: Vec3, off: f32| Bar { around, off, ..bar(stiff) };
    let mut add = |bar: Bar, part: Part| {
        let total = match part {
            Part::Pull(way) => strain.pull.dot(way),
            Part::Twist(way) => strain.twist.dot(way),
            Part::Motor => strain.motor,
            Part::Limit(sign) => (strain.limit * sign).max(0.0),
        };
        out.all.push((Bar { total: total.clamp(bar.least, bar.most), ..bar }, part));
    };
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    match settings.kind {
        joint::ROPE => {
            let long = apart.length();
            let way = -apart.direction_or(-Vec3::Y);
            let bar = Bar { off: settings.high - long, one_way: true, least: 0.0, ..moves(way, soft) };
            add(bar, Part::Limit(1.0));
            return;
        }
        joint::SLIDER => {
            [y, z].into_iter().for_each(|way| add(along(way, soft), Part::Pull(way)));
            axes.into_iter().for_each(|way| add(turns(way, off.dot(way)), Part::Twist(way)));
        }
        _ => out.pins.push(Pin {
            a: a.solid,
            b: b.solid,
            arm_a,
            arm_b,
            off: apart,
            soft,
            total: strain.pull,
            mass: Rows::default(),
        }),
    }
    if settings.kind == joint::WELD {
        axes.into_iter().for_each(|way| add(turns(way, off.dot(way)), Part::Twist(way)));
        return;
    }
    if settings.kind == joint::HINGE {
        let bent = x.cross(a.turn.turn(Vec3::X));
        [y, z].into_iter().for_each(|way| add(turns(way, bent.dot(way)), Part::Twist(way)));
    }
    let slides = settings.kind == joint::SLIDER;
    if !slides && settings.kind != joint::HINGE {
        return;
    }
    let now = if slides {
        apart.dot(x)
    } else {
        let up = a.turn.turn(Vec3::Y);
        atan2(up.dot(z), up.dot(y))
    };
    let free = |way: Vec3| if slides { along(way, stiff) } else { turns(way, 0.0) };
    if settings.power > 0.0 {
        let most = settings.power * seconds;
        add(Bar { speed: Some(settings.speed), least: -most, most, ..free(x) }, Part::Motor);
    }
    if settings.low < settings.high {
        for (sign, room) in [(1.0, now - settings.low), (-1.0, settings.high - now)] {
            let bar = Bar { off: room, one_way: true, least: 0.0, ..free(x * sign) };
            add(bar, Part::Limit(sign));
        }
    }
}

/// Reads the forces back, for the next tick.
pub fn strain(pin: Option<&Pin>, parts: &[(Bar, Part)]) -> Strain {
    let mut out = Strain { pull: pin.map_or(Vec3::ZERO, |pin| pin.total), ..Strain::default() };
    for (bar, part) in parts {
        match part {
            Part::Pull(way) => out.pull += *way * bar.total,
            Part::Twist(way) => out.twist += *way * bar.total,
            Part::Motor => out.motor = bar.total,
            Part::Limit(sign) => out.limit += sign * bar.total,
        }
    }
    out
}
