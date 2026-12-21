//! The text with the rules.

/// The rules for one kind of thing.
#[derive(Clone, Debug, PartialEq)]
pub struct Put {
    pub name: String,
    /// A spot needs all of these tags, and none of those.
    pub at: Vec<String>,
    pub not: Vec<String>,
    /// At least and at most so many in all.
    pub count: [u32; 2],
    /// At least and at most so many at spots with a tag.
    pub within: Vec<(String, u32, u32)>,
    /// Two tags that get about the same: they differ by no more than the number.
    pub even: Vec<(String, String, u32)>,
    /// Metres between two of them, and to those of another kind that comes earlier in the text.
    pub apart: f32,
    pub from: Vec<(String, f32)>,
    /// Spots with a tag are chosen so many times as often.
    pub likes: Vec<(String, f32)>,
}

/// Everything that has to be put somewhere, in this order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacingRules {
    pub puts: Vec<Put>,
}

const KNOWN: &str = "at doorway, not hall, count 2 to 4, in prison 1 to 2, even left right 1, apart 10, from key 15, likes hall 3";

impl PlacingRules {
    /// Reads a text. A mistake is told with its line, and with what would be right.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut rules = Self::default();
        for (index, line) in text.lines().enumerate() {
            let words: Vec<&str> = line.split("//").next().unwrap_or("").split_whitespace().collect();
            let wrong = |what: String| Err(format!("line {}: {what}", index + 1));
            let whole = |word: &str| match word.parse::<u32>() {
                Ok(number @ 0..=10_000) => Ok(number),
                _ => Err(format!("line {}: \"{word}\" is no whole number from 0 to 10000", index + 1)),
            };
            let number = |word: &str| match word.parse::<f32>() {
                Ok(number) if (0.0..=1e6).contains(&number) => Ok(number),
                _ => Err(format!("line {}: \"{word}\" is no number from 0 to 1000000", index + 1)),
            };
            if let ["put", name] = words[..] {
                if rules.puts.iter().any(|put| put.name == name) {
                    return wrong(format!("there already is \"put {name}\". Give this one another name"));
                }
                rules.puts.push(Put {
                    name: name.to_owned(),
                    at: Vec::new(),
                    not: Vec::new(),
                    count: [1, 1],
                    within: Vec::new(),
                    even: Vec::new(),
                    apart: 0.0,
                    from: Vec::new(),
                    likes: Vec::new(),
                });
                continue;
            }
            if words.is_empty() {
                continue;
            }
            let earlier: Vec<String> = rules.puts.iter().rev().skip(1).map(|put| put.name.clone()).collect();
            let Some(put) = rules.puts.last_mut() else {
                return wrong("begin with \"put\" and a name".to_owned());
            };
            let range = |least: u32, most: u32| {
                let turned = format!("line {}: write the smaller number first", index + 1);
                if least > most { Err(turned) } else { Ok([least, most]) }
            };
            match words[..] {
                ["at", ref tags @ ..] if !tags.is_empty() => {
                    put.at.extend(tags.iter().map(|&tag| tag.to_owned()));
                }
                ["not", ref tags @ ..] if !tags.is_empty() => {
                    put.not.extend(tags.iter().map(|&tag| tag.to_owned()));
                }
                ["count", all] => put.count = [whole(all)?; 2],
                ["count", least, "to", most] => put.count = range(whole(least)?, whole(most)?)?,
                ["in", tag, all] => put.within.push((tag.to_owned(), whole(all)?, whole(all)?)),
                ["in", tag, least, "to", most] => {
                    let [least, most] = range(whole(least)?, whole(most)?)?;
                    put.within.push((tag.to_owned(), least, most));
                }
                ["even", a, b, by] => put.even.push((a.to_owned(), b.to_owned(), whole(by)?)),
                ["apart", far] => put.apart = number(far)?,
                ["from", other, far] => {
                    if !earlier.iter().any(|name| name == other) {
                        return wrong(format!(
                            "nothing above this is called \"{other}\". Name something that is put earlier: {}",
                            earlier.join(", ")
                        ));
                    }
                    put.from.push((other.to_owned(), number(far)?));
                }
                ["likes", tag, times] => put.likes.push((tag.to_owned(), number(times)?)),
                _ => return wrong(format!("\"{}\" is not known here. There is: {KNOWN}", words.join(" "))),
            }
        }
        for put in &rules.puts {
            let must: u32 = put.within.iter().map(|(_, least, _)| *least).max().unwrap_or(0);
            if must > put.count[1] {
                return Err(format!(
                    "\"{}\" has a count of {} at most, but must have {must} in one place. Raise its count",
                    put.name, put.count[1]
                ));
            }
        }
        Ok(rules)
    }
}
