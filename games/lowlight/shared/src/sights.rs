//! What a call can be about besides a point: the numbers that travel, and what players read.

use crate::kinds;

pub const ORE: u32 = 101;
pub const BLAST: u32 = 102;
pub const WELD: u32 = 103;
pub const FIRE: u32 = 104;
pub const CABLE: u32 = 105;
/// Plus the kind of a body.
pub const BODY: u32 = 200;

/// The words for something. Buildings have their own number.
pub fn name(thing: u32) -> &'static str {
    match thing {
        0 => "",
        ORE => "Ore",
        BLAST => "Blast door",
        WELD => "Welded door",
        FIRE => "Fire",
        CABLE => "Torn cable",
        body if body > BODY => kinds::BODIES.get((body - BODY) as usize - 1).map_or("", |it| it.name),
        building => kinds::plan(building).map_or("", |plan| plan.name),
    }
}

/// Everything that [`name`] can say.
pub fn names() -> Vec<&'static str> {
    let all = (1..=BODY + 20).map(name).filter(|name| !name.is_empty());
    all.collect()
}
