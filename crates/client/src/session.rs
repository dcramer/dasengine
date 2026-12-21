use crate::smooth::{Clock, Track};
use das_entity::{Component, ComponentId, Entity, Reader, World};
use das_game::{Game, new_world, read_input, seconds_per_tick, write_input};
use das_math::{DVec3, Quat, Vec3, exp};
use das_net::{Announcement, FromPlayer, Key, MOST_INPUTS, OwnedBy, Receiver, ToPlayer, protocol};
use das_place::{Place, Spot, between, move_places, seen_from};
use std::collections::{BTreeMap, VecDeque};

/// Ticks between two packets about the same thing, when it is near.
const USUAL_INTERVAL: f64 = 3.0;
/// Inputs further ahead than this mean the server is not answering. Better to stop than to run away.
const MOST_AHEAD: usize = 90;
/// Seconds in which a wrong guess is smoothed away.
const SMOOTH_OVER: f32 = 0.1;
/// Larger errors are shown at once, because sliding that far looks worse.
const JUMP: f32 = 3.0;

/// Metres. Less than this is smoothed away before anybody sees it.
pub const FELT: f32 = 0.05;

/// How often the guess at our own movement was wrong.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corrections {
    /// Those that were wrong by more than [`FELT`], which a player may feel.
    pub felt: u32,
    pub checked: u32,
    /// Off by more than a millimetre.
    pub wrong: u32,
    /// The largest error so far, in metres.
    pub worst: f32,
}

/// An input that the server has yet to use. The bytes are kept, because writing the same input twice need not
/// give the same bytes, and both sides must act on the same ones.
struct Sent<I> {
    number: u32,
    input: I,
    bytes: Vec<u8>,
}

/// How far something is drawn from where it is.
#[derive(Clone, Copy, Debug)]
struct Slip {
    at: DVec3,
    turn: Quat,
}

/// One player's connection to a running world.
pub struct Session<G: Game> {
    /// The newest we know of everything. Our own things are ahead of it, by our guess.
    pub world: World,
    pub me: Entity,
    pub refused: Option<String>,
    /// The server stops, and will be back.
    pub back_soon: bool,
    /// The server has another version of the game than we.
    pub outdated: bool,
    /// We asked the server to delete everything about us, and it has.
    pub forgotten: bool,
    /// Whoever opens the page with `?with=` and this comes to the same world. Empty if there is only one.
    pub invitation: String,
    /// The server to connect to, if it is not the one that the page came from.
    pub server: Option<String>,
    /// Our ship has gone to the world of that server, so connect to it now.
    pub moving: bool,
    pub corrections: Corrections,
    /// A camera in nobody's eyes, while there is one. A game then hides what only its player sees, such as their hands.
    pub film: Option<crate::Film>,
    /// The camera of the picture that is being put together, so that whoever asks twice gets the same answer.
    pub(crate) taken_from: std::cell::Cell<Option<crate::Camera>>,
    /// Says who we are, so that the server knows us at the next visit.
    pub key: Key,
    receiver: Receiver,
    clock: Clock,
    /// Sent, but not yet used by the server.
    inputs: VecDeque<Sent<G::Input>>,
    next_input: u32,
    /// The server's own values for what we guess, to go back to before each correction.
    truth: Vec<(Entity, ComponentId, Vec<u8>)>,
    tracks: BTreeMap<Entity, Track>,
    /// What corrections moved, still being smoothed away.
    slips: BTreeMap<Entity, Slip>,
    before: Option<Spot>,
    /// Announced by the server, to be shown when everything else from that tick is. What names us is shown at once.
    coming: VecDeque<(f64, Announcement)>,
    /// What happens in this picture.
    happening: Vec<Announcement>,
    /// Our time at the last picture, in ticks.
    pictured: f64,
    /// Our time at the last input, in ticks. It runs a little fast or slow to suit the server.
    /// When inputs were last sent.
    spoke: f64,
    input_time: f64,
    pace: f64,
}

impl<G: Game> Default for Session<G> {
    fn default() -> Self {
        Self::new()
    }
}

impl<G: Game> Session<G> {
    /// The same person, who joins again after the connection was lost.
    pub fn again(&self) -> Self {
        // A guest has nothing else that says which world they were in.
        let invitation = self.invitation.clone();
        let server = self.server.clone();
        Self { key: self.key, back_soon: self.back_soon, invitation, server, ..Self::new() }
    }

    pub fn new() -> Self {
        Self {
            world: new_world::<G>(),
            me: Entity::NONE,
            refused: None,
            back_soon: false,
            outdated: false,
            forgotten: false,
            invitation: String::new(),
            server: None,
            moving: false,
            corrections: Corrections::default(),
            film: None,
            taken_from: Default::default(),
            key: Key::default(),
            receiver: Receiver::new(),
            clock: Clock::default(),
            inputs: VecDeque::new(),
            next_input: 1,
            truth: Vec::new(),
            tracks: BTreeMap::new(),
            slips: BTreeMap::new(),
            before: None,
            coming: VecDeque::new(),
            happening: Vec::new(),
            pictured: 0.0,
            input_time: 0.0,
            spoke: 0.0,
            pace: 1.0,
        }
    }

    pub fn hello(&self) -> Vec<u8> {
        FromPlayer::Hello { protocol: protocol(&self.world), key: self.key }.to_bytes()
    }

    fn ticks(seconds: f64) -> f64 {
        seconds * f64::from(G::TICKS_PER_SECOND)
    }

    /// Reads one message. `now` is any clock in seconds that only goes forward. Returns an answer to send.
    pub fn receive(&mut self, message: &[u8], now: f64) -> Result<Option<Vec<u8>>, String> {
        match ToPlayer::from_bytes(message)? {
            ToPlayer::Welcome { player, start, .. } => {
                // The first time, or after the server went back in time. Everything we knew is void, except
                // how far the numbers of packets and inputs have come.
                let mut receiver = std::mem::take(&mut self.receiver);
                receiver.restart(start);
                *self = Self {
                    me: player,
                    receiver,
                    next_input: self.next_input,
                    corrections: self.corrections,
                    key: self.key,
                    invitation: std::mem::take(&mut self.invitation),
                    server: self.server.take(),
                    input_time: Self::ticks(now),
                    pictured: Self::ticks(now),
                    ..Self::new()
                };
                Ok(None)
            }
            ToPlayer::Update(bytes) => {
                self.update(&bytes, Self::ticks(now))?;
                Ok(Some(self.receiver.got().to_bytes()))
            }
            ToPlayer::Event(bytes) => {
                let mut reader = Reader::new(&bytes);
                while reader.left() > 0 {
                    let (tick, news) = Announcement::read(&mut reader, &self.world)?;
                    self.coming.push_back((f64::from(tick), news));
                }
                Ok(None)
            }
            ToPlayer::Refused(why) => {
                self.refused = Some(why);
                Ok(None)
            }
            ToPlayer::BackSoon => {
                self.back_soon = true;
                Ok(None)
            }
            ToPlayer::Invitation(letters) => {
                self.invitation = letters;
                Ok(None)
            }
            ToPlayer::Elsewhere { address, ticket } => {
                (self.server, self.invitation, self.moving) = (Some(address), ticket, true);
                Ok(None)
            }
            ToPlayer::Forgotten => {
                self.forgotten = true;
                self.refused = Some("Everything that was kept about you is deleted. Reload the page to start as somebody new.".to_owned());
                Ok(None)
            }
            ToPlayer::Outdated => {
                self.outdated = true;
                self.refused = Some("This page is from another version of the game. Reload it.".to_owned());
                Ok(None)
            }
        }
    }

    fn update(&mut self, bytes: &[u8], now: f64) -> Result<(), String> {
        let mut guesses: Vec<(Entity, Spot)> =
            self.world.view::<(&Place, &Spot)>().map(|(e, (_, s))| (e, *s)).collect();
        guesses.extend(self.world.get::<Spot>(self.me).map(|spot| (self.me, *spot)));
        for (entity, component, bytes) in self.truth.drain(..) {
            self.world.write_bytes(entity, component, &bytes)?;
        }
        let update = self.receiver.apply(&mut self.world, bytes)?;
        if let Some(update) = &update {
            self.clock.hear(update.tick, now);
            self.inputs.retain(|sent| sent.number > update.last_input);
            // One or two inputs waiting at the server is right. More is needless delay, none is risky.
            self.pace = match update.waiting {
                0 => 1.03,
                1 | 2 => 1.0,
                _ => 0.97,
            };
            for entity in &update.gone {
                self.tracks.remove(entity);
            }
            for entity in &update.changed {
                self.track(*entity, update.tick);
            }
        }
        self.remember_truth();
        G::prepare(&mut self.world);
        self.world.refresh_all();
        self.world.ahead = 0;
        self.before = self.world.get::<Spot>(self.me).copied();
        for i in 0..self.inputs.len() {
            self.guess(self.inputs[i].input);
        }
        // All of that was shown when it was first guessed. Who hears the rest runs only on the server.
        let _ = self.world.forget_mail();
        if update.is_some() {
            guesses.into_iter().for_each(|(entity, guess)| self.compare(entity, guess));
        }
        Ok(())
    }

    /// One tick ahead of the server, in the same order as the server does it.
    fn guess(&mut self, input: G::Input) {
        self.before = self.world.get::<Spot>(self.me).copied();
        G::act(&mut self.world, self.me, &input, seconds_per_tick::<G>());
        G::guess(&mut self.world, seconds_per_tick::<G>());
        #[cfg(not(fault = "places_are_not_guessed"))]
        move_places(&mut self.world, seconds_per_tick::<G>());
        self.world.ahead += 1;
    }

    fn with_slip(&self, entity: Entity, spot: Spot) -> Spot {
        let Some(slip) = self.slips.get(&entity) else { return spot };
        Spot { at: spot.at + slip.at, turn: slip.turn * spot.turn, place: spot.place }
    }

    fn compare(&mut self, entity: Entity, guess: Spot) {
        let Some(now) = self.world.get::<Spot>(entity).copied() else { return };
        let mine = entity == self.me;
        self.corrections.checked += u32::from(mine);
        let crossed = guess.place != now.place;
        // Whoever was thought to be inside, and stands in the door, was wrong by a little and not by everything.
        let seen_here = |spot: Spot| {
            let (at, turn) = seen_from(&self.world, &spot, now.place);
            Spot { at, turn, place: now.place }
        };
        let shown = self.with_slip(entity, guess);
        let (guess, old) = if crossed { (seen_here(guess), seen_here(shown)) } else { (guess, shown) };
        #[cfg(fault = "doors_make_people_jump")]
        if crossed {
            self.slips.remove(&entity);
            return;
        }
        let size = guess.at.distance(now.at) as f32;
        if mine && (crossed || size > 0.001) {
            self.corrections.wrong += 1;
            self.corrections.felt += u32::from(crossed || size > FELT);
            self.corrections.worst = self.corrections.worst.max(size);
        }
        let slip = Slip { at: old.at - now.at, turn: (old.turn * now.turn.inverse()).normalized() };
        if size < JUMP && (slip.at.length() > 1e-6 || slip.turn.angle_to(Quat::NONE) > 1e-6) {
            self.slips.insert(entity, slip);
        } else {
            self.slips.remove(&entity);
        }
    }

    /// What is left of a wrong guess goes along into the next place, whose axes point elsewhere.
    fn carry_slip(&mut self, from: Entity, to: Entity) {
        let turn = between(&self.world, from, to).turn;
        if let Some(slip) = self.slips.get_mut(&self.me).filter(|_| !cfg!(fault = "slips_stay_outside")) {
            slip.at = turn.turn(slip.at.narrow()).wide();
            slip.turn = (turn * slip.turn * turn.inverse()).normalized();
        }
    }

    fn track(&mut self, entity: Entity, tick: u32) {
        let Some(spot) = self.world.get::<Spot>(entity).copied() else { return };
        let track = self.tracks.entry(entity).or_default();
        if track.place().is_some_and(|place| place != spot.place) {
            let world = &self.world;
            track.move_to(|old| {
                let (at, turn) = seen_from(world, old, spot.place);
                Spot { at, turn, place: spot.place }
            });
        }
        track.add(tick, spot, USUAL_INTERVAL);
    }

    fn mine(&self, entity: Entity) -> bool {
        entity == self.me || self.world.get::<OwnedBy>(entity).is_some_and(|owner| owner.player == self.me)
    }

    fn remember_truth(&mut self) {
        let mut mine = vec![self.me];
        // How a place moves is known, so we guess all of them. Then stepping into a moving one is smooth.
        mine.extend(self.world.view::<&Place>().map(|(entity, _)| entity));
        mine.extend(
            self.world
                .view::<&OwnedBy>()
                .filter(|(e, o)| o.player == self.me && *e != self.me)
                .map(|(e, _)| e),
        );
        for entity in mine {
            for (id, info) in self.world.components_of(entity) {
                if let Some((bytes, _)) = self.world.bytes(entity, id).filter(|_| info.predicted) {
                    self.truth.push((entity, id, bytes.to_vec()));
                }
            }
        }
    }

    /// Call once for each picture. Acts for every tick that has passed. `control` makes each input. Returns a message to send.
    pub fn act(&mut self, now: f64, mut control: impl FnMut(&World, Entity) -> G::Input) -> Option<Vec<u8>> {
        let now = Self::ticks(now);
        let (passed, latest) = (now - self.pictured, self.clock.tick(now) - self.clock.lateness);
        self.pictured = now;
        self.tracks.values_mut().for_each(|track| track.advance(latest, passed));
        self.happening.clear();
        // Others are drawn a little late, and what they do waits for that. What names us does not: we have aimed, and want
        // to know at once whether it hit.
        let (world, me) = (&self.world, self.me);
        let names_us = |news: &Announcement| {
            let fields = world.registry().info(news.component).fields;
            let mut entities = fields.iter().filter(|field| field.kind == das_entity::Kind::Entity);
            entities.any(|field| {
                news.bytes.get(field.offset..field.offset + 8) == Some(&me.to_bits().to_le_bytes())
            })
        };
        for (tick, news) in std::mem::take(&mut self.coming) {
            let now =
                tick <= latest - USUAL_INTERVAL || !cfg!(fault = "own_hits_come_late") && names_us(&news);
            if now {
                self.happening.push(news);
            } else {
                self.coming.push_back((tick, news));
            }
        }
        if !self.world.has::<Spot>(self.me) {
            self.input_time = now;
            return None;
        }
        if now - self.input_time > 15.0 && !cfg!(fault = "a_page_that_slept_hurries") {
            self.input_time = now - 1.0; // The page was asleep.
        }
        let mut acted = false;
        while now - self.input_time >= 1.0 / self.pace {
            self.input_time += 1.0 / self.pace;
            if self.inputs.len() >= MOST_AHEAD {
                continue;
            }
            // Use what the server will read, not what we meant.
            let input = control(&self.world, self.me);
            let sent = write_input(&input);
            let Ok(input) = read_input::<G::Input>(&sent) else { continue };
            let me = self.me;
            let place = |world: &World| world.get::<Spot>(me).map(|spot| spot.place);
            let from = place(&self.world);
            self.guess(input);
            if let Some((from, to)) = from.zip(place(&self.world)).filter(|(from, to)| from != to) {
                self.carry_slip(from, to);
            }
            self.happening.extend(self.world.hear::<Announcement>());
            let _ = self.world.forget_mail();
            self.inputs.push_back(Sent { number: self.next_input, input, bytes: sent });
            self.next_input += 1;
            let keep = exp(-seconds_per_tick::<G>() / SMOOTH_OVER * 3.0);
            self.slips.retain(|_, slip| {
                *slip = Slip { at: slip.at * f64::from(keep), turn: Quat::NONE.blend(slip.turn, keep) };
                slip.at.length() > 1e-4 || slip.turn.angle_to(Quat::NONE) > 1e-4
            });
            acted = true;
        }
        // A server that stands still, as when somebody has paused it, takes nothing. It gets the last ones again now and
        // then, or it would think that nobody is here any more, and the whole world would have to come once more.
        let again = now - self.spoke > Self::ticks(1.0) && !cfg!(fault = "a_page_that_waits_falls_silent");
        let speaks = acted || (again && !self.inputs.is_empty());
        self.spoke = if speaks { now } else { self.spoke };
        speaks.then(|| {
            let count = self.inputs.len().min(MOST_INPUTS);
            let recent = self.inputs.iter().skip(self.inputs.len() - count);
            #[cfg(not(fault = "inputs_are_rounded_twice"))]
            let inputs = recent.map(|sent| sent.bytes.clone()).collect();
            #[cfg(fault = "inputs_are_rounded_twice")]
            let inputs = recent.map(|sent| write_input(&sent.input)).collect();
            FromPlayer::Inputs { last: self.next_input - 1, inputs }.to_bytes()
        })
    }

    /// Where to draw something at `now`. Our own things and all places as we guess them, everything else
    /// smoothly and a little in the past.
    pub fn shown(&self, entity: Entity, now: f64) -> Option<Spot> {
        let now = Self::ticks(now);
        let spot = self.world.get::<Spot>(entity)?;
        // How far we are between the last two ticks, so that fast screens get smooth movement too.
        let part = ((now - self.input_time) * self.pace).clamp(0.0, 1.0);
        if let Some(place) = self.world.get::<Place>(entity) {
            let back = (part - 1.0) as f32 * seconds_per_tick::<G>();
            let spun = spot.turn.spun(place.spin, back);
            let shown = Spot { at: spot.at + (place.velocity * back).wide(), turn: spun, place: spot.place };
            return Some(self.with_slip(entity, shown));
        }
        if self.mine(entity) {
            let mut shown = *spot;
            if let Some(before) = self.before.filter(|before| entity == self.me && before.place == spot.place)
            {
                shown.at = before.at.blend(spot.at, part);
                // Only which way is up. The view adds what the mouse did since the last tick, so left and right must be
                // where that tick left them, or the view would fall back with every tick.
                let tilt = Quat::between(spot.turn.up(), before.turn.up()).blend(Quat::NONE, part as f32);
                shown.turn = (tilt * spot.turn).normalized();
                #[cfg(fault = "the_view_falls_back")]
                (shown.turn = before.turn.blend(spot.turn, part as f32));
            }
            return Some(self.with_slip(entity, shown));
        }
        let Some(track) = self.tracks.get(&entity) else { return Some(*spot) };
        track.spot().or(Some(*spot))
    }

    /// Everything that has a `T`, seen from `eye`: where it is drawn, and how it is turned.
    pub fn seen<'a, T: Component>(
        &'a self,
        eye: &'a Spot,
        now: f64,
    ) -> impl Iterator<Item = (Entity, &'a T, Vec3, Quat)> + 'a {
        let places = self.places(now);
        let outer = frame_of(&places, eye.place);
        self.world.view::<&T>().filter_map(move |(entity, thing)| {
            let spot = self.shown(entity, now)?;
            let (at, turn) = if spot.place == eye.place {
                (spot.at, spot.turn)
            } else {
                let there = outer.inverse().with(&frame_of(&places, spot.place));
                (there.point(spot.at), there.turn * spot.turn)
            };
            Some((entity, thing, (at - eye.at).narrow(), turn))
        })
    }

    /// Where the eye is inside another place, and how that place is turned, seen from the eye's own. In full precision,
    /// for places as large as a planet.
    pub fn eye_in(&self, eye: &Spot, place: Entity, now: f64) -> (DVec3, Quat) {
        if eye.place == place {
            return (eye.at, Quat::NONE);
        }
        let places = self.places(now);
        let there = frame_of(&places, eye.place).inverse().with(&frame_of(&places, place));
        (there.inverse().point(eye.at), there.turn)
    }

    /// Every place as it is drawn now, in the place around it.
    fn places(&self, now: f64) -> BTreeMap<Entity, Spot> {
        let known = self.world.view::<(&Place, &Spot)>().map(|(entity, _)| entity);
        known.filter_map(|entity| Some((entity, self.shown(entity, now)?))).collect()
    }

    /// What happens in this picture, of one kind: our own doing as soon as we do it, and everything else
    /// together with the movement around it. Each is given once, after [`act`](Self::act).
    pub fn happening<T: Component>(&self) -> impl Iterator<Item = (Spot, T)> + '_ {
        let kind = self.world.registry().id_of::<T>();
        let ours = self.happening.iter().filter(move |news| Some(news.component) == kind);
        ours.filter_map(|news| Some((news.spot, das_entity::read_component(&news.bytes)?)))
    }

    /// The server's tick that something is being shown at. What a player aims at is a little in the past, and
    /// the server must know how much to be fair.
    pub fn shown_tick(&self, entity: Entity) -> Option<f64> {
        self.tracks.get(&entity)?.shown()
    }

    /// How long the world has existed, in seconds, about the same in every browser at the same moment. For what
    /// everybody should see alike although nobody sends it, such as birds.
    pub fn time(&self, now: f64) -> f64 {
        self.clock.tick(Self::ticks(now)) * f64::from(seconds_per_tick::<G>())
    }

    /// Inputs the server has not confirmed yet.
    pub fn ahead(&self) -> usize {
        self.inputs.len()
    }
}

/// From inside `place` to the outermost place, following how places are drawn.
fn frame_of(places: &BTreeMap<Entity, Spot>, mut place: Entity) -> das_place::Frame {
    let mut frame = das_place::Frame::SAME;
    for _ in 0..16 {
        let Some(spot) = places.get(&place) else { break };
        frame = das_place::Frame { at: spot.at, turn: spot.turn, ..das_place::Frame::SAME }.with(&frame);
        place = spot.place;
    }
    frame
}
