//! Static finishes and the treeline beyond the playable yard.
use das_math::{Quat, Random, Vec3};
use das_plants::{Kind, Plant, Size};
use das_render::{
    Body, Copied, Copies, CopyKind, Item, Mesh, MeshId, MeshPoint, Packed, Scene, material, named,
};
use std::sync::Arc;
use telescope_shared::yard::{Finish, layout};

#[derive(Default)]
pub struct Yard {
    items: Vec<Item>,
    bodies: Vec<Body>,
    trees: Option<Copies>,
}

impl Yard {
    fn build(&mut self, scene: &mut Scene) {
        let mut random = Random::new(9);
        // Plant meshes carry twig coordinates and wind weights in the
        // instance format. The ordinary model pass draws the whole leaf card.
        let mut kinds = Vec::new();
        for (i, kind) in [Kind::Tree, Kind::Pine, Kind::Tree].into_iter().enumerate() {
            let plant = Plant { kind, leaf: 0.24, leaves: Vec3::new(0.16, 0.25, 0.17), ..Plant::default() };
            let shape = plant.grow(Size { tall: 8.0, trunk: 0.22 }, i as u32, 1);
            let mesh = MeshId::made(i as u32);
            let packed = Arc::new(shape.pack());
            kinds.push(CopyKind {
                levels: vec![(mesh, 180.)],
                reach: packed.reach,
                casts: true,
                sways: 0.3,
                ..CopyKind::default()
            });
            scene.meshes.push((mesh, Some(packed)));
        }
        let mut list = Vec::new();
        for i in 0..68 {
            let side = random.between(-23.0, 23.0);
            let far = random.between(18.0, 30.0);
            let at = match i % 4 {
                0 => Vec3::new(side, 0.0, far),
                1 => Vec3::new(side, 0.0, -far),
                2 => Vec3::new(far, 0.0, side),
                _ => Vec3::new(-far, 0.0, side),
            };
            // Leave a gap in the south-west above the observing pad.
            let height =
                if at.z > 0.0 && at.x < 0.0 { random.between(0.35, 0.62) } else { random.between(0.6, 1.5) };
            let turn = Quat::around(Vec3::Y, random.between(0.0, std::f32::consts::TAU));
            list.push(Copied::new(i % 3, at, turn, height, Vec3::new(1., 1., 1.)));
        }
        self.trees = Some(Copies {
            id: named("treeline", 0),
            at: Vec3::ZERO,
            turn: Quat::NONE,
            reach: 40.,
            kinds: Arc::new(kinds),
            list: Arc::new(list),
        });
        let gable = MeshId::made(3);
        scene.meshes.push((gable, Some(Arc::new(loft()))));
        for piece in layout().into_iter().flat_map(|solid| solid.pieces) {
            if let Finish::Gable = piece.finish {
                self.bodies.push(Body {
                    id: named("loft", self.bodies.len() as u64),
                    mesh: gable,
                    at: piece.at,
                    scale: piece.size,
                    turn: piece.turn,
                    ..Body::default()
                });
            } else {
                self.items.push(Item {
                    id: named("yard", self.items.len() as u64),
                    at: piece.at,
                    turn: piece.turn,
                    size: piece.size,
                    ..surface(piece.finish)
                });
            }
        }
    }

    pub fn draw(&mut self, scene: &mut Scene) {
        if self.items.is_empty() {
            self.build(scene);
        }
        let eye = scene.eye.at.narrow();
        if let Some(trees) = &self.trees {
            scene.copies.push(Copies { at: -eye, ..trees.clone() });
        }
        scene.items.extend(self.items.iter().map(|item| Item { at: item.at - eye, ..*item }));
        scene.bodies.extend(self.bodies.iter().map(|body| Body { at: body.at - eye, ..body.clone() }));
    }
}

// Keep boards sharp so the renderer can instance the cheap twelve-triangle box.
// Round only hardware, foam and the rubber edging seen at arm's length.
fn surface(finish: Finish) -> Item {
    use Finish::*;
    use material::*;
    let (material, color, roughness, metal, rounding, glow) = match finish {
        Grass => (GRASS, [0.19, 0.26, 0.21], 0.93, 0.0, 0.0, 0.0),
        Stone => (CONCRETE, [0.57, 0.55, 0.50], 0.86, 0.0, 0.0, 0.0),
        Flagstone => (PAVING, [0.49, 0.51, 0.54], 0.78, 0.0, 0.0, 0.0),
        Brick => (BRICK, [0.53, 0.33, 0.27], 0.88, 0.0, 0.0, 0.0),
        Cedar => (WOOD, [0.46, 0.32, 0.22], 0.79, 0.0, 0.0, 0.0),
        Oak => (WOOD, [0.37, 0.22, 0.14], 0.57, 0.0, 0.0, 0.0),
        Cream => (WOOD, [0.84, 0.76, 0.60], 0.56, 0.0, 0.0, 0.0),
        Pine => (WOOD, [0.68, 0.48, 0.29], 0.49, 0.0, 0.0, 0.0),
        Teal | Gable => (WOOD, [0.21, 0.41, 0.40], 0.62, 0.0, 0.0, 0.0),
        Slate => (WORN, [0.16, 0.21, 0.25], 0.55, 0.0, 0.0, 0.0),
        Iron => (BRUSHED, [0.14, 0.16, 0.17], 0.43, 0.58, 0.0, 0.0),
        Brass => (BRUSHED, [0.87, 0.56, 0.23], 0.32, 0.78, 0.003, 0.0),
        Steel => (BRUSHED, [0.59, 0.63, 0.65], 0.37, 0.72, 0.004, 0.0),
        Rubber => (RUBBER, [0.09, 0.11, 0.13], 0.82, 0.0, 0.012, 0.0),
        Foam => (CLOTH, [0.23, 0.25, 0.26], 0.95, 0.0, 0.008, 0.0),
        Pane => (PLAIN, [0.15, 0.23, 0.34], 0.08, 0.0, 0.0, 0.0),
        Curtain => (CLOTH, [0.96, 0.56, 0.27], 0.88, 0.0, 0.0, 0.85),
        Amber => (PLAIN, [1.0, 0.61, 0.28], 0.36, 0.0, 0.0, 4.0),
        Strip => (PLAIN, [0.84, 0.76, 0.60], 0.38, 0.0, 0.0, 2.0),
        Red => (PLAIN, [1.0, 0.13, 0.05], 0.38, 0.0, 0.0, 1.8),
    };
    let clear = if matches!(finish, Pane) { 0.64 } else { 0. };
    Item {
        material,
        color: Vec3::from_array(color),
        roughness,
        metal,
        rounding,
        glow,
        clear,
        ..Item::default()
    }
}

/// One unit triangular prism shared by the shed and house, ridge along X.
fn loft() -> Packed {
    let mut mesh = Mesh::default();
    let paint = surface(Finish::Gable);
    let mut face = |points: &[Vec3]| {
        let first = mesh.points.len() as u32;
        let facing = (points[1] - points[0]).cross(points[2] - points[0]).direction_or(Vec3::Y);
        for &at in points {
            mesh.points.push(MeshPoint {
                at,
                facing,
                color: paint.color,
                roughness: paint.roughness,
                material: paint.material,
                ..MeshPoint::default()
            });
        }
        for i in 2..points.len() as u32 {
            mesh.order.extend([first, first + i - 1, first + i]);
        }
    };
    let end = |x| [Vec3::new(x, -0.5, -0.5), Vec3::new(x, -0.5, 0.5), Vec3::new(x, 0.5, 0.0)];
    let [a, b, c] = end(-0.5);
    let [d, e, f] = end(0.5);
    face(&[a, b, c]);
    face(&[d, f, e]);
    face(&[a, d, e, b]);
    face(&[b, e, f, c]);
    face(&[c, f, d, a]);
    Packed::from(&mesh)
}
