//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_stories::{
    News, Story, Talking, Tally, Task, Why, answer, answers, begin, can, counted, is_done, is_on, open, said,
    start, stop, tell,
};

const TEXT: &str = r#"
task 1 first-ore "A first load"
  step "Bring three ore and a lamp to the smith"
    count ore-given 3
    count lamp-given 1
  step "Tell the captain"
    count captain-told 1
  then give plate 2
  then open gate
task 2 long-way "The long way"
  after first-ore
  step "Walk to the pole"
    count at-pole 1

talk 1 smith
  part start "Good day. The furnace is cold."
    answer "What do you need?" if can first-ore to need
    answer "Here is your ore." if on first-ore if has ore 3 to thanks do hand-over ore 3
    answer "Is the furnace warm?" if not can first-ore if not on first-ore to thanks
    answer "Goodbye."
  part need "Three ore, and I make you a plate."
    answer "I will bring them." do start first-ore
  part thanks "That will do."
    answer "Goodbye."
"#;

fn world() -> (World, Story, Entity, Entity) {
    let mut world = World::new();
    das_stories::register(&mut world);
    world.tick = 5;
    let (who, smith) = (world.spawn(()), world.spawn(()));
    (world, Story::read(TEXT).unwrap(), who, smith)
}

#[test]
fn a_task_goes_step_by_step() {
    let (mut world, story, who, _) = world();
    assert!(tell(&mut world, &story, who, "ore-given", 3).is_empty(), "they do not have the task yet");
    assert_eq!(start(&mut world, &story, who, 2), Err(Why::NotNow));
    assert_eq!(start(&mut world, &story, who, 1), Ok(()));
    assert_eq!(start(&mut world, &story, who, 1), Err(Why::NotNow));
    assert!(tell(&mut world, &story, who, "ore-given", 2).is_empty());
    assert!(tell(&mut world, &story, who, "captain-told", 1).is_empty(), "too early");
    assert_eq!(counted(&world, who, 1, 0), 2);
    assert!(tell(&mut world, &story, who, "ore-given", u32::MAX).is_empty(), "the lamp is missing");
    assert_eq!(counted(&world, who, 1, 0), 3);
    assert_eq!(tell(&mut world, &story, who, "lamp-given", 1), [News::Step(1)]);
    let now: Vec<_> = open(&world, &story, who).map(|(task, step)| task.steps[step].says.as_str()).collect();
    assert_eq!(now, ["Tell the captain"]);
    assert!(!can(&world, &story, who, 2));
    let done = tell(&mut world, &story, who, "captain-told", 1);
    assert_eq!(done, [News::Done(1, vec!["give plate 2".into(), "open gate".into()])]);
    assert!(is_done(&world, &story, who, 1) && !is_on(&world, &story, who, 1) && can(&world, &story, who, 2));
    assert!(tell(&mut world, &story, who, "captain-told", 1).is_empty(), "only once");
    assert!(world.list::<Tally>(who).is_empty());
}

#[test]
fn a_talk_offers_what_fits_now() {
    let (mut world, story, who, smith) = world();
    let says = |world: &World, ore: bool| -> Vec<String> {
        let all = answers(world, &story, who, |_, ask| ask == "has ore 3" && ore);
        all.into_iter().map(|(_, answer)| answer.says.clone()).collect()
    };
    begin(&mut world, &story, who, smith, "smith").unwrap();
    assert_eq!(says(&world, true), ["What do you need?", "Goodbye."]);
    assert_eq!(answer(&mut world, &story, who, 0, |_, _| false), Ok(vec![]));
    assert_eq!(said(&world, &story, who).unwrap().name, "need");
    assert_eq!(answer(&mut world, &story, who, 0, |_, _| false), Ok(vec![]));
    assert!(is_on(&world, &story, who, 1) && !world.has::<Talking>(who));
    begin(&mut world, &story, who, smith, "smith").unwrap();
    assert_eq!(says(&world, false), ["Goodbye."]);
    assert_eq!(says(&world, true), ["Here is your ore.", "Goodbye."]);
    let does = answer(&mut world, &story, who, 1, |_, _| true);
    assert_eq!(does, Ok(vec!["hand-over ore 3".to_owned()]));
    assert_eq!(begin(&mut world, &story, who, smith, "baker"), Err(Why::Unknown));
}

#[test]
fn a_browser_cannot_say_what_is_not_offered() {
    let (mut world, story, who, smith) = world();
    assert_eq!(answer(&mut world, &story, who, 0, |_, _| true), Err(Why::NotNow), "nobody is talking");
    begin(&mut world, &story, who, smith, "smith").unwrap();
    for number in [1, 2, 4, usize::MAX] {
        assert_eq!(answer(&mut world, &story, who, number, |_, _| true), Err(Why::NotNow), "{number}");
    }
    assert_eq!(said(&world, &story, who).unwrap().name, "start");
    stop(&mut world, who);
    // From a world that an older game saved.
    world.insert(who, Talking { with: smith, talk: 1, part: 70 });
    world.list_push(who, Task { number: 9, step: 0, since: 0 });
    assert!(said(&world, &story, who).is_none() && open(&world, &story, who).next().is_none());
    assert!(tell(&mut world, &story, who, "ore-given", 1).is_empty());
}

#[test]
fn mistakes_in_the_text_are_explained() {
    let task = "task 1 a \"A\"\n step \"Go\"\n count gone 1\n";
    for (text, says) in [
        ("task 1 a \"A\"".to_owned(), "a needs a step"),
        (format!("{task} after b"), "line 4: there is no task b. There is a"),
        (format!("{task} after a"), "only start after itself"),
        (format!("{task} give 3"), "give is not known in a task"),
        (
            "talk 1 t\n part x \"X\"\n answer \"No\" to y".to_owned(),
            "line 3: there is no part y in this talk. There is x",
        ),
        (
            "talk 1 t\n part x \"X\"\n answer \"No\"\n part y \"Y\"".to_owned(),
            "no answer leads to the part y",
        ),
        (format!("{task}talk 1 t\n part x \"X\"\n answer \"No\" if on a"), "every answer to x depends"),
        ("talk 1 t\n part x \"X\"\n answer \"No\" if".to_owned(), "if is not complete"),
        ("talk 1 t\n part x \"X".to_owned(), "line 2: the quote"),
        ("talk 1 t\n part x \"X\" gladly".to_owned(), "gladly is not known after what is said"),
    ] {
        let problem = Story::read(&text).unwrap_err();
        assert!(problem.contains(says), "{problem}\n should say: {says}");
    }
}
