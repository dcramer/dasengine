use crate::{DVec3, Vec3};

/// One number that stands for a lot of state. Two worlds with the same fingerprint are,
/// for our purposes, identical. Order matters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fingerprint(u64);

impl Default for Fingerprint {
    fn default() -> Self {
        Self::new()
    }
}

impl Fingerprint {
    pub fn new() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }

    pub fn add_u64(&mut self, value: u64) {
        #[cfg(not(fault = "fingerprint_ignores_order"))]
        {
            // The multiply-and-fold step of the public domain "wyhash" family.
            let wide = u128::from(self.0 ^ value) * 0xA076_1D64_78BD_642F_u128;
            self.0 = (wide as u64) ^ ((wide >> 64) as u64) ^ 0xE703_7ED1_A0B4_28DB;
        }
        #[cfg(fault = "fingerprint_ignores_order")]
        {
            self.0 = self.0.wrapping_add(value);
        }
    }

    pub fn add_u32(&mut self, value: u32) {
        self.add_u64(u64::from(value));
    }

    /// Every "not a number" counts as the same value, because its hidden bits differ between machines.
    /// Zero and minus zero stay different: they behave differently.
    pub fn add_f32(&mut self, value: f32) {
        self.add_u32(if value.is_nan() { 0x7FC0_0000 } else { value.to_bits() });
    }

    pub fn add_f64(&mut self, value: f64) {
        self.add_u64(if value.is_nan() { 0x7FF8_0000_0000_0000 } else { value.to_bits() });
    }

    pub fn add_vec3(&mut self, v: Vec3) {
        v.to_array().into_iter().for_each(|part| self.add_f32(part));
    }

    pub fn add_dvec3(&mut self, v: DVec3) {
        v.to_array().into_iter().for_each(|part| self.add_f64(part));
    }

    pub fn add_bytes(&mut self, bytes: &[u8]) {
        self.add_u64(bytes.len() as u64);
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.add_u64(u64::from_le_bytes(word));
        }
    }

    pub fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Fingerprint;

    fn of(values: &[f32]) -> u64 {
        let mut print = Fingerprint::new();
        for value in values {
            print.add_f32(*value);
        }
        print.finish()
    }

    #[test]
    fn fingerprint_notices_order_and_tiny_changes() {
        assert_ne!(of(&[1.0, 2.0]), of(&[2.0, 1.0]));
        assert_ne!(of(&[1.0]), of(&[f32::from_bits(1.0_f32.to_bits() + 1)]));
        assert_ne!(of(&[0.0]), of(&[-0.0]));
        assert_ne!(of(&[]), of(&[0.0]));
    }

    #[test]
    fn every_not_a_number_is_the_same() {
        assert_eq!(of(&[f32::NAN]), of(&[f32::from_bits(0xFFC0_1234)]));
    }
}
