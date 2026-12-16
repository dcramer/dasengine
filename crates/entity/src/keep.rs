//! For keeping a world in a database: what changed since the last time, piece by piece, and a world made from such
//! pieces again. Writing only changes keeps a large world on disk without a pause.
//!
//! Every piece says which version of its component it is. So a piece that nobody touches for a year still loads after the
//! component got new fields.

use crate::{
    BLOCK, ComponentId, Entity, Info, World,
    entity::Slot,
    list::{List, Lists},
    save::{Reader, Shape, put_shape, read_shape},
};
use std::collections::BTreeMap;

/// Which piece of a world: a component or 32 items of a list, and whose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Piece {
    pub entity: u64,
    /// The number that [`Kept`] gave this component or list. It stays the same when the component changes.
    pub kind: u32,
    /// For a list, which 32 items. 0 for a component.
    pub block: u32,
}

/// All that has to be written after some ticks, together or not at all.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Changes {
    pub tick: u32,
    /// Versions of components, by number. Only those that were not told before.
    pub versions: Vec<(u32, Vec<u8>)>,
    pub put: Vec<(Piece, Vec<u8>)>,
    pub gone: Vec<Piece>,
    /// How often each id was used, 1,024 at a time, so that no id is ever given out twice.
    pub lives: Vec<(u32, Vec<u8>)>,
}

/// Everything that was ever written and not taken away again.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Whole {
    pub tick: u32,
    pub versions: BTreeMap<u32, Vec<u8>>,
    pub pieces: BTreeMap<Piece, Vec<u8>>,
    pub lives: BTreeMap<u32, Vec<u8>>,
}

impl Whole {
    /// What a database does with changes. For tests, and for saves in memory.
    pub fn take(&mut self, changes: Changes) {
        self.tick = changes.tick;
        self.versions.extend(changes.versions);
        self.pieces.extend(changes.put);
        self.lives.extend(changes.lives);
        for piece in changes.gone {
            self.pieces.remove(&piece);
        }
    }
}

/// What is known about one component or list: its number, and that of today's version of it.
#[derive(Clone, Copy, Debug)]
struct Kind {
    number: u32,
    version: u32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Row {
    life: u32,
    /// The table it is in, and 1. 0 if there is no such entity.
    table: u32,
}

/// Remembers what has been kept, to find what changed.
#[derive(Clone, Debug, Default)]
pub struct Kept {
    /// Changes up to this tick are written.
    since: Option<u32>,
    versions: BTreeMap<Vec<u8>, u32>,
    /// By name, with a mark for lists. A kind has the number of its first version.
    kinds: BTreeMap<(bool, String), u32>,
    next: u32,
    /// By the slot of each entity.
    rows: Vec<Row>,
    /// How many blocks each list had.
    lists: BTreeMap<(usize, Entity), u32>,
    lives: Vec<Vec<u8>>,
    /// Pieces that this version of the game knows nothing about. They stay for as long as their entity does.
    strange: BTreeMap<u64, Vec<Piece>>,
}

const LIVES: usize = 1024;
/// The kind of an entity without any component, which must be remembered as well.
const BARE: u32 = u32::MAX;

fn piece(kind: Kind, changed: u32, data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8 + data.len());
    bytes.extend(kind.version.to_le_bytes());
    bytes.extend(changed.to_le_bytes());
    bytes.extend(data);
    bytes
}

fn read_piece(bytes: &[u8]) -> Result<(u32, u32, &[u8]), String> {
    let mut reader = Reader::new(bytes);
    Ok((reader.u32()?, reader.u32()?, reader.take(reader.left())?))
}

impl Kept {
    fn kind(&mut self, info: &'static Info, list: bool, new: &mut Vec<(u32, Vec<u8>)>) -> Kind {
        let mut bytes = vec![u8::from(list)];
        put_shape(&mut bytes, info);
        let version = self.versions.get(&bytes).copied().unwrap_or_else(|| {
            let number = self.next;
            self.next += 1;
            self.versions.insert(bytes.clone(), number);
            new.push((number, bytes));
            number
        });
        let number = *self.kinds.entry((list, info.name.to_owned())).or_insert(version);
        Kind { number, version }
    }

    /// The world is another one than before, for example because it went back in time. The next changes are complete.
    pub fn look_at_everything(&mut self) {
        self.since = None;
    }

    /// What has to be written. The first time that is everything.
    pub fn changes(&mut self, world: &World) -> Changes {
        let mut out = Changes { tick: world.tick, ..Changes::default() };
        let since = self.since;
        // Between two ticks something may still get the mark of the tick that was just written.
        #[cfg(not(fault = "changes_right_after_a_save_are_lost"))]
        let is_new = |changed: u32| since.is_none_or(|since| changed >= since);
        #[cfg(fault = "changes_right_after_a_save_are_lost")]
        let is_new = |changed: u32| since.is_none_or(|since| changed > since);
        let kinds: Vec<Kind> =
            world.registry.all().map(|(_, info)| self.kind(info, false, &mut out.versions)).collect();
        let kind_of = |id: ComponentId| kinds[usize::from(id.0)];
        self.rows.resize(world.slots.slots.len(), Row::default());
        self.what_ended(world, &kind_of, &mut out);
        let mut moved = Vec::new();
        for (index, table) in world.tables.iter().enumerate() {
            moved.clear();
            for entity in &table.entities {
                let row = &mut self.rows[entity.slot()];
                let before =
                    std::mem::replace(row, Row { life: entity.life(), table: index as u32 + 1 }).table;
                moved.push(before != index as u32 + 1);
                if before > 0 && before != index as u32 + 1 {
                    let old = &world.tables[before as usize - 1];
                    let gone = old.columns.iter().filter(|column| table.column(column.component).is_none());
                    let gone = gone.map(|column| kind_of(column.component).number);
                    let bare = old.columns.is_empty().then_some(BARE);
                    let of = |kind| Piece { entity: entity.to_bits(), kind, block: 0 };
                    out.gone.extend(gone.chain(bare).map(of));
                }
            }
            if table.columns.is_empty() {
                let new = table.entities.iter().zip(&moved).filter(|(_, moved)| **moved);
                let of = |entity: &Entity| Piece { entity: entity.to_bits(), kind: BARE, block: 0 };
                out.put.extend(new.map(|(entity, _)| (of(entity), Vec::new())));
            }
            for column in &table.columns {
                let kind = kind_of(column.component);
                for (row, changed) in column.changed.iter().enumerate() {
                    if is_new(*changed) {
                        let piece_of =
                            Piece { entity: table.entities[row].to_bits(), kind: kind.number, block: 0 };
                        out.put.push((piece_of, piece(kind, *changed, column.row(row))));
                    }
                }
            }
        }
        self.list_changes(world, &is_new, &mut out);
        self.lives_of(world, &mut out);
        self.since = Some(world.tick);
        out
    }

    fn what_ended(&mut self, world: &World, kind_of: &dyn Fn(ComponentId) -> Kind, out: &mut Changes) {
        for (slot, row) in self.rows.iter_mut().enumerate() {
            let entity = Entity::new(slot as u32, row.life);
            if row.table == 0 || world.is_alive(entity) {
                continue;
            }
            let of = |kind| Piece { entity: entity.to_bits(), kind, block: 0 };
            let table = &world.tables[row.table as usize - 1];
            #[cfg(not(fault = "the_dead_are_kept"))]
            out.gone.extend(table.columns.iter().map(|column| of(kind_of(column.component).number)));
            if table.columns.is_empty() {
                out.gone.push(of(BARE));
            }
            out.gone.extend(self.strange.remove(&entity.to_bits()).unwrap_or_default());
            *row = Row::default();
        }
    }

    fn list_changes(&mut self, world: &World, is_new: &dyn Fn(u32) -> bool, out: &mut Changes) {
        let mut now = BTreeMap::new();
        for (number, lists) in world.lists.iter().enumerate() {
            let kind = self.kind(lists.info, true, &mut out.versions);
            for (entity, list) in &lists.by_entity {
                let had = self.lists.remove(&(number, *entity)).unwrap_or(0);
                let of = |block: u32| Piece { entity: entity.to_bits(), kind: kind.number, block };
                let (items, size) = (list.data.all(), lists.info.size * BLOCK);
                for (block, changed) in list.changed.iter().enumerate() {
                    if is_new(*changed) || block as u32 >= had {
                        let start = (block * size).min(items.len());
                        let items = &items[start..(start + size).min(items.len())];
                        out.put.push((of(block as u32), piece(kind, *changed, items)));
                    }
                }
                let blocks = list.changed.len() as u32;
                out.gone.extend((blocks..had).map(of));
                now.insert((number, *entity), blocks);
            }
        }
        // Whole lists that are gone.
        for ((number, entity), blocks) in std::mem::replace(&mut self.lists, now) {
            let kind = self.kind(world.lists[number].info, true, &mut out.versions).number;
            out.gone.extend((0..blocks).map(|block| Piece { entity: entity.to_bits(), kind, block }));
        }
    }

    fn lives_of(&mut self, world: &World, out: &mut Changes) {
        for (index, slots) in world.slots.slots.chunks(LIVES).enumerate() {
            let bytes: Vec<u8> = slots.iter().flat_map(|slot| slot.life.to_le_bytes()).collect();
            if self.lives.get(index) != Some(&bytes) {
                out.lives.push((index as u32, bytes.clone()));
                self.lives.truncate(index.max(self.lives.len()));
                match self.lives.get_mut(index) {
                    Some(lives) => *lives = bytes,
                    None => self.lives.push(bytes),
                }
            }
        }
    }

    /// Fills a world with everything that was kept. Register all components first. From then on
    /// [`changes`](Self::changes) finds only what is new. If something is damaged, this says why and changes nothing.
    pub fn load(whole: &Whole, world: &mut World) -> Result<Self, String> {
        let mut kept = Self { since: Some(whole.tick), ..Self::default() };
        let empty = |lists: &Lists| Lists { info: lists.info, by_entity: BTreeMap::new() };
        let mut fresh = World {
            registry: world.registry.clone(),
            lists_by_type: world.lists_by_type.clone(),
            derived: world.derived.clone(),
            lists: world.lists.iter().map(empty).collect(),
            tick: whole.tick,
            ..World::default()
        };
        kept.fill(whole, &mut fresh).map_err(|what| format!("this world cannot be loaded: {what}"))?;
        *world = fresh;
        Ok(kept)
    }

    fn fill(&mut self, whole: &Whole, world: &mut World) -> Result<(), String> {
        let registry = world.registry.clone();
        let lists: Vec<&'static Info> = world.lists.iter().map(|lists| lists.info).collect();
        let mut versions: BTreeMap<u32, (bool, Shape)> = BTreeMap::new();
        for (number, bytes) in &whole.versions {
            let mut reader = Reader::new(bytes);
            let list = reader.u8()? != 0;
            let name = Reader::new(&bytes[1..]).text()?.to_owned();
            let find = |name: &str| {
                if list {
                    lists.iter().find(|info| info.name == name).copied()
                } else {
                    registry.find(name).map(|id| registry.info(id))
                }
            };
            versions.insert(*number, (list, read_shape(&mut reader, find)?));
            self.versions.insert(bytes.clone(), *number);
            // They come in the order of their numbers, so the first one counts.
            self.kinds.entry((list, name)).or_insert(*number);
            self.next = self.next.max(number.saturating_add(1));
        }
        for (index, bytes) in &whole.lives {
            if *index as usize * LIVES != world.slots.slots.len() || bytes.len() > LIVES * 4 {
                return Err("its list of ids has a hole".to_owned());
            }
            let lives = bytes.as_chunks::<4>().0.iter().map(|life| u32::from_le_bytes(*life));
            world.slots.slots.extend(lives.map(|life| Slot { life, ..Slot::default() }));
            self.lives.push(bytes.clone());
        }
        self.rows.resize(world.slots.slots.len(), Row::default());
        let mut pieces = whole.pieces.iter().peekable();
        while let Some((first, _)) = pieces.peek() {
            let entity = Entity::from_bits(first.entity);
            let mut own = Vec::new();
            while let Some((piece, bytes)) = pieces.next_if(|(piece, _)| piece.entity == entity.to_bits()) {
                own.push((*piece, bytes.as_slice()));
            }
            self.fill_entity(world, &versions, entity, &own)?;
        }
        // Ids that are free again. The lowest one is used first.
        for slot in (1..world.slots.slots.len())
            .rev()
            .filter(|slot| !world.slots.slots[*slot].alive)
            .collect::<Vec<_>>()
        {
            world.slots.slots[slot].listed = true;
            world.slots.free.push(slot as u32);
        }
        Ok(())
    }

    fn fill_entity(
        &mut self,
        world: &mut World,
        versions: &BTreeMap<u32, (bool, Shape)>,
        entity: Entity,
        pieces: &[(Piece, &[u8])],
    ) -> Result<(), String> {
        let slot = world.slots.slots.get_mut(entity.slot());
        let fits = slot.filter(|slot| !slot.alive && slot.life == entity.life() && entity.slot() != 0);
        fits.ok_or_else(|| format!("entity {entity} has a wrong id"))?.alive = true;
        let mut components = Vec::new();
        let mut in_lists = Vec::new();
        for (at, bytes) in pieces {
            if at.kind == BARE {
                continue;
            }
            let (version, changed, data) = read_piece(bytes)?;
            let (list, shape) = versions.get(&version).ok_or("a piece is of an unknown version")?;
            let Some(info) = shape.now else {
                self.strange.entry(entity.to_bits()).or_default().push(*at);
                continue;
            };
            if *list {
                in_lists.push((at.block, info, shape, changed, data));
            } else if data.len() == shape.size {
                components.push((
                    world.registry.find(info.name).expect("it has an info"),
                    shape,
                    changed,
                    data,
                ));
            } else {
                return Err(format!(
                    "{} of {entity} has {} bytes, not {}",
                    info.name,
                    data.len(),
                    shape.size
                ));
            }
        }
        let mut ids: Vec<ComponentId> = components.iter().map(|(id, ..)| *id).collect();
        ids.sort_unstable();
        if ids.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(format!("{entity} has a component twice"));
        }
        let table = world.table_for(ids);
        let row = world.tables[table].add(entity, world.tick);
        world.slots.place(entity, table, row);
        self.rows[entity.slot()] = Row { life: entity.life(), table: table as u32 + 1 };
        for (id, shape, changed, data) in components {
            let column = world.tables[table].column_mut(id).expect("made above");
            shape.convert(data, column.row_mut(row));
            column.changed[row] = changed;
        }
        for (block, info, shape, changed, data) in in_lists {
            let number = world.lists.iter().position(|lists| std::ptr::eq(lists.info, info)).expect("known");
            let list: &mut List = world.lists[number].by_entity.entry(entity).or_default();
            let size = shape.size.max(1);
            let full = list.data.len() == list.changed.len() * BLOCK * info.size;
            let sound = data.len().is_multiple_of(size) && data.len() / size <= BLOCK;
            if block as usize != list.changed.len() || !full || !sound {
                return Err(format!("the list {} of {entity} has a hole", info.name));
            }
            for item in data.chunks_exact(size) {
                let now = list.data.grow(info.size);
                (info.default)(now);
                shape.convert(item, now);
            }
            list.changed.push(changed);
            self.lists.insert((number, entity), list.changed.len() as u32);
        }
        Ok(())
    }
}
