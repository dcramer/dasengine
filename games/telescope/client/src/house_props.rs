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

/// Walking obstacles for the replacement furniture. The yard still owns
/// the desk, bed, nightstands and walls. Small objects share their support.
/// Keep the sink run, range, fridge and island separate to leave both aisles open.
#[allow(dead_code)]
pub fn room_colliders() -> Vec<Solid> {
    // Floor footprints in the same world frame as the GLBs, plus top height.
    let obstacle = |x0: f32, x1: f32, z0: f32, z1: f32, top: f32| Solid {
        middle: Vec3::new((x0 + x1) * 0.5, (0.36 + top) * 0.5, (z0 + z1) * 0.5),
        size: Vec3::new(x1 - x0, top - 0.36, z1 - z0),
        ..Solid::default()
    };
    vec![
        // Sofa, armchair, coffee table and planter.
        obstacle(-6.612, -4.587, -13.916, -12.999, 1.198),
        obstacle(-7.49, -6.56, -11.51, -10.57, 1.333),
        obstacle(-6.201, -4.998, -12.5, -11.9, 0.768),
        obstacle(-3.77, -3.39, -10.88, -10.5, 0.81),
        // Counter, range, refrigerator, island and two stools.
        obstacle(1.75, 6.238, -10.8, -10.162, 1.27),
        obstacle(5.57, 6.238, -12.975, -10.8, 1.32),
        obstacle(5.47, 6.238, -13.91, -12.975, 2.28),
        obstacle(3., 4.4, -12.84, -12.16, 1.27),
        obstacle(3.13, 3.47, -13.29, -12.95, 1.05),
        obstacle(3.93, 4.27, -13.29, -12.95, 1.05),
        // Bedroom planter.
        obstacle(-3.415, -2.965, -17.595, -17.145, 0.68),
        // Tub, vanity and toilet.
        obstacle(-2.12, 0.715, -17.81, -17.07, 0.94),
        obstacle(-2.139, -1.599, -16.12, -15.08, 1.312),
        obstacle(0.04, 0.735, -16.106, -15.694, 1.145),
        // Reading chair, low bookcase and planter.
        obstacle(4.93, 5.85, -15.43, -14.47, 1.471),
        obstacle(0.885, 1.205, -17.11, -16.09, 1.475),
        obstacle(1.637, 2.083, -17.603, -17.157, 0.68),
    ]
}
