//! What the server and the browser both know about Lowlight.

pub mod building;
pub mod failure;
pub mod helps;
pub mod kinds;
pub mod litter;
pub mod map;
pub mod mishaps;
mod sectors;
pub mod sights;
pub mod studies;
pub mod uses;
pub mod welds;

use das_calls::Phrases;
use das_combat::{Trigger, operate};
use das_entity::{Entity, World, component};
use das_game::Game;
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Wish, walk_all};
use das_place::Spot;
use std::sync::LazyLock;

pub const WARDENS: u32 = 1;
pub const BROOD: u32 = 2;

component! {
    /// One tick's wish.
    pub struct Input {
        /// Where an order is about, in the station.
        point: DVec3 = DVec3::ZERO,
        /// What an order is about.
        target: Entity = Entity::NONE,
        /// The tick of the picture that was aimed at.
        seen: f64 = 0.0,
        right: f32 = 0.0,
        ahead: f32 = 0.0,
        look_left: f32 = 0.0,
        look_up: f32 = 0.0,
        /// See [`button`].
        buttons: u32 = 0,
        /// 1 to 4 for a weapon.
        choose: u32 = 0,
        /// See [`order`]. Asked for once.
        order: u32 = 0,
        spare: u32 = 0,
    }

    /// A player or a bot. Stays the same through death.
    pub struct Player: nearby {
        /// One of [`kinds::BODIES`].
        kind: u32 = 0,
        /// Pays for better bodies and guns.
        points: f32 = 0.0,
        /// The tick when it comes back, or 0 while alive.
        back_at: u32 = 0,
        /// Looks down on the map and gives orders.
        oversees: bool = false,
        /// Its flashlight is on. Everybody who sees them sees that too.
        lamp: bool = false,
        spare_b: u16 = 0,
        /// Its line on the score board.
        score: Entity = Entity::NONE,
    }

    /// One line on the score board. Everybody knows it, unlike where the player is.
    pub struct Score: nearby {
        player: Entity = Entity::NONE,
        side: u32 = 0,
        /// Picks a name from a list.
        name: u32 = 0,
        kills: u32 = 0,
        deaths: u32 = 0,
        bot: bool = false,
        spare_a: bool = false,
        spare_b: u16 = 0,
        spare_c: u32 = 0,
    }

    /// Where an overseer looks at the map from.
    pub struct View: nearby predicted {
        at: DVec3 = DVec3::ZERO,
        high: f32 = 24.0,
        spare: u32 = 0,
    }

    pub struct Building: nearby {
        /// One of [`kinds::BUILDINGS`].
        kind: u32 = 0,
        /// From 0 to 1. It does nothing before it is done.
        done: f32 = 0.0,
        /// The room it is in.
        room: u32 = 0,
        /// Has power, or needs none.
        works: bool = false,
        spare_a: bool = false,
        /// What it has grown to. See [`studies::Gives::Grows`].
        level: u16 = 1,
    }

    /// Ore comes out of the ground here.
    pub struct Well: nearby {
        room: u32 = 0,
    }

    /// The seam of a door that is being welded, or was. See [`welds`].
    pub struct Weld: nearby {
        /// From 0 to 1.
        done: f32 = 0.0,
        /// The harm that it still takes.
        holds: f32 = 0.0,
        /// Seconds since a torch was last on it.
        rests: f32 = 10.0,
        /// It is finished.
        shut: bool = false,
        /// It is being cut open.
        cuts: bool = false,
        /// From before the match. It never opens by itself.
        old: bool = false,
        /// There are as many as there may be, so this one cannot be begun.
        full: bool = false,
    }

    /// A door that stays shut until somebody cuts it open.
    pub struct Blast: nearby {
        /// How far it is cut, from 0 to 1.
        cut: f32 = 0.0,
        /// Seconds since a torch was last on it.
        rests: f32 = 100.0,
    }

    /// What belongs to a room, such as its lamps. Rooms are numbered from 1.
    pub struct InRoom: nearby {
        room: u32 = 0,
        /// A lamp's strength with power.
        bright: f32 = 0.0,
        /// How much its glass glows with power.
        glows: f32 = 0.0,
        /// Runs on a battery, only while there is no power.
        backup: bool = false,
        /// Glows faintly on the supply of the ring while its room has no power.
        faint: bool = false,
        spare: u16 = 0,
    }

    /// Something that an overseer gave at once. See [`helps`].
    pub struct Given: nearby {
        help: u32 = 0,
        side: u32 = 0,
        room: u32 = 0,
        /// The tick when it is over.
        until: u32 = 0,
    }

    /// One for each side. Only that side knows it.
    pub struct Team: nearby {
        side: u32 = 0,
        ore: f32 = 0.0,
        wells: u32 = 0,
        /// How many of its cores or hearts still stand.
        lives: u32 = 0,
        /// Where its overseer wants everyone, if `calls_until` has not passed.
        rally: DVec3 = DVec3::ZERO,
        calls_until: u32 = 0,
        /// One bit for each of [`studies::STUDIES`] that it has learned.
        knows: u32 = 0,
        /// What it learns now, or 0, and for how many seconds already.
        study: u32 = 0,
        studied: f32 = 0.0,
        /// One bit for the number of each room where its pump or root works.
        holds: u32 = 0,
        /// The room where it began, and the one where the other side did, or 0 as long as nobody has seen that.
        home: u32 = 0,
        found: u32 = 0,
        /// One bit for the number of each room where somebody has looked for it in vain.
        empty: u32 = 0,
        /// One bit for the number of each room where somebody of it has been. Only there it knows whether there is ore.
        seen: u32 = 0,
        /// The same for rooms where somebody called out the ore. Whoever sees ore and says nothing keeps it to themselves.
        told: u32 = 0,
    }

    /// An overseer has sent this player somewhere. Only they know.
    pub struct Sent: owner {
        to: DVec3 = DVec3::ZERO,
        /// The tick when it does not count any more.
        until: u32 = 0,
        spare: u32 = 0,
    }

    pub struct Match: nearby {
        /// One of [`stage`].
        stage: u32 = 0,
        winner: u32 = 0,
        /// The tick when this stage began.
        since: u32 = 0,
        /// Counts up with every new match.
        number: u32 = 0,
        /// The tick from which on everything that was built gets weaker and weaker, so that a match ends.
        wears_from: u32 = 0,
        /// When this one is over: the tick when the next one begins.
        next_at: u32 = 0,
        /// The tick when the reactor fails the next time, or failed. 0 for never. See [`failure`].
        fails_at: u32 = 0,
        /// How far the wardens are with starting it again, from 0 to 1.
        restarted: f32 = 0.0,
        /// What lies about in this match. See [`litter`].
        litter: u32 = 0,
        /// 1 for a match of few players, whose homes are not as far apart. See [`map::may_be_at`].
        near: u32 = 0,
        /// Where the last core or heart fell.
        at: DVec3 = DVec3::ZERO,
    }

    /// Around one of the brood who grows another body. It cannot move or fight until then, and anybody can attack it.
    pub struct Cocoon: nearby {
        /// One of [`kinds::BODIES`].
        kind: u32 = 0,
        /// The tick when it opens.
        until: u32 = 0,
    }

    /// Announced: somebody or something is gone.
    pub struct Fell: nearby {
        who: Entity = Entity::NONE,
        by: Entity = Entity::NONE,
        velocity: Vec3 = Vec3::ZERO,
        /// A body's kind, or a building's plus 100.
        kind: u32 = 0,
        weapon: u32 = 0,
        turn: Quat = Quat::NONE,
        spare: u32 = 0,
    }

    /// Announced to one player: why something did not work, or that it did.
    pub struct Note: nearby {
        /// See [`note`].
        what: u32 = 0,
        about: u32 = 0,
    }
}

pub mod button {
    pub const JUMP: u32 = 1;
    pub const RUN: u32 = 2;
    pub const CROUCH: u32 = 4;
    pub const FIRE: u32 = 8;
    pub const RELOAD: u32 = 16;
    /// The body's own second ability, such as a leap.
    pub const SECOND: u32 = 32;
    /// Look along the weapon.
    pub const AIM: u32 = 64;
    /// The flashlight is on. Not a press, but how it is.
    pub const LAMP: u32 = 128;
}

pub mod stage {
    pub const PLAYING: u32 = 0;
    pub const OVER: u32 = 1;
    /// Everything is ready, and nothing happens until somebody starts it.
    pub const WAITS: u32 = 2;
}

pub mod order {
    /// Start or stop looking down on the map.
    pub const OVERSEE: u32 = 1;
    /// Everyone to a point.
    pub const RALLY: u32 = 2;
    /// Change to the other side.
    pub const SWITCH: u32 = 3;
    /// Plus the number of a body.
    pub const BECOME: u32 = 100;
    /// Plus the number of a weapon.
    pub const BUY: u32 = 200;
    /// Plus the number of a building.
    pub const PLACE: u32 = 300;
    /// Plus the number of a call. See [`PHRASES`](super::PHRASES).
    pub const CALL: u32 = 400;
    /// Plus the number of a study. See [`studies`](super::studies).
    pub const STUDY: u32 = 500;
    /// Plus the number of something that is given at once. See [`helps`](super::helps).
    pub const HELP: u32 = 600;
    /// Do not hear the calls of `target` any more, or hear them again.
    pub const MUTE: u32 = 4;
    /// One of the own side, `target`, to a point.
    pub const SEND: u32 = 5;
    /// Begin the match that waits.
    pub const START: u32 = 6;
}

pub mod note {
    pub const TOO_POOR: u32 = 1;
    pub const NOT_HERE: u32 = 2;
    pub const TAKEN: u32 = 3;
    pub const DONE: u32 = 4;
    pub const HIT: u32 = 5;
    /// The own side has learned something.
    pub const LEARNED: u32 = 6;
    pub const HURT: u32 = 7;
    /// The sides were evened out. `about` is the new one.
    pub const SIDE: u32 = 8;
    /// The own side has to learn it first.
    pub const LOCKED: u32 = 9;
}

/// A player asked for something. Told within a tick.
#[derive(Clone, Copy, Debug)]
pub struct Order {
    pub player: Entity,
    pub order: u32,
    pub target: Entity,
    pub point: DVec3,
}

/// What people of one side can say to each other.
pub static PHRASES: LazyLock<Phrases> = LazyLock::new(|| {
    let text = include_str!("../calls/lowlight.calls");
    Phrases::read(text).unwrap_or_else(|problem| panic!("calls/lowlight.calls: {problem}"))
});

pub struct Lowlight;

impl Game for Lowlight {
    const NAME: &'static str = "Lowlight";
    type Input = Input;

    fn register(world: &mut World) {
        das_physics::register(world);
        das_movement::register(world);
        das_combat::register(world);
        das_doors::register(world);
        das_incidents::register(world);
        world.register::<Player>();
        world.register::<Score>();
        world.register::<View>();
        world.register::<Building>();
        world.register::<Weld>();
        world.register::<Blast>();
        world.register::<Well>();
        world.register::<InRoom>();
        world.register::<Team>();
        world.register::<Given>();
        world.register::<Match>();
        world.register::<Cocoon>();
        world.register::<Sent>();
        world.register::<Fell>();
        world.register::<Note>();
        das_calls::register(world);
    }

    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        Self::act_all(world, &[(player, *input)], seconds);
    }

    fn act_all(world: &mut World, acts: &[(Entity, Input)], seconds: f32) {
        let oversees = |world: &World, who| world.get::<Player>(who).is_some_and(|player| player.oversees);
        let on_foot =
            |world: &World, who| world.has::<Legs>(who) && !oversees(world, who) && !world.has::<Cocoon>(who);
        let walking = acts.iter().filter(|(who, _)| on_foot(world, *who));
        let wishes: Vec<_> = walking.map(|(who, input)| (*who, wish_of(input))).collect();
        walk_all(world, &wishes, seconds);
        for (player, input) in acts {
            let player = *player;
            if input.order != 0 {
                world.tell(Order { player, order: input.order, target: input.target, point: input.point });
            }
            let lamp = input.buttons & button::LAMP != 0;
            if world.get::<Player>(player).is_some_and(|player| player.lamp != lamp)
                && let Some(mut player) = world.get_mut::<Player>(player)
            {
                player.lamp = lamp;
            }
            if on_foot(world, player) {
                let brood = world.get::<Player>(player).is_some_and(|player| player.kind > kinds::WARDEN);
                operate(world, player, &trigger_of(input, brood), seconds);
            } else if oversees(world, player) {
                look_down(world, player, input, seconds);
            }
        }
    }
}

fn wish_of(input: &Input) -> Wish {
    let pressed = |button| input.buttons & button != 0;
    // Whoever aims walks slowly.
    let part = if pressed(button::AIM) { 0.5 } else { 1.0 };
    Wish {
        right: input.right * part,
        ahead: input.ahead * part,
        look_left: input.look_left,
        look_up: input.look_up,
        jump: pressed(button::JUMP),
        run: pressed(button::RUN) && !pressed(button::AIM),
        crouch: pressed(button::CROUCH),
        // The brood is as quick on a wall as on the floor, so this key is free for it.
        climb: pressed(button::RUN),
        ..Wish::default()
    }
}

fn trigger_of(input: &Input, brood: bool) -> Trigger {
    let pressed = |button| input.buttons & button != 0;
    let second = pressed(button::SECOND);
    Trigger {
        fire: pressed(button::FIRE) || second,
        reload: pressed(button::RELOAD),
        choose: match (second, brood && pressed(button::FIRE)) {
            // Each button of the brood has its own ability.
            (true, _) => 2,
            (_, true) => 1,
            _ => input.choose,
        },
        seen: input.seen,
        aim: pressed(button::AIM),
    }
}

/// Moves the view over the map. Faster from higher up.
fn look_down(world: &mut World, player: Entity, input: &Input, seconds: f32) {
    let Some(mut view) = world.get_mut::<View>(player) else { return };
    let way = Vec3::new(input.right, 0.0, -input.ahead).shortened_to(1.0);
    let mut at = view.at + (way * (view.high * 1.2 * seconds)).wide();
    let edge = f64::from(kinds::EDGE);
    let high = (view.high * (1.0 - input.look_up.clamp(-1.0, 1.0) * 0.1)).clamp(12.0, 45.0);
    if input.look_up != 0.0 && input.point.x.abs() <= edge && input.point.z.abs() <= edge {
        // What is under the pointer stays there.
        at = input.point + (at - input.point) * f64::from(high / view.high);
    }
    view.at = DVec3::new(at.x.clamp(-edge, edge), 0.0, at.z.clamp(-edge, edge));
    view.high = high;
}

/// So many ticks after things begin to wear, cores and hearts fail by themselves, and sooner on the side with fewer wells.
pub const FAILS_AFTER: u32 = 8 * 3600;

/// How many wells each side draws from: the wardens, then the brood.
pub fn wells_held(world: &World) -> [usize; 2] {
    [WARDENS, BROOD].map(|side| {
        let pumps = world.view::<&Building>().filter(|(who, building)| {
            building.done >= 1.0
                && matches!(building.kind, kinds::PUMP | kinds::ROOT)
                && side_of(world, *who) == side
        });
        pumps.count()
    })
}

/// Where an overseer sees the map from: high up, looking down and a little north.
pub fn overseer_eye(view: &View, place: Entity) -> Spot {
    let tilt = 1.12_f32;
    let back = view.high * das_math::cos(tilt) / das_math::sin(tilt);
    let at = view.at + DVec3::new(0.0, f64::from(view.high), f64::from(back));
    Spot { at, place, turn: Quat::around(Vec3::X, -tilt) }
}

pub fn side_of(world: &World, who: Entity) -> u32 {
    world.get::<das_combat::Side>(who).map_or(0, |side| side.number)
}

/// What a side has and knows.
pub fn team_of(world: &World, side: u32) -> Option<Team> {
    world.view::<&Team>().find(|(_, team)| team.side == side).map(|(_, team)| *team)
}

pub fn enemy(side: u32) -> u32 {
    if side == WARDENS { BROOD } else { WARDENS }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zooming_keeps_what_is_under_the_pointer() {
        let mut world = World::new();
        Lowlight::register(&mut world);
        let me = world.spawn((View { at: DVec3::new(2.0, 0.0, 3.0), ..View::default() },));
        let point = DVec3::new(8.0, 0.0, -4.0);
        let seen = |world: &World| {
            let eye = overseer_eye(world.get::<View>(me).unwrap(), Entity::NONE);
            (point - eye.at).narrow().direction_or(Vec3::Y)
        };
        let before = seen(&world);
        (0..5).for_each(|_| {
            look_down(&mut world, me, &Input { look_up: 1.0, point, ..Input::default() }, 1.0 / 60.0)
        });
        assert!(world.get::<View>(me).unwrap().high < 15.0);
        assert!((seen(&world) - before).length() < 1e-3, "it slipped away from the pointer");
    }
}
