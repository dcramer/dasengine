//! `/map`: everything in a place, seen from above, for a person who moves pieces around by hand.

use das_entity::{Entity, Value, World};
use das_math::Vec3;
use das_place::{Place, Spot};
use std::fmt::Write;

#[cfg(feature = "serve")]
pub(crate) const PAGE: &str = include_str!("../pages/map.html");
#[cfg(feature = "serve")]
pub(crate) const SCRIPT: &str = include_str!("../pages/map.js");

/// What this page may ask of the world. The rest is for tools in a terminal.
#[cfg(feature = "serve")]
pub(crate) fn may(command: &str) -> bool {
    let rest =
        command.strip_prefix('@').map_or(command, |rest| rest.split_once(' ').map_or("", |(_, rest)| rest));
    cfg!(fault = "the_map_may_do_anything")
        || ["look above", "edit "].iter().any(|start| rest.starts_with(start)) && !rest.contains('\n')
}

/// `look above [e12]`: one line for each thing in a place. Id, where it is, how it is turned, its size and the middle of
/// that, its colour, and what it is.
pub(crate) fn above(world: &World, place: Option<Entity>) -> String {
    let inside = |place: Entity| world.view::<&Spot>().filter(|(_, spot)| spot.place == place).count();
    let mut places: Vec<(usize, Entity)> = world
        .view::<&Place>()
        .map(|(place, _)| (inside(place), place))
        .filter(|(count, _)| *count > 0)
        .collect();
    places.sort_by_key(|(count, place)| (std::cmp::Reverse(*count), *place));
    let chosen = place.or(places.first().map(|(_, place)| *place)).unwrap_or(Entity::NONE);
    let mut out = format!("place {chosen}");
    for (count, place) in &places {
        let _ = write!(out, "\nplaces {place} {count}");
    }
    // Any game can have parts of its own with these names, so this asks for them by name.
    let vector = |who: Entity, path: &str| match world.read(who, path) {
        Ok(Value::Vec3(value)) if value.is_finite() => Some(value),
        _ => None,
    };
    for (who, spot) in world.view::<&Spot>().filter(|(who, spot)| spot.place == chosen && *who != chosen) {
        let size = vector(who, "Collider.size").or(vector(who, "Shape.size")).unwrap_or(Vec3::ZERO);
        let middle = vector(who, "Collider.middle").unwrap_or(Vec3::ZERO);
        let color = vector(who, "Shape.color").unwrap_or(Vec3::new(0.5, 0.55, 0.6));
        let _ = write!(out, "\n{who} {} {} {}", spot.at.x, spot.at.y, spot.at.z);
        for part in spot
            .turn
            .to_array()
            .iter()
            .chain(&size.to_array())
            .chain(&middle.to_array())
            .chain(&color.to_array())
        {
            let _ = write!(out, " {part:.4}");
        }
        let _ = write!(out, " {}", crate::tools::kind_of(world, who));
    }
    out
}

#[cfg(all(test, feature = "serve"))]
mod tests {
    use super::may;

    #[test]
    fn the_map_only_looks_and_edits() {
        for fine in ["look above", "@1 look above e3", "@2 edit e5 Spot.at=1,2,3", "edit undo 4"] {
            assert!(may(fine), "{fine}");
        }
        for wrong in [
            "stop",
            "@1 stop",
            "@1",
            "@1  stop",
            "time save x",
            "@1 look",
            "editor",
            "@1 edit e5 A.b=1\nstop",
        ] {
            assert!(!may(wrong), "{wrong}");
        }
    }
}
