// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The checker's threads: each takes states from the frontier, checks their
//! properties and puts their next states on it, until the frontier is empty
//! or a bound is reached.

use crate::utils::eventually_bits::EventuallyBits;
use crate::utils::job::Job;
use crate::utils::job_broker::JobBroker;
use crate::utils::settings::Order;
use crate::utils::shared::Shared;
use crate::{Bound, CheckerVisitor, Expectation, Model, Path, SweepError};
use std::collections::VecDeque;
use std::hash::Hash;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

/// The states a thread visits between two looks at the market and the
/// clock.
const BLOCK: usize = 1_500;

/// Starts `shared.settings.threads` threads on the run `shared`.
pub(crate) fn spawn<M, V>(shared: &Arc<Shared<M>>, visitor: Option<V>) -> Vec<JoinHandle<()>>
where
    M: Model + Send + Sync + 'static,
    M::State: Hash + Clone + Send + Sync + 'static,
    M::Action: Clone + Send + Sync + 'static,
    V: CheckerVisitor<M> + Send + Sync + 'static,
{
    let visitor = Arc::new(visitor);
    let mut handles = Vec::with_capacity(shared.settings.threads);
    for thread in 0..shared.settings.threads {
        let shared_by_thread = Arc::clone(shared);
        let visitor = Arc::clone(&visitor);
        let spawned = std::thread::Builder::new()
            .name(format!("sweep-{thread}"))
            .spawn(move || work(&shared_by_thread, visitor.as_ref().as_ref()));
        match spawned {
            Ok(handle) => handles.push(handle),
            Err(error) => shared.record_error(SweepError::Panicked {
                message: format!("thread {thread} not started: {error}"),
            }),
        }
    }
    handles
}

/// Closes the market when the thread holding it unwinds from a panic, so
/// that the other threads stop.
struct AbortOnPanic<'a, J>(&'a JobBroker<J>);

impl<J> Drop for AbortOnPanic<'_, J> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.abort();
        }
    }
}

/// A thread's loop: visit a block of states, stop at the time bound, share
/// part of the frontier with waiting threads.
fn work<M, V>(shared: &Shared<M>, visitor: Option<&V>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
    V: CheckerVisitor<M>,
{
    let _guard = AbortOnPanic(&shared.broker);
    let deadline = shared
        .settings
        .timeout
        .map(|timeout| (shared.started + timeout, timeout));
    let mut pending = VecDeque::new();
    loop {
        if pending.is_empty() {
            pending = shared.broker.pop();
            if pending.is_empty() {
                return;
            }
        }
        visit_block(shared, visitor, &mut pending);
        if let Some((deadline, timeout)) = deadline {
            if Instant::now() >= deadline {
                shared.broker.stop(Bound::Time(timeout));
                return;
            }
        }
        if !shared.broker.is_open() {
            return;
        }
        if pending.len() > 1 && shared.settings.threads > 1 {
            shared.broker.split_and_push(&mut pending);
        }
    }
}

/// The events and steps a thread counted in a block.
#[derive(Default)]
struct Tally {
    events: usize,
    steps: usize,
}

/// Visits up to [`BLOCK`] states of `pending`.
fn visit_block<M, V>(shared: &Shared<M>, visitor: Option<&V>, pending: &mut VecDeque<Job<M::State>>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
    V: CheckerVisitor<M>,
{
    let mut tally = Tally::default();
    let mut actions = Vec::new();
    for _ in 0..BLOCK {
        let Some(job) = pending.pop_back() else {
            break;
        };
        if !shared.reserve_visit() {
            pending.push_back(job);
            break;
        }
        visit(shared, visitor, &job, pending, &mut actions, &mut tally);
    }
    let _: usize = shared.events.fetch_add(tally.events, Ordering::Relaxed);
    let _: usize = shared.steps.fetch_add(tally.steps, Ordering::Relaxed);
}

/// Visits `job`'s state: shows it to the visitor, checks its properties,
/// and expands it unless it lies at the depth bound.
fn visit<M, V>(
    shared: &Shared<M>,
    visitor: Option<&V>,
    job: &Job<M::State>,
    pending: &mut VecDeque<Job<M::State>>,
    actions: &mut Vec<M::Action>,
    tally: &mut Tally,
) where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
    V: CheckerVisitor<M>,
{
    let _: usize = shared.depth.fetch_max(job.depth, Ordering::Relaxed);
    if let Some(visitor) = visitor {
        match Path::from_action_indices(&shared.model, &job.path.indices()) {
            Ok(path) => visitor.visit(&shared.model, path),
            Err(error) => shared.record_error(error),
        }
    }
    let ebits = check_properties(shared, job);
    if shared
        .settings
        .max_depth
        .is_some_and(|max_depth| job.depth >= max_depth)
    {
        probe_cut(shared, &job.state, actions);
        return;
    }
    let terminal = expand(shared, job, &ebits, pending, actions, tally);
    if terminal {
        for (index, property) in shared.properties.iter().enumerate() {
            if ebits.contains(index) {
                shared.discover(property, &job.path);
            }
        }
    }
}

/// Checks the properties without a discovery in `job`'s state: records an
/// `always` property that fails and a `sometimes` property that holds, and
/// returns `job`'s bits with those of the `eventually` properties that hold
/// cleared.
fn check_properties<M>(shared: &Shared<M>, job: &Job<M::State>) -> EventuallyBits
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let mut ebits = job.ebits.clone();
    for (index, property) in shared.properties.iter().enumerate() {
        if shared.discoveries.contains_key(property.name()) {
            continue;
        }
        let holds = property.holds(&shared.model, &job.state);
        match property.expectation() {
            Expectation::Always if !holds => shared.discover(property, &job.path),
            Expectation::Sometimes if holds => shared.discover(property, &job.path),
            Expectation::Eventually if holds => ebits.remove(index),
            Expectation::Always | Expectation::Sometimes | Expectation::Eventually => {}
        }
    }
    ebits
}

/// Puts each next state of `job` not generated before on the frontier, and
/// returns whether `job`'s state is terminal: no action leads to a next
/// state within the boundary.
fn expand<M>(
    shared: &Shared<M>,
    job: &Job<M::State>,
    ebits: &EventuallyBits,
    pending: &mut VecDeque<Job<M::State>>,
    actions: &mut Vec<M::Action>,
    tally: &mut Tally,
) -> bool
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let mut terminal = true;
    actions.clear();
    shared.model.actions(&job.state, actions);
    for (index, action) in actions.drain(..).enumerate() {
        tally.events += 1;
        let Some(next_state) = shared.model.next_state(&job.state, action) else {
            continue;
        };
        if !shared.model.within_boundary(&next_state) {
            continue;
        }
        tally.steps += 1;
        terminal = false;
        if !shared.generated.insert(shared.key(&next_state)) {
            continue;
        }
        let next = Job {
            state: next_state,
            path: job.path.child(index),
            ebits: ebits.clone(),
            depth: job.depth + 1,
        };
        match shared.settings.order {
            Order::Breadth => pending.push_front(next),
            Order::Depth => pending.push_back(next),
        }
    }
    terminal
}

/// Notes a cut at the depth bound if `state` has a next state within the
/// boundary that was not generated.
fn probe_cut<M>(shared: &Shared<M>, state: &M::State, actions: &mut Vec<M::Action>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    actions.clear();
    shared.model.actions(state, actions);
    for action in actions.drain(..) {
        let Some(next_state) = shared.model.next_state(state, action) else {
            continue;
        };
        if shared.model.within_boundary(&next_state)
            && !shared.generated.contains(&shared.key(&next_state))
        {
            shared.depth_cut.store(true, Ordering::Relaxed);
            return;
        }
    }
}
