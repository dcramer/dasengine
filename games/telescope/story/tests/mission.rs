use das_entity::{Entity, World};
use das_game::new_world;
use das_math::{Vec3, sin_cos};
use das_net::{Everywhere, OwnedBy};
use das_place::{Place, Spot};
use telescope_shared::{
    Aim, GuideCommand as Cmd, IssuedCommand, Observing, Telescope,
    goto_pad::ALIGN_STARS,
    house_state::HouseLights,
    items::*,
    sky::{self, DEG, SkyState},
    story::*,
};
use telescope_story::{Mode, observe, start};

struct Yard {
    world: World,
    player: Entity,
    root: Entity,
    tube: Entity,
}

impl Yard {
    fn new() -> Self {
        let mut world = new_world::<Telescope>();
        let place = world.spawn((Place::default(),));
        let spot = Spot { place, ..Default::default() };
        let player = world.spawn((spot, Aim::default()));
        let root = world.spawn((spot, HouseLights::default(), Observing::default()));
        start(&mut world, root, player);
        let (id, c) = campaign(&world).unwrap();
        assert_eq!(world.get::<OwnedBy>(id).unwrap().player, player);
        assert!(world.get::<Everywhere>(id).is_some());
        assert_eq!(c.owned_parts.count_ones(), 5);
        let mut yard = Self { world, player, root, tube: Entity::NONE };
        yard.send(Cmd::CheckMailbox);
        yard.send(Cmd::AcceptMission);
        yard.tube = yard.world.only::<Customer>().unwrap();
        yard
    }

    fn send(&mut self, command: Cmd) {
        assert_eq!(Cmd::from_packed(command.pack()), command);
        let mut issued = vec![IssuedCommand { player: self.player, command }];
        Mode::current(&self.world).dispatch(&mut self.world, self.root, &mut issued);
        assert!(issued.is_empty());
    }

    fn state(&self) -> Campaign {
        campaign(&self.world).unwrap().1
    }
    fn condition(&self) -> TubeCondition {
        *self.world.get(self.tube).unwrap()
    }

    fn mount_and_test(&mut self) {
        let w = &mut self.world;
        let base = find_kind(w, PART_DOB_BASE).unwrap();
        assert!(pick_up(w, self.player, base));
        assert!(place_base(w, self.player, base, Vec3::ZERO, 0.));
        assert!(pick_up(w, self.player, self.tube));
        assert!(fit_item(w, self.player, self.tube, base));
        assert!(toggle_cap(w, self.tube));
        for kind in [PART_EYEPIECE_9, PART_FINDER_850] {
            let item = find_kind(w, kind).unwrap();
            assert!(pick_up(w, self.player, item));
            assert!(fit_item(w, self.player, item, self.tube));
        }
        let sky = SkyState::epoch();
        let (az, alt) = sky::angles(ALIGN_STARS[0].world_dir(&sky));
        let ep = fitted_eyepiece(w, self.tube).unwrap();
        let obs = Observing { player: self.player, tube: self.tube };
        w.insert(self.root, obs);
        for d in [1., 0.] {
            let focus_mm = best_focus_mm(PART_EYEPIECE_9) + d;
            w.get_mut::<GearItem>(ep).unwrap().focus_mm = focus_mm;
            let aim = Aim { view: 2, az, alt, eyepiece: PART_EYEPIECE_9, focus_mm, ..Default::default() };
            w.insert(self.player, aim);
            observe(w, obs, aim, &sky, 0);
        }
        assert_ne!(w.get::<Customer>(self.tube).unwrap().state & REFOCUSED, 0);
    }

    fn repair(&mut self, goal: f32) {
        // Follow the live return spot with actual eighth turns. Stop at the
        // requested radius, or deliberately turn away for a worse repair.
        let mut condition = self.condition();
        for _ in 0..32 {
            let mut best = condition;
            let distance = |c: TubeCondition| (c.error_arcmin() - goal).abs();
            for k in 0..3 {
                for cw in [true, false] {
                    let mut candidate = condition;
                    if candidate.turn_primary(k, cw) && distance(candidate) < distance(best) {
                        best = candidate;
                    }
                }
            }
            if distance(best) >= distance(condition) {
                break;
            }
            condition = best;
        }
        self.world.insert(self.tube, condition);
    }
}

#[test]
fn all_192_repairs_grade_the_collected_tube_in_either_order() {
    let mut cases = 0;
    for direction in 0..8 {
        let (y, x) = sin_cos(direction as f32 * 45. * DEG);
        for initial in [4., 8., 12.] {
            for (goal, pay) in [(0., 240), (2., 180), (initial, 0), (initial + 3., 0)] {
                for sky_first in [true, false] {
                    let mut yard = Yard::new();
                    yard.world.insert(
                        yard.tube,
                        TubeCondition { collim_x: x * initial, collim_y: y * initial, ..yard.condition() },
                    );
                    if sky_first {
                        yard.mount_and_test();
                    }
                    yard.repair(goal);
                    if !sky_first {
                        yard.mount_and_test();
                    }
                    let final_state = yard.condition();
                    assert!((final_state.error_arcmin() - goal).abs() < 0.6);
                    yard.send(Cmd::SignTag);
                    assert_eq!(yard.state().cash, 0);
                    yard.send(Cmd::Sleep);
                    let c = yard.state();
                    assert_eq!((c.cash, c.evening, c.mailbox_state), (pay, 2, UNREAD));
                    assert_eq!(c.facts & BONUS != 0, pay == 240);
                    for kind in [PART_EYEPIECE_9, PART_FINDER_850] {
                        let w = &yard.world;
                        let gear = w.get::<GearItem>(find_kind(w, kind).unwrap()).unwrap();
                        assert_eq!((gear.state, gear.parent), (STATE_HOME, Entity::NONE));
                    }
                    if pay == 0 {
                        assert_eq!(c.job_stage, ACTIVE);
                        assert_eq!(yard.condition().primary(), final_state.primary());
                        assert_eq!(yard.condition().error_arcmin(), final_state.error_arcmin());
                        yard.repair(0.);
                        yard.send(Cmd::SignTag);
                        yard.send(Cmd::Sleep);
                        assert_eq!(yard.state().cash, 180);
                    } else {
                        assert!(!yard.world.is_alive(yard.tube));
                        yard.send(Cmd::AcceptMission);
                        yard.send(Cmd::SignTag);
                        yard.send(Cmd::Sleep);
                        assert_eq!(yard.state().cash, pay);
                    }
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 192);
}

#[test]
fn prices_ownership_delivery_and_exact_grade_boundaries() {
    for (error, pay) in [(0.8, 240), (0.801, 180), (3., 180), (3.001, 0)] {
        let mut yard = Yard::new();
        yard.mount_and_test();
        yard.world.insert(yard.tube, TubeCondition { collim_x: error, ..Default::default() });
        yard.send(Cmd::SignTag);
        yard.send(Cmd::Sleep);
        assert_eq!(yard.state().cash, pay);
    }
    for bonus in [false, true] {
        for first in 0..3 {
            for second in 0..3 {
                if first == second {
                    continue;
                }
                let mut yard = Yard::new();
                yard.send(Cmd::OrderItem(PART_FILTER_MOON as u8));
                assert_eq!(yard.state().parcel, 0);
                assert_eq!(yard.state().loans, LENT_LASER);
                yard.repair(0.);
                if bonus {
                    yard.mount_and_test();
                }
                yard.send(Cmd::SignTag);
                yard.send(Cmd::Sleep);
                let mut balance = if bonus { 240 } else { 180 };
                for index in [first, second, 3 - first - second] {
                    let (part, price) = CATALOGUE[index];
                    let order = Cmd::OrderItem(part as u8);
                    yard.send(order);
                    yard.send(order);
                    yard.send(Cmd::OpenParcel);
                    assert!(!yard.state().owns(part));
                    if balance >= price {
                        balance -= price;
                    }
                    assert_eq!(yard.state().cash, balance);
                    yard.send(Cmd::Sleep);
                    yard.send(Cmd::OpenParcel);
                    yard.send(Cmd::OpenParcel);
                    yard.send(order);
                    let count = yard.world.view::<&GearItem>().filter(|(_, g)| g.kind == part).count();
                    assert_eq!(count, usize::from(yard.state().owns(part)));
                    assert_eq!(yard.state().cash, balance);
                    assert_eq!(yard.state().loans, LENT_LASER);
                    assert!(yard.state().owns(PART_EYEPIECE_9));
                }
            }
        }
    }
}

#[test]
fn logs_the_actual_catadioptric_train_and_nested_filter() {
    for kind in [PART_BURROW_127, PART_MERIDIAN_8] {
        let mut yard = Yard::new();
        let w = &mut yard.world;
        let place = w.get::<Spot>(yard.root).unwrap().place;
        let mount = spawn_part(w, place, PART_ALTAZ_HEAD);
        let tube = spawn_part(w, place, kind);
        let ep = spawn_part(w, place, PART_EYEPIECE_13);
        w.insert(yard.root, telescope_shared::astro_cam::ObservatoryProgress::default());
        for (item, parent) in [
            (tube, mount),
            (ep, tube),
            (spawn_part(w, place, PART_FILTER_MOON), ep),
            (spawn_part(w, place, PART_STAR_DIAGONAL), tube),
            (spawn_part(w, place, PART_BARLOW_2X), tube),
        ] {
            let mut gear = w.get_mut::<GearItem>(item).unwrap();
            gear.parent = parent;
            gear.state = STATE_FITTED;
        }
        let obs = Observing { player: yard.player, tube };
        let aim = Aim { view: 2, eyepiece: PART_EYEPIECE_13, ..Default::default() };
        let sky = SkyState::epoch();
        observe(w, obs, aim, &sky, 1);
        let log = w.list::<LogPage>(w.only::<Campaign>().unwrap());
        assert_eq!(log.len(), 1);
        let page = log[0];
        assert_eq!((page.tube, page.eyepiece), (kind, PART_EYEPIECE_13));
        assert_eq!(page.filter, filter_code(PART_FILTER_MOON));
        assert_eq!(page.power, tube_focal_mm(kind) * 2. / 13.);
        assert_eq!(page.sqm, sky.night.sqm);
        assert!(page.barlow && page.diagonal);
    }
}
