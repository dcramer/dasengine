use das_entity::text::{number, words};

/// A kind of thing that can be in a bag.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Kept in saved worlds. Never 0.
    pub number: u16,
    /// For the code and for recipes.
    pub name: String,
    /// For the player.
    pub says: String,
    /// How many fit into one slot.
    pub stack: u16,
    /// Kilograms of one.
    pub heavy: f32,
}

/// What can be made of what.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    /// Kinds and how many.
    pub makes: Vec<(u16, u32)>,
    pub from: Vec<(u16, u32)>,
    pub seconds: f32,
    /// Only next to one of these, such as a furnace. Empty for anywhere.
    pub at: String,
}

/// Every item and recipe of a game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Catalog {
    items: Vec<Item>,
    pub recipes: Vec<Recipe>,
}

impl Catalog {
    /// Reads the lines that start with `item` and `make`. The start of this crate has an example.
    ///
    /// # Errors
    /// If a line means nothing. It says which, and what it could be.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut catalog = Self::default();
        let mut recipes = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let wrong = |what: String| format!("line {}: {what}\n  {}", i + 1, line.trim());
            let words = words(line).map_err(wrong)?;
            match words.first().copied() {
                None => {}
                Some("item") => {
                    let item = item(&words[1..]).map_err(wrong)?;
                    if catalog.items.iter().any(|old| old.number == item.number || old.name == item.name) {
                        return Err(wrong(format!("{} or its number is there already", item.name)));
                    }
                    catalog.items.push(item);
                }
                // Items can come after the recipes that use them.
                Some("make") => recipes.push((i, line)),
                Some(other) => {
                    return Err(wrong(format!("{other} is not known here. Lines start with item or make")));
                }
            }
        }
        catalog.items.sort_by_key(|item| item.number);
        for (i, line) in recipes {
            let wrong = |what: String| format!("line {}: {what}\n  {}", i + 1, line.trim());
            let recipe = catalog.recipe(&words(line).map_err(wrong)?[1..]).map_err(wrong)?;
            catalog.recipes.push(recipe);
        }
        Ok(catalog)
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn item(&self, number: u16) -> Option<&Item> {
        self.items.binary_search_by_key(&number, |item| item.number).ok().map(|i| &self.items[i])
    }

    /// The number of an item, for the code: `catalog.number("ore")`.
    ///
    /// # Errors
    /// If there is none with this name. It says which there are.
    pub fn number(&self, name: &str) -> Result<u16, String> {
        self.items.iter().find(|item| item.name == name).map(|item| item.number).ok_or_else(|| {
            let names: Vec<_> = self.items.iter().map(|item| item.name.as_str()).collect();
            format!("there is no item {name}. There is {}", names.join(", "))
        })
    }

    pub(crate) fn heavy(&self, number: u16) -> f32 {
        self.item(number).map_or(0.0, |item| item.heavy)
    }

    fn recipe(&self, words: &[&str]) -> Result<Recipe, String> {
        let mut recipe = Recipe { makes: Vec::new(), from: Vec::new(), seconds: 0.0, at: String::new() };
        let (mut words, mut from) = (words.iter().copied(), false);
        while let Some(word) = words.next() {
            match word {
                "from" if !from => from = true,
                "seconds" => recipe.seconds = number(&mut words, "seconds", 0.0..=86_400.0)?,
                "at" => {
                    words.next().ok_or("at needs a place, such as at furnace")?.clone_into(&mut recipe.at)
                }
                _ => {
                    let kind = self.number(word)?;
                    let count = number(&mut words, word, 1..=1_000_000_u32)?;
                    let list = if from { &mut recipe.from } else { &mut recipe.makes };
                    if list.iter().any(|(other, _)| *other == kind) {
                        return Err(format!("{word} is there twice. Add the numbers"));
                    }
                    list.push((kind, count));
                }
            }
        }
        if recipe.makes.is_empty() || recipe.from.is_empty() {
            return Err("write what is made, and of what, such as make plate 1 from ore 3".to_owned());
        }
        Ok(recipe)
    }
}

fn item(words: &[&str]) -> Result<Item, String> {
    let mut words = words.iter().copied();
    let number_of = number(&mut words, "item", 1..=u16::MAX)?;
    let name =
        words.next().ok_or("an item needs a name after its number, such as item 1 ore \"Iron ore\"")?;
    if name.is_empty() || ["from", "seconds", "at"].contains(&name) {
        return Err(format!("\"{name}\" cannot be the name of an item. Take another word"));
    }
    let says = words.next().ok_or("an item needs what the player reads, such as \"Iron ore\"")?;
    let mut item =
        Item { number: number_of, name: name.to_owned(), says: says.to_owned(), stack: 1, heavy: 0.0 };
    while let Some(word) = words.next() {
        match word {
            "stack" => item.stack = number(&mut words, word, 1..=u16::MAX)?,
            "heavy" => item.heavy = number(&mut words, word, 0.0..=1e6)?,
            _ => return Err(format!("{word} is not known here. Use stack and heavy")),
        }
    }
    Ok(item)
}
