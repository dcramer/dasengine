//! Finds the forces that keep things from moving into each other.
//!
//! A tick is cut into small steps. In each, everything is pushed until nothing moves into anything else, then it
//! moves, then the push that only corrected a position is taken out again, so that it adds no speed.

use das_math::{Quat, Vec3};

/// Small steps in each tick.
pub const STEPS: u32 = 4;
/// Overlaps are pushed out no faster than this, in metres a second, so that nothing explodes.
const CALMEST: f32 = 3.0;
/// Slower than this, nothing bounces, or it would never lie still.
const BOUNCES_FROM: f32 = 1.0;
/// How firm things are. Firmer than this, towers begin to sway and never sleep. Softer, they sag.
const SWINGS: f32 = 30.0;
const DAMPING: f32 = 5.0;

/// A symmetric 3 by 3 matrix, by its rows.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rows(pub Vec3, pub Vec3, pub Vec3);

impl Rows {
    /// Different along each axis of something that is turned.
    pub fn turned(along: Vec3, turn: Quat) -> Self {
        let (x, y, z) = (turn.turn(Vec3::X), turn.turn(Vec3::Y), turn.turn(Vec3::Z));
        let row = |x_part: f32, y_part: f32, z_part: f32| {
            x * (along.x * x_part) + y * (along.y * y_part) + z * (along.z * z_part)
        };
        Self(row(x.x, y.x, z.x), row(x.y, y.y, z.y), row(x.z, y.z, z.z))
    }

    /// For a symmetric matrix. Zero if there is none.
    pub fn inverse(&self) -> Self {
        let (x, y, z) = (self.1.cross(self.2), self.2.cross(self.0), self.0.cross(self.1));
        let whole = self.0.dot(x);
        if whole.abs() > 1e-30 {
            let part = 1.0 / whole;
            return Self(x * part, y * part, z * part);
        }
        Self::default()
    }

    pub fn of(&self, v: Vec3) -> Vec3 {
        Vec3::new(self.0.dot(v), self.1.dot(v), self.2.dot(v))
    }
}

/// Something in the solver. What nothing can move has no `lightness`.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub velocity: Vec3,
    pub spin: Vec3,
    /// 1 divided by its mass.
    pub lightness: f32,
    pub loose: Rows,
    /// The pull on it in one small step.
    pub pull: Vec3,
    /// The part of its speed that is left after one small step.
    pub keeps: f32,
    /// How far it has come in this tick.
    pub moved: Vec3,
    pub turned: Quat,
}

impl Solid {
    pub const FIXED: Self = Self {
        velocity: Vec3::ZERO,
        spin: Vec3::ZERO,
        lightness: 0.0,
        loose: Rows(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO),
        pull: Vec3::ZERO,
        keeps: 1.0,
        moved: Vec3::ZERO,
        turned: Quat::NONE,
    };

    pub fn speed_at(&self, arm: Vec3) -> Vec3 {
        self.velocity + self.spin.cross(arm)
    }

    pub fn push(&mut self, arm: Vec3, impulse: Vec3) {
        self.velocity += impulse * self.lightness;
        self.spin += self.loose.of(arm.cross(impulse));
    }

    /// How easily a push at a point moves that point, both along `way`.
    fn give(&self, arm: Vec3, way: Vec3) -> f32 {
        self.lightness + self.loose.of(arm.cross(way)).cross(arm).dot(way)
    }
}

/// How strongly a correction works. Softer is calmer, and gives more.
#[derive(Clone, Copy, Debug)]
pub struct Soft {
    bias: f32,
    mass: f32,
    keep: f32,
}

impl Soft {
    const HARD: Self = Self { bias: 0.0, mass: 1.0, keep: 0.0 };

    /// A spring that swings so many times a second and is damped so much.
    pub fn spring(swings: f32, damping: f32, seconds: f32) -> Self {
        let omega = std::f32::consts::TAU * swings;
        let a = 2.0 * damping + seconds * omega;
        let b = seconds * omega * a;
        let c = 1.0 / (1.0 + b);
        Self { bias: omega / a, mass: b * c, keep: c }
    }
}

/// One point where two things touch.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub arm_a: Vec3,
    pub arm_b: Vec3,
    /// How far apart they are at the start.
    pub apart: f32,
    pub push: f32,
    pub slide: [f32; 2],
    /// How fast they met there.
    pub met: f32,
    /// All that it pushed in this tick.
    pub given: f32,
    mass: f32,
    slide_mass: [f32; 2],
}

/// Two things that touch.
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub a: usize,
    pub b: usize,
    /// From `b` towards `a`.
    pub normal: Vec3,
    pub ways: [Vec3; 2],
    pub friction: f32,
    pub bounce: f32,
    pub points: [Point; 4],
    pub count: usize,
    /// How far off the middle a round thing is pushed, in metres. That is what makes it stop rolling.
    pub rolls: f32,
    roll: Vec3,
    roll_mass: Rows,
}

impl Point {
    pub fn new(arm_a: Vec3, arm_b: Vec3, apart: f32) -> Self {
        let slide = [0.0; 2];
        Self { arm_a, arm_b, apart, push: 0.0, slide, met: 0.0, given: 0.0, mass: 0.0, slide_mass: slide }
    }
}

fn pair(solids: &mut [Solid], a: usize, b: usize) -> (Solid, Solid) {
    (solids[a], solids[b])
}

fn inverse(x: f32) -> f32 {
    if x > 1e-12 { 1.0 / x } else { 0.0 }
}

impl Contact {
    /// Two directions along the surface. Always the same two for the same normal.
    pub fn ways(normal: Vec3) -> [Vec3; 2] {
        let side = if normal.x.abs() < 0.7 { Vec3::X } else { Vec3::Y };
        let first = normal.cross(side).direction_or(Vec3::Z);
        [first, normal.cross(first)]
    }

    pub fn new(a: usize, b: usize, normal: Vec3) -> Self {
        let points = [Point::new(Vec3::ZERO, Vec3::ZERO, 0.0); 4];
        Self {
            a,
            b,
            normal,
            ways: Self::ways(normal),
            friction: 0.0,
            bounce: 0.0,
            points,
            count: 0,
            rolls: 0.0,
            roll: Vec3::ZERO,
            roll_mass: Rows::default(),
        }
    }

    fn prepare(&mut self, solids: &[Solid]) {
        let (a, b) = (&solids[self.a], &solids[self.b]);
        if self.rolls > 0.0 {
            let both = |way: Vec3| a.loose.of(way) + b.loose.of(way);
            self.roll_mass = Rows(both(Vec3::X), both(Vec3::Y), both(Vec3::Z)).inverse();
        }
        for point in &mut self.points[..self.count] {
            let give = |way: Vec3| a.give(point.arm_a, way) + b.give(point.arm_b, way);
            point.mass = inverse(give(self.normal));
            point.slide_mass = [inverse(give(self.ways[0])), inverse(give(self.ways[1]))];
            point.met = (a.speed_at(point.arm_a) - b.speed_at(point.arm_b)).dot(self.normal);
            // The distance along the normal is measured between the two points from here on.
            point.apart -= (point.arm_a - point.arm_b).dot(self.normal);
        }
    }

    fn start(&self, solids: &mut [Solid]) {
        let (mut a, mut b) = pair(solids, self.a, self.b);
        a.spin += a.loose.of(self.roll);
        b.spin -= b.loose.of(self.roll);
        for point in &self.points[..self.count] {
            let impulse =
                self.normal * point.push + self.ways[0] * point.slide[0] + self.ways[1] * point.slide[1];
            a.push(point.arm_a, impulse);
            b.push(point.arm_b, -impulse);
        }
        (solids[self.a], solids[self.b]) = (a, b);
    }

    fn solve(&mut self, solids: &mut [Solid], seconds: f32, soft: Option<Soft>) {
        let (mut a, mut b) = pair(solids, self.a, self.b);
        let moved = a.moved - b.moved;
        for point in &mut self.points[..self.count] {
            let now = moved + a.turned.turn(point.arm_a) - b.turned.turn(point.arm_b);
            let apart = point.apart + now.dot(self.normal);
            let (bias, soft) = if apart > 0.0 {
                // Not there yet. It may come just as far as that in this step.
                (apart / seconds, Soft::HARD)
            } else if let Some(soft) = soft {
                ((soft.bias * apart).max(-CALMEST), soft)
            } else {
                (0.0, Soft::HARD)
            };
            let speed = (a.speed_at(point.arm_a) - b.speed_at(point.arm_b)).dot(self.normal);
            let impulse = -point.mass * soft.mass * (speed + bias) - soft.keep * point.push;
            let push = (point.push + impulse).max(0.0);
            let impulse = self.normal * (push - point.push);
            point.push = push;
            a.push(point.arm_a, impulse);
            b.push(point.arm_b, -impulse);
        }
        for point in &mut self.points[..self.count] {
            let speed = a.speed_at(point.arm_a) - b.speed_at(point.arm_b);
            let mut slide = [0.0; 2];
            for i in 0..2 {
                slide[i] = point.slide[i] - point.slide_mass[i] * speed.dot(self.ways[i]);
            }
            let (long, most) =
                ((slide[0] * slide[0] + slide[1] * slide[1]).sqrt(), self.friction * point.push);
            if long > most {
                let part = most / long;
                slide = [slide[0] * part, slide[1] * part];
            }
            let impulse =
                self.ways[0] * (slide[0] - point.slide[0]) + self.ways[1] * (slide[1] - point.slide[1]);
            point.slide = slide;
            a.push(point.arm_a, impulse);
            b.push(point.arm_b, -impulse);
        }
        if self.rolls > 0.0 {
            let push: f32 = self.points[..self.count].iter().map(|point| point.push).sum();
            let roll = self.roll - self.roll_mass.of(a.spin - b.spin);
            let roll = roll.shortened_to(self.rolls * push);
            let impulse = roll - self.roll;
            self.roll = roll;
            a.spin += a.loose.of(impulse);
            b.spin -= b.loose.of(impulse);
        }
        (solids[self.a], solids[self.b]) = (a, b);
    }

    fn bounce(&mut self, solids: &mut [Solid]) {
        if self.bounce <= 0.0 {
            return;
        }
        let (mut a, mut b) = pair(solids, self.a, self.b);
        for point in &mut self.points[..self.count] {
            if point.met > -BOUNCES_FROM || point.given == 0.0 {
                continue;
            }
            let speed = (a.speed_at(point.arm_a) - b.speed_at(point.arm_b)).dot(self.normal);
            let push = (point.push - point.mass * (speed + self.bounce * point.met)).max(0.0);
            let impulse = self.normal * (push - point.push);
            point.given += push - point.push;
            point.push = push;
            a.push(point.arm_a, impulse);
            b.push(point.arm_b, -impulse);
        }
        (solids[self.a], solids[self.b]) = (a, b);
    }
}

/// One thing that a joint does not allow: a movement along `way`, a turn around it, or both at different points.
#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub a: usize,
    pub b: usize,
    /// Zero if only turning counts.
    pub way: Vec3,
    pub arm_a: Vec3,
    pub arm_b: Vec3,
    /// Zero if only moving counts.
    pub around: Vec3,
    /// How far off it is at the start, in metres or radians.
    pub off: f32,
    /// The least and most impulse in one small step.
    pub least: f32,
    pub most: f32,
    /// A motor wants this speed, and does not care where it is.
    pub speed: Option<f32>,
    pub soft: Soft,
    /// Only works when it is `off` below zero, as a limit does.
    pub one_way: bool,
    pub total: f32,
    /// Filled in by the solver.
    pub mass: f32,
}

impl Bar {
    pub fn new(a: usize, b: usize, soft: Soft) -> Self {
        Self {
            a,
            b,
            way: Vec3::ZERO,
            arm_a: Vec3::ZERO,
            arm_b: Vec3::ZERO,
            around: Vec3::ZERO,
            off: 0.0,
            least: f32::MIN,
            most: f32::MAX,
            speed: None,
            soft,
            one_way: false,
            total: 0.0,
            mass: 0.0,
        }
    }

    fn prepare(&mut self, solids: &[Solid]) {
        let (a, b) = (&solids[self.a], &solids[self.b]);
        let turns = a.loose.of(self.around).dot(self.around) + b.loose.of(self.around).dot(self.around);
        self.mass = inverse(a.give(self.arm_a, self.way) + b.give(self.arm_b, self.way));
        if self.around != Vec3::ZERO {
            self.mass = inverse(turns);
        }
        self.off -= (self.arm_a - self.arm_b).dot(self.way);
    }

    fn apply(&self, a: &mut Solid, b: &mut Solid, impulse: f32) {
        if self.around == Vec3::ZERO {
            a.push(self.arm_a, self.way * impulse);
            b.push(self.arm_b, self.way * -impulse);
        } else {
            a.spin += a.loose.of(self.around * impulse);
            b.spin -= b.loose.of(self.around * impulse);
        }
    }

    fn start(&self, solids: &mut [Solid]) {
        let (mut a, mut b) = pair(solids, self.a, self.b);
        self.apply(&mut a, &mut b, self.total);
        (solids[self.a], solids[self.b]) = (a, b);
    }

    fn solve(&mut self, solids: &mut [Solid], seconds: f32, correct: bool) {
        let (mut a, mut b) = pair(solids, self.a, self.b);
        let speed = if self.around == Vec3::ZERO {
            (a.speed_at(self.arm_a) - b.speed_at(self.arm_b)).dot(self.way)
        } else {
            (a.spin - b.spin).dot(self.around)
        };
        let off = if self.around == Vec3::ZERO {
            let now = a.moved - b.moved + a.turned.turn(self.arm_a) - b.turned.turn(self.arm_b);
            self.off + now.dot(self.way)
        } else {
            self.off + (small_turn(a.turned) - small_turn(b.turned)).dot(self.around)
        };
        let (bias, soft) = match self.speed {
            Some(wanted) => (-wanted, Soft::HARD),
            None if self.one_way && off > 0.0 => (off / seconds, Soft::HARD),
            None if correct => ((self.soft.bias * off).clamp(-CALMEST * 2.0, CALMEST * 2.0), self.soft),
            None => (0.0, Soft::HARD),
        };
        let impulse = -self.mass * soft.mass * (speed + bias) - soft.keep * self.total;
        let total = (self.total + impulse).clamp(self.least, self.most);
        let impulse = total - self.total;
        self.total = total;
        self.apply(&mut a, &mut b, impulse);
        (solids[self.a], solids[self.b]) = (a, b);
    }
}

/// The axis times the angle of a turn that is not large.
fn small_turn(turn: Quat) -> Vec3 {
    let side = 2.0_f32.copysign(turn.w);
    Vec3::new(turn.x, turn.y, turn.z) * side
}

/// Holds a point of one on a point of another. All three directions at once, because an arm mixes them.
#[derive(Clone, Copy, Debug)]
pub struct Pin {
    pub a: usize,
    pub b: usize,
    pub arm_a: Vec3,
    pub arm_b: Vec3,
    /// How far off it is at the start.
    pub off: Vec3,
    pub soft: Soft,
    pub total: Vec3,
    /// Filled in by the solver.
    pub mass: Rows,
}

impl Pin {
    fn prepare(&mut self, solids: &[Solid]) {
        let (a, b) = (&solids[self.a], &solids[self.b]);
        let give = |way: Vec3| {
            let one =
                |solid: &Solid, arm: Vec3| way * solid.lightness + solid.loose.of(arm.cross(way)).cross(arm);
            one(a, self.arm_a) + one(b, self.arm_b)
        };
        self.mass = Rows(give(Vec3::X), give(Vec3::Y), give(Vec3::Z)).inverse();
        self.off -= self.arm_a - self.arm_b;
    }

    fn start(&self, solids: &mut [Solid]) {
        solids[self.a].push(self.arm_a, self.total);
        solids[self.b].push(self.arm_b, -self.total);
    }

    fn solve(&mut self, solids: &mut [Solid], correct: bool) {
        let (mut a, mut b) = pair(solids, self.a, self.b);
        let speed = a.speed_at(self.arm_a) - b.speed_at(self.arm_b);
        let (bias, soft) = if correct {
            let now = a.moved - b.moved + a.turned.turn(self.arm_a) - b.turned.turn(self.arm_b);
            (((self.off + now) * self.soft.bias).shortened_to(CALMEST * 2.0), self.soft)
        } else {
            (Vec3::ZERO, Soft::HARD)
        };
        let impulse = self.mass.of(speed + bias) * -soft.mass - self.total * soft.keep;
        self.total += impulse;
        a.push(self.arm_a, impulse);
        b.push(self.arm_b, -impulse);
        (solids[self.a], solids[self.b]) = (a, b);
    }
}

pub fn solve(solids: &mut [Solid], contacts: &mut [Contact], pins: &mut [Pin], bars: &mut [Bar], tick: f32) {
    let seconds = tick / STEPS as f32;
    contacts.iter_mut().for_each(|contact| contact.prepare(solids));
    pins.iter_mut().for_each(|pin| pin.prepare(solids));
    bars.iter_mut().for_each(|bar| bar.prepare(solids));
    // Against what cannot give way it may be stiffer.
    let (between, against) =
        (Soft::spring(SWINGS, DAMPING, seconds), Soft::spring(SWINGS * 2.0, DAMPING, seconds));
    let fixed: Vec<bool> = solids.iter().map(|solid| solid.lightness == 0.0).collect();
    for _ in 0..STEPS {
        for solid in solids.iter_mut().filter(|solid| solid.lightness > 0.0) {
            solid.velocity = (solid.velocity + solid.pull) * solid.keeps;
            solid.spin = solid.spin * solid.keeps;
        }
        pins.iter().for_each(|pin| pin.start(solids));
        bars.iter().for_each(|bar| bar.start(solids));
        contacts.iter().for_each(|contact| contact.start(solids));
        bars.iter_mut().for_each(|bar| bar.solve(solids, seconds, true));
        pins.iter_mut().for_each(|pin| pin.solve(solids, true));
        for contact in contacts.iter_mut() {
            let soft = if fixed[contact.a] || fixed[contact.b] { against } else { between };
            contact.solve(solids, seconds, Some(soft));
        }
        for solid in solids.iter_mut() {
            solid.moved += solid.velocity * seconds;
            if solid.spin != Vec3::ZERO {
                solid.turned = solid.turned.spun(solid.spin, seconds);
            }
        }
        bars.iter_mut().for_each(|bar| bar.solve(solids, seconds, false));
        pins.iter_mut().for_each(|pin| pin.solve(solids, false));
        for contact in contacts.iter_mut() {
            contact.solve(solids, seconds, None);
            contact.points[..contact.count].iter_mut().for_each(|point| point.given += point.push);
        }
    }
    contacts.iter_mut().for_each(|contact| contact.bounce(solids));
}
