// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The states reachable from the initial states through states where a
//! property does not hold, with a shortest path to each.

use super::graph::Graph;
use super::stopped::Stopped;
use crate::utils::watch::Watch;
use crate::Model;
use std::collections::VecDeque;
use std::hash::Hash;

/// Marks a state not reached, or a state reached without a step.
const NONE: usize = usize::MAX;

/// The states reached breadth first, and the step that first reached
/// each.
pub(super) struct Reach {
    /// The states reached, in the order reached.
    pub order: Vec<usize>,
    /// Each state's position in `order`; [`NONE`] if not reached.
    pub rank: Vec<usize>,
    /// The step that first reached each state; [`NONE`] for an initial
    /// state.
    pub edge: Vec<usize>,
    /// The state that step leaves.
    pub parent: Vec<usize>,
    /// For an initial state, its index among the model's initial states.
    pub init: Vec<usize>,
}

impl Reach {
    /// Whether `state` was reached.
    pub fn reached(&self, state: usize) -> bool {
        self.rank[state] != NONE
    }

    /// The index of the initial state a shortest path to `state` starts at,
    /// and its steps.
    pub fn stem(&self, state: usize) -> (usize, Vec<usize>) {
        let mut edges = Vec::new();
        let mut at = state;
        while self.edge[at] != NONE {
            edges.push(self.edge[at]);
            at = self.parent[at];
        }
        edges.reverse();
        (self.init[at], edges)
    }
}

/// Searches `graph` breadth first from its initial states, through states
/// where `holds` is false; with `holds` `None`, through every state.
pub(super) fn reach<M>(
    graph: &Graph,
    holds: Option<&[bool]>,
    watch: &mut Watch<'_, M>,
) -> Result<Reach, Stopped>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let open = |state: usize| holds.is_none_or(|holds| !holds[state]);
    let len = graph.len();
    let mut reach = Reach {
        order: Vec::new(),
        rank: vec![NONE; len],
        edge: vec![NONE; len],
        parent: vec![NONE; len],
        init: vec![NONE; len],
    };
    let mut queue = VecDeque::new();
    for &(state, index) in &graph.inits {
        if open(state) {
            reach.rank[state] = reach.order.len();
            reach.order.push(state);
            reach.init[state] = index;
            queue.push_back(state);
        }
    }
    while let Some(state) = queue.pop_front() {
        for edge in graph.edges(state) {
            if watch.tick() {
                return Err(Stopped);
            }
            let next = graph.targets[edge];
            if reach.reached(next) || !open(next) {
                continue;
            }
            reach.rank[next] = reach.order.len();
            reach.order.push(next);
            reach.edge[next] = edge;
            reach.parent[next] = state;
            queue.push_back(next);
        }
    }
    Ok(reach)
}
