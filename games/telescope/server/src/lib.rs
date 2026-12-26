//! One observing pad, one real order of assembly.
mod yard;

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Walker};
use das_physics::{Collider, Form, SKIN, Space, What, form, layer};
use das_place::{Place, Spot};
use das_server::{Account, Rules};
use telescope_shared::{Action, Aim, BEARING, Rig, SkyClock, Telescope, USE, gear, handling::*, sky::DEG};

pub struct TelescopeRules;

fn step_away(world: &mut World, rig: Rig) -> bool {
    // Q and a final slew can share a tick. Rebuild the boxes at the new pointing.
    gear::prepare(world);
    let space = world.refresh::<Space>();
    let feet = world.get_or_default::<Spot>(rig.observer);
    let what = What::layers(layer::SOLID | layer::BODY).but(rig.observer);
    let clear = |spot: Spot| {
        let middle = Spot { at: spot.at + (Vec3::Y * 0.9).wide(), ..spot };
        space.touching(world, Form::capsule(0.35, 1.8), &middle, 0., what).is_empty()
    };
    if clear(feet) {
        return true;
    }

    // Try the focuser side first, then the rest of the pad if it is crowded.
    let [tube, _, _, base, ..] = rig.assembled();
    let centre = base.at + Vec3::Y * SKIN;
    let right = tube.turn.right().along_plane(Vec3::Y);
    let mut choices = Vec::new();
    for angle in -18_i32..18 {
        let direction = Quat::around(Vec3::Y, angle as f32 * 10. * DEG).turn(right);
        for ring in 6..=20 {
            let at = centre + direction * (ring as f32 * 0.1);
            // The pad is 4.6 m square. Keep the entire footprint on it.
            if at.x.abs().max(at.z.abs()) <= 2.30 - 0.35 {
                let distance = (at - feet.at.narrow()).length_squared();
                choices.push((
                    angle.abs() >= 9,
                    distance,
                    Spot { at: at.wide(), turn: Quat::facing(-direction, Vec3::Y), ..feet },
                ));
            }
        }
    }
    choices.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    for (_, _, spot) in choices {
        if clear(spot) {
            world.insert(rig.observer, spot);
            return true;
        }
    }
    false
}

impl Rules for TelescopeRules {
    type Game = Telescope;

    fn start(world: &mut World) {
        let place = yard::build(world);
        let spot = Spot { at: BEARING.wide(), place, ..Spot::default() };
        world.spawn((spot, Rig::default(), SkyClock::default()));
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

    fn tick(world: &mut World, seconds: f32) {
        let Some(base) = world.only::<Rig>() else { return };
        let mut rig = world.get_or_default::<Rig>(base);
        let mut clock = world.get_or_default::<SkyClock>(base);
        clock.elapsed += if !rig.observer.is_none() { 1.0 } else { 12.0 } * seconds;
        let in_shed = world.view::<(&Spot, &Aim)>().any(|(_, (spot, _))| {
            let p = spot.at.narrow();
            p.x > 5.9 && p.x < 11.2 && p.z > -3.2 && p.z < 1.8
        });
        if in_shed && clock.shed_mode == 2 {
            clock.adapt = (clock.adapt - 0.25 * seconds).max(0.25);
        } else {
            clock.adapt = (clock.adapt + seconds / 60.0).min(1.0);
        }
        if !rig.observer.is_none() {
            let aim = world.get_or_default::<Aim>(rig.observer);
            rig.az = aim.az;
            rig.alt = aim.alt;
            if aim.view == 0 {
                world.insert(base, rig);
                if step_away(world, rig) {
                    rig.observer = Entity::NONE;
                } else {
                    // No safe exit yet. Stay at the finder until someone moves.
                    world.get_mut::<Aim>(rig.observer).unwrap().view = 1;
                }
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
                LIFT if rig.frame >= rig.duration() => {
                    if rig.fitted == 0 {
                        world.get_mut::<Legs>(rig.carrier).unwrap().walk = 2.0;
                    }
                    change(&mut rig, CARRY);
                }
                FIT if rig.frame >= rig.duration() => {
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
                        world.get_mut::<Walker>(player).unwrap().velocity = Vec3::ZERO;
                        let mut aim = world.get_mut::<Aim>(player).unwrap();
                        aim.view = 1;
                        aim.az = rig.az;
                        aim.alt = rig.alt;
                    }
                    Action::SwitchShed => {
                        clock.shed_mode = match clock.shed_mode {
                            2 => 1,
                            1 => 0,
                            _ => 2,
                        };
                        yard::set_shed_mode(world, clock.shed_mode);
                    }
                }
            }
        }
        world.insert(base, rig);
        world.insert(base, clock);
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
