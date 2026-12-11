// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A path through a model: states and the actions between them.

mod path_display;
mod path_replay;

/// A path of states and the actions between them:
/// `state --action--> state ... --action--> state`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Path<State, Action> {
    steps: Vec<(State, Action)>,
    last: State,
}

impl<State, Action> Path<State, Action> {
    /// The path that takes `steps`, each a state and the action taken in
    /// it, and ends in `last`.
    pub fn new(steps: Vec<(State, Action)>, last: State) -> Self {
        Self { steps, last }
    }

    /// The last state.
    pub fn last_state(&self) -> &State {
        &self.last
    }

    /// The number of actions taken.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether the path takes no action: it is an initial state alone.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The states, the initial state first.
    pub fn into_states(self) -> Vec<State> {
        let mut states: Vec<State> = self.steps.into_iter().map(|(state, _)| state).collect();
        states.push(self.last);
        states
    }

    /// The actions, the first taken first.
    pub fn into_actions(self) -> Vec<Action> {
        self.steps.into_iter().map(|(_, action)| action).collect()
    }

    /// Each state with the action taken in it; the last state has none.
    pub fn into_vec(self) -> Vec<(State, Option<Action>)> {
        let mut pairs: Vec<(State, Option<Action>)> = self
            .steps
            .into_iter()
            .map(|(state, action)| (state, Some(action)))
            .collect();
        pairs.push((self.last, None));
        pairs
    }

    /// Each state with the action taken in it, the last state left out.
    pub fn steps(&self) -> &[(State, Action)] {
        &self.steps
    }
}
