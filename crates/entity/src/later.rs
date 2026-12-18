//! Different systems at the same time: each reads the same world, and says what it wants to change.

use crate::{Bundle, Component, Entity, World, helpers, share};
use std::{any::type_name, collections::BTreeMap};

type Change = Box<dyn FnOnce(&mut World) + Send>;

/// What one system wants to change. See [`World::at_once`].
#[derive(Default)]
pub struct Later {
    /// Which part of which entity it is, if it is only one.
    changes: Vec<(Option<(Entity, &'static str)>, Change)>,
}

impl Later {
    pub fn insert<T: Component>(&mut self, entity: Entity, value: T) {
        self.one::<T>(entity, move |world| _ = world.insert(entity, value));
    }

    pub fn remove<T: Component>(&mut self, entity: Entity) {
        self.one::<T>(entity, move |world| _ = world.remove::<T>(entity));
    }

    /// Changes some fields. If it is gone by then, nothing happens.
    pub fn edit<T: Component>(&mut self, entity: Entity, change: impl FnOnce(&mut T) + Send + 'static) {
        self.one::<T>(entity, move |world| {
            if let Some(mut value) = world.get_mut::<T>(entity) {
                change(&mut value);
            }
        });
    }

    pub fn spawn<B: Bundle + Send + 'static>(&mut self, bundle: B) {
        self.then(move |world| _ = world.spawn(bundle));
    }

    pub fn despawn(&mut self, entity: Entity) {
        self.then(move |world| _ = world.despawn(entity));
    }

    /// As [`World::tell`].
    pub fn tell<M: Send + Sync + 'static>(&mut self, message: M) {
        self.then(move |world| world.tell(message));
    }

    /// Anything else. It runs after what this system said before, and sees that.
    pub fn then(&mut self, change: impl FnOnce(&mut World) + Send + 'static) {
        self.changes.push((None, Box::new(change)));
    }

    fn one<T: Component>(&mut self, entity: Entity, change: impl FnOnce(&mut World) + Send + 'static) {
        self.changes.push((Some((entity, type_name::<T>())), Box::new(change)));
    }
}

/// A system that only reads: its name, and what it does.
pub type System<'a> = (&'a str, &'a (dyn Fn(&World, &mut Later) + Sync));

impl World {
    /// Runs different systems at the same time, on several cores. All see the world as it is now, and none sees what
    /// another one changes. Their changes are made afterwards, in the order of the list. So the result is the same on one
    /// core and on many.
    ///
    /// It is worth it from about 0.05 ms for each system. Inside of one, [`ask_all`](crate::ask_all) stays on its core: a
    /// single large system is better off alone.
    ///
    /// ```
    /// # use das_entity::{Later, World, component};
    /// component! {
    ///     pub struct Fuel { left: f32 = 1.0 }
    ///     pub struct Rust { deep: f32 = 0.0 }
    /// }
    /// let mut world = World::new();
    /// let engine = world.spawn((Fuel::default(), Rust::default()));
    /// let burn = |world: &World, later: &mut Later| {
    ///     for (who, _) in world.view::<&Fuel>() {
    ///         later.edit::<Fuel>(who, |fuel| fuel.left -= 0.1);
    ///     }
    /// };
    /// let decay = |world: &World, later: &mut Later| {
    ///     for (who, _) in world.view::<&Rust>() {
    ///         later.edit::<Rust>(who, |rust| rust.deep += 0.01);
    ///     }
    /// };
    /// world.at_once(&[("burn", &burn), ("decay", &decay)]);
    /// assert_eq!(world.get::<Fuel>(engine).unwrap().left, 0.9);
    /// ```
    ///
    /// # Panics
    /// If two systems change the same component of the same entity, because one of them would be lost.
    pub fn at_once(&mut self, systems: &[System]) {
        self.at_once_on(helpers::cores(), systems);
    }

    pub(crate) fn at_once_on(&mut self, cores: usize, systems: &[System]) {
        let now = &*self;
        let all = share::ask_on(cores, 1, systems, |(_, system)| {
            let mut later = Later::default();
            system(now, &mut later);
            later
        });
        let mut whose: BTreeMap<(Entity, &str), usize> = BTreeMap::new();
        for (system, later) in all.iter().enumerate() {
            for what in later.changes.iter().filter_map(|(what, _)| *what) {
                let first = *whose.entry(what).or_insert(system);
                let (entity, component) = (what.0, what.1.rsplit("::").next().unwrap_or(what.1));
                assert!(
                    first == system || cfg!(fault = "two_systems_write_the_same"),
                    "\"{}\" and \"{}\" both change {component} of {entity:?} at the same time. Let one system do it, or run \
                     them one after the other",
                    systems[first].0,
                    systems[system].0
                );
            }
        }
        for later in all {
            later.changes.into_iter().for_each(|(_, change)| change(self));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::component! {
        pub struct Heat { now: f32 = 20.0 }
        pub struct Count { all: u32 = 0 }
    }

    fn world() -> World {
        let mut world = World::new();
        world.register::<Count>();
        (0..500).for_each(|i| _ = world.spawn((Heat { now: i as f32 },)));
        world
    }

    fn cool(world: &World, later: &mut Later) {
        for (who, heat) in world.view::<&Heat>() {
            let now = heat.now;
            later.edit::<Heat>(who, move |heat| heat.now = now * 0.9);
        }
    }

    /// Reads what the other one changes.
    fn sum(world: &World, later: &mut Later) {
        let all = world.view::<&Heat>().map(|(_, heat)| heat.now).sum::<f32>();
        later.spawn((Count { all: all as u32 },));
    }

    fn end(world: &World, later: &mut Later) {
        for (who, _) in world.view::<&Heat>().filter(|(_, heat)| heat.now < 10.0) {
            later.then(move |world| _ = world.despawn(who));
        }
    }

    #[test]
    fn systems_at_once_do_the_same_on_one_core_and_on_many() {
        let after = |cores: usize| {
            let mut world = world();
            for _ in 0..20 {
                world.at_once_on(cores, &[("cool", &cool), ("sum", &sum), ("end", &end)]);
            }
            world
        };
        let one = after(1);
        assert_eq!(one.fingerprint(), after(4).fingerprint());
        // The first sum is of the world before anything cooled down.
        let first = one.view::<&Count>().next().map(|(_, count)| count.all);
        assert_eq!(first, Some((0..500).sum()));
    }

    #[test]
    #[should_panic(expected = "\"cool\" and \"heat\" both change Heat of")]
    fn two_that_change_the_same_are_told_so() {
        world().at_once_on(1, &[("cool", &cool), ("heat", &cool)]);
    }

    #[test]
    #[ignore = "measures time"]
    fn budget_four_systems_at_once() {
        let slow = |world: &World, later: &mut Later| {
            let mut all = 0.0_f32;
            for _ in 0..4000 {
                all += world.view::<&Heat>().map(|(_, heat)| heat.now * 1.0001).sum::<f32>();
            }
            later.spawn((Count { all: all as u32 },));
        };
        let took = |cores: usize| {
            let mut world = world();
            let one = |_| {
                let start = std::time::Instant::now();
                world.at_once_on(cores, &[("a", &slow), ("b", &slow), ("c", &slow), ("d", &slow)]);
                start.elapsed().as_secs_f64() * 1000.0
            };
            (0..12).map(one).fold(f64::MAX, f64::min)
        };
        let (one, four) = (took(1), took(4));
        println!("four systems take {one:.2} ms on one core and {four:.2} ms on four");
        assert!(four < one * 0.5, "over half of the time: {four:.2} ms, not {one:.2}");
    }
}
