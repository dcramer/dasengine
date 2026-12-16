use crate::{Component, ComponentId, Entity, World, world::Registry};
use std::{
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

/// A component that can be changed. Looking does not count as a change; writing does.
pub struct Mut<'a, T> {
    pub(crate) value: &'a mut T,
    pub(crate) changed: &'a mut u32,
    pub(crate) tick: u32,
}

impl<T> Deref for Mut<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value
    }
}

impl<T> DerefMut for Mut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        #[cfg(not(fault = "changes_are_missed"))]
        {
            *self.changed = self.tick;
        }
        self.value
    }
}

/// Only entities with this component.
pub struct With<T>(PhantomData<T>);
/// Only entities without this component.
pub struct Without<T>(PhantomData<T>);
/// Whether an entity has this component.
pub struct Has<T>(PhantomData<T>);
/// Only entities whose component changed on this tick or the one before.
pub struct Changed<T>(PhantomData<T>);

#[derive(Clone, Copy)]
#[doc(hidden)]
pub struct Raw {
    data: *mut u8,
    changed: *mut u32,
    tick: u32,
}

impl Raw {
    const ABSENT: Self = Self { data: std::ptr::null_mut(), changed: std::ptr::null_mut(), tick: 0 };

    pub(crate) fn new(data: *mut u8, changed: *mut u32, tick: u32) -> Self {
        Self { data, changed, tick }
    }
}

/// Finds one table's column. The pointers may be written only when it came from `each`.
#[doc(hidden)]
pub type Find<'a> = &'a mut dyn FnMut(ComponentId) -> Option<Raw>;

/// What a rule asks for: `&T`, `&mut T`, `Option<&T>`, [`With`], [`Without`], [`Has`], [`Changed`],
/// or a group of up to eight of them.
///
/// # Safety
/// `prepare` must give pointers that are valid for every row of the table, and `writes` must list every
/// component that `get` can change.
pub unsafe trait Fetch {
    type Item<'a>;
    #[doc(hidden)]
    type Ready: Copy;
    /// `None` when the table does not match.
    #[doc(hidden)]
    fn prepare(registry: &Registry, find: Find) -> Option<Self::Ready>;
    /// # Safety
    /// `row` must be inside the table that `ready` came from.
    #[doc(hidden)]
    unsafe fn get<'a>(ready: Self::Ready, row: usize) -> Option<Self::Item<'a>>;
    /// Adds the components it reads, and whether it writes them.
    #[doc(hidden)]
    fn uses(registry: &Registry, list: &mut Vec<(ComponentId, bool)>);
}

fn note<T: Component>(registry: &Registry, list: &mut Vec<(ComponentId, bool)>, writes: bool) {
    list.extend(registry.id_of::<T>().map(|id| (id, writes)));
}

// Safety: reads one component, checked to exist in the table.
unsafe impl<T: Component> Fetch for &T {
    type Item<'a> = &'a T;
    type Ready = Raw;
    fn prepare(registry: &Registry, find: Find) -> Option<Raw> {
        find(registry.id_of::<T>()?)
    }
    unsafe fn get<'a>(raw: Raw, row: usize) -> Option<&'a T> {
        Some(unsafe { &*raw.data.cast::<T>().add(row) })
    }
    fn uses(registry: &Registry, list: &mut Vec<(ComponentId, bool)>) {
        note::<T>(registry, list, false);
    }
}

// Safety: writes one component, and says so.
unsafe impl<T: Component> Fetch for &mut T {
    type Item<'a> = Mut<'a, T>;
    type Ready = Raw;
    fn prepare(registry: &Registry, find: Find) -> Option<Raw> {
        find(registry.id_of::<T>()?)
    }
    unsafe fn get<'a>(raw: Raw, row: usize) -> Option<Mut<'a, T>> {
        let (value, changed) = unsafe { (&mut *raw.data.cast::<T>().add(row), &mut *raw.changed.add(row)) };
        Some(Mut { value, changed, tick: raw.tick })
    }
    fn uses(registry: &Registry, list: &mut Vec<(ComponentId, bool)>) {
        note::<T>(registry, list, true);
    }
}

// Safety: as for `&T`, with null standing for "not there".
unsafe impl<T: Component> Fetch for Option<&T> {
    type Item<'a> = Option<&'a T>;
    type Ready = Raw;
    fn prepare(registry: &Registry, find: Find) -> Option<Raw> {
        Some(registry.id_of::<T>().and_then(find).unwrap_or(Raw::ABSENT))
    }
    unsafe fn get<'a>(raw: Raw, row: usize) -> Option<Option<&'a T>> {
        Some((!raw.changed.is_null()).then(|| unsafe { &*raw.data.cast::<T>().add(row) }))
    }
    fn uses(registry: &Registry, list: &mut Vec<(ComponentId, bool)>) {
        note::<T>(registry, list, false);
    }
}

// Safety: touches no data.
unsafe impl<T: Component> Fetch for With<T> {
    type Item<'a> = ();
    type Ready = ();
    fn prepare(registry: &Registry, find: Find) -> Option<()> {
        find(registry.id_of::<T>()?).map(|_| ())
    }
    unsafe fn get<'a>((): (), _: usize) -> Option<Self::Item<'a>> {
        Some(())
    }
    fn uses(_: &Registry, _: &mut Vec<(ComponentId, bool)>) {}
}

// Safety: touches no data.
unsafe impl<T: Component> Fetch for Without<T> {
    type Item<'a> = ();
    type Ready = ();
    fn prepare(registry: &Registry, find: Find) -> Option<()> {
        let present = registry.id_of::<T>().and_then(find).is_some();
        (!present).then_some(())
    }
    unsafe fn get<'a>((): (), _: usize) -> Option<Self::Item<'a>> {
        Some(())
    }
    fn uses(_: &Registry, _: &mut Vec<(ComponentId, bool)>) {}
}

// Safety: touches no data.
unsafe impl<T: Component> Fetch for Has<T> {
    type Item<'a> = bool;
    type Ready = bool;
    fn prepare(registry: &Registry, find: Find) -> Option<bool> {
        Some(registry.id_of::<T>().and_then(find).is_some())
    }
    unsafe fn get<'a>(has: bool, _: usize) -> Option<Self::Item<'a>> {
        Some(has)
    }
    fn uses(_: &Registry, _: &mut Vec<(ComponentId, bool)>) {}
}

// Safety: reads only the change marks, which `&mut T` for the same T may not share.
unsafe impl<T: Component> Fetch for Changed<T> {
    type Item<'a> = ();
    type Ready = Raw;
    fn prepare(registry: &Registry, find: Find) -> Option<Raw> {
        find(registry.id_of::<T>()?)
    }
    unsafe fn get<'a>(raw: Raw, row: usize) -> Option<Self::Item<'a>> {
        (unsafe { *raw.changed.add(row) } + 1 >= raw.tick).then_some(())
    }
    fn uses(registry: &Registry, list: &mut Vec<(ComponentId, bool)>) {
        note::<T>(registry, list, false);
    }
}

macro_rules! groups {
    ($(($($part:ident)+))+) => { $(
        // Safety: each part keeps its own promise, and `World::each` rejects parts that clash.
        #[allow(non_snake_case)]
        unsafe impl<$($part: Fetch),+> Fetch for ($($part,)+) {
            type Item<'a> = ($($part::Item<'a>,)+);
            type Ready = ($($part::Ready,)+);
            fn prepare(registry: &Registry, find: Find) -> Option<Self::Ready> {
                Some(($($part::prepare(registry, find)?,)+))
            }
            unsafe fn get<'a>(ready: Self::Ready, row: usize) -> Option<Self::Item<'a>> {
                let ($($part,)+) = ready;
                Some(($(unsafe { $part::get($part, row) }?,)+))
            }
            fn uses(registry: &Registry, list: &mut Vec<(ComponentId, bool)>) {
                $($part::uses(registry, list);)+
            }
        }
    )+ };
}
groups! { (A) (A B) (A B C) (A B C D) (A B C D E) (A B C D E F) (A B C D E F G) (A B C D E F G H) }

impl World {
    /// Calls `rule` for every entity that has what `F` asks for.
    ///
    /// ```
    /// # das_entity::component! { pub struct Speed { x: f32 = 1.0 } pub struct Spot { x: f32 = 0.0 } }
    /// # let mut world = das_entity::World::new();
    /// world.each::<(&mut Spot, &Speed)>(|_entity, (mut spot, speed)| spot.x += speed.x);
    /// ```
    pub fn each<F: Fetch>(&mut self, mut rule: impl FnMut(Entity, F::Item<'_>)) {
        reject_clashes::<F>(&self.registry, true);
        let tick = self.tick;
        for table in &mut self.tables {
            let columns = &mut table.columns;
            let mut find = |id| {
                let index = columns.binary_search_by_key(&id, |c| c.component).ok()?;
                let column = &mut columns[index];
                Some(Raw::new(column.data.pointer_mut(), column.changed.as_mut_ptr(), tick))
            };
            let Some(ready) = F::prepare(&self.registry, &mut find) else { continue };
            for (row, entity) in table.entities.iter().enumerate() {
                // Safety: the row exists, we hold the only reference to the world, and no two parts of
                // `F` touch the same component if one of them writes.
                if let Some(item) = unsafe { F::get(ready, row) } {
                    rule(*entity, item);
                }
            }
        }
    }

    /// Reads every entity that has what `F` asks for. `F` may not write.
    pub fn view<F: Fetch>(&self) -> impl Iterator<Item = (Entity, F::Item<'_>)> {
        reject_clashes::<F>(&self.registry, false);
        self.tables.iter().flat_map(|table| {
            let mut find = |id| {
                let column = table.column(id)?;
                Some(Raw::new(column.data.pointer(), column.changed.as_ptr().cast_mut(), self.tick))
            };
            let ready = F::prepare(&self.registry, &mut find);
            ready.into_iter().flat_map(move |ready| {
                table.entities.iter().enumerate().filter_map(move |(row, entity)| {
                    // Safety: the row exists, and nothing in `F` writes, which was checked above.
                    unsafe { F::get(ready, row) }.map(|item| (*entity, item))
                })
            })
        })
    }
}

fn reject_clashes<F: Fetch>(registry: &Registry, may_write: bool) {
    let mut uses = Vec::with_capacity(8);
    F::uses(registry, &mut uses);
    for (i, (component, writes)) in uses.iter().enumerate() {
        let name = || registry.info(*component).name;
        assert!(may_write || !writes, "view() cannot change {}. Use each()", name());
        let clash = uses[..i].iter().any(|(other, also)| other == component && (*writes || *also));
        assert!(!clash, "this rule asks for {} twice, and changes it. Ask once", name());
    }
}
