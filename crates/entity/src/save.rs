//! Saving and loading a whole world. Fields are matched by name, so old saves load after a change:
//! kept fields keep their values, new fields get their starting values, removed fields are dropped.

use crate::{Entity, Field, Info, Kind, Value, World, entity::Slot, list::List, table::Table};
use std::collections::BTreeMap;

const MARK: &[u8; 8] = b"dasworld";
const VERSION: u32 = 2;

/// Reads bytes that may be cut short or damaged. It never panics.
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    pub fn left(&self) -> usize {
        self.bytes.len() - self.at
    }

    pub fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        if count > self.left() {
            return Err(format!("the data ends too early: {count} more bytes expected at {}", self.at));
        }
        self.at += count;
        Ok(&self.bytes[self.at - count..self.at])
    }

    pub fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    pub fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().expect("2 bytes")))
    }

    pub fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().expect("4 bytes")))
    }

    pub fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().expect("8 bytes")))
    }

    pub fn text(&mut self) -> Result<&'a str, String> {
        let length = usize::from(self.u16()?);
        std::str::from_utf8(self.take(length)?).map_err(|_| "a name is not readable text".to_owned())
    }

    /// A count of things that take at least `size` bytes each, so a damaged count cannot ask for
    /// more memory than the file could fill.
    pub fn count(&mut self, size: usize) -> Result<usize, String> {
        let count = self.u32()? as usize;
        if count.saturating_mul(size.max(1)) > self.left() {
            return Err(format!("the data claims {count} items, which cannot fit in what is left"));
        }
        Ok(count)
    }
}

/// How one saved component maps onto today's version of it.
pub(crate) struct Shape {
    /// `None` when the component no longer exists.
    pub(crate) now: Option<&'static Info>,
    pub(crate) size: usize,
    /// Saved offset and kind, and today's field.
    fields: Vec<(usize, Kind, &'static Field)>,
    identical: bool,
}

fn put_text(out: &mut Vec<u8>, text: &str) {
    out.extend((text.len() as u16).to_le_bytes());
    out.extend(text.bytes());
}

pub(crate) fn put_shape(out: &mut Vec<u8>, info: &Info) {
    put_text(out, info.name);
    out.extend((info.fields.len() as u16).to_le_bytes());
    for field in info.fields {
        put_text(out, field.name);
        out.push(field.kind as u8);
    }
}

pub(crate) fn read_shape(
    reader: &mut Reader,
    find: impl Fn(&str) -> Option<&'static Info>,
) -> Result<Shape, String> {
    let name = reader.text()?;
    let now = find(name);
    let count = usize::from(reader.u16()?);
    let mut shape = Shape { now, size: 0, fields: Vec::new(), identical: false };
    let mut same = now.is_some_and(|info| info.fields.len() == count);
    for i in 0..count {
        let field = reader.text()?;
        let number = reader.u8()?;
        let kind = *Kind::ALL
            .get(usize::from(number))
            .ok_or_else(|| format!("{name}.{field} has unknown kind {number}"))?;
        if let Some(today) = now.and_then(|info| info.field(field)) {
            shape.fields.push((shape.size, kind, today));
        }
        same &= now.is_some_and(|info| {
            info.fields.get(i).is_some_and(|f| f.name == field && f.kind == kind && f.offset == shape.size)
        });
        shape.size += kind.size();
    }
    // Copying whole rows is faster, but every bool must still be checked one by one.
    shape.identical = same && shape.fields.iter().all(|(_, kind, _)| *kind != Kind::Bool);
    Ok(shape)
}

impl Shape {
    pub(crate) fn convert(&self, saved: &[u8], now: &mut [u8]) {
        if self.identical {
            now.copy_from_slice(saved);
            return;
        }
        for (offset, kind, field) in &self.fields {
            let value = Value::read(*kind, &saved[*offset..][..kind.size()]);
            // A value that no longer fits keeps the starting value, which is already there.
            let _ = value.write(field.kind, &mut now[field.offset..][..field.kind.size()]);
        }
    }
}

impl World {
    pub fn save(&self) -> Vec<u8> {
        let mut out = MARK.to_vec();
        out.extend(VERSION.to_le_bytes());
        out.extend(self.tick.to_le_bytes());
        // The ids, with their history, so that no id is ever given out twice.
        out.extend((self.slots.slots.len() as u32).to_le_bytes());
        for slot in &self.slots.slots {
            out.extend(slot.life.to_le_bytes());
        }
        let free = self.slots.free.iter().filter(|free| !self.slots.slots[**free as usize].alive);
        out.extend((free.clone().count() as u32).to_le_bytes());
        free.for_each(|free| out.extend(free.to_le_bytes()));

        out.extend((self.ended.len() as u32).to_le_bytes());
        for (tick, entity) in &self.ended {
            out.extend(tick.to_le_bytes());
            out.extend(entity.to_bits().to_le_bytes());
        }

        out.extend((self.registry.all().count() as u32).to_le_bytes());
        self.registry.all().for_each(|(_, info)| put_shape(&mut out, info));

        // Every table, even an empty one, because their order is part of what makes replays match.
        out.extend((self.tables.len() as u32).to_le_bytes());
        for table in &self.tables {
            out.extend((table.columns.len() as u32).to_le_bytes());
            table.columns.iter().for_each(|c| out.extend(c.component.0.to_le_bytes()));
            out.extend((table.entities.len() as u32).to_le_bytes());
            table.entities.iter().for_each(|entity| out.extend(entity.to_bits().to_le_bytes()));
            for column in &table.columns {
                out.extend(column.data.all());
                column.changed.iter().for_each(|tick| out.extend(tick.to_le_bytes()));
            }
        }

        out.extend((self.lists.len() as u32).to_le_bytes());
        for lists in &self.lists {
            put_shape(&mut out, lists.info);
            out.extend((lists.by_entity.len() as u32).to_le_bytes());
            for (entity, list) in &lists.by_entity {
                out.extend(entity.to_bits().to_le_bytes());
                out.extend((list.count(lists.info) as u32).to_le_bytes());
                out.extend(list.data.all());
                out.extend((list.changed.len() as u32).to_le_bytes());
                list.changed.iter().for_each(|tick| out.extend(tick.to_le_bytes()));
            }
        }
        out
    }

    /// Replaces everything in this world. Register all components first. If the save is damaged, this
    /// says why and changes nothing.
    pub fn load(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut fresh = Self {
            registry: self.registry.clone(),
            lists_by_type: self.lists_by_type.clone(),
            derived: self.derived.clone(),
            lists: self
                .lists
                .iter()
                .map(|l| crate::list::Lists { info: l.info, by_entity: BTreeMap::new() })
                .collect(),
            ..Self::default()
        };
        fresh
            .fill(&mut Reader::new(bytes))
            .map_err(|problem| format!("this save cannot be loaded: {problem}"))?;
        *self = fresh;
        Ok(())
    }

    fn fill(&mut self, reader: &mut Reader) -> Result<(), String> {
        if reader.take(8)? != MARK {
            return Err("it is not a saved world".to_owned());
        }
        let version = reader.u32()?;
        if version != VERSION {
            return Err(format!("it is version {version}, and this engine reads version {VERSION}"));
        }
        self.tick = reader.u32()?;
        for _ in 0..reader.count(4)? {
            self.slots.slots.push(Slot { life: reader.u32()?, ..Slot::default() });
        }
        for _ in 0..reader.count(4)? {
            self.slots.free.push(reader.u32()?);
        }
        for _ in 0..reader.count(12)? {
            self.ended.push((reader.u32()?, Entity::from_bits(reader.u64()?)));
        }
        if !self.ended.is_sorted_by_key(|(tick, _)| *tick) {
            return Err("what ended is not in order".to_owned());
        }
        let registry = self.registry.clone();
        let mut shapes = Vec::new();
        for _ in 0..reader.count(4)? {
            shapes.push(read_shape(reader, |name| registry.find(name).map(|id| registry.info(id)))?);
        }
        for _ in 0..reader.count(8)? {
            self.fill_table(reader, &shapes)?;
        }
        for free in &self.slots.free {
            // Twice in the list would give one id to two things.
            let slot = self.slots.slots.get_mut(*free as usize).filter(|slot| !slot.alive && !slot.listed);
            slot.filter(|_| *free > 0).ok_or("its list of free ids is wrong")?.listed = true;
        }
        for _ in 0..reader.count(8)? {
            self.fill_lists(reader)?;
        }
        if reader.left() > 0 {
            return Err(format!("{} bytes are left over", reader.left()));
        }
        Ok(())
    }

    fn fill_table(&mut self, reader: &mut Reader, shapes: &[Shape]) -> Result<(), String> {
        let mut saved = Vec::new();
        for _ in 0..reader.count(2)? {
            let number = reader.u16()?;
            saved.push(shapes.get(usize::from(number)).ok_or("a table uses an unknown component")?);
        }
        let mut ids: Vec<_> =
            saved.iter().filter_map(|s| s.now).filter_map(|info| self.registry.find(info.name)).collect();
        ids.sort_unstable();
        if ids.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err("a table has the same component twice".to_owned());
        }
        let index = self.table_for(ids);
        let first = self.tables[index].entities.len();
        let rows = reader.count(8)?;
        for _ in 0..rows {
            let entity = Entity::from_bits(reader.u64()?);
            let slot = self.slots.slots.get_mut(entity.slot());
            let fits = slot.filter(|s| !s.alive && s.life == entity.life() && entity.slot() != 0);
            fits.ok_or_else(|| format!("entity {entity} is listed twice or has a wrong id"))?.alive = true;
            let row = self.tables[index].add(entity, self.tick);
            self.slots.place(entity, index, row);
        }
        for shape in saved {
            let data = reader.take(rows.checked_mul(shape.size).ok_or("a table is too large")?)?;
            let ticks = reader.take(rows.checked_mul(4).ok_or("a table is too large")?)?;
            let Some(id) = shape.now.and_then(|info| self.registry.find(info.name)) else { continue };
            let table: &mut Table = &mut self.tables[index];
            let column = table.column_mut(id).expect("made above");
            for row in 0..rows {
                shape.convert(&data[row * shape.size..][..shape.size], column.row_mut(first + row));
                column.changed[first + row] =
                    u32::from_le_bytes(ticks[row * 4..][..4].try_into().expect("4 bytes"));
            }
        }
        Ok(())
    }

    fn fill_lists(&mut self, reader: &mut Reader) -> Result<(), String> {
        let kinds: Vec<&'static Info> = self.lists.iter().map(|lists| lists.info).collect();
        let shape = read_shape(reader, |name| kinds.iter().find(|info| info.name == name).copied())?;
        for _ in 0..reader.count(16)? {
            let entity = Entity::from_bits(reader.u64()?);
            let count = reader.count(shape.size)?;
            let data = reader.take(count * shape.size)?;
            let mut list = List::default();
            for _ in 0..reader.count(4)? {
                list.changed.push(reader.u32()?);
            }
            let Some(info) = shape.now else { continue };
            if !self.is_alive(entity) {
                return Err(format!("a list belongs to {entity}, which does not exist"));
            }
            if list.changed.len() != count.div_ceil(crate::BLOCK).max(usize::from(!list.changed.is_empty())) {
                return Err("a list has the wrong number of change marks".to_owned());
            }
            for item in 0..count {
                let now = list.data.grow(info.size);
                (info.default)(now);
                shape.convert(&data[item * shape.size..][..shape.size], now);
            }
            let index = kinds.iter().position(|k| std::ptr::eq(*k, info)).expect("found above");
            self.lists[index].by_entity.insert(entity, list);
        }
        Ok(())
    }
}
