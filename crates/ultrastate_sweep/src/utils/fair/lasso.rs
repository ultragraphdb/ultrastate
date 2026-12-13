// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A fair counterexample as steps of the graph, and as a path of the model.

use super::graph::{classify, Graph};
use super::mask::has;
use super::part::summarize;
use crate::utils::shared::Shared;
use crate::{Model, Path, SweepError};
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

/// A counterexample: steps of the graph from an initial state, the steps
/// from `loop_start` on repeating for ever.
pub(super) struct Lasso {
    /// The initial state's index among the model's initial states.
    pub init: usize,
    pub edges: Vec<usize>,
    pub loop_start: Option<usize>,
}

/// A place a loop must pass.
enum Waypoint {
    /// The step `.1` from the state `.0`.
    Step(usize, usize),
    State(usize),
}

/// The steps of a loop from `entry` back to it, inside `part`, a fair part
/// of a component. For each class some step of `part` takes, the loop
/// takes one such step; for each weak class it takes none of, the loop
/// passes a state that does not enable it. So the loop is fair as `part`
/// is.
pub(super) fn cycle(graph: &Graph, part: &[usize], entry: usize) -> Vec<usize> {
    let mut inside = vec![false; graph.len()];
    for &state in part {
        inside[state] = true;
    }
    let taken = summarize(graph, &inside, part).taken;
    let mut waypoints = Vec::new();
    for bit in 0..graph.classes {
        if has(&taken, bit) {
            let step = part.iter().find_map(|&state| {
                graph
                    .edges(state)
                    .find(|&edge| inside[graph.targets[edge]] && has(graph.taken_by(edge), bit))
                    .map(|edge| Waypoint::Step(state, edge))
            });
            waypoints.extend(step);
        } else if has(&graph.weak, bit) {
            let state = part
                .iter()
                .find(|&&state| !has(graph.enabled_in(state), bit));
            waypoints.extend(state.map(|&state| Waypoint::State(state)));
        }
    }
    let mut edges = Vec::new();
    let mut at = entry;
    for waypoint in waypoints {
        match waypoint {
            Waypoint::Step(from, edge) => {
                edges.extend(shortest(graph, &inside, at, from, false));
                edges.push(edge);
                at = graph.targets[edge];
            }
            Waypoint::State(state) => {
                edges.extend(shortest(graph, &inside, at, state, false));
                at = state;
            }
        }
    }
    let back = shortest(graph, &inside, at, entry, edges.is_empty());
    edges.extend(back);
    edges
}

/// The steps of a shortest path from `from` to `to` through states marked
/// `inside`, at least one step long if `nonempty`. A part is strongly
/// connected, so such a path exists.
fn shortest(graph: &Graph, inside: &[bool], from: usize, to: usize, nonempty: bool) -> Vec<usize> {
    if from == to && !nonempty {
        return Vec::new();
    }
    let mut parent: HashMap<usize, (usize, usize)> = HashMap::new();
    let mut queue = VecDeque::from([from]);
    while let Some(state) = queue.pop_front() {
        for edge in graph.edges(state) {
            let next = graph.targets[edge];
            if !inside[next] || parent.contains_key(&next) {
                continue;
            }
            let _: Option<(usize, usize)> = parent.insert(next, (state, edge));
            if next == to {
                return unwind(&parent, from, to);
            }
            queue.push_back(next);
        }
    }
    Vec::new()
}

/// The steps recorded in `parent` from `from` to `to`.
fn unwind(parent: &HashMap<usize, (usize, usize)>, from: usize, to: usize) -> Vec<usize> {
    let mut edges = Vec::new();
    let mut at = to;
    while let Some(&(state, edge)) = parent.get(&at) {
        edges.push(edge);
        at = state;
        if at == from {
            break;
        }
    }
    edges.reverse();
    edges
}

/// The path of `lasso`, replayed in the model from its initial state. A
/// step is replayed by its action index; under symmetry, where the state
/// reached may differ from the one the graph expanded, by the first action
/// of the same classes that leads to a state of the step's key.
///
/// # Errors
///
/// [`SweepError::Replay`] if no action replays a step.
pub(super) fn replay<M>(
    shared: &Shared<M>,
    graph: &Graph,
    lasso: &Lasso,
) -> Result<Path<M::State, M::Action>, SweepError>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let not_replayed = || SweepError::Replay {
        message: "a step of a fair counterexample did not replay: the model's initial states, \
                  actions or next states differ between calls"
            .to_owned(),
    };
    let mut state = shared
        .model
        .init_states()
        .into_iter()
        .nth(lasso.init)
        .ok_or_else(not_replayed)?;
    let mut steps = Vec::with_capacity(lasso.edges.len());
    for &edge in &lasso.edges {
        let (action, next) = step(shared, graph, &state, edge).ok_or_else(not_replayed)?;
        steps.push((state, action));
        state = next;
    }
    let path = Path::new(steps, state);
    Ok(match lasso.loop_start {
        Some(at) => path.with_loop_start(at),
        None => path,
    })
}

/// The action that replays the step `edge` from `state`, and its next
/// state.
fn step<M>(
    shared: &Shared<M>,
    graph: &Graph,
    state: &M::State,
    edge: usize,
) -> Option<(M::Action, M::State)>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let model = &shared.model;
    let mut actions = Vec::new();
    model.actions(state, &mut actions);
    let key = graph.keys[graph.targets[edge]];
    let mut classes = vec![0; graph.words];
    let preferred = actions.get(graph.actions[edge]).cloned();
    preferred.into_iter().chain(actions).find_map(|action| {
        classify(model, &shared.fairness, &action, &mut classes);
        if classes != graph.taken_by(edge) {
            return None;
        }
        let next = model.next_state(state, action.clone())?;
        (model.within_boundary(&next) && shared.key(&next) == key).then_some((action, next))
    })
}
