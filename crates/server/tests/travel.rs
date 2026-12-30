//! One world over two servers. Ships go back and forth with people inside, while the network loses things and servers die.
#![cfg(feature = "serve")]
#![cfg(unix)]

use das_client::Session;
use das_entity::{Entity, Whole, World, component};
use das_game::Game;
use das_math::{DVec3, Random};
use das_net::FromPlayer;
use das_place::{Place, Spot};
use das_server::{
    Account, Answer, Arrived, Depart, Gone, Here, Host, Leaving, Movable, Neighbour, OtherEnd, Parcel, Route,
    Rules, Settings, Whereabouts, link, name_of, serve, whereabouts,
};
use std::{
    fs,
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant},
};

component! {
    pub struct Ship: nearby { serial: u32 = 0, trips: u32 = 0, }
    pub struct Crate: nearby { ship: Entity = Entity::NONE, serial: u32 = 0, since: u32 = 0, }
    pub struct Person: nearby { trips: u32 = 0, }
    /// They only leave when they want to, or not at all.
    pub struct Waits {}
    /// It may not be moved now.
    pub struct Stays {}
    pub struct Nothing { spare: u32 = 0 }
}

struct Ferry;
impl Game for Ferry {
    const NAME: &'static str = "Ferry";
    type Input = Nothing;

    fn register(world: &mut World) {
        world.register::<Ship>();
        world.register::<Crate>();
        world.register::<Person>();
    }

    fn act(_: &mut World, _: Entity, _: &Nothing, _: f32) {}
}

const SHIPS: u32 = 6;

struct FerryRules;
impl Rules for FerryRules {
    type Game = Ferry;
    const MOST_PLAYERS: usize = 3;

    /// All ships begin in the first world.
    fn start(world: &mut World) {
        world.register::<Waits>();
        world.register::<Stays>();
        let here = world.only::<Here>().map_or(0, |who| world.get_or_default::<Here>(who).name);
        if here != name_of("sol").unwrap() {
            return;
        }
        for serial in 1..=SHIPS {
            let ship = world.spawn((Ship { serial, trips: 0 }, Place::default(), Spot::default()));
            world.spawn((Crate { ship, serial, since: 0 }, Spot { place: ship, ..Spot::default() }));
        }
    }

    fn join(world: &mut World, _: Account) -> Entity {
        let ship = world.view::<&Ship>().map(|(ship, _)| ship).min().unwrap_or(Entity::NONE);
        world.spawn((
            Person::default(),
            Spot { place: ship, at: DVec3::new(1.0, 2.0, 3.0), ..Spot::default() },
        ))
    }

    fn arrive(world: &mut World, what: &Arrived) {
        let ship = what.party.all[0].1;
        world.insert(ship, Spot { at: DVec3::new(100.0, 0.0, 0.0), ..Spot::default() });
        if let Some(mut ship) = world.get_mut::<Ship>(ship) {
            ship.trips += 1;
        }
        for (_, who) in &what.party.all {
            if let Some(mut person) = world.get_mut::<Person>(*who) {
                person.trips += u32::from(!what.is_back);
            }
        }
    }

    fn may_move(world: &World, what: Entity) -> bool {
        !world.has::<Stays>(what)
    }

    fn tick(world: &mut World, _: f32) {
        let open = world.view::<&Route>().find(|(_, route)| route.open).map(|(_, route)| route.to);
        let Some(to) = open.filter(|_| world.only::<Waits>().is_none()) else { return };
        let mut random = Random::new(u64::from(world.tick));
        let ships: Vec<Entity> = world.view::<&Ship>().map(|(ship, _)| ship).collect();
        for what in ships.into_iter().filter(|_| random.below(40) == 0) {
            world.tell(Depart { what, to, with: Vec::new() });
        }
    }
}

fn names() -> [u64; 2] {
    ["sol", "vega"].map(|name| name_of(name).unwrap())
}

/// A server that can die: what is on its disk, and up to which tick.
struct Side {
    host: Host<FerryRules>,
    disk: Whole,
    /// The parcels that may have arrived. Such a one never comes back because nobody answers.
    tried: Vec<u32>,
}

impl Side {
    fn new(name: u64) -> Self {
        let mut side = Self { host: Host::named(name).recorded(), disk: Whole::default(), tried: Vec::new() };
        side.save();
        side
    }

    fn save(&mut self) {
        self.disk.take(self.host.changes());
    }

    fn die(&mut self) {
        self.host = Host::from_kept(&self.disk, 1).unwrap().recorded();
    }
}

fn ships(world: &World) -> Vec<u32> {
    world.view::<&Ship>().map(|(_, ship)| ship.serial).collect()
}

/// Every ship is in one of the worlds, with its crate inside, and none is in both.
fn check_all_are_there(sides: &[Side; 2]) {
    let mut all: Vec<u32> = sides.iter().flat_map(|side| ships(&side.host.world)).collect();
    all.sort_unstable();
    assert_eq!(all, (1..=SHIPS).collect::<Vec<_>>());
    for side in sides {
        let world = &side.host.world;
        for (who, crate_) in world.view::<&Crate>() {
            assert_eq!(world.get::<Ship>(crate_.ship).map(|ship| ship.serial), Some(crate_.serial));
            assert_eq!(world.get::<Spot>(who).unwrap().place, crate_.ship);
        }
        assert_eq!(world.view::<&Crate>().count(), world.view::<&Ship>().count());
    }
}

#[test]
fn nothing_is_lost_or_there_twice_when_servers_die_on_the_way() {
    let names = names();
    let (mut trips, mut deaths, mut backs) = (0, 0, 0);
    for seed in 0..25 {
        let mut random = Random::new(seed);
        let mut sides = names.map(Side::new);
        (0..2).for_each(|i| sides[i].host.neighbour(names[1 - i], "there", true));
        for tick in 0..3000 {
            // In the end everything calms down, so that nothing is on its way any more.
            let calm = tick > 2600;
            for i in 0..2 {
                if tick == 2600 {
                    sides[i].host.neighbour(names[1 - i], "there", false);
                }
                sides[i].host.step();
                if random.below(9) == 0 || calm {
                    sides[i].save();
                }
                let safe = sides[i].disk.tick;
                if let Some(parcel) = sides[i].host.parcel(names[1 - i], safe) {
                    let number = parcel.number;
                    if random.below(4) == 0 || calm {
                        // It may arrive more than once, and nobody hears the answer.
                        sides[i].tried.push(number);
                        sides[1 - i].host.take_in(names[i], parcel);
                    } else if random.below(20) == 0 && !sides[i].tried.contains(&number) {
                        let why = "nobody was there".to_owned();
                        sides[i].host.settle(names[1 - i], number, Answer::Refused { came: 0, why });
                        backs += 1;
                    }
                }
                for (from, number, answer) in sides[i].host.answers(safe) {
                    assert_eq!((from, &answer), (names[1 - i], &Answer::Kept));
                    if random.below(3) > 0 || calm {
                        sides[1 - i].host.settle(names[i], number, answer);
                    }
                }
                if random.below(150) == 0 && !calm {
                    sides[i].die();
                    deaths += 1;
                }
            }
            let mut both: Vec<u32> = sides.iter().flat_map(|side| ships(&side.host.world)).collect();
            both.sort_unstable();
            assert!(both.windows(2).all(|pair| pair[0] != pair[1]), "seed {seed}, tick {tick}: {both:?}");
        }
        assert!(sides.iter().all(|side| side.host.world.view::<&Leaving>().count() == 0), "seed {seed}");
        check_all_are_there(&sides);
        for side in &sides {
            trips += side.host.world.view::<&Ship>().map(|(_, ship)| ship.trips).sum::<u32>();
            side.host.check_replay().unwrap();
        }
    }
    println!("{trips} trips, {deaths} deaths, {backs} came back");
    assert!(trips > 1000 && deaths > 100 && backs > 0, "{trips} {deaths} {backs}");
}

struct Page {
    session: Session<Ferry>,
    end: OtherEnd,
}

impl Page {
    fn come(host: &mut Host<FerryRules>, session: Session<Ferry>) -> Self {
        let (link, end) = link();
        host.connect_with(link, Default::default(), session.invitation.clone());
        end.to.send(session.hello()).unwrap();
        Self { session, end }
    }

    fn new(host: &mut Host<FerryRules>, key: u8) -> Self {
        let mut session = Session::new();
        session.key = [key; 16];
        Self::come(host, session)
    }

    fn hear(&mut self) {
        while let Ok(message) = self.end.from.try_recv() {
            if let Some(answer) = self.session.receive(&message, 0.0).unwrap() {
                let _ = self.end.to.try_send(answer);
            }
        }
    }

    fn person(&self) -> (Option<Person>, Option<Ship>) {
        let world = &self.session.world;
        let ship = world.get::<Spot>(self.session.me).and_then(|spot| world.get::<Ship>(spot.place));
        (world.get::<Person>(self.session.me).copied(), ship.copied())
    }
}

/// Two worlds that hear each other at once, and people who follow their ships.
struct Both {
    hosts: [Host<FerryRules>; 2],
    pages: Vec<(usize, Page)>,
}

impl Both {
    fn new() -> Self {
        let names = names();
        let mut hosts = names.map(|name| Host::<FerryRules>::named(name).recorded());
        for (i, host) in hosts.iter_mut().enumerate() {
            host.world.spawn(Waits {});
            host.neighbour(names[1 - i], ["sol.example", "vega.example"][1 - i], true);
        }
        Self { hosts, pages: Vec::new() }
    }

    fn steps(&mut self, count: u32) {
        let names = names();
        for _ in 0..count {
            for i in 0..2 {
                self.hosts[i].step();
                self.hosts[i].goodbyes().say();
                if let Some(parcel) = self.hosts[i].parcel(names[1 - i], u32::MAX) {
                    self.hosts[1 - i].take_in(names[i], parcel);
                }
                for (_, number, answer) in self.hosts[i].answers(u32::MAX) {
                    self.hosts[1 - i].settle(names[i], number, answer);
                }
            }
            for (at, page) in &mut self.pages {
                page.hear();
                if page.session.moving {
                    let address = page.session.server.clone().unwrap();
                    *at = usize::from(address == "vega.example");
                    *page = Page::come(&mut self.hosts[*at], page.session.again());
                }
            }
        }
    }

    fn send(&mut self, from: usize, page: usize) {
        let me = self.pages[page].1.session.me;
        let world = &mut self.hosts[from].world;
        let what = world.get::<Spot>(me).unwrap().place;
        world.tell(Depart { what, to: names()[1 - from], with: Vec::new() });
    }
}

#[test]
fn people_go_along_and_their_pages_follow() {
    let mut both = Both::new();
    both.steps(2);
    // One with an account, and a guest.
    for key in [5, 0] {
        let page = Page::new(&mut both.hosts[0], key);
        both.pages.push((0, page));
    }
    both.steps(30);
    let ship = both.pages[0].1.person().1.unwrap().serial;
    both.send(0, 0);
    both.steps(40);
    for (at, page) in &both.pages {
        let (person, there) = page.person();
        assert_eq!((*at, person.unwrap().trips, there.unwrap().serial), (1, 1, ship));
        let world = &both.hosts[1].world;
        assert_eq!(
            world.get::<Spot>(page.session.me).unwrap().at,
            DVec3::new(1.0, 2.0, 3.0),
            "in the same seat"
        );
    }
    assert_eq!(both.hosts[0].world.view::<&Person>().count(), 0);
    assert_eq!(both.hosts.each_ref().map(|host| host.players().count()), [0, 2]);

    // Somebody loads the page again. It comes from the first server, which knows where they are.
    both.pages[0] = (0, Page::new(&mut both.hosts[0], 5));
    both.steps(200);
    let (at, page) = &both.pages[0];
    assert_eq!((*at, both.hosts[0].world.view::<&Person>().count()), (1, 0));
    assert!(page.person().0.is_some());

    // The way back works too, and after it the first server lets them in itself.
    let place = both.hosts[1].world.view::<&Ship>().next().unwrap().0;
    let me = both.pages[0].1.session.me;
    both.hosts[1].world.get_mut::<Spot>(me).unwrap().place = place;
    both.send(1, 0);
    both.steps(40);
    assert_eq!(both.pages[0].0, 0);
    assert!(both.hosts[0].world.view::<&Gone>().count() == 0, "they are here");
    assert_eq!(both.hosts[1].world.view::<&Gone>().count(), 1);

    // They want to be forgotten, everywhere.
    let account = Account::of(&[5; 16]).0;
    let known = |both: &Both| {
        both.hosts.iter().filter(|host| host.world.view::<&Gone>().any(|(_, g)| g.account == account)).count()
    };
    assert_eq!(known(&both), 1);
    both.pages[0].1.end.to.send(FromPlayer::Forget.to_bytes()).unwrap();
    both.steps(20);
    assert!(both.pages[0].1.session.forgotten);
    assert_eq!(known(&both), 0);
    assert!(both.hosts[1].learned().iter().any(|(who, skill)| who.0 == account && skill.is_none()));
    for host in &both.hosts {
        assert_eq!(host.world.view::<&Leaving>().count(), 0);
        assert!(host.problems.is_empty(), "{:?}", host.problems);
    }
    // The past of a world cannot come back once something has left it.
    let why = both.hosts[0].go_back(20).unwrap_err();
    assert!(why.contains("travelled"), "{why}");
}

/// Runs for so many seconds, with servers that are as busy as there are people in them. `more` is what else they do.
fn work(both: &mut Both, seconds: u32, more: [u8; 2]) {
    for _ in 0..seconds {
        for (at, name) in names().into_iter().enumerate() {
            let busy: Vec<u8> = both.hosts.iter().map(|host| host.players().count() as u8 * 40).collect();
            for (other, host) in both.hosts.iter_mut().enumerate() {
                host.hear_busy(name, busy[at] + more[if other == 0 { at } else { 1 - at }]);
            }
        }
        both.steps(60);
    }
}

#[test]
fn a_server_with_too_much_to_do_gives_a_part_away_and_only_then() {
    let mut both = Both::new();
    both.steps(2);
    // Every ship is a part of the world that nothing else affects. Two of them have somebody in it.
    let ships: Vec<(Entity, u32)> =
        both.hosts[0].world.view::<&Ship>().map(|(who, ship)| (who, ship.serial)).collect();
    for (ship, serial) in &ships {
        both.hosts[0].world.insert(*ship, Movable { name: (*serial).into() });
    }
    for (key, (ship, _)) in (1..=2).zip(&ships) {
        let page = Page::new(&mut both.hosts[0], key);
        both.pages.push((0, page));
        both.steps(30);
        let me = both.pages.last().unwrap().1.session.me;
        both.hosts[0].world.get_mut::<Spot>(me).unwrap().place = *ship;
    }
    let people = |both: &Both| both.hosts.each_ref().map(|host| host.players().count());
    // A peak of a few seconds is nothing.
    for _ in 0..4 {
        work(&mut both, 6, [0, 0]);
        both.hosts[0].hear_busy(names()[0], 20);
        both.steps(60);
    }
    assert_eq!(people(&both), [2, 0]);
    // A neighbour that is as busy cannot help, and the rules can say no.
    let help = |both: &mut Both, busy: u8| {
        for _ in 0..30 {
            both.hosts[0].hear_busy(names()[0], 80);
            both.hosts[0].hear_busy(names()[1], busy);
            both.steps(60);
        }
    };
    help(&mut both, 75);
    assert_eq!(people(&both), [2, 0]);
    ships.iter().for_each(|(ship, _)| _ = both.hosts[0].world.insert(*ship, Stays {}));
    help(&mut both, 0);
    assert_eq!(people(&both), [2, 0]);
    ships.iter().for_each(|(ship, _)| _ = both.hosts[0].world.remove::<Stays>(*ship));
    // Now one of the two goes, with the person in it, whose page follows.
    work(&mut both, 14, [0, 0]);
    assert_eq!(people(&both), [1, 1]);
    let (_, page) = both.pages.iter().find(|(at, _)| *at == 1).expect("one page has followed");
    let serial = page.person().1.unwrap().serial;
    let name = u64::from(serial);
    assert_eq!(whereabouts(&both.hosts[0].world, name), Whereabouts::There(names()[1]));
    assert!(matches!(whereabouts(&both.hosts[1].world, name), Whereabouts::Here(_)));
    assert_eq!(whereabouts(&both.hosts[1].world, 99), Whereabouts::Unknown);
    // That was the end of it. Nothing goes back and forth, also when both have a lot to do.
    let trips = |both: &Both| -> u32 {
        both.hosts.iter().flat_map(|host| host.world.view::<&Ship>()).map(|(_, ship)| ship.trips).sum()
    };
    let before = trips(&both);
    work(&mut both, 300, [0, 0]);
    work(&mut both, 300, [40, 40]);
    assert_eq!((trips(&both), before), (1, 1));
    // With a single busy part nothing is won by giving that away, so it stays.
    both.pages.retain(|(at, _)| *at == 0);
    work(&mut both, 100, [35, 0]);
    let all: usize = both.hosts.iter().map(|host| self::ships(&host.world).len()).sum();
    assert_eq!(all, SHIPS as usize);
    for host in &both.hosts {
        assert!(host.problems.is_empty(), "{:?}", host.problems);
        host.check_replay().unwrap();
    }
}

#[test]
fn what_cannot_go_there_comes_back_and_plays_on() {
    let mut both = Both::new();
    both.steps(2);
    // The other world is full.
    for key in 1..=3 {
        let page = Page::new(&mut both.hosts[1], key);
        both.pages.push((1, page));
    }
    let page = Page::new(&mut both.hosts[0], 9);
    both.pages.push((0, page));
    both.steps(30);
    both.send(0, 3);
    both.steps(40);
    let (at, page) = &both.pages[3];
    assert_eq!((*at, page.person().0.unwrap().trips), (0, 0));
    assert!(page.person().1.is_some(), "still in the ship");
    assert_eq!(ships(&both.hosts[0].world).len(), SHIPS as usize);
    assert_eq!(both.hosts[1].world.view::<(&Person, &Spot)>().count(), 3);
    assert!(
        both.hosts[0].problems.iter().any(|why| why.contains("too many people")),
        "{:?}",
        both.hosts[0].problems
    );

    // To where there is no way, nothing goes, and that is said.
    let what = both.hosts[0].world.view::<&Ship>().next().unwrap().0;
    both.hosts[0].world.tell(Depart { what, to: name_of("nowhere").unwrap(), with: Vec::new() });
    both.steps(2);
    assert!(both.hosts[0].problems.iter().any(|why| why.contains("no open Route")));

    // An older copy of a world uses numbers again. Its ships must not be taken for ones that came before.
    let names = names();
    let ship = Parcel { number: 1, bytes: both.hosts[0].world.pack(&[what]), ..Parcel::default() };
    for number in [7, 1] {
        both.hosts[1].take_in(names[0], Parcel { number, ..ship.clone() });
        both.hosts[1].step();
    }
    let answers = both.hosts[1].answers(u32::MAX);
    assert_eq!(answers[0].2, Answer::Kept);
    assert!(
        matches!(&answers[1].2, Answer::Refused { came: 7, why } if why.contains("older copy")),
        "{answers:?}"
    );
}

/// Not a test by itself. It is the program of one of two servers.
#[test]
#[ignore = "only runs inside another test"]
fn server_program() {
    let Ok(folder) = std::env::var("DAS_TEST_FOLDER") else { return };
    let folder = PathBuf::from(folder);
    let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap();
    serve::<FerryRules>(Settings {
        address: read("address"),
        files: folder.clone(),
        reports: None,
        quick: None,
        tools: true,
        names: Vec::new(),
        keep: Some(folder.join("test.world")),
        worlds: 1,
        people: None,
        here: name_of(&read("name")).unwrap(),
        neighbours: vec![Neighbour::parse(&read("neighbour")).unwrap()],
        secret: read("secret"),
        finish: 60.0,
    })
    .unwrap();
}

fn program(folder: &Path) -> Child {
    let mut program = Command::new(std::env::current_exe().unwrap());
    program.args(["--ignored", "--exact", "server_program", "--nocapture"]).env("DAS_TEST_FOLDER", folder);
    program.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap()
}

struct Programs(Vec<(Child, PathBuf)>);

impl Drop for Programs {
    fn drop(&mut self) {
        for (child, folder) in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_dir_all(folder);
        }
    }
}

/// Two real programs, real files and a real network. One of them is killed again and again.
#[test]
fn real_servers_that_are_killed_lose_no_ship() {
    let (names, ports) = (["sol", "vega"], [20_761, 20_762]);
    let mut programs = Programs(Vec::new());
    for i in 0..2 {
        let folder = std::env::temp_dir().join(format!("das_server-travel-{}-{i}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("address"), format!("127.0.0.1:{}", ports[i])).unwrap();
        fs::write(folder.join("name"), names[i]).unwrap();
        fs::write(folder.join("neighbour"), format!("{}=127.0.0.1:{}", names[1 - i], ports[1 - i])).unwrap();
        fs::write(folder.join("secret"), "a secret of the two".replace(' ', "-")).unwrap();
        programs.0.push((program(&folder), folder));
    }
    for port in ports {
        let start = Instant::now();
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(start.elapsed() < Duration::from_secs(20), "the server does not listen");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    let mut random = Random::new(4);
    std::thread::sleep(Duration::from_secs(4));
    for _ in 0..8 {
        let (child, folder) = &mut programs.0[random.below(2) as usize];
        child.kill().unwrap();
        child.wait().unwrap();
        *child = program(folder);
        std::thread::sleep(Duration::from_millis(u64::from(1500 + random.below(1800))));
    }
    // Both end in good order, and then their files say what there is.
    let mut whole = Vec::new();
    for (child, _) in &mut programs.0 {
        assert!(Command::new("kill").args(["-INT", &child.id().to_string()]).status().unwrap().success());
        child.wait().unwrap();
    }
    let (mut trips, mut leaving) = (0, Vec::new());
    for (i, (_, folder)) in programs.0.iter().enumerate() {
        let found = das_keep::read(&folder.join("test.world")).unwrap();
        let host = Host::<FerryRules>::from_kept(&found.world, 1).unwrap();
        trips += host.world.view::<&Ship>().map(|(_, ship)| ship.trips).sum::<u32>();
        leaving.push(host.parcel(self::names()[1 - i], u32::MAX));
        whole.push(host);
    }
    // What was still on its way arrives now. If the other one had it already, it says so.
    for _ in 0..200 {
        for i in 0..2 {
            let to = self::names()[1 - i];
            if let Some(parcel) = whole[i].parcel(to, u32::MAX) {
                whole[1 - i].take_in(self::names()[i], parcel);
            }
            whole[i].neighbour(to, "", false);
            whole[i].step();
            for (_, number, answer) in whole[i].answers(u32::MAX) {
                whole[1 - i].settle(self::names()[i], number, answer);
            }
        }
    }
    let mut all: Vec<u32> = whole.iter().flat_map(|host| ships(&host.world)).collect();
    all.sort_unstable();
    println!("{trips} trips, {} still on their way", leaving.iter().flatten().count());
    assert_eq!(all, (1..=SHIPS).collect::<Vec<_>>());
    assert!(trips > 20, "{trips}");
}
