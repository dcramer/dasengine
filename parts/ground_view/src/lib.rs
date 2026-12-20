//! What ground from das_ground looks like, from a pebble to a whole planet.
//!
//! Ground is drawn in square pieces. Close to the eye they are small and fine, and far away they are large and coarse,
//! so that a piece always looks about the same size. They are made on other threads: put [`help`] into `View::help`,
//! and hand every mesh from `View::made` to [`GroundView::made`].

mod around;
mod bytes;
mod eye;
mod looks;
mod mesh;
mod pools;
mod spray;
mod woods;

pub use around::{Nature, Side, Surroundings};
pub use eye::keep_clear;
pub use mesh::Order;
pub use spray::{Roar, spray};

use das_entity::Entity;
use das_ground::{Exposed, Fallen, Field, Lands, Located, Shell, TILE};
use das_math::{DVec3, Quat, Vec3, cos, mixed};
use das_physics::Ground;
use das_plants::Blades;
use das_render::{Body, MeshId, Pack, Packed, Rain, Rough, Scene, Sea, Stream};
use das_weather::{Glide, Weather};
pub use looks::{AirLook, CloudLook, Looks, WaterLook};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use woods::{For, From, Woods};

/// A piece is split once it is closer than this many of its own cells.
const FINE: f32 = 88.0;
/// And its parts are given up again when it is this much further away.
const SLACK: f32 = 1.15;
/// Pieces that are being made at the same time. Later ones may matter more, so nobody orders far ahead.
const ORDERS: usize = 12;
/// How many of those are for the ground itself. What grows close by should not wait for hills at the horizon.
const GROUND_ORDERS: usize = 8;
/// Pictures until a piece that nobody looks at is forgotten.
const PATIENCE: u32 = 240;

/// Surfaces that ground can have. They repeat, and the colour of the matter tints them.
pub mod surface {
    pub const ROCK: u8 = 6;
    pub const SOIL: u8 = 13;
    pub const SAND: u8 = 14;
    pub const SNOW: u8 = 15;
    pub const GRASS: u8 = 16;

    /// As recipes write them.
    pub const NAMES: [(&str, u8); 5] =
        [("rock", ROCK), ("soil", SOIL), ("sand", SAND), ("snow", SNOW), ("grass", GRASS)];
}

/// What one matter of a recipe looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatterLook {
    /// As the eye sees it, from 0 to 1.
    pub color: Vec3,
    /// 0 is a mirror, 1 is chalk.
    pub roughness: f32,
    /// Light of its own, compared with white paper in daylight.
    pub glow: f32,
    /// One of [`surface`]. A land can use four of them.
    pub surface: u8,
    /// Grass on it.
    pub blades: Option<Blades>,
}

/// Grass whose look says nothing else.
const MEADOW: Blades = Blades { color: Vec3::new(0.3, 0.4, 0.15), tall: 0.3, thick: 50.0 };

impl MatterLook {
    /// Reads the lines of a recipe that start with `look`, such as
    /// `look 2 color 0.36 0.29 0.2 rough 0.95 surface soil`.
    pub fn read(text: &str) -> Result<BTreeMap<u16, Self>, String> {
        let mut looks = BTreeMap::new();
        for (line, words) in text.lines().map(|line| line.split_whitespace().collect::<Vec<_>>()).enumerate()
        {
            if words.first() == Some(&"look") {
                let read =
                    Self::read_line(&words[1..]).map_err(|what| format!("line {}: {what}", line + 1))?;
                looks.insert(read.0, read.1);
            }
        }
        Ok(looks)
    }

    fn read_line(words: &[&str]) -> Result<(u16, Self), String> {
        let mut words = words.iter().take_while(|word| !word.starts_with("//"));
        let matter = words.next().and_then(|word| word.parse().ok());
        let matter = matter.ok_or("look needs the number of a matter, such as look 2 surface soil")?;
        let mut look = Self::default();
        while let Some(word) = words.next() {
            if *word == "surface" {
                let name = words.next().copied().unwrap_or("nothing");
                let known = surface::NAMES.iter().find(|(known, _)| *known == name);
                let names = || surface::NAMES.map(|(name, _)| name).join(", ");
                look.surface =
                    known.ok_or_else(|| format!("{name} is not a surface. There is {}", names()))?.1;
                continue;
            }
            let mut number = || {
                let next = words.next().and_then(|word| word.parse::<f32>().ok()).filter(|x| x.is_finite());
                next.ok_or_else(|| format!("{word} needs a number"))
            };
            match *word {
                "color" => look.color = Vec3::new(number()?, number()?, number()?),
                "rough" => look.roughness = number()?,
                "glow" => look.glow = number()?,
                "blades" => {
                    let color = Vec3::new(number()?, number()?, number()?);
                    look.blades = Some(Blades { color, ..look.blades.unwrap_or(MEADOW) });
                }
                "tall" => look.blades = Some(Blades { tall: number()?, ..look.blades.unwrap_or(MEADOW) }),
                "thick" => look.blades = Some(Blades { thick: number()?, ..look.blades.unwrap_or(MEADOW) }),
                _ => {
                    return Err(format!(
                        "{word} is not known here. Use color, rough, glow, surface, blades, tall or thick"
                    ));
                }
            }
        }
        Ok((matter, look))
    }
}

impl Default for MatterLook {
    fn default() -> Self {
        Self {
            color: Vec3::new(0.5, 0.47, 0.43),
            roughness: 0.9,
            glow: 0.0,
            surface: surface::ROCK,
            blades: None,
        }
    }
}

/// A piece of ground: a square on one face of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tile {
    /// Its cells are 2 to this power as large as the smallest ones.
    pub level: u8,
    pub face: u8,
    pub x: i32,
    pub y: i32,
}

impl Tile {
    fn parts(self) -> [Self; 4] {
        let part =
            |x, y| Self { level: self.level - 1, face: self.face, x: self.x * 2 + x, y: self.y * 2 + y };
        [part(0, 0), part(1, 0), part(0, 1), part(1, 1)]
    }

    fn id(self) -> u64 {
        // All of it fits: no side of a planet has this many of even the smallest.
        let part = |n: i32| u64::from(n as u32 & 0xFFF_FFFF);
        #[cfg(not(fault = "two_sides_of_a_planet_look_like_one"))]
        let face = u64::from(self.face);
        #[cfg(fault = "two_sides_of_a_planet_look_like_one")]
        let face = 0_u64;
        part(self.x) << 36 | part(self.y) << 8 | face << 5 | u64::from(self.level)
    }
}

/// One piece, whether its mesh is there yet or not.
struct Piece {
    middle: DVec3,
    /// The ground of it is certainly within this many metres of the middle.
    reach: f32,
    mesh: Option<MeshId>,
    ordered: Option<MeshId>,
    /// What was dug and filled there when it was ordered, and now.
    mark: u64,
    wanted: u64,
    used: u32,
}

/// The ground right around the eye as rough boxes, which is all that bounced light needs.
#[derive(Default)]
struct Around {
    at: DVec3,
    version: u32,
    boxes: Vec<(DVec3, Quat, Vec3)>,
}

struct LandView {
    around: Around,
    woods: Woods,
    shell: Arc<Shell>,
    version: u32,
    looks: Vec<MatterLook>,
    pieces: BTreeMap<Tile, Piece>,
}

/// Draws ground. Keep one for as long as the game runs.
pub struct GroundView {
    looks: BTreeMap<u16, Looks>,
    lands: BTreeMap<Entity, LandView>,
    pools: pools::Pools,
    weather: BTreeMap<Entity, (Glide, Weather)>,
    waiting: BTreeMap<MeshId, (Entity, Tile)>,
    /// The same for what grows.
    growing: BTreeMap<MeshId, (Entity, For)>,
    /// Meshes that are no longer needed.
    ended: Vec<MeshId>,
    free: Vec<MeshId>,
    next: u32,
    packs: Vec<Pack>,
    picture: u32,
    /// More than 1 shows finer ground further away.
    pub detail: f32,
    /// How many pieces the last picture had, and how many are still missing. For budgets and questions.
    pub drawn: usize,
    pub missing: usize,
}

/// Makes a mesh that was ordered. Put it into `View::help`.
pub fn help(order: &[u8]) -> Result<Packed, String> {
    bytes::make(order)
}

struct Search<'a> {
    field: &'a Field,
    pieces: &'a mut BTreeMap<Tile, Piece>,
    /// The eye, in the place of the land.
    eye: DVec3,
    fine: f32,
    picture: u32,
    /// Below this angle from the eye's own up, the land hides itself. More than half a turn for flat land.
    horizon: f32,
    show: Vec<Tile>,
    /// What to make next, the most urgent first: a rank, and how far away it is.
    wanted: Vec<(u32, f32, Tile)>,
}

impl GroundView {
    /// Meshes that it orders are numbered from `first` upwards. See `das_render::MeshId::made`.
    pub fn new(first: u32) -> Self {
        Self {
            looks: BTreeMap::new(),
            growing: BTreeMap::new(),
            lands: BTreeMap::new(),
            pools: pools::Pools::default(),
            weather: BTreeMap::new(),
            waiting: BTreeMap::new(),
            ended: Vec::new(),
            free: Vec::new(),
            next: first,
            packs: Vec::new(),
            picture: 0,
            detail: 1.0,
            drawn: 0,
            missing: 0,
        }
    }

    /// Takes all looks and plants from a recipe's text.
    pub fn read_looks(&mut self, text: &str) -> Result<(), String> {
        let (kind, looks) = Looks::read(text)?;
        self.looks.insert(kind, looks);
        Ok(())
    }

    /// Where the shapes come from that recipes name in lines with `import`.
    pub fn use_pack(&mut self, pack: Pack) {
        self.packs.push(pack);
    }

    /// The looks of all lands of one kind, for changing them. A matter without a look is grey rock, and a growth without
    /// one is not seen.
    pub fn looks(&mut self, kind: u16) -> &mut Looks {
        self.looks.entry(kind).or_default()
    }

    /// How many trees, stones and bushes are around.
    pub fn grown(&self) -> usize {
        self.lands.values().map(|view| view.woods.count()).sum()
    }

    /// What a matter looks like, for dust and shards of it.
    pub fn look_of(&self, land: Entity, matter: u16) -> MatterLook {
        let kind = self.lands.get(&land).map_or(0, |view| view.shell.field().recipe().land.kind);
        self.looks.get(&kind).and_then(|looks| looks.matters.get(&matter)).copied().unwrap_or_default()
    }

    /// What somebody at a point stands on, by the name of its [`surface`], for the sound of steps.
    pub fn underfoot(&self, land: Entity, shell: &Shell, at: DVec3) -> &'static str {
        let surface = self.look_of(land, shell.matter_at(at)).surface;
        surface::NAMES.iter().find(|(_, known)| *known == surface).map_or("rock", |(name, _)| name)
    }

    /// Whether all ground in view is there, as fine as it should be.
    pub fn is_complete(&self) -> bool {
        self.missing == 0 && self.drawn > 0
    }

    /// Says what the weather over a land is, for the next pictures. `now` is any clock in seconds that only goes forward.
    pub fn set_weather(&mut self, land: Entity, heard: &Weather, now: f64) {
        let (glide, shown) = self.weather.entry(land).or_default();
        *shown = glide.show(heard, now);
    }

    /// Adds all ground to a picture. `eye_in` says where the eye is in a place, and how that place is turned, as
    /// `Session::eye_in` does.
    pub fn show(&mut self, lands: &Lands, eye_in: impl Fn(Entity) -> (DVec3, Quat), scene: &mut Scene) {
        self.picture = self.picture.wrapping_add(1);
        (self.drawn, self.missing) = (0, 0);
        let gone: Vec<Entity> =
            self.lands.keys().filter(|land| lands.of(**land).is_none()).copied().collect();
        for land in gone {
            self.end_land(land);
        }
        self.weather.retain(|land, _| lands.of(*land).is_some());
        // The air that the eye is in, or else the closest.
        let mut nearest = f32::MAX;
        let mut nearest_sea = f32::MAX;
        let nothing = Looks::default();
        for (land, shell) in lands.all() {
            let field = shell.field().clone();
            let all_looks = self.looks.get(&field.recipe().land.kind).unwrap_or(&nothing);
            if let Some(air) = &all_looks.air {
                let (eye, turn) = eye_in(land);
                let mut air = air.around(&field, eye, turn);
                let weather = self.weather.get(&land).map(|(_, weather)| weather);
                air.clouds = all_looks.clouds.map(|clouds| clouds.around(&field, eye, turn, weather));
                if air.height / air.high < nearest {
                    nearest = air.height / air.high;
                    if let Some(weather) = weather {
                        // Rain hides what is far away. In steps, because the maps of the air are made again for each.
                        air.dust *= 1.0 + (weather.rain * 24.0).round() / 24.0 * 5.0;
                        // Above the clouds everything stays dry.
                        let below = air
                            .clouds
                            .map_or(1.0, |clouds| (clouds.high - air.height) / (clouds.high - clouds.low));
                        let hard = weather.rain * below.clamp(0.0, 1.0);
                        scene.rain = Rain { hard, wet: weather.wet };
                    }
                    scene.atmosphere = Some(air);
                }
            }
            if field.recipe().land.sea > -1e5 {
                let (eye, turn) = eye_in(land);
                if let Some(sea) =
                    all_looks.water.around(&field, eye, turn).filter(|sea| sea.height < nearest_sea)
                {
                    nearest_sea = sea.height;
                    scene.sea = Some(sea);
                    scene.streams = streams(shell, eye, turn);
                    self.pools.show(land, shell, (eye, turn), RIVERS, &mut scene.streams);
                    let over = shell.water_over(eye).unwrap_or(-1.0);
                    #[cfg(fault = "rivers_are_dry_inside")]
                    let over = over.min(-sea.height);
                    // Water in a hole below the level of the sea stands as high as it came.
                    let own = sea.height > 0.0 || (over + sea.height).abs() > 0.05;
                    if over <= 0.0 && sea.height < 0.0 && !cfg!(fault = "the_sea_shows_in_dry_caves") {
                        scene.sea = Some(sea_out_of_sight(sea));
                    } else {
                        let holes = shell.holes_in_the_sea(eye, HOLES).into_iter().take(64);
                        let holes = holes.map(|(at, reach)| (turn.turn((at - eye).narrow()), reach));
                        scene.dry_holes = holes.collect();
                    }
                    if over > 0.0 && own {
                        scene.sea = Some(river_from_inside(sea, over, eye.length() as f32));
                        scene.streams.clear();
                    }
                }
            }
            let looks = field.recipe().matters.iter();
            let looks: Vec<MatterLook> = looks
                .map(|matter| all_looks.matters.get(&matter.number).copied().unwrap_or_default())
                .collect();
            let known = self.lands.get(&land);
            if known
                .is_none_or(|known| !Arc::ptr_eq(known.shell.field(), shell.field()) || known.looks != looks)
            {
                let (plants, imports) = (all_looks.plants.clone(), all_looks.imports.clone());
                self.end_land(land);
                let shell = shell.clone();
                let (free, next) = (&mut self.free, &mut self.next);
                let woods = Woods::new(shell.field(), &plants, imports, || number(free, next));
                self.lands.insert(
                    land,
                    LandView {
                        around: Around::default(),
                        woods,
                        shell,
                        version: 0,
                        looks,
                        pieces: BTreeMap::new(),
                    },
                );
            }
            if let Some(view) = self.lands.get_mut(&land) {
                view.woods.take_imports(shell.field(), &self.packs);
            }
            self.show_land(land, shell, eye_in(land), scene);
        }
        for mesh in self.ended.drain(..) {
            scene.meshes.push((mesh, None));
            self.free.push(mesh);
        }
    }

    /// Adds a tree that fell, whose spot is at `at` from the eye. `land` is the one that it grew on.
    pub fn show_fallen(
        &self,
        who: Entity,
        fallen: &Fallen,
        land: Entity,
        (at, turn): (Vec3, Quat),
        scene: &mut Scene,
    ) {
        let Some(view) = self.lands.get(&land) else { return };
        let Some(growth) = view.shell.field().recipe().growths.get(usize::from(fallen.which)) else { return };
        let foot = at - turn.turn(Vec3::Y) * (growth.tall * fallen.size * 0.5);
        let id = mixed(who.to_bits(), 0xFA11);
        view.woods.show_fallen(fallen, foot, turn, id, scene);
    }

    fn end_land(&mut self, land: Entity) {
        let Some(old) = self.lands.remove(&land) else { return };
        self.ended.extend(old.pieces.values().filter_map(|piece| piece.mesh));
        // Those that are still being made are given back once they are there.
        self.ended.extend(old.woods.all_meshes().filter(|mesh| !self.growing.contains_key(mesh)));
    }

    fn show_land(&mut self, land: Entity, shell: &Arc<Shell>, (eye, turn): (DVec3, Quat), scene: &mut Scene) {
        let Some(view) = self.lands.get_mut(&land) else { return };
        let field = shell.field().clone();
        if view.version != shell.version() {
            (view.shell, view.version) = (shell.clone(), shell.version());
            for (tile, piece) in &mut view.pieces {
                piece.wanted = mark(shell, *tile, piece);
            }
        }
        let grid = field.grid;
        let horizon = woods::horizon(&field, eye);
        let mut search = Search {
            field: &field,
            pieces: &mut view.pieces,
            eye,
            fine: FINE * self.detail,
            picture: self.picture,
            horizon,
            show: Vec::new(),
            wanted: Vec::new(),
        };
        for face in 0..grid.faces() {
            let root = Tile { level: grid.levels as u8, face, x: 0, y: 0 };
            search.meet(root);
            if search.has(root) {
                search.look(root);
            }
        }
        let Search { show, mut wanted, .. } = search;
        view.feel_around(eye);
        for (i, (at, up, color)) in view.around.boxes.iter().enumerate() {
            let at = turn.turn((*at - eye).narrow());
            let size = Vec3::new(ROUGH, ROUGH, ROUGH) * 1.05;
            let id = mixed(!land.to_bits(), i as u64);
            scene.rough.push(Rough { id, at, turn: turn * *up, size, color: *color });
        }
        for tile in show {
            let Some(piece) = view.pieces.get(&tile) else { continue };
            let Some(mesh) = piece.mesh else { continue };
            let at = turn.turn((piece.middle - eye).narrow());
            // The surfaces go on from piece to piece, so each has to know where its middle is in them.
            let tint = Vec3::from_array(
                piece.middle.to_array().map(|part| part.rem_euclid(das_render::GROUND_REPEATS) as f32),
            );
            let id = mixed(land.to_bits(), tile.id());
            scene.bodies.push(Body { id, mesh, at, turn, tint, ..Body::default() });
            self.drawn += 1;
        }
        self.missing += wanted.len();
        wanted.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for (_, _, tile) in wanted {
            if self.waiting.len() >= GROUND_ORDERS {
                break;
            }
            let Some(piece) = view.pieces.get_mut(&tile) else { continue };
            let mesh = number(&mut self.free, &mut self.next);
            let order = Order {
                recipe: field.recipe().clone(),
                looks: view.looks.clone(),
                tile,
                middle: piece.middle,
                strokes: strokes(shell, tile, piece),
            };
            (piece.ordered, piece.mark) = (Some(mesh), piece.wanted);
            self.waiting.insert(mesh, (land, tile));
            scene.orders.push((mesh, order.to_bytes()));
        }
        // The ground first. What grows on it takes the room that is left.
        let from = From {
            shell,
            looks: &view.looks,
            eye,
            turn,
            horizon,
            picture: self.picture,
            id: land.to_bits(),
            detail: self.detail,
        };
        let room = ORDERS.saturating_sub(self.waiting.len() + self.growing.len());
        let (free, next, growing) = (&mut self.free, &mut self.next, &mut self.growing);
        self.missing += view.woods.show(
            &from,
            scene,
            room,
            || number(free, next),
            |mesh, what| {
                growing.insert(mesh, (land, what));
            },
            &mut self.ended,
        );
        // Forget what has not been needed for a while, but never what finer pieces are parts of.
        let picture = self.picture;
        let old = |piece: &Piece| picture.wrapping_sub(piece.used) > PATIENCE;
        if picture.is_multiple_of(16) {
            let gone: Vec<Tile> = view
                .pieces
                .iter()
                .filter(|(tile, piece)| {
                    let parts = if tile.level > 0 { tile.parts().to_vec() } else { Vec::new() };
                    old(piece)
                        && piece.ordered.is_none()
                        && parts.iter().all(|part| !view.pieces.contains_key(part))
                })
                .map(|(tile, _)| *tile)
                .collect();
            for tile in gone {
                self.ended.extend(view.pieces.remove(&tile).and_then(|piece| piece.mesh));
            }
        }
    }

    /// A mesh is there. Meshes of others are ignored.
    pub fn made(&mut self, mesh: MeshId, made: &Packed) {
        if let Some((land, what)) = self.growing.remove(&mesh) {
            let old = match self.lands.get_mut(&land) {
                Some(view) => view.woods.made(mesh, what, made, &view.shell),
                None => Some(mesh),
            };
            self.ended.extend(old);
            return;
        }
        let Some((land, tile)) = self.waiting.remove(&mesh) else { return };
        let piece = self.lands.get_mut(&land).and_then(|view| view.pieces.get_mut(&tile));
        match piece.filter(|piece| piece.ordered == Some(mesh)) {
            Some(piece) => {
                piece.ordered = None;
                self.ended.extend(piece.mesh.replace(mesh));
            }
            // The land is gone, or has become another one.
            None => self.ended.push(mesh),
        }
    }

    /// The pieces in the last picture, for tests and questions.
    pub fn pieces(&self) -> BTreeSet<(Entity, Tile)> {
        let of = |(land, view): (&Entity, &LandView)| {
            let used =
                view.pieces.iter().filter(|(_, piece)| piece.used == self.picture && piece.mesh.is_some());
            used.map(|(tile, _)| (*land, *tile)).collect::<Vec<_>>()
        };
        self.lands.iter().flat_map(of).collect()
    }
}

/// A number for a new mesh. Old ones are used again.
fn number(free: &mut Vec<MeshId>, next: &mut u32) -> MeshId {
    free.pop().unwrap_or_else(|| {
        *next += 1;
        MeshId::made(*next - 1)
    })
}

/// Metres that a rough box is wide, how many of them there are across, and how far the eye goes before they follow.
const ROUGH: f32 = 2.0;
const ACROSS: usize = 26;
const FOLLOW: f64 = 3.0;

impl LandView {
    fn feel_around(&mut self, eye: DVec3) {
        let same = self.around.version == self.shell.version() && self.around.at.distance(eye) < FOLLOW;
        let field = self.shell.field();
        let grid = field.grid;
        if same && !self.around.boxes.is_empty() {
            return;
        }
        self.around = Around { at: eye, version: self.shell.version(), boxes: Vec::new() };
        let here = grid.locate(eye);
        if self.shell.above_first(eye) > 40.0 {
            return;
        }
        // Always the same columns, or the light would change with every step.
        let step = ((f64::from(ROUGH) / grid.cell).round() as i32).max(1);
        let snap = |at: f64| ((at / f64::from(step)).round() as i32 - ACROSS as i32 / 2) * step;
        let columns = field.columns(here.face, [snap(here.x), snap(here.y)], step, ACROSS, ACROSS);
        let near = DVec3::new(40.0, 40.0, 40.0);
        let strokes = self.shell.strokes(eye - near, eye + near, 0.0);
        let mut spots = Vec::with_capacity(ACROSS * ACROSS);
        for i in 0..ACROSS * ACROSS {
            let (foot, up) = (columns.foot[i], columns.up[i]);
            let mut rise = columns.rise[i];
            for stroke in &strokes {
                let off = (stroke.at - columns.origin).narrow() - foot;
                let height = off.dot(up);
                let aside = (off - up * height).length();
                if aside < stroke.radius {
                    let half = (stroke.radius * stroke.radius - aside * aside).sqrt();
                    if stroke.matter == 0 && height + half > rise {
                        rise = rise.min(height - half);
                    } else if stroke.matter != 0 {
                        rise = rise.max(height + half);
                    }
                }
            }
            let height = columns.base + f64::from(rise);
            let at = columns.origin + (foot + up * rise).wide();
            spots.push(Exposed {
                at,
                level: columns.normal[i].dot(up),
                height: height as f32,
                depth: columns.rise[i] - rise,
            });
        }
        let shares = field.shares(&spots, &strokes);
        for (i, spot) in spots.iter().enumerate() {
            let normal = columns.normal[i];
            let looks = self.looks.iter().zip(shares[i]);
            let color = looks.fold(Vec3::ZERO, |color, (look, share)| color + look.color * share);
            let at = spot.at - (normal * (ROUGH * 0.5)).wide();
            self.around.boxes.push((at, Quat::between(Vec3::Y, normal), color));
        }
    }
}

/// Strokes that are large enough to show in a piece.
fn strokes(shell: &Shell, tile: Tile, piece: &Piece) -> Vec<das_ground::Stroke3> {
    let cell = shell.field().grid.cell as f32 * (1_u32 << tile.level) as f32;
    if cell * 0.75 > das_ground::DEEPEST_STROKE {
        return Vec::new();
    }
    let reach = f64::from(piece.reach + cell * 3.0);
    let reach = DVec3::new(reach, reach, reach);
    let mut strokes = shell.strokes(piece.middle - reach, piece.middle + reach, 0.0);
    strokes.retain(|stroke| stroke.radius > cell * 0.75);
    strokes
}

fn mark(shell: &Shell, tile: Tile, piece: &Piece) -> u64 {
    strokes(shell, tile, piece).iter().fold(0, |mark, stroke| {
        let form = u64::from(stroke.radius.to_bits()) << 32 | u64::from(stroke.order);
        mixed(mark, mixed(form, u64::from(stroke.matter)))
    })
}

impl Search<'_> {
    /// Makes sure that a piece is known, even if it has no mesh yet.
    fn meet(&mut self, tile: Tile) {
        if self.pieces.contains_key(&tile) {
            return;
        }
        let (field, step) = (self.field, 1_i32 << tile.level);
        let side = TILE * step;
        // Nine columns say well enough how high it is. The finest hills do not matter for that.
        let columns = field.columns(tile.face, [tile.x * side, tile.y * side], side / 2, 3, 3);
        let middle = field.grid.point(Located {
            face: tile.face,
            x: f64::from(tile.x * side + side / 2),
            y: f64::from(tile.y * side + side / 2),
            height: columns.base,
        });
        let corners = columns.foot.iter().zip(&columns.up).zip(&columns.rise);
        let far = corners.map(|((foot, up), rise)| (*foot + *up * *rise).length()).fold(0.0, f32::max);
        let size = field.grid.cell as f32 * side as f32;
        let reach = (far + size * 0.15).min(size + field.high - field.low);
        let new = Piece { middle, reach, mesh: None, ordered: None, mark: 0, wanted: 0, used: self.picture };
        self.pieces.insert(tile, new);
    }

    fn has(&mut self, tile: Tile) -> bool {
        let Some(piece) = self.pieces.get_mut(&tile) else { return false };
        piece.used = self.picture;
        let (there, ordered) = (piece.mesh.is_some(), piece.ordered.is_some());
        let far = (piece.middle.distance(self.eye) as f32 - piece.reach).max(0.0);
        if !ordered && !there {
            // The coarse ones first, because finer ones cannot be shown without them.
            self.wanted.push((1 + 32 - u32::from(tile.level), far, tile));
        } else if !ordered && piece.mark != piece.wanted {
            // Somebody dug here. Nothing is more urgent than what a player just did.
            self.wanted.push((0, far, tile));
        }
        there
    }

    /// Chooses a piece whose mesh is there, or its parts if they are.
    fn look(&mut self, tile: Tile) {
        let Some(piece) = self.pieces.get(&tile) else { return };
        let grid = &self.field.grid;
        let far = (piece.middle.distance(self.eye) as f32 - piece.reach).max(0.0);
        if self.horizon < 4.0 {
            let around = piece.middle.direction_or(DVec3::Y).dot(self.eye.direction_or(DVec3::Y)) as f32;
            let half = (piece.reach / grid.radius as f32).min(3.0);
            let limit = self.horizon + half;
            if limit < std::f32::consts::PI && around < cos(limit) {
                return;
            }
        }
        let size = grid.cell as f32 * (1_u32 << tile.level) as f32 * self.fine;
        // A piece that is split already stays so for a little longer.
        let split = tile.level > 0
            && far < size * if self.pieces.contains_key(&tile.parts()[0]) { SLACK } else { 1.0 };
        if split {
            let mut all = true;
            for part in tile.parts() {
                self.meet(part);
                all &= self.has(part);
            }
            if all {
                tile.parts().into_iter().for_each(|part| self.look(part));
                return;
            }
        }
        self.show.push(tile);
    }
}

/// For an eye in a river or a lake, its water is all there is. It is drawn as a sea that stands as high, and the banks
/// hide what is too much of it.
fn river_from_inside(sea: Sea, over: f32, middle: f32) -> Sea {
    let radius = if sea.radius < FLAT { middle + over } else { sea.radius };
    Sea { height: -over, radius, waves: sea.waves.min(0.12), foam: 0.0, ..sea }
}

/// An eye in a dry cave below the level of the sea sees no sea, only water that ran in, which has the same colours.
fn sea_out_of_sight(sea: Sea) -> Sea {
    let height = (sea.radius * 0.5).min(1000.0);
    Sea { height, radius: sea.radius + sea.height - height, ..sea }
}

/// Holes further away than this look as if the sea were in them. Metres.
const HOLES: f64 = 600.0;

/// Seas with a larger radius than this are flat.
const FLAT: f32 = 1e7;

/// Rivers are drawn up to so many metres away. From further away they are thinner than a pixel or two.
const RIVERS: f64 = 1500.0;

/// The surfaces of all rivers near an eye.
fn streams(shell: &Shell, eye: DVec3, turn: Quat) -> Vec<Stream> {
    let field = shell.field();
    let sea = field.recipe().land.sea;
    let mut out = Vec::new();
    for river in field.recipe().bends.chunk_by(|a, b| a.river == b.river) {
        if let [lake] = river {
            lake_surface(field, lake, eye, turn, &mut out);
        }
    }
    // Dams divide a river, and what is dry is not there.
    let bends = shell.surfaces();
    for piece in bends.chunk_by(|_, (_, starts)| !starts) {
        let river: Vec<das_ground::Bend> = piece.iter().map(|(bend, _)| *bend).collect();
        let mut starts = true;
        for (i, bend) in river.iter().enumerate() {
            let up = field.grid.up(bend.at);
            let on = bend.at + up.wide() * f64::from(bend.level);
            if on.distance(eye) > RIVERS {
                starts = true;
                continue;
            }
            let (before, after) = (&river[i.saturating_sub(1)], &river[(i + 1).min(river.len() - 1)]);
            let along = (after.at - before.at).narrow();
            // The steeper side counts, so that a fall is white from its edge on.
            let steep = |a: &das_ground::Bend, b: &das_ground::Bend| {
                (a.level - b.level) / (a.at.distance(b.at) as f32).max(0.1)
            };
            let fall = steep(before, bend).max(steep(bend, after)).max(0.0);
            let side = along.cross(up).direction_or(Vec3::X) * (bend.wide * 0.5);
            out.push(Stream {
                at: turn.turn((on - eye).narrow()),
                side: turn.turn(side),
                flow: turn.turn(
                    (along.direction_or(Vec3::ZERO) - up * fall).direction_or(Vec3::ZERO)
                        * (das_ground::river_speed(fall) * (1.0 + fall.min(3.0) * 0.4)),
                ),
                fall,
                hides: ((bend.level - sea) / 0.3).clamp(0.0, 1.0),
                starts,
            });
            starts = false;
        }
    }
    out
}

/// A lake in strips of a few metres, because water on a planet is round. The land around it hides what is too much.
fn lake_surface(field: &Field, lake: &das_ground::Bend, eye: DVec3, turn: Quat, out: &mut Vec<Stream>) {
    let up = field.grid.up(lake.at);
    let reach = lake.wide * 0.56;
    if (lake.at + up.wide() * f64::from(lake.level)).distance(eye) > RIVERS + f64::from(reach) {
        return;
    }
    let along = up.cross(if up.x.abs() < 0.8 { Vec3::X } else { Vec3::Z }).direction_or(Vec3::Z);
    let across = along.cross(up);
    let count = (reach * 2.0 / 8.0).ceil().clamp(4.0, 40.0) as usize;
    let wide = reach * 2.0 / count as f32;
    let on = |x: f32, y: f32| {
        let there = field.grid.locate(lake.at + (across * x + along * y).wide());
        let (zero, up) = field.grid.column(there.face, there.x, there.y);
        (zero + up * f64::from(lake.level) - eye).narrow()
    };
    for strip in 0..count {
        let x = (strip as f32 + 0.5) * wide - reach;
        // The longer side of the strip, so that the round shore is covered.
        let inner = (x.abs() - wide * 0.5).max(0.0);
        let long = (reach * reach - inner * inner).max(0.0).sqrt();
        let steps = (long * 2.0 / wide).ceil().max(1.0) as usize;
        for step in 0..=steps {
            let y = (step as f32 / steps as f32 * 2.0 - 1.0) * long;
            let (left, right) = (on(x - wide * 0.5, y), on(x + wide * 0.5, y));
            out.push(Stream {
                at: turn.turn((left + right) * 0.5),
                side: turn.turn((right - left) * 0.5),
                flow: Vec3::ZERO,
                fall: 0.0,
                hides: 1.0,
                starts: step == 0,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn no_two_pieces_of_a_planet_have_the_same_number() {
        let mut all = BTreeMap::new();
        for (level, face) in (0..14).flat_map(|level| (0..6).map(move |face| (level, face))) {
            for (x, y) in (-24..24).flat_map(|x| (-24..24).map(move |y| (x, y))) {
                for far in [0, 700, 90_000] {
                    let tile = Tile { level, face, x: x + far, y: y - far };
                    let other = all.insert(mixed(77, tile.id()), tile);
                    assert!(other.is_none(), "{tile:?} and {other:?}");
                }
            }
        }
    }
}
