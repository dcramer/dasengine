//! Weather: how cloudy it is, whether it rains, and how far the wind has carried the clouds.
//!
//! Give a place a [`Climate`], and call [`pass`] in every tick of the server. It picks what comes next, and changes
//! slowly from one to the other. Browsers only get the [`Weather`] of the moment, once a second. That is too seldom to
//! look smooth, so they show it through a [`Glide`].
//!
//! Rules can read [`Weather`] too: rain can put out a fire, or make a slope slippery.

use das_entity::{Entity, World};
use das_math::Random;

das_entity::component! {
    /// The weather in a place right now. The server writes it once a second.
    pub struct Weather: nearby {
        /// How far the wind has carried the clouds: radians around a round world, metres along x over a flat one.
        gone: f64 = 0.0,
        /// How much further each second.
        speed: f32 = 0.0,
        /// How much of the sky is covered, from 0 to 1.
        cover: f32 = 0.0,
        /// How hard it rains, from 0 to 1.
        rain: f32 = 0.0,
        /// How wet everything is that stands in the open, from 0 to 1. It takes a while to dry.
        wet: f32 = 0.0,
    }

    /// What weather a place can have. Only the server knows it, and what comes next.
    pub struct Climate {
        /// The clearest and the most cloudy sky.
        clearest: f32 = 0.1,
        cloudiest: f32 = 0.95,
        /// How often the next weather brings rain, from 0 to 1.
        rainy: f32 = 0.3,
        /// Seconds that one weather lasts, and how many of them it takes to change. It is sometimes half and sometimes
        /// twice as long.
        lasts: f32 = 300.0,
        changes: f32 = 60.0,
        /// What `Weather::speed` is on average.
        wind: f32 = 0.0,
        /// Two places with the same numbers have the same weather.
        seed: u32 = 1,
        /// The rest is where it is now. Which weather this is, counted from the start of the world.
        number: u32 = 0,
        /// Seconds since it began, and until the next one.
        since: f32 = 0.0,
        until: f32 = 0.0,
        from_cover: f32 = 0.0,
        from_rain: f32 = 0.0,
        to_cover: f32 = 0.0,
        to_rain: f32 = 0.0,
        /// Seconds since browsers last heard about it.
        waited: f32 = 0.0,
        spare: u32 = 0,
    }
}

/// Call once where the game registers its components.
pub fn register(world: &mut World) {
    world.register::<Weather>();
    world.register::<Climate>();
}

/// Seconds between two messages about the weather.
const EVERY: f32 = 1.0;
/// Seconds until everything is wet, and until it is dry again.
const WETS: f32 = 25.0;
const DRIES: f32 = 150.0;

/// From 0 to 1 while `x` goes from `a` to `b`, slowly at both ends.
fn smooth_step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Climate {
    /// The one that has not begun yet, for constants.
    pub const START: Self = Self {
        clearest: 0.1,
        cloudiest: 0.95,
        rainy: 0.3,
        lasts: 300.0,
        changes: 60.0,
        wind: 0.0,
        seed: 1,
        number: 0,
        since: 0.0,
        until: 0.0,
        from_cover: 0.0,
        from_rain: 0.0,
        to_cover: 0.0,
        to_rain: 0.0,
        waited: 0.0,
        spare: 0,
    };

    fn sane(&self) -> Self {
        let part = |x: f32| if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 };
        let time = |x: f32| if x.is_finite() { x.clamp(1.0, 1e6) } else { 300.0 };
        let (clearest, cloudiest) = (part(self.clearest), part(self.cloudiest));
        Self {
            clearest: clearest.min(cloudiest),
            cloudiest: clearest.max(cloudiest),
            rainy: part(self.rainy),
            lasts: time(self.lasts),
            changes: time(self.changes),
            wind: if self.wind.is_finite() { self.wind } else { 0.0 },
            ..*self
        }
    }

    /// Picks what comes next.
    fn next(&mut self, cover: f32, rain: f32) {
        let mut random = Random::for_each_of(u64::from(self.seed), u64::from(self.number), 0x5EA);
        self.number = self.number.wrapping_add(1);
        (self.from_cover, self.from_rain, self.since) = (cover, rain, 0.0);
        self.until = self.lasts * random.between(0.5, 2.0);
        let rains = random.chance(self.rainy);
        // It never rains from a clear sky.
        let lowest = if rains { self.clearest.max(self.cloudiest * 0.8) } else { self.clearest };
        self.to_cover = random.between(lowest, self.cloudiest);
        self.to_rain = if rains { random.between(0.35, 1.0) } else { 0.0 };
    }

    /// How cloudy it is now, and how hard it rains.
    fn now(&self) -> (f32, f32) {
        let part = smooth_step(0.0, self.changes.min(self.until), self.since);
        let cover = self.from_cover + (self.to_cover - self.from_cover) * part;
        // Clouds come first, and the rain stops first.
        let ends = if self.to_rain > self.from_rain { (0.6, 1.0) } else { (0.0, 0.5) };
        let part = smooth_step(ends.0, ends.1, self.since / self.changes.min(self.until));
        #[cfg(fault = "it_rains_from_a_clear_sky")]
        let part = part.max(1.0);
        (cover, self.from_rain + (self.to_rain - self.from_rain) * part)
    }
}

/// Lets the weather change. Call it once in every tick of the server.
pub fn pass(world: &mut World, seconds: f32) {
    let places: Vec<(Entity, Climate)> =
        world.view::<&Climate>().map(|(place, climate)| (place, *climate)).collect();
    for (place, climate) in places {
        let mut climate = climate.sane();
        let mut weather = world.get_or_default::<Weather>(place);
        let is_new = climate.number == 0;
        if is_new {
            climate.next(0.0, 0.0);
            // A world does not begin with a clear sky each time.
            climate.since = climate.until.min(climate.changes);
        }
        climate.since += seconds;
        climate.waited += seconds;
        if climate.waited >= EVERY || is_new {
            let (cover, rain) = climate.now();
            let passed = climate.waited;
            weather.gone += f64::from(weather.speed) * f64::from(passed);
            // The harder the weather, the more wind there is.
            weather.speed = climate.wind * (0.6 + 0.8 * cover.max(rain));
            (weather.cover, weather.rain) = (cover, rain);
            let dries = passed / DRIES * (1.0 - rain);
            let wets = passed / WETS * rain;
            weather.wet = (weather.wet + if rain > 0.02 { wets } else { -dries }).clamp(0.0, 1.0);
            if is_new {
                weather.wet = if rain > 0.02 { 1.0 } else { 0.0 };
            }
            climate.waited = 0.0;
            world.insert(place, weather);
        }
        if climate.since >= climate.until {
            let (cover, rain) = climate.now();
            climate.next(cover, rain);
        }
        world.insert(place, climate);
    }
}

/// Shows weather smoothly, although a browser hears about it only once a second. Keep one for each place.
#[derive(Clone, Copy, Debug, Default)]
pub struct Glide {
    shown: Option<Weather>,
    at: f64,
}

/// Seconds in which most of a difference goes away.
const GLIDES: f32 = 1.5;

impl Glide {
    /// What to show at `now`, which is any clock in seconds that only goes forward.
    pub fn show(&mut self, heard: &Weather, now: f64) -> Weather {
        let passed = (now - self.at).max(0.0);
        self.at = now;
        // The first time, and after a page was asleep.
        let Some(shown) = self.shown.filter(|_| passed < 5.0) else {
            self.shown = Some(*heard);
            return *heard;
        };
        let part = 1.0 - das_math::exp(-passed as f32 / GLIDES);
        let near = |from: f32, to: f32| from + (to - from) * part;
        // What we heard is up to a second old, so this ends half a second behind. Nobody can tell.
        let own = shown.gone + f64::from(shown.speed) * passed;
        let off = heard.gone - own;
        #[cfg(fault = "clouds_jump_every_second")]
        let (own, off) = (heard.gone, off * 0.0);
        let gone = if off.abs() > f64::from(heard.speed.abs()) * 10.0 + 1e-3 {
            heard.gone
        } else {
            own + off * f64::from(part) * 0.2
        };
        let shown = Weather {
            gone,
            speed: near(shown.speed, heard.speed),
            cover: near(shown.cover, heard.cover),
            rain: near(shown.rain, heard.rain),
            wet: near(shown.wet, heard.wet),
        };
        self.shown = Some(shown);
        shown
    }
}
