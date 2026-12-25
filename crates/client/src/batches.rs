//! Which finer parts of models are fetched together.
//!
//! Each question to a server takes as long as the way there and back, however little one asks for. So pieces that lie side by
//! side in one file are asked for at once, but never so much that something more urgent has to wait long.

/// More than this is not put together. It takes a third of a second at 30 Mbit/s.
const MOST: usize = 1 << 20;

/// A piece of a file that somebody needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wish {
    /// Which of the files, and which of its pieces.
    pub file: usize,
    pub piece: usize,
    pub at: usize,
    pub length: usize,
}

/// What is asked for with one question: pieces of one file without a gap, in the order in which they lie there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Batch(pub Vec<Wish>);

impl Batch {
    /// The first byte, and the one after the last.
    pub fn ends(&self) -> (usize, usize) {
        let ends = self.0.first().zip(self.0.last());
        ends.map_or((0, 0), |(first, last)| (first.at, last.at + last.length))
    }
}

/// At most `count` questions for these wishes, of which the first is the most urgent.
pub fn batches(mut wishes: Vec<Wish>, count: usize) -> Vec<Batch> {
    let mut all = Vec::new();
    while all.len() < count && !wishes.is_empty() {
        let mut batch = Batch(vec![wishes.remove(0)]);
        loop {
            let (from, to) = batch.ends();
            let fits = |wish: &Wish| {
                wish.file == batch.0[0].file
                    && (wish.at == to || wish.at + wish.length == from)
                    && (to - from + wish.length <= MOST || cfg!(fault = "everything_is_fetched_at_once"))
            };
            let Some(next) = wishes.iter().position(fits) else { break };
            let next = wishes.remove(next);
            batch.0.insert(if next.at == to { batch.0.len() } else { 0 }, next);
        }
        all.push(batch);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wish(file: usize, piece: usize) -> Wish {
        Wish { file, piece, at: piece * 300_000, length: 300_000 }
    }

    #[test]
    fn neighbours_are_fetched_together_and_the_most_urgent_first() {
        let wishes = vec![wish(1, 7), wish(0, 3), wish(1, 6), wish(1, 9), wish(1, 8), wish(1, 5), wish(0, 1)];
        let found = batches(wishes.clone(), 9);
        let pieces: Vec<Vec<(usize, usize)>> =
            found.iter().map(|batch| batch.0.iter().map(|wish| (wish.file, wish.piece)).collect()).collect();
        assert_eq!(
            pieces,
            [vec![(1, 6), (1, 7), (1, 8)], vec![(0, 3)], vec![(1, 9)], vec![(1, 5)], vec![(0, 1)]]
        );
        assert_eq!(found[0].ends(), (1_800_000, 2_700_000));
        assert_eq!(batches(wishes, 2), found[..2]);
        assert!(batches(Vec::new(), 4).is_empty());
    }

    #[test]
    fn something_large_is_fetched_alone() {
        let large = Wish { file: 0, piece: 0, at: 0, length: 5 << 20 };
        let next = Wish { file: 0, piece: 1, at: 5 << 20, length: 10 };
        assert_eq!(batches(vec![large, next], 4), [Batch(vec![large]), Batch(vec![next])]);
    }
}
