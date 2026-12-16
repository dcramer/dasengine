use das_math::{DVec3, Quat, Random, Vec3};

fn close(a: Vec3, b: Vec3) -> bool {
    a.distance(b) < 1e-5
}

fn any_direction(random: &mut Random) -> Vec3 {
    let mut part = || random.between(-1.0, 1.0);
    Vec3::new(part(), part(), part()).direction_or(Vec3::Y)
}

#[test]
fn turning_follows_the_right_hand() {
    let quarter = std::f32::consts::FRAC_PI_2;
    assert!(close(Quat::around(Vec3::Y, quarter).turn(Vec3::X), -Vec3::Z));
    assert!(close(Quat::around(Vec3::X, quarter).turn(Vec3::Y), Vec3::Z));
    assert!(close(Quat::NONE.forward(), -Vec3::Z));
}

#[test]
fn rotations_agree_with_each_other() {
    let mut random = Random::new(7);
    for _ in 0..20_000 {
        let (from, to, up) =
            (any_direction(&mut random), any_direction(&mut random), any_direction(&mut random));
        let turn = Quat::between(from, to);
        assert!(close(turn.turn(from), to), "{from:?} to {to:?}");
        assert!(close(turn.inverse().turn(turn.turn(up)), up));
        assert!(close((turn * turn).turn(up), turn.turn(turn.turn(up))));
        if from.cross(up).length() > 0.05 {
            let facing = Quat::facing(from, up);
            assert!(close(facing.forward(), from) && facing.up().dot(up) > 0.0);
        }
        assert!(close(turn.blend(Quat::NONE, 0.0).turn(up), turn.turn(up)));
        assert!(Quat::NONE.blend(turn, 0.5).angle_to(turn) - Quat::NONE.angle_to(turn) * 0.5 < 2e-3);
    }
    let opposite = Quat::between(Vec3::Y, -Vec3::Y);
    assert!(close(opposite.turn(Vec3::Y), -Vec3::Y));
}

#[test]
fn far_positions_survive_a_turn_and_back() {
    // 100,000 km out, there and back, must lose less than a tenth of a millimetre.
    let far = DVec3::new(1e8, -3e7, 5e7);
    let turn = Quat::around(Vec3::new(0.6, 0.8, 0.0), 1.234);
    assert!(turn.inverse().turn_wide(turn.turn_wide(far)).distance(far) < 1e-4);
}

#[test]
fn random_numbers_repeat_and_spread() {
    let mut first = Random::new(1);
    let mut again = Random::new(1);
    let mut counts = [0_u32; 10];
    for _ in 0..100_000 {
        assert_eq!(first.next_u64(), again.next_u64());
        counts[first.below(10) as usize] += 1;
        again.below(10);
    }
    assert!(counts.iter().all(|count| (9_500..10_500).contains(count)), "{counts:?}");
    assert_eq!(Random::new(3).below(0), 0);
    assert_ne!(Random::for_each_of(1, 2, 3).next_u64(), Random::for_each_of(1, 3, 2).next_u64());
}
