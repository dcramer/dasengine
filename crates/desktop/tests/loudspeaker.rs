//! The thread of a loudspeaker must never wait. Asking for memory can take as long as it likes, and so can giving it back.
#![cfg(feature = "audio")]

use das_desktop::{AudioOut, Note, OfflineAudio, Voice};
use das_math::Vec3;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

/// The usual memory, which counts how often this thread asked for some or gave some back.
struct Counts;

thread_local!(static COUNT: Cell<u32> = const { Cell::new(0) });

fn count() {
    // While a thread ends there is nothing left to count with.
    let _ = COUNT.try_with(|count| count.set(count.get() + 1));
}

// SAFETY: all of it is done by the system's own, with the same words.
unsafe impl GlobalAlloc for Counts {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: as above.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        count();
        // SAFETY: as above.
        unsafe { System.dealloc(at, layout) }
    }
    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count();
        // SAFETY: as above.
        unsafe { System.realloc(at, layout, size) }
    }
}

#[global_allocator]
static MEMORY: Counts = Counts;

#[test]
fn the_mixer_never_asks_for_memory() {
    let mut audio = OfflineAudio::new();
    audio.volume(0.7, 0.7);
    for sound in 0..4 {
        audio.add(sound, (0..4800 * (1 + sound)).map(|i| (i % 100) as f32 * 0.01 - 0.5).collect());
    }
    let mut out = vec![[0.0; 2]; 800];
    let (mut asked, mut loud) = (0, false);
    for picture in 0..240_usize {
        // Sounds begin, move, end, make room for others, and are over. Rooms change, and the window is hidden for a while.
        let voice = |i: usize| Voice {
            id: i as u32,
            sound: i % 4,
            at: Vec3::new((picture + i) as f32 * 0.1 - 5.0, 0.0, 2.0),
            loud: 0.1 + 0.03 * (i % 10) as f32,
            pitch: 1.0 + 0.001 * picture as f32,
            dull: 0.3,
        };
        audio.keep(&(picture / 20..picture / 20 + 20).map(voice).collect::<Vec<_>>());
        audio.play(&(0..4).map(voice).collect::<Vec<_>>());
        audio.notes(
            &(0..12).map(|i| Note { sound: i % 4, loud: 0.1, pitch: 0.2, after: 0.1 }).collect::<Vec<_>>(),
        );
        if picture % 40 == 0 {
            audio.room(std::array::from_fn(|kind| if kind == picture / 40 % 4 { 0.5 } else { 0.0 }));
        }
        audio.rest((100..110).contains(&picture));
        let before = COUNT.get();
        audio.fill(&mut out);
        asked += COUNT.get() - before;
        loud |= out.iter().any(|both| both[0].abs() > 0.1);
    }
    assert!(loud, "nothing was mixed");
    assert!(COUNT.get() > 0, "nothing is counted");
    assert_eq!(asked, 0, "so often it asked for memory or gave some back");
}
