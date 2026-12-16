//! Threads that wait for work. Starting eight threads takes 0.2 ms, and a tick shares its work several times.

use std::{
    any::Any,
    cell::Cell,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError},
};

/// Half of the cores, because the others have work too.
pub(crate) fn cores() -> usize {
    static CORES: OnceLock<usize> = OnceLock::new();
    // A browser's worker cannot start threads this way.
    let count = || std::thread::available_parallelism().map_or(1, |all| (all.get() / 2).clamp(1, 8));
    if cfg!(target_arch = "wasm32") { 1 } else { *CORES.get_or_init(count) }
}

/// A borrowed piece of work without its lifetime. Only [`together`] makes one, and it does not return before nobody has
/// it any more.
#[derive(Clone, Copy)]
struct Work(*const (dyn Fn() + Sync));

// SAFETY: what it points to is `Sync`, so any thread may call it.
unsafe impl Send for Work {}

#[derive(Default)]
struct Board {
    work: Option<Work>,
    /// Goes up with each new piece of work, so that nobody takes the same one twice.
    number: u64,
    /// Helpers that may still take part in it.
    wanted: usize,
    /// Helpers that are at it now.
    busy: usize,
    problem: Option<Box<dyn Any + Send>>,
    /// Helpers that were started.
    helpers: usize,
}

#[derive(Default)]
struct Room {
    board: Mutex<Board>,
    news: Condvar,
    done: Condvar,
    /// Held by whoever has the helpers.
    taken: Mutex<()>,
}

thread_local! {
    /// This thread takes part in shared work already.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

fn room() -> &'static Room {
    static ROOM: OnceLock<Room> = OnceLock::new();
    ROOM.get_or_init(Room::default)
}

impl Room {
    fn board(&self) -> MutexGuard<'_, Board> {
        // Nothing that can fail runs while it is held.
        self.board.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn help(&self) {
        INSIDE.set(true);
        let mut last = 0;
        let mut board = self.board();
        loop {
            let new = board.number != last && board.wanted > 0;
            let Some(work) = board.work.filter(|_| new) else {
                board = self.news.wait(board).unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            last = board.number;
            board.wanted -= 1;
            board.busy += 1;
            drop(board);
            // SAFETY: `together` waits until `busy` is 0 before the work goes away, and takes it off the board first.
            let done = catch_unwind(AssertUnwindSafe(|| unsafe { (*work.0)() }));
            board = self.board();
            if let Err(problem) = done {
                board.problem.get_or_insert(problem);
            }
            board.busy -= 1;
            if board.busy == 0 {
                self.done.notify_all();
            }
        }
    }
}

/// Runs the same work on this thread and on up to `cores - 1` others at the same time, and returns when all are done. The
/// others may come too late to do anything, so the work must be such that one alone can do it all.
pub(crate) fn together(cores: usize, work: &(dyn Fn() + Sync)) {
    let room = room();
    // Inside of other shared work, or while someone else has the helpers, this thread does it alone.
    let turn = if INSIDE.get() { None } else { room.taken.try_lock().ok() };
    let Some(turn) = turn.filter(|_| cores > 1 && !cfg!(target_arch = "wasm32")) else {
        return work();
    };
    let helpers = (cores - 1).min(self::cores().max(2) - 1);
    // SAFETY: only the lifetime changes. Below, the work is taken off the board, and nobody is at it when this returns.
    let erased = Work(unsafe {
        std::mem::transmute::<*const (dyn Fn() + Sync + '_), *const (dyn Fn() + Sync + 'static)>(work)
    });
    {
        let mut board = room.board();
        while board.helpers < helpers {
            // Without a helper it takes longer, and nothing else.
            let start = std::thread::Builder::new().name("helper".to_owned()).spawn(|| self::room().help());
            if start.is_err() {
                break;
            }
            board.helpers += 1;
        }
        board.number += 1;
        (board.work, board.wanted, board.problem) = (Some(erased), helpers, None);
    }
    (0..helpers).for_each(|_| room.news.notify_one());
    INSIDE.set(true);
    let mine = catch_unwind(AssertUnwindSafe(work));
    INSIDE.set(false);
    let mut board = room.board();
    board.work = None;
    while board.busy > 0 {
        board = room.done.wait(board).unwrap_or_else(PoisonError::into_inner);
    }
    let theirs = board.problem.take();
    drop(board);
    drop(turn);
    if let Some(problem) = mine.err().or(theirs) {
        resume_unwind(problem);
    }
}
