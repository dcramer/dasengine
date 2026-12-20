//! The turning room goes dark now and then, or a door of it is stuck, and it always gets better.

use das_doors::Door;
use das_game::Lamp;
use das_server::Host;
use rooms_server::RoomsRules;

#[test]
fn what_breaks_in_the_turning_room_works_again() {
    let mut host = Host::<RoomsRules>::new();
    let (mut dark, mut stuck, mut fine) = (0, 0, 0);
    for _ in 0..60 * 900 {
        host.step();
        let out = host.world.view::<&Lamp>().filter(|(_, lamp)| lamp.strength == 0.0).count();
        let shut = host.world.view::<&Door>().filter(|(_, door)| door.locked).count();
        assert!(out + shut <= 1, "too much at once");
        (dark, stuck, fine) = (dark + out, stuck + shut, fine + usize::from(out + shut == 0));
    }
    assert!(dark > 600 && stuck > 600 && fine > 60 * 500, "{dark} dark, {stuck} stuck, {fine} fine");
}
