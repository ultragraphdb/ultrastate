// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The shard of the coverage counters each counting thread counts in.
//!
//! A thread holds the lowest shard no other live thread holds, from its
//! first count until it exits. A thread that finds every shard held
//! shares one, the next in turn. Which shard a thread counts in spreads
//! the threads over cache lines; the counts stay exact whatever it is,
//! since every count is an atomic add, so the shards are claimed and freed
//! with relaxed ordering.

#[cfg(all(feature = "cover", not(ultrastate_explore)))]
use crate::COVER_SHARDS;
#[cfg(all(feature = "cover", not(ultrastate_explore)))]
use core::cell::Cell;
#[cfg(all(feature = "cover", not(ultrastate_explore)))]
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

/// The shards held by live threads, a bit each.
#[cfg(all(feature = "cover", not(ultrastate_explore)))]
static HELD: AtomicU32 = AtomicU32::new(0);

/// The turn of the threads that find every shard held.
#[cfg(all(feature = "cover", not(ultrastate_explore)))]
static TURN: AtomicUsize = AtomicUsize::new(0);

#[cfg(all(feature = "cover", not(ultrastate_explore)))]
const _: () = assert!(COVER_SHARDS < 32, "a shard is a bit of `HELD`");

/// No shard yet.
#[cfg(all(feature = "cover", not(ultrastate_explore)))]
const NONE: usize = usize::MAX;

/// The shard a thread holds alone, freed when the thread exits.
#[cfg(all(feature = "cover", not(ultrastate_explore)))]
struct Held(Cell<usize>);

#[cfg(all(feature = "cover", not(ultrastate_explore)))]
impl Drop for Held {
    fn drop(&mut self) {
        let at = self.0.get();
        if at != NONE {
            let _: u32 = HELD.fetch_and(!(1 << at), Ordering::Relaxed);
        }
    }
}

#[cfg(all(feature = "cover", not(ultrastate_explore)))]
std::thread_local! {
    /// The calling thread's shard, read on every count: a plain value with
    /// nothing to drop, so reading it checks nothing.
    static AT: Cell<usize> = const { Cell::new(NONE) };
    /// The shard the calling thread holds alone, touched only when it first
    /// counts, and freed when it exits.
    static OWN: Held = const { Held(Cell::new(NONE)) };
}

/// The lowest shard no live thread holds, now held, and `true`; with
/// every shard held, the next in turn, shared, and `false`.
#[cfg(all(feature = "cover", not(ultrastate_explore)))]
fn claim() -> (usize, bool) {
    let all: u32 = (1 << COVER_SHARDS) - 1;
    let mut held = HELD.load(Ordering::Relaxed);
    loop {
        let free = !held & all;
        if free == 0 {
            return (TURN.fetch_add(1, Ordering::Relaxed) % COVER_SHARDS, false);
        }
        let at = free.trailing_zeros();
        match HELD.compare_exchange_weak(held, held | 1 << at, Ordering::Relaxed, Ordering::Relaxed)
        {
            Ok(_) => return (at as usize, true),
            Err(now) => held = now,
        }
    }
}

/// The calling thread's first count: its shard claimed, and kept in `AT`.
/// A shard claimed while the thread exits, after `OWN` was dropped, is
/// freed at once and counted in, shared.
#[cfg(all(feature = "cover", not(ultrastate_explore)))]
#[cold]
#[inline(never)]
fn first() -> usize {
    let (at, held) = claim();
    if held && OWN.try_with(|own| own.0.set(at)).is_err() {
        let _: u32 = HELD.fetch_and(!(1 << at), Ordering::Relaxed);
    }
    AT.set(at);
    at
}

/// The shard of the coverage counters the calling thread counts in, or
/// none while counting is off ([`COVER_ON`](crate::COVER_ON)). A thread
/// holds the lowest shard no other live thread holds, from its first
/// count until it exits; a thread that finds every shard held shares one.
/// A thread that counts while it exits, after its shard was freed, goes
/// on counting in it, shared.
#[cfg(all(feature = "cover", not(ultrastate_explore)))]
#[must_use]
pub fn cover_shard() -> Option<usize> {
    let at = AT.get();
    Some(if at == NONE { first() } else { at })
}

/// The shard of the coverage counters the calling thread counts in, or
/// none while counting is off ([`COVER_ON`](crate::COVER_ON)).
#[cfg(not(all(feature = "cover", not(ultrastate_explore))))]
#[must_use]
pub const fn cover_shard() -> Option<usize> {
    None
}
