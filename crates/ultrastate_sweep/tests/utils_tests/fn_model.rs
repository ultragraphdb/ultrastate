// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A model defined by a function.

use ultrastate_sweep::Model;

/// A model whose function gives the initial states (called with `None`)
/// and the next states of a state; each action is the state it leads to.
pub struct FnModel<T>(pub fn(Option<&T>, &mut Vec<T>));

impl<T> Model for FnModel<T> {
    type State = T;
    type Action = T;

    fn init_states(&self) -> Vec<Self::State> {
        let mut states = Vec::new();
        (self.0)(None, &mut states);
        states
    }

    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
        (self.0)(Some(state), actions);
    }

    fn next_state(&self, _: &Self::State, action: Self::Action) -> Option<Self::State> {
        Some(action)
    }
}
