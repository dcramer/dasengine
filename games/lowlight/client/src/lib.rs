//! What Lowlight looks, sounds and feels like. Nothing here decides anything: the server does.

mod alerts;
mod ending;
mod figures;
mod hands;
mod hangings;
mod kit;
mod nest;
mod next;
mod outside;
mod rooms;
mod screen;
mod show;
mod tree;
mod watching;

use das_client::{Action, Camera, Controls, Models, Page, Session, View};
use das_combat::{Arms, Health};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3, exp, tan};
use das_movement::{EasedSteps, EasedView, Legs, Walker, eyes_after};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::Scene;
use lowlight_shared::{
    BROOD, Cocoon, Input, Lowlight, Match, PHRASES, Player, View as MapView, button, kinds, map, order,
    overseer_eye, side_of, stage, team_of,
};
use std::cell::Cell;
use std::collections::VecDeque;

const FIELD_OF_VIEW: f32 = 1.2;
const MAP_FIELD_OF_VIEW: f32 = 0.85;

/// Something to ask the server for, once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wish {
    pub order: u32,
    pub point: DVec3,
    pub target: Entity,
}

/// What the player is doing with the screen rather than with their body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Menu {
    #[default]
    None,
    /// Better guns or bodies.
    Shop,
    /// Something to say to one's side.
    Say,
    /// What the side can learn.
    Tree,
    /// Settings and help.
    Pause,
}

/// What the player can do. They can choose other keys.
const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Ahead", keys: &["KeyW", "StickUp"] },
    Action { name: "back", says: "Back", keys: &["KeyS", "StickDown"] },
    Action { name: "left", says: "Left", keys: &["KeyA", "StickLeft"] },
    Action { name: "right", says: "Right", keys: &["KeyD", "StickRight"] },
    Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
    Action { name: "run", says: "Run. Hold to climb, as the brood", keys: &["ShiftLeft", "LeftStick"] },
    Action { name: "crouch", says: "Crouch", keys: &["KeyC", "PadB"] },
    Action { name: "fire", says: "Shoot or bite", keys: &["Mouse0", "RightTrigger"] },
    Action { name: "second", says: "Aim. Leap or charge, for the brood", keys: &["Mouse2", "LeftTrigger"] },
    Action { name: "reload", says: "Reload", keys: &["KeyR", "PadX"] },
    Action { name: "next", says: "Next weapon", keys: &["KeyQ", "PadY", "RightBumper"] },
    Action { name: "lamp", says: "Flashlight", keys: &["KeyF", "PadUp"] },
    Action { name: "shop", says: "Buy weapons or bodies", keys: &["KeyB", "PadDown"] },
    Action { name: "seat", says: "Overseer's seat", keys: &["KeyE", "PadRight"] },
    Action { name: "mark", says: "Show your side what you look at", keys: &["KeyV", "PadLeft"] },
    Action { name: "learn", says: "See what your side can learn", keys: &["KeyG"] },
    Action { name: "say", says: "Say something to your side", keys: &["KeyT"] },
    Action { name: "scores", says: "Scores", keys: &["Tab", "PadView"] },
];

/// An overseer can send this many people at once.
const MOST_PICKED: usize = 40;

pub struct LowlightView {
    kit: Option<kit::Kit>,
    figures: figures::Figures,
    hands: hands::Hands,
    effects: das_effects::Effects,
    leaks: Vec<lowlight_shared::map::Leak>,
    /// What hurts in this match, and the number of the litter that it is from.
    litter: (u32, Vec<lowlight_shared::litter::Hazard>),
    thrown: das_effects::Thrown,
    flashlight: das_effects::Flashlight,
    hangings: hangings::Hangings,
    rooms: Option<rooms::Rooms>,
    outside: Option<outside::Outside>,
    nest: Option<nest::Nest>,
    around: das_ears::Ears,
    screen: screen::Screen,
    ending: ending::Ending,
    /// Looked since the last tick. Shown at once, and part of the next input.
    left: f32,
    up: f32,
    /// The same since the last picture, for hands that lag behind.
    looked: (f32, f32),
    mouse: f32,
    locked: bool,
    /// Has played since the page was opened. Before that there is a title.
    begun: bool,
    /// See [`photo_from`].
    photo: Option<(Vec3, Vec3)>,
    /// An eye that goes along with our own body, from this side of it. To see how it moves: `beside 3 1 0`.
    beside: Option<Vec3>,
    watching: watching::Watching,
    pointer: (f32, f32),
    aspect: f32,
    wishes: VecDeque<Wish>,
    choose: u32,
    /// Buttons of the brood that a key pressed once.
    strikes: u32,
    zoom: f32,
    pub menu: Menu,
    /// The kind of building in the overseer's hand, or 0.
    placing: u32,
    /// Where an overseer began to draw a box around people, and whom the last one held.
    drawn_from: Option<(f32, f32)>,
    picked: Vec<Entity>,
    lamp: bool,
    /// How bright the player wants the picture. 1 is as it is meant.
    bright: f32,
    /// Metres that its light goes before it meets something, a little late.
    board: bool,
    /// The last look at the world, for when there are no eyes any more.
    last_eye: Option<Spot>,
    /// The overseer's view as it is drawn. It glides after the real one.
    above: Cell<(f64, Option<MapView>)>,
    /// Seconds without a body.
    gone: f32,
    /// How far the eye can go back from there, from 0 to 1.
    backs: f32,
    /// Radians, up and down.
    wide: f32,
    upside_down: bool,
    stairs: EasedSteps,
    /// Into a cocoon and out of it.
    views: EasedView,
    /// Crouching and aiming go on after the key is let go, until it is pressed again.
    stays: [bool; 2],
    kept: [bool; 2],
    /// Asked for once, and done when it is asked for again. With how many seconds are left.
    sure: Option<(String, f32)>,
    /// The tick of what is being aimed at.
    seen: f64,
    /// When the last picture was made.
    last: f64,
    before: show::Before,
}

impl Default for LowlightView {
    fn default() -> Self {
        Self {
            kit: None,
            figures: figures::Figures::default(),
            hands: hands::Hands::default(),
            effects: das_effects::Effects::default(),
            leaks: lowlight_shared::map::leaks(),
            litter: (0, Vec::new()),
            thrown: das_effects::Thrown::default(),
            flashlight: das_effects::Flashlight::default(),
            hangings: hangings::Hangings::default(),
            rooms: None,
            outside: None,
            nest: None,
            around: das_ears::Ears::default(),
            ending: ending::Ending::default(),
            screen: screen::Screen::default(),
            left: 0.0,
            up: 0.0,
            looked: (0.0, 0.0),
            mouse: 1.0,
            locked: false,
            begun: false,
            photo: None,
            beside: None,
            watching: watching::Watching::default(),
            pointer: (0.0, 0.0),
            aspect: 1.6,
            wishes: VecDeque::new(),
            choose: 0,
            strikes: 0,
            zoom: 0.0,
            menu: Menu::None,
            placing: 0,
            drawn_from: None,
            picked: Vec::new(),
            lamp: true,
            bright: 1.0,
            board: false,
            last_eye: None,
            above: Cell::default(),
            stairs: EasedSteps::default(),
            views: EasedView::default(),
            stays: [false; 2],
            kept: [false; 2],
            gone: 0.0,
            backs: 1.0,
            wide: FIELD_OF_VIEW,
            upside_down: false,
            sure: None,
            seen: 0.0,
            last: 0.0,
            before: show::Before::default(),
        }
    }
}

fn oversees(world: &World, me: Entity) -> bool {
    world.get::<Player>(me).is_some_and(|player| player.oversees)
}

/// Where to look from and to, for pictures of the station: `photo -44 2 33 -52 2 41`. Without numbers it is over.
fn photo_from(asked: &str) -> Option<(Vec3, Vec3)> {
    let numbers: Vec<f32> = asked.split(' ').skip(1).filter_map(|word| word.parse().ok()).collect();
    let [x, y, z, to_x, to_y, to_z] = numbers[..] else { return None };
    Some((Vec3::new(x, y, z), Vec3::new(to_x, to_y, to_z)))
}

/// What is behind the title: one's own side's first room, by an eye that drifts.
fn title_eye(side: u32, room: u32, place: Entity, now: f64) -> Spot {
    let drift = das_math::sin((now % 90.0) as f32 * std::f32::consts::TAU / 90.0);
    let home = map::home_in(side, room).unwrap_or(map::STARTS[1].home(side));
    let to = Vec3::new(home.at[0], if side == BROOD { 2.3 } else { 3.0 }, home.at[1]);
    let eye = Vec3::from_array(home.eye);
    // To the side of the way to it, so that what is near goes by what is far.
    let across = (to - eye).cross(Vec3::Y).direction_or(Vec3::X);
    let at = eye + across * drift + Vec3::Y * (0.2 * drift);
    Spot { at: at.wide(), turn: Quat::facing(to - at, Vec3::Y), place }
}

impl LowlightView {
    /// Radians, up and down.
    pub(crate) fn field_of_view(&self, above: bool) -> f32 {
        if above { MAP_FIELD_OF_VIEW } else { self.wide * self.hands.narrows() }
    }

    /// Something from the page: a button, or a setting.
    fn ask(&mut self, asked: &str, world: &World, me: Entity) {
        if let Some((name, value)) = asked.split_once('=') {
            let Ok(value) = value.parse::<f32>() else { return };
            match name {
                "mouse" => self.mouse = value.clamp(0.1, 5.0),
                // People know it as degrees across a wide screen.
                "wide" => {
                    let half = tan(value.clamp(70.0, 120.0).to_radians() / 2.0) * 9.0 / 16.0;
                    self.wide = 2.0 * das_math::atan2(half, 1.0);
                }
                // For dark screens and bright rooms.
                "bright" => self.bright = value.clamp(0.6, 2.0),
                "invert" => self.upside_down = value > 0.5,
                "crouch-stays" => self.stays[0] = value > 0.5,
                "aim-stays" => self.stays[1] = value > 0.5,
                "shaking" => self.hands.calm = 1.0 - value.clamp(0.0, 1.0),
                _ => {}
            }
            return;
        }
        let (what, number) = asked.split_once(' ').unwrap_or((asked, ""));
        let number: u32 = number.parse().unwrap_or(0);
        if self.loses(what, number, world, me) && self.sure.as_ref().is_none_or(|(sure, _)| sure != asked) {
            self.sure = Some((asked.to_owned(), 5.0));
            self.screen.warn(what);
            return;
        }
        self.sure = None;
        let mut wish = |order| self.wishes.push_back(Wish { order, point: DVec3::ZERO, ..Wish::default() });
        match what {
            "buy" => wish(order::BUY + number),
            "become" => wish(order::BECOME + number),
            "oversee" => wish(order::OVERSEE),
            "study" => wish(order::STUDY + number),
            "beside" => self.beside = photo_from(&format!("{asked} 0 0 0")).map(|(at, _)| at),
            "photo" => self.photo = photo_from(asked),
            "watch" => self.watching = watching::Watching::asked(number),
            "side" if number != side_of(world, me) => wish(order::SWITCH),
            "say" if number == 0 => self.menu = Menu::Say,
            "say" => wish(order::CALL + number),
            "mute" => {
                let target = self.screen.can_mute(world).nth(number as usize);
                self.wishes.push_back(Wish {
                    order: order::MUTE,
                    target: target.unwrap_or_default(),
                    ..Wish::default()
                });
            }
            "place" => self.placing = if self.placing == number { 0 } else { number },
            "shop" => self.menu = Menu::Shop,
            "learn" => self.menu = Menu::Tree,
            _ => {}
        }
        if matches!(what, "buy" | "become" | "oversee" | "play" | "close") || what == "say" && number > 0 {
            self.menu = Menu::None;
        }
        if what == "shop" && oversees(world, me) {
            self.menu = Menu::None;
        }
    }

    /// Whether something that is asked for costs more than a click should.
    fn loses(&self, what: &str, number: u32, world: &World, me: Entity) -> bool {
        let player = world.get_or_default::<Player>(me);
        match what {
            "side" => self.begun && number != side_of(world, me) && world.has::<Health>(me),
            "become" => kinds::body(number).cost < kinds::body(player.kind).cost,
            _ => false,
        }
    }

    /// Says something. Only an overseer has to tell where, because the server knows what everyone else looks at.
    fn say(&mut self, number: u32, world: &World, me: Entity) {
        let under = self.last_eye.filter(|_| oversees(world, me)).and_then(|eye| self.pointed(&eye));
        let order = order::CALL + number;
        self.wishes.push_back(Wish { order, point: under.unwrap_or_default(), ..Wish::default() });
    }

    /// The point of the floor under the mouse.
    /// Where an overseer sees something on the map, in the same numbers as the pointer.
    pub(crate) fn on_map(&self, eye: &Spot, at: DVec3) -> Option<(f32, f32)> {
        let half = tan(MAP_FIELD_OF_VIEW / 2.0);
        let way = eye.turn.inverse().turn((at - eye.at).narrow());
        (way.z < -0.1).then(|| (way.x / (-way.z * half * self.aspect), way.y / (-way.z * half)))
    }

    /// An overseer draws a box around people, or clicks on one.
    fn pick(&mut self, controls: &Controls, world: &World, me: Entity) {
        self.picked.retain(|who| world.has::<Health>(*who));
        if controls.struck.contains("Mouse0") && self.placing == 0 {
            self.drawn_from = Some(self.pointer);
        }
        let (Some(from), Some(eye)) = (self.drawn_from, self.last_eye) else { return };
        if controls.is_down("Mouse0") {
            return;
        }
        self.drawn_from = None;
        let to = self.pointer;
        let is_click = (from.0 - to.0).abs().max((from.1 - to.1).abs()) < 0.02;
        let room = if is_click { 0.05 } else { 0.0 };
        let inside = |at: f32, a: f32, b: f32| at > a.min(b) - room && at < a.max(b) + room;
        let side = side_of(world, me);
        let all = world.view::<(&Player, &Spot, &Health)>();
        let mut found: Vec<(f32, Entity)> = all
            .filter(|(who, _)| *who != me && side_of(world, *who) == side)
            .filter_map(|(who, (_, spot, _))| {
                let (x, y) = self.on_map(&eye, spot.at + DVec3::Y * 0.8)?;
                let far = (x - to.0).abs() + (y - to.1).abs();
                (inside(x, from.0, to.0) && inside(y, from.1, to.1)).then_some((far, who))
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.truncate(if is_click { 1 } else { MOST_PICKED });
        self.picked = found.into_iter().map(|(_, who)| who).collect();
    }

    /// Where the last picture was seen from. For tests.
    pub fn last_seen_from(&self) -> Option<DVec3> {
        self.last_eye.map(|eye| eye.at)
    }

    fn pointed(&self, eye: &Spot) -> Option<DVec3> {
        let half = tan(MAP_FIELD_OF_VIEW / 2.0);
        let way = Vec3::new(self.pointer.0 * half * self.aspect, self.pointer.1 * half, -1.0);
        let way = eye.turn.turn(way);
        (way.y < -0.01).then(|| {
            let at = eye.at + (way * (-eye.at.y as f32 / way.y)).wide();
            DVec3::new(at.x, 0.0, at.z)
        })
    }

    /// The overseer's view glides after the real one, which moves in steps.
    fn map_view(&self, to: MapView, now: f64) -> MapView {
        let (then, from) = self.above.get();
        let from = from.filter(|from| now - then < 0.5 && from.at.distance(to.at) < 20.0).unwrap_or(to);
        let part = 1.0 - exp(-((now - then) as f32).max(0.0) * 16.0);
        let at = from.at + (to.at - from.at) * f64::from(part);
        let view = MapView { at, high: from.high + (to.high - from.high) * part, ..to };
        self.above.set((now, Some(view)));
        view
    }

    fn eye(&self, session: &Session<Lowlight>, now: f64) -> Option<Spot> {
        let (world, me) = (&session.world, session.me);
        let place = world.get::<Spot>(me)?.place;
        if let Some((from, to)) = self.photo {
            return Some(Spot { at: from.wide(), turn: Quat::facing(to - from, Vec3::Y), place });
        }
        if let Some((at, body)) = self.beside.zip(session.shown(me, now)) {
            let middle = body.at + DVec3::Y * f64::from(world.get_or_default::<Legs>(me).height * 0.5);
            let eye = middle + body.turn.turn(at).wide();
            return Some(Spot { at: eye, turn: Quat::facing((middle - eye).narrow(), Vec3::Y), place });
        }
        if let Some(eye) = self.watching.eye(session, now) {
            return Some(eye);
        }
        if !self.begun {
            return Some(title_eye(
                side_of(world, me),
                team_of(world, side_of(world, me)).map_or(0, |team| team.home),
                place,
                now,
            ));
        }
        if let Some(eye) = self.ending.eye(place, 1.0 - self.hands.calm) {
            return Some(eye);
        }
        if oversees(world, me) {
            return Some(overseer_eye(&self.map_view(world.get_or_default::<MapView>(me), now), place));
        }
        if let Some((cocoon, body)) = world.get::<Cocoon>(me).zip(session.shown(me, now)) {
            // Out of it and around it, slowly.
            let left = (f64::from(cocoon.until) / 60.0 - session.time(now)).max(0.0) as f32;
            let middle = body.at + DVec3::Y * 0.7;
            let way = body.turn.turn(Quat::around(Vec3::Y, left * 0.25).turn(Vec3::new(0.0, 0.9, 2.6)));
            let from = Spot { at: middle, ..body };
            let hit = world
                .derived_before::<Space>()
                .and_then(|space| space.ray(world, &from, way, What::layers(layer::SOLID)));
            let at = middle + (way * (hit.map_or(1.0, |hit| hit.part) * 0.92)).wide();
            let eye = Spot { at, turn: Quat::facing((middle - at).narrow(), Vec3::Y), place };
            return Some(self.views.at(2, eye, now));
        }
        if !world.has::<Health>(me) || !world.has::<Legs>(me) {
            // Up and back from where it happened, still looking there.
            let mut eye = self.last_eye?;
            let out = 1.0 - exp(-self.gone * 1.6);
            eye.at += (eye.turn.forward().along_plane(Vec3::Y) * (-1.1 * out * self.backs)
                + Vec3::Y * (0.5 * out * self.backs))
                .wide();
            eye.turn = eye.turn.blend(
                Quat::facing(eye.turn.forward().along_plane(Vec3::Y).direction_or(Vec3::X), Vec3::Y)
                    * Quat::around(Vec3::X, -0.75),
                out,
            );
            return Some(eye);
        }
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        let mut eye = eyes_after(&body, &walker, &legs, self.left, self.up);
        eye.at += self.stairs.at(&body, walker.surface, now).wide();
        let (shift, turn) = self.hands.eye();
        eye.at += eye.turn.turn(shift).wide();
        eye.turn = (eye.turn * turn).normalized();
        Some(self.views.at(1, eye, now))
    }
}

impl View for LowlightView {
    type Game = Lowlight;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        models
            .add_materials(include_str!("../looks/lowlight.materials"))
            .map_err(|problem| format!("looks/lowlight.materials: {problem}"))?;
        self.kit = Some(kit::Kit::load(models)?);
        self.hangings = hangings::Hangings::load(models)?;
        self.rooms = Some(rooms::Rooms::load(models));
        self.outside = Some(outside::Outside::load(models));
        self.nest = Some(nest::Nest::load(models));
        page.load_clips("lowlight");
        page.load_sounds(das_fire_view::SOUNDS)?;
        page.load_sounds(include_str!("../sounds/lowlight.sounds"))
            .map_err(|problem| format!("sounds/lowlight.sounds: {problem}"))?;
        page.load_music(include_str!("../sounds/lowlight.music"))
            .map_err(|problem| format!("sounds/lowlight.music: {problem}"))?;
        page.load_words(include_str!("../words/lowlight.words"))
            .map_err(|problem| format!("words/lowlight.words: {problem}"))?;
        screen::Screen::start(page);
        Ok(())
    }

    fn look(&mut self, controls: &Controls, world: &World, me: Entity) {
        (self.pointer, self.aspect) = (controls.pointer, controls.aspect);
        if self.locked && !controls.locked && self.menu == Menu::None && !oversees(world, me) {
            // The browser gave the mouse back, usually because of Escape.
            self.menu = Menu::Pause;
        }
        if controls.locked && !self.locked && self.menu == Menu::Pause {
            self.menu = Menu::None;
        }
        self.locked = controls.locked;
        if self.locked && !self.begun {
            self.begun = true;
            self.screen.begin();
        }
        let waits = world.view::<&Match>().any(|(_, game)| game.stage == stage::WAITS);
        if self.begun && waits && self.wishes.is_empty() {
            self.wishes.push_back(Wish { order: order::START, ..Wish::default() });
        }
        for asked in &controls.asked {
            self.ask(asked, world, me);
        }
        self.board = controls.is_down("scores");
        let kind = world.get_or_default::<Player>(me).kind;
        let shop = |number: usize| screen::shop(kind).get(number).map(|offer| offer.order());
        for key in &controls.struck {
            let digit = key.strip_prefix("Digit").and_then(|digit| digit.parse::<usize>().ok());
            match (key.as_str(), digit) {
                ("seat", _) => self.wishes.push_back(Wish {
                    order: order::OVERSEE,
                    point: DVec3::ZERO,
                    ..Wish::default()
                }),
                ("shop", _) if !oversees(world, me) => {
                    self.menu = if self.menu == Menu::Shop { Menu::None } else { Menu::Shop };
                }
                ("mark", _) => self.say(1, world, me),
                ("say", _) => self.menu = if self.menu == Menu::Say { Menu::None } else { Menu::Say },
                (_, Some(digit @ 1..)) if self.menu == Menu::Say => {
                    if let Some(phrase) = PHRASES.all().get(digit - 1) {
                        self.say(phrase.number, world, me);
                        self.menu = Menu::None;
                    }
                }
                ("learn", _) => self.menu = if self.menu == Menu::Tree { Menu::None } else { Menu::Tree },
                ("lamp", _) => self.lamp = !self.lamp,
                ("Escape", _) => (self.placing, self.menu) = (0, Menu::None),
                (_, Some(digit @ 1..)) if self.menu == Menu::Shop => {
                    if let Some(order) = shop(digit - 1) {
                        let (what, number) = if order > order::BUY {
                            ("buy", order - order::BUY)
                        } else {
                            ("become", order - order::BECOME)
                        };
                        self.ask(&format!("{what} {number}"), world, me);
                    }
                }
                (_, Some(digit @ 1..)) if oversees(world, me) => {
                    let side = lowlight_shared::side_of(world, me);
                    self.placing = screen::tools(side).nth(digit - 1).unwrap_or(0);
                }
                // What the brood does belongs to the two buttons of the mouse. A key does it at once.
                (_, Some(digit @ 1..=2)) if kind > kinds::WARDEN => {
                    self.strikes |= if digit == 1 { button::FIRE } else { button::SECOND };
                }
                (_, Some(digit @ 1..=4)) => self.choose = digit as u32,
                _ => {}
            }
        }
        if oversees(world, me) {
            self.zoom += controls.wheel;
            self.pick(controls, world, me);
            if let Some(point) = self.last_eye.and_then(|eye| self.pointed(&eye)) {
                if controls.struck.contains("Mouse0") && self.placing > 0 {
                    self.wishes.push_back(Wish {
                        order: match self.placing.checked_sub(screen::HELPS_FROM) {
                            Some(help) => order::HELP + help,
                            None => order::PLACE + self.placing,
                        },
                        point,
                        ..Wish::default()
                    });
                    self.placing = if controls.is_down("ShiftLeft") { self.placing } else { 0 };
                } else if controls.struck.contains("Mouse2") {
                    if self.placing > 0 {
                        self.placing = 0;
                    } else if !self.picked.is_empty() {
                        for target in &self.picked {
                            self.wishes.push_back(Wish { order: order::SEND, point, target: *target });
                        }
                        self.screen.sent(self.picked.len());
                    } else {
                        self.wishes.push_back(Wish { order: order::RALLY, point, ..Wish::default() });
                    }
                }
            }
            return;
        }
        if self.watching.who().is_some() && self.menu == Menu::None && controls.struck.contains("Mouse0") {
            self.watching.next(world, me);
        }
        if controls.wheel != 0.0 || controls.struck.contains("next") {
            // To the next weapon that is there.
            let arms = world.get_or_default::<Arms>(me);
            let step = if controls.wheel > 0.0 { 3 } else { 1 };
            let next = (1..4).map(|n| (arms.slot + n * step) % 4).find(|n| arms.weapons()[*n as usize] > 0);
            self.choose = next.map_or(0, |next| next + 1);
        }
        let (left, up) = controls.turn();
        // What is seen larger also turns more slowly.
        let part = self.mouse * self.hands.narrows();
        let (left, up) = (left * part, up * part * if self.upside_down { -1.0 } else { 1.0 });
        self.left += left;
        self.up += up;
        self.looked = (self.looked.0 + left, self.looked.1 + up);
    }

    fn control(&mut self, controls: &Controls, world: &World, me: Entity) -> Input {
        let wish = self.wishes.pop_front().unwrap_or_default();
        let mut input = Input {
            right: controls.axis("right", "left"),
            ahead: controls.axis("ahead", "back"),
            order: wish.order,
            point: wish.point,
            target: wish.target,
            seen: self.seen,
            ..Input::default()
        };
        if oversees(world, me) {
            // The map also moves when the mouse is at an edge.
            let edge = |at: f32| if at.abs() > 0.975 { at.signum() } else { 0.0 };
            input.right = (input.right + edge(self.pointer.0)).clamp(-1.0, 1.0);
            input.ahead = (input.ahead + edge(self.pointer.1)).clamp(-1.0, 1.0);
            input.look_up = self.zoom.clamp(-1.0, 1.0);
            self.zoom -= input.look_up;
            if input.order == 0
                && let Some(under) = self.last_eye.and_then(|eye| self.pointed(&eye))
            {
                input.point = under;
            }
            (self.left, self.up) = (0.0, 0.0);
            return input;
        }
        input.look_left = std::mem::take(&mut self.left);
        input.look_up = std::mem::take(&mut self.up);
        input.choose = std::mem::take(&mut self.choose);
        let hands_free = self.menu == Menu::None;
        for (index, name) in ["crouch", "second"].into_iter().enumerate() {
            self.kept[index] &= self.stays[index] && world.has::<Health>(me);
            // Whoever runs or jumps wants to be up again.
            self.kept[index] &= !["run", "jump"].iter().any(|other| controls.pressed.contains(*other));
            if self.stays[index] && hands_free && controls.pressed.contains(name) {
                self.kept[index] = !self.kept[index];
            }
        }
        input.buttons = controls.buttons(&[
            ("jump", button::JUMP),
            ("run", button::RUN),
            ("crouch", button::CROUCH),
            ("reload", button::RELOAD),
        ]);
        if hands_free {
            input.buttons |= controls.buttons(&[("fire", button::FIRE), ("second", button::SECOND)]);
            input.buttons |= std::mem::take(&mut self.strikes);
        }
        // Only the brood has a second ability on the other button. Wardens aim with it.
        if world.get_or_default::<Player>(me).kind <= kinds::WARDEN {
            let aims = if self.stays[1] { self.kept[1] } else { input.buttons & button::SECOND != 0 };
            input.buttons = input.buttons & !button::SECOND | if aims { button::AIM } else { 0 };
        }
        input.buttons |= u32::from(self.lamp) * button::LAMP;
        if self.stays[0] {
            input.buttons = input.buttons & !button::CROUCH | if self.kept[0] { button::CROUCH } else { 0 };
        }
        input
    }

    fn camera(&self, session: &Session<Lowlight>, now: f64) -> Option<Camera> {
        let above = oversees(&session.world, session.me);
        let field_of_view = self.field_of_view(above);
        Some(Camera { spot: self.eye(session, now)?, field_of_view })
    }

    fn show(&mut self, session: &Session<Lowlight>, now: f64, scene: &mut Scene, page: &mut Page) {
        let seconds = ((now - self.last) as f32).clamp(0.0, 0.1);
        self.last = now;
        if let Some((_, left)) = &mut self.sure {
            *left -= seconds;
            self.sure = self.sure.take().filter(|(_, left)| *left > 0.0);
        }
        let world = &session.world;
        let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
        self.ending.follow(&game, world.tick, seconds);
        self.watch(session, now, seconds);
        let Some(eye) = self.eye(session, now) else { return };
        self.show_world(session, now, seconds, &eye, scene, page);
        self.show_screen(session, seconds, &eye, page);
        let alive = session.world.has::<Health>(session.me);
        if alive || self.last_eye.is_none() || oversees(&session.world, session.me) {
            (self.last_eye, self.gone) = (Some(eye), 0.0);
        } else {
            self.gone += seconds;
        }
        self.looked = (0.0, 0.0);
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(LowlightView);
