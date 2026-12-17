use das_entity::text::{number, words};

/// From this hour on somebody is at one of these.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Hours since midnight.
    pub from: f64,
    /// Numbers of posts. The first is best, and the others are for when all of those are taken.
    pub at: Vec<u32>,
    /// Goes to another one after so many hours. 0 to stay.
    pub every: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Routine {
    pub number: u32,
    pub name: String,
    /// Everyone is up to so many hours early or late, always by the same.
    pub spread: f64,
    pub entries: Vec<Entry>,
}

/// All routines of a game, and the names of what there is to do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub posts: Vec<(u32, String)>,
    pub routines: Vec<Routine>,
}

impl Book {
    pub fn routine(&self, number: u32) -> Option<&Routine> {
        self.routines.iter().find(|routine| routine.number == number)
    }

    /// What a kind of post is called.
    pub fn called(&self, post: u32) -> &str {
        self.posts.iter().find(|(number, _)| *number == post).map_or("nothing", |(_, name)| name)
    }

    /// The number of a kind of post.
    ///
    /// # Errors
    /// If there is none with this name. It says which there are.
    pub fn post(&self, name: &str) -> Result<u32, String> {
        self.posts.iter().find(|(_, own)| own == name).map(|(number, _)| *number).ok_or_else(|| {
            let names: Vec<_> = self.posts.iter().map(|(_, name)| name.as_str()).collect();
            format!("there is no post {name}. There is {}", names.join(", "))
        })
    }

    /// Reads a text such as the one at the start of this crate.
    ///
    /// # Errors
    /// If a line means nothing, or names something that is not there. It says which line.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut book = Self::default();
        for (i, line) in text.lines().enumerate() {
            book.line(line).map_err(|what| format!("line {}: {what}\n  {}", i + 1, line.trim()))?;
        }
        if let Some(empty) = book.routines.iter().find(|routine| routine.entries.is_empty()) {
            return Err(format!(
                "routine {} has no hours. Add a line such as 7:00 at {}",
                empty.name,
                book.posts.first().map_or("bed", |(_, name)| name)
            ));
        }
        Ok(book)
    }

    fn line(&mut self, line: &str) -> Result<(), String> {
        let words = words(line)?;
        let Some((first, rest)) = words.split_first() else { return Ok(()) };
        let mut rest = rest.iter().copied();
        match *first {
            kind @ ("post" | "routine") => {
                let own: u32 = number(&mut rest, kind, 1..=60_000)?;
                let name = rest.next().ok_or_else(|| format!("{kind} {own} needs a name"))?.to_owned();
                if kind == "post" {
                    if self.posts.iter().any(|(other, known)| *other == own || *known == name) {
                        return Err("this number or name is taken. Give it another".to_owned());
                    }
                    self.posts.push((own, name));
                } else {
                    if self.routines.iter().any(|other| other.number == own || other.name == name) {
                        return Err("this number or name is taken. Give it another".to_owned());
                    }
                    let spread = match rest.next() {
                        None => 0.0,
                        Some("spread") => number(&mut rest, "spread", 0.0..=180.0)? / 60.0,
                        Some(other) => return Err(format!("{other} is not known here. Use spread 15")),
                    };
                    self.routines.push(Routine { number: own, name, spread, entries: Vec::new() });
                }
            }
            time => {
                let from = hour(time)?;
                let entry = self.entry(from, &mut rest)?;
                let routine = self
                    .routines
                    .last_mut()
                    .ok_or("an hour belongs to a routine. Write routine 1 smith over it")?;
                if routine.entries.last().is_some_and(|last| last.from >= from) {
                    return Err("this is not later than the line before. Write the hours in order".to_owned());
                }
                routine.entries.push(entry);
            }
        }
        if let Some(more) = rest.next() {
            return Err(format!("{more} is too much here"));
        }
        Ok(())
    }

    fn entry<'a>(&self, from: f64, rest: &mut impl Iterator<Item = &'a str>) -> Result<Entry, String> {
        let mut entry = Entry { from, at: Vec::new(), every: 0.0 };
        while let Some(word) = rest.next() {
            match (word, entry.at.is_empty()) {
                ("at", true) | ("or", false) => {
                    let name = rest.next().ok_or_else(|| format!("{word} needs the name of a post"))?;
                    entry.at.push(self.post(name)?);
                }
                ("every", false) => entry.every = number(rest, "every", 1.0..=720.0)? / 60.0,
                _ => {
                    return Err(format!("{word} is not known here. Such as: 9:00 at stall or well every 20"));
                }
            }
        }
        if entry.at.is_empty() {
            return Err("this hour needs a place, such as 9:00 at stall".to_owned());
        }
        Ok(entry)
    }
}

fn hour(word: &str) -> Result<f64, String> {
    let parts =
        word.split_once(':').and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?)));
    let known = parts.filter(|(hour, minute)| *hour < 24 && *minute < 60);
    let (hour, minute) = known.ok_or_else(|| {
        format!("{word} is not known here. Use post, routine, or an hour from 0:00 to 23:59")
    })?;
    Ok(f64::from(hour) + f64::from(minute) / 60.0)
}
