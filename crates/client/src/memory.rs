//! Memory that grows in large steps.
//!
//! A browser takes about 10 ms to give a large game more memory, however little it is, and the usual way asks for a little
//! at a time: a game that loaded ground while people walked made picture after picture late.

use std::alloc::{GlobalAlloc, Layout};

/// Takes memory from another source. Whenever that had to grow, it grows by a good deal more at once.
pub struct InSteps<A> {
    from: A,
    /// How many bytes there are, used or not.
    size: fn() -> usize,
}

/// How much more to take when there are `size` bytes: a part of them, so that a small game stays small. Nobody pays for
/// what is never written to.
const fn step(size: usize) -> usize {
    let step = size / 4;
    if step > 128 << 20 { 128 << 20 } else { step }
}

impl<A: GlobalAlloc> InSteps<A> {
    pub const fn new(from: A, size: fn() -> usize) -> Self {
        Self { from, size }
    }

    fn watch(&self, take: impl FnOnce() -> *mut u8) -> *mut u8 {
        let before = (self.size)();
        let taken = take();
        let size = (self.size)();
        if size > before
            && !cfg!(fault = "memory_grows_by_crumbs")
            && let Ok(more) = Layout::from_size_align(step(size), 16)
            && more.size() > 0
        {
            // SAFETY: the size is not zero, and what is given back was taken with the same layout. What was given back
            // stays with the source. If there is not so much, nothing changes.
            unsafe {
                let room = self.from.alloc(more);
                if !room.is_null() {
                    self.from.dealloc(room, more);
                }
            }
        }
        taken
    }
}

/// The source keeps the size of a block just before it. The compiler knows where a block came from, and that nobody may
/// look there. If it can see both the taking and the giving back, as it can within this crate, it leaves out that look, and
/// the source stops the page because the size is wrong. So it must not know what this points to.
fn opaque(block: *mut u8) -> *mut u8 {
    std::hint::black_box(block)
}

// SAFETY: every call goes to the source as it is, and what the source gives is returned as it is.
unsafe impl<A: GlobalAlloc> GlobalAlloc for InSteps<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.watch(|| unsafe { self.from.alloc(layout) })
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        self.watch(|| unsafe { self.from.alloc_zeroed(layout) })
    }

    #[inline(never)]
    unsafe fn realloc(&self, old: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let old = opaque(old);
        self.watch(|| unsafe { self.from.realloc(old, layout, size) })
    }

    #[inline(never)]
    unsafe fn dealloc(&self, old: *mut u8, layout: Layout) {
        unsafe { self.from.dealloc(opaque(old), layout) }
    }
}

#[cfg(target_arch = "wasm32")]
#[global_allocator]
static MEMORY: InSteps<std::alloc::System> =
    InSteps::new(std::alloc::System, || core::arch::wasm32::memory_size(0) << 16);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    static USED: AtomicUsize = AtomicUsize::new(0);
    static SIZE: AtomicUsize = AtomicUsize::new(0);
    static GROWN: AtomicUsize = AtomicUsize::new(0);

    /// Like that of a browser: grows by exactly what is missing, and never gives anything back. Hands out no real memory.
    struct Browser;

    unsafe impl GlobalAlloc for Browser {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let used = USED.fetch_add(layout.size(), Relaxed) + layout.size();
            if SIZE.fetch_max(used, Relaxed) < used {
                GROWN.fetch_add(1, Relaxed);
            }
            std::ptr::without_provenance_mut(16)
        }

        unsafe fn dealloc(&self, _: *mut u8, layout: Layout) {
            USED.fetch_sub(layout.size(), Relaxed);
        }
    }

    #[test]
    fn memory_seldom_grows_and_not_by_much_too_much() {
        let memory = InSteps::new(Browser, || SIZE.load(Relaxed));
        let layout = Layout::from_size_align(1 << 20, 16).unwrap();
        // 900 MB, one after another.
        for _ in 0..900 {
            unsafe { memory.alloc(layout) };
        }
        let (grown, size) = (GROWN.load(Relaxed), SIZE.load(Relaxed) >> 20);
        assert!(grown < 60, "it grew {grown} times");
        assert!((900..=900 + 128).contains(&size), "{size} MB for 900");
    }
}
