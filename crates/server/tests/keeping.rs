//! A world that outlives its server, and players who come back to it.

use das_client::Session;
use das_entity::{Entity, Kept, Whole, World, component};
use das_game::Game;
use das_net::FromPlayer;
use das_place::Spot;
use das_server::{Account, Host, KeepNow, OtherEnd, Rules, Visitor, link};

component! {
    pub struct Purse: nearby { gold: u32 = 0 }
    pub struct Banked { account: u64 = 0, gold: u32 = 0, spare: u32 = 0 }
    /// Somebody gave to the bank. The rules forget to forget these.
    pub struct Donor { account: u64 = 0, gold: u32 = 0, spare: u32 = 0 }
    pub struct Work { gold: u32 = 0 }
}

struct Bank;
impl Game for Bank {
    const NAME: &'static str = "Bank";
    type Input = Work;

    fn register(world: &mut World) {
        world.register::<Purse>();
    }

    fn act(world: &mut World, player: Entity, input: &Work, _: f32) {
        if input.gold == 0 {
            return;
        }
        if let Some(mut purse) = world.get_mut::<Purse>(player) {
            purse.gold += input.gold.min(5);
        }
        world.tell(KeepNow);
    }
}

struct BankRules;
impl Rules for BankRules {
    type Game = Bank;
    const VERSION: u32 = 3;

    fn start(world: &mut World) {
        world.register::<Banked>();
        world.register::<Donor>();
        world.register_list::<Donor>();
        world.spawn((Spot::default(), Purse { gold: 1000 }));
    }

    fn join(world: &mut World, who: Account) -> Entity {
        let mine = world.view::<&Banked>().find(|(_, banked)| !who.is_guest() && banked.account == who.0);
        let mine = mine.map(|(record, banked)| (record, banked.gold));
        let gold = mine.map_or(0, |(_, gold)| gold);
        if let Some((record, _)) = mine {
            world.despawn(record);
        }
        world.spawn((Spot::default(), Purse { gold }))
    }

    fn leave(world: &mut World, player: Entity) {
        let account = world.get::<Visitor>(player).map_or(0, |visitor| visitor.account);
        let gold = world.get::<Purse>(player).map_or(0, |purse| purse.gold);
        if account != 0 {
            world.spawn(Banked { account, gold, spare: 0 });
        }
        world.despawn(player);
    }

    fn forget(world: &mut World, who: Account) {
        let theirs: Vec<Entity> =
            world.view::<&Banked>().filter(|(_, b)| b.account == who.0).map(|(record, _)| record).collect();
        for record in theirs {
            world.despawn(record);
        }
    }

    fn tick(_: &mut World, _: f32) {}

    /// Before version 3 all gold counted double.
    fn upgrade(world: &mut World, from: u32) {
        assert!(from < 3);
        world.each::<&mut Purse>(|_, mut purse| purse.gold /= 2);
    }
}

struct Person {
    session: Session<Bank>,
    end: OtherEnd,
}

impl Person {
    fn come(host: &mut Host<BankRules>, key: u8) -> Self {
        let (link, end) = link();
        host.connect(link);
        let mut session = Session::new();
        session.key = [key; 16];
        end.to.send(session.hello()).unwrap();
        Self { session, end }
    }

    fn hear(&mut self) {
        while let Ok(message) = self.end.from.try_recv() {
            if let Some(answer) = self.session.receive(&message, 0.0).unwrap() {
                let _ = self.end.to.try_send(answer);
            }
        }
    }

    fn work(&mut self, tick: u32) {
        let inputs = self.session.act(f64::from(tick) / 60.0, |_, _| Work { gold: 1 });
        inputs.map(|inputs| self.end.to.send(inputs));
    }
}

fn gold(host: &Host<BankRules>, person: &Person) -> u32 {
    host.world.get::<Purse>(person.session.me).map_or(0, |purse| purse.gold)
}

/// Lets time pass while these people work.
fn pass(host: &mut Host<BankRules>, people: &mut [&mut Person], ticks: u32) {
    for _ in 0..ticks {
        host.step();
        let tick = host.world.tick;
        people.iter_mut().for_each(|person| {
            person.hear();
            person.work(tick);
        });
    }
}

#[test]
fn a_world_goes_on_after_its_server_was_stopped_or_killed() {
    let mut whole = Whole::default();
    let mut host = Host::<BankRules>::new();
    let mut ann = Person::come(&mut host, 1);
    let mut guest = Person::come(&mut host, 0);
    pass(&mut host, &mut [&mut ann, &mut guest], 60);
    whole.take(host.changes());
    let had = gold(&host, &ann);
    assert!(had > 30 && gold(&host, &guest) > 30, "{had}");
    // What happens after the last save is lost, and nothing before it.
    pass(&mut host, &mut [&mut ann, &mut guest], 30);
    assert!(gold(&host, &ann) > had);
    drop(host);

    let mut host = Host::<BankRules>::from_kept(&whole, 3).unwrap();
    assert_eq!(host.world.view::<&Visitor>().count(), 0, "nobody is in it yet");
    let (old, mut ann) = (ann.session.me, Person::come(&mut host, 1));
    let mut other = Person::come(&mut host, 2);
    let mut guest = Person::come(&mut host, 0);
    host.step();
    [&mut ann, &mut other, &mut guest].into_iter().for_each(Person::hear);
    assert_eq!([&ann, &other, &guest].map(|who| gold(&host, who)), [had, 0, 0]);
    assert!(!host.world.is_alive(old) && ann.session.me != old);
    // The bank itself, and three people. Nothing was put aside for the guest who left.
    assert_eq!((host.world.count(), host.world.view::<&Banked>().count()), (4, 0));

    let mut host = Host::<BankRules>::from_kept(&whole, 2).unwrap();
    let mut ann = Person::come(&mut host, 1);
    host.step();
    ann.hear();
    assert_eq!(gold(&host, &ann), had / 2, "an older world is brought up to date first");
}

#[test]
fn somebody_who_comes_back_goes_on_and_nobody_is_there_twice() {
    let mut host = Host::<BankRules>::new().recorded();
    let mut ann = Person::come(&mut host, 1);
    pass(&mut host, &mut [&mut ann], 40);
    let had = gold(&host, &ann);

    // A second window of the same person. The first one goes on.
    let mut second = Person::come(&mut host, 1);
    pass(&mut host, &mut [&mut ann, &mut second], 10);
    assert!(gold(&host, &ann) > had && gold(&host, &second) < 12);
    assert_eq!(host.players().count(), 2);
    drop(second);

    // The page is loaded again. Its old connection ends in the same moment as the new one begins.
    let had = gold(&host, &ann);
    drop(ann);
    let mut ann = Person::come(&mut host, 1);
    host.step();
    ann.hear();
    assert!(gold(&host, &ann) >= had, "{} of {had}", gold(&host, &ann));

    // The connection breaks, and the server has not noticed yet.
    pass(&mut host, &mut [&mut ann], 10);
    pass(&mut host, &mut [], 70);
    let (had, old) = (gold(&host, &ann), ann.session.me);
    let mut again = Person::come(&mut host, 1);
    host.step();
    again.hear();
    assert_eq!(gold(&host, &again), had);
    assert!(!host.world.is_alive(old) && host.players().count() == 1);
    host.check_replay().unwrap();
}

#[test]
fn what_must_not_be_lost_is_kept_at_once() {
    let mut host = Host::<BankRules>::new();
    let mut ann = Person::come(&mut host, 1);
    host.step();
    ann.hear();
    host.step();
    assert!(!host.keep_now, "nothing has happened yet");
    let mut whole = Whole::default();
    whole.take(host.changes());
    for tick in 0..20 {
        ann.work(tick);
        host.step();
        ann.hear();
        if host.keep_now {
            whole.take(host.changes());
            assert!(!host.keep_now);
        }
        let mut kept = Host::<BankRules>::from_kept(&whole, 3).unwrap();
        let mut later = Person::come(&mut kept, 1);
        kept.step();
        later.hear();
        assert_eq!(gold(&kept, &later), gold(&host, &ann), "after tick {tick}");
    }
    assert!(gold(&host, &ann) > 10);
}

#[test]
fn players_are_told_that_the_server_comes_back() {
    let mut host = Host::<BankRules>::new();
    let mut ann = Person::come(&mut host, 1);
    pass(&mut host, &mut [&mut ann], 5);
    assert!(!ann.session.back_soon);
    host.say_goodbye();
    ann.hear();
    assert!(ann.session.back_soon && ann.session.refused.is_none());
    let again = ann.session.again();
    assert!(again.key == [1; 16] && again.me.is_none() && again.back_soon);
}

#[test]
fn whoever_asks_is_forgotten_in_the_world_and_on_disk() {
    let account = |key: u8| Account::of(&[key; 16]).0;
    let knows = |whole: &Whole, who: u64| {
        let mut world = Host::<BankRules>::new().world;
        Kept::load(whole, &mut world).unwrap();
        world.replace_number(who, 0)
    };
    let mut host = Host::<BankRules>::new().recorded();
    let (mut ann, mut bob) = (Person::come(&mut host, 1), Person::come(&mut host, 2));
    let mut window = Person::come(&mut host, 1);
    pass(&mut host, &mut [&mut ann, &mut bob, &mut window], 20);
    // They come back later, so that something was put aside and used again.
    drop(ann);
    let mut ann = Person::come(&mut host, 1);
    pass(&mut host, &mut [&mut ann, &mut bob, &mut window], 20);
    let mut whole = Whole::default();
    whole.take(host.changes());
    assert_eq!(knows(&whole, account(1)), ["Visitor.account"]);
    host.check_replay().unwrap();

    // From the second window, which plays as a guest.
    let _ = host.goodbyes();
    window.end.to.send(FromPlayer::Forget.to_bytes()).unwrap();
    pass(&mut host, &mut [&mut bob], 1);
    assert!(host.keep_now, "this cannot wait for the next save");
    assert_eq!(host.players().collect::<Vec<_>>(), [bob.session.me]);
    whole.take(host.changes());
    assert_eq!(knows(&whole, account(1)), [""; 0]);
    assert_eq!(knows(&whole, account(2)), ["Visitor.account"]);
    host.check_replay().unwrap();
    // They hear it when whoever keeps the world says so, and not earlier.
    window.hear();
    assert!(!window.session.forgotten);
    host.goodbyes().say();
    window.hear();
    assert!(window.session.forgotten && window.session.refused.is_some());

    // With the same key they are somebody new.
    let mut ann = Person::come(&mut host, 1);
    host.step();
    ann.hear();
    assert_eq!(gold(&host, &ann), 0);
    assert!(host.problems.is_empty(), "{:?}", host.problems);
}

#[test]
fn what_the_rules_overlook_names_nobody_and_is_reported() {
    let mut host = Host::<BankRules>::new();
    let mut ann = Person::come(&mut host, 1);
    pass(&mut host, &mut [&mut ann], 5);
    let who = Account::of(&[1; 16]).0;
    let other = Donor { account: who ^ 1, gold: 3, spare: 0 };
    let gift = host.world.spawn(Donor { account: who, gold: 7, spare: 0 });
    let book = host.world.spawn(Spot::default());
    host.world.list_set(book, &[other, Donor { account: who, gold: 9, spare: 0 }]);
    let mut whole = Whole::default();
    whole.take(host.changes());

    ann.end.to.send(FromPlayer::Forget.to_bytes()).unwrap();
    host.step();
    assert_eq!(host.world.get::<Donor>(gift).unwrap(), &Donor { account: 0, gold: 7, spare: 0 });
    assert_eq!(host.world.list::<Donor>(book), [other, Donor { account: 0, gold: 9, spare: 0 }]);
    let problems: Vec<_> = host.problems.iter().collect();
    let [problem] = problems[..] else { panic!("{problems:?}") };
    assert!(problem.starts_with("Donor.account still named somebody") && problem.contains("Rules::forget"));
    // It also reaches the disk.
    whole.take(host.changes());
    let mut world = Host::<BankRules>::new().world;
    Kept::load(&whole, &mut world).unwrap();
    assert!(world.replace_number(who, 0).is_empty());
    assert_eq!(world.replace_number(who ^ 1, 0), ["Donor.account"]);
}
