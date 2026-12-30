//! One player at this computer: their connection to the world, what they see, and what they hear.

use crate::{
    AssetStore, AudioOut, Touch, UiLayer,
    audio::{loops, notes, voices},
    clock,
    helpers::{Helpers, Start},
    packs::Packs,
    settings::{KEYS, LANGUAGE, Settings},
};
use das_client::{
    Controls, Film, Keys, Models, Page, Session, View,
    allowance::{Allowance, Curtain},
    scene,
};
use das_game::Game;
use das_model::layers::Materials;
use das_net::FromPlayer;
use das_render::{KeepUp, MeshId, Packed, Renderer, Scene};
use das_server::{Link, OtherEnd, link};
use std::sync::mpsc::{Sender, TryRecvError};

/// How loud everything and the music are until somebody chooses.
const LOUD: f32 = 0.7;
/// Milliseconds that there are for one picture.
const ROOM: f64 = 1000.0 / 60.0;

/// What a button of the page wants done with the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouse {
    Play,
    Pause,
}

/// What the game made before there was anything to draw with.
struct Ready {
    /// In the order of their numbers.
    meshes: Vec<Packed>,
    materials: Materials,
}

/// What the picture that was just drawn cost.
#[derive(Clone, Copy, Debug)]
pub struct Drawn {
    /// When it began, on the [`clock`].
    pub start: f64,
    /// The usual milliseconds from one picture to the next.
    pub period: f64,
    /// Milliseconds of work, without waiting for the screen.
    pub work: f64,
}

pub struct Player<V: View> {
    view: V,
    page: Page,
    pub controls: Controls,
    pub session: Session<V::Game>,
    pub settings: Settings,
    ready: Option<Ready>,
    helpers: Helpers,
    packs: Packs,
    ui: Box<dyn UiLayer>,
    /// For the page, besides what the game says. It goes with the next picture, so that there is one message for each.
    news: Vec<(String, String)>,
    audio: Box<dyn AudioOut>,
    door: Sender<Link>,
    /// Our end of the connection, once there is one.
    link: Option<OtherEnd>,
    again_at: f64,
    /// The mouse belongs to a menu of the game.
    pub mouse_free: bool,
    /// The echo that was told last, and whether sounds went on then.
    echo: [f32; 4],
    looped: bool,
    /// Whether the page was asked for a new picture since it was last told of.
    thought: bool,
    curtain: Curtain,
    whole: bool,
    keep_up: KeepUp,
    /// When the picture before this one began.
    last: f64,
    /// Of this second, in milliseconds.
    gaps: Vec<f64>,
    work: Vec<f64>,
    second: f64,
    /// Everything that went wrong so far. The first so many were said.
    pub problems: Vec<String>,
    said: usize,
}

impl<V: View> Player<V> {
    /// Starts the game itself, and everything that needs no graphics card: helpers, and what comes from the disk.
    pub fn begin(
        store: &AssetStore,
        mut settings: Settings,
        mut page: Page,
        mut ui: Box<dyn UiLayer>,
        mut audio: Box<dyn AudioOut>,
        door: Sender<Link>,
    ) -> Result<Self, String> {
        let mut view = V::default();
        let mut meshes = Vec::new();
        let mut load = |mesh: &Packed| {
            meshes.push(mesh.clone());
            MeshId(meshes.len() as u32 - 1)
        };
        let mut models = Models::coarse_only(&mut load);
        view.start(&mut models, &mut page)?;
        let Models { unfinished, even, materials, packs, .. } = models;
        let mut problems = Vec::new();
        let packs = Packs::load(store, packs, &mut problems);
        let start = Start {
            models: unfinished,
            meshes: even,
            sounds: page.take_sounds(),
            clips: page.take_clips(),
            materials: materials.added().to_owned(),
        };
        let helpers = Helpers::start::<V>(start, store, &mut problems);

        let mut controls = Controls { keys: Keys::new(V::actions())?, ..Controls::default() };
        controls.keys.read(settings.get(KEYS).unwrap_or_default());
        let mut told = Vec::new();
        let words = page.take_words();
        if !words.is_empty() {
            told.push(("words".to_owned(), words));
        }
        told.push(("language".to_owned(), settings.get(LANGUAGE).unwrap_or_default().to_owned()));
        for (name, value) in chosen(&settings) {
            told.push((format!("kept-{name}"), value.to_owned()));
            controls.asked.push(format!("{name}={value}"));
        }
        ui.apply(&told);
        tell_volume(&settings, &mut *audio);
        let mut session = Session::new();
        session.key = settings.key()?;
        Ok(Self {
            view,
            page,
            controls,
            session,
            settings,
            ready: Some(Ready { meshes, materials }),
            helpers,
            packs,
            ui,
            news: Vec::new(),
            audio,
            door,
            link: None,
            again_at: 0.0,
            mouse_free: false,
            echo: [-1.0; 4],
            looped: false,
            thought: false,
            curtain: Curtain::default(),
            whole: false,
            keep_up: KeepUp::default(),
            last: 0.0,
            gaps: Vec::new(),
            work: Vec::new(),
            second: 0.0,
            problems,
            said: 0,
        })
    }

    /// Gives a new renderer everything that the game has made so far.
    pub fn furnish(&mut self, renderer: &mut Renderer) {
        let Some(Ready { meshes, materials }) = self.ready.take() else { return };
        renderer.set_clock(clock);
        renderer.shape_elsewhere();
        for (number, mesh) in meshes.iter().enumerate() {
            let id = renderer.add_packed(mesh);
            debug_assert_eq!(
                id,
                MeshId(number as u32),
                "the renderer counts its meshes in another way than we do"
            );
        }
        renderer.set_materials(&materials);
    }

    /// Goes into the world. Whoever was there before is the same person.
    pub fn connect(&mut self) {
        let (own, other) = link();
        // If it has no door any more, that is said by whoever runs it.
        let _ = self.door.send(own);
        let _ = other.to.try_send(self.session.hello());
        self.link = Some(other);
    }

    fn send(&self, message: Vec<u8>) {
        // What finds no room is lost, as on any network, and both sides know how to live with that.
        let _ = self.link.as_ref().map(|link| link.to.try_send(message));
    }

    /// Takes everything that the world has said since the last time.
    pub fn hear(&mut self, now: f64) {
        loop {
            let Some(link) = &self.link else { return };
            match link.from.try_recv() {
                Ok(message) => match self.session.receive(&message, now) {
                    Ok(Some(answer)) => self.send(answer),
                    Ok(None) => {}
                    Err(problem) => {
                        self.problems.push(format!("a message from the world made no sense: {problem}"));
                    }
                },
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    if self.session.refused.is_none() && now >= self.again_at {
                        self.again_at = now + 1.0;
                        self.session = self.session.again();
                        self.connect();
                    }
                    break;
                }
            }
        }
        if std::mem::take(&mut self.session.forgotten) {
            self.session.refused = Some(
                "Everything that was kept about you is deleted. Start the game again as somebody new"
                    .to_owned(),
            );
            if let Err(problem) = self.settings.forget() {
                self.problems.push(problem);
            }
        }
        if let Some(why) = &self.session.refused
            && !self.problems.contains(why)
        {
            self.problems.push(why.clone());
        }
    }

    /// One look of the player and what they do, and then the next picture. `None` until they are in the world.
    pub fn think(&mut self, now: f64) -> Option<Scene> {
        let (view, controls) = (&mut self.view, &mut self.controls);
        self.page.show_keys(&controls.keys, controls.pad);
        view.look(controls, &self.session.world, self.session.me);
        controls.mouse = (0.0, 0.0);
        controls.wheel = 0.0;
        controls.asked.clear();
        controls.struck.clear();
        let inputs = self.session.act(now, |world, me| {
            let input = view.control(controls, world, me);
            // A press counts for one tick, and holding for all of them.
            controls.pressed.clear();
            input
        });
        if let Some(inputs) = inputs {
            self.send(inputs);
        }
        if let Some(film) = &mut self.session.film {
            film.begin(now);
        }
        let scene = scene(&mut self.view, &self.session, now, &mut self.page);
        self.thought = true;
        self.tell();
        scene
    }

    /// While nobody sees the window: stands still, so that the player is still there when they come back.
    pub fn stay(&mut self, now: f64) {
        self.hear(now);
        let inputs = self.session.act(now, |_, _| <V::Game as Game>::Input::default());
        if let Some(inputs) = inputs {
            self.send(inputs);
        }
        self.tell();
    }

    /// Everything that the page and the loudspeaker do not know yet.
    pub fn tell(&mut self) {
        self.page.set("me", self.session.me.to_string());
        self.ui.drain_problems(&mut self.problems);
        let mut news = self.page.news();
        news.values.append(&mut self.news);
        let kept = news.values.iter().rfind(|(name, _)| name == "keys-kept");
        if let Some(Err(problem)) = kept.map(|(_, keys)| self.settings.set(KEYS, keys)) {
            self.problems.push(problem);
        }
        for problem in &self.problems[self.said..] {
            eprintln!("PROBLEM: {problem}");
            news.values.push(("problem".to_owned(), problem.clone()));
        }
        self.said = self.problems.len();
        if !news.values.is_empty() {
            self.ui.apply(&news.values);
        }
        self.ui.keep_up();
        if !news.plays.is_empty() {
            self.audio.play(&voices(&news.plays));
        }
        if !news.notes.is_empty() {
            self.audio.notes(&notes(&news.notes));
        }
        // Without a new picture nobody said what goes on, and so it does.
        if std::mem::take(&mut self.thought) || cfg!(fault = "a_slow_picture_ends_all_sounds") {
            if !news.loops.is_empty() || self.looped {
                self.audio.keep(&loops(&news.loops));
            }
            self.looped = !news.loops.is_empty();
        }
        if news.room.iter().zip(self.echo).any(|(now, told)| (now - told).abs() > 0.01) {
            self.audio.room(news.room);
            self.echo = news.room;
        }
        self.mouse_free = news.mouse_free;
    }

    /// Gives the renderer what has become ready, as much as there is time for after this picture.
    pub fn after_picture(&mut self, renderer: &mut Renderer, scene: &mut Scene, drawn: Drawn) {
        let Drawn { start, period, work } = drawn;
        let now = clock();
        self.helpers.take_orders(&mut scene.orders);
        let hidden = !self.curtain.is_open();
        let mut allowance = Allowance::after_picture(start * 1000.0, now * 1000.0, period, hidden);
        let audio = &mut self.audio;
        let sound = |number, samples| audio.add(number, samples);
        self.helpers.deliver(renderer, &mut self.view, &mut allowance, sound, &mut self.problems);
        let skins = renderer.wanted_skins();
        let sharper = self.packs.take_some(renderer, &skins, &mut allowance, &mut self.problems);
        self.helpers.take_unshaped(renderer);
        self.whole = self.helpers.are_idle() && self.packs.are_there() && !sharper;
        if self.curtain.after_picture(now, self.whole) {
            self.say("loading", "done");
        }
        self.gaps.push((start - std::mem::replace(&mut self.last, start)) * 1000.0);
        self.work.push(work);
    }

    /// Whether nothing was missing in the last picture.
    pub fn has_everything(&self) -> bool {
        self.whole
    }

    /// Whether every sound is there too.
    pub fn has_all_sounds(&self) -> bool {
        self.helpers.have_all_sounds()
    }

    /// How many files of models the game has, and how many of them never came.
    pub fn count_packs(&self) -> [usize; 2] {
        self.packs.count()
    }

    /// Once a second: draws smaller pictures if the graphics card cannot keep up. Then returns how it goes, in words.
    pub fn keep_up(&mut self, renderer: &mut Renderer, now: f64) -> Option<String> {
        if now - self.second < 1.0 || self.gaps.len() < 2 {
            return None;
        }
        self.second = now;
        let (gap, work) = (middle(&mut self.gaps), middle(&mut self.work));
        let slowest = self.gaps.last().copied().unwrap_or_default();
        let mut card = renderer.times().remove("everything").unwrap_or_default();
        let card = (!card.is_empty()).then(|| middle(&mut card));
        let scale = match card {
            Some(card) => self.keep_up.second(card, ROOM),
            None => self.keep_up.second_without_clock(gap, work, ROOM),
        };
        renderer.set_scale(scale);
        if self.keep_up.needs_quick() {
            renderer.use_quick_detail();
        } else {
            renderer.use_full_detail();
        }
        (self.gaps, self.work) = (Vec::new(), Vec::new());
        let card = card.map_or("not measured".to_owned(), |card| format!("{card:.1} ms"));
        let light = if self.keep_up.needs_quick() { ", without traced light" } else { "" };
        let mut words = format!(
            "{:.0} pictures a second, slowest {slowest:.1} ms, work {work:.1} ms, graphics card {card}, {:.0} % of the width{light}",
            1000.0 / gap,
            scale * 100.0
        );
        let sound = self.audio.report();
        if !sound.is_empty() {
            words.push('\n');
            words.push_str(&sound);
        }
        Some(words)
    }

    /// The window has this size now, in real pixels.
    pub fn resize(&mut self, width: u32, height: u32, scale: f64) {
        self.controls.aspect = width as f32 / height.max(1) as f32;
        self.ui.resize(width, height, scale);
    }

    /// Tells the page something of ours with the next picture.
    pub fn say(&mut self, name: &str, value: &str) {
        self.news.push((name.to_owned(), value.to_owned()));
    }

    /// Whether what the player does is meant for the game, and whether the mouse is. Somebody who plays with a gamepad can
    /// still click on the page.
    pub fn plays(&mut self, plays: bool, with_mouse: bool) {
        self.controls.locked = plays;
        self.ui.set_interactive(!with_mouse);
        if !plays {
            self.controls.let_go();
        }
    }

    /// The page, for what has nothing to do with the game.
    pub fn ui(&mut self) -> &mut dyn UiLayer {
        &mut *self.ui
    }

    /// Somebody hides the window, or looks at it again.
    pub fn rest(&mut self, rests: bool) {
        self.controls.let_go();
        self.audio.rest(rests);
    }

    /// What the player clicked since the last time, and what that means for the mouse.
    pub fn hear_page(&mut self) -> Option<Mouse> {
        let mut commands = Vec::new();
        self.ui.drain_commands(&mut commands);
        commands.iter().filter_map(|command| self.command(command)).last()
    }

    /// What the player pressed while the page had the keys and the mouse.
    pub fn touches(&mut self) -> Vec<Touch> {
        let mut touches = Vec::new();
        self.ui.drain_touches(&mut touches);
        touches
    }

    /// What a button of the page says.
    pub fn command(&mut self, command: &str) -> Option<Mouse> {
        let done = match command.split_once(' ') {
            Some(("language", code)) => {
                self.say("language", code);
                self.settings.set(LANGUAGE, code)
            }
            Some(("keep", choice)) => match choice.split_once('=').filter(|(name, _)| !is_ours(name)) {
                Some((name, value)) => {
                    let done = self.settings.set(name, value);
                    tell_volume(&self.settings, &mut *self.audio);
                    self.controls.asked.push(choice.to_owned());
                    done
                }
                None => Err(format!("\"{command}\" should be like: keep volume=0.5")),
            },
            _ if command == "pause" => return Some(Mouse::Pause),
            _ if command == "forget-me" => {
                self.send(FromPlayer::Forget.to_bytes());
                Ok(())
            }
            _ => {
                let film =
                    command.strip_prefix("camera").filter(|rest| rest.is_empty() || rest.starts_with(' '));
                if let Some(film) = film {
                    Film::read(film, self.session.me).map(|film| self.session.film = film)
                } else {
                    if !self.controls.keys.hear(command) {
                        self.controls.asked.push(command.to_owned());
                    }
                    Ok(())
                }
            }
        };
        if let Err(problem) = done {
            self.problems.push(problem);
        }
        (command == "play").then_some(Mouse::Play)
    }
}

/// Names that no input of a page may have.
fn is_ours(name: &str) -> bool {
    name.starts_with("das-")
}

/// What the player chose for the inputs of the page.
fn chosen(settings: &Settings) -> impl Iterator<Item = (&str, &str)> {
    settings.all().filter(|(name, _)| !is_ours(name))
}

fn tell_volume(settings: &Settings, audio: &mut dyn AudioOut) {
    let part = |name| settings.get(name).and_then(|text| text.parse().ok()).unwrap_or(LOUD);
    audio.volume(f32::clamp(part("volume"), 0.0, 1.0), f32::clamp(part("music"), 0.0, 1.0));
}

/// The one in the middle. Sorts them.
fn middle(all: &mut [f64]) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{audio::Voice, walk::Stroll};
    use das_client::Heard;
    use std::{cell::RefCell, rc::Rc, sync::mpsc::channel};

    /// Remembers what it is told, and says what somebody puts into it.
    #[derive(Clone, Default)]
    struct Paper {
        told: Rc<RefCell<Vec<(String, String)>>>,
        clicks: Rc<RefCell<Vec<String>>>,
        loud: Rc<RefCell<Vec<(f32, f32)>>>,
        on: Rc<RefCell<Vec<usize>>>,
    }

    impl Paper {
        fn last(&self, name: &str) -> Option<String> {
            self.told.borrow().iter().rfind(|(own, _)| own == name).map(|(_, value)| value.clone())
        }
    }

    impl UiLayer for Paper {
        fn apply(&mut self, changes: &[(String, String)]) {
            self.told.borrow_mut().extend_from_slice(changes);
        }
        fn set_interactive(&mut self, on: bool) {
            self.told.borrow_mut().push(("interactive".to_owned(), on.to_string()));
        }
        fn drain_commands(&mut self, commands: &mut Vec<String>) {
            commands.append(&mut self.clicks.borrow_mut());
        }
        fn resize(&mut self, width: u32, height: u32, scale: f64) {
            self.told.borrow_mut().push(("size".to_owned(), format!("{width} {height} {scale}")));
        }
    }

    impl AudioOut for Paper {
        fn add(&mut self, _: usize, _: Vec<f32>) {}
        fn play(&mut self, _: &[Voice]) {}
        fn keep(&mut self, voices: &[Voice]) {
            self.on.borrow_mut().push(voices.len());
        }
        fn notes(&mut self, _: &[crate::Note]) {}
        fn room(&mut self, _: [f32; 4]) {}
        fn volume(&mut self, all: f32, music: f32) {
            self.loud.borrow_mut().push((all, music));
        }
        fn rest(&mut self, _: bool) {}
    }

    fn player(paper: &Paper, settings: Settings) -> Player<Stroll> {
        let store = AssetStore::find("nothing", None).unwrap();
        let (ui, audio) = (Box::new(paper.clone()), Box::new(paper.clone()));
        Player::begin(&store, settings, Page::interactive(), ui, audio, channel().0).unwrap()
    }

    #[test]
    fn a_sound_goes_on_while_a_picture_takes_long() {
        let file = std::env::temp_dir().join(format!("das_desktop-slow-{}", std::process::id()));
        let paper = Paper::default();
        let mut player = player(&paper, Settings::open(file.clone()).unwrap());
        let _ = std::fs::remove_file(file);
        player.page.keep_playing(1, "step", Heard::default());
        player.think(0.0);
        // The heartbeat of the window, between two pictures.
        player.stay(0.5);
        player.stay(1.0);
        assert_eq!(*paper.on.borrow(), [1]);
        player.page.keep_playing(1, "step", Heard::default());
        player.think(1.5);
        player.think(1.6);
        player.think(1.7);
        assert_eq!(*paper.on.borrow(), [1, 1, 0], "the game wants it no more, and says so once");
    }

    #[test]
    fn what_the_player_clicks_reaches_the_game_and_is_there_the_next_time() {
        let file = std::env::temp_dir().join(format!("das_desktop-player-{}", std::process::id()));
        let paper = Paper::default();
        let mut first = player(&paper, Settings::open(file.clone()).unwrap());
        assert_eq!(*paper.loud.borrow(), [(0.7, 0.7)]);
        *paper.clicks.borrow_mut() =
            ["keep volume=0.5", "keep hints=1", "language de", "buy 4", "play"].map(str::to_owned).to_vec();
        assert_eq!(first.hear_page(), Some(Mouse::Play));
        first.plays(true, true);
        assert_eq!(paper.last("interactive").as_deref(), Some("false"));
        first.plays(true, false);
        assert_eq!(paper.last("interactive").as_deref(), Some("true"), "a gamepad needs no mouse");
        assert!(first.controls.locked);
        first.resize(1920, 1080, 1.5);
        assert_eq!(paper.last("size").as_deref(), Some("1920 1080 1.5"));
        assert_eq!(paper.loud.borrow().last(), Some(&(0.5, 0.7)));
        assert_eq!(first.controls.asked, ["volume=0.5", "hints=1", "buy 4", "play"]);
        assert_eq!(first.command("pause"), Some(Mouse::Pause));
        // Nobody writes over who we are.
        first.command("keep das-key=0");
        first.command("keep nonsense");
        assert_eq!(first.problems.len(), 2, "{:?}", first.problems);
        assert_eq!(paper.last("language").as_deref(), Some(""), "it hears of that with the next picture");
        assert_eq!(first.think(0.0).map(|_| ()), None, "there is no world");
        assert_eq!(paper.last("language").as_deref(), Some("de"));
        assert!(paper.last("problem").is_some_and(|said| said.contains("keep volume=0.5")));

        let paper = Paper::default();
        let again = player(&paper, Settings::open(file.clone()).unwrap());
        assert_eq!(again.session.key, first.session.key, "the same person");
        assert_eq!(paper.last("language").as_deref(), Some("de"));
        assert_eq!(paper.last("kept-hints").as_deref(), Some("1"));
        assert_eq!(paper.last("kept-das-key"), None, "and who that is, no page hears");
        assert_eq!(*paper.loud.borrow(), [(0.5, 0.7)]);
        assert_eq!(again.controls.asked, ["hints=1", "volume=0.5"]);
        std::fs::remove_file(file).unwrap();
    }
}
