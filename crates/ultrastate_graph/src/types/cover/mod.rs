// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A machine's coverage counters.

mod cover_shard;

use crate::{Counts, Graph, Kind, Tran, Unhandled};
use core::sync::atomic::{AtomicU64, Ordering};
use cover_shard::CoverShard;

/// Whether counting is compiled in: with the feature `cover`, and not in
/// an exploration (`--cfg ultrastate_explore`). A bench asserts that it is
/// not.
pub const COVER_ON: bool = cfg!(all(feature = "cover", not(ultrastate_explore)));

/// The shards a machine's counters are kept in, 16 while counting is on
/// and none while it is off. Up to 16 threads that count at once each
/// count in a shard of their own ([`cover_shard`](crate::cover_shard)).
pub const COVER_SHARDS: usize = if COVER_ON { 16 } else { 0 };

/// The counter of the signal of index `signal`, of `signals`, in the leaf
/// of number `leaf`: none for a signal past the last, whose place would
/// be another leaf's, or past what `usize` holds.
fn slot(leaf: u8, signal: usize, signals: usize) -> Option<usize> {
    if signal >= signals {
        return None;
    }
    usize::from(leaf).checked_mul(signals)?.checked_add(signal)
}

/// The sum of the counters `at` picks from each shard.
fn sum<'a>(counters: impl Iterator<Item = Option<&'a AtomicU64>>) -> u64 {
    counters.flatten().map(|c| c.load(Ordering::Relaxed)).sum()
}

/// The counters of a machine of `R` rows, and `U` pairs of a state and a
/// signal, kept in [`COVER_SHARDS`] shards. A count goes to the counting
/// thread's shard, so threads that count at once do not write to one
/// cache line; a read sums the shards, so a count read is exact once the
/// threads that counted have stopped.
#[derive(Debug)]
pub struct Cover<const R: usize, const U: usize> {
    shards: [CoverShard<R, U>; COVER_SHARDS],
    signal: fn(usize) -> &'static str,
}

impl<const R: usize, const U: usize> Cover<R, U> {
    /// Counters at zero, for a machine whose signal of index `i` is
    /// named `signal(i)` ([`Signal::name`](crate::Signal::name)).
    #[must_use]
    pub const fn new(signal: fn(usize) -> &'static str) -> Self {
        Cover {
            shards: [const { CoverShard::new() }; COVER_SHARDS],
            signal,
        }
    }

    /// The calling thread's shard. The shard is below `COVER_SHARDS`
    /// already; the remainder tells the compiler so, which cuts what
    /// counting adds to a dispatch from 3 ns to 1 ns (the `counting`
    /// bench).
    #[cfg(all(feature = "cover", not(ultrastate_explore)))]
    fn own(&self) -> Option<&CoverShard<R, U>> {
        self.shards.get(crate::cover_shard()? % COVER_SHARDS)
    }

    /// The row `row` was taken.
    #[inline]
    pub fn hit(&self, row: u16) {
        #[cfg(all(feature = "cover", not(ultrastate_explore)))]
        if let Some(count) = self.own().and_then(|s| s.rows.get(row as usize)) {
            let _: u64 = count.fetch_add(1, Ordering::Relaxed);
        }
        #[cfg(not(all(feature = "cover", not(ultrastate_explore))))]
        let _: u16 = row;
    }

    /// No state handled the signal of index `signal`, of `signals`, that
    /// arrived in the leaf of number `leaf`.
    #[inline]
    pub fn miss(&self, leaf: u8, signal: usize, signals: usize) {
        #[cfg(all(feature = "cover", not(ultrastate_explore)))]
        if let Some(count) =
            slot(leaf, signal, signals).and_then(|at| self.own()?.unhandled.get(at))
        {
            let _: u64 = count.fetch_add(1, Ordering::Relaxed);
        }
        #[cfg(not(all(feature = "cover", not(ultrastate_explore))))]
        let _: (u8, usize, usize) = (leaf, signal, signals);
    }

    /// How often the row `tran` names was taken.
    #[must_use]
    pub fn count(&self, tran: Tran) -> u64 {
        let row = tran.row() as usize;
        sum(self.shards.iter().map(|s| s.rows.get(row)))
    }

    /// How often the signal of index `signal`, of `signals`, arrived in
    /// the leaf of number `leaf` and no state handled it.
    #[must_use]
    pub fn missed(&self, leaf: u8, signal: usize, signals: usize) -> u64 {
        slot(leaf, signal, signals)
            .map_or(0, |at| sum(self.shards.iter().map(|s| s.unhandled.get(at))))
    }

    /// What was counted, for the machine whose graph is `graph`: the
    /// count of each row, and each pair of a leaf state and a signal no
    /// state handled that was met, in model order of the leaf and then
    /// by the signal's index.
    #[must_use]
    pub fn read(&self, graph: &Graph<R>) -> Counts {
        let rows = (0..R)
            .map(|row| sum(self.shards.iter().map(|s| s.rows.get(row))))
            .collect();
        let states = graph.rows().iter().filter(|r| r.kind == Kind::State);
        let signals = U.checked_div(states.clone().count()).unwrap_or(0);
        let mut unhandled = Vec::new();
        for (leaf, state) in states.enumerate() {
            for signal in 0..signals {
                let at = leaf * signals + signal;
                let count = sum(self.shards.iter().map(|s| s.unhandled.get(at)));
                if count > 0 {
                    let name = (self.signal)(signal);
                    unhandled.push(Unhandled::new(state.name, name, (leaf, signal), count));
                }
            }
        }
        Counts::new(rows, unhandled)
    }

    /// Every counter of every shard back to zero.
    pub fn reset(&self) {
        for shard in &self.shards {
            for count in shard.rows.iter().chain(&shard.unhandled) {
                count.store(0, Ordering::Relaxed);
            }
        }
    }
}
