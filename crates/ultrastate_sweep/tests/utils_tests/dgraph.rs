// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A directed graph given by paths from initial states.

use std::collections::{BTreeMap, BTreeSet};
use ultrastate_sweep::{Checker, Model, Property};

/// A directed graph of `u8` states: each path given adds its first state as
/// an initial state and its edges.
#[derive(Clone)]
pub struct DGraph {
    inits: BTreeSet<u8>,
    edges: BTreeMap<u8, BTreeSet<u8>>,
    properties: Vec<Property<DGraph>>,
}

impl DGraph {
    pub fn with_properties(properties: Vec<Property<DGraph>>) -> Self {
        DGraph {
            inits: BTreeSet::new(),
            edges: BTreeMap::new(),
            properties,
        }
    }

    pub fn with_property(property: Property<DGraph>) -> Self {
        Self::with_properties(vec![property])
    }

    pub fn with_path(mut self, path: Vec<u8>) -> Self {
        let mut steps = path.into_iter();
        let Some(mut src) = steps.next() else {
            return self;
        };
        let _changed = self.inits.insert(src);
        for dst in steps {
            let _added_edge = self.edges.entry(src).or_default().insert(dst);
            src = dst;
        }
        self
    }

    pub fn check(self) -> Checker<Self> {
        self.checker().spawn_bfs().join()
    }
}

impl Model for DGraph {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<Self::State> {
        self.inits.iter().copied().collect()
    }

    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
        if let Some(dsts) = self.edges.get(state) {
            actions.extend(dsts);
        }
    }

    fn next_state(&self, _: &Self::State, action: Self::Action) -> Option<Self::State> {
        Some(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        self.properties.clone()
    }
}
