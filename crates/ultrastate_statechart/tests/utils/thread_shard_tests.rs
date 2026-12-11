// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Which shard of the coverage counters each thread counts in: a process
//! of its own, since in a test binary every thread that counts holds one.

use std::sync::{Barrier, BarrierWaitResult};
use std::thread;
use ultrastate_statechart::{cover_shard, COVER_ON, COVER_SHARDS};

/// The shards of `threads` threads alive at once.
fn together(threads: usize) -> Vec<Option<usize>> {
    let alive = Barrier::new(threads);
    thread::scope(|s| {
        let all: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let shard = cover_shard();
                    let _: BarrierWaitResult = alive.wait();
                    shard
                })
            })
            .collect();
        all.into_iter().map(|t| t.join().ok().flatten()).collect()
    })
}

fn main() {
    const { assert!(COVER_ON, "the threads count") };
    let every: Vec<Option<usize>> = (0..COVER_SHARDS).map(Some).collect();
    // Sixteen threads alive at once each hold a shard of their own.
    let mut sixteen = together(COVER_SHARDS);
    sixteen.sort_unstable();
    assert_eq!(sixteen, every);
    // A seventeenth alive with them shares one of theirs.
    let mut seventeen = together(COVER_SHARDS + 1);
    assert_eq!(seventeen.len(), COVER_SHARDS + 1);
    seventeen.sort_unstable();
    seventeen.dedup();
    assert_eq!(seventeen, every);
    // A thread's shard is freed when it exits: threads one after another
    // each hold the lowest.
    for _ in 0..4 {
        assert_eq!(together(1), [Some(0)]);
    }
    println!("ultrastate_statechart_shards: ok");
}
