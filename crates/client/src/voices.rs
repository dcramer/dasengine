//! Which sounds may be heard at the same time. In a battle of hundreds a thousand begin every second. Nobody can tell them
//! apart, each costs time, and together they are too loud.

/// So many at once.
const MOST: usize = 40;
/// The same sound begins at most so often within [`TOGETHER`].
const MOST_ALIKE: usize = 3;
/// Seconds.
const TOGETHER: f64 = 0.05;
/// A new one takes the place of another only if it is this much louder. Or they would push each other out all the time.
const LOUDER: f32 = 1.25;

#[derive(Clone, Copy, Debug)]
struct Voice {
    number: u64,
    sound: u32,
    loud: f32,
    begins: f64,
    ends: f64,
}

#[derive(Debug, Default)]
pub struct Voices {
    now: Vec<Voice>,
    count: u64,
}

/// A sound that may begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Let {
    pub number: u64,
    /// This one has to stop for it.
    pub instead_of: Option<u64>,
}

impl Voices {
    /// Asks for a sound that begins now and lasts so many seconds.
    pub fn ask(&mut self, now: f64, sound: u32, loud: f32, lasts: f64) -> Option<Let> {
        self.now.retain(|voice| voice.ends > now);
        let alike = self.now.iter().filter(|voice| voice.sound == sound && voice.begins > now - TOGETHER);
        if alike.count() >= MOST_ALIKE {
            return None;
        }
        let mut instead_of = None;
        if self.now.len() >= MOST && !cfg!(fault = "everything_is_heard_at_once") {
            let quietest =
                (0..self.now.len()).min_by(|a, b| self.now[*a].loud.total_cmp(&self.now[*b].loud))?;
            if loud < self.now[quietest].loud * LOUDER {
                return None;
            }
            instead_of = Some(self.now.swap_remove(quietest).number);
        }
        self.count += 1;
        self.now.push(Voice { number: self.count, sound, loud, begins: now, ends: now + lasts });
        Some(Let { number: self.count, instead_of })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_a_battle_the_loudest_are_heard_and_never_too_many() {
        let mut voices = Voices::default();
        let mut heard = std::collections::BTreeMap::new();
        for picture in 0..600 {
            let now = f64::from(picture) / 60.0;
            for one in 0..30_u32 {
                let loud = 0.05 + 0.01 * ((picture as u32 * 7 + one * 13) % 40) as f32;
                if let Some(new) = voices.ask(now, one, loud, 0.6) {
                    new.instead_of.map(|old| heard.remove(&old));
                    heard.insert(new.number, now + 0.6);
                }
            }
            heard.retain(|_, ends| *ends > now);
            assert!(heard.len() <= MOST, "{} at once", heard.len());
            // A shot right next to us always comes through.
            if picture % 50 == 0 {
                assert!(
                    voices
                        .ask(now, 99, 1.0, 0.6)
                        .is_some_and(|new| new.instead_of.is_none_or(|old| heard.remove(&old).is_some()))
                );
            }
        }
        // Twenty steps on the same floor in the same moment are not twenty times as loud.
        let mut voices = Voices::default();
        assert_eq!((0..20).filter(|_| voices.ask(1.0, 5, 0.4, 0.3).is_some()).count(), MOST_ALIKE);
        assert!(voices.ask(1.1, 5, 0.4, 0.3).is_some());
    }
}
