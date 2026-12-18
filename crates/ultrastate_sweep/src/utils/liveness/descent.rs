// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The depth-first descent that looks for a counterexample to one `eventually` property.
//!
//! It runs on one thread: telling a loop from two paths that meet needs the order of a single
//! depth-first search.

use crate::utils::fingerprint::{fingerprint, BuildKeyHasher};
use crate::utils::run::Run;
use crate::utils::watch::Watch;
use crate::{Model, Path, Property, SweepError};
use std::collections::HashMap;
use std::hash::Hash;

/// The descent was told to stop: the run was aborted or reached its time bound.
pub(crate) struct Stopped;

/// What the descent knows of a state it reached.
#[derive(Clone, Copy)]
enum Seen {
    /// On the path being followed, at this position.
    OnPath(usize),
    /// Left: every path from it was followed, and none is a counterexample.
    Left,
}

/// A state on the path being followed.
struct Step<S, A> {
    state: S,
    key: u64,
    /// The index that reached it: of the initial state, or of the action taken before it.
    index: usize,
    actions: Vec<A>,
    /// The next action to try.
    next: usize,
    /// Whether an action tried so far leads to a next state within the boundary.
    moves: bool,
}

/// The result of trying one action of the state on top of the path.
enum Tried<S> {
    /// Nothing to follow.
    Nothing,
    /// A state to descend to, with its key and the action's index.
    Descend(S, u64, usize),
    /// The action, of this index, returns to a state of the path, at this position; the state
    /// it reaches.
    Loops(S, usize, usize),
    /// The state has no action left.
    Exhausted,
}

/// A counterexample to `property` among the states `run` generated: from the initial states in
/// their order, each state's actions in their order, the first path that ends at a terminal
/// state or loops. `Ok(None)` if there is none.
///
/// # Errors
///
/// [`Stopped`] when `watch` says to stop.
#[expect(clippy::type_complexity, reason = "a path, or the error of its replay")]
pub(crate) fn counterexample<M>(
    run: &Run<M>,
    property: &Property<M>,
    watch: &mut Watch<'_, M>,
) -> Result<Option<Result<Path<M::State, M::Action>, SweepError>>, Stopped>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let model = &run.model;
    let mut seen: HashMap<u64, Seen, BuildKeyHasher> = HashMap::default();
    for (index, state) in model.init_states().into_iter().enumerate() {
        let key = run.key(&state);
        if property.holds(model, &state) || seen.contains_key(&key) || !run.is_generated(key) {
            continue;
        }
        let _: Option<Seen> = seen.insert(key, Seen::OnPath(0));
        let mut path = vec![step(model, state, key, index)];
        while let Some(top) = path.last_mut() {
            if watch.tick() {
                return Err(Stopped);
            }
            match try_next(run, property, &seen, top) {
                Tried::Nothing => {}
                Tried::Descend(next, next_key, action) => {
                    let _: Option<Seen> = seen.insert(next_key, Seen::OnPath(path.len()));
                    path.push(step(model, next, next_key, action));
                }
                Tried::Exhausted if top.moves => {
                    let _: Option<Seen> = seen.insert(top.key, Seen::Left);
                    let _: Option<Step<M::State, M::Action>> = path.pop();
                }
                Tried::Exhausted => {
                    let last = fingerprint(&top.state);
                    return Ok(Some(replay(run, &path, None, last)));
                }
                Tried::Loops(back, action, at) => {
                    let lasso = replay(run, &path, Some(action), fingerprint(&back));
                    return Ok(Some(lasso.map(|lasso| lasso.with_loop_start(at))));
                }
            }
        }
    }
    Ok(None)
}

/// The step of `state`, reached by `index`, no action of it tried.
fn step<M: Model>(model: &M, state: M::State, key: u64, index: usize) -> Step<M::State, M::Action> {
    let mut actions = Vec::new();
    model.actions(&state, &mut actions);
    Step {
        state,
        key,
        index,
        actions,
        next: 0,
        moves: false,
    }
}

/// Tries the next action of `top`. A next state within the boundary where `property` does
/// not hold is followed if it was generated and not reached before, and closes a loop if it is
/// on the path.
fn try_next<M>(
    run: &Run<M>,
    property: &Property<M>,
    seen: &HashMap<u64, Seen, BuildKeyHasher>,
    top: &mut Step<M::State, M::Action>,
) -> Tried<M::State>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let model = &run.model;
    let Some(action) = top.actions.get(top.next).cloned() else {
        return Tried::Exhausted;
    };
    let index = top.next;
    top.next += 1;
    let next = match model.next_state(&top.state, action) {
        Some(next) if model.within_boundary(&next) => next,
        Some(_) | None => return Tried::Nothing,
    };
    top.moves = true;
    if property.holds(model, &next) {
        return Tried::Nothing;
    }
    let key = run.key(&next);
    match seen.get(&key) {
        Some(Seen::OnPath(at)) => Tried::Loops(next, index, *at),
        Some(Seen::Left) => Tried::Nothing,
        None if run.is_generated(key) => Tried::Descend(next, key, index),
        None => Tried::Nothing,
    }
}

/// The path of `path`'s steps, extended by the action `closing` if given, replayed through
/// the model to a state of fingerprint `last`.
fn replay<M>(
    run: &Run<M>,
    path: &[Step<M::State, M::Action>],
    closing: Option<usize>,
    last: u64,
) -> Result<Path<M::State, M::Action>, SweepError>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let indices: Vec<usize> = path.iter().map(|step| step.index).chain(closing).collect();
    Path::from_action_indices_to(&run.model, &indices, last)
}
