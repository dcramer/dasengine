//! The text that says what can go wrong.

/// Something that can go wrong. All times are in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    pub name: String,
    /// How often it is chosen, next to the others.
    pub weight: f32,
    pub warns: f32,
    pub lasts: f32,
    /// Not before so long after the start, and so long after the last one of its kind.
    pub after: f32,
    pub again: f32,
    /// How much work it takes to mend it. 0 if nobody can.
    pub fix: f32,
    /// Nothing else goes wrong at the same time.
    pub alone: bool,
    /// Comes as soon as `after` and `again` allow, instead of by chance.
    pub punctual: bool,
}

/// How much goes wrong in all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    /// At least and at most so many seconds from one to the next.
    pub every: [f32; 2],
    /// Never more at once.
    pub most: u32,
}

/// Everything that can go wrong in a game.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub pace: Pace,
    pub kinds: Vec<Kind>,
}

impl Book {
    /// Reads a text. A mistake is told with its line, and with what would be right.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut book = Self { pace: Pace { every: [60.0, 120.0], most: 2 }, kinds: Vec::new() };
        let mut in_pace = false;
        for (index, line) in text.lines().enumerate() {
            let words: Vec<&str> = line.split("//").next().unwrap_or("").split_whitespace().collect();
            let wrong = |what: String| Err(format!("line {}: {what}", index + 1));
            let number = |word: &str| match word.parse::<f32>() {
                Ok(number) if (0.0..=1e6).contains(&number) => Ok(number),
                _ => Err(format!("line {}: \"{word}\" is no number of seconds from 0 to 1000000", index + 1)),
            };
            match words[..] {
                [] => {}
                ["pace"] => in_pace = true,
                ["incident", name] => {
                    if book.number(name).is_some() {
                        return wrong(format!(
                            "there already is an incident \"{name}\". Give this one another name"
                        ));
                    }
                    in_pace = false;
                    book.kinds.push(Kind {
                        name: name.to_owned(),
                        weight: 1.0,
                        warns: 0.0,
                        lasts: 30.0,
                        after: 0.0,
                        again: 0.0,
                        fix: 0.0,
                        alone: false,
                        punctual: false,
                    });
                }
                ["every", from, "to", to] if in_pace => {
                    book.pace.every = [number(from)?, number(to)?];
                    if book.pace.every[0] > book.pace.every[1] || book.pace.every[1] < 1.0 {
                        return wrong(
                            "write the shorter time first, and a second at least, such as every 60 to 120"
                                .to_owned(),
                        );
                    }
                }
                ["most", most] if in_pace => match most.parse() {
                    Ok(most @ 1..=100) => book.pace.most = most,
                    _ => return wrong(format!("\"{most}\" is no whole number from 1 to 100")),
                },
                _ if in_pace => {
                    return wrong(format!(
                        "\"{}\" is not known here. A pace has: every 60 to 120, most 2",
                        words.join(" ")
                    ));
                }
                _ => {
                    let Some(kind) = book.kinds.last_mut() else {
                        return wrong("begin with \"pace\", or with \"incident\" and a name".to_owned());
                    };
                    match words[..] {
                        ["weight", value] => kind.weight = number(value)?,
                        ["warns", value] => kind.warns = number(value)?,
                        ["lasts", value] => kind.lasts = number(value)?,
                        ["after", value] => kind.after = number(value)?,
                        ["again", value] => kind.again = number(value)?,
                        ["fix", value] => kind.fix = number(value)?,
                        ["alone"] => kind.alone = true,
                        ["punctual"] => kind.punctual = true,
                        _ => {
                            return wrong(format!(
                                "\"{}\" is not known here. An incident has: weight 2, warns 5, lasts 40, after 120, again 200, fix 6, alone, punctual",
                                words.join(" ")
                            ));
                        }
                    }
                }
            }
        }
        Ok(book)
    }

    /// The number of a kind, by its name.
    pub fn number(&self, name: &str) -> Option<u32> {
        self.kinds.iter().position(|kind| kind.name == name).map(|at| at as u32)
    }

    /// The kind of something that goes wrong.
    pub fn kind(&self, incident: &crate::Incident) -> Option<&Kind> {
        self.kinds.get(incident.kind as usize)
    }
}
