//! Every model of the game, and how ships and rocks are drawn with them.

use das_client::{Loaded, Models};
use das_entity::{Entity, World};
use das_forces::Driven;
use das_machine_view::{MachineView, PartLook, plain_part};
use das_machines::{Machines, Part};
use das_math::{Quat, Vec3};
use das_render::{Body, MeshId, Scene};
use farreach_shared::{Rock, kinds};

pub const CELL: f32 = 0.5;

pub struct Looks {
    view: MachineView,
    rocks: Vec<Loaded>,
    near: Vec<MeshId>,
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

impl Looks {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let mut view = MachineView::new(0);
        view.colors = kinds::COLORS.to_vec();
        let mut near = Vec::new();
        for (kind, number) in kinds::KINDS.iter().zip(1..) {
            let model = match number {
                kinds::ENGINE => Some(("engine", include_str!("../models/engine.model"))),
                kinds::HELM => Some(("helm", include_str!("../models/helm.model"))),
                kinds::LAMP => Some(("lamp", include_str!("../models/lamp.model"))),
                kinds::WINDOW => Some(("window", include_str!("../models/window.model"))),
                _ => None,
            };
            let (mesh, far) = if let Some((name, text)) = model {
                let loaded = load(models, name, text)?;
                (loaded.mesh, loaded.far)
            } else {
                let paint = das_render::MeshPoint {
                    color: kind.color,
                    roughness: kind.roughness,
                    metal: kind.metal,
                    material: kind.material,
                    ..Default::default()
                };
                let size = Vec3::from_array(kind.size.map(f32::from)) * CELL;
                let mesh = models.add_mesh(&plain_part(size, kind.form, paint));
                (mesh, mesh)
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
            view.add(number, PartLook { near: mesh, far, color, roughness, metal, painted, glass });
            near.push(mesh);
        }
        let rocks = vec![
            load(models, "rock1", include_str!("../models/rock1.model"))?,
            load(models, "rock2", include_str!("../models/rock2.model"))?,
            load(models, "rock3", include_str!("../models/rock3.model"))?,
        ];
        Ok(Self { view, rocks, near })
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

    pub fn rock(&self, who: Entity, rock: &Rock, at: Vec3, turn: Quat, scene: &mut Scene) {
        let loaded = &self.rocks[rock.form as usize % self.rocks.len()];
        let radius = rock.radius;
        let mesh = if at.length() > radius * 14.0 { loaded.far } else { loaded.mesh };
        scene.bodies.push(Body {
            id: who.to_bits(),
            mesh,
            at,
            turn,
            scale: Vec3::new(radius, radius, radius),
            ..Body::default()
        });
    }
}
