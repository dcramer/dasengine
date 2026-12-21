use crate::{
    Legs, STEEPEST_LOOK, Walker, Wish,
    ride::{height_with_rider, rider_of},
    step_across, way_on,
};
use das_entity::{Entity, World, ask_all};
use das_math::{DVec3, Quat, Vec3, cos, mixed};
use das_physics::{Form, Near, SKIN, Space, What, layer, water_flow, water_over};
use das_place::{Spot, gravity_at};

/// A jump still works this many seconds after walking off an edge. People press late.
const LATE_JUMP: f32 = 0.1;
/// Weaker pull than this counts as none, in metres per second squared.
const FLOATING: f32 = 0.2;
/// How far a clinging creature reaches for a surface, in metres.
const CLING_REACH: f32 = 0.25;
/// Two bodies in one place push each other away, this many metres a second for each metre they overlap, and at
/// most this fast. It is soft, so that a crowd still gets through a door.
const SHOVE: f32 = 10.0;
const HARDEST_SHOVE: f32 = 3.5;

/// The part of a body that has to be under water before it swims, and the part that is when it lies still in it.
const SWIMS: f32 = 0.72;
pub const AFLOAT: f32 = 0.86;
/// The part of its speed that water takes from a body, for each second.
const WATER_HOLDS: f32 = 3.5;

/// The part of a body that is under water, from 0 to 1.
pub fn wet(world: &World, who: Entity) -> f32 {
    let Some((spot, walker, legs)) = parts(world, who) else { return 0.0 };
    let half = legs.height_at(walker.crouch) / 2.0;
    wet_part(world, &spot, spot.at + (spot.turn.up() * half).wide(), half)
}

fn wet_part(world: &World, spot: &Spot, middle: DVec3, half: f32) -> f32 {
    #[cfg(fault = "water_is_only_paint")]
    return 0.0;
    #[cfg(not(fault = "water_is_only_paint"))]
    water_over(world, spot.place, middle).map_or(0.0, |over| (0.5 + over / (half * 2.0)).clamp(0.0, 1.0))
}

/// A body while it moves. Works with its middle, because that stays put when the body turns.
struct Body<'a> {
    near: &'a Near,
    legs: Legs,
    form: Form,
    half: f32,
    middle: DVec3,
    turn: Quat,
    walker: Walker,
    seconds: f32,
    /// The part of it that is under water.
    wet: f32,
}

/// Moves one body by one tick. Does nothing if it has no [`Walker`] and [`Legs`].
pub fn walk(world: &mut World, who: Entity, wish: &Wish, seconds: f32) {
    let space = world.derived::<Space>();
    if let Some(moved) = step(world, &space, who, wish, seconds) {
        put(world, who, moved);
    }
}

/// Moves many bodies by one tick, on several cores. Each sees the others where they were before, so the order makes no
/// difference. Nobody may be in the list twice.
pub fn walk_all(world: &mut World, wishes: &[(Entity, Wish)], seconds: f32) {
    let space = world.derived::<Space>();
    let moved = ask_all(wishes, |(who, wish)| step(world, &space, *who, wish, seconds));
    for ((who, _), moved) in wishes.iter().zip(moved) {
        if let Some(moved) = moved {
            put(world, *who, moved);
        }
    }
}

fn put(world: &mut World, who: Entity, (spot, walker): (Spot, Walker)) {
    if let Some(mut slot) = world.get_mut::<Spot>(who) {
        *slot = spot;
    }
    if let Some(mut slot) = world.get_mut::<Walker>(who) {
        *slot = walker;
    }
}

/// Where a body is after one tick, and how it moves on.
fn step(world: &World, space: &Space, who: Entity, wish: &Wish, seconds: f32) -> Option<(Spot, Walker)> {
    let (mut spot, walker, legs) = parts(world, who)?;
    let gravity = gravity_at(world, spot.place, spot.at);
    let height = legs.height_at(walker.crouch);
    let middle = spot.at + (spot.turn.up() * (height / 2.0)).wide();
    // Everything that could matter in this tick, looked up once.
    let reach = height / 2.0 + legs.step + CLING_REACH + (walker.velocity.length() + 12.0) * seconds + 0.2;
    let around = Spot { at: middle, ..spot };
    let near = space.near(world, &around, reach, What::layers(layer::SOLID).but(who));
    let form = Form::capsule(legs.radius, height);
    let wet = wet_part(world, &spot, middle, height / 2.0);
    let half = height / 2.0;
    let mut body = Body { near: &near, legs, form, half, middle, turn: spot.turn, walker, seconds, wet };
    body.look(wish);
    let climbs = legs.clings && (wish.climb || cfg!(fault = "walls_pull_you_up"));
    body.crouch(wish.crouch && !climbs);
    if climbs && body.cling(wish, gravity) {
        // It holds on by itself.
    } else if gravity.length() < FLOATING {
        body.float(wish);
    } else if wet > SWIMS && legs.swim > 0.0 {
        body.swim(wish, gravity, water_flow(world, spot.place, middle));
    } else {
        body.stand(wish, gravity);
    }
    #[cfg(not(fault = "bodies_share_a_place"))]
    body.make_room(world, space, who, spot.place);
    let Body { middle, turn, mut walker, half, .. } = body;
    spot.at = middle - (turn.up() * half).wide();
    spot.turn = turn;
    step_across(world, who, &mut spot, &mut walker);
    Some((spot, walker))
}

fn parts(world: &World, who: Entity) -> Option<(Spot, Walker, Legs)> {
    let mut legs = *world.get::<Legs>(who)?;
    legs.height = height_with_rider(world, who, legs.height);
    Some((*world.get::<Spot>(who)?, *world.get::<Walker>(who)?, legs))
}

impl Body<'_> {
    /// Away from other bodies in the same place. The heavier one gives way less. Never through a wall.
    fn make_room(&mut self, world: &World, space: &Space, who: Entity, place: Entity) {
        let up = self.turn.up();
        let around = Spot { at: self.middle, turn: self.turn, place };
        let reach = self.half.max(self.legs.radius) + 12.0 * world.ahead as f32 * self.seconds;
        let others = space.near(world, &around, reach, What::layers(layer::BODY).but(who));
        // Whoever sits on us is not in our way.
        let rider = rider_of(world, who);
        let mut shove = Vec3::ZERO;
        // A browser knows where others were a moment ago, and works out where they are by now.
        let ahead = world.ahead as f32 * self.seconds;
        for (other, _) in others.gaps(self.form, self.turn, self.middle, 12.0 * ahead) {
            let Some(theirs) = world.get::<Spot>(other).filter(|_| rider != Some(other)) else { continue };
            let moved = world.get::<Walker>(other).map_or(Vec3::ZERO, |walker| walker.velocity * ahead);
            let gap = others.gap(other, self.form, self.turn, self.middle - moved.wide());
            let Some(gap) = gap.filter(|gap| gap.distance < 0.0) else { continue };
            // On someone's head the way out is to the side as well. In exactly one place each takes another way.
            let apart = ((self.middle - theirs.at).narrow() - moved).along_plane(up);
            let way = if apart.length() > 0.02 {
                apart
            } else {
                // Both know the same way for the two of them, and take opposite ends of it. With one way for all, a crowd
                // would only queue up along it.
                let (first, second) = (who.min(other), who.max(other));
                let part = (mixed(first.to_bits(), second.to_bits()) >> 48) as f32 / 65_536.0;
                let part = if cfg!(fault = "a_crowd_queues_up") { 0.0 } else { part };
                let flat = Vec3::X.along_plane(up);
                let flat = if flat.length() > 0.3 { flat } else { Vec3::Z.along_plane(up) };
                let way = Quat::around(up, part * std::f32::consts::TAU).turn(flat);
                if who == first { way } else { -way }
            };
            let weight = |radius: f32| radius * radius;
            let mine = weight(self.legs.radius);
            let their = weight(world.get::<Legs>(other).map_or(0.35, |legs| legs.radius));
            shove += way.direction_or(Vec3::ZERO) * (-gap.distance * SHOVE * 2.0 * their / (mine + their));
        }
        if shove != Vec3::ZERO {
            let shove = shove.shortened_to(HARDEST_SHOVE);
            self.middle = self.near.slide(self.form, self.turn, self.middle, shove, self.seconds).at;
        }
    }

    fn look(&mut self, wish: &Wish) {
        let left = Quat::around(Vec3::Y, wish.look_left.clamp(-3.0, 3.0));
        self.turn = (self.turn * left).normalized();
        let pitch = self.walker.pitch + wish.look_up.clamp(-3.0, 3.0);
        self.walker.pitch = pitch.clamp(-STEEPEST_LOOK, STEEPEST_LOOK);
    }

    /// The feet stay where they are. Standing up waits until there is room.
    fn crouch(&mut self, low: bool) {
        let step = self.seconds / 0.15;
        let crouch = (self.walker.crouch + if low { step } else { -step }).clamp(0.0, 1.0);
        let crouch = if crouch < 1e-4 { 0.0 } else { crouch };
        let height = self.legs.height_at(crouch);
        let half = height / 2.0;
        if half == self.half {
            return;
        }
        let form = Form::capsule(self.legs.radius, height);
        let middle = self.middle + (self.turn.up() * (half - self.half)).wide();
        if half < self.half || self.near.is_free(form, self.turn, middle) {
            (self.form, self.half, self.middle, self.walker.crouch) = (form, half, middle, crouch);
        }
    }

    /// Turns the body until `up` is up for it, but not all at once.
    fn right_itself(&mut self, up: Vec3) {
        let whole = Quat::between(self.turn.up(), up);
        let angle = whole.angle_to(Quat::NONE);
        let most = self.legs.righting * self.seconds;
        let part = if angle > most { most / angle } else { 1.0 };
        if angle < 1e-3 {
            self.turn = (whole * self.turn).normalized();
        } else {
            self.tilt((Quat::NONE.blend(whole, part) * self.turn).normalized());
        }
    }

    /// Turns the body, but not into something. In a tight spot it stays as it is until there is room.
    fn tilt(&mut self, turn: Quat) {
        let deep = |turn: Quat| {
            self.near.nearest(self.form, turn, self.middle, 0.0).map_or(0.0, |(_, gap)| gap.distance)
        };
        if deep(turn) >= deep(self.turn).min(-0.03) {
            self.turn = turn;
        }
    }

    fn speed(&self, wish: &Wish) -> f32 {
        let (low, legs) = (self.walker.crouch, &self.legs);
        let fast = if wish.run && wish.ahead > 0.0 { legs.run } else { legs.walk };
        // Whoever wades is slow.
        (fast + (legs.creep - fast) * low) * (1.0 - 0.6 * self.wet)
    }

    /// Where the wish points for this body, no longer than 1.
    fn wanted(&self, wish: &Wish) -> Vec3 {
        self.turn.turn(Vec3::new(wish.right, 0.0, -wish.ahead)).shortened_to(1.0)
    }

    fn slide(&mut self) -> Vec<(Entity, Vec3)> {
        let slid = self.near.slide(self.form, self.turn, self.middle, self.walker.velocity, self.seconds);
        (self.middle, self.walker.velocity) = (slid.at, slid.velocity);
        slid.bumps
    }

    /// What is below, if it can be stood on: how far down, which way it faces, and the point it is at.
    fn ground(&self, up: Vec3, depth: f32) -> Option<(f32, Vec3, DVec3)> {
        let (_, touch) = self.near.sweep(self.form, self.turn, self.middle, up * -depth)?;
        let down = touch.part * depth;
        if touch.normal.dot(up) >= self.steepest() {
            return Some((down, touch.normal, self.near.origin() + touch.point.wide()));
        }
        // The round end of a body meets the edge of a step at an angle. What counts is what is behind the
        // edge, so look straight down there.
        let behind = touch.normal.along_plane(up).direction()? * -0.03;
        let point = self.near.origin() + (touch.point + behind + up * 0.1).wide();
        let (_, step) = self.near.sweep(Form::POINT, Quat::NONE, point, up * -0.15)?;
        (step.normal.dot(up) >= self.steepest()).then_some((
            down,
            step.normal,
            self.near.origin() + step.point.wide(),
        ))
    }

    fn steepest(&self) -> f32 {
        cos(self.legs.steepest.to_radians())
    }

    fn stand(&mut self, wish: &Wish, gravity: Vec3) {
        let up = (-gravity).direction_or(Vec3::Y);
        self.right_itself(up);
        let stood = self.walker.air_time == 0.0 && self.walker.surface != Vec3::ZERO;
        let rising = self.walker.velocity.dot(up);
        // On the ground it follows slopes and steps down. In the air it only lands.
        let depth = if stood { self.legs.step } else { SKIN * 2.0 };
        let ground = if stood || rising <= 0.01 { self.ground(up, depth) } else { None };
        let speed = self.speed(wish);
        let wanted = self.wanted(wish).along_plane(up).shortened_to(1.0) * speed;
        let mut velocity = self.walker.velocity;
        if let Some((_, surface, _)) = ground {
            // Along the slope, at the same speed as on the flat.
            let level = wanted.length();
            let along =
                (wanted - up * (wanted.dot(surface) / surface.dot(up))).direction_or(Vec3::ZERO) * level;
            velocity = velocity.along_plane(surface);
            velocity += (along - velocity).shortened_to(self.grips(velocity, along) * self.seconds);
        } else {
            let level = velocity.along_plane(up);
            // Pushing in the air steers, but never brakes what is already fast.
            let fast = level.length().max(speed);
            let level = if wanted == Vec3::ZERO {
                level
            } else {
                (level + (wanted - level).shortened_to(self.legs.air_grip * self.seconds)).shortened_to(fast)
            };
            velocity = level + up * rising + gravity * self.seconds;
        }
        let jumps = wish.jump
            && (ground.is_some() || self.walker.air_time < LATE_JUMP)
            && self.walker.letting_go <= 0.0;
        self.walker.letting_go = (self.walker.letting_go - self.seconds).max(0.0);
        if jumps {
            velocity = velocity.along_plane(up) + up * self.legs.jump;
            // One press is one jump, even while still close to the ground.
            self.walker.letting_go = 0.25;
        } else if wish.rise > 0.0 && self.legs.thrust > 0.0 {
            velocity += up * (self.legs.thrust * wish.rise.min(1.0) * self.seconds);
        }
        self.walker.velocity = velocity;
        let stands = ground.filter(|_| !jumps);
        let before = (self.middle, velocity);
        let bumps = self.slide();
        let blocked = |way: &(Entity, Vec3)| way.1.dot(up).abs() < self.steepest();
        if stands.is_some() && bumps.iter().any(blocked) {
            self.step_up(up, before);
        }
        // Stay on the ground when it falls away, down a slope or a step.
        let landed = match stands {
            Some(_) => self.ground(up, self.legs.step),
            None if !jumps && self.walker.velocity.dot(up) <= 0.01 => self.ground(up, SKIN * 2.0),
            None => None,
        };
        if let Some((down, surface, _)) = landed {
            self.middle -= (up * down).wide();
            self.walker.velocity = self.walker.velocity.along_plane(surface);
            (self.walker.surface, self.walker.air_time) = (surface, 0.0);
        } else {
            self.walker.surface = Vec3::ZERO;
            self.walker.air_time = (self.walker.air_time + self.seconds).min(60.0);
        }
    }

    /// Something was in the way. Tries the same again from one step higher, and keeps that if it got further.
    fn step_up(&mut self, up: Vec3, (start, velocity): (DVec3, Vec3)) {
        let done = (self.middle, self.walker.velocity);
        let step = self.legs.step;
        let free =
            self.near.sweep(self.form, self.turn, start, up * step).map_or(1.0, |(_, touch)| touch.part);
        self.middle = start + (up * (step * free)).wide();
        self.walker.velocity = velocity.along_plane(up);
        self.slide();
        let far = |at: DVec3| (at - start).narrow().along_plane(up).length();
        match self.ground(up, step * free + SKIN * 2.0) {
            // A round body rides up on edges, so the step itself must be low enough, not only the body.
            Some((down, _, point))
                if far(self.middle) > far(done.0) + 1e-4
                    && (point - start).narrow().dot(up) + self.half <= step + 0.01 =>
            {
                self.middle -= (up * down).wide();
            }
            _ => (self.middle, self.walker.velocity) = done,
        }
    }

    /// How fast the speed may change. Whoever came in quicker than they can run, and wants to go on that way, slides.
    fn grips(&self, velocity: Vec3, wanted: Vec3) -> f32 {
        let (now, most) = (velocity.length(), wanted.length());
        let goes_on = velocity.dot(wanted) > now * most * 0.7;
        let skids = self.legs.skids > 0.0 && most > 0.1 && now > most * 1.02 && goes_on;
        if skids && !cfg!(fault = "a_leap_ends_where_it_lands") { self.legs.skids } else { self.legs.grip }
    }

    /// Holds on to whatever is near: floor, wall or ceiling. False if there is nothing.
    fn cling(&mut self, wish: &Wish, gravity: Vec3) -> bool {
        self.walker.letting_go = (self.walker.letting_go - self.seconds).max(0.0);
        if self.walker.letting_go > 0.0 {
            return false;
        }
        let held = self.walker.surface;
        let Some(surface) = self.surface(wish, held) else {
            return false;
        };
        // Only for drawing does the body lie on the wall. Its eyes stay upright.
        self.right_itself((-gravity).direction_or(self.turn.up()));
        #[cfg(fault = "walls_turn_the_view")]
        self.right_itself(surface);
        let wanted = self.way_on(wish, surface) * self.speed(wish);
        let velocity = self.walker.velocity.along_plane(surface);
        let grips = self.grips(velocity, wanted);
        self.walker.velocity = velocity + (wanted - velocity).shortened_to(grips * self.seconds);
        if wish.jump {
            // Off the surface and where it looks.
            let ahead = (self.turn * Quat::around(Vec3::X, self.walker.pitch)).forward();
            let away = (surface + ahead * 1.2).direction_or(surface);
            let up = (-gravity).direction_or(surface);
            let most = self.walker.velocity.length().max(self.speed(wish) * 1.4);
            self.walker.velocity += away * self.legs.jump + up * (self.legs.jump * 0.25);
            // Or somebody who keeps hopping would get faster and faster.
            self.walker.velocity = self.walker.velocity.shortened_to(most);
            (self.walker.surface, self.walker.letting_go, self.walker.air_time) =
                (Vec3::ZERO, 0.2, LATE_JUMP);
            self.slide();
            return true;
        }
        self.slide();
        // Reach for the surface again, or it would fly off every edge.
        if let Some((_, touch)) =
            self.near.sweep(self.form, self.turn, self.middle, surface * -(CLING_REACH + SKIN))
        {
            self.middle -= (surface * ((CLING_REACH + SKIN) * touch.part)).wide();
        }
        (self.walker.surface, self.walker.air_time) = (surface, 0.0);
        true
    }

    fn way_on(&self, wish: &Wish, surface: Vec3) -> Vec3 {
        way_on(self.turn, self.walker.pitch, surface, wish.right, wish.ahead)
    }

    /// The surface to hold on to: the one it walks into, or else the one it is on.
    fn surface(&self, wish: &Wish, held: Vec3) -> Option<Vec3> {
        let gaps = self.near.gaps(self.form, self.turn, self.middle, CLING_REACH);
        let toward = if held == Vec3::ZERO { self.turn.up() } else { held };
        let wanted = self.way_on(wish, toward).direction();
        let ahead = gaps.iter().filter(|(_, gap)| gap.distance < SKIN * 3.0).filter_map(|(_, gap)| {
            let into = -wanted?.dot(gap.normal);
            // In a corner it stays where it is, if it would come right back.
            let returns = self.way_on(wish, gap.normal).dot(toward) < -0.5;
            (into > 0.5 && !returns).then_some((into, gap.normal))
        });
        if let Some((_, wall)) = ahead.max_by(|a, b| a.0.total_cmp(&b.0)) {
            return Some(wall);
        }
        if held == Vec3::ZERO {
            // Just arrived: whatever is closest.
            return gaps
                .iter()
                .min_by(|a, b| a.1.distance.total_cmp(&b.1.distance))
                .map(|(_, gap)| gap.normal);
        }
        #[cfg(fault = "climbers_forget_their_wall")]
        let held = Vec3::Y;
        // Around an outer edge the direction to the nearest point turns smoothly by itself.
        gaps.iter().map(|(_, gap)| gap.normal).max_by(|a, b| a.dot(held).total_cmp(&b.dot(held)))
    }

    /// Nothing pulls. Without thrust it drifts on.
    /// In water it goes where it looks. Without a wish it comes up until its head is out.
    fn swim(&mut self, wish: &Wish, gravity: Vec3, flow: Vec3) {
        let up = (-gravity).direction_or(Vec3::Y);
        self.right_itself(up);
        #[cfg(fault = "rivers_stand_still")]
        let flow = flow * 0.0;
        let legs = self.legs;
        let look = self.turn * Quat::around(Vec3::X, self.walker.pitch);
        let push = look.turn(Vec3::new(wish.right, 0.0, -wish.ahead));
        let rise = wish.rise + if wish.jump { 1.0 } else { 0.0 } - if wish.crouch { 1.0 } else { 0.0 };
        let mut push = (push + up * rise.clamp(-1.0, 1.0)).shortened_to(1.0);
        // Nobody swims out of the water into the air.
        let over = push.dot(up);
        if self.wet < AFLOAT && over > 0.0 {
            push -= up * over;
        }
        let speed = legs.swim * if wish.run { 1.4 } else { 1.0 };
        let mut wanted = push * speed;
        if push.dot(up).abs() < 0.1 {
            wanted += up * ((self.wet - AFLOAT) * 5.0).clamp(-1.0, 0.8);
        }
        let share = WATER_HOLDS * self.seconds / (1.0 + WATER_HOLDS * self.seconds);
        // Swimming is through the water, wherever that goes.
        self.walker.velocity += (flow + wanted - self.walker.velocity) * share;
        // At the surface it stops, or it would jump out like a dolphin.
        let rising = self.walker.velocity.dot(up);
        if self.wet < AFLOAT && rising > 0.0 {
            self.walker.velocity -= up * (rising * (12.0 * self.seconds).min(1.0));
        }
        // Out of it, where there is something to hold on to.
        let edge = |(_, gap): &(Entity, das_physics::Gap)| gap.normal.dot(up).abs() < 0.8;
        // Hard enough to stand on what is a bit higher than the water.
        let high = self.wet * self.half * 2.0 + legs.step + 0.25;
        let pull = (2.0 * gravity.length() * high).sqrt();
        let climbs = wish.jump && self.wet < 0.97 && self.walker.letting_go <= 0.0;
        self.walker.letting_go = (self.walker.letting_go - self.seconds).max(0.0);
        if climbs && self.near.gaps(self.form, self.turn, self.middle, 0.3).iter().any(edge) {
            self.walker.velocity = self.walker.velocity.along_plane(up) + up * pull;
            self.walker.letting_go = 0.4;
        }
        // There is nothing to jump from.
        (self.walker.surface, self.walker.air_time) = (Vec3::ZERO, LATE_JUMP);
        self.slide();
    }

    fn float(&mut self, wish: &Wish) {
        self.tilt((self.turn * Quat::around(Vec3::Z, wish.roll.clamp(-0.2, 0.2))).normalized());
        let look = self.turn * Quat::around(Vec3::X, self.walker.pitch);
        let push = look.turn(Vec3::new(wish.right, wish.rise, -wish.ahead)).shortened_to(1.0);
        self.walker.velocity += push * (self.legs.thrust * self.seconds);
        self.walker.velocity = self.walker.velocity.shortened_to(self.legs.run * 4.0);
        self.walker.surface = Vec3::ZERO;
        self.walker.air_time = (self.walker.air_time + self.seconds).min(60.0);
        self.slide();
    }
}
