use crate::{Story, Tally, Task, TaskText, Why};
use das_entity::{Entity, World};

/// What changed because of something that happened.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// The next step of this task began.
    Step(u16),
    /// It is done, and these are the words after `then`.
    Done(u16, Vec<String>),
}

fn find(world: &World, who: Entity, number: u16) -> Option<Task> {
    world.list::<Task>(who).iter().find(|task| task.number == number).copied()
}

fn over(story: &Story, task: &Task) -> bool {
    story.task(task.number).is_some_and(|text| usize::from(task.step) >= text.steps.len())
}

/// Somebody has this task, and is not done with it.
pub fn is_on(world: &World, story: &Story, who: Entity, number: u16) -> bool {
    find(world, who, number).is_some_and(|task| !over(story, &task))
}

pub fn is_done(world: &World, story: &Story, who: Entity, number: u16) -> bool {
    find(world, who, number).is_some_and(|task| over(story, &task))
}

/// Somebody could start this task now.
pub fn can(world: &World, story: &Story, who: Entity, number: u16) -> bool {
    let before = |text: &TaskText| text.after.iter().all(|before| is_done(world, story, who, *before));
    story.task(number).is_some_and(before) && find(world, who, number).is_none()
}

/// # Errors
/// If they have it, had it, or something else has to be done before.
pub fn start(world: &mut World, story: &Story, who: Entity, number: u16) -> Result<(), Why> {
    if story.task(number).is_none() {
        return Err(Why::Unknown);
    }
    if !can(world, story, who, number) {
        return Err(Why::NotNow);
    }
    let since = world.tick;
    world.list_push(who, Task { number, step: 0, since }).map(|_| ()).ok_or(Why::Unknown)
}

/// Every task that is not done, with its step. For the screen.
pub fn open<'a>(
    world: &'a World,
    story: &'a Story,
    who: Entity,
) -> impl Iterator<Item = (&'a TaskText, usize)> + 'a {
    let tasks = world.list::<Task>(who).iter().filter(move |task| !over(story, task));
    tasks.filter_map(move |task| Some((story.task(task.number)?, usize::from(task.step))))
}

/// How far somebody is with one count of the step they are at.
pub fn counted(world: &World, who: Entity, task: u16, place: usize) -> u32 {
    let tally = |tally: &&Tally| tally.task == task && usize::from(tally.place) == place;
    world.list::<Tally>(who).iter().find(tally).map_or(0, |tally| tally.count)
}

/// Something happened to somebody, so many times: ore was given, a place was reached. All their tasks hear it. What happens
/// before a step begins does not count for it.
pub fn tell(world: &mut World, story: &Story, who: Entity, what: &str, times: u32) -> Vec<News> {
    let mut news = Vec::new();
    let tasks = world.list::<Task>(who).to_vec();
    for (i, task) in tasks.iter().enumerate() {
        let Some(text) = story.task(task.number) else { continue };
        let Some(step) = text.steps.get(usize::from(task.step)) else { continue };
        if !step.counts.iter().any(|count| count.of == what) {
            continue;
        }
        for (place, count) in step.counts.iter().enumerate().filter(|(_, count)| count.of == what) {
            let now = counted(world, who, task.number, place).saturating_add(times).min(count.most);
            let place = place as u16;
            let new = Tally { count: now, task: task.number, place };
            let old = world.list::<Tally>(who).iter().position(|t| (t.task, t.place) == (task.number, place));
            match old {
                Some(old) => _ = world.list_edit::<Tally>(who, old, |tally| *tally = new),
                None => _ = world.list_push(who, new),
            }
        }
        let full =
            |(place, count): (usize, &crate::Count)| counted(world, who, task.number, place) >= count.most;
        let mut counts = step.counts.iter().enumerate();
        let ready = if cfg!(fault = "half_a_step_is_enough") { counts.any(full) } else { counts.all(full) };
        if !ready {
            continue;
        }
        let left: Vec<Tally> =
            world.list::<Tally>(who).iter().filter(|tally| tally.task != task.number).copied().collect();
        world.list_set(who, &left);
        let (step, since) = (task.step + 1, world.tick);
        world.list_edit::<Task>(who, i, |task| (task.step, task.since) = (step, since));
        let done = usize::from(step) >= text.steps.len();
        news.push(if done { News::Done(task.number, text.then.clone()) } else { News::Step(task.number) });
    }
    news
}
