use crate::words::{ABOUT_SOMEBODY, ASKS, DOES, GOES, Takes, Word, Words};
use das_bonuses::how;
use das_entity::text::words;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// A number, or a word such as the name of one.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Number(f32),
    Word(String),
}

impl From<f32> for Arg {
    fn from(number: f32) -> Self {
        Self::Number(number)
    }
}

impl From<&str> for Arg {
    fn from(word: &str) -> Self {
        Self::Word(word.to_owned())
    }
}

/// A word and what it needs, such as `near person 8`.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub word: String,
    pub with: Vec<Arg>,
}

impl Call {
    pub fn new(word: &str, with: impl IntoIterator<Item = Arg>) -> Self {
        Self { word: word.to_owned(), with: with.into_iter().collect() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub not: bool,
    pub what: Call,
}

/// A number of its own. The seed of each one picks between these two.
#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    pub name: String,
    pub low: f32,
    pub high: f32,
}

/// Grows from 0 to 1 in so many seconds. The seed of each one picks between these two.
#[derive(Clone, Debug, PartialEq)]
pub struct Need {
    pub name: String,
    pub low: f32,
    pub high: f32,
}

/// Something to do, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: String,
    /// All of them must hold. None means always.
    pub asks: Vec<Ask>,
    pub does: Call,
    /// Seconds that it goes on at least, unless a row above has its turn.
    pub least: Arg,
    /// Needs, and the seconds in which this takes them from 1 to 0.
    pub meets: Vec<(String, Arg)>,
    /// One of [`Words::shows`].
    pub shows: Option<String>,
}

impl Row {
    /// Always does this. Add what it depends on with [`Self::when`].
    pub fn new(name: &str, does: Call) -> Self {
        let least = Arg::Number(LEAST);
        Self { name: name.to_owned(), asks: Vec::new(), does, least, meets: Vec::new(), shows: None }
    }

    #[must_use]
    pub fn when(mut self, what: Call) -> Self {
        self.asks.push(Ask { not: false, what });
        self
    }

    #[must_use]
    pub fn unless(mut self, what: Call) -> Self {
        self.asks.push(Ask { not: true, what });
        self
    }

    #[must_use]
    pub fn lasts(mut self, seconds: f32) -> Self {
        self.least = Arg::Number(seconds);
        self
    }

    #[must_use]
    pub fn meets(mut self, need: &str, seconds: f32) -> Self {
        self.meets.push((need.to_owned(), Arg::Number(seconds)));
        self
    }

    #[must_use]
    pub fn shows(mut self, what: &str) -> Self {
        self.shows = Some(what.to_owned());
        self
    }
}

/// One thing after the other.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Do(Call),
    /// Seconds.
    Wait(Arg),
    /// The rest only happens if this holds.
    If(Ask),
}

/// What happens after something else happened.
#[derive(Clone, Debug, PartialEq)]
pub struct When {
    /// `used`, `hit`, `made`, `starts` a row, `near` somebody, `every` so many seconds, or an event of the game.
    pub event: Call,
    pub steps: Vec<Step>,
    /// Not again for so many seconds. For `near`: again after so many, for as long as somebody stays.
    pub again: Option<Arg>,
}

/// A kind of creature or thing, and what it does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kind {
    pub name: String,
    /// It has all that this one has, and what is here comes first or takes its place.
    pub like: Option<String>,
    /// Rows of the other kind that it does not have.
    pub without: Vec<String>,
    pub sets: Vec<Set>,
    pub needs: Vec<Need>,
    /// The first one whose conditions hold is what it does.
    pub rows: Vec<Row>,
    pub whens: Vec<When>,
}

impl Kind {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_owned(), ..Self::default() }
    }

    #[must_use]
    pub fn set(mut self, name: &str, low: f32, high: f32) -> Self {
        self.sets.push(Set { name: name.to_owned(), low, high });
        self
    }
}

/// Seconds that a row goes on if it does not say.
const LEAST: f32 = 1.0;

/// The number that stands for a name in a world. The same in every book, so a book can change while it is in use.
pub fn number_of(name: &str) -> u32 {
    let hash =
        name.bytes().fold(0x811C_9DC5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    hash.max(1)
}

// What follows is the same once more, checked and ready to use.

#[derive(Clone, Copy, Debug)]
pub(crate) enum Amount {
    Is(f32),
    /// A number of the kind.
    Set(usize),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Group {
    /// By its place in [`Words::groups`].
    Game(usize),
    Kind(u32),
}

#[derive(Clone, Debug)]
pub(crate) enum Given {
    Number(Amount),
    Group(Group),
    Need(usize),
    Bonus(u16),
    How(u16),
    Name(String),
}

/// A checked [`Call`]. Those of the engine are matched by their name.
#[derive(Clone, Debug)]
pub(crate) struct Ready {
    pub word: &'static str,
    pub of_game: bool,
    pub with: Vec<Given>,
}

impl Ready {
    pub fn amount(&self, at: usize) -> Amount {
        match self.with.get(at) {
            Some(Given::Number(amount)) => *amount,
            _ => Amount::Is(0.0),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ReadyAsk {
    pub not: bool,
    pub what: Ready,
    pub text: String,
}

#[derive(Clone, Debug)]
pub(crate) struct ReadyRow {
    pub number: u32,
    pub name: String,
    pub asks: Vec<ReadyAsk>,
    pub does: Ready,
    pub text: String,
    pub least: Amount,
    pub meets: Vec<(usize, Amount)>,
    pub shows: Option<u32>,
}

#[derive(Clone, Debug)]
pub(crate) enum ReadyStep {
    Do(Ready),
    Wait(Amount),
    If(ReadyAsk),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Event {
    Named(u32),
    Near(Group, Amount),
    Every(Amount),
}

#[derive(Clone, Debug)]
pub(crate) struct ReadyWhen {
    pub number: u32,
    pub text: String,
    pub event: Event,
    pub steps: Vec<ReadyStep>,
    pub again: Option<Amount>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ReadyKind {
    pub name: String,
    /// Its own number, and those of all that it is like.
    pub numbers: Vec<u32>,
    pub sets: Vec<(u32, Set)>,
    pub needs: Vec<(u32, Need)>,
    pub rows: Vec<ReadyRow>,
    pub whens: Vec<ReadyWhen>,
}

/// All kinds of a game, checked. Read it from a text, or make it from values.
#[derive(Clone, Debug, Default)]
pub struct Book {
    kinds: Vec<Kind>,
    pub(crate) ready: BTreeMap<u32, ReadyKind>,
    /// Kinds that somebody looks for.
    pub(crate) watched: BTreeSet<u32>,
    /// Somebody needs to know what is solid.
    pub(crate) sees: bool,
    pub(crate) groups: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Kind,
    Set(usize),
    Need(usize),
    Row(usize),
    When(usize),
}

/// What is wrong, and where.
struct Wrong {
    kind: usize,
    part: Part,
    what: String,
}

impl Book {
    /// Checks kinds that code has made, such as those that live on a planet.
    ///
    /// # Errors
    /// If something in them means nothing, does not exist, or could never happen. It says what, and in which row.
    pub fn new(kinds: Vec<Kind>, words: &Words) -> Result<Self, String> {
        Self::check(&kinds, words).map_err(|wrong| {
            let kind = &kinds[wrong.kind];
            let part = match wrong.part {
                Part::Kind => String::new(),
                Part::Set(i) => format!(", set {}", kind.sets[i].name),
                Part::Need(i) => format!(", need {}", kind.needs[i].name),
                Part::Row(i) => format!(", row {}", kind.rows[i].name),
                Part::When(i) => format!(", {}", when_text(&kind.whens[i])),
            };
            format!("kind {}{part}: {}", kind.name, wrong.what)
        })
    }

    /// Reads a text such as the one at the start of this crate.
    ///
    /// # Errors
    /// As [`Self::new`]. It says which line.
    pub fn read(text: &str, words: &Words) -> Result<Self, String> {
        let mut reader = Reader::default();
        let lines: Vec<&str> = text.lines().collect();
        let wrong = |i: usize, what: String| format!("line {}: {what}\n  {}", i + 1, lines[i].trim());
        for (i, line) in lines.iter().enumerate() {
            reader.line(line, i).map_err(|what| wrong(i, what))?;
        }
        Self::check(&reader.kinds, words).map_err(|problem| {
            let place =
                |(kind, part, _): &&(usize, Part, usize)| (*kind, *part) == (problem.kind, problem.part);
            let line = reader.lines.iter().find(place).map_or(0, |(.., line)| *line);
            wrong(line, problem.what)
        })
    }

    pub fn kinds(&self) -> &[Kind] {
        &self.kinds
    }

    /// As a text that [`Self::read`] understands, to look at what code has made or to keep it.
    pub fn text(&self) -> String {
        let mut text = String::new();
        for kind in &self.kinds {
            let _ = write!(text, "kind {}", quoted(&kind.name));
            if let Some(like) = &kind.like {
                let _ = write!(text, " like {}", quoted(like));
            }
            text.push('\n');
            for name in &kind.without {
                let _ = writeln!(text, "  without {}", quoted(name));
            }
            let span = |low: f32, high: f32| {
                if low == high { format!("{low}") } else { format!("{low} to {high}") }
            };
            for Set { name, low, high } in &kind.sets {
                let _ = writeln!(text, "  set {} {}", quoted(name), span(*low, *high));
            }
            for Need { name, low, high } in &kind.needs {
                let _ = writeln!(text, "  need {} fills {}", quoted(name), span(*low, *high));
            }
            for row in &kind.rows {
                let _ = writeln!(text, "  {}", row_text(row));
            }
            for when in &kind.whens {
                let _ = writeln!(text, "  {}", when_text(when));
            }
            text.push('\n');
        }
        text
    }

    fn check(kinds: &[Kind], words: &Words) -> Result<Self, Wrong> {
        let mut book = Self { kinds: kinds.to_vec(), groups: words.groups, ..Self::default() };
        let mut at = BTreeMap::new();
        for (i, kind) in kinds.iter().enumerate() {
            let wrong = |what: String| Wrong { kind: i, part: Part::Kind, what };
            can_be_written(&kind.name).map_err(wrong)?;
            if words.groups.contains(&kind.name.as_str()) {
                return Err(wrong(format!(
                    "the game looks for {} already. Give the kind another name",
                    kind.name
                )));
            }
            if at.insert(number_of(&kind.name), i).is_some() {
                return Err(wrong(format!(
                    "there is a kind {} already. Give one of them another name",
                    kind.name
                )));
            }
        }
        for i in 0..kinds.len() {
            // From itself to the one that all come from.
            let mut line = vec![i];
            while let Some(like) = &kinds[line[line.len() - 1]].like {
                let last = line[line.len() - 1];
                let wrong = |what: String| Wrong { kind: last, part: Part::Kind, what };
                let next = kinds.iter().position(|kind| kind.name == *like).ok_or_else(|| {
                    wrong(format!(
                        "there is no kind {like} to be like. There is {}",
                        names(kinds.iter().map(|kind| &kind.name))
                    ))
                })?;
                if line.contains(&next) {
                    return Err(wrong(format!(
                        "{like} is like this one, so this one cannot be like {like}. Take one of the two away"
                    )));
                }
                line.push(next);
            }
            let ready = Check { kinds, words, line: &line }.kind(&mut book)?;
            book.ready.insert(number_of(&kinds[i].name), ready);
        }
        Ok(book)
    }
}

/// Words that end what comes before them in a line.
const KEYS: &[&str] = &["if", "do", "for", "meets", "shows", "wait", "again"];

/// Whether a name that code has made can be written down and read again.
fn can_be_written(name: &str) -> Result<(), String> {
    if name.is_empty() || name.contains(['"', '\n', '\r']) {
        return Err(format!("{name:?} is no name. Use one word, or several without quotes and in one line"));
    }
    if KEYS.contains(&name) || name.parse::<f32>().is_ok() {
        return Err(format!("{name} means something else in a line. Choose another name"));
    }
    Ok(())
}

fn names<'a>(all: impl Iterator<Item = &'a String>) -> String {
    let all: Vec<&str> = all.map(String::as_str).collect();
    if all.is_empty() { "none".to_owned() } else { all.join(", ") }
}

/// Later ones take the place of earlier ones with the same name.
fn put<T>(list: &mut Vec<T>, new: T, same: impl Fn(&T) -> bool) {
    match list.iter().position(same) {
        Some(at) => list[at] = new,
        None => list.push(new),
    }
}

struct Check<'a> {
    kinds: &'a [Kind],
    words: &'a Words,
    line: &'a [usize],
}

impl Check<'_> {
    fn kind(&self, book: &mut Book) -> Result<ReadyKind, Wrong> {
        let own = self.line[0];
        let mut ready = ReadyKind { name: self.kinds[own].name.clone(), ..ReadyKind::default() };
        ready.numbers = self.line.iter().map(|i| number_of(&self.kinds[*i].name)).collect();
        // The oldest first, so that what is said later counts.
        let mut rows: Vec<(usize, usize, &Row)> = Vec::new();
        let mut whens: Vec<(usize, usize, &When)> = Vec::new();
        for i in self.line.iter().rev().copied() {
            let kind = &self.kinds[i];
            let wrong = |part: Part, what: String| Wrong { kind: i, part, what };
            let twice =
                |name: &str| format!("there are two called {name} here. Give one of them another name");
            for (at, set) in kind.sets.iter().enumerate() {
                if kind.sets[..at].iter().any(|other| other.name == set.name) {
                    return Err(wrong(Part::Set(at), twice(&set.name)));
                }
                can_be_written(&set.name).map_err(|what| wrong(Part::Set(at), what))?;
                if !(set.low.is_finite() && set.high.is_finite() && set.low <= set.high) {
                    return Err(wrong(
                        Part::Set(at),
                        format!("{} to {} is no range. Write the lower number first", set.low, set.high),
                    ));
                }
                put(&mut ready.sets, (number_of(&set.name), set.clone()), |(_, old)| old.name == set.name);
            }
            for (at, need) in kind.needs.iter().enumerate() {
                if kind.needs[..at].iter().any(|other| other.name == need.name) {
                    return Err(wrong(Part::Need(at), twice(&need.name)));
                }
                can_be_written(&need.name).map_err(|what| wrong(Part::Need(at), what))?;
                if !(need.low >= 1.0 && need.high.is_finite() && need.low <= need.high) {
                    return Err(wrong(
                        Part::Need(at),
                        "a need takes at least 1 second to fill, and the lower number comes first".to_owned(),
                    ));
                }
                put(&mut ready.needs, (number_of(&need.name), need.clone()), |(_, old)| {
                    old.name == need.name
                });
            }
            for name in &kind.without {
                let before = rows.len();
                rows.retain(|(.., row)| row.name != *name);
                if rows.len() == before {
                    let there = names(rows.iter().map(|(.., row)| &row.name));
                    return Err(wrong(
                        Part::Kind,
                        format!("there is no row {name} to be without. There is {there}"),
                    ));
                }
            }
            let mut first = Vec::new();
            for (at, row) in kind.rows.iter().enumerate() {
                if kind.rows[..at].iter().any(|other| other.name == row.name) {
                    return Err(wrong(Part::Row(at), twice(&row.name)));
                }
                can_be_written(&row.name).map_err(|what| wrong(Part::Row(at), what))?;
                match rows.iter().position(|(.., old)| old.name == row.name) {
                    Some(place) => rows[place] = (i, at, row),
                    None => first.push((i, at, row)),
                }
            }
            first.append(&mut rows);
            rows = first;
            // Its own answer to an event is instead of the one it would have had.
            whens.retain(|(.., old)| !kind.whens.iter().any(|own| own.event == old.event));
            for (at, when) in kind.whens.iter().enumerate() {
                if kind.whens[..at].contains(when) {
                    return Err(wrong(Part::When(at), "this is here twice. Take one away".to_owned()));
                }
                whens.push((i, at, when));
            }
        }
        let row_names: Vec<&str> = rows.iter().map(|(.., row)| row.name.as_str()).collect();
        let mut always: Option<(usize, &str)> = None;
        for (i, at, row) in &rows {
            let wrong = |what: String| Wrong { kind: *i, part: Part::Row(*at), what };
            if let Some((_, first)) = always.filter(|(kind, _)| kind == i) {
                return Err(wrong(format!(
                    "it never has its turn, because row {first} above it has no condition. Put that one last"
                )));
            }
            if row.asks.is_empty() {
                always = Some((*i, &row.name));
            }
            ready.rows.push(self.row(row, &ready, book).map_err(wrong)?);
        }
        for (i, at, when) in &whens {
            let wrong = |what: String| Wrong { kind: *i, part: Part::When(*at), what };
            let when = self.when(when, &ready, &row_names, book).map_err(wrong)?;
            ready.whens.push(when);
        }
        Ok(ready)
    }

    fn row(&self, row: &Row, kind: &ReadyKind, book: &mut Book) -> Result<ReadyRow, String> {
        let asks = row.asks.iter().map(|ask| self.ask(ask, kind, book)).collect::<Result<Vec<_>, _>>()?;
        let does = self.call(&row.does, GOES, &[], "do", kind, book)?;
        let somebody = |ask: &ReadyAsk| {
            !ask.not && (ask.what.of_game || ["near", "sees", "saw", "hurt"].contains(&ask.what.word))
        };
        if ABOUT_SOMEBODY.contains(&does.word) && !asks.iter().any(somebody) {
            return Err(format!(
                "{} needs somebody. Say whom with a condition such as if near {} 8",
                does.word,
                self.group()
            ));
        }
        let mut meets = Vec::new();
        for (need, seconds) in &row.meets {
            meets.push((need_of(need, kind)?, amount(seconds, "meets", kind)?));
        }
        let shows = match &row.shows {
            None => None,
            Some(name) => {
                let known = self.words.shows.iter().find(|(known, _)| known == name);
                let all = || self.words.shows.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
                Some(known.ok_or_else(|| format!("the game cannot show {name}. It can show {}", all()))?.1)
            }
        };
        let least = amount(&row.least, "for", kind)?;
        Ok(ReadyRow {
            number: number_of(&row.name),
            name: row.name.clone(),
            text: row_text(row),
            asks,
            does,
            least,
            meets,
            shows,
        })
    }

    fn when(
        &self,
        when: &When,
        kind: &ReadyKind,
        rows: &[&str],
        book: &mut Book,
    ) -> Result<ReadyWhen, String> {
        let Call { word, with } = &when.event;
        let near = &[Word { name: "near", takes: &[Takes::Group, Takes::Number], says: "" }];
        let every = &[Word { name: "every", takes: &[Takes::Number], says: "" }];
        let mut about = true;
        let event = match (word.as_str(), with.as_slice()) {
            ("near", _) => {
                let ready = self.call(&when.event, near, &[], "when", kind, book)?;
                let Some(Given::Group(group)) = ready.with.first() else {
                    return Err("near needs a group".to_owned());
                };
                Event::Near(*group, ready.amount(1))
            }
            ("every", _) => {
                about = false;
                let ready = self.call(&when.event, every, &[], "when", kind, book)?;
                if matches!(ready.amount(0), Amount::Is(seconds) if seconds < 0.1) {
                    return Err("every needs at least 0.1 seconds".to_owned());
                }
                Event::Every(ready.amount(0))
            }
            ("starts", [Arg::Word(row)]) => {
                if !rows.contains(&row.as_str()) {
                    return Err(format!(
                        "there is no row {row} that could start. There is {}",
                        rows.join(", ")
                    ));
                }
                Event::Named(number_of(&format!("starts {row}")))
            }
            ("made", []) => {
                about = false;
                Event::Named(number_of("made"))
            }
            (word, []) if ["used", "hit"].contains(&word) || self.words.events.contains(&word) => {
                Event::Named(number_of(word))
            }
            _ => {
                let own: String = self.words.events.iter().map(|event| format!(", {event}")).collect();
                return Err(format!(
                    "{} is no event. Use used, hit, made, starts with the name of a row, near {} 3, every 5{own}",
                    call_text(&when.event),
                    self.group()
                ));
            }
        };
        let mut steps = Vec::new();
        for step in &when.steps {
            steps.push(match step {
                Step::Wait(seconds) => ReadyStep::Wait(amount(seconds, "wait", kind)?),
                Step::If(ask) => {
                    let ask = self.ask(ask, kind, book)?;
                    about |= !ask.not && (ask.what.of_game || ["near", "sees", "saw", "hurt"].contains(&ask.what.word));
                    ReadyStep::If(ask)
                }
                Step::Do(call) => {
                    let ready = self.call(call, DOES, self.words.does, "do", kind, book)?;
                    if !about && !ready.of_game && (ABOUT_SOMEBODY.contains(&ready.word) || ready.word == "hurt") {
                        return Err(format!(
                            "{} needs somebody, and nobody is part of this event. Write if near {} 8 before it",
                            ready.word,
                            self.group()
                        ));
                    }
                    ReadyStep::Do(ready)
                }
            });
        }
        if !steps.iter().any(|step| matches!(step, ReadyStep::Do(_))) {
            return Err("nothing happens here. Add do and an effect, such as do vanish".to_owned());
        }
        let again = when.again.as_ref().map(|again| amount(again, "again", kind)).transpose()?;
        let text = when_text(when);
        Ok(ReadyWhen { number: number_of(&text), text, event, steps, again })
    }

    fn ask(&self, ask: &Ask, kind: &ReadyKind, book: &mut Book) -> Result<ReadyAsk, String> {
        let what = self.call(&ask.what, ASKS, self.words.asks, "if", kind, book)?;
        book.sees |= what.word == "sees" && !what.of_game;
        Ok(ReadyAsk { not: ask.not, what, text: ask_text(ask) })
    }

    /// Any group, for examples.
    fn group(&self) -> &str {
        self.words.groups.first().copied().unwrap_or(&self.kinds[0].name)
    }

    fn call(
        &self,
        call: &Call,
        own: &[Word],
        games: &[Word],
        after: &str,
        kind: &ReadyKind,
        book: &mut Book,
    ) -> Result<Ready, String> {
        let known = own.iter().chain(games).position(|word| word.name == call.word);
        let Some(place) = known else {
            let all: Vec<&str> = own.iter().chain(games).map(|word| word.name).collect();
            return Err(format!("{} is not known after {after}. Use {}", call.word, all.join(", ")));
        };
        let of_game = place >= own.len();
        let word = if of_game { &games[place - own.len()] } else { &own[place] };
        if call.with.len() != word.takes.len() {
            let such =
                word.takes.iter().map(|takes| self.example(*takes, kind)).collect::<Vec<_>>().join(" ");
            let such = format!("{} {such}", word.name);
            let says = if word.says.is_empty() { String::new() } else { format!(" It means: {}", word.says) };
            return Err(format!("write it such as {}, and not {}.{says}", such.trim(), call_text(call)));
        }
        let mut with = Vec::new();
        for (arg, takes) in call.with.iter().zip(word.takes) {
            let name = match arg {
                Arg::Number(number) => format!("{number}"),
                Arg::Word(word) => word.clone(),
            };
            with.push(match takes {
                Takes::Number => Given::Number(amount(arg, word.name, kind)?),
                Takes::Group => {
                    if let Some(at) = self.words.groups.iter().position(|group| *group == name) {
                        Given::Group(Group::Game(at))
                    } else if self.kinds.iter().any(|kind| kind.name == name) {
                        book.watched.insert(number_of(&name));
                        Given::Group(Group::Kind(number_of(&name)))
                    } else {
                        let groups = self.words.groups.iter().map(|group| (*group).to_owned());
                        let all: Vec<String> =
                            groups.chain(self.kinds.iter().map(|kind| kind.name.clone())).collect();
                        return Err(format!(
                            "nobody is called {name}. {} can look for {}",
                            word.name,
                            all.join(", ")
                        ));
                    }
                }
                Takes::Need => Given::Need(need_of(&name, kind)?),
                Takes::Bonus => {
                    let known = self.words.bonuses.iter().find(|(known, _)| *known == name);
                    let all =
                        || self.words.bonuses.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
                    Given::Bonus(
                        known.ok_or_else(|| format!("there is no bonus for {name}. There is {}", all()))?.1,
                    )
                }
                Takes::How => Given::How(match name.as_str() {
                    "add" => how::ADD,
                    "share" => how::SHARE,
                    "times" => how::TIMES,
                    "most" => how::MOST,
                    "least" => how::LEAST,
                    _ => return Err(format!("a bonus cannot {name}. Use add, share, times, most or least")),
                }),
                Takes::Name => {
                    can_be_written(&name)?;
                    Given::Name(name)
                }
            });
        }
        Ok(Ready { word: word.name, of_game, with })
    }

    fn example<'a>(&'a self, takes: Takes, kind: &'a ReadyKind) -> &'a str {
        match takes {
            Takes::Number => "5",
            Takes::Group => self.group(),
            Takes::Need => kind.needs.first().map_or("hunger", |(_, need)| &need.name),
            Takes::Bonus => self.words.bonuses.first().map_or("speed", |(name, _)| name),
            Takes::How => "times",
            Takes::Name => "word",
        }
    }
}

fn need_of(name: &str, kind: &ReadyKind) -> Result<usize, String> {
    kind.needs.iter().position(|(_, need)| need.name == name).ok_or_else(|| {
        format!(
            "it has no need called {name}. Add a line need {name} fills 300 to 500, or use {}",
            names(kind.needs.iter().map(|(_, need)| &need.name))
        )
    })
}

fn amount(arg: &Arg, of: &str, kind: &ReadyKind) -> Result<Amount, String> {
    match arg {
        Arg::Number(number) if number.is_finite() => Ok(Amount::Is(*number)),
        Arg::Number(number) => Err(format!("{of} is {number}, and should be a number")),
        Arg::Word(name) => {
            let known = kind.sets.iter().position(|(_, set)| set.name == *name);
            known.map(Amount::Set).ok_or_else(|| {
                format!(
                    "{of} needs a number, and {name} is none. Add a line set {name} 3 to 5, or use {}",
                    names(kind.sets.iter().map(|(_, set)| &set.name))
                )
            })
        }
    }
}

// ---- Text.

fn quoted(word: &str) -> String {
    let plain = !word.is_empty() && !word.contains(char::is_whitespace) && !word.starts_with("//");
    if plain { word.to_owned() } else { format!("\"{word}\"") }
}

fn arg_text(arg: &Arg) -> String {
    match arg {
        Arg::Number(number) => format!("{number}"),
        Arg::Word(word) => quoted(word),
    }
}

fn call_text(call: &Call) -> String {
    call.with.iter().fold(quoted(&call.word), |text, arg| text + " " + &arg_text(arg))
}

fn ask_text(ask: &Ask) -> String {
    format!("if {}{}", if ask.not { "not " } else { "" }, call_text(&ask.what))
}

fn row_text(row: &Row) -> String {
    let mut text = format!("row {}", quoted(&row.name));
    for ask in &row.asks {
        let _ = write!(text, " {}", ask_text(ask));
    }
    let _ = write!(text, " do {}", call_text(&row.does));
    if row.least != Arg::Number(LEAST) {
        let _ = write!(text, " for {}", arg_text(&row.least));
    }
    for (need, seconds) in &row.meets {
        let _ = write!(text, " meets {} {}", quoted(need), arg_text(seconds));
    }
    if let Some(shows) = &row.shows {
        let _ = write!(text, " shows {}", quoted(shows));
    }
    text
}

fn when_text(when: &When) -> String {
    let mut text = format!("when {}", call_text(&when.event));
    for step in &when.steps {
        let _ = match step {
            Step::Do(call) => write!(text, " do {}", call_text(call)),
            Step::Wait(seconds) => write!(text, " wait {}", arg_text(seconds)),
            Step::If(ask) => write!(text, " {}", ask_text(ask)),
        };
    }
    if let Some(again) = &when.again {
        let _ = write!(text, " again {}", arg_text(again));
    }
    text
}

#[derive(Default)]
struct Reader {
    kinds: Vec<Kind>,
    lines: Vec<(usize, Part, usize)>,
}

fn arg(word: &str) -> Arg {
    word.parse::<f32>().ok().filter(|number| number.is_finite()).map_or_else(|| word.into(), Arg::Number)
}

fn call(words: &[&str]) -> Result<Call, String> {
    let (word, with) = words.split_first().ok_or("something is missing at the end of this")?;
    Ok(Call { word: (*word).to_owned(), with: with.iter().map(|word| arg(word)).collect() })
}

fn ask(words: &[&str]) -> Result<Ask, String> {
    let not = words.first() == Some(&"not");
    Ok(Ask { not, what: call(&words[usize::from(not)..])? })
}

/// Splits a line at these words. Each part begins with one of them, except for the first.
fn split<'a, 'b>(words: &'b [&'a str], at: &[&str]) -> Vec<&'b [&'a str]> {
    let mut starts: Vec<usize> = (1..words.len()).filter(|i| at.contains(&words[*i])).collect();
    starts.insert(0, 0);
    starts.push(words.len());
    starts.windows(2).map(|pair| &words[pair[0]..pair[1]]).collect()
}

/// `3` or `3 to 5`.
fn span(words: &[&str]) -> Result<(f32, f32), String> {
    match words.iter().map(|word| arg(word)).collect::<Vec<_>>().as_slice() {
        [Arg::Number(only)] => Ok((*only, *only)),
        [Arg::Number(low), Arg::Word(to), Arg::Number(high)] if to == "to" => Ok((*low, *high)),
        _ => Err(format!("{} is no number. Write 3, or 3 to 5", words.join(" "))),
    }
}

impl Reader {
    fn line(&mut self, line: &str, number: usize) -> Result<(), String> {
        let words = words(line)?;
        let Some(first) = words.first() else { return Ok(()) };
        if *first == "kind" {
            let (name, like) = match &words[1..] {
                [name] => (name, None),
                [name, "like", like] => (name, Some((*like).to_owned())),
                _ => return Err("write kind fox, or kind snow-fox like fox".to_owned()),
            };
            self.lines.push((self.kinds.len(), Part::Kind, number));
            self.kinds.push(Kind { like, ..Kind::new(name) });
            return Ok(());
        }
        let place = self.kinds.len().wrapping_sub(1);
        let kind =
            self.kinds.last_mut().ok_or("this belongs to a kind. Write a line such as kind fox above it")?;
        let part = match (*first, &words[1..]) {
            ("without", [name]) => {
                kind.without.push((*name).to_owned());
                return Ok(());
            }
            ("set", [name, rest @ ..]) if !rest.is_empty() => {
                let (low, high) = span(rest)?;
                kind.sets.push(Set { name: (*name).to_owned(), low, high });
                Part::Set(kind.sets.len() - 1)
            }
            ("need", [name, "fills", rest @ ..]) => {
                let (low, high) = span(rest)?;
                kind.needs.push(Need { name: (*name).to_owned(), low, high });
                Part::Need(kind.needs.len() - 1)
            }
            ("row", _) => {
                kind.rows.push(read_row(&words)?);
                Part::Row(kind.rows.len() - 1)
            }
            ("when", _) => {
                kind.whens.push(read_when(&words)?);
                Part::When(kind.whens.len() - 1)
            }
            ("set" | "need" | "without", _) => {
                return Err("write set shy 8 to 14, need hunger fills 300 to 500, or without flee".to_owned());
            }
            (other, _) => {
                return Err(format!(
                    "{other} is not known. A line starts with kind, set, need, row, when or without"
                ));
            }
        };
        self.lines.push((place, part, number));
        Ok(())
    }
}

fn read_row(words: &[&str]) -> Result<Row, String> {
    let parts = split(words, &["if", "do", "for", "meets", "shows"]);
    let ["row", name] = parts[0] else {
        return Err("a row needs one name, such as row flee if near person 8 do flee 5".to_owned());
    };
    let mut row = Row::new(name, Call::new("", []));
    for part in &parts[1..] {
        match part {
            ["if", rest @ ..] => row.asks.push(ask(rest)?),
            ["do", rest @ ..] if row.does.word.is_empty() => row.does = call(rest)?,
            ["do", ..] => return Err("a row does one thing. Write another row for the other".to_owned()),
            ["for", seconds] => row.least = arg(seconds),
            ["meets", need, seconds] => row.meets.push(((*need).to_owned(), arg(seconds))),
            ["shows", what] => row.shows = Some((*what).to_owned()),
            [word, ..] => {
                return Err(format!("{word} is not complete. Write for 4, meets hunger 10, or shows graze"));
            }
            [] => {}
        }
    }
    if row.does.word.is_empty() {
        return Err(format!("row {name} does nothing. Add do and what it does, such as do rest"));
    }
    Ok(row)
}

fn read_when(words: &[&str]) -> Result<When, String> {
    let parts = split(words, &["if", "do", "wait", "again"]);
    let event = call(&parts[0][1..]).map_err(|_| "say when, such as when used do vanish".to_owned())?;
    let mut when = When { event, steps: Vec::new(), again: None };
    for part in &parts[1..] {
        match part {
            ["if", rest @ ..] => when.steps.push(Step::If(ask(rest)?)),
            ["do", rest @ ..] => when.steps.push(Step::Do(call(rest)?)),
            ["wait", seconds] => when.steps.push(Step::Wait(arg(seconds))),
            ["again", seconds] => when.again = Some(arg(seconds)),
            [word, ..] => return Err(format!("{word} needs one number of seconds after it")),
            [] => {}
        }
    }
    Ok(when)
}
