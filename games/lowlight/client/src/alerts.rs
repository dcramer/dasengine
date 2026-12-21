//! What happens to the own side while one looks elsewhere: something is attacked, lost or ready, the lights go out, or
//! something new is being learned. Each with its room, so that everybody can decide whether to go there.

use das_combat::Health;
use das_entity::{Entity, World};
use das_incidents::Incident;
use das_math::DVec3;
use das_place::Spot;
use lowlight_shared::{
    BROOD, Building, FAILS_AFTER, Match, Well, enemy,
    failure::{self, Power},
    kinds, map,
    mishaps::Mishap,
    side_of, studies, team_of, uses, welds,
};
use std::collections::BTreeMap;

/// Seconds that a line stays, and until the same building may call for help again.
const STAYS: f32 = 7.0;
const AGAIN: f32 = 15.0;
const MOST: usize = 4;

#[derive(Clone, Copy)]
struct Known {
    building: Building,
    health: f32,
    at: DVec3,
    called: f32,
}

pub struct Alert {
    /// What it is about, and what happened to it.
    pub words: [&'static str; 2],
    pub room: &'static str,
    /// `good`, `bad` or `new`.
    pub mark: &'static str,
    /// Where, for the map. Only for what somebody could do something about.
    pub at: Option<DVec3>,
    left: f32,
}

#[derive(Default)]
pub struct Alerts {
    known: BTreeMap<Entity, Known>,
    pub lines: Vec<Alert>,
    study: u32,
    /// How far the blast door was cut, or nothing once it is open.
    blast: Option<bool>,
    /// The rooms where this side knows of ore, one bit for each.
    told: u32,
    /// Where the other side was found, and where it was not.
    scouted: [u32; 2],
    power: Option<Power>,
    /// What is broken, and where.
    broken: BTreeMap<Entity, (Mishap, u32, DVec3)>,
    /// The match and the side that all this is about.
    about: (u32, u32),
}

impl Alerts {
    /// Looks at everything of the own side. Says whether something new is bad, or good.
    pub fn watch(&mut self, world: &World, side: u32, seconds: f32) -> Option<&'static str> {
        let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
        let fails = world.tick > game.wears_from + FAILS_AFTER;
        let mut now = BTreeMap::new();
        let mut news = Vec::new();
        for (who, (building, health, spot)) in world.view::<(&Building, &Health, &Spot)>() {
            if side_of(world, who) != side {
                continue;
            }
            let before = self.known.get(&who).copied();
            let mut called = before.map_or(0.0, |before| (before.called - seconds).max(0.0));
            let power = building.kind == kinds::POWER;
            let mut say = |what, mark, at| news.push((building.kind, what, building.room, mark, at));
            if let Some(before) = before {
                let (was, is) = (before.building.done >= 1.0, building.done >= 1.0);
                if is && !was {
                    say(if power { "The lights are on" } else { "is ready" }, "good", None);
                } else if was && !is {
                    say("The lights are out", "bad", Some(spot.at));
                } else if is && !fails && health.now < before.health - 0.5 && called == 0.0 {
                    say("is under attack", "bad", Some(spot.at));
                    called = AGAIN;
                }
            }
            now.insert(who, Known { building: *building, health: health.now, at: spot.at, called });
        }
        for (_, gone) in self.known.iter().filter(|(who, _)| !now.contains_key(who)) {
            // What was only planned is no loss.
            if gone.building.done > 0.0 && gone.building.kind != kinds::POWER {
                news.push((gone.building.kind, "is lost", gone.building.room, "bad", Some(gone.at)));
            }
        }
        self.known = now;
        let about = (game.number, side);
        let fresh = self.about != about;
        self.about = about;
        if fresh {
            (news, self.lines) = (Vec::new(), Vec::new());
        }
        self.lines.iter_mut().for_each(|line| line.left -= seconds);
        self.lines.retain(|line| line.left > 0.0);
        let mut worst = None;
        for (kind, what, room, mark, at) in news {
            let name = if kind == kinds::POWER && what != "is under attack" {
                ""
            } else {
                kinds::plan(kind).map_or("", |plan| plan.name)
            };
            worst = if worst == Some("bad") { worst } else { Some(mark) };
            self.say(Alert {
                words: [name, what],
                room: uses::name(room, game.litter),
                mark,
                at,
                left: STAYS,
            });
        }
        let power = failure::power(&game, world.tick);
        if self.power.replace(power).is_some_and(|was| was != power) && !fresh && game.stage == 0 {
            let what = match power {
                Power::Failing => "The reactor is failing",
                Power::Gone => "The power is gone",
                Power::Good => "The power is back",
            };
            // What is bad for wardens is good for the brood.
            let good = (power == Power::Good) != (side == BROOD);
            let mark = if good { "good" } else { "bad" };
            let at = (power != Power::Good).then_some(failure::PANEL);
            self.say(Alert {
                words: ["", what],
                room: uses::name(4, game.litter),
                mark,
                at,
                left: STAYS * 1.5,
            });
            worst = Some(mark);
        }
        let mut broken = BTreeMap::new();
        for (who, (it, spot)) in world.view::<(&Incident, &Spot)>().filter(|(_, (it, _))| it.started) {
            // The reactor has words of its own.
            if let Some(what) = Mishap::of(it).filter(|what| *what != Mishap::Reactor) {
                broken.insert(who, (what, it.area, spot.at));
            }
        }
        let was = std::mem::replace(&mut self.broken, broken.clone());
        for (_, (what, room, at)) in broken.iter().filter(|(who, _)| !was.contains_key(who) && !fresh) {
            let says = match what {
                Mishap::Pipe => "A pipe burst",
                Mishap::Door => "A door is jammed",
                Mishap::Machine => "The machine broke down",
                Mishap::Short => "A short circuit",
                Mishap::Reactor => continue,
            };
            // Nobody needs to run for a door or for steam.
            let mark =
                if matches!(what, Mishap::Machine | Mishap::Short) && side != BROOD { "bad" } else { "new" };
            let room = uses::name(*room, game.litter);
            self.say(Alert { words: ["", says], room, mark, at: Some(*at), left: STAYS });
        }
        let study = team_of(world, side).map_or(0, |team| team.study);
        if study != self.study
            && !fresh
            && let Some(new) = studies::study(study)
        {
            self.say(Alert {
                words: ["Now learning", new.name],
                room: "",
                mark: "new",
                at: None,
                left: STAYS,
            });
        }
        self.study = study;
        let wells: Vec<(u32, DVec3)> =
            world.view::<(&Well, &Spot)>().map(|(_, (well, spot))| (well.room, spot.at)).collect();
        let told = team_of(world, side).map_or(0, |team| team.told);
        let new = told & !self.told;
        let more = self.told != 0 && !fresh;
        self.told = told;
        if more && let Some((room, at)) = wells.iter().find(|(room, _)| new & 1 << room != 0) {
            let at = Some(*at);
            self.say(Alert {
                words: ["", "We found ore"],
                room: uses::name(*room, game.litter),
                mark: "good",
                at,
                left: STAYS,
            });
        }
        let scouted = team_of(world, side).map_or([0, 0], |team| [team.found, team.empty]);
        if scouted != self.scouted && !fresh {
            let looked = scouted[1] & !self.scouted[1];
            let (what, room, mark) = if scouted[0] == 0 {
                ("Nobody lives here", looked.trailing_zeros(), "new")
            } else if side == BROOD {
                ("We found their core", scouted[0], "good")
            } else {
                ("We found the heart", scouted[0], "good")
            };
            if scouted[0] != self.scouted[0] || looked != 0 {
                let at = map::home_in(enemy(side), room)
                    .map(|home| DVec3::new(f64::from(home.at[0]), 0.0, f64::from(home.at[1])));
                self.say(Alert {
                    words: ["", what],
                    room: uses::name(room, game.litter),
                    mark,
                    at,
                    left: STAYS * 1.5,
                });
                worst = Some(mark);
            }
        }
        self.scouted = scouted;
        // Both sides hear the torches, and nobody misses when it falls.
        let blast = welds::blast(world).map(|(.., it, _)| it.rests < 6.0);
        if blast != self.blast && !fresh && (blast.is_none() || blast == Some(true)) {
            let what = if blast.is_none() { "The blast door is open" } else { "The blast door is being cut" };
            let mark = if side == BROOD { "bad" } else { "good" };
            let at = map::blast_door().at.wide();
            self.say(Alert {
                words: ["", what],
                room: uses::name(2, game.litter),
                mark,
                at: Some(at),
                left: STAYS * 1.5,
            });
            worst = Some(mark);
        }
        self.blast = blast;
        worst
    }

    fn say(&mut self, alert: Alert) {
        // The same again only starts anew.
        self.lines.retain(|line| line.words != alert.words || line.room != alert.room);
        self.lines.push(alert);
        if self.lines.len() > MOST {
            self.lines.remove(0);
        }
    }
}
