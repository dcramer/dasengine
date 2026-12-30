//! What people see of the game before it runs is called as it is inside.

use das_game::Game;

#[test]
fn the_package_has_the_name_of_the_game() {
    let title = format!("title = \"{}\"\n", <telescope_shared::Telescope as Game>::NAME);
    assert!(include_str!("../Cargo.toml").contains(&title), "{title}");
}
