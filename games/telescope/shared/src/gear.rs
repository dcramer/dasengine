//! The GLB joints and the boxes generated from the very same meshes.
use crate::{BEARING, EYEPIECE, FINDER, Rig, TUBE, sky::pointing};
use das_entity::World;
use das_math::{Quat, Vec3};
use das_physics::{Shapes, Solid};
use das_place::Spot;
use std::sync::LazyLock;

pub const NAMES: [&str; 5] = ["dob", "finder850", "e32", "dobBase", "dobBase_ra"];
/// Undo the glTF importer's change of forward at the model boundary only.
pub const IMPORT: Quat = Quat { x: 0.0, y: 1.0, z: 0.0, w: 0.0 };
pub const MOUNT: u32 = 1 << 8;
pub const PART: u32 = 1 << 9;
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| {
    Shapes::read(include_str!("../gear.solids"))
        .expect("reimport the five Dobsonian shapes with cargo das import")
});

#[derive(Default, Clone, Copy)]
pub struct Joint {
    pub at: Vec3,
    pub turn: Quat,
}

impl Joint {
    pub fn child(self, offset: Vec3, turn: Quat) -> Self {
        Self { at: self.at + self.turn.turn(offset), turn: self.turn * turn }
    }

    pub fn blend(self, other: Self, mix: f32) -> Self {
        Self { at: self.at.blend(other.at, mix), turn: self.turn.blend(other.turn, mix) }
    }
}

impl Rig {
    /// In the original glTF frames. dob_axis cancels the offset of dobBase_saddle.
    pub fn assembled(self) -> [Joint; 5] {
        let foot = Joint { at: BEARING - Vec3::Y * 0.705, turn: Quat::NONE };
        let rocker = Joint { turn: Quat::around(Vec3::Y, -self.az), ..foot };
        let bearing = Joint { at: BEARING, turn: pointing(self.az, self.alt) };
        let tube = bearing.child(-Vec3::Y * 0.118, Quat::NONE);
        let shoe = tube.child(
            Vec3::new(-0.0179326, 0.2366525, -0.33),
            Quat { x: 0.0, y: 0.0, z: 0.0749297, w: 0.9971888 }.normalized(),
        );
        let finder = shoe.child(Vec3::Y * 0.007, Quat::NONE);
        let plossl = tube.child(
            Vec3::new(0.17417, -0.0063415, -0.43),
            Quat { x: 0.0, y: 0.0, z: -0.8891106, w: 0.4576925 }.normalized(),
        );
        [tube, finder, plossl, foot, rocker]
    }

    pub fn resting(self) -> [Joint; 5] {
        let mut parts = self.assembled();
        let bench = [TUBE.y - 0.118, FINDER.y - 0.044, EYEPIECE.y - 0.026];
        for i in self.fitted as usize..3 {
            let mut at = [TUBE, FINDER, EYEPIECE][i];
            // The tube bears on the rings, above the lowest focuser knob.
            at.y = if i == 0 {
                bench[i]
            } else {
                bench[i] - SHAPES.bounds(NAMES[i]).expect("reimport missing gear bounds").0.y
            };
            parts[i] = Joint { at, turn: Quat::NONE };
        }
        parts
    }
}

pub fn prepare(world: &mut World) {
    let Some(base) = world.only::<Rig>() else { return };
    let Some(spot) = world.get::<Spot>(base) else { return };
    let place = spot.place;
    let rig = world.get_or_default::<Rig>(base);
    let mut solids = Vec::with_capacity(96);
    for (i, joint) in rig.resting().into_iter().enumerate() {
        if rig.in_hand() && i == rig.fitted as usize {
            continue;
        }
        let boxes = SHAPES
            .placed(NAMES[i], joint.at, joint.turn * IMPORT, 1.0)
            .expect("reimport missing Dobsonian colliders");
        let group = if i < 3 && i >= rig.fitted as usize { PART << i } else { MOUNT };
        solids.extend(boxes.into_iter().map(|mut s| {
            s.layers |= group;
            s
        }));
    }
    if world.list::<Solid>(place) != solids {
        world.list_set(place, &solids);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky::DEG;

    #[test]
    fn joint_chain_meets_the_bearing_and_all_five_imports_have_solids() {
        for name in NAMES {
            assert!(!SHAPES.placed(name, Vec3::ZERO, IMPORT, 1.0).unwrap().is_empty());
        }
        for az in [0., 213., 359.] {
            for alt in [-4., 17., 90.] {
                let rig = Rig { az: az * DEG, alt: alt * DEG, ..Rig::default() };
                let [tube, finder, lens, base, ..] = rig.assembled();
                assert!((base.at.y - 0.035).abs() < 1e-6);
                assert!(tube.child(Vec3::Y * 0.118, Quat::NONE).at.distance(BEARING) < 1e-6);
                let axis = pointing(rig.az, rig.alt).forward();
                assert!(finder.turn.forward().distance(axis) < 1e-6);
                assert!(tube.turn.forward().distance(axis) < 1e-6);
                assert!((lens.turn.up().dot(axis)).abs() < 1e-6);
            }
        }
    }
}
