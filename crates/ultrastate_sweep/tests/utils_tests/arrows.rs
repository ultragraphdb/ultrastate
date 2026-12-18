// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A directed graph of small states, drawn as walks.

use std::collections::BTreeSet;
use ultrastate_sweep::{Checker, Model, Property};

/// States of `u8` and arrows between them. Each walk drawn adds its first state as an initial
/// state and an arrow from each of its states to the next. A state offers its arrows in the
/// order of their heads; an action is the head it leads to.
#[derive(Clone)]
pub struct Arrows {
    starts: BTreeSet<u8>,
    arrows: BTreeSet<(u8, u8)>,
    properties: Vec<Property<Arrows>>,
}

impl Arrows {
    /// No state yet, and `properties` to check.
    pub fn new(properties: Vec<Property<Arrows>>) -> Self {
        Self {
            starts: BTreeSet::new(),
            arrows: BTreeSet::new(),
            properties,
        }
    }

    /// Draws the walk through `states`.
    pub fn walk(mut self, states: &[u8]) -> Self {
        if let Some(&first) = states.first() {
            let _: bool = self.starts.insert(first);
        }
        for pair in states.windows(2) {
            let _: bool = self.arrows.insert((pair[0], pair[1]));
        }
        self
    }

    /// The joined breadth-first run of one thread.
    pub fn check(self) -> Checker<Self> {
        self.checker().spawn_bfs().join()
    }
}

impl Model for Arrows {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        self.starts.iter().copied().collect()
    }

    fn actions(&self, state: &u8, actions: &mut Vec<u8>) {
        actions.extend(
            self.arrows
                .range((*state, 0)..=(*state, u8::MAX))
                .map(|&(_, head)| head),
        );
    }

    fn next_state(&self, _: &u8, head: u8) -> Option<u8> {
        Some(head)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        self.properties.clone()
    }
}
