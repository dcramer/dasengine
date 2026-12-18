use das_entity::text::{number, words};
use das_math::{Quat, Vec3, atan2};

/// What a camera looks at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    Point(Vec3),
    /// The eyes of an actor, by their place in the list.
    Actor(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub time: f32,
    /// It jumps here, and does not glide.
    pub cut: bool,
    pub at: Vec3,
    pub to: Aim,
    /// Degrees from top to bottom.
    pub view: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Walk {
        from: f32,
        until: f32,
        to: Vec3,
    },
    /// Degrees to the left of straight ahead.
    Turn {
        time: f32,
        faces: f32,
    },
}

impl Move {
    fn times(&self) -> (f32, f32) {
        match *self {
            Self::Walk { from, until, .. } => (from, until),
            Self::Turn { time, .. } => (time, time + TURNS),
        }
    }
}

/// Seconds that somebody takes to turn.
pub(crate) const TURNS: f32 = 0.7;

#[derive(Clone, Debug, PartialEq)]
pub struct Act {
    pub time: f32,
    pub does: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub time: f32,
    pub seconds: f32,
    pub says: String,
    /// Words for the face.
    pub feels: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Actor {
    pub name: String,
    pub starts: Vec3,
    pub faces: f32,
    pub moves: Vec<Move>,
    pub acts: Vec<Act>,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub time: f32,
    pub name: String,
    pub loud: f32,
    /// `None` is heard everywhere alike.
    pub at: Option<Vec3>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub number: u32,
    pub name: String,
    pub seconds: f32,
    /// Nobody may skip it.
    pub whole: bool,
    pub cameras: Vec<Camera>,
    pub actors: Vec<Actor>,
    pub sounds: Vec<Sound>,
    /// When, and how strong from 0 to 1.
    pub shakes: Vec<(f32, f32)>,
    pub darks: Vec<(f32, f32)>,
    /// Words for the rules.
    pub tells: Vec<(f32, String)>,
}

/// All scenes of a game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scenes {
    pub all: Vec<Scene>,
}

/// How far a walk is after some seconds, from 0 to 1. It starts and ends gently.
pub(crate) fn walked(since: f32, whole: f32) -> f32 {
    let gentle = 0.35_f32.min(whole * 0.5).max(1e-3);
    let since = since.clamp(0.0, whole);
    let fast = 1.0 / (whole - gentle).max(1e-3);
    let ends = whole - since;
    if since < gentle {
        fast * since * since / (2.0 * gentle)
    } else if ends < gentle {
        1.0 - fast * ends * ends / (2.0 * gentle)
    } else {
        fast * (since - gentle * 0.5)
    }
}

/// Degrees to the left of straight ahead.
fn way_of(way: Vec3) -> Option<f32> {
    (way.x.abs() + way.z.abs() > 0.01).then(|| atan2(-way.x, -way.z).to_degrees())
}

impl Actor {
    /// Where they are at some time, and how they are turned, seen from where the scene is set.
    pub fn spot(&self, time: f32) -> (Vec3, Quat) {
        let (mut at, mut faces) = (self.starts, turned(self.faces));
        for step in &self.moves {
            match *step {
                Move::Walk { from, until, to } if time > from => {
                    // They turn while they take the first steps.
                    if let Some(way) = way_of(to - at) {
                        faces = faces.blend(turned(way), ((time - from) / (TURNS * 0.6)).min(1.0));
                    }
                    at += (to - at) * walked(time - from, until - from);
                }
                Move::Turn { time: from, faces: to } if time > from => {
                    let part = ((time - from) / TURNS).min(1.0);
                    faces = faces.blend(turned(to), part * part * (3.0 - 2.0 * part));
                }
                _ => {}
            }
        }
        (at, faces.normalized())
    }

    /// What they do at some time. Nothing if there are no words for it.
    pub fn does(&self, time: f32) -> &str {
        self.acts.iter().take_while(|act| act.time <= time).last().map_or("", |act| &act.does)
    }

    pub fn says(&self, time: f32) -> Option<&Line> {
        self.lines.iter().find(|line| (line.time..line.time + line.seconds).contains(&time))
    }
}

fn turned(degrees: f32) -> Quat {
    Quat::around(Vec3::Y, degrees.to_radians())
}

impl Scenes {
    pub fn number(&self, number: u32) -> Option<&Scene> {
        self.all.iter().find(|scene| scene.number == number)
    }

    /// # Errors
    /// If there is none with this name. It says which there are.
    pub fn called(&self, name: &str) -> Result<&Scene, String> {
        self.all.iter().find(|scene| scene.name == name).ok_or_else(|| {
            let names: Vec<_> = self.all.iter().map(|scene| scene.name.as_str()).collect();
            format!("there is no scene {name}. There is {}", names.join(", "))
        })
    }

    /// Reads a text such as the one at the start of this crate.
    ///
    /// # Errors
    /// If a line means nothing, or if a scene cannot be played as it is written. It says which line.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut scenes = Self::default();
        let lines: Vec<&str> = text.lines().collect();
        let wrong = |i: usize, what: String| format!("line {}: {what}\n  {}", i + 1, lines[i].trim());
        // Cameras that look at somebody who may come later in the text: scene, camera, line and name.
        let mut looks: Vec<(usize, usize, usize, &str)> = Vec::new();
        let mut starts = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            let words = words(line).map_err(|what| wrong(i, what))?;
            if words.is_empty() {
                continue;
            }
            if let ["scene", ..] = words[..] {
                let scene = scenes.new_scene(&words).map_err(|what| wrong(i, what))?;
                scenes.all.push(scene);
                starts.push(i);
                continue;
            }
            let Some(at) = scenes.all.len().checked_sub(1) else {
                return Err(wrong(i, "before this comes: scene, its number, and its name".into()));
            };
            let scene = &mut scenes.all[at];
            if let Some(name) = scene.line(&words).map_err(|what| wrong(i, what))? {
                looks.push((at, scene.cameras.len() - 1, i, name));
            }
        }
        for (scene, camera, i, name) in looks {
            let scene = &mut scenes.all[scene];
            let Some(actor) = scene.actors.iter().position(|actor| actor.name == name) else {
                return Err(wrong(i, format!("there is no actor {name} in this scene")));
            };
            scene.cameras[camera].to = Aim::Actor(actor);
        }
        for (scene, i) in scenes.all.iter().zip(starts) {
            scene.check().map_err(|what| wrong(i, what))?;
        }
        Ok(scenes)
    }

    fn new_scene(&self, words: &[&str]) -> Result<Scene, String> {
        let [_, digits, name] = words else {
            return Err("a scene is written as: scene 1 name".into());
        };
        let number = number(&mut [*digits].into_iter(), "the number of the scene", 1..=1_000_000)?;
        if self.all.iter().any(|scene| scene.number == number || scene.name == *name) {
            return Err("another scene has this number or this name".into());
        }
        Ok(Scene { number, name: (*name).to_owned(), ..Scene::default() })
    }
}

type Words<'a, 'b> = std::iter::Peekable<std::iter::Copied<std::slice::Iter<'b, &'a str>>>;

fn point<'a>(rest: &mut Words<'a, '_>) -> Result<Vec3, String> {
    let mut one = |of: &str| number(rest, of, -10_000.0..=10_000.0_f32);
    Ok(Vec3::new(one("metres to the right")?, one("metres up")?, one("metres back")?))
}

fn time(rest: &mut Words) -> Result<f32, String> {
    number(rest, "the time in seconds", 0.0..=3600.0)
}

fn expect(rest: &mut Words, word: &str) -> Result<(), String> {
    match rest.next() {
        Some(found) if found == word => Ok(()),
        found => {
            Err(format!("here comes the word {word}, and not {}", found.unwrap_or("the end of the line")))
        }
    }
}

/// Everything that is left, as one text.
fn all(rest: Words) -> String {
    rest.collect::<Vec<_>>().join(" ")
}

impl Scene {
    /// Reads one line. Gives the name of the actor if a camera looks at one.
    fn line<'a>(&mut self, words: &[&'a str]) -> Result<Option<&'a str>, String> {
        let mut rest = words[1..].iter().copied().peekable();
        let mut looks = None;
        match words[0] {
            "lasts" => self.seconds = number(&mut rest, "how many seconds it lasts", 0.1..=3600.0)?,
            "whole" => self.whole = true,
            kind @ ("camera" | "cut") => {
                let time = time(&mut rest)?;
                expect(&mut rest, "at")?;
                let at = point(&mut rest)?;
                expect(&mut rest, "to")?;
                let to = match rest.peek() {
                    Some(word) if word.parse::<f32>().is_err() => {
                        looks = rest.next();
                        Aim::Actor(0)
                    }
                    _ => Aim::Point(point(&mut rest)?),
                };
                let before = self.cameras.last().map_or(50.0, |camera| camera.view);
                let view = if rest.peek().is_some() {
                    expect(&mut rest, "view")?;
                    number(&mut rest, "how many degrees it sees", 2.0..=120.0)?
                } else {
                    before
                };
                // A cut may come at the end of a glide.
                let before = self.cameras.last().map(|camera| camera.time);
                in_order(before.filter(|before| kind != "cut" || time != *before), time, "camera")?;
                let cut = kind == "cut" || self.cameras.is_empty();
                self.cameras.push(Camera { time, cut, at, to, view });
            }
            "actor" => {
                let name = rest.next().ok_or("an actor needs a name")?.to_owned();
                if self.actors.iter().any(|actor| actor.name == name) {
                    return Err(format!("{name} is in this scene already"));
                }
                let (moves, acts, lines) = (Vec::new(), Vec::new(), Vec::new());
                self.actors.push(Actor { name, starts: Vec3::ZERO, faces: 0.0, moves, acts, lines });
            }
            "starts" | "walks" | "turns" | "does" | "says" => {
                let actor = self.actors.last_mut().ok_or("before this comes: actor, and a name")?;
                return actor.line(words[0], rest).map(|()| None);
            }
            "sound" => {
                let (time, name) = (time(&mut rest)?, rest.next().ok_or("a sound needs a name")?.to_owned());
                let mut sound = Sound { time, name, loud: 1.0, at: None };
                while let Some(word) = rest.next() {
                    match word {
                        "loud" => sound.loud = number(&mut rest, "how loud it is", 0.0..=10.0)?,
                        "at" => sound.at = Some(point(&mut rest)?),
                        _ => return Err(format!("{word} is not known here. Use loud or at")),
                    }
                }
                self.sounds.push(sound);
            }
            "shake" => {
                self.shakes.push((time(&mut rest)?, number(&mut rest, "how strong it shakes", 0.0..=1.0)?));
            }
            "dark" => {
                let time = time(&mut rest)?;
                in_order(self.darks.last().map(|dark| dark.0), time, "dark")?;
                self.darks.push((time, number(&mut rest, "how dark it is", 0.0..=1.0)?));
            }
            "tells" => {
                let time = time(&mut rest)?;
                in_order(self.tells.last().map(|tell| tell.0), time, "tells")?;
                let words = all(std::mem::replace(&mut rest, [].iter().copied().peekable()));
                if words.is_empty() {
                    return Err("here come words for the rules, such as: tells 11 open-gate".into());
                }
                self.tells.push((time, words));
            }
            other => {
                return Err(format!(
                    "{other} is not known. A line starts with lasts, whole, camera, cut, actor, starts, walks, turns, \
                     does, says, sound, shake, dark or tells"
                ));
            }
        }
        match rest.next() {
            Some(more) => Err(format!("nothing comes after this, but here is {more}")),
            None => Ok(looks),
        }
    }

    /// What can only be said when all of it was read.
    fn check(&self) -> Result<(), String> {
        if self.seconds <= 0.0 {
            return Err("it needs a line that says how long it is, such as: lasts 12".into());
        }
        if self.cameras.first().is_none_or(|camera| camera.time > 0.0) {
            return Err("it needs a camera at 0, or nobody knows where to look from".into());
        }
        let lines = self.actors.iter().flat_map(|actor| &actor.lines);
        let ends = (self.cameras.iter().map(|camera| ("a camera", camera.time)))
            .chain(self.actors.iter().flat_map(|actor| &actor.moves).map(|one| ("a move", one.times().1)))
            .chain(lines.map(|line| ("a line that somebody says", line.time + line.seconds)))
            .chain(self.sounds.iter().map(|sound| ("a sound", sound.time)))
            .chain(self.tells.iter().map(|tell| ("something for the rules", tell.0)));
        for (what, end) in ends {
            if end > self.seconds + 1e-3 {
                return Err(format!(
                    "{what} is not over before {end:.1} s, but the scene lasts only {} s",
                    self.seconds
                ));
            }
        }
        Ok(())
    }
}

fn in_order(before: Option<f32>, time: f32, what: &str) -> Result<(), String> {
    match before {
        Some(before) if time <= before => {
            Err(format!("each {what} comes after the one before, and that one is at {before} s"))
        }
        _ => Ok(()),
    }
}

/// Faster than this, nobody walks or runs. Metres a second.
const FASTEST: f32 = 8.0;

impl Actor {
    fn line(&mut self, kind: &str, mut rest: Words) -> Result<(), String> {
        let free = self.moves.last().map(|step| step.times().1);
        let after = |time: f32| match free {
            Some(free) if time < free - 1e-3 => {
                Err(format!("{} is still busy with the last move until {free:.1} s", self.name))
            }
            _ => Ok(()),
        };
        match kind {
            "starts" => {
                self.starts = point(&mut rest)?;
                if rest.peek().is_some() {
                    expect(&mut rest, "faces")?;
                    self.faces = number(&mut rest, "degrees to the left", -360.0..=360.0)?;
                }
            }
            "walks" => {
                let from = time(&mut rest)?;
                expect(&mut rest, "to")?;
                let until = time(&mut rest)?;
                expect(&mut rest, "at")?;
                let to = point(&mut rest)?;
                after(from)?;
                let speed = self.spot(from).0.distance(to) / (until - from).max(1e-3);
                if speed > FASTEST {
                    return Err(format!(
                        "that would be {speed:.0} metres a second, and nobody is faster than {FASTEST}. Give it more time"
                    ));
                }
                self.moves.push(Move::Walk { from, until, to });
            }
            "turns" => {
                let time = time(&mut rest)?;
                after(time)?;
                let faces = number(&mut rest, "degrees to the left", -360.0..=360.0)?;
                self.moves.push(Move::Turn { time, faces });
            }
            "does" => {
                let time = time(&mut rest)?;
                in_order(self.acts.last().map(|act| act.time), time, "does")?;
                self.acts.push(Act { time, does: all(rest) });
                return Ok(());
            }
            _ => {
                let time = time(&mut rest)?;
                expect(&mut rest, "for")?;
                let seconds = number(&mut rest, "how many seconds", 0.1..=60.0)?;
                let says = rest.next().ok_or("here comes what they say, in quotes")?.to_owned();
                if rest.peek().is_some() {
                    expect(&mut rest, "feels")?;
                }
                if self.lines.last().is_some_and(|line| time < line.time + line.seconds) {
                    return Err(format!("{} has not finished the line before", self.name));
                }
                self.lines.push(Line { time, seconds, says, feels: all(rest) });
                return Ok(());
            }
        }
        rest.next().map_or(Ok(()), |more| Err(format!("nothing comes after this, but here is {more}")))
    }
}
