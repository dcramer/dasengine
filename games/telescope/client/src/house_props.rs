//! Stationary house furnishings. All meshes share the yard's world origin.
use das_client::Models;
use das_math::Vec3;
use das_physics::Solid;
use das_render::{Body, Pack, Scene, named};
use telescope_shared::gear::IMPORT;

const BATCHES: [&str; 12] = [
    "living",
    "kitchen",
    "bedroom",
    "bathroom",
    "den",
    "lenses",
    "frames",
    "poster_saturn",
    "poster_mars",
    "poster_europa",
    "poster_luna",
    "poster_titan",
];

#[derive(Default)]
pub struct HouseProps {
    pack: Pack,
}

impl HouseProps {
    pub fn load(&mut self, models: &mut Models) {
        self.pack = models.pack("house_props");
        self.pack.ask_all();
    }

    pub fn draw(&mut self, scene: &mut Scene) {
        // Keep every room sharp indoors. Outside, measure from the nearest
        // wall because all of the meshes share the distant yard origin.
        let eye = scene.eye.at.narrow();
        let nearest = eye.max(Vec3::new(-8., 0.36, -18.)).min(Vec3::new(6.4, 3.08, -10.));
        let distance = eye.distance(nearest);
        for (index, name) in BATCHES.into_iter().enumerate() {
            let Some(mesh) = self.pack.mesh(name, distance) else { continue };
            scene.bodies.push(Body {
                id: named("house_props", index as u64),
                mesh,
                at: -eye,
                turn: IMPORT,
                casts: name != "lenses" && !name.starts_with("poster_"),
                clear: if name == "lenses" { 0.84 } else { 0. },
                ..Body::default()
            });
        }
    }
}

/// Walking obstacles for the replacement furniture in `house_props.pack`.
#[allow(dead_code)]
pub fn room_colliders() -> Vec<Solid> {
    telescope_shared::yard::house_prop_solids()
}
