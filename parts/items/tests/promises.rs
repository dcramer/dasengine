//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_items::{
    Bag, Catalog, Making, Slot, Why, cancel, count, give, make, shift, take, wear, weight, work,
};
use das_math::Random;

const TEXT: &str = r#"
make plate 1 from ore 3 seconds 2 at furnace     // before the items it needs
item 1 ore "Iron ore" stack 50 heavy 2
item 2 plate "Iron plate" stack 20 heavy 5
item 7 drill "Drill" heavy 8
item 9 coin "Coin" stack 999
make drill 1 coin 5 from plate 2 ore 1
"#;

struct Shop {
    world: World,
    catalog: Catalog,
}

impl Shop {
    fn new() -> Self {
        let mut world = World::new();
        das_items::register(&mut world);
        world.tick = 100;
        Self { world, catalog: Catalog::read(TEXT).unwrap() }
    }

    fn bag(&mut self, slots: u32, most: f32) -> Entity {
        self.world.spawn(Bag { slots, most })
    }

    fn give(&mut self, who: Entity, name: &str, count: u32) -> u32 {
        give(&mut self.world, &self.catalog, who, self.catalog.number(name).unwrap(), count)
    }

    fn count(&self, who: Entity, name: &str) -> u32 {
        count(&self.world, who, self.catalog.number(name).unwrap())
    }

    fn make(&mut self, who: Entity, recipe: usize, at: &[&str]) -> Result<(), Why> {
        make(&mut self.world, &self.catalog, who, recipe, at, 60.0)
    }

    fn slots(&self, who: Entity) -> Vec<(u16, u16)> {
        self.world.list::<Slot>(who).iter().map(|slot| (slot.kind, slot.count)).collect()
    }
}

#[test]
fn a_bag_holds_what_fits() {
    let mut shop = Shop::new();
    let bag = shop.bag(3, 200.0);
    assert_eq!(shop.give(bag, "ore", 70), 0);
    assert_eq!(shop.slots(bag), [(1, 50), (1, 20), (0, 0)]);
    assert_eq!(shop.give(bag, "ore", 40), 10, "200 kg are 100 pieces");
    assert_eq!(shop.give(bag, "coin", 5000), 4001, "one slot was left, and coins weigh nothing");
    assert!(!take(&mut shop.world, bag, 1, 101), "all of them, or none");
    assert_eq!(shop.count(bag, "ore"), 100);
    assert!(take(&mut shop.world, bag, 1, 60));
    assert_eq!((shop.count(bag, "ore"), weight(&shop.world, &shop.catalog, bag)), (40, 80.0));
    let no_bag = shop.world.spawn(());
    assert_eq!(shop.give(no_bag, "ore", 3), 3);
}

#[test]
fn stacks_join_and_change_places() {
    let mut shop = Shop::new();
    let (bag, chest) = (shop.bag(4, 500.0), shop.bag(2, 60.0));
    shop.give(bag, "ore", 60);
    shop.give(bag, "plate", 4);
    let mut go = |from, to, most| shift(&mut shop.world, &shop.catalog, from, to, most);
    assert_eq!(go((bag, 0), (chest, 0), u16::MAX), Ok(30), "it carries no more");
    assert_eq!(go((bag, 2), (chest, 1), 1), Err(Why::TooHeavy));
    assert_eq!(go((bag, 2), (bag, 1), 1), Err(Why::NoRoom), "half a stack cannot change places");
    assert_eq!(go((bag, 2), (bag, 1), 4), Ok(4));
    assert_eq!(go((bag, 0), (bag, 2), 5), Ok(5));
    assert_eq!(shop.slots(bag), [(1, 15), (2, 4), (1, 15), (0, 0)]);
    // 20 kg of plates for 60 kg of ore.
    assert_eq!(shift(&mut shop.world, &shop.catalog, (bag, 1), (chest, 0), 4), Ok(4));
    assert_eq!((shop.slots(bag)[1], shop.slots(chest)[0]), ((1, 30), (2, 4)));
}

#[test]
fn nothing_appears_and_nothing_is_lost() {
    let mut shop = Shop::new();
    let bags: Vec<_> = [(6, 300.0), (3, 90.0), (0, 10.0), (12, 1e6)].map(|(s, m)| shop.bag(s, m)).into();
    let names = ["ore", "plate", "drill", "coin"];
    let mut there = [0_u32; 4];
    let mut random = Random::new(7);
    let mut moved = 0;
    for step in 0..20_000 {
        let bag = bags[random.below(4) as usize];
        let kind = random.below(4) as usize;
        match random.below(8) {
            0 => {
                let many = random.below(80);
                there[kind] += many - shop.give(bag, names[kind], many);
            }
            1 => {
                let many = random.below(40);
                let number = shop.catalog.number(names[kind]).unwrap();
                there[kind] -= if take(&mut shop.world, bag, number, many) { many } else { 0 };
            }
            _ => {
                // Slots that are not there as well, as a browser could ask for.
                let to = (bags[random.below(4) as usize], random.below(14) as usize);
                let from = (bag, random.below(14) as usize);
                moved += u32::from(
                    shift(&mut shop.world, &shop.catalog, from, to, random.below(60) as u16).is_ok(),
                );
            }
        }
        for (kind, name) in names.iter().enumerate() {
            let sum: u32 = bags.iter().map(|bag| shop.count(*bag, name)).sum();
            assert_eq!(sum, there[kind], "{name} after {step} steps");
        }
        for bag in &bags {
            let most = shop.world.get::<Bag>(*bag).unwrap().most;
            assert!(weight(&shop.world, &shop.catalog, *bag) <= most + 0.1, "too heavy after {step} steps");
            let full = |slot: &Slot| slot.count > shop.catalog.item(slot.kind).map_or(0, |item| item.stack);
            assert!(
                !shop.world.list::<Slot>(*bag).iter().any(full),
                "a stack is too high after {step} steps"
            );
        }
    }
    assert!(moved > 500, "{moved}");
}

#[test]
fn a_recipe_takes_its_price_and_its_time() {
    let mut shop = Shop::new();
    let smith = shop.bag(2, 100.0);
    shop.give(smith, "ore", 7);
    assert_eq!(shop.make(smith, 0, &["well"]), Err(Why::WrongPlace));
    assert_eq!(shop.make(smith, 1, &[]), Err(Why::Missing(2)));
    assert_eq!(shop.make(smith, 0, &["well", "furnace"]), Ok(()));
    assert_eq!(shop.count(smith, "ore"), 4);
    assert_eq!(shop.make(smith, 0, &["furnace"]), Err(Why::Busy));
    shop.world.tick += 119;
    assert!(work(&mut shop.world, &shop.catalog).is_empty());
    shop.world.tick += 1;
    let made = work(&mut shop.world, &shop.catalog);
    assert!(made.len() == 1 && made[0].who == smith && made[0].left.is_empty());
    assert_eq!((shop.count(smith, "plate"), shop.count(smith, "ore")), (1, 4));
    // Somebody who stops gets everything back.
    shop.make(smith, 0, &["furnace"]).unwrap();
    assert!(cancel(&mut shop.world, &shop.catalog, smith).is_empty());
    assert_eq!(shop.count(smith, "ore"), 4);
    // No room when it is ready: the game hears what is left.
    shop.make(smith, 0, &["furnace"]).unwrap();
    shop.give(smith, "coin", 999);
    take(&mut shop.world, smith, 2, 1);
    shop.give(smith, "coin", 999);
    shop.world.insert(smith, Bag { slots: 2, most: 0.0 });
    shop.world.tick += 120;
    assert_eq!(work(&mut shop.world, &shop.catalog)[0].left, [(2, 1)]);
}

#[test]
fn things_wear_out() {
    let mut shop = Shop::new();
    let bag = shop.bag(2, 100.0);
    shop.give(bag, "drill", 1);
    assert!(!wear(&mut shop.world, bag, 0, 0.6) && !wear(&mut shop.world, bag, 0, f32::NAN));
    assert!(wear(&mut shop.world, bag, 0, 0.6) && shop.count(bag, "drill") == 0);
    assert!(!wear(&mut shop.world, bag, 0, 0.6) && !wear(&mut shop.world, bag, 99, 0.6));
}

#[test]
fn a_saved_world_from_an_older_game_goes_on() {
    let mut shop = Shop::new();
    let bag = shop.bag(4, 100.0);
    shop.give(bag, "ore", 5);
    // The game has fewer slots, items and recipes now.
    shop.world.insert(bag, Bag { slots: 0, most: 100.0 });
    shop.world.insert(bag, Making { recipe: 40, ready: 0 });
    assert!(work(&mut shop.world, &shop.catalog).is_empty() && !shop.world.has::<Making>(bag));
    assert!(take(&mut shop.world, bag, 1, 5), "what was there can be taken out");
    assert_eq!(shop.give(bag, "ore", 1), 1);
    shop.catalog = Catalog::default();
    assert_eq!(shift(&mut shop.world, &shop.catalog, (bag, 0), (bag, 1), 1), Err(Why::Empty));
}

#[test]
fn mistakes_in_the_text_are_explained() {
    for (text, says) in [
        ("item 1 ore", "needs what the player reads"),
        ("item 0 ore \"Ore\"", "from 1 to 65535"),
        ("item 1 ore \"Ore\"\nitem 1 tin \"Tin\"", "line 2: tin or its number is there already"),
        ("item 1 ore \"Ore\" weight 3", "Use stack and heavy"),
        ("item 1 ore \"Ore\"\nmake plate 1 from ore 2", "there is no item plate. There is ore"),
        ("item 1 ore \"Ore\"\nmake ore 1", "of what"),
        ("cook soup", "Lines start with item or make"),
    ] {
        let problem = Catalog::read(text).unwrap_err();
        assert!(problem.contains(says), "{problem}");
    }
}
