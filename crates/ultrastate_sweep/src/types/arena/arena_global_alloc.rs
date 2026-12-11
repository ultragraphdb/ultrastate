// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its arena),
// Apache-2.0.

//! The arena as the global allocator.

use super::arena_region::{arena_on, bump, mark_installed, ours};
use crate::Arena;
use std::alloc::{GlobalAlloc, Layout};
use std::ptr;

// SAFETY: every pointer handed out is either the wrapped allocator's, or a
// fresh, aligned run of this thread's region that is not handed out again
// until the region's next allocation is put back below it, which only an
// exploration does, putting back the world that held it. Freeing memory of
// a region does nothing; everything else is the wrapped allocator's. A
// block is never moved across a region's edge while the arena is on:
// memory of the wrapped allocator, such as a buffer outside the world that
// a panic hook writes to, stays the wrapped allocator's, and a block of
// the region stays in it, also while a panic unwinds.
unsafe impl<A: GlobalAlloc> GlobalAlloc for Arena<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        mark_installed();
        if arena_on() {
            return bump(layout);
        }
        // SAFETY: the caller's layout, as the caller promises it.
        unsafe { self.inner.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        mark_installed();
        if !arena_on() {
            // SAFETY: the caller's layout, as the caller promises it.
            return unsafe { self.inner.alloc_zeroed(layout) };
        }
        let at = bump(layout);
        if !at.is_null() {
            // SAFETY: a fresh run of `layout.size()` bytes of the region.
            unsafe { at.write_bytes(0, layout.size()) };
        }
        at
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        if !ours(at) {
            // SAFETY: the wrapped allocator's memory, freed as the caller
            // promises.
            unsafe { self.inner.dealloc(at, layout) };
        }
    }

    /// The wrapped allocator's memory stays the wrapped allocator's. A
    /// block of a region moves to a fresh run of this thread's region while
    /// the arena is on, and to the wrapped allocator while it is off.
    unsafe fn realloc(&self, at: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if !ours(at) {
            // SAFETY: the wrapped allocator's memory, as the caller
            // promises.
            return unsafe { self.inner.realloc(at, layout, new_size) };
        }
        // SAFETY: the caller promises that `new_size` rounded up to the
        // alignment does not overflow `isize`.
        let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        // SAFETY: `new_size` is not zero, as the caller promises.
        let new = unsafe { self.alloc(new_layout) };
        if !new.is_null() {
            // SAFETY: both runs hold at least the bytes copied, and a fresh
            // run overlaps no other. The old block, of a region, needs no
            // freeing.
            unsafe { ptr::copy_nonoverlapping(at, new, layout.size().min(new_size)) };
        }
        new
    }
}
