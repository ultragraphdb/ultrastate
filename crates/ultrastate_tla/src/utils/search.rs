// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

/// What a search over the indexes `0..count` found.
pub(crate) struct Found<F, S> {
    /// The failure at the smallest failing index, with that index.
    pub failure: Option<(u64, F)>,
    /// Each worker's accumulator.
    pub states: Vec<S>,
}

/// Runs `check` on `threads` workers over the indexes `0..count`, each worker with its own
/// accumulator made by `init`, and finds the failure at the smallest index: a worker stops at
/// the first index past the least failing index found so far, so the result does not depend
/// on the schedule.
pub(crate) fn search<F, S, I, C>(count: u64, threads: usize, init: I, check: C) -> Found<F, S>
where
    F: Send,
    S: Send,
    I: Fn() -> S + Sync,
    C: Fn(&mut S, u64) -> Option<F> + Sync,
{
    let least = AtomicU64::new(u64::MAX);
    let failure: Mutex<Option<(u64, F)>> = Mutex::new(None);
    let workers = u64::try_from(threads.max(1)).unwrap_or(1);
    let states = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|worker| {
                let (least, failure, init, check) = (&least, &failure, &init, &check);
                scope.spawn(move || {
                    let mut state = init();
                    let mut index = worker;
                    while index < count && index < least.load(Ordering::Relaxed) {
                        if let Some(found) = check(&mut state, index) {
                            let mut slot = failure.lock().unwrap_or_else(PoisonError::into_inner);
                            if slot.as_ref().is_none_or(|(at, _)| index < *at) {
                                *slot = Some((index, found));
                                least.store(index, Ordering::Relaxed);
                            }
                            break;
                        }
                        index += workers;
                    }
                    state
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
            })
            .collect()
    });
    Found {
        failure: failure.into_inner().unwrap_or_else(PoisonError::into_inner),
        states,
    }
}
