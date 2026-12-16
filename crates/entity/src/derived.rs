use crate::World;
use std::{
    any::{Any, TypeId},
    collections::BTreeMap,
    fmt,
    sync::Arc,
};

/// Something worked out from the world to answer questions faster, such as a search tree. It is never saved,
/// sent or part of a fingerprint. So it must give the same answers whatever it was before the refresh.
pub trait Derived: Default + Send + Sync + 'static {
    /// Brings it in line with the world. The world may have changed in any way, or be a different one.
    fn refresh(&mut self, world: &World);
}

#[derive(Clone, Copy)]
struct Kind {
    id: TypeId,
    refresh: fn(&mut World),
}

type Shared = Arc<dyn Any + Send + Sync>;

/// Everything derived from one world. A copy of the world knows the same kinds, but works them out again.
#[derive(Default)]
pub(crate) struct AllDerived {
    kinds: Vec<Kind>,
    values: BTreeMap<TypeId, Shared>,
}

impl Clone for AllDerived {
    fn clone(&self) -> Self {
        Self { kinds: self.kinds.clone(), values: BTreeMap::new() }
    }
}

impl fmt::Debug for AllDerived {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kinds of derived data", self.kinds.len())
    }
}

impl World {
    /// Makes a kind of derived data available. Do this where components are registered. From then on the
    /// engine refreshes it at the start of every tick.
    pub fn register_derived<D: Derived>(&mut self) {
        let id = TypeId::of::<D>();
        if self.derived.kinds.iter().all(|kind| kind.id != id) {
            self.derived.kinds.push(Kind { id, refresh: |world| drop(world.refresh::<D>()) });
        }
    }

    /// The same as [`World::derived`], for whoever may only read the world. `None` if nobody has asked for it yet.
    pub fn derived_before<D: Derived>(&self) -> Option<Arc<D>> {
        self.derived.values.get(&TypeId::of::<D>()).and_then(|value| value.clone().downcast::<D>().ok())
    }

    /// Data worked out from the world, as it was at the start of this tick. So every rule sees the same,
    /// whatever ran before it. After making a change that must count at once, call [`World::refresh`].
    ///
    /// The answer is shared, not borrowed, so the world can be changed while using it.
    pub fn derived<D: Derived>(&mut self) -> Arc<D> {
        match self.derived.values.get(&TypeId::of::<D>()) {
            Some(value) => value.clone().downcast::<D>().expect("stored under its own type"),
            None => self.refresh::<D>(),
        }
    }

    /// Puts in data that something else worked out. For what cannot be worked out by one crate alone.
    pub fn set_derived<D: Derived>(&mut self, value: D) {
        self.derived.values.insert(TypeId::of::<D>(), Arc::new(value));
    }

    /// Works it out again now.
    pub fn refresh<D: Derived>(&mut self) -> Arc<D> {
        let id = TypeId::of::<D>();
        let name = std::any::type_name::<D>();
        assert!(
            self.derived.kinds.iter().any(|kind| kind.id == id),
            "{name} is not known yet. Add world.register_derived::<{name}>() where the components are registered"
        );
        let old = self.derived.values.remove(&id).and_then(|value| value.downcast::<D>().ok());
        // Someone may still hold the old one. Then they keep it, and we start a new one.
        let mut value = old.and_then(Arc::into_inner).unwrap_or_default();
        value.refresh(self);
        let value = Arc::new(value);
        self.derived.values.insert(id, value.clone());
        value
    }

    /// For the engine: brings all derived data up to date at the start of a tick.
    pub fn refresh_all(&mut self) {
        for index in 0..self.derived.kinds.len() {
            (self.derived.kinds[index].refresh)(self);
        }
    }
}
