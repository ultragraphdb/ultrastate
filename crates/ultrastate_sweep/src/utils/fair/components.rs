// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tarjan's strongly connected components of a set of states, iterative so
//! that a long path does not exhaust the stack.

use super::graph::Graph;
use super::stopped::Stopped;
use crate::utils::watch::Watch;
use crate::Model;
use std::hash::Hash;

/// Marks a state the search has not numbered.
const UNSEEN: usize = usize::MAX;

/// The working memory of Tarjan's algorithm over the states of a graph,
/// kept between searches of different sets of states.
pub(super) struct Components {
    index: Vec<usize>,
    low: Vec<usize>,
    on_stack: Vec<bool>,
    /// The search a state belongs to; a state is in the set searched when
    /// its tag is `current`.
    tag: Vec<u32>,
    current: u32,
    stack: Vec<usize>,
    /// The states being searched, each with its next step to try.
    calls: Vec<(usize, usize)>,
    next: usize,
}

impl Components {
    /// The working memory for a graph of `len` states.
    pub fn new(len: usize) -> Self {
        Self {
            index: vec![UNSEEN; len],
            low: vec![0; len],
            on_stack: vec![false; len],
            tag: vec![0; len],
            current: 0,
            stack: Vec::new(),
            calls: Vec::new(),
            next: 0,
        }
    }

    /// The strongly connected components of the subgraph of `graph` on
    /// `members`, each with a step inside it: more than one state, or a
    /// step from its state to itself.
    pub fn of<M>(
        &mut self,
        graph: &Graph,
        members: &[usize],
        watch: &mut Watch<'_, M>,
    ) -> Result<Vec<Vec<usize>>, Stopped>
    where
        M: Model,
        M::State: Hash + Clone,
        M::Action: Clone,
    {
        self.current = self.current.wrapping_add(1);
        for &state in members {
            self.tag[state] = self.current;
            self.index[state] = UNSEEN;
            self.on_stack[state] = false;
        }
        self.next = 0;
        let mut found = Vec::new();
        for &root in members {
            if self.index[root] == UNSEEN {
                self.search(graph, root, &mut found, watch)?;
            }
        }
        Ok(found)
    }

    /// Searches depth first from `root`, adding to `found` each component
    /// closed.
    fn search<M>(
        &mut self,
        graph: &Graph,
        root: usize,
        found: &mut Vec<Vec<usize>>,
        watch: &mut Watch<'_, M>,
    ) -> Result<(), Stopped>
    where
        M: Model,
        M::State: Hash + Clone,
        M::Action: Clone,
    {
        self.open(graph, root);
        while let Some(&(state, edge)) = self.calls.last() {
            if watch.tick() {
                self.calls.clear();
                self.stack.clear();
                return Err(Stopped);
            }
            if edge < graph.first[state + 1] {
                if let Some(call) = self.calls.last_mut() {
                    call.1 += 1;
                }
                let next = graph.targets[edge];
                if self.tag[next] != self.current {
                    continue;
                }
                if self.index[next] == UNSEEN {
                    self.open(graph, next);
                } else if self.on_stack[next] {
                    self.low[state] = self.low[state].min(self.index[next]);
                }
                continue;
            }
            let _: Option<(usize, usize)> = self.calls.pop();
            if let Some(&(parent, _)) = self.calls.last() {
                self.low[parent] = self.low[parent].min(self.low[state]);
            }
            if self.low[state] == self.index[state] {
                let component = self.close(state);
                if component.len() > 1 || graph.edges(state).any(|e| graph.targets[e] == state) {
                    found.push(component);
                }
            }
        }
        Ok(())
    }

    /// Numbers `state` and starts its search.
    fn open(&mut self, graph: &Graph, state: usize) {
        self.index[state] = self.next;
        self.low[state] = self.next;
        self.next += 1;
        self.on_stack[state] = true;
        self.stack.push(state);
        self.calls.push((state, graph.first[state]));
    }

    /// Pops the component whose root is `root` off the stack.
    fn close(&mut self, root: usize) -> Vec<usize> {
        let mut component = Vec::new();
        while let Some(state) = self.stack.pop() {
            self.on_stack[state] = false;
            component.push(state);
            if state == root {
                break;
            }
        }
        component
    }
}
