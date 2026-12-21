//! Many copies of a few models: the trees of a wood, the stones of a field.
//!
//! They stand still in their place, so a list of them is made once and only looked through for each picture. Every copy
//! is drawn as finely as its distance needs, and all copies of one mesh are drawn together.

use crate::{
    Light, MeshId,
    lamps::{place_stamp, stirred},
    volume::Block,
};
use das_math::{DVec3, Quat, Vec3};
use std::sync::Arc;

/// One copy. It takes 28 bytes, so there can be a hundred thousand of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Copied {
    /// From the middle of its list.
    pub at: Vec3,
    pub size: f32,
    turn: [i16; 4],
    tint: [u8; 3],
    kind: u8,
}

impl Copied {
    /// `kind` is a place in [`Copies::kinds`]. A tint of white leaves the model's own colours.
    pub fn new(kind: u8, at: Vec3, turn: Quat, size: f32, tint: Vec3) -> Self {
        let turn = turn.to_array().map(|part| (part.clamp(-1.0, 1.0) * 32_767.0) as i16);
        let tint = tint.to_array().map(|part| (part.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        Self { at, size, turn, tint, kind }
    }
}

impl Copied {
    /// See [`Copied::new`].
    pub fn kind(&self) -> u8 {
        self.kind
    }

    pub(crate) fn tint(&self) -> [u8; 3] {
        self.tint
    }

    pub fn turn(&self) -> Quat {
        let [x, y, z, w] = self.turn.map(|part| f32::from(part) / 32_767.0);
        Quat { x, y, z, w }.normalized()
    }
}

/// What copies of one kind look like.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CopyKind {
    /// Meshes from fine to coarse, and up to how many metres away each is used. A copy of twice the size counts as half
    /// as far away. Beyond the last one nothing is drawn. If a mesh is not there yet, the next one that is takes its
    /// place.
    pub levels: Vec<(MeshId, f32)>,
    /// Nothing of it is further from its foot, at size 1.
    pub reach: f32,
    pub casts: bool,
    /// How far the wind moves it, from 0 to 1. The weights of its points say which parts bend: the first how much, and
    /// the second when.
    pub sways: f32,
    /// What light bounces off, but nobody sees. Without any, light goes through these copies as if they were not there.
    pub rough: Vec<RoughPart>,
}

/// A box that a copy is roughly like, at size 1, from its foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoughPart {
    pub middle: Vec3,
    pub size: Vec3,
    /// As the eye sees it. The tint of a copy goes over it.
    pub color: Vec3,
    /// What part of the light that goes right through it is stopped, from 0 to 1. A crown of leaves stops about half.
    pub stops: f32,
    /// Leaves. What falls on one side of them comes out of the other side as well, and greener.
    pub leaves: bool,
}

/// Copies that stand together in one place.
#[derive(Clone, Debug)]
pub struct Copies {
    /// As in [`Item::id`](crate::Item::id).
    pub id: u64,
    /// The middle of them, from the eye.
    pub at: Vec3,
    pub turn: Quat,
    /// No copy stands further from the middle.
    pub reach: f32,
    pub kinds: Arc<Vec<CopyKind>>,
    pub list: Arc<Vec<Copied>>,
}

/// A copy as the graphics card gets it: see `CopyPoint` in shape.wgsl.
pub(crate) type Packed = [u32; 8];

#[derive(Clone, Copy, Debug)]
pub(crate) struct CopyRun {
    pub mesh: MeshId,
    pub first: u32,
    pub count: u32,
    /// Nothing of a copy of size 1 is further from its foot.
    pub reach: f32,
}

/// Everything a step of the picture can see: all points for which `way.dot(at) + shift > -reach * wide` holds for each of
/// these planes, and which are close enough to a line.
pub(crate) struct Region {
    planes: Vec<(Vec3, f32, f32)>,
    /// A line through the eye, and how far from it things matter.
    line: Option<(Vec3, f32)>,
    /// A point, and how far from it things matter.
    ball: Option<(Vec3, f32)>,
}

impl Region {
    /// What an eye sees, with the sizes of half its picture one metre ahead.
    pub fn view(turn: Quat, wide: f32, tall: f32) -> Self {
        let (right, up, ahead) = (turn.right(), turn.up(), turn.forward());
        let (side, top) = ((1.0 + wide * wide).sqrt(), (1.0 + tall * tall).sqrt());
        let planes = vec![
            (ahead, 0.0, 1.0),
            (ahead * wide + right, 0.0, side),
            (ahead * wide - right, 0.0, side),
            (ahead * tall + up, 0.0, top),
            (ahead * tall - up, 0.0, top),
        ];
        Self { planes, line: None, ball: None }
    }

    /// Everything within `reach` of a line through the eye.
    pub fn around(line: Vec3, reach: f32) -> Self {
        Self { planes: Vec::new(), line: Some((line, reach)), ball: None }
    }

    /// What one map of a lamp sees: forward, right and up, and how wide, as the tangent of half its angle.
    pub fn lamp(at: Vec3, reach: f32, [ahead, right, up]: [Vec3; 3], wide: f32) -> Self {
        let side = (1.0 + wide * wide).sqrt();
        let ahead = ahead * wide;
        let planes = [ahead + right, ahead - right, ahead + up, ahead - up];
        let planes = planes.map(|way| (way, -way.dot(at), side));
        Self { planes: planes.to_vec(), line: None, ball: Some((at, reach)) }
    }

    /// The same for points from the middle of a list that is at `at` and turned by `turn`.
    fn inside(&self, at: Vec3, turn: Quat) -> Self {
        let back = turn.inverse();
        let planes =
            self.planes.iter().map(|(way, shift, wide)| (back.turn(*way), shift + way.dot(at), *wide));
        let line = self.line.map(|(line, reach)| (back.turn(line), reach));
        let ball = self.ball.map(|(middle, reach)| (back.turn(middle - at), reach));
        Self { planes: planes.collect(), line, ball }
    }

    /// `eye` is where the eye is in the same axes.
    fn sees(&self, eye: Vec3, at: Vec3, reach: f32) -> bool {
        let near = |(line, far): (Vec3, f32)| {
            let limit = far + reach;
            (at - eye).cross(line).length_squared() < limit * limit
        };
        self.planes.iter().all(|(way, shift, wide)| way.dot(at) + shift > -reach * wide)
            && self.line.is_none_or(near)
            && self
                .ball
                .is_none_or(|(middle, far)| (at - middle).length_squared() < (far + reach) * (far + reach))
    }
}

/// The last part of a level's distance, squared, in which the next one takes its place.
const FADES: f32 = 0.86;

/// How much of a copy is there, in the 8 bits that hold the map in a shadow: 1 to 127 for the part of its pixels, and 128
/// more for all the others.
fn faded(part: f32, others: bool) -> u32 {
    ((part * 127.0) as u32).clamp(1, 127) | u32::from(others) << 7
}

/// Which copies a step of the picture draws, and how fine.
pub(crate) struct Sight<'a> {
    pub region: Region,
    /// Whoever is far from here is drawn coarser: the eye, or a lamp.
    pub from: Vec3,
    /// The map of the sun or of a lamp, for shadows.
    pub map: Option<u32>,
    /// Whether a mesh is there.
    pub knows: &'a dyn Fn(MeshId) -> bool,
}

/// A mesh, how far any kind that uses it reaches, and its copies.
type Chosen = (MeshId, f32, Vec<Packed>);

/// The meshes of one kind that are there. Lists share their kinds, so this is found once for many lists.
struct Level {
    /// Where the mesh is among all that this step draws.
    mesh: usize,
    /// The square of how far it is used, at size 1.
    until: f32,
}

fn levels_of(kind: &CopyKind, sight: &Sight, meshes: &mut Vec<Chosen>) -> Vec<Level> {
    let mut there: Vec<(MeshId, f32)> = Vec::new();
    if sight.map.is_some() && !kind.casts {
        return Vec::new();
    }
    for (mesh, until) in &kind.levels {
        if (sight.knows)(*mesh) {
            there.push((*mesh, *until));
        } else if let Some(last) = there.last_mut() {
            last.1 = *until;
        }
    }
    let mut levels = Vec::with_capacity(there.len());
    for (index, (_, until)) in there.iter().enumerate() {
        // Nobody counts the leaves of a shadow.
        let shown = if sight.map.is_some() { (index + 1).min(there.len() - 1) } else { index };
        let id = there[shown].0;
        let mesh = meshes.iter().position(|(known, ..)| *known == id).unwrap_or_else(|| {
            meshes.push((id, 0.0, Vec::new()));
            meshes.len() - 1
        });
        meshes[mesh].1 = meshes[mesh].1.max(kind.reach);
        levels.push(Level { mesh, until: until * until });
    }
    levels
}

/// The lists that may throw a shadow in the light of a lamp: where they are, how far they reach, and their stamp. There
/// can be thousands of lists around, and hardly ever a lamp near them.
pub(crate) fn near_lamps(
    all: &[Copies],
    lights: &[Light],
    eye: DVec3,
    knows: &dyn Fn(MeshId) -> bool,
) -> Vec<(Vec3, f32, u64)> {
    let lights: Vec<&Light> = lights.iter().filter(|light| light.shadows).collect();
    if lights.is_empty() {
        return Vec::new();
    }
    // Lists share their kinds: how far one reaches at most, and how many of its meshes are there.
    let mut kinds: Vec<(*const Vec<CopyKind>, f32, u64)> = Vec::new();
    let mut near = Vec::new();
    for copies in all {
        let at = Arc::as_ptr(&copies.kinds);
        let slot = kinds.iter().position(|(known, ..)| *known == at).unwrap_or_else(|| {
            let casts = copies.kinds.iter().any(|kind| kind.casts);
            let widest = copies.kinds.iter().map(|kind| kind.reach).fold(0.0, f32::max);
            let there = copies.kinds.iter().flat_map(|kind| &kind.levels).filter(|(mesh, _)| knows(*mesh));
            kinds.push((at, if casts { widest * 4.0 } else { -1.0 }, there.count() as u64));
            kinds.len() - 1
        });
        let (_, more, there) = kinds[slot];
        let whole = copies.reach + more;
        let lit = |light: &&Light| {
            let reach = light.reach + whole;
            (copies.at - light.at).length_squared() < reach * reach
        };
        if more >= 0.0 && lights.iter().any(lit) {
            near.push((copies.at, whole, stamp(copies, eye, there)));
        }
    }
    near
}

/// Changes when a list does, or when a mesh for it has arrived. For lamps, which draw their shadows only then.
pub(crate) fn stamp(copies: &Copies, eye: DVec3, there: u64) -> u64 {
    let [x, y, z, w] = copies.turn.to_array().map(|part| u64::from(part.to_bits()));
    let parts = [
        place_stamp(eye + copies.at.wide()),
        Arc::as_ptr(&copies.list).addr() as u64,
        there,
        x << 32 | y,
        z << 32 | w,
    ];
    parts.into_iter().fold(copies.id, stirred)
}

/// Lists with something that light bounces off, of which a part may be in a box around `middle`.
pub(crate) fn rough_lists(all: &[Copies], middle: Vec3, half: Vec3) -> impl Iterator<Item = &Copies> {
    all.iter().filter(move |copies| {
        let rough = copies.kinds.iter().filter(|kind| !kind.rough.is_empty());
        let widest = rough.map(|kind| kind.reach).fold(0.0, f32::max);
        let apart = (copies.at - middle).abs() - half;
        let reach = copies.reach + widest * 4.0;
        widest > 0.0 && apart.x < reach && apart.y < reach && apart.z < reach
    })
}

/// What light bounces off in one list, from the eye.
pub(crate) fn rough_blocks(copies: &Copies) -> impl Iterator<Item = Block> {
    copies.list.iter().flat_map(move |copy| {
        let turn = copies.turn * copy.turn();
        let foot = copies.at + copies.turn.turn(copy.at);
        let tint = Vec3::from_array(copy.tint.map(|part| f32::from(part) / 255.0));
        let parts = copies.kinds.get(usize::from(copy.kind)).map_or(&[][..], |kind| &kind.rough);
        parts.iter().map(move |part| Block {
            at: foot + turn.turn(part.middle * copy.size),
            turn,
            size: part.size * copy.size,
            color: Vec3::new(part.color.x * tint.x, part.color.y * tint.y, part.color.z * tint.z),
            glow: 0.0,
            stops: part.stops,
            leaves: part.leaves,
        })
    })
}

/// For every kind in a list how far its nearest copy is from the eye. A copy of twice the size counts as half as far away.
/// `ahead` is how much nearer all of them may soon be. Kinds that are too far away to be seen are left out.
pub(crate) fn nearest(copies: &Copies, ahead: f32, least: f32) -> Vec<(&CopyKind, f32)> {
    let kinds = &copies.kinds;
    let far = |kind: &CopyKind| kind.levels.last().map_or(0.0, |(_, until)| *until);
    let widest = kinds.iter().map(|kind| far(kind).max(kind.reach)).fold(0.0, f32::max);
    if copies.at.length() > copies.reach + widest * 4.0 {
        return Vec::new();
    }
    let eye = copies.turn.inverse().turn(-copies.at);
    let mut found = vec![f32::MAX; kinds.len()];
    for copy in copies.list.iter() {
        if let Some(found) = found.get_mut(usize::from(copy.kind)) {
            *found = found.min((copy.at - eye).length_squared() / (copy.size * copy.size).max(1e-9));
        }
    }
    let near = kinds.iter().zip(found).filter(|(kind, found)| *found < far(kind) * far(kind));
    near.map(|(kind, found)| (kind, (found.sqrt() - kind.reach - ahead).max(least))).collect()
}

/// Adds everything that is seen to the long list, all copies of one mesh together. `first_item` is where the first of
/// the lists is among the items.
///
/// Most copies are too far away to be seen, so that is asked first, and nothing is turned: the eye is moved into each
/// list instead.
pub(crate) fn choose(all: &[Copies], first_item: u32, sight: &Sight, long: &mut Vec<Packed>) -> Vec<CopyRun> {
    let mut meshes: Vec<Chosen> = Vec::new();
    let mut known: Vec<(*const Vec<CopyKind>, Vec<Vec<Level>>)> = Vec::new();
    for (index, copies) in all.iter().enumerate() {
        let widest = copies.kinds.iter().map(|kind| kind.reach).fold(0.0, f32::max);
        // Copies are seldom more than a few times as large as their model.
        let whole = copies.reach + widest * 4.0;
        if !sight.region.sees(Vec3::ZERO, copies.at, whole) || copies.list.is_empty() {
            continue;
        }
        let kinds_at = Arc::as_ptr(&copies.kinds);
        let slot = known.iter().position(|(kinds, _)| *kinds == kinds_at).unwrap_or_else(|| {
            let levels = copies.kinds.iter().map(|kind| levels_of(kind, sight, &mut meshes)).collect();
            known.push((kinds_at, levels));
            known.len() - 1
        });
        let kinds = &known[slot].1;
        let last = |levels: &Vec<Level>| levels.last().map_or(0.0, |level| level.until);
        let until = kinds.iter().map(last).fold(0.0, f32::max);
        let gap = ((copies.at - sight.from).length() - whole).max(0.0);
        if gap * gap > until * 16.0 {
            continue;
        }
        let eye = copies.turn.inverse().turn(sight.from - copies.at);
        let region = sight.region.inside(copies.at, copies.turn);
        let item = (first_item + index as u32) | sight.map.unwrap_or(0) << 24;
        for copy in copies.list.iter() {
            let kind = usize::from(copy.kind);
            let Some(levels) = kinds.get(kind) else { continue };
            let far = (copy.at - eye).length_squared();
            let size = copy.size * copy.size;
            let Some(number) = levels.iter().position(|level| far < level.until * size) else { continue };
            let level = &levels[number];
            let reach = copies.kinds[kind].reach * copy.size;
            if !region.sees(eye, copy.at, reach) {
                continue;
            }
            let [a, b, c, d] = copy.turn.map(|part| u32::from(part as u16));
            let [red, green, blue] = copy.tint.map(u32::from);
            let sways = (copies.kinds[kind].sways.clamp(0.0, 1.0) * 255.0) as u32;
            let mut add = |mesh: usize, fades: u32| {
                meshes[mesh].2.push([
                    copy.at.x.to_bits(),
                    copy.at.y.to_bits(),
                    copy.at.z.to_bits(),
                    copy.size.to_bits(),
                    a | b << 16,
                    c | d << 16,
                    red | green << 8 | blue << 16 | sways << 24,
                    item | fades << 24,
                ]);
            };
            let ends = level.until * size;
            let part = (far - ends * FADES) / (ends * (1.0 - FADES));
            let next = levels.get(number + 1);
            // A shadow is too soft to show it, and neighbours can stand for the same mesh.
            let jumps = next.is_none_or(|next| next.mesh != level.mesh);
            if part <= 0.0 || sight.map.is_some() || !jumps || cfg!(fault = "levels_jump") {
                add(level.mesh, 0);
                continue;
            }
            add(level.mesh, faded(part, true));
            if let Some(next) = next {
                add(next.mesh, faded(part, false));
            }
        }
    }
    meshes.sort_by_key(|(mesh, ..)| *mesh);
    let mut runs = Vec::with_capacity(meshes.len());
    for (mesh, reach, copies) in meshes.into_iter().filter(|(.., copies)| !copies.is_empty()) {
        runs.push(CopyRun { mesh, first: long.len() as u32, count: copies.len() as u32, reach });
        long.extend(copies);
    }
    runs
}
