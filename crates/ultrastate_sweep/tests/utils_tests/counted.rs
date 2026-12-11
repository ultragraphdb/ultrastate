// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The system's allocator, counting on each thread the memory it frees:
//! what the arena wraps in the tests, to tell which frees reach it.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    /// The frees on this thread.
    static FREES: Cell<usize> = const { Cell::new(0) };
}

/// The system's allocator, counting the frees on each thread.
#[derive(Debug)]
pub struct Counted;

impl Counted {
    /// The frees on this thread so far.
    pub fn frees() -> usize {
        FREES.with(Cell::get)
    }
}

// SAFETY: every call is the system allocator's, with the caller's
// promises; the count allocates nothing.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as the caller promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as the caller promises.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        // A thread that is ending may have no count left; its frees are
        // not counted.
        FREES
            .try_with(|frees| frees.set(frees.get() + 1))
            .unwrap_or_default();
        // SAFETY: as the caller promises.
        unsafe { System.dealloc(at, layout) }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: as the caller promises.
        unsafe { System.realloc(at, layout, new_size) }
    }
}
