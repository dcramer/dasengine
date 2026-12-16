use crate::{Answer, Part, Story, Talking, What, Why, can, is_done, is_on, start};
use das_entity::{Entity, World};

/// Somebody starts to talk with something. `talk` is the name of the conversation.
///
/// # Errors
/// If there is no such conversation. That is a mistake in the game.
pub fn begin(world: &mut World, story: &Story, who: Entity, with: Entity, talk: &str) -> Result<(), Why> {
    let talk = story.talks.iter().find(|known| known.name == talk).ok_or(Why::Unknown)?;
    world.insert(who, Talking { with, talk: talk.number.into(), part: 0 });
    Ok(())
}

/// Walks away.
pub fn stop(world: &mut World, who: Entity) {
    world.remove::<Talking>(who);
}

/// The part of the conversation that somebody is at.
pub fn said<'a>(world: &World, story: &'a Story, who: Entity) -> Option<&'a Part> {
    let talking = world.get::<Talking>(who)?;
    story.talk(talking.talk)?.parts.get(talking.part as usize)
}

/// What somebody can say now, with the number of each for [`answer`]. `game` answers questions such as `has ore 3`. The
/// browser shows these, and the server asks again.
pub fn answers<'a>(
    world: &World,
    story: &'a Story,
    who: Entity,
    game: impl Fn(&World, &str) -> bool,
) -> Vec<(usize, &'a Answer)> {
    let holds = |answer: &Answer| {
        answer.asks.iter().all(|ask| {
            let yes = match &ask.what {
                What::Can(task) => can(world, story, who, *task),
                What::On(task) => is_on(world, story, who, *task),
                What::Done(task) => is_done(world, story, who, *task),
                What::Game(words) => game(world, words),
            };
            yes != ask.not
        })
    };
    let all = said(world, story, who).map_or(&[][..], |part| &part.answers);
    all.iter().enumerate().filter(|(_, answer)| holds(answer)).collect()
}

/// Somebody gives an answer. The conversation goes on or ends, and the words after `do` are for the game. The number comes from
/// a browser, so one that they cannot give now does nothing.
///
/// # Errors
/// If they cannot say that now.
pub fn answer(
    world: &mut World,
    story: &Story,
    who: Entity,
    number: usize,
    game: impl Fn(&World, &str) -> bool,
) -> Result<Vec<String>, Why> {
    #[cfg(not(fault = "every_answer_is_allowed"))]
    let given = answers(world, story, who, game).into_iter().find(|(i, _)| *i == number).map(|(_, a)| a);
    #[cfg(fault = "every_answer_is_allowed")]
    let given =
        said(world, story, who).and_then(|part| part.answers.get(number)).filter(|_| game(world, "") || true);
    let given = given.ok_or(Why::NotNow)?;
    match given.to {
        Some(part) => {
            if let Some(mut talking) = world.get_mut::<Talking>(who) {
                talking.part = part as u32;
            }
        }
        None => stop(world, who),
    }
    for task in &given.starts {
        // If they have it already, there is nothing to start.
        let _ = start(world, story, who, *task);
    }
    Ok(given.does.clone())
}
