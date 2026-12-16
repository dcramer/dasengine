use crate::{
    Component, Entity, Info, Kind, Mut, Value,
    component::bytes_of,
    derived::AllDerived,
    entity::Slots,
    list::{BLOCK, Blocks, List, Lists},
    mail::Mail,
    notes::Notes,
    table::{Column, Table},
};
use das_math::Fingerprint;
use std::collections::{BTreeMap, BTreeSet};
use std::{
    any::TypeId,
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

/// The number of a component in one world. Names, not numbers, are used in files and on the network.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComponentId(pub(crate) u16);

impl ComponentId {
    pub fn number(self) -> u16 {
        self.0
    }
}

/// A type's id is already as good as random, so mixing it again would only cost time.
#[derive(Clone, Copy, Default)]
pub(crate) struct AsItIs(u64);

impl Hasher for AsItIs {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut eight = [0; 8];
            eight[..part.len()].copy_from_slice(part);
            self.0 ^= u64::from_le_bytes(eight);
        }
    }
    fn write_u64(&mut self, value: u64) {
        self.0 ^= value;
    }
}

pub(crate) type TypeMap<T> = HashMap<TypeId, T, BuildHasherDefault<AsItIs>>;

/// Every kind of component this world knows.
#[derive(Clone, Default, Debug)]
pub struct Registry {
    infos: Vec<&'static Info>,
    by_type: TypeMap<ComponentId>,
}

impl Registry {
    pub fn id_of<T: Component>(&self) -> Option<ComponentId> {
        self.by_type.get(&TypeId::of::<T>()).copied()
    }

    pub fn info(&self, id: ComponentId) -> &'static Info {
        self.infos[id.0 as usize]
    }

    /// For numbers that came from outside.
    pub fn by_number(&self, number: u16) -> Option<ComponentId> {
        (usize::from(number) < self.infos.len()).then_some(ComponentId(number))
    }

    pub fn find(&self, name: &str) -> Option<ComponentId> {
        self.infos.iter().position(|info| info.name == name).map(|i| ComponentId(i as u16))
    }

    pub fn all(&self) -> impl Iterator<Item = (ComponentId, &'static Info)> + '_ {
        self.infos.iter().enumerate().map(|(i, info)| (ComponentId(i as u16), *info))
    }

    fn add<T: Component>(&mut self) -> ComponentId {
        if let Some(id) = self.id_of::<T>() {
            return id;
        }
        let taken = self.find(T::INFO.name).is_some();
        assert!(!taken, "two components are called {}. Rename one", T::INFO.name);
        let id = ComponentId(u16::try_from(self.infos.len()).expect("fewer than 65,536 kinds"));
        self.infos.push(T::INFO);
        self.by_type.insert(TypeId::of::<T>(), id);
        id
    }
}

/// Every entity, component and list. A clone is a complete snapshot.
#[derive(Clone, Debug, Default)]
pub struct World {
    /// The current step. Changes are marked with it.
    pub tick: u32,
    /// How many ticks a browser is guessing past the last thing it heard. Its player is that far ahead of
    /// everything else in here. Always 0 on the server, and not part of what is saved or compared.
    pub ahead: u32,
    pub(crate) registry: Registry,
    pub(crate) slots: Slots,
    /// In the order they were first needed, which is the same for the same history.
    pub(crate) tables: Vec<Table>,
    /// Only for finding a table. Never walked, because its order is random.
    pub(crate) by_components: HashMap<Vec<ComponentId>, usize>,
    pub(crate) lists: Vec<Lists>,
    pub(crate) lists_by_type: TypeMap<usize>,
    /// By the type of a group of components.
    pub(crate) recipes: TypeMap<Recipe>,
    pub(crate) derived: AllDerived,
    pub(crate) mail: Mail,
    pub(crate) notes: Notes,
    /// Entities that ended, and when, so that players can be told.
    pub(crate) ended: Vec<(u32, Entity)>,
}

/// The most components that can start together.
const MOST_TOGETHER: usize = 8;

/// Where a group of components goes: a table, and the column for each. Worked out once per group.
#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    table: usize,
    columns: [u8; MOST_TOGETHER],
}

/// Components that start together: one, or a group of up to eight.
pub trait Bundle: 'static {
    #[doc(hidden)]
    fn register(world: &mut World, ids: &mut Vec<ComponentId>);
    /// Adds each component to the end of its column.
    #[doc(hidden)]
    fn push(self, columns: &mut [Column], places: &[u8], tick: u32);
}

impl<T: Component> Bundle for T {
    fn register(world: &mut World, ids: &mut Vec<ComponentId>) {
        ids.push(world.register::<T>());
    }
    fn push(self, columns: &mut [Column], places: &[u8], tick: u32) {
        columns[usize::from(places[0])].push(bytes_of(&self), tick);
    }
}

/// Nothing at all, for an entity whose components arrive later.
impl Bundle for () {
    fn register(_: &mut World, _: &mut Vec<ComponentId>) {}
    fn push(self, _: &mut [Column], _: &[u8], _: u32) {}
}

macro_rules! bundles {
    ($(($($part:ident)+))+) => { $(
        #[allow(non_snake_case)]
        impl<$($part: Component),+> Bundle for ($($part,)+) {
            fn register(world: &mut World, ids: &mut Vec<ComponentId>) {
                $(ids.push(world.register::<$part>());)+
            }
            fn push(self, columns: &mut [Column], places: &[u8], tick: u32) {
                let ($($part,)+) = self;
                let mut places = places.iter();
                $(if let Some(place) = places.next() {
                    columns[usize::from(*place)].push(bytes_of(&$part), tick);
                })+
            }
        }
    )+ };
}
bundles! { (A) (A B) (A B C) (A B C D) (A B C D E) (A B C D E F) (A B C D E F G) (A B C D E F G H) }

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes a component known by name. Using one registers it, but tools and saves need all of them,
    /// in the same order, from the start.
    pub fn register<T: Component>(&mut self) -> ComponentId {
        self.registry.add::<T>()
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    // Entities

    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
        let entity = self.slots.create();
        self.settle(entity, bundle);
        entity
    }

    /// For a client that copies the server's entities. False if the id is taken or outdated.
    pub fn spawn_as<B: Bundle>(&mut self, entity: Entity, bundle: B) -> bool {
        let claimed = self.slots.claim(entity);
        if claimed {
            self.settle(entity, bundle);
        }
        claimed
    }

    fn settle<B: Bundle>(&mut self, entity: Entity, bundle: B) {
        let recipe = match self.recipes.get(&TypeId::of::<B>()) {
            Some(recipe) => *recipe,
            None => self.recipe_for::<B>(),
        };
        let table = &mut self.tables[recipe.table];
        table.entities.push(entity);
        bundle.push(&mut table.columns, &recipe.columns, self.tick);
        self.slots.place(entity, recipe.table, table.entities.len() - 1);
    }

    fn recipe_for<B: Bundle>(&mut self) -> Recipe {
        let mut ids = Vec::with_capacity(MOST_TOGETHER);
        B::register(self, &mut ids);
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        let mut columns = [0; MOST_TOGETHER];
        for (column, id) in columns.iter_mut().zip(&ids) {
            *column = sorted.binary_search(id).unwrap_or_default() as u8;
        }
        let recipe = Recipe { table: self.table_for(sorted), columns };
        self.recipes.insert(TypeId::of::<B>(), recipe);
        recipe
    }

    /// Removes an entity, its components and its lists. False if it was already gone.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        let Some(slot) = self.slots.find(entity) else { return false };
        self.take_row(slot.table as usize, slot.row as usize);
        self.slots.end(entity);
        for lists in &mut self.lists {
            lists.by_entity.remove(&entity);
        }
        self.ended.push((self.tick, entity));
        true
    }

    /// Entities that ended after `tick`.
    pub fn ended_since(&self, tick: u32) -> impl Iterator<Item = Entity> + '_ {
        let start = self.ended.partition_point(|(when, _)| *when <= tick);
        self.ended[start..].iter().map(|(_, entity)| *entity)
    }

    /// Forget entities that ended before `tick`, once every player knows.
    pub fn forget_ended_before(&mut self, tick: u32) {
        self.ended.retain(|(when, _)| *when >= tick);
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        self.slots.find(entity).is_some()
    }

    pub fn count(&self) -> usize {
        self.tables.iter().map(|table| table.entities.len()).sum()
    }

    pub fn entities(&self) -> impl Iterator<Item = Entity> + '_ {
        self.tables.iter().flat_map(|table| table.entities.iter().copied())
    }

    // Components

    pub fn get<T: Component>(&self, entity: Entity) -> Option<&T> {
        let slot = self.slots.find(entity)?;
        self.tables[slot.table as usize]
            .column(self.registry.id_of::<T>()?)?
            .items::<T>()
            .get(slot.row as usize)
    }

    pub fn has<T: Component>(&self, entity: Entity) -> bool {
        self.get::<T>(entity).is_some()
    }

    /// A copy, or the starting values if the entity does not have it.
    pub fn get_or_default<T: Component>(&self, entity: Entity) -> T {
        self.get::<T>(entity).copied().unwrap_or_default()
    }

    pub fn get_mut<T: Component>(&mut self, entity: Entity) -> Option<Mut<'_, T>> {
        let slot = self.slots.find(entity)?;
        let id = self.registry.id_of::<T>()?;
        let (tick, row) = (self.tick, slot.row as usize);
        let column = self.tables[slot.table as usize].column_mut(id)?;
        let value = column.data.typed_mut::<T>(column.changed.len()).get_mut(row)?;
        Some(Mut { value, changed: &mut column.changed[row], tick })
    }

    /// Adds a component, or replaces it. False if the entity is gone.
    pub fn insert<T: Component>(&mut self, entity: Entity, value: T) -> bool {
        let id = self.register::<T>();
        self.set_bytes(entity, id, bytes_of(&value))
    }

    pub fn remove<T: Component>(&mut self, entity: Entity) -> Option<T> {
        let value = *self.get::<T>(entity)?;
        let id = self.registry.id_of::<T>()?;
        self.toggle(entity, id, None);
        Some(value)
    }

    /// The one entity that has this component, such as the clock or the weather.
    pub fn only<T: Component>(&self) -> Option<Entity> {
        self.view::<crate::With<T>>().next().map(|(entity, ())| entity)
    }

    // By name, for tools, saving and sync

    pub fn components_of(&self, entity: Entity) -> Vec<(ComponentId, &'static Info)> {
        let Some(slot) = self.slots.find(entity) else { return Vec::new() };
        self.tables[slot.table as usize].columns.iter().map(|c| (c.component, c.info)).collect()
    }

    /// Every component of an entity: its bytes, and the tick when they last changed.
    pub fn parts(&self, entity: Entity) -> impl Iterator<Item = (ComponentId, &'static Info, &[u8], u32)> {
        let slot = self.slots.find(entity);
        let columns = slot.map_or(&[][..], |slot| &self.tables[slot.table as usize].columns);
        let row = slot.map_or(0, |slot| slot.row as usize);
        columns.iter().map(move |c| (c.component, c.info, c.row(row), c.changed[row]))
    }

    /// The bytes of a component, and the tick when it last changed.
    pub fn bytes(&self, entity: Entity, component: ComponentId) -> Option<(&[u8], u32)> {
        let slot = self.slots.find(entity)?;
        let column = self.tables[slot.table as usize].column(component)?;
        Some((column.row(slot.row as usize), column.changed[slot.row as usize]))
    }

    /// The tick when a component last changed.
    pub fn changed<T: Component>(&self, entity: Entity) -> Option<u32> {
        self.bytes(entity, self.registry.id_of::<T>()?).map(|(_, changed)| changed)
    }

    /// `path` is a component and a field, such as `Health.now`.
    pub fn read(&self, entity: Entity, path: &str) -> Result<Value, String> {
        let (component, field) = self.resolve(path)?;
        let (bytes, _) = self.bytes(entity, component).ok_or_else(|| self.missing(entity, component))?;
        Ok(Value::read(field.kind, &bytes[field.offset..][..field.kind.size()]))
    }

    /// Changes one field, and returns what it holds afterwards.
    pub fn write(&mut self, entity: Entity, path: &str, value: Value) -> Result<Value, String> {
        let (component, field) = self.resolve(path)?;
        let problem = self.missing(entity, component);
        let slot = self.slots.find(entity).ok_or(&problem)?;
        let (tick, row) = (self.tick, slot.row as usize);
        let column = self.tables[slot.table as usize].column_mut(component).ok_or(&problem)?;
        value.write(field.kind, &mut column.row_mut(row)[field.offset..][..field.kind.size()])?;
        column.changed[row] = tick;
        self.read(entity, path)
    }

    /// Puts another number in place of this one wherever a component or a list holds it as a `u64`. Returns the fields
    /// where it was, such as `Away.account`. For numbers that nothing holds by chance, such as an account.
    pub fn replace_number(&mut self, old: u64, new: u64) -> Vec<String> {
        let (tick, mut found) = (self.tick, BTreeSet::new());
        let mut replace = |info: &'static Info, bytes: &mut [u8]| {
            let mut changed = false;
            for field in info.fields.iter().filter(|field| field.kind == Kind::U64) {
                let part = &mut bytes[field.offset..][..8];
                if *part == old.to_le_bytes() {
                    part.copy_from_slice(&new.to_le_bytes());
                    found.insert(format!("{}.{}", info.name, field.name));
                    changed = true;
                }
            }
            changed
        };
        let has_numbers = |info: &Info| info.fields.iter().any(|field| field.kind == Kind::U64);
        for table in &mut self.tables {
            let rows = table.entities.len();
            for column in table.columns.iter_mut().filter(|column| has_numbers(column.info)) {
                for row in 0..rows {
                    if replace(column.info, column.row_mut(row)) {
                        column.changed[row] = tick;
                    }
                }
            }
        }
        for lists in self.lists.iter_mut().filter(|lists| has_numbers(lists.info)) {
            for list in lists.by_entity.values_mut() {
                let items = list.data.all_mut().chunks_exact_mut(lists.info.size).enumerate();
                let changed: Vec<usize> =
                    items.filter_map(|(at, item)| replace(lists.info, item).then_some(at)).collect();
                changed.into_iter().for_each(|at| list.mark(at, tick));
            }
        }
        found.into_iter().collect()
    }

    /// Adds a component with its starting values, by name.
    pub fn add_by_name(&mut self, entity: Entity, name: &str) -> Result<(), String> {
        let id = self.registry.find(name).ok_or_else(|| self.unknown(name))?;
        if self.bytes(entity, id).is_some() {
            return Ok(());
        }
        let info = self.registry.info(id);
        let mut bytes = vec![0; info.size];
        (info.default)(&mut bytes);
        self.set_bytes(entity, id, &bytes).then_some(()).ok_or_else(|| format!("{entity} does not exist"))
    }

    pub fn remove_by_name(&mut self, entity: Entity, name: &str) -> Result<(), String> {
        let id = self.registry.find(name).ok_or_else(|| self.unknown(name))?;
        if self.bytes(entity, id).is_some() {
            self.toggle(entity, id, None);
        }
        self.is_alive(entity).then_some(()).ok_or_else(|| format!("{entity} does not exist"))
    }

    /// Writes a whole component from the network. Adds it if needed. Bad bytes change nothing.
    pub fn write_bytes(
        &mut self,
        entity: Entity,
        component: ComponentId,
        bytes: &[u8],
    ) -> Result<(), String> {
        self.registry.info(component).check(bytes)?;
        if self.set_bytes(entity, component, bytes) {
            Ok(())
        } else {
            Err(format!("{entity} does not exist"))
        }
    }

    fn resolve(&self, path: &str) -> Result<(ComponentId, &'static crate::Field), String> {
        let (name, field) = path
            .split_once('.')
            .ok_or_else(|| format!("\"{path}\" needs a component and a field, such as Health.now"))?;
        let id = self.registry.find(name).ok_or_else(|| self.unknown(name))?;
        let info = self.registry.info(id);
        let found = info.field(field).ok_or_else(|| {
            let fields: Vec<_> = info.fields.iter().map(|f| f.name).collect();
            format!("{name} has no field {field}. It has: {}", fields.join(", "))
        })?;
        Ok((id, found))
    }

    fn unknown(&self, name: &str) -> String {
        let close = |info: &&&Info| {
            let (a, b) = (info.name.to_lowercase(), name.to_lowercase());
            a.contains(&b) || b.contains(&a)
        };
        let near: Vec<_> = self.registry.infos.iter().filter(close).map(|info| info.name).collect();
        let all: Vec<_> = self.registry.infos.iter().map(|info| info.name).collect();
        let list = if near.is_empty() { &all } else { &near };
        format!("there is no component called {name}. Did you mean one of: {}", list.join(", "))
    }

    fn missing(&self, entity: Entity, component: ComponentId) -> String {
        if !self.is_alive(entity) {
            return format!("{entity} does not exist");
        }
        let has: Vec<_> = self.components_of(entity).iter().map(|(_, info)| info.name).collect();
        format!("{entity} has no {}. It has: {}", self.registry.info(component).name, has.join(", "))
    }

    // Lists

    fn lists_of<T: Component>(&mut self) -> usize {
        *self.lists_by_type.entry(TypeId::of::<T>()).or_insert_with(|| {
            self.lists.push(Lists { info: T::INFO, by_entity: Default::default() });
            self.lists.len() - 1
        })
    }

    /// Makes a kind of list known, for saves and tools.
    pub fn register_list<T: Component>(&mut self) {
        assert!(size_of::<T>() > 0, "a list of {} would hold nothing", T::INFO.name);
        self.lists_of::<T>();
    }

    /// A long list that belongs to an entity. Empty if there is none.
    pub fn list<T: Component>(&self, entity: Entity) -> &[T] {
        let list =
            self.lists_by_type.get(&TypeId::of::<T>()).and_then(|i| self.lists[*i].by_entity.get(&entity));
        list.map_or(&[], |list| list.items())
    }

    /// Everything that has a list of this kind, in the order of their ids.
    pub fn lists<T: Component>(&self) -> impl Iterator<Item = (Entity, &[T])> {
        let lists = self.lists_by_type.get(&TypeId::of::<T>()).map(|index| &self.lists[*index]);
        lists
            .into_iter()
            .flat_map(|lists| lists.by_entity.iter().map(|(entity, list)| (*entity, list.items())))
    }

    /// The tick when anything in a list last changed. 0 if there is none.
    pub fn list_changed<T: Component>(&self, entity: Entity) -> u32 {
        let lists = self.lists_by_type.get(&TypeId::of::<T>()).map(|index| &self.lists[*index]);
        let list = lists.and_then(|lists| lists.by_entity.get(&entity));
        list.and_then(|list| list.changed.iter().copied().max()).unwrap_or(0)
    }

    /// Adds to the end, and returns the position. `None` if the entity is gone.
    pub fn list_push<T: Component>(&mut self, entity: Entity, item: T) -> Option<usize> {
        let tick = self.tick;
        self.list_mut::<T>(entity).map(|list| list.push(item, tick))
    }

    /// Changes one item and marks only its block.
    pub fn list_edit<T: Component>(
        &mut self,
        entity: Entity,
        index: usize,
        edit: impl FnOnce(&mut T),
    ) -> bool {
        let tick = self.tick;
        let Some(list) = self.list_mut::<T>(entity) else { return false };
        let Some(item) = list.items_mut::<T>().get_mut(index) else { return false };
        edit(item);
        list.mark(index, tick);
        true
    }

    /// Removes an item by moving the last one into its place.
    pub fn list_remove<T: Component>(&mut self, entity: Entity, index: usize) -> Option<T> {
        let tick = self.tick;
        self.list_mut::<T>(entity)?.swap_remove(index, tick)
    }

    /// Replaces the whole list. Only marks what is different.
    pub fn list_set<T: Component>(&mut self, entity: Entity, items: &[T]) {
        if items.is_empty() && self.list::<T>(entity).is_empty() {
            return;
        }
        let tick = self.tick;
        let Some(list) = self.list_mut::<T>(entity) else { return };
        while list.items::<T>().len() > items.len() {
            list.swap_remove::<T>(list.items::<T>().len() - 1, tick);
        }
        for (index, item) in items.iter().enumerate() {
            match list.items_mut::<T>().get_mut(index) {
                Some(old) if crate::component::bytes_of(old) == crate::component::bytes_of(item) => {}
                Some(old) => {
                    *old = *item;
                    list.mark(index, tick);
                }
                None => {
                    list.push(*item, tick);
                }
            }
        }
    }

    /// The blocks that changed after `tick`: where each starts, and its items.
    pub fn list_changes<T: Component>(
        &self,
        entity: Entity,
        tick: u32,
    ) -> impl Iterator<Item = (usize, &[T])> {
        let list =
            self.lists_by_type.get(&TypeId::of::<T>()).and_then(|i| self.lists[*i].by_entity.get(&entity));
        list.into_iter().flat_map(move |list| {
            let blocks = list.items::<T>().chunks(BLOCK).zip(&list.changed).enumerate();
            blocks.filter(move |(_, (_, changed))| **changed > tick).map(|(i, (items, _))| (i * BLOCK, items))
        })
    }

    /// The kinds of list, by number.
    pub fn list_kinds(&self) -> impl Iterator<Item = (u16, &'static Info)> + '_ {
        self.lists.iter().enumerate().map(|(number, lists)| (number as u16, lists.info))
    }

    /// Every list of one kind.
    pub fn lists_of_kind(&self, number: u16) -> impl Iterator<Item = (Entity, Blocks<'_>)> {
        self.lists
            .get(usize::from(number))
            .into_iter()
            .flat_map(|lists| lists.by_entity.iter().map(|(entity, list)| (*entity, list.blocks(lists.info))))
    }

    /// Writes one block that came from somewhere else, and makes the list `count` items long. Items that have yet
    /// to arrive have their starting values. An end of the list that is no longer there does not count.
    pub fn write_block(
        &mut self,
        entity: Entity,
        number: u16,
        count: usize,
        block: usize,
        bytes: &[u8],
    ) -> Result<(), String> {
        let tick = self.tick;
        let alive = self.is_alive(entity);
        let Some(lists) = self.lists.get_mut(usize::from(number)).filter(|_| alive) else {
            return Err(format!("{entity} or its list number {number} does not exist"));
        };
        let info = lists.info;
        bytes.chunks_exact(info.size).try_for_each(|item| info.check(item))?;
        let list = lists.by_entity.entry(entity).or_default();
        let before = list.count(info);
        list.data.shrink_to(count.min(before) * info.size);
        for _ in before..count {
            (info.default)(list.data.grow(info.size));
        }
        list.changed.resize(count.div_ceil(BLOCK).max(1), tick);
        let start = block * BLOCK * info.size;
        let all = list.data.all_mut();
        if start < all.len() {
            let part = bytes.len().min(all.len() - start);
            all[start..start + part].copy_from_slice(&bytes[..part]);
        }
        list.mark(block.min(list.changed.len() - 1), tick);
        Ok(())
    }

    /// Every list of an entity, by name, with the bytes of its items. For tools.
    pub fn lists_as_bytes(&self, entity: Entity) -> impl Iterator<Item = (&'static str, &[u8])> {
        let all = self.lists.iter();
        all.filter_map(move |lists| Some((lists.info.name, lists.by_entity.get(&entity)?.data.all())))
    }

    /// Replaces a list with what [`lists_as_bytes`](Self::lists_as_bytes) gave.
    pub fn write_list(&mut self, entity: Entity, name: &str, bytes: &[u8]) -> Result<(), String> {
        if !self.is_alive(entity) {
            return Err(format!("{entity} does not exist"));
        }
        let tick = self.tick;
        let found = self.lists.iter_mut().find(|lists| lists.info.name == name);
        let lists = found.ok_or_else(|| format!("there is no list of {name}"))?;
        let info = lists.info;
        if !bytes.len().is_multiple_of(info.size) {
            return Err(format!("{} bytes are not a whole number of {name}", bytes.len()));
        }
        let mut list = List::default();
        for (index, item) in bytes.chunks_exact(info.size).enumerate() {
            info.check(item)?;
            list.data.grow(info.size).copy_from_slice(item);
            list.mark(index, tick);
        }
        lists.by_entity.insert(entity, list);
        Ok(())
    }

    fn list_mut<T: Component>(&mut self, entity: Entity) -> Option<&mut List> {
        self.is_alive(entity).then(|| {
            let index = self.lists_of::<T>();
            self.lists[index].by_entity.entry(entity).or_default()
        })
    }

    // Whole world

    /// One number for the whole state. Two worlds with the same history have the same number.
    pub fn fingerprint(&self) -> u64 {
        let mut print = Fingerprint::new();
        print.add_u32(self.tick);
        for table in self.tables.iter().filter(|table| !table.entities.is_empty()) {
            table.entities.iter().for_each(|entity| print.add_u64(entity.to_bits()));
            for column in &table.columns {
                print.add_bytes(column.info.name.as_bytes());
                print.add_bytes(column.data.all());
            }
        }
        for lists in self.lists.iter().filter(|lists| !lists.by_entity.is_empty()) {
            print.add_bytes(lists.info.name.as_bytes());
            for (entity, list) in &lists.by_entity {
                print.add_u64(entity.to_bits());
                print.add_bytes(list.data.all());
            }
        }
        print.finish()
    }

    /// One number for each component, to find out which one is different.
    pub fn fingerprints(&self) -> Vec<(String, u64)> {
        let mut prints = BTreeMap::<&str, Fingerprint>::new();
        for table in self.tables.iter().filter(|table| !table.entities.is_empty()) {
            let who = prints.entry("which entities exist").or_default();
            table.entities.iter().for_each(|entity| who.add_u64(entity.to_bits()));
            for column in &table.columns {
                prints.entry(column.info.name).or_default().add_bytes(column.data.all());
            }
        }
        for lists in self.lists.iter().filter(|lists| !lists.by_entity.is_empty()) {
            let print = prints.entry(lists.info.name).or_default();
            for (entity, list) in &lists.by_entity {
                print.add_u64(entity.to_bits());
                print.add_bytes(list.data.all());
            }
        }
        prints.into_iter().map(|(name, print)| (name.to_owned(), print.finish())).collect()
    }

    // Tables

    pub(crate) fn table_for(&mut self, ids: Vec<ComponentId>) -> usize {
        if let Some(index) = self.by_components.get(&ids) {
            return *index;
        }
        let repeated = ids.windows(2).any(|pair| pair[0] == pair[1]);
        assert!(!repeated, "an entity cannot have the same component twice");
        let columns = ids.iter().map(|id| Column::new(*id, self.registry.info(*id))).collect();
        self.tables.push(Table { entities: Vec::new(), columns, neighbours: Vec::new() });
        self.by_components.insert(ids, self.tables.len() - 1);
        self.tables.len() - 1
    }

    fn take_row(&mut self, table: usize, row: usize) {
        if let Some(moved) = self.tables[table].remove(row) {
            self.slots.place(moved, table, row);
        }
    }

    /// Adds or replaces a component. The bytes must be a valid one. False if the entity is gone.
    pub(crate) fn set_bytes(&mut self, entity: Entity, component: ComponentId, bytes: &[u8]) -> bool {
        let Some(slot) = self.slots.find(entity) else { return false };
        let (tick, row) = (self.tick, slot.row as usize);
        match self.tables[slot.table as usize].column_mut(component) {
            Some(column) => {
                column.row_mut(row).copy_from_slice(bytes);
                column.changed[row] = tick;
            }
            None => self.toggle(entity, component, Some(bytes)),
        }
        true
    }

    /// Moves a living entity to the table with one component more or one fewer. `added` is the new one.
    fn toggle(&mut self, entity: Entity, component: ComponentId, added: Option<&[u8]>) {
        let Some(slot) = self.slots.find(entity) else { return };
        let (from, row) = (slot.table as usize, slot.row as usize);
        let to = self.neighbour(from, component);
        let [source, target] = self.tables.get_disjoint_mut([from, to]).expect("two different tables");
        target.entities.push(entity);
        // Both are sorted by component, so one walk over the two is enough.
        let mut kept = source.columns.iter().filter(|column| column.component != component);
        for column in &mut target.columns {
            if column.component == component {
                column.push(added.expect("only a component that is added is new"), self.tick);
            } else {
                let old = kept.next().expect("the tables differ by one component");
                column.push(old.row(row), old.changed[row]);
            }
        }
        let new_row = target.entities.len() - 1;
        self.take_row(from, row);
        self.slots.place(entity, to, new_row);
    }

    /// The table that differs from this one only by `component`.
    fn neighbour(&mut self, table: usize, component: ComponentId) -> usize {
        let known = self.tables[table].neighbours.iter().find(|(id, _)| *id == component);
        if let Some((_, index)) = known {
            return *index;
        }
        let mut ids: Vec<_> = self.tables[table].columns.iter().map(|c| c.component).collect();
        match ids.binary_search(&component) {
            Err(at) => ids.insert(at, component),
            Ok(at) => drop(ids.remove(at)),
        }
        let index = self.table_for(ids);
        self.tables[table].neighbours.push((component, index));
        index
    }
}
