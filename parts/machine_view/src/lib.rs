//! What machines from das_machines look like.
//!
//! A machine can have thousands of parts, and there can be many machines. So only blocks near the eye are drawn part
//! by part. From further away each block is one mesh, made of a few plain boxes in the colours of its parts.

mod shards;
mod trails;

pub use shards::Shards;
pub use trails::Trails;

use das_entity::{Entity, World};
use das_machines::{
    Block, Built, HOLLOW, Machine, Machines, Part, PartKind, SIDE, Wheel, WheelKind, wheels_of,
};
use das_math::{Quat, Vec3, mixed};
use das_model::{Mesh, MeshPoint};
use das_physics::form;
use das_render::{Body, MeshId, Pack, Packed, Rough, Scene};
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

/// Blocks nearer than this many metres are drawn part by part.
const NEAR: f32 = 45.0;
/// Light bounces off what is nearer than this.
const BOUNCES: f32 = 30.0;
/// Windows and wheels further away than this are not drawn.
const WINDOWS: f32 = 160.0;
/// How much a pane lets through.
const CLEAR: f32 = 0.985;
/// Seconds that a door takes to open.
const OPENS: f32 = 0.55;
/// New meshes in one picture at the most, so that none takes long.
const NEW_MESHES: usize = 2;

/// What one kind of part looks like. The middle of its model is the middle of the part.
#[derive(Clone)]
pub struct PartLook {
    pub mesh: MeshId,
    /// Roughly, for what is far away and for bounced light.
    pub color: Vec3,
    pub roughness: f32,
    pub metal: f32,
    /// Whether the colour that a player chose shows.
    pub painted: bool,
    /// Its pane, if it is a window. `mesh` is the frame around it then.
    pub glass: Option<MeshId>,
    /// A finer model from a file, and what it is called there. `mesh` is shown until it has arrived.
    pub worn: Option<(Pack, String)>,
}

/// One model for several parts of one kind that lie side by side, so that a hull is made of plates and not of cubes.
#[derive(Clone)]
struct Sheet {
    kind: u16,
    /// Cells along the axes of its model.
    size: [i32; 3],
    pack: Pack,
    name: String,
}

/// Where a sheet lies on a machine, and the parts it stands for.
#[derive(Clone)]
struct Laid {
    sheet: usize,
    /// The middle, and how the model is turned.
    at: Vec3,
    turn: Quat,
    parts: Vec<u32>,
}

/// One box of a block, in cells from the corner of the block.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Chunk {
    low: [i32; 3],
    size: [i32; 3],
    kind: u16,
    color: u8,
}

struct Baked {
    mark: u64,
    chunks: Vec<Chunk>,
    /// Windows, wheels and doors. They are never part of the mesh.
    apart: Vec<u32>,
    laid: Vec<Laid>,
    /// Parts that no sheet stands for.
    single: Vec<u32>,
    /// Its mesh, once it has been far enough away to need one.
    mesh: Option<MeshId>,
}

/// Draws machines. Keep one for as long as the game runs.
#[derive(Default)]
pub struct MachineView {
    looks: BTreeMap<u16, PartLook>,
    /// The largest first.
    sheets: Vec<Sheet>,
    /// What a part's `color` means. White if there is none.
    pub colors: Vec<Vec3>,
    blocks: BTreeMap<(Entity, [i32; 3]), Baked>,
    free: Vec<MeshId>,
    made: u32,
    /// The kinds that are wheels, and how each wheel is turned now: where its middle is, how it is turned, and how far it
    /// has rolled, in radians.
    rolling: BTreeSet<u16>,
    wheels: BTreeMap<(Entity, u32), (Vec3, Quat, f32)>,
    /// The same wheels as the last [`roll`](Self::roll) found them.
    found: Vec<(Entity, Wheel)>,
    rolled_at: f64,
    /// Doors: which way they go aside, along their own axes, and how far each is open now, from 0 to 1.
    slides: BTreeMap<u16, Vec3>,
    doors: BTreeMap<(Entity, u32), f32>,
    /// How many bodies the last picture had for machines. For budgets and questions.
    pub drawn: usize,
}

impl MachineView {
    /// Meshes that it makes are numbered from `first` upwards. See `das_render::MeshId::made`.
    pub fn new(first: u32) -> Self {
        Self { made: first, ..Self::default() }
    }

    pub fn add(&mut self, kind: u16, look: PartLook) {
        self.looks.insert(kind, look);
    }

    /// Says what several parts of a kind look like together: the model `name` of `pack` stands for `size` cells of it along
    /// its own axes, and is turned to where it fits. The part must fill one cell. The model has to look right from all sides
    /// and each way up. Only parts of one colour are joined, and one that is damaged is seen by itself again.
    pub fn join(&mut self, kind: u16, size: [i32; 3], pack: &Pack, name: &str) {
        self.sheets.push(Sheet { kind, size, pack: pack.clone(), name: name.to_owned() });
        self.sheets.sort_by_key(|sheet| std::cmp::Reverse(sheet.size.iter().product::<i32>()));
        self.blocks.values_mut().for_each(|baked| baked.mark = !baked.mark);
    }

    /// Says that a kind of part is a door, and which way it goes aside, in metres along its own axes. See
    /// `das_machines::DoorKind`. [`roll`](Self::roll) moves it.
    pub fn slide(&mut self, kind: u16, way: Vec3) {
        self.slides.insert(kind, way);
    }

    fn color(&self, look: &PartLook, color: u8) -> Vec3 {
        let chosen = self.colors.get(usize::from(color)).copied().unwrap_or(Vec3::new(1.0, 1.0, 1.0));
        if look.painted { chosen } else { Vec3::new(1.0, 1.0, 1.0) }
    }

    /// Lets the wheels of all machines hang on their springs and roll. Call it before [`show`](Self::show). `now`
    /// is the time of the picture, in seconds.
    pub fn roll(&mut self, world: &World, now: f64) {
        let seconds = (now - self.rolled_at).clamp(0.0, 0.25) as f32;
        self.rolled_at = now;
        self.move_doors(world, seconds);
        let kinds = world.view::<(&WheelKind, &PartKind)>().map(|(_, (_, kind))| kind.number as u16);
        let kinds: BTreeSet<u16> = kinds.collect();
        if kinds != self.rolling {
            // What is a wheel is in none of the meshes that were made before.
            self.rolling = kinds;
            self.blocks.values_mut().for_each(|baked| baked.mark = !baked.mark);
        }
        self.found.clear();
        if self.rolling.is_empty() {
            return;
        }
        let mut old = std::mem::take(&mut self.wheels);
        for (machine, _) in world.view::<&Machine>() {
            for wheel in wheels_of(world, machine) {
                let key = (machine, wheel.part);
                let before = old.remove(&key).map_or(0.0, |(.., rolled)| rolled);
                let rolled = before + wheel.speed * seconds / wheel.kind.radius.max(0.05);
                self.wheels.insert(key, (wheel.at, wheel.turn, rolled % std::f32::consts::TAU));
                self.found.push((machine, wheel));
            }
        }
    }

    /// All wheels at the last [`roll`](Self::roll), and whose they are. For [`Trails`], and for sounds.
    pub fn wheels(&self) -> &[(Entity, Wheel)] {
        &self.found
    }

    fn move_doors(&mut self, world: &World, seconds: f32) {
        if self.slides.is_empty() {
            return;
        }
        let mut old = std::mem::take(&mut self.doors);
        for (machine, _) in world.view::<&Machine>() {
            for part in world.list::<Part>(machine).iter().filter(|part| self.slides.contains_key(&part.kind))
            {
                let key = (machine, part.id);
                let goal = f32::from(part.open);
                let now = old.remove(&key).unwrap_or(goal);
                let step = seconds / OPENS;
                self.doors.insert(key, now + (goal - now).clamp(-step, step));
            }
        }
    }

    /// Adds machines to a picture. Each comes with where it is from the eye, as `Session::seen` gives it. `glow` says
    /// how much of its own light a part shows, such as an engine at work.
    pub fn show(
        &mut self,
        machines: &Machines,
        seen: impl Iterator<Item = (Entity, Vec3, Quat)>,
        glow: &dyn Fn(Entity, &Part) -> f32,
        scene: &mut Scene,
    ) {
        let (before, mut there) = (scene.bodies.len(), BTreeSet::new());
        let mut left = NEW_MESHES;
        for (machine, at, turn) in seen {
            let Some(built) = machines.of(machine) else { continue };
            let side = SIDE as f32 * built.cell_size();
            for (place, block) in built.blocks() {
                there.insert((machine, *place));
                let corner = Vec3::from_array(place.map(|part| part as f32 * side));
                let middle = at + turn.turn(corner + Vec3::new(side, side, side) * 0.5);
                let far = middle.length() - side * 0.87;
                let key = (machine, *place);
                if self.blocks.get(&key).is_none_or(|baked| baked.mark != block.mark()) {
                    let is_apart = |kind| {
                        let glass = self.looks.get(&kind).is_some_and(|look| look.glass.is_some());
                        glass || self.rolling.contains(&kind) || self.slides.contains_key(&kind)
                    };
                    let chunks = chunks(built, *place, &is_apart);
                    let apart = parts_of(built, block).filter(|part| is_apart(part.kind)).map(|part| part.id);
                    let apart = apart.collect();
                    let (laid, single) = self.lay(built, *place, block);
                    let baked = Baked { mark: block.mark(), chunks, apart, laid, single, mesh: None };
                    let old = self.blocks.insert(key, baked);
                    self.end(old, scene);
                }
                if far < BOUNCES {
                    self.bounce(key, built, (at, turn), scene);
                }
                let mut mesh = self.blocks.get(&key).and_then(|baked| baked.mesh);
                if far > NEAR && mesh.is_none() && left > 0 {
                    left -= 1;
                    mesh = self.bake(key, built, scene);
                }
                if let Some(mesh) = mesh.filter(|_| far > NEAR) {
                    let id = mixed(machine.to_bits(), mixed(7, block_number(*place)));
                    scene.bodies.push(Body {
                        id,
                        mesh,
                        at: at + turn.turn(corner + Vec3::new(side, side, side) * 0.5),
                        turn,
                        ..Body::default()
                    });
                    let baked = self.blocks.get(&key).filter(|_| far < WINDOWS);
                    for part in baked.iter().flat_map(|baked| &baked.apart).filter_map(|id| built.part(*id)) {
                        self.part(machines, built, (machine, at, turn), part, glow(machine, part), scene);
                    }
                    continue;
                }
                let Some(baked) = self.blocks.get(&key) else { continue };
                let mut single = |id: &u32| {
                    let Some(part) = built.part(*id) else { return };
                    self.part(machines, built, (machine, at, turn), part, glow(machine, part), scene);
                };
                baked.single.iter().for_each(&mut single);
                let mut whole = Vec::new();
                for laid in &baked.laid {
                    match self.sheet(built, (machine, at, turn), laid) {
                        Some(body) => whole.push(body),
                        None => laid.parts.iter().for_each(&mut single),
                    }
                }
                scene.bodies.extend(whole);
            }
        }
        let gone: Vec<_> = self.blocks.keys().filter(|key| !there.contains(*key)).copied().collect();
        for key in gone {
            let old = self.blocks.remove(&key);
            self.end(old, scene);
        }
        self.drawn = scene.bodies.len() - before;
    }

    fn end(&mut self, old: Option<Baked>, scene: &mut Scene) {
        if let Some(mesh) = old.and_then(|baked| baked.mesh) {
            scene.meshes.push((mesh, None));
            self.free.push(mesh);
        }
    }

    /// Finds the largest sheets that fit onto what is there.
    fn lay(&self, built: &Built, place: [i32; 3], block: &Block) -> (Vec<Laid>, Vec<u32>) {
        let (mut laid, mut done) = (Vec::new(), BTreeSet::new());
        let corner = place.map(|part| part * SIDE);
        for (index, sheet) in self.sheets.iter().enumerate() {
            let turns = [
                Quat::NONE,
                Quat::around(Vec3::Y, FRAC_PI_2),
                Quat::around(Vec3::X, FRAC_PI_2),
                Quat::around(Vec3::Z, FRAC_PI_2),
                Quat::around(Vec3::Y, FRAC_PI_2) * Quat::around(Vec3::X, FRAC_PI_2),
                Quat::around(Vec3::X, FRAC_PI_2) * Quat::around(Vec3::Y, FRAC_PI_2),
            ];
            let long = Vec3::from_array(sheet.size.map(|cells| cells as f32));
            let mut ways: Vec<([i32; 3], Quat)> = Vec::new();
            for turn in turns {
                let size = turn.turn(long).to_array().map(|cells| cells.abs().round() as i32);
                if ways.iter().all(|(other, _)| *other != size) {
                    ways.push((size, turn));
                }
            }
            for first in parts_of(built, block).filter(|part| part.kind == sheet.kind) {
                let cell = [first.x, first.y, first.z].map(i32::from);
                for (size, turn) in &ways {
                    // A sheet ends where the block does: each block is worked out alone.
                    if (0..3).any(|i| cell[i] + size[i] > corner[i] + SIDE) {
                        continue;
                    }
                    let cells = (0..size[0])
                        .flat_map(|x| (0..size[1]).flat_map(move |y| (0..size[2]).map(move |z| [x, y, z])));
                    let same = |step: [i32; 3]| {
                        let part = built.part(built.part_at([0, 1, 2].map(|i| cell[i] + step[i]))?)?;
                        let joins = part.kind == first.kind
                            && (part.color == first.color || cfg!(fault = "sheets_mix_colours"));
                        (joins && !done.contains(&part.id)).then_some(part.id)
                    };
                    let Some(parts) = cells.map(same).collect::<Option<Vec<u32>>>() else { continue };
                    done.extend(parts.iter().copied());
                    let middle = [0, 1, 2].map(|i| cell[i] as f32 + size[i] as f32 * 0.5);
                    let at = Vec3::from_array(middle) * built.cell_size();
                    laid.push(Laid { sheet: index, at, turn: *turn, parts });
                    break;
                }
            }
        }
        let single = block.parts().iter().filter(|id| !done.contains(*id)).copied().collect();
        (laid, single)
    }

    /// `None` while its model is not there, or if one of its parts is damaged.
    fn sheet(&self, built: &Built, (machine, at, turn): (Entity, Vec3, Quat), laid: &Laid) -> Option<Body> {
        let sheet = &self.sheets[laid.sheet];
        let look = self.looks.get(&sheet.kind)?;
        let first = built.part(*laid.parts.first()?)?;
        if laid.parts.iter().any(|id| built.part(*id).is_none_or(|part| part.worn() > 0.0)) {
            return None;
        }
        let at = at + turn.turn(laid.at);
        Some(Body {
            id: mixed(machine.to_bits(), mixed(11, u64::from(first.id))),
            mesh: sheet.pack.mesh(&sheet.name, at.length())?,
            at,
            turn: turn * laid.turn,
            tint: self.color(look, first.color),
            ..Body::default()
        })
    }

    fn part(
        &self,
        machines: &Machines,
        built: &Built,
        (machine, at, turn): (Entity, Vec3, Quat),
        part: &Part,
        glow: f32,
        scene: &mut Scene,
    ) {
        let Some(look) = self.looks.get(&part.kind) else { return };
        let wheel = self
            .wheels
            .get(&(machine, part.id))
            .map(|(at, turn, rolled)| (*at, (*turn * Quat::around(Vec3::X, -rolled)).normalized()));
        let Some((middle, own)) = wheel.or_else(|| built.spot_of(machines, part)) else { return };
        let aside = self.slides.get(&part.kind).zip(self.doors.get(&(machine, part.id)));
        let aside = aside.map_or(Vec3::ZERO, |(way, open)| *way * (open * open * (3.0 - 2.0 * open)));
        let at = at + turn.turn(middle + own.turn(aside));
        // Harm shows as soot.
        let tint = self.color(look, part.color) * (1.0 - 0.75 * part.worn());
        let id = mixed(machine.to_bits(), u64::from(part.id));
        if let Some(mesh) = look.glass {
            // Cracks and dirt from harm take the view.
            let clear = CLEAR * (1.0 - 0.6 * part.worn());
            let id = mixed(id, 3);
            scene.bodies.push(Body { id, mesh, at, turn: turn * own, clear, ..Body::default() });
        }
        let worn = look.worn.as_ref().and_then(|(pack, name)| pack.mesh(name, at.length()));
        let mesh = worn.unwrap_or(look.mesh);
        scene.bodies.push(Body { id, mesh, at, turn: turn * own, tint, glow, ..Body::default() });
    }

    fn bounce(&self, key: (Entity, [i32; 3]), built: &Built, (at, turn): (Vec3, Quat), scene: &mut Scene) {
        let Some(baked) = self.blocks.get(&key) else { return };
        for (index, chunk) in baked.chunks.iter().enumerate() {
            let Some(look) = self.looks.get(&chunk.kind) else { continue };
            let (low, size) = chunk.metres(key.1, built.cell_size());
            let own = mixed(baked.mark, index as u64);
            scene.rough.push(Rough {
                id: mixed(key.0.to_bits(), mixed(own, block_number(key.1))),
                at: at + turn.turn(low + size * 0.5),
                turn,
                size,
                color: look.color.each_times(self.color(look, chunk.color)),
            });
        }
    }

    /// One mesh for a whole block.
    fn bake(&mut self, key: (Entity, [i32; 3]), built: &Built, scene: &mut Scene) -> Option<MeshId> {
        let baked = self.blocks.get(&key)?;
        let (cell, mut mesh) = (built.cell_size(), Mesh::default());
        let side = SIDE as f32 * cell;
        let middle =
            Vec3::from_array(key.1.map(|part| part as f32 * side)) + Vec3::new(side, side, side) * 0.5;
        for chunk in &baked.chunks {
            let Some(look) = self.looks.get(&chunk.kind) else { continue };
            let (low, size) = chunk.metres(key.1, cell);
            let paint = MeshPoint {
                color: look.color.each_times(self.color(look, chunk.color)),
                roughness: look.roughness,
                metal: look.metal,
                ..MeshPoint::default()
            };
            add_box(&mut mesh, low + size * 0.5 - middle, Quat::NONE, size, false, paint);
        }
        let number = self.free.pop().unwrap_or_else(|| {
            self.made += 1;
            MeshId::made(self.made - 1)
        });
        scene.meshes.push((number, Some(Arc::new(Packed::from(&mesh)))));
        self.blocks.get_mut(&key)?.mesh = Some(number);
        Some(number)
    }
}

fn parts_of<'a>(built: &'a Built, block: &'a Block) -> impl Iterator<Item = &'a Part> {
    block.parts().iter().filter_map(|id| built.part(*id))
}

impl Chunk {
    /// Its low corner and size, along the axes of the machine.
    fn metres(&self, block: [i32; 3], cell: f32) -> (Vec3, Vec3) {
        let low = [0, 1, 2].map(|i| (block[i] * SIDE + self.low[i]) as f32 * cell);
        (Vec3::from_array(low), Vec3::from_array(self.size.map(|part| part as f32 * cell)))
    }
}

/// Large boxes of one kind and colour, without what is drawn apart.
fn chunks(built: &Built, block: [i32; 3], is_apart: &dyn Fn(u16) -> bool) -> Vec<Chunk> {
    let slot = |[x, y, z]: [i32; 3]| ((x * SIDE + y) * SIDE + z) as usize;
    let all = || (0..SIDE).flat_map(|x| (0..SIDE).flat_map(move |y| (0..SIDE).map(move |z| [x, y, z])));
    let mut full: Vec<Option<(u16, u8)>> = Vec::with_capacity((SIDE * SIDE * SIDE) as usize);
    for cell in all() {
        let id = built.part_at([0, 1, 2].map(|i| block[i] * SIDE + cell[i]));
        let part = id.and_then(|id| built.part(id)).filter(|part| !is_apart(part.kind));
        full.push(part.map(|part| (part.kind, part.color)));
    }
    let mut out = Vec::new();
    for cell in all() {
        let Some(own) = full[slot(cell)] else { continue };
        let mut size = [1; 3];
        for axis in [2, 1, 0] {
            // As long as the whole next layer is the same.
            while cell[axis] + size[axis] < SIDE {
                let mut from = cell;
                from[axis] += size[axis];
                let mut layer = size;
                layer[axis] = 1;
                let same = (0..layer[0]).all(|x| {
                    (0..layer[1]).all(|y| {
                        (0..layer[2])
                            .all(|z| full[slot([from[0] + x, from[1] + y, from[2] + z])] == Some(own))
                    })
                });
                if !same {
                    break;
                }
                size[axis] += 1;
            }
        }
        for x in 0..size[0] {
            for y in 0..size[1] {
                for z in 0..size[2] {
                    full[slot([cell[0] + x, cell[1] + y, cell[2] + z])] = None;
                }
            }
        }
        out.push(Chunk { low: cell, size, kind: own.0, color: own.1 });
    }
    out
}

/// A box, or a ramp that rises towards `-Z`.
fn add_box(mesh: &mut Mesh, at: Vec3, turn: Quat, size: Vec3, ramp: bool, paint: MeshPoint) {
    let half = size * 0.5;
    for out in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z] {
        if ramp && out == Vec3::Z {
            continue;
        }
        let side = if out.y.abs() > 0.5 { Vec3::Z } else { Vec3::Y };
        let across = side.cross(out);
        let first = mesh.points.len() as u32;
        let slope = Vec3::new(0.0, size.z, size.y).direction_or(Vec3::Y);
        let facing = if ramp && out == Vec3::Y { slope } else { out };
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let mut corner = (out + across * u + side * v).each_times(half);
            // The upper back edge comes down to the floor.
            if ramp && corner.z > 0.0 {
                corner.y = -half.y;
            }
            let point = MeshPoint { at: at + turn.turn(corner), facing: turn.turn(facing), ..paint };
            mesh.points.push(point);
        }
        mesh.order.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    }
}

/// A box whose edges are cut off a little. They catch the light, and that is how we see that something is a panel.
fn add_bevelled_box(mesh: &mut Mesh, size: Vec3, bevel: f32, paint: MeshPoint) {
    let (half, first) = ((size * 0.5).to_array(), mesh.points.len() as u32);
    // Each corner has a point for each of its three faces.
    for corner in 0..8_u32 {
        for face in 0..3 {
            let sign = |axis: usize| if corner >> axis & 1 == 1 { 1.0 } else { -1.0 };
            let at = |axis: usize| sign(axis) * (half[axis] - if axis == face { 0.0 } else { bevel });
            let mut facing = [0.0; 3];
            facing[face] = sign(face);
            let (at, facing) = (Vec3::new(at(0), at(1), at(2)), Vec3::from_array(facing));
            mesh.points.push(MeshPoint { at, facing, ..paint });
        }
    }
    let point = |corner: u32, face: usize| first + corner * 3 + face as u32;
    let mut add = |points: &[u32]| {
        let at = |i: usize| mesh.points[points[i] as usize].at;
        let out = (at(1) - at(0)).cross(at(2) - at(0)).dot(at(0) + at(1) + at(2)) > 0.0;
        for i in 2..points.len() {
            let (a, b) = if out { (i - 1, i) } else { (i, i - 1) };
            mesh.order.extend([points[0], points[a], points[b]]);
        }
    };
    for face in 0..3 {
        let (u, v) = ((face + 1) % 3, (face + 2) % 3);
        for side in 0..2 {
            let base = side << face;
            add(&[base, base | 1 << u, base | 1 << u | 1 << v, base | 1 << v]
                .map(|corner| point(corner, face)));
        }
        // The four edges along this axis lie between the two other faces.
        for edge in 0..4 {
            let base = (edge & 1) << u | (edge >> 1) << v;
            let end = base | 1 << face;
            add(&[point(base, u), point(end, u), point(end, v), point(base, v)]);
        }
    }
    for corner in 0..8 {
        add(&[point(corner, 0), point(corner, 1), point(corner, 2)]);
    }
}

/// A plain model for a part, for games that have none yet: a box or a ramp with a gap around it, so that you can
/// see where one ends and the next begins.
pub fn plain_part(size: Vec3, kind: u32, paint: MeshPoint) -> Mesh {
    let mut mesh = Mesh::default();
    let size = size - Vec3::new(0.006, 0.006, 0.006);
    if kind == form::WEDGE {
        add_box(&mut mesh, Vec3::ZERO, Quat::NONE, size, true, paint);
        return mesh;
    }
    if kind != HOLLOW {
        add_bevelled_box(&mut mesh, size, 0.022, paint);
        return mesh;
    }
    // A frame of twelve bars.
    let thick = 0.06_f32.min(size.x.min(size.y).min(size.z) * 0.3);
    for axis in 0..3 {
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let (whole, mut at, mut bar) = (size.to_array(), [0.0; 3], [thick; 3]);
            bar[axis] = whole[axis];
            at[(axis + 1) % 3] = a * (whole[(axis + 1) % 3] - thick) * 0.5;
            at[(axis + 2) % 3] = b * (whole[(axis + 2) % 3] - thick) * 0.5;
            add_box(&mut mesh, Vec3::from_array(at), Quat::NONE, Vec3::from_array(bar), false, paint);
        }
    }
    mesh
}

fn block_number(place: [i32; 3]) -> u64 {
    place.into_iter().fold(0, |sum, part| sum << 21 | u64::from(part as u32 & 0x1F_FFFF))
}
