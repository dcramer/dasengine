use crate::{Aim, Arms, Fired, Weapon, hits::Shot, weapon};
use das_entity::{Entity, World};
use das_math::Vec3;
use das_movement::{Legs, Walker, eyes};
use das_net::announce;
use das_place::Spot;

/// How far a shot can be heard, in metres.
const HEARD: f32 = 90.0;

/// What a player does with their weapons in one tick. Make it from the game's own input.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trigger {
    pub fire: bool,
    pub reload: bool,
    /// 1 to 4 brings up the weapon in that slot. 0 keeps the one in hand.
    pub choose: u32,
    /// The tick of the picture that the player saw when they fired. 0 if unknown.
    pub seen: f64,
    /// Look along the weapon. See [`Arms::aims`].
    pub aim: bool,
}

/// Lets someone use their weapons for one tick. Runs on both sides, so a shot is seen and heard at once by the
/// player who fires. What it hits is up to [`resolve`](crate::resolve), on the server.
pub fn operate(world: &mut World, who: Entity, trigger: &Trigger, seconds: f32) {
    let Some(mut arms) = world.get::<Arms>(who).copied() else { return };
    arms.wait = (arms.wait - seconds).max(0.0);
    if arms.wait < 1e-3 {
        arms.wait = 0.0; // Or rounding would cost a whole tick now and then.
    }
    arms.energy = (arms.energy + arms.recovers * seconds).min(100.0);
    let mut rests = [arms.rest_0, arms.rest_1, arms.rest_2, arms.rest_3];
    rests = rests.map(|rest| rest.saturating_sub((seconds * 1000.0).round() as u16));
    if trigger.choose > 0 && trigger.choose <= 4 && trigger.choose - 1 != arms.slot {
        let slot = trigger.choose - 1;
        if let Some(next) = weapon(world, arms.weapons()[slot as usize]) {
            // What was just used is not ready any sooner because another one was in between.
            let old = arms.slot as usize;
            if weapon(world, arms.in_hand()).is_some_and(|weapon| arms.wait <= weapon.every) {
                rests[old] = (arms.wait * 1000.0).round() as u16;
            }
            let rest = if cfg!(fault = "changing_weapons_is_quicker") {
                0.0
            } else {
                f32::from(rests[slot as usize])
            };
            (arms.slot, arms.reloading, arms.wait) = (slot, 0.0, next.ready.max(rest / 1000.0));
            // The trigger of this one was not pressed yet.
            arms.held = false;
        }
    }
    [arms.rest_0, arms.rest_1, arms.rest_2, arms.rest_3] = rests;
    // A new weapon has to be up first, and then `wait` is longer than between two shots.
    let steady = |arms: &Arms, weapon: &Weapon| arms.reloading == 0.0 && arms.wait <= weapon.every;
    arms.aims = trigger.aim && weapon(world, arms.in_hand()).is_some_and(|weapon| steady(&arms, &weapon));
    if let Some(weapon) = weapon(world, arms.in_hand()) {
        if arms.reloading > 0.0 {
            arms.reloading -= seconds;
            if arms.reloading <= 0.0 {
                arms.reloading = 0.0;
                let (rounds, spare) = arms.rounds_mut();
                let more = (weapon.rounds as u16).saturating_sub(*rounds).min(*spare);
                (*rounds, *spare) = (*rounds + more, *spare - more);
            }
        }
        let (rounds, spare) = arms.rounds();
        let empty = weapon.rounds > 0 && rounds == 0;
        let wants = trigger.fire && (weapon.automatic || !arms.held);
        let full = u32::from(rounds) >= weapon.rounds;
        if arms.reloading == 0.0 && spare > 0 && !full && (trigger.reload || wants && empty) {
            arms.reloading = weapon.reload.max(0.01);
        } else if wants && !empty && arms.reloading == 0.0 && arms.wait <= 0.0 && arms.energy >= weapon.energy
        {
            arms.wait = weapon.every;
            arms.energy -= weapon.energy;
            arms.uses = arms.uses.wrapping_add(1);
            if weapon.rounds > 0 {
                *arms.rounds_mut().0 -= 1;
            }
            fire(world, who, &arms, trigger.seen, weapon.lunge);
        }
    }
    arms.held = trigger.fire;
    if let Some(mut slot) = world.get_mut::<Arms>(who)
        && *slot != arms
    {
        *slot = arms;
    }
}

fn fire(world: &mut World, who: Entity, arms: &Arms, seen: f64, lunge: f32) {
    let Some(spot) = world.get::<Spot>(who).copied() else { return };
    let (walker, legs) = (world.get_or_default::<Walker>(who), world.get_or_default::<Legs>(who));
    let eye = if let Some(aim) = world.get::<Aim>(who) {
        Spot { at: spot.at + spot.turn.turn(aim.at).wide(), turn: spot.turn * aim.turn, ..spot }
    } else if world.has::<Walker>(who) {
        eyes(&spot, &walker, &legs)
    } else {
        spot
    };
    if lunge > 0.0
        && let Some(mut walker) = world.get_mut::<Walker>(who)
    {
        // Off the ground or the wall, and a little up, so that it does not scrape along.
        let away = if walker.surface == Vec3::ZERO { eye.turn.up() } else { walker.surface };
        // Eyes are higher than what they look at, so most leaps would go into the floor and end there.
        let way = eye.turn.forward();
        let into = way.dot(away).min(0.0);
        let along = walker.surface != Vec3::ZERO && !cfg!(fault = "leaps_go_into_the_floor");
        let way = if along { (way - away * into).direction_or(way) } else { way };
        walker.velocity = way * lunge + away * (lunge * 0.2);
        (walker.surface, walker.letting_go, walker.air_time) = (Vec3::ZERO, 0.25, 0.2);
    }
    let (weapon, uses, aimed) = (arms.in_hand(), arms.uses, arms.aims);
    announce(world, eye, HEARD, who, Fired { who, turn: eye.turn, weapon, uses, aimed, ..Fired::default() });
    world.tell(Shot { who, eye, weapon, uses, seen, aimed });
}
