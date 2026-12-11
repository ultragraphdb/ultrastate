// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its arena),
// Apache-2.0.

//! The regions of the arena: one to a thread, mapped once, taken over by
//! the next thread when one ends, and bumped by each allocation.

use super::RESERVE;
use std::alloc::Layout;
use std::cell::Cell;
use std::ffi::{c_int, c_void};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

extern "C" {
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: c_int,
        flags: c_int,
        fd: c_int,
        offset: i64,
    ) -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> c_int;
}

// The flags are written as their sums, each flag a bit of its own.
/// `PROT_READ` (0x1) and `PROT_WRITE` (0x2).
const PROT_READ_WRITE: c_int = 0x3;
/// `MAP_PRIVATE` (0x2), `MAP_ANONYMOUS` (0x20) and `MAP_NORESERVE`
/// (0x4000): the reserve is address space, not memory committed.
#[cfg(target_os = "linux")]
const MAP_FLAGS: c_int = 0x4022;
/// `MAP_PRIVATE` (0x2) and `MAP_ANON` (0x1000).
#[cfg(not(target_os = "linux"))]
const MAP_FLAGS: c_int = 0x1002;
/// What `mmap` returns when it fails: `(void *) -1`.
const MAP_FAILED: usize = usize::MAX;

/// Where allocations start: past the word that says where the next one
/// does.
const START: usize = 64;
/// The most regions: one for each thread that explores at once.
const REGIONS_MAX: usize = 1024;

/// Whether the binary's global allocator is [`Arena`](super::Arena): set
/// by its first allocation.
static INSTALLED: AtomicBool = AtomicBool::new(false);
/// Every region mapped, so that memory from one is known as the arena's
/// wherever it is freed.
static REGIONS: [AtomicUsize; REGIONS_MAX] = [const { AtomicUsize::new(0) }; REGIONS_MAX];
/// The slots of `REGIONS` claimed, each by a mapping that succeeded; past
/// `REGIONS_MAX` once every slot is claimed.
static REGION_COUNT: AtomicUsize = AtomicUsize::new(0);
/// Below and above every region: most memory lies outside both at once.
static LOWEST: AtomicUsize = AtomicUsize::new(usize::MAX);
static HIGHEST: AtomicUsize = AtomicUsize::new(0);
/// The regions of threads that ended, for the next thread to take over.
static FREE: [AtomicUsize; REGIONS_MAX] = [const { AtomicUsize::new(0) }; REGIONS_MAX];

thread_local! {
    /// Whether this thread allocates in its arena.
    static ON: Cell<bool> = const { Cell::new(false) };
    /// This thread's region; 0 before it has one.
    static REGION: Cell<usize> = const { Cell::new(0) };
    /// Hands this thread's region back when the thread ends.
    static HANDBACK: Handback = const { Handback };
}

/// Hands the thread's region back, for the next thread, when dropped.
struct Handback;

impl Drop for Handback {
    fn drop(&mut self) {
        let base = REGION.with(|r| r.replace(0));
        if base == 0 {
            return;
        }
        for slot in &FREE {
            if slot
                .compare_exchange(0, base, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                return;
            }
        }
    }
}

/// Puts the thread's arena back as it was, also when a panic unwinds.
struct Was(bool);

impl Drop for Was {
    fn drop(&mut self) {
        ON.with(|o| o.set(self.0));
    }
}

/// Note that the arena allocates for this binary.
pub(super) fn mark_installed() {
    if !INSTALLED.load(Ordering::Relaxed) {
        INSTALLED.store(true, Ordering::Relaxed);
    }
}

/// Whether this binary's global allocator is [`Arena`](super::Arena).
pub(crate) fn installed() -> bool {
    drop(std::hint::black_box(Box::new(0u8)));
    INSTALLED.load(Ordering::Relaxed)
}

/// Whether what this thread allocates now comes from its arena: whenever
/// it is turned on, also while the thread panics, so that what a panic
/// caught in a step allocates, and what a drop allocates or grows as a
/// panic unwinds, lies in the region with the rest of the world.
pub(super) fn arena_on() -> bool {
    ON.with(Cell::get)
}

/// Run `f` with this thread's allocations in its arena.
pub(crate) fn on<R>(f: impl FnOnce() -> R) -> R {
    let _was = Was(ON.with(|o| o.replace(true)));
    f()
}

/// Run `f` with this thread's allocations outside its arena.
pub(crate) fn off<R>(f: impl FnOnce() -> R) -> R {
    let _was = Was(ON.with(|o| o.replace(false)));
    f()
}

/// Whether `at` lies in a region: memory the arena gave, never freed.
pub(super) fn ours(at: *mut u8) -> bool {
    let at = at.addr();
    if !(LOWEST.load(Ordering::Acquire)..HIGHEST.load(Ordering::Acquire)).contains(&at) {
        return false;
    }
    let count = REGION_COUNT.load(Ordering::Acquire).min(REGIONS_MAX);
    // A slot still 0 is claimed by a region not yet stored, which has given
    // nothing yet.
    REGIONS[..count]
        .iter()
        .map(|r| r.load(Ordering::Acquire))
        .filter(|base| *base != 0)
        .any(|base| (base..base + RESERVE).contains(&at))
}

/// A region a thread that ended handed back.
fn take_free() -> Option<usize> {
    FREE.iter().find_map(|slot| {
        let base = slot.load(Ordering::Acquire);
        let taken = base != 0
            && slot
                .compare_exchange(base, 0, Ordering::AcqRel, Ordering::Acquire)
                .is_ok();
        taken.then_some(base)
    })
}

/// A region newly mapped, in a slot of its own; `None` when every slot is
/// claimed or the mapping fails, which claims no slot.
fn map() -> Option<usize> {
    if REGION_COUNT.load(Ordering::Acquire) >= REGIONS_MAX {
        return None;
    }
    // SAFETY: an anonymous private mapping at an address the kernel
    // chooses, which touches no memory in use.
    let at = unsafe { mmap(ptr::null_mut(), RESERVE, PROT_READ_WRITE, MAP_FLAGS, -1, 0) };
    let base = at.expose_provenance();
    if base == MAP_FAILED {
        return None;
    }
    let i = REGION_COUNT.fetch_add(1, Ordering::AcqRel);
    if i >= REGIONS_MAX {
        // SAFETY: the whole of the mapping just made, which nothing has
        // been given from and no slot names; should unmapping fail, the
        // mapping stays, unused.
        let _: c_int = unsafe { munmap(at, RESERVE) };
        return None;
    }
    // A region with a slot is never unmapped: memory from it must always
    // be told apart from the wrapped allocator's.
    let _: usize = LOWEST.fetch_min(base, Ordering::AcqRel);
    let _: usize = HIGHEST.fetch_max(base + RESERVE, Ordering::AcqRel);
    REGIONS[i].store(base, Ordering::Release);
    Some(base)
}

/// This thread's region: its own, one an ended thread handed back, or one
/// newly mapped; `None` when none can be had.
fn region() -> Option<*mut u8> {
    let mut base = REGION.with(Cell::get);
    if base == 0 {
        base = take_free().or_else(map)?;
        REGION.with(|r| r.set(base));
        // Touching the handback registers its destructor, which may
        // allocate: with the arena off.
        let _registered: bool = off(|| HANDBACK.try_with(|_| ()).is_ok());
    }
    Some(ptr::with_exposed_provenance_mut(base))
}

/// Empty this thread's region for a new world: its base, where the word
/// that says where the next allocation starts is kept; `None` when no
/// region can be had.
pub(crate) fn reset() -> Option<*mut u8> {
    let base = region()?;
    // SAFETY: the region's first word, inside the mapping, which only this
    // thread reads and writes.
    unsafe { base.cast::<usize>().write(START) };
    Some(base)
}

/// The bytes of the region at `base` in use: the whole world.
///
/// # Safety
///
/// `base` is this thread's region, as [`reset`] gave it.
pub(crate) unsafe fn used(base: *mut u8) -> usize {
    // SAFETY: the region's first word, as the caller promises.
    unsafe { base.cast::<usize>().read() }
}

/// A fresh run of this thread's region for `layout`; null when the
/// region cannot be had or is full.
pub(super) fn bump(layout: Layout) -> *mut u8 {
    let Some(base) = region() else {
        return ptr::null_mut();
    };
    // SAFETY: this thread's region, from `region`.
    let top = unsafe { used(base) };
    let start = (base.addr() + top).next_multiple_of(layout.align()) - base.addr();
    let Some(end) = start
        .checked_add(layout.size())
        .filter(|end| *end <= RESERVE)
    else {
        return ptr::null_mut();
    };
    // SAFETY: the region's first word, which only this thread reads and
    // writes.
    unsafe { base.cast::<usize>().write(end) };
    base.wrapping_add(start)
}
