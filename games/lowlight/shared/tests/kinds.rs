//! The texts of Lowlight.

use lowlight_shared::kinds::{ARMS, BODIES, BUILDINGS, KINDS, arm};

#[test]
fn every_weapon_that_somebody_holds_is_in_the_text() {
    let kinds = KINDS.as_ref().unwrap_or_else(|wrong| panic!("{wrong}"));
    assert!(kinds.names().count() > ARMS.len(), "some are only there to build on");
    for (i, one) in ARMS.iter().enumerate() {
        assert!(ARMS[..i].iter().all(|other| other.weapon.number != one.weapon.number), "{} twice", one.name);
    }
    let held = BODIES.iter().flat_map(|body| body.weapons).chain(BUILDINGS.iter().map(|plan| plan.weapon));
    for number in held.filter(|number| *number > 0) {
        assert!(arm(number).is_some(), "somebody holds weapon {number}, and arms.kinds has none");
    }
    assert_eq!(
        kinds.why("shotgun.Price.points").unwrap().split(',').next(),
        Some("shotgun.Price.points is 20")
    );
}
