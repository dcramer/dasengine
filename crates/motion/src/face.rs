use das_math::{Quat, Random, Vec3, exp, sin};
use das_model::Model;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Letters that somebody says in a second, and seconds of silence at a space and at the end of a sentence.
const LETTERS: f32 = 14.0;
const WORD: f32 = 0.03;
const SENTENCE: f32 = 0.35;
/// Radians that eyes turn to the side and up at most. For more, the head has to turn.
const ASIDE: f32 = 0.60;
const UP: f32 = 0.42;
/// Radians that the upper lid turns until the eye is shut.
const SHUT: f32 = 0.60;
/// Seconds of one blink.
const BLINK: f32 = 0.17;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Joint {
    bone: usize,
    at: Vec3,
}

/// The bones of a face. All hang on `head`: `eye`, `lid` (the upper), `low` (the lower lid), `brow` and `corner` (of the
/// mouth), each with `.r` and `.l` after it, and `jaw` and `lip` (the upper). For [`Features`] there are `nose`, `chin`, and
/// `cheek` and `jowl` (the corner of the jaw) on both sides. Only the eyes have to be there.
#[derive(Clone, Debug, PartialEq)]
pub struct FaceRig {
    head: usize,
    eyes: [Joint; 2],
    lids: [Option<Joint>; 2],
    lows: [Option<Joint>; 2],
    brows: [Option<Joint>; 2],
    corners: [Option<Joint>; 2],
    jaw: Option<Joint>,
    lip: Option<Joint>,
    nose: Option<Joint>,
    chin: Option<Joint>,
    cheeks: [Option<Joint>; 2],
    jowls: [Option<Joint>; 2],
}

impl FaceRig {
    /// # Errors
    /// If the head or an eye is missing. It says which.
    pub fn new(model: &Model) -> Result<Self, String> {
        let find = |name: &str| {
            let bone = model.bone(name)?;
            Some(Joint { bone, at: model.bones[bone].at })
        };
        let must = |name: &str| {
            find(name).ok_or_else(|| {
                let names: Vec<_> = model.bones.iter().map(|bone| bone.name.as_str()).collect();
                format!("a face needs a bone {name}. This model has {}", names.join(", "))
            })
        };
        let both = |name: &str| [".r", ".l"].map(|side| find(&format!("{name}{side}")));
        Ok(Self {
            head: must("head")?.bone,
            eyes: [must("eye.r")?, must("eye.l")?],
            lids: both("lid"),
            lows: both("low"),
            brows: both("brow"),
            corners: both("corner"),
            jaw: find("jaw"),
            lip: find("lip"),
            nose: find("nose"),
            chin: find("chin"),
            cheeks: both("cheek"),
            jowls: both("jowl"),
        })
    }
}

/// How a face differs from the one that was modelled, so that many people can share a head. Each goes from -1 to 1, and 0 is
/// as in the model. They never change, whatever the mood.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Features {
    /// A nose that is longer, and one that stands out further.
    pub nose_long: f32,
    pub nose_out: f32,
    pub chin_long: f32,
    pub chin_out: f32,
    pub cheeks_wide: f32,
    pub jaw_wide: f32,
    pub brows_high: f32,
    /// Outer ends that hang.
    pub brows_lean: f32,
    pub mouth_wide: f32,
    /// Corners that point up.
    pub mouth_up: f32,
}

impl Features {
    /// Those of one person. The same number is always the same person, and most people are near the middle.
    pub fn of(seed: u64) -> Self {
        // Not the row of numbers that makes them blink.
        let mut random = Random::new(seed ^ 0x9E37_79B9_7F4A_7C15);
        if cfg!(fault = "all_look_the_same") {
            random = Random::new(1);
        }
        let mut one = || (random.between(-1.0, 1.0) + random.between(-1.0, 1.0)) * 0.6;
        Self {
            nose_long: one(),
            nose_out: one(),
            chin_long: one(),
            chin_out: one(),
            cheeks_wide: one(),
            jaw_wide: one(),
            brows_high: one(),
            brows_lean: one(),
            mouth_wide: one(),
            mouth_up: one(),
        }
        .safe()
    }

    fn safe(self) -> Self {
        let fine = |part: f32| if part.is_finite() { part.clamp(-1.0, 1.0) } else { 0.0 };
        Self {
            nose_long: fine(self.nose_long),
            nose_out: fine(self.nose_out),
            chin_long: fine(self.chin_long),
            chin_out: fine(self.chin_out),
            cheeks_wide: fine(self.cheeks_wide),
            jaw_wide: fine(self.jaw_wide),
            brows_high: fine(self.brows_high),
            brows_lean: fine(self.brows_lean),
            mouth_wide: fine(self.mouth_wide),
            mouth_up: fine(self.mouth_up),
        }
    }
}

/// How somebody feels, each from 0 to 1. They mix.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    pub joy: f32,
    pub anger: f32,
    pub sorrow: f32,
    pub fear: f32,
}

impl Mood {
    /// From words, such as `joy 0.6 sorrow 0.2`. A word without a number is all of it.
    ///
    /// # Errors
    /// If a word is not a mood, or a number does not follow one.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut mood = Self::default();
        let mut last: Option<&mut f32> = None;
        for word in text.split_whitespace() {
            if let Ok(number) = word.parse::<f32>() {
                let part = last
                    .take()
                    .ok_or_else(|| format!("{word} needs a mood before it, such as joy {word}"))?;
                if !(0.0..=1.0).contains(&number) {
                    return Err(format!("a mood goes from 0 to 1, and not to {word}"));
                }
                *part = number;
                continue;
            }
            let part = match word {
                "joy" => &mut mood.joy,
                "anger" => &mut mood.anger,
                "sorrow" => &mut mood.sorrow,
                "fear" => &mut mood.fear,
                _ => return Err(format!("{word} is no mood. There are joy, anger, sorrow and fear")),
            };
            *part = 1.0;
            last = Some(part);
        }
        Ok(mood)
    }

    fn all(&self) -> [f32; 4] {
        [self.joy, self.anger, self.sorrow, self.fear]
            .map(|part| if part.is_finite() { part.clamp(0.0, 1.0) } else { 0.0 })
    }
}

/// How a mouth stands: how far open, and how wide from -1, as for an "oo", to 1, as for an "ee".
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Mouth {
    open: f32,
    wide: f32,
}

/// A face that lives: it looks at things, blinks, shows moods and moves its mouth while it speaks. It is only for the eye.
///
/// ```
/// use das_math::{Quat, Vec3};
/// use das_model::Model;
/// use das_motion::{Face, FaceRig, Mood};
///
/// let text = "paint skin 0.7 0.5 0.4\nbone head at 0 1.6 0\nboth bone eye in head at 0.03 1.7 -0.07\nbone jaw in head at 0 1.66 0
///             ball head skin at 0 1.7 0 size 0.2";
/// let model = Model::read(text)?;
/// let rig = FaceRig::new(&model)?;
/// let mut face = Face::new(7);
/// face.say("Good to see you. The pump is dry again.");
/// // In every picture, with the bones of the whole body.
/// let mut bones = vec![(Quat::NONE, Vec3::ZERO); model.bones.len()];
/// face.step(&rig, Some(Vec3::new(1.0, 1.7, -3.0)), &Mood { joy: 0.4, ..Mood::default() }, 1.0 / 60.0, &mut bones);
/// assert!(face.speaks());
/// # Ok::<(), String>(())
/// ```
#[derive(Clone, Debug)]
pub struct Face {
    random: Random,
    features: Features,
    /// Radians to the left and up, for each eye.
    gaze: [[f32; 2]; 2],
    /// Where the eyes go besides what they look at, and seconds until they go somewhere else.
    stray: [f32; 2],
    stays: f32,
    /// Seconds until the next blink. Less than 0 while it blinks.
    blinks: f32,
    mood: [f32; 4],
    mouth: Mouth,
    /// Mouths to come, and for how many seconds.
    words: Vec<(Mouth, f32)>,
    said: usize,
    left: f32,
    clock: f32,
}

impl Face {
    /// Two with the same `seed` blink together, so give each their own.
    pub fn new(seed: u64) -> Self {
        let mut random = Random::new(seed);
        let (blinks, clock) = (random.between(0.5, 5.0), random.between(0.0, 60.0));
        Self {
            random,
            features: Features::default(),
            gaze: [[0.0; 2]; 2],
            stray: [0.0; 2],
            stays: 0.0,
            blinks,
            mood: [0.0; 4],
            mouth: Mouth::default(),
            words: Vec::new(),
            said: 0,
            left: 0.0,
            clock,
        }
    }

    /// The same face on somebody else.
    ///
    /// ```
    /// let face = das_motion::Face::new(7).with(das_motion::Features::of(7));
    /// ```
    #[must_use]
    pub fn with(mut self, features: Features) -> Self {
        self.features = features.safe();
        self
    }

    /// Moves the mouth as if it said this, at the speed that people speak. It takes the place of what is still to be said.
    pub fn say(&mut self, text: &str) {
        self.words.clear();
        (self.said, self.left) = (0, 0.0);
        let vowel = |open, wide| (Mouth { open, wide }, 1.3 / LETTERS);
        for letter in text.chars().take(4000).flat_map(char::to_lowercase) {
            let next = match letter {
                'a' | 'ä' | 'à' | 'á' => vowel(1.0, 0.2),
                'e' | 'é' | 'è' => vowel(0.55, 0.7),
                'i' | 'y' | 'í' => vowel(0.32, 1.0),
                'o' | 'ö' | 'ó' => vowel(0.75, -0.7),
                'u' | 'ü' | 'w' | 'ú' => vowel(0.35, -1.0),
                // Lips meet.
                'm' | 'b' | 'p' => (Mouth::default(), 0.9 / LETTERS),
                'f' | 'v' => (Mouth { open: 0.08, wide: 0.2 }, 0.9 / LETTERS),
                '.' | '!' | '?' | ':' | ';' | '\n' => (Mouth::default(), SENTENCE),
                ',' => (Mouth::default(), SENTENCE * 0.5),
                letter if letter.is_alphanumeric() => (Mouth { open: 0.25, wide: 0.1 }, 0.7 / LETTERS),
                _ => (Mouth { open: 0.12, wide: 0.0 }, WORD),
            };
            self.words.push(next);
        }
    }

    pub fn speaks(&self) -> bool {
        self.said < self.words.len()
    }

    /// Stops in the middle of a word.
    pub fn hush(&mut self) {
        self.words.clear();
        self.said = 0;
    }

    /// One picture further. `looks_at` is a point seen from the body, as the bones are. Without one the eyes wander. `bones` are
    /// those of the whole body, from `Pose::bones` or `Figures::show`, and those of the face are put on its head.
    pub fn step(
        &mut self,
        rig: &FaceRig,
        looks_at: Option<Vec3>,
        mood: &Mood,
        seconds: f32,
        bones: &mut [(Quat, Vec3)],
    ) {
        let seconds = if seconds.is_finite() { seconds.clamp(0.0, 0.25) } else { 0.0 };
        self.clock = (self.clock + seconds) % 3600.0;
        for (is, wants) in self.mood.iter_mut().zip(mood.all()) {
            *is += (wants - *is) * (1.0 - exp(-4.0 * seconds));
        }
        self.speak(seconds);
        let shut = self.blink(seconds);
        let Some(head) = bones.get(rig.head).copied() else { return };
        self.look(rig, looks_at.filter(|at| at.is_finite()), seconds, head);
        self.put(rig, shut, head, bones);
    }

    fn speak(&mut self, seconds: f32) {
        self.left -= seconds;
        while self.left < 0.0 && self.said < self.words.len() {
            self.said += 1;
            self.left += self.words.get(self.said).map_or(0.0, |(_, long)| *long);
        }
        let goal = self.words.get(self.said).map_or(Mouth::default(), |(mouth, _)| *mouth);
        // A mouth never quite gets to one sound before it is on its way to the next.
        let part = 1.0 - exp(-22.0 * seconds);
        self.mouth.open += (goal.open - self.mouth.open) * part;
        self.mouth.wide += (goal.wide - self.mouth.wide) * part;
    }

    /// How far the lids are shut, from 0 to 1.
    fn blink(&mut self, seconds: f32) -> f32 {
        self.blinks -= seconds;
        if self.blinks <= -BLINK {
            // Sometimes twice.
            let twice = self.random.between(0.0, 1.0) < 0.12;
            self.blinks = if twice { 0.12 } else { self.random.between(1.8, 6.5) };
        }
        if cfg!(fault = "eyes_never_shut") || self.blinks > 0.0 {
            return 0.0;
        }
        sin(-self.blinks / BLINK * std::f32::consts::PI)
    }

    fn look(&mut self, rig: &FaceRig, at: Option<Vec3>, seconds: f32, (turn, shift): (Quat, Vec3)) {
        self.stays -= seconds;
        if self.stays <= 0.0 {
            // Eyes jump, and then rest. On somebody they go from one eye to the other and to the mouth.
            let (aside, up) = if at.is_some() { (0.022, 0.018) } else { (0.36, 0.12) };
            self.stray = [self.random.between(-aside, aside), self.random.between(-up, up)];
            self.stays = self.random.between(0.4, if at.is_some() { 1.6 } else { 3.2 });
        }
        // Where that is while the head is as in the model.
        let at = at.map(|at| turn.inverse().turn(at - shift));
        let part = 1.0 - exp(-38.0 * seconds);
        for (eye, gaze) in rig.eyes.iter().zip(&mut self.gaze) {
            let way = at.map_or(-Vec3::Z, |at| (at - eye.at).direction_or(-Vec3::Z));
            let left = das_math::atan2(-way.x, -way.z);
            let up = FRAC_PI_2 - das_math::atan2((way.x * way.x + way.z * way.z).sqrt(), way.y);
            let goal = [(left + self.stray[0]).clamp(-ASIDE, ASIDE), (up + self.stray[1]).clamp(-UP, UP)];
            for (is, goal) in gaze.iter_mut().zip(goal) {
                *is += (goal - *is) * part;
            }
        }
    }

    fn put(&self, rig: &FaceRig, shut: f32, (turn, shift): (Quat, Vec3), bones: &mut [(Quat, Vec3)]) {
        let [joy, anger, sorrow, fear] = self.mood;
        let own = &self.features;
        // Each bone turns around its own place and moves, on the head.
        let mut set = |joint: Joint, by: Quat, moved: Vec3| {
            if let Some(bone) = bones.get_mut(joint.bone) {
                *bone = (turn * by, turn.turn(joint.at - by.turn(joint.at) + moved) + shift);
            }
        };
        let breath = 0.5 + 0.5 * sin(self.clock * TAU / 4.2);
        let open = (self.mouth.open * 0.17 + fear * 0.07 + joy * 0.015 + breath * 0.004).min(0.3);
        let hangs = Quat::around(Vec3::X, -open);
        if let Some(jaw) = rig.jaw {
            set(jaw, hangs, Vec3::ZERO);
            // What is part of the jaw turns around its joint too.
            let mut on_jaw = |joint: Option<Joint>, moved: Vec3| {
                if let Some(Joint { bone, .. }) = joint {
                    set(Joint { bone, at: jaw.at }, hangs, hangs.turn(moved));
                }
            };
            on_jaw(rig.chin, Vec3::new(0.0, -0.0060 * own.chin_long, -0.0040 * own.chin_out));
            on_jaw(rig.jowls[0], Vec3::new(0.0055 * own.jaw_wide, 0.0, 0.0));
            on_jaw(rig.jowls[1], Vec3::new(-0.0055 * own.jaw_wide, 0.0, 0.0));
        }
        if let Some(nose) = rig.nose {
            set(nose, Quat::NONE, Vec3::new(0.0, -0.0045 * own.nose_long, -0.0045 * own.nose_out));
        }
        if let Some(lip) = rig.lip {
            let up = 0.0012 * self.mouth.open + 0.0014 * joy + 0.0016 * anger;
            let out = -0.0025 * (-self.mouth.wide).max(0.0);
            set(lip, Quat::NONE, Vec3::new(0.0, up, out));
        }
        for (side, away) in [1.0_f32, -1.0].into_iter().enumerate() {
            let [left, up] = self.gaze[side];
            set(rig.eyes[side], Quat::around(Vec3::Y, left) * Quat::around(Vec3::X, up), Vec3::ZERO);
            if let Some(cheek) = rig.cheeks[side] {
                let up = 0.0015 * joy;
                set(
                    cheek,
                    Quat::NONE,
                    Vec3::new(0.0045 * away, 0.0, -0.0025) * own.cheeks_wide + Vec3::Y * up,
                );
            }
            if let Some(lid) = rig.lids[side] {
                // The upper lid goes along when an eye looks up or down.
                let rests = 0.75 * up + 0.16 * fear - 0.14 * anger - 0.13 * sorrow - 0.08 * joy;
                let angle = rests.max(-SHUT) * (1.0 - shut) - SHUT * shut;
                set(lid, Quat::around(Vec3::X, angle), Vec3::ZERO);
            }
            if let Some(low) = rig.lows[side] {
                let angle = 0.35 * up.min(0.0) + 0.14 * joy + 0.08 * anger + 0.05 * shut;
                set(low, Quat::around(Vec3::X, angle), Vec3::ZERO);
            }
            if let Some(brow) = rig.brows[side] {
                let raised = 0.0055 * fear + 0.0015 * joy - 0.0045 * anger
                    + 0.0010 * sorrow
                    + 0.004 * up.max(0.0)
                    + 0.0025 * own.brows_high;
                // Up at the inner end for sorrow and fear, and down for anger.
                let lean = away * (-0.22 * sorrow - 0.12 * fear + 0.20 * anger - 0.13 * own.brows_lean);
                set(brow, Quat::around(Vec3::Z, lean), Vec3::new(-0.0030 * anger * away, raised, 0.0));
            }
            if let Some(corner) = rig.corners[side] {
                let wide = 0.0035 * self.mouth.wide + 0.0050 * joy - 0.0010 * anger + 0.0025 * own.mouth_wide;
                let high = 0.0055 * joy - 0.0045 * sorrow - 0.0018 * anger - 0.0045 * self.mouth.open
                    + 0.0014 * own.mouth_up;
                set(
                    corner,
                    Quat::NONE,
                    Vec3::new(wide * away, high, 0.0022 * (joy + self.mouth.wide.max(0.0) * 0.6)),
                );
            }
        }
    }
}
