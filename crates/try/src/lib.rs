//! Plays a game as browsers would, only without a page and a graphics card. For a game's own tests.
//!
//! ```ignore
//! let mut game = Play::<MyView, MyRules>::new(1);
//! game.steps(60);
//! game.seats[0].hold(&["KeyW"]);
//! game.steps(120);
//! assert_eq!(game.seats[0].page.value("mode"), "walks");
//! ```
//!
//! Every picture is checked for what a graphics card would choke on. Whatever happens in a match must be possible to
//! show.

use das_client::{Controls, Keys, Models, Page, Session, View, scene};
use das_entity::World;
use das_place::Spot;
use das_render::{MeshId, Packed, Scene};
use das_server::{Host, OtherEnd, Rules, link};
use das_sound::Clips;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
};

/// A server with some players.
pub struct Play<V: View, R: Rules<Game = V::Game>> {
    pub host: Host<R>,
    pub seats: Vec<Seat<V>>,
    /// Ticks that a message takes each way. 3 are 50 ms.
    pub delay: u32,
}

/// One player and their browser.
pub struct Seat<V: View> {
    pub session: Session<V::Game>,
    pub view: V,
    pub page: Page,
    pub controls: Controls,
    /// The last picture, if there was anything to see.
    pub scene: Option<Scene>,
    end: OtherEnd,
    up: VecDeque<(u32, Vec<u8>)>,
    down: VecDeque<(u32, Vec<u8>)>,
    tick: u32,
    /// Meshes from the start. Those made later come and go.
    meshes: u32,
    /// Every mesh that was made later and is still there.
    pub made: BTreeMap<MeshId, Arc<Packed>>,
    orders: VecDeque<(u32, MeshId, Packed)>,
    /// Bytes from the server so far.
    pub heard: usize,
}

impl<V: View, R: Rules<Game = V::Game>> Play<V, R> {
    pub fn new(players: usize) -> Self {
        Self::on(Host::new(), players)
    }

    /// With a host that is not at its start any more.
    pub fn on(host: Host<R>, players: usize) -> Self {
        let mut play = Self { host, seats: Vec::new(), delay: 3 };
        (0..players).for_each(|_| play.join());
        play
    }

    pub fn join(&mut self) {
        let (server, end) = link();
        self.host.connect(server);
        // The same seat is the same person, also in a world that was kept.
        self.seats.push(Seat::new(end, self.seats.len() as u8 + 1));
    }

    /// One tick on the server, and one tick and one picture for everyone.
    pub fn step(&mut self) {
        self.host.step();
        self.seats.iter_mut().for_each(|seat| seat.step(self.delay));
    }

    pub fn steps(&mut self, count: u32) {
        (0..count).for_each(|_| self.step());
    }

    /// Goes on until something is true. Says so if it never is.
    pub fn until(&mut self, what: &str, most: u32, mut done: impl FnMut(&mut Self) -> bool) {
        for _ in 0..most {
            if done(self) {
                return;
            }
            self.step();
        }
        panic!("after {most} ticks still not: {what}");
    }
}

impl<V: View> Seat<V> {
    fn new(end: OtherEnd, number: u8) -> Self {
        let mut session = Session::<V::Game>::new();
        session.key = [number; 16];
        let up = VecDeque::from([(0, session.hello())]);
        let (mut view, mut page, mut meshes) = (V::default(), Page::default(), 0);
        let mut load = |mesh: &Packed| {
            assert!(!mesh.order.is_empty(), "a model is empty");
            meshes += 1;
            MeshId(meshes - 1)
        };
        let mut models = Models::coarse_only(&mut load);
        if let Err(problem) = view.start(&mut models, &mut page) {
            panic!("the view does not start: {problem}");
        }
        // They are never loaded here, so the view has to do without. But they must be there for the browser.
        for (name, _) in &models.packs {
            let path = format!("assets/{name}.pack");
            assert!(
                std::path::Path::new(&path).is_file(),
                "the view asks for {name}, but there is no {path}"
            );
        }
        let (file, names) = page.wanted_clips();
        let clips = file.map(|name| {
            let path = format!("assets/{name}.clips");
            let bytes = std::fs::read(&path)
                .unwrap_or_else(|_| panic!("the view asks for {name}, but there is no {path}"));
            Clips::read(&bytes).unwrap_or_else(|problem| panic!("{path}: {problem}"))
        });
        let clips = clips.unwrap_or_default();
        for name in names {
            assert!(
                clips.called(name).next().is_some(),
                "a sound wants the recording {name}, and no file has it"
            );
        }
        let keys = Keys::new(V::actions()).unwrap_or_else(|problem| panic!("{problem}"));
        let controls = Controls { locked: true, aspect: 1.6, keys, ..Controls::default() };
        let (down, made) = (VecDeque::new(), BTreeMap::new());
        let orders = VecDeque::new();
        Self {
            session,
            view,
            page,
            controls,
            scene: None,
            end,
            up,
            down,
            tick: 0,
            meshes,
            made,
            orders,
            heard: 0,
        }
    }

    pub fn world(&self) -> &World {
        &self.session.world
    }

    /// Where the player is, as their browser guesses it.
    pub fn spot(&self) -> Spot {
        self.world().get_or_default::<Spot>(self.session.me)
    }

    /// A short press of a key or a mouse button, such as `KeyF` or `Mouse0`, or of whatever does an action.
    pub fn press(&mut self, key: &str) {
        self.controls.push(key, 1.0);
        self.controls.push(key, 0.0);
    }

    /// Keeps these down, and nothing else.
    pub fn hold(&mut self, keys: &[&str]) {
        self.controls.let_go();
        keys.iter().for_each(|key| self.controls.push(key, 1.0));
    }

    /// Turns the head this far with the mouse, in radians.
    pub fn turn(&mut self, left: f32, up: f32) {
        self.controls.turn_by(left, up);
    }

    /// Moves the mouse, in screen points. To the right and down is more than 0.
    pub fn mouse(&mut self, right: f32, down: f32) {
        self.controls.mouse.0 += right;
        self.controls.mouse.1 += down;
    }

    fn step(&mut self, delay: u32) {
        let now = f64::from(self.tick) / 60.0;
        self.down.extend(self.end.from.try_iter().map(|message| (self.tick + delay, message)));
        while let Some((_, message)) = self.down.pop_front_if(|(when, _)| *when <= self.tick) {
            self.heard += message.len();
            let answer = self.session.receive(&message, now).unwrap_or_else(|problem| panic!("{problem}"));
            self.up.extend(answer.map(|answer| (self.tick + delay, answer)));
        }
        let (view, controls) = (&mut self.view, &mut self.controls);
        self.page.show_keys(&controls.keys, controls.pad);
        view.look(controls, &self.session.world, self.session.me);
        (controls.mouse, controls.wheel) = ((0.0, 0.0), 0.0);
        controls.asked.clear();
        controls.struck.clear();
        let inputs = self.session.act(now, |world, me| {
            let input = view.control(controls, world, me);
            controls.pressed.clear();
            input
        });
        self.up.extend(inputs.map(|inputs| (self.tick + delay, inputs)));
        while let Some((_, message)) = self.up.pop_front_if(|(when, _)| *when <= self.tick) {
            let _ = self.end.to.try_send(message);
        }
        self.tick += 1;
        // Other threads make what was ordered. Here it takes as long as a message to the server.
        while let Some((_, id, mesh)) = self.orders.pop_front_if(|(when, ..)| *when <= self.tick) {
            self.check_mesh(id, &mesh);
            self.view.made(id, &mesh);
        }
        self.scene = scene(&mut self.view, &self.session, now, &mut self.page);
        if let Some(scene) = self.scene.take() {
            self.check(&scene);
            for (id, order) in &scene.orders {
                let mesh =
                    V::help(order).unwrap_or_else(|problem| panic!("{id:?} cannot be made: {problem}"));
                self.orders.push_back((self.tick + delay.max(1), *id, mesh));
            }
            self.scene = Some(scene);
        }
    }

    fn check_mesh(&mut self, id: MeshId, mesh: &Packed) {
        let points = mesh.points.len() / 40;
        assert!(mesh.order.iter().all(|i| (*i as usize) < points), "{id:?} is damaged");
        self.made.insert(id, Arc::new(mesh.clone()));
    }

    /// Nothing that a graphics card would choke on, and nothing that is drawn with a mesh that is not there.
    fn check(&mut self, scene: &Scene) {
        for (id, mesh) in &scene.meshes {
            match mesh {
                Some(mesh) => self.check_mesh(*id, mesh),
                None => drop(self.made.remove(id)),
            }
        }
        assert!(scene.eye.at.is_finite(), "the eye is nowhere");
        for body in &scene.bodies {
            assert!(body.at.is_finite() && body.scale.is_finite() && body.tint.is_finite(), "{body:?}");
            let known = body.mesh.0 < self.meshes || self.made.contains_key(&body.mesh);
            assert!(known, "nothing was loaded as {:?}: {body:?}", body.mesh);
            assert!(body.bones.end as usize <= scene.bones.len(), "{body:?} has bones that are not there");
        }
        let bones = scene.bones.iter().flatten().flatten();
        assert!(bones.into_iter().all(|part| part.is_finite() && part.abs() < 100.0), "a bone flew away");
        assert!(
            scene.puffs.iter().all(|puff| puff.at.is_finite() && puff.size.is_finite()),
            "a puff is nowhere"
        );
        assert!(
            scene.streams.iter().all(|p| p.at.is_finite() && p.side.is_finite() && p.flow.is_finite()),
            "a river is nowhere"
        );
        assert!(scene.lights.iter().all(|light| light.at.is_finite() && light.strength.is_finite()));
        // Two things with one name would trade places from one picture to the next.
        let items = scene.items.iter().map(|item| item.id);
        let bodies = scene.bodies.iter().map(|body| body.id);
        let rough = scene.rough.iter().map(|rough| rough.id);
        let mut ids: Vec<u64> = items.chain(bodies).chain(rough).filter(|id| *id != 0).collect();
        ids.sort_unstable();
        if let Some(twice) =
            ids.windows(2).find(|two| !cfg!(fault = "names_are_never_compared") && two[0] == two[1])
        {
            let id = twice[0];
            let items = scene
                .items
                .iter()
                .map(|item| (item.id, format!("a shape of {:?} at {:?}", item.size, item.at)));
            let bodies =
                scene.bodies.iter().map(|body| (body.id, format!("{:?} at {:?}", body.mesh, body.at)));
            let rough =
                scene.rough.iter().map(|rough| (rough.id, format!("something rough at {:?}", rough.at)));
            let all = items.chain(bodies).chain(rough).filter(|(own, _)| *own == id).map(|(_, what)| what);
            let what = all.collect::<Vec<_>>().join(", and ");
            panic!("two things have the same id {id:#x} in tick {}: {what}", self.tick);
        }
    }
}
