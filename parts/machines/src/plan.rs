//! Machines as text, so that people and agents can write and compare them.
//!
//! ```text
//! cell 0.5
//! part # hull
//! part > slope turn 1 color 3
//! part A pad anchor
//! layer 2        the same layer twice, one on top of the other
//! ##..##
//! ##..##
//! layer
//! ..>>..
//! ```
//!
//! What follows `//` at the start of a line is a remark. Each letter fills one cell. Columns go right, rows go back (`+Z`), and each layer lies on the last. A part that is
//! larger than one cell begins at its letter with the lowest column and row, and covers the same letters around it.

use crate::{Machine, Part, PartKind, TURNS, turned_size};
use das_entity::{Entity, World};
use das_place::{Place, Spot};
use std::collections::BTreeMap;

/// A machine that was read from text. Give it to [`Plan::found`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub cell: f32,
    pub parts: Vec<Part>,
}

impl Plan {
    /// Reads a plan. `kinds` gives every kind by its name.
    pub fn read(text: &str, kinds: &BTreeMap<String, PartKind>) -> Result<Self, String> {
        let mut plan = Self { cell: 0.5, parts: Vec::new() };
        let mut letters: BTreeMap<char, Part> = BTreeMap::new();
        // Which letter covers a cell.
        let mut covered: BTreeMap<[i32; 3], char> = BTreeMap::new();
        let (mut next, mut open, mut row): (i32, std::ops::Range<i32>, i32) = (0, 0..0, 0);
        for (number, line) in text.lines().enumerate() {
            let wrong = |what: String| format!("line {}: {what}", number + 1);
            let words: Vec<&str> = line.split_whitespace().collect();
            match words[..] {
                [] => {}
                [first, ..] if first.starts_with("//") => {}
                ["cell", size] => {
                    let size: Option<f32> = size.parse().ok().filter(|size| (0.05..=20.0).contains(size));
                    plan.cell =
                        size.ok_or_else(|| wrong("cell needs its size in metres, such as cell 0.5".into()))?;
                }
                ["part", letter, name, ref rest @ ..] => {
                    let mut all = letter.chars();
                    let (Some(letter), None) =
                        (all.next().filter(|letter| !"./".contains(*letter)), all.next())
                    else {
                        return Err(wrong(
                            "a part needs one letter that is no dot and no slash, such as part # hull".into(),
                        ));
                    };
                    let kind = kinds.get(name).ok_or_else(|| {
                        let known: Vec<&str> = kinds.keys().map(String::as_str).collect();
                        wrong(format!("there is no part named {name}. There are: {}", known.join(", ")))
                    })?;
                    let mut part = Part { kind: kind.number as u16, ..Part::default() };
                    let mut rest = rest.iter();
                    while let Some(word) = rest.next() {
                        let mut small = |most: u8| {
                            let number = rest.next().and_then(|word| word.parse::<u8>().ok());
                            number
                                .filter(|number| *number <= most)
                                .ok_or_else(|| wrong(format!("{word} needs a number from 0 to {most}")))
                        };
                        match *word {
                            "turn" => part.turn = small(TURNS - 1)?,
                            "color" => part.color = small(255)?,
                            "anchor" => part.anchor = true,
                            "open" => part.open = true,
                            _ => {
                                return Err(wrong(format!(
                                    "{word} is not known. Use turn, color, anchor or open"
                                )));
                            }
                        }
                    }
                    letters.insert(letter, part);
                }
                ["layer"] => (open, next, row) = (next..next + 1, next + 1, 0),
                ["layer", count] => {
                    let count: Option<i32> = count.parse().ok().filter(|count| (1..=1000).contains(count));
                    let count = count
                        .ok_or_else(|| wrong("layer takes how often it comes, such as layer 3".into()))?;
                    (open, next, row) = (next..next + count, next + count, 0);
                }
                _ if open.is_empty() => {
                    return Err(wrong("this should be cell, part, layer, or // and a remark".into()));
                }
                _ => {
                    for y in open.clone() {
                        for (x, letter) in
                            line.trim_end().chars().enumerate().filter(|(_, c)| !matches!(c, '.' | ' '))
                        {
                            let part = letters.get(&letter).ok_or_else(|| {
                                wrong(format!(
                                    "{letter} is not known. Add a line such as: part {letter} hull"
                                ))
                            })?;
                            let at = [x as i32, y, row];
                            match covered.get(&at) {
                                Some(other) if *other == letter => continue,
                                Some(other) => {
                                    return Err(wrong(format!(
                                        "column {} is covered by {other} already",
                                        x + 1
                                    )));
                                }
                                None => {}
                            }
                            let kind = kinds.values().find(|kind| kind.number == u32::from(part.kind));
                            let size =
                                kind.map_or([1; 3], |kind| [kind.wide, kind.high, kind.deep].map(i32::from));
                            let size = turned_size(size, part.turn);
                            for cell in crate::built::cells(at, [0, 1, 2].map(|i| at[i] + size[i])) {
                                if let Some(other) = covered.insert(cell, letter) {
                                    return Err(wrong(format!(
                                        "the {letter} at column {} is {} x {} x {} cells large, and runs into {other}",
                                        x + 1,
                                        size[0],
                                        size[1],
                                        size[2]
                                    )));
                                }
                            }
                            let [x, y, z] = at.map(|part| part as i16);
                            plan.parts.push(Part { id: plan.parts.len() as u32 + 1, x, y, z, ..*part });
                        }
                    }
                    row += 1;
                }
            }
        }
        if plan.parts.is_empty() {
            return Err("there are no parts. Add a line with layer, and rows of letters below it".to_owned());
        }
        Ok(plan)
    }

    /// Builds it. `shift` moves all of it, in cells, so that its spot can be in its middle.
    pub fn found(
        &self,
        world: &mut World,
        spot: Spot,
        place: Place,
        shift: [i16; 3],
        anchored: bool,
    ) -> Entity {
        let next = self.parts.len() as u32 + 1;
        let machine =
            world.spawn((spot, place, Machine { cell: self.cell, next, anchored, ..Machine::default() }));
        for part in &self.parts {
            let (x, y, z) = (part.x + shift[0], part.y + shift[1], part.z + shift[2]);
            world.list_push(machine, Part { x, y, z, ..*part });
        }
        machine
    }

    /// Which kinds it uses, and how many of each.
    pub fn kinds(&self) -> BTreeMap<u16, u32> {
        let mut all = BTreeMap::new();
        self.parts.iter().for_each(|part| *all.entry(part.kind).or_default() += 1);
        all
    }

    /// The lowest cell and the first one beyond, over the first cell of each part.
    pub fn bounds(&self) -> ([i16; 3], [i16; 3]) {
        let mut out = ([i16::MAX; 3], [i16::MIN; 3]);
        for part in &self.parts {
            for (i, at) in [part.x, part.y, part.z].into_iter().enumerate() {
                (out.0[i], out.1[i]) = (out.0[i].min(at), out.1[i].max(at + 1));
            }
        }
        out
    }
}
