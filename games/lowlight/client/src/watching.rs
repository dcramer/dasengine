//! Whoever is dead looks over the shoulder of somebody on their side until they return. A click goes on to the next one.

use crate::LowlightView;
use das_cameras::Follow;
use das_client::Session;
use das_combat::Health;
use das_entity::{Entity, World};
use das_math::Vec3;
use das_movement::{Legs, Walker, eyes_after};
use das_place::Spot;
use lowlight_shared::{Lowlight, Player, side_of};

/// Seconds that somebody looks at the place where they fell.
const AFTER: f32 = 2.8;

#[derive(Default)]
pub struct Watching {
    who: Option<Entity>,
    follow: Follow,
    /// Even while alive, for tools: `watch 3` in the page's console, and `watch 0` ends it.
    asked: u32,
}

/// The living of one's own side, in the same order for as long as they live.
fn others(world: &World, me: Entity) -> Vec<Entity> {
    let side = side_of(world, me);
    let all = world.view::<(&Player, &Health, &Legs)>();
    let mut all: Vec<Entity> =
        all.map(|(who, _)| who).filter(|who| *who != me && side_of(world, *who) == side).collect();
    all.sort();
    all
}

fn eyes(session: &Session<Lowlight>, who: Entity, now: f64) -> Option<Spot> {
    let (world, body) = (&session.world, session.shown(who, now)?);
    Some(eyes_after(
        &body,
        &world.get_or_default::<Walker>(who),
        &world.get_or_default::<Legs>(who),
        0.0,
        0.0,
    ))
}

impl Watching {
    pub fn asked(asked: u32) -> Self {
        Self { asked, ..Self::default() }
    }

    pub fn next(&mut self, world: &World, me: Entity) {
        let all = others(world, me);
        let now = self.who.and_then(|who| all.iter().position(|other| *other == who));
        self.who = all.get(now.map_or(0, |now| (now + 1) % all.len().max(1))).copied();
        self.follow.cut();
    }

    pub fn who(&self) -> Option<Entity> {
        self.who
    }

    pub fn eye(&self, session: &Session<Lowlight>, now: f64) -> Option<Spot> {
        let who = self.who?;
        Some(self.follow.spot(&session.world, &eyes(session, who, now)?, who))
    }
}

impl LowlightView {
    /// Once for each picture, before it is drawn.
    pub(crate) fn watch(&mut self, session: &Session<Lowlight>, now: f64, seconds: f32) {
        let (world, me) = (&session.world, session.me);
        let waits =
            self.begun && self.gone > AFTER && !world.has::<Health>(me) && !crate::oversees(world, me);
        if !waits && self.watching.asked == 0 {
            self.watching.who = None;
            return;
        }
        if self.watching.who.is_none_or(|who| !world.has::<Health>(who) || !world.has::<Legs>(who)) {
            // Whoever is closest to where we were, because we know what goes on there.
            let from = self.last_eye.map(|eye| eye.at).unwrap_or_default();
            let far = |who: &Entity| world.get_or_default::<Spot>(*who).at.distance(from);
            let all = others(world, me);
            self.watching.who = match self.watching.asked {
                0 => all.into_iter().min_by(|a, b| far(a).total_cmp(&far(b))),
                n => all.get((n as usize - 1) % all.len().max(1)).copied(),
            };
            self.watching.follow =
                Follow { offset: Vec3::new(0.55, 0.3, 2.3), late: 0.12, swaps: true, ..Follow::default() };
        }
        let Some((who, eyes)) = self.watching.who.and_then(|who| Some((who, eyes(session, who, now)?)))
        else {
            return;
        };
        self.watching.follow.step(world, &eyes, who, seconds);
    }
}
