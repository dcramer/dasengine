use crate::{Component, Entity, Info, table::Bytes};
use std::collections::BTreeMap;

/// Items in one block of a list. A change marks one block, so a ship of 5,000 parts that loses one
/// plate sends 32 parts, not 5,000.
pub const BLOCK: usize = 32;

/// A long list that belongs to an entity, such as the parts of a machine.
/// A list as bytes, for sending.
#[derive(Clone, Copy, Debug)]
pub struct Blocks<'a> {
    pub count: usize,
    pub items: &'a [u8],
    /// The tick when each block last changed.
    pub changed: &'a [u32],
}

#[derive(Clone, Debug, Default)]
pub(crate) struct List {
    pub data: Bytes,
    /// The tick when each block last changed.
    pub changed: Vec<u32>,
}

/// Every list of one kind.
#[derive(Clone, Debug)]
pub(crate) struct Lists {
    pub info: &'static Info,
    /// Sorted, so the order never depends on chance.
    pub by_entity: BTreeMap<Entity, List>,
}

impl List {
    pub fn count(&self, info: &Info) -> usize {
        self.data.len() / info.size
    }

    pub fn blocks(&self, info: &Info) -> Blocks<'_> {
        Blocks { count: self.count(info), items: self.data.all(), changed: &self.changed }
    }

    pub fn items<T: Component>(&self) -> &[T] {
        self.data.typed(self.count(T::INFO))
    }

    pub fn items_mut<T: Component>(&mut self) -> &mut [T] {
        self.data.typed_mut(self.count(T::INFO))
    }

    pub fn push<T: Component>(&mut self, item: T, tick: u32) -> usize {
        let index = self.count(T::INFO);
        crate::write_component(self.data.grow(size_of::<T>()), item);
        self.mark(index, tick);
        index
    }

    pub fn mark(&mut self, index: usize, tick: u32) {
        let block = index / BLOCK;
        if block >= self.changed.len() {
            self.changed.resize(block + 1, tick);
        }
        #[cfg(not(fault = "list_changes_are_missed"))]
        {
            self.changed[block] = tick;
        }
    }

    pub fn swap_remove<T: Component>(&mut self, index: usize, tick: u32) -> Option<T> {
        let last = self.count(T::INFO).checked_sub(1)?;
        let items = self.data.typed_mut::<T>(last + 1);
        let removed = *items.get(index)?;
        items[index] = items[last];
        self.data.shrink_to(last * size_of::<T>());
        self.mark(index, tick);
        // The new end of the list. If a whole block went away, this is the only sign of it.
        self.mark(last.saturating_sub(1), tick);
        self.changed.truncate(last.div_ceil(BLOCK).max(1));
        Some(removed)
    }
}
