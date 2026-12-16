use crate::World;
use std::fmt;

/// One rule: a name and a function.
type Rule<C> = (&'static str, fn(&mut World, &C));

/// The rules that run each tick, always in this order. `C` is what they may read besides the world,
/// such as this tick's inputs.
pub struct Schedule<C = ()> {
    rules: Vec<Rule<C>>,
    /// How long each rule took, in milliseconds, smoothed over about a second.
    took: Vec<f32>,
}

impl<C> Default for Schedule<C> {
    fn default() -> Self {
        Self { rules: Vec::new(), took: Vec::new() }
    }
}

impl<C> Schedule<C> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, name: &'static str, rule: fn(&mut World, &C)) -> &mut Self {
        assert!(
            self.rules.iter().all(|(other, _)| *other != name),
            "two rules are called {name}. Rename one"
        );
        self.rules.push((name, rule));
        self.took.push(0.0);
        self
    }

    /// Runs one tick. `clock` gives milliseconds, or is `None` where time does not matter. Rules never
    /// see the clock, because its answer is different every time.
    pub fn run(&mut self, world: &mut World, context: &C, clock: Option<&dyn Fn() -> f64>) {
        world.tick += 1;
        for ((_, rule), took) in self.rules.iter().zip(&mut self.took) {
            let start = clock.map(|now| now());
            rule(world, context);
            if let (Some(now), Some(start)) = (clock, start) {
                *took += ((now() - start) as f32 - *took) * 0.02;
            }
        }
    }

    pub fn timings(&self) -> impl Iterator<Item = (&'static str, f32)> + '_ {
        self.rules.iter().zip(&self.took).map(|((name, _), took)| (*name, *took))
    }
}

impl<C> fmt::Debug for Schedule<C> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_list().entries(self.rules.iter().map(|(name, _)| name)).finish()
    }
}
