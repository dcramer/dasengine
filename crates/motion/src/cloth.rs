use das_math::{DVec3, Quat, Vec3, exp, sin};
use das_model::{Mesh, MeshPoint};
use std::f32::consts::TAU;

/// Seconds of one small step. A longer picture takes more of them, up to a limit.
const STEP: f32 = 1.0 / 120.0;
const MOST_STEPS: u32 = 8;
/// How often each step makes all lengths right again.
const ROUNDS: usize = 6;
/// Kilograms in a cubic metre of air, and how much of its push a flat piece takes.
const AIR: f32 = 1.2;
const CATCHES: f32 = 0.7;
/// Whatever holds it and moves further than this in one picture was put somewhere else, and takes it along. Metres.
pub(crate) const JUMP: f32 = 3.0;
/// Metres a second under which it comes to rest.
const SLOW: f32 = 1.0;
/// Metres that it stays away from what it lies on.
pub(crate) const SKIN: f32 = 0.012;

/// A piece of cloth, as it was cut. It hangs down from 0 along -Y, with half of its width to each side, and shows its
/// front to +Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// Metres.
    pub wide: f32,
    pub long: f32,
    /// How many points move by themselves, across and down. No more than 255 together. Folds are as fine as these are.
    pub across: usize,
    pub down: usize,
    /// Kilograms in a square metre. Silk has 0.05, a flag 0.12, and a heavy curtain 0.6.
    pub heavy: f32,
    /// How much it wants to stay flat, from 0 for silk to 1 for canvas.
    pub stiff: f32,
    pub held: Held,
    /// How much closer together it is held than it is wide, as a part. 0.1 lets a banner fall into folds, and a curtain
    /// has 0.4.
    pub gathered: f32,
}

impl Sheet {
    pub const START: Self = Self {
        wide: 1.2,
        long: 2.0,
        across: 11,
        down: 17,
        heavy: 0.15,
        stiff: 0.2,
        held: Held::Top,
        gathered: 0.0,
    };
}

/// Where a sheet is held at first. [`Cloth::hold`] and [`Cloth::let_go`] change that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// All along its upper edge, as a banner.
    Top,
    /// At its two upper corners.
    Corners,
    /// Along its left edge, as a flag on its pole.
    Side,
    Nowhere,
}

/// Something round that cloth lies on: a ball, or a bar with round ends from `a` to `b`. Metres, seen from what holds the
/// cloth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub a: Vec3,
    pub b: Vec3,
    pub radius: f32,
}

/// What a sheet meets in one picture.
#[derive(Clone, Copy, Debug, Default)]
pub struct Around<'a> {
    pub seconds: f32,
    /// In the directions of the place, metres a second twice, and metres a second.
    pub gravity: Vec3,
    pub wind: Vec3,
    /// Seen from what holds it, such as the arms and the chest under a cape.
    pub solids: &'a [Round],
    /// A point on the ground and the way that faces, seen from what holds it.
    pub floor: Option<(Vec3, Vec3)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tie {
    ends: [usize; 2],
    long: f32,
    firm: f32,
}

/// A piece of cloth that moves. It is only for the eye. To the renderer it is a body with a bone for each point.
///
/// ```
/// use das_math::{DVec3, Quat, Vec3};
/// use das_motion::{Around, Cloth, Sheet};
/// use das_model::MeshPoint;
///
/// let mut banner = Cloth::new(&Sheet::START).unwrap();
/// // Once. Whatever is `None` is a hole, so edges can be torn.
/// let mesh = banner.mesh(3, |_, _| Some(MeshPoint { color: Vec3::new(0.6, 0.1, 0.1), ..MeshPoint::default() }));
/// // In every picture.
/// let around = Around { seconds: 1.0 / 60.0, gravity: Vec3::new(0.0, -9.8, 0.0), ..Around::default() };
/// banner.step(DVec3::ZERO, Quat::NONE, &around);
/// assert_eq!(banner.bones().count(), 11 * 17);
/// assert!(!mesh.order.is_empty());
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Cloth {
    sheet: Sheet,
    /// Where its points are and were, from what holds it, in the directions of the place.
    at: Vec<Vec3>,
    before: Vec<Vec3>,
    /// Those that keep its lengths, and those that keep it from folding too sharply.
    ties: [Vec<Tie>; 2],
    /// Where a point is held, seen from what holds it.
    held: Vec<Option<Vec3>>,
    /// The nearest point that is held, and how far it is along the cloth.
    leash: Vec<Option<(usize, f32)>>,
    from: Option<(DVec3, Quat)>,
    left: f32,
    time: f32,
}

impl Cloth {
    /// # Errors
    /// If the sheet has no size, too few points to bend, or more than 255.
    pub fn new(sheet: &Sheet) -> Result<Self, String> {
        let sheet = *sheet;
        let Sheet { wide, long, across, down, heavy, stiff, .. } = sheet;
        if across < 2 || down < 2 || across.saturating_mul(down) > 255 {
            return Err(format!(
                "a cloth needs from 2 by 2 to 255 points, and this one has {across} by {down}"
            ));
        }
        let fits = |value: f32, low: f32, high: f32| value >= low && value <= high;
        if !fits(sheet.gathered, 0.0, 0.9) {
            return Err(format!("a cloth is gathered from 0 to 0.9, and this one is {}", sheet.gathered));
        }
        if !fits(wide, 0.05, 50.0)
            || !fits(long, 0.05, 50.0)
            || !fits(heavy, 0.01, 20.0)
            || !fits(stiff, 0.0, 1.0)
        {
            return Err(format!(
                "a cloth is 0.05 to 50 m wide and long, weighs 0.01 to 20 kg/m² and is from 0 to 1 stiff. This one is \
                 {wide} by {long} m, weighs {heavy} and is {stiff} stiff"
            ));
        }
        let mut at: Vec<Vec3> = (0..across * down).map(|point| sheet.rest(point)).collect();
        let mut ties = [Vec::new(), Vec::new()];
        for y in 0..down {
            for x in 0..across {
                let mut tie = |right: isize, below: usize, firm: f32| {
                    let there = (x.checked_add_signed(right), y + below);
                    let Some(other) = there.0.filter(|other| *other < across && there.1 < down) else {
                        return;
                    };
                    let ends = [y * across + x, there.1 * across + other];
                    ties[usize::from(firm < 1.0)].push(Tie {
                        ends,
                        long: at[ends[0]].distance(at[ends[1]]),
                        firm,
                    });
                };
                tie(1, 0, 1.0);
                tie(0, 1, 1.0);
                // Cloth gives a little along its diagonals, and that lets it fall into folds.
                tie(1, 1, 0.2);
                tie(-1, 1, 0.2);
                let bends = 0.05 + 0.9 * stiff * stiff;
                tie(2, 0, bends);
                tie(0, 2, bends);
            }
        }
        let is_held = |point: usize| {
            let (x, y) = (point % across, point / across);
            match sheet.held {
                Held::Top => y == 0,
                Held::Corners => y == 0 && (x == 0 || x == across - 1),
                Held::Side => x == 0,
                Held::Nowhere => false,
            }
        };
        let held = (0..at.len()).map(|point| is_held(point).then(|| sheet.hung(point))).collect();
        // Nothing is ever perfectly flat, and what is would never begin to fold.
        for (point, at) in at.iter_mut().enumerate() {
            *at += Vec3::Z * (0.004 * sin(point as f32 * 2.4));
        }
        let before = at.clone();
        let mut cloth =
            Self { sheet, at, before, ties, held, leash: Vec::new(), from: None, left: 0.0, time: 0.0 };
        cloth.find_leashes();
        Ok(cloth)
    }

    fn find_leashes(&mut self) {
        let rest: Vec<Vec3> = (0..self.at.len()).map(|point| self.sheet.rest(point)).collect();
        let held: Vec<usize> = (0..rest.len()).filter(|point| self.held[*point].is_some()).collect();
        self.leash = rest
            .iter()
            .map(|at| {
                let all = held.iter().map(|other| (*other, rest[*other].distance(*at)));
                all.min_by(|a, b| a.1.total_cmp(&b.1))
            })
            .collect();
    }

    /// Holds one point, counted from the left and from above, at a place seen from what holds the cloth. For a cape on
    /// two shoulders, or somebody who carries a sheet away.
    pub fn hold(&mut self, across: usize, down: usize, at: Vec3) {
        if across < self.sheet.across && down < self.sheet.down && at.is_finite() {
            self.held[down * self.sheet.across + across] = Some(at);
            self.find_leashes();
        }
    }

    pub fn let_go(&mut self, across: usize, down: usize) {
        if across < self.sheet.across && down < self.sheet.down {
            self.held[down * self.sheet.across + across] = None;
            self.find_leashes();
        }
    }

    /// Something bursts at `from`, seen from what holds the cloth. `speed` is what it gives to cloth that is right there, in
    /// metres a second. It reaches as far as `radius`.
    pub fn blast(&mut self, from: Vec3, speed: f32, radius: f32) {
        if !(from * speed).is_finite() || radius.is_nan() || radius <= 0.0 {
            return;
        }
        let turn = self.from.map_or(Quat::NONE, |(_, turn)| turn);
        for (at, before) in self.at.iter().zip(&mut self.before) {
            let away = *at - turn.turn(from);
            let near = (1.0 - away.length() / radius).max(0.0);
            *before -= away.direction_or(Vec3::Z) * (speed.clamp(0.0, 60.0) * near * near * STEP);
        }
    }

    /// One picture further. `at` and `turn` are where the thing is that holds it, in its place: the pole, the wall or the
    /// back of somebody.
    pub fn step(&mut self, at: DVec3, turn: Quat, around: &Around) {
        if !at.is_finite()
            || !turn.to_array().iter().all(|part| part.is_finite())
            || !(around.gravity + around.wind).is_finite()
        {
            return;
        }
        let around = &Around {
            gravity: around.gravity.shortened_to(1000.0),
            wind: around.wind.shortened_to(150.0),
            ..*around
        };
        let Some((from, faced)) = self.from.filter(|(from, _)| from.distance(at) < f64::from(JUMP)) else {
            // It is new here, and hangs as it was around whatever holds it.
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
        // What holds it goes its way in as many parts.
        let shift = (at - from).narrow() * (1.0 / steps as f32);
        for step in 1..=steps {
            for point in self.at.iter_mut().chain(&mut self.before) {
                *point -= shift;
            }
            self.time = (self.time + STEP) % 3600.0;
            self.small_step(faced.blend(turn, step as f32 / steps as f32), around);
        }
        self.from = Some((at, turn));
    }

    fn small_step(&mut self, turn: Quat, around: &Around) {
        let push = self.blown(around.wind);
        let keeps = exp(-0.25 * STEP);
        for (point, push) in push.into_iter().enumerate() {
            let goes = self.at[point] - self.before[point];
            // Threads rub on each other, and that ends slow movement.
            let rubs = (goes.length() / (SLOW * STEP)).clamp(0.0, 1.0);
            let goes = (goes * (keeps * (0.88 + 0.12 * rubs))).shortened_to(0.4);
            self.before[point] = self.at[point];
            self.at[point] += goes + (around.gravity * STEP + push) * STEP;
        }
        for round in 0..ROUNDS {
            for (point, held) in self.held.iter().enumerate() {
                if let Some(held) = held {
                    self.at[point] = turn.turn(*held);
                }
            }
            // Once is enough for what only has to give way slowly.
            let soft = if round == 0 { &self.ties[1][..] } else { &[] };
            soft.iter().for_each(|tie| pull(&mut self.at, &self.held, tie));
            // There and back, or the order alone would push the cloth to one side.
            if round % 2 == 0 {
                self.ties[0].iter().for_each(|tie| pull(&mut self.at, &self.held, tie));
            } else {
                self.ties[0].iter().rev().for_each(|tie| pull(&mut self.at, &self.held, tie));
            }
        }
        // Nothing gets further from where it is held than the cloth between them is long. So it never looks like rubber.
        for point in 0..self.at.len() {
            let Some((held, far)) = self.leash[point].filter(|_| !cfg!(fault = "cloth_is_rubber")) else {
                continue;
            };
            let from = self.at[held];
            self.at[point] = from + (self.at[point] - from).shortened_to(far);
        }
        self.lie_on(turn, around);
    }

    /// How much faster each point gets by the air.
    fn blown(&self, wind: Vec3) -> Vec<Vec3> {
        let Sheet { across, down, heavy, wide, long, .. } = self.sheet;
        let mut push = vec![Vec3::ZERO; self.at.len()];
        let whole = wide * long / ((across - 1) * (down - 1)) as f32;
        let (blows, strong) = (wind.direction_or(Vec3::X), wind.length());
        for y in 0..down - 1 {
            for x in 0..across - 1 {
                let corners = [0, 1, across, across + 1].map(|more| y * across + x + more);
                let [a, b, c, d] = corners.map(|corner| self.at[corner]);
                let out = (d - a).cross(c - b);
                let facing = out.direction_or(Vec3::Z);
                let middle = (a + b + c + d) * 0.25;
                let moves = corners.iter().fold(Vec3::ZERO, |sum, i| sum + self.at[*i] - self.before[*i]);
                let against = (wind - moves * (0.25 / STEP)).dot(facing);
                // Air rolls along both sides in turn, and that is what makes a flag beat.
                let along = middle.dot(blows);
                let rolls = sin((along / 1.1 - self.time * strong * 0.45) * TAU)
                    + 0.6 * sin((along / 0.47 + middle.y * 0.8 - self.time * strong * 0.7) * TAU);
                let against = against + rolls * strong * 0.16;
                let force = 0.5 * AIR * CATCHES * out.length() * 0.5 * against * against.abs();
                // Never faster than the air itself.
                let faster = (force * STEP / (whole * heavy)).clamp(-against.abs(), against.abs());
                for corner in corners {
                    push[corner] += facing * (faster * 0.25);
                }
            }
        }
        push
    }

    fn lie_on(&mut self, turn: Quat, around: &Around) {
        let near = |at: Vec3| at.is_finite() && at.length() < 1000.0;
        let fits =
            |solid: &&Round| near(solid.a) && near(solid.b) && solid.radius > 0.0 && solid.radius < 1000.0;
        let solids = around.solids.iter().filter(fits);
        let solids: Vec<Round> =
            solids.map(|solid| Round { a: turn.turn(solid.a), b: turn.turn(solid.b), ..*solid }).collect();
        let floor = around
            .floor
            .filter(|(at, up)| near(*at) && near(*up))
            .map(|(at, up)| (turn.turn(at), turn.turn(up)));
        for point in 0..self.at.len() {
            if self.held[point].is_some() {
                continue;
            }
            let mut rests = |at: &mut Vec3, facing: Vec3, deep: f32| {
                if deep > 0.0 {
                    *at += facing * deep;
                    // It rubs.
                    let slides = (*at - self.before[point]).along_plane(facing) * 0.75;
                    self.before[point] = *at - slides;
                }
            };
            let mut at = self.at[point];
            for solid in &solids {
                let line = solid.b - solid.a;
                let part = ((at - solid.a).dot(line) / line.dot(line).max(1e-9)).clamp(0.0, 1.0);
                let away = at - (solid.a + line * part);
                let deep = solid.radius + SKIN - away.length();
                rests(&mut at, away.direction_or(Vec3::Z), deep);
            }
            if let Some((ground, up)) = floor {
                let deep = SKIN - (at - ground).dot(up);
                rests(&mut at, up, deep);
            }
            self.at[point] = at;
        }
    }

    /// Where a point is now, seen from what holds the cloth.
    pub fn point(&self, across: usize, down: usize) -> Vec3 {
        let turn = self.from.map_or(Quat::NONE, |(_, turn)| turn);
        let point = down.min(self.sheet.down - 1) * self.sheet.across + across.min(self.sheet.across - 1);
        turn.inverse().turn(self.at[point])
    }

    /// The bones that move [`mesh`](Self::mesh), for a body at the place and turn that `step` got.
    pub fn bones(&self) -> impl Iterator<Item = (Quat, Vec3)> + '_ {
        let Sheet { across, down, .. } = self.sheet;
        (0..self.at.len()).map(move |point| {
            let (x, y) = (point % across, point / across);
            let [left, right] = [x.saturating_sub(1), (x + 1).min(across - 1)].map(|x| self.point(x, y));
            let [above, below] = [y.saturating_sub(1), (y + 1).min(down - 1)].map(|y| self.point(x, y));
            let up = (above - below).direction_or(Vec3::Y);
            let front = (right - left).cross(up).direction_or(Vec3::Z);
            // Ahead is -Z, and the front of the cloth is +Z.
            let turn = Quat::facing(-front, up);
            (turn, self.point(x, y) - turn.turn(self.sheet.rest(point)))
        })
    }

    /// The form of the cloth, once. Each square between four points is cut into `fine` by `fine`. `look` gives the colour
    /// and the material at a part of its width and length, from 0 to 1, or nothing where there is a hole. Its `at` moves
    /// the point along the flat cloth, in metres, for a hem that is not straight.
    pub fn mesh(&self, fine: usize, look: impl Fn(f32, f32) -> Option<MeshPoint>) -> Mesh {
        let Sheet { wide, long, across, down, .. } = self.sheet;
        let fine = fine.clamp(1, 8);
        let (columns, rows) = ((across - 1) * fine + 1, (down - 1) * fine + 1);
        // Between which two bones a part of the way is, and how close to the second.
        let between = |part: f32, count: usize| {
            let at = part.clamp(0.0, 1.0) * (count - 1) as f32;
            let first = (at as usize).min(count - 2);
            (first, at - first as f32)
        };
        let mut mesh = Mesh::default();
        // Where each point went, or nothing in a hole.
        let mut places = Vec::with_capacity(columns * rows);
        for (row, column) in (0..rows).flat_map(|row| (0..columns).map(move |column| (row, column))) {
            let (u, v) = (column as f32 / (columns - 1) as f32, row as f32 / (rows - 1) as f32);
            let Some(look) = look(u, v) else {
                places.push(None);
                continue;
            };
            let flat = Vec3::new((u - 0.5) * wide + look.at.x, look.at.y - v * long, 0.0);
            let ((x, s), (y, t)) = (between(flat.x / wide + 0.5, across), between(-flat.y / long, down));
            let bones = [0, 1, across, across + 1].map(|more| (y * across + x + more) as u8);
            let weights = [(1.0 - s) * (1.0 - t), s * (1.0 - t), (1.0 - s) * t, s * t];
            places.push(Some(mesh.points.len() as u32));
            for facing in [Vec3::Z, -Vec3::Z] {
                mesh.points.push(MeshPoint { at: flat + facing * 0.0015, facing, bones, weights, ..look });
            }
        }
        for row in 0..rows - 1 {
            for column in 0..columns - 1 {
                let corners = [0, 1, columns, columns + 1].map(|more| places[row * columns + column + more]);
                // At a hole, half of a square can be left.
                let halves = match corners {
                    [Some(a), Some(b), Some(c), Some(d)] => vec![[a, c, b], [b, c, d]],
                    [Some(a), Some(b), Some(c), None] => vec![[a, c, b]],
                    [None, Some(b), Some(c), Some(d)] => vec![[b, c, d]],
                    [Some(a), None, Some(c), Some(d)] => vec![[a, c, d]],
                    [Some(a), Some(b), None, Some(d)] => vec![[a, d, b]],
                    _ => continue,
                };
                for [a, b, c] in halves {
                    mesh.order.extend([a, b, c, a + 1, c + 1, b + 1]);
                }
            }
        }
        mesh
    }
}

/// Brings two points closer to how far apart they were cut.
fn pull(at: &mut [Vec3], held: &[Option<Vec3>], tie: &Tie) {
    let [a, b] = tie.ends;
    let way = at[b] - at[a];
    let long = way.length();
    let shares = [a, b].map(|end| if held[end].is_some() { 0.0 } else { 1.0 });
    let all = shares[0] + shares[1];
    if long < 1e-6 || all == 0.0 {
        return;
    }
    let fix = way * ((long - tie.long) / long * tie.firm / all);
    at[a] += fix * shares[0];
    at[b] -= fix * shares[1];
}

impl Sheet {
    /// Where a point is held, seen from what holds it.
    fn hung(&self, point: usize) -> Vec3 {
        let at = self.rest(point);
        let (index, along, gap) = match self.held {
            Held::Top => (point % self.across, Vec3::X, self.wide / (self.across - 1) as f32),
            Held::Side => (point / self.across, Vec3::Y, self.long / (self.down - 1) as f32),
            Held::Corners | Held::Nowhere => return at,
        };
        // Two threads out and two back, as far as they are too long.
        let part = 1.0 - self.gathered;
        let out = gap * (1.0 - part * part).max(0.0).sqrt() * [0.0, 1.0, 0.0, -1.0][index % 4];
        at - along * (at.dot(along) * self.gathered) + Vec3::Z * out
    }

    fn rest(&self, point: usize) -> Vec3 {
        let (x, y) = (point % self.across, point / self.across);
        let part = |i: usize, of: usize| i as f32 / (of - 1) as f32;
        Vec3::new((part(x, self.across) - 0.5) * self.wide, -part(y, self.down) * self.long, 0.0)
    }
}
