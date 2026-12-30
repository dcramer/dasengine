//! Work that waits for a thread. The most urgent goes first.

use das_client::allowance::{Line, Urgent};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

pub struct Queue<T> {
    line: Mutex<(Line<T>, bool)>,
    bell: Condvar,
}

impl<T: Send + 'static> Queue<T> {
    /// Starts threads that do this with everything that is pushed.
    pub fn start(name: &str, threads: usize, work: impl Fn(T) + Clone + Send + 'static) -> Arc<Self> {
        let queue = Arc::new(Self { line: Mutex::default(), bell: Condvar::new() });
        for number in 1..=threads {
            let (queue, work) = (queue.clone(), work.clone());
            let thread = std::thread::Builder::new().name(format!("{name} {number}"));
            let started = thread.spawn(move || {
                while let Some(next) = queue.next() {
                    work(next);
                }
            });
            // Fewer do as well, only later. With none nothing would ever come.
            assert!(started.is_ok() || number > 1, "this computer gives us no thread. Close other programs");
        }
        queue
    }

    fn line(&self) -> MutexGuard<'_, (Line<T>, bool)> {
        // Nobody panics while they have it, and a line is whole at any time.
        self.line.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn push(&self, urgent: Urgent, work: T) {
        self.line().0.push(urgent, work);
        self.bell.notify_one();
    }

    /// Waits for something to do. `None` at the end.
    fn next(&self) -> Option<T> {
        let mut line = self.line();
        loop {
            if line.1 {
                return None;
            }
            if let Some(next) = line.0.pop() {
                return Some(next);
            }
            line = self.bell.wait(line).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Its threads end after what they do now. The rest is never done.
    pub fn close(&self) {
        self.line().1 = true;
        self.bell.notify_all();
    }
}
