//! What the engine promises to a game about its players' inputs.

use das_entity::Entity;
use das_game::{read_input, write_input};
use das_math::{Quat, Random, Vec3};

das_entity::component! {
    /// One of every kind that an input may hold.
    pub struct Everything {
        target: Entity = Entity::NONE,
        push: Vec3 = Vec3::ZERO,
        aim: Quat = Quat::NONE,
        look: f32 = 0.0,
        step: i32 = 0,
        slot: u32 = 0,
        jump: bool = false,
        spare_a: u8 = 0,
        spare_b: u16 = 0,
        spare_c: u32 = 0,
    }
}

fn some_input(random: &mut Random) -> Everything {
    let mut part = || random.between(-3.0, 3.0);
    Everything {
        push: Vec3::new(part(), part(), part()),
        aim: Quat::around(Vec3::Y, part()),
        look: part(),
        step: part() as i32,
        slot: random.below(1000),
        jump: random.chance(0.5),
        ..Everything::default()
    }
}

#[test]
fn an_input_arrives_as_it_was_meant() {
    let mut random = Random::new(3);
    for _ in 0..2_000 {
        let meant = some_input(&mut random);
        let sent = write_input(&meant);
        let (browser, server): (Everything, Everything) =
            (read_input(&sent).unwrap(), read_input(&sent).unwrap());
        assert_eq!(browser, server);
        assert!(meant.push.distance(server.push) < 0.001);
        assert!(meant.aim.turn(Vec3::X).distance(server.aim.turn(Vec3::X)) < 0.004);
        let exact = |input: &Everything| (input.look.to_bits(), input.step, input.slot, input.jump);
        assert_eq!(exact(&meant), exact(&server));
    }
}

#[test]
fn damaged_inputs_are_refused_or_harmless() {
    let mut random = Random::new(4);
    let good = write_input(&Everything::default());
    assert!(read_input::<Everything>(&good[..good.len() - 1]).is_err());
    let long = [&good[..], &[0]].concat();
    assert_eq!(read_input::<Everything>(&long).unwrap_err(), "the input is too long");
    let looks_nowhere = write_input(&Everything { look: f32::NAN, ..Everything::default() });
    assert_eq!(read_input::<Everything>(&looks_nowhere).unwrap_err(), "look is not a number");

    let mut accepted = 0;
    for _ in 0..20_000 {
        let bytes: Vec<u8> = (0..random.below(40)).map(|_| random.below(256) as u8).collect();
        if let Ok(input) = read_input::<Everything>(&bytes) {
            accepted += 1;
            assert!(input.look.is_finite() && input.push.length().is_finite());
            assert!((input.aim.turn(Vec3::X).length() - 1.0).abs() < 1e-3, "{:?}", input.aim);
        }
    }
    assert!(accepted > 0, "nothing got through, so nothing was tested");
}
