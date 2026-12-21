//! Shapes that rays can hit, for what a mirror shows beyond the edge of the picture. A browser has no ray tracing
//! hardware, so trees of boxes lead a ray to the few triangles that it could hit.
//!
//! One buffer holds everything: a header, the things of this picture with their tree, and then the shapes, which stay.

use crate::{
    Bone, Copies, CopyKind, Gpu, MeshId, copies, kit, lamps::stirred, mesh::Loaded, renderer::Thing,
    store::Store,
};
use das_asset::{Level, POINT_BYTES, Packed};
use das_math::{DVec3, Quat, Vec3};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Nothing further from the eye than this is found.
const REACH: f32 = 90.0;
/// Things in one picture, the nearest first.
const MOST: usize = 2048;
/// Copies among them, such as trees.
const MOST_COPIES: usize = 512;
/// A copy that is smaller than this part of its distance is left out: grass and pebbles.
const TINY: f32 = 0.03;
/// Triangles of one shape. A mirror needs no more, so a coarser level will do.
pub const ENOUGH: u32 = 3000;
/// And of a copy, because there are many kinds.
const ENOUGH_OF_COPIES: usize = 1000;
/// Whatever has more than this even in its coarsest level is left out.
const TOO_MANY: u32 = 12_000;
/// After this many pictures the tree of copies may be made again, and after so many metres it is.
const AGE: u32 = 12;
const AWAY: f64 = 3.0;
/// Rows of four numbers: two for the header, the things and then the copies, the nodes over both, the marks, and the
/// shapes from here on.
const ROW: usize = 16;
const THINGS: usize = 2;
const NODES: usize = THINGS + (MOST + MOST_COPIES) * 4;
const MARKS: usize = NODES + (MOST + MOST_COPIES) * 4;
/// As many marks as mirrors show, and the rows of one.
const MOST_MARKS: usize = 64;
const MARK_ROWS: usize = 5;
const SHAPES: usize = MARKS + MOST_MARKS * MARK_ROWS;
const ROWS: usize = 16 * 1024 * 1024 / ROW;
/// Rows of shapes that one picture sends. More at once makes it late.
const AT_ONCE: usize = 2 * 1024 * 1024 / ROW;
pub const BYTES: u64 = (ROWS * ROW) as u64;

/// What the last number of a thing says: that it is a shape and not a box, and above that its tint.
const SHAPE: usize = 1;
const COPY: usize = 2;
/// One of many parts of a body. A ray whose light is spread wide, by a rough mirror or because all of it is far away, meets
/// something round there and not hundreds of triangles. In place of the tint is the triangle that something round in its place looks like.
const PART: usize = 3;
const WHITE: usize = 0xFF_FFFF;

type Row = [f32; 4];
type Bounds = (Vec3, Vec3);

/// What rays can hit of a mesh, with a tree over it, or several if it has bones: each bone carries its own part. Making
/// it takes longer than all else about a new mesh, so whoever makes meshes on another thread makes this there too.
#[derive(Debug, Default, PartialEq)]
pub struct Shape {
    parts: Vec<Part>,
    /// Nodes of all parts, and then the triangles.
    rows: Vec<Row>,
    triangles: usize,
}

#[derive(Debug, PartialEq)]
struct Part {
    bone: usize,
    node: usize,
    /// The triangle that looks most like all of it.
    looks: usize,
    bounds: Bounds,
}

fn row(v: Vec3, last: u32) -> Row {
    [v.x, v.y, v.z, f32::from_bits(last)]
}

fn around(list: &[Bounds], which: &[u32]) -> Bounds {
    let far = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
    which.iter().map(|i| list[*i as usize]).fold((far, -far), |(a, b), (c, d)| (a.min(c), b.max(d)))
}

fn area((low, high): Bounds) -> f32 {
    let size = high - low;
    size.x * size.y + size.y * size.z + size.z * size.x
}

/// So few are split in the best place along their longest way. Most nodes of a tree are that small.
const FEW: usize = 16;

/// The same as [`split`] for a few boxes.
fn split_few(list: &[Bounds], which: &mut [u32]) -> usize {
    let count = which.len();
    let middle = |i: u32| list[i as usize].0 + list[i as usize].1;
    let far = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
    let (low, high) = which.iter().fold((far, -far), |(a, b), i| (a.min(middle(*i)), b.max(middle(*i))));
    let wide = (high - low).to_array();
    let longest = (0..3).max_by(|a, b| wide[*a].total_cmp(&wide[*b])).unwrap_or(0);
    let mut places = [0.0; FEW];
    for (place, i) in places.iter_mut().zip(which.iter()) {
        *place = middle(*i).to_array()[longest];
    }
    for end in 1..count {
        let mut at = end;
        while at > 0 && (places[at], which[at]) < (places[at - 1], which[at - 1]) {
            places.swap(at, at - 1);
            which.swap(at, at - 1);
            at -= 1;
        }
    }
    if count < 3 {
        return count / 2;
    }
    let join = |(a, b): Bounds, i: u32| (a.min(list[i as usize].0), b.max(list[i as usize].1));
    let mut right = [0.0; FEW];
    let mut sum = (far, -far);
    for at in (1..count).rev() {
        sum = join(sum, which[at]);
        right[at] = area(sum) * (count - at) as f32;
    }
    sum = (far, -far);
    let mut best = (f32::MAX, count / 2);
    for at in 1..count {
        sum = join(sum, which[at - 1]);
        let cost = area(sum) * at as f32 + right[at];
        if cost < best.0 {
            best = (cost, at);
        }
    }
    best.1
}

/// Splits where rays have the least to look at. Returns how many go to the first side. This runs for hundreds of moving
/// things in every picture, so it takes no memory and sorts nothing that it need not.
fn split(list: &[Bounds], which: &mut [u32]) -> usize {
    const BINS: usize = 12;
    if which.len() <= FEW {
        return split_few(list, which);
    }
    let far = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
    let nothing = ((far, -far), 0_usize);
    let middle = |i: u32| (list[i as usize].0 + list[i as usize].1) * 0.5;
    let (low, high) = which.iter().fold((far, -far), |(a, b), i| (a.min(middle(*i)), b.max(middle(*i))));
    let (low, wide) = (low.to_array(), (high - low).to_array());
    let bin = |i: u32, axis: usize| {
        let at = middle(i).to_array()[axis];
        (((at - low[axis]) / wide[axis] * BINS as f32) as usize).min(BINS - 1)
    };
    let join = |((a, b), n): (Bounds, usize), ((c, d), m): (Bounds, usize)| ((a.min(c), b.max(d)), n + m);
    let cost = |(own, count): (Bounds, usize)| if count == 0 { 0.0 } else { area(own) * count as f32 };
    let mut best = (f32::MAX, 0, 0);
    for axis in (0..3).filter(|axis| wide[*axis] > 1e-5) {
        let mut bins = [nothing; BINS];
        for i in which.iter() {
            let own = &mut bins[bin(*i, axis)];
            *own = join(*own, (list[*i as usize], 1));
        }
        let mut right = [0.0; BINS];
        let mut sum = nothing;
        for at in (1..BINS).rev() {
            sum = join(sum, bins[at]);
            right[at] = cost(sum);
        }
        sum = nothing;
        for at in 1..BINS {
            sum = join(sum, bins[at - 1]);
            let cost = cost(sum) + right[at];
            if cost < best.0 {
                best = (cost, axis, at);
            }
        }
    }
    let (found, axis, at) = best;
    let mut first = 0;
    if found < f32::MAX {
        for i in 0..which.len() {
            if bin(which[i], axis) < at {
                which.swap(i, first);
                first += 1;
            }
        }
    }
    if first > 0 && first < which.len() {
        return first;
    }
    let longest = (0..3).max_by(|a, b| wide[*a].total_cmp(&wide[*b])).unwrap_or(0);
    let place = |i: &u32| middle(*i).to_array()[longest];
    which.sort_unstable_by(|a, b| place(a).total_cmp(&place(b)).then(a.cmp(b)));
    which.len() / 2
}

/// What is still to be put under one side of a node.
enum Rest {
    /// Of the groups, from here to there.
    Groups(usize, usize),
    /// Of the boxes in their new order.
    Boxes(usize, usize),
}

/// A tree over boxes. Each node has both of its children's boxes in it: where they begin with the child's number, and where
/// they end with how many it holds. None means that the child is a node. Also gives the boxes in the order of the leaves.
/// The boxes of one group stay together, which is much less work if there are many, and right for the parts of one body.
fn tree(list: &[Bounds], groups: &[&[u32]], leaf: usize) -> (Vec<Row>, Vec<u32>) {
    let nowhere = Vec3::new(1e30, 1e30, 1e30);
    let empty = [row(nowhere, 0), row(nowhere, 1), row(nowhere, 0), row(nowhere, 1)];
    let of_groups: Vec<Bounds> = groups.iter().map(|group| around(list, group)).collect();
    let mut which: Vec<u32> = (0..groups.len() as u32).filter(|i| !groups[*i as usize].is_empty()).collect();
    let (mut nodes, mut order) = (empty.to_vec(), Vec::with_capacity(list.len()));
    // The node and its side.
    let mut work = vec![(None, Rest::Groups(0, which.len()))];
    while let Some((place, mut rest)) = work.pop() {
        if let Rest::Groups(first, end) = rest
            && end - first == 1
        {
            let start = order.len();
            order.extend_from_slice(groups[which[first] as usize]);
            rest = Rest::Boxes(start, order.len());
        }
        let ((low, high), count) = match rest {
            Rest::Groups(first, end) => (around(&of_groups, &which[first..end]), usize::MAX),
            Rest::Boxes(first, end) => (around(list, &order[first..end]), end - first),
        };
        let own = match place {
            // The first node has no box of its own around it.
            None => 0,
            Some(place) => {
                if let Rest::Boxes(first, _) = rest
                    && count <= leaf
                {
                    nodes[place] = row(low, first as u32);
                    nodes[place + 1] = row(high, count as u32);
                    continue;
                }
                let own = nodes.len() / 4;
                nodes[place] = row(low, own as u32);
                nodes[place + 1] = row(high, 0);
                nodes.extend(empty);
                own
            }
        };
        let sides = [Some(own * 4), Some(own * 4 + 2)];
        match rest {
            Rest::Groups(first, end) if first == end => {}
            Rest::Boxes(first, end) if end - first == 1 => work.push((sides[0], rest)),
            Rest::Groups(first, end) => {
                let cut = first + split(&of_groups, &mut which[first..end]);
                work.extend([(sides[0], Rest::Groups(first, cut)), (sides[1], Rest::Groups(cut, end))]);
            }
            Rest::Boxes(first, end) => {
                let cut = first + split(list, &mut order[first..end]);
                work.extend([(sides[0], Rest::Boxes(first, cut)), (sides[1], Rest::Boxes(cut, end))]);
            }
        }
    }
    (nodes, order)
}

struct Corner {
    at: Vec3,
    facing: [i16; 2],
    uv: u32,
    color: u32,
    stuff: u32,
    bone: u8,
}

/// A direction as a place on a square.
fn folded(way: Vec3) -> [i16; 2] {
    let sum = (way.x.abs() + way.y.abs() + way.z.abs()).max(1e-6);
    let (mut x, mut y) = (way.x / sum, way.y / sum);
    if way.z < 0.0 {
        (x, y) = ((1.0 - y.abs()) * 1_f32.copysign(x), (1.0 - x.abs()) * 1_f32.copysign(y));
    }
    [x, y].map(|v| (v * 32767.0).round() as i16)
}

fn corner(point: &[u8; POINT_BYTES]) -> Corner {
    let word = |i: usize| u32::from_le_bytes([point[i], point[i + 1], point[i + 2], point[i + 3]]);
    let small = |i: usize| f32::from(i16::from_le_bytes([point[i], point[i + 1]])) / 32767.0;
    let most = (0..4).max_by_key(|i| (point[36 + i], 4 - i)).unwrap_or(0);
    Corner {
        at: Vec3::new(f32::from_bits(word(0)), f32::from_bits(word(4)), f32::from_bits(word(8))),
        facing: folded(Vec3::new(small(12), small(14), small(16))),
        uv: word(20),
        color: word(24),
        stuff: word(28),
        // Ground has its surfaces where others have bones.
        bone: if point[31] == crate::GROUND { 0 } else { point[32 + most] },
    }
}

impl Shape {
    /// How many triangles.
    fn count(&self) -> usize {
        (self.rows.len() - self.triangles) / 5
    }

    pub fn of(mesh: &Packed) -> Self {
        let whole = [Level { first: 0, count: mesh.order.len() as u32, off: 0.0 }];
        Self::new(mesh, if mesh.levels.is_empty() { &whole } else { &mesh.levels })
    }

    /// Whether there is anything to work out. Whatever is too fine for rays is left out of mirrors.
    pub(crate) fn is_wanted(mesh: &Packed) -> bool {
        let coarsest = mesh.levels.last().map_or(mesh.order.len() as u32, |level| level.count);
        coarsest / 3 <= TOO_MANY
    }

    /// As numbers, on the way to another thread.
    pub fn to_words(&self) -> Vec<u32> {
        let mut out = Vec::with_capacity(2 + self.parts.len() * 9 + self.rows.len() * 4);
        out.extend([self.parts.len() as u32, self.triangles as u32]);
        for Part { bone, node, looks, bounds: (low, high) } in &self.parts {
            out.extend([*bone as u32, *node as u32, *looks as u32]);
            out.extend([low, high].iter().flat_map(|corner| corner.to_array()).map(f32::to_bits));
        }
        out.extend(self.rows.iter().flatten().map(|number| number.to_bits()));
        out
    }

    /// `None` if these are not the numbers of a shape.
    pub fn from_words(words: &[u32]) -> Option<Self> {
        let ([parts, triangles], rest) = words.split_first_chunk::<2>()?;
        let (parts, rows) = rest.split_at_checked((*parts as usize).checked_mul(9)?)?;
        let part = |words: &[u32; 9]| {
            let at = |i: usize| f32::from_bits(words[i]);
            let bounds = (Vec3::new(at(3), at(4), at(5)), Vec3::new(at(6), at(7), at(8)));
            Part { bone: words[0] as usize, node: words[1] as usize, looks: words[2] as usize, bounds }
        };
        Some(Self {
            parts: parts.as_chunks::<9>().0.iter().map(part).collect(),
            rows: rows.as_chunks::<4>().0.iter().map(|row| row.map(f32::from_bits)).collect(),
            triangles: *triangles as usize,
        })
    }

    fn new(mesh: &Packed, levels: &[Level]) -> Self {
        let small = levels.iter().find(|level| level.count / 3 <= ENOUGH).or(levels.last());
        let Some(level) = small.filter(|level| level.count > 0 && level.count / 3 <= TOO_MANY) else {
            return Self::default();
        };
        let points = mesh.points.as_chunks::<POINT_BYTES>().0;
        let order = &mesh.order[level.first as usize..][..level.count as usize];
        let triangles: Vec<[Corner; 3]> =
            order.as_chunks::<3>().0.iter().map(|t| t.map(|i| corner(&points[i as usize]))).collect();
        let bounds: Vec<Bounds> =
            triangles.iter().map(|[a, b, c]| (a.at.min(b.at).min(c.at), a.at.max(b.at).max(c.at))).collect();
        let mut by_bone: BTreeMap<u8, Vec<u32>> = BTreeMap::new();
        for (i, [a, ..]) in triangles.iter().enumerate() {
            by_bone.entry(a.bone).or_default().push(i as u32);
        }
        let (mut rows, mut parts, mut sorted) = (Vec::new(), Vec::new(), Vec::new());
        for (bone, which) in by_bone {
            let (mut nodes, which) = tree(&bounds, &[&which], 3);
            // Leaves count from the first triangle of the whole shape.
            for half in nodes.as_chunks_mut::<2>().0 {
                if half[1][3].to_bits() > 0 {
                    half[0][3] = f32::from_bits(half[0][3].to_bits() + sorted.len() as u32);
                }
            }
            // The largest one, because a shield says more than a screw.
            let wide = |i: &u32| {
                let [a, b, c] = &triangles[*i as usize];
                (b.at - a.at).cross(c.at - a.at).length()
            };
            let largest = (0..which.len()).max_by(|a, b| wide(&which[*a]).total_cmp(&wide(&which[*b])));
            let looks = sorted.len() + largest.unwrap_or(0);
            parts.push(Part { bone: bone.into(), node: rows.len(), looks, bounds: around(&bounds, &which) });
            rows.extend(nodes);
            sorted.extend(which);
        }
        let first = rows.len();
        for i in sorted {
            let [a, b, c] = &triangles[i as usize];
            rows.extend([a, b, c].map(|corner| row(corner.at, corner.uv)));
            let pair = |[x, y]: [i16; 2]| f32::from_bits(u32::from(x as u16) | u32::from(y as u16) << 16);
            rows.push([pair(a.facing), pair(b.facing), pair(c.facing), 0.0]);
            rows.push([f32::from_bits(a.color), f32::from_bits(a.stuff), 0.0, 0.0]);
        }
        Self { parts, rows, triangles: first }
    }
}

/// From the shape to the place around the eye: three rows.
type Pose = Bone;

fn pose(at: Vec3, turn: Quat, size: Vec3) -> Pose {
    let (x, y, z) = (turn.turn(Vec3::X) * size.x, turn.turn(Vec3::Y) * size.y, turn.turn(Vec3::Z) * size.z);
    [[x.x, y.x, z.x, at.x], [x.y, y.y, z.y, at.y], [x.z, y.z, z.z, at.z]]
}

/// First `b`, then `a`.
fn after(a: &Pose, b: &Pose) -> Pose {
    a.map(|a| {
        std::array::from_fn(|i| {
            a[0] * b[0][i] + a[1] * b[1][i] + a[2] * b[2][i] + if i == 3 { a[3] } else { 0.0 }
        })
    })
}

fn moved(m: &Pose, v: Vec3) -> Vec3 {
    let [x, y, z] = m.map(|r| r[0] * v.x + r[1] * v.y + r[2] * v.z + r[3]);
    Vec3::new(x, y, z)
}

fn back(m: &Pose) -> Option<Pose> {
    let column = |i: usize| Vec3::new(m[0][i], m[1][i], m[2][i]);
    let (a, b, c, at) = (column(0), column(1), column(2), column(3));
    let volume = a.dot(b.cross(c));
    if volume.abs() < 1e-12 || !volume.is_finite() {
        return None;
    }
    let rows = [b.cross(c), c.cross(a), a.cross(b)].map(|r| r / volume);
    Some(rows.map(|r| [r.x, r.y, r.z, -r.dot(at)]))
}

fn moved_bounds(m: &Pose, (low, high): Bounds) -> Bounds {
    let (middle, half) = (moved(m, (low + high) * 0.5), (high - low) * 0.5);
    let [x, y, z] = m.map(|r| r[0].abs() * half.x + r[1].abs() * half.y + r[2].abs() * half.z);
    let reach = Vec3::new(x, y, z) + Vec3::new(1e-4, 1e-4, 1e-4);
    (middle - reach, middle + reach)
}

/// A copy that a ray can hit.
struct Near<'a> {
    far: f32,
    pose: Pose,
    mesh: &'a Loaded,
    tint: usize,
}

/// Meshes from fine to coarse, and up to where each is used.
type Levels<'a> = Vec<(&'a Loaded, f32)>;

/// The marks that are nearest to the eye, in the order in which they lie on each other.
fn near_marks(all: &[Row]) -> Vec<Row> {
    if cfg!(fault = "mirrors_show_no_marks") {
        return Vec::new();
    }
    let all = all.as_chunks::<MARK_ROWS>().0;
    // Large ones are seen from further away.
    let far = |mark: &[Row; MARK_ROWS]| {
        let [x, y, z, wide] = mark[0];
        Vec3::new(x, y, z).length() / wide.max(0.01)
    };
    let mut which: Vec<usize> = (0..all.len()).collect();
    which.sort_by(|a, b| far(&all[*a]).total_cmp(&far(&all[*b])).then(a.cmp(b)));
    which.truncate(MOST_MARKS);
    which.sort_unstable();
    which.into_iter().flat_map(|i| all[i].iter().copied()).collect()
}

/// The lists of which a copy may be near enough.
fn near_lists(all: &[Copies]) -> impl Iterator<Item = &Copies> {
    all.iter().filter(|copies| {
        let widest = copies.kinds.iter().map(|kind| kind.reach).fold(0.0, f32::max);
        // Copies are seldom more than a few times as large as their model.
        !copies.list.is_empty() && copies.at.length() - copies.reach - widest * 4.0 < REACH
    })
}

/// The nearest copies, each as coarse as a mirror allows.
fn near_copies<'a>(all: &[Copies], find: impl Fn(MeshId) -> Option<&'a Loaded>) -> Vec<Near<'a>> {
    let mut found: Vec<Near> = Vec::new();
    // Lists share their kinds. For each its meshes that rays can hit, and up to where each is used.
    let mut known: Vec<(*const Vec<CopyKind>, Vec<Levels>)> = Vec::new();
    let meshes = |kind: &CopyKind| {
        let mesh = |(id, until): &(MeshId, f32)| {
            let mesh = find(*id)?;
            let mesh = mesh.mirrored.and_then(&find).unwrap_or(mesh);
            // One that is too fine for rays has no shape.
            (!mesh.shape.rows.is_empty()).then_some((mesh, *until))
        };
        let mut levels: Levels = kind.levels.iter().filter_map(mesh).collect();
        // Those with too many triangles go, as long as one is left.
        let first = levels.iter().position(|(mesh, _)| mesh.shape.count() <= ENOUGH_OF_COPIES);
        levels.drain(..first.unwrap_or(levels.len().saturating_sub(1)));
        levels
    };
    for copies in near_lists(all) {
        let own = Arc::as_ptr(&copies.kinds);
        let slot = known.iter().position(|(kinds, _)| *kinds == own).unwrap_or_else(|| {
            known.push((own, copies.kinds.iter().map(meshes).collect()));
            known.len() - 1
        });
        let eye = copies.turn.inverse().turn(-copies.at);
        for copy in copies.list.iter() {
            let kind = usize::from(copy.kind());
            let Some(levels) = known[slot].1.get(kind).filter(|levels| !levels.is_empty()) else { continue };
            let reach = copies.kinds[kind].reach * copy.size;
            let square = (copy.at - eye).length_squared();
            let most = (reach / TINY).min(REACH + reach);
            if square > most * most {
                continue;
            }
            let middle = square.sqrt();
            let last = copies.kinds[kind].levels.last().map_or(0.0, |(_, until)| *until);
            if middle > last * copy.size {
                continue;
            }
            // As if it were twice as far away.
            let fits = levels.iter().find(|(_, until)| middle * 2.0 < until * copy.size);
            let mesh = fits.or(levels.last()).map(|(mesh, _)| *mesh);
            let at = copies.at + copies.turn.turn(copy.at);
            let pose = || pose(at, copies.turn * copy.turn(), Vec3::new(1.0, 1.0, 1.0) * copy.size);
            let [red, green, blue] = copy.tint().map(usize::from);
            let tint = red | green << 8 | blue << 16;
            found.extend(mesh.map(|mesh| Near { far: middle - reach, pose: pose(), mesh, tint }));
        }
    }
    found.sort_by(|a, b| a.far.total_cmp(&b.far));
    found.truncate(MOST_COPIES);
    found
}

/// Copies stand still, so their tree stays until one of these changes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Woods {
    /// Where the eye was. Everything in the tree is seen from there.
    from: DVec3,
    stamp: u64,
    age: u32,
    count: u32,
}

pub(crate) struct Rays {
    pub buffer: wgpu::Buffer,
    store: Store,
    woods: Option<Woods>,
    /// The shapes that the tree of copies points to.
    of_woods: BTreeSet<u32>,
    /// How many marks are there.
    marks: u32,
}

impl Rays {
    pub fn new(gpu: &Gpu) -> Self {
        let buffer = kit::buffer(&gpu.device, "rays", BYTES, wgpu::BufferUsages::STORAGE);
        Self { buffer, store: Store::new(SHAPES, ROWS), woods: None, of_woods: BTreeSet::new(), marks: 0 }
    }

    /// See [`Renderer::forget`](crate::Renderer::forget).
    pub fn forget(&mut self) {
        self.woods = None;
    }

    /// Which marks mirrors show. Call it before `write`.
    pub fn write_marks(&mut self, gpu: &Gpu, marks: &[Row]) {
        let near = near_marks(marks);
        self.marks = (near.len() / MARK_ROWS) as u32;
        gpu.queue.write_buffer(&self.buffer, (MARKS * ROW) as u64, kit::bytes(&near));
    }

    /// Writes everything around the eye that a ray can hit. `bodies` says for each thing after the boxes what its shape is,
    /// and where its bones are. `find` knows the meshes of copies.
    pub fn write<'a>(
        &mut self,
        gpu: &Gpu,
        things: &[Thing],
        bodies: impl Fn(usize) -> Option<(&'a Loaded, &'a [Bone])>,
        eye: DVec3,
        copies: &[Copies],
        find: impl Fn(MeshId) -> Option<&'a Loaded>,
    ) {
        let mut near: Vec<(f32, usize)> = things
            .iter()
            .enumerate()
            .filter(|(_, thing)| !thing.clear && (thing.casts || thing.is_box))
            .map(|(i, thing)| (thing.at.length() - thing.reach, i))
            .filter(|(far, _)| *far < REACH)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(MOST);
        let shapes: Vec<_> =
            near.iter().map(|(_, i)| if things[*i].is_box { None } else { bodies(*i) }).collect();
        let stamp = near_lists(copies).fold(1, |sum, list| {
            let there = list.kinds.iter().flat_map(|kind| &kind.levels).filter(|(id, _)| find(*id).is_some());
            stirred(sum, copies::stamp(list, eye, there.count() as u64))
        });
        let stays = self.woods.filter(|woods| {
            let same = woods.stamp == stamp && woods.from.distance(eye) < AWAY;
            same || woods.age < AGE
        });
        let near_ones = if stays.is_some() { None } else { Some(near_copies(copies, &find)) };
        let of_things = shapes.iter().flatten().map(|(mesh, _)| *mesh);
        if near_ones.is_some() {
            self.of_woods.clear();
        }
        let more = self.send(gpu, of_things.chain(near_ones.iter().flatten().map(|copy| copy.mesh)));
        self.woods = match (near_ones, stays) {
            (Some(near), _) => {
                self.of_woods = near.iter().map(|copy| copy.mesh.version).collect();
                // While some of them are on their way it is made again soon.
                let stamp = if more { 0 } else { stamp };
                Some(Woods { from: eye, stamp, age: 0, count: self.write_copies(gpu, &near) })
            }
            (None, stays) => stays.map(|woods| Woods { age: woods.age + 1, ..woods }),
        };

        let (mut rows, mut bounds) = (Vec::with_capacity(near.len()), Vec::with_capacity(near.len()));
        // Where the parts of each thing begin.
        let mut begins = vec![0];
        let mut put = |m: &Pose, own: Bounds, what: [u32; 4]| {
            if bounds.len() < MOST
                && let Some(inverse) = back(m)
            {
                rows.push([inverse[0], inverse[1], inverse[2], what.map(f32::from_bits)]);
                bounds.push(moved_bounds(m, own));
            }
            bounds.len()
        };
        for ((_, i), shape) in near.iter().zip(shapes) {
            let (i, thing) = (*i, &things[*i]);
            let whole = pose(thing.at, thing.turn, thing.size);
            let Some((mesh, bones)) = shape else {
                if thing.is_box {
                    let half = Vec3::new(0.5, 0.5, 0.5);
                    begins.push(put(&whole, (-half, half), [0, 0, i as u32, 0]));
                }
                continue;
            };
            let Some(first) = self.store.at(mesh.version) else { continue };
            // Something round may stand for each part of what has bones, if nobody could tell. Else it may have any form.
            let has_parts = mesh.shape.parts.len() > 1;
            let mut end = None;
            for part in &mesh.shape.parts {
                let own = bones.get(part.bone).map(|bone| after(&whole, bone));
                let kind = if has_parts { PART | part.looks << 8 } else { SHAPE | WHITE << 8 };
                let what = [first + part.node, first + mesh.shape.triangles, i, kind].map(|n| n as u32);
                end = Some(put(own.as_ref().unwrap_or(&whole), part.bounds, what));
            }
            begins.extend(end);
        }
        let all: Vec<u32> = (0..rows.len() as u32).collect();
        let groups: Vec<&[u32]> = begins.windows(2).map(|ends| &all[ends[0]..ends[1]]).collect();
        let (nodes, which) = tree(&bounds, &groups, 1);
        let (count, shift) =
            self.woods.map_or((0, Vec3::ZERO), |woods| (woods.count, (eye - woods.from).narrow()));
        let numbers = [rows.len() as u32, count].map(f32::from_bits);
        let mut out: Vec<Row> = vec![[numbers[0], REACH, numbers[1], 0.0], row(shift, self.marks)];
        out.extend(which.iter().flat_map(|i| rows[*i as usize]));
        gpu.queue.write_buffer(&self.buffer, 0, kit::bytes(&out));
        gpu.queue.write_buffer(&self.buffer, (NODES * ROW) as u64, kit::bytes(&nodes));
    }

    /// Writes the copies with their own tree, as seen from here. Returns how many things they are.
    fn write_copies(&self, gpu: &Gpu, copies: &[Near]) -> u32 {
        let (mut rows, mut bounds) = (Vec::new(), Vec::new());
        for copy in copies {
            let (Some(first), Some(inverse)) = (self.store.at(copy.mesh.version), back(&copy.pose)) else {
                continue;
            };
            for part in copy.mesh.shape.parts.iter().take(MOST_COPIES - bounds.len()) {
                let what = [first + part.node, first + copy.mesh.shape.triangles, 0, COPY | copy.tint << 8];
                rows.push([inverse[0], inverse[1], inverse[2], what.map(|n| f32::from_bits(n as u32))]);
                bounds.push(moved_bounds(&copy.pose, part.bounds));
            }
        }
        let all: Vec<u32> = (0..rows.len() as u32).collect();
        let (mut nodes, which) = tree(&bounds, &all.chunks(1).collect::<Vec<_>>(), 1);
        // They come after the things, and so do their nodes.
        for half in nodes.as_chunks_mut::<2>().0 {
            half[0][3] = f32::from_bits(half[0][3].to_bits() + MOST as u32);
        }
        let out: Vec<Row> = which.iter().flat_map(|i| rows[*i as usize]).collect();
        gpu.queue.write_buffer(&self.buffer, ((THINGS + MOST * 4) * ROW) as u64, kit::bytes(&out));
        gpu.queue.write_buffer(&self.buffer, ((NODES + MOST * 4) * ROW) as u64, kit::bytes(&nodes));
        rows.len() as u32
    }

    /// Hands over the shapes that are not there yet, the first ones first. Returns whether some have to wait.
    fn send<'a>(&mut self, gpu: &Gpu, meshes: impl Iterator<Item = &'a Loaded>) -> bool {
        let meshes: Vec<&Loaded> = meshes.filter(|mesh| !mesh.shape.rows.is_empty()).collect();
        let wanted: Vec<(u32, usize)> =
            meshes.iter().map(|mesh| (mesh.version, mesh.shape.rows.len())).collect();
        let plan = self.store.plan(&wanted, &self.of_woods, AT_ONCE);
        for (i, from) in plan.send {
            gpu.queue.write_buffer(&self.buffer, (from * ROW) as u64, kit::bytes(&meshes[i].shape.rows));
        }
        plan.more
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_box_is_in_the_tree_once_and_inside_of_those_above_it() {
        let mut seed = 1;
        let mut dice = || {
            seed = das_math::mixed(seed, 7);
            (seed >> 40) as f32 / (1_u64 << 24) as f32
        };
        for count in [0_usize, 1, 2, 3, 50, 777] {
            let list: Vec<Bounds> = (0..count)
                .map(|_| {
                    let at = Vec3::new(dice(), dice(), dice()) * 20.0;
                    (at, at + Vec3::new(dice(), dice(), dice()))
                })
                .collect();
            let all: Vec<u32> = (0..count as u32).collect();
            let (nodes, which) = tree(&list, &all.chunks(7).collect::<Vec<_>>(), 3);
            assert_eq!(which.len(), count);
            let mut found = vec![0; count];
            let far = Vec3::new(1e31, 1e31, 1e31);
            let mut work = vec![(0_usize, (-far, far))];
            while let Some((node, above)) = work.pop() {
                for half in nodes[node * 4..][..4].as_chunks::<2>().0 {
                    let at = |r: Row| Vec3::new(r[0], r[1], r[2]);
                    let own = (at(half[0]), at(half[1]));
                    let (link, holds) = (half[0][3].to_bits() as usize, half[1][3].to_bits() as usize);
                    if own.0.x >= 1e30 {
                        continue;
                    }
                    assert!(own.0.min(above.0) == above.0 && own.1.max(above.1) == above.1);
                    if holds == 0 {
                        work.push((link, own));
                    }
                    for i in &which[link..link + holds] {
                        found[*i as usize] += 1;
                        let item = list[*i as usize];
                        assert!(item.0.min(own.0) == own.0 && item.1.max(own.1) == own.1);
                    }
                }
            }
            assert!(found.iter().all(|times| *times == 1), "{count} boxes: {found:?}");
        }
    }

    /// 140 people of 15 parts each. Prints how long a tree takes, and how much a ray has to look at.
    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_tree_takes() {
        let mut seed = 5;
        let mut dice = || {
            seed = das_math::mixed(seed, 7);
            (seed >> 40) as f32 / (1_u64 << 24) as f32
        };
        let mut list: Vec<Bounds> = Vec::new();
        for _ in 0..136 {
            let feet = Vec3::new(dice() * 40.0, 0.0, dice() * 40.0);
            for _ in 0..15 {
                let at = feet + Vec3::new(dice() * 0.8, dice() * 1.8, dice() * 0.8);
                list.push((at, at + Vec3::new(0.1 + dice() * 0.2, 0.1 + dice() * 0.4, 0.1 + dice() * 0.2)));
            }
        }
        let mut nodes = Vec::new();
        let start = std::time::Instant::now();
        for _ in 0..200 {
            let all: Vec<u32> = (0..list.len() as u32).collect();
            (nodes, _) = tree(&list, &all.chunks(15).collect::<Vec<_>>(), 1);
        }
        let each = start.elapsed().as_secs_f64() * 5.0;
        let half = |half: &[Row; 2]| {
            let at = |r: Row| Vec3::new(r[0], r[1], r[2]);
            if half[0][0] >= 1e30 { 0.0 } else { area((at(half[0]), at(half[1]))) }
        };
        let work: f32 = nodes.as_chunks::<2>().0.iter().map(half).sum();
        println!("{} boxes: {each:.3} ms, {work:.0} m² to look at", list.len());
    }

    /// How many boxes and triangles a ray has to look at in a shape: on average, and for the worst of a hundred.
    fn work_of(shape: &Shape) -> ([f32; 2], f32) {
        let mut seed = 11;
        let mut dice = || {
            seed = das_math::mixed(seed, 3);
            (seed >> 40) as f32 / (1_u64 << 24) as f32
        };
        let at = |i: usize| Vec3::new(shape.rows[i][0], shape.rows[i][1], shape.rows[i][2]);
        let last = |i: usize| shape.rows[i][3].to_bits() as usize;
        let mut all: Vec<[f32; 2]> = Vec::new();
        for Part { node, bounds: (low, high), .. } in &shape.parts {
            let wide = *high - *low;
            for _ in 0..400 {
                let mut inside = || *low + Vec3::new(dice() * wide.x, dice() * wide.y, dice() * wide.z);
                let (from, to) = (inside(), inside());
                let way = (to - from).direction_or(Vec3::X);
                let from = from - way * wide.length();
                let over = way.to_array().map(|v| 1.0 / if v.abs() < 1e-9 { 1e-9 } else { v });
                let enters = |i: usize, most: f32| {
                    let (a, b, from) = (at(i).to_array(), at(i + 1).to_array(), from.to_array());
                    let (mut first, mut end) = (0.0_f32, most);
                    for axis in 0..3 {
                        let (p, q) =
                            ((a[axis] - from[axis]) * over[axis], (b[axis] - from[axis]) * over[axis]);
                        (first, end) = (first.max(p.min(q)), end.min(p.max(q)));
                    }
                    (first <= end).then_some(first)
                };
                let (mut stack, mut best) = (vec![*node], f32::MAX);
                let mut work = [0.0, 0.0];
                while let Some(node) = stack.pop() {
                    work[0] += 1.0;
                    let mut next = Vec::new();
                    for side in [node, node + 2] {
                        let Some(far) = enters(side, best) else { continue };
                        if last(side + 1) == 0 {
                            next.push((far, shape.parts[0].node + last(side) * 4));
                            continue;
                        }
                        for i in 0..last(side + 1) {
                            work[1] += 1.0;
                            let row = shape.triangles + (last(side) + i) * 5;
                            let (a, b, c) = (at(row), at(row + 1), at(row + 2));
                            let (ab, ac) = (b - a, c - a);
                            let p = way.cross(ac);
                            let size = ab.dot(p);
                            if size.abs() < 1e-14 {
                                continue;
                            }
                            let t = from - a;
                            let q = t.cross(ab);
                            let (u, v, far) = (t.dot(p) / size, way.dot(q) / size, ac.dot(q) / size);
                            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 0.0 && far < best {
                                best = far;
                            }
                        }
                    }
                    next.sort_by(|a, b| b.0.total_cmp(&a.0));
                    stack.extend(next.into_iter().map(|(_, node)| node));
                }
                all.push(work);
            }
        }
        all.sort_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1])));
        let mean = [0, 1].map(|i| all.iter().map(|work| work[i]).sum::<f32>() / all.len().max(1) as f32);
        (mean, all.get(all.len() * 99 / 100).map_or(0.0, |work| work[0] + work[1]))
    }

    /// Which models are slow in mirrors. `DAS_PACKS=a.pack,b.pack cargo test -p das_render slow_in_mirrors -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn which_models_are_slow_in_mirrors() {
        struct Gathers(Vec<Packed>, usize);
        impl crate::Card for Gathers {
            fn add_skin(&mut self, _: bool) -> Result<crate::SkinNumber, String> {
                self.1 += 1;
                Ok(crate::SkinNumber::new(self.1))
            }
            fn fill_skin(&mut self, _: (crate::SkinNumber, bool), _: usize, _: &das_asset::Size) {}
            fn add_packed(&mut self, mesh: &Packed) -> MeshId {
                self.0.push(mesh.clone());
                MeshId::made(self.0.len() as u32)
            }
        }
        let files = std::env::var("DAS_PACKS").unwrap_or_default();
        let mut all = Vec::new();
        for file in files.split(',').filter(|file| !file.is_empty()) {
            let pack = crate::Pack::default();
            if let Err(problem) = pack.more(&std::fs::read(file).unwrap()) {
                println!("{file}: {problem}");
                continue;
            }
            pack.ask_all();
            let mut card = Gathers(Vec::new(), 100);
            while pack.take_one(&mut card).unwrap() {}
            for name in pack.names() {
                for level in 0..pack.outline(&name).unwrap().errors.len() {
                    let far = [0.0, 30.0, 300.0][level.min(2)];
                    let Some(id) = pack.mesh(&name, far) else { continue };
                    let Some(mesh) = (0..card.0.len()).find(|i| MeshId::made(*i as u32 + 1) == id) else {
                        continue;
                    };
                    let shape = Shape::of(&card.0[mesh]);
                    if !shape.rows.is_empty() {
                        all.push((work_of(&shape), shape.count(), shape.parts.len(), name.clone(), level));
                    }
                }
            }
        }
        all.sort_by(|a, b| b.0.0[0].total_cmp(&a.0.0[0]));
        for ((mean, worst), count, parts, name, level) in all.iter().take(40) {
            println!(
                "{name} {level}: {count} triangles, {parts} parts, {mean:.0?} boxes and triangles, worst {worst}"
            );
        }
    }

    #[test]
    fn a_pose_and_its_way_back_cancel_out() {
        let there = pose(
            Vec3::new(3.0, -2.0, 7.0),
            Quat::around(Vec3::new(0.6, 0.8, 0.0), 1.1),
            Vec3::new(2.0, 0.5, 3.0),
        );
        let v = Vec3::new(0.3, 0.7, -0.2);
        assert!((moved(&back(&there).unwrap(), moved(&there, v)) - v).length() < 1e-5);
        assert!((moved(&after(&there, &there), v) - moved(&there, moved(&there, v))).length() < 1e-4);
    }

    #[test]
    fn a_shape_comes_back_the_same_from_another_thread() {
        let mut mesh = Packed { order: (0..60).collect(), ..Packed::default() };
        for i in 0..60 {
            let at = Vec3::new(i as f32 * 0.3, (i % 7) as f32, (i % 3) as f32);
            let paint = das_asset::Paint { bones: [(i / 30) as u8, 0, 0, 0], ..das_asset::Paint::default() };
            das_asset::put_point(&mut mesh.points, at, Vec3::Y, [0.2, 0.7], &paint);
        }
        let shape = Shape::of(&mesh);
        assert!(shape.rows.len() > 20 * 5);
        let words = shape.to_words();
        assert_eq!(Shape::from_words(&words).map(|back| back.to_words()), Some(words));
        assert!(Shape::from_words(&[]).is_none() && Shape::from_words(&[9, 0, 1]).is_none());
        assert_eq!(Shape::from_words(&Shape::default().to_words()), Some(Shape::default()));
    }
}
