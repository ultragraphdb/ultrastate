// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The threads of a model checker's run: each visits states in blocks and shares its work
//! through the pool. With `eventually` properties, one more thread waits for them and then
//! checks those properties.
//!
//! Visiting and expanding a state follows stateright's checker
//! (<https://github.com/stateright/stateright>); this implementation is UltraState's own.

use crate::utils::entry::Entry;
use crate::utils::liveness;
use crate::utils::order::Order;
use crate::utils::run::Run;
use crate::utils::unwind_guard::UnwindGuard;
use crate::{Bound, ExpansionObserver, Expectation, Model, SweepError};
use std::hash::Hash;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

/// The states a thread visits between two looks at the clock and at the pool.
const BLOCK: usize = 1_024;

/// Starts the threads of `run`, each showing the states it expands to `observer`. Returns
/// their handles, or, with `eventually` properties, the handle of the thread that joins them
/// and then checks those properties.
pub(crate) fn spawn<M, O>(run: &Arc<Run<M>>, observer: O) -> Vec<JoinHandle<()>>
where
    M: Model + Send + Sync + 'static,
    M::State: Hash + Clone + Send + Sync + 'static,
    M::Action: Clone + Send + Sync + 'static,
    O: ExpansionObserver<M> + Send + Sync + 'static,
{
    let observer = Arc::new(observer);
    let mut workers = Vec::with_capacity(run.plan.threads);
    for number in 0..run.plan.threads {
        let (run_by_thread, observer) = (Arc::clone(run), Arc::clone(&observer));
        let started = std::thread::Builder::new()
            .name(format!("sweep-{number}"))
            .spawn(move || work(&run_by_thread, observer.as_ref()));
        match started {
            Ok(worker) => workers.push(worker),
            Err(error) => run.record_error(SweepError::Panicked {
                message: format!("thread {number} not started: {error}"),
            }),
        }
    }
    let eventually = (run.properties.iter()).any(|p| p.expectation() == Expectation::Eventually);
    if !eventually {
        return workers;
    }
    let run_by_thread = Arc::clone(run);
    let started = std::thread::Builder::new()
        .name("sweep-liveness".to_owned())
        .spawn(move || liveness::after(&run_by_thread, workers));
    match started {
        Ok(checker) => vec![checker],
        Err(error) => {
            run.record_error(SweepError::Panicked {
                message: format!("liveness thread not started: {error}"),
            });
            Vec::new()
        }
    }
}

/// The counts of one block, added to the run's when the block ends.
#[derive(Default)]
struct Counts {
    events: usize,
    steps: usize,
    depth: usize,
}

/// A thread's work: its own states, taken as a stack, and, breadth first, those of the next
/// level it generated.
struct Work<S> {
    todo: Vec<Entry<S>>,
    later: Vec<Entry<S>>,
}

/// A thread's loop: take work from the pool, visit it in blocks until the pool ends or the
/// time is up, and share it with threads that wait.
fn work<M, O>(run: &Run<M>, observer: &O)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
    O: ExpansionObserver<M>,
{
    let _guard = UnwindGuard { pool: &run.pool };
    let deadline = run
        .plan
        .timeout
        .map(|timeout| (run.started + timeout, timeout));
    let mut work = Work {
        todo: Vec::new(),
        later: Vec::new(),
    };
    let mut actions = Vec::new();
    loop {
        if work.todo.is_empty() {
            // Taken from the end, so a level is visited in the order it was generated.
            work.later.reverse();
            match run.pool.take(std::mem::take(&mut work.later)) {
                Some(batch) => work.todo = batch,
                None => return,
            }
        }
        if let Some((deadline, timeout)) = deadline {
            if Instant::now() >= deadline {
                run.pool.stop(Bound::Time(timeout));
                return;
            }
        }
        let mut counts = Counts::default();
        for _ in 0..BLOCK {
            let Some(entry) = work.todo.pop() else { break };
            if !run.admit() {
                break;
            }
            visit(run, observer, &entry, &mut work, &mut actions, &mut counts);
        }
        let _: usize = run.events.fetch_add(counts.events, Ordering::Relaxed);
        let _: usize = run.steps.fetch_add(counts.steps, Ordering::Relaxed);
        let _: usize = run.depth.fetch_max(counts.depth, Ordering::Relaxed);
        if run.pool.ended() {
            return;
        }
        if run.plan.threads > 1 {
            run.pool.share(&mut work.todo);
        }
    }
}

/// Visits `entry`'s state: tests the open `always` and `sometimes` properties there, then
/// expands it, or, at the depth bound, notes the next states cut off.
fn visit<M, O>(
    run: &Run<M>,
    observer: &O,
    entry: &Entry<M::State>,
    work: &mut Work<M::State>,
    actions: &mut Vec<M::Action>,
    counts: &mut Counts,
) where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
    O: ExpansionObserver<M>,
{
    counts.depth = counts.depth.max(entry.depth);
    for (index, property) in run.properties.iter().enumerate() {
        if !run.is_open(index) {
            continue;
        }
        let found = match property.expectation() {
            Expectation::Always => !property.holds(&run.model, &entry.state),
            Expectation::Sometimes => property.holds(&run.model, &entry.state),
            Expectation::Eventually => false,
        };
        if found {
            run.discover(index, entry);
        }
    }
    actions.clear();
    run.model.actions(&entry.state, actions);
    if run.plan.max_depth.is_some_and(|max| entry.depth >= max) {
        for action in actions.drain(..) {
            if let Some(next) = run.model.next_state(&entry.state, action) {
                if run.model.within_boundary(&next) {
                    run.cut_off(run.key(&next));
                }
            }
        }
        return;
    }
    observer.expanded(&run.model, &entry.state, actions);
    for (index, action) in actions.drain(..).enumerate() {
        counts.events += 1;
        let Some(next) = run.model.next_state(&entry.state, action) else {
            continue;
        };
        if !run.model.within_boundary(&next) {
            continue;
        }
        counts.steps += 1;
        if run.generate(&next) {
            let next = Entry {
                state: next,
                trail: entry.trail.child(index),
                depth: entry.depth + 1,
            };
            match run.plan.order {
                Order::Breadth => work.later.push(next),
                Order::Depth => work.todo.push(next),
            }
        }
    }
}
