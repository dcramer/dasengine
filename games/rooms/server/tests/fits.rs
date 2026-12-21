//! Every box in the yard stands on the ground, and none is in another. See `rooms.fits`.

use das_math::Vec3;
use das_physics::Collider;
use das_place::Spot;
use das_placing::{FitRules, Here, Thing, told};
use das_server::Host;
use rooms_server::RoomsRules;

#[test]
fn everything_in_the_yard_fits_where_it_is() {
    let host = Host::<RoomsRules>::new();
    let rules = FitRules::read(include_str!("../rooms.fits")).unwrap();
    let all: Vec<(Spot, Vec3)> =
        host.world.view::<(&Spot, &Collider)>().map(|(_, (spot, collider))| (*spot, collider.size)).collect();
    // The ground is by far the largest. Everything of the yard is in the same place as it.
    let ground = all.iter().max_by(|a, b| a.1.x.total_cmp(&b.1.x)).unwrap().0.place;
    let boxes: Vec<_> = all.iter().filter(|(spot, _)| spot.place == ground).collect();
    let mine = |size: Vec3| size.x == size.y && size.x == size.z && size.x < 2.3;
    let things: Vec<Thing> = (boxes.iter())
        .filter(|(_, size)| mine(*size))
        .map(|(spot, size)| Thing {
            name: "box",
            at: spot.at.narrow() - Vec3::Y * (size.y * 0.5),
            turn: spot.turn,
            size: *size,
        })
        .collect();
    assert!(things.len() >= 12, "only {} boxes", things.len());
    let wrong = rules.check(&things, |thing, at| {
        let own = things[thing].at + Vec3::Y * (things[thing].size.y * 0.5);
        let is_in = |(spot, size): &&&(Spot, Vec3)| {
            let off = spot.turn.inverse().turn(at - spot.at.narrow());
            off.x.abs() < size.x * 0.5 && off.y.abs() < size.y * 0.5 && off.z.abs() < size.z * 0.5
        };
        let other = boxes.iter().filter(|(spot, _)| spot.at.narrow().distance(own) > 0.01).find(is_in);
        if other.is_some() { Here::Solid } else { Here::Air }
    });
    assert!(wrong.is_empty(), "\n{}", told(&wrong));
}
