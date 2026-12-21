//! What is written on the screen. How it looks is in `page/page.html`.

use crate::{LowlightView, Menu};
use das_calls::{Board, Muted, Said};
use das_client::{Page, Session};
use das_combat::{Arms, Health};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3, tan};
use das_physics::{Space, What, layer};
use das_place::Spot;
use lowlight_shared::{
    BROOD, Blast, Building, Cocoon, FAILS_AFTER, Fell, Lowlight, Match, Note, PHRASES, Player, Score, Sent,
    Team, WARDENS, Weld, Well, helps, kinds, map, note, order, side_of, sights, stage,
    studies::{self, Gives, Study},
    team_of, uses, welds,
};

pub const TICKS: u32 = 60;

/// Something that can be bought.
pub struct Offer {
    pub name: &'static str,
    pub about: String,
    pub cost: f32,
    pub gives: Gives,
    what: &'static str,
    number: u32,
}

impl Offer {
    pub fn order(&self) -> u32 {
        self.number + if self.what == "buy" { order::BUY } else { order::BECOME }
    }
}

/// What someone in this body can buy.
pub fn shop(kind: u32) -> Vec<Offer> {
    if kinds::body(kind).side == BROOD {
        let bodies = kinds::BODIES.iter().enumerate().filter(|(_, body)| body.side == BROOD);
        let offer = |(index, body): (usize, &kinds::Body)| Offer {
            name: body.name,
            about: body.about.to_owned(),
            cost: body.cost,
            gives: Gives::Body(index as u32 + 1),
            what: "become",
            number: index as u32 + 1,
        };
        return bodies.map(offer).collect();
    }
    let arms = kinds::ARMS.iter().filter(|arm| arm.cost > 0.0);
    let offer = |arm: &'static kinds::Arm| Offer {
        name: &arm.name,
        about: match arm.weapon.number {
            kinds::SHOTGUN => "Ten pellets. Takes the rifle's place".to_owned(),
            _ => "Grenades that burst. Carried besides the rest".to_owned(),
        },
        cost: arm.cost,
        gives: Gives::Arm(arm.weapon.number),
        what: "buy",
        number: arm.weapon.number,
    };
    arms.map(offer).collect()
}

/// What is given at once has numbers after this, where buildings have theirs from 1.
pub const HELPS_FROM: u32 = 100;

/// Everything that an overseer can put somewhere, in the order of its keys.
pub fn tools(side: u32) -> impl Iterator<Item = u32> {
    plans(side).chain(helps::of(side).map(|number| HELPS_FROM + number))
}

/// The numbers of what an overseer of this side can place.
pub fn plans(side: u32) -> impl Iterator<Item = u32> {
    let all = kinds::BUILDINGS.iter().zip(1..);
    all.filter(move |(plan, _)| plan.side == side && plan.cost > 0.0).map(|(_, number)| number)
}

struct Line {
    words: [String; 3],
    marks: [&'static str; 2],
    left: f32,
}

#[derive(Default)]
pub struct Screen {
    pub room: u32,
    /// Seconds in this room.
    here: f32,
    lit: bool,
    kills: Vec<Line>,
    note: (String, f32),
    /// What the side has learned a moment ago, and for how many seconds that is still told.
    learned: Option<(&'static Study, f32)>,
    /// Where the last blows came from, in the station.
    blows: Vec<(DVec3, f32)>,
    /// Who brought us down last, and with what.
    killer: [String; 2],
    match_number: u32,
    pub ended: bool,
    begun: f32,
    alerts: crate::alerts::Alerts,
    /// What to do next.
    next: crate::next::Next,
    /// Told to the player alone, wherever they are. Played with the next picture.
    sounds: Vec<&'static str>,
    /// The alarm for a home does not come again before this many seconds.
    warned: f32,
    /// Until when the last order and the last call hold.
    ordered: (u32, u32),
    calls: Board,
    /// Who called last, if it was somebody else.
    caller: Entity,
    /// Seconds since the page was opened.
    clock: f64,
}

fn name_of(world: &World, me: Entity, who: Entity) -> String {
    if who == me {
        return "You".to_owned();
    }
    let score = world.view::<&Score>().find(|(_, score)| score.player == who);
    score.map_or_else(String::new, |(_, score)| kinds::name(score.name).to_owned())
}

/// What somebody looks at that their side does not know of yet.
fn secret(world: &World, side: u32, eye: &Spot, hit: Option<Entity>) -> Option<u32> {
    let team = team_of(world, side)?;
    let home = hit.and_then(|hit| world.get::<Building>(hit)).map(|it| it.kind);
    if let Some(kind @ (kinds::CORE | kinds::HEART)) = home {
        return (team.found == 0).then_some(kind);
    }
    let way = eye.turn.forward();
    let ore = world.view::<(&Well, &Spot)>().any(|(_, (well, spot))| {
        let to = (spot.at + DVec3::new(0.0, 0.4, 0.0) - eye.at).narrow();
        let along = to.dot(way);
        team.told & 1 << well.room == 0
            && (0.0..26.0).contains(&along)
            && (to - way * along).length() < 0.7 + along * 0.06
    });
    ore.then_some(sights::ORE)
}

/// What this match is like. See `lowlight_shared::litter`.
fn litter(world: &World) -> u32 {
    world.view::<&Match>().next().map_or(0, |(_, game)| game.litter)
}

fn side_mark(side: u32) -> &'static str {
    if side == BROOD { "brood" } else { "wardens" }
}

/// Percent of the map, from the left and from the top.
fn on_map(at: DVec3) -> [String; 2] {
    let part = |at: f64| format!("{:.1}%", (at / f64::from(kinds::EDGE) * 0.5 + 0.5) * 100.0);
    [part(at.x), part(at.z)]
}

impl Screen {
    /// Every part of the station. Rooms where nobody of this side has been are only an outline: what is in them is not known.
    fn show_rooms(page: &mut Page, seen: u32) {
        let part = |at: f32| format!("{:.2}%", (at / kinds::EDGE * 0.5 + 0.5) * 100.0);
        let size = |from: f32, to: f32| format!("{:.2}%", (to - from) / kinds::EDGE * 50.0);
        let strips = map::strips().into_iter();
        page.list(
            "rooms",
            strips.map(|([x, z, wide, deep], turn, room)| {
                let corner = [part(x - wide * 0.5), part(z - deep * 0.5)];
                let [left, top] = corner;
                // The page counts turns to the right.
                let known = if room == map::RING || seen & 1 << room != 0 { "known" } else { "" };
                [left, top, size(0.0, wide), size(0.0, deep), known.to_owned(), format!("{:.1}deg", -turn)]
            }),
        );
    }

    pub fn start(page: &mut Page) {
        Self::show_rooms(page, 0);
    }

    /// They play from now on, and hear again what it is about.
    pub fn begin(&mut self) {
        self.begun = 0.0;
    }

    pub fn fell(&mut self, world: &World, me: Entity, fell: &Fell) {
        let building = fell.kind >= 100;
        let plan = kinds::plan(fell.kind.wrapping_sub(100)).filter(|_| building);
        let who = plan.map_or_else(|| name_of(world, me, fell.who), |plan| plan.name.to_owned());
        let side = plan.map_or(kinds::body(fell.kind).side, |plan| plan.side);
        let by = if side == WARDENS { "brood" } else { "wardens" };
        let tool = kinds::arm(fell.weapon).map_or("", |arm| arm.name.as_str()).to_owned();
        if fell.who == me {
            let by = if fell.by == me { String::new() } else { name_of(world, me, fell.by) };
            self.killer = [by, tool.clone()];
        }
        let words = [name_of(world, me, fell.by), tool, who];
        self.kills.push(Line { words, marks: [by, side_mark(side)], left: 6.0 });
        if self.kills.len() > 6 {
            self.kills.remove(0);
        }
    }

    pub fn note(&mut self, note: &Note) {
        if note.what == note::LEARNED {
            let study = studies::study(note.about - order::STUDY);
            self.learned = study.map(|study| (study, 6.0));
            self.sounds.push("learned");
            return;
        }
        let words = match (note.what, note.about) {
            (note::DONE, order::OVERSEE) => "",
            (note::DONE, order::RALLY) => "Everyone is called there",
            (note::DONE, about) if about > order::HELP => "On its way",
            (note::NOT_HERE, about) if about > order::HELP => "Not there",
            (note::TAKEN, about) if about > order::HELP => "There is one already",
            (note::DONE, about) if about > order::STUDY => "Your side is learning it",
            (note::DONE, about) if about > order::PLACE => "Placed",
            // The page says so for as long as it lasts.
            (note::DONE, about) if (order::BECOME..order::BUY).contains(&about) => "",
            (note::DONE, _) => "Done",
            (note::TOO_POOR, about) if about > order::PLACE => "Not enough ore",
            (note::TOO_POOR, _) => "Not enough points",
            (note::TAKEN, order::OVERSEE) => "Someone else has the seat",
            (note::TAKEN, about) if about > order::STUDY => "One thing at a time",
            (note::TAKEN, _) => "You already have that",
            (note::NOT_HERE, order::OVERSEE) => "Stand next to your core or heart to take the seat",
            (note::NOT_HERE, about) if about > order::STUDY => "This needs a supply or a womb that works",
            (note::NOT_HERE, about) if about > order::PLACE => {
                "Not here. Stay close to your own, and put pumps and roots on wells"
            }
            (note::NOT_HERE, about) if about > order::BUY => "Stand next to a supply or a core to buy",
            (note::LOCKED, _) => "Your side needs more wells, or has to learn that first",
            (note::HURT, _) => "Not while you are being hurt",
            (note::SIDE, side) if side == BROOD => "The sides were evened out. You are with the brood now",
            (note::SIDE, _) => "The sides were evened out. You are with the wardens now",
            (note::NOT_HERE, _) => "There is no room for that here. Stand on a floor",
            _ => "",
        };
        self.note = (words.to_owned(), if note.what == note::SIDE { 9.0 } else { 3.0 });
    }

    /// Before something that cannot be taken back.
    pub fn warn(&mut self, what: &str) {
        let words = if what == "side" {
            "You lose your body and your points. Choose it again to change sides"
        } else {
            "You lose the better body. Choose it again to change"
        };
        self.note = (words.to_owned(), 5.0);
    }

    pub fn out_of_rounds(&mut self) {
        self.note = ("Out of rounds. Get more at a supply, or take another weapon".to_owned(), 3.0);
    }

    /// An overseer has sent so many people somewhere.
    pub fn sent(&mut self, count: usize) {
        self.note = (if count == 1 { "Sent" } else { "They are sent there" }.to_owned(), 2.0);
    }

    pub fn struck(&mut self, from: DVec3) {
        self.blows.push((from, 1.0));
        if self.blows.len() > 5 {
            self.blows.remove(0);
        }
    }

    pub fn hear(&mut self, said: Said) {
        self.calls.hear(said, self.clock);
    }

    /// Whom one can stop hearing, or hear again: whoever called last, and everyone who is muted.
    pub fn can_mute<'a>(&self, world: &'a World) -> impl Iterator<Item = Entity> + 'a {
        let muted = world.view::<&Player>().map(|(who, _)| who).flat_map(|who| world.list::<Muted>(who));
        let muted: Vec<Entity> = muted.map(|muted| muted.who).collect();
        let last = Some(self.caller).filter(|who| world.is_alive(*who) && !muted.contains(who));
        last.into_iter().chain(muted)
    }

    pub fn enter(&mut self, room: u32, lit: bool, seconds: f32) {
        self.here = if room == self.room { self.here + seconds } else { 0.0 };
        (self.room, self.lit) = (room, lit);
    }
}

impl LowlightView {
    pub(crate) fn show_screen(
        &mut self,
        session: &Session<Lowlight>,
        seconds: f32,
        eye: &Spot,
        page: &mut Page,
    ) {
        let (world, me) = (&session.world, session.me);
        let player = world.get_or_default::<Player>(me);
        let side = side_of(world, me);
        let alive = world.has::<Health>(me);
        page.set("side", side_mark(side));
        let mode = match (player.oversees, alive) {
            (true, _) => "oversees",
            (_, true) => "plays",
            _ => "waits",
        };
        page.set("mode", mode);
        page.free_mouse(player.oversees || self.menu != Menu::None);
        page.show("shop-open", self.menu == Menu::Shop && !player.oversees);
        page.show("say-open", self.menu == Menu::Say);
        page.show("tree-open", self.menu == Menu::Tree);
        let busy = matches!(self.menu, Menu::Shop | Menu::Say | Menu::Tree);
        page.set(
            "menu",
            if self.photo.is_some() || self.beside.is_some() {
                "photo"
            } else if self.ending.runs() {
                "ending"
            } else if self.screen.ended && self.menu == Menu::None && self.locked {
                "over"
            } else if self.begun {
                ""
            } else {
                "title"
            },
        );
        let waits = world.view::<&Match>().any(|(_, game)| game.stage == stage::WAITS);
        page.set(
            "play",
            match (self.begun, waits) {
                (true, _) => "Go on",
                (_, true) => "Start game",
                _ => "Join the match",
            },
        );
        page.show("paused", !player.oversees && !busy && !self.locked);
        page.show("board-open", self.board || (self.screen.ended && !self.ending.runs()));
        self.show_body(world, me, page);
        self.show_team(world, me, &player, side, page);
        self.show_match(world, side, seconds, page);
        self.show_map(session, side, page);
        self.show_target(world, me, eye, page);
        self.show_marks(world, session.me, side, eye, seconds, page);
        self.show_calls(world, me, seconds, page);
        if self.board || self.screen.ended {
            show_board(world, me, page);
        }
        let back = player.back_at.saturating_sub(world.tick).div_ceil(TICKS);
        let watched = self.watching.who().filter(|_| !alive);
        page.set("watching", watched.map_or_else(String::new, |who| name_of(world, me, who)));
        page.set("killer", self.screen.killer[0].clone());
        page.set("killer-tool", self.screen.killer[1].clone());
        page.set("sure", if self.sure.is_some() { self.screen.note.0.clone() } else { String::new() });
        page.set("back", if back > 0 { back.to_string() } else { String::new() });

        let grows = session.world.has::<Cocoon>(session.me);
        let screen = &mut self.screen;
        page.set("room", uses::name(screen.room, litter(&session.world)));
        page.show("room-new", screen.here < 3.0 && screen.room > 0);
        // Told once in a match, after the first look around.
        page.show("learn-hint", (20.0..28.0).contains(&screen.begun));
        page.set("power", if screen.lit { "" } else { "No power" });
        screen.note.1 -= seconds;
        if let Some((_, left)) = &mut screen.learned {
            *left -= seconds;
        }
        screen.learned = screen.learned.filter(|(_, left)| *left > 0.0);
        page.set("learned", screen.learned.map_or("", |(study, _)| study.name));
        page.set("learned-about", screen.learned.map_or("", |(study, _)| study.about));
        let note = if grows {
            "You are growing. Nothing else works until you are out"
        } else if screen.note.1 > 0.0 {
            screen.note.0.as_str()
        } else {
            ""
        };
        page.set("note", note);
        for line in &mut screen.kills {
            line.left -= seconds;
        }
        screen.kills.retain(|line| line.left > 0.0);
        page.list(
            "kills",
            screen.kills.iter().map(|line| {
                let [by, tool, who] = line.words.clone();
                [by, tool, who, line.marks[0].to_owned(), line.marks[1].to_owned()]
            }),
        );
    }

    fn show_body(&self, world: &World, me: Entity, page: &mut Page) {
        let health = world.get_or_default::<Health>(me);
        let whole = |value: f32| format!("{:.0}", value.max(0.0).ceil());
        let part = |now: f32, most: f32| format!("{:.2}", (now / most.max(1.0)).clamp(0.0, 1.0));
        page.set("health", whole(health.now));
        page.set("health-part", part(health.now, health.most));
        page.set("armour", whole(health.armour));
        page.set("armour-part", part(health.armour, health.most_armour));
        page.set("health-is", if health.now < health.most * 0.35 { "low" } else { "" });
        let arms = world.get_or_default::<Arms>(me);
        let arm = kinds::arm(arms.in_hand());
        page.set("weapon", arm.map_or("", |arm| arm.name.as_str()));
        let rounds = arm.map_or(0, |arm| arm.weapon.rounds);
        let (now, spare) = arms.rounds();
        page.set("rounds", if rounds > 0 { now.to_string() } else { String::new() });
        page.set("spare", spare.to_string());
        page.set("rounds-is", if u32::from(now) * 4 <= rounds { "low" } else { "" });
        let reloads =
            arm.filter(|_| arms.reloading > 0.0).map(|arm| 1.0 - arms.reloading / arm.weapon.reload);
        page.set("reload-part", format!("{:.2}", reloads.unwrap_or(0.0)));
        page.show("reloads", reloads.is_some());
        let brood = side_of(world, me) == BROOD;
        page.set("energy-part", if brood { part(arms.energy, 100.0) } else { String::new() });
        let slots = arms.weapons().into_iter().enumerate().filter_map(|(slot, number)| {
            let arm = kinds::arm(number)?;
            let mark = if slot as u32 == arms.slot { "now" } else { "" };
            // The brood has one ability on each button of the mouse, and nothing to choose.
            let key = match (brood, slot) {
                (true, 0) => "Left click".to_owned(),
                (true, 1) => "Right click".to_owned(),
                _ => (slot + 1).to_string(),
            };
            let mark = if brood && (slot != 1 || arms.energy >= arm.weapon.energy) { "" } else { mark };
            Some([key, arm.name.to_owned(), mark.to_owned()])
        });
        page.list("slots", slots.collect::<Vec<_>>());
        // The gap in the middle grows with what the gun scatters.
        let spread = arm.map_or(0.0, |arm| arm.weapon.spread);
        // As far apart as the shots really go, in hundredths of the picture's height.
        let aimed = if arms.aims { arm.map_or(1.0, |arm| arm.weapon.aimed) } else { 1.0 };
        let part = tan((spread * aimed).to_radians()) / tan(self.field_of_view(false) / 2.0) * 50.0;
        page.set("spread", format!("calc({part:.2}vh + 3px)"));
        let aims = arms.aims && arms.in_hand() == kinds::RIFLE;
        page.set(
            "sight",
            if aims {
                "none"
            } else if arm.is_some_and(|arm| arm.weapon.range < 5.0) {
                "claw"
            } else {
                "gun"
            },
        );
        page.show("hit", self.before.hit < 0.16);
        page.show("killed", self.before.killed < 0.35);
    }

    fn show_team(&self, world: &World, me: Entity, player: &Player, side: u32, page: &mut Page) {
        page.set("points", format!("{:.0}", player.points.floor()));
        let team = team_of(world, side).unwrap_or_default();
        page.set("ore", format!("{:.0}", team.ore.floor()));
        page.set("wells", team.wells.to_string());
        page.set("lives", team.lives.to_string());
        if self.menu == Menu::Shop {
            let offers = shop(player.kind).into_iter().enumerate();
            page.list(
                "shop",
                offers.map(|(index, offer)| {
                    let locked = !team.may_have(offer.gives);
                    let needs = studies::study(studies::needed_for(offer.gives)).filter(|_| locked);
                    let can = match locked {
                        true => "locked",
                        false if offer.cost <= player.points => "can",
                        false => "",
                    };
                    let do_ = format!("{} {}", offer.what, offer.number);
                    let cost = format!("{:.0}", offer.cost);
                    let needs = needs.map_or(String::new(), |study| study.name.to_owned());
                    let number = (index + 1).to_string();
                    [do_, offer.name.to_owned(), offer.about, cost, can.to_owned(), number, needs]
                }),
            );
        }
        page.set("studies", studies::study(team.study).map_or("", |study| study.name));
        page.set("studied", format!("{:.2}", team.part()));
        if self.menu == Menu::Tree {
            page.list(
                "gifts",
                (1..map::RING).filter_map(|room| {
                    let (_, words) = studies::gift(room)?;
                    let mark = if team.holds(room) { "own" } else { "" };
                    Some([uses::name(room, litter(world)).to_owned(), words.to_owned(), mark.to_owned()])
                }),
            );
            let places = crate::tree::places(side);
            page.list(
                "tree",
                places.iter().copied().filter_map(|(number, column, row)| {
                    let study = studies::study(number)?;
                    let state = crate::tree::state(&team, number);
                    // Only an overseer decides what is learned. Everybody else looks.
                    let state = if state == "can" && !player.oversees { "open" } else { state };
                    let part = if state == "now" { team.part() } else { 0.0 };
                    let before =
                        [study.after, study.also].into_iter().filter(|it| *it != 0 && !team.knows(*it));
                    let mut missing =
                        before.filter_map(studies::study).map(|it| format!("Needs {}", it.name));
                    let missing = missing.find(|_| state == "later").unwrap_or_default();
                    let short = state == "later" && team.wells < study.wells;
                    let wells = if short { format!("Needs {} wells", study.wells) } else { String::new() };
                    Some([
                        format!("study {number}"),
                        study.name.to_owned(),
                        study.about.to_owned(),
                        format!("{:.0}", study.cost),
                        state.to_owned(),
                        column.to_string(),
                        row.to_string(),
                        format!("{part:.2}"),
                        // A line only from what really comes before it.
                        u32::from(places.contains(&(study.after, column.saturating_sub(1), row))).to_string(),
                        missing,
                        wells,
                    ])
                }),
            );
        }
        if player.oversees {
            let after = plans(side).count();
            page.list(
                "helps",
                helps::of(side).enumerate().filter_map(|(index, number)| {
                    let help = helps::help(number)?;
                    let mark = match (HELPS_FROM + number == self.placing, help.cost <= team.ore) {
                        (true, _) => "now",
                        (_, true) => "can",
                        _ => "",
                    };
                    Some([
                        format!("place {}", HELPS_FROM + number),
                        help.name.to_owned(),
                        help.about.to_owned(),
                        format!("{:.0}", help.cost),
                        mark.to_owned(),
                        (after + index + 1).to_string(),
                    ])
                }),
            );
            let free = team.study == 0;
            page.list(
                "open-studies",
                team.may_study().filter(|number| *number != team.study).filter_map(|number| {
                    let study = studies::study(number)?;
                    let mark = if free && study.cost <= team.ore { "can" } else { "" };
                    let (name, about) = (study.name.to_owned(), study.about.to_owned());
                    Some([
                        format!("study {number}"),
                        name,
                        about,
                        format!("{:.0}", study.cost),
                        mark.to_owned(),
                    ])
                }),
            );
            page.list(
                "plans",
                plans(side).enumerate().filter_map(|(index, number)| {
                    let plan = kinds::plan(number)?;
                    let mark =
                        match (number == self.placing, plan.cost <= team.ore && team.wells >= plan.wells) {
                            (true, _) => "now",
                            (_, true) => "can",
                            _ => "",
                        };
                    let cost = format!("{:.0}", plan.cost);
                    let (name, mut about) = (plan.name.to_owned(), plan.about.to_owned());
                    if team.wells < plan.wells {
                        about = format!("Needs {} wells", plan.wells);
                    }
                    Some([
                        format!("place {number}"),
                        name,
                        about,
                        cost,
                        mark.to_owned(),
                        (index + 1).to_string(),
                    ])
                }),
            );
        }
        // What can be done right here.
        let at = world.get::<Spot>(me).map_or(DVec3::ZERO, |spot| spot.at);
        let near = |wanted: &[u32]| {
            world.view::<(&Building, &Spot)>().any(|(who, (building, spot))| {
                building.works
                    && wanted.contains(&building.kind)
                    && side_of(world, who) == side
                    && spot.at.distance(at) < 6.5
            })
        };
        let seat = !player.oversees && !world.has::<Cocoon>(me) && near(&[kinds::CORE, kinds::HEART]);
        let taken = world.view::<&Player>().any(|(who, other)| other.oversees && side_of(world, who) == side);
        page.set(
            "seat",
            if !seat {
                ""
            } else if taken {
                "taken"
            } else {
                "free"
            },
        );
        page.show("shop-near", side == WARDENS && near(&[kinds::CORE, kinds::SUPPLY]));
    }

    fn show_match(&mut self, world: &World, side: u32, seconds: f32, page: &mut Page) {
        let now = world.view::<&Match>().next().map(|(_, now)| *now).unwrap_or_default();
        let screen = &mut self.screen;
        if now.number != screen.match_number {
            (screen.match_number, screen.begun) = (now.number, 0.0);
        }
        screen.begun += seconds;
        let over = now.stage == stage::OVER;
        if over && !screen.ended && self.ending.is_told() {
            page.play(if now.winner == side { "won" } else { "lost" }, das_client::Heard::default());
        }
        screen.ended = over && self.ending.is_told();
        page.show("ended", over && self.ending.is_told());
        page.set(
            "winner",
            if now.winner == WARDENS { "The wardens hold the station" } else { "The brood has the station" },
        );
        let left = now.next_at.saturating_sub(world.tick).div_ceil(TICKS);
        page.set("again", if over && left > 0 { left.to_string() } else { String::new() });
        page.set("ending", if now.winner == side { "Victory" } else { "Defeat" });
        let time = world.tick.saturating_sub(now.since) / TICKS;
        page.set("time", format!("{}:{:02}", time / 60, time % 60));
        page.show("goal", screen.begun < 8.0 && !over);
        let worn = world.tick.saturating_sub(now.wears_from) / TICKS;
        let fails = world.tick.saturating_sub(now.wears_from + FAILS_AFTER) / TICKS;
        page.show("fails", !over && now.wears_from > 0 && (1..15).contains(&fails));
        page.show("wears", !over && now.wears_from > 0 && (1..12).contains(&worn));
    }

    fn show_map(&self, session: &Session<Lowlight>, side: u32, page: &mut Page) {
        let (world, me) = (&session.world, session.me);
        let seen = team_of(world, side).map_or(0, |team| team.seen);
        Screen::show_rooms(page, seen);
        let mut marks: Vec<[String; 4]> = Vec::new();
        for (_, (_, spot)) in world.view::<(&Well, &Spot)>() {
            let [x, y] = on_map(spot.at);
            marks.push([x, y, "well".to_owned(), String::new()]);
        }
        for (who, (building, spot)) in world.view::<(&Building, &Spot)>() {
            if building.kind == kinds::POWER {
                continue;
            }
            let [x, y] = on_map(spot.at);
            let own = if side_of(world, who) == side { "own" } else { "foe" };
            let size = if matches!(building.kind, kinds::CORE | kinds::HEART) { "home" } else { "building" };
            marks.push([x, y, format!("{own} {size}"), String::new()]);
        }
        for (who, (player, spot, _)) in world.view::<(&Player, &Spot, &Health)>() {
            if who == me || player.oversees {
                continue;
            }
            let [x, y] = on_map(spot.at);
            marks.push([
                x,
                y,
                if side_of(world, who) == side { "own" } else { "foe" }.to_owned(),
                String::new(),
            ]);
        }
        if let Some(spot) = world.get::<Spot>(me).filter(|_| world.has::<Health>(me)) {
            let [x, y] = on_map(spot.at);
            let way = spot.turn.forward();
            let turn = das_math::atan2(way.x, -way.z).to_degrees();
            marks.push([x, y, "me".to_owned(), format!("{turn:.0}deg")]);
        }
        for call in
            self.screen.calls.shown(&PHRASES, self.screen.clock).filter(|call| !call.said.place.is_none())
        {
            let [x, y] = on_map(call.said.at);
            marks.push([x, y, "call".to_owned(), String::new()]);
        }
        for at in self.screen.alerts.lines.iter().filter_map(|line| line.at) {
            let [x, y] = on_map(at);
            marks.push([x, y, "alert".to_owned(), String::new()]);
        }
        page.list("marks", marks);
    }

    /// Who or what is under the crosshair.
    fn show_target(&self, world: &World, me: Entity, eye: &Spot, page: &mut Page) {
        if let Some(door) = welds::before(world, me, eye.turn.forward()) {
            if let Some(blast) = world.get::<Blast>(door) {
                let may = welds::may_cut(world, side_of(world, me));
                page.set("target", "Blast door");
                page.set(
                    "target-about",
                    match (may, blast.cut > 0.0) {
                        (false, _) => "Needs cutting torches".to_owned(),
                        (_, false) => "Hold the torch to it to cut it open".to_owned(),
                        _ => format!("Cut open. {:.0}%", blast.cut * 100.0),
                    },
                );
                page.set("target-part", format!("{:.2}", blast.cut));
                return;
            }
            let weld = world.get::<Weld>(door).copied().unwrap_or_default();
            let about = match (weld.shut, weld.done > 0.0) {
                (true, _) if weld.old => "Welded shut long ago. The torch cuts it open".to_owned(),
                (true, _) => "Welded shut until somebody breaks it. The torch cuts it open".to_owned(),
                _ if weld.full => "Two doors are welded already. Cut one of them open first".to_owned(),
                (_, true) => format!("Welding. {:.0}%", weld.done * 100.0),
                _ => "Hold the torch to it to weld it shut".to_owned(),
            };
            page.set("target", "Door");
            page.set("target-about", about);
            page.set(
                "target-part",
                format!(
                    "{:.2}",
                    if weld.old {
                        weld.done
                    } else if weld.shut {
                        weld.holds / welds::HOLDS
                    } else {
                        weld.done
                    }
                ),
            );
            return;
        }
        let space = world.derived_before::<Space>();
        let way = eye.turn.forward() * 26.0;
        let what = What::layers(layer::SOLID | layer::BODY).but(me);
        let hit = space.and_then(|space| space.ray(world, eye, way, what)).map(|hit| hit.entity);
        let side = side_of(world, me);
        let found = hit.filter(|who| side_of(world, *who) == side).and_then(|who| {
            let health = world.get::<Health>(who)?;
            let part = format!("{:.2}", (health.now / health.most.max(1.0)).clamp(0.0, 1.0));
            if let Some(building) = world.get::<Building>(who) {
                let about = match (building.done < 1.0, building.works) {
                    (true, _) if building.kind == kinds::POWER && building.done <= 0.0 => {
                        "No power for lights, doors and machines. Mend it with the torch".to_owned()
                    }
                    (true, _) if side == WARDENS => {
                        format!("Build it with the torch. {:.0}%", building.done * 100.0)
                    }
                    (true, _) => format!("Growing. {:.0}%", building.done * 100.0),
                    (_, false) => "No power".to_owned(),
                    _ if building.kind == kinds::POWER => {
                        "Runs the lights, the doors and the machines of a room".to_owned()
                    }
                    _ if building.level > 1 => format!("Level {}", building.level),
                    _ => String::new(),
                };
                return Some((kinds::plan(building.kind)?.name.to_owned(), about, part));
            }
            Some((name_of(world, me, who), String::new(), part))
        });
        let dead = hit.filter(|_| found.is_none()).and_then(|who| {
            let door = world.get::<das_doors::Leaf>(who)?.door;
            let near = world.get::<Spot>(door)?.at.distance(eye.at) < 5.0;
            let door = world.get::<das_doors::Door>(door)?;
            let about = if side == WARDENS {
                "No power. Push it open, or mend the power box of the room"
            } else {
                "No power. Push it open"
            };
            (near && !door.powered && !door.locked)
                .then(|| ("Door".to_owned(), about.to_owned(), String::new()))
        });
        let found = found.or(dead);
        let secret = found.is_none().then(|| secret(world, side, eye, hit)).flatten();
        page.set("tell", if secret.is_some() { "Tell your side" } else { "" });
        let (name, about, part) = found
            .or_else(|| {
                Some((
                    sights::name(secret?).to_owned(),
                    "Nobody else knows of it yet".to_owned(),
                    String::new(),
                ))
            })
            .unwrap_or_default();
        page.set("target", name);
        page.set("target-about", about);
        page.set("target-part", part);
    }

    /// What one's own side said lately, and what one can say.
    fn show_calls(&mut self, world: &World, me: Entity, seconds: f32, page: &mut Page) {
        let screen = &mut self.screen;
        screen.clock += f64::from(seconds);
        let shown: Vec<_> = screen.calls.shown(&PHRASES, screen.clock).collect();
        if let Some(call) = shown.iter().rfind(|call| call.said.by != me) {
            screen.caller = call.said.by;
        }
        page.list(
            "calls",
            shown.iter().map(|call| {
                let at = call.said.at;
                let room = if call.said.place.is_none() { 0 } else { map::room_at(at.x as f32, at.z as f32) };
                let what = sights::name(call.said.thing).to_owned();
                let room = if room == 0 { String::new() } else { uses::name(room, litter(world)).to_owned() };
                [name_of(world, me, call.said.by), call.phrase.says.clone(), what, room]
            }),
        );
        if self.menu == Menu::Say {
            let phrases = PHRASES.all().iter().zip(1..);
            page.list(
                "say",
                phrases.map(|(phrase, key)| {
                    [format!("say {}", phrase.number), phrase.says.clone(), key.to_string()]
                }),
            );
            let muted = |who| das_calls::is_muted(world, me, who);
            page.list(
                "mute",
                screen.can_mute(world).enumerate().map(|(number, who)| {
                    let does = if muted(who) { "Hear again" } else { "Do not hear" };
                    [format!("mute {number}"), does.to_owned(), name_of(world, me, who)]
                }),
            );
        }
    }

    /// Things in the world that are pointed out on the picture.
    fn show_marks(
        &mut self,
        world: &World,
        me: Entity,
        side: u32,
        eye: &Spot,
        seconds: f32,
        page: &mut Page,
    ) {
        let above = world.get_or_default::<Player>(me).oversees;
        let half = tan(self.field_of_view(above) / 2.0);
        let place = |at: DVec3| {
            let way = eye.turn.inverse().turn((at - eye.at).narrow());
            // Behind the eye, it goes to the edge that is nearer.
            let deep = (-way.z).max(0.05);
            let (x, y) = (way.x / (deep * half * self.aspect), way.y / (deep * half));
            let (x, y) = if way.z > 0.0 { (x.signum() * 0.92, -0.2) } else { (x, y) };
            let part = |at: f32| format!("{:.1}%", (at.clamp(-0.92, 0.92) * 0.5 + 0.5) * 100.0);
            // Health and rounds are in the lower corners.
            let lowest = if x.abs() > 0.6 && !above { -0.45 } else { -0.92 };
            [part(x), part(-y.max(lowest))]
        };
        let mut points: Vec<[String; 5]> = Vec::new();
        let team = world.view::<&Team>().find(|(_, team)| team.side == side);
        if let Some((_, team)) = team
            && team.calls_until > world.tick
        {
            let [x, y] = place(team.rally + DVec3::new(0.0, 1.2, 0.0));
            let far = team.rally.distance(eye.at);
            points.push([x, y, "rally".to_owned(), format!("{far:.0} m"), "Everyone here".to_owned()]);
        }
        let sent = world.view::<&Sent>().map(|(_, sent)| *sent).find(|sent| sent.until > world.tick);
        if let Some(sent) = sent.filter(|sent| sent.to.distance(eye.at) > 4.0) {
            let [x, y] = place(sent.to + DVec3::new(0.0, 1.2, 0.0));
            let far = sent.to.distance(eye.at);
            let words = "The overseer sends you here".to_owned();
            points.push([x, y, "sent".to_owned(), format!("{far:.0} m"), words]);
        }
        let screen = &mut self.screen;
        screen.next.think(world, me, side, seconds);
        screen.warned = (screen.warned - seconds).max(0.0);
        if screen.next.defends() && screen.warned == 0.0 {
            screen.sounds.push(if side == WARDENS { "alarm" } else { "alarm_brood" });
            screen.warned = 20.0;
        }
        let worst = screen.alerts.watch(world, side, seconds);
        if worst == Some("bad") && screen.warned == 0.0 {
            screen.sounds.push(if side == WARDENS { "alarm" } else { "alarm_brood" });
            screen.warned = 8.0;
        } else if worst == Some("good") {
            screen.sounds.push("done");
        }
        page.list(
            "alerts",
            screen.alerts.lines.iter().map(|line| {
                let [what, does] = line.words;
                [what.to_owned(), does.to_owned(), line.room.to_owned(), line.mark.to_owned()]
            }),
        );
        let until = (sent.map_or(0, |sent| sent.until), team.map_or(0, |(_, team)| team.calls_until));
        // Every new order counts anew, and an old one only runs out.
        if (until.0 > screen.ordered.0 || until.1 > screen.ordered.1) && !above {
            screen.sounds.push("ordered");
        }
        screen.ordered = until;
        for name in screen.sounds.drain(..) {
            page.play(name, das_client::Heard::default());
        }
        let next = self.screen.next.step.filter(|_| !above);
        page.set("next-does", next.map_or("", |step| step.does));
        let room = next.map_or("", |step| uses::name(step.room, litter(world)));
        let started = next.map_or(0.0, |step| crate::next::mended(world, &step));
        page.set(
            "next-room",
            if started > 0.0 { format!("{:.0}%", started * 100.0) } else { room.to_owned() },
        );
        let others = self.screen.next.others.iter().filter(|_| next.is_some());
        page.list(
            "next-others",
            others.map(|step| {
                let gives = studies::gift(step.room).map_or("", |(_, words)| words);
                [step.does.to_owned(), uses::name(step.room, litter(world)).to_owned(), gives.to_owned()]
            }),
        );
        if let Some(step) = next.filter(|step| step.at.distance(eye.at) > 6.0) {
            let [x, y] = place(step.at + DVec3::new(0.0, 1.6, 0.0));
            points.push([
                x,
                y,
                "next".to_owned(),
                format!("{:.0} m", step.at.distance(eye.at)),
                String::new(),
            ]);
        }
        for call in self.screen.calls.shown(&PHRASES, self.screen.clock) {
            if call.said.place != eye.place {
                continue;
            }
            let [x, y] = place(call.said.at);
            let far = call.said.at.distance(eye.at);
            let says = if call.said.thing == 0 { &call.phrase.says } else { sights::name(call.said.thing) };
            points.push([x, y, call.phrase.name.clone(), format!("{far:.0} m"), says.to_owned()]);
        }
        if !self.begun || self.screen.ended {
            // Nothing hides the title or the end.
            points.clear();
        }
        page.list("pins", apart(points));
        let percent = |at: f32| format!("{:.2}%", (at * 0.5 + 0.5) * 100.0);
        let rings = self.picked.iter().filter_map(|who| {
            let (x, y) = self.on_map(eye, world.get::<Spot>(*who)?.at)?;
            Some([percent(x), percent(-y)])
        });
        page.list("picked", rings.collect::<Vec<_>>());
        let wells = world.view::<(&Well, &Spot)>().filter(|_| above).filter_map(|(_, (well, spot))| {
            let (x, y) = self.on_map(eye, spot.at)?;
            let holds = crate::next::holds(world, side, spot.at).to_owned();
            Some([percent(x), percent(-y), holds, uses::name(well.room, litter(world)).to_owned()])
        });
        page.list("wells-named", wells.collect::<Vec<_>>());
        let from = self.drawn_from.unwrap_or(self.pointer);
        let to = self.pointer;
        page.show("draws", self.drawn_from.is_some());
        page.set("box-left", percent(from.0.min(to.0)));
        page.set("box-top", percent(-from.1.max(to.1)));
        page.set("box-wide", format!("{:.2}%", (from.0 - to.0).abs() * 50.0));
        page.set("box-high", format!("{:.2}%", (from.1 - to.1).abs() * 50.0));
        for blow in &mut self.screen.blows {
            blow.1 -= seconds * 1.1;
        }
        self.screen.blows.retain(|blow| blow.1 > 0.0);
        let turned = |from: DVec3| {
            let way: Vec3 = eye.turn.inverse().turn((from - eye.at).narrow());
            das_math::atan2(way.x, -way.z).to_degrees()
        };
        page.list(
            "blows",
            self.screen
                .blows
                .iter()
                .map(|(from, left)| [format!("{:.0}deg", turned(*from)), format!("{left:.2}")]),
        );
    }
}

fn show_board(world: &World, me: Entity, page: &mut Page) {
    for (side, name) in [(WARDENS, "board-wardens"), (BROOD, "board-brood")] {
        let mut scores: Vec<Score> =
            world.view::<&Score>().map(|(_, score)| *score).filter(|score| score.side == side).collect();
        scores.sort_by_key(|score| (std::cmp::Reverse(score.kills), score.deaths, score.name));
        page.list(
            name,
            scores.iter().map(|score| {
                let own = score.player == me;
                let name = if own { "You" } else { kinds::name(score.name) };
                let mark = if own {
                    "me"
                } else if score.bot {
                    "bot"
                } else {
                    ""
                };
                let kind = if score.bot { "bot" } else { "" };
                let count = |value: u32| value.to_string();
                [name.to_owned(), kind.to_owned(), count(score.kills), count(score.deaths), mark.to_owned()]
            }),
        );
    }
}

/// Marks that are at the same place on the screen would print their words over each other. The one that says more stays, and
/// where both say something, the later one goes below.
fn apart(points: Vec<[String; 5]>) -> Vec<[String; 5]> {
    /// Parts of the screen's width and height, in percent, that a mark with its words takes.
    const WIDE: f32 = 6.0;
    const HIGH: f32 = 7.5;
    let part = |text: &str| text.trim_end_matches('%').parse::<f32>().unwrap_or(0.0);
    let mut kept: Vec<[String; 5]> = Vec::new();
    let (told, silent): (Vec<_>, Vec<_>) = points.into_iter().partition(|point| !point[4].is_empty());
    for mut point in told.into_iter().chain(silent) {
        let meets = |point: &[String; 5], kept: &[[String; 5]]| {
            kept.iter().any(|other| {
                (part(&point[0]) - part(&other[0])).abs() < WIDE
                    && (part(&point[1]) - part(&other[1])).abs() < HIGH
            })
        };
        if point[4].is_empty() && meets(&point, &kept) {
            continue;
        }
        for _ in 0..4 {
            if !meets(&point, &kept) {
                break;
            }
            point[1] = format!("{:.1}%", (part(&point[1]) + HIGH).min(96.0));
        }
        kept.push(point);
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_do_not_print_over_each_other() {
        let mark = |x: &str, y: &str, says: &str| [x, y, "", "5 m", says].map(str::to_owned);
        let shown = apart(vec![
            mark("10.0%", "50.0%", ""),
            mark("10.4%", "51.0%", "Build here"),
            mark("11.0%", "52.0%", "Hold this place"),
            mark("60.0%", "50.0%", ""),
        ]);
        let says: Vec<_> = shown.iter().map(|mark| mark[4].as_str()).collect();
        assert_eq!(
            says,
            ["Build here", "Hold this place", ""],
            "the silent one at the same place is left out"
        );
        assert_eq!(shown[1][1], "59.5%");
        assert_eq!(shown[2][0], "60.0%");
    }
}
