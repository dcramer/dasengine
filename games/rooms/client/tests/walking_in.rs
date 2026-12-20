//! Walks from the yard into the room that turns, stands in it, and walks out again, as a browser would.

use das_client::{Corrections, Session};
use das_math::DVec3;
use das_movement::Walker;
use das_physics::Collider;
use das_place::{Inside, Spot};
use das_server::{Host, OtherEnd, link};
use rooms_server::RoomsRules;
use rooms_shared::{Input, Rooms, button};
use std::collections::VecDeque;

/// Where one starts is up to chance, so one start proves little.
const STARTS: u32 = 20;

#[test]
fn stepping_into_a_turning_room_is_smooth() {
    for start in 0..STARTS {
        let mut host = Host::<RoomsRules>::new();
        // Nobody to bump into. What happens then is tested below.
        let others: Vec<_> = host.world.view::<&Walker>().map(|(who, _)| who).collect();
        for who in others {
            host.world.remove::<Collider>(who);
        }
        let corrections = walk_in_and_out(host, start);
        assert!(corrections.wrong * 100 <= corrections.checked, "start {start}: {corrections:?}");
        assert!(corrections.worst < 0.2, "start {start}: {corrections:?}");
    }
}

/// Where others go next is only known on the server, so a guess can be off after a bump. Seldom, and never so that one
/// is seen to jump, which every walk checks.
#[test]
fn bumping_into_others_is_hardly_noticed() {
    let (mut wrong, mut checked) = (0, 0);
    for start in 0..STARTS {
        let corrections = walk_in_and_out(Host::<RoomsRules>::new(), start);
        // Whoever is pushed in a door that swings past can be on the other side of its wall.
        assert!(corrections.worst < 1.0, "start {start}: {corrections:?}");
        (wrong, checked) = (wrong + corrections.wrong, checked + corrections.checked);
    }
    assert!(wrong * 100 <= checked * 2, "{wrong} of {checked} guesses were wrong");
}

fn walk_in_and_out(mut host: Host<RoomsRules>, start: u32) -> Corrections {
    let (server, OtherEnd { from, to }) = link();
    // When one comes decides where one starts.
    (0..start).for_each(|_| host.step());
    host.connect(server);
    let mut session = Session::<Rooms>::new();
    // 50 ms each way.
    let mut up: VecDeque<(u32, Vec<u8>)> = VecDeque::from([(0, session.hello())]);
    let mut down: VecDeque<(u32, Vec<u8>)> = VecDeque::new();
    let (mut visits, mut was_inside, mut last_seen) = (0, false, None);
    for tick in 0..60 * 40_u32 {
        host.step();
        let now = f64::from(tick) / 60.0;
        down.extend(from.try_iter().map(|message| (tick + 3, message)));
        while down.front().is_some_and(|(when, _)| *when <= tick) {
            let answer = session.receive(&down.pop_front().unwrap().1, now).unwrap();
            up.extend(answer.map(|answer| (tick + 3, answer)));
        }
        let message = session.act(now, |world, me| {
            let spot = world.get::<Spot>(me).unwrap();
            let ahead = spot.turn.forward();
            let yaw = das_math::atan2(-ahead.x, -ahead.z);
            // Head for the room. Pause inside, then leave through the nearest side, and come back.
            let inside = world.has::<Inside>(spot.place);
            let room = world.view::<&Inside>().next().unwrap().0;
            let home = das_place::seen_from(world, spot, room).0;
            let resting = inside && home.length() < 3.0 && tick % 600 < 400;
            // The doors are in the middle of each side. Line up with one first, as anyone would.
            let door = if home.x.abs() > home.z.abs() {
                DVec3::new(7.5_f64.copysign(home.x), 0.0, 0.0)
            } else {
                DVec3::new(0.0, 0.0, 7.5_f64.copysign(home.z))
            };
            let lined_up = home.x.abs().min(home.z.abs()) < 0.7;
            let leaves = inside && tick % 600 >= 400;
            let at = if lined_up && !leaves || inside && !leaves { DVec3::ZERO } else { door };
            let way = das_place::offset(world, spot, &Spot { at, place: room, ..Spot::default() });
            // Walk with the door as it swings past.
            let swing = das_place::between(world, room, spot.place).velocity_at(home);
            let to_room = way.shortened_to(1.0) * 2.5 + swing;
            let to_room = if inside { way } else { to_room };
            let wanted = das_math::atan2(-to_room.x, -to_room.z);
            // The door swings by almost as fast as one walks, so run, and no faster than it takes.
            let fastest = world.get_or_default::<das_movement::Legs>(me).run;
            let buttons = if inside { 0 } else { button::RUN };
            let ahead = match (resting, inside) {
                (true, _) => 0.0,
                (_, true) => 1.0,
                _ => (to_room.length() / fastest).min(1.0),
            };
            Input { ahead, look_left: wanted - yaw, buttons, ..Input::default() }
        });
        up.extend(message.map(|message| (tick + 3, message)));
        while up.front().is_some_and(|(when, _)| *when <= tick) {
            let _ = to.try_send(up.pop_front().unwrap().1);
        }
        let Some(shown) = session.shown(session.me, now) else { continue };
        let inside = session.world.has::<Inside>(shown.place);
        visits += u32::from(inside && !was_inside);
        was_inside = inside;
        // Seen from outside, there is never a jump.
        let outside = das_place::seen_from(&session.world, &shown, das_entity::Entity::NONE).0;
        if let Some(last) = last_seen.replace(outside) {
            let step = outside.distance(last);
            assert!(step < 0.35, "jumped {step} m in one picture at {now} s");
        }
    }
    let corrections = session.corrections;
    assert!(visits >= 5, "got in only {visits} times");
    println!("{visits} visits, {corrections:?}");
    corrections
}
