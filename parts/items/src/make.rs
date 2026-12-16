use crate::{Bag, Catalog, Making, Why, count, give, take};
use das_entity::{Entity, World};

/// Something is ready.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub who: Entity,
    pub recipe: usize,
    /// Kinds and how many that had no room in the bag. Let them fall to the ground.
    pub left: Vec<(u16, u32)>,
}

/// Starts to make something. What it takes leaves the bag now, so that nobody can spend it twice. `at` is what stands next to
/// whoever makes it, such as `["furnace"]`.
///
/// # Errors
/// If it cannot be made. Then nothing has changed.
pub fn make(
    world: &mut World,
    catalog: &Catalog,
    who: Entity,
    recipe: usize,
    at: &[&str],
    ticks_a_second: f32,
) -> Result<(), Why> {
    let wanted = catalog.recipes.get(recipe).ok_or(Why::Unknown)?;
    if !world.has::<Bag>(who) {
        return Err(Why::NoBag);
    }
    if world.has::<Making>(who) {
        return Err(Why::Busy);
    }
    if !wanted.at.is_empty() && !at.contains(&wanted.at.as_str()) {
        return Err(Why::WrongPlace);
    }
    if let Some((kind, _)) = wanted.from.iter().find(|(kind, many)| count(world, who, *kind) < *many) {
        return Err(Why::Missing(*kind));
    }
    for (kind, many) in &wanted.from {
        #[cfg(fault = "recipes_are_cheap")]
        let many = &(*many).min(1);
        take(world, who, *kind, *many);
    }
    let ready = world.tick.saturating_add((wanted.seconds * ticks_a_second).ceil() as u32);
    world.insert(who, Making { recipe: recipe as u32, ready });
    Ok(())
}

/// Stops, and puts back what it took. Returns what has no room any more.
pub fn cancel(world: &mut World, catalog: &Catalog, who: Entity) -> Vec<(u16, u32)> {
    let Some(making) = world.get::<Making>(who).copied() else { return Vec::new() };
    world.remove::<Making>(who);
    let recipe = catalog.recipes.get(making.recipe as usize);
    put_in(world, catalog, who, recipe.map_or(&[], |recipe| &recipe.from))
}

/// Once in every tick: whatever is ready goes into the bags.
pub fn work(world: &mut World, catalog: &Catalog) -> Vec<Made> {
    let ready: Vec<_> = world
        .view::<&Making>()
        .filter(|(_, making)| making.ready <= world.tick)
        .map(|(who, m)| (who, *m))
        .collect();
    let mut made = Vec::new();
    for (who, making) in ready {
        world.remove::<Making>(who);
        // A world that was saved by an older game may name a recipe that is gone.
        let Some(recipe) = catalog.recipes.get(making.recipe as usize) else { continue };
        let left = put_in(world, catalog, who, &recipe.makes);
        made.push(Made { who, recipe: making.recipe as usize, left });
    }
    made
}

fn put_in(world: &mut World, catalog: &Catalog, who: Entity, items: &[(u16, u32)]) -> Vec<(u16, u32)> {
    let left = items.iter().map(|(kind, many)| (*kind, give(world, catalog, who, *kind, *many)));
    left.filter(|(_, many)| *many > 0).collect()
}
