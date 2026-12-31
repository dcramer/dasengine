use super::*;
use GuideCommand as Cmd;
use das_game::{Game, new_world};
use telescope_shared::{
    Campaign, Customer, Input, LogPage, TubeCondition,
    story::{self, REFOCUSED},
};

struct Session {
    w: World,
    player: Entity,
    root: Entity,
    tube: Entity,
    maya: Entity,
}

impl Session {
    fn new(personal: bool, capped: bool, ep: u32) -> Self {
        let mut w = new_world::<Telescope>();
        TelescopeRules::start(&mut w);
        let root = w.only::<HouseLights>().unwrap();
        let player = TelescopeRules::join(&mut w, Account::GUEST);
        for cmd in [Cmd::StartStory, Cmd::CheckMailbox, Cmd::AcceptMission] {
            Telescope::act(&mut w, player, &Input { command: cmd.pack(), ..Default::default() }, 0.);
            TelescopeRules::tick(&mut w, 0.);
        }
        let maya = w.only::<Customer>().unwrap();
        let tube = if personal {
            w.view::<&GearItem>().find(|(e, g)| *e != maya && g.kind == items::PART_BIG_TUB_8).unwrap().0
        } else {
            maya
        };
        let base = items::find_kind(&w, items::PART_DOB_BASE).unwrap();
        assert!(items::pick_up(&mut w, player, base));
        assert!(items::place_base(&mut w, player, base, Vec3::new(0., 0.035, -0.7), 0.));
        assert!(items::pick_up(&mut w, player, tube));
        assert!(items::fit_item(&mut w, player, tube, base));
        let eyepiece = items::find_kind(&w, ep).unwrap();
        assert!(items::pick_up(&mut w, player, eyepiece));
        assert!(items::fit_item(&mut w, player, eyepiece, tube));
        if !capped {
            assert!(items::toggle_cap(&mut w, tube));
        }
        let mut obs = Observing::default();
        enter_tube_session(&mut w, &mut obs, &mut FieldTools::default(), player, tube, 2);
        w.insert(root, obs);
        Self { w, player, root, tube, maya }
    }

    fn point(&mut self, dir: Vec3, offset: f32) {
        let mut aim = self.w.get_or_default::<Aim>(self.player);
        (aim.az, aim.alt) = sky::angles(dir);
        aim.focus_mm = items::best_focus_mm(aim.eyepiece) + offset;
        self.w.insert(self.player, aim);
        TelescopeRules::tick(&mut self.w, 1. / 60.);
    }

    fn evidence(&self) -> u8 {
        self.w.get::<Customer>(self.maya).unwrap().state
    }
}

#[test]
fn only_a_clear_high_power_customer_star_cycle_counts_and_a_drop_invalidates_it() {
    let sky = SkyState::epoch();
    let vega = goto_pad::ALIGN_STARS[0].world_dir(&sky);
    let low = goto_pad::ALIGN_STARS[3].world_dir(&sky);
    assert!(sky::angles(low).1 < 25. * DEG);
    for (personal, capped, ep, dir) in [
        (true, false, items::PART_EYEPIECE_9, vega),
        (false, true, items::PART_EYEPIECE_9, vega),
        (false, false, items::PART_EYEPIECE_32, vega),
        (false, false, items::PART_EYEPIECE_9, low),
        (false, false, items::PART_EYEPIECE_9, Vec3::Y),
    ] {
        let mut s = Session::new(personal, capped, ep);
        s.point(dir, 1.);
        s.point(dir, 0.);
        assert_eq!(s.evidence(), 0);
    }
    let mut s = Session::new(false, false, items::PART_EYEPIECE_9);
    let spot = *s.w.get::<Spot>(s.tube).unwrap();
    let block = s.w.spawn((
        Spot { at: spot.at + (vega * 2.).wide(), ..spot },
        Collider { size: Vec3::new(1., 1., 1.), layers: layer::SOLID, form: form::BOX, ..Default::default() },
    ));
    s.point(vega, 1.);
    assert_eq!(s.evidence(), 0);
    s.w.despawn(block);
    s.point(vega, 0.);
    assert_eq!(s.evidence(), 0);
    let o = items::rig_optics(&s.w).unwrap();
    assert_eq!(o.collim_x_arcmin, s.w.get::<TubeCondition>(s.maya).unwrap().collim_x);
    s.w.insert(s.tube, TubeCondition::default());
    s.point(vega, 1.);
    assert_eq!(s.evidence(), 1);
    s.point(goto_pad::ALIGN_STARS[1].world_dir(&sky), 0.);
    assert_eq!(s.evidence(), 1);
    s.point(vega, 0.);
    assert_ne!(s.evidence() & REFOCUSED, 0);
    assert_eq!(items::rig_optics(&s.w).unwrap().collim_error_arcmin(), 0.);
    s.w.insert(s.root, Observing::default());
    s.w.insert(s.player, Aim::default());
    let player_spot = *s.w.get::<Spot>(s.player).unwrap();
    s.w.insert(s.player, Spot { at: Vec3::new(1.5, 0.035, 0.).wide(), turn: Quat::NONE, ..player_spot });
    assert!(items::pick_up(&mut s.w, s.player, s.tube));
    assert!(items::drop_item(&mut s.w, s.player, s.tube));
    assert_eq!(s.evidence(), 0);
    let damaged = s.w.get::<TubeCondition>(s.tube).unwrap().error_arcmin();
    assert!(damaged > 3.);
    for command in [Cmd::SignTag, Cmd::Sleep] {
        s.w.tell(IssuedCommand { player: s.player, command });
    }
    TelescopeRules::tick(&mut s.w, 0.);
    let c = story::campaign(&s.w).unwrap().1;
    assert_eq!((c.cash, c.job_stage), (0, story::ACTIVE));
    assert_eq!(s.w.get::<TubeCondition>(s.tube).unwrap().error_arcmin(), damaged);
}

#[test]
fn first_light_logs_the_actual_train_without_sandbox_credits() {
    let mut s = Session::new(false, false, items::PART_EYEPIECE_9);
    for i in [0, 4] {
        let t = s.w.get::<HouseLights>(s.root).unwrap().elapsed;
        s.point(SkyState::at(f64::from(t), 0., 1.).body(i).0, 0.);
    }
    let (id, c) = story::campaign(&s.w).unwrap();
    let pages = s.w.list::<LogPage>(id);
    assert_eq!(pages.len(), 2);
    for (index, page) in pages.iter().enumerate() {
        assert_eq!(page.target as usize, index);
        assert_eq!((page.tube, page.eyepiece), (items::PART_BIG_TUB_8, items::PART_EYEPIECE_9));
        assert!((page.power - 133.333).abs() < 0.01);
        assert!(page.sqm > 0.);
    }
    assert_eq!(c.cash, 0);
    assert_eq!(s.w.get::<WorkshopState>(s.root).unwrap().credits, 0);
    assert_eq!(s.w.get::<ObservatoryProgress>(s.root).unwrap().credits, 0);
    assert_eq!(s.w.get::<ObservatoryProgress>(s.root).unwrap().visual_flags, 0);
}

#[test]
fn start_cannot_replace_a_star_party_or_be_overridden_by_a_batched_reset() {
    let mut world = new_world::<Telescope>();
    TelescopeRules::start(&mut world);
    let player = TelescopeRules::join(&mut world, Account::GUEST);
    let guest = TelescopeRules::join(&mut world, Account::GUEST);
    world.tell(IssuedCommand { player, command: Cmd::StartStory });
    TelescopeRules::tick(&mut world, 0.);
    assert!(world.only::<Campaign>().is_none());
    assert_eq!(world.view::<&GearItem>().count(), 28);
    TelescopeRules::leave(&mut world, guest);
    for command in [Cmd::WaitMinutes(0), Cmd::StartStory] {
        world.tell(IssuedCommand { player, command });
    }
    TelescopeRules::tick(&mut world, 0.);
    assert_eq!(world.view::<&GearItem>().count(), 5);
    let guest = TelescopeRules::join(&mut world, Account::GUEST);
    for command in [Cmd::CheckMailbox, Cmd::AcceptMission, Cmd::WaitMinutes(0), Cmd::Sleep] {
        world.tell(IssuedCommand { player: guest, command });
    }
    TelescopeRules::tick(&mut world, 0.);
    let c = story::campaign(&world).unwrap().1;
    assert_eq!((c.evening, c.mailbox_state, c.job), (1, story::UNREAD, 0));
}
