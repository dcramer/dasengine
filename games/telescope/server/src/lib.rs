//! One observing pad, one real order of assembly.
mod yard;

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Walker};
use das_physics::{Collider, form, layer};
use das_place::{Place, Spot};
use das_server::{Account, Rules};
use telescope_shared::{Action, Aim, BEARING, Rig, Telescope, USE, handling::*, sky::DEG};

pub struct TelescopeRules;

impl Rules for TelescopeRules {
    type Game = Telescope;

    fn start(world: &mut World) {
        let place = yard::build(world);
        let spot = Spot { at: BEARING.wide(), place, ..Spot::default() };
        world.spawn((spot, Rig::default()));
    }

    fn join(world: &mut World, _: Account) -> Entity {
        let Some(place) = world.only::<Place>() else { return Entity::NONE };
        let spot = Spot { at: DVec3::new(2.8, 0.0, -0.7), turn: Quat::around(Vec3::Y, -90.0 * DEG), place };
        let legs = Legs { walk: 2.7, step: 0.15, ..Legs::default() };
        let body = Collider {
            size: Vec3::new(0.7, 1.8, 0.7),
            middle: Vec3::Y * 0.9,
            form: form::CAPSULE,
            layers: layer::BODY,
        };
        world.spawn((spot, Walker { pitch: -0.08, ..Walker::default() }, legs, body, Aim::default()))
    }

    fn tick(world: &mut World, _: f32) {
        let Some(base) = world.only::<Rig>() else { return };
        let mut rig = world.get_or_default::<Rig>(base);
        if !rig.observer.is_none() {
            let aim = world.get_or_default::<Aim>(rig.observer);
            rig.az = aim.az;
            rig.alt = aim.alt;
            if aim.view == 0 {
                rig.observer = Entity::NONE;
            }
        } else if rig.busy() {
            let change = |rig: &mut Rig, phase| {
                rig.phase = phase;
                rig.frame = 0;
            };
            rig.frame += 1;
            match rig.phase {
                APPROACH | OFFER if rig.approach(world).1 => {
                    let next = if rig.phase == APPROACH { LIFT } else { FIT };
                    change(&mut rig, next);
                }
                // A wall or another player blocked the stance. Give control back.
                APPROACH | OFFER if rig.frame >= 300 => {
                    if rig.phase == APPROACH {
                        rig.carrier = Entity::NONE;
                        change(&mut rig, FREE);
                    } else {
                        change(&mut rig, CARRY);
                    }
                }
                LIFT if rig.frame >= 2 * rig.duration() => {
                    if rig.fitted == 0 {
                        world.get_mut::<Legs>(rig.carrier).unwrap().walk = 2.0;
                    }
                    change(&mut rig, CARRY);
                }
                FIT if rig.frame >= 2 * rig.duration() => {
                    world.get_mut::<Legs>(rig.carrier).unwrap().walk = 2.7;
                    rig.carrier = Entity::NONE;
                    rig.fitted += 1;
                    change(&mut rig, FREE);
                }
                _ => {}
            }
        } else {
            let choice = world
                .view::<&Aim>()
                .filter(|(_, a)| a.pressed & USE != 0)
                .find_map(|(player, _)| rig.action(world, player).map(|action| (player, action)));
            if let Some((player, action)) = choice {
                match action {
                    Action::Lift => {
                        rig.carrier = player;
                        rig.phase = APPROACH;
                    }
                    Action::Fit => {
                        rig.phase = OFFER;
                    }
                    Action::Observe => {
                        rig.observer = player;
                        let mut aim = world.get_mut::<Aim>(player).unwrap();
                        aim.view = 1;
                        aim.az = rig.az;
                        aim.alt = rig.alt;
                    }
                }
            }
        }
        world.insert(base, rig);
    }

    fn leave(world: &mut World, player: Entity) {
        if let Some(base) = world.only::<Rig>() {
            let mut rig = world.get_mut::<Rig>(base).unwrap();
            if rig.carrier == player {
                rig.carrier = Entity::NONE;
                rig.phase = FREE;
                rig.frame = 0;
            }
            if rig.observer == player {
                rig.observer = Entity::NONE;
            }
        }
        world.despawn(player);
    }
}
