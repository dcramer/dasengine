/// Repeatable random numbers. The same seed gives the same numbers on every machine.
///
/// There is no global one on purpose: hidden shared state is how replays stop matching.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// A stream for one purpose, such as one entity on one tick. Streams do not affect each other.
    pub fn for_each_of(seed: u64, a: u64, b: u64) -> Self {
        let mut mixed = Self(seed ^ a.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let first = mixed.next_u64();
        Self(first ^ b.wrapping_mul(0xD1B5_4A32_D192_ED03))
    }

    /// SplitMix64, by Sebastiano Vigna, in the public domain.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// From 0 up to, but not including, 1.
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    /// From 0 up to, but not including, `count`. Gives 0 when `count` is 0.
    pub fn below(&mut self, count: u32) -> u32 {
        ((u128::from(self.next_u64()) * u128::from(count)) >> 64) as u32
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        self.unit() < probability
    }
}
