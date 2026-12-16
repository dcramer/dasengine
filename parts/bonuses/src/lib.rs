//! Values that other things change for a while: armour from a helmet, half the speed in mud, more damage from a potion.
//!
//! The value itself is never changed, so nothing has to be undone. Everything that changes it is in a list, with where it is
//! from and until when, and [`value`] works out what it comes to. [`explain`] says how, for the player and for whoever wonders.
//!
//! ```text
//! give(world, player, Bonus { from: helmet, amount: 5.0, ..Bonus::add(ARMOUR) });
//! give(world, player, Bonus { from: mud, amount: 0.5, until: world.tick + 120, ..Bonus::times(SPEED) });
//! let speed = value(world, player, SPEED, 4.0);
//! ```

use das_entity::{Entity, World, component};
use std::fmt::Write;

component! {
    /// One thing that changes a value. Entities have a list of these.
    pub struct Bonus: owner {
        /// What gives it. The same thing gives the same bonus only once.
        from: Entity = Entity::NONE,
        amount: f32 = 0.0,
        /// The tick in which it ends. 0 is never.
        until: u32 = 0,
        /// Which value. The game numbers them.
        of: u16 = 0,
        /// See [`how`].
        how: u16 = 0,
        /// Tells two bonuses from the same thing apart, such as two spells of one wizard.
        which: u32 = 0,
    }
}

/// In this order, whatever order they came in. So it never matters what somebody puts on first.
pub mod how {
    /// Added to the value.
    pub const ADD: u16 = 0;
    /// A share of the value: 0.2 is a fifth more. Shares are added up first, so two of them are 0.4.
    pub const SHARE: u16 = 1;
    /// Multiplies what comes out of that.
    pub const TIMES: u16 = 2;
    /// Not more than this in the end.
    pub const MOST: u16 = 3;
    /// Not less than this, whatever else there is.
    pub const LEAST: u16 = 4;
}

impl Bonus {
    pub fn add(of: u16) -> Self {
        Self { of, how: how::ADD, ..Self::default() }
    }

    pub fn share(of: u16) -> Self {
        Self { of, how: how::SHARE, ..Self::default() }
    }

    pub fn times(of: u16) -> Self {
        Self { of, how: how::TIMES, amount: 1.0, ..Self::default() }
    }

    fn is_over(&self, tick: u32) -> bool {
        self.until != 0 && self.until <= tick && !cfg!(fault = "potions_last_forever")
    }

    fn same(&self, other: &Self) -> bool {
        (self.from, self.of, self.how, self.which) == (other.from, other.of, other.how, other.which)
    }
}

/// One entity never has more. The next one takes the place of that which ends first.
const MOST: usize = 256;

pub fn register(world: &mut World) {
    world.register_list::<Bonus>();
}

/// Gives a bonus, or renews it if the same thing gave it before. One that is not a number is left out.
pub fn give(world: &mut World, who: Entity, bonus: Bonus) {
    if !bonus.amount.is_finite() {
        return;
    }
    let list = world.list::<Bonus>(who);
    let over = |old: &Bonus| if old.until == 0 { u32::MAX } else { old.until };
    let place = list.iter().position(|old| old.same(&bonus)).or_else(|| {
        let first = (0..list.len()).min_by_key(|i| over(&list[*i]));
        first.filter(|_| list.len() >= MOST)
    });
    match place {
        Some(i) => _ = world.list_edit::<Bonus>(who, i, |old| *old = bonus),
        None => _ = world.list_push(who, bonus),
    }
}

/// Takes away everything that this thing gives, such as a helmet that is put down.
pub fn take(world: &mut World, who: Entity, from: Entity) {
    let left: Vec<Bonus> =
        world.list::<Bonus>(who).iter().filter(|bonus| bonus.from != from).copied().collect();
    if left.len() < world.list::<Bonus>(who).len() {
        world.list_set(who, &left);
    }
}

/// Once in every tick: forgets what is over, and what came from something that is gone.
pub fn tidy(world: &mut World) {
    let tick = world.tick;
    let gone = |world: &World, bonus: &Bonus| {
        bonus.is_over(tick) || bonus.from != Entity::NONE && !world.is_alive(bonus.from)
    };
    let old: Vec<Entity> = world
        .lists::<Bonus>()
        .filter(|(_, list)| list.iter().any(|bonus| gone(world, bonus)))
        .map(|(who, _)| who)
        .collect();
    for who in old {
        let left: Vec<Bonus> =
            world.list::<Bonus>(who).iter().filter(|bonus| !gone(world, bonus)).copied().collect();
        world.list_set(who, &left);
    }
}

/// What a value comes to now, starting from `base`. Costs nothing to ask as often as you like.
pub fn value(world: &World, who: Entity, of: u16, base: f32) -> f32 {
    let bonuses =
        || world.list::<Bonus>(who).iter().filter(|bonus| bonus.of == of && !bonus.is_over(world.tick));
    let all = |how| bonuses().filter(move |bonus| bonus.how == how).map(|bonus| f64::from(bonus.amount));
    // In a fixed order of size, or the last digits would depend on what came first.
    let sum = |how| {
        let mut amounts: Vec<f64> = all(how).collect();
        amounts.sort_by(f64::total_cmp);
        amounts
    };
    let added = f64::from(base) + sum(how::ADD).iter().sum::<f64>();
    let share = 1.0 + sum(how::SHARE).iter().sum::<f64>();
    let times: f64 = sum(how::TIMES).iter().product();
    let most = all(how::MOST).fold(f64::INFINITY, f64::min);
    let least = all(how::LEAST).fold(f64::NEG_INFINITY, f64::max);
    ((added * share.max(0.0) * times).min(most).max(least)) as f32
}

/// How a value comes about, one line for each step: `4 to begin with`, `+5 from e12`, `x0.5 from e7, for 2.0 s more`.
/// `name` gives things their names.
pub fn explain(
    world: &World,
    who: Entity,
    of: u16,
    base: f32,
    ticks_a_second: f32,
    name: impl Fn(Entity) -> String,
) -> String {
    let mut lines = format!("{base} to begin with");
    let mut bonuses: Vec<Bonus> = world.list::<Bonus>(who).to_vec();
    bonuses.retain(|bonus| bonus.of == of && !bonus.is_over(world.tick));
    bonuses.sort_by_key(|bonus| (bonus.how, bonus.from, bonus.which));
    for bonus in bonuses {
        let amount = bonus.amount;
        let _ = match bonus.how {
            how::ADD => write!(lines, "\n{amount:+}"),
            how::SHARE => write!(lines, "\n{:+}%", amount * 100.0),
            how::TIMES => write!(lines, "\nx{amount}"),
            how::MOST => write!(lines, "\nat most {amount}"),
            how::LEAST => write!(lines, "\nat least {amount}"),
            _ => write!(lines, "\nnothing, because {} is no way to change a value", bonus.how),
        };
        let _ = write!(lines, " from {}", name(bonus.from));
        if bonus.until != 0 {
            let left = (bonus.until - world.tick) as f32 / ticks_a_second.max(1.0);
            let _ = write!(lines, ", for {left:.1} s more");
        }
    }
    let _ = write!(lines, "\n= {}", value(world, who, of, base));
    lines
}
