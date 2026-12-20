use crate::{Pose, Rig};
use das_math::{Quat, Vec3};

/// Seconds of one small step. A longer picture takes more of them.
const STEP: f32 = 1.0 / 90.0;
const MOST_STEPS: u32 = 6;
/// Metres that joints stay away from what they fall on.
const SKIN: f32 = 0.06;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Joint {
    at: Vec3,
    before: Vec3,
    /// How far it stays away from what it falls on.
    skin: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stick {
    ends: [usize; 2],
    long: f32,
    /// 1 holds its length. Less only pulls it back slowly, which keeps limbs from folding flat.
    firm: f32,
}

/// A body that nothing holds up any more. Joints fall, sticks between them keep their length, and the bones
/// follow. It is only for the eye.
#[derive(Clone, Debug, PartialEq)]
pub struct Limp {
    joints: Vec<Joint>,
    sticks: Vec<Stick>,
    /// For each bone, the joint that it points to.
    towards: Vec<usize>,
    /// For each bone, two joints on it that lie side by side, such as both shoulders. They say how it rolls.
    across: Vec<Option<[usize; 2]>>,
    start: Pose,
    left: f32,
    /// Metres a second that its joints move, on average.
    pace: f32,
    /// Seconds since it lay still.
    pub still: f32,
}

impl Limp {
    /// Starts from how it stood. `velocity` is the body's, and `push` goes to the joints nearest to `hit`.
    pub fn new(rig: &Rig, pose: &Pose, velocity: Vec3, push: Vec3, hit: Vec3) -> Self {
        let mut points = pose.at.clone();
        let mut towards = vec![0; rig.len()];
        for bone in 0..rig.len() {
            let child = (0..rig.len()).find(|child| rig.parents[*child] == Some(bone));
            towards[bone] = child.unwrap_or_else(|| {
                // The end of a limb goes on the way it came.
                let way = rig.parents[bone].map_or(Vec3::Y, |parent| pose.at[bone] - pose.at[parent]);
                points.push(pose.at[bone] + way.direction_or(Vec3::Y) * way.length().clamp(0.08, 0.3));
                points.len() - 1
            });
        }
        let mut sticks = Vec::new();
        let mut join = |a: usize, b: usize, firm: f32| {
            let long = points[a].distance(points[b]);
            if a != b && long > 1e-3 {
                sticks.push(Stick { ends: [a, b], long, firm });
            }
        };
        for bone in 0..rig.len() {
            join(bone, towards[bone], 1.0);
            let Some(parent) = rig.parents[bone] else { continue };
            join(parent, bone, 1.0);
            // What hangs on the same bone keeps its shape, as shoulders and hips do.
            for (other, above) in rig.parents.iter().enumerate().take(bone) {
                if *above == Some(parent) {
                    join(other, bone, 1.0);
                }
            }
            // Joints bend, but not all the way.
            join(parent, towards[bone], 0.06);
            if let Some(above) = rig.parents[parent] {
                join(above, bone, 0.10);
            }
        }
        let across = (0..rig.len()).map(|bone| {
            let way = (points[towards[bone]] - points[bone]).direction_or(Vec3::Y);
            let on: Vec<usize> = (0..rig.len()).filter(|child| rig.parents[*child] == Some(bone)).collect();
            let wide = |[a, b]: [usize; 2]| (points[b] - points[a]).along_plane(way).length();
            let pairs = on.iter().flat_map(|a| on.iter().map(move |b| [*a, *b])).filter(|[a, b]| a < b);
            pairs.max_by(|a, b| wide(*a).total_cmp(&wide(*b))).filter(|pair| wide(*pair) > 0.04)
        });
        let across = across.collect();
        let joint = |at: Vec3| {
            let near = 1.0 / (1.0 + at.distance(hit) * at.distance(hit) * 12.0);
            Joint { at, before: at - (velocity + push * near) * STEP, skin: SKIN }
        };
        let joints = points.into_iter().map(joint).collect();
        Self { joints, sticks, towards, across, start: pose.clone(), left: 0.0, pace: 9.0, still: 0.0 }
    }

    /// Tips it over: what is high goes along `way`, in metres a second, and what is low stays.
    pub fn tip(&mut self, way: Vec3) {
        let high = self.joints.iter().map(|joint| joint.at.y).fold(0.01, f32::max);
        for joint in &mut self.joints {
            joint.before -= way * (joint.at.y / high * STEP);
        }
    }

    /// Keeps a bone this many metres away from what the body falls on. A chest or a belly is thicker than an arm.
    pub fn thicken(&mut self, bone: usize, metres: f32) {
        let mut set = |joint: usize| self.joints[joint].skin = self.joints[joint].skin.max(metres);
        set(bone);
        if self.towards[bone] < self.start.at.len() {
            set(self.towards[bone]);
        }
    }

    /// One picture further. `solid` is asked for the first solid point on a line, and which way it faces.
    pub fn fall(&mut self, gravity: Vec3, seconds: f32, solid: impl Fn(Vec3, Vec3) -> Option<(Vec3, Vec3)>) {
        self.left = (self.left + seconds).min(STEP * MOST_STEPS as f32);
        while self.left >= STEP {
            self.left -= STEP;
            // Slow bodies lose their last speed quickly, so that they come to rest.
            let keeps = if self.pace < 0.35 { 0.9 } else { 0.992 };
            let was: Vec<Vec3> = self.joints.iter().map(|joint| joint.at).collect();
            for joint in &mut self.joints {
                let speed = ((joint.at - joint.before) * keeps).shortened_to(0.5);
                joint.before = joint.at;
                joint.at += speed + gravity * (STEP * STEP);
            }
            for _ in 0..8 {
                for stick in &self.sticks {
                    let [a, b] = stick.ends;
                    let way = self.joints[b].at - self.joints[a].at;
                    let long = way.length();
                    // Soft ones only push apart.
                    if long < 1e-5 || (stick.firm < 1.0 && long >= stick.long) {
                        continue;
                    }
                    let fix = way * ((long - stick.long) / long * 0.5 * stick.firm);
                    self.joints[a].at += fix;
                    self.joints[b].at -= fix;
                }
            }
            let mut moved = 0.0;
            for (joint, was) in self.joints.iter_mut().zip(was) {
                let down = gravity.direction_or(-Vec3::Y);
                // Ahead, and then straight down for what lies still.
                for way in [(joint.at - was).direction_or(down), down] {
                    let Some((at, facing)) = solid(was, joint.at + way * joint.skin) else { continue };
                    let deep = joint.skin - (joint.at - at).dot(facing);
                    if deep > 0.0 {
                        // Only out of the surface, never along it. It rubs and does not bounce.
                        joint.at += facing * deep;
                        let slide = (joint.at - joint.before).along_plane(facing) * 0.6;
                        joint.before = joint.at - slide;
                    }
                }
                moved += joint.at.distance(was) / STEP;
            }
            self.pace = moved / self.joints.len() as f32;
            self.still = if self.pace < 0.12 { self.still + STEP } else { 0.0 };
        }
    }

    pub fn pose(&self, rig: &Rig) -> Pose {
        let mut pose = self.start.clone();
        for bone in 0..rig.len() {
            let parent = rig.parents[bone];
            // Turned as the bone it hangs on, and then towards its own next joint.
            let by =
                parent.map_or(Quat::NONE, |parent| pose.turn[parent] * self.start.turn[parent].inverse());
            let joint = self.joints[bone].at;
            let end = self.towards[bone];
            let first = if end < rig.len() { self.start.at[end] } else { self.end_at_start(rig, bone) };
            let old = by.turn(first - self.start.at[bone]).direction_or(Vec3::Y);
            let new = (self.joints[end].at - joint).direction_or(old);
            pose.at[bone] = joint;
            let mut turn = Quat::between(old, new) * by;
            if let Some([a, b]) = self.across[bone] {
                let was = turn.turn(self.start.at[b] - self.start.at[a]).along_plane(new);
                let is = (self.joints[b].at - self.joints[a].at).along_plane(new);
                if let (Some(was), Some(is)) = (was.direction(), is.direction()) {
                    let angle = das_math::atan2(was.cross(is).dot(new), was.dot(is));
                    #[cfg(not(fault = "limp_bodies_never_roll"))]
                    {
                        turn = Quat::around(new, angle) * turn;
                    }
                }
            }
            pose.turn[bone] = (turn * self.start.turn[bone]).normalized();
        }
        pose
    }

    fn end_at_start(&self, rig: &Rig, bone: usize) -> Vec3 {
        let way = rig.parents[bone].map_or(Vec3::Y, |parent| self.start.at[bone] - self.start.at[parent]);
        self.start.at[bone] + way.direction_or(Vec3::Y)
    }

    /// Where its middle is, in the space it started in.
    pub fn middle(&self) -> Vec3 {
        self.joints.iter().fold(Vec3::ZERO, |sum, joint| sum + joint.at) * (1.0 / self.joints.len() as f32)
    }
}
