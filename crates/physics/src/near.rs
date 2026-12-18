use crate::{
    Form, Gap, Patch, Placed, Touch,
    gap::{gap, sweep},
    ground::GroundHere,
    space::UPRIGHT,
};
use das_entity::Entity;
use das_math::{DVec3, Quat, Vec3};

/// Bodies keep this far from what they touch, in metres, so that rounding never puts them inside.
pub const SKIN: f32 = 0.004;

/// What is close to a body, in the axes of its place. Made by [`Space::near`](crate::Space::near).
#[derive(Clone, Debug)]
pub struct Near {
    pub(crate) origin: DVec3,
    /// Sorted by id, and positioned relative to `origin`.
    pub(crate) things: Vec<(Entity, Placed)>,
    /// Ground that may be close enough, by the place it belongs to.
    pub(crate) grounds: Vec<(Entity, GroundHere)>,
}

/// Where a body ended up.
#[derive(Clone, Debug, PartialEq)]
pub struct Slid {
    pub at: DVec3,
    /// Without the part that went into walls.
    pub velocity: Vec3,
    /// What it bumped into on the way, and the direction away from each.
    pub bumps: Vec<(Entity, Vec3)>,
}

impl Near {
    pub fn is_empty(&self) -> bool {
        self.things.is_empty() && self.grounds.is_empty()
    }

    /// Each thing with its shape, except for ground, sorted by id and positioned relative to [`origin`](Self::origin).
    pub fn things(&self) -> &[(Entity, Placed)] {
        &self.things
    }

    /// Calls `visit` with each point where a shape rests on ground, and whose ground it is.
    pub fn on_ground(&self, body: &Placed, margin: f32, mut visit: impl FnMut(Entity, Patch)) {
        for (entity, ground) in &self.grounds {
            ground.patches(body, margin, |patch| visit(*entity, patch));
        }
    }

    /// Whether the ground of this place is close.
    pub fn has_ground(&self, place: Entity) -> bool {
        self.grounds.iter().any(|(entity, _)| *entity == place)
    }

    /// The same as [`Self::on_ground`] for the ground of one place only.
    pub fn on_ground_of(&self, place: Entity, body: &Placed, margin: f32, visit: impl FnMut(Patch)) {
        if let Some((_, ground)) = self.grounds.iter().find(|(entity, _)| *entity == place) {
            ground.patches(body, margin, visit);
        }
    }

    /// Calls `visit` where the round ground of a place, such as an asteroid, touches other ground, and whose that is. Each
    /// patch pushes the ground of `place` out.
    pub fn ground_on_ground(&self, place: Entity, margin: f32, mut visit: impl FnMut(Entity, Patch)) {
        let Some((_, own)) = self.grounds.iter().find(|(entity, _)| *entity == place) else { return };
        for (entity, other) in self.grounds.iter().filter(|(entity, _)| *entity != place) {
            // Feelers go out from the smaller one.
            if own.ground.reach() <= other.ground.reach() {
                own.meet(other, margin, |patch| visit(*entity, patch));
            } else {
                other.meet(own, margin, |patch| visit(*entity, patch.flipped()));
            }
        }
    }

    /// Where a moving shape first comes within `margin` of ground.
    pub fn sweep_ground(&self, body: &Placed, way: Vec3, margin: f32) -> Option<Touch> {
        let touches = self.grounds.iter().filter_map(|(_, ground)| ground.sweep(body, way, margin));
        touches.min_by(|a, b| a.part.total_cmp(&b.part))
    }

    /// The point that a [`Touch::point`] is measured from.
    pub fn origin(&self) -> DVec3 {
        self.origin
    }

    fn local(&self, at: DVec3) -> Vec3 {
        (at - self.origin).narrow()
    }

    /// The first thing in the way, stopping [`SKIN`] short of it.
    pub fn sweep(&self, form: Form, turn: Quat, at: DVec3, way: Vec3) -> Option<(Entity, Touch)> {
        self.first(&Placed { form, at: self.local(at), turn }, way)
    }

    fn first(&self, body: &Placed, way: Vec3) -> Option<(Entity, Touch)> {
        let mut best: Option<(Entity, Touch)> = None;
        for (entity, thing) in &self.things {
            // Too far apart to meet, whatever their shapes.
            let reach = body.form.reach() + thing.form.reach() + SKIN + way.length();
            if (thing.at - body.at).length_squared() > reach * reach {
                continue;
            }
            if let Some(touch) = sweep(body, thing, way, SKIN)
                && best.is_none_or(|(_, first)| touch.part < first.part)
            {
                best = Some((*entity, touch));
            }
        }
        for (entity, ground) in &self.grounds {
            // No further than what was hit already.
            let share = best.map_or(1.0, |(_, first)| first.part);
            if let Some(touch) = ground.sweep(body, way * share, SKIN) {
                best = Some((*entity, Touch { part: touch.part * share, ..touch }));
            }
        }
        best
    }

    /// How far a body is from everything here that is within `margin`.
    fn all_gaps(&self, body: Placed, margin: f32) -> impl Iterator<Item = (Entity, Gap)> {
        let things = self.things.iter().map(move |(entity, thing)| (*entity, gap(&body, thing)));
        let things = things.filter(move |(_, gap)| gap.distance <= margin);
        let grounds = self.grounds.iter();
        things.chain(grounds.filter_map(move |(entity, ground)| Some((*entity, ground.gap(&body, margin)?))))
    }

    /// The nearest thing, if it is within `margin`.
    pub fn nearest(&self, form: Form, turn: Quat, at: DVec3, margin: f32) -> Option<(Entity, Gap)> {
        let body = Placed { form, at: self.local(at), turn };
        self.all_gaps(body, margin).min_by(|a, b| a.1.distance.total_cmp(&b.1.distance))
    }

    /// Everything within `margin`, in the order of their ids, and then ground.
    pub fn gaps(&self, form: Form, turn: Quat, at: DVec3, margin: f32) -> Vec<(Entity, Gap)> {
        let body = Placed { form, at: self.local(at), turn };
        self.all_gaps(body, margin).collect()
    }

    /// How far a form is from one of the things here.
    pub fn gap(&self, of: Entity, form: Form, turn: Quat, at: DVec3) -> Option<Gap> {
        let body = Placed { form, at: self.local(at), turn };
        let gaps = self.things.iter().filter(|(entity, _)| *entity == of).map(|(_, thing)| gap(&body, thing));
        let grounds = self.grounds.iter().filter(|(entity, _)| *entity == of);
        let grounds = grounds.filter_map(|(_, ground)| ground.gap(&body, f32::MAX));
        gaps.chain(grounds).min_by(|a, b| a.distance.total_cmp(&b.distance))
    }

    /// True if a form fits here without touching anything.
    pub fn is_free(&self, form: Form, turn: Quat, at: DVec3) -> bool {
        self.nearest(form, turn, at, 0.0).is_none()
    }

    /// Moves a body for some seconds. It slides along what it bumps into, and is first pushed out of
    /// anything it is stuck in.
    pub fn slide(&self, form: Form, turn: Quat, at: DVec3, velocity: Vec3, seconds: f32) -> Slid {
        let mut body = Placed { form, at: self.local(at), turn };
        let mut bumps: Vec<(Entity, Vec3)> = Vec::new();
        self.free(&mut body, &mut bumps);
        let mut left = seconds;
        // Every wall counts for the rest of this step, or a corner would send it back and forth.
        let mut now = along_all(velocity, velocity, &bumps);
        for _ in 0..8 {
            let way = now * left;
            if way.length_squared() < 1e-12 {
                break;
            }
            let Some((entity, touch)) = self.first(&body, way) else {
                body.at += way;
                break;
            };
            body.at += way * touch.part;
            left *= 1.0 - touch.part;
            #[cfg(fault = "corners_forget_a_wall")]
            bumps.clear();
            bumps.push((entity, touch.normal));
            now = along_all(velocity, now, &bumps);
        }
        Slid { at: self.origin + body.at.wide(), velocity: now, bumps }
    }

    /// Out of whatever it is stuck in, the deepest first.
    fn free(&self, body: &mut Placed, bumps: &mut Vec<(Entity, Vec3)>) {
        for _ in 0..8 {
            let mut worst: Option<(Entity, Gap)> = None;
            for (entity, gap) in self.all_gaps(*body, SKIN * 0.5) {
                if gap.distance < SKIN * 0.5 && worst.is_none_or(|(_, worst)| gap.distance < worst.distance) {
                    worst = Some((entity, gap));
                }
            }
            let Some((entity, gap)) = worst else { return };
            body.at += gap.normal * (SKIN - gap.distance);
            if gap.distance < 0.0 {
                bumps.push((entity, gap.normal));
            }
        }
    }
}

/// What is left of a velocity after taking out everything that goes into a wall. Along the crease between
/// two walls, and nothing if a third one closes it.
fn along_all(wanted: Vec3, now: Vec3, walls: &[(Entity, Vec3)]) -> Vec3 {
    let blocked = |way: Vec3| walls.iter().find(|(_, wall)| way.dot(*wall) < -1e-4 * way.length());
    if blocked(now).is_none() {
        return now;
    }
    // Start from what was wanted, so that the order of the walls matters less.
    for (_, wall) in walls {
        let way = wanted - *wall * wanted.dot(*wall).min(0.0);
        if blocked(way).is_none() {
            return way;
        }
    }
    let mut best = Vec3::ZERO;
    for (i, (_, one)) in walls.iter().enumerate() {
        for (_, two) in &walls[..i] {
            let Some(crease) = one.cross(*two).direction() else { continue };
            let way = crease * wanted.dot(crease);
            if way.length_squared() > best.length_squared() && blocked(way).is_none() {
                best = way;
            }
        }
    }
    best
}

impl Default for Near {
    fn default() -> Self {
        Self { origin: DVec3::ZERO, things: Vec::new(), grounds: Vec::new() }
    }
}

impl Near {
    /// For bodies that look the same from every side, such as a ball.
    pub fn slide_ball(&self, radius: f32, at: DVec3, velocity: Vec3, seconds: f32) -> Slid {
        self.slide(Form::ball(radius), UPRIGHT, at, velocity, seconds)
    }
}
