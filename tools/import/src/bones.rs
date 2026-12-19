//! Bones and their movements, as glTF has them, made into those that the engine plays.
//!
//! In glTF a bone is any node that points of a mesh hang on. How it moves is told for the node, seen from the node above it.
//! In the engine a bone turns around one point of the resting model, and nothing grows or shrinks.

use crate::gltf::{Move, apply, list, number, numbers, times};
use das_asset::{Bone, MOST_BONES, PER_SECOND, Take, small_turn};
use das_math::{Quat, Vec3, acos, sin};
use serde_json::Value;
use std::collections::BTreeSet;

/// The most moments of one movement. More are cut off.
const MOST_MOMENTS: usize = 18_000;
/// A bone that moves less than this away from where it hangs only turns. In metres.
const STILL: f32 = 0.0005;

/// How a node is placed, as three things that can move on their own.
#[derive(Clone, Copy)]
struct Local {
    at: [f64; 3],
    turn: [f64; 4],
    size: [f64; 3],
    /// Some files give all of it in one. Such a node cannot move.
    whole: Option<Move>,
}

/// Every node of the file, and which of them move.
pub struct Tree {
    above: Vec<Option<usize>>,
    locals: Vec<Local>,
    names: Vec<String>,
    moves: BTreeSet<usize>,
    /// From the axes and the size in the file to ours.
    turned: Move,
}

/// A bone on its way into the model.
#[derive(Clone)]
struct Found {
    /// `None` for one that never moves.
    node: Option<usize>,
    /// Takes the resting model to where the node has its own zero.
    fix: Move,
}

/// The bones of a model, while its meshes are read.
#[derive(Default)]
pub struct Skeleton {
    found: Vec<Found>,
}

/// One row of numbers of a movement: which node, what of it, when, and what then.
struct Track {
    node: usize,
    what: What,
    times: Vec<f32>,
    values: Vec<f32>,
    way: Way,
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    At,
    Turn,
    Size,
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Straight,
    Steps,
    /// Each value has a slope before and after it.
    Curved,
}

fn placed(local: &Local) -> Move {
    if let Some(whole) = local.whole {
        return whole;
    }
    let [x, y, z, w] = local.turn;
    let turn = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ];
    std::array::from_fn(|row| {
        std::array::from_fn(|c| if c == 3 { local.at[row] } else { turn[row][c] * local.size[c] })
    })
}

fn inverse(m: &Move) -> Result<Move, String> {
    let cofactor = |r: usize, c: usize| {
        let (r1, r2, c1, c2) = ((r + 1) % 3, (r + 2) % 3, (c + 1) % 3, (c + 2) % 3);
        m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]
    };
    let whole: f64 = (0..3).map(|c| m[0][c] * cofactor(0, c)).sum();
    if !whole.is_finite() || whole.abs() < 1e-18 {
        return Err("one of its bones is squeezed flat. Give it a size in every direction".to_owned());
    }
    let turn: [[f64; 3]; 3] = std::array::from_fn(|r| std::array::from_fn(|c| cofactor(c, r) / whole));
    Ok(std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            if c < 3 { turn[r][c] } else { -(0..3).map(|i| turn[r][i] * m[i][3]).sum::<f64>() }
        })
    }))
}

/// The turn and the shift in a movement, and how much it makes things grow.
fn rigid(m: &Move) -> (Quat, Vec3, f64) {
    let column = |c: usize| [m[0][c], m[1][c], m[2][c]];
    let long = |v: [f64; 3]| v.iter().map(|p| p * p).sum::<f64>().sqrt().max(1e-12);
    let sizes = [0, 1, 2].map(|c| long(column(c)));
    let r: [[f64; 3]; 3] = std::array::from_fn(|row| std::array::from_fn(|c| m[row][c] / sizes[c]));
    // The largest part of the turn first, so that nothing is divided by almost zero.
    let trace = r[0][0] + r[1][1] + r[2][2];
    let parts = [
        1.0 + r[0][0] - r[1][1] - r[2][2],
        1.0 - r[0][0] + r[1][1] - r[2][2],
        1.0 - r[0][0] - r[1][1] + r[2][2],
        1.0 + trace,
    ];
    let largest = (0..4).max_by(|a, b| parts[*a].total_cmp(&parts[*b])).unwrap_or(3);
    let double = parts[largest].max(1e-12).sqrt() * 2.0;
    let [x, y, z, w] = match largest {
        0 => [
            double / 4.0,
            (r[0][1] + r[1][0]) / double,
            (r[0][2] + r[2][0]) / double,
            (r[2][1] - r[1][2]) / double,
        ],
        1 => [
            (r[0][1] + r[1][0]) / double,
            double / 4.0,
            (r[1][2] + r[2][1]) / double,
            (r[0][2] - r[2][0]) / double,
        ],
        2 => [
            (r[0][2] + r[2][0]) / double,
            (r[1][2] + r[2][1]) / double,
            double / 4.0,
            (r[1][0] - r[0][1]) / double,
        ],
        _ => [
            (r[2][1] - r[1][2]) / double,
            (r[0][2] - r[2][0]) / double,
            (r[1][0] - r[0][1]) / double,
            double / 4.0,
        ],
    }
    .map(|v| v as f32);
    let grows = sizes.iter().map(|size| (size - 1.0).abs()).fold(0.0, f64::max);
    (Quat { x, y, z, w }.normalized(), Vec3::new(m[0][3] as f32, m[1][3] as f32, m[2][3] as f32), grows)
}

impl Tree {
    /// `size` is how much larger everything becomes.
    pub fn read(json: &Value, size: f64) -> Result<Self, String> {
        let nodes = list(json, "nodes");
        let mut above = vec![None; nodes.len()];
        for (index, node) in nodes.iter().enumerate() {
            for child in list(node, "children").iter().filter_map(Value::as_u64) {
                let slot = above.get_mut(child as usize).ok_or("it speaks of a node that is not there")?;
                if slot.replace(index).is_some() {
                    return Err("a part of it hangs on two others".to_owned());
                }
            }
        }
        for start in 0..nodes.len() {
            let mut at = above[start];
            for deep in 0.. {
                let Some(next) = at else { break };
                if deep > 256 {
                    return Err("its parts are inside each other in a circle".to_owned());
                }
                at = above[next];
            }
        }
        let locals = nodes.iter().map(|node| {
            let m = numbers(node, "matrix", [0.0; 16]);
            let whole = node.get("matrix").is_some();
            let whole = whole.then(|| std::array::from_fn(|row| std::array::from_fn(|c| m[c * 4 + row])));
            Local {
                at: numbers(node, "translation", [0.0; 3]),
                turn: numbers(node, "rotation", [0.0, 0.0, 0.0, 1.0]),
                size: numbers(node, "scale", [1.0; 3]),
                whole,
            }
        });
        let name = |(index, node): (usize, &Value)| {
            node.get("name").and_then(Value::as_str).map_or_else(|| index.to_string(), str::to_owned)
        };
        let channels = list(json, "animations").iter().flat_map(|animation| list(animation, "channels"));
        let moves = channels.filter_map(|channel| number(channel.get("target")?, "node")).collect();
        let names = nodes.iter().enumerate().map(name).collect();
        let turned = TURNED.map(|row| row.map(|v| v * size));
        Ok(Self { above, locals: locals.collect(), names, moves, turned })
    }

    /// Where a node is in the model.
    pub fn place(&self, node: usize) -> Move {
        self.place_with(node, &self.locals)
    }

    fn place_with(&self, node: usize, locals: &[Local]) -> Move {
        let mut out = placed(&locals[node]);
        let mut at = self.above[node];
        while let Some(next) = at {
            out = times(&placed(&locals[next]), &out);
            at = self.above[next];
        }
        times(&self.turned, &out)
    }

    /// The node itself or the first above it that moves.
    fn mover(&self, node: usize) -> Option<usize> {
        std::iter::successors(Some(node), |node| self.above[*node]).find(|node| self.moves.contains(node))
    }
}

/// glTF looks along its Z, and here everything looks the other way.
const TURNED: Move = [[-1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0]];

impl Skeleton {
    fn bone(&mut self, node: Option<usize>, fix: Move) -> Result<u8, String> {
        let same = |a: &Move| a.iter().flatten().zip(fix.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-4);
        let known = self.found.iter().position(|found| found.node == node && same(&found.fix));
        let number = known.unwrap_or_else(|| {
            self.found.push(Found { node, fix });
            self.found.len() - 1
        });
        if number >= MOST_BONES {
            return Err(format!("it has more than {MOST_BONES} bones. Leave out those of fingers and faces"));
        }
        Ok(number as u8)
    }

    /// The bone for a mesh that is no skin. `None` if nothing in the file moves.
    pub fn stiff(&mut self, tree: &Tree, node: usize, has_skins: bool) -> Result<Option<u8>, String> {
        match tree.mover(node) {
            Some(mover) => Ok(Some(self.bone(Some(mover), inverse(&tree.place(mover))?)?)),
            None if has_skins || !tree.moves.is_empty() => Ok(Some(self.bone(None, STAY)?)),
            None => Ok(None),
        }
    }

    /// The bones for a skin: one for each of its joints. Also how its points are placed in the resting model. `binds` takes
    /// a point of the mesh to the zero of each joint.
    pub fn skin(&mut self, tree: &Tree, joints: &[usize], binds: &[Move]) -> Result<(Vec<u8>, Move), String> {
        if joints.is_empty() || joints.iter().any(|joint| *joint >= tree.locals.len()) {
            return Err("it hangs on bones that are not there".to_owned());
        }
        let deep = |joint: usize| std::iter::successors(Some(joint), |node| tree.above[*node]).count();
        let first = (0..joints.len()).min_by_key(|i| deep(joints[*i])).unwrap_or(0);
        // As the file has it, but in the shape in which its bones were put in.
        let rest = times(&tree.place(joints[first]), &binds[first]);
        let back = inverse(&rest)?;
        let bones = joints.iter().zip(binds).map(|(joint, bind)| self.bone(Some(*joint), times(bind, &back)));
        Ok((bones.collect::<Result<_, _>>()?, rest))
    }

    /// Puts parents before their children. Returns the bones, those from before in the new order, and for each old number
    /// its new one.
    fn order(self, tree: &Tree) -> Result<Ordered, String> {
        let line = |node: usize| {
            let mut line: Vec<usize> = std::iter::successors(Some(node), |node| tree.above[*node]).collect();
            line.reverse();
            line
        };
        let mut order: Vec<usize> = (0..self.found.len()).collect();
        order.sort_by_cached_key(|i| (self.found[*i].node.map(line), *i));
        let mut new = vec![0_u8; order.len()];
        order.iter().enumerate().for_each(|(now, old)| new[*old] = now as u8);
        let mut bones: Vec<Bone> = Vec::new();
        let found: Vec<Found> = order.iter().map(|i| self.found[*i].clone()).collect();
        for (number, bone) in found.iter().enumerate() {
            let above = bone.node.and_then(|node| tree.above[node]);
            let mut above = std::iter::successors(above, |node| tree.above[*node]);
            let parent =
                above.find_map(|node| found[..number].iter().position(|other| other.node == Some(node)));
            let at = apply(&inverse(&bone.fix)?, [0.0; 3], 1.0);
            let name = bone.node.map_or("still", |node| tree.names[node].as_str()).to_owned();
            bones.push(Bone { name, parent, at });
        }
        Ok((bones, found, new))
    }
}

const STAY: Move = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];

/// The bones in their last order, where each came from, and for each old number its new one.
type Ordered = (Vec<Bone>, Vec<Found>, Vec<u8>);

/// What comes of the bones of a model: the bones, their movements, and for each number that points got its last one.
pub type Finished = (Vec<Bone>, Vec<Take>, Vec<u8>);

/// `row` reads a row of numbers with so many in each.
pub fn finish(
    skeleton: Skeleton,
    tree: &Tree,
    json: &Value,
    row: impl Fn(usize, usize) -> Result<Vec<f32>, String>,
    notes: &mut Vec<String>,
) -> Result<Finished, String> {
    let (bones, found, new) = skeleton.order(tree)?;
    let mut takes: Vec<Take> = Vec::new();
    for (index, animation) in list(json, "animations").iter().enumerate() {
        if bones.is_empty() {
            break;
        }
        let name = animation.get("name").and_then(Value::as_str).unwrap_or_default();
        // Blender puts the name of the bones in front.
        let name = name.rsplit('|').next().unwrap_or_default().trim();
        let mut name = if name.is_empty() { index.to_string() } else { name.to_owned() };
        if takes.iter().any(|take| take.name == name) {
            name = format!("{name} {index}");
        }
        let tracks = tracks(animation, &row, &name, notes)?;
        if !tracks.is_empty() {
            takes.push(record(name, &tracks, tree, &bones, &found, notes));
        }
    }
    Ok((bones, takes, new))
}

fn tracks(
    animation: &Value,
    row: &impl Fn(usize, usize) -> Result<Vec<f32>, String>,
    name: &str,
    notes: &mut Vec<String>,
) -> Result<Vec<Track>, String> {
    let samplers = list(animation, "samplers");
    let mut tracks = Vec::new();
    for channel in list(animation, "channels") {
        let Some(target) = channel.get("target") else { continue };
        let Some(node) = number(target, "node") else { continue };
        let what = match target.get("path").and_then(Value::as_str) {
            Some("translation") => What::At,
            Some("rotation") => What::Turn,
            Some("scale") => What::Size,
            other => {
                notes.push(format!(
                    "{name} also changes {}, which is not known here. That was left out",
                    other.unwrap_or("something")
                ));
                continue;
            }
        };
        let sampler = number(channel, "sampler").and_then(|index| samplers.get(index));
        let sampler = sampler.ok_or_else(|| format!("the movement {name} has a channel without numbers"))?;
        let way = match sampler.get("interpolation").and_then(Value::as_str) {
            Some("STEP") => Way::Steps,
            Some("CUBICSPLINE") => Way::Curved,
            _ => Way::Straight,
        };
        let wide = if what == What::Turn { 4 } else { 3 };
        let get = |which: &str, wide: usize| {
            let index =
                number(sampler, which).ok_or_else(|| format!("the movement {name} has no {which}"))?;
            row(index, wide)
        };
        let (times, values) = (get("input", 1)?, get("output", wide)?);
        let each = if way == Way::Curved { wide * 3 } else { wide };
        if times.is_empty() || values.len() < times.len() * each || times.windows(2).any(|t| t[0] > t[1]) {
            return Err(format!("the movement {name} has numbers missing or in a wrong order"));
        }
        tracks.push(Track { node, what, times, values, way });
    }
    Ok(tracks)
}

impl Track {
    fn at(&self, time: f32) -> [f64; 4] {
        let wide = if self.what == What::Turn { 4 } else { 3 };
        let next = self.times.partition_point(|t| *t <= time);
        let (first, second) = (next.saturating_sub(1), next.min(self.times.len() - 1));
        let long = self.times[second] - self.times[first];
        let part = if long > 0.0 { ((time - self.times[first]) / long).clamp(0.0, 1.0) } else { 0.0 };
        let step = if self.way == Way::Curved { wide * 3 } else { wide };
        // In a curve the value stands between its two slopes.
        let value = |moment: usize, which: usize| -> [f64; 4] {
            std::array::from_fn(|i| {
                if i < wide { f64::from(self.values[moment * step + which * wide + i]) } else { 0.0 }
            })
        };
        let p = f64::from(part);
        let mut out = match self.way {
            Way::Steps => value(first, 0),
            Way::Straight => {
                let (a, mut b) = (value(first, 0), value(second, 0));
                // A turn and its opposite are the same turn. The shorter way is meant.
                if self.what == What::Turn && a.iter().zip(&b).map(|(a, b)| a * b).sum::<f64>() < 0.0 {
                    b = b.map(|v| -v);
                }
                if self.what == What::Turn {
                    return arc(a, b, p);
                }
                std::array::from_fn(|i| a[i] + (b[i] - a[i]) * p)
            }
            Way::Curved => {
                let (a, b, long) = (value(first, 1), value(second, 1), f64::from(long));
                let (out, into) = (value(first, 2), value(second, 0));
                let (p2, p3) = (p * p, p * p * p);
                std::array::from_fn(|i| {
                    (2.0 * p3 - 3.0 * p2 + 1.0) * a[i]
                        + (p3 - 2.0 * p2 + p) * long * out[i]
                        + (3.0 * p2 - 2.0 * p3) * b[i]
                        + (p3 - p2) * long * into[i]
                })
            }
        };
        if self.what == What::Turn {
            let long = out.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
            out = out.map(|v| v / long);
        }
        out
    }
}

/// Along the arc from one turn to another, at an even speed.
fn arc(a: [f64; 4], b: [f64; 4], part: f64) -> [f64; 4] {
    let near = a.iter().zip(&b).map(|(a, b)| a * b).sum::<f64>().clamp(-1.0, 1.0);
    let angle = f64::from(acos(near as f32));
    let sine = |angle: f64| f64::from(sin(angle as f32));
    let (from, to) = if angle < 1e-3 {
        (1.0 - part, part)
    } else {
        (sine((1.0 - part) * angle) / sine(angle), sine(part * angle) / sine(angle))
    };
    let out: [f64; 4] = std::array::from_fn(|i| a[i] * from + b[i] * to);
    let long = out.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
    out.map(|v| v / long)
}

/// Plays a movement once, and writes down where every bone is.
fn record(
    name: String,
    tracks: &[Track],
    tree: &Tree,
    bones: &[Bone],
    found: &[Found],
    notes: &mut Vec<String>,
) -> Take {
    let (first, last) = tracks.iter().fold((f32::MAX, 0.0_f32), |(first, last), track| {
        (first.min(track.times[0]), last.max(track.times[track.times.len() - 1]))
    });
    let moments = ((last - first).max(0.0) * PER_SECOND).round() as usize + 1;
    if moments > MOST_MOMENTS {
        notes.push(format!("{name} is longer than ten minutes. The rest was left out"));
    }
    let moments = moments.min(MOST_MOMENTS);
    let mut turns: Vec<Vec<Quat>> = vec![Vec::with_capacity(moments); bones.len()];
    let mut at: Vec<Vec<Vec3>> = vec![Vec::with_capacity(moments); bones.len()];
    let mut grows = 0.0_f64;
    for moment in 0..moments {
        let mut locals = tree.locals.clone();
        for track in tracks {
            let Some(local) = locals.get_mut(track.node) else { continue };
            let value = track.at(first + moment as f32 / PER_SECOND);
            match track.what {
                What::At => local.at = [value[0], value[1], value[2]],
                What::Turn => local.turn = value,
                What::Size => local.size = [value[0], value[1], value[2]],
            }
        }
        for (number, (bone, rest)) in found.iter().zip(bones).enumerate() {
            let place = bone.node.map_or(STAY, |node| times(&tree.place_with(node, &locals), &bone.fix));
            let (turn, _, size) = rigid(&place);
            grows = grows.max(size);
            turns[number].push(turn);
            at[number].push(apply(&place, rest.at.to_array().map(f64::from), 1.0));
        }
    }
    if grows > 0.03 {
        notes.push(format!(
            "in {name} bones grow or shrink, which is not known here. They only turn and move"
        ));
    }
    let pace = stay_in_place(bones, &mut at, moments);
    let small = |bone: usize| {
        let parent = bones[bone].parent;
        let seen = |m: usize| parent.map_or(Quat::NONE, |parent| turns[parent][m]).inverse() * turns[bone][m];
        let mut all: Vec<[i16; 4]> = (0..moments).map(|m| small_turn(seen(m))).collect();
        // The same turn has two forms. Without this it would go the long way round between two moments.
        for m in 1..all.len() {
            let near: i64 = all[m].iter().zip(all[m - 1]).map(|(a, b)| i64::from(*a) * i64::from(b)).sum();
            if near < 0 {
                all[m] = all[m].map(|v| -v);
            }
        }
        let still = |turn: &[i16; 4]| turn.iter().zip(&all[0]).all(|(a, b)| (a - b).abs() < 12);
        if all.iter().all(still) { vec![all[0]] } else { all }
    };
    let mut shifts = Vec::new();
    for (number, bone) in bones.iter().enumerate() {
        let shift = |m: usize| match bone.parent {
            None => at[number][m] - bone.at,
            Some(parent) => {
                let turn = turns[parent][m];
                turn.inverse().turn(at[number][m] - at[parent][m]) - (bone.at - bones[parent].at)
            }
        };
        let all: Vec<Vec3> = (0..moments).map(shift).collect();
        if all.iter().any(|shift| shift.length() > STILL) {
            let still = all.iter().all(|shift| (*shift - all[0]).length() < STILL);
            shifts.push((number, if still { vec![all[0]] } else { all }));
        }
    }
    Take { name, moments, pace, turns: (0..bones.len()).map(small).collect(), shifts }
}

/// Takes away how far the whole body gets, and says how fast that was. If it walks on the spot already, its feet tell.
fn stay_in_place(bones: &[Bone], at: &mut [Vec<Vec3>], moments: usize) -> f32 {
    let seconds = (moments - 1) as f32 / PER_SECOND;
    let level = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
    let Some(root) = bones.iter().position(|bone| bone.parent.is_none() && bone.name != "still") else {
        return 0.0;
    };
    if seconds <= 0.0 {
        return 0.0;
    }
    let far = level(at[root][moments - 1] - at[root][0]);
    let pace = far.length() / seconds;
    if pace > 0.3 && far.length() > 0.2 && !cfg!(fault = "takes_walk_away") {
        for all in at.iter_mut() {
            all.iter_mut().enumerate().for_each(|(m, at)| *at -= far * (m as f32 / (moments - 1) as f32));
        }
        return pace;
    }
    // Whatever is lowest stands on the ground, and goes back as fast as the body would go ahead.
    // Only the ends of limbs count, because many skeletons have a bone on the ground between the feet.
    let ends: Vec<usize> =
        (0..bones.len()).filter(|end| bones.iter().all(|bone| bone.parent != Some(*end))).collect();
    let height = |bone: usize, m: usize| at[bone][m].y;
    let lowest =
        |m: usize| ends.iter().copied().min_by(|a, b| height(*a, m).total_cmp(&height(*b, m))).unwrap_or(0);
    // Who runs is in the air between two steps. Then the lowest foot swings, and tells nothing.
    let floor = (0..moments).map(|m| height(lowest(m), m)).fold(f32::MAX, f32::min);
    let tall = (0..bones.len()).map(|bone| height(bone, 0)).fold(f32::MIN, f32::max) - floor;
    let near = if cfg!(fault = "feet_in_the_air_count") { f32::MAX } else { floor + tall * 0.03 };
    let stands = |m: usize| height(lowest(m), m) <= near;
    let mut speeds: Vec<f32> = (0..moments - 1)
        .filter(|m| lowest(*m) == lowest(m + 1) && stands(*m) && stands(m + 1))
        .map(|m| level(at[lowest(m)][m + 1] - at[lowest(m)][m]).length() * PER_SECOND)
        .collect();
    speeds.sort_by(f32::total_cmp);
    speeds.get(speeds.len() / 2).copied().filter(|speed| *speed > 0.15).unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two feet under hips. Each stands for a sixth of the time and goes back at 4 m/s, and then swings slowly, high
    /// up. Most of the time both are in the air.
    #[test]
    fn who_runs_on_the_spot_is_as_fast_as_the_foot_on_the_ground() {
        let bone = |name: &str, parent, at| Bone { name: name.to_owned(), parent, at };
        let bones = [
            bone("hips", None, Vec3::Y),
            bone("right", Some(0), Vec3::new(0.1, -1.0, 0.0)),
            bone("left", Some(0), Vec3::new(-0.1, -1.0, 0.0)),
        ];
        let moments = 25;
        let foot = |side: f32, start: usize| {
            let at = move |m: usize| match (m + start) % 24 {
                round @ 0..4 => Vec3::new(side, 0.0, round as f32 * 4.0 / PER_SECOND - 0.4),
                round => Vec3::new(side, 0.3, 0.4 - (round - 4) as f32 * 0.8 / 20.0),
            };
            (0..moments).map(at).collect::<Vec<_>>()
        };
        let mut at = [vec![Vec3::Y; moments], foot(0.1, 0), foot(-0.1, 12)];
        let pace = stay_in_place(&bones, &mut at, moments);
        assert!((pace - 4.0).abs() < 0.01, "{pace} m/s");
    }
}
