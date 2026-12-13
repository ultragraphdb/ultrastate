// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The market through which the checker's threads share their frontier.

use crate::utils::market::Market;
use crate::Bound;
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// Batches of jobs shared between the checker's threads, and why the
/// market closed.
///
/// The market closes in one of three ways: every thread is out of jobs and
/// none is left to share (the frontier is empty), a thread stops it at a
/// bound ([`JobBroker::stop`]), or a thread aborts it
/// ([`JobBroker::abort`]).
pub(crate) struct JobBroker<Job> {
    market: Mutex<Market<Job>>,
    has_jobs: Condvar,
}

impl<Job> JobBroker<Job> {
    /// A market open to `threads` threads, holding `jobs`.
    pub(crate) fn new(threads: usize, jobs: VecDeque<Job>) -> Self {
        Self {
            market: Mutex::new(Market {
                open: true,
                threads,
                working: threads,
                batches: vec![jobs],
                next: Vec::new(),
                stopped: None,
                aborted: false,
            }),
            has_jobs: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Market<Job>> {
        self.market.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes `next`, jobs of the next level, and returns a batch of jobs,
    /// waiting while other threads may still share some. Empty once the
    /// market is closed.
    ///
    /// The last thread to run out of jobs offers the next level's batches,
    /// or closes the market if there are none. A level is offered only once
    /// every job of the one before is done, so a breadth-first search
    /// generates each state from a parent one level above it.
    pub(crate) fn pop(&self, next: VecDeque<Job>) -> VecDeque<Job> {
        let mut market = self.lock();
        if !next.is_empty() {
            market.next.push(next);
        }
        loop {
            if !market.open {
                return VecDeque::new();
            }
            if let Some(jobs) = market.batches.pop() {
                return jobs;
            }
            market.working = market.working.saturating_sub(1);
            if market.working == 0 {
                if let Some(jobs) = market.next.pop() {
                    market.batches = std::mem::take(&mut market.next);
                    market.working = 1;
                    self.has_jobs.notify_all();
                    return jobs;
                }
                market.open = false;
                self.has_jobs.notify_all();
                return VecDeque::new();
            }
            market = self
                .has_jobs
                .wait(market)
                .unwrap_or_else(PoisonError::into_inner);
            market.working += 1;
        }
    }

    /// Moves part of `jobs` to the market, one batch for each waiting
    /// thread. Clears `jobs` once the market is closed.
    pub(crate) fn split_and_push(&self, jobs: &mut VecDeque<Job>) {
        let mut market = self.lock();
        if !market.open {
            jobs.clear();
            return;
        }
        let waiting = market.threads.saturating_sub(market.working);
        let pieces = 1 + waiting.min(jobs.len());
        let size = jobs.len() / pieces;
        for _ in 1..pieces {
            let shared = jobs.split_off(jobs.len() - size);
            if !shared.is_empty() {
                market.batches.push(shared);
                self.has_jobs.notify_one();
            }
        }
    }

    /// Whether the market is open.
    pub(crate) fn is_open(&self) -> bool {
        self.lock().open
    }

    /// Closes the market at `bound`, unless it was stopped at a bound or
    /// aborted before. A market closed because the frontier emptied is
    /// stopped at `bound` too: the work after the search, the `eventually`
    /// properties' cycle check, reached it.
    pub(crate) fn stop(&self, bound: Bound) {
        let mut market = self.lock();
        if market.stopped.is_none() && !market.aborted {
            market.stopped = Some(bound);
        }
        market.open = false;
        self.has_jobs.notify_all();
    }

    /// Closes the market without naming a bound: a thread panicked, or the
    /// checker was dropped.
    pub(crate) fn abort(&self) {
        let mut market = self.lock();
        market.open = false;
        market.aborted = true;
        self.has_jobs.notify_all();
    }

    /// The bound at which the market was stopped, if any.
    pub(crate) fn stopped(&self) -> Option<Bound> {
        self.lock().stopped
    }

    /// Whether the market was aborted.
    pub(crate) fn aborted(&self) -> bool {
        self.lock().aborted
    }
}
