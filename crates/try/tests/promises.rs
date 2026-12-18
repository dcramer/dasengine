//! Tests behind the promises in trust.toml, with the smallest game there can be: balls that glide about.

use das_client::{Camera, Controls, Page, Session, View};
use das_entity::{Entity, World};
use das_game::{Game, Shape};
use das_math::Vec3;
use das_place::Spot;
use das_render::{Item, Scene};
use das_server::{Account, Rules};
use das_try::Play;

das_entity::component! {
    pub struct Push {
        right: f32 = 0.0,
        ahead: f32 = 0.0,
    }
}

struct Balls;

impl Game for Balls {
    const NAME: &'static str = "Balls";
    type Input = Push;
    fn register(_: &mut World) {}
    fn act(world: &mut World, player: Entity, push: &Push, seconds: f32) {
        if let Some(mut spot) = world.get_mut::<Spot>(player) {
            spot.at += (Vec3::new(push.right, 0.0, -push.ahead).shortened_to(1.0) * (4.0 * seconds)).wide();
        }
    }
}

impl Rules for Balls {
    type Game = Self;
    fn start(_: &mut World) {}
    fn join(world: &mut World, _: Account) -> Entity {
        world.spawn((Spot::default(), Shape { rounding: 0.5, ..Shape::default() }))
    }
    fn tick(_: &mut World, _: f32) {}
}

/// The number is a name that it gives to two things in the picture. 0 is no name.
#[derive(Default)]
struct Sees(u64);

impl View for Sees {
    type Game = Balls;
    fn look(&mut self, _: &Controls, _: &World, _: Entity) {}
    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Push {
        Push { right: controls.axis("KeyD", "KeyA"), ahead: controls.axis("KeyW", "KeyS") }
    }
    fn camera(&self, session: &Session<Balls>, now: f64) -> Option<Camera> {
        Some(Camera { spot: session.shown(session.me, now)?, field_of_view: 1.0 })
    }
    fn show(&mut self, session: &Session<Balls>, _: f64, scene: &mut Scene, page: &mut Page) {
        scene.items.extend([1.0, 2.0].map(|x| Item { id: self.0, at: Vec3::X * x, ..Item::default() }));
        page.set("others", (session.world.view::<&Shape>().count() - 1).to_string());
    }
}

type GameOf = Play<Sees, Balls>;

#[test]
fn keys_move_the_player_and_others_see_it() {
    let mut game = GameOf::new(2);
    game.steps(60);
    let before = game.seats[0].spot().at;
    game.seats[0].hold(&["KeyW"]);
    game.steps(60);
    let me = game.seats[0].session.me;
    let moved = before.distance(game.seats[0].spot().at);
    assert!(moved > 3.0, "{moved}");
    game.seats[0].hold(&[]);
    game.steps(60);
    let there = game.seats[1].world().get::<Spot>(me).unwrap().at;
    assert!(there.distance(game.seats[0].spot().at) < 0.01);
    assert!(game.seats.iter().all(|seat| seat.scene.is_some() && seat.heard > 100));
    assert_eq!(game.seats[1].page.value("others"), "1");
}

#[test]
fn the_same_keys_give_the_same_game() {
    let run = || {
        let mut game = GameOf::new(1);
        game.steps(30);
        game.seats[0].hold(&["KeyW", "KeyD"]);
        game.steps(100);
        (game.seats[0].spot(), game.seats[0].heard)
    };
    assert_eq!(run(), run());
}

#[test]
#[should_panic(expected = "after 5 ticks still not: the moon is made of cheese")]
fn what_never_happens_is_reported() {
    GameOf::new(1).until("the moon is made of cheese", 5, |_| false);
}

#[test]
#[should_panic(expected = "two things have the same id 0x7")]
fn two_things_with_one_name_are_reported() {
    let mut game = GameOf::new(1);
    // Many without a name are fine.
    game.steps(30);
    game.seats[0].view.0 = 7;
    game.steps(1);
}
