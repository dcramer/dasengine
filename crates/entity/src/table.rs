use crate::{Component, ComponentId, Entity, Info};

/// Bytes that start on an 8-byte boundary, which is enough for every component.
#[derive(Clone, Default, Debug)]
pub(crate) struct Bytes {
    words: Vec<u64>,
    used: usize,
}

impl Bytes {
    pub fn len(&self) -> usize {
        self.used
    }

    pub fn all(&self) -> &[u8] {
        // Safety: `used` never passes the end of `words`, and any bytes are valid `u8`s.
        unsafe { std::slice::from_raw_parts(self.words.as_ptr().cast(), self.used) }
    }

    pub fn all_mut(&mut self) -> &mut [u8] {
        // Safety: as above, and we hold the only reference.
        unsafe { std::slice::from_raw_parts_mut(self.words.as_mut_ptr().cast(), self.used) }
    }

    pub fn grow(&mut self, by: usize) -> &mut [u8] {
        let start = self.used;
        self.used += by;
        self.words.resize(self.used.div_ceil(8), 0);
        &mut self.all_mut()[start..]
    }

    pub fn push(&mut self, bytes: &[u8]) {
        self.grow(bytes.len()).copy_from_slice(bytes);
    }

    pub fn shrink_to(&mut self, bytes: usize) {
        self.used = self.used.min(bytes);
        self.words.truncate(self.used.div_ceil(8));
    }

    /// The bytes as `count` components. `T` must be the type they were written as. The count is needed
    /// because a component with no fields takes no bytes.
    pub fn typed<T: Component>(&self, count: usize) -> &[T] {
        assert!(count * size_of::<T>() <= self.used);
        // Safety: components are plain data, aligned to 8 or less, and written whole.
        unsafe { std::slice::from_raw_parts(self.words.as_ptr().cast(), count) }
    }

    pub fn typed_mut<T: Component>(&mut self, count: usize) -> &mut [T] {
        assert!(count * size_of::<T>() <= self.used);
        // Safety: as above, and we hold the only reference.
        unsafe { std::slice::from_raw_parts_mut(self.words.as_mut_ptr().cast(), count) }
    }

    /// For reading only.
    pub fn pointer(&self) -> *mut u8 {
        self.words.as_ptr().cast_mut().cast()
    }

    pub fn pointer_mut(&mut self) -> *mut u8 {
        self.words.as_mut_ptr().cast()
    }
}

/// One component for every entity in a table.
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct Column {
    pub(crate) component: ComponentId,
    pub(crate) info: &'static Info,
    pub(crate) data: Bytes,
    /// The tick when each row last changed.
    pub(crate) changed: Vec<u32>,
}

impl Column {
    pub fn new(component: ComponentId, info: &'static Info) -> Self {
        Self { component, info, data: Bytes::default(), changed: Vec::new() }
    }

    pub fn items<T: Component>(&self) -> &[T] {
        self.data.typed(self.changed.len())
    }

    pub fn push(&mut self, bytes: &[u8], tick: u32) {
        debug_assert_eq!(bytes.len(), self.info.size);
        self.data.push(bytes);
        self.changed.push(tick);
    }

    pub fn row(&self, row: usize) -> &[u8] {
        &self.data.all()[row * self.info.size..][..self.info.size]
    }

    pub fn row_mut(&mut self, row: usize) -> &mut [u8] {
        let size = self.info.size;
        &mut self.data.all_mut()[row * size..][..size]
    }

    fn swap_remove(&mut self, row: usize) {
        let (size, last) = (self.info.size, self.changed.len() - 1);
        self.data.all_mut().copy_within(last * size..(last + 1) * size, row * size);
        self.data.shrink_to(last * size);
        self.changed.swap_remove(row);
    }
}

/// All entities that have exactly the same set of components.
#[derive(Clone, Debug, Default)]
pub(crate) struct Table {
    pub entities: Vec<Entity>,
    /// Sorted by component id.
    pub columns: Vec<Column>,
    /// Tables that differ from this one by a single component. Found once, then remembered.
    pub neighbours: Vec<(ComponentId, usize)>,
}

impl Table {
    pub fn column(&self, component: ComponentId) -> Option<&Column> {
        self.columns.binary_search_by_key(&component, |c| c.component).ok().map(|i| &self.columns[i])
    }

    pub fn column_mut(&mut self, component: ComponentId) -> Option<&mut Column> {
        self.columns.binary_search_by_key(&component, |c| c.component).ok().map(|i| &mut self.columns[i])
    }

    /// Adds a row with starting values.
    pub fn add(&mut self, entity: Entity, tick: u32) -> usize {
        self.entities.push(entity);
        for column in &mut self.columns {
            (column.info.default)(column.data.grow(column.info.size));
            column.changed.push(tick);
        }
        self.entities.len() - 1
    }

    /// Removes a row by moving the last one into its place. Returns the entity that moved.
    pub fn remove(&mut self, row: usize) -> Option<Entity> {
        self.entities.swap_remove(row);
        self.columns.iter_mut().for_each(|column| column.swap_remove(row));
        self.entities.get(row).copied()
    }
}
