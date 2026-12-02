//! Test-only `GlobalAlloc` wrapper that counts allocations and deallocations on the active thread.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
    static DEALLOCS: Cell<usize> = const { Cell::new(0) };
}

pub struct CountingAllocator;

#[allow(
    unsafe_code,
    reason = "GlobalAlloc is an unsafe trait required to count allocations in realtime tests"
)]
// SAFETY: every method delegates directly to `std::alloc::System` with identical arguments.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if TRACKING.with(Cell::get) {
            ALLOCS.with(|c| c.set(c.get() + 1));
        }
        // SAFETY: delegated to `std::alloc::System::alloc` with the caller's `layout`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if TRACKING.with(Cell::get) {
            DEALLOCS.with(|c| c.set(c.get() + 1));
        }
        // SAFETY: delegated to `std::alloc::System::dealloc` with the caller's `ptr` and `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if TRACKING.with(Cell::get) {
            ALLOCS.with(|c| c.set(c.get() + 1));
        }
        // SAFETY: delegated to `std::alloc::System::alloc_zeroed` with the caller's `layout`.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if TRACKING.with(Cell::get) {
            ALLOCS.with(|c| c.set(c.get() + 1));
            DEALLOCS.with(|c| c.set(c.get() + 1));
        }
        // SAFETY: delegated to `std::alloc::System::realloc` with the caller's arguments.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

pub fn measure<F: FnOnce()>(work: F) -> (usize, usize) {
    TRACKING.with(|t| t.set(false));
    ALLOCS.with(|c| c.set(0));
    DEALLOCS.with(|c| c.set(0));
    TRACKING.with(|t| t.set(true));
    work();
    TRACKING.with(|t| t.set(false));
    (ALLOCS.with(Cell::get), DEALLOCS.with(Cell::get))
}
