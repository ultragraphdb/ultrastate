// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The graph of the states a run generated, with the fairness classes each
//! state enables and each step takes.

use super::mask::{or_into, set};
use super::Stopped;
use crate::utils::fingerprint::BuildFingerprintHasher;
use crate::utils::shared::Shared;
use crate::utils::watch::Watch;
use crate::{Fairness, Model, Property, Strength};
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::ops::Range;

/// The states a run generated, numbered in breadth-first order from the
/// initial states, and the steps between them. Class masks are `words`
/// words long; see [`super::mask`].
pub(super) struct Graph {
    /// The number of fairness classes.
    pub classes: usize,
    pub words: usize,
    pub weak: Vec<u64>,
    pub strong: Vec<u64>,
    /// The key of each state, under which the run generated it.
    pub keys: Vec<u64>,
    /// Each initial state once, with its index among the model's initial
    /// states.
    pub inits: Vec<(usize, usize)>,
    /// The steps from state `v` are `first[v]..first[v + 1]`.
    pub first: Vec<usize>,
    /// Each step's next state.
    pub targets: Vec<usize>,
    /// Each step's index among its state's actions.
    pub actions: Vec<usize>,
    /// Each step's classes.
    pub taken: Vec<u64>,
    /// The classes each state enables.
    pub enabled: Vec<u64>,
    /// Whether a state has no next state within the boundary.
    pub terminal: Vec<bool>,
    /// For each property checked, whether it holds in each state.
    pub holds: Vec<Vec<bool>>,
}

impl Graph {
    /// The number of states.
    pub fn len(&self) -> usize {
        self.terminal.len()
    }

    /// The steps from `state`.
    pub fn edges(&self, state: usize) -> Range<usize> {
        self.first[state]..self.first[state + 1]
    }

    /// The classes the step `edge` takes.
    pub fn taken_by(&self, edge: usize) -> &[u64] {
        &self.taken[edge * self.words..(edge + 1) * self.words]
    }

    /// The classes `state` enables.
    pub fn enabled_in(&self, state: usize) -> &[u64] {
        &self.enabled[state * self.words..(state + 1) * self.words]
    }
}

/// Writes into `mask` the classes of `fairness` that `action` belongs to.
pub(super) fn classify<M: Model>(
    model: &M,
    fairness: &[Fairness<M>],
    action: &M::Action,
    mask: &mut [u64],
) {
    mask.fill(0);
    for (bit, class) in fairness.iter().enumerate() {
        if class.includes(model, action) {
            set(mask, bit);
        }
    }
}

/// Builds the graph of the states `shared`'s run generated, reachable from
/// its initial states, with whether each of `properties` holds in each.
/// Stops, returning [`Stopped`], when `watch` says so.
pub(super) fn build<M>(
    shared: &Shared<M>,
    properties: &[&Property<M>],
    watch: &mut Watch<'_, M>,
) -> Result<Graph, Stopped>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let mut builder = Builder::new(shared, properties);
    for (index, state) in shared.model.init_states().into_iter().enumerate() {
        if !shared.model.within_boundary(&state) {
            continue;
        }
        let key = shared.key(&state);
        if shared.generated.contains(&key) && !builder.nodes.contains_key(&key) {
            builder.graph.inits.push((builder.graph.keys.len(), index));
            let _: usize = builder.add(key, state);
        }
    }
    while let Some(state) = builder.queue.pop_front() {
        builder.expand(&state, watch)?;
    }
    builder.graph.first.push(builder.graph.targets.len());
    Ok(builder.graph)
}

/// A graph being built breadth first: a state is numbered when it is
/// first reached and expanded in the order of its number.
struct Builder<'a, M: Model> {
    shared: &'a Shared<M>,
    properties: &'a [&'a Property<M>],
    graph: Graph,
    nodes: HashMap<u64, usize, BuildFingerprintHasher>,
    queue: VecDeque<M::State>,
    /// The classes of the action being expanded.
    classes: Vec<u64>,
}

impl<'a, M> Builder<'a, M>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    fn new(shared: &'a Shared<M>, properties: &'a [&'a Property<M>]) -> Self {
        let classes = shared.fairness.len();
        let words = classes.div_ceil(64);
        let mut weak = vec![0; words];
        let mut strong = vec![0; words];
        for (bit, class) in shared.fairness.iter().enumerate() {
            match class.strength() {
                Strength::Weak => set(&mut weak, bit),
                Strength::Strong => set(&mut strong, bit),
            }
        }
        let graph = Graph {
            classes,
            words,
            weak,
            strong,
            keys: Vec::new(),
            inits: Vec::new(),
            first: Vec::new(),
            targets: Vec::new(),
            actions: Vec::new(),
            taken: Vec::new(),
            enabled: Vec::new(),
            terminal: Vec::new(),
            holds: vec![Vec::new(); properties.len()],
        };
        Self {
            shared,
            properties,
            graph,
            nodes: HashMap::default(),
            queue: VecDeque::new(),
            classes: vec![0; words],
        }
    }

    /// Numbers `state`, of `key`, and queues it; returns its number.
    fn add(&mut self, key: u64, state: M::State) -> usize {
        let node = self.graph.keys.len();
        self.graph.keys.push(key);
        let _: Option<usize> = self.nodes.insert(key, node);
        self.queue.push_back(state);
        node
    }

    /// Records the properties of `state`, the next state in number order,
    /// the classes it enables, and its steps to generated states.
    fn expand(&mut self, state: &M::State, watch: &mut Watch<'_, M>) -> Result<(), Stopped> {
        let model = &self.shared.model;
        self.graph.first.push(self.graph.targets.len());
        for (holds, property) in self.graph.holds.iter_mut().zip(self.properties) {
            holds.push(property.holds(model, state));
        }
        let mut actions = Vec::new();
        model.actions(state, &mut actions);
        let mut enabled = vec![0; self.graph.words];
        let mut has_step = false;
        for (index, action) in actions.into_iter().enumerate() {
            if watch.tick() {
                return Err(Stopped);
            }
            classify(model, &self.shared.fairness, &action, &mut self.classes);
            let Some(next) = model.next_state(state, action) else {
                continue;
            };
            or_into(&mut enabled, &self.classes);
            if !model.within_boundary(&next) {
                continue;
            }
            has_step = true;
            let key = self.shared.key(&next);
            if !self.shared.generated.contains(&key) {
                continue;
            }
            let target = match self.nodes.get(&key) {
                Some(node) => *node,
                None => self.add(key, next),
            };
            self.graph.targets.push(target);
            self.graph.actions.push(index);
            self.graph.taken.extend_from_slice(&self.classes);
        }
        self.graph.enabled.extend(enabled);
        self.graph.terminal.push(!has_step);
        Ok(())
    }
}
