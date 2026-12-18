use crate::{
    FromPlayer,
    codec::{Detail, get_component, get_entity, get_items, get_varint},
};
use das_entity::{BLOCK, ComponentId, Entity, Reader, World};
use std::collections::BTreeMap;

/// What one packet changed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Update {
    /// The server's tick when it was made.
    pub tick: u32,
    /// The last of this player's inputs that the server had used by then.
    pub last_input: u32,
    /// How many of them were still waiting.
    pub waiting: u8,
    pub changed: Vec<Entity>,
    pub gone: Vec<Entity>,
    /// Whose lists changed, such as the parts of a machine.
    pub lists: Vec<Entity>,
}

/// Keeps a browser's copy of the world.
#[derive(Default)]
pub struct Receiver {
    newest: u32,
    before: u32,
    /// Which start the news has to belong to.
    start: u8,
    /// The tick of the newest news about each entity. Packets can overtake each other.
    ticks: BTreeMap<Entity, u32>,
    /// The same for each block of each list, and in `None` for how long the list is.
    blocks: BTreeMap<(Entity, u16, Option<usize>), (u32, usize)>,
}

impl Receiver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts over with an empty world, as the welcome says. Packet numbers go on.
    pub fn restart(&mut self, start: u8) {
        self.start = start;
        self.ticks.clear();
        self.blocks.clear();
    }

    /// Writes a packet into the world. A damaged one changes nothing. `None` for one that came twice, or belongs
    /// to another start. That one is not confirmed either, so its contents come again.
    pub fn apply(&mut self, world: &mut World, bytes: &[u8]) -> Result<Option<Update>, String> {
        let mut reader = Reader::new(bytes);
        let (number, tick, last_input) = (reader.u32()?, reader.u32()?, reader.u32()?);
        let waiting = reader.u8()?;
        let start = reader.u8()?;
        if start != self.start && !cfg!(fault = "news_before_the_welcome_counts") {
            return Ok(None);
        }
        if self.has(number) {
            return Ok(None);
        }
        // Read all of it before changing anything.
        let (mut entities, mut slot) = (Vec::new(), 0);
        for _ in 0..get_varint(&mut reader)? {
            entities.push(read_entity(&mut reader, world, &mut slot)?);
        }
        let mut blocks = Vec::new();
        while reader.left() > 0 {
            blocks.push(read_block(&mut reader, world)?);
        }
        self.note(number);
        world.tick = world.tick.max(tick);
        let mut update = Update { tick, last_input, waiting, ..Update::default() };
        for (entity, components) in entities {
            #[cfg(not(fault = "old_packets_win"))]
            if self.ticks.get(&entity).is_some_and(|newest| *newest > tick) {
                continue; // Newer news got here first.
            }
            self.ticks.insert(entity, tick);
            let Some(components) = components else {
                if world.despawn(entity) {
                    update.gone.push(entity);
                }
                self.blocks.retain(|(other, ..), _| *other != entity);
                continue;
            };
            if !world.is_alive(entity) && !world.spawn_as(entity, ()) {
                // The slot holds another entity. If that is an older one, its end has not reached us yet.
                // If it is a newer one, this news is about something long gone.
                let same_slot = |e: &Entity| e.to_bits() as u32 == entity.to_bits() as u32;
                let old = world.entities().find(|e| same_slot(e) && *e < entity);
                if let Some(old) = old {
                    world.despawn(old);
                }
                if !world.spawn_as(entity, ()) {
                    continue;
                }
            }
            if components.complete {
                let extra = |id: &ComponentId| components.list.iter().all(|(kept, _)| kept != id);
                let extras: Vec<_> =
                    world.components_of(entity).into_iter().filter(|(id, _)| extra(id)).collect();
                for (_, info) in extras {
                    world.remove_by_name(entity, info.name)?;
                }
            }
            for (component, bytes) in &components.list {
                world.write_bytes(entity, *component, bytes)?;
            }
            update.changed.push(entity);
        }
        for block in blocks {
            self.apply_block(world, block, tick, &mut update)?;
        }
        Ok(Some(update))
    }

    fn apply_block(
        &mut self,
        world: &mut World,
        block: Block,
        tick: u32,
        update: &mut Update,
    ) -> Result<(), String> {
        let Block { entity, number, count, index, items } = block;
        if !world.is_alive(entity) {
            return Ok(()); // Its end got here first.
        }
        let length = self.blocks.entry((entity, number, None)).or_insert((0, 0));
        if tick >= length.0 {
            *length = (tick, count);
        }
        let count = length.1;
        let newest = self.blocks.entry((entity, number, Some(index))).or_insert((0, 0));
        if tick < newest.0 {
            return Ok(());
        }
        newest.0 = tick;
        world.write_block(entity, number, count, index, &items)?;
        if update.lists.last() != Some(&entity) {
            update.lists.push(entity);
        }
        Ok(())
    }

    /// The answer that tells the server what arrived.
    pub fn got(&self) -> FromPlayer {
        FromPlayer::Got { newest: self.newest, before: self.before }
    }

    fn has(&self, number: u32) -> bool {
        match self.newest.checked_sub(number) {
            None => false,
            Some(0) => true,
            Some(age @ 1..=32) => self.before >> (age - 1) & 1 == 1,
            // Too old to tell. Its contents have been sent again by now.
            Some(_) => true,
        }
    }

    fn note(&mut self, number: u32) {
        if let Some(ahead) = number.checked_sub(self.newest).filter(|ahead| *ahead > 0) {
            let moved = self.before.checked_shl(ahead).unwrap_or(0);
            let previous = if self.newest > 0 && ahead <= 32 { 1 << (ahead - 1) } else { 0 };
            (self.newest, self.before) = (number, moved | previous);
        } else {
            self.before |= 1 << (self.newest - number - 1);
        }
    }
}

/// A piece of a long list.
struct Block {
    entity: Entity,
    number: u16,
    /// How long the whole list is.
    count: usize,
    index: usize,
    items: Vec<u8>,
}

/// No list is longer than this.
const LONGEST: usize = 1 << 20;

fn read_block(reader: &mut Reader, world: &World) -> Result<Block, String> {
    let entity = get_entity(reader)?;
    let number = u16::try_from(get_varint(reader)?).unwrap_or(u16::MAX);
    let kind = world.list_kinds().find(|(other, _)| *other == number);
    let (_, info) = kind.ok_or("it uses an unknown list. Reload the page")?;
    let (count, index) = (get_varint(reader)? as usize, get_varint(reader)? as usize);
    if count > LONGEST || index > count / BLOCK {
        return Err(format!("block {index} of a list of {count} {} makes no sense", info.name));
    }
    let items = get_items(reader, info, (count - index * BLOCK).min(BLOCK))?;
    Ok(Block { entity, number, count, index, items })
}

struct Components {
    /// The entity has these and no others.
    complete: bool,
    list: Vec<(ComponentId, Vec<u8>)>,
}

/// `None` for the components means the entity is gone.
/// `slot` is that of the entity before it in the packet.
fn read_entity(
    reader: &mut Reader,
    world: &World,
    slot: &mut u32,
) -> Result<(Entity, Option<Components>), String> {
    let (gap, life) = (get_varint(reader)?, get_varint(reader)?);
    let next = u32::try_from(gap).ok().and_then(|gap| slot.checked_add(gap));
    *slot = next.ok_or("an entity id is out of range")?;
    let life = u32::try_from(life).map_err(|_| "an entity id is out of range")?;
    let entity = Entity::from_bits(u64::from(life) << 32 | u64::from(*slot));
    let head = get_varint(reader)?;
    let Some(head) = head.checked_sub(1) else { return Ok((entity, None)) };
    let detail = if head & 1 == 1 { Detail::Exact } else { Detail::Compact };
    let mut list = Vec::new();
    for _ in 0..head >> 2 {
        let id =
            u16::try_from(get_varint(reader)?).ok().and_then(|number| world.registry().by_number(number));
        let id = id.ok_or("it uses an unknown component. Reload the page")?;
        let info = world.registry().info(id);
        let mut bytes = vec![0; info.size];
        get_component(reader, info, detail, &mut bytes)?;
        list.push((id, bytes));
    }
    Ok((entity, Some(Components { complete: head & 2 == 2, list })))
}
