use crate::cloth::{Around, JUMP, Round, SKIN};
use das_math::{DVec3, Quat, Vec3, exp};
use das_model::Mesh;
use std::f32::consts::TAU;

/// Seconds of one small step. A longer picture takes more of them, up to a limit.
const STEP: f32 = 1.0 / 120.0;
const MOST_STEPS: u32 = 8;
/// How often each step makes all lengths right again.
const ROUNDS: usize = 2;

/// Something soft: flesh, jelly, a cushion, a full sack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flesh {
    /// The box around it, seen from what it belongs to. Metres.
    pub low: Vec3,
    pub high: Vec3,
    /// How many points move by themselves along each side. No more than 255 together.
    pub points: [usize; 3],
    /// How often it swings in a second: 2 is a large jelly, 5 a belly, 12 hard rubber.
    pub swings: f32,
    /// How soon it comes to rest: 0.1 wobbles for long, 1 not at all.
    pub calms: f32,
}

impl Flesh {
    pub const START: Self = Self {
        low: Vec3::new(-0.5, 0.0, -0.5),
        high: Vec3::new(0.5, 1.0, 0.5),
        points: [4, 4, 4],
        swings: 3.0,
        calms: 0.15,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tie {
    ends: [usize; 2],
    long: f32,
}

/// A soft body that wobbles, gives way to what presses on it and bulges elsewhere. It is only for the eye: what people
/// bump into stays as the server says. To the renderer it is a body with a bone for each point.
///
/// ```
/// use das_math::{DVec3, Quat, Vec3};
/// use das_motion::{Around, Flesh, Soft};
/// use das_model::Mesh;
///
/// let mut egg = Soft::new(&Flesh::START).unwrap();
/// // Its foot has grown onto the ground.
/// egg.hold(|at| at.y < 0.01);
/// // Once, for any mesh inside of its box.
/// egg.bind(&mut Mesh::default());
/// egg.hit(Vec3::new(0.0, 0.8, 0.5), Vec3::new(0.0, 0.0, -4.0), 0.5);
/// // In every picture.
/// let around = Around { seconds: 1.0 / 60.0, gravity: Vec3::new(0.0, -9.8, 0.0), ..Around::default() };
/// egg.step(DVec3::ZERO, Quat::NONE, &around);
/// assert_eq!(egg.bones().count(), 64);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Soft {
    flesh: Flesh,
    /// Where its points are and were, from what it belongs to, in the directions of the place.
    at: Vec<Vec3>,
    before: Vec<Vec3>,
    held: Vec<bool>,
    ties: Vec<Tie>,
    from: Option<(DVec3, Quat)>,
    left: f32,
}

impl Soft {
    /// # Errors
    /// If it has no size, fewer than two points along a side, or more than 255 in all.
    pub fn new(flesh: &Flesh) -> Result<Self, String> {
        let flesh = *flesh;
        let [x, y, z] = flesh.points;
        let count = x.saturating_mul(y).saturating_mul(z);
        if x < 2 || y < 2 || z < 2 || count > 255 {
            return Err(format!(
                "something soft needs 2 by 2 by 2 to 255 points, and this has {x} by {y} by {z}"
            ));
        }
        let size = flesh.high - flesh.low;
        let least = size.x.min(size.y).min(size.z);
        if !size.is_finite() || !flesh.low.is_finite() || least < 0.01 {
            return Err(format!(
                "something soft needs at least 1 cm on each side, and its sides are {:?}",
                size.to_array()
            ));
        }
        if !(0.2..=30.0).contains(&flesh.swings) || !(0.0..=2.0).contains(&flesh.calms) {
            return Err(format!(
                "something soft swings 0.2 to 30 times a second and calms from 0 to 2. This has {} and {}",
                flesh.swings, flesh.calms
            ));
        }
        let at: Vec<Vec3> = (0..count).map(|point| flesh.rest(point)).collect();
        // All neighbours, also across: that is what lets it bulge when it is pressed flat.
        let mut ties = Vec::new();
        for a in 0..count {
            for b in a + 1..count {
                let (one, other) = (flesh.cell(a), flesh.cell(b));
                if (0..3).all(|i| one[i].abs_diff(other[i]) < 2) {
                    ties.push(Tie { ends: [a, b], long: at[a].distance(at[b]) });
                }
            }
        }
        Ok(Self { flesh, before: at.clone(), held: vec![false; count], at, ties, from: None, left: 0.0 })
    }

    /// Points that never move by themselves, such as where it has grown onto something.
    pub fn hold(&mut self, which: impl Fn(Vec3) -> bool) {
        for (point, held) in self.held.iter_mut().enumerate() {
            *held = which(self.flesh.rest(point));
        }
    }

    /// Something hits it at `from`, seen from what it belongs to. Flesh right there gets `speed`, in metres a second, and
    /// less up to `radius` metres away.
    pub fn hit(&mut self, from: Vec3, speed: Vec3, radius: f32) {
        if !from.is_finite() || !speed.is_finite() || radius.is_nan() || radius <= 0.0 {
            return;
        }
        let turn = self.from.map_or(Quat::NONE, |(_, turn)| turn);
        let (from, speed) = (turn.turn(from), turn.turn(speed.shortened_to(30.0)));
        for (at, before) in self.at.iter().zip(&mut self.before) {
            let near = (1.0 - at.distance(from) / radius).max(0.0);
            *before -= speed * (near * (2.0 - near) * STEP);
        }
    }

    /// Whether it still moves enough to be seen. What is at rest need not be stepped.
    pub fn moves(&self) -> bool {
        let turn = self.from.map_or(Quat::NONE, |(_, turn)| turn);
        self.at.iter().zip(&self.before).enumerate().any(|(point, (at, before))| {
            at.distance(*before) > 0.02 * STEP || at.distance(turn.turn(self.flesh.rest(point))) > 0.05
        })
    }

    /// One picture further. `at` and `turn` are where the thing is that it belongs to, in its place.
    pub fn step(&mut self, at: DVec3, turn: Quat, around: &Around) {
        let sound = at.is_finite() && turn.to_array().iter().all(|part| part.is_finite());
        if !sound || !around.gravity.is_finite() {
            return;
        }
        let Some((from, faced)) = self.from.filter(|(from, _)| from.distance(at) < f64::from(JUMP)) else {
            let by = turn * self.from.map_or(Quat::NONE, |(_, faced)| faced.inverse());
            for point in self.at.iter_mut().chain(&mut self.before) {
                *point = by.turn(*point);
            }
            self.from = Some((at, turn));
            return;
        };
        let seconds = if around.seconds.is_finite() { around.seconds.max(0.0) } else { 0.0 };
        self.left = (self.left + seconds).min(STEP * MOST_STEPS as f32);
        let steps = (self.left / STEP) as u32;
        if steps == 0 {
            return;
        }
        self.left -= STEP * steps as f32;
        let shift = (at - from).narrow() * (1.0 / steps as f32);
        let gravity = around.gravity.shortened_to(200.0);
        for step in 1..=steps {
            for point in self.at.iter_mut().chain(&mut self.before) {
                *point -= shift;
            }
            self.small_step(faced.blend(turn, step as f32 / steps as f32), gravity, around);
        }
        self.from = Some((at, turn));
    }

    fn small_step(&mut self, turn: Quat, gravity: Vec3, around: &Around) {
        let fast = self.flesh.swings * TAU;
        let keeps = exp(-2.0 * self.flesh.calms.min(1.0) * fast * STEP);
        // It was formed under its own weight, so only what is more than that bends it.
        let sags = gravity * 0.1;
        for point in 0..self.at.len() {
            let home = turn.turn(self.flesh.rest(point));
            if self.held[point] {
                (self.at[point], self.before[point]) = (home, home);
                continue;
            }
            let goes = ((self.at[point] - self.before[point]) * keeps).shortened_to(0.3);
            self.before[point] = self.at[point];
            let back = (home - self.at[point]) * (fast * STEP * fast * STEP).min(0.5);
            self.at[point] += goes + back + sags * (STEP * STEP);
        }
        self.bulge();
        for round in 0..ROUNDS {
            for i in 0..self.ties.len() {
                // There and back, or the order alone would push it to one side.
                let tie = self.ties[if round % 2 == 0 { i } else { self.ties.len() - 1 - i }];
                let [a, b] = tie.ends;
                let shares = [a, b].map(|end| if self.held[end] { 0.0 } else { 1.0 });
                let all = shares[0] + shares[1];
                let way = self.at[b] - self.at[a];
                let long = way.length();
                if all == 0.0 || long < 1e-6 {
                    continue;
                }
                let fix = way * ((long - tie.long) / long * 0.12 / all);
                self.at[a] += fix * shares[0];
                self.at[b] -= fix * shares[1];
            }
            self.give_way(turn, around);
        }
    }

    /// Flesh does not get less. What is pressed away on one side comes out on the others.
    fn bulge(&mut self) {
        let [wide, tall, deep] = self.flesh.points;
        let mut volume = 0.0;
        for point in 0..self.at.len() {
            let [x, y, z] = self.flesh.cell(point);
            if x + 1 < wide && y + 1 < tall && z + 1 < deep {
                let from = self.at[point];
                let [a, b, c] = [1, wide, wide * tall].map(|step| self.at[point + step] - from);
                volume += a.cross(b).dot(c);
            }
        }
        let size = self.flesh.high - self.flesh.low;
        let part = (volume / (size.x * size.y * size.z)).clamp(0.3, 1.5);
        if (part - 1.0).abs() < 0.005 {
            return;
        }
        let count = self.at.len() as f32;
        let middle = self.at.iter().fold(Vec3::ZERO, |sum, at| sum + *at) * (1.0 / count);
        let grows = (1.0 - part) * 0.08;
        for (at, _) in self.at.iter_mut().zip(&self.held).filter(|(_, held)| !**held) {
            *at += (*at - middle) * grows;
        }
    }

    fn give_way(&mut self, turn: Quat, around: &Around) {
        if cfg!(fault = "soft_things_are_hard") {
            return;
        }
        let near = |at: Vec3| at.is_finite() && at.length() < 1000.0;
        let fits =
            |solid: &&Round| near(solid.a) && near(solid.b) && solid.radius > 0.0 && solid.radius < 1000.0;
        for solid in around.solids.iter().filter(fits) {
            let (a, b) = (turn.turn(solid.a), turn.turn(solid.b));
            for (at, _) in self.at.iter_mut().zip(&self.held).filter(|(_, held)| !**held) {
                let line = b - a;
                let part = ((*at - a).dot(line) / line.dot(line).max(1e-9)).clamp(0.0, 1.0);
                let away = *at - (a + line * part);
                let deep = solid.radius + SKIN - away.length();
                if deep > 0.0 {
                    *at += away.direction_or(Vec3::Y) * deep;
                }
            }
        }
        if let Some((ground, up)) = around.floor.filter(|(at, up)| near(*at) && near(*up)) {
            let (ground, up) = (turn.turn(ground), turn.turn(up));
            for (at, before) in self.at.iter_mut().zip(&mut self.before) {
                let deep = (ground - *at).dot(up);
                if deep > 0.0 {
                    *at += up * deep;
                    // It rubs.
                    *before = *at - (*at - *before).along_plane(up) * 0.7;
                }
            }
        }
    }

    /// Where a point of the flesh is now, seen from what it belongs to. `rest` is where it is at rest.
    pub fn point(&self, rest: Vec3) -> Vec3 {
        let turn = self.from.map_or(Quat::NONE, |(_, turn)| turn);
        let sum = self.flesh.corners(rest).into_iter().fold(Vec3::ZERO, |sum, (point, share)| {
            sum + (self.at[point] + turn.turn(rest - self.flesh.rest(point))) * share
        });
        turn.inverse().turn(sum)
    }

    /// The bones that move what was bound to it, for a body at the place and turn that `step` got.
    pub fn bones(&self) -> impl Iterator<Item = (Quat, Vec3)> + '_ {
        let back = self.from.map_or(Quat::NONE, |(_, turn)| turn).inverse();
        let [wide, tall, _] = self.flesh.points;
        let steps = [1, wide, wide * tall];
        (0..self.at.len()).map(move |point| {
            let cell = self.flesh.cell(point);
            // How it leans is how its neighbours lie to each other.
            let along = |axis: usize| {
                let below = if cell[axis] > 0 { point - steps[axis] } else { point };
                let above =
                    if cell[axis] + 1 < self.flesh.points[axis] { point + steps[axis] } else { point };
                back.turn(self.at[above] - self.at[below])
            };
            let up = along(1).direction_or(Vec3::Y);
            let turn = Quat::facing(-along(2).direction_or(Vec3::Z), up);
            (turn, back.turn(self.at[point]) - turn.turn(self.flesh.rest(point)))
        })
    }

    /// Gives a mesh the weights that let it move with the flesh. What is outside of the box moves with its side.
    pub fn bind(&self, mesh: &mut Mesh) {
        for point in &mut mesh.points {
            let mut corners = self.flesh.corners(point.at);
            // Only four bones move a point, and the nearest matter most.
            corners.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            let whole: f32 = corners[..4].iter().map(|(_, share)| share).sum();
            for (i, (corner, share)) in corners[..4].iter().enumerate() {
                point.bones[i] = *corner as u8;
                point.weights[i] = share / whole;
            }
        }
    }
}

impl Flesh {
    fn cell(&self, point: usize) -> [usize; 3] {
        let [x, y, _] = self.points;
        [point % x, point / x % y, point / (x * y)]
    }

    fn rest(&self, point: usize) -> Vec3 {
        let cell = self.cell(point);
        let part = |axis: usize| cell[axis] as f32 / (self.points[axis] - 1) as f32;
        self.low + (self.high - self.low).each_times(Vec3::new(part(0), part(1), part(2)))
    }

    /// The eight points around another one, and how much each counts.
    fn corners(&self, at: Vec3) -> [(usize, f32); 8] {
        let (size, off) = (self.high - self.low, at - self.low);
        let [x, y, z] = [(off.x, size.x), (off.y, size.y), (off.z, size.z)];
        let along = |(off, size): (f32, f32), count: usize| {
            let at = (off / size).clamp(0.0, 1.0) * (count - 1) as f32;
            let first = (at as usize).min(count - 2);
            (first, at - first as f32)
        };
        let [wide, tall, deep] = self.points;
        let cells = [along(x, wide), along(y, tall), along(z, deep)];
        std::array::from_fn(|corner| {
            let mut share = 1.0;
            let mut index = [0; 3];
            for axis in 0..3 {
                let more = corner >> axis & 1;
                index[axis] = cells[axis].0 + more;
                share *= if more == 1 { cells[axis].1 } else { 1.0 - cells[axis].1 };
            }
            (index[0] + wide * (index[1] + tall * index[2]), share)
        })
    }
}
