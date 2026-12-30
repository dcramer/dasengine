//! Ends in good order when somebody presses Ctrl+C or the system shuts down, so that the world is kept.

use std::sync::atomic::{AtomicBool, Ordering};

static WANTED: AtomicBool = AtomicBool::new(false);

pub fn is_wanted() -> bool {
    WANTED.load(Ordering::Relaxed)
}

/// From now on the program is no longer just ended. The second time it is.
#[cfg(unix)]
pub fn listen() {
    const INTERRUPT: i32 = 2;
    const TERMINATE: i32 = 15;
    unsafe extern "C" {
        fn signal(number: i32, handler: usize) -> usize;
    }
    extern "C" fn heard(number: i32) {
        WANTED.store(true, Ordering::Relaxed);
        // Safety: `signal` is one of the few things a handler may call. 0 is what happens without us.
        unsafe { signal(number, 0) };
    }
    let handler: extern "C" fn(i32) = heard;
    for number in [INTERRUPT, TERMINATE] {
        // Safety: the handler only sets a flag, and lives as long as the program.
        unsafe { signal(number, handler as usize) };
    }
}

#[cfg(windows)]
pub fn listen() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: extern "system" fn(u32) -> i32, add: i32) -> i32;
    }
    extern "system" fn heard(_: u32) -> i32 {
        // 0 the second time: then Windows ends us at once.
        i32::from(!WANTED.swap(true, Ordering::Relaxed))
    }
    // Safety: the handler only sets a flag, and lives as long as the program.
    unsafe { SetConsoleCtrlHandler(heard, 1) };
}

#[cfg(not(any(unix, windows)))]
pub fn listen() {}
