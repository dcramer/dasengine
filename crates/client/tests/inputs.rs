//! The browser and the server must act on the same inputs, to the last bit.

use das_client::Session;
use das_entity::{Entity, World, component};
use das_game::{Game, read_input};
use das_math::{Quat, Random, Vec3};
use das_net::FromPlayer;
use das_place::Spot;
use das_server::{Account, Host, Rules, link};

component! {
    pub struct Input {
        aim: Quat = Quat::NONE,
    }
    pub struct Aim: nearby predicted {
        last: Quat = Quat::NONE,
    }
}

struct Aimers;

impl Game for Aimers {
    const NAME: &'static str = "Aimers";
    type Input = Input;
    fn register(world: &mut World) {
        world.register::<Aim>();
    }
    fn act(world: &mut World, player: Entity, input: &Input, _: f32) {
        if let Some(mut aim) = world.get_mut::<Aim>(player) {
            aim.last = input.aim;
        }
    }
}

impl Rules for Aimers {
    type Game = Self;
    fn start(_: &mut World) {}
    fn join(world: &mut World, _: Account) -> Entity {
        world.spawn((Spot::default(), Aim::default()))
    }
    fn tick(_: &mut World, _: f32) {}
}

#[test]
fn what_is_sent_is_what_was_acted_on() {
    let (server, end) = link();
    let mut host = Host::<Aimers>::new();
    host.connect(server);
    let mut session = Session::<Aimers>::new();
    end.to.send(session.hello()).unwrap();
    let (mut random, mut compared) = (Random::new(8), 0);
    let bits = |q: Quat| q.to_array().map(f32::to_bits);
    for picture in 0..600 {
        let now = f64::from(picture) / 60.0;
        host.step();
        for message in end.from.try_iter() {
            if let Some(answer) = session.receive(&message, now).unwrap() {
                end.to.send(answer).unwrap();
            }
        }
        // Quarter turns, where two parts of the rotation are equally large. Rounding is least stable there.
        let quarter = Quat::around(Vec3::Y, std::f32::consts::FRAC_PI_2);
        let aim = quarter * Quat::around(Vec3::X, random.between(-0.01, 0.01));
        let Some(message) = session.act(now, |_, _| Input { aim }) else { continue };
        let Ok(FromPlayer::Inputs { inputs, .. }) = FromPlayer::from_bytes(&message) else { panic!() };
        let sent: Input = read_input(inputs.last().unwrap()).unwrap();
        let acted = session.world.get::<Aim>(session.me).unwrap().last;
        assert_eq!(bits(sent.aim), bits(acted), "picture {picture}");
        compared += 1;
        end.to.send(message).unwrap();
    }
    assert!(compared > 400, "{compared}");
}
