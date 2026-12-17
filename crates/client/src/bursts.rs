//! Starts sparks, dust and splinters where something happens in the world. The graphics card does the rest.

use das_entity::World;
use das_math::Vec3;
use das_place::{Spot, gravity_at, seen_from};
use das_render::{Jet, STANDARD_SPECKS, Scene, SpeckKind};
use std::{collections::HashMap, sync::Arc};

/// Kinds of specks by name, and the bursts that start in the next picture.
///
/// Only for bursts. Something that goes on, such as the smoke of a chimney, is a [`Jet`] in the scene of every picture.
pub struct Bursts {
    kinds: Vec<Arc<SpeckKind>>,
    /// The same kinds in other colours, so that the renderer knows them again.
    painted: HashMap<(usize, [u8; 3]), Arc<SpeckKind>>,
    new: Vec<(Spot, Vec3, Arc<SpeckKind>, Burst)>,
    count: u64,
}

/// How one burst differs from what the text says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    /// Times as many, as fast and as far.
    pub power: f32,
    /// How fast the thing moves that bursts, along the axes of its place.
    pub moves: Vec3,
    /// Another colour, such as that of the ground which was hit.
    pub color: Option<Vec3>,
}

impl Default for Burst {
    fn default() -> Self {
        Self { power: 1.0, moves: Vec3::ZERO, color: None }
    }
}

/// Numbers for jets that no game is likely to use itself.
const OWN: u64 = 0xB << 60;
/// More than this in one picture is not seen by anybody.
const MOST: usize = 48;

impl Default for Bursts {
    fn default() -> Self {
        Self::read("").expect("a test reads the ready-made specks")
    }
}

impl Bursts {
    /// The ready-made kinds, and those in this text. One with the same name takes the place of the ready-made one.
    ///
    /// # Errors
    /// If a line means nothing. It says which.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut kinds = SpeckKind::read(text)?;
        let ready: Vec<_> = SpeckKind::read(STANDARD_SPECKS)?;
        for kind in ready {
            if kinds.iter().all(|own| own.name != kind.name) {
                kinds.push(kind);
            }
        }
        Ok(Self { kinds, painted: HashMap::new(), new: Vec::new(), count: 0 })
    }

    /// The kind with this name, for a [`Jet`] of your own.
    ///
    /// # Panics
    /// If there is none.
    pub fn kind(&self, name: &str) -> &Arc<SpeckKind> {
        &self.kinds[self.find(name)]
    }

    fn find(&self, name: &str) -> usize {
        self.kinds.iter().position(|kind| kind.name == name).unwrap_or_else(|| {
            let names: Vec<&str> = self.kinds.iter().map(|kind| kind.name.as_str()).collect();
            panic!("there are no specks called \"{name}\". There is {}", names.join(", "))
        })
    }

    /// Something bursts there. `way` is where most of it goes, along the axes of the place that `spot` is in.
    ///
    /// # Panics
    /// If no kind has this name.
    pub fn start(&mut self, name: &str, spot: Spot, way: Vec3, burst: Burst) {
        let number = self.find(name);
        if self.new.len() >= MOST {
            return;
        }
        let kind = match burst.color {
            None => self.kinds[number].clone(),
            Some(color) => {
                // Nobody sees smaller steps, and the renderer has room for a few dozen kinds.
                let steps = color.to_array().map(|part| (part.clamp(0.0, 1.0) * 15.0 + 0.5) as u8);
                let plain = &self.kinds[number];
                let paint = || {
                    let [r, g, b] = steps.map(|step| f32::from(step) / 15.0);
                    Arc::new(SpeckKind { color: [Vec3::new(r, g, b); 2], ..(**plain).clone() })
                };
                self.painted.entry((number, steps)).or_insert_with(paint).clone()
            }
        };
        self.new.push((spot, way, kind, burst));
    }

    /// Adds what has started since the last picture. Call it in `show`.
    pub fn show(&mut self, world: &World, eye: &Spot, scene: &mut Scene) {
        for (spot, way, kind, burst) in self.new.drain(..) {
            self.count += 1;
            // Only the turn from its place to ours counts for a way.
            let plain = Spot { turn: das_math::Quat::NONE, ..spot };
            let (at, turn) = seen_from(world, &plain, eye.place);
            scene.jets.push(Jet {
                id: OWN | self.count,
                kind,
                at: (at - eye.at).narrow(),
                way: turn.turn(way),
                moves: turn.turn(burst.moves),
                pull: turn.turn(gravity_at(world, spot.place, spot.at)),
                power: burst.power,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_entity::Entity;
    use das_math::{DVec3, Quat};
    use das_place::Place;
    use das_render::Eye;

    #[test]
    fn a_burst_in_a_turned_ship_goes_where_it_should() {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        let quarter = std::f32::consts::FRAC_PI_2;
        let turn = Quat::around(Vec3::Z, quarter);
        let down = Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() };
        let ship = world.spawn((Spot { at: DVec3::new(100.0, 0.0, 0.0), turn, place: Entity::NONE }, down));
        let mut bursts = Bursts::default();
        let there = Spot { at: DVec3::new(0.0, 2.0, 0.0), place: ship, ..Spot::default() };
        let red = Burst { color: Some(Vec3::X), power: 2.0, ..Burst::default() };
        bursts.start("splinters", there, Vec3::Y, red);
        bursts.start("splinters", there, Vec3::Y, red);
        let mut scene = Scene::empty(Eye { turn: Quat::NONE, field_of_view: 1.0, at: DVec3::ZERO });
        let eye = Spot { at: DVec3::new(90.0, 0.0, 0.0), ..Spot::default() };
        bursts.show(&world, &eye, &mut scene);
        // Up in the ship is to the left outside.
        let jet = &scene.jets[0];
        assert!(jet.at.distance(Vec3::new(8.0, 0.0, 0.0)) < 1e-3, "{jet:?}");
        assert!(jet.way.distance(-Vec3::X) < 1e-3 && jet.pull.distance(Vec3::X * 9.81) < 1e-3, "{jet:?}");
        assert!(jet.id != scene.jets[1].id && Arc::ptr_eq(&jet.kind, &scene.jets[1].kind));
        assert_eq!((jet.kind.color[0], jet.power), (Vec3::X, 2.0));
        // Each comes once.
        scene.jets.clear();
        bursts.show(&world, &eye, &mut scene);
        assert!(scene.jets.is_empty());
        assert!(Bursts::read("specks sparks\nburst 3").unwrap().kind("sparks").burst == 3.0);
    }
}
