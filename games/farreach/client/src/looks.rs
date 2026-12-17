//! Every model of the game, and how ships and rocks are drawn with them.

use das_client::{Loaded, Models};
use das_entity::{Entity, World};
use das_forces::Driven;
use das_machine_view::{MachineView, PartLook, plain_part};
use das_machines::{Arm, Machines, Part};
use das_math::{Quat, Vec3};
use das_place::Spot;
use das_render::{Body, Item, MeshId, Pack, Scene};
use farreach_shared::{Rock, kinds};
use std::collections::BTreeSet;

pub const CELL: f32 = 0.5;

pub struct Looks {
    view: MachineView,
    rocks: Vec<Loaded>,
    near: Vec<MeshId>,
    fittings: Pack,
}

fn load(models: &mut Models, name: &str, text: &str) -> Result<Loaded, String> {
    models.add(text).map_err(|problem| format!("models/{name}.model: {problem}"))
}

/// How hard an engine works, from 0 to 1.
pub fn throttle(world: &World, ship: Entity, part: &Part) -> f32 {
    let Some(driven) = world.get::<Driven>(ship) else { return 0.0 };
    let along = das_machines::turn(part.turn).forward().dot(driven.force);
    (along / 240_000.0).clamp(0.0, 1.0)
}

/// The rods of pistons, between their two ends.
pub fn arms(world: &World, ships: &[(Entity, Vec3, Quat)], scene: &mut Scene) {
    let of = |machine: Entity| ships.iter().find(|(ship, ..)| *ship == machine);
    for (arm, (own, spot)) in world.view::<(&Arm, &Spot)>() {
        let (Some((_, at, turn)), Some((_, head_at, head_turn))) = (of(spot.place), of(own.head)) else {
            continue;
        };
        let top = spot.at.narrow();
        let (from, to) = (*at + turn.turn(top), *head_at + head_turn.turn(top));
        let long = from.distance(to);
        if long > 0.02 {
            scene.items.push(Item {
                id: arm.to_bits(),
                at: (from + to) * 0.5,
                turn: *turn * spot.turn,
                size: Vec3::new(0.2, long, 0.2),
                rounding: 0.04,
                color: Vec3::new(0.75, 0.76, 0.78),
                roughness: 0.22,
                metal: 1.0,
                ..Item::default()
            });
        }
    }
}

impl Looks {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let mut view = MachineView::new(0);
        view.colors = kinds::COLORS.to_vec();
        let mut near = Vec::new();
        let (ship, hull) = (models.pack("ship"), models.pack("hull"));
        for (kind, number) in kinds::KINDS.iter().zip(1..) {
            let model = match number {
                kinds::ENGINE => Some(("engine", include_str!("../models/engine.model"))),
                kinds::HELM => Some(("helm", include_str!("../models/helm.model"))),
                kinds::LAMP => Some(("lamp", include_str!("../models/lamp.model"))),
                kinds::WING => Some(("wing", include_str!("../models/wing.model"))),
                kinds::WINDOW => Some(("window", include_str!("../models/window.model"))),
                _ => None,
            };
            let mesh = if let Some((name, text)) = model {
                load(models, name, text)?.mesh
            } else {
                let paint = das_render::MeshPoint {
                    color: kind.color,
                    roughness: kind.roughness,
                    metal: kind.metal,
                    material: kind.material,
                    ..Default::default()
                };
                let size = Vec3::from_array(kind.size.map(f32::from)) * CELL;
                models.add_mesh(&plain_part(size, kind.form, paint))
            };
            let (color, roughness, metal, painted) = (kind.color, kind.roughness, kind.metal, kind.painted);
            let glass = (number == kinds::WINDOW).then(|| {
                let pane = das_render::MeshPoint {
                    color: Vec3::new(0.55, 0.72, 0.70),
                    roughness: 0.06,
                    ..Default::default()
                };
                models.add_mesh(&plain_part(Vec3::new(0.9, 0.9, 0.05), kinds::KINDS[0].form, pane))
            });
            let pack = if model.is_some() { &ship } else { &hull };
            let worn = Some((pack.clone(), kind.name.to_owned()));
            view.add(number, PartLook { mesh, color, roughness, metal, painted, glass, worn });
            near.push(mesh);
        }
        let rocks = vec![
            load(models, "rock1", include_str!("../models/rock1.model"))?,
            load(models, "rock2", include_str!("../models/rock2.model"))?,
            load(models, "rock3", include_str!("../models/rock3.model"))?,
        ];
        Ok(Self { view, rocks, near, fittings: models.pack("fittings") })
    }

    pub fn mesh(&self, kind: u16) -> MeshId {
        self.near[usize::from(kind).saturating_sub(1).min(self.near.len() - 1)]
    }

    pub fn machines(
        &mut self,
        world: &World,
        machines: &Machines,
        ships: &[(Entity, Vec3, Quat)],
        scene: &mut Scene,
    ) {
        let glow = |ship: Entity, part: &Part| match part.kind {
            kinds::ENGINE => 0.05 + 0.95 * throttle(world, ship, part),
            _ => 1.0,
        };
        self.view.show(machines, ships.iter().copied(), &glow, scene);
    }

    /// Puts a better shape in the place of the plain boxes that are called `name`. They stand on their lower side, and
    /// the shape is `high` metres high.
    pub fn fit(&self, name: &str, high: f32, which: impl Iterator<Item = Entity>, scene: &mut Scene) {
        let which: BTreeSet<u64> = which.map(Entity::to_bits).collect();
        let Scene { items, bodies, .. } = scene;
        items.retain(|item| {
            // Until the shape has arrived, the box stays.
            let mesh = which.contains(&item.id).then(|| self.fittings.mesh(name, item.at.length())).flatten();
            let Some(mesh) = mesh else { return true };
            let size = item.size.y / high;
            bodies.push(Body {
                id: item.id,
                mesh,
                at: item.at - item.turn.turn(Vec3::Y * item.size.y * 0.5),
                turn: item.turn,
                scale: Vec3::new(size, size, size),
                ..Body::default()
            });
            false
        });
    }

    pub fn rock(&self, who: Entity, rock: &Rock, at: Vec3, turn: Quat, scene: &mut Scene) {
        let loaded = &self.rocks[rock.form as usize % self.rocks.len()];
        let radius = rock.radius;
        scene.bodies.push(Body {
            id: who.to_bits(),
            mesh: loaded.mesh,
            at,
            turn,
            scale: Vec3::new(radius, radius, radius),
            ..Body::default()
        });
    }
}
