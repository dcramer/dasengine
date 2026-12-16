use std::fmt;

/// The id of a thing in the world. An id is never given to a second thing.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct Entity(u64);

impl Entity {
    /// No entity. The value of a link that points at nothing.
    pub const NONE: Self = Self(0);

    pub(crate) fn new(slot: u32, life: u32) -> Self {
        Self(u64::from(life) << 32 | u64::from(slot))
    }

    pub fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    pub fn to_bits(self) -> u64 {
        self.0
    }

    pub fn is_none(self) -> bool {
        self.0 == 0
    }

    /// Where it is in a table of all entities. Another one gets the same place when this one is gone.
    pub fn slot(self) -> usize {
        self.0 as u32 as usize
    }

    /// How many times this slot has been used. It is what makes every id different.
    pub(crate) fn life(self) -> u32 {
        (self.0 >> 32) as u32
    }
}

/// `e12`, or `e12.3` for the third thing to use slot 12.
impl fmt::Display for Entity {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match (self.is_none(), self.life()) {
            (true, _) => write!(f, "none"),
            (_, 1) => write!(f, "e{}", self.slot()),
            (_, life) => write!(f, "e{}.{life}", self.slot()),
        }
    }
}

impl fmt::Debug for Entity {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::str::FromStr for Entity {
    type Err = String;
    fn from_str(text: &str) -> Result<Self, String> {
        if text == "none" {
            return Ok(Self::NONE);
        }
        let wrong = || format!("\"{text}\" is not an entity id. Ids look like e12 or e12.3");
        let rest = text.strip_prefix('e').ok_or_else(wrong)?;
        let (slot, life) = rest.split_once('.').unwrap_or((rest, "1"));
        Ok(Self::new(slot.parse().map_err(|_| wrong())?, life.parse().map_err(|_| wrong())?))
    }
}

/// Where each living entity is stored, and which ids come next.
#[derive(Clone, Default, Debug)]
pub(crate) struct Slots {
    pub slots: Vec<Slot>,
    /// Slots to use again. A copy of another world may have claimed some of them since.
    pub free: Vec<u32>,
}

#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Slot {
    pub life: u32,
    pub alive: bool,
    /// It is in the list of free slots.
    pub listed: bool,
    pub table: u32,
    pub row: u32,
}

impl Slots {
    pub fn create(&mut self) -> Entity {
        if self.slots.is_empty() {
            self.slots.push(Slot::default()); // Slot 0 is never used, so id 0 can mean "none".
        }
        let slot = loop {
            let Some(slot) = self.free.pop() else {
                self.slots.push(Slot::default());
                break (self.slots.len() - 1) as u32;
            };
            self.slots[slot as usize].listed = false;
            if !self.slots[slot as usize].alive {
                break slot;
            }
        };
        let entry = &mut self.slots[slot as usize];
        #[cfg(not(fault = "ids_are_reused"))]
        {
            entry.life += 1;
        }
        #[cfg(fault = "ids_are_reused")]
        {
            entry.life = 1;
        }
        entry.alive = true;
        Entity::new(slot, entry.life)
    }

    /// For a client that must use the server's ids.
    pub fn claim(&mut self, entity: Entity) -> bool {
        let index = entity.slot();
        if entity.is_none() || index == 0 || index > 50_000_000 || self.find(entity).is_some() {
            return false;
        }
        if index >= self.slots.len() {
            self.slots.resize(index + 1, Slot::default());
        }
        let slot = &mut self.slots[index];
        if slot.alive || entity.life() < slot.life {
            return false;
        }
        (slot.life, slot.alive) = (entity.life(), true);
        true
    }

    pub fn find(&self, entity: Entity) -> Option<Slot> {
        self.slots.get(entity.slot()).copied().filter(|slot| slot.alive && slot.life == entity.life())
    }

    pub fn place(&mut self, entity: Entity, table: usize, row: usize) {
        let slot = &mut self.slots[entity.slot()];
        (slot.table, slot.row) = (table as u32, row as u32);
    }

    pub fn end(&mut self, entity: Entity) {
        let slot = &mut self.slots[entity.slot()];
        slot.alive = false;
        if !slot.listed {
            slot.listed = true;
            self.free.push(entity.slot() as u32);
        }
    }
}
