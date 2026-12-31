//! Server rules for the single-player Story yard. No campaign means Free Play.
use das_entity::{Entity, World};
use das_net::{Everywhere, OwnedBy};
use das_place::Spot;
use telescope_shared::{
    Aim, GuideCommand as Cmd, IssuedCommand, Observing, WorldTarget,
    house_state::HouseLights,
    items::{self, GearItem},
    optics_sim::RigOptics,
    seasons::{NightConfig, OCT_21_2020_UNIX_S},
    story::*,
    tools::{self, FieldTools},
};

mod observation;
pub use observation::observe;

const STARTER: [u32; 5] = [
    items::PART_DOB_BASE,
    items::PART_BIG_TUB_8,
    items::PART_FINDER_850,
    items::PART_EYEPIECE_32,
    items::PART_EYEPIECE_9,
];

#[derive(Clone, Copy, Default)]
pub struct Mode {
    owner: Option<Entity>,
}

impl Mode {
    pub fn current(world: &World) -> Self {
        Self { owner: world.only::<Campaign>().map(|id| world.get_or_default::<OwnedBy>(id).player) }
    }

    pub fn sandbox(self) -> bool {
        self.owner.is_none()
    }

    pub fn controls(self, player: Entity) -> bool {
        self.owner.is_none_or(|owner| owner == player)
    }

    pub fn allows_target(self, target: Option<WorldTarget>) -> bool {
        self.sandbox()
            || !matches!(
                target,
                Some(
                    WorldTarget::Workbench
                        | WorldTarget::Binoculars
                        | WorldTarget::Item(items::ItemAction::SlewGoto(_))
                )
            )
    }

    /// Decide before executing *any* reset or sandbox input in this batch.
    pub fn starting(self, world: &World, issued: &[IssuedCommand]) -> Option<Entity> {
        let mut players = world.view::<&Aim>();
        let (player, _) = players.next()?;
        if players.next().is_some() {
            return None;
        }
        let start = if self.sandbox() { Cmd::StartStory } else { Cmd::BeginAgain };
        (self.controls(player) && issued.iter().any(|c| c.player == player && c.command == start))
            .then_some(player)
    }

    /// Consume Story requests, retaining only commands allowed through to the ordinary yard.
    pub fn dispatch(self, world: &mut World, root: Entity, issued: &mut Vec<IssuedCommand>) {
        issued.retain(|event| {
            if self.sandbox() {
                return !(2300..2400).contains(&event.command.pack());
            }
            if !self.controls(event.player) {
                return false;
            }
            match event.command {
                Cmd::SelectTarget(_)
                | Cmd::ClearTarget
                | Cmd::SetGuideOpen(_)
                | Cmd::StandUp
                | Cmd::ToggleFlashlight
                | Cmd::ToggleCompass => true,
                command => {
                    handle(world, root, command);
                    false
                }
            }
        });
    }

    pub fn clock_running(self, world: &mut World, obs: Observing) -> bool {
        let Some((id, mut c)) = campaign(world) else { return true };
        if c.phase != OBSERVING
            && c.phase != CLOSING
            && self.controls(obs.player)
            && world.get::<Aim>(obs.player).is_some_and(|a| a.view == 2)
        {
            c.phase = OBSERVING;
            world.insert(id, c);
        }
        c.phase == OBSERVING
    }
}

/// Called after clearing transient yard state, only for a sole local player.
pub fn start(world: &mut World, root: Entity, player: Entity) {
    let Some(place) = world.get::<Spot>(root).map(|s| s.place) else { return };
    if let Some(id) = world.only::<Campaign>() {
        world.despawn(id);
    }
    let mut gear: Vec<_> = world.view::<&GearItem>().map(|(e, _)| e).collect();
    gear.sort_unstable();
    for e in gear {
        world.despawn(e);
    }
    let mut c = Campaign {
        seed: 20201021,
        evening: 1,
        chapter: 1,
        sites: 1,
        night_unix_s: OCT_21_2020_UNIX_S as u64,
        mailbox_state: UNREAD,
        tools: HEADLAMP | TORCH | COMPASS,
        loans: LENT_LASER,
        ..Default::default()
    };
    for kind in STARTER {
        items::spawn_part(world, place, kind);
        c.owned_parts |= 1 << kind;
    }
    world.insert(
        root,
        FieldTools {
            headlamp_owned: true,
            spare: tools::TOOLS_FLASHLIGHT_OWNED | tools::TOOLS_COMPASS_OWNED,
            ..Default::default()
        },
    );
    world.spawn((OwnedBy { player }, Everywhere {}, c));
}

fn handle(world: &mut World, root: Entity, command: Cmd) {
    let Some((id, mut c)) = campaign(world) else { return };
    let Some(place) = world.get::<Spot>(root).map(|s| s.place) else { return };
    match command {
        Cmd::CheckMailbox => {
            c.mailbox_state = 0;
            c.facts |= OPENED;
        }
        Cmd::AcceptMission if c.job == 0 && c.facts & (OPENED | PAID) == OPENED => {
            let tube = items::spawn_part(world, place, items::PART_BIG_TUB_8);
            // The primary was jarred in transit. Leave all three screws at mid travel.
            world.insert(
                tube,
                TubeCondition {
                    collim_x: 7.2,
                    collim_y: -3.12,
                    finder_x: 0.,
                    finder_y: 0.,
                    laser: INSERTED | POWERED,
                    ..Default::default()
                },
            );
            world.insert(tube, Customer { job: MAYA, ..Default::default() });
            items::return_to_storage(world, tube);
            c.job = MAYA;
            c.job_stage = ACTIVE;
            c.phase = SETUP;
        }
        Cmd::ToggleLaserInserted | Cmd::ToggleLaserPower if c.loans & LENT_LASER != 0 => {
            if let Some(tube) = world.only::<Customer>()
                && world.get::<GearItem>(tube).is_some_and(|g| g.state == items::STATE_HOME)
                && items::fitted_eyepiece(world, tube).is_none()
                && let Some(mut condition) = world.get_mut::<TubeCondition>(tube)
            {
                if command == Cmd::ToggleLaserInserted {
                    condition.laser = if condition.laser == 0 { INSERTED } else { 0 };
                } else if condition.laser & INSERTED != 0 {
                    condition.laser ^= POWERED;
                }
            }
        }
        Cmd::SignTag if c.job_stage == ACTIVE => {
            c.job_stage = SIGNED;
            c.phase = CLOSING;
        }
        Cmd::Sleep => {
            if c.job_stage == SIGNED {
                collect(world, root, &mut c);
            }
            if c.parcel != 0 {
                c.parcel |= PARCEL_READY;
            }
            c.evening = c.evening.saturating_add(1);
            c.night_unix_s += 86400;
            c.phase = WORKSHOP;
            let mut config = NightConfig::default();
            config.set_real_tonight(c.night_unix_s as f64);
            world.insert(root, config);
            if let Some(mut lights) = world.get_mut::<HouseLights>(root) {
                lights.elapsed = 0.;
            }
            if let Some(mut tools) = world.get_mut::<FieldTools>(root) {
                tools.set_logged_mask(0);
            }
            let obs = world.get_or_default::<Observing>(root);
            if let Some(mut aim) = world.get_mut::<Aim>(obs.player) {
                *aim = Aim::default();
            }
            world.insert(root, Observing::default());
        }
        Cmd::OrderItem(part) if c.parcel == 0 && !c.owns(u32::from(part)) => {
            if let Some(&(_, price)) = CATALOGUE.iter().find(|&&(kind, _)| kind == u32::from(part))
                && let Some(balance) = c.cash.checked_sub(price)
            {
                c.cash = balance;
                c.parcel = part;
            }
        }
        Cmd::OpenParcel if c.parcel & PARCEL_READY != 0 => {
            let kind = u32::from(c.parcel & !PARCEL_READY);
            items::spawn_part(world, place, kind);
            c.owned_parts |= 1 << kind;
            c.parcel = 0;
        }
        _ => return,
    }
    world.insert(id, c);
}

fn return_accessories(world: &mut World, root: Entity, parent: Entity) {
    for (child, gear) in items::fitted_children(world, parent) {
        return_accessories(world, root, child);
        if items::is_eyepiece(gear.kind)
            && let Some(mut view) = world.get_mut::<RigOptics>(root)
        {
            view.set_filter(gear.kind, 0);
        }
        items::return_to_storage(world, child);
    }
}

fn collect(world: &mut World, root: Entity, c: &mut Campaign) {
    let Some(tube) = world.only::<Customer>() else { return };
    let Some(customer) = world.get::<Customer>(tube).copied() else { return };
    if customer.job != c.job {
        return;
    }
    let Some(condition) = world.get::<TubeCondition>(tube).copied() else { return };
    let error = condition.error_arcmin();
    return_accessories(world, root, tube);
    c.mailbox_state = UNREAD;
    if error <= 3. {
        let bonus = error <= 0.8 && customer.state & REFOCUSED != 0;
        c.cash += if bonus { 240 } else { 180 };
        c.facts = (c.facts & !RETURNED) | PAID | if bonus { BONUS } else { 0 };
        c.trust += 1;
        c.job = 0;
        c.job_stage = 0;
        world.despawn(tube);
    } else {
        c.facts |= RETURNED;
        c.job_stage = ACTIVE;
        items::return_to_storage(world, tube);
        world.insert(tube, Customer { state: 0, ..customer });
        world.insert(tube, TubeCondition { laser: INSERTED | POWERED, ..condition });
    }
}

/// A tube on the bench must not cool or collect dew with the tube outside.
pub fn update_conditions(world: &mut World, active: Entity, optics: &mut RigOptics, dt: f32, weather: u8) {
    let tubes: Vec<_> = world
        .view::<(&Spot, &GearItem, &TubeCondition)>()
        .map(|(id, (spot, gear, condition))| (id, spot.at.narrow(), items::cap_on(gear), *condition))
        .collect();
    for (id, at, capped, mut condition) in tubes {
        let mut view = *optics;
        condition.project(&mut view);
        view.tick_environment_with_weather(dt, telescope_shared::lessons::is_outdoors(at), capped, weather);
        condition.dew = view.dew_fraction;
        condition.mirror_delta_c = view.mirror_delta_c;
        world.insert(id, condition);
        if id == active {
            *optics = view;
        }
    }
}
