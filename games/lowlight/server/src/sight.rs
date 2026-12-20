//! What a side has not seen never leaves the server.

use das_combat::{Projectile, Side};
use das_entity::{Entity, World};
use das_physics::{Collider, layer};
use das_place::Spot;
use das_sight::{Sight, Thing};
use lowlight_shared::mishaps::STEAM;
use lowlight_shared::{Building, Player, Team, side_of};

const SIGHT: Sight =
    Sight { far: 55.0, heard: 5.0, every: 5, kept: 40, beside: 0.9, blocks: layer::SOLID | STEAM };

pub fn may_know(world: &World, player: Entity, thing: Entity) -> bool {
    let mine = side_of(world, player);
    if let Some(team) = world.get::<Team>(thing) {
        return team.side == mine;
    }
    let Some(side) = world.get::<Side>(thing) else { return true };
    side.number == mine
        || side.number == 0
        || world.has::<Projectile>(thing)
        || das_sight::knows(world, mine, thing)
}

/// Lets everyone look about.
pub fn look(world: &mut World) {
    let mut things = Vec::new();
    for (who, (spot, side, collider)) in world.view::<(&Spot, &Side, &Collider)>() {
        // What is still being built sees nothing.
        let sees = world.get::<Building>(who).is_none_or(|building| building.done >= 1.0);
        let eye = das_sight::eye_of(spot, collider.size.y * 0.85);
        things.push(Thing { who, side: side.number, eye, wide: collider.size.x / 2.0, sees });
    }
    // A flare sees everything around it.
    for (who, side, spot) in crate::helps::looks(world) {
        things.push(Thing { who, side, eye: spot, wide: 0.1, sees: true });
    }
    das_sight::look(world, &things, &SIGHT);
    // Who fell and comes back is a stranger again.
    let gone = world.view::<&Player>().filter(|(_, player)| player.back_at > 0);
    let gone: Vec<_> = gone.map(|(who, _)| who).collect();
    gone.into_iter().for_each(|who| das_sight::forget(world, who));
}
