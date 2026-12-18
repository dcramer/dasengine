//! Watches the square as a browser would, only without a page and a graphics card.

use das_math::DVec3;
use das_place::Spot;
use das_try::Play;
use square_client::SquareView;
use square_server::{SquareRules, people::Stroller};
use square_shared::Person;

#[test]
fn the_square_is_busy_and_nobody_leaves_it() {
    let mut game = Play::<SquareView, SquareRules>::new(1);
    let where_all = |game: &Play<SquareView, SquareRules>| -> Vec<DVec3> {
        game.host.world.view::<(&Stroller, &Spot)>().map(|(_, (_, spot))| spot.at).collect()
    };
    game.steps(60 * 15);
    let before = where_all(&game);
    game.steps(60 * 10);
    let after = where_all(&game);
    assert_eq!((before.len(), after.len()), (250, 250));
    let moved = before.iter().zip(&after).filter(|(a, b)| a.distance(**b) > 1.0).count();
    let strays = after.iter().filter(|at| at.x.abs() > 34.0 || at.z.abs() > 25.0 || at.y.abs() > 0.5).count();
    let pairs = (0..after.len()).flat_map(|a| (a + 1..after.len()).map(move |b| (a, b)));
    let bumps = pairs.filter(|(a, b)| after[*a].distance(after[*b]) < 0.5).count();
    println!("{moved} of 250 moved on, {strays} left the square, {bumps} pairs stand in one place");
    assert!(moved > 100 && strays == 0 && bumps < 8);
    // Twenty-five seconds are enough for the shops, and two minutes for the clock.
    game.steps(60 * 100);
    let heard = game.seats[0].page.heard();
    println!("{heard:?}");
    for name in ["bell", "cups", "step", "fountain", "crowd"] {
        assert!(heard.get(name).is_some_and(|loud| *loud > 0.0), "nobody heard {name}");
    }
    let shown = game.seats[0].world().view::<&Person>().count();
    assert!(shown > 240, "the browser knows {shown} of 251");
}
