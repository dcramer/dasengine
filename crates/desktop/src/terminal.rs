//! Words for whoever started the program.
//!
//! On Windows a game that people click has no terminal, or an empty black window would stand behind it. Started from a
//! terminal it has none either, unless it asks for that one. If nobody would read why it cannot go on, a small window says it.

/// Finds the terminal that the program was started from. Call it first.
pub fn find() {
    #[cfg(windows)]
    windows::find();
}

/// Why the program ends.
pub fn fail(game: &str, problem: &str) {
    eprintln!("FAILED: {problem}");
    #[cfg(windows)]
    windows::tell(game, problem);
    #[cfg(not(windows))]
    let _ = game;
}

#[cfg(windows)]
mod windows {
    use std::{
        ffi::c_void,
        sync::atomic::{AtomicBool, Ordering::Relaxed},
    };

    type Handle = *mut c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(which: u32) -> Handle;
        fn SetStdHandle(which: u32, handle: Handle) -> i32;
        fn AttachConsole(process: u32) -> i32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: Handle, text: *const u16, title: *const u16, kind: u32) -> i32;
    }

    /// Output and problems.
    const BOTH: [u32; 2] = [-11_i32 as u32, -12_i32 as u32];
    const PARENT: u32 = u32::MAX;
    const ERROR_SIGN: u32 = 0x10;

    static NOBODY_READS: AtomicBool = AtomicBool::new(false);

    fn there(handle: Handle) -> bool {
        // -1 is how Windows says that something went wrong.
        !handle.is_null() && handle as isize != -1
    }

    pub fn find() {
        // Safety: these only read and set what belongs to this program, before it has a second thread.
        unsafe {
            let before = BOTH.map(|which| GetStdHandle(which));
            let attached = AttachConsole(PARENT) != 0;
            // What somebody sent into a file or to another program stays there.
            for (which, handle) in BOTH.into_iter().zip(before) {
                if there(handle) {
                    SetStdHandle(which, handle);
                }
            }
            NOBODY_READS.store(!attached && !there(before[1]), Relaxed);
        }
        if NOBODY_READS.load(Relaxed) {
            std::panic::set_hook(Box::new(|panic| {
                // Another thread may break without the end of the game.
                if std::thread::current().name() == Some("main") {
                    tell("The game broke down", &panic.to_string());
                }
            }));
        }
    }

    pub fn tell(title: &str, words: &str) {
        if !NOBODY_READS.load(Relaxed) {
            return;
        }
        let [title, words] = [title, words].map(|text| text.encode_utf16().chain([0]).collect::<Vec<_>>());
        // Safety: both texts end with a 0 and live until the window is closed.
        unsafe { MessageBoxW(std::ptr::null_mut(), words.as_ptr(), title.as_ptr(), ERROR_SIGN) };
    }
}
