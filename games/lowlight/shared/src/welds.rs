//! Wardens can weld a door shut with their torch. It holds for a while, unless somebody breaks or cuts it open. The low
//! ways stay open for whoever is small.

use crate::{Blast, Building, WARDENS, kinds, side_of, studies::Gives, team_of};
use das_combat::{Arms, Health};
use das_doors::Door;
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_place::Spot;

/// Seconds with the torch until it is shut, and until it is cut open again.
pub const TAKES: f32 = 4.0;
pub const CUTS: f32 = 2.0;
/// The same for one from before the match.
pub const CUTS_OLD: f32 = 9.0;
/// Seconds that it holds by itself, and the harm that breaks it.
pub const LASTS: f32 = 75.0;
pub const HOLDS: f32 = 2600.0;
/// No side can shut itself in with more than so many at once.
pub const MOST: usize = 2;
/// How far from its middle one has to stand. Nearer than that it does not shut.
const FROM: f64 = 1.6;
const TO: f64 = 3.6;

/// Seconds that one torch needs for the blast door. No more than so many work at it at once.
pub const BLAST: f32 = 45.0;
pub const CUTTERS: usize = 3;

/// Whether a side may cut through the blast door.
pub fn may_cut(world: &World, side: u32) -> bool {
    team_of(world, side).is_some_and(|team| team.may_have(Gives::Cuts))
}

/// The blast door, as long as it stands.
pub fn blast(world: &World) -> Option<(Entity, Blast, Spot)> {
    world.view::<(&Blast, &Spot)>().next().map(|(who, (blast, spot))| (who, *blast, *spot))
}

/// The door that somebody holds a torch to, if there is one. Whoever has something to build before them builds that.
pub fn before(world: &World, who: Entity, forward: Vec3) -> Option<Entity> {
    let (spot, arms) = (world.get::<Spot>(who)?, world.get::<Arms>(who)?);
    if side_of(world, who) != WARDENS || arms.in_hand() != kinds::TORCH || !world.has::<Health>(who) {
        return None;
    }
    let busy = world.view::<(&Building, &Health, &Spot)>().any(|(_, (it, health, at))| {
        at.at.distance(spot.at) < 4.0 && (it.done < 1.0 || health.now < health.most)
    });
    if busy {
        return None;
    }
    let way = forward.along_plane(Vec3::Y).direction()?;
    let faces = |at: DVec3| {
        let apart = at - spot.at;
        let far = DVec3::new(apart.x, 0.0, apart.z).length();
        let turned = apart.narrow().along_plane(Vec3::Y).direction_or(Vec3::Y).dot(way);
        apart.y.abs() < 1.5 && (FROM..TO).contains(&far) && turned > 0.8
    };
    world.view::<(&Door, &Spot)>().find(|(_, (_, at))| faces(at.at)).map(|(door, _)| door)
}
