//! `look why e12`: what the rules said about their own decisions.

use crate::tools::kind_of;
use das_entity::{Entity, Note, World};
use std::fmt::Write;

const MOST_LINES: usize = 24;

const NONE_YET: &str = "a rule says why with world.note(who, \"goal\", || format!(…))";

/// `per_second` is how many ticks there are.
pub(crate) fn why(world: &World, words: &[String], per_second: f32) -> Result<String, String> {
    let Some(name) = words.first() else { return Ok(everyone(world, per_second)) };
    let who: Entity = name
        .parse()
        .map_err(|_| format!("\"{name}\" is not an id like e12. 'look why' lists who has reasons"))?;
    let mut notes = world.notes_about(who);
    if notes.is_empty() {
        return Err(format!(
            "nothing was noted about {who}. 'look why' lists who has reasons, and {NONE_YET}"
        ));
    }
    if let Some(topic) = words.get(1) {
        let mut topics: Vec<&str> = notes.iter().map(|note| note.topic).collect();
        notes.retain(|note| note.topic == *topic);
        if notes.is_empty() {
            topics.sort_unstable();
            topics.dedup();
            return Err(format!(
                "nothing about \"{topic}\" was noted for {who}. There is: {}",
                topics.join(", ")
            ));
        }
    }
    let kind = if world.is_alive(who) { kind_of(world, who) } else { "it is gone".to_owned() };
    let mut out = format!("why {who} {kind}");
    // The last word on every topic comes first, then the newest.
    let current = |i: usize| !notes[i + 1..].iter().any(|later| later.topic == notes[i].topic);
    let mut order: Vec<usize> = (0..notes.len()).collect();
    order.sort_by_key(|i| (!current(*i), std::cmp::Reverse((notes[*i].to, notes[*i].from))));
    for i in order.iter().take(MOST_LINES) {
        let note = &notes[*i];
        let _ = write!(out, "\n  {:<8} {:<26} {}", note.topic, when(world.tick, note, per_second), note.text);
    }
    let hidden = order.len().saturating_sub(MOST_LINES);
    if hidden > 0 {
        let _ = write!(out, "\n  and {hidden} older ones. 'look why {who} <topic>' shows one topic");
    }
    Ok(out)
}

/// Notes come once in a while and not in every tick, so one that is a second old still holds.
fn when(tick: u32, note: &Note, per_second: f32) -> String {
    let seconds = |ticks: u32| ticks as f32 / per_second;
    let (since, ago) = (seconds(tick.saturating_sub(note.from)), seconds(tick.saturating_sub(note.to)));
    let long = seconds(note.to - note.from);
    match note.times {
        _ if ago < 1.0 && long > 0.0 => format!("for {since:.1} s now"),
        1 => format!("{ago:.1} s ago"),
        _ => format!("{ago:.1} s ago, for {long:.1} s"),
    }
}

fn everyone(world: &World, per_second: f32) -> String {
    let mut all = world.noted();
    if all.is_empty() {
        return format!("nothing was noted yet. {NONE_YET}");
    }
    all.sort_by_key(|(who, tick)| (std::cmp::Reverse(*tick), *who));
    let mut out = format!("why: {} have reasons, and these are the newest", all.len());
    for (who, _) in all.iter().take(MOST_LINES) {
        if let Some(note) = world.notes_about(*who).iter().max_by_key(|note| note.from) {
            let when = when(world.tick, note, per_second);
            let _ = write!(out, "\n  {:<8} {:<8} {when:<26} {}", who.to_string(), note.topic, note.text);
        }
    }
    out
}
