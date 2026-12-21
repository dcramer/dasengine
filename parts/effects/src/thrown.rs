//! Our own grenades, arrows and spit, from the moment we let go. The server's real ones come later, by the way there and back, so
//! ours is drawn from the same numbers until the real one is gone.

use das_combat::{Fired, Projectile, path_of, weapon};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3, exp};
use das_physics::{Space, What, layer};
use das_place::{Spot, gravity_at};

/// Without a real one after so many seconds, the server did not agree that we threw.
const DOUBTED: f32 = 0.7;

struct Flies {
    weapon: u32,
    falls: f32,
    at: DVec3,
    velocity: Vec3,
    /// It leaves from the hand, but flies from the eye.
    aside: Vec3,
    place: Entity,
    age: f32,
    /// The server's own one, once we know it.
    real: Entity,
    /// It has hit something here, and waits for the server to say what.
    rests: bool,
}

#[derive(Default)]
pub struct Thrown {
    flying: Vec<Flies>,
}

impl Thrown {
    /// We fired. Weapons whose shots do not fly are left out.
    pub fn throw(&mut self, world: &World, eye: &Spot, hand: DVec3, fired: &Fired) {
        let Some(arm) = weapon(world, fired.weapon).filter(|arm| arm.speed > 0.0) else { return };
        self.flying.push(Flies {
            weapon: arm.number,
            falls: arm.falls,
            at: eye.at,
            velocity: path_of(&arm, fired, 0) * arm.speed,
            aside: (hand - eye.at).narrow(),
            place: eye.place,
            age: 0.0,
            real: Entity::NONE,
            rests: false,
        });
    }

    /// Whether this is a real one that ours stands for, so that it is not drawn twice.
    pub fn stands_for(&self, real: Entity) -> bool {
        self.flying.iter().any(|one| one.real == real)
    }

    /// In every picture. `me` is who we are.
    pub fn advance(&mut self, world: &World, space: Option<&Space>, me: Entity, seconds: f32) {
        // The oldest of ours belongs to the oldest of theirs.
        let mut theirs: Vec<(Entity, u32, f32)> = world
            .view::<&Projectile>()
            .filter(|(who, real)| real.by == me && !self.stands_for(*who))
            .map(|(who, real)| (who, real.weapon, real.flown))
            .collect();
        theirs.sort_by(|a, b| b.2.total_cmp(&a.2));
        for (who, number, _) in theirs {
            if let Some(one) = self.flying.iter_mut().find(|one| one.real.is_none() && one.weapon == number) {
                one.real = who;
            }
        }
        self.flying.retain_mut(|one| {
            one.age += seconds;
            if !one.rests {
                one.velocity += gravity_at(world, one.place, one.at) * (one.falls * seconds);
                let way = one.velocity * seconds;
                let from = Spot { at: one.at, place: one.place, ..Spot::default() };
                let what = What::layers(layer::SOLID | layer::BODY).but(me);
                let hit = space.and_then(|space| space.ray(world, &from, way, what));
                one.rests = hit.is_some();
                one.at += (way * hit.map_or(1.0, |hit| hit.part)).wide();
            }
            if one.real.is_none() { one.age < DOUBTED } else { world.is_alive(one.real) }
        });
    }

    /// The weapon, where it is and where it goes. Nothing for one that has hit something.
    pub fn seen(&self) -> impl Iterator<Item = (u64, u32, DVec3, Vec3)> + '_ {
        let moving = self.flying.iter().enumerate().filter(|(_, one)| !one.rests);
        moving.map(|(index, one)| {
            let id = if one.real.is_none() {
                das_render::named("thrown", index as u64)
            } else {
                one.real.to_bits()
            };
            (id, one.weapon, one.at + (one.aside * exp(-one.age * 9.0)).wide(), one.velocity)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_combat::Weapon;

    #[test]
    fn ours_flies_until_the_real_one_is_gone() {
        let mut world = World::new();
        world.register::<Spot>();
        das_combat::register(&mut world);
        world.spawn((Weapon { number: 7, speed: 20.0, ..Weapon::default() },));
        let me = world.spawn((Spot::default(),));
        let (mut thrown, eye) = (Thrown::default(), Spot::default());
        let fired = Fired { who: me, weapon: 7, ..Fired::default() };
        thrown.throw(&world, &eye, DVec3::ZERO, &fired);
        thrown.advance(&world, None, me, 0.1);
        let (_, _, at, _) = thrown.seen().next().expect("nothing flies");
        assert!((at.z + 2.0).abs() < 0.01, "it is at {at:?}");
        let real = world.spawn((Spot::default(), Projectile { weapon: 7, by: me, ..Projectile::default() }));
        for _ in 0..20 {
            thrown.advance(&world, None, me, 0.1);
        }
        assert!(thrown.stands_for(real) && thrown.seen().count() == 1);
        world.despawn(real);
        thrown.advance(&world, None, me, 0.1);
        assert_eq!(thrown.seen().count(), 0);
        // One that the server never made ends too.
        thrown.throw(&world, &eye, DVec3::ZERO, &fired);
        (0..8).for_each(|_| thrown.advance(&world, None, me, 0.1));
        assert_eq!(thrown.seen().count(), 0);
    }
}
