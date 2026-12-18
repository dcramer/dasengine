//! Every model of the game, and how ships and rocks are drawn with them.

use das_client::{Loaded, Models};
use das_entity::{Entity, World};
use das_forces::{Driven, joint};
use das_machine_view::{MachineView, PartLook, plain_part};
use das_machines::{Arm, Machine, Machines, Part, Steering, Wheel, wheels_of};
use das_math::{Quat, Vec3};
use das_place::{Place, Spot, seen_from};
use das_render::{Body, Item, MeshId, Pack, Scene};
use farreach_shared::{FITTINGS, Fitting, Rock, fly, kinds};
use std::collections::BTreeSet;

pub const CELL: f32 = 0.5;

pub struct Looks {
    view: MachineView,
    rocks: Vec<Loaded>,
    near: Vec<MeshId>,
    fittings: Pack,
    stones: Pack,
    deck: Pack,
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

/// Metres from which an arm is heard, and how many at once.
const HEARD: f64 = 40.0;
const AT_ONCE: usize = 5;

/// The nearest arms that move: each with its speed as a part of its fastest, where it is, and whether it turns.
pub fn arms_at_work(world: &World, eye: &Spot) -> Vec<(Entity, f32, Spot, bool)> {
    let mut all = Vec::new();
    for (arm, (own, spot)) in world.view::<(&Arm, &Spot)>() {
        let (Some(base), Some(head)) = (world.get::<Place>(spot.place), world.get::<Place>(own.head)) else {
            continue;
        };
        let Some(outside) = world.get::<Spot>(spot.place) else { continue };
        let along = (outside.turn * spot.turn).up();
        let turns = own.moves == joint::HINGE;
        // Both have the same middle and turn together, so what is left is what the arm does.
        let moves = if turns { head.spin - base.spin } else { head.velocity - base.velocity };
        let speed = moves.dot(along).abs() / own.speed.max(0.01);
        let far = seen_from(world, spot, eye.place).0.distance(eye.at);
        if speed > 0.03 && far < HEARD {
            all.push((far, (arm, speed, *spot, turns)));
        }
    }
    all.sort_by(|(a, one), (b, other)| a.total_cmp(b).then(one.0.cmp(&other.0)));
    all.into_iter().take(AT_ONCE).map(|(_, arm)| arm).collect()
}

/// The nearest thing on wheels that is driven or rolls: which, where, and how fast its wheels turn, in metres a second.
pub fn motors(world: &World, eye: &Spot) -> Vec<(Entity, Spot, f32)> {
    let mut all = Vec::new();
    for (ship, (_, spot)) in world.view::<(&Machine, &Spot)>() {
        let far = seen_from(world, spot, eye.place).0.distance(eye.at);
        if far < 90.0 && fly::rolls(world, ship) {
            let wheels = wheels_of(world, ship);
            let fast = wheels.iter().map(|wheel| wheel.speed.abs()).fold(0.0, f32::max);
            let works = world.get::<Steering>(ship).map_or(0.0, |steering| steering.ahead.abs());
            if fast > 0.3 || works > 0.0 {
                all.push((far, (ship, *spot, fast)));
            }
        }
    }
    all.sort_by(|(a, one), (b, other)| a.total_cmp(b).then(one.0.cmp(&other.0)));
    all.into_iter().take(3).map(|(_, motor)| motor).collect()
}

impl Looks {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let mut view = MachineView::new(0);
        view.colors = kinds::COLORS.to_vec();
        let mut near = Vec::new();
        let (ship, hull, rooms) = (models.pack("ship"), models.pack("hull"), models.pack("rooms"));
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
            // Both kinds of wheel look the same.
            let wheel = kinds::wheel_kind(number).is_some();
            let pack = match number {
                kinds::DOOR | kinds::VENT => &rooms,
                _ if model.is_some() || wheel => &ship,
                _ => &hull,
            };
            let worn = Some((pack.clone(), if wheel { "wheel" } else { kind.name }.to_owned()));
            view.add(number, PartLook { mesh, color, roughness, metal, painted, glass, worn });
            near.push(mesh);
        }
        for size in [[4, 4, 1], [4, 2, 2], [4, 2, 1], [2, 2, 2], [4, 1, 1], [2, 2, 1], [2, 1, 1]] {
            let [wide, high, deep] = size;
            view.join(kinds::BLOCK, size, &hull, &format!("hull-{wide}{high}{deep}"));
        }
        // Into the wall beside it.
        view.slide(kinds::DOOR, Vec3::new(0.94, 0.0, 0.0));
        let rocks = vec![
            load(models, "rock1", include_str!("../models/rock1.model"))?,
            load(models, "rock2", include_str!("../models/rock2.model"))?,
            load(models, "rock3", include_str!("../models/rock3.model"))?,
        ];
        Ok(Self {
            view,
            rocks,
            near,
            fittings: models.pack("fittings"),
            stones: models.pack("rocks"),
            deck: models.pack("deck"),
        })
    }

    pub fn mesh(&self, kind: u16) -> MeshId {
        self.near[usize::from(kind).saturating_sub(1).min(self.near.len() - 1)]
    }

    /// All wheels of the last picture.
    pub fn wheels(&self) -> &[(Entity, Wheel)] {
        self.view.wheels()
    }

    pub fn machines(
        &mut self,
        world: &World,
        machines: &Machines,
        ships: &[(Entity, Vec3, Quat)],
        now: f64,
        scene: &mut Scene,
    ) {
        let glow = |ship: Entity, part: &Part| match part.kind {
            kinds::ENGINE => 0.05 + 0.95 * throttle(world, ship, part),
            _ => 1.0,
        };
        self.view.roll(world, now);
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

    /// Something that stands on a deck. Nothing is there to see until its model has arrived.
    pub fn fitting(&self, who: Entity, fitting: &Fitting, at: Vec3, turn: Quat, scene: &mut Scene) {
        let name = FITTINGS.get(fitting.kind as usize).map_or("", |(name, ..)| name);
        if let Some(mesh) = self.deck.mesh(name, at.length()) {
            scene.bodies.push(Body { id: who.to_bits(), mesh, at, turn, ..Body::default() });
        }
    }

    pub fn rock(&self, who: Entity, rock: &Rock, at: Vec3, turn: Quat, scene: &mut Scene) {
        let loaded = &self.rocks[rock.form as usize % self.rocks.len()];
        let radius = rock.radius;
        // They are about one metre in radius, so a large one is as good as closer by.
        let better = ["rock1", "rock2", "rock3"][rock.form as usize % 3];
        let mesh = self.stones.mesh(better, (at.length() - radius).max(0.5) / radius);
        scene.bodies.push(Body {
            id: who.to_bits(),
            mesh: mesh.unwrap_or(loaded.mesh),
            at,
            turn,
            scale: Vec3::new(radius, radius, radius),
            ..Body::default()
        });
    }
}
