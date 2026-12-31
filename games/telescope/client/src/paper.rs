//! Local presentation only. Jobs, equipment and correspondence come from the owner snapshot.
use das_client::{Controls, Heard, Page};
use das_entity::{Entity, World};
use das_math::{Quat, Vec3};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Body, Pack, Scene, named};
use std::{collections::VecDeque, f32::consts::FRAC_PI_2};
use telescope_shared::{
    GuideCommand as Cmd,
    gear::IMPORT,
    goto_pad::ALIGN_STARS,
    items::{self, GearItem},
    story::*,
};

const CLIP: Vec3 = Vec3::new(10.19, 0.857, -1.04);
const SLIP: Vec3 = Vec3::new(10.16, 0.857, -0.77);
const BOX: Vec3 = Vec3::new(10.156, 0.857, -0.45);
const BED: Vec3 = Vec3::new(-6.68, 0.94, -16.);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Station {
    Mailbox,
    Clipboard,
    Catalogue,
    Parcel,
    Bed,
}

impl Station {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mailbox => "Check mailbox",
            Self::Clipboard => "Read clipboard",
            Self::Catalogue => "Order slip",
            Self::Parcel => "Open parcel",
            Self::Bed => "Sleep",
        }
    }

    fn bounds(self) -> (Vec3, Vec3) {
        match self {
            Self::Mailbox => (MAILBOX + Vec3::new(-0.12, 1.21, 0.), Vec3::new(0.53, 0.31, 0.24)),
            Self::Clipboard => (CLIP + Vec3::Y * 0.014, Vec3::new(0.32, 0.028, 0.23)),
            Self::Catalogue => (SLIP + Vec3::Y * 0.003, Vec3::new(0.11, 0.006, 0.22)),
            Self::Parcel => (BOX + Vec3::Y * 0.11, Vec3::new(0.28, 0.22, 0.364)),
            Self::Bed => (BED, Vec3::new(2.06, 0.16, 1.74)),
        }
    }

    pub fn hit(world: &World, player: Entity, eye: Spot, c: Campaign) -> Option<Self> {
        let space = world.derived_before::<Space>()?;
        let ray = eye.turn.forward();
        let what = What::layers(layer::SOLID).but(player);
        [Self::Mailbox, Self::Clipboard, Self::Catalogue, Self::Parcel, Self::Bed]
            .into_iter()
            .filter(|&s| s != Self::Parcel || c.parcel & PARCEL_READY != 0)
            .filter_map(|s| {
                let (at, size) = s.bounds();
                let t = items::ray_obb(eye.at.narrow(), ray, at, Quat::NONE, size, 0.024, 2.05)?;
                space.ray(world, &eye, ray * (t - 0.01).max(0.), what).is_none().then_some((s, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(s, _)| s)
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Sheet {
    #[default]
    Closed,
    Opening,
    Mail,
    Archive,
    Clipboard,
    Order,
    Bed,
    Dusk,
    Reset,
}

#[derive(Default)]
pub struct Reader {
    pub pack: Pack,
    pub target: Option<Station>,
    sheet: Sheet,
    elapsed: f32,
    door: f32,
    flag: Option<f32>,
    hint: bool,
    cue: bool,
}

impl Reader {
    pub fn open(&self) -> bool {
        self.sheet != Sheet::Closed
    }

    pub fn confirm_reset(&mut self) {
        self.sheet = Sheet::Reset;
    }

    pub fn activate(&mut self, station: Station, queue: &mut VecDeque<Cmd>) {
        self.elapsed = 0.;
        self.hint = false;
        self.sheet = match station {
            Station::Mailbox => Sheet::Opening,
            Station::Clipboard => Sheet::Clipboard,
            Station::Catalogue => Sheet::Order,
            Station::Parcel => {
                queue.push_back(Cmd::OpenParcel);
                Sheet::Closed
            }
            Station::Bed => Sheet::Bed,
        };
    }

    pub fn input(&mut self, controls: &Controls, guided: bool, queue: &mut VecDeque<Cmd>) {
        if self.sheet == Sheet::Dusk {
            return;
        }
        if controls.struck.contains("Escape") {
            self.sheet = Sheet::Closed;
            return;
        }
        for action in &controls.asked {
            let command = match (self.sheet, action.as_str()) {
                (_, "paper_close") => {
                    self.sheet = Sheet::Closed;
                    return;
                }
                (Sheet::Reset, "story_reset") => Cmd::BeginAgain,
                (Sheet::Mail, "story_accept") => Cmd::AcceptMission,
                (Sheet::Mail, "story_archive") => {
                    self.sheet = Sheet::Archive;
                    return;
                }
                (Sheet::Archive, "story_mail") => {
                    self.sheet = Sheet::Mail;
                    return;
                }
                (Sheet::Clipboard, "story_sign") => Cmd::SignTag,
                (Sheet::Clipboard, "story_hint") if guided => {
                    self.hint = true;
                    return;
                }
                (Sheet::Clipboard, "story_insert" | "story_power") => {
                    queue.push_back(if action == "story_insert" {
                        Cmd::ToggleLaserInserted
                    } else {
                        Cmd::ToggleLaserPower
                    });
                    return;
                }
                (Sheet::Clipboard, "story_order") => {
                    self.sheet = Sheet::Order;
                    return;
                }
                (Sheet::Order, action)
                    if let Some(n) = action.strip_prefix("story_buy ")
                        && let Ok(part) = n.parse::<u8>()
                        && CATALOGUE.iter().any(|&(id, _)| id == u32::from(part)) =>
                {
                    queue.push_back(Cmd::OrderItem(part));
                    return;
                }
                (Sheet::Bed, "story_sleep") => {
                    self.sheet = Sheet::Dusk;
                    self.cue = true;
                    self.elapsed = 0.;
                    queue.push_back(Cmd::Sleep);
                    return;
                }
                _ => continue,
            };
            self.sheet = Sheet::Closed;
            queue.push_back(command);
            return;
        }
    }

    pub fn animate(&mut self, c: Campaign, dt: f32, queue: &mut VecDeque<Cmd>) {
        if self.open() {
            self.elapsed += dt;
        }
        if self.sheet == Sheet::Opening && self.elapsed >= 0.95 {
            queue.push_back(Cmd::CheckMailbox);
            self.sheet = Sheet::Mail;
        }
        if self.sheet == Sheet::Dusk && self.elapsed >= 1.45 {
            self.sheet = Sheet::Closed;
        }
        let opening = matches!(self.sheet, Sheet::Opening | Sheet::Mail | Sheet::Archive);
        self.door = (self.door + if opening { dt * 3.5 } else { -dt * 3.5 }).clamp(0., 1.);
        let up = f32::from(c.mailbox_state == UNREAD);
        let flag = self.flag.get_or_insert(up);
        *flag += (up - *flag).clamp(-dt * 3., dt * 3.);
    }

    pub fn draw(&self, scene: &mut Scene, c: Campaign) {
        let face = Quat::around(Vec3::Y, -FRAC_PI_2);
        let swing = |t: f32| face * Quat::around(Vec3::X, FRAC_PI_2 * t * t * (3. - 2. * t));
        let mut put = |name: &str, index, origin: Vec3, turn: Quat| {
            let at = origin - scene.eye.at.narrow();
            if let Some(mesh) = self.pack.mesh(name, at.length()) {
                scene.bodies.push(Body {
                    id: named(name, index),
                    mesh,
                    at,
                    turn: turn * IMPORT,
                    casts: true,
                    ..Default::default()
                });
            }
        };
        // Blender (x,y,z) millimetres become (x,z,-y) metres before yard rotation.
        put("mailbox_post", 0, MAILBOX, face);
        put("mailbox_door", 0, MAILBOX + face.turn(Vec3::new(0., 1.099, 0.370)), swing(self.door));
        put(
            "mailbox_flag",
            0,
            MAILBOX + face.turn(Vec3::new(0.108, 1.19, 0.24)),
            swing(self.flag.unwrap_or_default()),
        );
        if c.mailbox_state == UNREAD {
            put("mail_envelope", 0, MAILBOX + face.turn(Vec3::new(0., 1.103, 0.233)), Quat::NONE);
        }
        put("workbench_clipboard", 0, CLIP, face);
        put("mail_envelope", 1, SLIP, face);
        if c.parcel & PARCEL_READY != 0 {
            put("delivery_parcel", 0, BOX, face);
        }
    }

    pub fn show(&mut self, world: &World, page: &mut Page, c: Campaign, guided: bool) {
        let name = match self.sheet {
            Sheet::Closed | Sheet::Opening => "",
            Sheet::Archive => "archive",
            Sheet::Mail => "mail",
            Sheet::Clipboard => "clip",
            Sheet::Order => "order",
            Sheet::Bed => "bed",
            Sheet::Dusk => "dusk",
            Sheet::Reset => "reset",
        };
        page.set("paper", name);
        if !self.open() {
            return;
        }
        if std::mem::take(&mut self.cue) {
            page.play("owl", Heard { loud: 0.45, ..Default::default() });
        }
        page.set("evening", c.evening.to_string());
        page.set("cash", format!("${}", c.cash));
        let paid = c.facts & PAID != 0;
        page.show("signed", c.job_stage == SIGNED);
        page.show("active", c.job_stage == ACTIVE);
        page.show("pending_order", c.parcel != 0 && c.parcel & PARCEL_READY == 0);
        match self.sheet {
            Sheet::Mail | Sheet::Archive | Sheet::Clipboard => {
                if self.sheet == Sheet::Archive
                    && let Some(id) = world.only::<Campaign>()
                {
                    let log = world.list::<LogPage>(id);
                    page.show("has_pages", !log.is_empty());
                    page.list(
                        "story_log",
                        log.iter().rev().filter_map(|entry| {
                            let target = telescope_shared::guide::TARGETS.get(usize::from(entry.target))?;
                            Some([format!(
                                "Evening {} · {} · {:.0}×",
                                entry.evening, target.name, entry.power
                            )])
                        }),
                    );
                }
                let mut lines = TAG.lines();
                page.set("ticket", lines.next().unwrap_or_default());
                page.set("symptom", lines.next().unwrap_or_default());
                page.set("instruction", lines.next().unwrap_or_default());
                page.set("letter", LETTER);
                page.set("mail_body", c.mail());
                page.show("past_return", c.facts & PAST_RETURN != 0);
                page.set("past_note", Campaign { facts: RETURNED, ..Default::default() }.mail());
                page.set(
                    "mail_heading",
                    if paid {
                        "Payment enclosed"
                    } else if c.facts & RETURNED != 0 {
                        "A second look"
                    } else {
                        "A letter from Margit"
                    },
                );
                page.show("offer", !paid && c.job == 0);
                page.show("can_accept", !paid && c.job == 0 && c.facts & OPENED != 0);
                page.show("maya", c.job == MAYA);
                page.show("show_hint", guided && self.hint);
                page.show("ask_hint", guided && !self.hint);
                if self.sheet == Sheet::Clipboard
                    && let Some(tube) = world.only::<Customer>()
                {
                    let laser = world.get_or_default::<TubeCondition>(tube).laser;
                    page.show(
                        "laser_controls",
                        c.job_stage == ACTIVE
                            && items::on_workbench(world, tube)
                            && items::fitted_eyepiece(world, tube).is_none(),
                    );
                    page.set(
                        "loan_laser",
                        if laser & INSERTED != 0 { "Remove laser" } else { "Insert laser" },
                    );
                    page.show("loan_inserted", laser & INSERTED != 0);
                    page.set("loan_power", if laser & POWERED != 0 { "Switch off" } else { "Switch on" });
                    let state = world.get_or_default::<Customer>(tube).state;
                    let star = usize::from(state & !REFOCUSED);
                    let rings = star != 0;
                    let mounted = items::mounted_dob(world) == Some(tube);
                    let high = items::fitted_eyepiece(world, tube)
                        .and_then(|e| world.get::<GearItem>(e))
                        .is_some_and(|g| {
                            items::tube_magnification(
                                items::PART_BIG_TUB_8,
                                g.kind,
                                items::fitted_barlow(world, tube).is_some(),
                            ) >= telescope_shared::repair_sim::STAR_TEST_MIN_MAGNIFICATION
                        });
                    let star_name = ALIGN_STARS.get(star.wrapping_sub(1)).map_or("Bright star", |s| s.name);
                    page.list(
                        "checks",
                        [
                            ("Mounted".to_owned(), mounted || rings),
                            (format!("{star_name} centered"), rings),
                            ("≥100×".to_owned(), high || rings),
                            ("Rings examined".to_owned(), rings),
                            ("Refocused".to_owned(), state & REFOCUSED != 0),
                        ]
                        .map(|(text, done)| [text, if done { "✓" } else { "○" }.to_owned()]),
                    );
                }
            }
            Sheet::Order => {
                page.list(
                    "catalogue",
                    CATALOGUE.map(|(kind, price)| {
                        let name = match kind {
                            items::PART_FILTER_MOON => "ND25 Moon Filter",
                            items::PART_EYEPIECE_13 => "13 mm 82° Eyepiece",
                            _ => "2× Barlow",
                        };
                        let status = if c.owns(kind) {
                            "In shed"
                        } else if u32::from(c.parcel & !PARCEL_READY) == kind {
                            if c.parcel & PARCEL_READY != 0 { "On bench" } else { "Ordered" }
                        } else if c.parcel != 0 {
                            "Wait for parcel"
                        } else if c.cash < price {
                            "Save up"
                        } else {
                            ""
                        };
                        [
                            name.to_owned(),
                            format!("${price}"),
                            status.to_owned(),
                            if status.is_empty() { format!("story_buy {kind}") } else { String::new() },
                        ]
                    }),
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_physics::Solid;
    use telescope_shared::{patio_props, yard};

    #[test]
    fn room_for_mail_and_deliveries() {
        let mut obstacles = yard::layout();
        obstacles.extend(yard::house_prop_solids());
        obstacles.extend(patio_props::COLLIDERS.iter().map(|&(middle, size)| Solid {
            middle,
            size,
            ..Default::default()
        }));
        obstacles.extend(items::PARTS.iter().map(|p| Solid {
            middle: p.home_at + p.home_turn.turn(p.middle),
            turn: p.home_turn,
            size: p.size,
            ..Default::default()
        }));
        // Include the entire sweep of the door, pull and flag.
        for (middle, size) in [
            (MAILBOX + Vec3::new(-0.24, 0.71, 0.), Vec3::new(0.78, 1.42, 0.24)),
            Station::Clipboard.bounds(),
            Station::Catalogue.bounds(),
            Station::Parcel.bounds(),
        ] {
            for other in &obstacles {
                let half = (other.turn.right().abs() * other.size.x
                    + other.turn.up().abs() * other.size.y
                    + other.turn.forward().abs() * other.size.z)
                    * 0.5;
                let overlap = half + size * 0.5 - (middle - other.middle).abs();
                assert!(
                    overlap.x.min(overlap.y).min(overlap.z) <= 0.00001,
                    "{middle:?} hits {:?} by {overlap:?}",
                    other.middle
                );
            }
            obstacles.push(Solid { middle, size, ..Default::default() });
        }
    }
}
