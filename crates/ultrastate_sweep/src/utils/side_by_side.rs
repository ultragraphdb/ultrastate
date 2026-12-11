// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Explorations run side by side, one to a core.

use std::num::NonZeroUsize;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// Run `explore` on each of `explorations` side by side, one thread to a
/// core: what each came to, in the order given. Each thread has its own
/// arena, so each exploration keeps its world apart.
pub fn side_by_side<E, R, F>(explorations: &[E], explore: F) -> Vec<R>
where
    E: Sync,
    R: Send,
    F: Fn(&E) -> R + Sync,
{
    let cores = thread::available_parallelism().map_or(1, NonZeroUsize::get);
    side_by_side_on(explorations, cores, explore)
}

/// Run `explore` on each of `explorations` side by side on at most
/// `threads` threads, each taking the next exploration not yet taken: what
/// each came to, in the order given.
///
/// # Panics
///
/// When `explore` panics, with its panic.
pub fn side_by_side_on<E, R, F>(explorations: &[E], threads: usize, explore: F) -> Vec<R>
where
    E: Sync,
    R: Send,
    F: Fn(&E) -> R + Sync,
{
    let next = AtomicUsize::new(0);
    let threads = threads.clamp(1, explorations.len().max(1));
    let mut done: Vec<(usize, R)> = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(exploration) = explorations.get(i) else {
                            return mine;
                        };
                        mine.push((i, explore(exploration)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap_or_else(|payload| resume_unwind(payload)))
            .collect()
    });
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}
