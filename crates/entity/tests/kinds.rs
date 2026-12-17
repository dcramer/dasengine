//! Kinds of things from a text, each built on another.

use das_entity::{Component, Entity, Kinds, World};
use das_math::Vec3;

das_entity::component! {
    pub struct Weapon {
        damage: f32 = 10.0,
        rounds: u32 = 0,
        automatic: bool = true,
        spare: u8 = 0,
        kicks: u16 = 0,
    }
    pub struct Price { ore: f32 = 5.0 }
    pub struct Form { size: Vec3 = Vec3::new(1.0, 1.0, 1.0) }
    pub struct Holds { what: Entity = Entity::NONE }
}

const TEXT: &str = "\
// Everything that shoots.
kind gun
  Weapon damage 12 kicks 3

kind rifle from gun \"A rifle\"
  Weapon rounds 50
  Price ore 20          // what it was before the war
  Form size 0.1,0.2,0.9
kind toy from rifle \"Toy\"
  Weapon damage 0 automatic false
  without Price
";

fn read(text: &str) -> Result<Kinds, String> {
    Kinds::read(&[Weapon::INFO, Price::INFO, Form::INFO, Holds::INFO], "arms.kinds", text)
}

#[test]
fn a_kind_has_what_it_builds_on_and_its_own() {
    let kinds = read(TEXT).unwrap();
    assert_eq!(kinds.names().collect::<Vec<_>>(), ["gun", "rifle", "toy"]);
    assert_eq!([kinds.title("gun"), kinds.title("rifle"), kinds.title("nothing")], ["gun", "A rifle", ""]);
    let rifle = Weapon { damage: 12.0, rounds: 50, kicks: 3, ..Weapon::default() };
    assert_eq!(kinds.get("rifle"), Some(rifle));
    assert_eq!(kinds.get("toy"), Some(Weapon { damage: 0.0, automatic: false, ..rifle }));
    // The one below changed nothing above.
    assert_eq!(kinds.get("gun"), Some(Weapon { rounds: 0, ..rifle }));
    assert_eq!(kinds.get::<Price>("gun"), None);
    assert_eq!(kinds.get("rifle"), Some(Price { ore: 20.0 }));
    assert_eq!(kinds.get::<Price>("toy"), None);
    assert_eq!(kinds.get("toy"), Some(Form { size: Vec3::new(0.1, 0.2, 0.9) }));
}

#[test]
fn an_entity_becomes_one() {
    let kinds = read(TEXT).unwrap();
    let mut world = World::new();
    world.register::<Weapon>();
    world.register::<Form>();
    let thing = world.spawn((Weapon { rounds: 7, ..Weapon::default() },));
    kinds.put(&mut world, thing, "toy").unwrap();
    assert_eq!(world.get::<Weapon>(thing).copied(), kinds.get("toy"));
    assert_eq!(world.get::<Form>(thing).copied(), kinds.get("toy"));
    // It says what is missing.
    let wrong = kinds.put(&mut world, thing, "rifle").unwrap_err();
    assert!(wrong.contains("no component called Price"), "{wrong}");
    let wrong = kinds.put(&mut world, thing, "rifel").unwrap_err();
    assert_eq!(wrong, "arms.kinds has no kind rifel. It has: rifle, gun, toy");
    world.despawn(thing);
    assert!(kinds.put(&mut world, thing, "toy").unwrap_err().contains("does not exist"));
}

#[test]
fn every_value_says_where_it_comes_from() {
    let kinds = read(TEXT).unwrap();
    let why = |path: &str| kinds.why(path).unwrap_or_else(|wrong| format!("wrong: {wrong}"));
    assert_eq!(why("toy.Weapon.damage"), "toy.Weapon.damage is 0, arms.kinds line 10");
    assert_eq!(why("toy.Weapon.kicks"), "toy.Weapon.kicks is 3, from gun, arms.kinds line 3");
    assert_eq!(why("gun.Weapon.rounds"), "gun.Weapon.rounds is 0, as every Weapon begins");
    let all = why("rifle");
    assert!(all.starts_with("rifle from gun \"A rifle\", arms.kinds line 5\n"), "{all}");
    assert!(all.contains("rifle.Price.ore is 20, arms.kinds line 7"), "{all}");
    assert_eq!(why("toy.Price"), "wrong: toy has no Price. It has: Weapon, Form");
    assert_eq!(why("toy.Form.sise"), "wrong: Form has no field sise. It has: size");
}

#[test]
fn a_wrong_text_says_where_and_what_would_do() {
    for (text, wanted) in [
        ("Weapon damage 3", "line 1: begin with a line such as: kind rifle"),
        ("kind a\n Wepon damage 3", "line 2: there is no component Wepon here. There is: Weapon"),
        ("kind a\n Weapon damge 3", "line 2: Weapon has no field damge. It has: damage"),
        ("kind a\n Weapon damage", "line 2: damage needs a value after it, a f32"),
        ("kind a\n Weapon damage much", "line 2: damage: \"much\" is not a number"),
        ("kind a\n Weapon damage inf", "damage: inf is not allowed"),
        ("kind a\n Weapon kicks 70000", "kicks: 70000 does not fit"),
        ("kind a\n Weapon automatic yes", "is not true or false"),
        ("kind a\n Weapon damage 1 damage 2", "damage is there twice"),
        ("kind a\n Form size 1,2", "Write 3 numbers"),
        ("kind a\n Holds what e3", "no kind can know it"),
        ("kind a\nkind a", "line 2: a is there already, in line 1"),
        ("kind a from b\nkind b", "line 1: b is not above this line"),
        ("kind a\n without Price", "line 2: a has no Price to do without. It has: nothing"),
        ("kind", "a kind begins like this"),
        ("kind a from", "a kind begins like this"),
        ("kind a \"b", "has no end"),
    ] {
        let wrong = read(text).unwrap_err();
        assert!(wrong.starts_with("arms.kinds line ") && wrong.contains(wanted), "{text:?} says {wrong}");
    }
}
