//! The smallest game there is, for tests: whoever takes a step goes on by 10 cm, away from a red box.

use das_client::{Camera, Controls, Models, Page, Session, View};
use das_entity::{Entity, World, component};
use das_game::{Game, Shape};
use das_math::{DVec3, Vec3};
use das_place::Spot;
use das_render::{Body, Scene};
use das_server::{Account, Rules, Visitor};

component! {
    pub struct Step { by: u32 = 0 }
    pub struct Steps: nearby { taken: u32 = 0 }
    pub struct Walked { account: u64 = 0, taken: u32 = 0, spare: u32 = 0 }
}

pub struct Walk;
impl Game for Walk {
    const NAME: &'static str = "Walk";
    type Input = Step;
    fn register(world: &mut World) {
        world.register::<Steps>();
    }
    fn act(world: &mut World, player: Entity, input: &Step, _: f32) {
        if let Some(mut steps) = world.get_mut::<Steps>(player) {
            steps.taken += input.by.min(1);
        }
    }
}

pub struct WalkRules;
impl Rules for WalkRules {
    type Game = Walk;
    fn start(world: &mut World) {
        world.register::<Walked>();
        let shape =
            Shape { size: Vec3::new(1.0, 1.0, 1.0), color: Vec3::new(0.8, 0.1, 0.1), ..Shape::default() };
        world.spawn((Spot { at: DVec3::new(0.0, 0.5, 0.0), ..Spot::default() }, shape));
    }
    fn join(world: &mut World, who: Account) -> Entity {
        let mine = world.view::<&Walked>().find(|(_, walked)| walked.account == who.0);
        let mine = mine.map(|(record, walked)| (record, walked.taken));
        if let Some((record, _)) = mine {
            world.despawn(record);
        }
        world.spawn((Spot::default(), Steps { taken: mine.map_or(0, |(_, taken)| taken) }))
    }
    fn leave(world: &mut World, player: Entity) {
        let account = world.get::<Visitor>(player).map_or(0, |visitor| visitor.account);
        let taken = world.get::<Steps>(player).map_or(0, |steps| steps.taken);
        world.spawn(Walked { account, taken, spare: 0 });
        world.despawn(player);
    }
    fn tick(_: &mut World, _: f32) {}
}

/// Shows the box, with a small model on it, and has a sound. It hears what the page asks for.
#[derive(Default)]
pub struct Stroll {
    model: Option<das_client::Loaded>,
    heard: Vec<String>,
}

impl View for Stroll {
    type Game = Walk;

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        self.model =
            Some(models.add("fine 0.05\npaint green 0.1 0.6 0.2\nball green at 0 0 0 size 0.4 0.4 0.4")?);
        page.load_sounds("sound step\ntone for 0.1")
    }

    fn look(&mut self, controls: &Controls, _: &World, _: Entity) {
        self.heard.extend(controls.asked.iter().cloned());
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Step {
        Step { by: u32::from(controls.is_down("KeyW")) }
    }

    fn camera(&self, session: &Session<Walk>, _: f64) -> Option<Camera> {
        let taken = session.world.get::<Steps>(session.me)?.taken;
        let at = DVec3::new(0.0, 1.0, 3.0 + f64::from(taken) * 0.1);
        Some(Camera { spot: Spot { at, ..Spot::default() }, field_of_view: 1.0 })
    }

    fn show(&mut self, _: &Session<Walk>, _: f64, scene: &mut Scene, page: &mut Page) {
        if let Some(model) = &self.model {
            model.show(scene, Body { at: Vec3::new(0.0, 0.2, -2.0), ..Body::default() }, []);
        }
        page.set("heard", self.heard.join(", "));
    }
}
