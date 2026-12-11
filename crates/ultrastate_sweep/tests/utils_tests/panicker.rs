// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A model that panics while it is checked.

use ultrastate_sweep::{Model, Property};

/// A count that steps by one and panics on leaving 5.
pub struct Panicker;

impl Model for Panicker {
    type State = usize;
    type Action = usize;

    fn init_states(&self) -> Vec<Self::State> {
        vec![0]
    }

    fn actions(&self, _state: &Self::State, actions: &mut Vec<Self::Action>) {
        actions.push(1);
    }

    fn next_state(&self, last_state: &Self::State, action: Self::Action) -> Option<Self::State> {
        assert!(*last_state != 5, "reached panic state");
        Some(last_state + action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always("true", |_, _| true)]
    }
}
