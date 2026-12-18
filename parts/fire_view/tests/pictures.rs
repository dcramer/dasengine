//! What a picture of a fire has in it.

use das_entity::{Entity, World};
use das_fire::{Burns, Fuel, ignite};
use das_fire_view::{Outside, show};
use das_math::{DVec3, Quat, Vec3};
use das_place::{Place, Spot};
use das_render::{Eye, PuffKind, Scene};

struct Meadow;

impl Burns for Meadow {
    fn fuel(&self, _: &World, _: Entity, at: DVec3) -> Option<Fuel> {
        (0.0..1.0).contains(&at.y).then_some(Fuel { seconds: 20.0, catches: 8.0, hot: 1.0, kind: 1 })
    }
}

fn picture(reach: f32, away: f64, seconds: f64) -> (Scene, usize) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_fire::register(&mut world);
    let place = world.spawn((Spot::default(), Place::default()));
    ignite(&mut world, &Meadow, place, DVec3::new(0.5, 0.5, 0.5), reach);
    let (mut scene, eye) = (
        Scene::empty(Eye { turn: Quat::NONE, field_of_view: 1.2, at: DVec3::ZERO }),
        (DVec3::new(0.0, 1.7, away), Quat::NONE),
    );
    let air = Outside { up: Vec3::Y, wind: Vec3::new(3.0, 0.0, 0.0) };
    let burning = show(&world, place, eye, seconds, 1.0 / 60.0, &air, &mut scene);
    (scene, burning.len())
}

#[test]
fn a_fire_has_flames_smoke_light_and_black_ground() {
    let (scene, burning) = picture(3.0, 10.0, 6.0);
    let flames: Vec<_> = scene.puffs.iter().filter(|puff| puff.kind == PuffKind::Flame).collect();
    assert!(flames.len() > 40 && burning > 0 && !scene.lights.is_empty() && scene.marks.len() > 20);
    assert!(scene.puffs.iter().any(|puff| puff.kind == PuffKind::Smoke));
    for flame in flames {
        assert!(flame.way.y > 0.3 && flame.way.x > 0.0, "it leans with the wind: {:?}", flame.way);
        assert!((flame.at - flame.way * 0.5).y < -1.0, "it stands on the ground");
    }
    let (scene, burning) = picture(3.0, 10.0, 60.0);
    assert!(scene.puffs.is_empty() && burning == 0 && scene.lights.is_empty(), "it is burnt");
    assert!(scene.marks.len() > 20, "and black");
}

#[test]
fn a_large_fire_costs_no_more_than_it_may() {
    for away in [0.0, 60.0] {
        let (scene, _) = picture(30.0, away, 6.0);
        assert!(scene.puffs.len() < 700 && scene.lights.len() <= 10 && scene.marks.len() <= 500);
        assert!(scene.puffs.len() > 200);
    }
}
