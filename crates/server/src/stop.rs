//! Hears what the system asks of this program: to end in good order, with Ctrl+C or as a system does that shuts down, or to
//! let a new version take over.

use std::{
    process::Child,
    sync::atomic::{AtomicBool, Ordering},
};

static WANTED: AtomicBool = AtomicBool::new(false);
static UPDATE_WANTED: AtomicBool = AtomicBool::new(false);

/// The signals `HUP` and `TERM`.
pub const UPDATE: i32 = 1;
pub const TERMINATE: i32 = 15;

pub fn is_wanted() -> bool {
    WANTED.load(Ordering::Relaxed)
}

/// Once for each time that somebody asked.
pub fn update_is_wanted() -> bool {
    UPDATE_WANTED.swap(false, Ordering::Relaxed)
}

pub fn now() {
    WANTED.store(true, Ordering::Relaxed);
}

#[cfg(unix)]
unsafe extern "C" {
    fn signal(number: i32, handler: usize) -> usize;
    fn kill(process: i32, number: i32) -> i32;
}

/// From now on the program is no longer just ended. The second time it is.
#[cfg(unix)]
pub fn listen() {
    const INTERRUPT: i32 = 2;
    extern "C" fn heard(number: i32) {
        if number == UPDATE {
            UPDATE_WANTED.store(true, Ordering::Relaxed);
            return;
        }
        WANTED.store(true, Ordering::Relaxed);
        // Safety: `signal` is one of the few things a handler may call. 0 is what happens without us.
        unsafe { signal(number, 0) };
    }
    let handler: extern "C" fn(i32) = heard;
    for number in [INTERRUPT, TERMINATE, UPDATE] {
        // Safety: the handler only sets a flag, and lives as long as the program.
        unsafe { signal(number, handler as usize) };
    }
}

#[cfg(unix)]
pub fn pass_on(child: &Child, number: i32) {
    // Safety: it takes two numbers. The child is still ours and not waited for, so its number is nobody else's.
    unsafe { kill(child.id() as i32, number) };
}

#[cfg(not(unix))]
pub fn listen() {}

#[cfg(not(unix))]
pub fn pass_on(_: &Child, _: i32) {}
