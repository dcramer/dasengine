//! Tests behind the promises in trust.toml.

use das_bonuses::{Bonus, explain, give, how, take, tidy, value};
use das_entity::{Entity, World};

const SPEED: u16 = 0;
const ARMOUR: u16 = 1;

fn start() -> (World, Entity, [Entity; 4]) {
    let mut world = World::new();
    das_bonuses::register(&mut world);
    world.tick = 10;
    let who = world.spawn(());
    let things = [(); 4].map(|()| world.spawn(()));
    (world, who, things)
}

#[test]
fn bonuses_add_up_in_a_fixed_order() {
    let (mut world, who, [boots, mud, potion, helmet]) = start();
    let all = [
        Bonus { from: boots, amount: 1.0, ..Bonus::add(SPEED) },
        Bonus { from: potion, amount: 0.2, ..Bonus::share(SPEED) },
        Bonus { from: helmet, amount: 0.1, ..Bonus::share(SPEED) },
        Bonus { from: mud, amount: 0.5, ..Bonus::times(SPEED) },
        Bonus { from: helmet, amount: 5.0, ..Bonus::add(ARMOUR) },
    ];
    all.iter().for_each(|bonus| give(&mut world, who, *bonus));
    assert!((value(&world, who, SPEED, 4.0) - 3.25).abs() < 1e-6, "(4 + 1) x 1.3 x 0.5");
    let (mut other, who, _) = start();
    all.iter().rev().for_each(|bonus| give(&mut other, who, *bonus));
    assert_eq!(value(&other, who, SPEED, 4.0).to_bits(), value(&world, who, SPEED, 4.0).to_bits());
    give(&mut world, who, Bonus { from: mud, amount: 2.0, how: how::MOST, ..Bonus::add(SPEED) });
    assert_eq!(value(&world, who, SPEED, 4.0), 2.0);
    give(&mut world, who, Bonus { from: boots, amount: 2.5, how: how::LEAST, ..Bonus::add(SPEED) });
    assert_eq!((value(&world, who, SPEED, 4.0), value(&world, who, ARMOUR, 1.0)), (2.5, 6.0));
}

#[test]
fn a_bonus_ends_by_itself_and_leaves_nothing_behind() {
    let (mut world, who, [boots, _, potion, _]) = start();
    let drink = |world: &mut World| {
        let until = world.tick + 60;
        give(world, who, Bonus { from: potion, amount: 3.0, until, ..Bonus::add(SPEED) });
    };
    drink(&mut world);
    world.tick += 30;
    drink(&mut world);
    assert_eq!(value(&world, who, SPEED, 4.0), 7.0, "the same potion counts once");
    world.tick += 59;
    assert_eq!(value(&world, who, SPEED, 4.0), 7.0, "but it lasts longer");
    world.tick += 1;
    assert_eq!(value(&world, who, SPEED, 4.0), 4.0);
    tidy(&mut world);
    assert!(world.list::<Bonus>(who).is_empty());
    give(&mut world, who, Bonus { from: boots, amount: 1.0, ..Bonus::add(SPEED) });
    give(&mut world, who, Bonus { from: boots, amount: 1.0, ..Bonus::add(ARMOUR) });
    take(&mut world, who, boots);
    assert_eq!((value(&world, who, SPEED, 4.0), value(&world, who, ARMOUR, 0.0)), (4.0, 0.0));
    // Boots that are destroyed give nothing any more.
    give(&mut world, who, Bonus { from: boots, amount: 1.0, ..Bonus::add(SPEED) });
    world.despawn(boots);
    tidy(&mut world);
    assert_eq!(value(&world, who, SPEED, 4.0), 4.0);
}

#[test]
fn a_value_says_how_it_came_about() {
    let (mut world, who, [boots, mud, ..]) = start();
    give(&mut world, who, Bonus { from: mud, amount: 0.5, until: 130, ..Bonus::times(SPEED) });
    give(&mut world, who, Bonus { from: boots, amount: 1.0, ..Bonus::add(SPEED) });
    let name = |thing| if thing == mud { "mud".to_owned() } else { "boots".to_owned() };
    let text = explain(&world, who, SPEED, 4.0, 60.0, name);
    assert_eq!(text, "4 to begin with\n+1 from boots\nx0.5 from mud, for 2.0 s more\n= 2.5");
}

#[test]
fn strange_bonuses_are_harmless() {
    let (mut world, who, [boots, ..]) = start();
    give(&mut world, who, Bonus { from: boots, amount: f32::NAN, ..Bonus::add(SPEED) });
    give(&mut world, who, Bonus { from: boots, amount: -9.0, ..Bonus::share(SPEED) });
    give(&mut world, who, Bonus { from: boots, amount: 1.0, how: 77, ..Bonus::add(SPEED) });
    assert_eq!(value(&world, who, SPEED, 4.0), 0.0, "never less than nothing of it");
    for which in 0..2000 {
        give(
            &mut world,
            who,
            Bonus { from: boots, amount: 1.0, until: 5000 + which, which, ..Bonus::add(ARMOUR) },
        );
    }
    assert!(world.list::<Bonus>(who).len() <= 256, "it does not grow for ever");
    assert!(explain(&world, who, SPEED, 4.0, 0.0, |_| String::new()).contains("77 is no way"));
}
