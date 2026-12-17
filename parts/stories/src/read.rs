use das_entity::text::{number, words};
use std::collections::BTreeSet;

/// Something that must happen so many times.
#[derive(Clone, Debug, PartialEq)]
pub struct Count {
    /// What the game says with [`tell`](crate::tell).
    pub of: String,
    pub most: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// For the player.
    pub says: String,
    pub counts: Vec<Count>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaskText {
    pub number: u16,
    pub name: String,
    pub says: String,
    /// The numbers of the tasks that must be done before.
    pub after: Vec<u16>,
    pub steps: Vec<Step>,
    /// Words for the game when it is done.
    pub then: Vec<String>,
}

/// Something an answer depends on.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub not: bool,
    pub what: What,
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Can(u16),
    On(u16),
    Done(u16),
    /// Only the game knows.
    Game(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub says: String,
    pub asks: Vec<Ask>,
    /// The place of the next part. `None` ends the conversation.
    pub to: Option<usize>,
    pub starts: Vec<u16>,
    /// Words for the game.
    pub does: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub says: String,
    /// The words after `feels`, for the face of whoever says it. The game knows what they mean.
    pub feels: String,
    pub answers: Vec<Answer>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Conversation {
    pub number: u16,
    pub name: String,
    pub parts: Vec<Part>,
}

/// All tasks and conversations of a game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Story {
    pub tasks: Vec<TaskText>,
    pub talks: Vec<Conversation>,
}

/// A name that is looked up when everything has been read, and its line.
type Later<'a> = (usize, &'a str);

impl Story {
    pub fn task(&self, number: u16) -> Option<&TaskText> {
        self.tasks.iter().find(|task| task.number == number)
    }

    /// The number of a task.
    ///
    /// # Errors
    /// If there is none with this name. It says which there are.
    pub fn number(&self, name: &str) -> Result<u16, String> {
        self.tasks.iter().find(|task| task.name == name).map(|task| task.number).ok_or_else(|| {
            let names: Vec<_> = self.tasks.iter().map(|task| task.name.as_str()).collect();
            format!("there is no task {name}. There is {}", names.join(", "))
        })
    }

    pub fn talk(&self, number: u32) -> Option<&Conversation> {
        self.talks.iter().find(|talk| u32::from(talk.number) == number)
    }

    /// Reads a text such as the one at the start of this crate.
    ///
    /// # Errors
    /// If a line means nothing, if a name does not exist, or if something could never be reached. It says which line.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut story = Self::default();
        let lines: Vec<&str> = text.lines().collect();
        let wrong = |i: usize, what: String| format!("line {}: {what}\n  {}", i + 1, lines[i].trim());
        // Tasks first, because everything else names them.
        let mut after: Vec<(usize, Later)> = Vec::new();
        let mut in_task = false;
        for (i, line) in lines.iter().enumerate() {
            let words = words(line).map_err(|what| wrong(i, what))?;
            match words.first() {
                Some(&"task") => in_task = true,
                Some(&"talk") => in_task = false,
                _ => {}
            }
            if in_task && !words.is_empty() {
                story.task_line(&words, i, &mut after).map_err(|what| wrong(i, what))?;
            }
        }
        for (task, (i, name)) in after {
            let number = story.number(name).map_err(|what| wrong(i, what))?;
            story.tasks[task].after.push(number);
        }
        let mut to: Vec<([usize; 3], Later)> = Vec::new();
        let mut in_talk = false;
        for (i, line) in lines.iter().enumerate() {
            let words = words(line).map_err(|what| wrong(i, what))?;
            match words.first() {
                Some(&"talk") => in_talk = true,
                Some(&"task") => in_talk = false,
                _ => {}
            }
            if in_talk && !words.is_empty() {
                story.talk_line(&words, i, &mut to).map_err(|what| wrong(i, what))?;
            }
        }
        for ([talk, part, answer], (i, name)) in to {
            let parts = &mut story.talks[talk].parts;
            let place = parts.iter().position(|part| part.name == name).ok_or_else(|| {
                let names: Vec<_> = parts.iter().map(|part| part.name.as_str()).collect();
                wrong(i, format!("there is no part {name} in this talk. There is {}", names.join(", ")))
            })?;
            parts[part].answers[answer].to = Some(place);
        }
        story.dead_ends()?;
        Ok(story)
    }

    fn task_line<'a>(
        &mut self,
        words: &[&'a str],
        line: usize,
        after: &mut Vec<(usize, Later<'a>)>,
    ) -> Result<(), String> {
        let index = self.tasks.len().wrapping_sub(1);
        let mut rest = words[1..].iter().copied();
        match words[0] {
            "task" => {
                let (number, name) = named(&mut rest, "task")?;
                if self.tasks.iter().any(|old| old.number == number || old.name == name) {
                    return Err(format!("{name} or its number is there already"));
                }
                let says = rest.next().ok_or("a task needs a title in quotes for the player")?.to_owned();
                let (after, steps, then) = (Vec::new(), Vec::new(), Vec::new());
                self.tasks.push(TaskText { number, name, says, after, steps, then });
            }
            "after" => after.extend(rest.map(|name| (index, (line, name)))),
            "step" => {
                let says = rest.next().ok_or("a step needs words in quotes for the player")?.to_owned();
                self.tasks[index].steps.push(Step { says, counts: Vec::new() });
            }
            "count" => {
                let of = rest.next().ok_or("count needs a name, such as count ore-given 3")?.to_owned();
                let most = number(&mut rest, &of, 1..=u32::MAX)?;
                let step = self.tasks[index].steps.last_mut().ok_or("a count belongs under a step")?;
                step.counts.push(Count { of, most });
            }
            "then" => self.tasks[index].then.push(rest.collect::<Vec<_>>().join(" ")),
            other => {
                return Err(format!("{other} is not known in a task. Use after, step, count and then"));
            }
        }
        Ok(())
    }

    fn talk_line<'a>(
        &mut self,
        words: &[&'a str],
        line: usize,
        to: &mut Vec<([usize; 3], Later<'a>)>,
    ) -> Result<(), String> {
        let index = self.talks.len().wrapping_sub(1);
        let mut rest = words[1..].iter().copied();
        match words[0] {
            "talk" => {
                let (number, name) = named(&mut rest, "talk")?;
                if self.talks.iter().any(|old| old.number == number || old.name == name) {
                    return Err(format!("{name} or its number is there already"));
                }
                self.talks.push(Conversation { number, name, parts: Vec::new() });
            }
            "part" => {
                let name = rest.next().ok_or("a part needs a name, such as part start \"Good day.\"")?;
                let says = rest.next().ok_or("a part needs what is said, in quotes")?.to_owned();
                let feels = match rest.next() {
                    None => String::new(),
                    Some("feels") if rest.len() > 0 => rest.by_ref().collect::<Vec<_>>().join(" "),
                    Some(other) => {
                        return Err(format!(
                            "{other} is not known after what is said. Write feels and a mood, such as feels joy 0.6"
                        ));
                    }
                };
                let parts = &mut self.talks[index].parts;
                if parts.iter().any(|part| part.name == name) {
                    return Err(format!("there is a part {name} in this talk already"));
                }
                parts.push(Part { name: name.to_owned(), says, feels, answers: Vec::new() });
            }
            "answer" => {
                let part =
                    self.talks[index].parts.len().checked_sub(1).ok_or("an answer belongs under a part")?;
                let place = self.talks[index].parts[part].answers.len();
                let (answer, next) = self.answer(&words[1..])?;
                to.extend(next.map(|name| ([index, part, place], (line, name))));
                self.talks[index].parts[part].answers.push(answer);
            }
            other => return Err(format!("{other} is not known in a talk. Use part and answer")),
        }
        Ok(())
    }

    fn answer<'a>(&self, words: &[&'a str]) -> Result<(Answer, Option<&'a str>), String> {
        let says = words.first().ok_or("an answer needs words in quotes")?.to_string();
        let mut answer = Answer { says, asks: Vec::new(), to: None, starts: Vec::new(), does: Vec::new() };
        let (mut next, mut at) = (None, 1);
        while at < words.len() {
            // Up to the next of these words.
            let end = (at + 1..words.len()).find(|i| ["if", "to", "do"].contains(&words[*i]));
            let group = &words[at + 1..end.unwrap_or(words.len())];
            match (words[at], group) {
                ("to", [name]) => next = Some(*name),
                ("do", ["start", name]) => answer.starts.push(self.number(name)?),
                ("do", [_, ..]) => answer.does.push(group.join(" ")),
                ("if", [_, ..]) => answer.asks.push(self.ask(group)?),
                (word, _) => {
                    return Err(format!(
                        "{word} is not complete. Write if can a-task, to a-part, or do something"
                    ));
                }
            }
            at = end.unwrap_or(words.len());
        }
        Ok((answer, next))
    }

    fn ask(&self, words: &[&str]) -> Result<Ask, String> {
        let (not, words) = if words[0] == "not" { (true, &words[1..]) } else { (false, words) };
        let what = match words {
            ["can", name] => What::Can(self.number(name)?),
            ["on", name] => What::On(self.number(name)?),
            ["done", name] => What::Done(self.number(name)?),
            [] => return Err("if not needs something after it, such as if not done a-task".to_owned()),
            _ => What::Game(words.join(" ")),
        };
        Ok(Ask { not, what })
    }

    /// Finds what no player could ever get to.
    fn dead_ends(&self) -> Result<(), String> {
        for task in &self.tasks {
            let name = &task.name;
            if task.steps.is_empty() || task.steps.iter().any(|step| step.counts.is_empty()) {
                return Err(format!(
                    "the task {name} needs a step, and each step a count, or it would never be done"
                ));
            }
            // Everything before it, and before that.
            let (mut before, mut open) = (BTreeSet::new(), task.after.clone());
            while let Some(number) = open.pop() {
                if number == task.number {
                    return Err(format!(
                        "the task {name} can only start after itself. Look at the lines with after"
                    ));
                }
                if before.insert(number) {
                    open.extend(self.task(number).into_iter().flat_map(|task| &task.after));
                }
            }
        }
        for talk in &self.talks {
            let name = &talk.name;
            if talk.parts.is_empty() {
                return Err(format!("the talk {name} has no part. The first one is where it starts"));
            }
            let (mut reached, mut open) = (BTreeSet::new(), vec![0]);
            while let Some(place) = open.pop() {
                if reached.insert(place) {
                    open.extend(talk.parts[place].answers.iter().filter_map(|answer| answer.to));
                }
            }
            if let Some(part) = (0..talk.parts.len()).find(|place| !reached.contains(place)) {
                let part = &talk.parts[part].name;
                return Err(format!("in the talk {name}, no answer leads to the part {part}"));
            }
            // Somebody with none of the tasks must be able to get away.
            if let Some(part) = talk.parts.iter().find(|part| part.answers.iter().all(|a| !a.asks.is_empty()))
            {
                let part = &part.name;
                return Err(format!(
                    "in the talk {name}, every answer to {part} depends on something. Add one without if"
                ));
            }
        }
        Ok(())
    }
}

fn named<'a>(words: &mut impl Iterator<Item = &'a str>, of: &str) -> Result<(u16, String), String> {
    let number = number(words, of, 1..=u16::MAX)?;
    let name = words.next().ok_or_else(|| format!("a {of} needs a name after its number"))?;
    Ok((number, name.to_owned()))
}
