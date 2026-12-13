// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// After stateright PRs #88 and #89 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The `eventually` properties, checked once the search has ended, on the
//! graph of the states it generated.
//!
//! A counterexample to `eventually P` is a path from an initial state,
//! through states where `P` does not hold, that either ends in a terminal
//! state or returns to a state on it. A depth-first search over those
//! states finds one if one exists: a cycle among the states it reaches
//! shows as an edge back to a state on its current path.
//!
//! The search runs on one thread because telling a cycle from two paths
//! that meet needs the order of a single depth-first search.

use crate::utils::fingerprint::{fingerprint, BuildFingerprintHasher};
use crate::utils::panic_message::panic_message;
use crate::utils::shared::Shared;
use crate::{Bound, Expectation, Model, Path, Property, SweepError};
use std::collections::HashMap;
use std::hash::Hash;
use std::thread::JoinHandle;
use std::time::Instant;

/// The steps between two looks at the clock and at whether the run was
/// aborted.
const BLOCK: usize = 1_024;

/// Where a state reached by the search stands.
enum Mark {
    /// On the current path, at this index.
    OnPath(usize),
    /// Searched: no counterexample passes it.
    Done,
}

/// A state on the current path, with the actions left to try.
struct Frame<S, A> {
    state: S,
    key: u64,
    actions: Vec<A>,
    next: usize,
    /// Whether an action of the state leads to a next state within the
    /// boundary.
    has_step: bool,
    /// The index of the action that led here; for the first state, of the
    /// initial state.
    index: usize,
}

/// What the search does after trying one action, or after the last.
enum Move<S> {
    Stay,
    Push(S, u64, usize),
    Pop,
    Terminal,
    Loop(S, usize, usize),
}

/// Joins `workers`, the search's threads, and then checks the run's
/// `eventually` properties, unless the run was aborted.
pub(crate) fn after<M>(shared: &Shared<M>, workers: Vec<JoinHandle<()>>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    for worker in workers {
        if let Err(payload) = worker.join() {
            shared.record_error(SweepError::Panicked {
                message: panic_message(payload.as_ref()),
            });
        }
    }
    if shared.broker.aborted() {
        return;
    }
    for property in &shared.properties {
        if property.expectation() == Expectation::Eventually && !search(shared, property) {
            return;
        }
    }
}

/// Searches for a counterexample to `property` among the states the run
/// generated, and records the first found. Returns false if the search
/// stopped early: the run was aborted, or its time bound was reached.
fn search<M>(shared: &Shared<M>, property: &Property<M>) -> bool
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let model = &shared.model;
    let deadline = shared
        .settings
        .timeout
        .map(|timeout| (shared.started + timeout, timeout));
    let mut marks: HashMap<u64, Mark, BuildFingerprintHasher> = HashMap::default();
    let mut path: Vec<Frame<M::State, M::Action>> = Vec::new();
    let mut steps = 0;
    for (init_index, init_state) in model.init_states().into_iter().enumerate() {
        if property.holds(model, &init_state) {
            continue;
        }
        // An initial state outside the boundary was not generated.
        let key = shared.key(&init_state);
        if marks.contains_key(&key) || !shared.generated.contains(&key) {
            continue;
        }
        let _: Option<Mark> = marks.insert(key, Mark::OnPath(0));
        path.push(frame(model, init_state, key, init_index));
        while let Some(top) = path.last_mut() {
            steps += 1;
            if steps % BLOCK == 0 && stopped(shared, deadline) {
                return false;
            }
            match try_next(shared, property, &marks, top) {
                Move::Stay => {}
                Move::Push(state, next_key, index) => {
                    let _: Option<Mark> = marks.insert(next_key, Mark::OnPath(path.len()));
                    path.push(frame(model, state, next_key, index));
                }
                Move::Pop => {
                    let _: Option<Mark> = marks.insert(top.key, Mark::Done);
                    let _: Option<Frame<M::State, M::Action>> = path.pop();
                }
                Move::Terminal => {
                    let last = fingerprint(&top.state);
                    shared.record(property, replay(shared, &path, None, last));
                    return true;
                }
                Move::Loop(state, index, at) => {
                    let lasso = replay(shared, &path, Some(index), fingerprint(&state));
                    shared.record(property, lasso.map(|lasso| lasso.with_loop_start(at)));
                    return true;
                }
            }
        }
    }
    true
}

/// The frame of `state`, reached by the action `index`, its actions not yet
/// tried.
fn frame<M: Model>(
    model: &M,
    state: M::State,
    key: u64,
    index: usize,
) -> Frame<M::State, M::Action> {
    let mut actions = Vec::new();
    model.actions(&state, &mut actions);
    Frame {
        state,
        key,
        actions,
        next: 0,
        has_step: false,
        index,
    }
}

/// Tries the next action of `top`. A next state where `property` does not
/// hold continues the search if it was generated and not reached before,
/// and closes a loop if it is on the current path.
fn try_next<M>(
    shared: &Shared<M>,
    property: &Property<M>,
    marks: &HashMap<u64, Mark, BuildFingerprintHasher>,
    top: &mut Frame<M::State, M::Action>,
) -> Move<M::State>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let model = &shared.model;
    let Some(action) = top.actions.get(top.next).cloned() else {
        return if top.has_step {
            Move::Pop
        } else {
            Move::Terminal
        };
    };
    let index = top.next;
    top.next += 1;
    let Some(next_state) = model.next_state(&top.state, action) else {
        return Move::Stay;
    };
    if !model.within_boundary(&next_state) {
        return Move::Stay;
    }
    top.has_step = true;
    if property.holds(model, &next_state) {
        return Move::Stay;
    }
    let key = shared.key(&next_state);
    match marks.get(&key) {
        Some(Mark::OnPath(at)) => Move::Loop(next_state, index, *at),
        Some(Mark::Done) => Move::Stay,
        None if shared.generated.contains(&key) => Move::Push(next_state, key, index),
        None => Move::Stay,
    }
}

/// The path of `path`'s frames, extended by the action `closing` if given,
/// replayed to a state of fingerprint `last`.
fn replay<M>(
    shared: &Shared<M>,
    path: &[Frame<M::State, M::Action>],
    closing: Option<usize>,
    last: u64,
) -> Result<Path<M::State, M::Action>, SweepError>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let mut indices: Vec<usize> = path.iter().map(|frame| frame.index).collect();
    indices.extend(closing);
    Path::from_action_indices_to(&shared.model, &indices, last)
}

/// Whether the search must stop: the run was aborted, or `deadline` passed,
/// which stops the run at its time bound.
fn stopped<M>(shared: &Shared<M>, deadline: Option<(Instant, std::time::Duration)>) -> bool
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    if shared.broker.aborted() {
        return true;
    }
    match deadline {
        Some((deadline, timeout)) if Instant::now() >= deadline => {
            shared.broker.stop(Bound::Time(timeout));
            true
        }
        _ => false,
    }
}
