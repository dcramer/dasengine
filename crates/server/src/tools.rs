//! The commands that agents and people use on a running world: `look`, `edit` and `time`.
//!
//! Answers are short, say where things are in words and numbers, and errors name a fix.

use crate::{
    change::Change,
    host::{Host, Rules},
};
use das_entity::{Entity, Value, World};
use das_game::Game;
use das_math::{DVec3, Vec3, cos, sin};
use das_place::{Place, Spot, offset, up_at};
use std::fmt::Write;

pub const HELP: &str = "\
look                              what there is: how many of each kind, and every place
look e12                          every field of one thing
look me                           the player who came last. 'me' works wherever an id does
look near e12 [metres]            what is around it, nearest first
look with Walker [Lamp ...]       everything that has these components
look above [e3]                   a place from above, one line for each thing. The page /map draws it
look why e12 [topic]              why it does what it does, now and before
ask map                             something only this game can answer. 'ask' lists what there is
edit e12 Spot.at=1,2,3 ...      change fields. All of them, or none
edit e12 +Lamp  |  edit e12 -Lamp add or remove a component
edit new Spot.at=0,1,0 ...      make something. 'edit new like e12 ...' copies first
edit new 50 like e12 spread=9    make 50, spread over a circle of 9 metres
edit end e12                      remove something
edit undo 3                       undo edit 3
time                              the tick, and whether it is running
time pause | run | step [ticks] | back <seconds> | speed 0.5
time check                        play the last minutes again, and see if they come out the same
time save <name>                  write the last minutes to a file
cost data=0.09 machine=0.20       what a player costs in an hour, at your host's prices for a GB and an hour
stop                              end the server in good order. With --keep the world goes on at the next start";

/// Things made by one command.
const MOST_NEW: usize = 5000;

/// How fast the world runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    pub paused: bool,
    /// 1 is real time.
    pub speed: f64,
    /// Ticks to run while paused.
    pub steps: u32,
}

impl Default for Pace {
    fn default() -> Self {
        Self { paused: false, speed: 1.0, steps: 0 }
    }
}

/// What tools have done so far.
#[derive(Default)]
pub struct Tools {
    pub pace: Pace,
    /// What would undo each edit. The first is edit 1.
    undo: Vec<Vec<Change>>,
    /// Bytes to write to a file of this name, for whoever may write files.
    pub to_save: Option<(String, Vec<u8>)>,
    /// Fields just written, to look at again after the next tick.
    watched: Vec<(Entity, String, Value)>,
}

/// Splits at spaces, but not inside brackets, in case someone writes [1, 2, 3].
fn words(text: &str) -> Vec<String> {
    let (mut out, mut word, mut depth) = (Vec::new(), String::new(), 0);
    for c in text.chars() {
        depth += i32::from(c == '[') - i32::from(c == ']');
        if c.is_whitespace() && depth <= 0 {
            if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
        } else {
            word.push(c);
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

fn entity(world: &World, text: &str) -> Result<Entity, String> {
    let entity: Entity =
        text.parse().map_err(|_| format!("\"{text}\" is not an id like e12. 'look' lists what there is"))?;
    if world.is_alive(entity) {
        return Ok(entity);
    }
    // Ids carry a life number after a slot is used again. Without it, find the one that lives there now.
    let same_slot = |e: &Entity| e.to_bits() as u32 == entity.to_bits() as u32;
    match world.entities().find(same_slot) {
        Some(now) => Err(format!("{entity} is gone. {now} has taken its slot, and is something else")),
        None => Err(format!("{entity} does not exist. 'look' lists what there is")),
    }
}

/// A few words for what something is: its components, without those that nearly everything has.
pub(crate) fn kind_of(world: &World, entity: Entity) -> String {
    let names: Vec<&str> = world.components_of(entity).iter().map(|(_, info)| info.name).collect();
    let telling: Vec<&str> = names.iter().copied().filter(|name| !["Spot", "Shape"].contains(name)).collect();
    if telling.is_empty() { names.join("+") } else { telling.join("+") }
}

/// Where `way` points for someone who faces along `facing`.
fn direction(world: &World, from: &Spot, way: Vec3) -> String {
    let up = up_at(world, from.place, from.at).unwrap_or(Vec3::Y);
    let ahead = from.turn.forward().along_plane(up).direction_or(Vec3::X);
    let right = ahead.cross(up);
    let far = way.length().max(1e-6);
    let mut parts = Vec::new();
    let mut part = |amount: f32, more: &'static str, less: &'static str| {
        if amount.abs() / far > 0.38 {
            parts.push(if amount > 0.0 { more } else { less });
        }
    };
    part(way.dot(up), "above", "below");
    part(way.dot(ahead), "ahead", "behind");
    part(way.dot(right), "right", "left");
    if parts.is_empty() { "here".to_owned() } else { parts.join(" ") }
}

fn line(world: &World, entity: Entity) -> String {
    let mut out = format!("{entity:<8} {}", kind_of(world, entity));
    if let Some(spot) = world.get::<Spot>(entity) {
        let _ = write!(out, "  at {}", Value::DVec3(spot.at));
        if !spot.place.is_none() {
            let _ = write!(out, " in {}", spot.place);
        }
    }
    out
}

const MOST_LINES: usize = 40;

fn listed(mut lines: Vec<String>, narrower: &str) -> String {
    let hidden = lines.len().saturating_sub(MOST_LINES);
    lines.truncate(MOST_LINES);
    if hidden > 0 {
        lines.push(format!("... and {hidden} more. {narrower}"));
    }
    lines.join("\n")
}

fn look(world: &World, words: &[String]) -> Result<String, String> {
    match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => {
            let mut kinds = std::collections::BTreeMap::<String, Vec<Entity>>::new();
            for entity in world.entities() {
                kinds.entry(kind_of(world, entity)).or_default().push(entity);
            }
            let mut lines: Vec<String> = kinds
                .iter()
                .filter(|(_, all)| !world.has::<Place>(all[0]))
                .map(|(kind, all)| match all[..] {
                    [one] => format!("{:>5} {kind}  {one}", 1),
                    _ => format!("{:>5} {kind}  {} to {}", all.len(), all[0], all[all.len() - 1]),
                })
                .collect();
            for (place, _) in world.view::<&Place>() {
                let inside = world.view::<&Spot>().filter(|(_, spot)| spot.place == place).count();
                lines.push(format!("{}, holds {inside}", line(world, place)));
            }
            Ok(format!("{} things\n{}", world.count(), listed(lines, "")))
        }
        ["near", who] => near(world, entity(world, who)?, 10.0),
        ["near", who, metres] => {
            let metres = metres
                .trim_end_matches('m')
                .parse()
                .map_err(|_| format!("\"{metres}\" is not a distance"))?;
            near(world, entity(world, who)?, metres)
        }
        ["above"] => Ok(crate::map::above(world, None)),
        ["above", place] => Ok(crate::map::above(world, Some(entity(world, place)?))),
        ["with", ref names @ ..] if !names.is_empty() => {
            for name in names {
                if world.registry().find(name).is_none() {
                    return Err(unknown(world, name));
                }
            }
            let has = |entity: &Entity| {
                let all = world.components_of(*entity);
                names.iter().all(|name| all.iter().any(|(_, info)| info.name == *name))
            };
            let lines: Vec<String> = world.entities().filter(has).map(|e| line(world, e)).collect();
            let count = lines.len();
            Ok(format!(
                "{count} with {}\n{}",
                names.join(", "),
                listed(lines, "Name more components, or use 'look near'")
            ))
        }
        [who] => {
            let entity = entity(world, who)?;
            let mut out = line(world, entity);
            for (id, info) in world.components_of(entity) {
                let Some((bytes, changed)) = world.bytes(entity, id) else { continue };
                let _ = write!(
                    out,
                    "\n{:<12} (changed {} ticks ago)",
                    info.name,
                    world.tick.saturating_sub(changed)
                );
                for field in info.fields {
                    let value = Value::read(field.kind, &bytes[field.offset..][..field.kind.size()]);
                    let _ = write!(out, "\n  {:<12} {value}", field.name);
                }
            }
            Ok(out)
        }
        _ => Err(format!("that is not a way to look. Try:\n{HELP}")),
    }
}

/// Where something that is about to be made will be.
fn place_of(world: &World, parts: &[(String, Vec<u8>)]) -> Result<DVec3, String> {
    let info = world.registry().find("Spot").map(|id| world.registry().info(id));
    let field = info.and_then(|info| info.fields.iter().find(|field| field.name == "at"));
    let bytes = parts.iter().find(|(name, _)| name == "Spot").map(|(_, bytes)| bytes);
    match field.zip(bytes).map(|(field, bytes)| Value::read(field.kind, &bytes[field.offset..])) {
        Some(Value::DVec3(at)) => Ok(at),
        _ => Err("only things with a Spot can be spread out. Add, for example: Spot.at=0,1,0".to_owned()),
    }
}

fn near(world: &World, who: Entity, metres: f32) -> Result<String, String> {
    let from = *world.get::<Spot>(who).ok_or_else(|| format!("{who} is not anywhere: it has no Spot"))?;
    let mut found: Vec<(f32, Entity, Vec3)> = world
        .view::<&Spot>()
        .filter(|(entity, _)| *entity != who && !world.has::<Place>(*entity))
        .map(|(entity, spot)| (entity, offset(world, &from, spot)))
        .map(|(entity, way)| (way.length(), entity, way))
        .filter(|(far, ..)| *far <= metres)
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let lines = found.iter().map(|(far, entity, way)| {
        format!("{far:>7.2} m {:<22} {}", direction(world, &from, *way), line(world, *entity))
    });
    let lines: Vec<String> = lines.collect();
    Ok(format!(
        "{} within {metres} m of {}\n{}",
        lines.len(),
        line(world, who),
        listed(lines, "Give a shorter distance")
    ))
}

/// How many letters must change to turn one word into the other.
fn letters_apart(a: &str, b: &str) -> usize {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let mut row: Vec<usize> = (0..=b.chars().count()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.chars().enumerate() {
            let best = (row[j].min(row[j + 1]) + 1).min(corner + usize::from(x != y));
            corner = std::mem::replace(&mut row[j + 1], best);
        }
    }
    row[b.chars().count()]
}

/// Offers the closest name when it looks like a typing mistake, and all of them otherwise.
fn suggest(name: &str, all: &[&str]) -> String {
    match all.iter().min_by_key(|known| letters_apart(name, known)) {
        Some(close) if letters_apart(name, close) <= 2 => format!("Did you mean {close}?"),
        _ => format!("There is {}", all.join(", ")),
    }
}

fn unknown(world: &World, name: &str) -> String {
    let all: Vec<&str> = world.registry().all().map(|(_, info)| info.name).collect();
    format!("there is no component {name}. {}", suggest(name, &all))
}

/// `Spot.at=1,2,3`
fn assignment(world: &World, text: &str) -> Result<(String, Value), String> {
    let (path, value) = text
        .split_once('=')
        .ok_or_else(|| format!("\"{text}\" changes nothing. Write it like Spot.at=1,2,3"))?;
    let (component, field) =
        path.split_once('.').ok_or_else(|| format!("\"{path}\" needs a field, like Spot.at"))?;
    let id = world.registry().find(component).ok_or_else(|| unknown(world, component))?;
    let info = world.registry().info(id);
    let field = info.field(field).ok_or_else(|| {
        let fields: Vec<&str> = info.fields.iter().map(|field| field.name).collect();
        format!("{component} has no field {field}. {}", suggest(field, &fields))
    })?;
    Ok((path.to_owned(), Value::parse(field.kind, value)?))
}

impl Tools {
    fn edit<R: Rules>(&mut self, host: &mut Host<R>, words: &[String]) -> Result<String, String> {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let (target, changes) = match words[..] {
            ["undo", number] => return self.undo(host, number),
            ["end", who] => {
                let who = entity(&host.world, who)?;
                (who, vec![Change::End { entity: who }])
            }
            ["new", ref rest @ ..] => {
                let (count, rest) = match *rest {
                    [count, ref rest @ ..] if count.starts_with(|c: char| c.is_ascii_digit()) => {
                        let count = count.parse().ok().filter(|count| (1..=MOST_NEW).contains(count));
                        (count.ok_or_else(|| format!("make between 1 and {MOST_NEW} at a time"))?, rest)
                    }
                    _ => (1, rest),
                };
                let (mut parts, rest) = match *rest {
                    ["like", who, ref rest @ ..] => {
                        let who = entity(&host.world, who)?;
                        let all = host.world.components_of(who).into_iter();
                        let bytes = |id| host.world.bytes(who, id).map(|(bytes, _)| bytes.to_vec());
                        (
                            all.filter_map(|(id, info)| Some((info.name.to_owned(), bytes(id)?))).collect(),
                            rest,
                        )
                    }
                    _ => (Vec::new(), rest),
                };
                let mut spread = 0.0;
                for word in rest {
                    if let Some(metres) = word.strip_prefix("spread=") {
                        let metres = metres.parse::<f64>().ok().filter(|m| (0.0..=1e6).contains(m));
                        spread = metres.ok_or("spread is a number of metres, such as: spread=9")?;
                    } else {
                        set_part(&host.world, &mut parts, word)?;
                    }
                }
                if parts.is_empty() {
                    return Err(
                        "say what it has, such as: edit new Spot.at=0,1,0 Shape.size=1,1,1".to_owned()
                    );
                }
                let mut all = vec![parts; count];
                if spread > 0.0 {
                    let middle = place_of(&host.world, &all[0])?;
                    for (i, parts) in all.iter_mut().enumerate() {
                        // As the seeds of a sunflower: even, however many there are.
                        let far = spread * ((i as f64 + 0.5) / count as f64).sqrt();
                        let turn = i as f32 * 2.399_963;
                        let (x, z) = (f64::from(cos(turn)) * far, f64::from(sin(turn)) * far);
                        let at = format!("Spot.at={},{},{}", middle.x + x, middle.y, middle.z + z);
                        set_part(&host.world, parts, &at)?;
                    }
                }
                (
                    Entity::NONE,
                    all.into_iter().map(|parts| Change::New { parts, lists: Vec::new() }).collect(),
                )
            }
            [who, ref rest @ ..] if !rest.is_empty() => {
                let who = entity(&host.world, who)?;
                let mut changes = Vec::new();
                for word in rest {
                    changes.push(if let Some(name) = word.strip_prefix('+') {
                        host.world.registry().find(name).ok_or_else(|| unknown(&host.world, name))?;
                        Change::Add { entity: who, component: name.to_owned() }
                    } else if let Some(name) = word.strip_prefix('-') {
                        Change::Remove { entity: who, component: name.to_owned() }
                    } else {
                        let (path, value) = assignment(&host.world, word)?;
                        Change::Set { entity: who, path, value }
                    });
                }
                (who, changes)
            }
            _ => return Err(format!("say what to change. Try:\n{HELP}")),
        };
        self.make(host, target, changes)
    }

    /// Makes all of the changes or none, and reads them back from the world.
    fn make<R: Rules>(
        &mut self,
        host: &mut Host<R>,
        mut target: Entity,
        changes: Vec<Change>,
    ) -> Result<String, String> {
        let mut undo: Vec<Change> = Vec::new();
        let mut lines = String::new();
        let mut quiet = 0;
        self.watched.clear();
        for (index, change) in changes.into_iter().enumerate() {
            let before = match &change {
                Change::Set { entity, path, .. } => host.world.read(*entity, path).ok(),
                _ => None,
            };
            match host.change(change.clone()) {
                Ok((entity, back)) => {
                    target = entity;
                    undo.splice(0..0, back);
                }
                Err(problem) => {
                    undo.into_iter().for_each(|change| drop(host.change(change)));
                    self.watched.clear();
                    return Err(format!("{problem}. Nothing was changed"));
                }
            }
            match change {
                Change::New { .. } | Change::End { .. } if index >= 5 => quiet += 1,
                Change::Set { entity, path, .. } => {
                    let now = host.world.read(entity, &path)?;
                    let before = before.map_or(String::new(), |before| before.to_string());
                    let _ = write!(lines, "\n  {path}  {before} -> {now}");
                    self.watched.push((entity, path, now));
                }
                Change::Add { component, .. } => drop(write!(lines, "\n  has {component} now")),
                Change::Remove { component, .. } => drop(write!(lines, "\n  no longer has {component}")),
                Change::New { .. } => drop(write!(lines, "\n  made {}", line(&host.world, target))),
                Change::End { .. } => lines.push_str("\n  gone"),
            }
        }
        if quiet > 0 {
            let _ = write!(lines, "\n  and {quiet} more");
        }
        self.undo.push(undo);
        let number = self.undo.len();
        Ok(format!(
            "ok edit {number}  {target}  tick {}  (read back){lines}\n  undo  edit undo {number}",
            host.world.tick
        ))
    }

    fn undo<R: Rules>(&mut self, host: &mut Host<R>, number: &str) -> Result<String, String> {
        let index = number.parse::<usize>().ok().and_then(|number| number.checked_sub(1));
        let index = index.filter(|index| *index < self.undo.len());
        let index = index.ok_or_else(|| format!("there was no edit {number}"))?;
        let changes = self.undo[index].clone();
        if changes.is_empty() {
            return Err(format!("edit {number} was already undone"));
        }
        let done = self.make(host, Entity::NONE, changes)?;
        // Only now, because an undo that failed can work later.
        self.undo[index].clear();
        Ok(done)
    }

    fn time<R: Rules>(&mut self, host: &mut Host<R>, words: &[String]) -> Result<String, String> {
        let per_second = f64::from(<R::Game as das_game::Game>::TICKS_PER_SECOND);
        let number = |text: &str, otherwise: &str| {
            text.parse::<f64>()
                .ok()
                .filter(|n| *n > 0.0 && *n <= 36_000.0)
                .ok_or_else(|| format!("\"{text}\" is not {otherwise}"))
        };
        match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            [] => {}
            ["pause"] => self.pace = Pace { paused: true, steps: 0, ..self.pace },
            ["run"] => self.pace = Pace { paused: false, steps: 0, ..self.pace },
            ["speed", speed] => {
                let speeds = "a speed from 0.01 to 20. 1 is normal";
                let known = number(speed, speeds)?;
                self.pace.speed = Some(known)
                    .filter(|speed| (0.01..=20.0).contains(speed))
                    .ok_or_else(|| format!("\"{speed}\" is not {speeds}"))?;
            }
            ["step"] => self.pace = Pace { paused: true, steps: 1, ..self.pace },
            ["step", ticks] => {
                self.pace =
                    Pace { paused: true, steps: number(ticks, "a number of ticks")? as u32, ..self.pace };
            }
            ["back", seconds] => {
                let ticks = (number(seconds, "a number of seconds")? * per_second) as u32;
                let first = host.recording().map_or(0, |recording| recording.first());
                host.go_back(host.world.tick.saturating_sub(ticks).max(first))?;
                // What was undone or not yet done is no longer certain.
                self.undo.iter_mut().for_each(Vec::clear);
                self.pace = Pace { paused: true, steps: 0, ..self.pace };
            }
            ["check"] => {
                let ticks = host.check_replay()?;
                return Ok(format!("ok the last {ticks} ticks came out exactly the same again"));
            }
            ["save", name] => {
                let recording = host.recording().ok_or("this world is not being recorded")?;
                self.to_save = Some((format!("{name}.recording"), recording.to_bytes()));
            }
            _ => return Err(format!("that is not something time can do. Try:\n{HELP}")),
        }
        Ok(self.now(host))
    }

    fn now<R: Rules>(&self, host: &Host<R>) -> String {
        let state = match self.pace {
            Pace { paused: true, steps: 0, .. } => "paused".to_owned(),
            Pace { paused: true, steps, .. } => format!("running {steps} more ticks, then paused"),
            Pace { speed: 1.0, .. } => "running".to_owned(),
            Pace { speed, .. } => format!("running at {speed} times normal speed"),
        };
        let first = host.recording().map_or(host.world.tick, |recording| recording.first());
        format!(
            "tick {}, {state}, {} things, {} players. Can go back to tick {first}\na step takes {:.2} ms of {:.1}, and each player gets {:.0} packets a second",
            host.world.tick,
            host.world.count(),
            host.players().count(),
            host.usual_step() * 1e3,
            1e3 * das_game::seconds_per_tick::<R::Game>(),
            host.packets_per_second()
        )
    }

    /// Runs one command between two ticks. Errors start with "FAILED".
    pub fn command<R: Rules>(&mut self, host: &mut Host<R>, text: &str) -> String {
        let mut words = words(text);
        if let Some(me) = words.iter_mut().find(|word| *word == "me") {
            let Some(player) = host.players().last() else {
                return "FAILED nobody plays yet, so there is no 'me'. Open the game in a browser first"
                    .to_owned();
            };
            *me = player.to_string();
        }
        let result = match words.first().map(String::as_str) {
            Some("look") => {
                let why = words.get(1).is_some_and(|word| word == "why");
                let answer = if why {
                    crate::why::why(&host.world, &words[2..], <R::Game as Game>::TICKS_PER_SECOND.into())
                } else {
                    look(&host.world, &words[1..])
                };
                answer.map(|text| format!("tick {}: {text}", host.world.tick))
            }
            Some("ask") => R::answer(&host.world, &words[1..]),
            Some("edit") => self.edit(host, &words[1..]),
            Some("time") => self.time(host, &words[1..]),
            Some("cost") => host.usage.told(&words[1..]),
            #[cfg(feature = "serve")]
            Some("stop") => {
                crate::stop::now();
                Ok("the server ends after this tick".to_owned())
            }
            #[cfg(not(feature = "serve"))]
            Some("stop") => {
                Err("this world runs inside another program. End that one, and the world ends too".to_owned())
            }
            // For the picture tool, which draws the world on its own.
            Some("world") => {
                self.to_save = Some(("world.save".to_owned(), host.world.save()));
                Ok(format!("tick {}", host.world.tick))
            }
            None | Some("help") => Ok(HELP.to_owned()),
            Some(other) => Err(format!("there is no command {other}. Try:\n{HELP}")),
        };
        result.unwrap_or_else(|problem| format!("FAILED {problem}"))
    }

    /// Looks again after a tick. Says so if a rule has already changed what an edit wrote.
    pub fn second_look<R: Rules>(&mut self, host: &Host<R>) -> String {
        let mut out = String::new();
        for (entity, path, wrote) in self.watched.drain(..) {
            match host.world.read(entity, &path) {
                Ok(now) if now == wrote => {}
                Ok(now) => drop(write!(out, "\n  note  one tick later a rule had made {path} {now}")),
                Err(_) => drop(write!(out, "\n  note  one tick later {entity} no longer had {path}")),
            }
        }
        out
    }

    /// True while an answer should wait for the next tick.
    pub fn is_watching(&self) -> bool {
        !self.watched.is_empty() && !self.pace.paused
    }
}

/// Puts one assignment, or `+Component`, into the parts of something new.
fn set_part(world: &World, parts: &mut Vec<(String, Vec<u8>)>, word: &str) -> Result<(), String> {
    let name = word.trim_start_matches('+').split(['.', '=']).next().unwrap_or_default();
    let id = world.registry().find(name).ok_or_else(|| unknown(world, name))?;
    let info = world.registry().info(id);
    if !parts.iter().any(|(known, _)| known == name) {
        let mut bytes = vec![0; info.size];
        (info.default)(&mut bytes);
        parts.push((name.to_owned(), bytes));
    }
    if word.starts_with('+') {
        return Ok(());
    }
    let (path, value) = assignment(world, word)?;
    let field = path.split_once('.').and_then(|(_, field)| info.field(field)).expect("checked above");
    let bytes = &mut parts.iter_mut().find(|(known, _)| known == name).expect("added above").1;
    value.write(field.kind, &mut bytes[field.offset..][..field.kind.size()])
}
