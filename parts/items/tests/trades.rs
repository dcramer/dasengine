//! Two people who swap things.

use das_entity::{Entity, World};
use das_items::{
    Bag, Catalog, Offer, Offered, Slot, Trade, Why, agree, ask, count, give, leave, offer, take, trade, watch,
};
use das_math::Random;

const TEXT: &str = r#"
item 1 ore "Iron ore" stack 50 heavy 2
item 2 plate "Iron plate" stack 20 heavy 5
item 3 coin "Coin" stack 999
"#;
const ORE: u16 = 1;
const PLATE: u16 = 2;
const COIN: u16 = 3;

fn shop() -> (World, Catalog, Entity, Entity) {
    let (mut world, catalog) = (World::new(), Catalog::read(TEXT).unwrap());
    das_items::register(&mut world);
    world.tick = 1;
    let [a, b] = [(); 2].map(|()| world.spawn(Bag { slots: 4, most: 100.0 }));
    give(&mut world, &catalog, a, ORE, 30);
    give(&mut world, &catalog, b, COIN, 100);
    (world, catalog, a, b)
}

fn open(world: &mut World, a: Entity, b: Entity) {
    ask(world, a, b).unwrap();
    assert_eq!(world.get::<Trade>(b).unwrap().state, trade::ASKED);
    assert_eq!(offer(world, a, 0, 1), Err(Why::NoTrade), "the other one has not said yes");
    ask(world, b, a).unwrap();
    assert_eq!(world.get::<Trade>(a).unwrap().state, trade::OPEN);
}

fn version(world: &World, who: Entity) -> u32 {
    world.get::<Trade>(who).unwrap().version
}

#[test]
fn a_trade_is_all_or_nothing() {
    let (mut world, catalog, a, b) = shop();
    open(&mut world, a, b);
    offer(&mut world, a, 0, 10).unwrap();
    offer(&mut world, b, 0, 25).unwrap();
    assert_eq!(world.list::<Offered>(b), [Offered { kind: ORE, count: 10, wear: 0.0 }]);
    let now = version(&world, a);
    assert_eq!(agree(&mut world, &catalog, a, now), Ok(false));
    assert!(world.get::<Trade>(b).unwrap().they_agreed);
    assert_eq!(agree(&mut world, &catalog, b, now), Ok(true));
    let has = |world: &World, who| [ORE, COIN].map(|kind| count(world, who, kind));
    assert_eq!((has(&world, a), has(&world, b)), ([20, 25], [10, 75]));
    assert!(!world.has::<Trade>(a) && !world.has::<Trade>(b) && world.list::<Offer>(a).is_empty());

    // 20 plates are 100 kg, and with 10 ore that is too much. Nothing moves.
    give(&mut world, &catalog, a, PLATE, 12);
    open(&mut world, a, b);
    let slot = world.list::<Slot>(a).iter().position(|slot| slot.kind == PLATE).unwrap();
    offer(&mut world, a, slot, 12).unwrap();
    world.get_mut::<Bag>(b).unwrap().most = 60.0;
    let before = [world.list::<Slot>(a).to_vec(), world.list::<Slot>(b).to_vec()];
    let now = version(&world, a);
    agree(&mut world, &catalog, b, now).unwrap();
    assert_eq!(agree(&mut world, &catalog, a, now), Err(Why::TooHeavy));
    assert_eq!(before, [world.list::<Slot>(a).to_vec(), world.list::<Slot>(b).to_vec()]);
    assert!(!world.get::<Trade>(a).unwrap().they_agreed, "both have to agree again");
}

#[test]
fn nobody_agrees_to_what_they_have_not_seen() {
    let (mut world, catalog, a, b) = shop();
    open(&mut world, a, b);
    offer(&mut world, a, 0, 10).unwrap();
    let seen = version(&world, b);
    // The moment before b says yes, a takes most of it back.
    offer(&mut world, a, 0, 1).unwrap();
    assert_eq!(agree(&mut world, &catalog, b, seen), Err(Why::Changed));
    // And a yes that was there before a change no longer counts.
    let now = version(&world, b);
    agree(&mut world, &catalog, b, now).unwrap();
    offer(&mut world, a, 0, 0).unwrap();
    let now = version(&world, a);
    assert_eq!(agree(&mut world, &catalog, a, now), Ok(false), "b has agreed to something else");
    // What was used up meanwhile is no longer on the table.
    offer(&mut world, a, 0, 30).unwrap();
    assert!(take(&mut world, a, ORE, 5));
    watch(&mut world, |_, _, _| true);
    assert!(world.list::<Offer>(a).is_empty() && world.list::<Offered>(b).is_empty());
}

#[test]
fn whoever_walks_away_ends_the_trade() {
    let (mut world, _, a, b) = shop();
    let c = world.spawn(Bag::default());
    open(&mut world, a, b);
    assert_eq!(ask(&mut world, c, a), Err(Why::Busy));
    assert_eq!(ask(&mut world, a, a), Err(Why::NoBag));
    watch(&mut world, |_, _, _| false);
    assert!(!world.has::<Trade>(a) && !world.has::<Trade>(b));
    // Somebody who left the game, and somebody who only asked.
    open(&mut world, a, b);
    world.despawn(b);
    watch(&mut world, |_, _, _| true);
    assert!(!world.has::<Trade>(a));
    ask(&mut world, c, a).unwrap();
    leave(&mut world, a);
    assert!(!world.has::<Trade>(c));
}

#[test]
fn random_trades_lose_nothing() {
    let (mut world, catalog, a, b) = shop();
    give(&mut world, &catalog, a, PLATE, 5);
    let sum = |world: &World| [ORE, PLATE, COIN].map(|kind| count(world, a, kind) + count(world, b, kind));
    let before = sum(&world);
    let (mut random, mut done) = (Random::new(7), 0);
    for round in 0..20_000 {
        let (who, other) = if random.below(2) == 0 { (a, b) } else { (b, a) };
        match random.below(8) {
            0 | 1 => _ = ask(&mut world, who, other),
            2..=4 => _ = offer(&mut world, who, random.below(6) as usize, random.below(40) as u16),
            5 | 6 => {
                let version = world.get::<Trade>(who).map_or(0, |own| own.version);
                done += u32::from(agree(&mut world, &catalog, who, version) == Ok(true));
            }
            _ if random.below(10) == 0 => leave(&mut world, who),
            _ => watch(&mut world, |_, _, _| true),
        }
        assert_eq!(sum(&world), before, "round {round}");
    }
    println!("{done} trades");
    assert!(done > 100);
}
