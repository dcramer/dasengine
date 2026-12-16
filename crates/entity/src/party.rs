//! Takes some things out of one world and puts them into another, such as a ship with everyone inside. Both worlds may be
//! on different servers, and may even know different versions of the components.
//!
//! They get new ids there. Whatever names one of them by its id names the new one, and what names something that stayed
//! behind names nothing.

use crate::{
    Entity, Info, Kind, Reader, World,
    save::{Shape, put_shape, read_shape},
};
use std::collections::BTreeMap;

const MARK: &[u8; 8] = b"dasparty";
const VERSION: u32 = 1;

/// Some things that have come from another world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Party {
    /// The old id of each, and the new one, in the order in which they were packed.
    pub all: Vec<(Entity, Entity)>,
    /// What to add to a tick of the old world to get the same moment here. Components that hold a tick need it.
    pub later: i64,
}

impl Party {
    /// The new id for an old one.
    pub fn now(&self, old: Entity) -> Entity {
        self.all.iter().find(|(before, _)| *before == old).map_or(Entity::NONE, |(_, now)| *now)
    }

    /// The same moment in this world. A tick from before it began is its first one.
    pub fn tick(&self, old: u32) -> u32 {
        (i64::from(old) + self.later).clamp(0, i64::from(u32::MAX)) as u32
    }
}

/// Who has it, and its bytes.
type Rows<'a> = Vec<(usize, &'a [u8])>;

struct Part {
    who: usize,
    info: &'static Info,
    list: bool,
    bytes: Vec<u8>,
}

impl World {
    /// Everything about these things, to be put into another world with [`unpack`](Self::unpack). They stay here too.
    pub fn pack(&self, all: &[Entity]) -> Vec<u8> {
        let mut out = MARK.to_vec();
        let put = |out: &mut Vec<u8>, number: usize| out.extend((number as u32).to_le_bytes());
        put(&mut out, VERSION as usize);
        put(&mut out, self.tick as usize);
        put(&mut out, all.len());
        all.iter().for_each(|entity| out.extend(entity.to_bits().to_le_bytes()));
        let components = self.registry.all().map(|(id, info)| {
            let rows = all.iter().enumerate();
            (false, info, rows.filter_map(|(who, entity)| Some((who, self.bytes(*entity, id)?.0))).collect())
        });
        let lists = self.lists.iter().map(|lists| {
            let rows = all.iter().enumerate();
            let own = |(who, entity)| Some((who, lists.by_entity.get(entity)?.data.all()));
            (true, lists.info, rows.filter_map(own).collect())
        });
        let kinds: Vec<(bool, &Info, Rows)> =
            components.chain(lists).filter(|(_, _, rows): &(_, _, Rows)| !rows.is_empty()).collect();
        put(&mut out, kinds.len());
        for (list, info, rows) in kinds {
            out.push(u8::from(list));
            put_shape(&mut out, info);
            put(&mut out, rows.len());
            for (who, bytes) in rows {
                put(&mut out, who);
                put(&mut out, bytes.len());
                out.extend(bytes);
            }
        }
        out
    }

    /// Adds what [`pack`](Self::pack) took from another world. What this world does not know is left out. If the bytes are
    /// damaged, this says why and changes nothing.
    pub fn unpack(&mut self, bytes: &[u8]) -> Result<Party, String> {
        let (tick, old, parts) = self
            .read_party(&mut Reader::new(bytes))
            .map_err(|why| format!("what came cannot be read: {why}"))?;
        let all: Vec<(Entity, Entity)> = old.into_iter().map(|old| (old, self.spawn(()))).collect();
        let ids: BTreeMap<u64, u64> = all.iter().map(|(old, new)| (old.to_bits(), new.to_bits())).collect();
        for mut part in parts {
            for field in part.info.fields.iter().filter(|field| field.kind == Kind::Entity) {
                for item in part.bytes.chunks_exact_mut(part.info.size) {
                    let named = item[field.offset..].first_chunk_mut::<8>().expect("an id has 8 bytes");
                    #[cfg(not(fault = "links_name_strangers_in_the_new_world"))]
                    let now = ids.get(&u64::from_le_bytes(*named)).copied().unwrap_or(0);
                    #[cfg(fault = "links_name_strangers_in_the_new_world")]
                    let now =
                        ids.get(&u64::from_le_bytes(*named)).copied().unwrap_or(u64::from_le_bytes(*named));
                    *named = now.to_le_bytes();
                }
            }
            let who = all[part.who].1;
            if part.list {
                self.write_list(who, part.info.name, &part.bytes).expect("it was checked");
            } else {
                let id = self.registry.find(part.info.name).expect("it was found before");
                self.set_bytes(who, id, &part.bytes);
            }
        }
        Ok(Party { all, later: i64::from(self.tick) - i64::from(tick) })
    }

    fn read_party(&self, reader: &mut Reader) -> Result<(u32, Vec<Entity>, Vec<Part>), String> {
        if reader.take(8)? != MARK {
            return Err("it is something else".to_owned());
        }
        let version = reader.u32()?;
        if version != VERSION {
            return Err(format!("it is version {version}, and this engine reads version {VERSION}"));
        }
        let tick = reader.u32()?;
        let mut all = Vec::new();
        for _ in 0..reader.count(8)? {
            all.push(Entity::from_bits(reader.u64()?));
        }
        let mut sorted = all.clone();
        sorted.sort_unstable();
        if sorted.windows(2).any(|pair| pair[0] == pair[1]) || all.iter().any(|entity| entity.is_none()) {
            return Err("it has something twice, or nothing at all".to_owned());
        }
        let (mut parts, mut seen) = (Vec::new(), std::collections::BTreeSet::new());
        for _ in 0..reader.count(9)? {
            let list = reader.u8()? != 0;
            let shape = read_shape(reader, |name| {
                if list {
                    self.lists.iter().map(|lists| lists.info).find(|info| info.name == name)
                } else {
                    self.registry.find(name).map(|id| self.registry.info(id))
                }
            })?;
            for _ in 0..reader.count(8)? {
                let who = reader.u32()? as usize;
                let length = reader.count(1)?;
                let bytes = reader.take(length)?;
                let Some(info) = shape.now else { continue };
                if who >= all.len() || !seen.insert((who, list, info.name)) {
                    return Err(format!("{} belongs to nobody, or somebody has it twice", info.name));
                }
                let bytes = shape.items(info, bytes, list).ok_or_else(|| {
                    format!("{} has {length} bytes, and one takes {}", info.name, shape.size)
                })?;
                parts.push(Part { who, info, list, bytes });
            }
        }
        if reader.left() > 0 {
            return Err(format!("{} bytes are left over", reader.left()));
        }
        Ok((tick, all, parts))
    }
}

impl Shape {
    /// One component, or all of a list, as they look today. `None` if there are not as many bytes as there should be.
    fn items(&self, info: &Info, saved: &[u8], list: bool) -> Option<Vec<u8>> {
        if !list && saved.len() != self.size || !saved.len().is_multiple_of(self.size.max(1)) {
            return None;
        }
        let count = if list { saved.len() / self.size.max(1) } else { 1 };
        let mut now = vec![0; count * info.size];
        for (index, item) in now.chunks_exact_mut(info.size.max(1)).enumerate() {
            (info.default)(item);
            self.convert(&saved[index * self.size..][..self.size], item);
        }
        Some(now)
    }
}
