//! What Farreach looks and sounds like, and how it is controlled. Nothing here decides anything: the server does.

mod animals;
mod effects;
mod looks;
mod people;

use das_client::{Action, Camera, Controls, Heard, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_forces::{Driven, Mass};
use das_ground::{Fallen, Lands, Shell};
use das_ground_view::GroundView;
use das_items::{Bag, Making, Offer, Offered, Slot, Trade, trade, weight};
use das_machines::{Machine, Machines, can_build, look_at};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{EasedSteps, EasedView, Legs, Walker, eyes_after};
use das_nature::{Nature, Outdoors};
use das_net::name_from;
use das_physics::{Ground, Space, What, layer};
use das_place::{Spot, seen_from};
use das_render::{Body, MeshId, Packed, Scene};
use das_stories::{Talking, answers, counted, open, said};
use das_weather::Weather;
use farreach_shared::{
    Boom, CINDER, Choice, Crate, DRIFTER, Dug, FITTINGS, Farreach, Fitting, Haul, Input, Jump, MOSS, Noise,
    Note, Pilot, REACH, Rock, Star, SuitLamp, WOOD, Wreck, arm_ahead, breeze, button, door_ahead, fly,
    is_here, kinds, noise,
    tale::{Bench, ITEMS, Keeper, Order, SCENES, STORY, TICK, asks, near, partner},
    why,
};
use std::fmt::Write as _;

/// Lamps on people that light the world around them.
const SUIT_LAMPS: usize = 8;
const FIELD_OF_VIEW: f32 = 1.25;
/// The places in the hand for charges and for the drill, after all kinds of parts.
const CHARGES: u16 = kinds::KINDS.len() as u16 + 1;
const DRILL: u16 = CHARGES + 1;
/// The keys that take something into the hand, and what they are called.
const HAND: [(&str, &str); CHARGES as usize] = [
    ("Digit1", "1"),
    ("Digit2", "2"),
    ("Digit3", "3"),
    ("Digit4", "4"),
    ("Digit5", "5"),
    ("Digit6", "6"),
    ("Digit7", "7"),
    ("Digit8", "8"),
    ("Digit9", "9"),
    ("Digit0", "0"),
    ("Minus", "-"),
    ("BracketRight", "]"),
    ("BracketLeft", "["),
    ("Backslash", "\\"),
    ("Semicolon", ";"),
    ("Quote", "'"),
    ("Equal", "="),
];
/// Numbers for meshes of ground. Those of ships start from 0.
const GROUND_MESHES: u32 = 1 << 24;

/// What the player can do. They can choose other keys.
const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Ahead", keys: &["KeyW", "StickUp"] },
    Action { name: "back", says: "Back", keys: &["KeyS", "StickDown"] },
    Action { name: "left", says: "Left", keys: &["KeyA", "StickLeft"] },
    Action { name: "right", says: "Right", keys: &["KeyD", "StickRight"] },
    Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
    Action { name: "rise", says: "Fly up", keys: &["Space", "PadA"] },
    Action { name: "sink", says: "Fly down", keys: &["KeyC", "PadB"] },
    Action { name: "run", says: "Run", keys: &["ShiftLeft", "LeftStick"] },
    Action { name: "crouch", says: "Crouch", keys: &["ControlLeft", "KeyC", "PadB"] },
    Action { name: "roll-left", says: "Roll left", keys: &["KeyQ", "LeftBumper"] },
    Action { name: "roll-right", says: "Roll right", keys: &["KeyE", "RightBumper"] },
    Action { name: "use", says: "Build or dig", keys: &["Mouse0", "RightTrigger"] },
    Action { name: "other", says: "Take away or fill", keys: &["Mouse2", "LeftTrigger"] },
    Action { name: "sit", says: "Talk, fly a ship, or stand up", keys: &["KeyF", "PadX"] },
    Action { name: "next", says: "Next part", keys: &["PadRight"] },
    Action { name: "last", says: "Last part", keys: &["PadLeft"] },
    Action { name: "drill", says: "Drill", keys: &["KeyG"] },
    Action { name: "turn", says: "Turn the part", keys: &["KeyR", "PadUp"] },
    Action { name: "tip", says: "Tip the part over", keys: &["KeyT", "PadDown"] },
    Action { name: "colour", says: "Colour", keys: &["KeyV", "PadView"] },
    Action { name: "lamp", says: "Lamp", keys: &["KeyL", "PadY"] },
    Action { name: "bag", says: "Bag and tasks", keys: &["KeyI"] },
    Action { name: "home", says: "Back to the station", keys: &["KeyH"] },
    Action { name: "star", says: "Jump to a star", keys: &["KeyJ", "RightStick"] },
];

pub struct FarreachView {
    looks: Option<looks::Looks>,
    animals: Option<animals::Animals>,
    people: Option<people::People>,
    ground: GroundView,
    effects: effects::Effects,
    flashlight: das_effects::Flashlight,
    /// When the last picture was made.
    before: f64,
    ears: das_ears::Ears,
    nature: Nature,
    /// How much of what is around the ear is open.
    open: f32,
    /// Looked since the last tick. Shown at once, and part of the next input.
    left: f32,
    up: f32,
    stairs: EasedSteps,
    /// Into the pilot's seat and out of it.
    views: EasedView,
    /// What is in the hand.
    choice: Choice,
    locked: bool,
    bag_open: bool,
    talks: bool,
    /// In a scene.
    watches: bool,
    film: das_scenes::Sounds,
    /// The slot that goes where the next click is.
    picked: Option<usize>,
    /// What was chosen in a menu, one for each tick.
    orders: std::collections::VecDeque<Order>,
    /// What the page says for a while, and until when.
    note: (&'static str, f64),
    /// The helm at the last picture, to hear when somebody sits down.
    sat: bool,
}

impl Default for FarreachView {
    fn default() -> Self {
        Self {
            looks: None,
            animals: None,
            people: None,
            ground: GroundView::new(GROUND_MESHES),
            effects: effects::Effects::default(),
            flashlight: das_effects::Flashlight::default(),
            before: 0.0,
            ears: das_ears::Ears::default(),
            nature: Nature::default(),
            open: 1.0,
            left: 0.0,
            up: 0.0,
            stairs: EasedSteps::default(),
            views: EasedView::default(),
            choice: Choice { kind: kinds::BLOCK, turn: 0, color: 1 },
            locked: false,
            bag_open: false,
            talks: false,
            watches: false,
            film: das_scenes::Sounds::default(),
            picked: None,
            orders: std::collections::VecDeque::new(),
            note: ("", 0.0),
            sat: false,
        }
    }
}

impl View for FarreachView {
    type Game = Farreach;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        self.looks = Some(looks::Looks::load(models)?);
        self.animals = Some(animals::Animals::load(models)?);
        self.people = Some(people::People::load(models)?);
        self.ground.use_pack(models.pack("nature"));
        self.ground.read_looks(CINDER)?;
        self.ground.read_looks(MOSS)?;
        self.ground.read_looks(DRIFTER)?;
        page.load_clips("farreach");
        page.load_sounds(das_nature::SOUNDS)?;
        page.load_sounds(das_fire_view::SOUNDS)?;
        page.load_sounds(include_str!("../sounds/farreach.sounds"))?;
        page.load_music(include_str!("../sounds/farreach.music"))
    }

    fn look(&mut self, controls: &Controls, world: &World, me: Entity) {
        self.locked = controls.locked;
        self.talks = world.has::<Talking>(me);
        self.watches = das_scenes::watched_by(world, me).is_some();
        if self.watches {
            if ["jump", "Escape"].iter().any(|key| controls.struck.contains(*key)) {
                self.orders.push_back(Order::Leave);
            }
            return;
        }
        self.menus(controls, world, me);
        self.left += controls.turn().0;
        self.up += controls.turn().1;
        for number in 1..=CHARGES {
            if controls.struck.contains(HAND[usize::from(number) - 1].0) {
                self.choice.kind = number;
            }
        }
        if controls.struck.contains("drill") {
            self.choice.kind = DRILL;
        }
        let (next, last) = (controls.struck.contains("next"), controls.struck.contains("last"));
        if controls.wheel != 0.0 || next || last {
            let step = if controls.wheel > 0.0 || last { DRILL - 1 } else { 1 };
            self.choice.kind = (self.choice.kind - 1 + step) % DRILL + 1;
        }
        // Around, and then which side is up.
        if controls.struck.contains("turn") {
            self.choice.turn = self.choice.turn / 4 * 4 + (self.choice.turn + 1) % 4;
        }
        if controls.struck.contains("tip") {
            self.choice.turn = (self.choice.turn + 4) % das_machines::TURNS;
        }
        if controls.struck.contains("colour") {
            self.choice.color = (self.choice.color + 1) % kinds::COLORS.len() as u8;
        }
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        let mut buttons =
            controls.buttons(&[("jump", button::JUMP), ("run", button::RUN), ("crouch", button::CROUCH)]);
        let (used, other) = match self.choice.kind {
            CHARGES => (button::BLAST, button::TAKE),
            DRILL => (0, 0),
            _ => (button::BUILD, button::TAKE),
        };
        if self.choice.kind == DRILL && !self.in_menu() {
            buttons |= controls.buttons(&[("use", button::DIG), ("other", button::POUR)]);
        }
        // Once for each press, and not for as long as they are down.
        let once = [
            ("sit", button::USE),
            ("home", button::HOME),
            ("lamp", button::LAMP),
            ("star", button::STAR),
            ("use", used),
            ("other", other),
        ];
        for (key, button) in once {
            if controls.pressed.contains(key) && (key == "sit" || !self.in_menu()) {
                buttons |= button;
            }
        }
        Input {
            right: controls.axis("right", "left"),
            ahead: controls.axis("ahead", "back"),
            rise: controls.axis("rise", "sink"),
            roll: controls.axis("roll-left", "roll-right"),
            look_left: std::mem::take(&mut self.left),
            look_up: std::mem::take(&mut self.up),
            buttons,
            choice: self.choice.packed(),
            order: self.orders.pop_front().unwrap_or(Order::None).packed(),
        }
    }

    fn camera(&self, session: &Session<Farreach>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        if let Some(shot) = das_scenes::shot(world, &SCENES, me, session.time(now), TICK) {
            return Some(Camera { spot: shot.spot, field_of_view: shot.view });
        }
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        let mut spot = eyes_after(&body, &walker, &legs, self.left, self.up);
        spot.at += self.stairs.at(&body, walker.surface, now).wide();
        let sits = fly::flies(world, me).is_some();
        if sits {
            // Sitting.
            spot.at -= (body.turn.up() * 0.35).wide();
        } else if let Some(lands) = world.derived_before::<Lands>() {
            das_ground_view::keep_clear(&lands, &mut spot);
        }
        let spot = self.views.at(u32::from(sits), spot, now);
        Some(Camera { spot, field_of_view: FIELD_OF_VIEW })
    }

    fn sees_itself(&self) -> bool {
        self.watches
    }

    fn help(order: &[u8]) -> Result<Packed, String> {
        das_ground_view::help(order)
    }

    fn made(&mut self, mesh: MeshId, made: &Packed) {
        self.ground.made(mesh, made);
    }

    fn show(&mut self, session: &Session<Farreach>, now: f64, scene: &mut Scene, page: &mut Page) {
        let Some(Camera { spot: eye, .. }) = self.camera(session, now) else { return };
        let Some(looks) = &mut self.looks else { return };
        let world = &session.world;
        if let Some(machines) = world.derived_before::<Machines>() {
            let ships = session.seen::<Machine>(&eye, now).map(|(ship, _, at, turn)| (ship, at, turn));
            let ships: Vec<_> = ships.collect();
            looks.machines(world, &machines, &ships, now, scene);
            looks::arms(world, &ships, scene);
            self.effects.roll(world, looks.wheels(), &self.ground, now);
            self.effects.engines(world, &machines, &ships, eye.turn, scene, page, now);
        }
        if let Some(lands) = world.derived_before::<Lands>() {
            for (land, weather) in world.view::<&Weather>() {
                self.ground.set_weather(land, weather, now);
            }
            for (land, weather) in world.view::<&Weather>() {
                let (from, turn) = session.eye_in(&eye, land, now);
                let up = turn.turn(from.narrow().direction_or(Vec3::Y));
                let air = das_fire_view::Outside { up, wind: turn.turn(breeze(weather, from)) };
                let tick = das_game::seconds_per_tick::<Farreach>();
                let time = session.time(now);
                let burning = das_fire_view::show(world, land, (from, turn), time, tick, &air, scene);
                das_fire_view::listen(&burning, eye.turn, page);
            }
            self.ground.show(&lands, |land| session.eye_in(&eye, land, now), scene);
            for (land, shell) in lands.all() {
                let (from, turn) = session.eye_in(&eye, land, now);
                for roar in das_ground_view::spray(shell, from, turn, now, scene) {
                    let heard = Heard { loud: roar.loud, ..Heard::from(eye.turn.inverse().turn(roar.at)) };
                    page.keep_playing(1 << 30 | roar.id, "falls", heard);
                }
            }
            // Only a world with air carries sound, and only the nearest one is close enough.
            let above = |land: Entity, shell: &Shell| {
                let from = session.eye_in(&eye, land, now).0;
                shell.field().grid.locate(from).height
            };
            let near = lands.all().filter(|(land, _)| world.get::<Weather>(*land).is_some());
            let near = near.map(|(land, shell)| (above(land, shell), land, shell));
            if let Some((high, land, shell)) = near.min_by(|a, b| a.0.total_cmp(&b.0))
                && high < 1500.0
            {
                let rain = world.get_or_default::<Weather>(land).rain;
                let outdoors = Outdoors { looks: eye.turn, sun: scene.sky.sun, rain, open: self.open };
                self.nature.listen(shell, session.eye_in(&eye, land, now), &outdoors, now, page);
                if let Some(animals) = &mut self.animals {
                    animals.show_flyers(session, &eye, now, (land, shell), (scene, page));
                }
            }
            let ground = |place: Entity, from: DVec3, to: DVec3| {
                let land = lands.of(place)?;
                let at = land.first_surface(from);
                (at.distance(from) <= to.distance(from)).then(|| (at, at.narrow().direction_or(Vec3::Y)))
            };
            if let Some(animals) = &mut self.animals {
                animals.show(session, &eye, now, &ground, (scene, page));
            }
        }
        for (who, fallen, at, turn) in session.seen::<Fallen>(&eye, now) {
            let land = world.get::<Spot>(who).map_or(Entity::NONE, |spot| spot.place);
            self.ground.show_fallen(who, fallen, land, (at, turn), scene);
        }
        for (who, rock, at, turn) in session.seen::<Rock>(&eye, now) {
            looks.rock(who, rock, at, turn, scene);
        }
        for (who, fitting, at, turn) in session.seen::<Fitting>(&eye, now) {
            looks.fitting(who, fitting, at, turn, scene);
        }
        looks.fit("cargo", 1.0, session.seen::<Crate>(&eye, now).map(|(who, ..)| who), scene);
        looks.fit("bench", 0.82, session.seen::<Bench>(&eye, now).map(|(who, ..)| who), scene);
        if let Some(people) = &mut self.people {
            let lands = world.derived_before::<Lands>();
            let under = |place: Entity, foot: DVec3| match lands.as_ref().and_then(|lands| lands.of(place)) {
                Some(land) => {
                    let wet = land.water_over(foot).is_some_and(|over| over > 0.05);
                    (self.ground.underfoot(place, land, foot), wet)
                }
                None => ("metal", false),
            };
            people.show(session, &eye, now, &under, (scene, page));
        }
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        self.before = now;
        self.suit_lamps(session, &eye, now, seconds, scene);
        self.hear(session, &eye, now, page);
        self.show_film(session, &eye, now, page);
        self.effects.show(world, &eye, now, seconds, scene);
        effects::blow_out(world, &eye, now, scene);
        let sits = fly::flies(world, session.me).is_some();
        if !sits && self.choice.kind < CHARGES {
            self.preview(world, &eye, scene);
        }
        // The faster we fly, the more there is to hear.
        let ship = fly::flies(world, session.me).map(|(ship, _)| world.get_or_default::<Driven>(ship));
        let speed = ship.map_or(0.0, |driven| driven.velocity.length());
        page.play_music(Some("drift"), 0.15 + speed / 90.0, now);
        self.write(world, session.me, &eye, now, page);
    }
}

fn star_name(number: u64) -> String {
    let name = name_from(number);
    name[..name.len().min(1)].to_uppercase() + name.get(1..).unwrap_or_default()
}

/// How much of everything is in the hold, in words.
fn hold(haul: &Haul) -> String {
    let all = haul.all().into_iter().filter(|(_, much)| *much >= 0.5);
    all.map(|(name, much)| format!("{much:.0} m³ {name}")).collect::<Vec<_>>().join(", ")
}

impl FarreachView {
    /// The lamps on everybody's suit. The engine draws the nearest.
    fn suit_lamps(
        &mut self,
        session: &Session<Farreach>,
        eye: &Spot,
        now: f64,
        seconds: f32,
        scene: &mut Scene,
    ) {
        let (world, mut others) = (&session.world, Vec::new());
        for (who, _, at, turn) in session.seen::<SuitLamp>(eye, now) {
            if who == session.me {
                let space = world.derived_before::<Space>();
                // Beside the eyes, or it would hide its own shadows.
                let from = (eye.turn.turn(Vec3::new(0.16, 0.12, -0.10)), eye.turn.forward());
                self.flashlight.show(1 << 61, (world, space.as_deref()), eye, from, seconds, scene);
                continue;
            }
            let pitch = world.get_or_default::<Walker>(who).pitch;
            let head = turn * Quat::around(Vec3::X, pitch);
            let at = at + turn.turn(Vec3::Y * Legs::default().eyes) + head.turn(Vec3::new(0.16, 0.12, -0.42));
            others.push((who.to_bits() ^ 1 << 61, at, head.forward()));
        }
        self.flashlight.show_others(others, SUIT_LAMPS, scene);
    }

    /// The mouse belongs to the page.
    fn in_menu(&self) -> bool {
        self.bag_open || self.talks || self.watches
    }

    fn menus(&mut self, controls: &Controls, world: &World, me: Entity) {
        if controls.struck.contains("bag") {
            (self.bag_open, self.picked) = (!self.bag_open, None);
        }
        if controls.struck.contains("Escape") {
            self.bag_open = false;
            if self.talks {
                self.orders.push_back(Order::Leave);
            }
        }
        for asked in &controls.asked {
            match asked.as_str() {
                "trade" => self.orders.push_back(Order::Trade),
                "no-trade" => self.orders.push_back(Order::NoTrade),
                "agree" => {
                    let version = world.get_or_default::<Trade>(me).version;
                    self.orders.push_back(Order::Agree(version as usize & 0xfff));
                }
                _ => {}
            }
            let trades = world.get::<Trade>(me).is_some_and(|own| own.state == trade::OPEN);
            let (what, number) = asked.split_once(' ').unwrap_or((asked, ""));
            let Ok(number) = number.parse::<usize>() else { continue };
            match what {
                "say" => self.orders.push_back(Order::Say(number)),
                "make" => self.orders.push_back(Order::Make(number)),
                "slot" if trades => {
                    let laid = world.list::<Offer>(me).iter().any(|offer| usize::from(offer.slot) == number);
                    self.orders.push_back(Order::Offer(number, if laid { 0 } else { 0xfff }));
                }
                "slot" => match self.picked.take() {
                    Some(from) if from != number => self.orders.push_back(Order::Move(from, number)),
                    Some(_) => {}
                    None => self.picked = Some(number),
                },
                _ => {}
            }
        }
    }

    /// Words, darkness and sounds of a scene.
    fn show_film(&mut self, session: &Session<Farreach>, eye: &Spot, now: f64, page: &mut Page) {
        let (world, me, time) = (&session.world, session.me, session.time(now));
        let shot = das_scenes::shot(world, &SCENES, me, time, TICK);
        let says = shot.as_ref().and_then(|shot| shot.says);
        page.set("film-says", says.map_or("", |(_, line)| &line.says));
        page.set("film-dark", format!("{:.2}", shot.as_ref().map_or(0.0, |shot| shot.dark)));
        page.show("film-skip", shot.is_some_and(|shot| shot.can_skip));
        for (name, loud, at) in self.film.step(world, &SCENES, me, time, TICK) {
            let at =
                at.map(|at| eye.turn.inverse().turn((seen_from(world, &at, eye.place).0 - eye.at).narrow()));
            page.play(name, Heard { at, loud, ..Heard::default() });
        }
    }

    /// The talk, the bag and the tasks.
    fn tell_tale(&self, world: &World, me: Entity, page: &mut Page) {
        page.show("can-talk", !self.in_menu() && near::<Keeper>(world, me).is_some());
        let part = said(world, &STORY, me);
        page.show("talks", part.is_some());
        page.set("said", part.map_or("", |part| &part.says));
        let answers = answers(world, &STORY, me, |world, words| asks(world, me, words));
        page.list("answers", answers.iter().map(|(number, a)| [a.says.clone(), format!("say {number}")]));
        let tasks = open(world, &STORY, me).map(|(task, step)| {
            let step = &task.steps[step.min(task.steps.len() - 1)];
            let counts = step.counts.iter().enumerate().filter(|(_, count)| count.most > 1);
            let counts =
                counts.map(|(i, count)| format!("{} of {}", counted(world, me, task.number, i), count.most));
            [task.says.clone(), step.says.clone(), counts.collect::<Vec<_>>().join(", ")]
        });
        page.list("tasks", tasks);
        page.show("bag-open", self.bag_open && !self.talks);
        if !self.bag_open {
            return;
        }
        let bag = world.get_or_default::<Bag>(me);
        page.set("carries", format!("{:.0} of {:.0} kg", weight(world, &ITEMS, me), bag.most));
        let slots = world.list::<Slot>(me);
        page.list(
            "slots",
            (0..bag.slots as usize).map(|i| {
                let slot = slots.get(i).copied().unwrap_or_default();
                let says = ITEMS.item(slot.kind).map_or("", |item| &item.says).to_owned();
                let count = if slot.count > 1 { slot.count.to_string() } else { String::new() };
                let laid = world.list::<Offer>(me).iter().any(|offer| usize::from(offer.slot) == i);
                let mark = if self.picked == Some(i) || laid { "picked" } else { "" };
                [says, count, format!("slot {i}"), mark.to_owned()]
            }),
        );
        let own = world.get::<Trade>(me).copied();
        let state = own.map_or(0, |own| own.state);
        page.show("can-trade", own.is_none() && partner(world, me).is_some());
        page.show("trade-asks", state == trade::ASKS);
        page.show("trade-asked", state == trade::ASKED);
        page.show("trades", state == trade::OPEN);
        let own = own.unwrap_or_default();
        page.set("trade-you", if own.agreed { "You agree" } else { "" });
        page.set("trade-they", if own.they_agreed { "They agree" } else { "" });
        let says = |kind| ITEMS.item(kind).map_or("", |item| &item.says).to_lowercase();
        let gives = world.list::<Offer>(me).iter().map(|one| [format!("{} {}", one.count, says(one.kind))]);
        page.list("gives", gives);
        let gets = world.list::<Offered>(me).iter().map(|one| [format!("{} {}", one.count, says(one.kind))]);
        page.list("gets", gets);
        let at_bench = near::<Bench>(world, me).is_some();
        let making = world.get::<Making>(me).map(|making| making.recipe as usize);
        let names = |list: &[(u16, u32)]| {
            let name = |(kind, count): &(u16, u32)| {
                format!("{count} {}", ITEMS.item(*kind).map_or("", |item| &item.says).to_lowercase())
            };
            list.iter().map(name).collect::<Vec<_>>().join(" and ")
        };
        page.list(
            "recipes",
            ITEMS.recipes.iter().enumerate().map(|(i, recipe)| {
                let enough =
                    recipe.from.iter().all(|(kind, count)| das_items::count(world, me, *kind) >= *count);
                let mark = match making {
                    Some(own) if own == i => "now",
                    None if enough && at_bench => "ready",
                    _ => "",
                };
                [names(&recipe.makes), names(&recipe.from), format!("make {i}"), mark.to_owned()]
            }),
        );
    }

    /// Whether all ground in view is as fine as it should be.
    pub fn sees_all_ground(&self) -> bool {
        self.ground.is_complete()
    }

    /// Where the part would go that is in the hand.
    fn preview(&self, world: &World, eye: &Spot, scene: &mut Scene) {
        let Some(looks) = &self.looks else { return };
        let Some(target) = look_at(world, eye, eye.turn.forward() * REACH) else { return };
        let Some(part) = self.choice.part(&target) else { return };
        let fits = can_build(world, target.machine, &part).is_ok();
        let Some(machines) = world.derived_before::<Machines>() else { return };
        let Some(built) = machines.of(target.machine) else { return };
        let Some((middle, turn)) = built.spot_of(&machines, &part) else { return };
        let inside = Spot { at: middle.wide(), turn, place: target.machine };
        let (at, turn) = seen_from(world, &inside, eye.place);
        let tint = if fits { Vec3::new(0.45, 1.0, 0.6) } else { Vec3::new(1.0, 0.25, 0.2) };
        scene.bodies.push(Body {
            id: 1,
            mesh: looks.mesh(part.kind),
            at: (at - eye.at).narrow(),
            turn,
            // A little larger, so that it does not flicker where it touches.
            scale: Vec3::new(1.004, 1.004, 1.004),
            tint,
            glow: 0.0,
            casts: false,
            ..Body::default()
        });
    }

    fn hear(&mut self, session: &Session<Farreach>, eye: &Spot, now: f64, page: &mut Page) {
        let world = &session.world;
        let space = world.derived_before::<Space>();
        let solid = What::layers(layer::SOLID);
        if let Some(space) = &space {
            let room = self.ears.listen(world, space, eye, now, solid);
            self.open = room.open;
            page.room(room);
        }
        let air = das_rooms::air_around(world, session.me, 1.6).min(1.0);
        for (ship, leak, spot) in effects::leaks(world, eye) {
            let at = seen_from(world, &spot, eye.place).0;
            let id = 1 << 27 | ship.to_bits() as u32;
            let loud = (leak.flow / 60.0).sqrt().min(1.3);
            let heard = Heard {
                pitch: 0.8 + 0.3 * loud,
                ..self.ears.steady(world, space.as_deref(), eye, (id, at), loud, solid)
            };
            page.keep_playing(id, "leak", heard);
        }
        // Where there is no air, sound only comes through what somebody stands on.
        let thin = |heard: Heard| Heard {
            loud: heard.loud * (0.6 + 0.4 * air),
            dull: heard.dull.max(0.5 * (1.0 - air)),
            ..heard
        };
        let mut steady = |id: u32, spot: &Spot, loud: f32| {
            let at = seen_from(world, spot, eye.place).0;
            thin(self.ears.steady(world, space.as_deref(), eye, (id, at), loud, solid))
        };
        for (arm, speed, spot, turns) in looks::arms_at_work(world, eye) {
            let id = 1 << 29 | arm.to_bits() as u32;
            let heard =
                Heard { pitch: 0.75 + 0.35 * speed.min(1.2), ..steady(id, &spot, speed.min(1.0).sqrt()) };
            page.keep_playing(id, if turns { "rotor" } else { "piston" }, heard);
        }
        for (rover, spot, fast) in looks::motors(world, eye) {
            let (id, loud) = (1 << 28 | rover.to_bits() as u32, 0.55 + (fast * 0.05).min(0.45));
            let heard = Heard { pitch: 0.55 + fast * 0.075, ..steady(id, &spot, loud) };
            page.keep_playing(id, "motor", heard);
        }
        for (who, (fitting, spot)) in world.view::<(&Fitting, &Spot)>() {
            // The name, how loud, how far one hears it, and how high above its foot it comes from.
            let (name, loud, far, high) = match FITTINGS.get(fitting.kind as usize).map(|(name, ..)| *name) {
                Some("power") => ("power", 0.35, 30.0, 1.4),
                Some("tanks") => ("tanks", 0.8, 12.0, 0.6),
                Some("mast") => ("buzz", 0.7, 10.0, 3.6),
                _ => continue,
            };
            let top = Spot { at: spot.at + spot.turn.turn(Vec3::Y * high).wide(), ..*spot };
            if seen_from(world, &top, eye.place).0.distance(eye.at) < far {
                let id = 1 << 26 | who.to_bits() as u32;
                page.keep_playing(id, name, steady(id, &top, loud));
            }
        }
        let from = |spot: &Spot, loud: f32| {
            let at = seen_from(world, spot, eye.place).0;
            thin(self.ears.heard(world, space.as_deref(), eye, at, loud, solid))
        };
        for (spot, noise) in session.happening::<Noise>() {
            let name = match noise.what {
                noise::BUILT => "built",
                noise::TAKEN => "taken",
                noise::BROKE => "broke",
                noise::JUMPED => "boom",
                noise::DOOR => "door",
                _ => "bump",
            };
            page.play(name, from(&spot, noise.loud));
        }
        for (spot, boom) in session.happening::<Boom>() {
            page.play("boom", from(&spot, 3.0));
            self.effects.boom(spot, boom.size, now);
        }
        for (spot, wreck) in session.happening::<Wreck>() {
            self.effects.wreck(world, spot, &wreck, now);
        }
        for (spot, dug) in session.happening::<Dug>() {
            page.play("dig", from(&spot, 0.8 + dug.radius * 0.3));
            let bark = Vec3::new(0.42, 0.30, 0.18);
            let look = self.ground.look_of(spot.place, dug.matter as u16);
            self.effects.dust(spot, &dug, if dug.matter == WOOD { bark } else { look.color });
        }
        for (_, note) in session.happening::<Note>() {
            page.play("refused", Heard::default());
            let says = match note.why {
                why::NO_ROOM => "There is no room for it",
                why::SOMEONE_THERE => "Something is in the way",
                why::NOTHING_TO_HOLD => "It would not hold on to anything",
                why::NO_GROUND => "Aim at the ground from close by",
                why::TOO_DEEP => "The rock is too hard here",
                why::NOTHING_TO_POUR => "Dig up some more first",
                why::NO_STAR => "No other star answers",
                why::NOT_FREE => "Fly out into open space first",
                why::CAME_BACK => "The other star did not let you in",
                why::TOO_FULL => "Your bag is full",
                why::CANNOT_MAKE => "Something is missing for that, or the bench is too far away",
                why::WANTS_TO_TRADE => "Somebody next to you wants to trade. Open your bag",
                why::TRADED => "It is a deal",
                why::CANNOT_CARRY => "One of you cannot carry that much",
                _ => "Look at a part from close by",
            };
            self.note = (says, now + 2.0);
        }
        let sits = fly::flies(world, session.me).is_some();
        if sits != self.sat {
            self.sat = sits;
            page.play("sit", Heard { pitch: if sits { 1.0 } else { 0.7 }, ..Heard::default() });
        }
    }

    /// Everything that the page says.
    fn write(&self, world: &World, me: Entity, eye: &Spot, now: f64, page: &mut Page) {
        let flies = fly::flies(world, me);
        let drives = flies.is_some_and(|(ship, _)| fly::rolls(world, ship));
        page.set(
            "mode",
            if self.watches {
                "watches"
            } else if drives {
                "drives"
            } else if flies.is_some() {
                "flies"
            } else {
                "walks"
            },
        );
        page.show("waits", !is_here(world, eye.place));
        page.show("asks", !self.locked && !self.in_menu());
        page.free_mouse(self.in_menu() && !self.watches);
        self.tell_tale(world, me, page);
        let star = world.view::<&Star>().next().map(|(_, star)| *star).unwrap_or_default();
        page.set("star", star_name(star.here));
        page.set("to-star", star_name(star.to));
        page.show("can-jump", star.to != 0);
        page.set("note", if self.note.1 > now { self.note.0 } else { "" });
        let names = kinds::KINDS.iter().map(|kind| kind.name).chain(["charge", "drill"]);
        let own = usize::from(self.choice.kind);
        page.list(
            "hand",
            names.zip(1_u16..).map(|(name, number)| {
                [
                    HAND.get(usize::from(number) - 1).map_or("G", |(_, says)| says).to_owned(),
                    name.to_owned(),
                    if usize::from(number) == own { "now" } else { "" }.to_owned(),
                ]
            }),
        );
        let about = kinds::kind(self.choice.kind).map(|kind| kind.about.to_owned());
        let about = about.unwrap_or_else(|| match self.choice.kind {
            DRILL => {
                let held = hold(&world.get_or_default::<Haul>(me));
                let held = if held.is_empty() { "nothing yet".to_owned() } else { held };
                format!("Digs with the left button and pours with the right. In the hold: {held}")
            }
            _ => "Breaks what it hits".to_owned(),
        });
        page.set("about", about);
        let c = kinds::COLORS[usize::from(self.choice.color) % kinds::COLORS.len()] * 255.0;
        page.set("color", format!("rgb({:.0} {:.0} {:.0})", c.x, c.y, c.z));
        let arm = !self.in_menu() && arm_ahead(world, me).is_some();
        page.show("can-move", arm);
        let door = if self.in_menu() || arm { None } else { door_ahead(world, me) };
        let open = door.and_then(|(ship, door)| {
            let machines = world.derived_before::<Machines>()?;
            Some(machines.of(ship)?.part(door)?.open)
        });
        page.show("can-open", open == Some(false));
        page.show("can-close", open == Some(true));
        let place = world.get::<Spot>(me).map_or(Entity::NONE, |spot| spot.place);
        let air = das_rooms::air_around(world, me, 1.6);
        let hisses = !world.list::<das_rooms::Leak>(place).is_empty() && air > 0.02;
        page.set("air", format!("{:.0}", air * 100.0));
        page.set("air-state", if hisses { "leaks" } else { "" });
        let near = if self.in_menu() || flies.is_some() || arm || door.is_some() {
            None
        } else {
            fly::helm_near(world, me)
        };
        let near = near.and_then(|helm| world.get::<Spot>(helm)).map(|helm| fly::rolls(world, helm.place));
        page.show("can-sit", near == Some(false));
        page.show("can-drive", near == Some(true));
        page.show("rides", !self.in_menu() && das_movement::mount_of(world, me).is_some());
        let mount = !self.in_menu() && farreach_shared::mount_near(world, me).is_some();
        page.show("can-ride", mount && !arm && door.is_none() && das_movement::mount_of(world, me).is_none());
        let Some((ship, _)) = flies else {
            page.set("speed", "");
            page.set("jump", "");
            return;
        };
        let driven = world.get_or_default::<Driven>(ship);
        page.set("speed", format!("{:.0}", driven.velocity.length()));
        let jump = world.get::<Jump>(ship);
        page.set(
            "jump",
            jump.map_or(String::new(), |jump| format!("Jump to {} in {:.1}", star_name(jump.to), jump.left)),
        );
        let mut mass = String::new();
        let tonnes = world.get::<Mass>(ship).map_or(0.0, |mass| mass.kilograms / 1000.0);
        let _ = write!(mass, "{tonnes:.0} t, {} parts", world.list::<das_machines::Part>(ship).len());
        page.set("mass", mass);
        let pilot = world.get_or_default::<Pilot>(me);
        // Where the ship itself points, on the picture.
        let ahead =
            Quat::around(Vec3::X, -pilot.up).turn(Quat::around(Vec3::Y, -pilot.left).turn(Vec3::Z * -1.0));
        let deep = (-ahead.z).max(0.05) * das_math::tan(FIELD_OF_VIEW * 0.5);
        page.set("bow-x", format!("{:.3}", ahead.x / deep));
        page.set("bow-y", format!("{:.3}", -ahead.y / deep));
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(FarreachView);
