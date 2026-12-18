use crate::cloth::{Around, JUMP, Round};
use das_math::{DVec3, Quat, Random, Vec3, cos, exp, sin};
use das_model::{Mesh, MeshPoint};
use std::f32::consts::TAU;

/// Seconds of one small step. A longer picture takes more of them, up to a limit.
const STEP: f32 = 1.0 / 120.0;
const MOST_STEPS: u32 = 8;
/// Points along one lock, without its root.
const POINTS: usize = 5;
/// So that all bones fit into one body.
const MOST_LOCKS: usize = 50;
/// How much hair gives way to air, for each second.
const DRAG: f32 = 2.5;

/// How hair was cut and combed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    /// Metres.
    pub long: f32,
    /// How much it keeps its form: 0 hangs down as wet hair does, 1 stands as a brush.
    pub stiff: f32,
    /// How far each hair winds around its lock, in metres, and how often from its root to its end.
    pub curl: f32,
    pub winds: f32,
    /// Which way it was combed, seen from the head. How long this is says how strongly.
    pub combed: Vec3,
    /// How strongly it was combed away from a parting in the middle of the head, to both sides. 0 is no parting, and long hair
    /// needs one, or it hangs over the face.
    pub parted: f32,
    /// Metres from one side of a hair to the other. Real ones have 0.00007, and are drawn thicker, because there are fewer.
    pub thick: f32,
}

impl Cut {
    pub const START: Self = Self {
        long: 0.22,
        stiff: 0.12,
        curl: 0.004,
        winds: 2.0,
        combed: Vec3::new(0.0, -0.4, 0.5),
        parted: 0.0,
        thick: 0.0006,
    };
}

/// Hair that hangs, swings, blows and lies on heads and shoulders. A few locks are worked out, and every hair follows the
/// three nearest. It is only for the eye. To the renderer it is a body whose bones are the parts of the locks.
///
/// ```
/// use das_math::{DVec3, Quat, Vec3};
/// use das_motion::{Around, Cut, Hair};
///
/// // From the skin of a head, and the way that it faces there.
/// let skin: Vec<(Vec3, Vec3)> = (0..200)
///     .map(|i| Vec3::new(das_math::sin(i as f32), 1.0, das_math::cos(i as f32)).direction_or(Vec3::Y))
///     .map(|way| (way * 0.1, way))
///     .collect();
/// let (mut hair, mesh) = Hair::grow(&Cut::START, &skin, Vec3::new(0.10, 0.07, 0.05), 1).unwrap();
/// assert!(!mesh.order.is_empty());
/// let around = Around { seconds: 1.0 / 60.0, gravity: Vec3::new(0.0, -9.8, 0.0), ..Around::default() };
/// hair.step(DVec3::ZERO, Quat::NONE, &around);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Hair {
    cut: Cut,
    roots: Vec<(Vec3, Vec3)>,
    /// Where all points were combed to, seen from the head: for each lock its root and then outwards.
    combed: Vec<Vec3>,
    /// Where they are and were, from the head, in the directions of the place.
    at: Vec<Vec3>,
    before: Vec<Vec3>,
    from: Option<(DVec3, Quat)>,
    left: f32,
}

/// Combing may point into the head, so what would go into the skin lies on it instead.
fn above(skin: &[(Vec3, Vec3)], at: Vec3, high: f32) -> Vec3 {
    /// Skin further away than this says nothing about here.
    const NEAR: f32 = 0.03;
    if cfg!(fault = "combing_goes_into_the_head") {
        return at;
    }
    let near = skin.iter().min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at)));
    let Some((on, way)) = near.filter(|(on, _)| on.distance(at) < NEAR) else { return at };
    let way = way.direction_or(Vec3::Y);
    at + way * (high - (at - *on).dot(way)).max(0.0)
}

/// 1 on the right half of a head, and -1 on the left.
fn side_of(at: Vec3) -> f32 {
    if at.x < 0.0 { -1.0 } else { 1.0 }
}

impl Hair {
    /// Hair for a head, with one hair for each point of its skin. The mesh is made once, and [`bones`](Self::bones) move it.
    ///
    /// # Errors
    /// If there is no skin, or the cut makes no sense.
    pub fn grow(cut: &Cut, skin: &[(Vec3, Vec3)], color: Vec3, seed: u64) -> Result<(Self, Mesh), String> {
        let cut = *cut;
        if skin.len() < 3 || skin.len() > 60_000 {
            return Err(format!("hair grows from 3 to 60,000 points of skin, and here are {}", skin.len()));
        }
        if skin.iter().any(|(at, way)| !at.is_finite() || !way.is_finite()) {
            return Err("a point of skin is no number. Leave it out".to_owned());
        }
        let fits = |value: f32, low: f32, high: f32| value >= low && value <= high;
        if !fits(cut.long, 0.005, 3.0) || !fits(cut.stiff, 0.0, 1.0) || !fits(cut.thick, 0.00001, 0.02) {
            return Err(format!(
                "hair is 0.005 to 3 m long, from 0 to 1 stiff and 0.00001 to 0.02 m thick. This is {}, {} and {}",
                cut.long, cut.stiff, cut.thick
            ));
        }
        if !fits(cut.curl, 0.0, 0.2) || !fits(cut.winds, 0.0, 60.0) || !cut.combed.is_finite() {
            return Err(format!(
                "hair curls from 0 to 0.2 m and winds 0 to 60 times. This has {} and {}",
                cut.curl, cut.winds
            ));
        }
        if !fits(cut.parted, 0.0, 4.0) {
            return Err(format!("hair is parted from 0, which is not at all, to 4. This is {}", cut.parted));
        }
        // The locks lie as far from each other as they can: each new one is where the others are furthest.
        let mut roots = vec![(skin[0].0, skin[0].1.direction_or(Vec3::Y))];
        let mut far: Vec<f32> = skin.iter().map(|(at, _)| at.distance(roots[0].0)).collect();
        while roots.len() < MOST_LOCKS {
            let next = (0..skin.len()).max_by(|a, b| far[*a].total_cmp(&far[*b]).then(b.cmp(a))).unwrap_or(0);
            if far[next] < 1e-4 {
                break;
            }
            roots.push((skin[next].0, skin[next].1.direction_or(Vec3::Y)));
            for (far, (at, _)) in far.iter_mut().zip(skin) {
                *far = far.min(at.distance(skin[next].0));
            }
        }
        let part = cut.long / POINTS as f32;
        let combed: Vec<Vec3> = roots
            .iter()
            .flat_map(|(root, way)| {
                let mut at = *root;
                (0..=POINTS).map(move |i| {
                    let here = at;
                    // It leaves the skin at a flat angle, and lies along it soon.
                    // To the side over the top of the head, and from there it falls like the rest.
                    let aside = if i == 0 { cut.parted } else { 0.0 };
                    let combed = cut.combed + Vec3::X * (aside * side_of(*root));
                    let lies = combed.shortened_to(1.0);
                    let out = 1.0 - lies.length() * (0.55 + 0.45 * (i as f32 / 2.0).min(1.0));
                    let bent = (*way * out.max(0.02) + combed).direction_or(*way);
                    at = above(skin, at + bent * part, 0.002 + 0.0012 * i as f32);
                    here
                })
            })
            .collect();
        let hair =
            Self { cut, roots, at: combed.clone(), before: combed.clone(), combed, from: None, left: 0.0 };
        let mesh = hair.mesh(skin, color, seed);
        Ok((hair, mesh))
    }

    /// The skin for [`grow`](Self::grow), from a text that `roots` in an art script wrote.
    ///
    /// # Errors
    /// If a line is not six numbers. It says which.
    pub fn roots(text: &str) -> Result<Vec<(Vec3, Vec3)>, String> {
        let lines =
            text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty() && !line.starts_with('#'));
        lines
            .map(|(number, line)| {
                let parts: Option<Vec<f32>> = line.split_whitespace().map(|part| part.parse().ok()).collect();
                let Some([x, y, z, a, b, c]) = parts.and_then(|parts| <[f32; 6]>::try_from(parts).ok()) else {
                    return Err(format!(
                        "line {} of the hair is \"{line}\" and not six numbers. Make it again with `cargo das art`",
                        number + 1
                    ));
                };
                Ok((Vec3::new(x, y, z) * 1e-4, Vec3::new(a, b, c).direction_or(Vec3::Y)))
            })
            .collect()
    }

    fn mesh(&self, skin: &[(Vec3, Vec3)], color: Vec3, seed: u64) -> Mesh {
        const ROWS: usize = POINTS * 2;
        let mut random = Random::new(seed);
        let mut mesh = Mesh::default();
        for (at, _) in skin.iter().filter(|(at, way)| at.is_finite() && way.is_finite()) {
            // Between a lock on each side of a parting, hair would stand up or lie across it.
            let own_side = |(_, (root, _)): &(usize, &(Vec3, Vec3))| {
                self.cut.parted == 0.0
                    || cfg!(fault = "hair_crosses_its_parting")
                    || side_of(*root) == side_of(*at)
            };
            let mut near: Vec<(f32, usize)> = (self.roots.iter().enumerate().filter(own_side))
                .map(|(lock, (root, _))| (root.distance(*at), lock))
                .collect();
            if near.is_empty() {
                continue;
            }
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            // Those further away count less, and the fourth not at all. So there is no line between two of them.
            let end = near.get(3).or(near.last()).map_or(1.0, |(far, _)| *far).max(1e-6);
            let locks: [usize; 3] = std::array::from_fn(|i| near[i.min(near.len() - 1)].1);
            let parts: [f32; 3] = std::array::from_fn(|i| {
                near.get(i).map_or(0.0, |(far, _)| { let near = (1.0 - far / end).max(0.0); near * near } + if i == 0 { 1e-4 } else { 0.0 })
            });
            let whole: f32 = parts.iter().sum();
            let shares = parts.map(|part| part / whole);
            let (start, tilt) = (random.between(0.0, TAU), random.between(0.6, 1.0));
            let (long, shade) = (random.between(0.82, 1.0), random.between(0.75, 1.3));
            let first = mesh.points.len() as u32;
            for row in 0..=ROWS {
                let part = row as f32 / ROWS as f32 * long;
                let along = part * POINTS as f32;
                let bone = (along as usize).min(POINTS - 1);
                let follow = |lock: usize| {
                    let base = lock * (POINTS + 1);
                    let (a, b) = (self.combed[base + bone], self.combed[base + bone + 1]);
                    (a.blend(b, along - bone as f32) + (*at - self.roots[lock].0), b - a)
                };
                let all = locks.map(follow);
                let mixed = |part: &dyn Fn(usize) -> Vec3| {
                    (0..3).fold(Vec3::ZERO, |sum, i| sum + part(i) * shares[i])
                };
                let way = mixed(&|i| all[i].1).direction_or(Vec3::Y);
                let side = way.cross(Vec3::new(0.31, 0.17, 0.93)).direction_or(Vec3::X);
                let up = way.cross(side);
                let round = start + part * self.cut.winds * TAU;
                let curl = (side * cos(round) + up * sin(round)) * (self.cut.curl * tilt * part.sqrt());
                let middle = mixed(&|i| all[i].0) + curl;
                // It ends in a point.
                let thick = self.cut.thick * 0.5 * (1.0 - 0.85 * part * part * part);
                for corner in 0..3 {
                    let turn = start + corner as f32 * TAU / 3.0;
                    let facing = side * cos(turn) + up * sin(turn);
                    let bones = locks.map(|lock| (lock * POINTS + bone) as u8);
                    mesh.points.push(MeshPoint {
                        at: middle + facing * thick,
                        facing,
                        color: color * (shade * (0.75 + 0.5 * part)),
                        // Thinner than a point of the picture, so sharp glints on single hairs would sparkle.
                        roughness: 0.62,
                        bones: [bones[0], bones[1], bones[2], 0],
                        weights: [shares[0], shares[1], shares[2], 0.0],
                        ..MeshPoint::default()
                    });
                }
                if row > 0 {
                    let low = first + (row as u32 - 1) * 3;
                    for corner in 0..3 {
                        let next = (corner + 1) % 3;
                        let (a, b, c, d) = (low + corner, low + next, low + 3 + corner, low + 3 + next);
                        mesh.order.extend([a, b, c, b, d, c]);
                    }
                }
            }
        }
        mesh
    }

    /// One picture further. `at` and `turn` are where the head is, in its place.
    pub fn step(&mut self, at: DVec3, turn: Quat, around: &Around) {
        let sound = at.is_finite() && turn.to_array().iter().all(|part| part.is_finite());
        if !sound || !(around.gravity + around.wind).is_finite() {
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
        for step in 1..=steps {
            for point in self.at.iter_mut().chain(&mut self.before) {
                *point -= shift;
            }
            self.small_step(faced.blend(turn, step as f32 / steps as f32), around);
        }
        self.from = Some((at, turn));
    }

    fn small_step(&mut self, turn: Quat, around: &Around) {
        let (gravity, wind) = (around.gravity.shortened_to(200.0), around.wind.shortened_to(60.0));
        let long = self.cut.long / POINTS as f32;
        let keeps = exp(-DRAG * STEP);
        let stiff = self.cut.stiff * self.cut.stiff;
        let near = |at: Vec3| at.is_finite() && at.length() < 1000.0;
        let fits =
            |solid: &&Round| near(solid.a) && near(solid.b) && solid.radius > 0.0 && solid.radius < 1000.0;
        let solids: Vec<Round> = around
            .solids
            .iter()
            .filter(fits)
            .map(|solid| Round { a: turn.turn(solid.a), b: turn.turn(solid.b), ..*solid })
            .collect();
        for lock in 0..self.roots.len() {
            let base = lock * (POINTS + 1);
            let root = turn.turn(self.roots[lock].0);
            (self.at[base], self.before[base]) = (root, root);
            for i in 1..=POINTS {
                let point = base + i;
                let goes = (self.at[point] - self.before[point]).shortened_to(0.2);
                self.before[point] = self.at[point];
                let blown = wind * (DRAG * STEP * STEP);
                let mut at = self.at[point] + goes * keeps + gravity * (STEP * STEP) + blown;
                // It wants to go on from the part before as it was combed, and near the skin more so.
                let (last, combed) = (self.at[point - 1], self.combed[point] - self.combed[point - 1]);
                let holds = (stiff + 0.25 / (i * i * i) as f32).min(1.0) * 0.5;
                at += (last + turn.turn(combed) - at) * holds;
                for solid in &solids {
                    let line = solid.b - solid.a;
                    let part = ((at - solid.a).dot(line) / line.dot(line).max(1e-9)).clamp(0.0, 1.0);
                    let away = at - (solid.a + line * part);
                    if away.length() < solid.radius {
                        at = solid.a + line * part + away.direction_or(Vec3::Y) * solid.radius;
                        self.before[point] = at - (at - self.before[point]) * 0.6;
                    }
                }
                // Hair never gets longer.
                #[cfg(not(fault = "hair_is_rubber"))]
                {
                    at = last + (at - last).direction_or(gravity.direction_or(-Vec3::Y)) * long;
                }
                self.at[point] = at;
            }
        }
    }

    /// Where the end of each lock is now, seen from the head.
    pub fn ends(&self) -> impl Iterator<Item = Vec3> + '_ {
        let back = self.from.map_or(Quat::NONE, |(_, turn)| turn).inverse();
        self.at.iter().skip(POINTS).step_by(POINTS + 1).map(move |at| back.turn(*at))
    }

    /// The length of each lock now, in metres.
    pub fn lengths(&self) -> impl Iterator<Item = f32> + '_ {
        self.at.chunks(POINTS + 1).map(|lock| lock.windows(2).map(|two| two[0].distance(two[1])).sum())
    }

    /// The bones that move the mesh, for a body at the place and turn that `step` got.
    pub fn bones(&self) -> impl Iterator<Item = (Quat, Vec3)> + '_ {
        let back = self.from.map_or(Quat::NONE, |(_, turn)| turn).inverse();
        (0..self.roots.len() * POINTS).map(move |bone| {
            let point = bone / POINTS * (POINTS + 1) + bone % POINTS;
            let was = (self.combed[point + 1] - self.combed[point]).direction_or(Vec3::Y);
            let [from, to] = [point, point + 1].map(|point| back.turn(self.at[point]));
            let turn = Quat::between(was, (to - from).direction_or(was));
            (turn, from - turn.turn(self.combed[point]))
        })
    }
}
