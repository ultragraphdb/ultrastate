// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A path replayed through a model from action indices or actions, and
//! written as action indices.

use crate::utils::fingerprint::fingerprint;
use crate::{Model, Path, SweepError};
use std::hash::Hash;

const NONDETERMINISM: &str = "a model that reads untracked external state (the file \
system, a thread local, a source of randomness, or the iteration order of a hash map) \
offers different initial states, actions or next states for the same arguments";

impl<State, Action> Path<State, Action> {
    /// The path that `indices` name in `model`: the first index is that of
    /// an initial state in [`Model::init_states`], each later one that of an
    /// action in [`Model::actions`] of the state reached. An action without
    /// a next state leaves the state as it was.
    ///
    /// # Errors
    ///
    /// [`SweepError::Replay`] if `indices` is empty or an index names no
    /// initial state or action.
    pub fn from_action_indices<M>(model: &M, indices: &[usize]) -> Result<Self, SweepError>
    where
        M: Model<State = State, Action = Action>,
        State: Clone,
        Action: Clone,
    {
        let Some((&init_index, action_indices)) = indices.split_first() else {
            return Err(SweepError::Replay {
                message: "an empty list of indices names no path".to_owned(),
            });
        };
        let init_states = model.init_states();
        let Some(init_state) = init_states.into_iter().nth(init_index) else {
            return Err(SweepError::Replay {
                message: format!("no initial state has index {init_index}; {NONDETERMINISM}"),
            });
        };
        let mut last = init_state;
        let mut steps = Vec::with_capacity(action_indices.len());
        let mut actions = Vec::new();
        for (position, &action_index) in action_indices.iter().enumerate() {
            actions.clear();
            model.actions(&last, &mut actions);
            let Some(action) = actions.get(action_index).cloned() else {
                return Err(SweepError::Replay {
                    message: format!(
                        "after {} state(s), no action has index {action_index} of {}; \
                         {NONDETERMINISM}",
                        position + 1,
                        actions.len()
                    ),
                });
            };
            let next = model.next_state(&last, action.clone());
            let state = match next {
                Some(next) => std::mem::replace(&mut last, next),
                None => last.clone(),
            };
            steps.push((state, action));
        }
        Ok(Path::new(steps, last))
    }

    /// The path that `indices` name in `model`, as
    /// [`Path::from_action_indices`] replays it, which must end in a state
    /// whose fingerprint is `last`.
    ///
    /// # Errors
    ///
    /// The error of [`Path::from_action_indices`]; [`SweepError::Replay`] if
    /// the path ends in a state of another fingerprint.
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
        if fingerprint(path.last_state()) != last {
            return Err(SweepError::Replay {
                message: format!(
                    "the indices {indices:?} replay to another state than the run reached; \
                     {NONDETERMINISM}"
                ),
            });
        }
        Ok(path)
    }

    /// The path from `init_state` that takes `actions` in `model`, or `None`
    /// if `init_state` is no initial state or an action is not offered or
    /// has no next state.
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
        let mut steps = Vec::new();
        let mut last = init_state;
        for action in actions {
            let (action, next) = model
                .next_steps(&last)
                .into_iter()
                .find(|(offered, _)| offered == action)?;
            steps.push((std::mem::replace(&mut last, next), action));
        }
        Some(Path::new(steps, last))
    }

    /// The path as action indices joined by `/`: the index of the initial
    /// state, then that of each action.
    ///
    /// # Errors
    ///
    /// [`SweepError::Replay`] if the path's initial state is no initial
    /// state of `model`, or an action is not offered where the path takes
    /// it.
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
        let init_index = model
            .init_states()
            .iter()
            .position(|state| state == first)
            .ok_or_else(|| SweepError::Replay {
                message: "the path's first state is no initial state".to_owned(),
            })?;
        let mut indices = vec![init_index.to_string()];
        let mut actions = Vec::new();
        for (state, action) in self.steps() {
            actions.clear();
            model.actions(state, &mut actions);
            let index = actions
                .iter()
                .position(|offered| offered == action)
                .ok_or_else(|| SweepError::Replay {
                    message: format!("action {} of the path is not offered", indices.len()),
                })?;
            indices.push(index.to_string());
        }
        Ok(indices.join("/"))
    }
}
