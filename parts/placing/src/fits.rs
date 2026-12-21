//! Whether everything that was put somewhere also fits there.

use das_math::{Quat, Vec3};

/// What is at a point of a map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Here {
    /// People can be here, or look at it.
    Air,
    /// A wall, a floor, or another thing.
    Solid,
    /// Behind the walls, where nobody ever looks.
    Outside,
}

/// Something that was put somewhere.
#[derive(Clone, Copy, Debug)]
pub struct Thing<'a> {
    pub name: &'a str,
    pub at: Vec3,
    pub turn: Quat,
    /// Only `rim` asks for it.
    pub size: Vec3,
}

/// Something that does not fit where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Misfit {
    /// Which of the things that were asked about.
    pub thing: usize,
    pub name: String,
    pub at: Vec3,
    pub what: String,
}

#[derive(Clone, Debug, PartialEq)]
enum Need {
    Touch(Vec3),
    Clear(Vec3, Vec3),
    /// So many metres of it do not matter.
    Rim(f32),
}

#[derive(Clone, Debug, PartialEq)]
struct Fit {
    name: String,
    /// The name goes on after that.
    more: bool,
    needs: Vec<Need>,
}

/// What each kind of thing needs around it, read from a text.
///
/// ```
/// # use das_math::{Quat, Vec3};
/// # use das_placing::{FitRules, Here, Thing};
/// let rules = FitRules::read("
/// fit beam
///   touch -1.1 -0.2 0          // both ends are in a wall
///   touch 1.1 -0.2 0
/// fit panel*                   // panel, panel-2 and all others that begin like this
///   clear -0.9 1 -0.3 to 0.9 2 -0.1
/// fit roof
///   rim                        // no edge of it hangs in the open
/// fit lamp
///   anywhere
/// ").unwrap();
/// // A hall that is 2 m wide, and a beam that is not in its middle.
/// let hall = |_: usize, at: Vec3| if at.x.abs() < 1.0 { Here::Air } else { Here::Solid };
/// let beam = Thing { name: "beam", at: Vec3::new(0.5, 3.0, 0.0), turn: Quat::NONE, size: Vec3::ZERO };
/// let wrong = rules.check(&[beam], hall);
/// assert!(wrong[0].what.contains("touch"));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FitRules {
    all: Vec<Fit>,
}

/// Metres from one point that is looked at to the next.
const STEP: f32 = 0.1;

impl FitRules {
    /// Reads a text. Points are as the thing sees them: X right, Y up, its front to -Z.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut rules = Self::default();
        for (index, line) in text.lines().enumerate() {
            let words: Vec<&str> = line.split("//").next().unwrap_or("").split_whitespace().collect();
            let wrong = |what: String| Err(format!("line {}: {what}", index + 1));
            let point = |words: [&str; 3]| -> Result<Vec3, String> {
                let mut out = [0.0; 3];
                for (out, word) in out.iter_mut().zip(words) {
                    *out =
                        word.parse().ok().filter(|number: &f32| number.abs() <= 1000.0).ok_or_else(|| {
                            format!(
                                "line {}: \"{word}\" is no number of metres from -1000 to 1000",
                                index + 1
                            )
                        })?;
                }
                Ok(Vec3::from_array(out))
            };
            match (&words[..], rules.all.last_mut()) {
                ([], _) => {}
                (["fit", name], _) => {
                    if rules
                        .all
                        .iter()
                        .any(|fit| format!("{}{}", fit.name, if fit.more { "*" } else { "" }) == *name)
                    {
                        return wrong(format!("there already is \"fit {name}\". Put both together"));
                    }
                    let more = name.ends_with('*');
                    let name = name.trim_end_matches('*').to_owned();
                    rules.all.push(Fit { name, more, needs: Vec::new() });
                }
                (_, None) => return wrong("begin with \"fit\" and the name of a thing".to_owned()),
                (["anywhere"], _) => {}
                (["rim"], Some(fit)) => fit.needs.push(Need::Rim(0.0)),
                (["rim", slack], Some(fit)) => fit.needs.push(Need::Rim(point([slack, "0", "0"])?.x)),
                (["touch", x, y, z], Some(fit)) => fit.needs.push(Need::Touch(point([x, y, z])?)),
                (["clear", x, y, z, "to", a, b, c], Some(fit)) => {
                    fit.needs.push(Need::Clear(point([x, y, z])?, point([a, b, c])?));
                }
                _ => {
                    return wrong(format!(
                        "\"{}\" is not known here. There is: touch 1 0 0, clear -1 0 0 to 1 2 0, rim, rim 0.2, anywhere",
                        words.join(" ")
                    ));
                }
            }
        }
        Ok(rules)
    }

    /// Looks at every one of them, and says which do not fit. `here` says what is at a point, for the thing with a number: it
    /// is not in its own way. A thing without a rule is wrong too, or new ones would never be looked at.
    pub fn check(&self, things: &[Thing], here: impl Fn(usize, Vec3) -> Here) -> Vec<Misfit> {
        let mut out = Vec::new();
        for (index, thing) in things.iter().enumerate() {
            let mut say = |what: String| {
                out.push(Misfit { thing: index, name: thing.name.to_owned(), at: thing.at, what });
            };
            // The rule that says the name most exactly.
            let fits = |fit: &&Fit| fit.name == thing.name || fit.more && thing.name.starts_with(&fit.name);
            let Some(fit) = self.all.iter().filter(fits).max_by_key(|fit| (!fit.more, fit.name.len())) else {
                say(format!(
                    "nothing says what it needs. Add \"fit {}\" to the rules, with \"anywhere\" if it needs nothing",
                    thing.name
                ));
                continue;
            };
            let at = |off: Vec3| here(index, thing.at + thing.turn.turn(off));
            for need in &fit.needs {
                match need {
                    Need::Touch(off) => {
                        if at(*off) == Here::Air && !cfg!(fault = "a_beam_may_end_in_the_air") {
                            say(format!(
                                "it has to touch something at {} {} {}, and there is only air",
                                off.x, off.y, off.z
                            ));
                        }
                    }
                    Need::Clear(from, to) => {
                        let (all, hidden) = count([*from, *to], |off| at(off) == Here::Solid);
                        if hidden > 0 {
                            say(format!(
                                "something stands before it, over {} of 100 parts",
                                (hidden * 100).div_ceil(all)
                            ));
                        }
                    }
                    Need::Rim(slack) => {
                        let half = thing.size * 0.5 + Vec3::new(0.03, 0.0, 0.03);
                        let mut open = 0;
                        for side in [-1.0, 1.0] {
                            for (a, b) in [
                                (
                                    Vec3::new(half.x * side, 0.0, -half.z),
                                    Vec3::new(half.x * side, 0.0, half.z),
                                ),
                                (
                                    Vec3::new(-half.x, 0.0, half.z * side),
                                    Vec3::new(half.x, 0.0, half.z * side),
                                ),
                            ] {
                                // Not its corners: there two others meet.
                                let (a, b) = (a + (b - a) * 0.04, b - (b - a) * 0.04);
                                open += count([a, b], |off| at(off) == Here::Air).1;
                            }
                        }
                        if open as f32 * STEP > slack + 0.01 {
                            say(format!("{:.1} m of its edge hang in the open", open as f32 * STEP));
                        }
                    }
                }
            }
        }
        out
    }
}

/// How many points there are between two corners, and for how many of them something is so.
fn count([from, to]: [Vec3; 2], is: impl Fn(Vec3) -> bool) -> (usize, usize) {
    let long = to - from;
    let steps = long.to_array().map(|part| (part.abs() / STEP).ceil() as i32);
    let part = |i: i32, steps: i32| if steps == 0 { 0.0 } else { i as f32 / steps as f32 };
    let (mut all, mut found) = (0, 0);
    for x in 0..=steps[0] {
        for y in 0..=steps[1] {
            for z in 0..=steps[2] {
                let off = Vec3::new(
                    part(x, steps[0]) * long.x,
                    part(y, steps[1]) * long.y,
                    part(z, steps[2]) * long.z,
                );
                all += 1;
                found += usize::from(is(from + off));
            }
        }
    }
    (all, found)
}

/// Puts what does not fit into a text for people: how many of each kind there are, and where the first ones are.
pub fn told(wrong: &[Misfit]) -> String {
    let mut kinds: std::collections::BTreeMap<(&str, &str), Vec<Vec3>> = std::collections::BTreeMap::new();
    for misfit in wrong {
        // The same thing is told once for all of a kind, whatever the numbers in it are.
        let what = misfit.what.split(", over").next().unwrap_or(&misfit.what);
        let what = if what.contains("of its edge") { "a part of its edge hangs in the open" } else { what };
        kinds.entry((&misfit.name, what)).or_default().push(misfit.at);
    }
    let mut out = String::new();
    for ((name, what), at) in kinds {
        let some: Vec<String> =
            at.iter().take(3).map(|at| format!("{:.1} {:.1} {:.1}", at.x, at.y, at.z)).collect();
        out += &format!("{} x {name}: {what}. At {}\n", at.len(), some.join(", "));
    }
    out
}
