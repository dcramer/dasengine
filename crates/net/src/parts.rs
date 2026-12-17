//! Long messages in pieces that fit into datagrams. Those arrive in any order, or not at all, and one that is lost holds
//! up nothing that comes after it.

use std::collections::BTreeMap;

/// Bytes before each piece.
const HEAD: usize = 4;
/// Messages of which some pieces are still missing. When more begin, the oldest is given up.
const MOST_OPEN: usize = 8;

/// Cuts a message into pieces of no more than `most` bytes. `number` counts messages up. `None` if it is too long for
/// that, or `most` leaves no room.
pub fn split(number: u16, message: &[u8], most: usize) -> Option<Vec<Vec<u8>>> {
    let room = most.checked_sub(HEAD).filter(|room| *room > 0)?;
    let count = u8::try_from(message.len().div_ceil(room).max(1)).ok()?;
    let [low, high] = number.to_le_bytes();
    let piece = |index: u8| {
        let from = usize::from(index) * room;
        let mut out = vec![low, high, index, count];
        out.extend(&message[from..(from + room).min(message.len())]);
        out
    };
    Some((0..count).map(piece).collect())
}

/// Puts messages together again.
#[derive(Debug, Default)]
pub struct Parts {
    /// By number. One without pieces is complete.
    open: BTreeMap<u16, Vec<Option<Vec<u8>>>>,
    newest: Option<u16>,
}

impl Parts {
    /// Takes in a piece. Gives the message when it was the last one missing.
    pub fn take(&mut self, piece: &[u8]) -> Result<Option<Vec<u8>>, String> {
        let [low, high, index, count, body @ ..] = piece else {
            return Err("a piece of a message is too short".to_owned());
        };
        if index >= count {
            return Err(format!("piece {index} of {count} makes no sense"));
        }
        let number = u16::from_le_bytes([*low, *high]);
        let newest = *self.newest.get_or_insert(number);
        let ahead = number.wrapping_sub(newest);
        if ahead > 0 && ahead < 1 << 15 {
            self.newest = Some(number);
        } else if newest.wrapping_sub(number) as usize >= MOST_OPEN {
            return Ok(None); // Given up long ago.
        }
        let newest = self.newest.unwrap_or(number);
        self.open.retain(|other, _| (newest.wrapping_sub(*other) as usize) < MOST_OPEN);
        let pieces = self.open.entry(number).or_insert_with(|| vec![None; usize::from(*count)]);
        if pieces.is_empty() {
            return Ok(None); // It is complete, and this piece came twice.
        }
        if pieces.len() != usize::from(*count) {
            return Err(format!("a message has {} pieces and also {count}", pieces.len()));
        }
        pieces[usize::from(*index)] = Some(body.to_vec());
        #[cfg(fault = "half_a_message_will_do")]
        pieces.iter_mut().for_each(|piece| drop(piece.get_or_insert_default()));
        if pieces.iter().any(Option::is_none) {
            return Ok(None);
        }
        let whole = std::mem::take(pieces).into_iter().flatten().flatten().collect();
        Ok(Some(whole))
    }
}
