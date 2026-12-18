// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A path through a model: states and the actions between them.
//!
//! The path's design follows stateright's `Path` (<https://github.com/stateright/stateright>);
//! this implementation is UltraState's own.

mod path_display;
mod path_replay;

/// The states a model passes and the actions it takes:
/// `state --action--> state ... --action--> state`.
///
/// A path that ends in a loop names the state its last action returns to
/// ([`Path::loop_start`]): from there on, its actions repeat for ever.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Path<State, Action> {
    /// Each state left, with the action that left it.
    taken: Vec<(State, Action)>,
    last: State,
    loop_start: Option<usize>,
}

impl<State, Action> Path<State, Action> {
    /// The path that takes `steps`, each a state and the action taken there, and ends at
    /// `last`.
    pub fn new(steps: Vec<(State, Action)>, last: State) -> Self {
        Self {
            taken: steps,
            last,
            loop_start: None,
        }
    }

    /// This path, its last action returning to the state at `index` of [`Path::into_states`].
    /// Under symmetry the last state is equivalent to that state, not always equal.
    #[must_use]
    pub fn with_loop_start(mut self, index: usize) -> Self {
        self.loop_start = Some(index);
        self
    }

    /// The index, in [`Path::into_states`], of the state the last action returns to, if the
    /// path ends in a loop.
    pub fn loop_start(&self) -> Option<usize> {
        self.loop_start
    }

    /// The state the path ends at.
    pub fn last_state(&self) -> &State {
        &self.last
    }

    /// The number of actions taken.
    pub fn len(&self) -> usize {
        self.taken.len()
    }

    /// Whether the path takes no action: an initial state alone.
    pub fn is_empty(&self) -> bool {
        self.taken.is_empty()
    }

    /// The states, from the initial state to the last.
    pub fn into_states(self) -> Vec<State> {
        let mut states: Vec<State> = self.taken.into_iter().map(|(state, _)| state).collect();
        states.push(self.last);
        states
    }

    /// The actions, in the order taken.
    pub fn into_actions(self) -> Vec<Action> {
        self.taken.into_iter().map(|(_, action)| action).collect()
    }

    /// Each state with the action taken there; the last state with none.
    pub fn into_vec(self) -> Vec<(State, Option<Action>)> {
        (self.taken.into_iter())
            .map(|(state, action)| (state, Some(action)))
            .chain(std::iter::once((self.last, None)))
            .collect()
    }

    /// Each state left, with the action taken there; the last state is not among them.
    pub fn steps(&self) -> &[(State, Action)] {
        &self.taken
    }
}
