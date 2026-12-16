//! For small text files of games: one thing on each line.

/// The words of a line. What is in quotes is one word, and what comes after `//` is for people.
///
/// # Errors
/// If a quote has no end.
pub fn words(line: &str) -> Result<Vec<&str>, String> {
    let (mut found, mut rest) = (Vec::new(), line.trim_start());
    while !rest.is_empty() && !rest.starts_with("//") {
        let (word, after) = if let Some(quoted) = rest.strip_prefix('"') {
            quoted.split_once('"').ok_or_else(|| format!("the quote at {rest} has no end. Add a \" to it"))?
        } else {
            rest.split_once(char::is_whitespace).unwrap_or((rest, ""))
        };
        found.push(word);
        rest = after.trim_start();
    }
    Ok(found)
}

/// The next word as a number in this range.
///
/// # Errors
/// If it is missing, not a number, or outside.
pub fn number<'a, T>(
    words: &mut impl Iterator<Item = &'a str>,
    of: &str,
    range: std::ops::RangeInclusive<T>,
) -> Result<T, String>
where
    T: std::str::FromStr + PartialOrd + std::fmt::Display,
{
    let (low, high) = (range.start(), range.end());
    let word = words.next().ok_or_else(|| format!("{of} needs a number from {low} to {high} after it"))?;
    let number = word.parse::<T>().ok().filter(|number| range.contains(number));
    number.ok_or_else(|| format!("{of} is {word}, and should be a number from {low} to {high}"))
}

#[cfg(test)]
mod tests {
    use super::{number, words};

    #[test]
    fn quotes_hold_words_together() {
        assert_eq!(
            words("  item 1 \"Iron ore\"  heavy // not this").unwrap(),
            ["item", "1", "Iron ore", "heavy"]
        );
        assert_eq!(words("// all of it").unwrap(), [""; 0]);
        assert_eq!(words("a \"\" b").unwrap(), ["a", "", "b"]);
        assert!(words("say \"Good day").unwrap_err().contains("has no end"));
        assert_eq!(number(&mut ["3"].into_iter(), "stack", 1..=9_u16), Ok(3));
        assert!(number(&mut ["x"].into_iter(), "stack", 1..=9_u16).unwrap_err().contains("from 1 to 9"));
        assert!(number(&mut ["nan"].into_iter(), "heavy", 0.0..=9.0_f32).is_err());
    }
}
