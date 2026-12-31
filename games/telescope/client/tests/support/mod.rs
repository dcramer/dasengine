use das_math::{Vec3, atan2};
use das_movement::{Legs, Walker};
use das_place::Spot;
use das_render::{Card, MeshId, Packed, SkinNumber};
use das_try::Play;
use std::{collections::BTreeMap, sync::Arc};
use telescope_client::TelescopeView;
use telescope_server::TelescopeRules;
use telescope_shared::{
    Aim, STAND_EYES,
    astro_cam::ObservatoryProgress,
    goto_pad::{GotoPad, PadScreen},
    house_state::{DOOR_BACK_L, DOOR_BACK_R, HouseDoors, HouseLights},
    items::{self, GearItem, PART_LARKSPUR_80},
    optics_sim::{GOTO_ARRIVED, RigOptics},
    seasons::NightConfig,
    sky::SkyState,
    yard::door_solid,
};

mod center;
pub use center::center_alignment_star;

pub type Game = Play<TelescopeView, TelescopeRules>;

pub struct TestCard<'a> {
    pub skins: usize,
    pub next: u32,
    pub made: &'a mut BTreeMap<MeshId, Arc<Packed>>,
}

impl Card for TestCard<'_> {
    fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
        self.skins += 1;
        Ok(SkinNumber::new(self.skins - 1))
    }

    fn fill_skin(&mut self, _: (SkinNumber, bool), _: usize, _: &das_asset::Size) {}

    fn add_packed(&mut self, mesh: &Packed) -> MeshId {
        let id = MeshId::made(100 + self.next);
        self.next += 1;
        self.made.insert(id, Arc::new(mesh.clone()));
        id
    }
}

pub fn ask_ui(game: &mut Game, action: &str) {
    game.seats[0].controls.asked.push(action.to_owned());
    game.steps(12);
}

pub fn pad_click(game: &mut Game, cmd: &str) {
    game.seats[0].controls.asked.push(cmd.to_owned());
    game.steps(14);
}

pub fn rig_optics(game: &Game) -> RigOptics {
    items::rig_optics(&game.host.world).expect("RigOptics missing on server root")
}

pub fn observatory_progress(game: &Game) -> ObservatoryProgress {
    items::observatory_progress(&game.host.world).expect("ObservatoryProgress must be spawned on root")
}

pub fn goto_pad(game: &Game) -> GotoPad {
    items::goto_pad(&game.host.world).expect("GotoPad missing on server root")
}

pub fn night_config(game: &Game) -> NightConfig {
    items::night_config(&game.host.world).expect("NightConfig missing on server root")
}

pub fn lights(game: &Game) -> HouseLights {
    let w = &game.host.world;
    w.get_or_default::<HouseLights>(w.only::<HouseLights>().unwrap())
}

pub fn doors(game: &Game) -> HouseDoors {
    let w = &game.host.world;
    w.get_or_default::<HouseDoors>(w.only::<HouseDoors>().unwrap())
}

pub fn aim(game: &Game) -> Aim {
    let seat = &game.seats[0];
    seat.world().get_or_default::<Aim>(seat.session.me)
}

pub fn gear_entity(game: &Game, kind: u32) -> das_entity::Entity {
    items::find_kind(&game.host.world, kind).expect("missing gear entity")
}

pub fn gear_state(game: &Game, kind: u32) -> (GearItem, Spot) {
    let e = gear_entity(game, kind);
    (*game.host.world.get::<GearItem>(e).unwrap(), *game.host.world.get::<Spot>(e).unwrap())
}

pub fn face(game: &mut Game, at: Vec3) {
    let me = &game.seats[0];
    let body = me.spot();
    let eye_h = me.world().get::<Legs>(me.session.me).map_or(STAND_EYES, |l| l.eyes);
    let delta = at - body.at.narrow() - Vec3::Y * eye_h;
    let local = body.turn.inverse().turn(delta);
    let left = atan2(-local.x, -local.z);
    let up = atan2(local.y, local.along_plane(Vec3::Y).length())
        - me.world().get_or_default::<Walker>(me.session.me).pitch;
    for _ in 0..8 {
        game.seats[0].turn(left / 8.0, up / 8.0);
        game.steps(2);
    }
}

pub fn walk_to(game: &mut Game, goal: Vec3) {
    for _ in 0..540 {
        let feet = game.seats[0].spot().at.narrow();
        let delta = (goal - feet).along_plane(Vec3::Y);
        if delta.length() < 0.22 {
            break;
        }
        let body = game.seats[0].spot();
        let local = body.turn.inverse().turn(delta);
        let left = atan2(-local.x, -local.z);
        let pitch = game.seats[0].world().get_or_default::<Walker>(game.seats[0].session.me).pitch;
        game.seats[0].turn(left.clamp(-0.2, 0.2), (-0.06 - pitch).clamp(-0.1, 0.1));
        if left.abs() < 0.35 {
            game.seats[0].hold(&["KeyW"]);
        } else {
            game.seats[0].hold(&[]);
        }
        game.step();
    }
    game.seats[0].hold(&[]);
    game.steps(10);
    let feet = game.seats[0].spot().at.narrow();
    assert!(
        (goal - feet).along_plane(Vec3::Y).length() < 0.35,
        "did not reach {goal:?}, stopped at {feet:?}"
    );
}

pub fn press_e_at(game: &mut Game, at: Vec3, expect: &str) {
    face(game, at);
    let prompt = game.seats[0].page.value("prompt");
    assert!(
        prompt.contains(expect),
        "expected prompt containing '{expect}', got '{prompt}' at {:?}",
        game.seats[0].spot()
    );
    game.seats[0].press("KeyE");
    game.steps(12);
}

/// Open both glazed back double doors from inside the living room and walk to the stone patio.
pub fn exit_house_to_patio(game: &mut Game) {
    walk_to(game, Vec3::new(-1.0, 0.36, -11.2));
    press_e_at(game, door_solid(DOOR_BACK_L, 0.0).middle, "open left back door");
    press_e_at(game, door_solid(DOOR_BACK_R, 0.0).middle, "open right back door");
    game.until("back double doors open", 60, |g| {
        let d = doors(g);
        d.open_at(DOOR_BACK_L) > 0.98 && d.open_at(DOOR_BACK_R) > 0.98
    });
    walk_to(game, Vec3::new(-1.0, 0.36, -8.5));
    walk_to(game, Vec3::new(-1.0, 0.36, -6.65));
    walk_to(game, Vec3::new(-0.64, 0.02, -5.5));
    walk_to(game, Vec3::new(0.0, 0.035, -0.7));
}

pub fn alignment_sky(game: &Game) -> SkyState {
    SkyState::at_site(
        f64::from(lights(game).elapsed),
        0.,
        1.,
        night_config(game),
        observatory_progress(game).site(),
    )
}

pub fn finish_pad_slew(game: &mut Game) {
    if goto_pad(game).screen() == PadScreen::MeridianFlipPrompt {
        game.steps(90); // Read the prompt before accepting the pier change.
        pad_click(game, "pad_enter");
    }
    game.until("slew complete", 1800, |g| !rig_optics(g).goto_active);
    assert_eq!(rig_optics(game).goto_status, GOTO_ARRIVED);
}
