// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A model whose frontier never empties.

use ultrastate_sweep::{Model, Property};

/// Two counters that only grow: no run of it ends but at a bound.
#[derive(Clone)]
pub struct Unbounded;

impl Model for Unbounded {
    type State = (u32, u32);
    type Action = bool;

    fn init_states(&self) -> Vec<Self::State> {
        vec![(0, 0)]
    }

    fn actions(&self, _state: &Self::State, actions: &mut Vec<Self::Action>) {
        actions.push(false);
        actions.push(true);
    }

    fn next_state(&self, last_state: &Self::State, action: Self::Action) -> Option<Self::State> {
        let (x, y) = *last_state;
        Some(if action { (x, y + 1) } else { (x + 1, y) })
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("true", |_, _| true),
            Property::sometimes("depth 2", |_, s: &(u32, u32)| s.0 + s.1 == 2),
        ]
    }
}
