//! Work on imported models after a picture. The browser supplies the clock and the graphics card.

use das_render::{Card, Finer, Pack, SkinNumber};
use std::collections::VecDeque;

type Skin = ((SkinNumber, bool), usize);
type Wishes = Vec<(usize, usize)>;

/// A finer level just delivered by the browser is at the front of its pack. Take it before
/// ordinary parts so that levels cannot pile up or overtake one another across files.
pub(super) fn take_some<C: Card, T>(
    all: &[(String, Pack)],
    card: &mut C,
    arrivals: &mut VecDeque<T>,
    deliver: impl FnOnce(T) -> Option<usize>,
    wanted: impl FnOnce(&C) -> Vec<Skin>,
    mut allows: impl FnMut() -> bool,
) -> Result<(bool, Wishes), String> {
    let level = arrivals.pop_front().and_then(deliver);
    if let Some(file) = level
        && allows()
    {
        all[file].1.take_one(card)?;
    }
    for (_, pack) in all {
        while pack.has_waiting() && allows() && pack.take_one(card)? {}
    }
    // Shapes come first. Keep asking for missing pieces even when no more uploads fit.
    let mut wishes = Vec::new();
    for (file, (_, pack)) in all.iter().enumerate() {
        wishes.extend(pack.wished().into_iter().map(|piece| (file, piece)));
    }
    // A fine level or skin can use the whole allowance. Open at most one across all files,
    // in the renderer's priority order, even if the clock does not advance.
    let mut sharper = false;
    for (material, there) in wanted(card) {
        for (file, (_, pack)) in all.iter().enumerate() {
            match pack.finer(card, material, there) {
                Finer::No => continue,
                Finer::Comes => {}
                Finer::Lies(piece) => wishes.push((file, piece)),
                Finer::Here => {
                    if level.is_none() && !sharper && allows() {
                        pack.sharpen(card, material, there)?;
                    }
                    // Also keep the loading screen waiting for deferred work.
                    sharper = true;
                }
            }
            break;
        }
    }
    Ok((sharper, wishes))
}
