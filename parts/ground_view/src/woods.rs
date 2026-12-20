//! What grows on the ground: trees and stones as copies of a few models, and blades of grass around the eye.

use crate::{MatterLook, looks::ImportLook};
use das_ground::{Exposed, FORMS, Fallen, Field, Fit, Grown, Located, Recipe, Shell, Stroke3, TILE};
use das_math::{DVec3, Quat, Random, Vec3, acos, cos, mixed};
use das_plants::{Blades, Kind, LEVELS, Plant, Shape, Size};
use das_render::{Copied, Copies, CopyKind, MeshId, Pack, Packed, RoughPart, Scene};
use std::{collections::BTreeMap, sync::Arc};

/// Nobody sees single trees further away than this many metres.
const FURTHEST: f32 = 950.0;
/// Where grass is fine, where it is coarse, and where it has sunk into the ground, in metres from the eye.
const FINE_GRASS: f32 = 15.0;
const GRASS: f32 = 70.0;
/// How many squares of grass may be looked at for the first time in one picture.
const MEETS: usize = 8;

/// A square of the land with everything of one class that stands on it.
struct Square {
    middle: DVec3,
    /// The middle of what stands there, and how far that goes.
    heart: DVec3,
    reach: f32,
    /// What grew there before anybody changed anything, for each growth of the class. It takes long to work out, and
    /// what people did only takes some of it away.
    grown: Vec<Vec<Grown>>,
    /// `None` until it was worked out.
    list: Option<Arc<Vec<Copied>>>,
    mark: u64,
    /// How many imported kinds there were when it was worked out.
    imported: usize,
    used: u32,
    /// Another thread is looking for what grows there.
    ordered: Option<MeshId>,
}

/// Growths of about the same size, which are seen equally far.
struct Class {
    /// The growths in it.
    which: Vec<usize>,
    /// Two to this power tiles of cells are the side of a square.
    level: u32,
    until: f32,
    /// [`FORMS`] for each growth, and then the same again for imported models.
    kinds: Arc<Vec<CopyKind>>,
    /// How an imported model is laid down, for each of its kinds that has arrived.
    fits: Vec<Option<Laid>>,
    squares: BTreeMap<(u8, i32, i32), Square>,
    around: Nearby,
}

/// The squares around an eye. They are only looked for again once it has moved a little.
#[derive(Default)]
struct Nearby {
    /// Where the eye was, and how far it could see.
    from: Option<(DVec3, f32)>,
    /// Each square, and about how far away it is.
    found: Vec<((u8, i32, i32), f32)>,
}

impl Nearby {
    /// Metres that an eye may move, and what may change in how far it sees over the ground, in radians.
    const STAYS: (f64, f32) = (5.0, 0.002);

    fn look(&mut self, field: &Field, from: &From, level: u32, until: f32) {
        let (moves, turns) = Self::STAYS;
        let same = |(eye, horizon): (DVec3, f32)| {
            eye.distance(from.eye) < moves && (horizon - from.horizon).abs() < turns
        };
        #[cfg(not(fault = "woods_stay_behind"))]
        let fresh = self.from.is_some_and(same);
        #[cfg(fault = "woods_stay_behind")]
        let fresh = self.from.is_some() || self.from.is_some_and(same);
        if fresh {
            return;
        }
        self.from = Some((from.eye, from.horizon));
        self.found.clear();
        near(field, from.eye, from.horizon + turns, level, until + moves as f32, |key, far| {
            self.found.push((key, far));
        });
    }
}

/// How an imported model is laid down.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Laid {
    fit: Fit,
    color: Vec3,
}

/// A square of grass, fine or coarse.
#[derive(Default)]
struct Meadow {
    middle: DVec3,
    reach: f32,
    mesh: Option<MeshId>,
    ordered: Option<MeshId>,
    mark: u64,
    wanted: u64,
    used: u32,
}

/// Finer ones have a lower level.
type MeadowKey = (u32, u8, i32, i32);

/// What a mesh was ordered for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum For {
    /// The mesh of a plant, which stays for as long as the land.
    Plant,
    Meadow(MeadowKey),
    /// What grows on a square of one class.
    Grown(usize, (u8, i32, i32)),
}

pub(crate) struct Woods {
    classes: Vec<Class>,
    /// Meshes of plants that nobody ordered yet.
    to_order: Vec<(MeshId, Vec<u8>)>,
    meshes: Vec<MeshId>,
    meadows: BTreeMap<MeadowKey, Meadow>,
    version: u32,
    imports: BTreeMap<u16, ImportLook>,
    /// How much of them had arrived.
    arrived: usize,
}

/// Where the eye is, and what it can see.
pub(crate) struct From<'a> {
    pub shell: &'a Arc<Shell>,
    pub looks: &'a [MatterLook],
    pub eye: DVec3,
    /// From the axes of the land to those of the eye's place.
    pub turn: Quat,
    pub horizon: f32,
    pub picture: u32,
    /// The same for everything of one land.
    pub id: u64,
    pub detail: f32,
}

/// Squares of a land that are near a point, found from large to small.
fn near(
    field: &Field,
    eye: DVec3,
    horizon: f32,
    level: u32,
    until: f32,
    mut visit: impl FnMut((u8, i32, i32), f32),
) {
    let grid = field.grid;
    let level = level.min(grid.levels);
    // The ground there may be as high as the eye, but no higher or lower than it gets anywhere. With all of its heights at
    // once, everything around would count as near where there are mountains.
    let eye_high = if grid.radius > 0.0 { eye.length() - grid.radius } else { eye.y };
    let height = eye_high.clamp(f64::from(field.low), f64::from(field.high));
    let mut stack: Vec<(u32, u8, i32, i32)> =
        (0..grid.faces()).map(|face| (grid.levels, face, 0, 0)).collect();
    while let Some((here, face, x, y)) = stack.pop() {
        let side = f64::from(TILE << here);
        let part = |at: i32| (f64::from(at) + 0.5) * side;
        let middle = grid.point(Located { face, x: part(x), y: part(y), height });
        // Half of a diagonal, with room for the corners of a ball where cells are larger.
        let flat = (side * grid.cell) as f32 * 0.95;
        let far = (middle.distance(eye) as f32 - flat).max(0.0);
        if far > until {
            continue;
        }
        if horizon < 4.0 {
            let around = middle.direction_or(DVec3::Y).dot(eye.direction_or(DVec3::Y)) as f32;
            let limit = horizon + (flat / grid.radius as f32).min(3.0);
            if limit < std::f32::consts::PI && around < cos(limit) {
                continue;
            }
        }
        if here == level {
            visit((face, x, y), far);
        } else {
            stack.extend(
                [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| (here - 1, face, x * 2 + i, y * 2 + j)),
            );
        }
    }
}

/// The level whose squares are about so many metres wide.
fn level_for(field: &Field, wide: f64) -> u32 {
    let mut level = 0;
    while f64::from(TILE << (level + 1)) * field.grid.cell <= wide * 1.42 && level < field.grid.levels {
        level += 1;
    }
    level
}

impl Woods {
    /// `number` gives out numbers for new meshes.
    pub fn new(
        field: &Field,
        plants: &BTreeMap<u16, Plant>,
        imports: BTreeMap<u16, ImportLook>,
        mut number: impl FnMut() -> MeshId,
    ) -> Self {
        let mut woods = Self {
            classes: Vec::new(),
            to_order: Vec::new(),
            meshes: Vec::new(),
            meadows: BTreeMap::new(),
            version: 0,
            imports,
            arrived: 0,
        };
        let growths = &field.recipe().growths;
        for large in [true, false] {
            let mut class = Class {
                which: Vec::new(),
                level: level_for(field, if large { 64.0 } else { 32.0 }),
                until: 0.0,
                kinds: Arc::default(),
                fits: Vec::new(),
                squares: BTreeMap::new(),
                around: Nearby::default(),
            };
            let mut kinds = Vec::new();
            for (which, growth) in growths.iter().enumerate() {
                let tall = growth.tall.max(growth.trunk);
                let plant = plants.get(&growth.number);
                if (tall > 2.5) != large || (plant.is_none() && !woods.imports.contains_key(&growth.number)) {
                    continue;
                }
                let ends = Plant::distances(tall);
                class.which.push(which);
                class.until = class.until.max((ends[3] * growth.largest).min(FURTHEST));
                let Some(plant) = plant else {
                    kinds.extend((0..FORMS).map(|_| CopyKind::default()));
                    continue;
                };
                let size = Size { tall: growth.tall, trunk: growth.trunk };
                for form in 0..FORMS {
                    let mut levels = Vec::new();
                    for level in 0..LEVELS {
                        let mesh = number();
                        woods.to_order.push((mesh, crate::bytes::plant_order(plant, size, form, level)));
                        woods.meshes.push(mesh);
                        levels.push((mesh, ends[usize::from(level)].min(FURTHEST)));
                    }
                    let reach = growth.tall * (1.0 + plant.crown) + growth.trunk;
                    let sways = if growth.trunk > growth.tall * 0.3 { 0.0 } else { 1.0 };
                    kinds.push(CopyKind {
                        levels,
                        reach,
                        casts: true,
                        sways,
                        rough: rough_plant(plant, size),
                    });
                }
            }
            class.fits = vec![None; kinds.len()];
            kinds.extend(class.fits.iter().map(|_| CopyKind::default()));
            class.kinds = Arc::new(kinds);
            if !class.which.is_empty() {
                woods.classes.push(class);
            }
        }
        // The rough shapes first, because a wood without fine leaves is better than none.
        woods.to_order.sort_by_key(|(_, order)| crate::bytes::plant_level(order));
        woods
    }

    /// Looks whether more of the imported models has arrived. What stood in for them goes once they are there.
    pub fn take_imports(&mut self, field: &Field, packs: &[Pack]) {
        let arrived = packs.iter().map(Pack::version).sum();
        if self.imports.is_empty() || std::mem::replace(&mut self.arrived, arrived) == arrived {
            return;
        }
        for class in &mut self.classes {
            let mut kinds = Vec::clone(&class.kinds);
            for (slot, which) in class.which.iter().enumerate() {
                let growth = &field.recipe().growths[*which];
                let Some(import) = self.imports.get(&growth.number) else { continue };
                for form in 0..FORMS as usize {
                    let name = &import.shapes[form % import.shapes.len()];
                    let found = packs.iter().find_map(|pack| pack.outline(name).zip(pack.kind(name)));
                    let Some((outline, kind)) = found else { continue };
                    let index = slot * FORMS as usize + form;
                    class.fits[index] =
                        Some(Laid { fit: Fit::new(growth, outline.low, outline.high), color: import.color });
                    kinds[class.fits.len() + index] = kind;
                }
            }
            class.kinds = Arc::new(kinds);
        }
    }

    /// Every mesh that it has or has ordered.
    pub fn all_meshes(self) -> impl Iterator<Item = MeshId> {
        self.meshes.into_iter().chain(self.meadows.into_values().filter_map(|meadow| meadow.mesh))
    }

    /// How much is still to be worked out before everything in view is there.
    pub fn show(
        &mut self,
        from: &From,
        scene: &mut Scene,
        mut room: usize,
        mut number: impl FnMut() -> MeshId,
        mut waits: impl FnMut(MeshId, For),
        ended: &mut Vec<MeshId>,
    ) -> usize {
        let field = from.shell.field().clone();
        let mut missing = self.to_order.len();
        while room > 0 && !self.to_order.is_empty() {
            let (mesh, order) = self.to_order.remove(0);
            waits(mesh, For::Plant);
            scene.orders.push((mesh, order));
            room -= 1;
        }
        let changed = self.version != from.shell.version();
        self.version = from.shell.version();
        for (index, class) in self.classes.iter_mut().enumerate() {
            // Grass needs room too, or it would wait until the last tree at the horizon is known.
            let own = room.div_ceil(2);
            let (waiting, taken) =
                class.show(from, &field, changed, index, own, scene, &mut number, &mut waits);
            missing += waiting;
            room -= taken;
        }
        missing + self.show_grass(from, &field, changed, scene, room, &mut number, &mut waits, ended)
    }

    #[allow(clippy::too_many_arguments, reason = "all of it belongs to the view that calls it")]
    fn show_grass(
        &mut self,
        from: &From,
        field: &Field,
        changed: bool,
        scene: &mut Scene,
        room: usize,
        number: &mut impl FnMut() -> MeshId,
        waits: &mut impl FnMut(MeshId, For),
        ended: &mut Vec<MeshId>,
    ) -> usize {
        if from.looks.iter().all(|look| look.blades.is_none()) || from.shell.above_first(from.eye) > GRASS {
            return 0;
        }
        scene.grass = GRASS;
        let level = level_for(field, 16.0).max(1);
        let mut wanted: Vec<(u32, f32, MeadowKey)> = Vec::new();
        let mut show: Vec<(MeadowKey, bool)> = Vec::new();
        let mut squares = Vec::new();
        near(field, from.eye, from.horizon, level, GRASS + 20.0, |key, _| squares.push(key));
        // Whoever has just arrived would meet all of it in one picture.
        let mut may_meet = MEETS;
        let mut later = 0;
        for (face, x, y) in squares {
            let key = (level, face, x, y);
            if !self.meadows.contains_key(&key) {
                if may_meet == 0 {
                    later += 1;
                    continue;
                }
                may_meet -= 1;
            }
            let far = self.meet(from, field, key, changed);
            if far > GRASS {
                continue;
            }
            let there = self.has(from, key, far, &mut wanted);
            if far < FINE_GRASS * from.detail {
                let parts =
                    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| (level - 1, face, x * 2 + i, y * 2 + j));
                let mut all = true;
                let new = parts.iter().filter(|part| !self.meadows.contains_key(*part)).count();
                if new > may_meet {
                    later += 1;
                    if there {
                        show.push((key, false));
                    }
                    continue;
                }
                may_meet -= new;
                for part in parts {
                    let far = self.meet(from, field, part, changed);
                    all &= self.has(from, part, far, &mut wanted);
                }
                if all {
                    show.extend(parts.map(|part| (part, true)));
                    continue;
                }
            }
            if there {
                show.push((key, false));
            }
        }
        for (key, fine) in show {
            let Some(meadow) = self.meadows.get(&key) else { continue };
            let Some(mesh) = meadow.mesh else { continue };
            let kind = CopyKind {
                levels: vec![(mesh, 1e6)],
                reach: meadow.reach,
                sways: 1.0,
                ..CopyKind::default()
            };
            let place = (u64::from(key.2 as u32) << 32) | u64::from(key.3 as u32);
            scene.copies.push(Copies {
                id: mixed(
                    from.id,
                    mixed(place, u64::from(key.0) << 8 | u64::from(key.1) | u64::from(fine) << 16),
                ),
                at: from.turn.turn((meadow.middle - from.eye).narrow()),
                turn: from.turn,
                reach: 0.0,
                kinds: Arc::new(vec![kind]),
                list: Arc::new(vec![Copied::new(0, Vec3::ZERO, Quat::NONE, 1.0, Vec3::new(1.0, 1.0, 1.0))]),
            });
        }
        wanted.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let missing = wanted.len() + later;
        for (_, _, key) in wanted.into_iter().take(room) {
            let Some(meadow) = self.meadows.get_mut(&key) else { continue };
            let mesh = number();
            let reach = f64::from(meadow.reach) + 1.0;
            let reach = DVec3::new(reach, reach, reach);
            let order = GrassOrder {
                recipe: Recipe { growths: Vec::new(), ..field.recipe().clone() },
                blades: from.looks.iter().map(|look| look.blades).collect(),
                level: key.0 as u8,
                face: key.1,
                at: [key.2, key.3],
                fine: key.0 < level,
                middle: meadow.middle,
                strokes: from.shell.strokes(meadow.middle - reach, meadow.middle + reach, 0.0),
                solid: solid_near(from.shell, key, meadow.middle),
            };
            (meadow.ordered, meadow.mark) = (Some(mesh), meadow.wanted);
            waits(mesh, For::Meadow(key));
            scene.orders.push((mesh, crate::bytes::grass_order(&order)));
        }
        if from.picture.is_multiple_of(32) {
            let old = |meadow: &Meadow| from.picture.wrapping_sub(meadow.used) > crate::PATIENCE;
            let gone: Vec<MeadowKey> = self
                .meadows
                .iter()
                .filter(|(_, meadow)| old(meadow) && meadow.ordered.is_none())
                .map(|(key, _)| *key)
                .collect();
            for key in gone {
                ended.extend(self.meadows.remove(&key).and_then(|meadow| meadow.mesh));
            }
        }
        missing
    }

    /// Makes sure that a square of grass is known, and says how far away it is.
    fn meet(&mut self, from: &From, field: &Field, key: MeadowKey, changed: bool) -> f32 {
        let (level, face, x, y) = key;
        let meadow = self.meadows.entry(key).or_insert_with(|| {
            let side = TILE << level;
            let part = |at: i32| f64::from(at * side + side / 2);
            let there = field.grid.point(Located { face, x: part(x), y: part(y), height: 0.0 });
            let middle = from.shell.first_surface(there);
            let reach = (f64::from(side) * field.grid.cell) as f32 * 1.3;
            let wanted = from.shell.changes_near(middle, f64::from(reach));
            Meadow { middle, reach, wanted, used: from.picture, ..Meadow::default() }
        });
        if changed {
            meadow.wanted = from.shell.changes_near(meadow.middle, f64::from(meadow.reach));
        }
        (meadow.middle.distance(from.eye) as f32 - meadow.reach * 0.6).max(0.0)
    }

    fn has(
        &mut self,
        from: &From,
        key: MeadowKey,
        far: f32,
        wanted: &mut Vec<(u32, f32, MeadowKey)>,
    ) -> bool {
        let Some(meadow) = self.meadows.get_mut(&key) else { return false };
        meadow.used = from.picture;
        if meadow.ordered.is_none() && (meadow.mesh.is_none() || meadow.mark != meadow.wanted) {
            wanted.push((u32::from(meadow.mesh.is_none()), far, key));
        }
        meadow.mesh.is_some()
    }

    /// A tree that fell, with its middle and its turn from the eye.
    pub fn show_fallen(&self, fallen: &Fallen, at: Vec3, turn: Quat, id: u64, scene: &mut Scene) {
        let Fallen { which, form, size, .. } = *fallen;
        for class in &self.classes {
            let Some(slot) = class.which.iter().position(|own| *own == usize::from(which)) else { continue };
            let Some(kind) = class.kinds.get(slot * FORMS as usize + (form % FORMS) as usize) else {
                continue;
            };
            // The model grows from its foot.
            let list = vec![Copied::new(0, Vec3::ZERO, Quat::NONE, size, tint_of(form))];
            let kinds = Arc::new(vec![CopyKind { sways: 0.0, ..kind.clone() }]);
            scene.copies.push(Copies { id, at, turn, reach: 0.0, kinds, list: Arc::new(list) });
        }
    }

    /// A mesh is there. Gives back one that nobody needs any more.
    pub fn made(&mut self, mesh: MeshId, what: For, made: &Packed, shell: &Shell) -> Option<MeshId> {
        let key = match what {
            For::Plant => return (!self.meshes.contains(&mesh)).then_some(mesh),
            For::Grown(class, key) => {
                if let Some(class) = self.classes.get_mut(class) {
                    class.found(mesh, key, &made.facts, shell);
                }
                return Some(mesh);
            }
            For::Meadow(key) => key,
        };
        match self.meadows.get_mut(&key).filter(|meadow| meadow.ordered == Some(mesh)) {
            Some(meadow) => {
                meadow.ordered = None;
                meadow.mesh.replace(mesh)
            }
            None => Some(mesh),
        }
    }

    /// How many trees, stones and bushes are known.
    pub fn count(&self) -> usize {
        let of = |class: &Class| -> usize {
            class.squares.values().filter_map(|square| square.list.as_ref()).map(|list| list.len()).sum()
        };
        self.classes.iter().map(of).sum()
    }
}

/// No two trees have quite the same colour.
fn tint_of(form: u32) -> Vec3 {
    let light = 0.80 + 0.20 * ((form >> 4) % 64) as f32 / 63.0;
    let warm = 0.88 + 0.12 * ((form >> 10) % 64) as f32 / 63.0;
    Vec3::new(light, light, light * warm)
}

impl Class {
    /// Returns how many squares are still to be worked out, and how many it has just ordered.
    #[allow(clippy::too_many_arguments, reason = "all of it belongs to the view that calls it")]
    fn show(
        &mut self,
        from: &From,
        field: &Field,
        changed: bool,
        index: usize,
        room: usize,
        scene: &mut Scene,
        number: &mut impl FnMut() -> MeshId,
        waits: &mut impl FnMut(MeshId, For),
    ) -> (usize, usize) {
        self.around.look(field, from, self.level, self.until);
        let side = TILE << self.level;
        let mut wanted: Vec<(u32, f32, (u8, i32, i32))> = Vec::new();
        let mut hurry = Vec::new();
        let imported = self.fits.iter().flatten().count();
        for (key, far) in self.around.found.iter().copied() {
            let square = self.squares.entry(key).or_insert_with(|| {
                let part = |at: i32| f64::from(at * side + side / 2);
                let middle =
                    field.grid.point(Located { face: key.0, x: part(key.1), y: part(key.2), height: 0.0 });
                Square {
                    middle,
                    heart: middle,
                    reach: 0.0,
                    grown: Vec::new(),
                    list: None,
                    mark: 0,
                    imported: 0,
                    used: 0,
                    ordered: None,
                }
            });
            square.used = from.picture;
            if changed
                && square.list.is_some()
                && square.mark
                    != from.shell.changes_near(square.middle, Self::sees_changes(field, self.level))
            {
                // What somebody just changed cannot wait for another thread.
                hurry.push(key);
            }
            if square.ordered.is_none()
                && square.list.is_some()
                && square.imported != imported
                && !cfg!(fault = "stand_ins_stay")
            {
                wanted.push((1, far, key));
            }
            match &square.list {
                None => wanted.push((0, far, key)),
                Some(list) if list.is_empty() => {}
                Some(list) => {
                    let place = (u64::from(key.1 as u32) << 32) | u64::from(key.2 as u32);
                    scene.copies.push(Copies {
                        id: mixed(from.id, mixed(place, u64::from(key.0) << 4 | index as u64 | 0xAB00)),
                        at: from.turn.turn((square.heart - from.eye).narrow()),
                        turn: from.turn,
                        reach: square.reach,
                        kinds: self.kinds.clone(),
                        list: list.clone(),
                    });
                }
            }
        }
        for key in hurry {
            self.settle(key, from.shell);
        }
        let missing = wanted.len();
        // Those that somebody works on already are still missing, but not wanted.
        wanted.retain(|(.., key)| self.squares.get(key).is_some_and(|square| square.ordered.is_none()));
        let sooner = |a: &(u32, f32, (u8, i32, i32)), b: &(u32, f32, (u8, i32, i32))| {
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2))
        };
        // There can be thousands of them, and only a few are ordered now.
        if room > 0 && wanted.len() > room {
            wanted.select_nth_unstable_by(room - 1, sooner);
        }
        wanted.truncate(room);
        wanted.sort_by(sooner);
        let taken = wanted.len();
        for (.., key) in wanted {
            let Some(square) = self.squares.get_mut(&key) else { continue };
            let order = GrownOrder {
                recipe: field.recipe().clone(),
                which: self.which.iter().map(|which| *which as u8).collect(),
                level: self.level as u8,
                face: key.0,
                at: [key.1, key.2],
            };
            let mesh = number();
            square.ordered = Some(mesh);
            waits(mesh, For::Grown(index, key));
            scene.orders.push((mesh, crate::bytes::grown_order(&order)));
        }
        if from.picture.is_multiple_of(64) {
            self.squares.retain(|_, square| from.picture.wrapping_sub(square.used) <= crate::PATIENCE * 4);
        }
        (missing, taken)
    }

    /// Another thread knows what grows on a square. It knows nothing of what people did there.
    fn found(&mut self, mesh: MeshId, key: (u8, i32, i32), facts: &[u8], shell: &Shell) {
        let Some(square) = self.squares.get_mut(&key).filter(|square| square.ordered == Some(mesh)) else {
            return;
        };
        square.ordered = None;
        let Ok(grown) = crate::bytes::read_facts(facts) else { return };
        square.grown = grown;
        self.settle(key, shell);
    }

    /// Makes copies of what still stands on a square, one list for each growth of the class.
    fn settle(&mut self, key: (u8, i32, i32), shell: &Shell) {
        let Some(square) = self.squares.get_mut(&key) else { return };
        let stands = |grown: &&Grown| shell.stands(grown) || cfg!(fault = "helpers_bring_felled_trees_back");
        let grown: Vec<Vec<&Grown>> =
            square.grown.iter().map(|all| all.iter().filter(stands).collect()).collect();
        let mut list = Vec::new();
        let feet = || grown.iter().flatten().map(|grown| grown.foot);
        let count = feet().count().max(1);
        square.heart = feet().fold(DVec3::ZERO, |sum, foot| sum + foot) * (1.0 / count as f64);
        square.reach = feet().fold(0.0, |far, foot| foot.distance(square.heart).max(far)) as f32;
        for (slot, all) in grown.iter().enumerate().take(self.which.len()) {
            for grown in all {
                let kind = slot * FORMS as usize + (grown.form % FORMS) as usize;
                let at = (grown.foot - square.heart).narrow();
                let (turn, tint) = (grown.stands(), tint_of(grown.form));
                list.push(match self.fits[kind] {
                    None => Copied::new(kind as u8, at, turn, grown.size, tint),
                    Some(Laid { fit, color }) => {
                        let (kind, turn) = (self.fits.len() + kind, turn * fit.turn);
                        let size = grown.size * fit.size;
                        #[cfg(not(fault = "scans_hang_in_the_air"))]
                        let at = at - turn.turn(fit.foot) * size;
                        Copied::new(kind as u8, at, turn, size, tint * color)
                    }
                });
            }
        }
        square.mark = shell.changes_near(square.middle, Self::sees_changes(shell.field(), self.level));
        square.list = Some(Arc::new(list));
        square.imported = self.fits.iter().flatten().count();
    }

    /// How far from the middle of a square somebody may dig and it matters.
    fn sees_changes(field: &Field, level: u32) -> f64 {
        let wide = (f64::from(TILE << level) * field.grid.cell) as f32;
        f64::from(wide * 0.95 + field.high.abs().max(field.low.abs()))
    }
}

/// What light bounces off in a plant: its trunk, and its crown with gaps for light from above.
fn rough_plant(plant: &Plant, size: Size) -> Vec<RoughPart> {
    let part = |from: f32, to: f32, wide: f32, color: Vec3, stops: f32| RoughPart {
        middle: Vec3::Y * ((from + to) * 0.5),
        size: Vec3::new(wide, to - from, wide),
        color,
        stops,
        leaves: stops < 1.0,
    };
    let (tall, start, wide) = (size.tall, size.tall * plant.start, size.tall * plant.crown * 2.0);
    let leaves = (plant.full * 0.45).min(0.8);
    match plant.kind {
        // A box around a cone would be much too large at the top.
        Kind::Pine => vec![
            part(0.0, tall * 0.8, size.trunk * 2.0, plant.bark, 1.0),
            part(start, start + (tall - start) * 0.4, wide * 0.7, plant.leaves, leaves),
            part(start + (tall - start) * 0.4, tall * 0.9, wide * 0.4, plant.leaves, leaves),
        ],
        Kind::Tree => vec![
            part(0.0, start + (tall - start) * 0.5, size.trunk * 2.0, plant.bark, 1.0),
            part(start, tall, wide * 0.8, plant.leaves, leaves),
        ],
        Kind::Bush => vec![part(0.0, tall, wide * 0.8, plant.leaves, leaves)],
        Kind::Fern => Vec::new(),
        Kind::Stone => vec![part(-size.trunk * 0.5, tall * 0.85, size.trunk * 1.6, plant.bark, 1.0)],
    }
}

/// What is solid on a square of grass and right beside it.
fn solid_near(shell: &Shell, key: MeadowKey, middle: DVec3) -> Vec<Solid> {
    let grid = shell.field().grid;
    let side = TILE << key.0;
    let mut found = Vec::new();
    for (which, growth) in shell.field().recipe().growths.iter().enumerate() {
        if growth.trunk <= 0.0 {
            continue;
        }
        let wide = growth.trunk.max(growth.long * 0.5) * growth.largest + SHORT;
        let more = (f64::from(wide) / grid.cell).ceil() as i32;
        let first = [key.2, key.3].map(|at| (at * side - more).max(0));
        let end = [key.2, key.3].map(|at| ((at + 1) * side + more).min(grid.cells));
        for grown in shell.grown(which, key.1, first, end) {
            let (foot, radius) = ((grown.foot - middle).narrow(), growth.trunk * grown.size);
            let (from, to) = if growth.long > 0.0 {
                let half = (growth.long * 0.5 * grown.size - radius).max(0.0);
                let along = grown.stands().turn(Vec3::X) * half;
                (foot - along, foot + along)
            } else {
                (foot, foot + grown.up * (growth.tall * grown.size - radius).max(0.0))
            };
            found.push(Solid { from, to, radius });
        }
    }
    found
}

/// Everything another thread needs to know to make a square of grass.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GrownOrder {
    pub recipe: Recipe,
    /// Which growths to look for.
    pub which: Vec<u8>,
    pub level: u8,
    pub face: u8,
    pub at: [i32; 2],
}

impl GrownOrder {
    pub fn make(&self) -> Result<Packed, String> {
        self.recipe.check()?;
        let field = Field::new(self.recipe.clone());
        let grid = field.grid;
        let across = 1_i32 << grid.levels.saturating_sub(u32::from(self.level)).min(30);
        let inside = self.at.iter().all(|at| (0..across).contains(at));
        // Nobody asks for more than a few hundred metres at once.
        let small = u32::from(self.level) <= grid.levels
            && f64::from(TILE) * grid.cell * f64::from(1_u32 << self.level.min(31)) < 500.0;
        if !small || self.face >= grid.faces() || !inside {
            return Err(format!("square {:?} of level {} is no piece of this land", self.at, self.level));
        }
        let side = TILE << self.level;
        let first = self.at.map(|at| at * side);
        let end = first.map(|first| first + side);
        let all: Vec<_> =
            self.which.iter().map(|which| field.grown(usize::from(*which), self.face, first, end)).collect();
        Ok(Packed { facts: crate::bytes::grown_facts(&all), ..Packed::default() })
    }
}

pub(crate) struct GrassOrder {
    /// Without what grows.
    pub recipe: Recipe,
    /// For each matter of the recipe.
    pub blades: Vec<Option<Blades>>,
    pub level: u8,
    pub face: u8,
    pub at: [i32; 2],
    pub fine: bool,
    pub middle: DVec3,
    pub strokes: Vec<Stroke3>,
    /// The solid parts of what grows there. Grass stays short beside them, so that a log is not drowned in it.
    pub solid: Vec<Solid>,
}

/// A trunk or a log: everything within `radius` metres of a line, from the middle of the square.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Solid {
    pub from: Vec3,
    pub to: Vec3,
    pub radius: f32,
}

/// Grass has its full height so many metres away from anything solid.
const SHORT: f32 = 0.7;

impl Solid {
    /// How high grass gets at a point, as a part of its full height. 0 inside.
    fn leaves(&self, at: Vec3) -> f32 {
        #[cfg(fault = "grass_hides_logs")]
        return 1.0;
        #[cfg(not(fault = "grass_hides_logs"))]
        self.room(at)
    }

    #[cfg(not(fault = "grass_hides_logs"))]
    fn room(&self, at: Vec3) -> f32 {
        let line = self.to - self.from;
        let along = ((at - self.from).dot(line) / line.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let off = at.distance(self.from + line * along) - self.radius;
        if off <= 0.0 { 0.0 } else { 0.22 + 0.78 * (off / SHORT).min(1.0) }
    }
}

impl GrassOrder {
    pub fn make(&self) -> Result<Packed, String> {
        self.recipe.check()?;
        let field = Field::new(self.recipe.clone());
        let grid = field.grid;
        let across = 1_i32 << grid.levels.saturating_sub(u32::from(self.level)).min(30);
        let inside = self.at.iter().all(|at| (0..across).contains(at));
        if u32::from(self.level) > grid.levels.min(3) || self.face >= grid.faces() || !inside {
            return Err(format!("square {:?} of level {} is no piece of this land", self.at, self.level));
        }
        let side = TILE << self.level;
        let wide = side as usize + 1;
        let first = self.at.map(|at| at * side);
        let columns = field.columns(self.face, first, 1, wide, wide);
        let shift = (columns.origin - self.middle).narrow();
        let exposed: Vec<Exposed> = (0..wide * wide)
            .map(|i| {
                let on = columns.foot[i] + columns.up[i] * columns.rise[i];
                Exposed {
                    at: columns.origin + on.wide(),
                    level: columns.normal[i].dot(columns.up[i]),
                    height: (columns.base + f64::from(columns.rise[i])) as f32,
                    depth: 0.0,
                }
            })
            .collect();
        let shares = field.shares(&exposed, &self.strokes);
        let hollow = field.hollow_below(&exposed);
        let mut shape = Shape::default();
        let place = u64::from(self.at[0] as u32) << 32 | u64::from(self.at[1] as u32);
        let mut random = Random::for_each_of(u64::from(self.recipe.land.seed), place, u64::from(self.face));
        let cell_area = grid.cell * grid.cell;
        let blend = |of: &dyn Fn(usize) -> f32, i: usize, x: f32, y: f32| {
            let low = of(i) + (of(i + 1) - of(i)) * x;
            let high = of(i + wide) + (of(i + wide + 1) - of(i + wide)) * x;
            low + (high - low) * y
        };
        for (index, blades) in self.blades.iter().enumerate() {
            let Some(blades) = blades else { continue };
            // Coarse blades are three times as wide.
            let thick = f64::from(blades.thick.clamp(0.0, 400.0)) / if self.fine { 1.0 } else { 3.4 };
            for y in 0..side as usize {
                for x in 0..side as usize {
                    let i = y * wide + x;
                    let there = |i: usize| shares[i][index];
                    if [i, i + 1, i + wide, i + wide + 1].iter().any(|i| hollow[*i]) {
                        continue;
                    }
                    let most = there(i).max(there(i + 1)).max(there(i + wide)).max(there(i + wide + 1));
                    if most < 0.05 {
                        continue;
                    }
                    let count = thick * cell_area + f64::from(random.unit());
                    for _ in 0..count as u32 {
                        let (u, v, chance) = (random.unit(), random.unit(), random.unit());
                        let share = blend(&there, i, u, v);
                        if share < 0.25 + 0.65 * chance {
                            continue;
                        }
                        let part = |axis: fn(Vec3) -> f32| {
                            blend(&|i| axis(columns.foot[i] + columns.up[i] * columns.rise[i]), i, u, v)
                        };
                        let foot = Vec3::new(part(|v| v.x), part(|v| v.y), part(|v| v.z));
                        let at = columns.origin + foot.wide();
                        let dug = |stroke: &Stroke3| (stroke.at.distance(at) as f32) < stroke.radius + 0.12;
                        if self.strokes.iter().any(dug) {
                            continue;
                        }
                        let near = self.solid.iter().map(|solid| solid.leaves(foot + shift));
                        let room = near.fold(1.0, f32::min);
                        if room <= 0.0 {
                            continue;
                        }
                        // Shorter where there is less of it.
                        let up = columns.up[i].blend(columns.normal[i], 0.35).direction_or(columns.up[i]);
                        let grass = Blades { tall: blades.tall * (0.5 + 0.5 * share) * room, ..*blades };
                        let ends = if self.fine { 0.0 } else { GRASS };
                        grass.add(&mut shape, foot + shift, up, u8::from(!self.fine), ends, &mut random);
                    }
                }
            }
        }
        Ok(shape.pack())
    }
}

/// The furthest angle from the eye's own up that anything on a ball can be seen at. More than half a turn for flat land.
pub(crate) fn horizon(field: &Field, eye: DVec3) -> f32 {
    let grid = field.grid;
    if grid.radius <= 0.0 {
        return f32::MAX;
    }
    // How far around the ball one can see from this height, and how far its highest mountains reach over that.
    let low = (grid.radius + f64::from(field.low)).max(1.0);
    let part = |far: f64| acos(((low / far.max(low)) as f32).clamp(-1.0, 1.0));
    part(eye.length()) + part(grid.radius + f64::from(field.high + field.tallest)) + 0.02
}
