//! Small promises that are easy to break. Most were found by an agent that planted bugs without seeing our tests.

use das_client::Session;
use das_entity::*;
use das_game::read_input;
use das_math::{DVec3, Quat, Vec3};
use das_net::*;
use das_place::{Place, Spot, seen_from};
use das_server::*;
use mini::*;

#[path = "../../server/tests/mini/mod.rs"]
mod mini;

const T: f64 = 1.0 / 60.0;
struct Play {
    h: Host<MiniRules>,
    end: OtherEnd,
    s: Session<Mini>,
    now: f64,
    wish: Push2,
}
fn play() -> Play {
    let mut h = Host::<MiniRules>::new().recorded();
    let (l, end) = link();
    h.connect(l);
    let s = Session::<Mini>::new();
    end.to.send(s.hello()).unwrap();
    let mut p = Play { h, end, s, now: 1.0, wish: Push2::default() };
    for _ in 0..60 {
        p.tick();
    }
    p
}
impl Play {
    fn hear(&mut self) {
        while let Ok(m) = self.end.from.try_recv() {
            if let Some(a) = self.s.receive(&m, self.now).unwrap() {
                let _ = self.end.to.send(a);
            }
        }
    }
    fn act(&mut self) {
        let w = self.wish;
        if let Some(m) = self.s.act(self.now, |_, _| w) {
            let _ = self.end.to.send(m);
        }
    }
    fn tick(&mut self) {
        self.h.step();
        self.hear();
        self.now += T;
        self.act();
    }
    fn set(&mut self, e: Entity, path: &str, v: Value) {
        self.h.change(Change::Set { entity: e, path: path.into(), value: v }).unwrap();
    }
    fn other(&self) -> Entity {
        let me = self.s.me;
        self.h.world.view::<(&Spot, &Mark)>().find(|(e, _)| *e != me).unwrap().0
    }
    fn place(&self) -> Entity {
        self.h.world.view::<&Place>().next().unwrap().0
    }
}

#[test]
fn inputs_work_after_going_back() {
    let mut p = play();
    for _ in 0..200 {
        p.tick();
    }
    let t = p.h.world.tick;
    for _ in 0..200 {
        p.tick();
    }
    p.h.go_back(t).unwrap();
    p.wish.x = 0.1;
    for _ in 0..60 {
        p.tick();
    }
    assert!(p.h.world.get::<Spot>(p.s.me).unwrap().at.x > 3.0);
}
/// How far the picture of us jumps when packets are heard, in metres and radians, in the 60 ticks after edits.
fn jump(p: &mut Play, edits: &[(u32, &str, Value)]) -> (f64, f32) {
    let me = p.s.me;
    let mut worst = (0.0_f64, 0.0_f32);
    for i in 0..60 {
        for (at, path, v) in edits {
            if *at == i {
                p.set(me, path, *v);
            }
        }
        p.h.step();
        let a = p.s.shown(me, p.now).unwrap();
        p.hear();
        let b = p.s.shown(me, p.now).unwrap();
        worst = (worst.0.max(a.at.distance(b.at)), worst.1.max(a.turn.angle_to(b.turn)));
        p.now += T;
        p.act();
    }
    worst
}

#[test]
fn turning_is_even_on_a_screen_that_is_faster_than_the_server() {
    let mut p = play();
    // The mouse turns by the same amount in every picture, and the game shows at once what no tick has used yet.
    let (each, mut waiting, mut before) = (0.02_f32, 0.0_f32, None::<Quat>);
    for picture in 0..300 {
        p.now += 1.0 / 144.0;
        if picture % 12 < 5 {
            p.h.step();
            p.hear();
        }
        waiting += each;
        let _ =
            p.s.act(p.now, |_, _| Push2 { turn: std::mem::take(&mut waiting), ..Push2::default() })
                .map(|m| p.end.to.send(m));
        let eye = p.s.shown(p.s.me, p.now).unwrap().turn * Quat::around(Vec3::Y, waiting);
        if let Some(before) = before.filter(|_| picture > 60) {
            let step = before.angle_to(eye);
            assert!((step - each).abs() < 0.004, "picture {picture} turns by {step} and not by {each}");
        }
        before = Some(eye);
    }
}

#[test]
fn corrections_about_two_axes_are_smooth() {
    let mut p = play();
    let q = |a: Vec3, r| Value::Quat(Quat::around(a, r));
    jump(&mut p, &[(0, "Spot.turn", q(Vec3::Y, 1.2))]);
    let w = jump(&mut p, &[(0, "Spot.turn", q(Vec3::X, 1.0))]);
    assert!(w.1 < 0.02, "{w:?}");
}

#[test]
fn a_correction_during_another_is_smooth() {
    let mut p = play();
    let at = |x| Value::DVec3(DVec3::new(x, 0.0, 0.0));
    let w = jump(&mut p, &[(0, "Spot.at", at(1.0)), (3, "Spot.at", at(1.5))]);
    assert!(w.0 < 0.05, "{w:?}");
}

/// Where we are drawn, seen from outside of everything.
fn seen_outside(p: &Play) -> Spot {
    let shown = p.s.shown(p.s.me, p.now).unwrap();
    let (at, turn) = seen_from(&p.s.world, &shown, Entity::NONE);
    Spot { at, turn, place: Entity::NONE }
}

#[test]
fn a_wrong_guess_about_a_door_is_smooth() {
    let mut p = play();
    let (me, place) = (p.s.me, p.place());
    // The server says that we stand inside, 30 cm from where we thought we were outside.
    let truth = Spot { at: DVec3::new(0.3, 0.0, 0.0), ..Spot::default() };
    let (at, turn) = seen_from(&p.h.world, &truth, place);
    p.set(me, "Spot.place", Value::Entity(place));
    p.set(me, "Spot.at", Value::DVec3(at));
    p.set(me, "Spot.turn", Value::Quat(turn));
    let mut worst = 0.0_f64;
    for _ in 0..60 {
        p.h.step();
        let before = seen_outside(&p);
        p.hear();
        worst = worst.max(before.at.distance(seen_outside(&p).at));
        p.now += T;
        p.act();
    }
    assert_eq!(p.s.world.get::<Spot>(me).unwrap().place, place);
    assert!(worst < 0.02, "the picture jumped {worst} m");
    assert!(seen_outside(&p).at.distance(truth.at) < 0.01, "it never got to where we are");
}

#[test]
fn a_correction_goes_along_through_a_door() {
    let mut p = play();
    let me = p.s.me;
    p.set(me, "Spot.at", Value::DVec3(DVec3::new(1.0, 0.0, 0.0)));
    let (mut last, mut worst, mut crossed) = (seen_outside(&p).at, 0.0_f64, false);
    for _ in 0..60 {
        p.h.step();
        p.hear();
        p.now += T;
        // As soon as the news is there, most of the metre is still to be smoothed away.
        p.wish.enter = u32::from(p.s.corrections.wrong > 0);
        p.act();
        let at = seen_outside(&p).at;
        worst = worst.max(at.distance(last));
        last = at;
        crossed |= p.s.world.get::<Spot>(me).unwrap().place != Entity::NONE;
    }
    assert!(crossed && last.distance(DVec3::new(1.0, 0.0, 0.0)) < 0.01, "{last:?}");
    // It fades by two fifths in each tick.
    assert!(worst < 0.45, "the picture jumped {worst} m");
}

#[test]
fn others_keep_their_facing_when_they_cross() {
    let mut p = play();
    let (o, place) = (p.other(), p.place());
    let mut x = 5.0;
    let mut inside = false;
    let mut last: Option<Quat> = None;
    let mut worst = 0.0_f32;
    for i in 0..120 {
        x += 0.02;
        let outer = Spot { at: DVec3::new(x, 0.0, 0.0), ..Spot::default() };
        if i == 60 {
            inside = true;
            p.set(o, "Spot.place", Value::Entity(place));
        }
        if inside {
            let (at, turn) = seen_from(&p.h.world, &outer, place);
            p.set(o, "Spot.at", Value::DVec3(at));
            p.set(o, "Spot.turn", Value::Quat(turn));
        } else {
            p.set(o, "Spot.at", Value::DVec3(outer.at));
        }
        p.tick();
        let s = p.s.shown(o, p.now).unwrap();
        let (_, turn) = seen_from(&p.s.world, &s, Entity::NONE);
        if let Some(l) = last {
            worst = worst.max(l.angle_to(turn));
        }
        last = Some(turn);
    }
    assert!(worst < 0.05, "{worst}");
}

#[test]
fn a_page_that_slept_does_not_catch_up() {
    let mut p = play();
    p.wish.x = 0.1;
    for _ in 0..600 {
        p.h.step();
    }
    p.now += 10.0;
    p.act();
    assert!(p.s.ahead() < 20, "{}", p.s.ahead());
}

#[test]
fn stepping_across_is_not_blended() {
    let mut p = play();
    p.wish.enter = 1;
    p.act();
    p.wish.enter = 1;
    p.now += T;
    p.act();
    // Until the tick in which it steps across, and then a third of the way to the next.
    let place = p.place();
    let me = p.s.me;
    assert_eq!(p.s.world.get::<Spot>(me).unwrap().place, place);
    let s = p.s.shown(me, p.now + T / 3.0).unwrap();
    let truth = *p.s.world.get::<Spot>(me).unwrap();
    assert!(s.at.distance(truth.at) < 1.0, "{s:?} {truth:?}");
}

#[test]
fn the_newest_inputs_are_sent() {
    let mut p = play();
    let mut m = None;
    for i in 0..30 {
        p.wish.x = i as f32;
        p.now += T;
        let w = p.wish;
        if let Some(b) = p.s.act(p.now, |_, _| w) {
            m = Some((b, i));
        }
    }
    let (b, i) = m.unwrap();
    let FromPlayer::Inputs { inputs, .. } = FromPlayer::from_bytes(&b).unwrap() else { panic!() };
    assert_eq!(read_input::<Push2>(inputs.last().unwrap()).unwrap().x, i as f32);
}

#[test]
fn who_comes_back_does_not_fly_in() {
    let mut p = play();
    let o = p.other();
    let at = |x| Value::DVec3(DVec3::new(x, 0.0, 0.0));
    for i in 0..30 {
        p.set(o, "Spot.at", at(5.0 + f64::from(i) * 0.01));
        p.tick();
    }
    p.set(o, "Spot.at", at(5000.0));
    for _ in 0..60 {
        p.tick();
    }
    assert!(!p.s.world.is_alive(o));
    p.set(o, "Spot.at", at(-50.0));
    for _ in 0..30 {
        p.tick();
        if let Some(s) = p.s.shown(o, p.now) {
            assert!(s.at.distance(DVec3::new(-50.0, 0.0, 0.0)) < 0.01, "{s:?}");
        }
    }
}

#[test]
fn still_things_start_moving_smoothly() {
    let mut most = 0.0_f64;
    for phase in 0..3 {
        let mut p = play();
        let o = p.other();
        for _ in 0..300 + phase {
            p.tick();
        }
        let (mut last, mut worst) = (5.0_f64, 0.0_f64);
        for i in 0..60 {
            p.set(o, "Spot.at", Value::DVec3(DVec3::new(5.0 + f64::from(i + 1) * 0.1, 0.0, 0.0)));
            p.tick();
            let x = p.s.shown(o, p.now).unwrap().at.x;
            worst = worst.max((x - last).abs());
            last = x;
        }
        println!("{worst}");
        most = most.max(worst);
    }
    assert!(most < 0.16, "{most}");
}

#[test]
fn every_edit_in_a_paused_world_is_shown() {
    use das_entity::World;
    // What `serve` does for edits while paused: Host::change, then Host::send, with the tick standing still.
    let mut w: World = das_game::new_world::<Mini>();
    w.tick = 40;
    let me = w.spawn((Spot::default(), Mark::default()));
    let o = w.spawn((Spot { at: DVec3::new(5.0, 0.0, 0.0), ..Spot::default() }, Mark::default()));
    let (mut near, mut v, mut s) = (Nearby::default(), Viewer::new(me), Session::<Mini>::new());
    s.receive(&ToPlayer::Welcome { player: me, tick: 40, ticks_per_second: 60, start: 0 }.to_bytes(), 1.0)
        .unwrap();
    let mut now = 1.0;
    let mut send = |w: &World, s: &mut Session<Mini>, now: f64| {
        near.refresh(w);
        let rel = [(me, 10.0), (o, 1.0)];
        let b = v.update(w, &near, &rel, Used::default(), 1600);
        let m = s.receive(&ToPlayer::Update(b).to_bytes(), now).unwrap().unwrap();
        if let FromPlayer::Got { newest, before } = FromPlayer::from_bytes(&m).unwrap() {
            v.confirm(newest, before);
        }
    };
    for _ in 0..30 {
        w.tick += 1;
        send(&w, &mut s, now);
        now += T;
        let _ = s.act(now, |_, _| Push2::default());
    }
    for x in [6.0, 7.0] {
        w.tick += 1;
        w.write(o, "Spot.at", Value::DVec3(DVec3::new(x, 0.0, 0.0))).unwrap();
        w.tick -= 1;
        for _ in 0..60 {
            send(&w, &mut s, now);
            now += T;
            let _ = s.act(now, |_, _| Push2::default());
        }
        assert_eq!(s.world.get::<Spot>(o).unwrap().at.x, x);
        assert_eq!(s.shown(o, now).unwrap().at.x, x, "drawn somewhere else than the browser knows it is");
    }
}

/// Updates are datagrams and the welcome is not, so either can be first.
#[test]
fn what_overtakes_the_welcome_comes_again() {
    let mut w = das_game::new_world::<Mini>();
    w.tick = 40;
    let me = w.spawn((Spot::default(), Mark::default()));
    let other = w.spawn((Spot { at: DVec3::new(5.0, 0.0, 0.0), ..Spot::default() }, Mark::default()));
    let (mut near, mut v, mut s) = (Nearby::default(), Viewer::new(Entity::NONE), Session::<Mini>::new());
    // Joining, and twice a world that was changed as a whole.
    for round in 0..3 {
        v.restart(me);
        let welcome = ToPlayer::Welcome { player: me, tick: w.tick, ticks_per_second: 60, start: v.start() };
        for step in 0..40 {
            if step == 5 {
                s.receive(&welcome.to_bytes(), f64::from(w.tick) * T).unwrap();
            }
            w.tick += 1;
            // Something about each of them is new all the time, so they are never sent as a whole again.
            for (who, x) in [(me, 0.0), (other, 5.0)] {
                w.get_mut::<Spot>(who).unwrap().at = DVec3::new(x, 0.0, f64::from(w.tick) * 0.01);
            }
            near.refresh(&w);
            let bytes = v.update(&w, &near, &[(me, 10.0), (other, 1.0)], Used::default(), 1600);
            let answer = s.receive(&ToPlayer::Update(bytes).to_bytes(), f64::from(w.tick) * T).unwrap();
            if let Some(Ok(FromPlayer::Got { newest, before })) = answer.map(|m| FromPlayer::from_bytes(&m)) {
                v.confirm(newest, before);
            }
        }
        for who in [me, other] {
            assert!(s.world.has::<Mark>(who), "start {round}: only later changes of {who:?} got through");
        }
    }
}

#[test]
fn news_about_us_does_not_wait_for_the_picture_of_others() {
    let mut p = play();
    let (me, other) = (p.s.me, p.other());
    let spot = *p.h.world.get::<Spot>(me).unwrap();
    // A spot stands in for a hit here: it names somebody too.
    for who in [other, me] {
        announce(&mut p.h.world, spot, 100.0, Entity::NONE, Spot { place: who, ..spot });
    }
    let mut heard = Vec::new();
    for tick in 0..12 {
        p.tick();
        let news: Vec<Spot> = p.s.happening::<Spot>().map(|(_, news)| news).collect();
        heard.extend(news.iter().map(|news| (news.place, tick)));
    }
    let when = |who| heard.iter().find(|(place, _)| *place == who).expect("never heard").1;
    assert_eq!(heard.len(), 2, "each is heard once: {heard:?}");
    assert!(
        when(me) <= 1 && when(other) >= when(me) + 2,
        "ours after {}, theirs after {}",
        when(me),
        when(other)
    );
}

/// Looks from the player's own eyes, and says where the picture was taken from.
#[derive(Default)]
struct Eyes;
impl das_client::View for Eyes {
    type Game = Mini;
    fn look(&mut self, _: &das_client::Controls, _: &World, _: Entity) {}
    fn control(&mut self, _: &das_client::Controls, _: &World, _: Entity) -> Push2 {
        Push2::default()
    }
    fn camera(&self, session: &Session<Mini>, now: f64) -> Option<das_client::Camera> {
        Some(das_client::Camera { spot: session.shown(session.me, now)?, field_of_view: 1.0 })
    }
}

#[test]
fn a_film_camera_takes_the_picture_and_gives_it_back() {
    use das_client::{Film, View, scene};
    let mut p = play();
    let (me, other, now) = (p.s.me, p.other(), p.now);
    let mut page = das_client::Page::default();
    let own = Eyes.camera(&p.s, now).unwrap().spot.at;
    p.s.film = Film::read("at 3 9 1 to 3 0 1.5 | 2 at 5 9 1 to 5 0 1.5 wide 40", me).unwrap();
    p.s.film.as_mut().unwrap().begin(now);
    let seen = scene(&mut Eyes, &p.s, now + 2.0, &mut page).unwrap().eye;
    assert!(seen.at.distance(DVec3::new(5.0, 9.0, 1.0)) < 1e-4, "{:?}", seen.at);
    assert!((seen.field_of_view.to_degrees() - 40.0).abs() < 0.01);
    // It goes along with somebody, and ends when they are gone.
    p.s.film = Film::read(&format!("with {other} from 0 2 3"), me).unwrap();
    let body = p.s.shown(other, now).unwrap();
    let seen = scene(&mut Eyes, &p.s, now, &mut page).unwrap().eye;
    assert!(seen.at.distance(body.at + body.turn.turn(Vec3::new(0.0, 2.0, 3.0)).wide()) < 1e-3);
    p.s.film = Film::read("with e4000 from 0 2 3", me).unwrap();
    assert!(scene(&mut Eyes, &p.s, now, &mut page).unwrap().eye.at.distance(own) < 1e-6, "nobody is there");
    p.s.film = None;
    assert!(scene(&mut Eyes, &p.s, now, &mut page).unwrap().eye.at.distance(own) < 1e-6);
}

/// A camera that goes on while its picture is put together, as those do that follow somebody.
#[derive(Default)]
struct Moving {
    up: f64,
    asked: Option<DVec3>,
}
impl das_client::View for Moving {
    type Game = Mini;
    fn look(&mut self, _: &das_client::Controls, _: &World, _: Entity) {}
    fn control(&mut self, _: &das_client::Controls, _: &World, _: Entity) -> Push2 {
        Push2::default()
    }
    fn camera(&self, session: &Session<Mini>, now: f64) -> Option<das_client::Camera> {
        let mut spot = session.shown(session.me, now)?;
        spot.at.y += self.up;
        Some(das_client::Camera { spot, field_of_view: 1.0 })
    }
    fn show(
        &mut self,
        session: &Session<Mini>,
        now: f64,
        _: &mut das_render::Scene,
        _: &mut das_client::Page,
    ) {
        self.up += 0.1;
        self.asked = self.looks_from(session, now).map(|camera| camera.spot.at);
    }
}

#[test]
fn a_picture_has_one_camera_even_if_that_moves() {
    let p = play();
    let (mut view, mut page) = (Moving::default(), das_client::Page::default());
    let first = das_client::scene(&mut view, &p.s, p.now, &mut page).unwrap().eye.at;
    assert_eq!(view.asked, Some(first), "what a game adds would be drawn from somewhere else");
    let second = das_client::scene(&mut view, &p.s, p.now, &mut page).unwrap().eye.at;
    assert!((second.y - first.y - 0.1).abs() < 1e-6, "the next picture is from the new place");
    assert_eq!(view.asked, Some(second));
}
