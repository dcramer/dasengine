use crate::text::words;
use crate::{Component, Entity, Info, Kind, Value, World, read_component};
use std::fmt::Write;

/// Kinds of things, such as weapons and creatures, from a text. Each may build on one above it, and then says only what is
/// different.
///
/// ```text
/// kind gun
///   Weapon range 60 full_until 25
/// kind rifle from gun "Rifle"
///   Weapon damage 10 rounds 50
///   Price ore 0
/// kind toy from rifle "Toy rifle"
///   Weapon damage 0
///   without Price
/// ```
///
/// The words on a line are a component, and then its fields, each with its value. What nobody says is as the component
/// begins. Text after `//` is for people.
///
/// ```
/// das_entity::component! { pub struct Health { now: f32 = 100.0, most: f32 = 100.0 } }
/// use das_entity::{Component, Kinds};
///
/// let text = "kind rat\n Health now 5 most 5\nkind king from rat\n Health most 50";
/// let kinds = Kinds::read(&[Health::INFO], "rats.kinds", text).unwrap();
/// assert_eq!(kinds.get::<Health>("king"), Some(Health { now: 5.0, most: 50.0 }));
/// assert_eq!(kinds.why("king.Health.now").unwrap(), "king.Health.now is 5, from rat, rats.kinds line 2");
/// ```
#[derive(Clone, Debug, Default)]
pub struct Kinds {
    file: String,
    all: Vec<One>,
}

#[derive(Clone, Debug)]
struct One {
    name: String,
    title: String,
    from: Option<usize>,
    line: usize,
    parts: Vec<Part>,
}

#[derive(Clone, Debug)]
struct Part {
    info: &'static Info,
    bytes: Vec<u8>,
    /// For each field, the kind that said what it is and on which line, or nobody.
    said: Vec<Option<(usize, usize)>>,
}

impl Part {
    fn value(&self, field: usize) -> Value {
        let field = &self.info.fields[field];
        Value::read(field.kind, &self.bytes[field.offset..][..field.kind.size()])
    }
}

/// All names, and first the ones that look like the wrong one.
fn instead<'a>(wrong: &str, names: impl Iterator<Item = &'a str>) -> String {
    let wrong = wrong.to_lowercase();
    let far = |name: &str| {
        let name = name.to_lowercase();
        let same = name.chars().zip(wrong.chars()).take_while(|(a, b)| a == b).count();
        let ends = name.chars().rev().zip(wrong.chars().rev()).take_while(|(a, b)| a == b).count();
        std::cmp::Reverse(same + ends)
    };
    let mut names: Vec<&str> = names.collect();
    names.sort_by_key(|name| far(name));
    if names.is_empty() { "nothing".to_owned() } else { names.join(", ") }
}

impl Kinds {
    /// `knows` are the components that these kinds may have. `file` is only for messages.
    ///
    /// # Errors
    /// If a word means nothing or a value does not fit. It says in which line, and what would do.
    pub fn read(knows: &[&'static Info], file: &str, text: &str) -> Result<Self, String> {
        let mut kinds = Self { file: file.to_owned(), all: Vec::new() };
        for (text, line) in text.lines().zip(1..) {
            kinds.line(knows, line, text).map_err(|wrong| format!("{file} line {line}: {wrong}"))?;
        }
        Ok(kinds)
    }

    fn line(&mut self, knows: &[&'static Info], line: usize, text: &str) -> Result<(), String> {
        let words = words(text)?;
        match words[..] {
            [] => return Ok(()),
            ["kind", ref rest @ ..] => return self.begin(rest, line),
            _ => {}
        }
        let own = self.all.len().checked_sub(1).ok_or("begin with a line such as: kind rifle")?;
        let one = &mut self.all[own];
        if let ["without", name] = words[..] {
            let before = one.parts.len();
            one.parts.retain(|part| part.info.name != name);
            let has = instead(name, one.parts.iter().map(|part| part.info.name));
            let gone = one.parts.len() < before;
            return gone
                .then_some(())
                .ok_or(format!("{} has no {name} to do without. It has: {has}", one.name));
        }
        let Some(info) = knows.iter().find(|info| info.name == words[0]) else {
            let names = instead(words[0], knows.iter().map(|info| info.name));
            return Err(format!("there is no component {} here. There is: {names}", words[0]));
        };
        let place = one.parts.iter().position(|part| part.info.name == info.name).unwrap_or_else(|| {
            let mut bytes = vec![0; info.size];
            (info.default)(&mut bytes);
            one.parts.push(Part { info, bytes, said: vec![None; info.fields.len()] });
            one.parts.len() - 1
        });
        let part = &mut one.parts[place];
        for pair in words[1..].chunks(2) {
            let Some(number) = info.fields.iter().position(|field| field.name == pair[0]) else {
                let names = instead(pair[0], info.fields.iter().map(|field| field.name));
                return Err(format!("{} has no field {}. It has: {names}", info.name, pair[0]));
            };
            let field = &info.fields[number];
            let [_, value] = pair else {
                return Err(format!("{} needs a value after it, a {}", field.name, field.kind.name()));
            };
            if part.said[number] == Some((own, line)) {
                return Err(format!("{} is there twice. Take one out", field.name));
            }
            if field.kind == Kind::Entity {
                return Err(format!("{} is one thing in the world, and no kind can know it", field.name));
            }
            let at = field.offset..field.offset + field.kind.size();
            let value = Value::parse(field.kind, value)
                .and_then(|value| value.write(field.kind, &mut part.bytes[at]));
            value.map_err(|wrong| format!("{}: {wrong}", field.name))?;
            part.said[number] = Some((own, line));
        }
        Ok(())
    }

    fn begin(&mut self, words: &[&str], line: usize) -> Result<(), String> {
        let (name, from, title) = match *words {
            [name] => (name, None, None),
            [name, "from", from] => (name, Some(from), None),
            [name, "from", from, title] => (name, Some(from), Some(title)),
            [name, title] if title != "from" => (name, None, Some(title)),
            _ => return Err("a kind begins like this: kind rifle from gun \"Rifle\"".to_owned()),
        };
        if let Some(other) = self.all.iter().find(|one| one.name == name) {
            return Err(format!("{name} is there already, in line {}. Rename one", other.line));
        }
        let find = |from: &str| {
            let found = self.all.iter().position(|one| one.name == from);
            let names = || instead(from, self.all.iter().map(|one| one.name.as_str()));
            found.ok_or_else(|| format!("{from} is not above this line. It can build on: {}", names()))
        };
        let from = from.map(find).transpose()?;
        #[cfg(fault = "kinds_forget_what_they_build_on")]
        let from = from.filter(|_| line == 0);
        let parts = from.map_or_else(Vec::new, |from| self.all[from].parts.clone());
        let title = title.unwrap_or(name).to_owned();
        self.all.push(One { name: name.to_owned(), title, from, line, parts });
        Ok(())
    }

    fn find(&self, name: &str) -> Result<&One, String> {
        self.all.iter().find(|one| one.name == name).ok_or_else(|| {
            let names = instead(name, self.names());
            format!("{} has no kind {name}. It has: {names}", self.file)
        })
    }

    /// In the order of the text.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.all.iter().map(|one| one.name.as_str())
    }

    /// What people read, or the name again if the text has no other.
    pub fn title(&self, name: &str) -> &str {
        self.find(name).map_or("", |one| &one.title)
    }

    /// `None` if there is no such kind, or if it has no such component.
    pub fn get<T: Component>(&self, name: &str) -> Option<T> {
        let one = self.find(name).ok()?;
        one.parts
            .iter()
            .find(|part| part.info.name == T::INFO.name)
            .and_then(|part| read_component(&part.bytes))
    }

    /// Gives an entity every component of a kind. What it has besides them stays.
    ///
    /// # Errors
    /// If there is no such kind, a component is not registered, or the entity is gone.
    pub fn put(&self, world: &mut World, entity: Entity, name: &str) -> Result<(), String> {
        for part in &self.find(name)?.parts {
            world.add_by_name(entity, part.info.name)?;
            let id = world.registry().find(part.info.name).ok_or("it was just there")?;
            world.write_bytes(entity, id, &part.bytes)?;
        }
        Ok(())
    }

    /// Where a value comes from. Ask for `rifle.Weapon.damage`, for `rifle.Weapon` or for `rifle`.
    ///
    /// # Errors
    /// If that is not there. It says what is.
    pub fn why(&self, path: &str) -> Result<String, String> {
        let mut words = path.splitn(3, '.');
        let one = self.find(words.next().unwrap_or(""))?;
        let (component, field) = (words.next(), words.next());
        let has = |part: &&Part| component.is_none_or(|name| part.info.name == name);
        let parts: Vec<&Part> = one.parts.iter().filter(has).collect();
        if let Some(name) = component.filter(|_| parts.is_empty()) {
            let names = instead(name, one.parts.iter().map(|part| part.info.name));
            return Err(format!("{} has no {name}. It has: {names}", one.name));
        }
        let mut out = String::new();
        if field.is_none() {
            let from = one.from.map_or(String::new(), |from| format!(" from {}", self.all[from].name));
            let _ = write!(out, "{}{from} \"{}\", {} line {}", one.name, one.title, self.file, one.line);
        }
        for part in parts {
            let fields = part.info.fields.iter().enumerate();
            for (number, known) in fields.filter(|(_, known)| field.is_none_or(|name| known.name == name)) {
                if !out.is_empty() {
                    out.push('\n');
                }
                let _ =
                    write!(out, "{}.{}.{} is {}", one.name, part.info.name, known.name, part.value(number));
                let _ = match part.said[number] {
                    Some((who, line)) if self.all[who].name == one.name => {
                        write!(out, ", {} line {line}", self.file)
                    }
                    Some((who, line)) => {
                        write!(out, ", from {}, {} line {line}", self.all[who].name, self.file)
                    }
                    None => write!(out, ", as every {} begins", part.info.name),
                };
            }
            if let Some(name) = field.filter(|_| out.is_empty()) {
                let names = instead(name, part.info.fields.iter().map(|field| field.name));
                return Err(format!("{} has no field {name}. It has: {names}", part.info.name));
            }
        }
        Ok(out)
    }
}
