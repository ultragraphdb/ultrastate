// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A binary tree of states, whose frontier grows wide, and which notes the
//! threads that expand its states.

use std::collections::BTreeSet;
use std::sync::Mutex;
use ultrastate_sweep::{Model, Property};

/// The states `0..size`, state `i` leading to `2i + 1` and `2i + 2`.
pub struct Tree {
    pub size: u32,
    /// The names of the threads that asked for a state's actions.
    pub threads: Mutex<BTreeSet<String>>,
}

impl Tree {
    /// The tree of `size` states, no thread noted.
    pub fn new(size: u32) -> Self {
        Self {
            size,
            threads: Mutex::new(BTreeSet::new()),
        }
    }
}

impl Model for Tree {
    type State = u32;
    /// The child.
    type Action = u32;

    fn init_states(&self) -> Vec<Self::State> {
        vec![0]
    }

    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
        let name = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_owned();
        let _: bool = self.threads.lock().unwrap().insert(name);
        actions.extend([2 * state + 1, 2 * state + 2]);
    }

    fn next_state(&self, _state: &Self::State, child: Self::Action) -> Option<Self::State> {
        (child < self.size).then_some(child)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always(
            "in the tree",
            |model: &Self, state: &u32| *state < model.size,
        )]
    }
}
