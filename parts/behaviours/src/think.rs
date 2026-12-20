use crate::book::{Amount, Event, Given, Group, Ready, ReadyAsk, ReadyKind, ReadyStep, ReadyWhen};
use crate::walk::{Goes, choose, wish};
use crate::{Armed, Behaves, Book, Busy, Craving, Due, Memory, Shown, Told, happen, number_of};
use das_bonuses::Bonus;
use das_combat::{Health, Hurt};
use das_entity::{Entity, World};
use das_math::{DVec3, Random, Vec3};
use das_movement::{Legs, Walker, Wish};
use das_physics::{Space, layer};
use das_place::{Spot, seen_from, up_at};
use das_sight::{eye_of, is_clear};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::Arc;

/// Says where something can stand near a point of a place, or `None` where it cannot live.
pub type Suits<'a> = &'a (dyn Fn(&World, Entity, DVec3) -> Option<DVec3> + Sync);

/// A question for the game: one of [`Words::asks`](crate::Words), with its numbers filled in.
#[derive(Clone, Debug)]
pub struct Asked<'a> {
    pub who: Entity,
    pub word: &'a str,
    pub numbers: Vec<f32>,
    pub names: Vec<&'a str>,
}

/// What the game knows, for [`live`]. Start from [`Around::NOBODY`].
#[derive(Clone, Copy)]
pub struct Around<'a> {
    /// Who belongs to the game's groups now.
    pub groups: &'a [(&'a str, &'a [Entity])],
    /// Whoever watches. Far from all of them, creatures think seldom and stand still.
    pub watch: &'a [Entity],
    /// The hour of the day, for `hours`.
    pub hours: f32,
    pub suits: Suits<'a>,
    /// Answers the game's own conditions. `None` is no, `Some` is yes, with whom it is about or [`Entity::NONE`].
    pub answer: &'a (dyn Fn(&World, &Asked) -> Option<Entity> + Sync),
}

impl Around<'_> {
    pub const NOBODY: Self =
        Self { groups: &[], watch: &[], hours: 12.0, suits: &|_, _, at| Some(at), answer: &|_, _| None };
}

/// An effect of the game's own that happens now.
#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub who: Entity,
    /// Whom it is about: who used it, who came near. Or nobody.
    pub by: Entity,
    pub word: &'static str,
    pub numbers: Vec<f32>,
    pub names: Vec<String>,
}

/// What comes out of one tick.
#[derive(Clone, Debug, Default)]
pub struct Live {
    /// For `das_movement::walk_all`.
    pub wishes: Vec<(Entity, Wish)>,
    pub orders: Vec<Order>,
}

/// Ticks from one thought to the next, by [`Busy::pace`], and up to how many metres from whoever watches.
const THINKS: [u32; 3] = [10, 40, 240];
const PACES: [f64; 2] = [80.0, 240.0];
/// What it lets go of later than it began: this much further, or less far for the opposite.
const EASE: f32 = 1.25;
/// Whom it can remember.
const MEMORIES: usize = 8;
const MOST_DUE: usize = 32;
/// Somebody nearest who is behind a wall does not hide the next one, up to so many.
const LOOKS_AT: usize = 4;

struct Known {
    who: Entity,
    place: Entity,
    at: DVec3,
    /// From 0 to 1.
    low: f32,
}

/// Where everybody is that somebody could look for, once for each tick.
struct Senses<'a> {
    around: &'a Around<'a>,
    groups: Vec<Vec<Known>>,
    kinds: BTreeMap<u32, Vec<Known>>,
    space: Option<Arc<Space>>,
}

fn known(world: &World, who: Entity) -> Option<Known> {
    let spot = world.get::<Spot>(who)?;
    let low = world.get::<Walker>(who).map_or(0.0, |walker| walker.crouch);
    Some(Known { who, place: spot.place, at: spot.at, low })
}

impl<'a> Senses<'a> {
    fn new(world: &mut World, book: &Book, around: &'a Around<'a>) -> Self {
        let space = book.sees.then(|| world.derived::<Space>());
        let theirs = |name: &&str| {
            let all = around.groups.iter().filter(|(own, _)| own == name).flat_map(|(_, all)| all.iter());
            all.filter_map(|who| known(world, *who)).collect()
        };
        let groups = book.groups.iter().map(theirs).collect();
        let mut kinds = BTreeMap::<u32, Vec<Known>>::new();
        for (who, behaves) in world.view::<&Behaves>() {
            let Some(kind) = book.ready.get(&behaves.kind) else { continue };
            // Its own always, for those that keep apart and warn each other.
            let watched = kind
                .numbers
                .iter()
                .enumerate()
                .filter(|(i, number)| *i == 0 || book.watched.contains(number));
            for (_, number) in watched {
                kinds.entry(*number).or_default().extend(known(world, who));
            }
        }
        Self { around, groups, kinds, space }
    }

    fn all(&self, group: Group) -> &[Known] {
        match group {
            Group::Game(at) => self.groups.get(at).map_or(&[], Vec::as_slice),
            Group::Kind(number) => self.kinds.get(&number).map_or(&[], Vec::as_slice),
        }
    }
}

/// One of them while it thinks.
struct One<'a> {
    who: Entity,
    seed: u64,
    kind: &'a ReadyKind,
    spot: Spot,
    mind: Busy,
}

/// Somebody that a condition is about, where they are in the place of who asks, and why.
#[derive(Clone, Debug, Default)]
struct Found {
    whom: Option<(Entity, DVec3)>,
    /// How far away, or how much. For [`explain`].
    much: f32,
}

fn picked(seed: u64, number: u32, low: f32, high: f32) -> f32 {
    if low == high { low } else { Random::for_each_of(seed, u64::from(number), 0).between(low, high) }
}

fn get(amount: Amount, seed: u64, kind: &ReadyKind) -> f32 {
    match amount {
        Amount::Is(number) => number,
        Amount::Set(at) => {
            kind.sets.get(at).map_or(0.0, |(number, set)| picked(seed, *number, set.low, set.high))
        }
    }
}

/// A number that somebody's kind has with `set`, as this one has it. For what else a game makes from it, such as its size.
pub fn number(world: &World, book: &Book, who: Entity, name: &str) -> Option<f32> {
    let behaves = world.get::<Behaves>(who)?;
    let kind = book.ready.get(&behaves.kind)?;
    let (number, set) = kind.sets.iter().find(|(_, set)| set.name == name)?;
    Some(picked(behaves.seed, *number, set.low, set.high))
}

impl<'b> One<'b> {
    fn is(&self, what: &Ready, at: usize) -> f32 {
        get(what.amount(at), self.seed, self.kind)
    }

    /// The nearest of a group within reach.
    fn near(&self, world: &World, senses: &Senses, what: &Ready, ease: f32, looks: bool) -> Option<Found> {
        let Some(Given::Group(group)) = what.with.first() else { return None };
        let reach = self.is(what, 1) * ease;
        let mut all: Vec<(f32, Entity, DVec3)> = Vec::new();
        for other in senses.all(*group) {
            if other.who == self.who {
                continue;
            }
            let at = if other.place == self.spot.place {
                other.at
            } else {
                seen_from(
                    world,
                    &Spot { at: other.at, place: other.place, ..Spot::default() },
                    self.spot.place,
                )
                .0
            };
            let far = at.distance(self.spot.at) as f32 * (1.0 + other.low);
            if far < reach {
                all.push((far, other.who, at));
            }
        }
        let first =
            |a: &(f32, Entity, DVec3), b: &(f32, Entity, DVec3)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        if !looks {
            let (much, whom, at) = all.into_iter().min_by(first)?;
            return Some(Found { whom: Some((whom, at)), much });
        }
        all.sort_unstable_by(first);
        let eyes = |who: Entity| world.get::<Legs>(who).map_or(0.5, |legs| legs.eyes);
        let from = eye_of(&self.spot, eyes(self.who));
        let clear = |(_, whom, _): &&(f32, Entity, DVec3)| {
            let (Some(space), Some(spot)) = (&senses.space, world.get::<Spot>(*whom)) else { return true };
            is_clear(world, space, &from, &eye_of(spot, eyes(*whom)), [self.who, *whom], layer::SOLID)
                || cfg!(fault = "it_sees_through_walls")
        };
        let (much, whom, at) = all.iter().take(LOOKS_AT).find(clear).copied()?;
        Some(Found { whom: Some((whom, at)), much })
    }

    fn since(world: &World, tick: u32, seconds: f32) -> f32 {
        if tick == 0 { f32::MAX } else { world.tick.saturating_sub(tick) as f32 * seconds }
    }

    fn remembers(
        &self,
        world: &World,
        what: &Ready,
        senses: &Senses,
        seconds: f32,
        ease: f32,
    ) -> Option<Found> {
        let list = world.list::<Memory>(self.who).iter();
        if what.word == "hurt" {
            let most = self.is(what, 0) * ease;
            let last =
                list.filter(|one| Self::since(world, one.hurt, seconds) < most).max_by_key(|one| one.hurt)?;
            // Also if nobody knows who it was. Then only the place counts.
            return Some(Found {
                whom: Some((last.who, last.at)),
                much: Self::since(world, last.hurt, seconds),
            });
        }
        let Some(Given::Group(group)) = what.with.first() else { return None };
        let most = self.is(what, 1) * ease;
        let theirs = |one: &&Memory| senses.all(*group).iter().any(|other| other.who == one.who);
        let last = list
            .filter(|one| Self::since(world, one.seen, seconds) < most)
            .filter(theirs)
            .max_by_key(|one| one.seen)?;
        Some(Found { whom: Some((last.who, last.at)), much: Self::since(world, last.seen, seconds) })
    }

    /// Whether a condition holds. `meets` are the needs that the row in question meets, if it is the one it is in now.
    fn holds(
        &self,
        world: &World,
        senses: &Senses,
        ask: &ReadyAsk,
        now: Option<&[usize]>,
        seconds: f32,
    ) -> Option<Found> {
        let mut ease = match (now, ask.not) {
            (None, _) => 1.0,
            (Some(_), false) => EASE,
            (Some(_), true) => 1.0 / EASE,
        };
        if cfg!(fault = "it_cannot_make_up_its_mind") {
            ease = 1.0;
        }
        let what = &ask.what;
        let yes = |much: f32, yes: bool| yes.then_some(Found { whom: None, much });
        let found = match what.word {
            word if what.of_game => {
                let mut asked = Asked { who: self.who, word, numbers: Vec::new(), names: Vec::new() };
                self.fill(what, &mut asked.numbers, |name| asked.names.push(name));
                (senses.around.answer)(world, &asked).map(|whom| {
                    let at = known(world, whom).map(|other| {
                        let spot = Spot { at: other.at, place: other.place, ..Spot::default() };
                        (whom, seen_from(world, &spot, self.spot.place).0)
                    });
                    Found { whom: at, much: 1.0 }
                })
            }
            "near" => self.near(world, senses, what, ease, false),
            "sees" => self.near(world, senses, what, ease, true),
            "saw" | "hurt" => self.remembers(world, what, senses, seconds, ease),
            "wants" => {
                let Some(Given::Need(at)) = what.with.first() else { return None };
                let level = level(world, self.who, self.kind.needs[*at].0);
                // What it eats for goes on until it has had enough.
                let filling = now.is_some_and(|meets| meets.contains(at)) && !ask.not;
                let over = if filling { 0.05 } else { self.is(what, 1) / ease };
                yes(level, level > over)
            }
            "weak" => {
                let health = world.get::<Health>(self.who)?;
                let left = health.now / health.most.max(0.001);
                yes(left, left < self.is(what, 0) * ease)
            }
            "away" => {
                let far = self.spot.at.distance(self.mind.home) as f32;
                // On its way home it goes on until it is well inside.
                let ease = if now.is_some() && !ask.not { 0.5 } else { 1.0 / ease };
                yes(far, far > self.is(what, 0) * ease)
            }
            "hours" => {
                let (from, to, now) = (self.is(what, 0), self.is(what, 1), senses.around.hours);
                yes(now, if from <= to { (from..to).contains(&now) } else { now >= from || now < to })
            }
            "sometimes" => {
                let period = (self.is(what, 1) / seconds).max(1.0) as u64;
                let shift = self.seed % period;
                let turn = (u64::from(world.tick) + shift) / period;
                let chance = Random::for_each_of(self.seed, turn, 17).unit();
                yes(chance, chance < self.is(what, 0))
            }
            _ => None,
        };
        if ask.not { found.is_none().then(Found::default) } else { found }
    }

    fn fill<'k>(&self, what: &'k Ready, numbers: &mut Vec<f32>, mut name: impl FnMut(&'k str))
    where
        'b: 'k,
    {
        for given in &what.with {
            match given {
                Given::Number(amount) => numbers.push(get(*amount, self.seed, self.kind)),
                Given::Name(word) => name(word),
                Given::Need(at) => name(&self.kind.needs[*at].1.name),
                Given::Bonus(number) | Given::How(number) => numbers.push(f32::from(*number)),
                Given::Group(_) => {}
            }
        }
    }

    /// The first row that has its turn, and whom it is about. `told` hears about each condition, for [`explain`].
    fn row(
        &self,
        world: &World,
        senses: &Senses,
        seconds: f32,
        met: &mut Vec<(Entity, DVec3)>,
        mut told: impl FnMut(usize, &str, Option<f32>),
    ) -> Option<(usize, Option<(Entity, DVec3)>)> {
        for (at, row) in self.kind.rows.iter().enumerate() {
            let is_now = self.mind.row == row.number;
            let meets: Vec<usize> = row.meets.iter().map(|(need, _)| *need).collect();
            let now = is_now.then_some(meets.as_slice());
            let (mut whom, mut all) = (None, true);
            for ask in &row.asks {
                let found = self.holds(world, senses, ask, now, seconds);
                told(at, &ask.text, found.as_ref().map(|found| found.much));
                let Some(found) = found else {
                    all = false;
                    break;
                };
                if let Some(somebody) = found.whom.filter(|_| !ask.not) {
                    if ["near", "sees"].contains(&ask.what.word) {
                        met.push(somebody);
                    }
                    whom = whom.or(Some(somebody));
                }
            }
            if all {
                return Some((at, whom));
            }
            if is_now && world.tick < self.mind.until && !cfg!(fault = "it_drops_everything_at_once") {
                told(at, "it has not done this for long enough", Some(self.mind.until as f32));
                return Some((at, None));
            }
        }
        None
    }

    fn goes(&self, does: &Ready) -> Goes {
        let is = |at| self.is(does, at).max(0.0);
        match does.word {
            "look" => Goes::Look,
            "wander" => Goes::Wander { far: is(0), fast: is(1) },
            "home" => Goes::Home { fast: is(0) },
            "go-to" => Goes::To { near: is(0), fast: is(1) },
            "circle" => Goes::Circle { far: is(0), fast: is(1) },
            "flee" => Goes::Flee { fast: is(0) },
            _ => Goes::Rest,
        }
    }
}

fn level(world: &World, who: Entity, need: u32) -> f32 {
    world
        .list::<Craving>(who)
        .iter()
        .find(|craving| craving.need == need)
        .map_or(0.0, |craving| craving.level)
}

pub(crate) fn remember(world: &mut World, who: Entity, whom: Entity, at: DVec3, hurt: bool) {
    let tick = world.tick.max(1);
    let mut list = world.list::<Memory>(who).to_vec();
    let place = list.iter().position(|one| one.who == whom).unwrap_or_else(|| {
        if list.len() >= MEMORIES {
            // Whoever was silent for longest.
            let oldest = (0..list.len()).min_by_key(|i| list[*i].seen.max(list[*i].hurt)).unwrap_or(0);
            list.remove(oldest);
        }
        list.push(Memory { who: whom, ..Memory::default() });
        list.len() - 1
    });
    let one = &mut list[place];
    one.at = at;
    if hurt {
        one.hurt = tick
    } else {
        one.seen = tick
    }
    world.list_set(who, &list);
}

fn one<'a>(world: &World, book: &'a Book, who: Entity) -> Option<One<'a>> {
    let behaves = world.get::<Behaves>(who)?;
    let kind = book.ready.get(&behaves.kind)?;
    let spot = world.get::<Spot>(who).copied().unwrap_or_default();
    let mind = world.get::<Busy>(who).copied().unwrap_or(Busy {
        home: spot.at,
        home_in: spot.place,
        ..Busy::default()
    });
    Some(One { who, seed: behaves.seed, kind, spot, mind })
}

/// Lets everything with a [`Behaves`] think and act for one tick.
pub fn live(world: &mut World, book: &Book, around: &Around, seconds: f32) -> Live {
    let mut out = Live::default();
    let tick = world.tick;
    // Others want to hear of it too, so it is told again.
    for hurt in world.hear::<Hurt>() {
        if hurt.amount > 0.0 && world.has::<Behaves>(hurt.who) {
            let place = world.get::<Spot>(hurt.who).map_or(Entity::NONE, |spot| spot.place);
            let at = world.get::<Spot>(hurt.by).map(|spot| seen_from(world, spot, place).0);
            let own = world.get::<Spot>(hurt.who).map_or(DVec3::ZERO, |spot| spot.at);
            remember(world, hurt.who, hurt.by, at.unwrap_or(own), true);
            happen(world, hurt.who, "hit", hurt.by);
        }
        world.tell(hurt);
    }
    let new: Vec<Entity> =
        world.view::<&Behaves>().filter(|(who, _)| !world.has::<Busy>(*who)).map(|(who, _)| who).collect();
    for who in new {
        let spot = world.get::<Spot>(who).copied().unwrap_or_default();
        world.insert(who, Busy { home: spot.at, home_in: spot.place, ..Busy::default() });
        happen(world, who, "made", Entity::NONE);
    }
    let senses = Senses::new(world, book, around);
    // What waited, and then what has just happened.
    let mut run: Vec<(Entity, u32, usize, Entity)> = Vec::new();
    let waiting: Vec<(Entity, Vec<Due>)> = world
        .lists::<Due>()
        .filter(|(_, list)| list.iter().any(|due| due.tick <= tick))
        .map(|(who, list)| (who, list.to_vec()))
        .collect();
    for (who, list) in waiting {
        let (now, later): (Vec<Due>, Vec<Due>) = list.into_iter().partition(|due| due.tick <= tick);
        world.list_set(who, &later);
        run.extend(now.into_iter().map(|due| (who, due.when, due.step as usize, due.by)));
    }
    let news: Vec<(Entity, Vec<Told>)> = world
        .lists::<Told>()
        .filter(|(_, list)| !list.is_empty())
        .map(|(who, list)| (who, list.to_vec()))
        .collect();
    for (who, list) in news {
        world.list_set::<Told>(who, &[]);
        let Some(kind) = world.get::<Behaves>(who).and_then(|behaves| book.ready.get(&behaves.kind)) else {
            continue;
        };
        let seed = world.get_or_default::<Behaves>(who).seed;
        for Told { by, event, .. } in list {
            for when in
                kind.whens.iter().filter(|when| matches!(when.event, Event::Named(own) if own == event))
            {
                if ready_again(world, who, when, get_opt(when.again, seed, kind), seconds) {
                    run.push((who, when.number, 0, by));
                }
            }
        }
    }
    let turn = |who: Entity, mind: &Busy| {
        let every = THINKS[mind.pace.min(2) as usize];
        // Also the first thought, so that a crowd that comes at once does not think at once.
        tick.wrapping_add(who.slot() as u32).is_multiple_of(every)
    };
    let mut all: Vec<Entity> = world
        .view::<(&Behaves, &Busy)>()
        .filter(|(who, (_, mind))| turn(*who, mind))
        .map(|(who, _)| who)
        .collect();
    all.sort_unstable();
    for who in all {
        run.extend(think(world, book, &senses, who, seconds));
    }
    for (who, when, step, by) in run {
        carry_out(world, book, &senses, (who, when, step, by), seconds, &mut out.orders);
    }
    let walkers: Vec<(Entity, Busy)> = world
        .view::<(&Behaves, &Busy, &Walker)>()
        .filter(|(_, (_, mind, _))| mind.pace < 2)
        .map(|(who, (_, mind, _))| (who, *mind))
        .collect();
    for (who, mind) in walkers {
        out.wishes.extend(wish(world, who, &mind, seconds).map(|wish| (who, wish)));
    }
    out
}

fn get_opt(amount: Option<Amount>, seed: u64, kind: &ReadyKind) -> f32 {
    amount.map_or(0.0, |amount| get(amount, seed, kind))
}

fn armed(world: &World, who: Entity, when: u32) -> (usize, Armed) {
    let list = world.list::<Armed>(who);
    let place = list.iter().position(|armed| armed.when == when);
    place.map_or((list.len(), Armed { when, ..Armed::default() }), |place| (place, list[place]))
}

fn arm(world: &mut World, who: Entity, place: usize, new: Armed) {
    if !world.list_edit::<Armed>(who, place, |old| *old = new) {
        world.list_push(who, new);
    }
}

/// Whether an event may happen, for those that wait for a while `again`.
fn ready_again(world: &mut World, who: Entity, when: &ReadyWhen, again: f32, seconds: f32) -> bool {
    if again <= 0.0 {
        return true;
    }
    let (place, mut own) = armed(world, who, when.number);
    if world.tick < own.next && !cfg!(fault = "it_happens_again_at_once") {
        return false;
    }
    own.next = world.tick + (again / seconds) as u32;
    arm(world, who, place, own);
    true
}

/// One thought. Gives back the events that it noticed: who, the event, the first step, and whom it is about.
fn think(
    world: &mut World,
    book: &Book,
    senses: &Senses,
    who: Entity,
    seconds: f32,
) -> Vec<(Entity, u32, usize, Entity)> {
    let mut run = Vec::new();
    let Some(mut me) = one(world, book, who) else {
        world.note(who, "mind", || "does nothing, because the book has no kind for it".to_owned());
        if let Some(mut mind) = world.get_mut::<Busy>(who) {
            (mind.thought, mind.fast, mind.way) = (1, 0.0, Vec3::ZERO);
        }
        return run;
    };
    let tick = world.tick.max(1);
    let elapsed =
        if me.mind.thought == 0 { 0.0 } else { (tick - me.mind.thought.min(tick)) as f32 * seconds };
    let first = me.mind.thought == 0;
    me.mind.thought = tick;
    if me.mind.home_in != me.spot.place {
        // It was taken somewhere else, and lives there now.
        (me.mind.home, me.mind.home_in, me.mind.to) = (me.spot.at, me.spot.place, DVec3::ZERO);
    }
    let far = senses
        .around
        .watch
        .iter()
        .filter_map(|eye| {
            Some(seen_from(world, world.get::<Spot>(*eye)?, me.spot.place).0.distance(me.spot.at))
        })
        .fold(f64::MAX, f64::min);
    me.mind.pace = PACES.iter().filter(|pace| far > **pace).count() as u32;
    needs(world, &me, first, elapsed);

    let mut met = Vec::new();
    let chosen = me.row(world, senses, seconds, &mut met, |_, _, _| {});
    if !cfg!(fault = "it_forgets_at_once") {
        met.into_iter().for_each(|(whom, at)| remember(world, who, whom, at, false));
    }
    let before = me.mind.row;
    let row = chosen.as_ref().map(|(at, _)| &me.kind.rows[*at]);
    me.mind.row = row.map_or(0, |row| row.number);
    if let Some((whom, at)) = chosen.as_ref().and_then(|(_, whom)| *whom) {
        (me.mind.whom, me.mind.at) = (whom, at);
    } else if let Some(at) =
        known(world, me.mind.whom).filter(|other| other.place == me.spot.place && me.mind.row == before)
    {
        // It is still busy with them.
        me.mind.at = at.at;
    }
    if me.mind.row != before {
        me.mind.since = tick;
        me.mind.until = tick + row.map_or(0.0, |row| get(row.least, me.seed, me.kind) / seconds) as u32;
        (me.mind.goes, me.mind.to) = (0, DVec3::ZERO);
        if let Some(row) = row {
            happen(world, who, &format!("starts {}", row.name), me.mind.whom);
        }
        world.note(who, "mind", || told(&me, chosen.as_ref().map(|(at, _)| *at)));
        let what = row.and_then(|row| row.shows).unwrap_or(0);
        if world.get::<Shown>(who).map_or(what != 0, |shown| shown.what != what) {
            world.insert(who, Shown { what });
        }
    }
    if world.has::<Walker>(who) {
        let goes = row.map_or(Goes::Rest, |row| me.goes(&row.does));
        let own = me.kind.numbers.first().copied().unwrap_or(0);
        let kin: Vec<DVec3> = if me.mind.pace < 2 { near_kin(senses, &me, own) } else { Vec::new() };
        choose(world, who, &mut me.mind, goes, &kin, senses.around.suits, seconds);
    }
    world.insert(who, me.mind);

    for when in &me.kind.whens {
        let again = get_opt(when.again, me.seed, me.kind);
        match when.event {
            Event::Named(_) => {}
            Event::Every(every) => {
                let every = (get(every, me.seed, me.kind) / seconds).max(1.0) as u32;
                let (place, mut own) = armed(world, who, when.number);
                if own.next == 0 {
                    // Not all of a kind at once.
                    own.next = tick + 1 + (me.seed % u64::from(every)) as u32;
                } else if tick >= own.next {
                    own.next = (own.next + every).max(tick + 1);
                    run.push((who, when.number, 0, Entity::NONE));
                } else {
                    continue;
                }
                arm(world, who, place, own);
            }
            Event::Near(group, reach) => {
                let (place, mut own) = armed(world, who, when.number);
                let what = Ready {
                    word: "near",
                    of_game: false,
                    with: vec![Given::Group(group), Given::Number(reach)],
                };
                let found = me.near(world, senses, &what, if own.inside == 1 { EASE } else { 1.0 }, false);
                let whom = found.and_then(|found| found.whom).map(|(whom, _)| whom);
                let old = own;
                // Whoever came too early counts as soon as the time is over.
                let comes = tick >= own.next && (own.inside == 0 || again > 0.0);
                own.inside = u32::from(whom.is_some() && (comes || own.inside == 1));
                if let Some(whom) = whom.filter(|_| comes) {
                    own.next = tick + (again / seconds) as u32;
                    run.push((who, when.number, 0, whom));
                }
                if own != old {
                    arm(world, who, place, own);
                }
            }
        }
    }
    run
}

/// Those of its kind right beside it.
fn near_kin(senses: &Senses, me: &One, own: u32) -> Vec<DVec3> {
    let close = |other: &&Known| {
        other.who != me.who && other.place == me.spot.place && other.at.distance(me.spot.at) < 4.0
    };
    senses.all(Group::Kind(own)).iter().filter(close).map(|other| other.at).collect()
}

/// Needs grow, and the row it is in meets some of them.
fn needs(world: &mut World, me: &One, first: bool, elapsed: f32) {
    if me.kind.needs.is_empty() {
        return;
    }
    let row = me.kind.rows.iter().find(|row| row.number == me.mind.row);
    let old = world.list::<Craving>(me.who);
    let new: Vec<Craving> = me
        .kind
        .needs
        .iter()
        .enumerate()
        .map(|(i, (number, need))| {
            // Not all of a kind are hungry at once.
            let start = || if first { picked(me.seed, number ^ 1, 0.0, 0.7) } else { 0.0 };
            let level = old
                .iter()
                .find(|craving| craving.need == *number)
                .map_or_else(start, |craving| craving.level);
            let met = row.and_then(|row| row.meets.iter().find(|(own, _)| *own == i));
            let change = match met {
                Some((_, seconds)) if !cfg!(fault = "it_is_always_hungry") => {
                    -elapsed / get(*seconds, me.seed, me.kind).max(0.1)
                }
                _ => elapsed / picked(me.seed, *number, need.low, need.high),
            };
            Craving { need: *number, level: (level + change).clamp(0.0, 1.0) }
        })
        .collect();
    world.list_set(me.who, &new);
}

/// What something does and why, in one line.
fn told(me: &One, row: Option<usize>) -> String {
    let Some(row) = row.map(|row| &me.kind.rows[row]) else {
        return format!("stands, because no row of {} has its turn", me.kind.name);
    };
    let mut text = format!("{} as {}, because of {}", row.name, me.kind.name, row.text);
    if !me.mind.whom.is_none() && !row.asks.is_empty() {
        let _ = write!(text, ". It is about {}, {:.1} m away", me.mind.whom, me.mind.at.distance(me.spot.at));
    }
    text
}

/// What something does and why, row by row, as in `cargo das ask`. The first row with its turn is the last one here.
pub fn explain(world: &mut World, book: &Book, who: Entity, around: &Around, seconds: f32) -> String {
    let senses = Senses::new(world, book, around);
    let Some(me) = one(world, book, who) else {
        return format!("{who} has no Behaves with a kind that is in the book");
    };
    let mut text = format!("{who} is a {}", me.kind.name);
    for (number, set) in &me.kind.sets {
        let _ = write!(text, ", {} {:.2}", set.name, picked(me.seed, *number, set.low, set.high));
    }
    text.push('\n');
    for (number, need) in &me.kind.needs {
        let _ = writeln!(text, "  needs {}: {:.0} %", need.name, level(world, who, *number) * 100.0);
    }
    let mut lines = Vec::new();
    let chosen = me.row(world, &senses, seconds, &mut Vec::new(), |row, ask, found| {
        lines.push((row, ask.to_owned(), found))
    });
    let last = chosen.as_ref().map_or(me.kind.rows.len(), |(at, _)| at + 1);
    for (at, row) in me.kind.rows.iter().enumerate().take(last) {
        let now = chosen.as_ref().is_some_and(|(chosen, _)| *chosen == at);
        let _ = writeln!(text, "  {} {}", if now { "yes" } else { "no " }, row.text);
        for (_, ask, found) in lines.iter().filter(|(row, ..)| *row == at) {
            let _ = match found {
                Some(much) => writeln!(text, "        yes: {ask} ({much:.1})"),
                None => writeln!(text, "        no:  {ask}"),
            };
        }
    }
    if chosen.is_none() {
        text.push_str("  so it stands\n");
    }
    text
}

/// Runs an event from one of its steps on, until it ends or waits.
fn carry_out(
    world: &mut World,
    book: &Book,
    senses: &Senses,
    (who, number, from, mut by): (Entity, u32, usize, Entity),
    seconds: f32,
    orders: &mut Vec<Order>,
) {
    // An event that is not in the book any more ends here.
    let Some(me) = one(world, book, who).filter(|_| world.is_alive(who)) else { return };
    let Some(when) = me.kind.whens.iter().find(|when| when.number == number) else { return };
    if !by.is_none() && !world.is_alive(by) {
        by = Entity::NONE;
    }
    for (at, step) in when.steps.iter().enumerate().skip(from) {
        match step {
            ReadyStep::Wait(wait) => {
                let ticks = (get(*wait, me.seed, me.kind) / seconds).max(1.0) as u32;
                if world.list::<Due>(who).len() < MOST_DUE {
                    let step = if cfg!(fault = "it_never_goes_on") { u32::MAX } else { at as u32 + 1 };
                    world.list_push(who, Due { by, when: number, step, tick: world.tick + ticks, spare: 0 });
                }
                return;
            }
            ReadyStep::If(ask) => match me.holds(world, senses, ask, None, seconds) {
                Some(found) => by = found.whom.map_or(by, |(whom, _)| whom),
                None => return,
            },
            ReadyStep::Do(what) => {
                world.note(who, "event", || format!("does {} for {by}, because of {}", what.word, when.text));
                if !act(world, senses, &me, what, by, seconds, orders) {
                    return;
                }
            }
        }
    }
}

/// One effect. `false` if nothing can follow.
fn act(
    world: &mut World,
    senses: &Senses,
    me: &One,
    what: &Ready,
    by: Entity,
    seconds: f32,
    orders: &mut Vec<Order>,
) -> bool {
    let is = |at: usize| me.is(what, at);
    match what.word {
        word if what.of_game => {
            let mut order = Order { who: me.who, by, word, numbers: Vec::new(), names: Vec::new() };
            me.fill(what, &mut order.numbers, |name| order.names.push(name.to_owned()));
            orders.push(order);
        }
        "hurt" => world.tell(Hurt { who: by, by: me.who, weapon: 0, amount: is(0) }),
        "push" => {
            if let Some(spot) = world.get::<Spot>(by).copied() {
                let up = up_at(world, spot.place, spot.at).unwrap_or(Vec3::Y);
                let from = seen_from(world, &me.spot, spot.place).0;
                let away = (spot.at - from).narrow().along_plane(up).direction_or(Vec3::ZERO);
                if let Some(mut walker) = world.get_mut::<Walker>(by) {
                    walker.velocity += up * is(0) + away * is(1);
                    // It stands on nothing any more, or its feet would hold it.
                    walker.surface = Vec3::ZERO;
                }
            }
        }
        "bonus" => {
            if let [Given::Bonus(of), Given::How(how), ..] = what.with.as_slice() {
                let until = world.tick + (is(3) / seconds) as u32;
                let which = number_of(&me.kind.name);
                // From nothing, so that a potion can be gone while it still works.
                let bonus = Bonus { amount: is(2), until, of: *of, how: *how, which, from: Entity::NONE };
                das_bonuses::give(world, by, bonus);
            }
        }
        "alarm" => {
            let far = f64::from(is(0));
            let Some(danger) = known(world, by) else { return true };
            let spot = Spot { at: danger.at, place: danger.place, ..Spot::default() };
            let at = seen_from(world, &spot, me.spot.place).0;
            let own = me.kind.numbers.first().copied().unwrap_or(0);
            let near = |other: &&Known| {
                ![me.who, by].contains(&other.who)
                    && other.place == me.spot.place
                    && other.at.distance(me.spot.at) < far
            };
            let kin: Vec<Entity> =
                senses.all(Group::Kind(own)).iter().filter(near).map(|other| other.who).collect();
            for one in kin {
                if !cfg!(fault = "nobody_heeds_a_warning") {
                    remember(world, one, by, at, true);
                }
            }
        }
        "change" => {
            if let Some(Given::Need(at)) = what.with.first() {
                let number = me.kind.needs[*at].0;
                let place = world.list::<Craving>(me.who).iter().position(|craving| craving.need == number);
                if let Some(place) = place {
                    world.list_edit::<Craving>(me.who, place, |craving| {
                        craving.level = (craving.level + is(1)).clamp(0.0, 1.0);
                    });
                }
            }
        }
        "forget" => world.list_set::<Memory>(me.who, &[]),
        "vanish" => {
            world.despawn(me.who);
            return false;
        }
        _ => {}
    }
    true
}
