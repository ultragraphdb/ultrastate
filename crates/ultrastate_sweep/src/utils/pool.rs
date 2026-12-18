// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The pool through which a run's threads share the states they generate.
//!
//! Sharing work among threads follows stateright's job market
//! (<https://github.com/stateright/stateright>); this implementation is UltraState's own.

use crate::utils::end::End;
use crate::utils::stock::Stock;
use crate::Bound;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// Batches of work shared by `threads` threads.
///
/// A thread takes a batch, works it off, and asks for the next, handing over what it generated
/// for later. A thread with work left gives part of it to the threads that wait. When no thread
/// holds work and none is on offer, the batches kept for later are offered: breadth first, the
/// next level, which so starts only once the current one is done. When there are none, the
/// search is complete.
pub(crate) struct Pool<J> {
    stock: Mutex<Stock<J>>,
    wake: Condvar,
    /// The threads waiting for a batch; read without the lock to see whether to share.
    waiting: AtomicUsize,
    /// Whether the search ended; read without the lock between blocks of states.
    ended: AtomicBool,
}

impl<J> Pool<J> {
    /// A pool of `threads` threads that offers `first` as its first batch.
    pub(crate) fn new(threads: usize, first: Vec<J>) -> Self {
        let now = if first.is_empty() {
            Vec::new()
        } else {
            vec![first]
        };
        Self {
            stock: Mutex::new(Stock {
                now,
                later: Vec::new(),
                busy: threads,
                end: End::Open,
            }),
            wake: Condvar::new(),
            waiting: AtomicUsize::new(0),
            ended: AtomicBool::new(false),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Stock<J>> {
        self.stock.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `later` for later and returns the next batch for a thread whose work is done,
    /// waiting while other threads may still offer some. `None` once the search ended.
    pub(crate) fn take(&self, later: Vec<J>) -> Option<Vec<J>> {
        let mut stock = self.lock();
        if !later.is_empty() {
            stock.later.push(later);
        }
        stock.busy = stock.busy.saturating_sub(1);
        loop {
            if stock.end != End::Open {
                return None;
            }
            if let Some(batch) = stock.now.pop() {
                stock.busy += 1;
                return Some(batch);
            }
            if stock.busy == 0 {
                if stock.later.is_empty() {
                    self.finish(&mut stock, End::Complete);
                    return None;
                }
                stock.now = std::mem::take(&mut stock.later);
                self.wake.notify_all();
                continue;
            }
            let _: usize = self.waiting.fetch_add(1, Ordering::Relaxed);
            stock = self
                .wake
                .wait(stock)
                .unwrap_or_else(PoisonError::into_inner);
            let _: usize = self.waiting.fetch_sub(1, Ordering::Relaxed);
        }
    }

    /// Gives a waiting thread part of `work`, which the caller takes from its end: one equal
    /// part from its front for each thread waiting, as long as each part and what is kept hold
    /// a state.
    pub(crate) fn share(&self, work: &mut Vec<J>) {
        if self.waiting.load(Ordering::Relaxed) == 0 {
            return;
        }
        let mut stock = self.lock();
        let waiting = self.waiting.load(Ordering::Relaxed);
        let parts = 1 + waiting.min(work.len().saturating_sub(1));
        let size = work.len() / parts;
        for _ in 1..parts {
            let part: Vec<J> = work.drain(..size).collect();
            stock.now.push(part);
            self.wake.notify_one();
        }
    }

    /// Ends the search at `bound`, unless it was stopped or aborted before; see
    /// [`End::stopped_at`].
    pub(crate) fn stop(&self, bound: Bound) {
        let mut stock = self.lock();
        let end = stock.end.stopped_at(bound);
        self.finish(&mut stock, end);
    }

    /// Ends the search without a bound: a thread panicked, or the run was dropped.
    pub(crate) fn abort(&self) {
        let mut stock = self.lock();
        self.finish(&mut stock, End::Aborted);
    }

    /// Sets the end to `end` and wakes every waiting thread.
    fn finish(&self, stock: &mut Stock<J>, end: End) {
        stock.end = end;
        stock.now.clear();
        stock.later.clear();
        self.ended.store(true, Ordering::Relaxed);
        self.wake.notify_all();
    }

    /// Whether the search ended.
    pub(crate) fn ended(&self) -> bool {
        self.ended.load(Ordering::Relaxed)
    }

    /// How the search ended, or `End::Open`.
    pub(crate) fn end(&self) -> End {
        self.lock().end
    }
}
