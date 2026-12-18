// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A path replayed through a model from indices or actions, and written as indices.

use crate::utils::fingerprint::fingerprint;
use crate::{Model, Path, SweepError};
use std::hash::Hash;

/// Why a path recorded by a run may not replay.
const UNSTABLE: &str = "the model gives different initial states, actions or next states for the same arguments, as one does that reads the clock, a file, a thread local, random numbers or the order of a hash map";

/// A replay error of `message`.
fn replay_error(message: String) -> SweepError {
    SweepError::Replay { message }
}

impl<State, Action> Path<State, Action> {
    /// The path that `indices` name in `model`: the first is the index of an initial state in
    /// [`Model::init_states`], each later one the index of an action in [`Model::actions`] of
    /// the state reached. An action without a next state leaves the state as it is.
    ///
    /// # Errors
    ///
    /// [`SweepError::Replay`] if `indices` is empty, or an index names no initial state or no
    /// action.
    pub fn from_action_indices<M>(model: &M, indices: &[usize]) -> Result<Self, SweepError>
    where
        M: Model<State = State, Action = Action>,
        State: Clone,
        Action: Clone,
    {
        let (&first, rest) = (indices.split_first())
            .ok_or_else(|| replay_error("no index, so no initial state".to_owned()))?;
        let mut state = (model.init_states().into_iter().nth(first)).ok_or_else(|| {
            replay_error(format!("no initial state of index {first}; {UNSTABLE}"))
        })?;
        let mut taken = Vec::with_capacity(rest.len());
        let mut offered = Vec::new();
        for (step, &index) in rest.iter().enumerate() {
            offered.clear();
            model.actions(&state, &mut offered);
            let Some(action) = offered.get(index).cloned() else {
                let count = offered.len();
                let at = step + 1;
                return Err(replay_error(format!(
                    "the state after {at} step(s) offers {count} actions, none of index {index};                      {UNSTABLE}"
                )));
            };
            let next = model
                .next_state(&state, action.clone())
                .unwrap_or_else(|| state.clone());
            taken.push((std::mem::replace(&mut state, next), action));
        }
        Ok(Path::new(taken, state))
    }

    /// The path that `indices` name in `model`, which must end at a state of fingerprint
    /// `last`.
    ///
    /// # Errors
    ///
    /// The error of [`Path::from_action_indices`]; [`SweepError::Replay`] if the path ends at
    /// a state of another fingerprint.
    pub(crate) fn from_action_indices_to<M>(
        model: &M,
        indices: &[usize],
        last: u64,
    ) -> Result<Self, SweepError>
    where
        M: Model<State = State, Action = Action>,
        State: Clone + Hash,
        Action: Clone,
    {
        let path = Self::from_action_indices(model, indices)?;
        if fingerprint(path.last_state()) == last {
            return Ok(path);
        }
        Err(replay_error(format!(
            "the indices {indices:?} lead to another state than the run reached; {UNSTABLE}"
        )))
    }

    /// The path from `init_state` that takes `actions` in `model`; `None` if `init_state`
    /// is no initial state, or an action is not offered or has no next state where taken.
    pub fn from_actions<'a, M>(
        model: &M,
        init_state: State,
        actions: impl IntoIterator<Item = &'a Action>,
    ) -> Option<Self>
    where
        M: Model<State = State, Action = Action>,
        State: PartialEq,
        Action: PartialEq + 'a,
    {
        if !model.init_states().contains(&init_state) {
            return None;
        }
        let mut state = init_state;
        let mut taken = Vec::new();
        for wanted in actions {
            let steps = model.next_steps(&state);
            let (action, next) = steps.into_iter().find(|(action, _)| action == wanted)?;
            taken.push((std::mem::replace(&mut state, next), action));
        }
        Some(Path::new(taken, state))
    }

    /// The path written as indices joined by `/`: of its initial state among the model's, then
    /// of each action among those its state offers.
    ///
    /// # Errors
    ///
    /// [`SweepError::Replay`] if the first state is no initial state of `model`, or an action
    /// is not offered where the path takes it.
    pub fn encode<M>(&self, model: &M) -> Result<String, SweepError>
    where
        M: Model<State = State, Action = Action>,
        State: PartialEq,
        Action: PartialEq,
    {
        let first = self
            .steps()
            .first()
            .map_or(self.last_state(), |(state, _)| state);
        let init = (model.init_states().iter().position(|state| state == first))
            .ok_or_else(|| replay_error("the first state is no initial state".to_owned()))?;
        let mut words = vec![init.to_string()];
        let mut offered = Vec::new();
        for (step, (state, action)) in self.steps().iter().enumerate() {
            offered.clear();
            model.actions(state, &mut offered);
            let index = (offered.iter().position(|o| o == action))
                .ok_or_else(|| replay_error(format!("action {} is not offered", step + 1)))?;
            words.push(index.to_string());
        }
        Ok(words.join("/"))
    }
}
