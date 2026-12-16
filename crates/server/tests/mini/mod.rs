//! A tiny game for tests of single details, where a player simply moves by what they press.
use das_entity::{Entity, World, component};
use das_game::Game;
use das_math::{DVec3, Quat, Vec3};
use das_place::{Place, Spot, move_places};
use das_server::{Account, Rules};
component! {
    pub struct Mark: nearby { value: u32 = 0 }
}
pub struct Mini;
impl Game for Mini {
    const NAME: &'static str = "Mini";
    type Input = Push2;
    fn register(world: &mut World) {
        world.register::<Mark>();
    }
    fn act(world: &mut World, player: Entity, input: &Push2, _seconds: f32) {
        let Some(mut spot) = world.get::<Spot>(player).copied() else { return };
        spot.at.x += f64::from(input.x);
        spot.turn = (Quat::around(Vec3::Y, input.turn) * spot.turn).normalized();
        if input.enter != 0 {
            let to = world.view::<&Place>().map(|(e, _)| e).last().unwrap();
            if spot.place != to {
                spot = das_place::cross_over(world, &spot, Vec3::ZERO, to).0;
            }
        }
        *world.get_mut::<Spot>(player).unwrap() = spot;
    }
}
component! { pub struct Push2 { x: f32 = 0.0, turn: f32 = 0.0, enter: u32 = 0 } }
pub struct MiniRules;
impl Rules for MiniRules {
    type Game = Mini;
    fn start(world: &mut World) {
        world.spawn((
            Spot { at: DVec3::new(40.0, 0.0, 3.0), turn: Quat::around(Vec3::Y, 1.5), ..Spot::default() },
            Place::default(),
        ));
        world.spawn((Spot { at: DVec3::new(5.0, 0.0, 0.0), ..Spot::default() }, Mark::default()));
    }
    fn join(world: &mut World, _: Account) -> Entity {
        world.spawn((Spot::default(), Mark::default()))
    }
    fn tick(world: &mut World, seconds: f32) {
        for (who, (spot, mark)) in world.view::<(&Spot, &Mark)>() {
            let side = if spot.at.x > 6.0 { "right" } else { "left" };
            world.note(who, "side", || format!("is on the {side}, with {}", mark.value));
        }
        move_places(world, seconds);
    }
}
