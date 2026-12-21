//! Plays Lowlight as a browser would, only without a graphics card: walks, shoots, builds, buys, falls and comes
//! back, on both sides. Whatever happens in a match must be possible to show.

use das_client::{Controls, Keys, Models, Page, Session, View, Words, scene, texts_of};
use das_entity::World;
use das_math::{DVec3, atan2};
use das_place::Spot;
use das_render::{MeshId, Packed, Scene};
use das_server::{Host, OtherEnd, link};
use lowlight_client::LowlightView;
use lowlight_server::LowlightRules;
use lowlight_shared::{BROOD, Building, Lowlight, PHRASES, Player, WARDENS, kinds, map, sights, studies};
use std::collections::{BTreeSet, VecDeque};

/// Everything that a player can read, in English.
fn all_texts(page: &Page) -> Vec<String> {
    let html = include_str!("../page/page.html");
    let mut texts: Vec<String> = texts_of(html).into_iter().map(str::to_owned).collect();
    texts.extend(page.sayings().map(str::to_owned));
    texts.extend(LowlightView::actions().iter().map(|action| action.says.to_owned()));
    texts.extend(sights::names().into_iter().map(str::to_owned));
    texts.extend(PHRASES.all().iter().map(|phrase| phrase.says.clone()));
    texts.extend(map::ROOMS.iter().map(|room| room.name.to_owned()));
    texts.extend(lowlight_shared::uses::USES.iter().map(|other| other.name.to_owned()));
    // What the rules and the screen say. Each such text starts with a capital letter, and keys and bots' names are not here.
    let kinds = include_str!("../../shared/src/kinds.rs").split("const NAMES").next().unwrap_or_default();
    for source in [include_str!("../src/screen.rs"), kinds] {
        let said = source.split('"').skip(1).step_by(2).filter(|text| text.starts_with(char::is_uppercase));
        texts.extend(said.map(|text| text.replace("{:.0}", "50")));
    }
    for study in &studies::STUDIES {
        texts.extend([study.name, study.about].map(str::to_owned));
    }
    texts
}

#[test]
fn everything_is_translated() {
    let page = Seat::new().page;
    let texts = all_texts(&page);
    assert!(texts.len() > 150, "only {} texts were found", texts.len());
    for words in Words::read(include_str!("../words/lowlight.words")).unwrap() {
        let missing = words.missing(texts.iter().map(String::as_str));
        assert!(missing.is_empty(), "words/lowlight.words has no {} for {missing:#?}", words.name);
    }
}

#[test]
fn a_mark_is_seen_where_somebody_looks_and_words_are_read() {
    let mut seat = Seat::new();
    for _ in 0..240 {
        seat.step();
    }
    seat.press("KeyV");
    for _ in 0..40 {
        seat.step();
    }
    let (calls, pins) = (seat.page.value("calls").to_owned(), seat.page.value("pins").to_owned());
    assert!(calls.contains("You\tLook here"), "{calls}");
    assert!(pins.contains("\there\t"), "{pins}");
    // The seventh on the list is about no place.
    seat.press("KeyT");
    seat.step();
    seat.press("Digit7");
    for _ in 0..40 {
        seat.step();
    }
    // Bots may answer in between.
    let own: Vec<_> = seat.page.value("calls").lines().filter(|line| line.starts_with("You\t")).collect();
    assert_eq!(own, ["You\tThank you\t\t"], "it takes the place of the last one");
    assert!(!seat.page.value("pins").contains("\there\t"));
}

#[test]
fn an_overseer_draws_a_box_and_sends_who_is_in_it() {
    let mut seat = Seat::new();
    seat.steps(60);
    seat.press("KeyE");
    seat.steps(60);
    assert!(seat.me().oversees, "nobody took the seat");
    seat.controls.pointer = (-0.9, 0.9);
    seat.step();
    seat.controls.push("Mouse0", 1.0);
    seat.steps(5);
    seat.controls.pointer = (0.9, -0.9);
    seat.steps(5);
    assert_eq!(seat.page.value("draws"), "1", "no box is seen");
    seat.controls.push("Mouse0", 0.0);
    seat.steps(3);
    let rings = seat.page.value("picked").lines().count();
    assert!(rings > 0, "nobody was in the box");
    seat.controls.pointer = (0.1, 0.1);
    seat.press("Mouse2");
    seat.steps(2);
    let note = seat.page.value("note").to_owned();
    assert!(note.contains("ent"), "{note}");
}

#[test]
fn somebody_new_is_told_what_to_do_next() {
    let mut seat = Seat::new();
    seat.steps(120);
    let (does, room) = (seat.page.value("next-does").to_owned(), seat.page.value("next-room").to_owned());
    assert!(["Take the well", "Build with the torch", "Look for ore"].contains(&does.as_str()), "{does}");
    assert!(map::ROOMS.iter().any(|known| known.name == room), "{room}");
    // And there is always a choice, with what each place gives.
    let others = seat.page.value("next-others").to_owned();
    assert!(others.lines().count() == 2 && !others.contains(&room), "{others}");
    // What is right beside them needs no pin, so this may take until the next thing.
    let pinned = (0..1200).any(|_| {
        seat.step();
        seat.page.value("pins").contains("\tnext\t")
    });
    assert!(pinned, "{}", seat.page.value("pins"));
    // Whatever goes on, home comes first.
    let core = seat.host.world.view::<&Building>().find(|(_, it)| it.kind == kinds::CORE).unwrap().0;
    seat.host.world.get_mut::<das_combat::Health>(core).unwrap().now -= 50.0;
    seat.steps(20);
    assert_eq!(seat.page.value("next-does"), "Defend the core");
    assert_eq!(seat.page.value("next-others"), "", "nothing else matters then");
}

#[test]
fn everybody_sees_the_last_heart_break_and_then_the_scores() {
    let mut seat = Seat::new();
    seat.steps(120);
    let world = &mut seat.host.world;
    let heart = world.view::<&Building>().find(|(_, it)| it.kind == kinds::HEART).unwrap().0;
    let at = world.get::<Spot>(heart).unwrap().at;
    let gun = world.view::<(&Player, &das_combat::Arms)>().next().unwrap().0;
    world.tell(das_combat::Hurt { who: heart, by: gun, weapon: kinds::RIFLE, amount: 1.0e6 });
    let mut near = 0;
    for _ in 0..240 {
        seat.step();
        let eye = seat.view.last_seen_from().unwrap();
        near += u32::from(eye.distance(at) < 12.0);
        if near == 60 {
            assert_eq!(seat.page.value("ended"), "", "the word comes too early");
        }
    }
    assert!(near > 180, "they saw it for {near} pictures");
    assert_eq!((seat.page.value("ended"), seat.page.value("ending")), ("1", "Victory"));
    assert_eq!(seat.page.value("board-open"), "", "the scores hide it");
    seat.steps(360);
    assert_eq!(seat.page.value("board-open"), "1");
}

/// How far the view turned by itself within so many pictures, in radians.
fn turned(seat: &mut Seat, pictures: usize) -> f32 {
    let first = seat.step().unwrap().eye.turn;
    (0..pictures).map(|_| seat.step().unwrap().eye.turn.angle_to(first)).fold(0.0, f32::max)
}

#[test]
fn whoever_wants_no_shaking_gets_none() {
    for (shaking, wanted) in [("shaking=1", true), ("shaking=0", false)] {
        let mut seat = Seat::new();
        seat.controls.asked.push(shaking.to_owned());
        seat.steps(120);
        seat.controls.push("Mouse0", 1.0);
        let most = turned(&mut seat, 90);
        seat.controls.push("Mouse0", 0.0);
        assert_eq!(most > 1e-3, wanted, "{shaking}: shots turned the view by {most}");
        // Nor when the last heart bursts. The slow way around it stays.
        let world = &mut seat.host.world;
        let heart = world.view::<&Building>().find(|(_, it)| it.kind == kinds::HEART).unwrap().0;
        let gun = world.view::<(&Player, &das_combat::Arms)>().next().unwrap().0;
        world.tell(das_combat::Hurt { who: heart, by: gun, weapon: kinds::RIFLE, amount: 1.0e6 });
        seat.steps(20);
        let mut jumps = 0.0_f32;
        for _ in 0..240 {
            jumps = jumps.max(turned(&mut seat, 1));
        }
        assert_eq!(jumps > 4e-3, wanted, "{shaking}: the end turned the view by {jumps} in a picture");
    }
}

/// The eye is still in the head when the body starts to fall.
#[test]
fn whoever_dies_does_not_see_the_own_body_from_within() {
    let mut seat = Seat::new();
    seat.steps(90);
    let me = seat.session.me;
    let world = &mut seat.host.world;
    let heart = world.view::<&Building>().find(|(_, it)| it.kind == kinds::HEART).unwrap().0;
    world.tell(das_combat::Hurt { who: me, by: heart, weapon: kinds::RIFLE, amount: 1.0e6 });
    let mut seen = Vec::new();
    for _ in 0..120 {
        let scene = seat.step().unwrap();
        seen.extend(scene.bodies.iter().find(|body| body.id >> 61 == 1).map(|body| !body.hidden));
    }
    assert_eq!(seen.first(), Some(&false), "it was seen at once, or never fell: {seen:?}");
    assert_eq!(seen.last(), Some(&true), "it never came into view");
    let turns = seen.windows(2).filter(|two| two[0] != two[1]).count();
    assert_eq!(turns, 1, "it flickers: {seen:?}");
    println!("in view after {} pictures", seen.iter().filter(|seen| !**seen).count());
}

#[test]
fn whoever_waits_to_return_sees_what_the_others_do() {
    let mut seat = Seat::new();
    seat.steps(90);
    let me = seat.session.me;
    let world = &mut seat.host.world;
    let heart = world.view::<&Building>().find(|(_, it)| it.kind == kinds::HEART).unwrap().0;
    world.tell(das_combat::Hurt { who: me, by: heart, weapon: kinds::RIFLE, amount: 1.0e6 });
    seat.steps(120);
    assert_eq!(seat.page.value("watching"), "", "first one sees where one fell");
    seat.steps(120);
    let first = seat.page.value("watching").to_owned();
    assert_ne!(first, "");
    let from = seat.view.last_seen_from();
    seat.controls.struck.insert("Mouse0".to_owned());
    seat.steps(1);
    seat.controls.struck.clear();
    seat.steps(1);
    let second = seat.page.value("watching").to_owned();
    assert!(second != first && !second.is_empty(), "a click shows the next one, not {second} again");
    // Until the own body is there again.
    for _ in 0..60 * 40 {
        if seat.session.world.has::<das_combat::Health>(me) {
            break;
        }
        seat.steps(1);
    }
    seat.steps(3);
    assert_eq!(seat.page.value("watching"), "");
    assert_ne!(seat.view.last_seen_from(), from);
}

struct Seat {
    host: Host<LowlightRules>,
    end: OtherEnd,
    session: Session<Lowlight>,
    view: LowlightView,
    page: Page,
    controls: Controls,
    up: VecDeque<(u32, Vec<u8>)>,
    down: VecDeque<(u32, Vec<u8>)>,
    tick: u32,
    meshes: u32,
}

impl Seat {
    /// A side knows this from now on.
    fn learns(&mut self, side: u32, study: u32) {
        self.host.world.each::<&mut lowlight_shared::Team>(|_, mut team| {
            if team.side == side {
                team.knows |= 1 << study;
            }
        });
        self.steps(10);
    }

    fn new() -> Self {
        let mut host = Host::<LowlightRules>::new();
        let (server, end) = link();
        host.connect(server);
        let session = Session::<Lowlight>::new();
        let up = VecDeque::from([(0, session.hello())]);
        let (mut view, mut page, mut meshes) = (LowlightView::default(), Page::default(), 0);
        let mut load = |mesh: &Packed| {
            assert!(!mesh.order.is_empty(), "a model is empty");
            meshes += 1;
            MeshId(meshes - 1)
        };
        view.start(&mut Models::coarse_only(&mut load), &mut page).unwrap();
        let keys = Keys::new(LowlightView::actions()).unwrap();
        let controls = Controls { locked: true, aspect: 1.6, keys, ..Controls::default() };
        let down = VecDeque::new();
        Self { host, end, session, view, page, controls, up, down, tick: 0, meshes }
    }

    fn me(&self) -> Player {
        self.session.world.get_or_default::<Player>(self.session.me)
    }

    fn press(&mut self, key: &str) {
        self.controls.push(key, 1.0);
        self.controls.push(key, 0.0);
    }

    fn hold(&mut self, keys: &[&str]) {
        self.controls.let_go();
        keys.iter().for_each(|key| self.controls.push(key, 1.0));
    }

    /// One picture and one tick, with 50 ms each way to the server.
    fn step(&mut self) -> Option<Scene> {
        self.host.step();
        let now = f64::from(self.tick) / 60.0;
        self.down.extend(self.end.from.try_iter().map(|message| (self.tick + 3, message)));
        while self.down.front().is_some_and(|(when, _)| *when <= self.tick) {
            let message = self.down.pop_front().unwrap().1;
            let answer = self.session.receive(&message, now).unwrap();
            self.up.extend(answer.map(|answer| (self.tick + 3, answer)));
        }
        let (view, controls) = (&mut self.view, &mut self.controls);
        view.look(controls, &self.session.world, self.session.me);
        (controls.mouse, controls.wheel) = ((0.0, 0.0), 0.0);
        controls.asked.clear();
        controls.struck.clear();
        let inputs = self.session.act(now, |world, me| {
            let input = view.control(controls, world, me);
            controls.pressed.clear();
            input
        });
        self.up.extend(inputs.map(|inputs| (self.tick + 3, inputs)));
        while self.up.front().is_some_and(|(when, _)| *when <= self.tick) {
            let _ = self.end.to.try_send(self.up.pop_front().unwrap().1);
        }
        self.tick += 1;
        let scene = scene(&mut self.view, &self.session, now, &mut self.page)?;
        self.check(&scene);
        Some(scene)
    }

    /// Nothing that a graphics card would choke on.
    fn check(&self, scene: &Scene) {
        assert!(scene.eye.at.is_finite());
        for body in &scene.bodies {
            assert!(body.at.is_finite() && body.scale.is_finite(), "{body:?}");
            assert!(body.mesh.0 < self.meshes && body.bones.end as usize <= scene.bones.len(), "{body:?}");
        }
        let bones = scene.bones.iter().flatten().flatten();
        assert!(bones.into_iter().all(|part| part.is_finite() && part.abs() < 100.0), "a bone flew away");
        assert!(scene.puffs.iter().all(|puff| puff.at.is_finite() && puff.size.is_finite()));
        assert!(scene.lights.iter().all(|light| light.at.is_finite() && light.strength.is_finite()));
        assert!(scene.puffs.len() < 2000 && scene.bodies.len() < 400);
        // Two things with one name would trade places from one picture to the next.
        let ids: Vec<u64> = scene.bodies.iter().map(|body| body.id).filter(|id| *id != 0).collect();
        assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len(), "two bodies have the same id");
    }

    fn steps(&mut self, count: u32) {
        for _ in 0..count {
            self.step();
        }
    }

    /// Turns and walks towards a point for a while. Turns aside when stuck.
    fn walk_to(&mut self, at: DVec3, ticks: u32) {
        self.hold(&["KeyW", "ShiftLeft"]);
        for _ in 0..ticks {
            let world: &World = &self.session.world;
            if let Some(spot) = world.get::<Spot>(self.session.me) {
                let way = (at - spot.at).narrow();
                let ahead = spot.turn.forward();
                let turn = atan2(-way.x, -way.z) - atan2(-ahead.x, -ahead.z);
                let turn = atan2(das_math::sin(turn), das_math::cos(turn));
                self.controls.mouse.0 = 0.0;
                self.controls.turn_by(turn.clamp(-0.1, 0.1), 0.0);
            }
            self.step();
        }
        self.hold(&[]);
    }
}

#[test]
fn a_warden_can_do_everything() {
    let mut seat = Seat::new();
    seat.steps(60);
    assert_eq!(seat.page.value("mode"), "plays");
    assert_eq!(seat.page.value("side"), "wardens");
    assert_eq!(seat.page.value("rounds"), "50");
    assert_eq!(seat.page.value("weapon"), "Rifle");

    seat.hold(&["Mouse0"]);
    seat.steps(30);
    seat.hold(&[]);
    let rounds: u32 = seat.page.value("rounds").parse().unwrap();
    assert!((42..49).contains(&rounds), "{rounds} rounds left after half a second");
    seat.press("KeyR");
    seat.steps(40);
    assert_eq!(seat.page.value("reloads"), "1");
    seat.steps(120);
    assert_eq!(seat.page.value("rounds"), "50");
    seat.press("Digit2");
    seat.steps(30);
    assert_eq!(seat.page.value("weapon"), "Pistol");
    seat.controls.wheel = -1.0;
    seat.steps(30);
    assert_eq!(seat.page.value("weapon"), "Torch");

    // The overseer's seat is next to the core, where everybody starts.
    assert_eq!(seat.page.value("seat"), "free");
    seat.press("KeyE");
    seat.steps(30);
    assert_eq!(seat.page.value("mode"), "oversees");
    let map = seat.step().unwrap();
    assert!(map.eye.at.y > 15.0, "an overseer looks from high up, not from {}", map.eye.at.y);
    let highest = map.items.iter().map(|item| map.eye.at.y as f32 + item.at.y - item.size.y / 2.0);
    assert!(highest.fold(0.0, f32::max) < 3.5, "the roof is still there");
    assert!(seat.page.value("plans").contains("place 3"));
    seat.press("Digit2");
    seat.steps(3);
    assert!(seat.page.value("plans").contains("\tnow\t"));
    seat.press("KeyE");
    seat.steps(30);
    assert_eq!(seat.page.value("mode"), "plays");

    // Something to buy, once there are points for it.
    seat.press("KeyB");
    seat.steps(3);
    assert_eq!(seat.page.value("shop-open"), "1");
    assert!(seat.page.value("shop").contains("Shotgun"));
    let me = seat.session.me;
    seat.host.world.get_mut::<Player>(me).unwrap().points = 50.0;
    seat.steps(10);
    // Nobody has them before the side has learned to make them.
    seat.press("Digit1");
    seat.steps(30);
    assert!(!seat.page.value("slots").contains("Shotgun"));
    assert_eq!(seat.page.value("note"), "Your side needs more wells, or has to learn that first");
    seat.learns(WARDENS, 9);
    seat.press("KeyB");
    seat.steps(3);
    seat.press("Digit1");
    seat.steps(30);
    assert!(seat.page.value("slots").contains("Shotgun"), "{}", seat.page.value("slots"));
    assert_eq!(seat.page.value("shop-open"), "");
}

#[test]
fn the_brood_can_do_everything() {
    let mut seat = Seat::new();
    seat.steps(60);
    seat.controls.asked.push("side 2".to_owned());
    seat.steps(5);
    // It costs a body, so it has to be asked for twice.
    assert_eq!(seat.page.value("side"), "wardens");
    seat.controls.asked.push("side 2".to_owned());
    seat.steps(60);
    assert_eq!(seat.page.value("side"), "brood");
    assert_eq!(seat.page.value("weapon"), "Bite");
    let me = seat.session.me;
    seat.host.world.get_mut::<Player>(me).unwrap().points = 80.0;
    seat.learns(BROOD, 11);
    seat.learns(BROOD, 12);
    // Every body, with its blows.
    for (kind, weapon) in [(3, "Spit"), (4, "Smash")] {
        seat.controls.asked.push(format!("become {kind}"));
        seat.steps(40);
        // In its cocoon it has no weapon to use and stays where it is.
        assert_ne!(seat.me().kind, kind);
        seat.steps(150);
        assert_eq!(seat.me().kind, kind);
        assert_eq!(seat.page.value("weapon"), weapon);
        for button in ["Mouse0", "Mouse2"] {
            // The spitter stays, so that there is still room for the brute.
            seat.hold(&[button, if kind == 3 { "" } else { "KeyW" }]);
            seat.steps(50);
        }
        seat.hold(&[]);
    }
}

/// Each button has its own ability, whatever was used before.
/// Some ways between the rooms have no lamps at all.
#[test]
fn the_brood_is_not_blind_where_no_lamp_is() {
    let mut seat = Seat::new();
    seat.steps(60);
    for _ in 0..2 {
        seat.controls.asked.push("side 2".to_owned());
        seat.steps(60);
    }
    assert_eq!(seat.page.value("side"), "brood");
    let me = seat.session.me;
    seat.host.world.get_mut::<Spot>(me).unwrap().at = DVec3::new(23.0, 0.2, -13.5);
    seat.steps(30);
    let scene = seat.step().unwrap();
    let ahead = scene.eye.turn.forward() * 2.0;
    let lit =
        scene.lights.iter().any(|light| light.at.distance(ahead) < light.reach * 0.5 && light.strength > 0.5);
    assert!(lit, "nothing lights what is ahead: {:?}", scene.lights);
}

#[test]
fn the_brood_bites_leaps_and_bites_again() {
    let mut seat = Seat::new();
    seat.steps(60);
    seat.controls.asked.push("side 2".to_owned());
    seat.steps(5);
    // It costs a body, so it has to be asked for twice.
    assert_eq!(seat.page.value("side"), "wardens");
    seat.controls.asked.push("side 2".to_owned());
    seat.steps(60);
    let weapon = |seat: &Seat| seat.page.value("weapon").to_owned();
    let fast = |seat: &Seat| {
        let walker = seat.host.world.get::<das_movement::Walker>(seat.session.me).unwrap();
        walker.velocity.length() > 9.0
    };
    seat.hold(&["Mouse0"]);
    seat.steps(20);
    assert_eq!(weapon(&seat), "Bite");
    // While it still bites.
    seat.hold(&["Mouse0", "Mouse2"]);
    seat.steps(6);
    assert!(fast(&seat), "it did not leap");
    seat.hold(&["Mouse0"]);
    seat.steps(20);
    assert_eq!(weapon(&seat), "Bite", "the left button bites again");
}

#[test]
#[ignore = "slow without --release"]
fn a_long_fight_can_be_shown_from_both_sides() {
    for side in [1, 2] {
        let mut seat = Seat::new();
        seat.steps(60);
        if side == 2 {
            for _ in 0..2 {
                seat.controls.asked.push("side 2".to_owned());
                seat.steps(30);
            }
        }
        let mut seen = (0, 0, 0);
        // To the middle, where everybody meets.
        let start = std::time::Instant::now();
        let ticks = seat.tick;
        for round in 0..30 {
            let ends = [DVec3::ZERO, DVec3::new(12.0, 0.0, -9.0), DVec3::new(-12.0, 0.0, 9.0)];
            seat.walk_to(ends[round % 3], 150);
            seat.hold(&["Mouse0"]);
            seat.steps(40);
            let scene = seat.step().unwrap();
            let most = (scene.bodies.len(), scene.puffs.len(), scene.lights.len());
            seen = (seen.0.max(most.0), seen.1.max(most.1), seen.2.max(most.2));
        }
        let each = start.elapsed().as_secs_f64() * 1000.0 / f64::from(seat.tick - ticks);
        println!("side {side}: most at once {seen:?}, {each:.2} ms for a tick of the server and a picture");
        assert!(seen.0 > 20 && seen.1 > 20, "nothing happened: {seen:?}");
        assert!(each < 6.0, "too slow: {each:.2} ms");
    }
}

/// Whoever finds no room is shown by its coarse model text for the rest of the game.
#[test]
fn all_models_fit_on_the_card_together() {
    #[derive(Default)]
    struct Count(usize, usize, u32);
    impl das_render::Card for Count {
        fn add_skin(&mut self, holes: bool) -> Result<das_render::SkinNumber, String> {
            (self.0, self.1) = (self.0 + 1, self.1 + 1 + usize::from(holes));
            Ok(das_render::SkinNumber::new(0))
        }
        fn fill_skin(&mut self, _: (das_render::SkinNumber, bool), _: usize, _: &das_asset::Size) {}
        fn add_packed(&mut self, _: &das_asset::Packed) -> das_render::MeshId {
            self.2 += 1;
            das_render::MeshId(self.2)
        }
    }
    // In the files, but nothing in the game asks for them any more.
    const LEFT: [&str; 2] = ["drill", "station core"];
    let (mut all, mut told) = (Count::default(), String::new());
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut files: Vec<_> = std::fs::read_dir(folder).unwrap().map(|file| file.unwrap().path()).collect();
    files.sort();
    for file in files.iter().filter(|file| file.extension().is_some_and(|it| it == "pack")) {
        let (pack, before) = (das_render::Pack::default(), (all.0, all.1));
        let (packed, mut plain) = (std::fs::read(file).unwrap(), Vec::new());
        std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&packed[..]), &mut plain).unwrap();
        let mut arriving = das_asset::Arriving::default();
        let Some(das_asset::Part::Contents(inside)) = arriving.more(&plain).unwrap().into_iter().next()
        else {
            panic!("{} does not begin with what is in it", file.display())
        };
        let name = file.file_stem().unwrap().display().to_string();
        for shape in &inside.shapes {
            if !LEFT.contains(&shape.name.as_str())
                && !LEFT.contains(&format!("{name} {}", shape.name).as_str())
            {
                pack.ask(&shape.name);
            }
        }
        pack.more(&plain).unwrap();
        while pack.take_one(&mut all).unwrap() {}
        told += &format!(
            "{}: {} skins, {} pictures\n",
            file.file_stem().unwrap().display(),
            all.0 - before.0,
            all.1 - before.1
        );
    }
    println!("{told}{} skins in {} pictures", all.0, all.1);
    assert!(
        all.0 <= das_render::SkinNumber::MOST && all.1 <= 2048,
        "{} skins in {} pictures are too many:\n{told}",
        all.0,
        all.1
    );
}
