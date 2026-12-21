//! Every model of the game, and the parts of them that you see of yourself.

use das_client::{Loaded, Models};
use das_figures::Build;
use das_motion::{Clip, Rig};
use lowlight_shared::kinds;

pub struct Part {
    pub loaded: Loaded,
    pub rig: Rig,
}

impl Part {
    fn new(models: &mut Models, name: &str, text: &str) -> Result<Self, String> {
        let loaded = models.add(text).map_err(|problem| format!("models/{name}.model: {problem}"))?;
        Ok(Self { rig: Rig::new(&loaded.model), loaded })
    }

    /// The number of a bone. The models are part of the game, so a wrong name is a mistake here.
    pub fn bone(&self, name: &str) -> usize {
        self.loaded.model.bone(name).unwrap_or_else(|| panic!("no model has a bone called \"{name}\" here"))
    }

    /// Where a spot is while the model rests.
    pub fn spot(&self, name: &str) -> das_math::Vec3 {
        self.loaded.model.spot(name).unwrap_or_else(|| panic!("there is no spot called \"{name}\"")).at
    }
}

pub struct Tool {
    pub part: Part,
    pub reload: Clip,
}

pub struct Kit {
    /// The bones of a warden, by which the engine moves them.
    pub warden: Build,
    /// By number, from 1.
    pub bodies: Vec<Part>,
    /// The limbs you see of your own body, finer than on others.
    pub own: Vec<Part>,
    /// Rifle, pistol, torch, shotgun and launcher, by their numbers from 1.
    pub tools: Vec<Tool>,
    pub buildings: Vec<Part>,
    /// One leaf of a door.
    pub door: Part,
    /// One half of a door that was sealed long ago, and of the blast door.
    pub bulkhead: Part,
    /// What sparks on the floor.
    pub cable: Part,
    /// What wardens carry on top of their suit. One in each four has none.
    extras: Vec<Part>,
}

/// Only the parts of a model that hang on some bones, made with another fineness.
fn only(text: &str, bones: &[&str], fine: f32) -> String {
    let keeps = |line: &&str| {
        let mut words = line.split_whitespace().filter(|word| *word != "both" && *word != "cut");
        match (words.next(), words.next()) {
            (Some("paint" | "bone" | "spot"), _) => true,
            (Some("fine") | None, _) => false,
            (_, bone) => bone.is_some_and(|bone| bones.contains(&bone)),
        }
    };
    let lines: Vec<&str> = text.lines().filter(keeps).collect();
    format!("fine {fine}\n{}\n", lines.join("\n"))
}

macro_rules! model {
    ($models:expr, $name:literal) => {
        Part::new($models, $name, include_str!(concat!("../models/", $name, ".model")))?
    };
}

macro_rules! tool {
    ($models:expr, $name:literal) => {
        Tool {
            part: model!($models, $name),
            reload: Clip::read(include_str!(concat!("../clips/", $name, ".clip")))
                .map_err(|problem| format!("clips/{}.clip: {problem}", $name))?,
        }
    };
}

impl Kit {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let arms: &[&str] = &["arm", "fore", "hand"];
        let warden = include_str!("../models/warden.model");
        let skitter = include_str!("../models/skitter.model");
        let spitter = include_str!("../models/spitter.model");
        let brute = include_str!("../models/brute.model");
        let claws: &[&str] = &["front1", "front2", "front3"];
        // The ones that a player sees first come first.
        let mut own = vec![
            Part::new(models, "warden", &only(warden, arms, 0.0055))?,
            Part::new(models, "skitter", &only(skitter, claws, 0.005))?,
            Part::new(models, "spitter", &only(spitter, claws, 0.007))?,
            Part::new(models, "brute", &only(brute, arms, 0.012))?,
        ];
        let mut tools = vec![
            tool!(models, "rifle"),
            tool!(models, "pistol"),
            tool!(models, "torch"),
            tool!(models, "shotgun"),
            tool!(models, "launcher"),
        ];
        let better = models.pack("lowlight");
        for (tool, name) in tools.iter_mut().zip(["rifle", "pistol", "torch", "shotgun", "launcher"]) {
            tool.part.loaded.wear(&better, name);
        }
        let mut bodies = vec![
            model!(models, "warden"),
            model!(models, "skitter"),
            model!(models, "spitter"),
            model!(models, "brute"),
        ];
        // Better ones follow, once the game has started.
        let (wardens, brood) = (models.pack("wardens"), models.pack("brood"));
        for (i, name) in ["warden", "skitter", "spitter", "brute"].into_iter().enumerate() {
            let pack = if i == 0 { &wardens } else { &brood };
            bodies[i].loaded.wear(pack, name);
            let arms = if i == 0 { "arms".to_owned() } else { format!("{name}-own") };
            own[i].loaded.wear(pack, &arms);
        }
        // Until their pack is there, they show the collar that everybody has.
        let mut extras = Vec::new();
        for name in ["heavy", "tech", "scout"] {
            let mut extra = Part::new(models, "warden", &only(warden, &["neck"], 0.02))?;
            extra.loaded.wear(&wardens, name);
            extras.push(extra);
        }
        let mut buildings = vec![
            model!(models, "core"),
            model!(models, "pump"),
            model!(models, "turret"),
            model!(models, "supply"),
            model!(models, "power"),
            model!(models, "heart"),
            model!(models, "root"),
            model!(models, "spiker"),
            model!(models, "womb"),
        ];
        let (station, nest) = (models.pack("station"), models.pack("nest"));
        for (i, name) in ["core", "pump", "turret", "supply", "power", "heart", "root", "spiker", "womb"]
            .into_iter()
            .enumerate()
        {
            let pack = match i {
                0 => &models.pack("halls"),
                1..5 => &station,
                _ => &nest,
            };
            buildings[i].loaded.wear(pack, if i == 0 { "post" } else { name });
        }
        let mut door = model!(models, "door");
        door.loaded.wear(&models.pack("doors"), "door-leaf");
        let warden = Build::new(&bodies[0].loaded.model)?;
        let cargo = models.pack("cargo");
        let mut bulkhead = model!(models, "bulkhead");
        bulkhead.loaded.wear(&cargo, "bulkhead");
        let mut cable = model!(models, "cable");
        cable.loaded.wear(&cargo, "torn-cable");
        // Whoever fights and whatever is built takes its room on the card before any wall does.
        for part in bodies.iter().chain(&own).chain(&extras).chain(&buildings) {
            part.loaded.ask();
        }
        tools.iter().for_each(|tool| tool.part.loaded.ask());
        Ok(Self { bodies, own, tools, buildings, door, bulkhead, cable, extras, warden })
    }

    /// What this one carries on top of the suit. The same for as long as they are here.
    pub fn extra(&self, kind: u32, who: u64) -> Option<&Part> {
        let which = das_math::mixed(who, 11) as usize % (self.extras.len() + 1);
        self.extras.get(which).filter(|_| kind == kinds::WARDEN)
    }

    pub fn body(&self, kind: u32) -> &Part {
        &self.bodies[(kind.max(1) as usize - 1).min(self.bodies.len() - 1)]
    }

    /// `None` for what is a part of its user's body, such as claws.
    pub fn tool(&self, weapon: u32) -> Option<&Tool> {
        (weapon <= kinds::LAUNCHER).then(|| self.tools.get((weapon as usize).wrapping_sub(1)))?
    }

    pub fn building(&self, kind: u32) -> Option<&Part> {
        self.buildings.get((kind as usize).wrapping_sub(1))
    }
}
