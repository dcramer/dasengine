//! Whether the map is fair: `cargo das ask map`.

use crate::Station;
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_paths::{Floors, Survey, Traveller};
use lowlight_shared::map::{CORE_AT, HEART_AT, ROOMS};
use std::fmt::Write as _;
use std::sync::Arc;

/// Floor smaller than this is the top of a crate, a pipe or a core, in square metres.
pub const SMALL: f32 = 18.0;

pub struct Fair {
    pub floors: Arc<Floors>,
    pub place: Entity,
    pub survey: Survey,
    /// The metres from each base to the well of each room.
    pub wells: Vec<[Option<f32>; 2]>,
    world: World,
}

/// Both bases, on the floor. The wardens' is the first.
fn bases() -> [DVec3; 2] {
    let ([x, z], [far_x, far_z]) = (CORE_AT, HEART_AT);
    // Beside the core and the heart, which fill the middle.
    [Vec3::new(x + 4.0, 0.0, z - 4.0), Vec3::new(far_x - 4.0, 0.0, far_z + 4.0)].map(Vec3::wide)
}

pub fn check(world: &World) -> Result<Fair, String> {
    let place = world.only::<Station>().ok_or("there is no station")?;
    let mut world = world.clone();
    let floors = world.refresh::<Floors>();
    let survey = floors.survey(place, &bases(), Traveller::default()).ok_or("no floor near a base")?;
    let wells = ROOMS.iter().map(|room| {
        let [x, z] = room.well;
        [0, 1].map(|base| floors.walk(&survey, place, base, Vec3::new(x, 0.0, z).wide()))
    });
    Ok(Fair { wells: wells.collect(), floors, place, survey, world })
}

impl Fair {
    pub fn told(&self) -> String {
        let mut text = self.survey.told(SMALL);
        for (room, [a, b]) in ROOMS.iter().zip(&self.wells) {
            let far = |far: &Option<f32>| far.map_or("no way".to_owned(), |far| format!("{far:.0} m"));
            let _ =
                writeln!(text, "{:>16}: {} from the wardens, {} from the brood", room.name, far(a), far(b));
        }
        for sight in self.floors.sights(&self.survey, &self.world, self.place, 2.0).iter().take(3) {
            let (at, way) = (sight.at, sight.way);
            let _ = writeln!(
                text,
                "sees {:.0} m from {:.0} {:.0} {:.0}, towards {:.1} {:.1}. All around it is {:.0} m",
                sight.longest, at.x, at.y, at.z, way.x, way.z, sight.usual
            );
        }
        text + "1 is nearer to the wardens, 2 to the brood, = as near to both, x nobody gets there\n"
            + &self.floors.drawn(&self.survey, self.place, 90)
    }
}
