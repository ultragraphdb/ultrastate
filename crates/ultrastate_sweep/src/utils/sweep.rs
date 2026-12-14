// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The checker's threads: each takes states from the frontier, checks their
//! properties and puts their next states on it, until the frontier is empty
//! or a bound is reached. A model with `eventually` properties gets one more
//! thread, which waits for them and then checks those properties.

use crate::utils::abort_on_panic::AbortOnPanic;
use crate::utils::block_counts::BlockCounts;
use crate::utils::job::Job;
use crate::utils::liveness;
use crate::utils::settings::Order;
use crate::utils::shared::Shared;
use crate::{Bound, CheckerVisitor, ExpansionObserver, Expectation, Model, SweepError};
use std::collections::VecDeque;
use std::hash::Hash;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

/// The states a thread visits between two looks at the market and the
/// clock.
const BLOCK: usize = 1_500;

/// Starts `shared.settings.threads` threads on the run `shared`. With
/// `eventually` properties, returns instead the handle of the thread that
/// joins them and then checks those properties.
pub(crate) fn spawn<M, V, O>(
    shared: &Arc<Shared<M>>,
    visitor: Option<V>,
    observer: O,
) -> Vec<JoinHandle<()>>
where
    M: Model + Send + Sync + 'static,
    M::State: Hash + Clone + Send + Sync + 'static,
    M::Action: Clone + Send + Sync + 'static,
    V: CheckerVisitor<M> + Send + Sync + 'static,
    O: ExpansionObserver<M> + Send + Sync + 'static,
{
    let visitor = Arc::new(visitor);
    let observer = Arc::new(observer);
    let mut handles = Vec::with_capacity(shared.settings.threads);
    for thread in 0..shared.settings.threads {
        let shared_by_thread = Arc::clone(shared);
        let visitor = Arc::clone(&visitor);
        let observer = Arc::clone(&observer);
        let spawned = std::thread::Builder::new()
            .name(format!("sweep-{thread}"))
            .spawn(move || {
                let watchers = Watchers {
                    visitor: visitor.as_ref().as_ref(),
                    observer: observer.as_ref(),
                };
                work(&shared_by_thread, &watchers);
            });
        match spawned {
            Ok(handle) => handles.push(handle),
            Err(error) => shared.record_error(SweepError::Panicked {
                message: format!("thread {thread} not started: {error}"),
            }),
        }
    }
    let eventually = shared
        .properties
        .iter()
        .any(|property| property.expectation() == Expectation::Eventually);
    if !eventually {
        return handles;
    }
    let shared_by_thread = Arc::clone(shared);
    let spawned = std::thread::Builder::new()
        .name("sweep-liveness".to_owned())
        .spawn(move || liveness::after(&shared_by_thread, handles));
    match spawned {
        Ok(handle) => vec![handle],
        Err(error) => {
            shared.record_error(SweepError::Panicked {
                message: format!("liveness thread not started: {error}"),
            });
            Vec::new()
        }
    }
}

/// What a thread shows the states to: the visitor, if any, each state
/// visited, and the observer each state expanded.
struct Watchers<'a, V, O> {
    visitor: Option<&'a V>,
    observer: &'a O,
}

/// A thread's loop: unless the time bound is reached, visit a block of
/// states; share part of the frontier with waiting threads.
fn work<M, V, O>(shared: &Shared<M>, watchers: &Watchers<'_, V, O>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
    V: CheckerVisitor<M>,
    O: ExpansionObserver<M>,
{
    let _guard = AbortOnPanic(&shared.broker);
    let deadline = shared
        .settings
        .timeout
        .map(|timeout| (shared.started + timeout, timeout));
    let mut pending = VecDeque::new();
    let mut next = VecDeque::new();
    loop {
        if pending.is_empty() {
            pending = shared.broker.pop(std::mem::take(&mut next));
            if pending.is_empty() {
                return;
            }
        }
        if let Some((deadline, timeout)) = deadline {
            if Instant::now() >= deadline {
                shared.broker.stop(Bound::Time(timeout));
                return;
            }
        }
        visit_block(shared, watchers, &mut pending, &mut next);
        if !shared.broker.is_open() {
            return;
        }
        if pending.len() > 1 && shared.settings.threads > 1 {
            shared.broker.split_and_push(&mut pending);
        }
    }
}

/// Visits up to [`BLOCK`] states of `pending`; see [`expand`] for `next`.
fn visit_block<M, V, O>(
    shared: &Shared<M>,
    watchers: &Watchers<'_, V, O>,
    pending: &mut VecDeque<Job<M::State>>,
    next: &mut VecDeque<Job<M::State>>,
) where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
    V: CheckerVisitor<M>,
    O: ExpansionObserver<M>,
{
    let mut counts = BlockCounts::default();
    let mut actions = Vec::new();
    for _ in 0..BLOCK {
        let Some(job) = pending.pop_back() else {
            break;
        };
        if !shared.reserve_visit() {
            pending.push_back(job);
            break;
        }
        let mut frontier = Frontier {
            pending: &mut *pending,
            next: &mut *next,
        };
        visit(
            shared,
            watchers,
            &job,
            &mut frontier,
            &mut actions,
            &mut counts,
        );
    }
    let _: usize = shared.events.fetch_add(counts.events, Ordering::Relaxed);
    let _: usize = shared.steps.fetch_add(counts.steps, Ordering::Relaxed);
}

/// Visits `job`'s state: shows it to the visitor, checks its properties,
/// and expands it unless it lies at the depth bound.
fn visit<M, V, O>(
    shared: &Shared<M>,
    watchers: &Watchers<'_, V, O>,
    job: &Job<M::State>,
    frontier: &mut Frontier<'_, M::State>,
    actions: &mut Vec<M::Action>,
    counts: &mut BlockCounts,
) where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
    V: CheckerVisitor<M>,
    O: ExpansionObserver<M>,
{
    let _: usize = shared.depth.fetch_max(job.depth, Ordering::Relaxed);
    if let Some(visitor) = watchers.visitor {
        match shared.path_to(job) {
            Ok(path) => visitor.visit(&shared.model, path),
            Err(error) => shared.record_error(error),
        }
    }
    check_properties(shared, job);
    let at_depth_bound = shared
        .settings
        .max_depth
        .is_some_and(|max_depth| job.depth >= max_depth);
    if at_depth_bound {
        note_cuts(shared, job, actions);
    } else {
        expand(shared, watchers.observer, job, frontier, actions, counts);
    }
}

/// Checks the `always` and `sometimes` properties without a discovery in
/// `job`'s state: records one that fails or holds, respectively.
fn check_properties<M>(shared: &Shared<M>, job: &Job<M::State>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    for property in &shared.properties {
        if shared.discoveries.contains_key(property.name()) {
            continue;
        }
        let model = &shared.model;
        match property.expectation() {
            Expectation::Always if !property.holds(model, &job.state) => {
                shared.discover(property, job);
            }
            Expectation::Sometimes if property.holds(model, &job.state) => {
                shared.discover(property, job);
            }
            Expectation::Always | Expectation::Sometimes | Expectation::Eventually => {}
        }
    }
}

/// A thread's frontier: the jobs it holds of the level being searched,
/// and, breadth first, the jobs of the next level it generated.
struct Frontier<'a, S> {
    pending: &'a mut VecDeque<Job<S>>,
    next: &'a mut VecDeque<Job<S>>,
}

/// Shows `job`'s state and its actions to `observer`, then puts each next
/// state within the boundary and not generated before on the frontier:
/// depth first on `pending`, breadth first on `next`, which the job broker
/// offers once the current level is done. Jobs are taken from the back, so
/// `next` grows at the front: a level is visited in the order it was
/// generated.
fn expand<M, O>(
    shared: &Shared<M>,
    observer: &O,
    job: &Job<M::State>,
    frontier: &mut Frontier<'_, M::State>,
    actions: &mut Vec<M::Action>,
    counts: &mut BlockCounts,
) where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
    O: ExpansionObserver<M>,
{
    actions.clear();
    shared.model.actions(&job.state, actions);
    observer.expanded(&shared.model, &job.state, actions);
    for (index, action) in actions.drain(..).enumerate() {
        counts.events += 1;
        let Some(next_state) = shared.model.next_state(&job.state, action) else {
            continue;
        };
        if !shared.model.within_boundary(&next_state) {
            continue;
        }
        counts.steps += 1;
        if !shared.generated.insert(shared.key(&next_state)) {
            continue;
        }
        let next = Job {
            state: next_state,
            path: job.path.child(index),
            depth: job.depth + 1,
        };
        match shared.settings.order {
            Order::Breadth => frontier.next.push_front(next),
            Order::Depth => frontier.pending.push_back(next),
        }
    }
}

/// Records as cut the key of each next state of `job`, at the depth bound,
/// that lies within the boundary and is not generated yet. The run names
/// the depth bound only if a key cut is never generated.
fn note_cuts<M>(shared: &Shared<M>, job: &Job<M::State>, actions: &mut Vec<M::Action>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    actions.clear();
    shared.model.actions(&job.state, actions);
    for action in actions.drain(..) {
        let Some(next_state) = shared.model.next_state(&job.state, action) else {
            continue;
        };
        if !shared.model.within_boundary(&next_state) {
            continue;
        }
        let key = shared.key(&next_state);
        if !shared.generated.contains(&key) {
            let _: bool = shared.cut.insert(key);
        }
    }
}
